use crate::helpers::*;
use crate::ids::ZAGRAS_THIEF_OF_HEARTBEATS;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::ObjectFilter;

// Zagras, Thief of Heartbeats: This spell costs {1} less to cast for each creature in your party.
// Flying, deathtouch, haste
// Other creatures you control have deathtouch.
// Whenever a creature you control deals combat damage to a planeswalker, destroy that planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ZAGRAS_THIEF_OF_HEARTBEATS,
        "Zagras, Thief of Heartbeats",
        "{4}{B}{R}",
        &["Vampire", "Rogue"],
        4,
        4,
    )
    .legendary()
    .with_ability(Ability::CostsLessBy(party_size()))
    .with_keywords(&[Flying, Deathtouch, Haste])
    .with_ability(Ability::grant(creatures_you_control().other(), Deathtouch))
    .with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::DamageDealt)
                    .with(EventPredicate::Combat(true))
                    .source(creatures_you_control())
                    .object(ObjectFilter::permanent().with_type(CardType::Planeswalker)),
            ),
            vec![],
            Effect::Destroy(Objects::Triggering),
        )
        .with_text("Whenever a creature you control deals combat damage to a planeswalker, destroy that planeswalker."),
    )
}
