use crate::helpers::*;
use crate::ids::LONGHORN_FIREBEAST;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageTo, Effect, Objects, PlayerRef};

// Longhorn Firebeast: When this creature enters, any opponent may have it deal 5 damage to them. If a player does, sacrifice this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(LONGHORN_FIREBEAST, "Longhorn Firebeast", "{2}{R}", &["Elemental", "Ox", "Beast"], 3, 2)
    .with_ability(Ability::triggered(Trigger::this_enters(), vec![], Effect::ForEachPlayer { players: PlayerRef::EachOpponent, effect: Box::new(Effect::ChosenBy { chooser: PlayerRef::ThatPlayer, effect: Box::new(may(Effect::seq(vec![Effect::damage(5, DamageTo::Players(PlayerRef::ThatPlayer)), Effect::sacrifice(Objects::This)]))) }) }).with_text("When this creature enters, any opponent may have it deal 5 damage to them. If a player does, sacrifice this creature."))
}
