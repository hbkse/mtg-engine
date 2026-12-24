use crate::helpers::*;
use crate::ids::TOWERING_VIEWPOINT;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Towering Viewpoint: Defender, reach
// Leap of Faith — {3}: Target creature gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TOWERING_VIEWPOINT,
        "Towering Viewpoint",
        "{2}",
        &["Wall"],
        0,
        4,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Defender, Keyword::Reach])
    .with_ability(
        Ability::activated(
            vec![mana("{3}")],
            vec![TargetSpec::creature()],
            Effect::gain_keyword(Objects::Target(0), Keyword::Flying),
        )
        .with_text("Leap of Faith — {3}: Target creature gains flying until end of turn."),
    )
}
