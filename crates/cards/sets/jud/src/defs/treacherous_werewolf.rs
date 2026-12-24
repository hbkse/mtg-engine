use crate::helpers::*;
use crate::ids::TREACHEROUS_WEREWOLF;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;

// Treacherous Werewolf: Threshold — As long as there are seven or more cards in your graveyard, this creature gets +2/+2 and has "When this creature dies, you lose 4 life."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TREACHEROUS_WEREWOLF,
        "Treacherous Werewolf",
        "{2}{B}",
        &["Werewolf", "Minion"],
        2,
        2,
    )
    .with_ability(threshold_pump(2, 2))
    // Rule 603.10a: it has the ability only if threshold held before it died.
    .with_ability(threshold_has(
        Ability::when_dies(lose(4, PlayerRef::Controller))
            .with_text("When this creature dies, you lose 4 life."),
    ))
}
