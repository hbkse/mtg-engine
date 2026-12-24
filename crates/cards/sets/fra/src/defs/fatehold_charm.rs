use crate::helpers::*;
use crate::ids::FATEHOLD_CHARM;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Fatehold Charm: Choose one — • Draw a card. Empower Jace 2. • Return target spell or creature to its owner's hand. • Creatures you control get +1/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FATEHOLD_CHARM, "Fatehold Charm", "{W}{U}").modal(vec![
        (
            vec![],
            Effect::seq(vec![Effect::draw(1), Effect::empower_jace(2)]),
        ),
        (
            vec![TargetSpec::object(
                ObjectFilter::in_zone(FilterZone::Any)
                    .any_of(vec![ObjectFilter::spell(), ObjectFilter::creature()]),
            )],
            Effect::ReturnToHand(Objects::Target(0)),
        ),
        (vec![], pump_team(1, 2)),
    ])
}
