use crate::ids::ZOMBIE_ASSASSIN;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Zombie Assassin: {T}, Exile two cards from your graveyard and this creature: Destroy target nonblack creature. It can't be regenerated.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ZOMBIE_ASSASSIN, "Zombie Assassin", "{4}{B}", &["Zombie", "Assassin"], 3, 2)
    .with_ability(Ability::activated(vec![Cost::Tap, Cost::exile_cards(ObjectFilter::card_in_graveyard().you_own(), 2), Cost::ExileThis], vec![TargetSpec::object(ObjectFilter::creature().not_color(Color::Black))], Effect::destroy_no_regeneration(Objects::Target(0))).with_text("{T}, Exile two cards from your graveyard and this creature: Destroy target nonblack creature. It can't be regenerated."))
}
