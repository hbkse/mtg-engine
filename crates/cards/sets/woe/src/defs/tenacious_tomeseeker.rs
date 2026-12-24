use crate::helpers::*;
use crate::ids::TENACIOUS_TOMESEEKER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Tenacious Tomeseeker: Bargain (You may sacrifice an artifact, enchantment, or token as you cast this spell.)
// When this creature enters, if it was bargained, return target instant or sorcery card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TENACIOUS_TOMESEEKER,
        "Tenacious Tomeseeker",
        "{2}{U}",
        &["Human", "Knight"],
        3,
        2,
    )
    .with_ability(Ability::bargain())
    .with_ability(
        // Rule 603.4: an intervening "if"; the target is chosen only when
        // it applies.
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::bargained(),
            vec![TargetSpec::object(instant_or_sorcery_in_your_graveyard())],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("When this creature enters, if it was bargained, return target instant or sorcery card from your graveyard to your hand."),
    )
}
