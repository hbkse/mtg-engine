use crate::helpers::*;
use crate::ids::WILD_HYPOTHESIS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};

// Wild Hypothesis: Create a 0/0 green and blue Fractal creature token. Put X +1/+1 counters on it.
// Surveil 2. (Look at the top two cards of your library, then put any number of them into your graveyard and the rest on top of your library in any order.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(WILD_HYPOTHESIS, "Wild Hypothesis", "{X}{G}").spell(
        vec![],
        Effect::seq(vec![fractal_with_counters(Amount::X), Effect::surveil(2)]),
    )
}
