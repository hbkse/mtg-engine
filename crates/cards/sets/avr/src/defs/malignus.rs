use crate::ids::MALIGNUS;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Malignus: Malignus's power and toughness are each equal to half the highest life total among your opponents, rounded up.
// Damage that would be dealt by this creature can't be prevented.
pub fn card() -> CardDefinition {
    let size = || Amount::Half {
        of: Box::new(Amount::GreatestForPlayers {
            players: PlayerRef::EachOpponent,
            amount: Box::new(Amount::LifeOf(PlayerRef::ThatPlayer)),
        }),
        round_up: true,
    };
    CardDefinition::creature(
        MALIGNUS,
        "Malignus",
        "{3}{R}{R}",
        &["Elemental", "Spirit"],
        0,
        0,
    )
    .star_pt(true, true)
    // Rule 604.3: a characteristic-defining ability.
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: size(),
            toughness: size(),
        },
    ))
    // Rule 615.12: all its damage, combat and noncombat.
    .with_ability(Ability::Static(
        StaticAbility::damage_from_cant_be_prevented(ObjectFilter::attached_self()),
    ))
}
