use crate::helpers::*;
use crate::ids::BLITZBALL_STADIUM;
use mtg_engine_core::ability::{Ability, Cost, Restriction, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Blitzball Stadium: When this artifact enters, support X. (Put a +1/+1 counter on each of up to X target creatures.)
// Go for the Goal! — {3}, {T}: Until end of turn, target creature gains "Whenever this creature deals combat damage to a player, draw a card for each kind of counter on it" and it can't be blocked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(BLITZBALL_STADIUM, "Blitzball Stadium", "{X}{U}")
        // Rules 701.41a (on a permanent: "other" target creatures), 107.3m
        // (the X of the spell it was).
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(ObjectFilter::creature().other()).up_to_x()],
                put_counters(Objects::EachTarget, CounterKind::PlusOnePlusOne, 1),
            )
            .with_text("When this artifact enters, support X."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{3}"), Cost::Tap],
                vec![TargetSpec::creature()],
                Effect::seq(vec![
                    Effect::gain_ability(
                        Objects::Target(0),
                        Ability::triggered(
                            Trigger::this_deals_combat_damage_to_player(),
                            vec![],
                            // Rule 122.1: each kind of counter once.
                            Effect::DrawCards {
                                player: PlayerRef::Controller,
                                count: Amount::Aggregate {
                                    over: Objects::This,
                                    what: Aggregate::DistinctCounterKinds,
                                },
                            },
                        )
                        .with_text("Whenever this creature deals combat damage to a player, draw a card for each kind of counter on it"),
                    ),
                    Effect::restrict(Objects::Target(0), Restriction::CantBeBlocked),
                ]),
            )
            .with_text("Go for the Goal! — {3}, {T}: Until end of turn, target creature gains \"Whenever this creature deals combat damage to a player, draw a card for each kind of counter on it\" and it can't be blocked this turn."),
        )
}
