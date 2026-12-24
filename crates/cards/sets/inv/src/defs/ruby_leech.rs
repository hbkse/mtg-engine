use crate::ids::RUBY_LEECH;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::{Color, ManaCost};
use mtg_engine_core::target::ObjectFilter;

// Ruby Leech: First strike
// Red spells you cast cost {R} more to cast.
pub fn card() -> CardDefinition {
    CardDefinition::creature(RUBY_LEECH, "Ruby Leech", "{1}{R}", &["Leech"], 2, 2)
        .with_keywords(&[Keyword::FirstStrike])
        .with_ability(Ability::Static(StaticAbility::CostIncreaseMana {
            spells: ObjectFilter::spell().color(Color::Red).you_control(),
            mana: ManaCost::parse("{R}").unwrap(),
        }))
}
