//! SMILES (Simplified Molecular Input Line Entry System) parser.
//!
//! Converts standard SMILES strings into structured `Molecule` models containing
//! `ParsedAtom`s with bidirectional graph connectivity and fundamental physicochemical metadata.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use super::elements::get_element_info;

/// A parsed atom in a molecule, containing fundamental atomic properties
/// and bidirectional graph connectivity.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ParsedAtom {
    /// Chemical symbol (e.g., "C", "H", "Na").
    pub symbol: String,
    /// Atomic number Z (1..118).
    pub atomic_number: u8,
    /// Count of valence electrons in outermost ground-state shell.
    pub valence: u8,
    /// 0-based indices of neighbor atoms connected via chemical bonds.
    pub connections: Vec<usize>,
    /// Default principal quantum shell (period 1..7).
    pub shell: u8,
    /// Atomic mass in unified atomic mass units (Da).
    pub mass: f32,
    /// Pauling electronegativity value.
    pub electronegativity: f32,
}

/// A parsed chemical molecule representation.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Molecule {
    /// Identifier or display name of the molecule.
    pub name: String,
    /// Canonical or source SMILES string.
    pub smiles: String,
    /// Ordered list of atoms in the parsed molecule.
    pub atoms: Vec<ParsedAtom>,
}

/// Parse a standard SMILES string into a `Molecule` with connected `ParsedAtom`s.
///
/// Supports:
/// - Organic subset (B, C, N, O, P, S, F, Cl, Br, I) and lowercase aromatic atoms (b, c, n, o, p, s)
/// - Bracketed atoms (e.g., `[H]`, `[2H]`, `[14C]`, `[Na+]`, `[Cl-]`, `[Fe+2]`, `[nH]`)
/// - Bonds: single (`-`), double (`=`), triple (`#`), aromatic (`:`), directional (`/`, `\`)
/// - Branching with parentheses `(` and `)`
/// - Ring closures using single digits `1`..`9` and two-digit numbers `%10`..`%99`
/// - Disconnected components `.`
///
/// # Errors
/// Returns a descriptive error message on syntax errors such as unmatched parentheses,
/// unclosed rings, unknown element symbols, or malformed brackets.
pub fn parse_smiles(name: &str, smiles: &str) -> Result<Molecule, String> {
    let s = smiles.trim();
    if s.is_empty() {
        return Err("Empty SMILES string".to_string());
    }

    let chars: Vec<char> = s.chars().collect();
    let mut atoms: Vec<ParsedAtom> = Vec::new();
    let mut current_atom_idx: Option<usize> = None;
    let mut branch_stack: Vec<usize> = Vec::new();
    let mut ring_closures: HashMap<u16, usize> = HashMap::new();
    let mut pending_bond = false;

    let mut i = 0;
    while i < chars.len() {
        let ch = chars[i];

        // 1. Disconnected structure '.'
        if ch == '.' {
            current_atom_idx = None;
            pending_bond = false;
            i += 1;
            continue;
        }

        // 2. Branch open '('
        if ch == '(' {
            let curr = current_atom_idx
                .ok_or_else(|| format!("Branch opens with no preceding atom at position {}", i))?;
            branch_stack.push(curr);
            pending_bond = false;
            i += 1;
            continue;
        }

        // 3. Branch close ')'
        if ch == ')' {
            let parent = branch_stack
                .pop()
                .ok_or_else(|| format!("Unmatched closing parenthesis at position {}", i))?;
            current_atom_idx = Some(parent);
            pending_bond = false;
            i += 1;
            continue;
        }

        // 4. Directional stereochemistry markers / and \ (ignored in 2D topology)
        if ch == '/' || ch == '\\' {
            i += 1;
            continue;
        }

        // 5. Bond symbols -, =, #, :
        if ch == '-' || ch == '=' || ch == '#' || ch == ':' {
            pending_bond = true;
            i += 1;
            continue;
        }

        // 6. Ring closures: digits 1..9 or %10..%99
        if ch.is_ascii_digit() || ch == '%' {
            let ring_num: u16;
            if ch == '%' {
                if i + 2 >= chars.len()
                    || !chars[i + 1].is_ascii_digit()
                    || !chars[i + 2].is_ascii_digit()
                {
                    return Err(format!("Invalid % ring closure syntax at position {}", i));
                }
                let s_num: String = chars[i + 1..=i + 2].iter().collect();
                ring_num = s_num
                    .parse()
                    .map_err(|e: std::num::ParseIntError| e.to_string())?;
                i += 3;
            } else {
                ring_num = (ch as u8 - b'0') as u16;
                i += 1;
            }

            let curr = current_atom_idx
                .ok_or_else(|| format!("Ring closure on no atom at position {}", i))?;

            if let Some(prev) = ring_closures.remove(&ring_num) {
                if prev == curr {
                    return Err(format!(
                        "Ring {} closed on the same atom {} at position {}",
                        ring_num, curr, i
                    ));
                }
                if !atoms[prev].connections.contains(&curr) {
                    atoms[prev].connections.push(curr);
                }
                if !atoms[curr].connections.contains(&prev) {
                    atoms[curr].connections.push(prev);
                }
            } else {
                ring_closures.insert(ring_num, curr);
            }
            pending_bond = false;
            continue;
        }

        // 7. Bracket atom [...] or Organic subset
        let (symbol, mass_number) = if ch == '[' {
            let start = i + 1;
            let close_idx = chars[start..]
                .iter()
                .position(|&c| c == ']')
                .map(|p| start + p)
                .ok_or_else(|| format!("Unclosed bracket atom starting at position {}", i))?;
            let content: String = chars[start..close_idx].iter().collect();
            let parsed = parse_bracket_content(&content, i)?;
            i = close_idx + 1;
            parsed
        } else {
            // Check organic subset: Cl, Br, or single letters B, C, N, O, P, S, F, I, b, c, n, o, p, s
            let two_letter: String = chars[i..std::cmp::min(i + 2, chars.len())].iter().collect();
            if two_letter == "Cl" || two_letter == "Br" {
                i += 2;
                (two_letter, None)
            } else if matches!(ch, 'B' | 'C' | 'N' | 'O' | 'P' | 'S' | 'F' | 'I') {
                i += 1;
                (ch.to_string(), None)
            } else if matches!(ch, 'b' | 'c' | 'n' | 'o' | 'p' | 's') {
                i += 1;
                (ch.to_ascii_uppercase().to_string(), None)
            } else {
                return Err(format!(
                    "Unexpected character '{}' in SMILES at position {}",
                    ch, i
                ));
            }
        };

        let info = get_element_info(&symbol)
            .ok_or_else(|| format!("Unknown chemical element '{}' at position {}", symbol, i))?;

        let mass = mass_number.map(|m| m as f32).unwrap_or(info.atomic_mass);

        let new_atom_idx = atoms.len();
        let mut new_atom = ParsedAtom {
            symbol: info.symbol.to_string(),
            atomic_number: info.atomic_number,
            valence: info.valence_electrons,
            connections: Vec::new(),
            shell: info.default_shell,
            mass,
            electronegativity: info.electronegativity,
        };

        if let Some(prev_idx) = current_atom_idx {
            new_atom.connections.push(prev_idx);
            atoms[prev_idx].connections.push(new_atom_idx);
        }

        atoms.push(new_atom);
        current_atom_idx = Some(new_atom_idx);
        pending_bond = false;
    }

    if pending_bond {
        return Err("Trailing bond in SMILES string".to_string());
    }

    if !branch_stack.is_empty() {
        return Err("Unclosed branch in SMILES".to_string());
    }

    if !ring_closures.is_empty() {
        let mut unclosed: Vec<u16> = ring_closures.keys().copied().collect();
        unclosed.sort_unstable();
        return Err(format!("Unclosed ring(s): {:?}", unclosed));
    }

    if atoms.is_empty() {
        return Err("No atoms found in SMILES string".to_string());
    }

    Ok(Molecule {
        name: name.to_string(),
        smiles: s.to_string(),
        atoms,
    })
}

