use crate::helpers::*;
use crate::ids::DUNDOOLIN_WEAVER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{FilterZone, TargetSpec};

// Dundoolin Weaver: When this creature enters, if you control three or more creatures, return target permanent card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DUNDOOLIN_WEAVER,
        "Dundoolin Weaver",
        "{1}{G}",
        &["Kithkin", "Druid"],
        2,
        1,
    )
    // Rule 603.4: an intervening "if" clause.
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::AmountAtLeast {
                amount: count(creatures_you_control()),
                n: 3,
            },
            vec![TargetSpec::object(
                permanent_card(FilterZone::Graveyard).you_own(),
            )],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("When this creature enters, if you control three or more creatures, return target permanent card from your graveyard to your hand."),
    )
}
