use crate::helpers::*;
use crate::ids::LAURINE_THE_DIVERSION;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Laurine, the Diversion: Partner with Kamber, the Plunderer (When this creature enters, target player may put Kamber into their hand from their library, then shuffle.)
// First strike
// {2}, Sacrifice an artifact or creature: Goad target creature. (Until your next turn, that creature attacks each combat if able and attacks a player other than you if able.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LAURINE_THE_DIVERSION,
        "Laurine, the Diversion",
        "{2}{R}",
        &["Human", "Rogue"],
        3,
        3,
    )
    .legendary()
    // Rule 702.124j.
    .partner_with("Kamber, the Plunderer")
    .with_keywords(&[Keyword::FirstStrike])
    .with_ability(
        Ability::activated(
            vec![
                mana("{2}"),
                Cost::SacrificeMatching(artifact_or_creature()),
            ],
            vec![TargetSpec::creature()],
            Effect::goad(Objects::Target(0)),
        )
        .with_text("{2}, Sacrifice an artifact or creature: Goad target creature. (Until your next turn, that creature attacks each combat if able and attacks a player other than you if able.)"),
    )
}
