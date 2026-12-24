use crate::helpers::*;
use crate::ids::WOEBEARER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Woebearer: Fear (This creature can't be blocked except by artifact creatures and/or black creatures.)
// Whenever this creature deals combat damage to a player, you may return target creature card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WOEBEARER, "Woebearer", "{4}{B}", &["Zombie"], 2, 3)
.with_keywords(&[Keyword::Fear])
.with_ability(Ability::triggered(Trigger::this_deals_combat_damage_to_player(), vec![TargetSpec::object(creature_card_in_your_graveyard())], Effect::Optional {
                effect: Box::new(Effect::ReturnToHand(Objects::Target(0))),
            }).with_text("Whenever this creature deals combat damage to a player, you may return target creature card from your graveyard to your hand."))
}
