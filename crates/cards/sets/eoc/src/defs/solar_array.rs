use crate::helpers::*;
use crate::ids::SOLAR_ARRAY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::state::{ContinuousEffectKind, DelayedAt};
use mtg_engine_core::target::*;

// Solar Array: {T}: Add one mana of any color. When you next cast an artifact spell this turn, that spell gains sunburst. (If it's a creature, it enters with a +1/+1 counter on it for each color of mana spent to cast it. Otherwise, it enters with that many charge counters on it.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SOLAR_ARRAY, "Solar Array", "{3}").with_ability(mana_ability(
        vec![Cost::Tap],
        Effect::seq(vec![
            Effect::produce(ManaProduce::Choice {
                options: ANY_COLOR.to_vec(),
                count: 1,
            }),
            // Rule 603.7a: a delayed triggered ability.
            Effect::Delayed {
                at: DelayedAt::YouNextCast(ObjectFilter::spell().with_type(CardType::Artifact)),
                effect: Box::new(Effect::seq(
                    Ability::sunburst()
                        // Rule 611.2a: no duration stated.
                        .map(|a| Effect::Continuous {
                            what: Objects::Triggering,
                            kind: ContinuousEffectKind::GainAbility(Box::new(a)),
                            until_end_of_turn: false,
                        })
                        .to_vec(),
                )),
                targets: vec![],
                this_turn: true,
            },
        ]),
    ))
}
