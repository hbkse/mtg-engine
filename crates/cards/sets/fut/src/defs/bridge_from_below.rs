use crate::helpers::*;
use crate::ids::BRIDGE_FROM_BELOW;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, FilterZone, ObjectFilter};

// Bridge from Below: Whenever a nontoken creature is put into your graveyard from the battlefield, if this card is in your graveyard, create a 2/2 black Zombie creature token.
// When a creature is put into an opponent's graveyard from the battlefield, if this card is in your graveyard, exile this card.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(BRIDGE_FROM_BELOW, "Bridge from Below", "{B}{B}{B}")
        .with_ability(
            // Rule 113.6j: it works only while this card is in the graveyard.
            Ability::triggered_from_graveyard(
                Trigger::put_into_graveyard_from(
                    ObjectFilter::creature().token(false).you_own(),
                    FilterZone::Battlefield,
                ),
                // Rule 603.4: checked again as it resolves.
                Some(Condition::this_card_in_your_graveyard()),
                vec![],
                Effect::create_tokens(token("fut", token_ids::ZOMBIE_2_2_BLACK), 1),
            )
            .with_text("Whenever a nontoken creature is put into your graveyard from the battlefield, if this card is in your graveyard, create a 2/2 black Zombie creature token."),
        )
        .with_ability(
            Ability::triggered_from_graveyard(
                Trigger::put_into_graveyard_from(
                    ObjectFilter::creature().owned_by(ControllerFilter::Opponent),
                    FilterZone::Battlefield,
                ),
                // Rule 603.4: checked again as it resolves.
                Some(Condition::this_card_in_your_graveyard()),
                vec![],
                Effect::exile(Objects::This),
            )
            .with_text("When a creature is put into an opponent's graveyard from the battlefield, if this card is in your graveyard, exile this card."),
        )
}
