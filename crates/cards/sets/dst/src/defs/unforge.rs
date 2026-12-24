use crate::helpers::*;
use crate::ids::UNFORGE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::DamageTo;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::Predicate;
use mtg_engine_core::target::TargetSpec;

// Unforge: Destroy target Equipment. If that Equipment was attached to a creature, Unforge deals 2 damage to that creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(UNFORGE, "Unforge", "{2}{R}").spell(
        vec![TargetSpec::object(equipment())],
        Effect::seq(vec![
            // Rule 608.2h: what it was attached to as it was destroyed.
            Effect::call(
                "bearer",
                Objects::Matching(
                    ObjectFilter::creature()
                        .has_attached(ObjectFilter::permanent().with(Predicate::IsTarget(0))),
                ),
            ),
            Effect::Destroy(Objects::Target(0)),
            Effect::damage(
                2,
                DamageTo::Each(ObjectFilter::creature().among(Objects::named("bearer"))),
            ),
        ]),
    )
}
