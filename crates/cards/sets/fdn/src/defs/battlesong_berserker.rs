use crate::ids::BATTLESONG_BERSERKER;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Battlesong Berserker: Whenever you attack, target creature you control gets +1/+0 and gains menace until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BATTLESONG_BERSERKER,
        "Battlesong Berserker",
        "{3}{R}",
        &["Human", "Berserker"],
        3,
        4,
    )
    .with_ability(Ability::triggered(
        Trigger::attack(Who::You, 1),
        vec![TargetSpec::creature().you_control()],
        Effect::seq(vec![
            Effect::pump(0, 1, 0),
            Effect::gain_keyword(Objects::Target(0), Menace),
        ]),
    ).with_text("Whenever you attack, target creature you control gets +1/+0 and gains menace until end of turn. (It can't be blocked except by two or more creatures.)"))
}
