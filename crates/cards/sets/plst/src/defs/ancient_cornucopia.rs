use crate::helpers::*;
use crate::ids::ANCIENT_CORNUCOPIA;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Ancient Cornucopia: Whenever you cast a spell that's one or more colors, you may gain 1 life for each of that spell's colors. Do this only once each turn.
// {T}: Add one mana of any color.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(ANCIENT_CORNUCOPIA, "Ancient Cornucopia", "{2}{G}")
        .with_ability(
            Ability::triggered(
                Trigger::casts(
                    Who::You,
                    ObjectFilter::spell().with(Predicate::Color(Color::ALL.to_vec())),
                ),
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::seq(vec![
                        Effect::DoneOnceThisTurn,
                        Effect::GainLife {
                            player: PlayerRef::Controller,
                            amount: Amount::Quantity {
                                of: Objects::Triggering,
                                what: Quantity::ColorCount,
                            },
                        },
                    ])),
                },
            )
            .do_only_once_each_turn()
            .with_text("Whenever you cast a spell that's one or more colors, you may gain 1 life for each of that spell's colors. Do this only once each turn."),
        )
        .with_ability(Ability::tap_for_mana_of_choice(&all_colors()))
}
