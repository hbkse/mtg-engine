use crate::helpers::*;
use crate::ids::OBSCURA_ASCENDANCY;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Obscura Ascendancy: Whenever you cast a spell, if its mana value is equal to 1 plus the number of soul counters on this enchantment, put a soul counter on this enchantment, then create a 2/2 white Spirit creature token with flying.
// As long as there are five or more soul counters on this enchantment, Spirits you control get +3/+3.
pub fn card() -> CardDefinition {
    let souls = || Amount::Quantity {
        of: Objects::This,
        what: Quantity::Counters(named("soul")),
    };
    CardDefinition::enchantment(OBSCURA_ASCENDANCY, "Obscura Ascendancy", "{W}{U}{B}")
        .with_ability(
            Ability::triggered_if(
                Trigger::casts(Who::You, ObjectFilter::spell()),
                Condition::AmountEquals {
                    amount: Amount::Minus(
                        Box::new(Amount::Quantity {
                            of: Objects::Triggering,
                            what: Quantity::ManaValue,
                        }),
                        Box::new(souls()),
                    ),
                    n: 1,
                },
                vec![],
                Effect::seq(vec![
                    put_counters(Objects::This, named("soul"), 1),
                    Effect::create_tokens(token("snc", token_ids::SPIRIT_2_2_WHITE_FLYING), 1),
                ]),
            )
            .with_text("Whenever you cast a spell, if its mana value is equal to 1 plus the number of soul counters on this enchantment, put a soul counter on this enchantment, then create a 2/2 white Spirit creature token with flying."),
        )
        .with_ability(Ability::as_long_as(
            Condition::AmountAtLeast {
                amount: souls(),
                n: 5,
            },
            StaticAbility::ModifyPowerToughness {
                filter: ObjectFilter::permanent().subtype("Spirit").you_control(),
                power: Amount::Fixed(3),
                toughness: Amount::Fixed(3),
            },
        ))
}
