use crate::helpers::*;
use crate::ids::EVENDO_WAKING_HAVEN;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType::Green;

// Evendo, Waking Haven: This land enters tapped.
// {T}: Add {G}.
// Station (Tap another creature you control: Put charge counters equal to its power on this Planet. Station only as a sorcery.)
// 12+ | {G}, {T}: Add {G} for each creature you control.
pub fn card() -> CardDefinition {
    planet(
        EVENDO_WAKING_HAVEN,
        "Evendo, Waking Haven",
        Green,
        vec![mana_ability(
            vec![mana("{G}"), Cost::Tap],
            Effect::produce(ManaProduce::Per {
                mana: Green,
                filter: creatures_you_control(),
            }),
        )],
    )
}
