library IEEE;
use IEEE.STD_LOGIC_1164.ALL;

entity full_adder_16bit is
 Port (
    a, b  : in std_logic_vector(15 downto 0);
    c_in  : in std_logic;
    sum   : out std_logic_vector(15 downto 0);
    c_out : out std_logic
  );
end full_adder_16bit;

architecture rtl of full_adder_16bit is
    signal c0, c1, c2, c3 : std_logic;
begin
    fa_4bit0 : entity work.full_adder_4bit(rtl)
        port map(
            A => a(3 downto 0),
            B => b(3 downto 0),
            c_in => c_in,
            S => sum(3 downto 0),
            c_out => c1
        );

    fa_4bit1 : entity work.full_adder_4bit(rtl)
        port map(
            A => a(7 downto 4),
            B => b(7 downto 4),
            c_in => c1,
            S => sum(7 downto 4),
            c_out => c2
        );

    fa_4bit2 : entity work.full_adder_4bit(rtl)
        port map(
            A => a(11 downto 8),
            B => b(11 downto 8),
            c_in => c2,
            S => sum(11 downto 8),
            c_out => c3
        );

    fa_4bit3 : entity work.full_adder_4bit(rtl)
        port map(
            A => a(15 downto 12),
            B => b(15 downto 12),
            c_in => c3,
            S => sum(15 downto 12),
            c_out => c_out
        );
end rtl;
