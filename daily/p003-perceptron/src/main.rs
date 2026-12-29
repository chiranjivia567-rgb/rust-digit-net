//! A perceptron is a single artificial neuron. It can learn AND, OR and NAND,
//! but not XOR, because no straight line separates XOR's outputs. Joining
//! three perceptrons together solves it, which is the idea behind neural
//! networks.

const INPUTS: [[f64; 2]; 4] = [[0.0, 0.0], [0.0, 1.0], [1.0, 0.0], [1.0, 1.0]];

const AND: [bool; 4] = [false, false, false, true];
const OR: [bool; 4] = [false, true, true, true];
const NAND: [bool; 4] = [true, true, true, false];
const XOR: [bool; 4] = [false, true, true, false];

#[derive(Debug, Default)]
struct Perceptron {
    weights: [f64; 2],
    bias: f64,
}

impl Perceptron {
    /// Fires when the weighted sum of its inputs is above zero.
    fn fires(&self, input: [f64; 2]) -> bool {
        self.weights[0] * input[0] + self.weights[1] * input[1] + self.bias > 0.0
    }

    /// Trains until every answer is right. Returns the number of passes over
    /// the data, or `None` if it still makes mistakes after `max_passes`.
    fn train(&mut self, targets: &[bool; 4], max_passes: usize) -> Option<usize> {
        for pass in 1..=max_passes {
            let mut mistakes = 0;
            for (input, &target) in INPUTS.iter().zip(targets) {
                let error = f64::from(target) - f64::from(self.fires(*input));
                if error != 0.0 {
                    mistakes += 1;
                    self.weights[0] += error * input[0];
                    self.weights[1] += error * input[1];
                    self.bias += error;
                }
            }
            if mistakes == 0 {
                return Some(pass);
            }
        }
        None
    }

    fn learned(targets: &[bool; 4]) -> Option<Self> {
        let mut neuron = Self::default();
        neuron.train(targets, 100).map(|_| neuron)
    }
}

/// XOR built from three neurons: (a OR b) AND (a NAND b).
struct XorNetwork {
    or: Perceptron,
    nand: Perceptron,
    and: Perceptron,
}

impl XorNetwork {
    fn new() -> Option<Self> {
        Some(Self {
            or: Perceptron::learned(&OR)?,
            nand: Perceptron::learned(&NAND)?,
            and: Perceptron::learned(&AND)?,
        })
    }

    fn fires(&self, input: [f64; 2]) -> bool {
        let hidden = [self.or.fires(input), self.nand.fires(input)];
        self.and.fires(hidden.map(f64::from))
    }
}

fn main() {
    println!("One neuron:");
    for (name, targets) in [("AND", AND), ("OR", OR), ("NAND", NAND), ("XOR", XOR)] {
        let mut neuron = Perceptron::default();
        match neuron.train(&targets, 100) {
            Some(passes) => println!(
                "  {name:<4} learned in {passes} passes (weights {:?}, bias {})",
                neuron.weights, neuron.bias
            ),
            None => println!("  {name:<4} not learned after 100 passes"),
        }
    }

    println!("\nThree neurons joined together on XOR:");
    let network = XorNetwork::new().expect("OR, NAND and AND can all be learned");
    for (input, target) in INPUTS.iter().zip(XOR) {
        println!(
            "  {} XOR {} = {} (expected {})",
            input[0],
            input[1],
            u8::from(network.fires(*input)),
            u8::from(target)
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn learns_every_separable_gate() {
        for targets in [AND, OR, NAND] {
            let neuron = Perceptron::learned(&targets).expect("should be learned");
            assert_eq!(INPUTS.map(|input| neuron.fires(input)), targets);
        }
    }

    #[test]
    fn one_neuron_cannot_learn_xor() {
        assert!(Perceptron::default().train(&XOR, 10_000).is_none());
    }

    #[test]
    fn three_neurons_solve_xor() {
        let network = XorNetwork::new().expect("gates should be learned");
        assert_eq!(INPUTS.map(|input| network.fires(input)), XOR);
    }
}
