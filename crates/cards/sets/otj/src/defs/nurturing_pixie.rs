use crate::helpers::*;
use crate::ids::NURTURING_PIXIE;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Nurturing Pixie: Flying
// When this creature enters, return up to one target non-Faerie, nonland permanent you control to its owner's hand. If a permanent was returned this way, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NURTURING_PIXIE,
        "Nurturing Pixie",
        "{W}",
        &["Faerie", "Rogue"],
        1,
        1,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                nonland_permanent().you_control().not_subtype("Faerie"),
            )
            .optional()],
            Effect::seq(vec![
                Effect::ReturnToHand(Objects::Target(0)).named("returned"),
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: Amount::named("returned"),
                        n: 1,
                    },
                    plus_one_counter(Objects::This),
                ),
            ]),
        )
        .with_text("When this creature enters, return up to one target non-Faerie, nonland permanent you control to its owner's hand. If a permanent was returned this way, put a +1/+1 counter on this creature."),
    )
}
