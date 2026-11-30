library ieee;
use ieee.std_logic_1164.all;

entity multiplier_3bit_tb is
end entity;

architecture sim of multiplier_3bit_tb is
    signal a, b : std_logic_vector(2 downto 0);
    signal r    : std_logic_vector(5 downto 0);
begin
    uut : entity work.multiplier_3bit(rtl)
        port map(
          a => a,
          b => b,
          r => r
        );
    process
    begin
        a <= "110"; b <= "101"; wait for 10 ns;
        a <= "011"; b <= "111"; wait for 10 ns;
        wait;
    end process;
end architecture;