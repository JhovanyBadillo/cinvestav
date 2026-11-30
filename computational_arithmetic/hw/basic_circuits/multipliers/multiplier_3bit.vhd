library IEEE;
use IEEE.STD_LOGIC_1164.ALL;

entity multiplier_3bit is
  Port (
    a : in std_logic_vector(2 downto 0);
    b : in std_logic_vector(2 downto 0);
    r : out std_logic_vector(5 downto 0)
  );
end multiplier_3bit;

architecture rtl of multiplier_3bit is
  signal a0b0, a0b1, a1b0, a0b2, a1b1, a2b0, a1b2, a2b1, a2b2 : std_logic;
  signal c11, c21, c22, c31, c32 : std_logic;
  signal partial0, partial1 : std_logic;
begin
  a0b0 <= a(0) and b(0);
  a0b1 <= a(0) and b(1);
  a1b0 <= a(1) and b(0);
  a0b2 <= a(0) and b(2);
  a1b1 <= a(1) and b(1);
  a2b0 <= a(2) and b(0);
  a1b2 <= a(1) and b(2);
  a2b1 <= a(2) and b(1);
  a2b2 <= a(2) and b(2);

  r(0) <= a0b0;

  fa_0 : entity work.full_adder_1bit(rtl)
    port map(
      a => a0b1,
      b => a1b0,
      c_in => '0',
      sum => r(1),
      c_out => c11
    );

  fa_1 : entity work.full_adder_1bit(rtl)
    port map(
      a => a2b0,
      b => a1b1,
      c_in => c11,
      sum => partial0,
      c_out => c21
    );

  fa_2 : entity work.full_adder_1bit(rtl)
    port map(
      a => partial0,
      b => a0b2,
      c_in => '0',
      sum => r(2),
      c_out => c22
    );

  fa_3 : entity work.full_adder_1bit(rtl)
    port map(
      a => a2b1,
      b => a1b2,
      c_in => c21,
      sum => partial1,
      c_out => c31
    );

  fa_4 : entity work.full_adder_1bit(rtl)
    port map(
      a => partial1,
      b => '0',
      c_in => c22,
      sum => r(3),
      c_out => c32
    );

  fa_5 : entity work.full_adder_1bit(rtl)
    port map(
      a => a2b2,
      b => c31,
      c_in => c32,
      sum => r(4),
      c_out => r(5)
    );
end rtl;
