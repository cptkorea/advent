use crate::{AdventError, AdventProblem};

pub struct Day4;

/**
 * --- Day 4: Perilous Pier ---
 * The ever-growing train slowly rolls to a stop near an array of shipping containers
 * at the top secret North Pole port. Although these containers surely hold many useful things,
 * the Elves are specifically looking for a shipment of parabolas.
 *
 * Each line of text in the list represents a single barcode. Barcodes consist of an ordered list
 * of any of six colors: red (r), orange (o), yellow (y), green (g), blue (b), and violet (v).
 *
 * However, none of the barcodes are in good condition, and parts of the barcodes can't be read at all;
 * whenever a color can't be determined, a question mark (?) is given instead.
 */
impl AdventProblem for Day4 {
    type Answer = usize;

    fn run_part_1(&self, lines: Vec<String>) -> Result<Self::Answer, AdventError> {
        let total: usize = lines.iter().map(|line| min_instructions(line)).sum();
        Ok(total)
    }

    fn run_part_2(&self, lines: Vec<String>) -> Result<Self::Answer, AdventError> {
        let concat = lines.join("");
        let total = min_instructions(&concat);
        Ok(total)
    }
}

const UNKNOWN_COLOR: char = '?';

/**
 * Find the minimum number of instructions that can recreate the line
 *
 * Re-using the entire line is guaranteed to reconstruct it so we try to
 * check whether a shorter sequence can construct the full line.
 *
 * Try building a sequence of length k < n by continually adding characters
 * in the line and checking whether the sequence is still valid.
 */
fn min_instructions(line: &str) -> usize {
    let colors: Vec<char> = line.chars().collect();
    let n = colors.len();
    for k in 1..n {
        let mut slot = vec![None; k];
        let mut ok = true;
        for (i, &ch) in colors.iter().enumerate() {
            if ch == UNKNOWN_COLOR {
                continue;
            }
            match slot[i % k] {
                Some(prev) if prev != ch => {
                    ok = false;
                    break;
                }
                None => slot[i % k] = Some(ch),
                _ => {}
            }
        }

        if ok {
            return k;
        }
    }
    n
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn sample_part_1() {
        let cases = [
            ("rgbrgbrgbr", 3),
            ("o??v???y", 5),
            ("??bg?v??", 4),
            ("??b?????", 1),
            (
                "rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r",
                16,
            ),
        ];

        for (barcode, expected) in cases {
            assert_eq!(expected, min_instructions(barcode));
        }
    }
}
