use crate::helpers::land_you_control;
use crate::ids::BEIFONGS_BOUNTY_HUNTERS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Beifong's Bounty Hunters: Whenever a nonland creature you control dies, earthbend X, where X is that creature's power. (Target land you control becomes a 0/0 creature with haste that's still a land. Put X +1/+1 counters on it. When it dies or is exiled, return it to the battlefield tapped.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BEIFONGS_BOUNTY_HUNTERS,
        "Beifong's Bounty Hunters",
        "{2}{B}{G}",
        &["Human", "Mercenary"],
        4,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::dies(
                ObjectFilter::creature()
                    .you_control()
                    .not_type(CardType::Land),
            ),
            vec![land_you_control()],
            // Rule 608.2h: the creature's power as it last existed on the
            // battlefield.
            Effect::earthbend_by(
                0,
                Amount::Quantity {
                    of: Objects::Triggering,
                    what: Quantity::Power,
                },
            ),
        )
        .with_text("Whenever a nonland creature you control dies, earthbend X, where X is that creature's power. (Target land you control becomes a 0/0 creature with haste that's still a land. Put X +1/+1 counters on it. When it dies or is exiled, return it to the battlefield tapped.)"),
    )
}
