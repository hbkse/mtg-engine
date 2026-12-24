use crate::ids::GEOSURGE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::{ManaRestriction, ManaType};
use mtg_engine_core::target::ObjectFilter;

// Geosurge: Add {R}{R}{R}{R}{R}{R}{R}. Spend this mana only to cast artifact or creature spells.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(GEOSURGE, "Geosurge", "{R}{R}{R}{R}").spell(
        vec![],
        Effect::ProduceMana {
            mana: ManaProduce::Fixed(vec![ManaType::Red; 7]),
            restriction: Some(ManaRestriction {
                spells: Some(
                    ObjectFilter::spell()
                        .with_type(CardType::Artifact)
                        .with_type(CardType::Creature),
                ),
                ..Default::default()
            }),
            rider: None,
            persistent: false,
        },
    )
}
