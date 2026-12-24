use crate::helpers::*;
use crate::ids::DRALNUS_PET;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Objects, Quantity};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Dralnu's Pet: Kicker—{2}{B}, Discard a creature card. (You may pay {2}{B} and discard a creature card in addition to any other costs as you cast this spell.)
// If this creature was kicked, it enters with flying and with X +1/+1 counters on it, where X is the discarded card's mana value.
pub fn card() -> CardDefinition {
    let card = CardDefinition::creature(
        DRALNUS_PET,
        "Dralnu's Pet",
        "{1}{U}{U}",
        &["Shapeshifter"],
        2,
        2,
    )
    .with_ability(Ability::kicker_with(vec![
        mana("{2}{B}"),
        Cost::DiscardMatching(ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Creature)),
    ]));
    enters_kicked_with(
        card,
        Condition::Kicked,
        // Rule 400.7j: the card discarded for the kicker.
        Amount::Quantity {
            of: Objects::DiscardedForCost,
            what: Quantity::ManaValue,
        },
        Ability::Keyword(Keyword::Flying),
    )
}
