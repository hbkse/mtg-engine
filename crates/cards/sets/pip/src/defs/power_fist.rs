use crate::helpers::*;
use crate::ids::POWER_FIST;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Power Fist: Equipped creature has trample and "Whenever this creature deals combat damage to a player, put that many +1/+1 counters on it."
// Equip {2}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(POWER_FIST, "Power Fist", "{1}{G}", "{2}")
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Trample))
        .with_ability(have(
            ObjectFilter::attached(),
            Ability::triggered(
                Trigger::this_deals_combat_damage_to_player(),
                vec![],
                Effect::PutCounters {
                    on: Objects::This,
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::EventAmount,
                },
            )
            .with_text("Whenever this creature deals combat damage to a player, put that many +1/+1 counters on it."),
        ))
}
