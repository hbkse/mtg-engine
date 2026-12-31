use crate::helpers::*;
use crate::ids::BASANDRA_BATTLE_SERAPH;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Basandra, Battle Seraph: Flying
// Players can't cast spells during combat.
// {R}: Target creature attacks this turn if able.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BASANDRA_BATTLE_SERAPH,
        "Basandra, Battle Seraph",
        "{3}{R}{W}",
        &["Angel"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(self_static(
        Condition::DuringCombat {
            before_blockers: false,
        },
        StaticAbility::CantCast {
            spells: ObjectFilter::spell(),
            casters: Who::Any,
        },
    ))
    .with_ability(
        Ability::activated(
            vec![mana("{R}")],
            vec![TargetSpec::creature()],
            Effect::restrict(Objects::Target(0), Restriction::attacks_this_turn_if_able()),
        )
        .with_text("{R}: Target creature attacks this turn if able."),
    )
}
