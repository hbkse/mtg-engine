use crate::helpers::*;
use crate::ids::RUBY_DARING_TRACKER;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects};
use mtg_engine_core::mana::ManaType::*;

// Ruby, Daring Tracker: Haste. Whenever Ruby attacks while you control a creature with power 4 or greater, Ruby gets +2/+2 until end of turn. {T}: Add {R} or {G}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RUBY_DARING_TRACKER,
        "Ruby, Daring Tracker",
        "{R}{G}",
        &["Human", "Scout"],
        1,
        2,
    )
    .legendary()
    .with_keywords(&[Haste])
    .with_ability(Ability::triggered(
        // Rule 603.2: "attacks while ..." is part of the trigger event,
        // checked only as it attacks (not again on resolution).
        Trigger::While {
            trigger: Box::new(Trigger::this_attacks()),
            condition: Condition::AmountAtLeast {
                amount: Amount::Aggregate {
                    over: Objects::Matching(creatures_you_control().min_power(4)),
                    what: Aggregate::Count,
                },
                n: 1,
            },
        },
        vec![],
        Effect::Pump {
            what: Objects::This,
            power: Amount::Fixed(2),
            toughness: Amount::Fixed(2),
        },
    ).with_text("Whenever Ruby attacks while you control a creature with power 4 or greater, Ruby gets +2/+2 until end of turn."))
    .with_ability(Ability::tap_for_mana_of_choice(&[Red, Green]))
}
