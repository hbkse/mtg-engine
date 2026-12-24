use crate::ids::SIDISI_UNDEAD_VIZIER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Sidisi, Undead Vizier: Deathtouch
// Exploit (When this creature enters, you may sacrifice a creature.)
// When Sidisi exploits a creature, you may search your library for a card, put it into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SIDISI_UNDEAD_VIZIER, "Sidisi, Undead Vizier", "{3}{B}{B}", &["Zombie", "Snake"], 4, 6)
    .legendary()
    .with_keywords(&[Keyword::Deathtouch])
    .with_ability(Ability::exploit())
    .with_ability(
        Ability::triggered(
            Trigger::exploits(ObjectFilter::creature()),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::search_library(ObjectFilter::card_in_library(), 1, CardDestination::Hand)),
            },
        )
        .with_text("When Sidisi exploits a creature, you may search your library for a card, put it into your hand, then shuffle."),
    )
}
