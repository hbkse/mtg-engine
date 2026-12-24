use crate::helpers::*;
use crate::ids::AERIAL_ENGINEER;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Aerial Engineer: As long as you control an artifact, this creature gets +2/+0 and has flying.
pub fn card() -> CardDefinition {
    let artifact = || {
        you_control_one(
            ObjectFilter::permanent()
                .with_type(CardType::Artifact)
                .you_control(),
        )
    };
    CardDefinition::creature(
        AERIAL_ENGINEER,
        "Aerial Engineer",
        "{2}{W}{U}",
        &["Human", "Artificer"],
        2,
        4,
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
            ability: Box::new(Ability::Keyword(Keyword::Flying)),
        },
    ))
}
