use crate::helpers::ice_age::*;
use crate::helpers::*;
use crate::ids::FORCE_OF_VIRTUE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::mana::Color;

// Force of Virtue: If it's not your turn, you may exile a white card from your hand rather than pay this spell's mana cost.
// Flash
// Creatures you control get +1/+1.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(FORCE_OF_VIRTUE, "Force of Virtue", "{2}{W}{W}")
        .with_ability(pitch_on_others_turns(Color::White))
        .with_keywords(&[Keyword::Flash])
        .with_ability(Ability::anthem(creatures_you_control(), 1, 1))
}
