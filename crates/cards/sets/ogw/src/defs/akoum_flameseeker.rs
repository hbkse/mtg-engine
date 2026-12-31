use crate::helpers::*;
use crate::ids::AKOUM_FLAMESEEKER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect};
use mtg_engine_core::target::ObjectFilter;

// Akoum Flameseeker: Cohort — {T}, Tap an untapped Ally you control: Discard a card. If you do, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AKOUM_FLAMESEEKER,
        "Akoum Flameseeker",
        "{2}{R}",
        &["Human", "Shaman", "Ally"],
        3,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![
                Cost::Tap,
                Cost::tap_matching(ObjectFilter::permanent()
                        .subtype("Ally")
                        .you_control()
                        .tapped(false)
                        .other(), 1),
            ],
            vec![],
            Effect::seq(vec![
                discard(1).named("discarded"),
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: Amount::named("discarded"),
                        n: 1,
                    },
                    Effect::draw(1),
                ),
            ]),
        )
        .with_text("Cohort — {T}, Tap an untapped Ally you control: Discard a card. If you do, draw a card."),
    )
}
