use crate::helpers::*;
use crate::ids::SAMPLE_COLLECTOR;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::TargetSpec;

// Sample Collector: Whenever this creature attacks, you may collect evidence 3. When you do, put a +1/+1 counter on target creature you control. (To collect evidence 3, exile cards with total mana value 3 or greater from your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SAMPLE_COLLECTOR,
        "Sample Collector",
        "{2}{G}",
        &["Troll", "Detective"],
        2,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::collect_evidence(3),
                then: Some(Box::new(Effect::ReflexiveTrigger {
                    targets: vec![TargetSpec::creature().you_control()],
                    effect: Box::new(plus_one_counter_on(Objects::Target(0))),
                })),
                otherwise: None,
            },
        )
        .with_text("Whenever this creature attacks, you may collect evidence 3. When you do, put a +1/+1 counter on target creature you control."),
    )
}
