use crate::ids::RAVENOUS_DAGGERTOOTH;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Ravenous Daggertooth: Enrage — Whenever this creature is dealt damage, you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAVENOUS_DAGGERTOOTH,
        "Ravenous Daggertooth",
        "{2}{G}",
        &["Dinosaur"],
        3,
        2,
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
