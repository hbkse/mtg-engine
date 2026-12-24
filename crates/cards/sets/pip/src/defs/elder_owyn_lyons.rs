use crate::helpers::*;
use crate::ids::ELDER_OWYN_LYONS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Elder Owyn Lyons: Artifacts you control have ward {1}. (Whenever an artifact you control becomes the target of a spell or ability an opponent controls, counter it unless that player pays {1}.)
// When Elder Owyn Lyons enters or dies, return target artifact card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ELDER_OWYN_LYONS, "Elder Owyn Lyons", "{2}{W}{U}", &["Human", "Knight"], 3, 3).legendary().with_ability(have(ObjectFilter::permanent().with_type(CardType::Artifact).you_control(), Ability::ward("{1}", 0))).with_ability(Ability::triggered(Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_dies()]), vec![TargetSpec::object(ObjectFilter::card_in_graveyard().you_own().with_type(CardType::Artifact))], Effect::ReturnToHand(Objects::Target(0))).with_text("When Elder Owyn Lyons enters or dies, return target artifact card from your graveyard to your hand."))
}
