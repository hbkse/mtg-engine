use crate::helpers::*;
use crate::ids::RAINBOW_EFREET;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Rainbow Efreet: Flying
// {U}{U}: This creature phases out. (While it's phased out, it's treated as though it doesn't exist. It phases in before you untap during your next untap step.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAINBOW_EFREET,
        "Rainbow Efreet",
        "{3}{U}",
        &["Efreet"],
        3,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![mana("{U}{U}")],
            vec![],
            Effect::phase_out(Objects::This),
        )
        .with_text("{U}{U}: This creature phases out."),
    )
}
