use crate::ids::FYNDHORN_DRUID;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate, Window};
use mtg_engine_core::target::ObjectFilter;

// Fyndhorn Druid: When this creature dies, if it was blocked this turn, you gain 4 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FYNDHORN_DRUID,
        "Fyndhorn Druid",
        "{2}{G}",
        &["Elf", "Druid"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::this_dies(),
            Condition::Happened {
                event: EventFilter::new(EventKind::Blocks).with(EventPredicate::BlockedCreature(
                    ObjectFilter::attached_self(),
                )),
                window: Window::ThisTurn,
            },
            vec![],
            Effect::gain_life(4),
        )
        .with_text("When this creature dies, if it was blocked this turn, you gain 4 life."),
    )
}
