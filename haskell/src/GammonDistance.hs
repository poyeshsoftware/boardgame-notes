-- | Count numeric steps in simplified backgammon notation.
module GammonDistance (distance) where

-- | Sum descending steps, for example "8/5 6/5". Reject unsupported notation.
distance :: String -> Maybe Integer
distance s = case words s of
  [] -> Nothing
  moves -> sum <$> traverse step moves
  where
    point x = lookup x [(show n,n) | n <- [1..24]]
    step move = do
      let (a,rest) = break (=='/') move
      ('/':b) <- pure rest
      start <- point a
      end <- point (case reverse b of
        '*':xs -> reverse xs
        _ -> b)
      if start > end then Just (start - end) else Nothing
