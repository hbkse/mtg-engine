use crate::ids::FUGITIVE_DRUID;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::ObjectFilter;

// Fugitive Druid: Whenever this creature becomes the target of an Aura spell, you draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FUGITIVE_DRUID,
        "Fugitive Druid",
        "{3}{G}",
        &["Human", "Druid"],
        3,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::Targeted)
                    .source(ObjectFilter::spell().subtype("Aura"))
                    .object(ObjectFilter::attached_self()),
            ),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever this creature becomes the target of an Aura spell, you draw a card."),
    )
}
