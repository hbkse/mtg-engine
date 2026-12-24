use crate::helpers::*;
use crate::ids::KAPPA_CANNONEER;
use mtg_engine_core::ability::{Ability, Keyword::Improvise, Restriction, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::Artifact};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Kappa Cannoneer: Improvise (Your artifacts can help cast this spell. Each artifact you tap after you're done activating mana abilities pays for {1}.)
// Ward {4}
// Whenever this creature or another artifact you control enters, put a +1/+1 counter on this creature. It can't be blocked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KAPPA_CANNONEER,
        "Kappa Cannoneer",
        "{5}{U}",
        &["Turtle", "Warrior"],
        4,
        4,
    )
    .also_type(Artifact)
    .with_keywords(&[Improvise])
    .with_ability(Ability::ward("{4}", 0))
    .with_ability(
        Ability::triggered(
            // The qualifier applies only to the other permanent.
            Trigger::enters(ObjectFilter::permanent().any_of(vec![
                ObjectFilter::attached_self(),
                ObjectFilter::permanent()
                    .with_type(Artifact)
                    .you_control()
                    .other(),
            ])),
            vec![],
            Effect::seq(vec![
                plus_one_counter_on(Objects::This),
                Effect::restrict(Objects::This, Restriction::CantBeBlocked),
            ]),
        )
        .with_text("Whenever this creature or another artifact you control enters, put a +1/+1 counter on this creature. It can't be blocked this turn."),
    )
}
