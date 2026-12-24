use crate::helpers::*;
use crate::ids::SILENT_ASSASSIN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Silent Assassin: {3}{B}: Destroy target blocking creature at end of combat.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SILENT_ASSASSIN,
        "Silent Assassin",
        "{B}{B}",
        &["Human", "Mercenary", "Assassin"],
        2,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{3}{B}")],
            // A blocking creature (509.1g) is one in combat that isn't
            // attacking.
            vec![TargetSpec::object(
                ObjectFilter::creature()
                    .in_combat()
                    .with(Predicate::Not(Box::new(Predicate::Attacking))),
            )],
            Effect::delayed(DelayedAt::EndOfCombat, Effect::Destroy(Objects::Target(0))),
        )
        .with_text("{3}{B}: Destroy target blocking creature at end of combat."),
    )
}
