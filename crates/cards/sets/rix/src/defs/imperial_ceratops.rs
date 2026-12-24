use crate::ids::IMPERIAL_CERATOPS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Imperial Ceratops: Enrage — Whenever this creature is dealt damage, you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        IMPERIAL_CERATOPS,
        "Imperial Ceratops",
        "{4}{W}",
        &["Dinosaur"],
        3,
        5,
    )
    .with_ability(
        Ability::triggered(
            Trigger::dealt_damage(ObjectFilter::attached_self()),
            vec![],
            Effect::gain_life(2),
        )
        .with_text("Enrage — Whenever this creature is dealt damage, you gain 2 life."),
    )
}
