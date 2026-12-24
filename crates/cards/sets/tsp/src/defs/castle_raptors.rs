use crate::ids::CASTLE_RAPTORS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Castle Raptors: Flying
// As long as this creature is untapped, it gets +0/+2.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CASTLE_RAPTORS,
        "Castle Raptors",
        "{4}{W}",
        &["Bird", "Soldier"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::as_long_as(
        Condition::Matches {
            what: Objects::This,
            filter: ObjectFilter::attached_self().tapped(false),
        },
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(0),
            toughness: Amount::Fixed(2),
        },
    ))
}
