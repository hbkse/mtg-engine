use crate::helpers::*;
use crate::ids::CROWD_CONTROL_WARDEN;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Crowd-Control Warden: As this creature enters or is turned face up, put X +1/+1 counters on it, where X is the number of other creatures you control.
// Disguise {3}{G/W}{G/W} (You may cast this card face down for {3} as a 2/2 creature with ward {2}. Turn it face up any time for its disguise cost.)
pub fn card() -> CardDefinition {
    let others = || count(ObjectFilter::creature().you_control().other());
    CardDefinition::creature(
        CROWD_CONTROL_WARDEN,
        "Crowd-Control Warden",
        "{3}{G}{W}",
        &["Centaur", "Soldier"],
        4,
        4,
    )
    // Rule 614.1c.
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: others(),
        condition: None,
    }))
    // Rule 708.11.
    .with_ability(Ability::as_turned_face_up(Effect::PutCounters {
        on: Objects::This,
        counter: CounterKind::PlusOnePlusOne,
        count: others(),
    }))
    .with_ability(Ability::disguise("{3}{G/W}{G/W}"))
}
