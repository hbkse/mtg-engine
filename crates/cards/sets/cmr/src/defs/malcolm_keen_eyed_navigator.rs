use crate::helpers::*;
use crate::ids::MALCOLM_KEEN_EYED_NAVIGATOR;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::ObjectFilter;

// Malcolm, Keen-Eyed Navigator: Flying
// Whenever one or more Pirates you control deal damage to your opponents, you create a Treasure token for each opponent dealt damage. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
// Partner (You can have two commanders if both have partner.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MALCOLM_KEEN_EYED_NAVIGATOR,
        "Malcolm, Keen-Eyed Navigator",
        "{2}{U}",
        &["Siren", "Pirate"],
        2,
        2,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying, Keyword::Partner])
    .with_ability(
        Ability::triggered(
            // Rule 603.2c: once for the damage dealt at the same time,
            // combat damage or not; there's one opponent to be dealt it.
            Trigger::OneOrMore(
                EventFilter::new(EventKind::DamageDealt)
                    .source(ObjectFilter::permanent().subtype("Pirate").you_control())
                    .by(Who::Opponent),
            ),
            vec![],
            Effect::create_tokens(token("cmr", token_ids::TREASURE), 1),
        )
        .with_text("Whenever one or more Pirates you control deal damage to your opponents, you create a Treasure token for each opponent dealt damage."),
    )
}
