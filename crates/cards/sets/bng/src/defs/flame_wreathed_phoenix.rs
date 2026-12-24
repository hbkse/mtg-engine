use crate::helpers::*;
use crate::ids::FLAME_WREATHED_PHOENIX;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;

// Flame-Wreathed Phoenix: Flying
// Tribute 2 (As this creature enters, an opponent of your choice may put two +1/+1 counters on it.)
// When this creature enters, if tribute wasn't paid, it gains haste and "When this creature dies, return it to its owner's hand."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FLAME_WREATHED_PHOENIX,
        "Flame-Wreathed Phoenix",
        "{2}{R}{R}",
        &["Phoenix"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::tribute(2))
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::tribute_not_paid(),
            vec![],
            Effect::seq(vec![
                gains_keyword_indefinitely(Objects::This, Keyword::Haste),
                Effect::Continuous {
                    what: Objects::This,
                    kind: ContinuousEffectKind::GainAbility(Box::new(
                        Ability::triggered(
                            Trigger::this_dies(),
                            vec![],
                            Effect::ReturnToHand(Objects::This),
                        )
                        .with_text("When this creature dies, return it to its owner's hand."),
                    )),
                    until_end_of_turn: false,
                },
            ]),
        )
        .with_text("When this creature enters, if tribute wasn't paid, it gains haste and \"When this creature dies, return it to its owner's hand.\""),
    )
}
