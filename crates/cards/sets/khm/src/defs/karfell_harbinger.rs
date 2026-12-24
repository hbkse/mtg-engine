use crate::helpers::*;
use crate::ids::KARFELL_HARBINGER;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::{ManaRestriction, ManaType::*, SpecialActionKind};
use mtg_engine_core::target::ObjectFilter;

// Karfell Harbinger: {T}: Add {U}. Spend this mana only to foretell a card from your hand or cast an instant or sorcery spell.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KARFELL_HARBINGER,
        "Karfell Harbinger",
        "{1}{U}",
        &["Zombie", "Wizard"],
        1,
        3,
    )
    // Rules 106.6 / 116.2h: foretelling is a special action it may pay for.
    .with_ability(tap_mana_ability(Effect::ProduceMana {
        mana: ManaProduce::Fixed(vec![Blue]),
        restriction: Some(ManaRestriction {
            spells: Some(ObjectFilter::spell().any_type(&[CardType::Instant, CardType::Sorcery])),
            special_actions: vec![SpecialActionKind::Foretell],
            ..Default::default()
        }),
        rider: None,
        persistent: false,
    }))
}
