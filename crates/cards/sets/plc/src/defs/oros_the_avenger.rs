use crate::helpers::*;
use crate::ids::OROS_THE_AVENGER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Oros, the Avenger: Flying
// Whenever Oros deals combat damage to a player, you may pay {2}{W}. If you do, Oros deals 3 damage to each nonwhite creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OROS_THE_AVENGER,
        "Oros, the Avenger",
        "{3}{R}{W}{B}",
        &["Dragon"],
        6,
        6,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{2}{W}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Each(ObjectFilter::creature().not_color(Color::White)),
                    amount: Amount::Fixed(3),
                })),
                otherwise: None,
            },
        )
        .with_text("Whenever Oros deals combat damage to a player, you may pay {2}{W}. If you do, Oros deals 3 damage to each nonwhite creature."),
    )
}
