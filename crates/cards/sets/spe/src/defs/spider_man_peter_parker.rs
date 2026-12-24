use crate::helpers::*;
use crate::ids::SPIDER_MAN_PETER_PARKER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Spider-Man, Peter Parker: Flying (This creature can't be blocked except by creatures with flying or reach.)
// Whenever you gain life, put a +1/+1 counter on target creature you control. It gains indestructible until end of turn. (Damage and effects that say "destroy" don't destroy it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPIDER_MAN_PETER_PARKER,
        "Spider-Man, Peter Parker",
        "{3}{W}{W}",
        &["Spider", "Human", "Hero"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::gains_life(Who::You, false),
            vec![TargetSpec::object(creatures_you_control())],
            Effect::seq(vec![
                plus_one_counter(Objects::Target(0)),
                Effect::gain_keyword(Objects::Target(0), Keyword::Indestructible),
            ]),
        )
        .with_text("Whenever you gain life, put a +1/+1 counter on target creature you control. It gains indestructible until end of turn."),
    )
}
