//! Dungeons (rule 309) and venturing into the dungeon (keyword action
//! 701.49), or into Undercity (701.49d), which only the initiative
//! does (`mechanics::initiative`).
//!
//! Rules implemented: 309.1 (dungeon is a card type: `CardType::Dungeon`),
//! 309.2 / 309.2a / 309.2b (dungeon cards start outside the game, apart
//! from deck and sideboard: every player owns each dungeon in `DUNGEONS`,
//! brought into the command zone only by venturing), 309.2c (not a
//! permanent; it stays in the command zone until it leaves the game), 309.3
//! (one dungeon each in the command zone), 309.4 / 309.4a (the venture
//! marker: `GameObject::venture_room`, put on the topmost room), 309.4c
//! (each room's ability, "when you move your venture marker into this
//! room", controlled by the dungeon's owner), 309.5a-b, 701.49a-c (moving
//! down an arrow, a choice at a fork; from the bottommost room the dungeon
//! is completed and a new one begun), 309.6 / 704.5t (a dungeon whose marker
//! is on its bottommost room is removed once none of its room abilities
//! waits to resolve), 309.7 (completing a dungeon: `Player::completed_dungeons`
//! and `GameEvent::DungeonCompleted`).
//!
//! A dungeon is a token-store definition (`CardDefinition::dungeon(..)`
//! with `.dungeon_room(..)` per room): its rooms (`CardDefinition::rooms`, name and
//! the rooms its arrows lead to) and one triggered ability per room, in
//! order; Undercity's type is a subtype (205.3p). Cards write `Effect::venture()`, `Trigger::completes_dungeon(who)`,
//! `Condition::completed_dungeon(None | Some(dungeon))` and
//! `Amount::DifferentDungeonsCompleted`; "can't venture into the dungeon more than
//! once each turn" is `StaticAbility::CantVentureMoreThanOnceEachTurn`.
//! A client shows a player's dungeon with `queries::dungeon_view`.

use serde::{Deserialize, Serialize};

use crate::ability::{Ability, StaticAbility, Trigger, Who};
use crate::card::{CardDefinition, CardType, OracleId};
use crate::effect::Effect;
use crate::event::{EventFilter, EventKind, EventPredicate, GameEvent};
use crate::i18n::{Arg, msg};
use crate::ids::{ObjectId, PlayerId};
use crate::state::{EffectChoice, GameState};
use crate::target::{ObjectFilter, TargetSpec};
use crate::zone::Zone;

/// Dungeon of the Mad Mage (AFR).
pub const DUNGEON_OF_THE_MAD_MAGE: OracleId =
    OracleId::from_static("30d0398c-bf5a-4b30-936f-afdb5a109b4b");
/// Lost Mine of Phandelver (AFR).
pub const LOST_MINE_OF_PHANDELVER: OracleId =
    OracleId::from_static("5c446a7f-0301-4343-b0df-146cf2db605b");
/// Tomb of Annihilation (AFR).
pub const TOMB_OF_ANNIHILATION: OracleId =
    OracleId::from_static("d2ea2605-0ca0-4782-851d-e706bd0114e4");

/// Undercity (CLB): the dungeon a player ventures into with the initiative
/// (rule 727.2), and no other way.
pub const UNDERCITY: OracleId = OracleId::from_static("36b61021-72f0-4c22-a41d-9b2f093d7ca8");

/// Rule 701.49d: the one dungeon with the quality "Undercity" (205.3p).
pub(crate) const UNDERCITY_ONLY: &[OracleId] = &[UNDERCITY];

/// Rule 309.2: the dungeon cards every player owns outside the game, to
/// choose from as they venture into the dungeon. Not [`UNDERCITY`]: "You
/// can't enter this dungeon unless you 'venture into Undercity.'"
pub const DUNGEONS: [OracleId; 3] = [
    DUNGEON_OF_THE_MAD_MAGE,
    LOST_MINE_OF_PHANDELVER,
    TOMB_OF_ANNIHILATION,
];

/// A room of a dungeon (rule 309.4): its name (309.4b) and the rooms its
/// arrows lead to, by index; none for the bottommost room.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct DungeonRoom {
    pub name: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub next: Vec<u32>,
}

