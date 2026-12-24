use crate::helpers::*;
use crate::ids::FRENETIC_EFREET;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Frenetic Efreet: Flying
// {0}: Flip a coin. If you win the flip, this creature phases out. If you lose the flip, sacrifice this creature. (While it's phased out, it's treated as though it doesn't exist. It phases in before you untap during your next untap step.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FRENETIC_EFREET,
        "Frenetic Efreet",
        "{1}{U}{R}",
        &["Efreet"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![mana("{0}")],
            vec![],
            Effect::flip_coin(
                Some(Effect::phase_out(Objects::This)),
                Some(Effect::sacrifice(Objects::This)),
            ),
        )
        .with_text("{0}: Flip a coin. If you win the flip, this creature phases out. If you lose the flip, sacrifice this creature."),
    )
}
