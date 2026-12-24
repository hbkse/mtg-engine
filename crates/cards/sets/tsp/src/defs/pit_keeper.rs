use crate::helpers::*;
use crate::ids::PIT_KEEPER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Pit Keeper: When this creature enters, if you have four or more creature cards in your graveyard, you may return target creature card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PIT_KEEPER, "Pit Keeper", "{1}{B}", &["Human", "Wizard"], 2, 1)
        .with_ability(
            // Rule 603.4: an intervening "if".
            Ability::triggered_if(
                Trigger::this_enters(),
                Condition::AmountAtLeast {
                    amount: count(creature_card_in_your_graveyard()),
                    n: 4,
                },
                vec![TargetSpec::object(creature_card_in_your_graveyard())],
                Effect::Optional {
                    effect: Box::new(Effect::ReturnToHand(Objects::Target(0))),
                },
            )
            .with_text("When this creature enters, if you have four or more creature cards in your graveyard, you may return target creature card from your graveyard to your hand."),
        )
}
