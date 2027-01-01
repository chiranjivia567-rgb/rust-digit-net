//! The knapsack problem: choose the most valuable set of items that a bag can
//! hold. This bag has two limits, on weight and on volume, which makes it hard
//! to say which items are the best use of space.

use crate::rng::Rng;

#[derive(Clone, Copy)]
pub struct Item {
    pub weight: u32,
    pub volume: u32,
    pub value: u32,
}

pub struct Problem {
    pub items: Vec<Item>,
    pub max_weight: u32,
    pub max_volume: u32,
}

/// Which items are in the bag, one entry for each item.
pub type Packing = Vec<bool>;

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct Totals {
    pub weight: u32,
    pub volume: u32,
    pub value: u32,
}

impl Problem {
    /// Random items, and a bag that holds about a third of them. Bigger items
    /// tend to be worth more, so no item is an obvious choice.
    pub fn random(count: usize, rng: &mut Rng) -> Self {
        let items: Vec<Item> = (0..count)
            .map(|_| {
                let weight = 5 + rng.below(36) as u32;
                let volume = 5 + rng.below(36) as u32;
                Item {
                    weight,
                    volume,
                    value: weight + volume + 10 + rng.below(21) as u32,
                }
            })
            .collect();
        Self {
            max_weight: items.iter().map(|i| i.weight).sum::<u32>() / 3,
            max_volume: items.iter().map(|i| i.volume).sum::<u32>() / 3,
            items,
        }
    }

    pub fn totals(&self, packing: &[bool]) -> Totals {
        let mut totals = Totals::default();
        for (item, _) in self
            .items
            .iter()
            .zip(packing)
            .filter(|(_, packed)| **packed)
        {
            totals.weight += item.weight;
            totals.volume += item.volume;
            totals.value += item.value;
        }
        totals
    }

    pub fn fits(&self, totals: &Totals) -> bool {
        totals.weight <= self.max_weight && totals.volume <= self.max_volume
    }

    /// Makes any packing legal and returns its value. Items are taken out at
    /// random until the rest fit, and then any that still fit are put in, also
    /// in a random order. It uses no knowledge of which items are good, so the
    /// search itself has to find that out.
    pub fn repair(&self, packing: &mut [bool], rng: &mut Rng) -> u32 {
        let mut order: Vec<usize> = (0..self.items.len()).collect();
        rng.shuffle(&mut order);
        let mut totals = self.totals(packing);
        for &i in &order {
            if self.fits(&totals) {
                break;
            }
            if packing[i] {
                packing[i] = false;
                totals.weight -= self.items[i].weight;
                totals.volume -= self.items[i].volume;
                totals.value -= self.items[i].value;
            }
        }
        self.fill(packing, totals, &order)
    }

    /// Goes through the items in the given order and adds each one that fits.
    fn fill(&self, packing: &mut [bool], mut totals: Totals, order: &[usize]) -> u32 {
        for &i in order {
            let item = self.items[i];
            let with_item = Totals {
                weight: totals.weight + item.weight,
                volume: totals.volume + item.volume,
                value: totals.value + item.value,
            };
            if !packing[i] && self.fits(&with_item) {
                packing[i] = true;
                totals = with_item;
            }
        }
        totals.value
    }

    /// Takes the items with the most value for the share of the bag they use.
    pub fn greedy(&self) -> u32 {
        let worth = |i: &usize| {
            let item = self.items[*i];
            let space = f64::from(item.weight) / f64::from(self.max_weight)
                + f64::from(item.volume) / f64::from(self.max_volume);
            f64::from(item.value) / space
        };
        let mut order: Vec<usize> = (0..self.items.len()).collect();
        order.sort_by(|a, b| worth(b).total_cmp(&worth(a)));
        self.fill(
            &mut vec![false; self.items.len()],
            Totals::default(),
            &order,
        )
    }

    /// The exact best value, by dynamic programming. The table holds the best
    /// value for every smaller bag, and each item in turn either improves an
    /// entry or leaves it alone.
    ///
    /// This is possible because the limits are small whole numbers. Every extra
    /// limit, or finer unit, multiplies the size of the table, and that is when
    /// a genetic algorithm becomes useful. Here it gives a known right answer.
    pub fn best_possible(&self) -> u32 {
        let across = self.max_volume as usize + 1;
        let mut table = vec![0; (self.max_weight as usize + 1) * across];
        for item in &self.items {
            let (weight, volume) = (item.weight as usize, item.volume as usize);
            // Going from large bags to small ones means that the entry read is
            // always from before this item, so it cannot be packed twice.
            for w in (weight..=self.max_weight as usize).rev() {
                for v in (volume..across).rev() {
                    let with_item = table[(w - weight) * across + v - volume] + item.value;
                    let entry = &mut table[w * across + v];
                    *entry = with_item.max(*entry);
                }
            }
        }
        table[table.len() - 1]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The best value, by trying every possible packing.
    fn try_everything(problem: &Problem) -> u32 {
        let count = problem.items.len();
        (0..1_u32 << count)
            .map(|bits| {
                let packing: Packing = (0..count).map(|i| bits >> i & 1 == 1).collect();
                problem.totals(&packing)
            })
            .filter(|totals| problem.fits(totals))
            .map(|totals| totals.value)
            .max()
            .unwrap()
    }

    #[test]
    fn exact_answer_matches_trying_everything() {
        let mut rng = Rng::new(1);
        for _ in 0..20 {
            let problem = Problem::random(12, &mut rng);
            let best = try_everything(&problem);
            assert_eq!(problem.best_possible(), best);
            assert!(problem.greedy() <= best);
        }
    }

    #[test]
    fn repair_gives_a_full_but_legal_bag() {
        let mut rng = Rng::new(2);
        let problem = Problem::random(40, &mut rng);
        for share in [0.0, 0.3, 1.0] {
            let mut packing: Packing = (0..40).map(|_| rng.uniform() < share).collect();
            let value = problem.repair(&mut packing, &mut rng);
            let totals = problem.totals(&packing);
            assert!(problem.fits(&totals));
            assert_eq!(totals.value, value);
            // Nothing that was left out could still be added.
            for (item, packed) in problem.items.iter().zip(&packing) {
                assert!(
                    *packed
                        || totals.weight + item.weight > problem.max_weight
                        || totals.volume + item.volume > problem.max_volume
                );
            }
        }
    }

    #[test]
    fn repair_keeps_a_packing_that_is_already_full() {
        let mut rng = Rng::new(3);
        let problem = Problem::random(30, &mut rng);
        let mut packing = vec![false; 30];
        problem.repair(&mut packing, &mut rng);
        let before = packing.clone();
        problem.repair(&mut packing, &mut rng);
        assert_eq!(packing, before);
    }
}
