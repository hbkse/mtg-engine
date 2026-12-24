use crate::helpers::*;
use crate::ids::LILIANA_UNTOUCHED_BY_DEATH;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::FilterZone;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Liliana, Untouched by Death: +1: Mill three cards. If at least one Zombie card is milled this way, each opponent loses 2 life and you gain 2 life.
// −2: Target creature gets -X/-X until end of turn, where X is the number of Zombies you control.
// −3: You may cast Zombie spells from your graveyard this turn.
pub fn card() -> CardDefinition {
    let zombies = || count(ObjectFilter::permanent().subtype("Zombie").you_control());
    CardDefinition::planeswalker(
        LILIANA_UNTOUCHED_BY_DEATH,
        "Liliana, Untouched by Death",
        "{2}{B}{B}",
        "Liliana",
        4,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(
            1,
            vec![],
            Effect::seq(vec![
                Effect::Mill {
                    player: PlayerRef::Controller,
                    count: Amount::Fixed(3),
                }.named("milled"),
                // Rule 701.17a: the cards milled are the ones put into the
                // graveyard this way.
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: count(
                            ObjectFilter::in_zone(FilterZone::Any)
                                .subtype("Zombie")
                                .among(Objects::named("milled")),
                        ),
                        n: 1,
                    },
                    drain(2),
                ),
            ]),
        )
        .with_text("+1: Mill three cards. If at least one Zombie card is milled this way, each opponent loses 2 life and you gain 2 life."),
    )
    .with_ability(
        Ability::loyalty(
            -2,
            vec![TargetSpec::creature()],
            Effect::Pump {
                what: Objects::Target(0),
                power: Amount::Scaled(Box::new(zombies()), -1),
                toughness: Amount::Scaled(Box::new(zombies()), -1),
            },
        )
        .with_text("−2: Target creature gets -X/-X until end of turn, where X is the number of Zombies you control."),
    )
    .with_ability(
        // Rules 601.3, 611.2c: a permission for the rest of the turn, for
        // cards put there later too.
        Ability::loyalty(
            -3,
            vec![],
            Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::MayPlay {
                    exiled_instead_of_graveyard: false,
                    filter: ObjectFilter::card_in_graveyard()
                        .you_control()
                        .subtype("Zombie"),
                    cast_only: true,
                    free: false,
                    once_per_type: false,
                    condition: None,
                    additional_costs: vec![],
                    life_for_mana_value: false,
                })]),
        )
        .with_text("−3: You may cast Zombie spells from your graveyard this turn."),
    )
}
