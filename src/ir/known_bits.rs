//! What each bit of a node must be, whatever its inputs do.
//!
//! The fold passes reason about whole values: a bounded truth table, or an interval. Neither
//! can see `add_53 & 8'h84 & add_57`, whose bits 6 to 3 are zero whatever the adders do, once
//! a slice of those bits reaches an output through a reduction and a replicate. That was
//! `TRUST-HARDENING.37`'s worked case, at default knobs. This tracks each bit on its own, the
//! same idea as LLVM's `KnownBits`, in one pass over the cone with no bound on its inputs.
//!
//! **One-sided by design.** A bit reported known is known, by soundness tests against
//! exhaustive evaluation and against cycle-by-cycle simulation, and a bit reported unknown
//! says nothing. A memory read and an instance output are always unknown, so a child whose
//! output is fixed, or fixed only by what its parent ties to it, is out of reach.
//!
//! **A flop is reasoned about by induction**, in [`flop_facts`]. Each flop starts assumed
//! to hold its reset value. Its next-state logic is evaluated under every such assumption,
//! and any bit it does not preserve is dropped, until nothing changes. What remains holds on
//! every cycle after reset: true at reset by construction, and preserved by each step.
//!
//! **It is asked only about output roots**, in `gen::module::repair_constant_output_roots`,
//! because Rule 9 is about outputs. An interior net that folds is left alone on purpose:
//! logic a tool can fold is what exercises that tool's optimizer, and the Verilator shift
//! bug in `TRUST-HARDENING.28` was found in exactly such logic.

use std::collections::HashMap;

use crate::ir::{FlopId, ForFoldKind, GateOp, Module, Node, NodeId, ResetKind};

/// Bits known to be 0 and bits known to be 1. A bit in neither is unknown, and none is in both.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct KnownBits {
    pub(crate) zero: u128,
    pub(crate) one: u128,
}

fn mask(width: u32) -> u128 {
    if width >= 128 {
        u128::MAX
    } else {
        (1u128 << width) - 1
    }
}

impl KnownBits {
    const UNKNOWN: Self = Self { zero: 0, one: 0 };

    fn literal(value: u128, width: u32) -> Self {
        let value = value & mask(width);
        Self {
            zero: !value & mask(width),
            one: value,
        }
    }

    /// Read at a wider width, an unsigned value's bits above its own width are 0.
    fn extended(self, own_width: u32) -> Self {
        Self {
            zero: self.zero | !mask(own_width),
            one: self.one & mask(own_width),
        }
    }

    fn truncated(self, width: u32) -> Self {
        Self {
            zero: self.zero & mask(width),
            one: self.one & mask(width),
        }
    }

    fn is_constant(self, width: u32) -> bool {
        (self.zero | self.one) & mask(width) == mask(width)
    }

    /// The one value this can be, when every bit of an extended reading is known.
    fn exact(self) -> Option<u128> {
        (self.zero | self.one == u128::MAX).then_some(self.one)
    }

    /// A bit is known across two possibilities only when both agree on it.
    fn meet(self, other: Self) -> Self {
        Self {
            zero: self.zero & other.zero,
            one: self.one & other.one,
        }
    }
}

/// The ripple of an addition, keeping every bit whose sum and carry are forced.
fn add_known(a: KnownBits, b: KnownBits, carry_in: Option<bool>, width: u32) -> KnownBits {
    let bit = |k: KnownBits, i: u32| -> Option<bool> {
        if k.one >> i & 1 == 1 {
            Some(true)
        } else if k.zero >> i & 1 == 1 {
            Some(false)
        } else {
            None
        }
    };
    let mut out = KnownBits::UNKNOWN;
    let mut carry = carry_in;
    for i in 0..width.min(128) {
        let (x, y) = (bit(a, i), bit(b, i));
        if let (Some(x), Some(y), Some(c)) = (x, y, carry) {
            if x ^ y ^ c {
                out.one |= 1 << i;
            } else {
                out.zero |= 1 << i;
            }
        }
        // The carry is forced when any two of the three agree.
        let inputs = [x, y, carry];
        let trues = inputs.iter().filter(|v| **v == Some(true)).count();
        let falses = inputs.iter().filter(|v| **v == Some(false)).count();
        carry = if trues >= 2 {
            Some(true)
        } else if falses >= 2 {
            Some(false)
        } else {
            None
        };
    }
    out
}

