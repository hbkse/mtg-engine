use crate::helpers::*;
use crate::ids::INFINITE_AUTHORITY;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Infinite Authority: Enchant creature
// Whenever enchanted creature blocks or becomes blocked by a creature with toughness 3 or less, destroy the other creature at end of combat. At the beginning of the next end step, if that creature was destroyed this way, put a +1/+1 counter on the first creature.
pub fn card() -> CardDefinition {
    let small = || ObjectFilter::creature().max_toughness(3);
    CardDefinition::aura(
        INFINITE_AUTHORITY,
        "Infinite Authority",
        "{W}{W}{W}",
        ObjectFilter::creature(),
    )
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::Blocks {
                    what: ObjectFilter::attached(),
                    each_creature: true,
                    blocked: Some(small()),
                },
                Trigger::BecomesBlocked {
                    what: ObjectFilter::attached(),
                    each_creature: true,
                    by: Some(small()),
                },
            ]),
            vec![],
            Effect::delayed(
                DelayedAt::EndOfCombat,
                Effect::seq(vec![
                    Effect::Destroy(Objects::Triggering).named("destroyed"),
                    Effect::when(
                        Condition::Matches {
                            what: Objects::named("destroyed"),
                            filter: ObjectFilter::in_zone(FilterZone::Any),
                        },
                        at_next_end_step(plus_one_counter(Objects::TriggeringOther)),
                    ),
                ]),
            ),
        )
        .with_text("Whenever enchanted creature blocks or becomes blocked by a creature with toughness 3 or less, destroy the other creature at end of combat. At the beginning of the next end step, if that creature was destroyed this way, put a +1/+1 counter on the first creature."),
    )
}
