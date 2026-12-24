//! Partner and its variants (rule 702.124), and what cards say about
//! commanders, in a game that isn't a Commander game.
//!
//! - Partner abilities only modify deck construction in the Commander
//!   variant, before the game begins (702.124a), so here they do nothing.
//!   They're keywords because objects have them (lose them, copy them) and
//!   an effect may ask (702.124n): "partner" is `Keyword::Partner`, for
//!   partner, partner—[text] and partner with [name]; choose a Background
//!   and Doctor's companion are other variants, keywords of their own.
//! - A card is a commander only by being its deck's designated one (903.3),
//!   and no deck of a two-player game outside the variant has one:
//!   `Predicate::Commander` matches nothing. "Commander creatures you own
//!   have ..." is a grant over it, "if you control a commander" a count of
//!   it, "for each time you've cast a commander from the command zone this
//!   game" a count of cast events with it. A card in the command zone
//!   works there by the abilities that say so (113.6b), a commander or not.
//! - "Partner with [name]" (702.124j) is two abilities
//!   ([`CardDefinition::partner_with`]): `Keyword::Partner`, and "When this
//!   permanent enters, target player may search their library for a card
//!   named [name], reveal it, put it into their hand, then shuffle", which
//!   works in every game.
//! - The color identity of a player's commander is undefined when they have
//!   none, and what refers to it does nothing or can't be paid (903.4f):
//!   `ManaProduce::CommanderColorIdentity`, `Cost::PayLifeForCommanderColors`,
//!   `StaticAbility::IfCommander`, which also has the text on the additional
//!   cost of casting a commander (903.8) and on its chosen color (903.4b).
//! - "[This] can be your commander" (903.3a) functions before the game
//!   begins, and nothing refers to it: a card only quotes it.

use crate::ability::{Ability, Keyword, Trigger};
use crate::card::{CardDefinition, CardType};
use crate::effect::{CardDestination, Effect, PlayerRef};
use crate::target::{ObjectFilter, TargetSpec};

impl CardDefinition {
    /// "Partner with [name]" (rule 702.124j): the deck-building ability,
    /// and the triggered ability that lets target player search their own
    /// library for the card named `name`.
    pub fn partner_with(self, name: &str) -> CardDefinition {
        // The reminder text as printed: the card without its epithet.
        let short = name.split(", ").next().unwrap_or(name);
        let this = if self.types.contains(&CardType::Creature) {
            "creature"
        } else if self.types.contains(&CardType::Planeswalker) {
            "planeswalker"
        } else {
            "permanent"
        };
        let text = format!(
            "Partner with {name} (When this {this} enters, target player may put {short} into their hand from their library, then shuffle.)"
        );
        self.with_keywords(&[Keyword::Partner]).with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::player()],
                // The target player decides, and searches their library.
                Effect::ForEachPlayer {
                    players: PlayerRef::Target(0),
                    effect: Box::new(Effect::Optional {
                        effect: Box::new(Effect::search_library(
                            ObjectFilter::card_in_library().named(name),
                            1,
                            CardDestination::Hand,
                        )),
                    }),
                },
            )
            .with_text(&text),
        )
    }
}
