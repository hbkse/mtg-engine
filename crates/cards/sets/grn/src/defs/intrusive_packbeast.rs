use crate::helpers::*;
use crate::ids::INTRUSIVE_PACKBEAST;
use mtg_engine_core::ability::{Ability, Keyword::Vigilance, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Intrusive Packbeast: Vigilance
// When this creature enters, tap up to two target creatures your opponents control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        INTRUSIVE_PACKBEAST,
        "Intrusive Packbeast",
        "{4}{W}",
        &["Beast"],
        3,
        3,
    )
    .with_keywords(&[Vigilance])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(opponents_creature()).up_to(Amount::Fixed(2))],
            Effect::Tap(Objects::EachTarget),
        )
        .with_text(
            "When this creature enters, tap up to two target creatures your opponents control.",
        ),
    )
}
