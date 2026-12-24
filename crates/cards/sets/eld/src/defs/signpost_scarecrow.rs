use crate::helpers::*;
use crate::ids::SIGNPOST_SCARECROW;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Keyword::*};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, ManaProduce};

// Signpost Scarecrow: Vigilance
// {2}: Add one mana of any color.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SIGNPOST_SCARECROW,
        "Signpost Scarecrow",
        "{4}",
        &["Scarecrow"],
        2,
        4,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Vigilance])
    .with_ability(Ability::Activated(ActivatedAbility {
        mana_ability: true,
        ..ActivatedAbility::new(
            vec![mana("{2}")],
            vec![],
            Effect::produce(ManaProduce::Choice {
                options: all_colors(),
                count: 1,
            }),
        )
    }))
}
