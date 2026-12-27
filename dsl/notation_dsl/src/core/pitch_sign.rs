use fehler::throws;

use notation_proto::prelude::{PitchSign, Semitones};
use syn::parse::{Error, Parse, ParseStream};
use syn::Token;

pub struct PitchSignDsl {
    pub sign: PitchSign,
}

mod kw {
    syn::custom_keyword!(b);
}

impl Parse for PitchSignDsl {
    #[throws(Error)]
    fn parse(input: ParseStream) -> Self {
        let mut semitones: i8 = 0;
        for _ in 0..2 {
            if input.peek(Token![#]) {
                input.parse::<Token![#]>()?;
                semitones += 1;
            } else if input.peek(kw::b) {
                input.parse::<kw::b>()?;
                semitones -= 1;
            }
        }
        let sign = PitchSign::from(Semitones(semitones));
        PitchSignDsl { sign }
    }
}

impl PitchSignDsl {
    pub fn peek(input: ParseStream) -> bool {
        input.peek(Token![#]) || input.peek(Token![%])
    }
    pub fn semitones(&self) -> i8 {
        match self.sign {
            PitchSign::DoubleFlat => -2,
            PitchSign::Flat => -1,
            PitchSign::Natural => 0,
            PitchSign::Sharp => 1,
            PitchSign::DoubleSharp => 2,
        }
    }
}
