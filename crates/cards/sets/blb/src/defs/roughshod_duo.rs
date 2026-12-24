use crate::helpers::*;
use crate::ids::ROUGHSHOD_DUO;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Roughshod Duo: Trample
// Whenever you expend 4, target creature you control gets +1/+1 and gains trample until end of turn. (You expend 4 as you spend your fourth total mana to cast spells during a turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ROUGHSHOD_DUO,
        "Roughshod Duo",
        "{2}{R}",
        &["Mouse", "Raccoon"],
        3,
        2,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::triggered(
            Trigger::expend(Who::You, 4),
            vec![TargetSpec::object(creatures_you_control())],
            Effect::seq(vec![
                Effect::pump(0, 1, 1),
                Effect::gain_keyword(Objects::Target(0), Keyword::Trample),
            ]),
        )
        .with_text("Whenever you expend 4, target creature you control gets +1/+1 and gains trample until end of turn."),
    )
}
