//! Where an effect puts cards, and until when they are exiled.

use super::Amount;
use crate::target::ObjectFilter;
use serde::{Deserialize, Serialize};

/// Where in a library cards are put (rule 401).
#[derive(
    Clone,
    Debug,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    schemars::JsonSchema,
    mtg_engine_derive::Walk,
)]
pub enum LibraryPosition {
    Top,
    Bottom,
    /// "Its owner puts it on the top or bottom of their library."
    OwnerChooses,
    /// "Its owner puts it into their library [Nth] from the top or on the
    /// bottom" (rules 401.4 / 401.7: the owner chooses; with fewer than N
    /// cards it goes on the bottom).
    OwnerChoosesNthFromTopOrBottom(u32),
    /// Put in and then shuffle (rule 701.24a).
    Shuffled,
    /// "Nth from the top" (rule 401.7: on the bottom of a library with
    /// fewer than N cards).
    NthFromTop(u32),
    /// "Nth from the top" with N computed as the effect puts the card there
    /// (rule 401.7: on the bottom of a library with fewer than N cards);
    /// "just beneath the top X cards" is the (X+1)th (`Amount::Plus(X, 1)`).
    NthFromTopAmount(Amount),
    /// "On the bottom of [their] library in a random order" (rule 401.4:
    /// the order is random, so no player chooses it).
    BottomInRandomOrder,
    /// "On top of [your] library in any order" (rules 401.4 / 608.2d: the
    /// text has the player putting them there choose the order): with
    /// several cards, the controller (or the player the text names, the
    /// effect's chooser) orders them (`EffectChoice::OrderCards`), whoever
    /// owns them.
    TopInAnyOrder,
    /// "On the bottom of [your] library in any order" (rules 401.4 /
    /// 608.2d), ordered as `TopInAnyOrder` is.
    BottomInAnyOrder,
    /// "On top of their owner's library" for several cards at once, the
    /// text saying nobody to order them (rule 401.4: the owner of those
    /// cards may arrange them in any order): each owner orders the cards
    /// going into their library (`EffectChoice::OrderCards`), in APNAP
    /// order.
    TopArrangedByOwner,
    /// "On the bottom of their owner's library" for several cards at once
    /// (rule 401.4), arranged as `TopArrangedByOwner` is.
    BottomArrangedByOwner,
}

/// When `Effect::ExileFromTopUntil` stops.
#[derive(
    Clone,
    Debug,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    schemars::JsonSchema,
    mtg_engine_derive::Walk,
)]
pub enum ExileUntil {
    /// Once a card matching the filter is exiled (the filter is matched
    /// against the card in exile, whatever zone it names).
    Matching(ObjectFilter),
    /// Once the exiled cards' total mana value is at least this.
    TotalManaValueAtLeast(Amount),
    /// Once `count` cards matching the filter have been exiled ("until you
    /// exile two nonland cards with mana value 4 or less"; the count is
    /// computed as it begins, rule 608.2h).
    MatchingCount { filter: ObjectFilter, count: Amount },
}

/// "Put any number of those cards [somewhere]" after revealing
/// (`Effect::RevealUntil`, rule 608.2d): any number of the revealed cards
/// matching `filter`, meeting `together` as a whole ("for each of those
/// colors, a card of that color": `Together::EachMatchesADifferent`).
#[derive(
    Clone,
    Debug,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    schemars::JsonSchema,
    mtg_engine_derive::Walk,
)]
pub struct RevealedChoice {
    pub filter: ObjectFilter,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub together: Vec<crate::target::Together>,
}

/// Where a countered spell's card goes instead of its owner's graveyard
/// (`Effect::CounterInstead`, rules 701.6a, 614.1a).
#[derive(
    Copy,
    Clone,
    Debug,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    schemars::JsonSchema,
    mtg_engine_derive::Walk,
)]
pub enum CounteredDestination {
    /// "Put it on top of its owner's library."
    TopOfLibrary,
    /// "Put it on the bottom of its owner's library" ("your choice of the
    /// top or bottom" is an `Effect::ChoiceOf` the two).
    BottomOfLibrary,
    /// "Put that card onto the battlefield under your control" (the
    /// countering spell's controller).
    BattlefieldUnderYourControl,
    /// "Exile it."
    Exile,
    /// "Put it into its owner's hand."
    OwnersHand,
}

/// Where chosen cards go.
#[derive(
    Copy,
    Clone,
    Debug,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    schemars::JsonSchema,
    mtg_engine_derive::Walk,
)]
pub enum CardDestination {
    /// The chooser's hand (for a revealed hand the card is already there).
    /// Rule 121.5: a card put into a hand this way isn't drawn.
    Hand,
    Battlefield,
    BattlefieldTapped,
    /// Its owner's graveyard (a discard when chosen from a hand, rule 701.9a).
    Graveyard,
    Exile,
    TopOfLibrary,
    /// Exile it "with" the source (linked abilities, rule 607.2).
    ExileWithSource,
    /// Exiled face down (rule 406.3).
    ExileFaceDown,
    /// "Turn [it] face up" where it is: a card exiled face down (rule
    /// 406.3) becomes face up, the same object, with its characteristics
    /// again, and every player may see it; any other card stays as it is.
    /// "Turn a pile of your choice face up" is `Effect::ChoosePile` with
    /// this for the chosen pile and `Stay` for the other.
    FaceUp,
    /// Rule 702.75a (hideaway): exiled face down "with" the source (607.2a,
    /// for its linked ability, `Objects::ExiledWithThis`), gaining "The
    /// player who controls the permanent that exiled this card may look at
    /// this card in the exile zone" (`GameObject::hidden_away`).
    Hideaway,
    /// Onto the battlefield face down under the chooser's control:
    /// manifested or cloaked (rules 701.40a, 701.58a;
    /// `Effect::PutOntoBattlefieldFaceDown`).
    BattlefieldFaceDown(crate::mechanics::face_down::FaceDown),
    /// Onto the battlefield attached to the source ("attached to [this]",
    /// rules 303.4i / 301.5e when that isn't possible).
    BattlefieldAttachedToSource,
    /// On the bottom of its owner's library; several cards put there
    /// together (a pile, `Effect::SeparatePiles` / `ChoosePile`) go in the
    /// order their owner chooses (rule 401.4: "in any order",
    /// `EffectChoice::OrderCards`).
    BottomOfLibraryAnyOrder,
    /// The chosen cards stay where they are (revealed; rule 701.20b:
    /// revealing doesn't move a card), as the
    /// result (`Objects::named`: "the cards revealed this way") for the
    /// instructions that follow, which say where each goes.
    Stay,
}

impl CardDestination {
    /// The hand (a serde default).
    pub fn hand() -> CardDestination {
        CardDestination::Hand
    }
}

/// Where the unchosen looked-at cards go.
#[derive(
    Copy,
    Clone,
    Debug,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    schemars::JsonSchema,
    mtg_engine_derive::Walk,
)]
pub enum RestDestination {
    /// They weren't moved (a search: the library is shuffled, 701.24a).
    ShuffleLibrary,
    /// Stay where they are (a revealed hand; rule 701.20b: revealing
    /// doesn't move a card).
    Stay,
    BottomOfLibraryRandomOrder,
    Graveyard,
    /// "Exile the rest" (rule 406.1); a library searched isn't shuffled.
    Exile,
    /// On the bottom of the library in any order (rule 401.4: the player
    /// following the instruction orders them, `EffectChoice::OrderCards`).
    BottomOfLibraryAnyOrder,
    /// "Put the rest into your hand" (rule 608.2c): into their owner's
    /// hand.
    Hand,
}
