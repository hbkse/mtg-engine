use crate::tokens::creature;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::ability::Who;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;

pub fn token() -> CardDefinition {
    creature(
        "Ajani's Pridemate",
        &[Color::White],
        &["Cat", "Soldier"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::gains_life(Who::You, false),
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text("Whenever you gain life, put a +1/+1 counter on Ajani's Pridemate."),
    )
}
