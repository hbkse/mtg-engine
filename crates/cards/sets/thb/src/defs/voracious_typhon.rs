use crate::ids::VORACIOUS_TYPHON;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::object::CounterKind;

// Voracious Typhon: Escape—{5}{G}{G}, Exile four other cards from your graveyard. (You may cast this card from your graveyard for its escape cost.)
// This creature escapes with three +1/+1 counters on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VORACIOUS_TYPHON,
        "Voracious Typhon",
        "{2}{G}{G}",
        &["Snake", "Beast"],
        4,
        4,
    )
    .with_ability(Ability::escape("{5}{G}{G}", 4))
    .with_ability(Ability::escapes_with_counters(
        CounterKind::PlusOnePlusOne,
        3,
    ))
}
