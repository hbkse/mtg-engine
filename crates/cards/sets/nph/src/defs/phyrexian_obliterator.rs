use crate::ids::PHYREXIAN_OBLITERATOR;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef, That};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::ObjectFilter;

// Phyrexian Obliterator: Trample
// Whenever a source deals damage to this creature, that source's controller sacrifices that many permanents of their choice.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PHYREXIAN_OBLITERATOR,
        "Phyrexian Obliterator",
        "{B}{B}{B}{B}",
        &["Phyrexian", "Horror"],
        5,
        5,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        // Once for each source (rule 603.2c).
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::DamageDealt).object(ObjectFilter::attached_self()),
            ),
            vec![],
            Effect::PlayerSacrifices {
                player: PlayerRef::ControllerOf(That::TriggeringOther),
                filter: ObjectFilter::permanent(),
                count: Amount::EventAmount,
            },
        )
        .with_text("Whenever a source deals damage to this creature, that source's controller sacrifices that many permanents of their choice."),
    )
}
