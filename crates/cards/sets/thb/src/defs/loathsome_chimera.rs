use crate::ids::LOATHSOME_CHIMERA;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::object::CounterKind;

// Loathsome Chimera: Escape—{4}{G}, Exile three other cards from your graveyard. (You may cast this card from your graveyard for its escape cost.)
// This creature escapes with a +1/+1 counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LOATHSOME_CHIMERA,
        "Loathsome Chimera",
        "{2}{G}",
        &["Chimera"],
        4,
        1,
    )
    .with_ability(Ability::escape("{4}{G}", 3))
    .with_ability(Ability::escapes_with_counters(
        CounterKind::PlusOnePlusOne,
        1,
    ))
}
