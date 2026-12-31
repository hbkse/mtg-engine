//! Miracle (rule 702.94): "Miracle [cost]" means "You may reveal this card
//! from your hand as you draw it if it's the first card you've drawn this
//! turn. When you reveal this card this way, you may cast it by paying
//! [cost] rather than its mana cost."
//!
//! - The keyword is `Ability::Miracle(cost)`; a static ability may grant it
//!   to cards in a hand ("each instant and sorcery card in your hand has
//!   miracle {2}", layer 6).
//! - Rule 702.94a, the static part: as a card is drawn as its owner's first
//!   card of the turn while it has miracle (extension point
//!   `mechanics::drawn`, [`drawn`]), they're asked whether to reveal it
//!   (`Decision::Miracle`), the cost being the one it has then.
//! - The linked trigger (603.11, 607.2h): revealing it triggers "you may cast
//!   it by paying [cost] rather than its mana cost" ([`reveal`]), which
//!   resolves as `Effect::CastIfAble` with that cost: cast during the
//!   resolution (608.2g, so timing doesn't matter) with
//!   `AlternativeCost::Miracle` (an `OfferedCost`: `mechanics::offered_cost`,
//!   `mechanics::offered_cost_permission`), or not.
//!   The cost rides on the trigger, so it stays what it was as the card
//!   was revealed.
//! - Rule 702.94b: the card stays revealed until it leaves its owner's hand
//!   or the trigger leaves the stack (`RevealEnds::SpellLeavesStack` with
//!   the trigger's stack id, fixed as it triggers).

use crate::ability::{Ability, KeywordCost};
use crate::action::AlternativeCost;
use crate::card::{CardDefinition, DoubleFacedKind};
use crate::effect::{Effect, Objects, PlayerRef};
use crate::engine::ask::{Shown, ask, yes_or_no};
use crate::i18n::msg;
use crate::ids::{ObjectId, PlayerId};
use crate::mana::ManaCost;
use crate::state::{Decision, GameState, GameStatus, PendingTrigger};
use crate::target::Target;
use crate::zone::Zone;

impl Ability {
    /// Miracle [cost] (rule 702.94a).
    pub fn miracle(cost: &str) -> Ability {
        Ability::Miracle(KeywordCost::Mana(
            ManaCost::parse(cost).expect("bad miracle cost"),
        ))
    }
}

/// The costs of the miracle abilities among `abilities`.
fn miracle_costs(abilities: &[Ability]) -> Vec<KeywordCost> {
    abilities
        .iter()
        .filter_map(|a| match a {
            Ability::Miracle(cost) => Some(cost.clone()),
            _ => None,
        })
        .collect()
}

/// What `card` may be cast for with this miracle cost: one derived from its
/// mana cost is each half's or face's own, by which is cast (709.3a,
/// 712.11b); none where it can't be paid (118.6).
pub(crate) fn costs_by_face(s: &GameState, card: ObjectId, cost: &KeywordCost) -> Vec<ManaCost> {
    if let KeywordCost::Mana(cost) = cost {
        return vec![cost.clone()];
    }
    let Some(o) = s.object(card) else {
        return vec![];
    };
    let front: &CardDefinition = &o.card;
    let mut faces = match &front.split {
        Some(split) => vec![&split.left, &split.right],
        None => vec![front],
    };
    faces.extend(front.inset_spell.as_deref());
    if let Some(double) = &front.double_faced
        && double.kind == DoubleFacedKind::Modal
    {
        faces.push(&double.other_face);
    }
    faces.into_iter().filter_map(|f| cost.for_card(f)).collect()
}

/// The costs a card may be cast for, by half or face, in words: "{3}", or
/// "{3} or {W}".
pub(crate) fn in_words(costs: &[ManaCost]) -> String {
    let costs: Vec<String> = costs.iter().map(ToString::to_string).collect();
    crate::queries::describe::or_list(&costs)
}

