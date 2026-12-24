use crate::helpers::*;
use crate::ids::IDYLLIC_GRANGE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::mana::ManaType::White;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Idyllic Grange: ({T}: Add {W}.)
// This land enters tapped unless you control three or more other Plains.
// When this land enters untapped, put a +1/+1 counter on target creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::land(IDYLLIC_GRANGE, "Idyllic Grange")
        .with_subtypes(&["Plains"])
        .with_ability(enters_tapped_unless(control_at_least(
            ObjectFilter::permanent().subtype("Plains").other(),
            3,
        )))
        .with_ability(Ability::tap_for_mana(White))
        .with_ability(
            // Rule 603.2: "enters untapped" is part of the trigger event, not
            // an intervening "if" (603.4): tapping it in response changes nothing.
            Ability::triggered(
                Trigger::enters(ObjectFilter::attached_self().tapped(false)),
                vec![TargetSpec::creature().you_control()],
                plus_one_counter_on(Objects::Target(0)),
            )
            .with_text("When this land enters untapped, put a +1/+1 counter on target creature you control."),
        )
}
