use crate::ids::HYSTERICAL_BLINDNESS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Hysterical Blindness: Creatures your opponents control get -4/-0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(HYSTERICAL_BLINDNESS, "Hysterical Blindness", "{2}{U}").spell(
        vec![],
        Effect::Pump {
            what: Objects::Matching(ObjectFilter::creature().opponent_controls()),
            power: Amount::Fixed(-4),
            toughness: Amount::Fixed(0),
        },
    )
}
