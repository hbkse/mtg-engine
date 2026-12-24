use crate::ids::DEATH_RATTLE_ONI;
use mtg_engine_core::ability::{Ability, Keyword::Flash};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{EventRole, ObjectFilter};

// Death-Rattle Oni: Flash
// This spell costs {2} less to cast for each creature that died this turn.
// When this creature enters, destroy all other creatures that were dealt damage this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEATH_RATTLE_ONI,
        "Death-Rattle Oni",
        "{6}{B}",
        &["Demon", "Spirit"],
        5,
        4,
    )
    .with_keywords(&[Flash])
    .with_ability(Ability::CostsLessBy(Amount::Scaled(
        Box::new(Amount::count_this_turn(EventFilter::dies(
            ObjectFilter::creature(),
        ))),
        2,
    )))
    .with_ability(
        Ability::when_enters(Effect::Destroy(Objects::Matching(
            ObjectFilter::creature().other().events_this_turn(
                EventFilter::new(EventKind::DamageDealt),
                EventRole::Object,
            ),
        )))
        .with_text("When this creature enters, destroy all other creatures that were dealt damage this turn."),
    )
}
