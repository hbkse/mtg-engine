use crate::ids::SLIP_THROUGH_SPACE;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Slip Through Space: Devoid (This card has no color.)
// Target creature can't be blocked this turn.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SLIP_THROUGH_SPACE, "Slip Through Space", "{U}")
        .devoid()
        .spell(
            vec![TargetSpec::object(ObjectFilter::creature())],
            Effect::seq(vec![
                Effect::restrict(Objects::Target(0), Restriction::CantBeBlocked),
                Effect::draw(1),
            ]),
        )
}
