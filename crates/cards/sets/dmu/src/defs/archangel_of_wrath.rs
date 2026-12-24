use crate::ids::ARCHANGEL_OF_WRATH;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::target::TargetSpec;

// Archangel of Wrath: Kicker {B} and/or {R} (You may pay an additional {B} and/or {R} as you cast this spell.)
// Flying, lifelink
// When this creature enters, if it was kicked, it deals 2 damage to any target.
// When this creature enters, if it was kicked twice, it deals 2 damage to any target.
// Rule 702.33d: "kicked twice" is both kickers paid.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARCHANGEL_OF_WRATH,
        "Archangel of Wrath",
        "{2}{W}{W}",
        &["Angel"],
        3,
        4,
    )
    .with_ability(Ability::kicker("{B}"))
    .with_ability(Ability::kicker("{R}"))
    .with_keywords(&[Keyword::Flying, Keyword::Lifelink])
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::Kicked,
            vec![TargetSpec::any_target()],
            Effect::damage(2, 0),
        )
        .with_text("When this creature enters, if it was kicked, it deals 2 damage to any target."),
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::All(vec![Condition::KickedWith(0), Condition::KickedWith(1)]),
            vec![TargetSpec::any_target()],
            Effect::damage(2, 0),
        )
        .with_text(
            "When this creature enters, if it was kicked twice, it deals 2 damage to any target.",
        ),
    )
}
