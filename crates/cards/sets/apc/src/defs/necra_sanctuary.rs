use crate::helpers::*;
use crate::ids::NECRA_SANCTUARY;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Necra Sanctuary: At the beginning of your upkeep, if you control a green or white permanent, target player loses 1 life. If you control a green permanent and a white permanent, that player loses 3 life instead.
pub fn card() -> CardDefinition {
    let green = || you_control_one(ObjectFilter::permanent().color(Color::Green));
    let white = || you_control_one(ObjectFilter::permanent().color(Color::White));
    CardDefinition::enchantment(NECRA_SANCTUARY, "Necra Sanctuary", "{2}{B}").with_ability(
        Ability::triggered_if(
            Trigger::your_upkeep(),
            Condition::Any(vec![green(), white()]),
            vec![TargetSpec::player()],
            Effect::if_else(
                Condition::All(vec![green(), white()]),
                lose(3, PlayerRef::Target(0)),
                lose(1, PlayerRef::Target(0)),
            ),
        )
        .with_text("At the beginning of your upkeep, if you control a green or white permanent, target player loses 1 life. If you control a green permanent and a white permanent, that player loses 3 life instead."),
    )
}
