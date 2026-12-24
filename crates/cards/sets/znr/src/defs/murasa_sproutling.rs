use crate::ids::MURASA_SPROUTLING;
use mtg_engine_core::ability::{Ability, KeywordAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Murasa Sproutling: Kicker {1}{G} (You may pay an additional {1}{G} as you cast this spell.)
// When this creature enters, if it was kicked, return target card with a kicker ability from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MURASA_SPROUTLING,
        "Murasa Sproutling",
        "{2}{G}",
        &["Plant", "Elemental"],
        3,
        3,
    )
    .with_ability(Ability::kicker("{1}{G}"))
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::Kicked,
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .you_control()
                    .with_keyword_ability(KeywordAbility::Kicker, true),
            )],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("When this creature enters, if it was kicked, return target card with a kicker ability from your graveyard to your hand."),
    )
}
