use crate::ids::SEASINGER;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Aggregate, Amount, Condition, Effect, ForAsLongAs, Objects, PlayerRef,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Seasinger: When you control no Islands, sacrifice this creature.
// You may choose not to untap this creature during your untap step.
// {T}: Gain control of target creature whose controller controls an Island for as long as you control this creature and this creature remains tapped.
pub fn card() -> CardDefinition {
    let island = || ObjectFilter::permanent().subtype("Island");
    CardDefinition::creature(SEASINGER, "Seasinger", "{1}{U}{U}", &["Merfolk"], 0, 1)
        .with_ability(
            // Rule 603.8: a state trigger.
            Ability::triggered(
                Trigger::State(Condition::Not(Box::new(Condition::AmountAtLeast {
                    amount: Amount::Aggregate {
                        over: Objects::Matching(island().you_control()),
                        what: Aggregate::Count,
                    },
                    n: 1,
                }))),
                vec![],
                Effect::sacrifice(Objects::Matching(ObjectFilter::attached_self())),
            )
            .with_text("When you control no Islands, sacrifice this creature."),
        )
        // Rule 502.3.
        .with_ability(Ability::Static(StaticAbility::MayChooseNotToUntap))
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::object(
                    ObjectFilter::creature().whose_controller_controls(island()),
                )],
                // Rule 611.2b: over once this creature leaves your control
                // or untaps.
                Effect::ForAsLongAs {
                    condition: ForAsLongAs::Matches {
                        what: Objects::This,
                        filter: ObjectFilter::permanent().you_control().tapped(true),
                    },
                    effect: Box::new(Effect::GainControl {
                        what: Objects::Target(0),
                        player: PlayerRef::Controller,
                        // `ForAsLongAs` replaces the "until end of turn"
                        // duration with its own.
                        until_end_of_turn: true,
                    }),
                },
            )
            .with_text("{T}: Gain control of target creature whose controller controls an Island for as long as you control this creature and this creature remains tapped."),
        )
}
