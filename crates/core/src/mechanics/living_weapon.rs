//! Living weapon (keyword ability 702.92): a triggered ability of an
//! Equipment, built from `Ability::when_enters`, a token creation and an
//! attach, like For Mirrodin!; nothing in the engine knows about it. Core
//! can't name the cards crate's token store, so the card passes the 0/0
//! black Germ token.
//!
//! The Germ is created even if the Equipment has left the battlefield;
//! then nothing is attached (rule 701.3b) and the 0/0 Germ dies to the
//! state-based action of rule 704.5f. If a replacement effect creates more
//! than one Germ, the Equipment's controller chooses the one it's attached
//! to (rule 701.3a).

use crate::ability::Ability;
use crate::card::CardDefinition;
use crate::effect::{Effect, Objects, PlayerRef};
use crate::target::ObjectFilter;

impl Ability {
    /// Living weapon (rule 702.92a): "When this Equipment enters, create a
    /// 0/0 black Phyrexian Germ creature token, then attach this Equipment
    /// to it." `germ` is the Germ token's definition.
    pub fn living_weapon(germ: CardDefinition) -> Ability {
        Ability::when_enters(Effect::seq(vec![
            Effect::create_tokens(germ, 1).named("created"),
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
            "Living weapon (When this Equipment enters, create a 0/0 black Phyrexian Germ creature token, then attach this to it.)",
        )
    }
}
