use crate::helpers::*;
use crate::ids::LOBBER_CREW;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Lobber Crew: Defender
// {T}: This creature deals 1 damage to each opponent.
// Whenever you cast a multicolored spell, untap this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LOBBER_CREW,
        "Lobber Crew",
        "{2}{R}",
        &["Goblin", "Warrior"],
        0,
        4,
    )
    .with_keywords(&[Keyword::Defender])
    .with_ability(
        Ability::activated(vec![Cost::Tap], vec![], each_opponent_damage(1))
            .with_text("{T}: This creature deals 1 damage to each opponent."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell().multicolored()),
            vec![],
            Effect::Untap(Objects::This),
        )
        .with_text("Whenever you cast a multicolored spell, untap this creature."),
    )
}
