use crate::helpers::*;
use crate::ids::RISHKARS_EXPERTISE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Rishkar's Expertise: Draw cards equal to the greatest power among creatures you control.
// You may cast a spell with mana value 5 or less from your hand without paying its mana cost.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RISHKARS_EXPERTISE, "Rishkar's Expertise", "{4}{G}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: Amount::Aggregate {
                    over: Objects::Matching(creatures_you_control()),
                    what: Aggregate::GreatestPower,
                },
            },
            Effect::may_cast(
                Objects::Matching(ObjectFilter::card_in_hand().you_own()),
                true,
            )
            .cast_mana_value_at_most(Amount::Fixed(5)),
        ]),
    )
}
