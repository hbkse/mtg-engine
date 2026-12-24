use crate::helpers::*;
use crate::ids::OPEN_THE_OMENPATHS;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, ManaProduce};
use mtg_engine_core::mana::{ManaRestriction, ManaType::*};
use mtg_engine_core::target::ObjectFilter;

// Open the Omenpaths: Choose one —
// • Add two mana of any one color and two mana of any other color. Spend this mana only to cast creature or enchantment spells.
// • Creatures you control get +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(OPEN_THE_OMENPATHS, "Open the Omenpaths", "{2}{R}").modal(vec![
        (
            vec![],
            // Rule 106.1a: the second color differs from the first.
            Effect::ProduceMana {
                mana: ManaProduce::DifferentColors {
                    options: vec![White, Blue, Black, Red, Green],
                    counts: vec![2, 2],
                },
                restriction: Some(ManaRestriction {
                    spells: Some(
                        ObjectFilter::spell()
                            .any_type(&[CardType::Creature, CardType::Enchantment]),
                    ),
                    ..Default::default()
                }),
                rider: None,
                persistent: false,
            },
        ),
        (
            vec![],
            pump_all(ObjectFilter::creature().you_control(), Amount::Fixed(1)),
        ),
    ])
}
