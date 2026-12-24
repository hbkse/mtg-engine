use crate::ids::BLIGHT_GRENADE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Blight Grenade: Destroy target creature.
// All creatures get -3/-3 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BLIGHT_GRENADE, "Blight Grenade", "{4}{B}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            // Rule 611.2c: the creatures there as it resolves.
            Effect::Pump {
                what: Objects::Matching(ObjectFilter::creature()),
                power: Amount::Fixed(-3),
                toughness: Amount::Fixed(-3),
            },
        ]),
    )
}
