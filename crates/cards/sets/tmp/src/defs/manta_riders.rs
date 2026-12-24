use crate::helpers::*;
use crate::ids::MANTA_RIDERS;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Manta Riders: {U}: This creature gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MANTA_RIDERS, "Manta Riders", "{U}", &["Merfolk"], 1, 1).with_ability(
        Ability::activated(
            vec![mana("{U}")],
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Flying),
        )
        .with_text("{U}: This creature gains flying until end of turn."),
    )
}
