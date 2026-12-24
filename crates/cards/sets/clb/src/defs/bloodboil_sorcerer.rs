use crate::helpers::*;
use crate::ids::BLOODBOIL_SORCERER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Bloodboil Sorcerer: When this creature enters, you take the initiative.
// Crown of Madness — {1}{R}, Sacrifice an artifact or creature: Goad target creature. (Until your next turn, that creature attacks each combat if able and attacks a player other than you if able.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLOODBOIL_SORCERER,
        "Bloodboil Sorcerer",
        "{3}{R}",
        &["Human", "Shaman", "Sorcerer"],
        3,
        3,
    )
    .with_ability(
        Ability::when_enters(Effect::take_the_initiative())
            .with_text("When this creature enters, you take the initiative."),
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{1}{R}"),
                Cost::SacrificeMatching(artifact_or_creature()),
            ],
            vec![TargetSpec::creature()],
            Effect::goad(Objects::Target(0)),
        )
        .with_text(
            "Crown of Madness — {1}{R}, Sacrifice an artifact or creature: Goad target creature.",
        ),
    )
}
