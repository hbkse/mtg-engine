use crate::helpers::*;
use crate::ids::HAILSTORM_VALKYRIE;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::Effect;

// Hailstorm Valkyrie: Flying, trample
// {S}{S}: This creature gets +2/+2 until end of turn. ({S} can be paid with one mana from a snow source.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HAILSTORM_VALKYRIE,
        "Hailstorm Valkyrie",
        "{3}{B}",
        &["Angel", "Wizard"],
        2,
        2,
    )
    .with_supertype(Supertype::Snow)
    .with_keywords(&[Flying, Trample])
    .with_ability(
        Ability::activated(vec![mana("{S}{S}")], vec![], Effect::pump_self(2, 2))
            .with_text("{S}{S}: This creature gets +2/+2 until end of turn."),
    )
}
