use crate::ids::HIDDEN_PATH;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Hidden Path: Green creatures have forestwalk.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(HIDDEN_PATH, "Hidden Path", "{2}{G}{G}{G}{G}").with_ability(
        Ability::grant(
            ObjectFilter::creature().color(Color::Green),
            Keyword::Forestwalk,
        ),
    )
}
