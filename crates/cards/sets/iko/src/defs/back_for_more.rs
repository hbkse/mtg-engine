use crate::helpers::*;
use crate::ids::BACK_FOR_MORE;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Back for More: Return target creature card from your graveyard to the battlefield. When you do, it fights up to one target creature you don't control. (Each deals damage equal to its power to the other.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(BACK_FOR_MORE, "Back for More", "{4}{B}{G}").spell(
        vec![TargetSpec::object(creature_card_in_your_graveyard())],
        Effect::seq(vec![
            Effect::put_onto_battlefield(Objects::Target(0)).named("entered"),
            // Rule 603.12: a reflexive trigger, its target chosen as it's
            // put on the stack; it is the creature that was returned that fights.
            Effect::when(
                Condition::Matches {
                    what: Objects::named("entered"),
                    filter: ObjectFilter::creature(),
                },
                Effect::ReflexiveTrigger {
                    targets: vec![TargetSpec::object(opponents_creature()).optional()],
                    effect: Box::new(Effect::Fight {
                        a: Objects::named("entered"),
                        b: Objects::Target(0),
                    }),
                },
            ),
        ]),
    )
}
