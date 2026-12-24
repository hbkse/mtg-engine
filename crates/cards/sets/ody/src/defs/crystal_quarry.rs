use crate::helpers::*;
use crate::ids::CRYSTAL_QUARRY;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType;

// Crystal Quarry: {T}: Add {C}.
// {5}, {T}: Add {W}{U}{B}{R}{G}.
pub fn card() -> CardDefinition {
    CardDefinition::land(CRYSTAL_QUARRY, "Crystal Quarry")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(mana_ability(
            vec![mana("{5}"), Cost::Tap],
            Effect::produce(ManaProduce::Fixed(vec![
                ManaType::White,
                ManaType::Blue,
                ManaType::Black,
                ManaType::Red,
                ManaType::Green,
            ])),
        ))
}
