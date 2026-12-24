use crate::helpers::*;
use crate::ids::ARCADES_SABBOTH;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Arcades Sabboth: Flying
// At the beginning of your upkeep, sacrifice Arcades Sabboth unless you pay {G}{W}{U}.
// Each untapped creature you control gets +0/+2 as long as it's not attacking.
// {W}: Arcades Sabboth gets +0/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARCADES_SABBOTH,
        "Arcades Sabboth",
        "{2}{G}{G}{W}{W}{U}{U}",
        &["Elder", "Dragon"],
        7,
        7,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{G}{W}{U}"),
                    life: 0,
                },
                then: None,
                otherwise: Some(Box::new(Effect::sacrifice(Objects::This))),
            },
        )
        .with_text(
            "At the beginning of your upkeep, sacrifice Arcades Sabboth unless you pay {G}{W}{U}.",
        ),
    )
    .with_ability(Ability::anthem(
        ObjectFilter::creature()
            .you_control()
            .tapped(false)
            .with(!Predicate::Attacking),
        0,
        2,
    ))
    .with_ability(
        Ability::activated(vec![mana("{W}")], vec![], Effect::pump_self(0, 1))
            .with_text("{W}: Arcades Sabboth gets +0/+1 until end of turn."),
    )
}
