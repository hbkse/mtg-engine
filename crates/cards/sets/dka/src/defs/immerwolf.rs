use crate::helpers::*;
use crate::ids::IMMERWOLF;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Immerwolf: Intimidate (This creature can't be blocked except by artifact creatures and/or creatures that share a color with it.)
// Each other creature you control that's a Wolf or a Werewolf gets +1/+1.
// Non-Human Werewolves you control can't transform.
pub fn card() -> CardDefinition {
    CardDefinition::creature(IMMERWOLF, "Immerwolf", "{1}{R}{G}", &["Wolf"], 2, 2)
        .with_keywords(&[Keyword::Intimidate])
        .with_ability(Ability::anthem(
            creatures_you_control().other().any_of(vec![
                ObjectFilter::creature().subtype("Wolf"),
                ObjectFilter::creature().subtype("Werewolf"),
            ]),
            1,
            1,
        ))
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: creatures_you_control()
                .subtype("Werewolf")
                .not_subtype("Human"),
            restriction: Restriction::CantTransform,
        }))
}
