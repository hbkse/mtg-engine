use crate::helpers::*;
use crate::ids::KAHEERA_THE_ORPHANGUARD;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::mechanics::companion::CompanionCondition;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Kaheera, the Orphanguard: Companion — Each creature card in your starting deck is a Cat, Elemental, Nightmare, Dinosaur, or Beast card. (If this card is your chosen companion, you may put it into your hand from outside the game for {3} as a sorcery.)
// Vigilance
// Each other creature you control that's a Cat, Elemental, Nightmare, Dinosaur, or Beast gets +1/+1 and has vigilance.
pub fn card() -> CardDefinition {
    let kinds = |f: ObjectFilter| {
        f.subtype("Cat")
            .subtype("Elemental")
            .subtype("Nightmare")
            .subtype("Dinosaur")
            .subtype("Beast")
    };
    let others = || kinds(creatures_you_control().other());
    CardDefinition::creature(
        KAHEERA_THE_ORPHANGUARD,
        "Kaheera, the Orphanguard",
        "{1}{G/W}{G/W}",
        &["Cat", "Beast"],
        3,
        2,
    )
    .legendary()
    .with_ability(Ability::companion(CompanionCondition::EachCard {
        cards: ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Creature),
        must: kinds(ObjectFilter::in_zone(FilterZone::Any)),
    }))
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(Ability::anthem(others(), 1, 1))
    .with_ability(Ability::grant(others(), Keyword::Vigilance))
}
