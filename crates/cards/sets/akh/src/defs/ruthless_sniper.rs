use crate::helpers::*;
use crate::ids::RUTHLESS_SNIPER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Ruthless Sniper: Whenever you cycle or discard a card, you may pay {1}. If you do, put a -1/-1 counter on target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(RUTHLESS_SNIPER, "Ruthless Sniper", "{B}", &["Human", "Archer"], 1, 2).with_ability(
        Ability::triggered(
            Trigger::discards(Who::You),
            vec![TargetSpec::creature()],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{1}"),
                    life: 0,
                },
                then: Some(Box::new(put_counters(
                    Objects::Target(0),
                    CounterKind::MinusOneMinusOne,
                    1,
                ))),
                otherwise: None,
            },
        )
        .with_text("Whenever you cycle or discard a card, you may pay {1}. If you do, put a -1/-1 counter on target creature."),
    )
}
