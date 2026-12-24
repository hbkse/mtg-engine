use crate::ids::BRINE_HAG;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{EventRole, FilterZone, ObjectFilter};

// Brine Hag: When this creature dies, the base power and toughness of each creature that dealt damage to it this turn become 0/2.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BRINE_HAG, "Brine Hag", "{2}{U}{U}", &["Hag"], 2, 2).with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![],
            Effect::set_base_power_toughness(
                Objects::Matching(
                    ObjectFilter::creature().events_this_turn(
                        EventFilter::new(EventKind::DamageDealt)
                            .object(ObjectFilter::in_zone(FilterZone::Any).among(Objects::Triggering)),
                        EventRole::Source,
                    ),
                ),
                Amount::Fixed(0),
                Amount::Fixed(2),
                false,
            ),
        )
        .with_text("When this creature dies, the base power and toughness of each creature that dealt damage to it this turn become 0/2."),
    )
}
