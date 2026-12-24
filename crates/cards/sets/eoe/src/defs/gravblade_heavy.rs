use crate::helpers::*;
use crate::ids::GRAVBLADE_HEAVY;
use mtg_engine_core::ability::{Ability, Keyword::Deathtouch, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType::Artifact};
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Gravblade Heavy: As long as you control an artifact, this creature gets +1/+0 and has deathtouch.
pub fn card() -> CardDefinition {
    let artifact = || you_control_one(ObjectFilter::permanent().with_type(Artifact).you_control());
    CardDefinition::creature(
        GRAVBLADE_HEAVY,
        "Gravblade Heavy",
        "{3}{B}",
        &["Human", "Soldier"],
        3,
        4,
    )
    .with_ability(Ability::as_long_as(
        artifact(),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(1),
            toughness: Amount::Fixed(0),
        },
    ))
    .with_ability(Ability::as_long_as(
        artifact(),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Deathtouch)),
        },
    ))
}
