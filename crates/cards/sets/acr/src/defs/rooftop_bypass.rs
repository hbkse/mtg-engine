use crate::helpers::*;
use crate::ids::ROOFTOP_BYPASS;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;

// Rooftop Bypass: Whenever one or more nontoken creatures you control deal combat damage to a player, create a 1/1 black Assassin creature token with menace. (It can't be blocked except by two or more creatures.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ROOFTOP_BYPASS, "Rooftop Bypass", "{1}{U}{B}").with_ability(
        Ability::triggered(
            Trigger::OneOrMore(
                EventFilter::new(EventKind::DamageDealt)
                    .source(creatures_you_control().token(false))
                    .by(Who::Any)
                    .with(EventPredicate::Combat(true)),
            ),
            vec![],
            Effect::create_tokens(token("acr", token_ids::ASSASSIN_1_1_BLACK_MENACE), 1),
        )
        .with_text("Whenever one or more nontoken creatures you control deal combat damage to a player, create a 1/1 black Assassin creature token with menace."),
    )
}
