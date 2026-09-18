import Data.Char (isSpace)
main :: IO ()
main = do
    input <- map read . lines <$> readFile "2020/txt/01.txt" :: IO [Int]
    print [a * b
            | (i, a) <- zip [0..] input
            , (j, b) <- zip [0..] input
            , j < i
            , a + b == 2020
            ]
    print [a * b * c
            | (i, a) <- zip [0..] input
            , (j, b) <- zip [0..] input
            , (k, c) <- zip [0..] input
            , j < i && i < k
            , a + b + c == 2020
            ]
