use crate::ids::KITESAIL_CLERIC;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Kitesail Cleric: Kicker {2}{W}
// Flying
// When this creature enters, if it was kicked, tap up to two target creatures.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KITESAIL_CLERIC,
        "Kitesail Cleric",
        "{W}",
        &["Kor", "Cleric"],
        1,
        1,
    )
    .with_ability(Ability::kicker("{2}{W}"))
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::Kicked,
            vec![TargetSpec::creature().up_to(Amount::Fixed(2))],
            Effect::Tap(Objects::EachTarget),
        )
        .with_text("When this creature enters, if it was kicked, tap up to two target creatures."),
    )
}
