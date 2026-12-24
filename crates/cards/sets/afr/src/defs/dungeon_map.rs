use crate::helpers::*;
use crate::ids::DUNGEON_MAP;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaType;

// Dungeon Map: {T}: Add {C}.
// {3}, {T}: Venture into the dungeon. Activate only as a sorcery. (Enter the first room or advance to the next room.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(DUNGEON_MAP, "Dungeon Map", "{3}")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            Ability::activated_sorcery(vec![mana("{3}"), Cost::Tap], vec![], Effect::venture())
                .with_text("{3}, {T}: Venture into the dungeon. Activate only as a sorcery."),
        )
}
