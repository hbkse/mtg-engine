use crate::helpers::*;
use crate::ids::FRUIT_OF_TIZERUS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::TargetSpec;

// Fruit of Tizerus: Target player loses 2 life.
// Escape—{3}{B}, Exile three other cards from your graveyard. (You may cast this card from your graveyard for its escape cost.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FRUIT_OF_TIZERUS, "Fruit of Tizerus", "{B}")
        .spell(vec![TargetSpec::player()], lose(2, PlayerRef::Target(0)))
        .with_ability(Ability::escape("{3}{B}", 3))
}
