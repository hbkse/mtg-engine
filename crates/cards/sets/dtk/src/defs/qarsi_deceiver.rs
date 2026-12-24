use crate::helpers::*;
use crate::ids::QARSI_DECEIVER;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::target::*;

// Qarsi Deceiver: {T}: Add {C}. Spend this mana only to cast a face-down creature spell, pay a mana cost to turn a manifested creature face up, or pay a morph cost. (A megamorph cost is a morph cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        QARSI_DECEIVER,
        "Qarsi Deceiver",
        "{1}{U}",
        &["Snake", "Wizard"],
        0,
        4,
    )
    // Rule 106.6: a spending restriction on the mana (702.37e, 701.40b).
    .with_ability(tap_mana_ability(Effect::ProduceMana {
        mana: ManaProduce::Fixed(vec![ManaType::Colorless]),
        restriction: Some(ManaRestriction {
            spells: Some(
                ObjectFilter::spell()
                    .with_type(CardType::Creature)
                    .face_down(true),
            ),
            special_actions: vec![
                SpecialActionKind::ManifestedManaCost,
                SpecialActionKind::MorphCost,
            ],
            ..Default::default()
        }),
        rider: None,
        persistent: false,
    }))
}
