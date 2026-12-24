use crate::ids::RECKLESS_WURM;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Reckless Wurm: Trample
// Madness {2}{R} (If you discard this card, discard it into exile. When you do, cast it for its madness cost or put it into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(RECKLESS_WURM, "Reckless Wurm", "{3}{R}{R}", &["Wurm"], 4, 4)
        .with_keywords(&[Keyword::Trample])
        .with_ability(Ability::madness("{2}{R}"))
}
