// Boolean reference for the seed 5 gate_primitive_vector design.
module gate_primitive_truth_tb;
    logic [3:0] a, b, c;
    wire [3:0] o_0, o_1, o_2, o_3;

    mod_5_0000 dut (
        .i_0(a), .i_1(b), .i_2(c),
        .o_0(o_0), .o_1(o_1), .o_2(o_2), .o_3(o_3)
    );

    task automatic check_vector(input logic [11:0] vector);
        logic [3:0] union_ab, invert_b, union_constant, mask_a, parity_c;
        logic [3:0] shifted_b, product;
        {a, b, c} = vector;
        #1;
        shifted_b = b * 4'd4;
        union_ab = a | b;
        invert_b = ~shifted_b;
        union_constant = invert_b | 4'd4;
        mask_a = a & 4'd7;
        parity_c = c ^ 4'd4;
        product = union_ab * union_constant * mask_a * parity_c;

        if (dut.or_0 !== union_ab || dut.not_0 !== invert_b ||
            dut.or_1 !== union_constant || dut.and_0 !== mask_a ||
            dut.xor_0 !== parity_c)
            $fatal(1, "primitive truth table at input %h", vector);

        if (o_0 !== (4'd12 + shifted_b + c * 4'd5) ||
            o_1 !== product || o_2 !== (parity_c - 4'd3) || o_3 !== product)
            $fatal(1, "DUT output at input %h", vector);
    endtask

    initial begin
        for (int pattern = 0; pattern < 4096; pattern++)
            check_vector(12'(pattern));
        $display("PASS 4096 Boolean vectors");
`ifndef VERILATOR
        check_vector(12'b10xz_01z1_xz01);
        $display("PASS four-state vector");
`endif
        $finish;
    end
endmodule
