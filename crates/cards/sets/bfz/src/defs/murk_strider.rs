use crate::helpers::*;
use crate::ids::MURK_STRIDER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Murk Strider: Devoid (This card has no color.)
// When this creature enters, you may put a card an opponent owns from exile into that player's graveyard. If you do, return target creature to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MURK_STRIDER, "Murk Strider", "{3}{U}", &["Eldrazi", "Processor"], 3, 2)
        .devoid()
        // Rules 118.12 / 118.3: "you may put ... If you do".
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::creature()],
                Effect::if_you_put_into_graveyard(opponent_card_in_exile(), 1, Effect::ReturnToHand(Objects::Target(0))),
            )
            .with_text("When this creature enters, you may put a card an opponent owns from exile into that player's graveyard. If you do, return target creature to its owner's hand."),
        )
}
