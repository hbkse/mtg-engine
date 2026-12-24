use crate::helpers::*;
use crate::ids::SAMUT_TYRANT_SMASHER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Samut, Tyrant Smasher: Creatures you control have haste.
// −1: Target creature gets +2/+1 and gains haste until end of turn. Scry 1.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        SAMUT_TYRANT_SMASHER,
        "Samut, Tyrant Smasher",
        "{2}{R/G}{R/G}",
        "Samut",
        5,
    )
    .legendary()
    .with_ability(Ability::grant(creatures_you_control(), Keyword::Haste))
    .with_ability(
        Ability::loyalty(
            -1,
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::pump(0, 2, 1),
                Effect::gain_keyword(Objects::Target(0), Keyword::Haste),
                Effect::scry(1),
            ]),
        )
        .with_text("−1: Target creature gets +2/+1 and gains haste until end of turn. Scry 1."),
    )
}
