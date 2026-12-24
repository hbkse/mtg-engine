use crate::helpers::*;
use crate::ids::ANDRADITE_LEECH;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::{Color, ManaCost};
use mtg_engine_core::target::ObjectFilter;

// Andradite Leech: Black spells you cast cost {B} more to cast.
// {B}: This creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ANDRADITE_LEECH,
        "Andradite Leech",
        "{2}{B}",
        &["Leech"],
        2,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::CostIncreaseMana {
        spells: ObjectFilter::spell().color(Color::Black).you_control(),
        mana: ManaCost::parse("{B}").unwrap(),
    }))
    .with_ability(
        Ability::activated(vec![mana("{B}")], vec![], Effect::pump_self(1, 1))
            .with_text("{B}: This creature gets +1/+1 until end of turn."),
    )
}
