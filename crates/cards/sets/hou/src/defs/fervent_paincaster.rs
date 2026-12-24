use crate::ids::FERVENT_PAINCASTER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Fervent Paincaster: {T}: This creature deals 1 damage to target player or planeswalker.
// {T}, Exert this creature: It deals 1 damage to target creature. (An exerted creature won't untap during your next untap step.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FERVENT_PAINCASTER,
        "Fervent Paincaster",
        "{2}{R}",
        &["Human", "Wizard"],
        3,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::player_or_planeswalker()],
            Effect::damage(1, 0),
        )
        .with_text("{T}: This creature deals 1 damage to target player or planeswalker."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap, Cost::ExertThis],
            vec![TargetSpec::creature()],
            Effect::damage(1, 0),
        )
        .with_text("{T}, Exert this creature: It deals 1 damage to target creature."),
    )
}
