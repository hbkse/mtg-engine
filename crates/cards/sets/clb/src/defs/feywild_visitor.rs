use crate::helpers::*;
use crate::ids::FEYWILD_VISITOR;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::event::EventFilter;

// Feywild Visitor: Commander creatures you own have "Whenever one or more nontoken creatures you control deal combat damage to a player, you create a 1/1 blue Faerie Dragon creature token with flying."
pub fn card() -> CardDefinition {
    background(FEYWILD_VISITOR, "Feywild Visitor", "{2}{U}").with_ability(commander_creatures_have(
        Ability::triggered(
            Trigger::OneOrMore(
                EventFilter::player_dealt_damage(Who::Any, Some(true))
                    .source(creatures_you_control().token(false)),
            ),
            vec![],
            Effect::create_tokens(token("clb", token_ids::FAERIE_DRAGON), 1),
        )
        .with_text("Whenever one or more nontoken creatures you control deal combat damage to a player, you create a 1/1 blue Faerie Dragon creature token with flying."),
    ))
}
