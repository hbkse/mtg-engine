use crate::helpers::*;
use crate::ids::RIX_MAADI_GUILDMAGE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate, Window};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Rix Maadi Guildmage: {B}{R}: Target blocking creature gets -1/-1 until end of turn.
// {B}{R}: Target player who lost life this turn loses 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RIX_MAADI_GUILDMAGE,
        "Rix Maadi Guildmage",
        "{B}{R}",
        &["Human", "Shaman"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{B}{R}")],
            vec![TargetSpec::object(ObjectFilter::creature().is_blocking())],
            Effect::pump(0, -1, -1),
        )
        .with_text("{B}{R}: Target blocking creature gets -1/-1 until end of turn."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{B}{R}")],
            vec![TargetSpec::player_who(Condition::Happened {
                event: EventFilter::new(EventKind::LifeLost)
                    .with(EventPredicate::PlayerIs(PlayerRef::ThatPlayer)),
                window: Window::ThisTurn,
            })],
            lose(1, PlayerRef::Target(0)),
        )
        .with_text("{B}{R}: Target player who lost life this turn loses 1 life."),
    )
}
