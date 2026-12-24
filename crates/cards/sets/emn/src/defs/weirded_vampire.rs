use crate::ids::WEIRDED_VAMPIRE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Weirded Vampire: Madness {2}{B} (If you discard this card, discard it into exile. When you do, cast it for its madness cost or put it into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WEIRDED_VAMPIRE,
        "Weirded Vampire",
        "{3}{B}",
        &["Vampire", "Horror"],
        3,
        3,
    )
    .with_ability(Ability::madness("{2}{B}"))
}
