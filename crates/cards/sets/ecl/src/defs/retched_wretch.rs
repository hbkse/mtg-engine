use crate::ids::RETCHED_WRETCH;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CharacteristicChanges, Condition, Effect, Objects, Quantity,
};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::ContinuousEffectKind;

// Retched Wretch: When this creature dies, if it had a -1/-1 counter on it, return it to the battlefield under its owner's control and it loses all abilities.
pub fn card() -> CardDefinition {
    CardDefinition::creature(RETCHED_WRETCH, "Retched Wretch", "{2}{B}", &["Goblin"], 4, 2)
        .with_ability(
            // Rule 603.4: an intervening "if", judged as the creature last
            // existed on the battlefield (603.10a).
            Ability::triggered_if(
                Trigger::this_dies(),
                Condition::AmountAtLeast {
                    amount: Amount::Quantity {
                        of: Objects::Triggering,
                        what: Quantity::Counters(CounterKind::MinusOneMinusOne),
                    },
                    n: 1,
                },
                vec![],
                Effect::seq(vec![
                    Effect::PutOntoBattlefield {
                        what: Objects::Triggering,
                        owner_controls: true,
                        under: None,
                        attached_to: None,
                        tapped: false,
                        counters: vec![],
                    }.named("entered"),
                    // Rule 613.1f: the returned permanent (a new object,
                    // 400.7) loses all abilities for as long as it's there.
                    Effect::Continuous {
                        what: Objects::named("entered"),
                        kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                            lose_all_abilities: true,
                            ..Default::default()
                        }),
                        until_end_of_turn: false,
                    },
                ]),
            )
            .with_text("When this creature dies, if it had a -1/-1 counter on it, return it to the battlefield under its owner's control and it loses all abilities."),
        )
}