/// Rule 702.94a: `player` just drew `card`; if it's the first card they've
/// drawn this turn and it has miracle, they may reveal it as they draw it.
/// Opening hands aren't drawn during a turn (103.5), so they don't count.
pub(crate) fn drawn(s: &mut GameState, player: PlayerId, card: ObjectId) {
    if s.status != GameStatus::InProgress || s.cards_drawn_this_turn(player) != 1 {
        return;
    }
    if s.object(card).map(|o| o.zone) != Some(Zone::Hand(player)) {
        return;
    }
    // Rules 113.2c / 702.94a: each miracle ability it has lets them reveal
    // it, and triggers when they do.
    for cost in miracle_costs(&s.ability_list(card)) {
        may_reveal(s, player, card, cost);
    }
}

/// Rule 702.94a: `player` may reveal `card`, just drawn, for one of its
/// miracle abilities.
fn may_reveal(s: &mut GameState, player: PlayerId, card: ObjectId, cost: KeywordCost) {
    // Rule 118.6: with a cost that can't be paid there's nothing to cast it
    // for, so revealing it would do nothing.
    let mut costs = costs_by_face(s, card, &cost).into_iter();
    let Some(first) = costs.next() else {
        return;
    };
    let question = Decision::Miracle {
        player,
        card,
        cost: first,
        other_cost: costs.next(),
    };
    let name = s.name_of(card);
    match ask(s, question, Shown::Now, |_, answer| yes_or_no(answer)) {
        Some(true) => reveal(s, player, card, name, cost),
        Some(false) => s.log(msg!(
            "log-miracle-declined",
            player = s.player_arg(player),
            card = s.name_arg(card)
        )),
        None => {}
    }
}

/// Reveals `card` (called `name`), and its miracle ability triggers (rule
/// 702.94a; 603.11: the trigger is linked to the static ability that
/// revealed it).
fn reveal(s: &mut GameState, player: PlayerId, card: ObjectId, name: String, cost: KeywordCost) {
    let costs = costs_by_face(s, card, &cost);
    let words = in_words(&costs);
    s.log(msg!(
        "log-miracle-reveal",
        player = s.player_arg(player),
        card = crate::mechanics::face_down::name_arg(&name),
        cost = &words
    ));
    // Rule 702.94b: revealed until it leaves the hand (a new object, 400.7)
    // or its miracle trigger leaves the stack (by the id fixed for it now).
    let trigger = s.new_stack_ability_id();
    crate::visibility::show(
        s,
        &[card],
        None,
        crate::visibility::RevealEnds::SpellLeavesStack(trigger),
    );
    s.pending_triggers.push(PendingTrigger {
        doubled_by: vec![],
        source_found: None,
        granted_by: None,
        target_chooser: None,
        source_transformations: None,
        controller: player,
        source: card,
        source_name: name,
        targets: vec![],
        effect: Effect::CastIfAble {
less: 0,
            what: Objects::This,
            player: PlayerRef::Controller,
            free: false,
            optional: true,
            exiled_instead_of_graveyard: false,
            cost: Some(crate::effect::OfferedCost {
                by_face: Some(cost).filter(|c| !matches!(c, KeywordCost::Mana(_))),
                ..crate::effect::OfferedCost::keyword(
                    AlternativeCost::Miracle,
                    costs.into_iter().next().unwrap_or_default(),
                )
            }),
            any_mana: false,
            transformed: false,
            face_down: false,
            spell_max_mana_value: None,
            spells: None,
        },
        triggering: Some(Target::Object(card)),
        triggering_player: None,
        triggering_related: None,
        triggering_targets: None,
        event_amount: 0,
        event_excess: 0,
        event_mana: vec![],
        votes: vec![],
        event_counters: vec![],
        preset_targets: vec![],
        outer_roles: Default::default(),
        ability_index: None,
        ability_identity: None,
        created_by: None,
        text: Some(format!(
            "When you reveal this card this way, you may cast it by paying {words} rather than its mana cost."
        )),
        modes: vec![],
        modes_once: false,
        modes_choose: 0,
        modes_up_to: false,
        modes_min: 0,
        modes_once_each_turn: false,
        modes_at_random: false,
        modes_choose_amount: None,
        modes_chosen: vec![],
        batch: None,
        x: 0,
        group: None,
        group_objects: vec![],
        ability_id: Some(trigger),
        backup: false,
    });
}

// Casting it for that cost as the trigger resolves is an alternative cost
// a resolving effect offers (rule 118.9): `mechanics::offered_cost`.
