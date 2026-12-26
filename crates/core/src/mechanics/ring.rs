//! The Ring tempts you (rule 701.54): a keyword action.
//!
//! - "The Ring tempts you" is [`Effect::ring_tempts_you`]
//!   (`Effect::RingTempts`): the player gets an emblem named The Ring if they
//!   have none, it gains its next ability ([`gains_ability`], 701.54c), and
//!   they choose a creature they control, which becomes their Ring-bearer
//!   ([`tempted`], 701.54a).
//! - Being a Ring-bearer is a designation of the permanent
//!   (`GameObject::ring_bearer_of`, 701.54b), not a copiable value. It ends as
//!   another creature becomes that player's Ring-bearer or another player
//!   gains control of it ([`end_lost_bearers`]), so a permanent with it is
//!   always its controller's: "your Ring-bearer" is
//!   [`ObjectFilter::your_ring_bearer`] (701.54e) and "Ring-bearers"
//!   `ObjectFilter::ring_bearer(true)`.
//! - 701.54c: the emblem has an ability more each time the Ring tempts the
//!   player, up to four: the number of times never falls, so what it gained
//!   it keeps. That number is `Player::ring_tempted` (`Amount::RingTempted`,
//!   [`Condition::ring_tempted_you`]).
//! - 701.54d: "whenever the Ring tempts you" is [`Trigger::ring_tempts_you`]
//!   (`GameEvent::RingTempted`, even if they chose nobody), and "whenever you
//!   choose a creature as your Ring-bearer" / "whenever the Ring tempts you,
//!   if you chose a creature other than [this] as your Ring-bearer" is
//!   [`Trigger::you_choose_ring_bearer`].

use std::sync::Arc;

use crate::ability::{Ability, DamageRecipient, Restriction, StaticAbility, Trigger, Who};
use crate::card::{OracleId, Supertype};
use crate::effect::{
    Aggregate, Amount, CharacteristicChanges, Condition, Effect, Objects, PlayerRef,
};
use crate::event::{EventFilter, EventKind, GameEvent};
use crate::i18n::msg;
use crate::ids::{ObjectId, PlayerId};
use crate::object::GameObject;
use crate::state::{DelayedAt, GameState};
use crate::target::ObjectFilter;

/// Rule 701.54c: the emblem's name.
const THE_RING: &str = "The Ring";

/// The Ring's card (LTR's tokens), which a client shows the emblem as.
pub const THE_RING_CARD: OracleId = OracleId::from_static("98737456-ac2a-420d-aa0e-778ba3a22cec");

/// What the emblem says once the Ring has tempted its owner once, twice, three
/// times and four, a line each.
const LINES: [&str; 4] = [
    "Your Ring-bearer is legendary and can't be blocked by creatures with greater power.",
    "Whenever your Ring-bearer attacks, draw a card, then discard a card.",
    "Whenever your Ring-bearer becomes blocked by a creature, the blocking creature's controller sacrifices it at end of combat.",
    "Whenever your Ring-bearer deals combat damage to a player, each opponent loses 3 life.",
];

impl Effect {
    /// "The Ring tempts you" (rule 701.54a).
    pub fn ring_tempts_you() -> Effect {
        Effect::RingTempts {
            player: PlayerRef::Controller,
            chosen: false,
        }
    }
}

impl ObjectFilter {
    /// "Your Ring-bearer" (rule 701.54e).
    pub fn your_ring_bearer() -> ObjectFilter {
        ObjectFilter::permanent().you_control().ring_bearer(true)
    }
}

impl Condition {
    /// "If the Ring has tempted you N or more times this game" (rule
    /// 701.54c).
    pub fn ring_tempted_you(n: i32) -> Condition {
        Condition::AmountAtLeast {
            amount: Amount::RingTempted(PlayerRef::Controller),
            n,
        }
    }
}

impl Trigger {
    /// "Whenever the Ring tempts you" (rule 701.54d); the creature chosen, if
    /// any, is `Objects::Triggering`.
    pub fn ring_tempts_you() -> Trigger {
        Trigger::On(EventFilter::new(EventKind::RingTempted).by(Who::You))
    }
    /// "Whenever you choose [a creature] as your Ring-bearer", and "whenever
    /// the Ring tempts you, if you chose [a creature other than this] as your
    /// Ring-bearer" (whom they chose can't change by the time the ability
    /// resolves, 603.4). Choosing the creature that already was counts.
    pub fn you_choose_ring_bearer(whom: ObjectFilter) -> Trigger {
        Trigger::On(
            EventFilter::new(EventKind::RingTempted)
                .by(Who::You)
                .object(whom),
        )
    }
}

