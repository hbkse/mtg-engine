use crate::helpers::*;
use crate::ids::VIPER_CRUEL_CONSPIRATOR;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Viper, Cruel Conspirator: {B}: Target creature that's attacking alone gets +1/+1 until end of turn.
// {B}: Target creature that's attacking alone gains your choice of deathtouch or lifelink until end of turn.
pub fn card() -> CardDefinition {
    let alone = || TargetSpec::object(ObjectFilter::creature().attacking_alone());
    CardDefinition::creature(
        VIPER_CRUEL_CONSPIRATOR,
        "Viper, Cruel Conspirator",
        "{1}{B}",
        &["Human", "Assassin", "Villain"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::activated(vec![mana("{B}")], vec![alone()], Effect::pump(0, 1, 1))
            .with_text("{B}: Target creature that's attacking alone gets +1/+1 until end of turn."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{B}")],
            vec![alone()],
            Effect::ChoiceOf(vec![
                Effect::gain_keyword(Objects::Target(0), Keyword::Deathtouch),
                Effect::gain_keyword(Objects::Target(0), Keyword::Lifelink),
            ]),
        )
        .with_text("{B}: Target creature that's attacking alone gains your choice of deathtouch or lifelink until end of turn."),
    )
}
