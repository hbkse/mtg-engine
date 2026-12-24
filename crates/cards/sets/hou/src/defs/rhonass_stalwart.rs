use crate::ids::RHONASS_STALWART;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::*;
// You may exert this creature as it attacks. When you do, it gets +1/+1 until end of turn and can't be blocked by creatures with power 2 or less this turn. (An exerted creature won't untap during your next untap step.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RHONASS_STALWART,
        "Rhonas's Stalwart",
        "{1}{G}",
        &["Human", "Warrior"],
        2,
        2,
    )
    .with_ability(Ability::exert_as_it_attacks())
    // Rules 701.43d / 607.2h: the linked "when you do".
    .with_ability(
        Ability::triggered(
            Trigger::exerted_as_it_attacks(),
            vec![],
            Effect::seq(vec![
                Effect::Pump {
                    what: Objects::This,
                    power: Amount::Fixed(1),
                    toughness: Amount::Fixed(1),
                },
                // Rule 509.1b: a blocking restriction.
                Effect::restrict(
                    Objects::This,
                    Restriction::CantBeBlockedBy(ObjectFilter::creature().max_power(2)),
                ),
            ]),
        )
        .with_text("When you do, it gets +1/+1 until end of turn and can't be blocked by creatures with power 2 or less this turn."),
    )
}
