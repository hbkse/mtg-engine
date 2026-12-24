use crate::helpers::*;
use crate::ids::THE_MAGIC_MIRROR;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};

// The Magic Mirror: This spell costs {1} less to cast for each instant and sorcery card in your graveyard.
// You have no maximum hand size.
// At the beginning of your upkeep, put a knowledge counter on The Magic Mirror, then draw a card for each knowledge counter on The Magic Mirror.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(THE_MAGIC_MIRROR, "The Magic Mirror", "{6}{U}{U}{U}")
        .legendary()
        .with_ability(Ability::CostsLessBy(count(
            instant_or_sorcery_in_your_graveyard(),
        )))
        .with_ability(Ability::Static(StaticAbility::NoMaximumHandSize))
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::seq(vec![
                    Effect::PutCounters {
                        on: Objects::This,
                        counter: named("knowledge"),
                        count: Amount::Fixed(1),
                    },
                    Effect::DrawCards {
                        player: PlayerRef::Controller,
                        count: Amount::Quantity {
                            of: Objects::This,
                            what: Quantity::Counters(named("knowledge")),
                        },
                    },
                ]),
            )
            .with_text("At the beginning of your upkeep, put a knowledge counter on The Magic Mirror, then draw a card for each knowledge counter on The Magic Mirror."),
        )
}
