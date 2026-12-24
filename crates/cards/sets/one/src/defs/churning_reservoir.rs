use crate::helpers::*;
use crate::ids::CHURNING_RESERVOIR;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate, Window};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Churning Reservoir: At the beginning of your upkeep, put an oil counter on another target nontoken artifact or creature you control.
// {2}, {T}: Create a 1/1 red Phyrexian Goblin creature token. Activate only if an oil counter was removed from a permanent you controlled this turn or a permanent with an oil counter on it was put into a graveyard this turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(CHURNING_RESERVOIR, "Churning Reservoir", "{R}")
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![TargetSpec::object(
                    artifact_or_creature().you_control().token(false).other(),
                )],
                put_counters(Objects::Target(0), oil(), 1),
            )
            .with_text("At the beginning of your upkeep, put an oil counter on another target nontoken artifact or creature you control."),
        )
        .with_ability(
            activated(
                vec![mana("{2}"), Cost::Tap],
                vec![],
                Effect::create_tokens(token("one", token_ids::PHYREXIAN_GOBLIN), 1),
                false,
                false,
                Some(Condition::Any(vec![
                    // Looking back as rule 603.10a does: "a permanent you controlled", as it
                    // was when the counter was removed.
                    Condition::Happened {
                        event: EventFilter::new(EventKind::CountersRemoved)
                            .object(ObjectFilter::permanent().you_control())
                            .with(EventPredicate::Counter(oil())),
                        window: Window::ThisTurn,
                    },
                    Condition::Happened {
                        event: EventFilter::new(EventKind::ZoneChange)
                            .from(FilterZone::Battlefield)
                            .to(FilterZone::Graveyard)
                            .object(ObjectFilter::permanent().with_counter(oil())),
                        window: Window::ThisTurn,
                    },
                ])),
            )
            .with_text("{2}, {T}: Create a 1/1 red Phyrexian Goblin creature token. Activate only if an oil counter was removed from a permanent you controlled this turn or a permanent with an oil counter on it was put into a graveyard this turn."),
        )
}
