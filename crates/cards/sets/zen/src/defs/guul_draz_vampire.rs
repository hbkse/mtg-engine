use crate::ids::GUUL_DRAZ_VAMPIRE;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Guul Draz Vampire: As long as an opponent has 10 or less life, this creature gets +2/+1 and has intimidate. (It can't be blocked except by artifact creatures and/or creatures that share a color with it.)
pub fn card() -> CardDefinition {
    let low = || Condition::ForAnyPlayer {
        players: PlayerRef::EachOpponent,
        // Life of 10 or less: 11 minus life is at least 1.
        condition: Box::new(Condition::AmountAtLeast {
            amount: Amount::Minus(
                Box::new(Amount::Fixed(11)),
                Box::new(Amount::LifeOf(PlayerRef::ThatPlayer)),
            ),
            n: 1,
        }),
    };
    CardDefinition::creature(
        GUUL_DRAZ_VAMPIRE,
        "Guul Draz Vampire",
        "{B}",
        &["Vampire", "Rogue"],
        1,
        1,
    )
    .with_ability(Ability::as_long_as(
        low(),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(2),
            toughness: Amount::Fixed(1),
        },
    ))
    .with_ability(Ability::as_long_as(
        low(),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Intimidate)),
        },
    ))
}
