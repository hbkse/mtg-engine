use crate::helpers::*;
use crate::ids::THOPTER_SPY_NETWORK;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Thopter Spy Network: At the beginning of your upkeep, if you control an artifact, create a 1/1 colorless Thopter artifact creature token with flying.
// Whenever one or more artifact creatures you control deal combat damage to a player, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(THOPTER_SPY_NETWORK, "Thopter Spy Network", "{2}{U}{U}")
        .with_ability(
            // Rule 603.4: an intervening "if".
            Ability::triggered_if(
                Trigger::your_upkeep(),
                control_at_least(ObjectFilter::permanent().with_type(CardType::Artifact), 1),
                vec![],
                Effect::create_tokens(token("ori", token_ids::THOPTER_1_1_COLORLESS), 1),
            )
            .with_text("At the beginning of your upkeep, if you control an artifact, create a 1/1 colorless Thopter artifact creature token with flying."),
        )
        .with_ability(
            // Once per combat damage step for each player dealt damage
            // (rule 603.2c, "one or more").
            Ability::triggered(
                Trigger::OneOrMore(
                    EventFilter::new(EventKind::DamageDealt)
                        .source(
                            ObjectFilter::creature()
                                .with(Predicate::Type(vec![CardType::Artifact]))
                                .you_control(),
                        )
                        .with(EventPredicate::Combat(true))
                        .by(Who::Any),
                ),
                vec![],
                Effect::draw(1),
            )
            .with_text("Whenever one or more artifact creatures you control deal combat damage to a player, draw a card."),
        )
}
