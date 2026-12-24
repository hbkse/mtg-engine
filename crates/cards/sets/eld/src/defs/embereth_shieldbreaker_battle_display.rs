use crate::ids::EMBERETH_SHIELDBREAKER_BATTLE_DISPLAY;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Embereth Shieldbreaker
// // Battle Display: Destroy target artifact. (Then exile this card. You may cast the creature later from exile.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EMBERETH_SHIELDBREAKER_BATTLE_DISPLAY,
        "Embereth Shieldbreaker",
        "{1}{R}",
        &["Human", "Knight"],
        2,
        1,
    )
    .with_adventure(
        CardDefinition::sorcery(
            EMBERETH_SHIELDBREAKER_BATTLE_DISPLAY,
            "Battle Display",
            "{R}",
        )
        .with_subtypes(&["Adventure"])
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Artifact),
            )],
            Effect::Destroy(Objects::Target(0)),
        ),
    )
}
