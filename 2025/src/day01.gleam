import gleam/int
import gleam/list
import gleam/string
import simplifile

type Direction {
  Left(Int)
  Right(Int)
}

pub fn main() {
  let assert Ok(file) = simplifile.read("../input/2025/01.txt")
  let operations = {
    use line <- list.flat_map(string.split(file, "\n"))
    case string.pop_grapheme(line) {
      Ok(#("L", n)) -> {
        let assert Ok(i) = int.parse(n)
        [Left(i)]
      }
      Ok(#("R", n)) -> {
        let assert Ok(i) = int.parse(n)
        [Right(i)]
      }
      _ -> []
    }
  }
  echo part1(operations)
  echo part2(operations)
}

fn part1(operations) {
  let #(count, _) = {
    use #(count, current), op <- list.fold(operations, #(0, 50))
    let assert Ok(new) = case op {
      Left(n) -> int.modulo(current - n, 100)
      Right(n) -> int.modulo(current + n, 100)
    }
    case new {
      0 -> #(count + 1, new)
      _ -> #(count, new)
    }
  }
  count
}

fn part2(operations) {
  let #(count, _) = {
    use #(count, current), op <- list.fold(operations, #(0, 50))
    let #(full, to, crosszero) = case op {
      Left(n) -> {
        let assert Ok(to) = int.modulo(current - n, 100)
        let assert Ok(full) = int.floor_divide(n, 100)
        #(full, to, to > current && current != 0)
      }
      Right(n) -> {
        let assert Ok(to) = int.modulo(current + n, 100)
        let assert Ok(full) = int.floor_divide(n, 100)
        #(full, to, to < current && to != 0)
      }
    }
    #(count + full + case to == 0 || crosszero {
      True -> 1
      _ -> 0
    }, to)
  }
  count
}
