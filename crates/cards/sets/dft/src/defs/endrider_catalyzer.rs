use crate::helpers::*;
use crate::ids::ENDRIDER_CATALYZER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType::Red;

// Endrider Catalyzer: Start your engines! (If you have no speed, it starts at 1. It increases once on each of your turns when an opponent loses life. Max speed is 4.)
// Max speed — {T}: Add {R}{R}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ENDRIDER_CATALYZER,
        "Endrider Catalyzer",
        "{1}{R}",
        &["Human", "Warrior"],
        3,
        1,
    )
    .with_ability(Ability::start_your_engines())
    .with_ability(Ability::max_speed(tap_mana_ability(Effect::produce(
        ManaProduce::Fixed(vec![Red, Red]),
    ))))
}
