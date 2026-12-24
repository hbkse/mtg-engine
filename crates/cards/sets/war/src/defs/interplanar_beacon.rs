use crate::helpers::*;
use crate::ids::INTERPLANAR_BEACON;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::{ManaRestriction, ManaType};
use mtg_engine_core::target::ObjectFilter;

// Interplanar Beacon: Whenever you cast a planeswalker spell, you gain 1 life.
// {T}: Add {C}.
// {1}, {T}: Add two mana of different colors. Spend this mana only to cast planeswalker spells.
pub fn card() -> CardDefinition {
    let planeswalker_spell = || ObjectFilter::spell().with_type(CardType::Planeswalker);
    CardDefinition::land(INTERPLANAR_BEACON, "Interplanar Beacon")
        .with_ability(
            Ability::triggered(
                Trigger::you_cast(planeswalker_spell()),
                vec![],
                Effect::gain_life(1),
            )
            .with_text("Whenever you cast a planeswalker spell, you gain 1 life."),
        )
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(mana_ability(
            vec![mana("{1}"), Cost::Tap],
            Effect::ProduceMana {
                mana: ManaProduce::DifferentColors {
                    options: all_colors(),
                    counts: vec![1, 1],
                },
                restriction: Some(ManaRestriction {
                    spells: Some(planeswalker_spell()),
                    ..Default::default()
                }),
                rider: None,
                persistent: false,
            },
        ))
}
