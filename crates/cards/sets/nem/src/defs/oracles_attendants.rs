use crate::ids::ORACLES_ATTENDANTS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageShield, DamageTo};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Oracle's Attendants: {T}: All damage that would be dealt to target creature this turn by a source of your choice is dealt to this creature instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ORACLES_ATTENDANTS,
        "Oracle's Attendants",
        "{3}{W}",
        &["Human", "Soldier"],
        1,
        5,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::creature()],
            DamageShield::to(DamageTo::Target(0))
                .redirect_to(DamageTo::Each(ObjectFilter::attached_self()))
                .from_chosen_source(ObjectFilter::permanent()),
        )
        .with_text("{T}: All damage that would be dealt to target creature this turn by a source of your choice is dealt to this creature instead."),
    )
}
