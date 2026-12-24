use crate::helpers::*;
use crate::ids::MOX_TANTALITE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Mox Tantalite: Suspend 3—{0} (Rather than cast this card from your hand, pay {0} and exile it with three time counters on it. At the beginning of your upkeep, remove a time counter. When the last is removed, you may cast it without paying its mana cost.)
// {T}: Add one mana of any color.
pub fn card() -> CardDefinition {
    // No mana cost (rules 202.1b, 118.6): only cast through suspend.
    CardDefinition::artifact(MOX_TANTALITE, "Mox Tantalite", "")
        .suspend(3, "{0}")
        .with_ability(Ability::tap_for_mana_of_choice(&all_colors()))
}
