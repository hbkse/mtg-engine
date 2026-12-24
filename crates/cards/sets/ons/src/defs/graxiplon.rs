use crate::helpers::*;
use crate::ids::GRAXIPLON;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Graxiplon: This creature can't be blocked unless defending player controls three or more creatures that share a creature type.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GRAXIPLON, "Graxiplon", "{5}{U}", &["Beast"], 3, 4).with_ability(
        Ability::as_long_as(
            // The defending player is its controller's opponent (two players).
            Condition::Not(Box::new(Condition::AmountAtLeast {
                amount: Amount::Aggregate {
                    over: Objects::Matching(opponents_creatures()),
                    what: Aggregate::GreatestNumberSharingACreatureType,
                },
                n: 3,
            })),
            StaticAbility::Restriction {
                filter: ObjectFilter::attached_self(),
                restriction: Restriction::CantBeBlocked,
            },
        ),
    )
}
