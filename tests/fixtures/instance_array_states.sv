// Independent state model for the seed 0 instance_array_clocked scenario.
module instance_array_states_tb;
    logic clk = 0;
    logic rst_n = 1;
    logic [3:0] u_0__i_0, u_1__i_0, u_2__i_1, u_3__i_0, u_3__i_1;
    logic [3:0] q_scalar = 0, q_high = 0, q_low = 0;
    logic [3:0] routed_data;
    logic [15:0] seen_high = 0, seen_low = 0;
    bit different_states = 0;

    mod_0_0001 dut (
        .clk(clk),
        .rst_n(rst_n),
        .u_0__i_0(u_0__i_0),
        .u_1__i_0(u_1__i_0),
        .u_2__i_1(u_2__i_1),
        .u_3__i_0(u_3__i_0),
        .u_3__i_1(u_3__i_1),
        .u_0__o_0(),
        .u_0__o_1(),
        .u_1__o_0(),
        .u_1__o_1(),
        .u_2__o_0(),
        .u_2__o_1(),
        .u_3__o_0(),
        .u_3__o_1()
    );

    function automatic logic [3:0] child_out(
        input logic [3:0] a, b, q
    );
        logic [3:0] mix;
        mix = (a ^ b) * 4'd7;
        return (4'd4 - mix) * (4'd12 - (a ^ q)) * (mix - 4'd13);
    endfunction

    function automatic logic [3:0] next_state(
        input logic [3:0] a, b, q
    );
        logic [3:0] value;
        value = child_out(a, b, q);
        case (value[1:0])
            2'd0: return ~((a ^ b) * 4'd7 - 4'd13);
            2'd2: return a;
            default: return 4'd0;
        endcase
    endfunction

    initial begin
        #1; rst_n = 0;
        #1;
        if ({dut.u_2[1].flop_0, dut.u_2[0].flop_0} !== 8'd0)
            $fatal(1, "array element reset");
        rst_n = 1;
        for (int cycle = 0; cycle < 1024; cycle++) begin
            u_0__i_0 = 4'(cycle * 7919);
            u_1__i_0 = 4'((cycle * 7919) >> 4);
            u_2__i_1 = 4'((cycle * 7919) >> 8);
            u_3__i_0 = 4'((cycle * 7919) >> 12);
            u_3__i_1 = 4'((cycle * 7919) >> 16);
            #1;
            routed_data = child_out(u_0__i_0, 4'd6, q_scalar);
            if ({dut.u_2[1].i_0, dut.u_2[1].i_1} !== {routed_data, u_2__i_1}
                || {dut.u_2[0].i_0, dut.u_2[0].i_1} !== {u_3__i_0, u_3__i_1})
                $fatal(1, "array input binding at cycle %0d", cycle);
            q_high = next_state(routed_data, u_2__i_1, q_high);
            q_low = next_state(u_3__i_0, u_3__i_1, q_low);
            q_scalar = next_state(u_0__i_0, 4'd6, q_scalar);
            clk = 1;
            #1;
            if ({dut.u_2[1].flop_0, dut.u_2[0].flop_0} !== {q_high, q_low})
                $fatal(1, "array element state at cycle %0d", cycle);
            seen_high[q_high] = 1;
            seen_low[q_low] = 1;
            different_states |= q_high != q_low;
            clk = 0;
        end
        if ($countones(seen_high) < 2 || $countones(seen_low) < 2 || !different_states)
            $fatal(1, "array input vectors did not distinguish both element states");
        $display("PASS 1024 array binding and state checks");
        $finish;
    end
endmodule