impl CardDefinition {
    /// A dungeon card (rule 309.1), its rooms added with `.dungeon_room(..)`.
    pub fn dungeon(name: &str) -> CardDefinition {
        CardDefinition::base(None, name, None, vec![CardType::Dungeon])
    }
    /// The next room (rules 309.4, 309.4c): its name, its room ability
    /// ("when you move your venture marker into this room, [effect]", with
    /// its `text` as printed), and the rooms it leads to.
    pub fn dungeon_room(
        mut self,
        name: &str,
        targets: Vec<TargetSpec>,
        effect: Effect,
        next: &[u32],
        text: &str,
    ) -> CardDefinition {
        let index = self.rooms.len() as u32;
        self.rooms.push(DungeonRoom {
            name: name.to_string(),
            next: next.to_vec(),
        });
        self.with_ability(
            Ability::triggered(Trigger::room_entered(index), targets, effect).with_text(text),
        )
    }
}

impl EventFilter {
    /// "[who] complete(s) a dungeon" (rule 309.7).
    pub fn completed_dungeon(who: Who) -> Self {
        EventFilter::new(EventKind::DungeonCompleted).by(who)
    }
}

impl Trigger {
    /// Rule 309.4c: "when you move your venture marker into this room" for
    /// the room at this index of this dungeon.
    pub fn room_entered(room: u32) -> Trigger {
        Trigger::On(
            EventFilter::new(EventKind::RoomEntered)
                .object(ObjectFilter::in_zone(crate::target::FilterZone::Any).this())
                .with(EventPredicate::Room(room)),
        )
    }
    /// "Whenever [who] complete(s) a dungeon" (rule 309.7).
    pub fn completes_dungeon(who: Who) -> Trigger {
        Trigger::On(EventFilter::completed_dungeon(who))
    }
}

impl Effect {
    /// "Venture into the dungeon" (rule 701.49), for the controller.
    pub fn venture() -> Effect {
        Effect::Venture
    }
}

/// The dungeon card `player` owns in the command zone (rule 309.3: at most
/// one).
pub fn dungeon_of(s: &GameState, player: PlayerId) -> Option<ObjectId> {
    s.command.iter().copied().find(|id| {
        s.object(*id)
            .is_some_and(|o| o.owner == player && o.card.has_type(CardType::Dungeon))
    })
}

/// Rules 309.2 / 701.49a: the cards the game brings in as a player
/// ventures (`mechanics::brings_in` for `Effect::Venture`): the dungeons,
/// which the game's card table carries for any card that ventures.
pub(crate) fn brought_in_by_venture() -> &'static [OracleId] {
    static BROUGHT_IN: [OracleId; 3] = DUNGEONS;
    &BROUGHT_IN
}

/// Rule 701.49: `player` ventures into the dungeon, or (701.49d) into
/// Undercity, which matters only once they need a new dungeon. Returns the choice to
/// ask them, if one is needed (a dungeon, 309.2a; a room at a fork, 309.5a).
pub(crate) fn venture(
    s: &mut GameState,
    player: PlayerId,
    undercity: bool,
) -> Option<EffectChoice> {
    // "Can't venture into the dungeon more than once each turn".
    let limited = s
        .player_statics(player)
        .iter()
        .any(|st| matches!(st, StaticAbility::CantVentureMoreThanOnceEachTurn));
    if limited
        && s.history.this_turn.any(
            EventKind::RoomEntered,
            |e| matches!(e, GameEvent::RoomEntered { player: p, .. } if *p == player),
        )
    {
        s.log(msg!("log-cant-venture", player = s.player_arg(player)));
        return None;
    }
    let Some(dungeon) = dungeon_of(s, player) else {
        return new_dungeon(s, player, undercity);
    };
    let next = s.object(dungeon).map(|o| {
        o.card
            .rooms
            .get(o.venture_room.unwrap_or(0) as usize)
            .map(|r| r.next.clone())
            .unwrap_or_default()
    })?;
    match next.as_slice() {
        // Rules 309.5b / 701.49c: completed, then a new one.
        [] => {
            complete(s, dungeon);
            new_dungeon(s, player, undercity)
        }
        [only] => {
            enter_room(s, dungeon, *only);
            None
        }
        // Rule 309.5a: a fork.
        _ => Some(EffectChoice::ChooseRoom {
            dungeon,
            rooms: next,
        }),
    }
}

/// Rules 701.49a / 701.49d: a dungeon is brought in: Undercity, or one of
/// the player's choice.
fn new_dungeon(s: &mut GameState, player: PlayerId, undercity: bool) -> Option<EffectChoice> {
    if undercity {
        bring_in(s, player, &UNDERCITY);
        return None;
    }
    choose_dungeon(s, player)
}

