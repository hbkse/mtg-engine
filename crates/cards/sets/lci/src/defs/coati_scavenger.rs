use crate::helpers::*;
use crate::ids::COATI_SCAVENGER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{FilterZone, TargetSpec};

// Coati Scavenger: Descend 4 — When this creature enters, if there are four or more permanent cards in your graveyard, return target permanent card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        COATI_SCAVENGER,
        "Coati Scavenger",
        "{2}{G}",
        &["Raccoon"],
        3,
        2,
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::AmountAtLeast {
                amount: count(permanent_card(FilterZone::Graveyard).you_control()),
                n: 4,
            },
            vec![TargetSpec::object(
                permanent_card(FilterZone::Graveyard).you_control(),
            )],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("Descend 4 — When this creature enters, if there are four or more permanent cards in your graveyard, return target permanent card from your graveyard to your hand."),
    )
}
