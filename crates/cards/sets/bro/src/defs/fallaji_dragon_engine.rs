use crate::helpers::*;
use crate::ids::FALLAJI_DRAGON_ENGINE;
use mtg_engine_core::ability::{Ability, Keyword::Flying};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};

// Fallaji Dragon Engine: Prototype {2}{R} — 1/3 (You may cast this spell with different mana cost, color, and size. It keeps its abilities and types.)
// Flying
// {2}: This creature gets +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FALLAJI_DRAGON_ENGINE,
        "Fallaji Dragon Engine",
        "{8}",
        &["Dragon"],
        5,
        5,
    )
    .also_type(CardType::Artifact)
    .with_prototype("{2}{R}", 1, 3)
    .with_keywords(&[Flying])
    .with_ability(
        Ability::activated(
            vec![mana("{2}")],
            vec![],
            Effect::Pump {
                what: Objects::This,
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(0),
            },
        )
        .with_text("{2}: This creature gets +1/+0 until end of turn."),
    )
}
