use crate::ids::DELIFS_CONE;
use mtg_engine_core::ability::{Ability, Cost, Restriction, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Delif's Cone: {T}, Sacrifice this artifact: This turn, when target creature you control attacks and isn't blocked, you may gain life equal to its power. If you do, it assigns no combat damage this turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(DELIFS_CONE, "Delif's Cone", "{0}").with_ability(
        Ability::activated(
            vec![Cost::Tap, Cost::SacrificeThis],
            vec![TargetSpec::creature().you_control()],
            Effect::delayed(
                DelayedAt::WheneverThisTurn(Box::new(Trigger::AttacksAndIsntBlocked(
                    ObjectFilter::creature().among(Objects::Target(0)),
                ))),
                Effect::Optional {
                    effect: Box::new(Effect::seq(vec![
                        Effect::GainLife {
                            player: PlayerRef::Controller,
                            amount: Amount::Quantity {
                                of: Objects::Target(0),
                                what: Quantity::Power,
                            },
                        },
                        Effect::restrict(Objects::Target(0), Restriction::AssignsNoCombatDamage),
                    ])),
                },
            ),
        )
        .with_text("{T}, Sacrifice this artifact: This turn, when target creature you control attacks and isn't blocked, you may gain life equal to its power. If you do, it assigns no combat damage this turn."),
    )
}
