use crate::helpers::*;
use crate::ids::SCALED_NURTURER;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::{ManaRider, ManaType};
use mtg_engine_core::target::ObjectFilter;

// Scaled Nurturer: {T}: Add {G}. When you spend this mana to cast a Dragon creature spell, you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SCALED_NURTURER,
        "Scaled Nurturer",
        "{1}{G}",
        &["Dragon", "Druid"],
        0,
        2,
    )
    .with_ability(tap_mana_ability(Effect::ProduceMana {
        mana: ManaProduce::Fixed(vec![ManaType::Green]),
        restriction: None,
        rider: Some(ManaRider::WhenSpent {
            on_ability: None,
            spells: ObjectFilter::spell()
                .with_type(CardType::Creature)
                .subtype("Dragon"),
            effect: Box::new(Effect::gain_life(2)),
            this_turn: false,
        }),
        persistent: false,
    }))
}
