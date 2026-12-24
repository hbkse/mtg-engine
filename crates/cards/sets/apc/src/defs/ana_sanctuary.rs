use crate::helpers::*;
use crate::ids::ANA_SANCTUARY;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Ana Sanctuary: At the beginning of your upkeep, if you control a blue or black permanent, target creature gets +1/+1 until end of turn. If you control a blue permanent and a black permanent, that creature gets +5/+5 until end of turn instead.
pub fn card() -> CardDefinition {
    let blue = || you_control_one(ObjectFilter::permanent().color(Color::Blue));
    let black = || you_control_one(ObjectFilter::permanent().color(Color::Black));
    CardDefinition::enchantment(ANA_SANCTUARY, "Ana Sanctuary", "{2}{G}").with_ability(
        Ability::triggered_if(
            Trigger::your_upkeep(),
            Condition::Any(vec![blue(), black()]),
            vec![TargetSpec::creature()],
            Effect::if_else(
                Condition::All(vec![blue(), black()]),
                Effect::pump(0, 5, 5),
                Effect::pump(0, 1, 1),
            ),
        )
        .with_text("At the beginning of your upkeep, if you control a blue or black permanent, target creature gets +1/+1 until end of turn. If you control a blue permanent and a black permanent, that creature gets +5/+5 until end of turn instead."),
    )
}
