use crate::helpers::*;
use crate::ids::ESCAPED_SHAPESHIFTER;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter, Predicate};

// Escaped Shapeshifter: As long as an opponent controls a creature with flying not named Escaped Shapeshifter, this creature has flying. The same is true for first strike, trample, and protection from any color.
pub fn card() -> CardDefinition {
    let other = || {
        ObjectFilter::creature()
            .opponent_controls()
            .with(Predicate::Not(Box::new(Predicate::Name(
                "Escaped Shapeshifter".into(),
            ))))
    };
    let same = |with: ObjectFilter, ability: Ability| {
        Ability::as_long_as(
            one_exists(with),
            StaticAbility::GrantAbility {
                filter: ObjectFilter::attached_self(),
                ability: Box::new(ability),
            },
        )
    };
    let keyword = |k: Keyword| same(other().with_keyword(k), Ability::Keyword(k));
    let protection = |c: Color| {
        same(
            other().with_protection_from(c),
            Ability::ProtectionFrom(ObjectFilter::in_zone(FilterZone::Any).color(c)),
        )
    };
    CardDefinition::creature(
        ESCAPED_SHAPESHIFTER,
        "Escaped Shapeshifter",
        "{3}{U}{U}",
        &["Shapeshifter"],
        3,
        4,
    )
    // "Protection from any color": from each color such a creature has it from.
    .with_ability(keyword(Keyword::Flying))
    .with_ability(keyword(Keyword::FirstStrike))
    .with_ability(keyword(Keyword::Trample))
    .with_ability(protection(Color::White))
    .with_ability(protection(Color::Blue))
    .with_ability(protection(Color::Black))
    .with_ability(protection(Color::Red))
    .with_ability(protection(Color::Green))
}
