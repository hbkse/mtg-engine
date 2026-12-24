use crate::helpers::*;
use crate::ids::FROSTPEAK_YETI;
use mtg_engine_core::ability::{Ability, Restriction};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Effect, Objects};

// Frostpeak Yeti: {1}{S}: This creature can't be blocked this turn. ({S} can be paid with one mana from a snow source.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(FROSTPEAK_YETI, "Frostpeak Yeti", "{3}{U}", &["Yeti"], 3, 3)
        .with_supertype(Supertype::Snow)
        .with_ability(
            Ability::activated(
                vec![mana("{1}{S}")],
                vec![],
                Effect::restrict(Objects::This, Restriction::CantBeBlocked),
            )
            .with_text("{1}{S}: This creature can't be blocked this turn."),
        )
}
