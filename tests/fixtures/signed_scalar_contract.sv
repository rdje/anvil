// Authored width and signedness reference for CAPABILITY-BREADTH-EXPANSION.7b.
// Define ANVIL_SIGNED_CONTRACT_TEST to run the exhaustive four-bit testbench.
module signed_scalar_contract (
    input logic [3:0] a, b, amount,
    input logic choose_signed,
    output logic [4:0] sign_extended, zero_extended, wide_shift,
    output logic [2:0] narrowed,
    output logic [3:0] shifted_right, shifted_left, negated, added, mixed,
    output logic less_signed, less_unsigned, unconverted_compare
);
    wire signed [4:0] signed_a = 5'($signed(a));
    wire signed [4:0] nonnegative_b = $signed({1'b0, b});
    assign sign_extended = $unsigned(signed_a);
    assign zero_extended = $unsigned(nonnegative_b);
    assign narrowed = $unsigned(3'($signed(a)));
    assign shifted_right = $unsigned($signed(a) >>> amount);
    assign shifted_left = $unsigned($signed(a) <<< amount);
    assign wide_shift = $unsigned(signed_a >>> amount);
    assign negated = $unsigned(-$signed(a));
    assign added = $unsigned($signed(a) + 4'shf);
    assign less_signed = signed_a < nonnegative_b;
    assign less_unsigned = a < b;
    assign unconverted_compare = signed_a < zero_extended;
    assign mixed = choose_signed ? shifted_right : b;
endmodule

`ifdef ANVIL_SIGNED_CONTRACT_TEST
module signed_scalar_contract_tb;
    logic [3:0] a, b, amount;
    logic choose_signed;
    wire [4:0] sign_extended, zero_extended, wide_shift;
    wire [2:0] narrowed;
    wire [3:0] shifted_right, shifted_left, negated, added, mixed;
    wire less_signed, less_unsigned, unconverted_compare;
    signed_scalar_contract dut(.*);
    integer signed int_a;
    integer differences = 0;
    integer vectors = 0;
    initial begin
        for (integer av = 0; av < 16; av = av + 1)
            for (integer bv = 0; bv < 16; bv = bv + 1)
                for (integer n = 0; n < 16; n = n + 1)
                    for (integer choice = 0; choice < 2; choice = choice + 1) begin
                        a = 4'(av);
                        b = 4'(bv);
                        amount = 4'(n);
                        choose_signed = 1'(choice);
                        int_a = av < 8 ? av : av - 16;
                        #1;
                        if (sign_extended !== 5'(int_a) || zero_extended !== 5'(bv)
                            || narrowed !== 3'(av) || shifted_right !== 4'(int_a >>> n)
                            || shifted_left !== 4'(int_a <<< n)
                            || wide_shift !== 5'(int_a >>> n)
                            || negated !== 4'(-int_a) || added !== 4'(int_a - 1)
                            || less_signed !== (int_a < bv) || less_unsigned !== (av < bv)
                            || unconverted_compare !== ((int_a & 31) < bv)
                            || mixed !== (choice == 1 ? 4'(int_a >>> n) : b))
                            $fatal(1, "wrong bit pattern a=%h b=%h amount=%h choice=%b", a, b, amount, choose_signed);
                        if (less_signed != unconverted_compare) differences = differences + 1;
                        vectors = vectors + 1;
                    end
        if (differences != 4096 || vectors != 8192) $fatal(1, "control failed");
        $display("PASS %0d vectors, %0d sign-sensitive comparison controls", vectors, differences);
        $finish;
    end
endmodule
`endif
