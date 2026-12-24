use crate::helpers::*;
use crate::ids::RIMEBOUND_DEAD;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Effect, Objects};

// Rimebound Dead: {S}: Regenerate this creature. ({S} can be paid with one mana from a snow source.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(RIMEBOUND_DEAD, "Rimebound Dead", "{B}", &["Skeleton"], 1, 1)
        .with_supertype(Supertype::Snow)
        .with_ability(
            Ability::activated(vec![mana("{S}")], vec![], Effect::regenerate(Objects::This))
                .with_text("{S}: Regenerate this creature."),
        )
}
