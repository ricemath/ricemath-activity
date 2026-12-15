--  Test code: the comparison rule of the Rust and Go replays.
--  A row passes when |y - o| <= k * eps * scale; NaN never passes.

generic
   type Real is digits <>;
package Replay_Support is
   Epsilon : constant Long_Float := 2.0**(1 - Real'Machine_Mantissa);

   function Bound (K, Scale : Long_Float) return Long_Float
   is (K * Epsilon * Scale);
   function Within (Got, Oracle, Limit : Long_Float) return Boolean
   is (abs (Got - Oracle) <= Limit);
   function Row_Passes
     (Got : Real; Oracle, K, Scale : Long_Float) return Boolean
   is (Within (Long_Float (Got), Oracle, Bound (K, Scale)));
end Replay_Support;
