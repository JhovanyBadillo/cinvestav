library IEEE;
use IEEE.STD_LOGIC_1164.ALL;

entity full_adder_8bit is
 Port (
    a, b  : in std_logic_vector(7 downto 0);
    c_in  : in std_logic;
    sum   : out std_logic_vector(7 downto 0);
    c_out : out std_logic
  );
end full_adder_8bit;

architecture rtl of full_adder_8bit is
    signal c1 : std_logic;
begin
    fa_4bit0 : entity work.full_adder_4bit(rtl)
        port map(
            A     => a(3 downto 0),
            B     => b(3 downto 0),
            c_in  =>  c_in,
            S     => sum(3 downto 0),
            c_out => c1
        );

    fa_4bit1 : entity work.full_adder_4bit(rtl)
        port map(
            A     => a(7 downto 4),
            B     => b(7 downto 4),
            c_in  => c1,
            S     => sum(7 downto 4),
            c_out => c_out
        );
end rtl;
