use crate::helpers::*;
use crate::ids::RAPACIOUS_GUEST;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Rapacious Guest: Menace
// Whenever one or more creatures you control deal combat damage to a player, create a Food token.
// Whenever you sacrifice a Food, put a +1/+1 counter on this creature.
// When this creature leaves the battlefield, target opponent loses life equal to its power.
pub fn card() -> CardDefinition {
    CardDefinition::creature(RAPACIOUS_GUEST, "Rapacious Guest", "{2}{B}", &["Halfling", "Citizen"], 2, 2)
        .with_keywords(&[Keyword::Menace])
        .with_ability(
            Ability::triggered(
                Trigger::OneOrMore(
                    EventFilter::player_dealt_damage(Who::Any, Some(true))
                        .source(creatures_you_control()),
                ),
                vec![],
                Effect::create_tokens(token("ltc", token_ids::FOOD), 1),
            )
            .with_text("Whenever one or more creatures you control deal combat damage to a player, create a Food token."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::sacrificed(ObjectFilter::permanent().subtype("Food").you_control()),
                vec![],
                plus_one_counter_on(Objects::This),
            )
            .with_text("Whenever you sacrifice a Food, put a +1/+1 counter on this creature."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::this_leaves(),
                vec![TargetSpec::opponent()],
                // Rule 608.2h: its power as it last existed.
                Effect::LoseLife {
                    player: PlayerRef::Target(0),
                    amount: Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::Power,
                    },
                },
            )
            .with_text("When this creature leaves the battlefield, target opponent loses life equal to its power."),
        )
}
