use crate::helpers::*;
use crate::ids::HOODED_BLIGHTFANG;
use mtg_engine_core::ability::{Ability, Keyword::Deathtouch, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind};

// Hooded Blightfang: Deathtouch
// Whenever a creature you control with deathtouch attacks, each opponent loses 1 life and you gain 1 life.
// Whenever a creature you control with deathtouch deals damage to a planeswalker, destroy that planeswalker.
pub fn card() -> CardDefinition {
    let deathtouchers = || creatures_you_control().with_keyword(Deathtouch);
    CardDefinition::creature(
        HOODED_BLIGHTFANG,
        "Hooded Blightfang",
        "{2}{B}",
        &["Snake"],
        1,
        4,
    )
    .with_keywords(&[Deathtouch])
    .with_ability(
        Ability::triggered(Trigger::attacks(deathtouchers()), vec![], drain(1))
            .with_text("Whenever a creature you control with deathtouch attacks, each opponent loses 1 life and you gain 1 life."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::DamageDealt)
                    .source(deathtouchers())
                    .object(planeswalker()),
            ),
            vec![],
            Effect::Destroy(Objects::Triggering),
        )
        .with_text("Whenever a creature you control with deathtouch deals damage to a planeswalker, destroy that planeswalker."),
    )
}
