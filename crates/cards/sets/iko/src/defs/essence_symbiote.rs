use crate::helpers::*;
use crate::ids::ESSENCE_SYMBIOTE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Essence Symbiote: Whenever a creature you control mutates, put a +1/+1 counter on that creature and you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ESSENCE_SYMBIOTE,
        "Essence Symbiote",
        "{1}{G}",
        &["Beast"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::mutates(creatures_you_control()),
            vec![],
            Effect::seq(vec![
                plus_one_counter(Objects::Triggering),
                Effect::gain_life(2),
            ]),
        )
        .with_text("Whenever a creature you control mutates, put a +1/+1 counter on that creature and you gain 2 life."),
    )
}
