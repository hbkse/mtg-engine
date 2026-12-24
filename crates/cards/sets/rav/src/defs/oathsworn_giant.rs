use crate::helpers::*;
use crate::ids::OATHSWORN_GIANT;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;

// Oathsworn Giant: Vigilance
// Other creatures you control get +0/+2 and have vigilance.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OATHSWORN_GIANT,
        "Oathsworn Giant",
        "{4}{W}{W}",
        &["Giant", "Soldier"],
        3,
        4,
    )
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: creatures_you_control().other(),
        power: Amount::Fixed(0),
        toughness: Amount::Fixed(2),
    }))
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: creatures_you_control().other(),
        ability: Box::new(Ability::Keyword(Keyword::Vigilance)),
    }))
}
