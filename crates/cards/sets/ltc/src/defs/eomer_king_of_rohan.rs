use crate::helpers::*;
use crate::ids::EOMER_KING_OF_ROHAN;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::*;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Éomer, King of Rohan: Double strike
// Éomer enters with a +1/+1 counter on it for each other Human you control.
// When Éomer enters, target player becomes the monarch. Éomer deals damage equal to its power to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(EOMER_KING_OF_ROHAN, "Éomer, King of Rohan", "{3}{R}{W}", &["Human", "Noble"], 2, 2).legendary()
.with_keywords(&[Keyword::DoubleStrike])
.with_ability(Ability::Static(StaticAbility::EntersWithCounters { filter: ObjectFilter::attached_self(), counter: CounterKind::PlusOnePlusOne, count: count(ObjectFilter::permanent().subtype("Human").you_control().other()), condition: None }))
.with_ability(Ability::triggered(Trigger::this_enters(), vec![TargetSpec::player(), TargetSpec::any_target().separate_word()], Effect::seq(vec![
    Effect::become_monarch(PlayerRef::Target(0)),
    deals_its(Objects::This, DamageTo::Target(1), Quantity::Power),
])).with_text("When Éomer enters, target player becomes the monarch. Éomer deals damage equal to its power to any target."))
}
