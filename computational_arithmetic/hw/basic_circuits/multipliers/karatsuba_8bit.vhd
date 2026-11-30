library IEEE;
use IEEE.STD_LOGIC_1164.ALL;
use IEEE.NUMERIC_STD.ALL;

entity karatsuba_8bit is
 Port ( 
    x, y : in std_logic_vector(7 downto 0);
    r    : out std_logic_vector(15 downto 0)
 );
end karatsuba_8bit;

architecture rtl of karatsuba_8bit is
    signal x0, y0, x1, y1 : std_logic_vector(3 downto 0);
    signal z0, z2         : std_logic_vector(7 downto 0);
    signal sx, sy         : std_logic_vector(4 downto 0);
    signal sxy, z1        : std_logic_vector(9 downto 0);
    signal sz             : std_logic_vector(8 downto 0);
    signal carry0         : std_logic;
    signal carry1         : std_logic;
    signal carry_out      : std_logic;
begin
    x0 <= x(3 downto 0);
    y0 <= y(3 downto 0);

    x1 <= x(7 downto 4);
    y1 <= y(7 downto 4);

    -- z0 = x0 * y0
    mul_4bit0 : entity work.multiplier_4bit(rtl)
        port map(
            a => x0,
            b => y0,
            r => z0
        );

    -- z2 = x1 * y1
    mul_4bit1 : entity work.multiplier_4bit(rtl)
        port map(
            a => x1,
            b => y1,
            r => z2
        );
    
    -- sx = x0 + x1
    fa_4bit0 : entity work.full_adder_4bit(rtl)
        port map(
            A     => x0,
            B     => x1,
            c_in  => '0',
            S     => sx(3 downto 0),
            c_out => sx(4)
        );

    -- sy = y0 + y1
    fa_4bit1 : entity work.full_adder_4bit(rtl)
        port map(
            A     => y0,
            B     => y1,
            c_in  => '0',
            S     => sy(3 downto 0),
            c_out => sy(4)
        );
    
    -- sxy = sx * sy
    mul_5bit0 : entity work.multiplier_5bit(rtl)
        port map(
            a => sx,
            b => sy,
            r => sxy
        );

    -- sz = z2 + z0
    fa_8bit0 : entity work.full_adder_8bit(rtl)
        port map(
            a     => z2,
            b     => z0,
            c_in  => '0',
            sum   => sz(7 downto 0),
            c_out => sz(8)
        );
    
    -- z1 = sxy - sz
    z1 <= std_logic_vector(unsigned(sxy) - unsigned('0' & sz));

    r(0) <= z0(0);
    r(1) <= z0(1);
    r(2) <= z0(2);
    r(3) <= z0(3);

    -- r(7 downto 4)
    fa_4bit2 : entity work.full_adder_4bit(rtl)
        port map(
            A     => z1(3 downto 0),
            B     => z0(7 downto 4),
            c_in  => '0',
            S     => r(7 downto 4),
            c_out => carry0
        );

    -- r(11 downto 8)
    fa_4bit3 : entity work.full_adder_4bit(rtl)
        port map(
            A     => z2(3 downto 0),
            B     => z1(7 downto 4),
            c_in  => carry0,
            S     => r(11 downto 8),
            c_out => carry1
        );

    -- r(15 downto 12)
    fa_4bit4 : entity work.full_adder_4bit(rtl)
        port map(
            A     => z2(7 downto 4),
            B     => "00" & z1(9 downto 8),
            c_in  => carry1,
            S     => r(15 downto 12),
            c_out => carry_out
        );
end rtl;
