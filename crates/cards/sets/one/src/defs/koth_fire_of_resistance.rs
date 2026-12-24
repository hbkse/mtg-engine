use crate::helpers::*;
use crate::ids::KOTH_FIRE_OF_RESISTANCE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{Amount, CardDestination, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Koth, Fire of Resistance: +2: Search your library for a basic Mountain card, reveal it, put it into your hand, then shuffle.
// −3: Koth deals damage to target creature equal to the number of Mountains you control.
// −7: You get an emblem with "Whenever a Mountain you control enters, this emblem deals 4 damage to any target."
pub fn card() -> CardDefinition {
    let mountains_you_control = || ObjectFilter::permanent().subtype("Mountain").you_control();
    CardDefinition::planeswalker(
        KOTH_FIRE_OF_RESISTANCE,
        "Koth, Fire of Resistance",
        "{2}{R}{R}",
        "Koth",
        4,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(
            2,
            vec![],
            Effect::search_library(
                ObjectFilter::card_in_library()
                    .with_type(CardType::Land)
                    .supertype(Supertype::Basic)
                    .subtype("Mountain"),
                1,
                CardDestination::Hand,
            ),
        )
        .with_text("+2: Search your library for a basic Mountain card, reveal it, put it into your hand, then shuffle."),
    )
    .with_ability(
        Ability::loyalty(
            -3,
            vec![TargetSpec::creature()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: count(mountains_you_control()),
            },
        )
        .with_text("−3: Koth deals damage to target creature equal to the number of Mountains you control."),
    )
    .with_ability(
        Ability::loyalty(
            -7,
            vec![],
            Effect::CreateEmblem {
                player: PlayerRef::Controller,
                abilities: vec![Ability::triggered(
                    Trigger::enters(mountains_you_control()),
                    vec![TargetSpec::any_target()],
                    Effect::DealDamage {
                        from: Objects::This,
                        to: DamageTo::Target(0),
                        amount: Amount::Fixed(4),
                    },
                )
                .with_text("Whenever a Mountain you control enters, this emblem deals 4 damage to any target.")],
            },
        )
        .with_text("−7: You get an emblem with \"Whenever a Mountain you control enters, this emblem deals 4 damage to any target.\""),
    )
}
