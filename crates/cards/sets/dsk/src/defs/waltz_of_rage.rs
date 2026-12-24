use crate::helpers::*;
use crate::ids::WALTZ_OF_RAGE;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayUntil, Quantity};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Waltz of Rage: Target creature you control deals damage equal to its power to each other creature. Until end of turn, whenever a creature you control dies, exile the top card of your library. You may play it until the end of your next turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(WALTZ_OF_RAGE, "Waltz of Rage", "{3}{R}{R}").spell(
        vec![TargetSpec::creature().you_control()],
        Effect::seq(vec![
            Effect::DealDamage {
                from: Objects::Target(0),
                to: DamageTo::Each(ObjectFilter::creature().other_than_target(0)),
                amount: Amount::Quantity {
                    of: Objects::Target(0),
                    what: Quantity::Power,
                },
            },
            // Rule 603.7b: until end of turn, each time a creature you control dies.
            Effect::delayed(
                DelayedAt::WheneverThisTurn(Box::new(Trigger::dies(creatures_you_control()))),
                may_play_top(1, None, PlayUntil::EndOfYourNextTurn),
            )
            .this_turn(),
        ]),
    )
}
