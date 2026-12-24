use crate::ids::MARK_OF_EVICTION;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter};
use mtg_engine_core::turn::Step;

// Mark of Eviction: Enchant creature
// At the beginning of your upkeep, return enchanted creature and all Auras attached to that creature to their owners' hands.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        MARK_OF_EVICTION,
        "Mark of Eviction",
        "{U}",
        ObjectFilter::creature(),
    )
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::Upkeep, Who::You),
            vec![],
            // One return, so the creature and its Auras move together.
            Effect::ReturnToHand(Objects::Matching(
                ObjectFilter::in_zone(FilterZone::Battlefield).any_of(vec![
                    ObjectFilter::attached(),
                    ObjectFilter::permanent()
                        .subtype("Aura")
                        .attached_to(ObjectFilter::attached()),
                ]),
            )),
        )
        .with_text("At the beginning of your upkeep, return enchanted creature and all Auras attached to that creature to their owners' hands."),
    )
}
