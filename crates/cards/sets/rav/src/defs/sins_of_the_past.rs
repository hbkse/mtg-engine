use crate::helpers::*;
use crate::ids::SINS_OF_THE_PAST;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayTerms, PlayUntil};
use mtg_engine_core::target::TargetSpec;

// Sins of the Past: Until end of turn, you may cast target instant or sorcery card from your graveyard without paying its mana cost. If that spell would be put into your graveyard, exile it instead. Exile Sins of the Past.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SINS_OF_THE_PAST, "Sins of the Past", "{4}{B}{B}").spell(
        vec![TargetSpec::object(instant_or_sorcery_in_your_graveyard())],
        Effect::seq(vec![
            Effect::MayPlay {
                what: Objects::Target(0),
                choose: None,
                until: PlayUntil::EndOfTurn,
                free: true,
                cast_only: true,
                terms: PlayTerms {
                    exiled_instead_of_graveyard: true,
                    ..Default::default()
                },
            },
            Effect::exile(Objects::This),
        ]),
    )
}
