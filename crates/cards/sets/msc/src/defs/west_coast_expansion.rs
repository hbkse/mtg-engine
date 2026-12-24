use crate::ids::WEST_COAST_EXPANSION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// West Coast Expansion: Draw X cards. If X is 5 or more, you may cast a Hero spell from your hand without paying its mana cost.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(WEST_COAST_EXPANSION, "West Coast Expansion", "{X}{U}{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: Amount::X,
            },
            Effect::when(
                Condition::AmountAtLeast {
                    amount: Amount::X,
                    n: 5,
                },
                Effect::cast_any_number(
                    Objects::Matching(ObjectFilter::card_in_hand().you_own()),
                    true,
                )
                .casting_spells(ObjectFilter::spell().subtype("Hero"))
                .cast_up_to(1),
            ),
        ]),
    )
}
