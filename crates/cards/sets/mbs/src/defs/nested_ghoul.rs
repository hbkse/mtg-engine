use crate::ids::NESTED_GHOUL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;

// Nested Ghoul: Whenever a source deals damage to this creature, create a 2/2 black Phyrexian Zombie creature token.
pub fn card() -> CardDefinition {
    // The printed token data (a plain Zombie) is shared with makers that
    // don't say Phyrexian, so this one is made as the text describes it
    // (rule 111.4).
    let zombie = CardDefinition::creature_token(
        "Phyrexian Zombie",
        &[Color::Black],
        &["Phyrexian", "Zombie"],
        2,
        2,
    );
    CardDefinition::creature(
        NESTED_GHOUL,
        "Nested Ghoul",
        "{3}{B}{B}",
        &["Phyrexian", "Zombie", "Warrior"],
        4,
        2,
    )
    .with_ability(
        // Rule 603.2c: once for each source (damage dealt at the same time by
        // one source is one event).
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::DamageDealt).object(ObjectFilter::attached_self()),
            ),
            vec![],
            Effect::create_tokens(zombie, 1),
        )
        .with_text("Whenever a source deals damage to this creature, create a 2/2 black Phyrexian Zombie creature token."),
    )
}
