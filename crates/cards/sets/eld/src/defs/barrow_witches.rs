use crate::ids::BARROW_WITCHES;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Barrow Witches: When this creature enters, return target Knight card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BARROW_WITCHES,
        "Barrow Witches",
        "{4}{B}",
        &["Human", "Warlock"],
        3,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard().you_control().subtype("Knight"),
            )],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("When this creature enters, return target Knight card from your graveyard to your hand."),
    )
}
