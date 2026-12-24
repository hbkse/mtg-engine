use crate::helpers::ice_age::target_may_draw;
use crate::helpers::*;
use crate::ids::PHELDDAGRIF;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Phelddagrif: {G}: Phelddagrif gains trample until end of turn. Target opponent creates a 1/1 green Hippo creature token.
// {W}: Phelddagrif gains flying until end of turn. Target opponent gains 2 life.
// {U}: Return Phelddagrif to its owner's hand. Target opponent may draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PHELDDAGRIF,"Phelddagrif","{1}{G}{W}{U}",&["Phelddagrif"],4,4).legendary()
.with_ability(Ability::activated(vec![mana("{G}")], vec![TargetSpec::opponent()], Effect::seq(vec![Effect::gain_keyword(Objects::This, Keyword::Trample), Effect::create_tokens_for(PlayerRef::Target(0), token("akh", token_ids::HIPPO), Amount::Fixed(1))])).with_text("{G}: Phelddagrif gains trample until end of turn. Target opponent creates a 1/1 green Hippo creature token."))
.with_ability(Ability::activated(vec![mana("{W}")], vec![TargetSpec::opponent()], Effect::seq(vec![Effect::gain_keyword(Objects::This, Keyword::Flying), Effect::GainLife { player: PlayerRef::Target(0), amount: Amount::Fixed(2) }])).with_text("{W}: Phelddagrif gains flying until end of turn. Target opponent gains 2 life."))
.with_ability(Ability::activated(vec![mana("{U}")], vec![TargetSpec::opponent()], Effect::seq(vec![Effect::ReturnToHand(Objects::This), target_may_draw(0)])).with_text("{U}: Return Phelddagrif to its owner's hand. Target opponent may draw a card."))
}
