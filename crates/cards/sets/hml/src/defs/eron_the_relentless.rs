use crate::helpers::*;
use crate::ids::ERON_THE_RELENTLESS;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Eron the Relentless: Haste
// {R}{R}{R}: Regenerate Eron.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ERON_THE_RELENTLESS,
        "Eron the Relentless",
        "{3}{R}{R}",
        &["Human", "Rogue"],
        5,
        2,
    )
    .legendary()
    .with_keywords(&[Keyword::Haste])
    .with_ability(
        Ability::activated(
            vec![mana("{R}{R}{R}")],
            vec![],
            Effect::regenerate(Objects::This),
        )
        .with_text("{R}{R}{R}: Regenerate Eron."),
    )
}
