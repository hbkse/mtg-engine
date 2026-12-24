use crate::helpers::*;
use crate::ids::RAKSHA_GOLDEN_CUB;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;

// Raksha Golden Cub: Vigilance
// As long as Raksha Golden Cub is equipped, Cat creatures you control get +2/+2 and have double strike.
pub fn card() -> CardDefinition {
    let cats = || creatures_you_control().subtype("Cat");
    CardDefinition::creature(
        RAKSHA_GOLDEN_CUB,
        "Raksha Golden Cub",
        "{5}{W}{W}",
        &["Cat", "Soldier"],
        3,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(while_equipped(StaticAbility::ModifyPowerToughness {
        filter: cats(),
        power: Amount::Fixed(2),
        toughness: Amount::Fixed(2),
    }))
    .with_ability(while_equipped(StaticAbility::GrantAbility {
        filter: cats(),
        ability: Box::new(Ability::Keyword(Keyword::DoubleStrike)),
    }))
}
