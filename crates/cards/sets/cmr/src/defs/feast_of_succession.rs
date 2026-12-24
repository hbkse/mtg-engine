use crate::ids::FEAST_OF_SUCCESSION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Feast of Succession: All creatures get -4/-4 until end of turn. You become the monarch.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FEAST_OF_SUCCESSION, "Feast of Succession", "{4}{B}{B}").spell(
        vec![],
        Effect::seq(vec![
            // Rule 611.2c: the creatures there as it resolves.
            Effect::Pump {
                what: Objects::Matching(ObjectFilter::creature()),
                power: Amount::Fixed(-4),
                toughness: Amount::Fixed(-4),
            },
            Effect::become_monarch(PlayerRef::Controller),
        ]),
    )
}
