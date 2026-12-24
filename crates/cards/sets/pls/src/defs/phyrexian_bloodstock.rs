use crate::ids::PHYREXIAN_BLOODSTOCK;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Phyrexian Bloodstock: When this creature leaves the battlefield, destroy target white creature. It can't be regenerated.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PHYREXIAN_BLOODSTOCK, "Phyrexian Bloodstock", "{4}{B}", &["Phyrexian", "Zombie"], 3, 3)
        .with_ability(
            Ability::triggered(
                Trigger::this_leaves(),
                vec![TargetSpec::object(
                    ObjectFilter::creature().color(Color::White),
                )],
                Effect::destroy_no_regeneration(Objects::Target(0)),
            )
            .with_text("When this creature leaves the battlefield, destroy target white creature. It can't be regenerated."),
        )
}
