//! Facing a villainous choice (keyword action 701.55).
//!
//! Rule 701.55a: "[A player] faces a villainous choice — [option A], or
//! [option B]" means that player chooses one and all its actions are
//! performed. 701.55b: an option may be chosen though it's impossible; as
//! much of it as possible is done, so nothing is left out of the question.
//! 701.55c: an effect may have a player face the choice additional times
//! (`ProposedEvent::VillainousChoice`), each the whole process. 701.55d:
//! several players do so one at a time, in APNAP order, each option's actions
//! done before the next player chooses.

use crate::ability::{Ability, Instead, ProposedEvent, StaticAbility, Who};
use crate::effect::{Amount, Effect, PlayerRef};

impl Effect {
    /// "[Players] face a villainous choice — [option], or [option]" (rule
    /// 701.55): each option with the card's words for it. In an option "that
    /// player" is the one facing the choice (`PlayerRef::ThatPlayer`), and
    /// "you" the ability's controller, who makes its other choices.
    pub fn faces_villainous_choice(players: PlayerRef, options: [(&str, Effect); 2]) -> Effect {
        Effect::VillainousChoice {
            players,
            options: options
                .into_iter()
                .map(|(text, effect)| Effect::Worded {
                    text: text.to_string(),
                    effect: Box::new(effect),
                })
                .collect(),
        }
    }
}

impl Ability {
    /// "If [who] would face a villainous choice, they face that choice an
    /// additional time" (rule 701.55c).
    pub fn additional_villainous_choice(who: Who) -> Ability {
        Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::VillainousChoice { who },
            instead: Instead::Plus(Amount::Fixed(1)),
        })
    }
}
