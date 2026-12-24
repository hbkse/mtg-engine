use crate::ids::YAWGMOTH_DEMON;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Yawgmoth Demon: Flying (This creature can't be blocked except by creatures with flying or reach.)
// First strike (This creature deals combat damage before creatures without first strike.)
// At the beginning of your upkeep, you may sacrifice an artifact. If you don't, tap this creature and it deals 2 damage to you.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        YAWGMOTH_DEMON,
        "Yawgmoth Demon",
        "{4}{B}{B}",
        &["Phyrexian", "Demon"],
        6,
        6,
    )
    .with_keywords(&[Flying, FirstStrike])
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Sacrifice {
                    filter: ObjectFilter::permanent().with_type(Artifact).you_control(),
                },
                then: None,
                otherwise: Some(Box::new(Effect::seq(vec![
                    Effect::Tap(Objects::This),
                    Effect::DealDamage {
                        from: Objects::This,
                        to: DamageTo::Players(PlayerRef::Controller),
                        amount: Amount::Fixed(2),
                    },
                ]))),
            },
        )
        .with_text("At the beginning of your upkeep, you may sacrifice an artifact. If you don't, tap this creature and it deals 2 damage to you."),
    )
}
