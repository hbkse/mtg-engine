use crate::helpers::*;
use crate::ids::HOOK_SWORDS;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Hook Swords: When this Equipment enters, create a 1/1 white Ally creature token, then attach this Equipment to it.
// During your turn, equipped creature gets +1/+1 and has first strike.
// Equip {3}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(HOOK_SWORDS, "Hook Swords", "{2}{R/W}", "{3}")
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![],
                Effect::seq(vec![
                    create_ally(1).named("created"),
                    Effect::Attach {
                        what: Objects::This,
                        to: Objects::named("created"),
                    },
                ]),
            )
            .with_text("When this Equipment enters, create a 1/1 white Ally creature token, then attach this Equipment to it."),
        )
        .with_ability(Ability::as_long_as(
            Condition::YourTurn,
            StaticAbility::ModifyPowerToughness {
                filter: ObjectFilter::attached(),
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(1),
            },
        ))
        .with_ability(Ability::as_long_as(
            Condition::YourTurn,
            StaticAbility::GrantAbility {
                filter: ObjectFilter::attached(),
                ability: Box::new(Ability::Keyword(Keyword::FirstStrike)),
            },
        ))
}
