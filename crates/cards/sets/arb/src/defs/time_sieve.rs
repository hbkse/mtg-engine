use crate::ids::TIME_SIEVE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Time Sieve: {T}, Sacrifice five artifacts: Take an extra turn after this one.
pub fn card() -> CardDefinition {
    let artifact = || {
        ObjectFilter::permanent()
            .with_type(CardType::Artifact)
            .you_control()
    };
    CardDefinition::artifact(TIME_SIEVE, "Time Sieve", "{U}{B}").with_ability(
        Ability::activated(
            vec![
                Cost::Tap,
                Cost::SacrificeMatching(artifact()),
                Cost::SacrificeMatching(artifact()),
                Cost::SacrificeMatching(artifact()),
                Cost::SacrificeMatching(artifact()),
                Cost::SacrificeMatching(artifact()),
            ],
            vec![],
            Effect::ExtraTurn {
                player: PlayerRef::Controller,
                rules: vec![],
            },
        )
        .with_text("{T}, Sacrifice five artifacts: Take an extra turn after this one."),
    )
}
