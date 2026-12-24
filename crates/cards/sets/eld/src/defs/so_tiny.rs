use crate::helpers::*;
use crate::ids::SO_TINY;
use mtg_engine_core::ability::{Ability, Keyword::Flash, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// So Tiny: Flash
// Enchant creature
// Enchanted creature gets -2/-0. It gets -6/-0 instead as long as its controller has seven or more cards in their graveyard.
pub fn card() -> CardDefinition {
    let seven = || Condition::AmountAtLeast {
        amount: count(
            ObjectFilter::card_in_graveyard().owned_by(ControllerFilter::ControllerOfAttached),
        ),
        n: 7,
    };
    let shrink = |n: i32| StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached(),
        power: Amount::Fixed(-n),
        toughness: Amount::Fixed(0),
    };
    CardDefinition::aura(SO_TINY, "So Tiny", "{U}", ObjectFilter::creature())
        .with_keywords(&[Flash])
        // "Instead": two exclusive conditions.
        .with_ability(Ability::as_long_as(
            Condition::Not(Box::new(seven())),
            shrink(2),
        ))
        .with_ability(Ability::as_long_as(seven(), shrink(6)))
}
