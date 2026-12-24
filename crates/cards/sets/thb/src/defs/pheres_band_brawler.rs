use crate::ids::PHERES_BAND_BRAWLER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Pheres-Band Brawler: When this creature enters, it fights up to one target creature you don't control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PHERES_BAND_BRAWLER,
        "Pheres-Band Brawler",
        "{4}{G}{G}",
        &["Centaur", "Warrior"],
        4,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature().opponent_controls().optional()],
            Effect::Fight {
                a: Objects::This,
                b: Objects::Target(0),
            },
        )
        .with_text(
            "When this creature enters, it fights up to one target creature you don't control.",
        ),
    )
}
