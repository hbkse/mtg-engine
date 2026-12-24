use crate::helpers::*;
use crate::ids::BERSERKERS_ONSLAUGHT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Berserkers' Onslaught: Attacking creatures you control have double strike.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(BERSERKERS_ONSLAUGHT, "Berserkers' Onslaught", "{3}{R}{R}")
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: creatures_you_control().attacking(),
            ability: Box::new(Ability::Keyword(Keyword::DoubleStrike)),
        }))
}
