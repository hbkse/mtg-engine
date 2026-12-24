use crate::helpers::*;
use crate::ids::OOZE_FLUX;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::object::CounterKind;

// Ooze Flux: {1}{G}, Remove one or more +1/+1 counters from among creatures you control: Create an X/X green Ooze creature token, where X is the number of +1/+1 counters removed this way.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(OOZE_FLUX, "Ooze Flux", "{3}{G}")
        // Rules 107.3a / 602.2b: the number removed is announced as it's
        // activated, and "one or more" makes it at least 1.
        .with_ability(
            Ability::activated(
                vec![
                    mana("{1}{G}"),
                    Cost::remove_counters_from(creatures_you_control(), CounterKind::PlusOnePlusOne, Amount::X),
                ],
                vec![],
                Effect::sized_tokens(
                    token("gtc", token_ids::OOZE_X_X_GREEN),
                    Amount::Fixed(1),
                    Amount::X,
                ),
            )
            .x_at_least(1)
            .with_text("{1}{G}, Remove one or more +1/+1 counters from among creatures you control: Create an X/X green Ooze creature token, where X is the number of +1/+1 counters removed this way."),
        )
}
