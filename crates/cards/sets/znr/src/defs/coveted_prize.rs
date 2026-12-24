use crate::helpers::*;
use crate::ids::COVETED_PRIZE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CardDestination, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Coveted Prize: This spell costs {1} less to cast for each creature in your party.
// Search your library for a card, put it into your hand, then shuffle. If you have a full party, you may cast a spell with mana value 4 or less from your hand without paying its mana cost.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(COVETED_PRIZE, "Coveted Prize", "{4}{B}")
        .with_ability(Ability::CostsLessBy(party_size()))
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::search_library(ObjectFilter::card_in_library(), 1, CardDestination::Hand),
                Effect::when(
                    full_party(),
                    Effect::may_cast(
                        Objects::Matching(ObjectFilter::card_in_hand().you_own()),
                        true,
                    )
                    .cast_mana_value_at_most(Amount::Fixed(4)),
                ),
            ]),
        )
}
