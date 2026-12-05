// Authored memory reference for CAPABILITY-BREADTH-EXPANSION.7d.1.
module memory_async_read (
    input logic clk, we,
    input logic [1:0] waddr, raddr,
    input logic [15:0] wdata,
    output logic [15:0] rdata
);
    logic [15:0] mem [0:3];

    always_ff @(posedge clk) begin
        if (we) mem[waddr] <= wdata;
    end

    assign rdata = mem[raddr];
endmodule

module memory_byte_write (
    input logic clk, we,
    input logic [1:0] waddr, raddr, byte_en,
    input logic [15:0] wdata,
    output logic [15:0] rdata
);
    logic [15:0] mem [0:3];

    always_ff @(posedge clk) begin
        for (int lane = 0; lane < 2; lane++) begin
            if (we && byte_en[lane]) mem[waddr][8*lane +: 8] <= wdata[8*lane +: 8];
        end
        rdata <= mem[raddr];
    end
endmodule

module memory_true_dual_port (
    input logic clk, we_a, we_b,
    input logic [1:0] addr_a, addr_b,
    input logic [15:0] wdata_a, wdata_b,
    output logic [15:0] rdata_a, rdata_b
);
    logic [15:0] mem [0:3];

    always_ff @(posedge clk) begin
        if (we_a && !(we_b && addr_a == addr_b)) mem[addr_a] <= wdata_a;
        if (we_b) mem[addr_b] <= wdata_b;
        rdata_a <= mem[addr_a];
        rdata_b <= mem[addr_b];
    end
endmodule

`ifdef ANVIL_MEMORY_FORMS_TEST
module memory_forms_contract_tb;
    logic clk = 0;
    logic we_a, we_b;
    logic [1:0] addr_a, addr_b, byte_en;
    logic [15:0] wdata_a, wdata_b;
    wire [15:0] async_q, byte_q, dual_a_q, dual_b_q;

`ifdef ANVIL_GENERATED_MEMORY_FORMS
    `ANVIL_MEMORY_ASYNC_DUT async_dut(
        .clk(clk), .rst_n(1'b1), .we(we_a), .waddr(addr_a),
        .raddr(addr_b), .wdata(wdata_a), .rdata(async_q)
    );
    `ANVIL_MEMORY_BYTE_DUT byte_dut(
        .clk(clk), .rst_n(1'b1), .we(we_a), .waddr(addr_a),
        .raddr(addr_b), .byte_en(byte_en), .wdata(wdata_a), .rdata(byte_q)
    );
    `ANVIL_MEMORY_DUAL_DUT dual_dut(
        .clk(clk), .rst_n(1'b1), .we_a(we_a), .we_b(we_b),
        .addr_a(addr_a), .addr_b(addr_b), .wdata_a(wdata_a), .wdata_b(wdata_b),
        .rdata_a(dual_a_q), .rdata_b(dual_b_q)
    );
`else
    memory_async_read async_dut(clk, we_a, addr_a, addr_b, wdata_a, async_q);
    memory_byte_write byte_dut(clk, we_a, addr_a, addr_b, byte_en, wdata_a, byte_q);
    memory_true_dual_port dual_dut(clk, we_a, we_b, addr_a, addr_b, wdata_a, wdata_b, dual_a_q, dual_b_q);
`endif

    logic [15:0] async_words [0:3];
    logic [15:0] byte_words [0:3];
    logic [15:0] dual_words [0:3];
    logic [15:0] old_async, old_byte, old_dual_a, old_dual_b;
    logic [15:0] byte_value, dual_a_value, dual_b_value;
    int collisions = 0;
    int distinct_writes = 0;
    int async_moves = 0;
    int mask_cases [0:3];

    task automatic tick;
        #1; clk = 1;
        #1; clk = 0;
    endtask

    initial begin
        for (int word = 0; word < 4; word++) begin
            mask_cases[word] = 0;
            we_a = 1;
            we_b = 0;
            addr_a = 2'(word);
            addr_b = 2'(word);
            byte_en = '1;
            wdata_a = 16'(16'h5280 + 16'(word * 19));
            wdata_b = '0;
            tick();
            async_words[word] = wdata_a;
            byte_words[word] = wdata_a;
            dual_words[word] = wdata_a;
        end
        we_a = 0;
        tick();

        for (int pattern = 0; pattern < 256; pattern++) begin
            old_async = async_q;
            old_byte = byte_q;
            old_dual_a = dual_a_q;
            old_dual_b = dual_b_q;
            we_a = pattern[0];
            we_b = pattern[1];
            addr_a = pattern[3:2];
            addr_b = pattern[5:4];
            byte_en = pattern[7:6];
            wdata_a = 16'(pattern * 397 + 32'h000059da);
            wdata_b = 16'(pattern * 257 + 32'h00002913);
            #1;

            if (async_q !== async_words[addr_b])
                $fatal(1, "asynchronous read address did not take effect at pattern %0d", pattern);
            if (async_q !== old_async) async_moves++;
            if (byte_q !== old_byte || dual_a_q !== old_dual_a || dual_b_q !== old_dual_b)
                $fatal(1, "registered read changed between clock edges at pattern %0d", pattern);

            byte_value = byte_words[addr_b];
            dual_a_value = dual_words[addr_a];
            dual_b_value = dual_words[addr_b];
            tick();
            if (byte_q !== byte_value)
                $fatal(1, "masked write or read-first value disagreed at pattern %0d", pattern);
            if (dual_a_q !== dual_a_value || dual_b_q !== dual_b_value)
                $fatal(1, "dual-port read-first value disagreed at pattern %0d", pattern);

            if (we_a) begin
                async_words[addr_a] = wdata_a;
                mask_cases[byte_en]++;
                case (byte_en)
                    2'b01: byte_words[addr_a][7:0] = wdata_a[7:0];
                    2'b10: byte_words[addr_a][15:8] = wdata_a[15:8];
                    2'b11: byte_words[addr_a] = wdata_a;
                    default: ;
                endcase
                dual_words[addr_a] = wdata_a;
            end
            if (we_b) dual_words[addr_b] = wdata_b;
            if (we_a && we_b && addr_a == addr_b) collisions++;
            if (we_a && we_b && addr_a != addr_b) distinct_writes++;
            if (async_q !== async_words[addr_b])
                $fatal(1, "asynchronous read did not see the post-write word at pattern %0d", pattern);
        end

        for (int word = 0; word < 4; word++) begin
            we_a = 0;
            we_b = 0;
            addr_a = 2'(word);
            addr_b = 2'(word);
            tick();
            if (async_q !== async_words[word] || byte_q !== byte_words[word] ||
                dual_a_q !== dual_words[word] || dual_b_q !== dual_words[word])
                $fatal(1, "final memory contents disagreed at address %0d", word);
            if (mask_cases[word] != 32)
                $fatal(1, "mask %0d was exercised %0d times", word, mask_cases[word]);
        end
        if (collisions != 16 || distinct_writes != 48 || async_moves == 0)
            $fatal(1, "incomplete reference coverage");
        $display("PASS 256 patterns, %0d collisions, %0d distinct writes, %0d asynchronous changes",
                 collisions, distinct_writes, async_moves);
        $finish;
    end
endmodule
`endif
