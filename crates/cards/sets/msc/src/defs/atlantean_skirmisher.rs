use crate::ids::ATLANTEAN_SKIRMISHER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Atlantean Skirmisher: Whenever this creature attacks, it connives. (Draw a card, then discard a card. If you discarded a nonland card, put a +1/+1 counter on this creature.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ATLANTEAN_SKIRMISHER,
        "Atlantean Skirmisher",
        "{1}{U}",
        &["Merfolk", "Rogue"],
        1,
        2,
    )
    .with_ability(
        Ability::when_attacks(Effect::connive())
            .with_text("Whenever this creature attacks, it connives."),
    )
}
