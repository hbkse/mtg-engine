use crate::ids::AETHERTORCH_RENEGADE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Aethertorch Renegade: When this creature enters, you get {E}{E}{E}{E} (four energy counters).
// {T}, Pay {E}{E}: This creature deals 1 damage to target creature.
// {T}, Pay eight {E}: This creature deals 6 damage to target player or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AETHERTORCH_RENEGADE,
        "Aethertorch Renegade",
        "{2}{R}",
        &["Human", "Rogue"],
        1,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::energy(PlayerRef::Controller, 4))
            .with_text("When this creature enters, you get {E}{E}{E}{E} (four energy counters)."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap, Cost::PayEnergy(2)],
            vec![TargetSpec::creature()],
            Effect::damage(1, 0),
        )
        .with_text("{T}, Pay {E}{E}: This creature deals 1 damage to target creature."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap, Cost::PayEnergy(8)],
            vec![TargetSpec::player_or_planeswalker()],
            Effect::damage(6, 0),
        )
        .with_text(
            "{T}, Pay eight {E}: This creature deals 6 damage to target player or planeswalker.",
        ),
    )
}
