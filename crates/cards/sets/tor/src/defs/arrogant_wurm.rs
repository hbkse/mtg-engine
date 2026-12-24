use crate::ids::ARROGANT_WURM;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Arrogant Wurm: Trample
// Madness {2}{G} (If you discard this card, discard it into exile. When you do, cast it for its madness cost or put it into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(ARROGANT_WURM, "Arrogant Wurm", "{3}{G}{G}", &["Wurm"], 4, 4)
        .with_keywords(&[Keyword::Trample])
        .with_ability(Ability::madness("{2}{G}"))
}
