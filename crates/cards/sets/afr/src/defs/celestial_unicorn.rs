use crate::helpers::*;
use crate::ids::CELESTIAL_UNICORN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Celestial Unicorn: Whenever you gain life, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CELESTIAL_UNICORN,
        "Celestial Unicorn",
        "{2}{W}",
        &["Unicorn"],
        3,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::gains_life(Who::You, false),
            vec![],
            plus_one_counter(Objects::This),
        )
        .with_text("Whenever you gain life, put a +1/+1 counter on this creature."),
    )
}
