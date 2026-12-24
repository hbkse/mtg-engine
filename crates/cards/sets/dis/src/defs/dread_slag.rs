use crate::helpers::*;
use crate::ids::DREAD_SLAG;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Dread Slag: Trample
// This creature gets -4/-4 for each card in your hand.
pub fn card() -> CardDefinition {
    let per_card = || Amount::Scaled(Box::new(count(ObjectFilter::card_in_hand().you_own())), -4);
    CardDefinition::creature(DREAD_SLAG, "Dread Slag", "{3}{B}{R}", &["Horror"], 9, 9)
        .with_keywords(&[Keyword::Trample])
        .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: per_card(),
            toughness: per_card(),
        }))
}
