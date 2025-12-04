import gleam/int
import gleam/list
import gleam/string
import simplifile

pub type Range {
  Start(len: Int, start: Int)
  Full(len: Int)
  End(len: Int, end: Int)
  Range(
    len: Int,
    start: Int,
    end: Int,
  )
}

pub fn main() {
  let assert Ok(file) = simplifile.read("../input/2025/02.txt")
  // let assert Ok(file) = simplifile.read("../input/2025/02_test.txt")
  let ranges = {
    // use range <- list.map(string.split(file, ","))
    use range <- list.flat_map(string.split(file, ","))
    // echo range
    case string.split_once(range, on: "-") {
      Ok(#(s, e)) -> {
        let assert Ok(start) = int.parse(s)
        let assert Ok(end) = int.parse(e)
        let s_l = string.length(s)
        let e_l = string.length(e)
        echo #("len:", #(s_l, e_l), "delta:", end - start)
        case e_l - s_l {
          0 -> [Range(len: s_l, start:, end:)]
          1 -> [
            Start( len: s_l, start:),
            End( len: e_l, end:),
          ]
          _ -> list.flatten([[Start(len: s_l, start:)], list.map(list.range(s_l + 1, e_l - 1), fn(len) { Full(len:) }), [End(len: e_l, end:)]])
        }
        // case e_l - s_l {
        //   0 -> [Range(len: s_l, start:, end:)]
        //   1 -> {
        //     let assert Ok(nines) = string.repeat("9", s_l) |> int.parse()
        //     [
        //       Range( len: s_l, start:, end: nines),
        //       Range( len: e_l, start: nines + 1, end:),
        //     ]
        //   }
        //   _ -> {
        //     let assert Ok(start_nines) = string.repeat("9", s_l) |> int.parse()
        //     let #(ranges, _) = {
        //       use #(ranges, nines), len <- list.fold(list.range(s_l + 1, e_l), #(
        //         [Range(len: s_l, start:, end: start_nines)],
        //         start_nines
        //       ))
        //       #(
        //         [Range(len:, start: nines + 1, end: nines * 10 + 9), ..ranges],
        //         nines * 10 + 9
        //       )
        //     }
        //     ranges
        //   }
        // }
      }
      _ -> []
    }
  }
  echo list.length(ranges)
  echo part1(ranges)
  // echo part2(ranges)
}

fn part1(ranges: List(Range)) {
  use sum, range <- list.fold(ranges, 0)
  case range.len % 2 {
    0 -> {
      // let delta = Nil
      // let #(a, b) = 
      sum + 1
    }
    _ -> sum
  }
  // use sum, #(start, end) <- list.fold(ranges, 0)
  // let s_s = int.to_string(start)
  // let e_s = int.to_string(end)
  // let s_l = string.length(s_s)
  // let e_l = string.length(e_s)
  // case s_l == e_l {
  //   True -> {}
  //   _ -> {

  //   }
  // }
}

// fn part2(ranges) {
// }
