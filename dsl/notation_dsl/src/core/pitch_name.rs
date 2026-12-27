use fehler::{throw, throws};

use notation_proto::prelude::PitchName;
use syn::parse::{Error, Parse, ParseStream};
use syn::{Ident, LitInt};

pub struct PitchNameDsl {
    pub name: PitchName,
    pub from_syllable: bool,
    pub suffix_semitones: i8,
}

fn parse_letter_ident(s: &str) -> Option<(PitchName, i8)> {
    let mut chars = s.chars();
    let name = match chars.next()? {
        'C' => PitchName::C,
        'D' => PitchName::D,
        'E' => PitchName::E,
        'F' => PitchName::F,
        'G' => PitchName::G,
        'A' => PitchName::A,
        'B' => PitchName::B,
        _ => return None,
    };
    let semitones = match chars.as_str() {
        "" => 0,
        "b" => -1,
        "bb" => -2,
        _ => return None,
    };
    Some((name, semitones))
}

impl Parse for PitchNameDsl {
    #[throws(Error)]
    fn parse(input: ParseStream) -> Self {
        if input.peek(LitInt) {
            let lit = input.parse::<LitInt>()?;
            let span = lit.span();
            let num: u8 = lit
                .base10_digits()
                .parse()
                .map_err(|err| Error::new(span, err))?;
            let name = match num {
                1 => PitchName::C,
                2 => PitchName::D,
                3 => PitchName::E,
                4 => PitchName::F,
                5 => PitchName::G,
                6 => PitchName::A,
                7 => PitchName::B,
                _ => throw!(Error::new(span, "Invalid Pitch Name")),
            };
            let suffix_semitones = match lit.suffix() {
                "" => 0,
                "b" => -1,
                "bb" => -2,
                other => throw!(Error::new(
                    span,
                    format!("Invalid Pitch suffix: {}", other)
                )),
            };
            PitchNameDsl {
                name,
                from_syllable: true,
                suffix_semitones,
            }
        } else if input.peek(Ident) {
            let ident = input.parse::<Ident>()?;
            let span = ident.span();
            let (name, suffix_semitones) = parse_letter_ident(&ident.to_string())
                .ok_or_else(|| Error::new(span, "Invalid Pitch Name"))?;
            PitchNameDsl {
                name,
                from_syllable: false,
                suffix_semitones,
            }
        } else {
            throw!(Error::new(input.span(), "Invalid Pitch Name"));
        }
    }
}

impl PitchNameDsl {
    pub fn peek(input: ParseStream) -> bool {
        if input.peek(LitInt) {
            return true;
        }
        if input.peek(Ident) {
            if let Ok(ident) = input.fork().parse::<Ident>() {
                return parse_letter_ident(&ident.to_string()).is_some();
            }
        }
        false
    }
}
