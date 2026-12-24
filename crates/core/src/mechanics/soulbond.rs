//! Soulbond (rule 702.95): a keyword that represents two triggered
//! abilities (702.95a), "When this creature enters, if you control both
//! this creature and another creature and both are unpaired, you may pair
//! this creature with another unpaired creature you control for as long as
//! both remain creatures on the battlefield under your control" and
//! "Whenever another creature you control enters, if you control both that
//! creature and this one and both are unpaired, you may pair that creature
//! with this creature for as long as both remain creatures on the
//! battlefield under your control".
//!
//! - The keyword is [`CardDefinition::soulbond`], which adds both triggers
//!   (`Ability::triggered_if`: the intervening "if" is checked as each
//!   triggers and again as it resolves, 603.4). The first chooses "up to
//!   one" other unpaired creature you control (`Effect::ChooseObjects`
//!   with `up_to`: choosing none is declining the "you may"); the second
//!   asks only if the two can still be paired (`Effect::Pair` with
//!   `optional`). Both pair with `Effect::Pair`.
//! - 702.95b: the pairing is `GameObject::paired`, set on both creatures
//!   with the player who controlled the ability; "paired with [filter]" is
//!   `Predicate::PairedWith` ([`ObjectFilter::paired_with`]; "unpaired" is
//!   its negation, [`ObjectFilter::unpaired`]), and "the creature it's
//!   paired with" is [`ObjectFilter::paired_with_this`].
//! - 702.95c: as `Effect::Pair` resolves ([`pair`]), neither becomes
//!   paired unless both are still creatures on the battlefield under that
//!   player's control; 702.95d: nor if either is already paired.
//! - 702.95e: a pairing ends as soon as either creature leaves the
//!   battlefield, stops being a creature, or comes under another player's
//!   control ([`end_broken_pairs`], checked with the other "for as long as"
//!   durations, 611.2b); a pairing that ended doesn't come back.
//! - "As long as this creature is paired with another creature, both
//!   creatures have [ability] / each of those creatures gets +N/+N" is
//!   [`Ability::paired_creatures_have`] / [`Ability::paired_creatures_get`]
//!   (or [`Ability::while_paired`] around any static ability).
//! - "A creature with soulbond" is `KeywordAbility::Soulbond`.

use crate::ability::{Ability, StaticAbility, Trigger};
use crate::card::CardDefinition;
use crate::effect::{Aggregate, Amount, Condition, Effect, Objects, PlayerRef};
use crate::i18n::msg;
use crate::ids::{ObjectId, PlayerId};
use crate::object::Pairing;
use crate::state::GameState;
use crate::target::{ObjectFilter, Predicate};

/// The keyword's reminder text, the text of both its triggers.
const REMINDER: &str = "Soulbond (You may pair this creature with another unpaired creature when either enters. They remain paired for as long as you control both of them.)";

impl ObjectFilter {
    /// Rule 702.95b: "paired with [a creature matching `with`]".
    pub fn paired_with(self, with: ObjectFilter) -> ObjectFilter {
        self.with(Predicate::PairedWith(Box::new(with)))
    }
    /// Rule 702.95b: "unpaired" (paired with nothing).
    pub fn unpaired(self) -> ObjectFilter {
        self.with(Predicate::Not(Box::new(Predicate::PairedWith(Box::new(
            ObjectFilter::permanent(),
        )))))
    }
    /// Rule 702.95b: "the creature [this creature] is paired with".
    pub fn paired_with_this() -> ObjectFilter {
        ObjectFilter::creature().paired_with(ObjectFilter::attached_self())
    }
    /// Rule 702.95b: "both creatures" / "each of those creatures": this
    /// creature and the creature it's paired with.
    pub fn this_and_its_pair() -> ObjectFilter {
        ObjectFilter::creature().any_of(vec![
            ObjectFilter::attached_self(),
            ObjectFilter::paired_with_this(),
        ])
    }
}

/// "This creature is paired with another creature" (rule 702.95b).
fn this_is_paired() -> Condition {
    Condition::Matches {
        what: Objects::This,
        filter: ObjectFilter::creature().paired_with(ObjectFilter::creature()),
    }
}

/// "There is [an object matching `filter`]" now (rule 603.4: the
/// intervening "if" asks about the game as it is, so an object that has
/// left the battlefield doesn't count as it last existed).
fn exists(filter: ObjectFilter) -> Condition {
    Condition::AmountAtLeast {
        amount: Amount::Aggregate {
            over: Objects::Matching(filter),
            what: Aggregate::Count,
        },
        n: 1,
    }
}

/// "You control [this creature] and it's unpaired".
fn this_unpaired_and_yours() -> Condition {
    exists(ObjectFilter::creature().this().you_control().unpaired())
}

