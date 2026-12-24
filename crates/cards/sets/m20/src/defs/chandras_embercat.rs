use crate::helpers::*;
use crate::ids::CHANDRAS_EMBERCAT;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::{ManaRestriction, ManaType::Red};
use mtg_engine_core::target::ObjectFilter;

// Chandra's Embercat: {T}: Add {R}. Spend this mana only to cast an Elemental spell or a Chandra planeswalker spell.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CHANDRAS_EMBERCAT,
        "Chandra's Embercat",
        "{1}{R}",
        &["Elemental", "Cat"],
        2,
        2,
    )
    .with_ability(mana_ability(
        vec![Cost::Tap],
        Effect::ProduceMana {
            mana: ManaProduce::Fixed(vec![Red]),
            // Rule 106.6.
            restriction: Some(ManaRestriction {
                spells: Some(ObjectFilter::spell().any_of(vec![
                    ObjectFilter::spell().subtype("Elemental"),
                    ObjectFilter::spell()
                        .with_type(CardType::Planeswalker)
                        .subtype("Chandra"),
                ])),
                abilities_of: None,
                other_costs: false,
                equip_abilities: false,
                ..Default::default()
            }),
            rider: None,
            persistent: false,
        },
    ))
}
