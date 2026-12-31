use crate::ids::ONDU_WAR_CLERIC;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Ondu War Cleric: Cohort — {T}, Tap an untapped Ally you control: You gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ONDU_WAR_CLERIC,
        "Ondu War Cleric",
        "{1}{W}",
        &["Human", "Cleric", "Ally"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![
                Cost::Tap,
                Cost::tap_matching(
                    ObjectFilter::permanent()
                        .subtype("Ally")
                        .you_control()
                        .tapped(false)
                        .other(),
                    1,
                ),
            ],
            vec![],
            Effect::gain_life(2),
        )
        .with_text("Cohort — {T}, Tap an untapped Ally you control: You gain 2 life."),
    )
}
