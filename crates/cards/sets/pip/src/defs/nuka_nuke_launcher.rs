use crate::ids::NUKA_NUKE_LAUNCHER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ForAsLongAs, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventPredicate};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;

// Nuka-Nuke Launcher: Equipped creature gets +3/+0 and has intimidate. (It can't be blocked except by artifact creatures and/or creatures that share a color with it.)
// Whenever equipped creature attacks, until the end of defending player's next turn, that player gets two rad counters whenever they cast a spell.
// Equip {3}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(NUKA_NUKE_LAUNCHER, "Nuka-Nuke Launcher", "{2}", "{3}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 3, 0))
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Intimidate))
        .with_ability(
            Ability::triggered(
                Trigger::attacks(ObjectFilter::attached()),
                vec![],
                // Rule 603.7c: "that player" is fixed as this resolves.
                Effect::ForEachPlayer {
                    players: PlayerRef::DefendingPlayer,
                    effect: Box::new(Effect::delayed(
                        DelayedAt::whenever_for_as_long_as(
                            Trigger::On(
                                EventFilter::cast(Who::Any, ObjectFilter::spell())
                                    .with(EventPredicate::PlayerIs(PlayerRef::ThatPlayer)),
                            ),
                            ForAsLongAs::UntilTheEndOfNextTurnOf(PlayerRef::ThatPlayer),
                        ),
                        Effect::rad_counters(PlayerRef::Triggering, 2),
                    )),
                },
            )
            .with_text("Whenever equipped creature attacks, until the end of defending player's next turn, that player gets two rad counters whenever they cast a spell."),
        )
}
