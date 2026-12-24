use crate::helpers::*;
use crate::ids::DELIFS_CUBE;
use mtg_engine_core::ability::{Ability, Cost, Restriction, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Delif's Cube: {2}, {T}: This turn, when target creature you control attacks and isn't blocked, it assigns no combat damage this turn and you put a cube counter on this artifact.
// {2}, Remove a cube counter from this artifact: Regenerate target creature.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(DELIFS_CUBE, "Delif's Cube", "{1}")
        .with_ability(
            Ability::activated(
                vec![mana("{2}"), Cost::Tap],
                vec![TargetSpec::creature().you_control()],
                Effect::delayed(
                    DelayedAt::WheneverThisTurn(Box::new(Trigger::AttacksAndIsntBlocked(
                        ObjectFilter::creature().among(Objects::Target(0)),
                    ))),
                    Effect::seq(vec![
                        Effect::restrict(Objects::Target(0), Restriction::AssignsNoCombatDamage),
                        put_counters(Objects::This, named("cube"), 1),
                    ]),
                ),
            )
            .with_text("{2}, {T}: This turn, when target creature you control attacks and isn't blocked, it assigns no combat damage this turn and you put a cube counter on this artifact."),
        )
        .with_ability(
            Ability::activated(
                vec![
                    mana("{2}"),
                    Cost::RemoveCounters {
                        counter: named("cube"),
                        count: 1,
                    },
                ],
                vec![TargetSpec::creature()],
                Effect::regenerate(Objects::Target(0)),
            )
            .with_text("{2}, Remove a cube counter from this artifact: Regenerate target creature."),
        )
}
