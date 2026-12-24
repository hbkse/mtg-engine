use crate::ids::SEA_DRAKE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Sea Drake: Flying
// When this creature enters, return two target lands you control to their owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SEA_DRAKE, "Sea Drake", "{2}{U}", &["Drake"], 4, 3).with_keywords(&[Keyword::Flying]).with_ability(Ability::triggered(Trigger::this_enters(), vec![TargetSpec::object(ObjectFilter::permanent().with_type(CardType::Land).you_control()).exactly(Amount::Fixed(2))], Effect::ReturnToHand(Objects::EachTarget)).with_text("When this creature enters, return two target lands you control to their owner's hand."))
}
