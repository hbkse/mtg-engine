use crate::helpers::*;
use crate::ids::NO_REST_FOR_THE_WICKED;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// No Rest for the Wicked: Sacrifice this enchantment: Return to your hand all creature cards in your graveyard that were put there from the battlefield this turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(NO_REST_FOR_THE_WICKED, "No Rest for the Wicked", "{1}{B}")
        .with_ability(
            Ability::activated(
                vec![Cost::SacrificeThis],
                vec![],
                Effect::ReturnToHand(Objects::Matching(
                    creature_card_in_your_graveyard().put_into_graveyard_from_battlefield_this_turn(),
                )),
            )
            .with_text("Sacrifice this enchantment: Return to your hand all creature cards in your graveyard that were put there from the battlefield this turn."),
        )
}
