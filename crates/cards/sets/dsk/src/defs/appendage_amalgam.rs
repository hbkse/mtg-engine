use crate::ids::APPENDAGE_AMALGAM;
use mtg_engine_core::ability::{Ability, Keyword::Flash};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;

// Appendage Amalgam: Flash
// Whenever this creature attacks, surveil 1. (Look at the top card of your library. You may put it into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        APPENDAGE_AMALGAM,
        "Appendage Amalgam",
        "{2}{B}",
        &["Horror"],
        3,
        2,
    )
    .also_type(CardType::Enchantment)
    .with_keywords(&[Flash])
    .with_ability(
        Ability::when_attacks(Effect::surveil(1))
            .with_text("Whenever this creature attacks, surveil 1."),
    )
}
