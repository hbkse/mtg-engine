use crate::helpers::*;
use crate::ids::UTHROS_TITANIC_GODCORE;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType::Blue;
use mtg_engine_core::target::ObjectFilter;

// Uthros, Titanic Godcore: This land enters tapped.
// {T}: Add {U}.
// Station (Tap another creature you control: Put charge counters equal to its power on this Planet. Station only as a sorcery.)
// 12+ | {U}, {T}: Add {U} for each artifact you control.
pub fn card() -> CardDefinition {
    planet(
        UTHROS_TITANIC_GODCORE,
        "Uthros, Titanic Godcore",
        Blue,
        vec![mana_ability(
            vec![mana("{U}"), Cost::Tap],
            Effect::produce(ManaProduce::Per {
                mana: Blue,
                filter: ObjectFilter::permanent()
                    .with_type(CardType::Artifact)
                    .you_control(),
            }),
        )],
    )
}
