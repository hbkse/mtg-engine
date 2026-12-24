use crate::helpers::*;
use crate::ids::PHYREXIAN_MISSIONARY;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Phyrexian Missionary: Kicker {1}{B} (You may pay an additional {1}{B} as you cast this spell.)
// Lifelink
// When this creature enters, if it was kicked, return target creature card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PHYREXIAN_MISSIONARY,
        "Phyrexian Missionary",
        "{1}{W}",
        &["Phyrexian", "Human", "Cleric"],
        2,
        3,
    )
    .with_ability(Ability::kicker("{1}{B}"))
    .with_keywords(&[Keyword::Lifelink])
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::Kicked,
            vec![TargetSpec::object(creature_card_in_your_graveyard())],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("When this creature enters, if it was kicked, return target creature card from your graveyard to your hand."),
    )
}
