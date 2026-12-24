//! Epic (rule 702.50): two spell abilities of an instant or sorcery.
//!
//! Rule 702.50a: "Epic" means "For the rest of the game, you can't cast
//! spells" and "At the beginning of each of your upkeeps for the rest of
//! the game, copy this spell except for its epic ability. If the spell has
//! any targets, you may choose new targets for the copy."
//!
//! Built as instructions the spell follows after its own (rule 608.2c,
//! `mechanics::spell_resolution_instructions`): the prohibition given to
//! its controller (`Effect::player_gets`), and a delayed triggered
//! ability for the rest of the game about the spell itself, whose effect
//! puts a copy of it on the stack without casting it (702.50b, 707.10). The
//! spell is copied as it last existed there (608.2h), with its X, modes and
//! targets: `GameState::left_stack` and `last_known` keep a spell a delayed
//! ability is about.
//!
//! Cards write it as `.with_keywords(&[Keyword::Epic])` on the spell.

use crate::ability::{Ability, CopyExceptions, Keyword, StaticAbility, Trigger, Who};
use crate::card::CardDefinition;
use crate::effect::{Effect, ForAsLongAs, Objects, PlayerRef};
use crate::ids::ObjectId;
use crate::name::Name;
use crate::state::{DelayedAt, Outcome};
use crate::target::ObjectFilter;

/// The instructions epic adds after the spell's own as `card`, the spell
/// `spell`, resolves (rule 702.50a). A copy made by the ability has no
/// epic, so none.
pub(crate) fn instructions_after(spell: ObjectId, card: &CardDefinition) -> Vec<Effect> {
    let epic = |a: &&Ability| matches!(a, Ability::Keyword(Keyword::Epic));
    // Rule 113.2c: each instance works on its own.
    card.abilities
        .iter()
        .filter(epic)
        .flat_map(|_| {
            [
                Effect::ForAsLongAs {
                    condition: ForAsLongAs::TheRestOfTheGame,
                    effect: Box::new(Effect::player_gets(
                        PlayerRef::Controller,
                        StaticAbility::CantCast {
                            spells: ObjectFilter::spell(),
                            casters: Who::You,
                        },
                    )),
                },
                // The delayed ability is about the spell alone: its own
                // targets are the copy's, not the ability's.
                Effect::Known(vec![(Name::new("this spell"), Outcome::of(vec![spell]))]),
                Effect::TargetWindow(Some((0, 0))),
                Effect::Delayed {
                    at: DelayedAt::WheneverForRestOfGame(Box::new(Trigger::your_upkeep())),
                    effect: Box::new(
                        Effect::copy_spell(Objects::named("this spell")).copy_except(
                            CopyExceptions {
                                without_keywords: vec![Keyword::Epic],
                                ..Default::default()
                            },
                        ),
                    ),
                    targets: vec![],
                    this_turn: false,
                },
                Effect::TargetWindow(None),
            ]
        })
        .collect()
}
