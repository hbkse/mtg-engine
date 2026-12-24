use crate::helpers::*;
use crate::ids::DELIGHTED_HALFLING;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::{ManaRestriction, ManaRider, ManaType};
use mtg_engine_core::target::ObjectFilter;

// Delighted Halfling: {T}: Add {C}.
// {T}: Add one mana of any color. Spend this mana only to cast a legendary spell, and that spell can't be countered.
pub fn card() -> CardDefinition {
    let legendary_spell = || ObjectFilter::spell().supertype(Supertype::Legendary);
    CardDefinition::creature(
        DELIGHTED_HALFLING,
        "Delighted Halfling",
        "{G}",
        &["Halfling", "Citizen"],
        1,
        2,
    )
    .with_ability(Ability::tap_for_mana(ManaType::Colorless))
    // Rules 106.6 / 101.2: the spell it's spent on can't be countered.
    .with_ability(tap_mana_ability(Effect::ProduceMana {
        mana: ManaProduce::Choice {
            options: all_colors(),
            count: 1,
        },
        restriction: Some(ManaRestriction {
            spells: Some(legendary_spell()),
            ..Default::default()
        }),
        rider: Some(ManaRider::SpellCantBeCountered {
            spells: legendary_spell(),
        }),
        persistent: false,
    }))
}
