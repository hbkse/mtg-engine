use crate::helpers::*;
use crate::ids::KRARK_CLAN_ENGINEERS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType::Artifact;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Krark-Clan Engineers: {R}, Sacrifice two artifacts: Destroy target artifact.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KRARK_CLAN_ENGINEERS,
        "Krark-Clan Engineers",
        "{3}{R}",
        &["Goblin", "Artificer"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{R}"),
                Cost::SacrificeMatching(artifact()),
                Cost::SacrificeMatching(artifact()),
            ],
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(Artifact),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("{R}, Sacrifice two artifacts: Destroy target artifact."),
    )
}
