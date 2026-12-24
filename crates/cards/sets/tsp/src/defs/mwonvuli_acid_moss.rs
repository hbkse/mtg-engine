use crate::ids::MWONVULI_ACID_MOSS;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Mwonvuli Acid-Moss: Destroy target land. Search your library for a Forest card, put that card onto the battlefield tapped, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MWONVULI_ACID_MOSS, "Mwonvuli Acid-Moss", "{2}{G}{G}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().with_type(CardType::Land),
        )],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            Effect::search_library(
                ObjectFilter::card_in_library().subtype("Forest"),
                1,
                CardDestination::BattlefieldTapped,
            ),
        ]),
    )
}
