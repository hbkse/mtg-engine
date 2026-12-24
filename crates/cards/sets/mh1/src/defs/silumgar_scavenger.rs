use crate::helpers::*;
use crate::ids::SILUMGAR_SCAVENGER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::target::*;

// Silumgar Scavenger: Flying
// Exploit (When this creature enters, you may sacrifice a creature.)
// Whenever another creature you control dies, put a +1/+1 counter on this creature. It gains haste until end of turn if it exploited that creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SILUMGAR_SCAVENGER,
        "Silumgar Scavenger",
        "{4}{B}",
        &["Zombie", "Bird"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::exploit())
    .with_ability(
        Ability::triggered(
            Trigger::dies(creatures_you_control().other()),
            vec![],
            Effect::seq(vec![
                Effect::plus_one_counters_on_self(1),
                // Rule 702.110b.
                Effect::when(
                    Condition::happened_this_turn(
                        EventFilter::new(EventKind::Exploited)
                            .with(EventPredicate::Object(ObjectFilter::attached_self()))
                            .with(EventPredicate::ExploitedCreature(
                                ObjectFilter::in_zone(FilterZone::Any)
                                    .with(Predicate::Is(Objects::Triggering)),
                            )),
                    ),
                    Effect::gain_keyword(Objects::This, Keyword::Haste),
                ),
            ]),
        )
        .with_text("Whenever another creature you control dies, put a +1/+1 counter on this creature. It gains haste until end of turn if it exploited that creature."),
    )
}
