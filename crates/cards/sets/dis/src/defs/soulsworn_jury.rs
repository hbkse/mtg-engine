use crate::helpers::*;
use crate::ids::SOULSWORN_JURY;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Soulsworn Jury: Defender (This creature can't attack.)
// {1}{U}, Sacrifice this creature: Counter target creature spell.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SOULSWORN_JURY,
        "Soulsworn Jury",
        "{2}{W}",
        &["Spirit"],
        1,
        4,
    )
    .with_keywords(&[Keyword::Defender])
    .with_ability(
        Ability::activated(
            vec![mana("{1}{U}"), Cost::SacrificeThis],
            vec![TargetSpec::object(
                ObjectFilter::spell().with_type(CardType::Creature),
            )],
            Effect::counter(0),
        )
        .with_text("{1}{U}, Sacrifice this creature: Counter target creature spell."),
    )
}
