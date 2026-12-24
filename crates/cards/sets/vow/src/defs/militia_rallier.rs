use crate::ids::MILITIA_RALLIER;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Militia Rallier: This creature can't attack alone.
// Whenever this creature attacks, untap target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MILITIA_RALLIER,
        "Militia Rallier",
        "{2}{W}",
        &["Human", "Soldier"],
        3,
        3,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::cant_attack_alone(),
    }))
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::creature()],
            Effect::Untap(Objects::Target(0)),
        )
        .with_text("Whenever this creature attacks, untap target creature."),
    )
}
