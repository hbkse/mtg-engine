use crate::helpers::*;
use crate::ids::MURAGANDA_RACEWAY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType::Colorless;

// Muraganda Raceway: Start your engines! (If you have no speed, it starts at 1. It increases once on each of your turns when an opponent loses life. Max speed is 4.)
// {T}: Add {C}.
// Max speed — {T}: Add {C}{C}.
pub fn card() -> CardDefinition {
    CardDefinition::land(MURAGANDA_RACEWAY, "Muraganda Raceway")
        .with_ability(Ability::start_your_engines())
        .with_ability(Ability::tap_for_mana(Colorless))
        .with_ability(Ability::max_speed(tap_mana_ability(Effect::produce(
            ManaProduce::Fixed(vec![Colorless, Colorless]),
        ))))
}
