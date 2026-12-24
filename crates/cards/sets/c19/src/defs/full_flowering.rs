use crate::ids::FULL_FLOWERING;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};

// Full Flowering: Populate X times. (To populate, create a token that's a copy of a creature token you control. Do this X times.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FULL_FLOWERING, "Full Flowering", "{X}{X}{G}").spell(
        vec![],
        // Rule 608.2c: one after another, each choosing its own token (one
        // made by an earlier time included).
        Effect::Repeat {
            times: Amount::X,
            effect: Box::new(Effect::populate()),
        },
    )
}
