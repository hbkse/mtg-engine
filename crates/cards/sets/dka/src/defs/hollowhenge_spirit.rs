use crate::ids::HOLLOWHENGE_SPIRIT;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Hollowhenge Spirit: Flash (You may cast this spell any time you could cast an instant.)
// Flying
// When this creature enters, remove target attacking or blocking creature from combat.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HOLLOWHENGE_SPIRIT,
        "Hollowhenge Spirit",
        "{3}{W}",
        &["Spirit"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flash, Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(ObjectFilter::creature().in_combat())],
            Effect::RemoveFromCombat(Objects::Target(0)),
        )
        .with_text(
            "When this creature enters, remove target attacking or blocking creature from combat.",
        ),
    )
}
