use crate::ids::TROVE_TRACKER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Trove Tracker: When this creature dies, draw a card.
// Encore {5}{U}{U} ({5}{U}{U}, Exile this card from your graveyard: For each opponent, create a token copy that attacks that opponent this turn if able. They gain haste. Sacrifice them at the beginning of the next end step. Activate only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TROVE_TRACKER,
        "Trove Tracker",
        "{2}{U}",
        &["Human", "Pirate"],
        2,
        2,
    )
    .with_ability(
        Ability::when_dies(Effect::draw(1)).with_text("When this creature dies, draw a card."),
    )
    .with_ability(Ability::encore("{5}{U}{U}"))
}
