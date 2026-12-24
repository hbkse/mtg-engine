use crate::helpers::*;
use crate::ids::HARGILDE_KINDLY_RUNECHANTER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::{ManaRestriction, ManaType};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Hargilde, Kindly Runechanter: {T}: Add {C}{C}. Spend this mana only to cast artifact spells or activate abilities of artifacts.
// Partner—Friends forever (You can have two commanders if both have this ability.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HARGILDE_KINDLY_RUNECHANTER,
        "Hargilde, Kindly Runechanter",
        "{2}{W}{U}",
        &["Human"],
        2,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Partner])
    // Rule 106.6.
    .with_ability(tap_mana_ability(Effect::ProduceMana {
        mana: ManaProduce::Fixed(vec![ManaType::Colorless, ManaType::Colorless]),
        restriction: Some(ManaRestriction {
            spells: Some(ObjectFilter::spell().with_type(CardType::Artifact)),
            abilities_of: Some(
                ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Artifact),
            ),
            ..Default::default()
        }),
        rider: None,
        persistent: false,
    }))
}
