use crate::helpers::*;
use crate::ids::RUINS_OF_ORAN_RIEF;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::mana::ManaType::Colorless;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Ruins of Oran-Rief: This land enters tapped.
// {T}: Add {C}.
// {T}: Put a +1/+1 counter on target colorless creature that entered this turn.
pub fn card() -> CardDefinition {
    CardDefinition::land(RUINS_OF_ORAN_RIEF, "Ruins of Oran-Rief")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana(Colorless))
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::object(
                    ObjectFilter::creature()
                        .with(Predicate::ColorCount {
                            min: None,
                            max: Some(0),
                        })
                        .entered_zone_this_turn(),
                )],
                put_counters(Objects::Target(0), CounterKind::PlusOnePlusOne, 1),
            )
            .with_text(
                "{T}: Put a +1/+1 counter on target colorless creature that entered this turn.",
            ),
        )
}
