use crate::helpers::*;
use crate::ids::SPAWNING_BED;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaType::Colorless;

// Spawning Bed: {T}: Add {C}.
// {6}, {T}, Sacrifice this land: Create three 1/1 colorless Eldrazi Scion creature tokens. They have "Sacrifice this token: Add {C}."
pub fn card() -> CardDefinition {
    CardDefinition::land(SPAWNING_BED, "Spawning Bed")
        .with_ability(Ability::tap_for_mana(Colorless))
        .with_ability(
            Ability::activated(
                vec![mana("{6}"), Cost::Tap, Cost::SacrificeThis],
                vec![],
                Effect::create_tokens(token("bfz", token_ids::ELDRAZI_SCION), 3),
            )
            .with_text("{6}, {T}, Sacrifice this land: Create three 1/1 colorless Eldrazi Scion creature tokens. They have \"Sacrifice this token: Add {C}.\""),
        )
}
