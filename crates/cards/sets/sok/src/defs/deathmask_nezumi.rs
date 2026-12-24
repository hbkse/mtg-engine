use crate::helpers::*;
use crate::ids::DEATHMASK_NEZUMI;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Deathmask Nezumi: As long as you have seven or more cards in hand, this creature gets +2/+1 and has fear. (It can't be blocked except by artifact creatures and/or black creatures.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEATHMASK_NEZUMI,
        "Deathmask Nezumi",
        "{2}{B}",
        &["Rat", "Shaman"],
        2,
        2,
    )
    .with_ability(self_static(
        cards_in_hand_at_least(7),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(2),
            toughness: Amount::Fixed(1),
        },
    ))
    .with_ability(self_static(
        cards_in_hand_at_least(7),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Fear)),
        },
    ))
}
