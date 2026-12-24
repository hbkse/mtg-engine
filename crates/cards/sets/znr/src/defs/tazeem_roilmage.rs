use crate::helpers::*;
use crate::ids::TAZEEM_ROILMAGE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Tazeem Roilmage: Kicker {4}
// When this creature enters, if it was kicked, return target instant or sorcery card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TAZEEM_ROILMAGE,
        "Tazeem Roilmage",
        "{1}{U}",
        &["Merfolk", "Wizard"],
        2,
        1,
    )
    .with_ability(Ability::kicker("{4}"))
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
