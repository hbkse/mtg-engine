use crate::helpers::*;
use crate::ids::ULAMOGS_RECLAIMER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Ulamog's Reclaimer: Devoid (This card has no color.)
// When this creature enters, you may put a card an opponent owns from exile into that player's graveyard. If you do, return target instant or sorcery card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ULAMOGS_RECLAIMER, "Ulamog's Reclaimer", "{4}{U}", &["Eldrazi", "Processor"], 2, 5)
        .devoid()
        // Rules 118.12 / 118.3: "you may put ... If you do".
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(instant_or_sorcery_in_your_graveyard())],
                Effect::if_you_put_into_graveyard(opponent_card_in_exile(), 1, Effect::ReturnToHand(Objects::Target(0))),
            )
            .with_text("When this creature enters, you may put a card an opponent owns from exile into that player's graveyard. If you do, return target instant or sorcery card from your graveyard to your hand."),
        )
}
