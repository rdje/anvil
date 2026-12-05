// Authored unsigned arithmetic reference for CAPABILITY-BREADTH-EXPANSION.7c.
module guarded_arithmetic_contract #(
    parameter int WIDTH = 4
) (
    input logic [WIDTH-1:0] dividend, candidate,
    output logic [WIDTH-1:0] divisor, quotient, remainder, squared, cubed
);
    assign divisor = candidate | WIDTH'(candidate == '0);
    assign quotient = dividend / divisor;
    assign remainder = dividend % divisor;
    localparam int ENTRY_COUNT = 1 << WIDTH;
    localparam int TABLE_WIDTH = WIDTH * ENTRY_COUNT;
    localparam int INDEX_WIDTH = $clog2(TABLE_WIDTH);
    function automatic logic [TABLE_WIDTH-1:0] power_values(input logic [1:0] exponent);
        for (int i = 0; i < ENTRY_COUNT; i++)
            power_values[i*WIDTH +: WIDTH] = $unsigned(WIDTH'(i)) ** exponent;
    endfunction
    localparam logic [TABLE_WIDTH-1:0] SQUARES = power_values(2'd2);
    localparam logic [TABLE_WIDTH-1:0] CUBES = power_values(2'd3);
    wire [INDEX_WIDTH-1:0] offset = INDEX_WIDTH'(dividend) * INDEX_WIDTH'(WIDTH);
    assign squared = SQUARES[offset +: WIDTH];
    assign cubed = CUBES[offset +: WIDTH];
endmodule

`ifdef ANVIL_GUARDED_ARITHMETIC_TEST
module guarded_arithmetic_contract_tb #(
    parameter int WIDTH = 4
);
    localparam int LIMIT = 1 << WIDTH;
    logic [WIDTH-1:0] dividend, candidate;
    wire [WIDTH-1:0] divisor, quotient, remainder, squared, cubed;
    guarded_arithmetic_contract #(.WIDTH(WIDTH)) dut(.*);
    integer denominator;
    integer checked = 0;
    integer zeros = 0;
    integer evens = 0;

    initial begin
        for (int a = 0; a < LIMIT; a++) begin
            for (int b = 0; b < LIMIT; b++) begin
                dividend = WIDTH'(a);
                candidate = WIDTH'(b);
                denominator = b == 0 ? 1 : b;
                #1;
                if (divisor !== WIDTH'(denominator)
                    || quotient !== WIDTH'(a / denominator)
                    || remainder !== WIDTH'(a - (a / denominator) * denominator)
                    || squared !== WIDTH'(a * a)
                    || cubed !== WIDTH'(a * a * a))
                    $fatal(1, "wrong guarded arithmetic result at width=%0d a=%0d b=%0d", WIDTH, a, b);
                checked++;
                if (b == 0) zeros++;
                else if (b % 2 == 0) evens++;
            end
        end
        if (checked != LIMIT * LIMIT || zeros != LIMIT || evens != LIMIT * (LIMIT / 2 - 1))
            $fatal(1, "incomplete guarded arithmetic coverage");
        $display("PASS width=%0d pairs=%0d zero=%0d nonzero-even=%0d", WIDTH, checked, zeros, evens);
        $finish;
    end
endmodule
`endif
