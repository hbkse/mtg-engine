use crate::helpers::*;
use crate::ids::GOBLIN_TOMB_RAIDER;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Goblin Tomb Raider: As long as you control an artifact, this creature gets +1/+0 and has haste.
pub fn card() -> CardDefinition {
    let artifact = || {
        you_control_one(
            ObjectFilter::permanent()
                .with_type(CardType::Artifact)
                .you_control(),
        )
    };
    CardDefinition::creature(
        GOBLIN_TOMB_RAIDER,
        "Goblin Tomb Raider",
        "{R}",
        &["Goblin", "Pirate"],
        1,
        2,
    )
    .with_ability(self_static(
        artifact(),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(1),
            toughness: Amount::Fixed(0),
        },
    ))
    .with_ability(self_static(
        artifact(),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Haste)),
        },
    ))
}
