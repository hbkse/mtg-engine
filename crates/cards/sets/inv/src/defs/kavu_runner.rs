use crate::helpers::*;
use crate::ids::KAVU_RUNNER;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Kavu Runner: This creature has haste as long as no opponent controls a white or blue creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(KAVU_RUNNER, "Kavu Runner", "{3}{R}", &["Kavu"], 3, 3).with_ability(
        self_static(
            Condition::Not(Box::new(one_exists(
                ObjectFilter::creature().opponent_controls().any_of(vec![
                    ObjectFilter::creature().color(Color::White),
                    ObjectFilter::creature().color(Color::Blue),
                ]),
            ))),
            StaticAbility::GrantAbility {
                filter: ObjectFilter::attached_self(),
                ability: Box::new(Ability::Keyword(Keyword::Haste)),
            },
        ),
    )
}
