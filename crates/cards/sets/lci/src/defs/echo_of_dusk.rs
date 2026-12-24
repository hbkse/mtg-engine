use crate::helpers::*;
use crate::ids::ECHO_OF_DUSK;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Echo of Dusk: Descend 4 — As long as there are four or more permanent cards in your graveyard, this creature gets +1/+1 and has lifelink.
pub fn card() -> CardDefinition {
    let descend = || Condition::AmountAtLeast {
        amount: count(permanent_card(FilterZone::Graveyard).you_control()),
        n: 4,
    };
    CardDefinition::creature(
        ECHO_OF_DUSK,
        "Echo of Dusk",
        "{1}{B}",
        &["Vampire", "Spirit"],
        2,
        2,
    )
    .with_ability(self_static(
        descend(),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(1),
            toughness: Amount::Fixed(1),
        },
    ))
    .with_ability(self_static(
        descend(),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Lifelink)),
        },
    ))
}
