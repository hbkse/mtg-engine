use crate::helpers::*;
use crate::ids::ZULAPORT_CHAINMAGE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Zulaport Chainmage: Cohort — {T}, Tap an untapped Ally you control: Target opponent loses 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ZULAPORT_CHAINMAGE,
        "Zulaport Chainmage",
        "{3}{B}",
        &["Human", "Shaman", "Ally"],
        4,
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
            vec![TargetSpec::opponent()],
            lose(2, PlayerRef::Target(0)),
        )
        .with_text("Cohort — {T}, Tap an untapped Ally you control: Target opponent loses 2 life."),
    )
}
