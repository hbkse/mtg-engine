use crate::ids::BLOOD_BARON_OF_VIZKOPA;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Blood Baron of Vizkopa: Lifelink, protection from white and from black
// As long as you have 30 or more life and an opponent has 10 or less life, this creature gets +6/+6 and has flying.
pub fn card() -> CardDefinition {
    let big = || {
        Condition::All(vec![
            Condition::AmountAtLeast {
                amount: Amount::LifeOf(PlayerRef::Controller),
                n: 30,
            },
            Condition::ForAnyPlayer {
                players: PlayerRef::EachOpponent,
                condition: Box::new(Condition::Not(Box::new(Condition::AmountAtLeast {
                    amount: Amount::LifeOf(PlayerRef::ThatPlayer),
                    n: 11,
                }))),
            },
        ])
    };
    CardDefinition::creature(
        BLOOD_BARON_OF_VIZKOPA,
        "Blood Baron of Vizkopa",
        "{3}{W}{B}",
        &["Vampire"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Lifelink])
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any)
            .color(Color::White)
            .color(Color::Black),
    ))
    .with_ability(Ability::as_long_as(
        big(),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(6),
            toughness: Amount::Fixed(6),
        },
    ))
    .with_ability(Ability::as_long_as(
        big(),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Flying)),
        },
    ))
}
