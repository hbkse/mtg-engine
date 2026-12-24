use crate::helpers::*;
use crate::ids::BOREAL_GRIFFIN;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Effect, Objects};

// Boreal Griffin: Flying
// {S}: This creature gains first strike until end of turn. ({S} can be paid with one mana from a snow source.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BOREAL_GRIFFIN,
        "Boreal Griffin",
        "{3}{W}{W}",
        &["Griffin"],
        3,
        2,
    )
    .with_supertype(Supertype::Snow)
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![mana("{S}")],
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::FirstStrike),
        )
        .with_text("{S}: This creature gains first strike until end of turn."),
    )
}
