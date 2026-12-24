use crate::helpers::*;
use crate::ids::CRYSTAL_VEIN;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType::*;

// Crystal Vein: {T}: Add {C}.
// {T}, Sacrifice this land: Add {C}{C}.
pub fn card() -> CardDefinition {
    CardDefinition::land(CRYSTAL_VEIN, "Crystal Vein")
        .with_ability(Ability::tap_for_mana(Colorless))
        .with_ability(mana_ability(
            vec![Cost::Tap, Cost::SacrificeThis],
            Effect::produce(ManaProduce::Fixed(vec![Colorless, Colorless])),
        ))
}
