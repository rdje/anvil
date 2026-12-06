module tb;
    logic [3:0] i_0, i_1;
    wire [3:0] statement_0, statement_1, projection_0, projection_1;

    casez_statement statement_dut (
        .i_0(i_0), .i_1(i_1), .o_0(statement_0), .o_1(statement_1)
    );
    casez_projection projection_dut (
        .i_0(i_0), .i_1(i_1), .o_0(projection_0), .o_1(projection_1)
    );

    function automatic logic stimulus(input int bits);
        case (bits & 3)
            0: stimulus = 1'b0;
            1: stimulus = 1'b1;
            2: stimulus = 1'bx;
            3: stimulus = 1'bz;
        endcase
    endfunction

    initial begin
        for (int vector = 0; vector < 65536; vector++) begin
            for (int bit_index = 0; bit_index < 4; bit_index++) begin
                i_0[bit_index] = stimulus(vector >> (2 * bit_index));
                i_1[bit_index] = stimulus(vector >> (8 + 2 * bit_index));
            end
            #1;
            if ({statement_0, statement_1} !== {projection_0, projection_1})
                $fatal(1, "i_0=%b i_1=%b native=%b,%b projected=%b,%b",
                    i_0, i_1, statement_0, statement_1, projection_0, projection_1);
        end
        $display("65536 four-state vectors match");
        $finish;
    end
endmodule
