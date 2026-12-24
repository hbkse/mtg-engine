use crate::helpers::*;
use crate::ids::ANURID_SWARMSNAPPER;
use mtg_engine_core::ability::{Ability, Keyword, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Anurid Swarmsnapper: Reach (This creature can block creatures with flying.)
// {1}{G}: This creature can block an additional creature this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ANURID_SWARMSNAPPER,
        "Anurid Swarmsnapper",
        "{2}{G}",
        &["Frog", "Beast"],
        1,
        4,
    )
    .with_keywords(&[Keyword::Reach])
    .with_ability(
        Ability::activated(
            vec![mana("{1}{G}")],
            vec![],
            Effect::restrict(Objects::This, Restriction::block_additional(1)),
        )
        .with_text("{1}{G}: This creature can block an additional creature this turn."),
    )
}
