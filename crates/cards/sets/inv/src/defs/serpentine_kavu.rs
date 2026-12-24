use crate::helpers::*;
use crate::ids::SERPENTINE_KAVU;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Serpentine Kavu: {R}: This creature gains haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SERPENTINE_KAVU,
        "Serpentine Kavu",
        "{4}{G}",
        &["Kavu"],
        4,
        4,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{R}")],
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Haste),
        )
        .with_text("{R}: This creature gains haste until end of turn."),
    )
}
