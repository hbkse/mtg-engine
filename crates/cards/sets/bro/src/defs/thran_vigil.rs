use crate::helpers::*;
use crate::ids::THRAN_VIGIL;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Objects};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Thran Vigil: Whenever one or more artifact and/or creature cards leave your graveyard during your turn, put a +1/+1 counter on target creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(THRAN_VIGIL, "Thran Vigil", "{1}{B}").with_ability(
        Ability::triggered(
            Trigger::While {
                trigger: Box::new(Trigger::OneOrMore(
                    EventFilter::new(EventKind::ZoneChange)
                        .from(FilterZone::Graveyard)
                        .object(
                            ObjectFilter::in_zone(FilterZone::Any)
                                .you_own()
                                .any_type(&[CardType::Artifact, CardType::Creature]),
                        ),
                )),
                condition: Condition::YourTurn,
            },
            vec![TargetSpec::object(creatures_you_control())],
            plus_one_counter_on(Objects::Target(0)),
        )
        .with_text("Whenever one or more artifact and/or creature cards leave your graveyard during your turn, put a +1/+1 counter on target creature you control."),
    )
}
