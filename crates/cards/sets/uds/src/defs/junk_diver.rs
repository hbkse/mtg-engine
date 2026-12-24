use crate::ids::JUNK_DIVER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Junk Diver: Flying
// When this creature dies, return another target artifact card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(JUNK_DIVER, "Junk Diver", "{3}", &["Bird"], 1, 1).also_type(CardType::Artifact)
.with_keywords(&[Keyword::Flying])
.with_ability(Ability::triggered(Trigger::this_dies(), vec![TargetSpec::object(ObjectFilter::card_in_graveyard().with_type(CardType::Artifact).you_own().other())], Effect::ReturnToHand(Objects::Target(0))).with_text("When this creature dies, return another target artifact card from your graveyard to your hand."))
}
