use crate::helpers::*;
use crate::ids::ANCESTRAL_VENGEANCE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Ancestral Vengeance: Enchant creature
// When this Aura enters, put a +1/+1 counter on target creature you control.
// Enchanted creature gets -1/-1.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        ANCESTRAL_VENGEANCE,
        "Ancestral Vengeance",
        "{B}{B}",
        ObjectFilter::creature(),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature().you_control()],
            plus_one_counter(Objects::Target(0)),
        )
        .with_text("When this Aura enters, put a +1/+1 counter on target creature you control."),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), -1, -1))
}
