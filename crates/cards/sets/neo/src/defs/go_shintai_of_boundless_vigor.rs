use crate::helpers::*;
use crate::ids::GO_SHINTAI_OF_BOUNDLESS_VIGOR;
use mtg_engine_core::ability::{Ability, Keyword::Trample, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Go-Shintai of Boundless Vigor: Trample
// At the beginning of your end step, you may pay {1}. When you do, put a +1/+1 counter on target Shrine for each Shrine you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GO_SHINTAI_OF_BOUNDLESS_VIGOR,
        "Go-Shintai of Boundless Vigor",
        "{1}{G}",
        &["Shrine"],
        1,
        1,
    )
    .legendary()
    .also_type(CardType::Enchantment)
    .with_keywords(&[Trample])
    .with_ability(
        Ability::triggered(
            Trigger::your_end_step(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{1}"),
                    life: 0,
                },
                // Rules 603.12 / 608.2h: the Shrines are counted as the
                // reflexive ability resolves.
                then: Some(Box::new(Effect::ReflexiveTrigger {
                    targets: vec![TargetSpec::object(
                        ObjectFilter::permanent().subtype("Shrine"),
                    )],
                    effect: Box::new(Effect::PutCounters {
                        on: Objects::Target(0),
                        counter: CounterKind::PlusOnePlusOne,
                        count: shrines_you_control(),
                    }),
                })),
                otherwise: None,
            },
        )
        .with_text("At the beginning of your end step, you may pay {1}. When you do, put a +1/+1 counter on target Shrine for each Shrine you control."),
    )
}
