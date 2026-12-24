use crate::helpers::*;
use crate::ids::SKULL_STORM;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::target::*;

// Skull Storm: When you cast this spell, copy it for each time you've cast your commander from the command zone this game.
// Each opponent sacrifices a creature of their choice. Each opponent who can't loses half their life, rounded up.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SKULL_STORM, "Skull Storm", "{7}{B}{B}")
        .with_ability(
            Ability::triggered(
                Trigger::you_cast_this_spell(),
                vec![],
                Effect::copy_spell_same_targets(Objects::Triggering)
                    .times(Amount::times_commander_cast()),
            )
            .with_text("When you cast this spell, copy it for each time you've cast your commander from the command zone this game."),
        )
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::PlayerSacrifices {
                    player: PlayerRef::EachOpponent,
                    filter: ObjectFilter::creature(),
                    count: Amount::Fixed(1),
                },
                // "Each opponent who can't": the one who sacrificed nothing.
                Effect::ForEachPlayer {
                    players: PlayerRef::EachOpponent,
                    effect: Box::new(Effect::when(
                        Condition::AmountEquals {
                            amount: Amount::CountEvents {
                                event: EventFilter::new(EventKind::Sacrificed)
                                    .with(EventPredicate::PlayerIs(PlayerRef::ThatPlayer)),
                                window: Window::ThisResolution,
                            },
                            n: 0,
                        },
                        // Rule 107.1a.
                        Effect::LoseLife {
                            player: PlayerRef::ThatPlayer,
                            amount: Amount::Half {
                                of: Box::new(Amount::LifeOf(PlayerRef::ThatPlayer)),
                                round_up: true,
                            },
                        },
                    )),
                },
            ]),
        )
}
