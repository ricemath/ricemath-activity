package body Replay_Support is
   function Bound (K, Scale : Long_Float) return Long_Float
   is (K * Epsilon * Scale);

   function Within (Got, Oracle, Limit : Long_Float) return Boolean
   is (abs (Got - Oracle) <= Limit);

   function Row_Passes
     (Got : Real; Oracle, K, Scale : Long_Float) return Boolean
   is (Within (Long_Float (Got), Oracle, Bound (K, Scale)));
end Replay_Support;
