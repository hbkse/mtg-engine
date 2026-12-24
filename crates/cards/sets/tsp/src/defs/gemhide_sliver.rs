use crate::helpers::*;
use crate::ids::GEMHIDE_SLIVER;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Gemhide Sliver: All Slivers have "{T}: Add one mana of any color."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GEMHIDE_SLIVER,
        "Gemhide Sliver",
        "{1}{G}",
        &["Sliver"],
        1,
        1,
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::permanent().subtype("Sliver"),
        // A granted mana ability (rule 605.1a).
        ability: Box::new(Ability::tap_for_mana_of_choice(&all_colors())),
    }))
}
