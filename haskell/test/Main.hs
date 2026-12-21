import GammonDistance
main :: IO ()
main = if map distance ["8/5 6/5","24/18*","1/2","25/2","bar/22","8/5/3","","6/5**"]
          == [Just 4,Just 6,Nothing,Nothing,Nothing,Nothing,Nothing,Nothing]
       then pure () else fail "distance mismatch"
