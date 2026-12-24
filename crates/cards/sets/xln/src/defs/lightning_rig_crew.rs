use crate::helpers::*;
use crate::ids::LIGHTNING_RIG_CREW;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Lightning-Rig Crew: {T}: This creature deals 1 damage to each opponent.
// Whenever you cast a Pirate spell, untap this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LIGHTNING_RIG_CREW,
        "Lightning-Rig Crew",
        "{2}{R}",
        &["Goblin", "Pirate"],
        0,
        5,
    )
    .with_ability(
        Ability::activated(vec![Cost::Tap], vec![], damage_each_opponent(1))
            .with_text("{T}: This creature deals 1 damage to each opponent."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell().subtype("Pirate")),
            vec![],
            Effect::Untap(Objects::This),
        )
        .with_text("Whenever you cast a Pirate spell, untap this creature."),
    )
}
