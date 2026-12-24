use crate::ids::BERSERK;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, Quantity};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Berserk: Cast this spell only before the combat damage step.
// Target creature gains trample and gets +X/+0 until end of turn, where X is its power. At the beginning of the next end step, destroy that creature if it attacked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BERSERK, "Berserk", "{G}")
        // Rules 506.8d-e.
        .with_ability(Ability::CastOnly(Condition::BeforeCombatDamageStep))
        .spell(
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::gain_keyword(Objects::Target(0), Keyword::Trample),
                // Rule 608.2h: X is its power as this resolves.
                Effect::Pump {
                    what: Objects::Target(0),
                    power: Amount::Quantity {
                        of: Objects::Target(0),
                        what: Quantity::Power,
                    },
                    toughness: Amount::Fixed(0),
                },
                Effect::Delayed {
                    at: DelayedAt::NextEndStep,
                    effect: Box::new(Effect::when(
                        Condition::Matches {
                            what: Objects::Target(0),
                            filter: ObjectFilter::permanent().attacked_this_turn(),
                        },
                        Effect::Destroy(Objects::Target(0)),
                    )),
                    targets: vec![],
                    this_turn: false,
                },
            ]),
        )
}
