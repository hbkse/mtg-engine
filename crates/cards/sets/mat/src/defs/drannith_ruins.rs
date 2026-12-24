use crate::helpers::*;
use crate::ids::DRANNITH_RUINS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Drannith Ruins: {T}: Add {C}.
// {2}, {T}: Put two +1/+1 counters on target non-Human creature that entered this turn.
pub fn card() -> CardDefinition {
    CardDefinition::land(DRANNITH_RUINS, "Drannith Ruins")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            Ability::activated(
                vec![mana("{2}"), mtg_engine_core::ability::Cost::Tap],
                vec![TargetSpec::object(
                    ObjectFilter::creature()
                        .not_subtype("Human")
                        .entered_zone_this_turn(),
                )],
                put_counters(
                    Objects::Target(0),
                    mtg_engine_core::object::CounterKind::PlusOnePlusOne,
                    2,
                ),
            )
            .with_text("{2}, {T}: Put two +1/+1 counters on target non-Human creature that entered this turn."),
        )
}
