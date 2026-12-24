use crate::helpers::{all_colors, mana_ability};
use crate::ids::HERMITIC_HERBALIST;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, ManaProduce};
use mtg_engine_core::mana::ManaRestriction;
use mtg_engine_core::target::ObjectFilter;

// Hermitic Herbalist: {T}: Add one mana of any color.
// {T}: Add two mana in any combination of colors. Spend this mana only to cast Lesson spells.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HERMITIC_HERBALIST,
        "Hermitic Herbalist",
        "{G}{U}",
        &["Human", "Druid", "Ally"],
        2,
        3,
    )
    .with_ability(Ability::tap_for_mana_of_choice(&all_colors()))
    .with_ability(mana_ability(
        vec![Cost::Tap],
        Effect::ProduceMana {
            mana: ManaProduce::any_combination(Amount::Fixed(2)),
            restriction: Some(ManaRestriction {
                spells: Some(ObjectFilter::spell().subtype("Lesson")),
                ..Default::default()
            }),
            rider: None,
            persistent: false,
        },
    ))
}
