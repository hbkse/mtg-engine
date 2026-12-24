use crate::helpers::*;
use crate::ids::AZORIUS_JUSTICIAR;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Azorius Justiciar: When this creature enters, detain up to two target creatures your opponents control. (Until your next turn, those creatures can't attack or block and their activated abilities can't be activated.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AZORIUS_JUSTICIAR,
        "Azorius Justiciar",
        "{2}{W}{W}",
        &["Human", "Wizard"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(opponents_creature()).up_to(Amount::Fixed(2))],
            Effect::detain(Objects::EachTarget),
        )
        .with_text(
            "When this creature enters, detain up to two target creatures your opponents control.",
        ),
    )
}
