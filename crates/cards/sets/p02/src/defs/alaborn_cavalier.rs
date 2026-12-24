use crate::ids::ALABORN_CAVALIER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Alaborn Cavalier: Whenever this creature attacks, you may tap target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ALABORN_CAVALIER,
        "Alaborn Cavalier",
        "{2}{W}{W}",
        &["Human", "Knight"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::creature()],
            Effect::Optional {
                effect: Box::new(Effect::Tap(Objects::Target(0))),
            },
        )
        .with_text("Whenever this creature attacks, you may tap target creature."),
    )
}
