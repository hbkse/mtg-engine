use crate::helpers::*;
use crate::ids::CLOAKWOOD_HERMIT;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Cloakwood Hermit: Commander creatures you own have "At the beginning of your end step, if a creature card was put into your graveyard from anywhere this turn, create two tapped 1/1 green Squirrel creature tokens."
pub fn card() -> CardDefinition {
    background(CLOAKWOOD_HERMIT, "Cloakwood Hermit", "{2}{G}").with_ability(commander_creatures_have(
        // Rule 603.4: an intervening "if" clause.
        Ability::triggered_if(
            Trigger::your_end_step(),
            // Rule 700.11: judged by the card as it is in the graveyard.
            Condition::happened_this_turn(
                EventFilter::descended(Who::You)
                    .object(ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Creature)),
            ),
            vec![],
            Effect::create_tokens(token("clb", token_ids::SQUIRREL), 2).tokens_tapped(),
        )
        .with_text("At the beginning of your end step, if a creature card was put into your graveyard from anywhere this turn, create two tapped 1/1 green Squirrel creature tokens."),
    ))
}
