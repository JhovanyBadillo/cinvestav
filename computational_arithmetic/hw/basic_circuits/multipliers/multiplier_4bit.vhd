library IEEE;
use IEEE.STD_LOGIC_1164.ALL;

entity multiplier_4bit is
 Port (
    a, b : in std_logic_vector(3 downto 0);
    r    : out std_logic_vector(7 downto 0)
 );
end multiplier_4bit;

architecture rtl of multiplier_4bit is
    signal a0b0, a0b1, a1b0, a0b2, a1b1, a2b0, a1b2, a2b1,
           a3b0, a0b3, a1b3, a2b2, a3b1, a2b3, a3b2, a3b3,
           partial0, partial10, partial11, partial20, 
           partial21, partial30,
           c0, c11, c22, c10, c20, c21, c30, c31, c32, c40,
           c41, c42, c50, c51 : std_logic;
begin
    a0b0 <= a(0) and b(0);
    a0b1 <= a(0) and b(1);
    a1b0 <= a(1) and b(0);
    a0b2 <= a(0) and b(2);
    a1b1 <= a(1) and b(1);
    a2b0 <= a(2) and b(0);
    a1b2 <= a(1) and b(2);
    a2b1 <= a(2) and b(1);
    a3b0 <= a(3) and b(0);
    a0b3 <= a(0) and b(3);
    a1b3 <= a(1) and b(3);
    a2b2 <= a(2) and b(2);
    a3b1 <= a(3) and b(1);
    a2b3 <= a(2) and b(3);
    a3b2 <= a(3) and b(2);    
    a3b3 <= a(3) and b(3);

    r(0) <= a0b0;

    c0  <= '0';
    c11 <= '0';
    c22 <= '0';

    fa0 : entity work.full_adder_1bit(rtl)
        port map(
            a => a1b0,
            b => a0b1,
            c_in => c0,
            sum => r(1),
            c_out => c10
        );

    fa1 : entity work.full_adder_1bit(rtl)
        port map(
            a => a2b0,
            b => a1b1,
            c_in => c10,
            sum => partial0,
            c_out => c20
        );

    fa2 : entity work.full_adder_1bit(rtl)
        port map(
            a => partial0,
            b => a0b2,
            c_in => c11,
            sum => r(2),
            c_out => c21
        );

    fa3 : entity work.full_adder_1bit(rtl)
        port map(
            a => a3b0,
            b => a2b1,
            c_in => c20,
            sum => partial10,
            c_out => c30
        );

    fa4 : entity work.full_adder_1bit(rtl)
        port map(
            a => partial10,
            b => a1b2,
            c_in => c21,
            sum => partial11,
            c_out => c31
        );

    fa5 : entity work.full_adder_1bit(rtl)
        port map(
            a => partial11,
            b => a0b3,
            c_in => c22,
            sum => r(3),
            c_out => c32
        );

    fa6 : entity work.full_adder_1bit(rtl)
        port map(
            a => a3b1,
            b => a2b2,
            c_in => c30,
            sum => partial20,
            c_out => c40
        );

    fa7 : entity work.full_adder_1bit(rtl)
        port map(
            a => partial20,
            b => a1b3,
            c_in => c31,
            sum => partial21,
            c_out => c41
        );

    fa8 : entity work.full_adder_1bit(rtl)
        port map(
            a => partial21,
            b => '0',
            c_in => c32,
            sum => r(4),
            c_out => c42
        );

    fa9 : entity work.full_adder_1bit(rtl)
        port map(
            a => a3b2,
            b => a2b3,
            c_in => c40,
            sum => partial30,
            c_out => c50
        );

    fa10 : entity work.full_adder_1bit(rtl)
        port map(
            a => partial30,
            b => c41,
            c_in => c42,
            sum => r(5),
            c_out => c51
        );

    fa11 : entity work.full_adder_1bit(rtl)
        port map(
            a => a3b3,
            b => c50,
            c_in => c51,
            sum => r(6),
            c_out => r(7)
        );
end rtl;
