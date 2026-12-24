use crate::helpers::*;
use crate::ids::SLOBAD_GOBLIN_TINKERER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Slobad, Goblin Tinkerer: Sacrifice an artifact: Target artifact gains indestructible until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SLOBAD_GOBLIN_TINKERER,
        "Slobad, Goblin Tinkerer",
        "{1}{R}",
        &["Goblin", "Artificer"],
        1,
        2,
    )
    .legendary()
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeMatching(artifact().you_control())],
            vec![TargetSpec::object(artifact())],
            Effect::gain_keyword(Objects::Target(0), Keyword::Indestructible),
        )
        .with_text(
            "Sacrifice an artifact: Target artifact gains indestructible until end of turn.",
        ),
    )
}
