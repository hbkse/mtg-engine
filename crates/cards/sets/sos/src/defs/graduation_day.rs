use crate::helpers::*;
use crate::ids::GRADUATION_DAY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Graduation Day: Repartee — Whenever you cast an instant or sorcery spell that targets a creature, put a +1/+1 counter on target creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(GRADUATION_DAY, "Graduation Day", "{W}").with_ability(
        Ability::triggered(
            repartee(),
            vec![TargetSpec::creature().you_control()],
            plus_one_counter_on(Objects::Target(0)),
        )
        .with_text("Repartee — Whenever you cast an instant or sorcery spell that targets a creature, put a +1/+1 counter on target creature you control."),
    )
}