/// Parse the inside of a bracket atom e.g. `14C`, `56Fe`, `2H`, `Na+`, `Cl-`, `O-`, `NH4+`, `C@@H`, `nH`.
fn parse_bracket_content(content: &str, pos: usize) -> Result<(String, Option<u16>), String> {
    if content.is_empty() {
        return Err(format!("Empty bracket atom at position {}", pos));
    }

    // Strip stereochemistry markers (@, @@, etc.)
    let cleaned: String = content.chars().filter(|&c| c != '@').collect();
    if cleaned.is_empty() {
        return Err(format!(
            "Empty bracket atom content after stripping stereochemistry at position {}",
            pos
        ));
    }

    let mut chars = cleaned.chars().peekable();

    // 1. Optional mass number / isotope (leading digits)
    let mut mass_digits = String::new();
    while let Some(&c) = chars.peek() {
        if c.is_ascii_digit() {
            mass_digits.push(c);
            chars.next();
        } else {
            break;
        }
    }
    let mass_number: Option<u16> = if !mass_digits.is_empty() {
        Some(
            mass_digits
                .parse::<u16>()
                .map_err(|e| format!("Invalid isotope number in bracket: {}", e))?,
        )
    } else {
        None
    };

    // 2. Element symbol
    let first = chars
        .next()
        .ok_or_else(|| format!("Missing element symbol in bracket at position {}", pos))?;
    if !first.is_ascii_alphabetic() {
        return Err(format!(
            "Invalid element symbol character in bracket: '{}' at position {}",
            first, pos
        ));
    }

    let mut symbol = String::new();
    symbol.push(first);

    // If first is uppercase and next is lowercase, check if candidate is a known 2-letter element
    if first.is_ascii_uppercase() {
        if let Some(&next_c) = chars.peek() {
            if next_c.is_ascii_lowercase() {
                let candidate = format!("{}{}", first, next_c);
                if get_element_info(&candidate).is_some() {
                    symbol.push(next_c);
                    chars.next();
                }
            }
        }
    }

    // Capitalize if lowercase aromatic symbol (e.g. 'n' in [nH])
    let normalized_symbol = if symbol.len() == 1 {
        symbol.to_ascii_uppercase()
    } else {
        symbol
    };

    // Verify symbol exists in element table
    if get_element_info(&normalized_symbol).is_none() {
        return Err(format!(
            "Unknown element symbol '{}' in bracket at position {}",
            normalized_symbol, pos
        ));
    }

    // Remaining characters: can be H, H count, charge (+, -, +2, 2+, etc.)
    while let Some(&c) = chars.peek() {
        if c == 'H' || c == 'h' || c.is_ascii_digit() || c == '+' || c == '-' {
            chars.next();
        } else {
            return Err(format!(
                "Invalid character '{}' in bracket atom at position {}",
                c, pos
            ));
        }
    }

    Ok((normalized_symbol, mass_number))
}
