use crate::helpers::*;
use crate::ids::FLORA_COLOSSUS;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Flora Colossus: Hexproof (This creature can't be the target of spells or abilities your opponents control.)
// Flora Colossus's power and toughness are each equal to the number of lands you control.
pub fn card() -> CardDefinition {
    let lands = || {
        count(
            ObjectFilter::permanent()
                .with_type(CardType::Land)
                .you_control(),
        )
    };
    CardDefinition::creature(
        FLORA_COLOSSUS,
        "Flora Colossus",
        "{5}{G}{G}",
        &["Treefolk"],
        0,
        0,
    )
    .star_pt(true, true)
    .with_keywords(&[Keyword::Hexproof])
    // Rule 604.3: a characteristic-defining ability.
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: lands(),
            toughness: lands(),
        },
    ))
}
