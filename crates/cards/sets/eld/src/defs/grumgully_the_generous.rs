use crate::helpers::*;
use crate::ids::GRUMGULLY_THE_GENEROUS;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::object::CounterKind;

// Grumgully, the Generous: Each other non-Human creature you control enters with an additional +1/+1 counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GRUMGULLY_THE_GENEROUS,
        "Grumgully, the Generous",
        "{1}{R}{G}",
        &["Goblin", "Shaman"],
        3,
        3,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: creatures_you_control().other().not_subtype("Human"),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Fixed(1),
        condition: None,
    }))
}
