use crate::helpers::*;
use crate::ids::CARRION_BEETLES;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Carrion Beetles: {2}{B}, {T}: Exile up to three target cards from a single graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CARRION_BEETLES, "Carrion Beetles", "{B}", &["Insect"], 1, 1)
        .with_ability(
            Ability::activated(
                vec![mana("{2}{B}"), Cost::Tap],
                up_to_three_from_one_graveyard(),
                Effect::exile(Objects::EachTarget),
            )
            .with_text("{2}{B}, {T}: Exile up to three target cards from a single graveyard."),
        )
}
