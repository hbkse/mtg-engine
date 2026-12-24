use crate::helpers::*;
use crate::ids::SCHOLAR_OF_THE_AGES;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Scholar of the Ages: When this creature enters, return up to two target instant and/or sorcery cards from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SCHOLAR_OF_THE_AGES,
        "Scholar of the Ages",
        "{5}{U}{U}",
        &["Human", "Wizard"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![
                TargetSpec::object(instant_or_sorcery_in_your_graveyard())
                    .up_to(Amount::Fixed(2)),
            ],
            Effect::ReturnToHand(Objects::EachTarget),
        )
        .with_text("When this creature enters, return up to two target instant and/or sorcery cards from your graveyard to your hand."),
    )
}
