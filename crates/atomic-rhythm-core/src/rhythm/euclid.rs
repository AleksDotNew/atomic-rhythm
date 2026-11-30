//! Euclidean rhythm generator based on Bjorklund's algorithm.
//!
//! Evenly distributes active pulses across a fixed step grid,
//! supporting circular phase rotations.

/// Generate a Euclidean rhythm of `hits` pulses over `steps` grid units,
/// circularly shifted right by `rotation` steps.
///
/// # Arguments
/// - `hits`: Number of active pulses (notes) to distribute.
/// - `steps`: Total sequence length in steps (e.g., 8, 16).
/// - `rotation`: Circular right-shift offset (phase offset).
///
/// # Returns
/// A vector of `bool` where `true` represents an active hit and `false` represents a rest.
pub fn generate_euclidean(hits: usize, steps: usize, rotation: usize) -> Vec<bool> {
    if steps == 0 {
        return Vec::new();
    }
    if hits == 0 {
        return vec![false; steps];
    }
    if hits >= steps {
        return vec![true; steps];
    }

    let mut sequences: Vec<Vec<bool>> = (0..hits).map(|_| vec![true]).collect();
    let mut remainders: Vec<Vec<bool>> = (0..(steps - hits)).map(|_| vec![false]).collect();

    while remainders.len() > 1 {
        let min_len = sequences.len().min(remainders.len());
        let mut new_seq = Vec::with_capacity(min_len);
        for i in 0..min_len {
            let mut combined = sequences[i].clone();
            combined.extend(&remainders[i]);
            new_seq.push(combined);
        }

        if sequences.len() > min_len {
            remainders = sequences[min_len..].to_vec();
        } else {
            remainders = remainders[min_len..].to_vec();
        }
        sequences = new_seq;
    }

    let mut pattern = Vec::with_capacity(steps);
    for seq in sequences {
        pattern.extend(seq);
    }
    for rem in remainders {
        pattern.extend(rem);
    }

    let norm_rot = rotation % steps;
    if norm_rot > 0 {
        pattern.rotate_right(norm_rot);
    }

    pattern
}
