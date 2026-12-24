use crate::helpers::*;
use crate::ids::BOREAL_CENTAUR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::Effect;

// Boreal Centaur: {S}: This creature gets +1/+1 until end of turn. Activate only once each turn. ({S} can be paid with one mana from a snow source.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BOREAL_CENTAUR,
        "Boreal Centaur",
        "{1}{G}",
        &["Centaur", "Warrior"],
        2,
        2,
    )
    .with_supertype(Supertype::Snow)
    .with_ability(
        Ability::activated_once_per_turn(vec![mana("{S}")], vec![], Effect::pump_self(1, 1))
            .with_text(
                "{S}: This creature gets +1/+1 until end of turn. Activate only once each turn.",
            ),
    )
}
