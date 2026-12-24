use crate::helpers::*;
use crate::ids::SHELINDA_YEVON_ACOLYTE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, Quantity};

// Shelinda, Yevon Acolyte: Lifelink
// Whenever another creature you control enters, put a +1/+1 counter on that creature if its power is less than Shelinda's power. Otherwise, put a +1/+1 counter on Shelinda.
pub fn card() -> CardDefinition {
    let power = |of: Objects| Amount::Quantity {
        of,
        what: Quantity::Power,
    };
    CardDefinition::creature(SHELINDA_YEVON_ACOLYTE, "Shelinda, Yevon Acolyte", "{G}{W}", &["Human", "Cleric"], 2, 2)
        .legendary()
        .with_keywords(&[Keyword::Lifelink])
        .with_ability(
            Ability::triggered(
                another_creature_enters(),
                vec![],
                // Rule 608.2h: both powers as they are, or last were, as it
                // resolves.
                Effect::if_else(
                    Condition::AmountAtLeast {
                        amount: Amount::Minus(
                            Box::new(power(Objects::This)),
                            Box::new(power(Objects::Triggering)),
                        ),
                        n: 1,
                    },
                    plus_one_counter(Objects::Triggering),
                    plus_one_counter(Objects::This),
                ),
            )
            .with_text("Whenever another creature you control enters, put a +1/+1 counter on that creature if its power is less than Shelinda's power. Otherwise, put a +1/+1 counter on Shelinda."),
        )
}
