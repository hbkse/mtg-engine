use crate::helpers::*;
use crate::ids::GUARDIAN_BEAST;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Guardian Beast: As long as this creature is untapped, noncreature artifacts you control can't be enchanted, they have indestructible, and other players can't gain control of them. This effect doesn't remove Auras already attached to those artifacts.
pub fn card() -> CardDefinition {
    let theirs = || {
        ObjectFilter::permanent()
            .with_type(CardType::Artifact)
            .not_type(CardType::Creature)
            .you_control()
    };
    let untapped = || one_exists(ObjectFilter::attached_self().tapped(false));
    CardDefinition::creature(GUARDIAN_BEAST, "Guardian Beast", "{3}{B}", &["Beast"], 2, 4)
        .with_ability(Ability::as_long_as(
            untapped(),
            StaticAbility::CantBeEnchanted {
                filter: theirs(),
                by: ObjectFilter::in_zone(FilterZone::Any),
                keeps_attached: true,
            },
        ))
        .with_ability(Ability::as_long_as(
            untapped(),
            StaticAbility::GrantAbility {
                filter: theirs(),
                ability: Box::new(Ability::Keyword(Keyword::Indestructible)),
            },
        ))
        .with_ability(Ability::as_long_as(
            untapped(),
            StaticAbility::CantGainControl {
                what: theirs(),
                who: Who::Opponent,
            },
        ))
}
