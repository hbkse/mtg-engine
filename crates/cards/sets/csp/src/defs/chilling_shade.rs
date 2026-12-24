use crate::helpers::*;
use crate::ids::CHILLING_SHADE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::Effect;

// Chilling Shade: Flying
// {S}: This creature gets +1/+1 until end of turn. ({S} can be paid with one mana from a snow source.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(CHILLING_SHADE, "Chilling Shade", "{2}{B}", &["Shade"], 1, 1)
        .with_supertype(Supertype::Snow)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::activated(vec![mana("{S}")], vec![], Effect::pump_self(1, 1))
                .with_text("{S}: This creature gets +1/+1 until end of turn."),
        )
}
