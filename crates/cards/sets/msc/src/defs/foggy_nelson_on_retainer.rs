use crate::helpers::*;
use crate::ids::FOGGY_NELSON_ON_RETAINER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Foggy Nelson, On Retainer: Flash
// When Foggy Nelson enters, put a +1/+1 counter on another target creature you control. It gains hexproof until end of turn. (It can't be the target of spells or abilities your opponents control.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FOGGY_NELSON_ON_RETAINER,
        "Foggy Nelson, On Retainer",
        "{2}{W}",
        &["Human", "Advisor"],
        1,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Flash])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(creatures_you_control().other())],
            Effect::seq(vec![
                plus_counter(0),
                Effect::gain_keyword(Objects::Target(0), Keyword::Hexproof),
            ]),
        )
        .with_text("When Foggy Nelson enters, put a +1/+1 counter on another target creature you control. It gains hexproof until end of turn."),
    )
}
