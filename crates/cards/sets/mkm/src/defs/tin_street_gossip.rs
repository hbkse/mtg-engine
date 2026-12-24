use crate::helpers::*;
use crate::ids::TIN_STREET_GOSSIP;
use mtg_engine_core::ability::Keyword::Vigilance;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::{ManaRestriction, ManaType::*, SpecialActionKind};
use mtg_engine_core::target::ObjectFilter;

// Tin Street Gossip: Vigilance
// {T}: Add {R}{G}. Spend this mana only to cast face-down spells or to turn creatures face up.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TIN_STREET_GOSSIP,
        "Tin Street Gossip",
        "{2}{R}{G}",
        &["Lizard", "Advisor"],
        4,
        4,
    )
    .with_keywords(&[Vigilance])
    // Rule 106.6: a spending restriction on the mana.
    .with_ability(tap_mana_ability(Effect::ProduceMana {
        mana: ManaProduce::Fixed(vec![Red, Green]),
        restriction: Some(ManaRestriction {
            spells: Some(ObjectFilter::spell().face_down(true)),
            special_actions: vec![SpecialActionKind::TurnFaceUp],
            ..Default::default()
        }),
        rider: None,
        persistent: false,
    }))
}
