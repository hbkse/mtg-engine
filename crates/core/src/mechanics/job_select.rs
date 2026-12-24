//! Job select (keyword ability 702.182): "When this Equipment enters,
//! create a 1/1 colorless Hero creature token, then attach this Equipment
//! to it." A triggered ability (702.182a) built from existing primitives:
//! the token creation, then `Effect::Attach` of the Equipment to the token
//! just created.

use crate::ability::Ability;
use crate::card::OracleId;
use crate::effect::{Effect, Objects};
use crate::registry;

/// The Hero token's oracle id (`cards::token_ids::HERO_1_1_COLORLESS`; the
/// test suite checks they agree). Its definition is with the other tokens,
/// in the cards crate.
pub const HERO: OracleId = OracleId::from_static("fcf819ef-28e4-46be-a28d-5865ff90e15a");

impl Ability {
    /// Job select (rule 702.182a). Its text is the keyword alone: some
    /// cards print it without reminder text.
    pub fn job_select() -> Ability {
        Ability::when_enters(Effect::seq(vec![
            Effect::create_tokens(
                registry::token(&HERO).expect("the Hero token (a compiled token)"),
                1,
            )
            .named("created"),
            Effect::Attach {
                what: Objects::This,
                to: Objects::named("created"),
            },
        ]))
        .with_text("Job select")
    }
}
