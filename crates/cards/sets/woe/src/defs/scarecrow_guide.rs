use crate::helpers::*;
use crate::ids::SCARECROW_GUIDE;
use mtg_engine_core::ability::Keyword::Reach;
use mtg_engine_core::ability::{Ability, ActivatedAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, ManaProduce};

// Scarecrow Guide: Reach
// {1}: Add one mana of any color. Activate only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SCARECROW_GUIDE,
        "Scarecrow Guide",
        "{2}",
        &["Scarecrow"],
        2,
        1,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Reach])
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
