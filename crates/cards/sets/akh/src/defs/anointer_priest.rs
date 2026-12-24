use crate::ids::ANOINTER_PRIEST;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Anointer Priest: Whenever a creature token you control enters, you gain 1 life.
// Embalm {3}{W} ({3}{W}, Exile this card from your graveyard: Create a token that's a copy of it, except it's a white Zombie Human Cleric with no mana cost. Embalm only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ANOINTER_PRIEST,
        "Anointer Priest",
        "{1}{W}",
        &["Human", "Cleric"],
        1,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::enters(ObjectFilter::creature().token(true).you_control()),
            vec![],
            Effect::gain_life(1),
        )
        .with_text("Whenever a creature token you control enters, you gain 1 life."),
    )
    .with_ability(Ability::embalm("{3}{W}"))
}
