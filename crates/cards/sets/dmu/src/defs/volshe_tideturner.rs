use crate::helpers::*;
use crate::ids::VOLSHE_TIDETURNER;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::{ManaRestriction, ManaType};
use mtg_engine_core::target::ObjectFilter;

// Volshe Tideturner: {T}: Add {U}. Spend this mana only to cast an instant or sorcery spell or a kicked spell.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VOLSHE_TIDETURNER,
        "Volshe Tideturner",
        "{1}{U}",
        &["Merfolk", "Wizard"],
        1,
        3,
    )
    // Rules 605.1a / 106.6: a mana ability with a spending restriction;
    // 702.33d: "a kicked spell", known once its kicker costs are announced
    // (601.2b, before the mana is spent, 601.2h).
    .with_ability(tap_mana_ability(Effect::ProduceMana {
        mana: ManaProduce::Fixed(vec![ManaType::Blue]),
        restriction: Some(ManaRestriction {
            spells: Some(ObjectFilter::spell().any_of(vec![
                instant_or_sorcery_spell(),
                ObjectFilter::spell().kicked(),
            ])),
            ..Default::default()
        }),
        rider: None,
        persistent: false,
    }))
}
