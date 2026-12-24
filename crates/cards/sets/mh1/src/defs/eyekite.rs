use crate::helpers::*;
use crate::ids::EYEKITE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Eyekite: Flying
// This creature gets +2/+0 as long as you've drawn two or more cards this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(EYEKITE, "Eyekite", "{1}{U}", &["Drake"], 1, 2)
        .with_keywords(&[Keyword::Flying])
        .with_ability(Ability::as_long_as(
            drawn_two_this_turn(),
            StaticAbility::ModifyPowerToughness {
                filter: ObjectFilter::attached_self(),
                power: Amount::Fixed(2),
                toughness: Amount::Fixed(0),
            },
        ))
}
