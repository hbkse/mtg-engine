use crate::helpers::*;
use crate::ids::LURKING_EVIL;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, PlayerRef};

// Lurking Evil: Pay half your life, rounded up: This enchantment becomes a 4/4 Phyrexian Horror creature with flying.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(LURKING_EVIL, "Lurking Evil", "{B}{B}{B}")
// Rule 119.4: with 0 or less life, half of it is 0.
.with_ability(Ability::activated(vec![Cost::PayLifeAmount(Amount::Half { of: Box::new(Amount::LifeOf(PlayerRef::Controller)), round_up: true })], vec![], becomes_creature(4, 4, &["Phyrexian", "Horror"], vec![Ability::Keyword(Keyword::Flying)])).with_text("Pay half your life, rounded up: This enchantment becomes a 4/4 Phyrexian Horror creature with flying."))
}
