use crate::helpers::*;
use crate::ids::FREEWIND_EQUENAUT;
use mtg_engine_core::ability::{Ability, Cost, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Freewind Equenaut: Flying
// As long as this creature is enchanted, it has "{T}: This creature deals 2 damage to target attacking or blocking creature."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FREEWIND_EQUENAUT,
        "Freewind Equenaut",
        "{2}{W}",
        &["Human", "Archer"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(self_static(
        Condition::Matches {
            what: Objects::This,
            filter: ObjectFilter::creature().enchanted(true),
        },
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(
                Ability::activated(
                    vec![Cost::Tap],
                    vec![TargetSpec::object(ObjectFilter::creature().any_of(vec![
                        ObjectFilter::creature().attacking(),
                        ObjectFilter::creature().is_blocking(),
                    ]))],
                    Effect::damage(2, 0),
                )
                .with_text(
                    "{T}: This creature deals 2 damage to target attacking or blocking creature.",
                ),
            ),
        },
    ))
}
