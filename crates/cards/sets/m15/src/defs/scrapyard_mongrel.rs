use crate::helpers::*;
use crate::ids::SCRAPYARD_MONGREL;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Scrapyard Mongrel: As long as you control an artifact, this creature gets +2/+0 and has trample. (It can deal excess combat damage to the player or planeswalker it's attacking.)
pub fn card() -> CardDefinition {
    let artifact = || {
        you_control_one(
            ObjectFilter::permanent()
                .with_type(CardType::Artifact)
                .you_control(),
        )
    };
    CardDefinition::creature(
        SCRAPYARD_MONGREL,
        "Scrapyard Mongrel",
        "{3}{R}",
        &["Dog"],
        3,
        3,
    )
    .with_ability(self_static(
        artifact(),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(2),
            toughness: Amount::Fixed(0),
        },
    ))
    .with_ability(self_static(
        artifact(),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Trample)),
        },
    ))
}
