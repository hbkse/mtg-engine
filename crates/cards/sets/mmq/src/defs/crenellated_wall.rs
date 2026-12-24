use crate::ids::CRENELLATED_WALL;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Crenellated Wall: Defender (This creature can't attack.)
// {T}: Target creature gets +0/+4 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CRENELLATED_WALL, "Crenellated Wall", "{4}", &["Wall"], 0, 4)
        .also_type(CardType::Artifact)
        .with_keywords(&[Keyword::Defender])
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::creature()],
                Effect::pump(0, 0, 4),
            )
            .with_text("{T}: Target creature gets +0/+4 until end of turn."),
        )
}
