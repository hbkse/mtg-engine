use crate::helpers::*;
use crate::ids::MOLTENSTEEL_DRAGON;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;

// Moltensteel Dragon: ({R/P} can be paid with either {R} or 2 life.)
// Flying
// {R/P}: This creature gets +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MOLTENSTEEL_DRAGON,
        "Moltensteel Dragon",
        "{4}{R/P}{R/P}",
        &["Phyrexian", "Dragon"],
        4,
        4,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(vec![mana("{R/P}")], vec![], Effect::pump_self(1, 0))
            .with_text("{R/P}: This creature gets +1/+0 until end of turn."),
    )
}
