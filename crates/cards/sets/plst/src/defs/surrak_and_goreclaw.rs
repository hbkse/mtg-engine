use crate::helpers::*;
use crate::ids::SURRAK_AND_GORECLAW;
use mtg_engine_core::ability::{
    Ability,
    Keyword::{Haste, Trample},
    Trigger,
};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Surrak and Goreclaw: Trample
// Other creatures you control have trample.
// Whenever another nontoken creature you control enters, put a +1/+1 counter on it. It gains haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SURRAK_AND_GORECLAW,
        "Surrak and Goreclaw",
        "{4}{G}{G}",
        &["Human", "Bear"],
        6,
        5,
    )
    .legendary()
    .with_keywords(&[Trample])
    .with_ability(Ability::grant(creatures_you_control().other(), Trample))
    .with_ability(
        Ability::triggered(
            Trigger::enters(creatures_you_control().other().token(false)),
            vec![],
            Effect::seq(vec![
                plus_one_counter(Objects::Triggering),
                Effect::gain_keyword(Objects::Triggering, Haste),
            ]),
        )
        .with_text("Whenever another nontoken creature you control enters, put a +1/+1 counter on it. It gains haste until end of turn."),
    )
}