/// What is known about each flop's bits on every cycle after reset.
pub(crate) type FlopFacts = HashMap<FlopId, KnownBits>;

/// Facts about no flop: each one's output is free, as in one evaluation of the logic alone.
#[cfg(test)]
pub(crate) fn no_flop_facts() -> FlopFacts {
    HashMap::new()
}

/// What each flop must hold on every cycle after reset, by induction over all of them.
pub(crate) fn flop_facts(m: &Module) -> FlopFacts {
    let mut facts: FlopFacts = m
        .flops
        .iter()
        .filter(|f| f.reset_kind != ResetKind::None && f.d.is_some() && f.width <= 128)
        .map(|f| (f.id, KnownBits::literal(f.reset_val, f.width)))
        .collect();
    // Every pass can only drop knowledge, so this ends. A pass that changes nothing used
    // one set of facts throughout, which is what makes its result an inductive invariant.
    loop {
        let mut memo = HashMap::new();
        let mut changed = false;
        for flop in &m.flops {
            let (Some(current), Some(d)) = (facts.get(&flop.id).copied(), flop.d) else {
                continue;
            };
            let d_width = m.nodes[d as usize].width();
            let next = if d_width > 128 {
                KnownBits::UNKNOWN
            } else {
                known_bits_with(m, d, &mut memo, &facts)
                    .extended(d_width)
                    .truncated(flop.width)
            };
            let kept = current.meet(next);
            if kept != current {
                facts.insert(flop.id, kept);
                changed = true;
            }
        }
        if !changed {
            return facts;
        }
    }
}

/// What each bit of this node must be, under no assumption about any flop.
#[cfg(test)]
pub(crate) fn known_bits(
    m: &Module,
    node: NodeId,
    memo: &mut HashMap<NodeId, KnownBits>,
) -> KnownBits {
    known_bits_with(m, node, memo, &no_flop_facts())
}

/// What each bit of this node must be, given what is known about the flops. Results are at
/// the node's own width.
pub(crate) fn known_bits_with(
    m: &Module,
    node: NodeId,
    memo: &mut HashMap<NodeId, KnownBits>,
    facts: &FlopFacts,
) -> KnownBits {
    if let Some(known) = memo.get(&node) {
        return *known;
    }
    let known = match &m.nodes[node as usize] {
        Node::Constant { width, value } if *width <= 128 => KnownBits::literal(*value, *width),
        Node::FlopQ { flop, .. } => facts.get(flop).copied().unwrap_or(KnownBits::UNKNOWN),
        Node::Gate {
            op,
            operands,
            width,
            ..
        } if *width <= 128 => {
            gate_known_bits(m, *op, operands, *width, memo, facts).truncated(*width)
        }
        _ => KnownBits::UNKNOWN,
    };
    memo.insert(node, known);
    known
}

/// Whether every bit of this node is known, so it holds one value on every cycle after reset.
pub(crate) fn is_constant(m: &Module, node: NodeId, facts: &FlopFacts) -> bool {
    let width = m.nodes[node as usize].width();
    width <= 128 && known_bits_with(m, node, &mut HashMap::new(), facts).is_constant(width)
}

