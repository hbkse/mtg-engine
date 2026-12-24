use crate::helpers::*;
use crate::ids::VICTIMIZE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Victimize: Choose two target creature cards in your graveyard. Sacrifice a creature. If you do, return the chosen cards to the battlefield tapped.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(VICTIMIZE, "Victimize", "{2}{B}")
        // Rule 608.2c: sacrificing isn't optional; the cards return only if a creature was sacrificed.
        .spell(
            vec![
                TargetSpec::object(creature_card_in_your_graveyard()),
                TargetSpec::object(creature_card_in_your_graveyard()).different_from_target(0),
            ],
            Effect::seq(vec![
                Effect::PlayerSacrifices {
                    player: PlayerRef::Controller,
                    filter: ObjectFilter::creature(),
                    count: Amount::Fixed(1),
                },
                Effect::when(
                    Condition::YouSacrificedThisWay,
                    Effect::PutOntoBattlefield {
                        what: Objects::EachTarget,
                        owner_controls: false,
                        under: None,
                        attached_to: None,
                        tapped: true,
                        counters: vec![],
                    },
                ),
            ]),
        )
}
