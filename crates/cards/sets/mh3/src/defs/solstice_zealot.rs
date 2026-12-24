use crate::ids::SOLSTICE_ZEALOT;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Solstice Zealot: When this creature enters, you get {E}{E} (two energy counters).
// {T}, Pay {E}: Tap target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SOLSTICE_ZEALOT,
        "Solstice Zealot",
        "{2}{W}",
        &["Rhino", "Cleric"],
        2,
        3,
    )
    .with_ability(
        Ability::when_enters(Effect::energy(PlayerRef::Controller, 2))
            .with_text("When this creature enters, you get {E}{E} (two energy counters)."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap, Cost::PayEnergy(1)],
            vec![TargetSpec::creature()],
            Effect::Tap(Objects::Target(0)),
        )
        .with_text("{T}, Pay {E}: Tap target creature."),
    )
}
