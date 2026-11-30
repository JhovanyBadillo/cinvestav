library ieee;
use ieee.std_logic_1164.all;

entity multiplier_2bit_tb is
end entity;

architecture sim of multiplier_2bit_tb is
    signal a, b : std_logic_vector(1 downto 0);
    signal r    : std_logic_vector(3 downto 0);
begin
    uut : entity work.multiplier_2bit(rtl)
        port map(
          a => a,
          b => b,
          r => r
        );
    process
    begin
        a <= "11"; b <= "11"; wait for 10 ns;
        a <= "01"; b <= "11"; wait for 10 ns;
        wait;
    end process;
end architecture;