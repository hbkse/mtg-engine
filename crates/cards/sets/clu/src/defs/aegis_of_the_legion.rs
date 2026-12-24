use crate::helpers::*;
use crate::ids::AEGIS_OF_THE_LEGION;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::*;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Aegis of the Legion: Equipped creature gets +1/+1 and has mentor. (Whenever it attacks, put a +1/+1 counter on target attacking creature with lesser power.)
// Whenever equipped creature mentors a creature, put a shield counter on that creature. (If that creature would be dealt damage or destroyed, remove a shield counter from it instead.)
// Equip {3}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(AEGIS_OF_THE_LEGION, "Aegis of the Legion", "{R}{W}", "{3}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
        .with_ability(have(ObjectFilter::attached(), Ability::mentor()))
        .with_ability(
            Ability::triggered(
                Trigger::mentors(ObjectFilter::attached()),
                vec![],
                put_counters(Objects::TriggeringOther, CounterKind::shield(), 1),
            )
            .with_text("Whenever equipped creature mentors a creature, put a shield counter on that creature."),
        )
}
