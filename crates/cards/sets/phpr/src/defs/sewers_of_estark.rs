use crate::ids::SEWERS_OF_ESTARK;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, DamageShield, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Sewers of Estark: Choose target creature. If it's attacking, it can't be blocked this turn. If it's blocking, prevent all combat damage that would be dealt this combat by it and each creature it's blocking.
pub fn card() -> CardDefinition {
    let target_is = |filter: ObjectFilter| Condition::Matches {
        what: Objects::Target(0),
        filter,
    };
    // Rule 611.2c: preventing damage changes no characteristics, so the
    // creatures it's blocking are judged as the damage would be dealt.
    let blocked_by_it = DamageShield {
        any_recipient: true,
        ..DamageShield::to(DamageTo::Several(vec![]))
    }
    .from_sources(
        ObjectFilter::creature()
            .being_blocked_by(ObjectFilter::creature().with(Predicate::IsTarget(0))),
    )
    .combat();
    CardDefinition::instant(SEWERS_OF_ESTARK, "Sewers of Estark", "{2}{B}{B}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            // Both checked as it resolves (ruling).
            Effect::when(
                target_is(ObjectFilter::creature().attacking()),
                Effect::restrict(Objects::Target(0), Restriction::CantBeBlocked),
            ),
            Effect::when(
                target_is(ObjectFilter::creature().is_blocking()),
                Effect::UntilEndOfCombat(Box::new(Effect::seq(vec![
                    DamageShield::dealt_by(Objects::Target(0)).combat().effect(),
                    blocked_by_it.effect(),
                ]))),
            ),
        ]),
    )
}
