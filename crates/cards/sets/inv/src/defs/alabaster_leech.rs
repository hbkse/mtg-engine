use crate::ids::ALABASTER_LEECH;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::{Color, ManaCost};
use mtg_engine_core::target::ObjectFilter;

// Alabaster Leech: White spells you cast cost {W} more to cast.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ALABASTER_LEECH, "Alabaster Leech", "{W}", &["Leech"], 1, 3)
        .with_ability(Ability::Static(StaticAbility::CostIncreaseMana {
            spells: ObjectFilter::spell().color(Color::White).you_control(),
            mana: ManaCost::parse("{W}").unwrap(),
        }))
}
