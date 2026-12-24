use crate::ids::RAVENOUS_LINDWURM;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Ravenous Lindwurm: When this creature enters, you gain 4 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAVENOUS_LINDWURM,
        "Ravenous Lindwurm",
        "{4}{G}{G}",
        &["Wurm"],
        6,
        6,
    )
    .with_ability(
        Ability::when_enters(Effect::gain_life(4))
            .with_text("When this creature enters, you gain 4 life."),
    )
}
