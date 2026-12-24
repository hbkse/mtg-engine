use crate::ids::SPONTANEOUS_ARTIST;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Haste};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Spontaneous Artist: When this creature enters, you get {E} (an energy counter).
// Pay {E}: Target creature gains haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPONTANEOUS_ARTIST,
        "Spontaneous Artist",
        "{3}{R}",
        &["Human", "Rogue"],
        3,
        3,
    )
    .with_ability(
        Ability::when_enters(Effect::energy(PlayerRef::Controller, 1))
            .with_text("When this creature enters, you get {E} (an energy counter)."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::PayEnergy(1)],
            vec![TargetSpec::creature()],
            Effect::gain_keyword(Objects::Target(0), Haste),
        )
        .with_text("Pay {E}: Target creature gains haste until end of turn."),
    )
}
