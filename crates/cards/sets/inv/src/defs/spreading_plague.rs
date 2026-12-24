use crate::ids::SPREADING_PLAGUE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter, Predicate, SharedQuality};

// Spreading Plague: Whenever a creature enters, destroy all other creatures that share a color with it. They can't be regenerated.
pub fn card() -> CardDefinition {
    let entered =
        || ObjectFilter::in_zone(FilterZone::Any).with(Predicate::Is(Objects::Triggering));
    CardDefinition::enchantment(SPREADING_PLAGUE, "Spreading Plague", "{4}{B}").with_ability(
        Ability::triggered(
            Trigger::enters(ObjectFilter::creature()),
            vec![],
            Effect::destroy_no_regeneration(Objects::Matching(
                ObjectFilter::creature()
                    .except(entered())
                    .shares(SharedQuality::Color, entered()),
            )),
        )
        .with_text("Whenever a creature enters, destroy all other creatures that share a color with it. They can't be regenerated."),
    )
}
