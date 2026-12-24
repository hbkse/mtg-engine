use crate::helpers::*;
use crate::ids::SHIRE_SCARECROW;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Keyword};
use mtg_engine_core::card::*;
use mtg_engine_core::effect::{Effect, ManaProduce};

// Shire Scarecrow: Defender
// {1}: Add one mana of any color. Activate only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHIRE_SCARECROW,
        "Shire Scarecrow",
        "{2}",
        &["Scarecrow"],
        0,
        3,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Defender])
    .with_ability(Ability::Activated(ActivatedAbility {
        mana_ability: true,
        once_per_turn: true,
        ..ActivatedAbility::new(
            vec![mana("{1}")],
            vec![],
            Effect::produce(ManaProduce::Choice {
                options: all_colors(),
                count: 1,
            }),
        )
    }))
}
