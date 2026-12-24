use crate::ids::FLANKING_TROOPS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Flanking Troops: Whenever this creature attacks, you may tap target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FLANKING_TROOPS,
        "Flanking Troops",
        "{2}{W}{W}",
        &["Human", "Soldier"],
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
