use crate::ids::MAGA_TRAITOR_TO_MORTALS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::effect::Quantity;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Maga, Traitor to Mortals: Maga enters with X +1/+1 counters on it.
// When Maga enters, target player loses life equal to the number of +1/+1 counters on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MAGA_TRAITOR_TO_MORTALS, "Maga, Traitor to Mortals", "{X}{B}{B}{B}", &["Human", "Wizard"], 0, 0)
.legendary()
.with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::X,
        condition: None,
    }))
.with_ability(Ability::triggered(Trigger::this_enters(), vec![TargetSpec::player()], Effect::LoseLife { player: PlayerRef::Target(0), amount: Amount::Quantity { of: Objects::This, what: Quantity::Counters(CounterKind::PlusOnePlusOne) } }).with_text("When Maga enters, target player loses life equal to the number of +1/+1 counters on it."))
}
