use crate::helpers::*;
use crate::ids::GROOMS_FINERY;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Groom's Finery: Equipped creature gets +2/+0. It gets an additional +0/+2 and has deathtouch as long as an Equipment named Bride's Gown is attached to a creature you control.
// Equip {2}
pub fn card() -> CardDefinition {
    let gown = || {
        you_control_one(
            ObjectFilter::permanent()
                .you_control()
                .named("Bride's Gown")
                .with(Predicate::AttachedTo(Box::new(
                    ObjectFilter::creature().you_control(),
                ))),
        )
    };
    CardDefinition::equipment(GROOMS_FINERY, "Groom's Finery", "{1}{B}", "{2}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 0))
        .with_ability(Ability::as_long_as(
            gown(),
            StaticAbility::ModifyPowerToughness {
                filter: ObjectFilter::attached(),
                power: Amount::Fixed(0),
                toughness: Amount::Fixed(2),
            },
        ))
        .with_ability(Ability::as_long_as(
            gown(),
            StaticAbility::GrantAbility {
                filter: ObjectFilter::attached(),
                ability: Box::new(Ability::Keyword(Keyword::Deathtouch)),
            },
        ))
}
