//! For Mirrodin! (rule 702.163): a triggered ability of an Equipment,
//! built from `Ability::when_enters`, a token creation and an attach;
//! nothing in the engine knows about it. Core can't name the cards crate's
//! token store, so the card passes the 2/2 red Rebel token.
//!
//! The token is created even if the Equipment has left the battlefield;
//! then nothing is attached (rule 701.3b: an Equipment that isn't on the
//! battlefield can't become attached). If a replacement effect creates more
//! than one Rebel, the Equipment's controller chooses the one it's
//! attached to (rule 701.3a: it's attached to one object).

use crate::ability::Ability;
use crate::card::CardDefinition;
use crate::effect::{Effect, Objects, PlayerRef};
use crate::target::ObjectFilter;

impl Ability {
    /// For Mirrodin! (rule 702.163a): "When this Equipment enters, create a
    /// 2/2 red Rebel creature token, then attach this Equipment to it."
    /// `rebel` is the Rebel token's definition.
    pub fn for_mirrodin(rebel: CardDefinition) -> Ability {
        Ability::when_enters(Effect::seq(vec![
            Effect::create_tokens(rebel, 1).named("created"),
            Effect::choose_objects(
                PlayerRef::Controller,
                ObjectFilter::permanent().among(Objects::named("created")),
                1,
            ).named("chosen"),
            Effect::Attach {
                what: Objects::This,
                to: Objects::named("chosen"),
            },
        ]))
        .with_text(
            "For Mirrodin! (When this Equipment enters, create a 2/2 red Rebel creature token, then attach this to it.)",
        )
    }
}
