use crate::ids::ARCHPRIEST_OF_SHADOWS;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Archpriest of Shadows: Backup 1 (When this creature enters, put a +1/+1 counter on target creature. If that's another creature, it gains the following abilities until end of turn.)
// Deathtouch
// Whenever this creature deals combat damage to a player or battle, return target creature card from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARCHPRIEST_OF_SHADOWS,
        "Archpriest of Shadows",
        "{3}{B}{B}",
        &["Human", "Warlock"],
        4,
        4,
    )
    .with_backup(
        1,
        vec![
            Ability::Keyword(Keyword::Deathtouch),
            Ability::triggered(
                mtg_engine_core::ability::Trigger::deals_combat_damage_to_player_or_battle(
                    ObjectFilter::attached_self(),
                ),
                vec![TargetSpec::object(
                    ObjectFilter::card_in_graveyard()
                        .with_type(CardType::Creature)
                        .you_control(),
                )],
                Effect::PutOntoBattlefield {
                    what: Objects::Target(0),
                    owner_controls: false,
                    under: None,
                    attached_to: None,
                    tapped: false,
                    counters: vec![],
                },
            )
            .with_text("Whenever this creature deals combat damage to a player or battle, return target creature card from your graveyard to the battlefield."),
        ],
    )
}
