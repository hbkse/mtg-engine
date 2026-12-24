use crate::helpers::*;
use crate::ids::IMMOLATING_SOULEATER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;

// Immolating Souleater: {R/P}: This creature gets +1/+0 until end of turn. ({R/P} can be paid with either {R} or 2 life.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        IMMOLATING_SOULEATER,
        "Immolating Souleater",
        "{2}",
        &["Phyrexian", "Dog"],
        1,
        1,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::activated(vec![mana("{R/P}")], vec![], Effect::pump_self(1, 0))
            .with_text("{R/P}: This creature gets +1/+0 until end of turn. ({R/P} can be paid with either {R} or 2 life.)"),
    )
}
