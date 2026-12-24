use crate::helpers::*;
use crate::ids::MONDRONEN_SHAMAN_TOVOLARS_MAGEHUNTER;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Mondronen Shaman: At the beginning of each upkeep, if no spells were cast last turn, transform this creature.
// // Tovolar's Magehunter: Whenever an opponent casts a spell, this creature deals 2 damage to that player.
// At the beginning of each upkeep, if a player cast two or more spells last turn, transform this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MONDRONEN_SHAMAN_TOVOLARS_MAGEHUNTER,
        "Mondronen Shaman",
        "{3}{R}",
        &["Human", "Shaman", "Werewolf"],
        3,
        2,
    )
    .with_ability(werewolf_transform_front())
    .with_back_face(
        CardDefinition::creature(
            MONDRONEN_SHAMAN_TOVOLARS_MAGEHUNTER,
            "Tovolar's Magehunter",
            "",
            &["Werewolf"],
            5,
            5,
        )
        .with_color_indicator(&[Color::Red])
        .with_ability(
            Ability::triggered(
                Trigger::casts(Who::Opponent, ObjectFilter::spell()),
                vec![],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Players(PlayerRef::Triggering),
                    amount: Amount::Fixed(2),
                },
            )
            .with_text(
                "Whenever an opponent casts a spell, this creature deals 2 damage to that player.",
            ),
        )
        .with_ability(werewolf_transform_back()),
    )
}
