use crate::helpers::*;
use crate::ids::CHAINED_BRUTE;
use mtg_engine_core::ability::{Ability, Cost, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Chained Brute: This creature doesn't untap during your untap step.
// {1}, Sacrifice another creature: Untap this creature. Activate only during your turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CHAINED_BRUTE, "Chained Brute", "{1}{R}", &["Devil"], 4, 3)
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::DoesntUntap,
        }))
        .with_ability(
            activated(
                vec![
                    mana("{1}"),
                    Cost::SacrificeMatching(ObjectFilter::creature().other()),
                ],
                vec![],
                Effect::Untap(Objects::This),
                false,
                false,
                Some(Condition::YourTurn),
            )
            .with_text("{1}, Sacrifice another creature: Untap this creature. Activate only during your turn."),
        )
}
