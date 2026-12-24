use crate::helpers::*;
use crate::ids::KRYDLE_OF_BALDURS_GATE;
use mtg_engine_core::ability::{Ability, DamageRecipient, Restriction, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Krydle of Baldur's Gate: Whenever Krydle deals combat damage to a player, that player loses 1 life and mills a card, then you gain 1 life and scry 1.
// Whenever you attack, you may pay {2}. If you do, target creature can't be blocked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KRYDLE_OF_BALDURS_GATE,
        "Krydle of Baldur's Gate",
        "{U}{B}",
        &["Human", "Elf", "Rogue"],
        1,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::attached_self(),
                Some(true),
                DamageRecipient::Player(Who::Any),
            ),
            vec![],
            Effect::seq(vec![
                lose(1, PlayerRef::Triggering),
                Effect::Mill {
                    player: PlayerRef::Triggering,
                    count: Amount::Fixed(1),
                },
                Effect::gain_life(1),
                Effect::scry(1),
            ]),
        )
        .with_text("Whenever Krydle deals combat damage to a player, that player loses 1 life and mills a card, then you gain 1 life and scry 1."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::attack(Who::You, 1),
            vec![TargetSpec::creature()],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{2}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::restrict(
                    Objects::Target(0),
                    Restriction::CantBeBlocked,
                ))),
                otherwise: None,
            },
        )
        .with_text("Whenever you attack, you may pay {2}. If you do, target creature can't be blocked this turn."),
    )
}
