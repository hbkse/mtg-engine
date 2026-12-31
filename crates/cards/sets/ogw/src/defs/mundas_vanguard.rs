use crate::helpers::*;
use crate::ids::MUNDAS_VANGUARD;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Munda's Vanguard: Cohort — {T}, Tap an untapped Ally you control: Put a +1/+1 counter on each creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MUNDAS_VANGUARD,
        "Munda's Vanguard",
        "{4}{W}",
        &["Kor", "Knight", "Ally"],
        3,
        3,
    )
    .with_ability(
        Ability::activated(
            cohort_cost(),
            vec![],
            plus_one_counter_on(Objects::Matching(creatures_you_control())),
        )
        .with_text("Cohort — {T}, Tap an untapped Ally you control: Put a +1/+1 counter on each creature you control."),
    )
}

fn cohort_cost() -> Vec<Cost> {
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
    ]
}
