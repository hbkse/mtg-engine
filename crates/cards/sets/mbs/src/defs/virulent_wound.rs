use crate::helpers::*;
use crate::ids::VIRULENT_WOUND;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::*;

// Virulent Wound: Put a -1/-1 counter on target creature. When that creature dies this turn, its controller gets a poison counter.
pub fn card() -> CardDefinition {
    CardDefinition::instant(VIRULENT_WOUND, "Virulent Wound", "{B}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            put_counters(Objects::Target(0), CounterKind::MinusOneMinusOne, 1),
            // Rules 603.7c / 603.10a: a delayed trigger that looks back at
            // the creature dying this turn; its controller as it last existed.
            Effect::Delayed {
                at: DelayedAt::LeavesBattlefield {
                    target: Objects::Target(0),
                    to_graveyard: true,
                    to_exile: false,
                    elsewhere: false,
                },
                effect: Box::new(Effect::poison_counters(PlayerRef::ControllerOfTarget(0), 1)),
                targets: vec![],
                this_turn: true,
            },
        ]),
    )
}
