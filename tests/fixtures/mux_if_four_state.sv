module tb;
    logic selector;
    wire [3:0] inline_output, projected_output;

    plain_mux inline_dut (.i_2(selector), .o_0(inline_output));
    procedural_mux projected_dut (.i_2(selector), .o_0(projected_output));

    task automatic check(input logic value, input logic [3:0] expected);
        selector = value;
        #1;
        if (inline_output !== expected || projected_output !== expected) begin
            $fdisplay(32'h8000_0002, "selector %b expected %b, inline %b, projected %b",
                      value, expected, inline_output, projected_output);
            $fatal(1);
        end
    endtask

    initial begin
        check(1'b0, 4'b1110);
        check(1'b1, 4'b1111);
        check(1'bx, 4'bxxxx);
        check(1'bz, 4'bxxxx);
        $display("four selector values match");
        $finish;
    end
endmodule
