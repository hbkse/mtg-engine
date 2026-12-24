use crate::helpers::*;
use crate::ids::ISOLINEAR_PROCESSOR;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType::Artifact;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::{ManaRestriction, ManaType::Colorless};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Isolinear Processor: {T}: Add {C}. Spend this mana only to cast an artifact spell or activate an ability of an artifact source.
// {2}, {T}: Draw a card, then discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(ISOLINEAR_PROCESSOR, "Isolinear Processor", "{2}")
        // Rule 106.6.
        .with_ability(tap_mana_ability(Effect::ProduceMana {
            mana: ManaProduce::Fixed(vec![Colorless]),
            restriction: Some(ManaRestriction {
                spells: Some(ObjectFilter::spell().with_type(Artifact)),
                abilities_of: Some(ObjectFilter::in_zone(FilterZone::Any).with_type(Artifact)),
                ..Default::default()
            }),
            rider: None,
            persistent: false,
        }))
        .with_ability(
            Ability::activated(vec![mana("{2}"), Cost::Tap], vec![], loot())
                .with_text("{2}, {T}: Draw a card, then discard a card."),
        )
}
