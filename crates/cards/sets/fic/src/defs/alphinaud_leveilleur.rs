use crate::ids::ALPHINAUD_LEVEILLEUR;
use mtg_engine_core::ability::{Ability, Keyword::Vigilance, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Alphinaud Leveilleur: Partner with Alisaie Leveilleur (When this creature enters, target player may put Alisaie Leveilleur into their hand from their library, then shuffle.)
// Vigilance
// Eukrasia — Whenever you cast your second spell each turn, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ALPHINAUD_LEVEILLEUR,
        "Alphinaud Leveilleur",
        "{3}{U}",
        &["Elf", "Wizard"],
        2,
        4,
    )
    .legendary()
    .partner_with("Alisaie Leveilleur")
    .with_keywords(&[Vigilance])
    .with_ability(
        Ability::triggered(
            Trigger::casts_nth(Who::You, ObjectFilter::spell(), 2),
            vec![],
            Effect::draw(1),
        )
        .with_text("Eukrasia — Whenever you cast your second spell each turn, draw a card."),
    )
}
