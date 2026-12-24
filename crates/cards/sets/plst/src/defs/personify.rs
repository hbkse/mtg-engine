use crate::helpers::*;
use crate::ids::PERSONIFY;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Personify: Exile target creature you control, then return that card to the battlefield under its owner's control. Create a 1/1 colorless Shapeshifter creature token with changeling. (It's every creature type.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(PERSONIFY, "Personify", "{1}{W}").spell(
        vec![TargetSpec::creature().you_control()],
        Effect::seq(vec![
            Effect::exile(Objects::Target(0)).named("exiled"),
            // "That card": the object it became in exile (400.7j).
            Effect::PutOntoBattlefield {
                what: Objects::named("exiled"),
                owner_controls: true,
                under: None,
                attached_to: None,
                tapped: false,
                counters: vec![],
            },
            Effect::create_tokens(token("ecl", token_ids::SHAPESHIFTER_1_1_COLORLESS), 1),
        ]),
    )
}
