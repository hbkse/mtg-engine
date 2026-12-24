use crate::ids::ELUSIVE_OTTER_GROVES_BOUNTY;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Elusive Otter: Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
// Creatures with power less than this creature's power can't block it.
// // Grove's Bounty: Distribute X +1/+1 counters among any number of target creatures you control. (Then exile this card. You may cast the creature later from exile.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ELUSIVE_OTTER_GROVES_BOUNTY,
        "Elusive Otter",
        "{U}",
        &["Otter"],
        1,
        1,
    )
    .with_ability(Ability::prowess())
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        // Rule 509.1b: power below this creature's power, as it is now.
        restriction: Restriction::CantBeBlockedBy(ObjectFilter::creature().max_power_amount(
            Amount::Plus(
                Box::new(Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Power,
                }),
                -1,
            ),
        )),
    }))
    .with_adventure(
        CardDefinition::sorcery(ELUSIVE_OTTER_GROVES_BOUNTY, "Grove's Bounty", "{X}{G}")
            .with_subtypes(&["Adventure"])
            .spell(
                // Rules 601.2b / 601.2d: X is announced, then divided among
                // the targets.
                vec![TargetSpec::object(ObjectFilter::creature().you_control()).divided_x()],
                Effect::PutCounters {
                    on: Objects::EachTarget,
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::Listings,
                },
            ),
    )
}
