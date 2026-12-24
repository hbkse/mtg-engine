use crate::helpers::*;
use crate::ids::TARNATION_VISTA;
use mtg_engine_core::ability::{Ability, Cost, EnterChoiceKind};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Tarnation Vista: This land enters tapped. As it enters, choose a color.
// {T}: Add one mana of the chosen color.
// {1}, {T}: For each color among monocolored permanents you control, add one mana of that color.
pub fn card() -> CardDefinition {
    CardDefinition::land(TARNATION_VISTA, "Tarnation Vista")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::Color))
        .with_ability(tap_mana_ability(Effect::produce(
            ManaProduce::ChosenColor { count: 1.into() },
        )))
        .with_ability(mana_ability(
            vec![mana("{1}"), Cost::Tap],
            Effect::produce(ManaProduce::EachColorAmong(
                // Monocolored: exactly one color (rule 105.2a).
                ObjectFilter::permanent()
                    .you_control()
                    .with(Predicate::Color(Color::ALL.to_vec()))
                    .with(Predicate::Not(Box::new(Predicate::Multicolored))),
            )),
        ))
}
