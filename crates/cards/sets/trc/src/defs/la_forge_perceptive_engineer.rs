use crate::helpers::*;
use crate::ids::LA_FORGE_PERCEPTIVE_ENGINEER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::{ManaRestriction, ManaType};
use mtg_engine_core::target::ObjectFilter;

// La Forge, Perceptive Engineer: Vigilance (Attacking doesn't cause this creature to tap.)
// {T}: Add {U}. Spend this mana only to cast an artifact spell.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LA_FORGE_PERCEPTIVE_ENGINEER,
        "La Forge, Perceptive Engineer",
        "{1}{U}",
        &["Human", "Artificer"],
        1,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Vigilance])
    // Rule 106.6.
    .with_ability(tap_mana_ability(Effect::ProduceMana {
        mana: ManaProduce::Fixed(vec![ManaType::Blue]),
        restriction: Some(ManaRestriction {
            spells: Some(ObjectFilter::spell().with_type(CardType::Artifact)),
            ..Default::default()
        }),
        rider: None,
        persistent: false,
    }))
}
