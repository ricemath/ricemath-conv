--  Test code: the replay of the fixture rows of oaconvolve, oacorrelate,
--  convolve_auto and correlate_auto in one float type. Each row passes by
--  its tolerance (elem or norm), or by its error kind and input name.
--  Failed names the first failing row, or is blank. Count is the number of
--  rows replayed.

generic
   type Real is digits <>;
   Eps : Long_Float;
   Tiny : Long_Float;
procedure Part5_Replay
  (Path : String; Count : out Natural; Failed : out String);
