use crate::ids::JUDGE_OF_CURRENTS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Judge of Currents: Whenever a Merfolk you control becomes tapped, you may gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JUDGE_OF_CURRENTS,
        "Judge of Currents",
        "{1}{W}",
        &["Merfolk", "Wizard"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::becomes_tapped(ObjectFilter::permanent().subtype("Merfolk").you_control()),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::gain_life(1)),
            },
        )
        .with_text("Whenever a Merfolk you control becomes tapped, you may gain 1 life."),
    )
}
