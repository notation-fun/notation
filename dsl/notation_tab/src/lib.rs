pub use {notation_dsl, notation_model, notation_proto};

pub mod check;
pub mod helper;
pub mod render;
pub mod songbook;

pub mod prelude {
    #[doc(hidden)]
    pub use crate::check::*;
    #[doc(hidden)]
    pub use crate::helper::*;
    #[doc(hidden)]
    pub use crate::render::*;
    #[doc(hidden)]
    pub use crate::songbook::*;
    #[doc(hidden)]
    pub use notation_dsl::prelude::*;
    #[doc(hidden)]
    pub use notation_macro::*;
    #[doc(hidden)]
    pub use notation_proto::prelude::*;
}
