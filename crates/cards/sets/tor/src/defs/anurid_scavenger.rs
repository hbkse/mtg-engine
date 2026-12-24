use crate::helpers::*;
use crate::ids::ANURID_SCAVENGER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::mana::Color;

// Anurid Scavenger: Protection from black
// At the beginning of your upkeep, sacrifice this creature unless you put a card from your graveyard on the bottom of your library.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ANURID_SCAVENGER, "Anurid Scavenger", "{2}{G}", &["Frog", "Beast"], 3, 3)
    .with_ability(protection_from(Color::Black))
    .with_ability(Ability::triggered(Trigger::your_upkeep(), vec![], unless_paid(PlayerRef::Controller, putting_cards_on_the_bottom(1), Effect::sacrifice(Objects::This))).with_text("At the beginning of your upkeep, sacrifice this creature unless you put a card from your graveyard on the bottom of your library."))
}
