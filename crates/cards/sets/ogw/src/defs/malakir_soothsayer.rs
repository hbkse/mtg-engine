use crate::helpers::*;
use crate::ids::MALAKIR_SOOTHSAYER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Malakir Soothsayer: Cohort — {T}, Tap an untapped Ally you control: You draw a card and you lose 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MALAKIR_SOOTHSAYER,
        "Malakir Soothsayer",
        "{4}{B}",
        &["Vampire", "Shaman", "Ally"],
        4,
        4,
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
            Effect::seq(vec![Effect::draw(1), lose(1, PlayerRef::Controller)]),
        )
        .with_text(
            "Cohort — {T}, Tap an untapped Ally you control: You draw a card and you lose 1 life.",
        ),
    )
}
