use crate::ids::DROMAD_PUREBRED;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Dromad Purebred: Whenever this creature is dealt damage, you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DROMAD_PUREBRED,
        "Dromad Purebred",
        "{4}{W}",
        &["Camel", "Beast"],
        1,
        5,
    )
    .with_ability(
        Ability::triggered(
            Trigger::dealt_damage(ObjectFilter::attached_self()),
            vec![],
            Effect::gain_life(1),
        )
        .with_text("Whenever this creature is dealt damage, you gain 1 life."),
    )
}
