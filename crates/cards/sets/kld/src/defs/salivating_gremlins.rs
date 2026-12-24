use crate::ids::SALIVATING_GREMLINS;
use mtg_engine_core::ability::{Ability, Keyword::Trample, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Salivating Gremlins: Whenever an artifact you control enters, this creature gets +2/+0 and gains trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SALIVATING_GREMLINS,
        "Salivating Gremlins",
        "{2}{R}",
        &["Gremlin"],
        2,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::enters(
                ObjectFilter::permanent()
                    .with_type(CardType::Artifact)
                    .you_control(),
            ),
            vec![],
            Effect::seq(vec![
                Effect::pump_self(2, 0),
                Effect::gain_keyword(Objects::This, Trample),
            ]),
        )
        .with_text("Whenever an artifact you control enters, this creature gets +2/+0 and gains trample until end of turn."),
    )
}
