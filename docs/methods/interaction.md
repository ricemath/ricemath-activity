# Methods: interaction.rs

## Interaction::new

Builds the interaction table for `n` rows. The tables `a`, `b`, `e` and `f` each hold `n * n` numbers; the temperature form of one entry is `E(t) = a + b/t + e ln t + f t` as used by the model modules. The function checks `n >= 1` and the length and the finiteness of each table, then keeps the slices (no allocation). Else `Error::InvalidInput` with the name of the table.

## Interaction::count

Returns the number `n` of rows that was given to `new`. No calculation and no error.
