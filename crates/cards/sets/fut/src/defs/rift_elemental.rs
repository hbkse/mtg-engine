use crate::helpers::*;
use crate::ids::RIFT_ELEMENTAL;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Rift Elemental: {1}{R}, Remove a time counter from a permanent you control or suspended card you own: This creature gets +2/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(RIFT_ELEMENTAL, "Rift Elemental", "{R}", &["Elemental"], 1, 1)
        .with_ability(
            // Rules 118.3 / 122.1 / 702.62b: the counter may come from a
            // card in exile.
            Ability::activated(
                vec![
                    mana("{1}{R}"),
                    Cost::remove_counters_from(ObjectFilter::in_zone(FilterZone::Any).any_of(vec![
                            ObjectFilter::permanent().you_control(),
                            ObjectFilter::suspended().you_own(),
                        ]), CounterKind::time(), 1),
                ],
                vec![],
                Effect::pump_self(2, 0),
            )
            .with_text("{1}{R}, Remove a time counter from a permanent you control or suspended card you own: This creature gets +2/+0 until end of turn."),
        )
}
