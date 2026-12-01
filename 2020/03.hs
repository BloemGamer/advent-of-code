import Data.Char (isSpace)
import Data.List (break)

main :: IO ()
main = do
    input <- readFile "./2020/txt/03.txt"
    let answer1 = countTrees 0 $ lines input
    let answer2 = countTrees2 1 0 (lines input) * countTrees2 3 0 (lines input) * countTrees2 5 0 (lines input) * countTrees2 7 0 (lines input) * countTreesS2 1 0 (lines input)

    putStrLn $ "1: " ++ show answer1 ++ "\n2: " ++ show answer2

countTrees :: Int -> [String] -> Int
countTrees _ [] = 0
countTrees x (input:xs) = (if cycle input !! x == '#' then 1 else 0) + countTrees (x + 3) xs


countTrees2 :: Int -> Int -> [String] -> Int
countTrees2 _ _ [] = 0
countTrees2 xr x (input:xs) = (if cycle input !! x == '#' then 1 else 0) + countTrees2 xr (x + xr) xs

countTreesS2 :: Int -> Int -> [String] -> Int
countTreesS2 _ _ [] = 0
countTreesS2 xr x [input] = if cycle input !! x == '#' then 1 else 0
countTreesS2 xr x (input:_:xs) = (if cycle input !! x == '#' then 1 else 0) + countTreesS2 xr (x + xr) xs