impl CardDefinition {
    /// Soulbond (rule 702.95a): its two triggered abilities.
    pub fn soulbond(self) -> CardDefinition {
        let other_unpaired = ObjectFilter::creature().you_control().other().unpaired();
        let this_enters = Ability::triggered_if(
            Trigger::this_enters(),
            Condition::All(vec![
                this_unpaired_and_yours(),
                exists(other_unpaired.clone()),
            ]),
            vec![],
            Effect::Sequence(vec![
                // "You may pair this creature with another unpaired
                // creature you control": up to one, none declining.
                Effect::ChooseObjects {
                    chooser: PlayerRef::Controller,
                    filter: other_unpaired,
                    count: Amount::Fixed(1),
                    add_to_chosen: false,
                    per_type: false,
                    up_to: true,
                    together: vec![],
                }
                .named("chosen"),
                Effect::Pair {
                    first: Objects::This,
                    second: Objects::named("chosen"),
                    optional: false,
                },
            ]),
        )
        .with_text(REMINDER);
        let another_enters = Ability::triggered_if(
            Trigger::enters(ObjectFilter::creature().you_control().other()),
            Condition::All(vec![
                this_unpaired_and_yours(),
                exists(
                    ObjectFilter::creature()
                        .you_control()
                        .unpaired()
                        .with(Predicate::Is(Objects::Triggering)),
                ),
            ]),
            vec![],
            Effect::Pair {
                first: Objects::Triggering,
                second: Objects::This,
                optional: true,
            },
        )
        .with_text(REMINDER);
        self.with_ability(this_enters).with_ability(another_enters)
    }
}

/// Whether `ability` is one of soulbond's two triggered abilities (rule
/// 702.95a), for "a creature with soulbond".
pub(crate) fn is_soulbond(ability: &Ability) -> bool {
    matches!(ability, Ability::Triggered(t) if t.text.as_deref() == Some(REMINDER))
}

impl Ability {
    /// "As long as this creature is paired with another creature, [static
    /// ability]" (rule 702.95b).
    pub fn while_paired(ability: StaticAbility) -> Ability {
        Ability::as_long_as(this_is_paired(), ability)
    }
    /// "As long as this creature is paired with another creature, both
    /// creatures have [ability]" / "each of those creatures has
    /// [ability]" (rule 702.95b; layer 6).
    pub fn paired_creatures_have(ability: Ability) -> Ability {
        Ability::while_paired(StaticAbility::GrantAbility {
            filter: ObjectFilter::this_and_its_pair(),
            ability: Box::new(ability),
        })
    }
    /// "As long as this creature is paired with another creature, each of
    /// those creatures gets +N/+M" (rule 702.95b; layer 7c).
    pub fn paired_creatures_get(power: i32, toughness: i32) -> Ability {
        Ability::while_paired(StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::this_and_its_pair(),
            power: Amount::Fixed(power),
            toughness: Amount::Fixed(toughness),
        })
    }
}

/// Whether `id` is a creature on the battlefield under `player`'s control.
fn yours_on_battlefield(s: &GameState, id: ObjectId, player: PlayerId) -> bool {
    s.object(id)
        .is_some_and(|o| o.is_on_battlefield() && o.controller == player)
        && s.is_creature(id)
}

/// Rules 702.95c-d: whether `a` and `b` are two unpaired creatures on the
/// battlefield under `player`'s control.
pub(crate) fn can_pair(s: &GameState, a: ObjectId, b: ObjectId, player: PlayerId) -> bool {
    a != b
        && yours_on_battlefield(s, a, player)
        && yours_on_battlefield(s, b, player)
        && [a, b]
            .iter()
            .all(|id| s.object(*id).is_some_and(|o| o.paired.is_none()))
}

/// Rules 702.95a / 702.95c-d: `player`'s soulbond ability pairs `a` with
/// `b`, if both are still creatures on the battlefield under their control
/// and both are unpaired.
pub(crate) fn pair(s: &mut GameState, a: ObjectId, b: ObjectId, player: PlayerId) {
    if !can_pair(s, a, b, player) {
        return;
    }
    for (id, with) in [(a, b), (b, a)] {
        if let Some(o) = s.object_mut(id) {
            o.paired = Some(Pairing {
                with,
                controller: player,
            });
        }
    }
    s.log(msg!(
        "log-paired",
        card = s.name_arg(a),
        with = s.name_arg(b)
    ));
}

/// Rule 702.95e: ends every pairing one of whose creatures has left the
/// battlefield, stopped being a creature, or come under the control of a
/// player other than the one whose soulbond ability paired them.
pub(crate) fn end_broken_pairs(s: &mut GameState) {
    let paired: Vec<(ObjectId, Pairing)> = s
        .objects
        .iter()
        .filter_map(|(id, o)| o.paired.map(|p| (*id, p)))
        .collect();
    if paired.is_empty() {
        return;
    }
    let broken: Vec<(ObjectId, ObjectId)> = paired
        .into_iter()
        .filter(|(id, p)| {
            !yours_on_battlefield(s, *id, p.controller)
                || !yours_on_battlefield(s, p.with, p.controller)
                || s.object(p.with)
                    .and_then(|o| o.paired)
                    .is_none_or(|q| q.with != *id)
        })
        .map(|(id, p)| (id, p.with))
        .collect();
    for (id, with) in broken {
        let Some(o) = s.object_mut(id) else { continue };
        o.paired = None;
        // Logged once, by the creature still on the battlefield.
        if o.is_on_battlefield() && id < with {
            s.log(msg!(
                "log-unpaired",
                card = s.name_arg(id),
                with = s.name_arg(with)
            ));
        }
    }
}
