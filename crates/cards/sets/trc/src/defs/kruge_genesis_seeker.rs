use crate::helpers::*;
use crate::ids::KRUGE_GENESIS_SEEKER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Kruge, Genesis Seeker: Whenever Kruge attacks, attacking Klingons you control get +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KRUGE_GENESIS_SEEKER,
        "Kruge, Genesis Seeker",
        "{2}{R}",
        &["Klingon", "Officer"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::pump(
                Objects::Matching(
                    ObjectFilter::permanent()
                        .you_control()
                        .subtype("Klingon")
                        .attacking(),
                ),
                1,
                1,
            ),
        )
        .with_text(
            "Whenever Kruge attacks, attacking Klingons you control get +1/+1 until end of turn.",
        ),
    )
}
