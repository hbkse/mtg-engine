use crate::helpers::*;
use crate::ids::GNARLED_SAGE;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Gnarled Sage: Reach (This creature can block creatures with flying.)
// As long as you've drawn two or more cards this turn, this creature gets +0/+2 and has vigilance. (Attacking doesn't cause it to tap.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GNARLED_SAGE,
        "Gnarled Sage",
        "{3}{G}{G}",
        &["Treefolk", "Druid"],
        4,
        4,
    )
    .with_keywords(&[Reach])
    .with_ability(self_static(
        drawn_two_this_turn(),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(0),
            toughness: Amount::Fixed(2),
        },
    ))
    .with_ability(self_static(
        drawn_two_this_turn(),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Vigilance)),
        },
    ))
}
