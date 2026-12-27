use fehler::{throw, throws};
use notation_proto::prelude::Syllable;
use proc_macro2::TokenStream;
use quote::{quote, ToTokens};
use syn::parse::{Error, Parse, ParseStream};
use syn::{LitInt, Token};

pub struct SyllableDsl {
    pub syllable: Syllable,
}

mod kw {
    syn::custom_keyword!(b);
}

impl SyllableDsl {
    pub fn new(syllable: Syllable) -> Self {
        Self { syllable }
    }
    #[throws(Error)]
    fn from_natural(syllable: u8, span: proc_macro2::Span) -> Self {
        SyllableDsl::new(match syllable {
            1 => Syllable::Do,
            2 => Syllable::Re,
            3 => Syllable::Mi,
            4 => Syllable::Fa,
            5 => Syllable::So,
            6 => Syllable::La,
            7 => Syllable::Ti,
            _ => throw!(Error::new(span, "Invalid Syllable")),
        })
    }
    #[throws(Error)]
    fn from_sharp(syllable: u8, span: proc_macro2::Span) -> Self {
        SyllableDsl::new(match syllable {
            1 => Syllable::Di,
            2 => Syllable::Ri,
            4 => Syllable::Fi,
            5 => Syllable::Si,
            6 => Syllable::Li,
            _ => throw!(Error::new(span, "Invalid Sharp Syllable")),
        })
    }
    #[throws(Error)]
    fn from_flat(syllable: u8, span: proc_macro2::Span) -> Self {
        SyllableDsl::new(match syllable {
            2 => Syllable::Ra,
            3 => Syllable::Me,
            5 => Syllable::Se,
            6 => Syllable::Le,
            7 => Syllable::Te,
            _ => throw!(Error::new(span, "Invalid Flat Syllable")),
        })
    }
}

impl Parse for SyllableDsl {
    #[throws(Error)]
    fn parse(input: ParseStream) -> Self {
        let lit = input.parse::<LitInt>()?;
        let span = lit.span();
        let syllable: u8 = lit
            .base10_digits()
            .parse()
            .map_err(|err| Error::new(span, err))?;
        match lit.suffix() {
            "b" => Self::from_flat(syllable, span)?,
            "" => {
                if input.peek(Token![#]) {
                    input.parse::<Token![#]>()?;
                    Self::from_sharp(syllable, span)?
                } else if input.peek(kw::b) {
                    input.parse::<kw::b>()?;
                    Self::from_flat(syllable, span)?
                } else {
                    Self::from_natural(syllable, span)?
                }
            }
            other => throw!(Error::new(
                span,
                format!("Invalid Syllable suffix: {}", other)
            )),
        }
    }
}

#[allow(dead_code)]
impl SyllableDsl {
    pub fn peek(input: ParseStream) -> bool {
        input.peek(LitInt) || input.peek(Token![#]) || input.peek(Token![%])
    }
}

impl ToTokens for SyllableDsl {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        let syllable_text = self.syllable.to_text();
        tokens.extend(quote! {
            Syllable::from_text(#syllable_text)
        });
    }
}

impl SyllableDsl {
    pub fn to_proto(&self) -> Syllable {
        self.syllable
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse_syllable(s: &str) -> Result<Syllable, Error> {
        syn::parse_str::<SyllableDsl>(s).map(|d| d.to_proto())
    }

    #[test]
    fn parses_natural_sharp_and_flat_syllables() {
        assert_eq!(parse_syllable("1").unwrap(), Syllable::Do);
        assert_eq!(parse_syllable("7").unwrap(), Syllable::Ti);
        assert_eq!(parse_syllable("1#").unwrap(), Syllable::Di);
        assert_eq!(parse_syllable("4#").unwrap(), Syllable::Fi);
        assert_eq!(parse_syllable("2b").unwrap(), Syllable::Ra);
        assert_eq!(parse_syllable("3b").unwrap(), Syllable::Me);
        assert_eq!(parse_syllable("5b").unwrap(), Syllable::Se);
        assert_eq!(parse_syllable("6b").unwrap(), Syllable::Le);
        assert_eq!(parse_syllable("7b").unwrap(), Syllable::Te);
        // Spaced flat syntax stays supported
        assert_eq!(parse_syllable("7 b").unwrap(), Syllable::Te);
        assert_eq!(parse_syllable("6 b").unwrap(), Syllable::Le);
    }

    #[test]
    fn rejects_invalid_flat_and_suffixes() {
        assert!(parse_syllable("1b").is_err());
        assert!(parse_syllable("4b").is_err());
        assert!(parse_syllable("7x").is_err());
        assert!(parse_syllable("8").is_err());
    }
}
