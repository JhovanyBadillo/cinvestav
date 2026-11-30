library ieee;
use ieee.std_logic_1164.all;

entity multiplier_2bit is
  port (
    a : in std_logic_vector(1 downto 0);
    b : in std_logic_vector(1 downto 0);
    r : out std_logic_vector(3 downto 0)
  );
end entity;

architecture rtl of multiplier_2bit is
  signal partial0, partial1, partial2, partial3 : std_logic;
  signal c : std_logic;
begin
  partial3 <= a(1) and b(1);
  partial2 <= a(1) and b(0);
  partial1 <= a(0) and b(1);
  partial0 <= a(0) and b(0);
  
  r(0) <= partial0;
  
  fa_unit0 : entity work.full_adder_1bit(rtl)
    port map(
      a => partial1,
      b => partial2,
      c_in => '0',
      sum => r(1),
      c_out => c
    );
  fa_unit1 : entity work.full_adder_1bit(rtl)
   port map(
    a => partial3,
    b => '0',
    c_in => c,
    sum => r(2),
    c_out => r(3)
   );
end architecture;