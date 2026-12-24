use crate::helpers::*;
use crate::ids::PHYREXIAN_WAR_BEAST;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Phyrexian War Beast: When this creature leaves the battlefield, sacrifice a land and this creature deals 1 damage to you.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PHYREXIAN_WAR_BEAST,"Phyrexian War Beast","{3}",&["Phyrexian","Beast"],3,4).also_type(CardType::Artifact)
.with_ability(Ability::triggered(Trigger::this_leaves(), vec![], Effect::seq(vec![Effect::PlayerSacrifices { player: PlayerRef::Controller, filter: ObjectFilter::permanent().with_type(CardType::Land), count: Amount::Fixed(1) }, Effect::damage(1, DamageTo::Players(PlayerRef::Controller))])).with_text("When this creature leaves the battlefield, sacrifice a land and this creature deals 1 damage to you."))
}
