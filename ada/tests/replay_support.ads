--  Test code: the comparison rule of the Rust and Go replays.
--  A row passes when |y - o| <= k * eps * scale; NaN never passes.

generic
   type Real is digits <>;
package Replay_Support is
   Epsilon : constant Long_Float := 2.0**(1 - Real'Machine_Mantissa);

   --  The bound of one row: k * eps * scale (a scale of 0 gives exactly o).
   function Bound (K, Scale : Long_Float) return Long_Float;
   function Within (Got, Oracle, Limit : Long_Float) return Boolean;
   function Row_Passes
     (Got : Real; Oracle, K, Scale : Long_Float) return Boolean;
end Replay_Support;
