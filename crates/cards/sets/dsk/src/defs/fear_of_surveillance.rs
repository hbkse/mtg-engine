use crate::ids::FEAR_OF_SURVEILLANCE;
use mtg_engine_core::ability::{Ability, Keyword::Vigilance};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;

// Fear of Surveillance: Vigilance
// Whenever this creature attacks, surveil 1. (Look at the top card of your library. You may put it into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FEAR_OF_SURVEILLANCE,
        "Fear of Surveillance",
        "{1}{W}",
        &["Nightmare"],
        2,
        2,
    )
    .also_type(CardType::Enchantment)
    .with_keywords(&[Vigilance])
    .with_ability(
        Ability::when_attacks(Effect::surveil(1))
            .with_text("Whenever this creature attacks, surveil 1."),
    )
}
