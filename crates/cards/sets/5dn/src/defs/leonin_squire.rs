use crate::ids::LEONIN_SQUIRE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Leonin Squire: When this creature enters, return target artifact card with mana value 1 or less from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(LEONIN_SQUIRE, "Leonin Squire", "{1}{W}", &["Cat", "Soldier"], 2, 2)
.with_ability(Ability::triggered(Trigger::this_enters(), vec![TargetSpec::object(ObjectFilter::card_in_graveyard().with_type(CardType::Artifact).max_mana_value(1).you_own())], Effect::ReturnToHand(Objects::Target(0))).with_text("When this creature enters, return target artifact card with mana value 1 or less from your graveyard to your hand."))
}
