use crate::ids::SILUMGAR_BUTCHER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Silumgar Butcher: Exploit (When this creature enters, you may sacrifice a creature.)
// When this creature exploits a creature, target creature gets -3/-3 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SILUMGAR_BUTCHER,
        "Silumgar Butcher",
        "{4}{B}",
        &["Zombie", "Djinn"],
        3,
        3,
    )
    .with_ability(Ability::exploit())
    .with_ability(
        Ability::triggered(
            Trigger::exploits(ObjectFilter::creature()),
            vec![TargetSpec::creature()],
            Effect::pump(0, -3, -3),
        )
        .with_text(
            "When this creature exploits a creature, target creature gets -3/-3 until end of turn.",
        ),
    )
}