/// Rule 309.2a: a dungeon to bring in, chosen (or the only one).
fn choose_dungeon(s: &mut GameState, player: PlayerId) -> Option<EffectChoice> {
    // Every dungeon is a choice: their definitions come from the game's
    // card table (a missing one refuses the action, `GameState::definition`).
    let mut options = vec![];
    for id in &DUNGEONS {
        if s.definition(id).is_some() {
            options.push(id.clone());
        }
    }
    if options.len() < DUNGEONS.len() {
        return None;
    }
    match options.as_slice() {
        [] => None,
        [only] => {
            bring_in(s, player, only);
            None
        }
        _ => Some(EffectChoice::ChooseDungeon { player, options }),
    }
}

/// Rules 309.2b / 309.4a: the dungeon goes to the command zone, the marker
/// on its topmost room.
pub(crate) fn bring_in(s: &mut GameState, player: PlayerId, dungeon: &OracleId) {
    let Some(card) = s.definition(dungeon) else {
        return;
    };
    let id = s.new_object(card, player, Zone::Command);
    s.command.push(id);
    enter_room(s, id, 0);
}

/// Rules 309.4c / 701.49b: the marker moves into `room`; its room ability
/// triggers.
pub(crate) fn enter_room(s: &mut GameState, dungeon: ObjectId, room: u32) {
    let Some(obj) = s.object_mut(dungeon) else {
        return;
    };
    obj.venture_room = Some(room);
    let player = obj.owner;
    let name = obj
        .card
        .rooms
        .get(room as usize)
        .map(|r| r.name.clone())
        .unwrap_or_default();
    s.log(msg!(
        "log-ventures-into-room",
        player = s.player_arg(player),
        room = Arg::CardText(name),
        card = s.name_arg(dungeon)
    ));
    crate::engine::triggers::fire(
        s,
        GameEvent::RoomEntered {
            player,
            dungeon,
            room,
        },
    );
}

/// Rule 309.7: the dungeon leaves the game and its owner has completed it.
fn complete(s: &mut GameState, dungeon: ObjectId) {
    let Some(obj) = s.object(dungeon) else {
        return;
    };
    let (player, oracle) = (obj.owner, obj.card.oracle_id.clone());
    s.log(msg!(
        "log-completes-dungeon",
        player = s.player_arg(player),
        card = s.name_arg(dungeon)
    ));
    s.command.retain(|c| *c != dungeon);
    s.objects.remove(&dungeon);
    if let Some(oracle) = oracle {
        s.player_mut(player).completed_dungeons.push(oracle.clone());
        crate::engine::triggers::fire(
            s,
            GameEvent::DungeonCompleted {
                player,
                dungeon: oracle,
            },
        );
    }
}

/// Rules 309.6 / 704.5t: a dungeon whose marker is on its bottommost room,
/// with none of its room abilities triggered and not yet left the stack, is
/// removed (completed). Returns whether one was.
pub(crate) fn state_based_action(s: &mut GameState) -> bool {
    let done: Vec<ObjectId> = s
        .command
        .iter()
        .copied()
        .filter(|id| {
            s.object(*id).is_some_and(|o| {
                o.card.has_type(CardType::Dungeon)
                    && o.venture_room.is_some_and(|r| {
                        o.card
                            .rooms
                            .get(r as usize)
                            .is_some_and(|room| room.next.is_empty())
                    })
            }) && !s.pending_triggers.iter().any(|t| t.source == *id)
                && !s.stack.iter().any(|e| e.source_object() == *id)
        })
        .collect();
    for id in &done {
        complete(s, *id);
    }
    !done.is_empty()
}

/// How many times `player` has completed `which` dungeon, or any (rule
/// 309.7).
pub(crate) fn completed(s: &GameState, player: PlayerId, which: Option<&OracleId>) -> usize {
    let done = &s.player(player).completed_dungeons;
    match which {
        Some(d) => done.iter().filter(|c| *c == d).count(),
        None => done.len(),
    }
}

/// The number of different dungeons `player` has completed.
pub(crate) fn distinct_completed(s: &GameState, player: PlayerId) -> usize {
    let mut seen: Vec<&OracleId> = vec![];
    for d in &s.player(player).completed_dungeons {
        if !seen.contains(&d) {
            seen.push(d);
        }
    }
    seen.len()
}
