use crate::helpers::*;
use crate::ids::TETSUO_UMEZAWA;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Tetsuo Umezawa: Tetsuo Umezawa can't be the target of Aura spells.
// {U}{B}{B}{R}, {T}: Destroy target tapped or blocking creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TETSUO_UMEZAWA,
        "Tetsuo Umezawa",
        "{U}{B}{R}",
        &["Human", "Archer"],
        3,
        3,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::CantBeTargeted {
        filter: ObjectFilter::attached_self(),
        spells: Some(ObjectFilter::spell().subtype("Aura")),
        abilities: None,
    }))
    .with_ability(
        Ability::activated(
            vec![mana("{U}{B}{B}{R}"), Cost::Tap],
            vec![TargetSpec::object(ObjectFilter::creature().with(
                Predicate::AnyOf(vec![
                    ObjectFilter::creature().tapped(true),
                    ObjectFilter::creature().is_blocking(),
                ]),
            ))],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("{U}{B}{B}{R}, {T}: Destroy target tapped or blocking creature."),
    )
}
