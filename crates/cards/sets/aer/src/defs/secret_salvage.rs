use crate::ids::SECRET_SALVAGE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Secret Salvage: Exile target nonland card from your graveyard. Search your library for any number of cards with the same name as that card, reveal them, put them into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SECRET_SALVAGE, "Secret Salvage", "{3}{B}{B}").spell(
        vec![TargetSpec::object(
            ObjectFilter::card_in_graveyard()
                .you_own()
                .not_type(CardType::Land),
        )],
        Effect::seq(vec![
            Effect::exile(Objects::Target(0)),
            Effect::search_library(
                ObjectFilter::card_in_library().same_name_as_target(0),
                u32::MAX,
                CardDestination::Hand,
            ),
        ]),
    )
}
