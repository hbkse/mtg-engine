use crate::helpers::*;
use crate::ids::HAVENWOOD_BATTLEGROUND;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType::*;

// Havenwood Battleground: This land enters tapped.
// {T}: Add {G}.
// {T}, Sacrifice this land: Add {G}{G}.
pub fn card() -> CardDefinition {
    CardDefinition::land(HAVENWOOD_BATTLEGROUND, "Havenwood Battleground")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana(Green))
        .with_ability(mana_ability(
            vec![Cost::Tap, Cost::SacrificeThis],
            Effect::produce(ManaProduce::Fixed(vec![Green, Green])),
        ))
}
