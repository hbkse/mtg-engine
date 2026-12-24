use crate::ids::FROM_FATHER_TO_SON;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Condition, Effect};
use mtg_engine_core::target::ObjectFilter;

// From Father to Son: Search your library for a Vehicle card, reveal it, and put it into your hand. If this spell was cast from a graveyard, put that card onto the battlefield instead. Then shuffle.
// Flashback {4}{W}{W}{W} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    let search = |destination| {
        Effect::search_library(
            ObjectFilter::card_in_library().subtype("Vehicle"),
            1,
            destination,
        )
    };
    CardDefinition::sorcery(FROM_FATHER_TO_SON, "From Father to Son", "{1}{W}")
        .spell(
            vec![],
            Effect::if_else(
                Condition::CastFromGraveyard,
                search(CardDestination::Battlefield),
                search(CardDestination::Hand),
            ),
        )
        .with_ability(Ability::flashback("{4}{W}{W}{W}"))
}