/// Whether these operands hold some value and its own inverse, as in `x & 8'h84 & ~x`.
fn has_complement_pair(m: &Module, operands: &[NodeId]) -> bool {
    operands.iter().any(|&id| match &m.nodes[id as usize] {
        Node::Gate {
            op: GateOp::Not,
            operands: inner,
            width,
            ..
        } => {
            inner.len() == 1
                && operands.contains(&inner[0])
                && m.nodes[inner[0] as usize].width() == *width
        }
        _ => false,
    })
}

fn gate_known_bits(
    m: &Module,
    op: GateOp,
    operands: &[NodeId],
    width: u32,
    memo: &mut HashMap<NodeId, KnownBits>,
    facts: &FlopFacts,
) -> KnownBits {
    // An operand wider than the arithmetic here says nothing, and is read as unknown.
    let mut read = |id: NodeId| -> KnownBits {
        let own = m.nodes[id as usize].width();
        if own > 128 {
            KnownBits::UNKNOWN
        } else {
            known_bits_with(m, id, memo, facts).extended(own)
        }
    };
    match op {
        GateOp::And if has_complement_pair(m, operands) => KnownBits::literal(0, width),
        GateOp::Or if has_complement_pair(m, operands) => KnownBits::literal(u128::MAX, width),
        GateOp::And => operands.iter().fold(
            KnownBits {
                zero: 0,
                one: u128::MAX,
            },
            |acc, &id| {
                let k = read(id);
                KnownBits {
                    zero: acc.zero | k.zero,
                    one: acc.one & k.one,
                }
            },
        ),
        GateOp::Or => operands.iter().fold(
            KnownBits {
                zero: u128::MAX,
                one: 0,
            },
            |acc, &id| {
                let k = read(id);
                KnownBits {
                    zero: acc.zero & k.zero,
                    one: acc.one | k.one,
                }
            },
        ),
        GateOp::Xor => operands.iter().fold(
            KnownBits {
                zero: u128::MAX,
                one: 0,
            },
            |acc, &id| {
                let k = read(id);
                let known = (acc.zero | acc.one) & (k.zero | k.one);
                let value = acc.one ^ k.one;
                KnownBits {
                    zero: known & !value,
                    one: known & value,
                }
            },
        ),
        GateOp::Not if operands.len() == 1 => {
            let k = read(operands[0]);
            KnownBits {
                zero: k.one,
                one: k.zero,
            }
        }
        GateOp::Add => operands
            .iter()
            .fold(KnownBits::literal(0, 128), |acc, &id| {
                add_known(acc, read(id), Some(false), width)
            }),
        GateOp::Sub if operands.len() == 2 => {
            if operands[0] == operands[1] {
                return KnownBits::literal(0, width);
            }
            let (a, b) = (read(operands[0]), read(operands[1]));
            let inverted = KnownBits {
                zero: b.one,
                one: b.zero,
            };
            add_known(a, inverted, Some(true), width)
        }
        GateOp::Mul => {
            let values: Vec<KnownBits> = operands.iter().map(|&id| read(id)).collect();
            if values.iter().any(|k| k.exact() == Some(0)) {
                return KnownBits::literal(0, width);
            }
            if let Some(product) = values.iter().try_fold(1u128, |acc, k| {
                k.exact().map(|v| acc.wrapping_mul(v) & mask(width))
            }) {
                return KnownBits::literal(product, width);
            }
            // Each operand's known low zeros add up, and nothing above them is known.
            let zeros: u32 = values.iter().map(|k| (!k.zero).trailing_zeros()).sum();
            KnownBits {
                zero: mask(zeros.min(128)),
                one: 0,
            }
        }
        GateOp::Eq | GateOp::Neq if operands.len() == 2 => {
            let (a, b) = (read(operands[0]), read(operands[1]));
            let equal = if (a.zero & b.one) | (a.one & b.zero) != 0 {
                Some(false)
            } else {
                match (a.exact(), b.exact()) {
                    (Some(x), Some(y)) => Some(x == y),
                    _ => None,
                }
            };
            match equal {
                Some(equal) => KnownBits::literal(u128::from(equal == (op == GateOp::Eq)), 1),
                None => KnownBits::UNKNOWN,
            }
        }
        GateOp::Lt | GateOp::Gt | GateOp::Le | GateOp::Ge if operands.len() == 2 => {
            let (a, b) = (read(operands[0]), read(operands[1]));
            let (a_min, a_max, b_min, b_max) = (a.one, !a.zero, b.one, !b.zero);
            let forced = match op {
                GateOp::Lt if a_max < b_min => Some(true),
                GateOp::Lt if a_min >= b_max => Some(false),
                GateOp::Gt if a_min > b_max => Some(true),
                GateOp::Gt if a_max <= b_min => Some(false),
                GateOp::Le if a_max <= b_min => Some(true),
                GateOp::Le if a_min > b_max => Some(false),
                GateOp::Ge if a_min >= b_max => Some(true),
                GateOp::Ge if a_max < b_min => Some(false),
                _ => None,
            };
            match forced {
                Some(result) => KnownBits::literal(u128::from(result), 1),
                None => KnownBits::UNKNOWN,
            }
        }
        GateOp::Mux if operands.len() == 3 => match read(operands[0]).exact() {
            Some(0) => read(operands[2]),
            Some(_) => read(operands[1]),
            None => read(operands[1]).meet(read(operands[2])),
        },
        GateOp::CaseMux if operands.len() >= 2 => {
            let sel_width = m.nodes[operands[0] as usize].width();
            let arms = &operands[1..];
            if let Some(sel) = read(operands[0]).exact() {
                return match usize::try_from(sel).ok().and_then(|i| arms.get(i)) {
                    Some(&arm) => read(arm),
                    None => KnownBits::literal(0, width),
                };
            }
            let all = arms
                .iter()
                .map(|&id| read(id))
                .reduce(KnownBits::meet)
                .unwrap_or(KnownBits::UNKNOWN);
            // A selector that can pass the last arm takes the default, which is 0.
            if sel_width >= 64 || (1u128 << sel_width) > arms.len() as u128 {
                all.meet(KnownBits::literal(0, width))
            } else {
                all
            }
        }
        GateOp::CasezMux if operands.len() >= 4 && (operands.len() - 1).is_multiple_of(3) => {
            let sel_width = m.nodes[operands[0] as usize].width();
            let sel_mask = mask(sel_width);
            if let Some(sel) = read(operands[0]).exact() {
                let mut settled = true;
                for arm in operands[1..].as_chunks::<3>().0 {
                    let (Some(pattern), Some(wild)) = (read(arm[0]).exact(), read(arm[1]).exact())
                    else {
                        settled = false;
                        break;
                    };
                    let care = !wild & sel_mask;
                    if sel & care == pattern & care {
                        return read(arm[2]);
                    }
                }
                if settled {
                    return KnownBits::literal(0, width);
                }
            }
            operands[1..]
                .as_chunks::<3>()
                .0
                .iter()
                .map(|arm| read(arm[2]))
                .fold(KnownBits::literal(0, width), KnownBits::meet)
        }
        GateOp::ForFold {
            kind,
            trip_count,
            chunk_width,
        } if operands.len() == 1 => {
            if m.nodes[operands[0] as usize].width() > 128 {
                return KnownBits::UNKNOWN;
            }
            let source = read(operands[0]);
            let chunk_mask = mask(chunk_width);
            let mut acc = match kind {
                ForFoldKind::And => KnownBits::literal(chunk_mask, chunk_width.min(128)),
                ForFoldKind::Xor | ForFoldKind::Or | ForFoldKind::Add => {
                    KnownBits::literal(0, width)
                }
            };
            for index in 0..trip_count {
                let shift = index.saturating_mul(chunk_width);
                let chunk = if shift >= 128 {
                    KnownBits::literal(0, chunk_width.min(128))
                } else {
                    KnownBits {
                        zero: (source.zero >> shift) & chunk_mask,
                        one: (source.one >> shift) & chunk_mask,
                    }
                };
                // Bits above a chunk are 0, in the accumulator as in the chunk.
                let (a, c) = (acc.extended(width), chunk.extended(chunk_width));
                acc = match kind {
                    ForFoldKind::And => KnownBits {
                        zero: a.zero | c.zero,
                        one: a.one & c.one,
                    },
                    ForFoldKind::Or => KnownBits {
                        zero: a.zero & c.zero,
                        one: a.one | c.one,
                    },
                    ForFoldKind::Xor => {
                        let known = (a.zero | a.one) & (c.zero | c.one);
                        let value = a.one ^ c.one;
                        KnownBits {
                            zero: known & !value,
                            one: known & value,
                        }
                    }
                    ForFoldKind::Add => add_known(a, c, Some(false), width),
                }
                .truncated(width);
            }
            acc
        }
        GateOp::Slice { lo, .. } if operands.len() == 1 => {
            if lo >= 128 {
                return KnownBits::literal(0, width);
            }
            let k = read(operands[0]);
            KnownBits {
                zero: (k.zero >> lo) | !(u128::MAX >> lo),
                one: k.one >> lo,
            }
        }
        GateOp::Concat => {
            let mut out = KnownBits { zero: 0, one: 0 };
            let mut total = 0u32;
            for &id in operands {
                let own = m.nodes[id as usize].width();
                total = total.saturating_add(own);
                if total > 128 {
                    return KnownBits::UNKNOWN;
                }
                let k = read(id).truncated(own);
                let shift = |v: u128| if own >= 128 { 0 } else { v << own };
                out = KnownBits {
                    zero: shift(out.zero) | k.zero,
                    one: shift(out.one) | k.one,
                };
            }
            out
        }
        GateOp::RedAnd | GateOp::RedOr | GateOp::RedXor if operands.len() == 1 => {
            let own = m.nodes[operands[0] as usize].width();
            let k = read(operands[0]);
            let bits = mask(own);
            let forced = match op {
                GateOp::RedAnd if k.zero & bits != 0 => Some(false),
                GateOp::RedAnd if k.one & bits == bits => Some(true),
                GateOp::RedOr if k.one & bits != 0 => Some(true),
                GateOp::RedOr if k.zero & bits == bits => Some(false),
                GateOp::RedXor if (k.zero | k.one) & bits == bits => {
                    Some((k.one & bits).count_ones() % 2 == 1)
                }
                _ => None,
            };
            match forced {
                Some(result) => KnownBits::literal(u128::from(result), 1),
                None => KnownBits::UNKNOWN,
            }
        }
        GateOp::Shl | GateOp::Shr if operands.len() == 2 => {
            let src_width = m.nodes[operands[0] as usize].width();
            let k = read(operands[0]);
            if k.exact() == Some(0) {
                return KnownBits::literal(0, width);
            }
            match read(operands[1]).exact() {
                Some(amount) if amount >= u128::from(src_width) => KnownBits::literal(0, width),
                Some(amount) => {
                    let amount = amount as u32;
                    if op == GateOp::Shl {
                        KnownBits {
                            zero: (k.zero << amount) | mask(amount),
                            one: k.one << amount,
                        }
                    } else {
                        KnownBits {
                            zero: (k.zero >> amount) | !(u128::MAX >> amount),
                            one: k.one >> amount,
                        }
                    }
                }
                // An unknown amount moves any 1 up or down, never past where it can reach.
                None if op == GateOp::Shl => KnownBits {
                    zero: mask((!k.zero).trailing_zeros().min(128)),
                    one: 0,
                },
                None => KnownBits {
                    zero: !mask(128 - (!k.zero).leading_zeros()),
                    one: 0,
                },
            }
        }
        _ => KnownBits::UNKNOWN,
    }
}
