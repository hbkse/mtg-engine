use crate::helpers::*;
use crate::ids::AURIOK_SALVAGERS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Auriok Salvagers: {1}{W}: Return target artifact card with mana value 1 or less from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(AURIOK_SALVAGERS, "Auriok Salvagers", "{3}{W}", &["Human", "Soldier"], 2, 4)
.with_ability(Ability::activated(vec![mana("{1}{W}")], vec![TargetSpec::object(ObjectFilter::card_in_graveyard().with_type(CardType::Artifact).max_mana_value(1).you_own())], Effect::ReturnToHand(Objects::Target(0))).with_text("{1}{W}: Return target artifact card with mana value 1 or less from your graveyard to your hand."))
}
