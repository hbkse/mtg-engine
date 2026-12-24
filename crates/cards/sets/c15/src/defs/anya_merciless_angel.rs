use crate::ids::ANYA_MERCILESS_ANGEL;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Anya, Merciless Angel: Flying
// Anya gets +3/+3 for each opponent whose life total is less than half their starting life total.
// As long as an opponent's life total is less than half their starting life total, Anya has indestructible.
pub fn card() -> CardDefinition {
    // "Less than half" (of an odd total too): starting life minus twice the
    // life total is at least 1.
    let below_half = || Condition::AmountAtLeast {
        amount: Amount::Minus(
            Box::new(Amount::StartingLife),
            Box::new(Amount::Scaled(
                Box::new(Amount::LifeOf(PlayerRef::ThatPlayer)),
                2,
            )),
        ),
        n: 1,
    };
    let bonus = || {
        Amount::Scaled(
            Box::new(Amount::CountPlayers {
                players: PlayerRef::EachOpponent,
                condition: Box::new(below_half()),
            }),
            3,
        )
    };
    CardDefinition::creature(
        ANYA_MERCILESS_ANGEL,
        "Anya, Merciless Angel",
        "{3}{R}{W}",
        &["Angel"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached_self(),
        power: bonus(),
        toughness: bonus(),
    }))
    .with_ability(Ability::as_long_as(
        Condition::ForAnyPlayer {
            players: PlayerRef::EachOpponent,
            condition: Box::new(below_half()),
        },
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Indestructible)),
        },
    ))
}
