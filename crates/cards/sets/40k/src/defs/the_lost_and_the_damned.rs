use crate::helpers::*;
use crate::ids::THE_LOST_AND_THE_DAMNED;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::event::{EventFilter, EventPredicate};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// The Lost and the Damned: Whenever a land you control enters from anywhere other than your hand or you cast a spell from anywhere other than your hand, create a 3/3 red Spawn creature token.
pub fn card() -> CardDefinition {
    let land = || {
        ObjectFilter::permanent()
            .with_type(CardType::Land)
            .you_control()
    };
    CardDefinition::enchantment(THE_LOST_AND_THE_DAMNED, "The Lost and the Damned", "{1}{U}{R}").with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::On(EventFilter::enters(land()).without(EventPredicate::From(FilterZone::Hand))),
                // A card goes only to its owner's hand (400.3), so another
                // player's land came from a hand that isn't yours.
                Trigger::On(EventFilter::enters(land().except(ObjectFilter::permanent().you_own())).from(FilterZone::Hand)),
                Trigger::casts(Who::You, ObjectFilter::spell().not_cast_from_hand()),
            ]),
            vec![],
            Effect::create_tokens(token("40k", token_ids::SPAWN), 1),
        )
        .with_text("Whenever a land you control enters from anywhere other than your hand or you cast a spell from anywhere other than your hand, create a 3/3 red Spawn creature token."),
    )
}
