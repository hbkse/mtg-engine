use crate::ids::THE_UNSPEAKABLE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// The Unspeakable: Flying, trample
// Whenever The Unspeakable deals combat damage to a player, you may return target Arcane card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(THE_UNSPEAKABLE, "The Unspeakable", "{6}{U}{U}{U}", &["Spirit"], 6, 7)
.legendary()
.with_keywords(&[Keyword::Flying, Keyword::Trample])
.with_ability(Ability::triggered(Trigger::this_deals_combat_damage_to_player(), vec![TargetSpec::object(ObjectFilter::card_in_graveyard().subtype("Arcane").you_own())], Effect::Optional { effect: Box::new(Effect::ReturnToHand(Objects::Target(0))) }).with_text("Whenever The Unspeakable deals combat damage to a player, you may return target Arcane card from your graveyard to your hand."))
}
