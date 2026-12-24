use crate::ids::BELLTOWER_SPHINX;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef, That};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::ObjectFilter;

// Belltower Sphinx: Flying
// Whenever a source deals damage to this creature, that source's controller mills that many cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BELLTOWER_SPHINX,
        "Belltower Sphinx",
        "{4}{U}",
        &["Sphinx"],
        2,
        5,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            // "Whenever a source deals damage": once for each source (rule
            // 603.2c), not once for the damage dealt at the same time.
            Trigger::On(
                EventFilter::new(EventKind::DamageDealt).object(ObjectFilter::attached_self()),
            ),
            vec![],
            Effect::Mill {
                player: PlayerRef::ControllerOf(That::TriggeringOther),
                count: Amount::EventAmount,
            },
        )
        .with_text("Whenever a source deals damage to this creature, that source's controller mills that many cards."),
    )
}
