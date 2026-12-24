use crate::helpers::*;
use crate::ids::SONGS_OF_THE_DAMNED;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType;

// Songs of the Damned: Add {B} for each creature card in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SONGS_OF_THE_DAMNED, "Songs of the Damned", "{B}").spell(
        vec![],
        Effect::produce(ManaProduce::Per {
            mana: ManaType::Black,
            filter: creature_card_in_your_graveyard(),
        }),
    )
}
