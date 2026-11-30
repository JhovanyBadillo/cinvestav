library IEEE;
use IEEE.STD_LOGIC_1164.ALL;

entity multiplier_5bit is
 Port ( 
    a, b : in std_logic_vector(4 downto 0);
    r    : out std_logic_vector(9 downto 0)
 );
end multiplier_5bit;

architecture rtl of multiplier_5bit is
    signal x     : std_logic; -- x = A_H * B_H
    signal c     : std_logic_vector(4 downto 0); -- c = A_H * B_L + A_L * B_H
    signal z     : std_logic_vector(7 downto 0); -- z = A_L * B_L
    signal carry : std_logic;
begin
    -- x = A_H * B_H
    x <= a(4) and b(4);

    -- c = A_H * B_L + A_L * B_H
    mux4to1_5bit0 : entity work.mux4to1_5bit(rtl)
        port map(
            A_H => a(4),
            B_H => b(4),
            A_L => a(3 downto 0),
            B_L => b(3 downto 0),
            C => c
        );

    -- z = A_L * B_L
    mul_4bit0 : entity work.multiplier_4bit(rtl)
        port map(
            a => a(3 downto 0),
            b => b(3 downto 0),
            r => z(7 downto 0)
        );
    
    r(3) <= z(3);
    r(2) <= z(2);
    r(1) <= z(1);
    r(0) <= z(0);

    fa_4bit0 : entity work.full_adder_4bit(rtl)
        port map(
            A => c(3 downto 0),
            B => z(7 downto 4),
            c_in => '0',
            S => r(7 downto 4),
            c_out => carry
        );
    
    fa_1bit0 : entity work.full_adder_1bit(rtl)
        port map(
            a => x,
            b => c(4),
            c_in => carry,
            sum => r(8),
            c_out => r(9)
        );
end rtl;
