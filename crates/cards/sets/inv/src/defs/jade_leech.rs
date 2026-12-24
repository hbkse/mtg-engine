use crate::ids::JADE_LEECH;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::{Color, ManaCost};
use mtg_engine_core::target::ObjectFilter;

// Jade Leech: Green spells you cast cost {G} more to cast.
pub fn card() -> CardDefinition {
    CardDefinition::creature(JADE_LEECH, "Jade Leech", "{2}{G}{G}", &["Leech"], 5, 5).with_ability(
        Ability::Static(StaticAbility::CostIncreaseMana {
            spells: ObjectFilter::spell().color(Color::Green).you_control(),
            mana: ManaCost::parse("{G}").unwrap(),
        }),
    )
}
