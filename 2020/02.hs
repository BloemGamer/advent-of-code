import Data.Char (isSpace)
import Data.List (break)

main :: IO ()
main = do
    input <- readFile "./2020/txt/02.txt"
    let answer1 = length . filter id . map (checkPass1 . parseLines) $ lines input
    let answer2 = length . filter id . map (checkPass2 . parseLines) $ lines input

    putStrLn $ "1: " ++ show answer1 ++ "\n2: " ++ show answer2

parseLines :: String -> ((Int, Int), Char, String)
parseLines str = do
    let (lo, rest) = break (== '-') str
    let _ : rest2 = rest
    let (hi, rest3) = break (== ' ') rest2
    let _ : char : _ : _ : rest4 = rest3

    ((read lo, read hi), char, rest4)

checkPass1 :: ((Int, Int), Char, String) -> Bool
checkPass1 ((lo, hi), c, str) = let y = length (filter (== c) str) in y >= lo && y <= hi

checkPass2 :: ((Int, Int), Char, String) -> Bool
checkPass2 ((lo, hi), c, str) = (str !! (lo - 1) == c) /= (str !! (hi - 1) == c)
