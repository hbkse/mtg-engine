use crate::helpers::*;
use crate::ids::WRIT_OF_PASSAGE;
use mtg_engine_core::ability::{Ability, Restriction, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Writ of Passage: Enchant creature
// Whenever enchanted creature attacks, if its power is 2 or less, it can't be blocked this turn.
// Forecast — {1}{U}, Reveal this card from your hand: Target creature with power 2 or less can't be blocked this turn. (Activate only during your upkeep and only once each turn.)
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        WRIT_OF_PASSAGE,
        "Writ of Passage",
        "{U}",
        ObjectFilter::creature(),
    )
    .with_ability(
        // Rule 603.4: an intervening "if", checked again on resolution.
        Ability::triggered_if(
            Trigger::attacks(ObjectFilter::attached()),
            Condition::Matches {
                what: Objects::Triggering,
                filter: ObjectFilter::creature().max_power(2),
            },
            vec![],
            Effect::restrict(Objects::Triggering, Restriction::CantBeBlocked),
        )
        .with_text("Whenever enchanted creature attacks, if its power is 2 or less, it can't be blocked this turn."),
    )
    .with_ability(Ability::forecast(
        vec![mana("{1}{U}")],
        vec![TargetSpec::object(ObjectFilter::creature().max_power(2))],
        Effect::restrict(Objects::Target(0), Restriction::CantBeBlocked),
        "Forecast — {1}{U}, Reveal this card from your hand: Target creature with power 2 or less can't be blocked this turn. (Activate only during your upkeep and only once each turn.)",
    ))
}
