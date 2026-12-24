use crate::ids::BRUSE_TARL_BOORISH_HERDER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Bruse Tarl, Boorish Herder: Whenever Bruse Tarl enters or attacks, target creature you control gains double strike and lifelink until end of turn.
// Partner (You can have two commanders if both have partner.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BRUSE_TARL_BOORISH_HERDER,
        "Bruse Tarl, Boorish Herder",
        "{2}{R}{W}",
        &["Human", "Ally"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Partner])
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
            vec![TargetSpec::creature().you_control()],
            Effect::seq(vec![
                Effect::gain_keyword(Objects::Target(0), Keyword::DoubleStrike),
                Effect::gain_keyword(Objects::Target(0), Keyword::Lifelink),
            ]),
        )
        .with_text(
            "Whenever Bruse Tarl enters or attacks, target creature you control gains double strike and lifelink until end of turn.",
        ),
    )
}