/// Rule 701.54c: the abilities the emblem has once the Ring has tempted its
/// owner `times` times, that weren't there the time before.
fn abilities_gained(times: u32) -> Vec<Ability> {
    let bearer = ObjectFilter::your_ring_bearer;
    match times {
        1 => {
            // At most one permanent is the player's Ring-bearer.
            let its_power = Amount::Aggregate {
                over: Objects::Matching(bearer()),
                what: Aggregate::GreatestPower,
            };
            vec![
                Ability::Static(StaticAbility::SetCharacteristics {
                    filter: bearer(),
                    changes: CharacteristicChanges {
                        add_supertypes: vec![Supertype::Legendary],
                        ..Default::default()
                    },
                }),
                Ability::Static(StaticAbility::Restriction {
                    filter: bearer(),
                    restriction: Restriction::CantBeBlockedBy(
                        ObjectFilter::creature()
                            .min_power_amount(Amount::Plus(Box::new(its_power), 1)),
                    ),
                }),
            ]
        }
        2 => vec![
            Ability::triggered(
                Trigger::attacks(bearer()),
                vec![],
                Effect::seq(vec![
                    Effect::draw(1),
                    Effect::Discard {
                        player: PlayerRef::Controller,
                        count: Some(Amount::Fixed(1)),
                    },
                ]),
            )
            .with_text(LINES[1]),
        ],
        3 => vec![
            Ability::triggered(
                Trigger::BecomesBlocked {
                    what: bearer(),
                    each_creature: true,
                    by: None,
                },
                vec![],
                Effect::delayed(
                    DelayedAt::EndOfCombat,
                    Effect::its_controller_sacrifices(Objects::Triggering),
                ),
            )
            .with_text(LINES[2]),
        ],
        4 => vec![
            Ability::triggered(
                Trigger::deals_damage(bearer(), Some(true), DamageRecipient::Player(Who::Any)),
                vec![],
                Effect::LoseLife {
                    player: PlayerRef::EachOpponent,
                    amount: Amount::Fixed(3),
                },
            )
            .with_text(LINES[3]),
        ],
        _ => vec![],
    }
}

/// Whether `o`, in the command zone, is an emblem named The Ring.
pub(crate) fn is_the_ring(o: &GameObject) -> bool {
    !o.gives_player_abilities && !o.is_card_in_command_zone() && o.card.name == THE_RING
}

/// The player's emblem named The Ring.
fn emblem_of(s: &GameState, player: PlayerId) -> Option<ObjectId> {
    (s.command.iter().copied())
        .find(|id| (s.object(*id)).is_some_and(|o| o.owner == player && is_the_ring(o)))
}

/// What `player`'s emblem says so far, a line for each time the Ring has
/// tempted them, up to four.
pub(crate) fn lines(s: &GameState, player: PlayerId) -> impl Iterator<Item = &'static str> {
    let times = s.player(player).ring_tempted;
    LINES.into_iter().take(times as usize)
}

/// Rules 701.54a, 701.54c: the Ring tempts `player` once more: they get the
/// emblem if they have none, before they choose, and it has what it has for
/// that many times.
pub(crate) fn gains_ability(s: &mut GameState, player: PlayerId) {
    s.player_mut(player).ring_tempted += 1;
    let times = s.player(player).ring_tempted;
    s.log(msg!("log-ring-tempts", player = s.player_arg(player)));
    match emblem_of(s, player) {
        Some(emblem) => {
            let gained = abilities_gained(times);
            if let Some(o) = s.object_mut(emblem)
                && !gained.is_empty()
            {
                Arc::make_mut(&mut o.card).abilities.extend(gained);
            }
        }
        None => {
            let all = (1..=times).flat_map(abilities_gained).collect();
            crate::engine::zones::create_emblem(s, player, THE_RING, all);
        }
    }
}

/// Rules 701.54a, 701.54d: `player` chose `bearer` (nobody, without a
/// creature), which becomes their Ring-bearer in place of any other, and the
/// Ring has tempted them.
pub(crate) fn tempted(s: &mut GameState, player: PlayerId, bearer: Option<ObjectId>) {
    if let Some(bearer) = bearer {
        for id in bearers(s, player) {
            if id != bearer
                && let Some(o) = s.object_mut(id)
            {
                o.ring_bearer_of = None;
            }
        }
        if let Some(o) = s.object_mut(bearer) {
            o.ring_bearer_of = Some(player);
        }
        s.log(msg!(
            "log-ring-bearer",
            card = s.name_arg(bearer),
            player = s.player_arg(player)
        ));
    }
    crate::engine::triggers::fire(s, GameEvent::RingTempted { player, bearer });
}

/// The permanents that are `player`'s Ring-bearer (at most one), phased out
/// ones included (702.26d: phasing keeps the designation).
pub(crate) fn bearers(s: &GameState, player: PlayerId) -> Vec<ObjectId> {
    s.objects
        .iter()
        .filter(|(_, o)| o.ring_bearer_of == Some(player))
        .map(|(id, _)| *id)
        .collect()
}

/// Rule 701.54a: a Ring-bearer another player has gained control of isn't
/// one any more, even if its player gets it back.
pub(crate) fn end_lost_bearers(s: &mut GameState) {
    let lost: Vec<ObjectId> = s
        .objects
        .iter()
        .filter(|(_, o)| o.ring_bearer_of.is_some_and(|p| p != o.controller))
        .map(|(id, _)| *id)
        .collect();
    for id in lost {
        if let Some(o) = s.object_mut(id) {
            o.ring_bearer_of = None;
        }
    }
}
