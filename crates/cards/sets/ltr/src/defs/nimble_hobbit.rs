use crate::helpers::*;
use crate::ids::NIMBLE_HOBBIT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Nimble Hobbit: Whenever this creature attacks, you may sacrifice a Food or pay {2}{W}. When you do, tap target creature an opponent controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(NIMBLE_HOBBIT, "Nimble Hobbit", "{1}{W}", &["Halfling", "Peasant"], 1, 3).with_ability(
    Ability::triggered(
        Trigger::this_attacks(),
        vec![],
        Effect::PayOrElse {
            payer: PlayerRef::Controller,
            cost: ResolutionCost::OneOf(vec![
                ResolutionCost::Sacrifice {
                    filter: ObjectFilter::permanent().you_control().subtype("Food"),
                },
                ResolutionCost::Mana {
                    mana: cost("{2}{W}"),
                    life: 0,
                },
            ]),
            // Rule 603.12: a reflexive trigger, its target chosen as it's put
            // on the stack.
            then: Some(Box::new(Effect::ReflexiveTrigger {
                targets: vec![TargetSpec::object(opponents_creature())],
                effect: Box::new(Effect::Tap(Objects::Target(0))),
            })),
            otherwise: None,
        },
    )
    .with_text("Whenever this creature attacks, you may sacrifice a Food or pay {2}{W}. When you do, tap target creature an opponent controls."),
)
}
