use crate::ids::DWARVEN_STRIKE_FORCE;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Dwarven Strike Force: Discard a card at random: This creature gains first strike and haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DWARVEN_STRIKE_FORCE, "Dwarven Strike Force", "{4}{R}", &["Dwarf", "Berserker"], 4, 3)
    .with_ability(Ability::activated(vec![Cost::DiscardAtRandom], vec![], Effect::seq(vec![Effect::gain_keyword(Objects::This, Keyword::FirstStrike), Effect::gain_keyword(Objects::This, Keyword::Haste)])).with_text("Discard a card at random: This creature gains first strike and haste until end of turn."))
}
