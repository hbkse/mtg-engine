use crate::helpers::*;
use crate::ids::CRATERCLAW_COLOSSUS;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};

// Craterclaw Colossus: Haste. When this creature enters, creatures you control gain trample and get +X/+0 until end of turn, where X is the number of artifacts you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CRATERCLAW_COLOSSUS,
        "Craterclaw Colossus",
        "{4}{R}{R}{R}",
        &["Beast", "Construct"],
        5,
        5,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Haste])
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::gain_keyword(Objects::Matching(creatures_you_control()), Trample),
            pump_all(creatures_you_control(), artifacts_you_control()),
        ]))
        .with_text("When this creature enters, creatures you control gain trample and get +X/+0 until end of turn, where X is the number of artifacts you control."),
    )
}
