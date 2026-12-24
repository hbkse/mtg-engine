use crate::ids::DESOLATION_ANGEL;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Desolation Angel: Kicker {W}{W} (You may pay an additional {W}{W} as you cast this spell.)
// Flying
// When this creature enters, destroy all lands you control. If it was kicked, destroy all lands instead.
pub fn card() -> CardDefinition {
    let lands = || ObjectFilter::permanent().with_type(CardType::Land);
    CardDefinition::creature(
        DESOLATION_ANGEL,
        "Desolation Angel",
        "{3}{B}{B}",
        &["Angel"],
        5,
        4,
    )
    .with_ability(Ability::kicker("{W}{W}"))
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::when_enters(Effect::if_else(
            Condition::Kicked,
            Effect::Destroy(Objects::Matching(lands())),
            Effect::Destroy(Objects::Matching(lands().you_control())),
        ))
        .with_text("When this creature enters, destroy all lands you control. If it was kicked, destroy all lands instead."),
    )
}
