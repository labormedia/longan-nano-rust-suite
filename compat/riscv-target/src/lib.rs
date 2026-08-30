//! Dependency-free compatibility implementation of the `riscv-target 0.1`
//! API used by `riscv 0.6/0.7` and `riscv-rt 0.8` build scripts.
//!
//! It deliberately implements target-string manipulation only. The firmware
//! and runtime crates use `from_target_str`, `retain_extensions`, and
//! `to_string` to select prebuilt assembly archives.

use std::collections::HashSet;
use std::fmt;

const EXTENSION_ORDER: &str = "eimafdqlcbjtpvn";

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Target {
    pub bits: u32,
    pub base_extension: char,
    pub extensions: HashSet<char>,
    pub suffix: String,
    pub vendor_os: String,
}

impl Target {
    pub fn from_target_str(target: &str) -> Self {
        let after_prefix = target
            .strip_prefix("riscv")
            .expect("RISC-V target must start with `riscv`");
        let digit_count = after_prefix.bytes().take_while(u8::is_ascii_digit).count();
        assert!(digit_count > 0, "RISC-V target is missing its bit width");
        let bits = after_prefix[..digit_count]
            .parse()
            .expect("invalid RISC-V target bit width");

        let after_bits = &after_prefix[digit_count..];
        let dash = after_bits
            .find('-')
            .expect("RISC-V target is missing vendor/OS fields");
        let architecture = &after_bits[..dash];
        let vendor_os = after_bits[dash + 1..].to_owned();
        assert!(
            !vendor_os.is_empty(),
            "RISC-V target has an empty vendor/OS"
        );

        let extension_count = architecture
            .bytes()
            .take_while(u8::is_ascii_lowercase)
            .count();
        assert!(extension_count > 0, "RISC-V target has no ISA extensions");
        let mut extensions: HashSet<char> = architecture[..extension_count].chars().collect();
        let suffix = architecture[extension_count..].to_owned();

        if extensions.remove(&'g') {
            extensions.extend("imafd".chars());
        }
        let base_extension = if extensions.remove(&'i') {
            'i'
        } else {
            extensions.remove(&'e');
            'e'
        };

        Self {
            bits,
            base_extension,
            extensions,
            suffix,
            vendor_os,
        }
    }

    fn is_g_extension(extension: char) -> bool {
        matches!(extension, 'm' | 'a' | 'f' | 'd')
    }

    pub fn retain_extensions(&mut self, allowed: &str) {
        let allow_g = allowed.contains('g');
        self.extensions.retain(|extension| {
            (allow_g && Self::is_g_extension(*extension)) || allowed.contains(*extension)
        });
    }

    pub fn remove_extensions(&mut self, removed: &str) {
        for extension in removed.chars() {
            match extension {
                'e' => {}
                'i' => self.base_extension = 'e',
                'g' => self.remove_extensions("imafd"),
                other => {
                    self.extensions.remove(&other);
                }
            }
        }
    }

    pub fn add_extensions(&mut self, added: &str) {
        for extension in added.to_ascii_lowercase().chars() {
            match extension {
                'e' => {}
                'i' => self.base_extension = 'i',
                'g' => self.add_extensions("imafd"),
                other => {
                    self.extensions.insert(other);
                }
            }
        }
    }

    pub fn has_extension(&self, extension: char) -> bool {
        match extension.to_ascii_lowercase() {
            'e' => true,
            'i' => self.base_extension == 'i',
            'g' => {
                self.base_extension == 'i'
                    && "mafd".chars().all(|item| self.extensions.contains(&item))
            }
            other => self.extensions.contains(&other),
        }
    }
}

impl fmt::Display for Target {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut unknown: Vec<char> = self
            .extensions
            .iter()
            .copied()
            .filter(|extension| !EXTENSION_ORDER.contains(*extension))
            .collect();
        unknown.sort_unstable();

        let use_g = self.has_extension('g');
        let base = if use_g { 'g' } else { self.base_extension };
        let known: String = EXTENSION_ORDER
            .chars()
            .filter(|extension| {
                !(use_g && Self::is_g_extension(*extension)) && self.extensions.contains(extension)
            })
            .collect();

        write!(
            formatter,
            "riscv{}{}{}{}{}-{}",
            self.bits,
            base,
            known,
            unknown.into_iter().collect::<String>(),
            self.suffix,
            self.vendor_os
        )
    }
}

#[cfg(test)]
mod tests {
    use super::Target;

    #[test]
    fn parses_and_canonicalizes_the_suite_target() {
        let target = Target::from_target_str("riscv32ami-unknown-none-elf");
        assert_eq!(target.bits, 32);
        assert_eq!(target.base_extension, 'i');
        assert_eq!(target.to_string(), "riscv32ima-unknown-none-elf");
    }

    #[test]
    fn retains_the_runtime_archive_extensions() {
        let mut target = Target::from_target_str("riscv32imac-unknown-none-elf");
        target.retain_extensions("imfdc");
        assert_eq!(target.to_string(), "riscv32imc-unknown-none-elf");

        target.retain_extensions("ic");
        assert_eq!(target.to_string(), "riscv32ic-unknown-none-elf");
    }

    #[test]
    fn expands_and_recombines_g() {
        let target = Target::from_target_str("riscv64gc-unknown-none-elf");
        assert!(target.has_extension('g'));
        assert_eq!(target.to_string(), "riscv64gc-unknown-none-elf");
    }

    #[test]
    fn preserves_architecture_suffixes() {
        let target = Target::from_target_str("riscv32imac_zicsr-unknown-none-elf");
        assert_eq!(target.suffix, "_zicsr");
        assert_eq!(target.to_string(), "riscv32imac_zicsr-unknown-none-elf");
    }

    #[test]
    fn preserves_legacy_add_remove_and_unknown_extension_behavior() {
        let target = Target::from_target_str("riscv32jimzaxc-unknown-none-elf");
        assert_eq!(target.to_string(), "riscv32imacjxz-unknown-none-elf");

        let mut target = Target::from_target_str("riscv32emacj-unknown-none-elf");
        target.remove_extensions("g");
        assert_eq!(target.to_string(), "riscv32ecj-unknown-none-elf");
        target.add_extensions("g");
        assert_eq!(target.to_string(), "riscv32gcj-unknown-none-elf");

        target.remove_extensions("i");
        assert_eq!(target.base_extension, 'e');
    }
}
