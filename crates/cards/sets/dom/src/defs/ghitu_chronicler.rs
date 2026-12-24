use crate::helpers::*;
use crate::ids::GHITU_CHRONICLER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Ghitu Chronicler: Kicker {3}{R} (You may pay an additional {3}{R} as you cast this spell.)
// When this creature enters, if it was kicked, return target instant or sorcery card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GHITU_CHRONICLER,
        "Ghitu Chronicler",
        "{1}{R}",
        &["Human", "Wizard"],
        1,
        3,
    )
    .with_ability(Ability::kicker("{3}{R}"))
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::Kicked,
            vec![TargetSpec::object(instant_or_sorcery_in_your_graveyard())],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("When this creature enters, if it was kicked, return target instant or sorcery card from your graveyard to your hand."),
    )
}
