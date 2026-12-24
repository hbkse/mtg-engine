use crate::helpers::*;
use crate::ids::LILIANA_THE_REPENTANT;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Liliana the Repentant: Whenever another creature or planeswalker you control enters, mill two cards. Exhaust — {5}{B}: Return target creature or planeswalker card from your graveyard to the battlefield. Put a +1/+1 counter on Liliana. Activate only as a sorcery. (Activate each exhaust ability only once.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LILIANA_THE_REPENTANT,
        "Liliana the Repentant",
        "{1}{B}",
        &["Human", "Warlock"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::enters(
                ObjectFilter::permanent()
                    .any_type(&[Creature, Planeswalker])
                    .you_control()
                    .other(),
            ),
            vec![],
            Effect::Mill {
                player: PlayerRef::Controller,
                count: Amount::Fixed(2),
            },
        )
        .with_text("Whenever another creature or planeswalker you control enters, mill two cards."),
    )
    .with_ability(
        Ability::exhaust(
            vec![Cost::Mana(cost("{5}{B}"))],
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .any_type(&[Creature, Planeswalker])
                    .you_control(),
            )],
            Effect::seq(vec![
                Effect::PutOntoBattlefield {
                    what: Objects::Target(0),
                    owner_controls: false,
                    under: None,
                    attached_to: None,
                    tapped: false,
                    counters: vec![],
                },
                Effect::plus_one_counters_on_self(1),
            ]),
            true,
        )
        .with_text("Exhaust — {5}{B}: Return target creature or planeswalker card from your graveyard to the battlefield. Put a +1/+1 counter on Liliana. Activate only as a sorcery."),
    )
}
