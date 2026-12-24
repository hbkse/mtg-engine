use crate::helpers::*;
use crate::ids::LIM_DULS_HEX;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef, ResolutionCost};

// Lim-Dûl's Hex: At the beginning of your upkeep, for each player, this enchantment deals 1 damage to that player unless they pay {B} or {3}.
pub fn card() -> CardDefinition {
    let mana = |c: &str| ResolutionCost::Mana {
        mana: cost(c),
        life: 0,
    };
    CardDefinition::enchantment(LIM_DULS_HEX,"Lim-Dûl's Hex","{1}{B}")
.with_ability(Ability::triggered(Trigger::your_upkeep(), vec![], Effect::ForEachPlayer { players: PlayerRef::EachPlayer, effect: Box::new(Effect::PayOrElse { payer: PlayerRef::ThatPlayer, cost: ResolutionCost::OneOf(vec![mana("{B}"), mana("{3}")]), then: None, otherwise: Some(Box::new(Effect::DealDamage { from: Objects::This, to: DamageTo::Players(PlayerRef::ThatPlayer), amount: Amount::Fixed(1) })) }) }).with_text("At the beginning of your upkeep, for each player, this enchantment deals 1 damage to that player unless they pay {B} or {3}."))
}
