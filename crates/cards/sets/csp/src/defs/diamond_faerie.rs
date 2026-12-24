use crate::helpers::*;
use crate::ids::DIAMOND_FAERIE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Amount, Effect, Objects};

// Diamond Faerie: Flying
// {1}{S}: Snow creatures you control get +1/+1 until end of turn. ({S} can be paid with one mana from a snow source.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DIAMOND_FAERIE,
        "Diamond Faerie",
        "{2}{G}{W}{U}",
        &["Faerie"],
        3,
        3,
    )
    .with_supertype(Supertype::Snow)
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![mana("{1}{S}")],
            vec![],
            Effect::Pump {
                what: Objects::Matching(creatures_you_control().supertype(Supertype::Snow)),
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(1),
            },
        )
        .with_text("{1}{S}: Snow creatures you control get +1/+1 until end of turn."),
    )
}
