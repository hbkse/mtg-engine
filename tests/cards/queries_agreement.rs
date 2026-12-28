//! Agreement between the client queries and `apply`, over every
//! implemented card. Each card is put in two sandboxes (a rich one with
//! mana of every color floating, and a lean one with a few lands), in hand
//! and on the battlefield, and for each the test checks:
//!
//! - **What the queries say is possible, `apply` accepts.** The cast
//!   `queries::cast_action` found and the activation
//!   `queries::activation_action` found are accepted; and a client that
//!   builds the action from the queries alone (`cast_info` or `abilities`
//!   for the costs, `target_options` for the targets, taking the first
//!   choices, in the same mode and with the same X) and asks
//!   `auto_payment` for the mana gets an action `apply` accepts.
//! - **Outside the game.** In P0's sideboard with an effect letting P0
//!   play cards from outside the game (rules 400.11b, 601.3), the same
//!   checks through the queries' outside-the-game forms
//!   (`cast_action_from_outside`, `cast_info_from_outside`,
//!   `TargetQuery::spell_from_outside`, `playable_lands`' `outside`), the
//!   actions naming the card `CardToPlay::outside(0)`.
//! - **Other zones, granted abilities.** In P0's exile with an effect
//!   letting P0 cast it there (rule 601.3, Norin's "you may play that
//!   card from exile this turn"), and in hand with a permanent granting
//!   foretell to the cards in P0's hand and convoke, improvise and delve to
//!   the spells P0 casts (rules 613.1f, 610.5), the same checks.
//! - **Every way `apply` accepts is offered.** A cast `apply` accepts for
//!   an alternative cost (rule 118.9: the simplest cast for each, with mana
//!   floating) is offered by `cast_info` (`flashback`, `alternative` or a
//!   `keyword_costs` entry); foretelling the card (702.143a) `apply`
//!   accepts is offered by `cast_info`'s `foretell`, and one it offers is
//!   refused at most for its cost; and when `can_cast` says no, a client
//!   cast naming the first creatures, artifacts or cards `cast_info`
//!   offers for convoke, improvise or delve (702.51a, 702.126a, 702.66a)
//!   is refused too.
//! - **Lands.** `playable_lands` lists the card exactly when `apply`
//!   accepts playing it as a land, by each face (a modal double-faced
//!   card's back face, rule 712.9), and every land it lists is accepted.
//! - **What the queries say is impossible, `apply` refuses.** When
//!   `can_cast` / `can_activate` say no, the simplest action (the first
//!   legal targets of the engine's own specs, no optional cost, mana from
//!   the pool or the lands) is refused, and so is the client's.
//! - **The words change nothing else.** `cast_info` and `abilities` give the
//!   same `without_words`, but for the words.
//! - **Every word is from the catalog.** With the catalog's messages marked,
//!   `board_view`, `effects_view` and `stack_view` give only whole
//!   messages and cards' own words, for the sandboxes, with the cast spell
//!   or activated ability on the stack, and once it has resolved.
//!
//! A disagreement fails the test with the card and what disagreed.

use crate::common::*;
use crate::queries_common::check_without_words;

use mtg_engine::cards::ids::*;

use mtg_engine::queries::{
    self, AbilityKind, CastInfo, CostChoice, CostChoiceKind, TargetOptions, TargetQuery,
};

use mtg_engine::*;

use std::panic::{AssertUnwindSafe, catch_unwind};

/// Where the card under test is, and whose turn it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Place {
    /// In P0's hand in P0's main phase.
    Hand,
    /// In P0's hand, P0 holding priority in P1's main phase.
    HandOnTheirTurn,
    /// In P0's graveyard in P0's main phase.
    Graveyard,
    /// On P0's battlefield in P0's main phase, not summoning sick.
    Battlefield,
    /// In P0's sideboard (the first card), in P0's main phase, with a
    /// permanent letting P0 play cards they own from outside the game
    /// (rules 400.11b, 601.3).
    Outside,
    /// In P0's exile in P0's main phase, P0 allowed to play it from there
    /// this turn (a play permission, rule 601.3).
    Exile,
    /// In P0's hand in P0's main phase, with `granting_permanent` on P0's
    /// battlefield (rules 613.1f, 610.5).
    HandGranted,
}

/// "Each nonland card in your hand without foretell has foretell. Its
/// foretell cost is equal to its mana cost reduced by {2}" (Dream
/// Devourer's), and "spells you cast have convoke, improvise and delve":
/// the permanent `Place::HandGranted` plays under.
fn granting_permanent() -> CardDefinition {
    let spells_have = |ability: Ability| {
        Ability::Static(StaticAbility::SpellsYouCastHave {
            spells: ObjectFilter::spell(),
            ability: Box::new(ability),
        })
    };
    CardDefinition::artifact(OracleId::new("test-granting"), "Granting Idol", "{0}")
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::card_in_hand()
                .you_own()
                .not_type(CardType::Land)
                .with_keyword_ability(KeywordAbility::Foretell, false),
            ability: Box::new(Ability::Foretell(
                mtg_engine::ability::KeywordCost::ItsManaCostLess(2),
            )),
        }))
        .with_ability(spells_have(Ability::Keyword(Keyword::Convoke)))
        .with_ability(spells_have(Ability::Keyword(Keyword::Improvise)))
        .with_ability(spells_have(Ability::Keyword(Keyword::Delve)))
}

/// Rule 601.3: P0 may play `card` from where it is this turn (Norin's
/// "you may play that card from exile this turn").
fn play_permission(s: &mut GameState, card: ObjectId) {
    s.play_permissions.push(mtg_engine::state::PlayPermission {
        player: P0,
        card,
        until: mtg_engine::effect::PlayUntil::EndOfTurn,
        granted_on_turn: s.turn.number,
        granted_by: None,
        free: false,
        cast_only: false,
        any_mana: false,
        any_color: false,
        colorless_as_any_color: false,
        extra_generic: 0,
        extra_mana: None,
        extra_generic_unless_targets: None,
        lands_enter_tapped: false,
        permanents_enter_tapped: false,
        exiled_instead_of_graveyard: false,
        life_for_mana_value: false,
        waterbend_for_mana_value: false,
        condition: None,
        group: None,
        group_plays: 1,
        spell_max_mana_value: None,
        library_bottom_instead_of_graveyard: false,
        spells: None,
        source: None,
        generic_reduction: 0,
        one_of_each_type: vec![],
        while_resolving: false,
    });
}

/// "You may play cards you own from outside the game" (rules 400.11b,
/// 601.3): the permission `Place::Outside` plays under.
fn outside_permission() -> CardDefinition {
    CardDefinition::artifact(
        OracleId::new("test-outside-permission"),
        "Outside Door",
        "{0}",
    )
    .with_ability(Ability::Static(StaticAbility::may_play(
        ObjectFilter::card_outside_the_game(),
    )))
}

/// The sandbox: the card at `place`, something to target in every zone;
/// `rich` with eight mana of each type floating, else only lands.
fn sandbox(card: &OracleId, place: Place, rich: bool) -> GameState {
    let on_battlefield = place == Place::Battlefield;
    let mut sc = Scenario::new()
        .battlefield(
            P0,
            &[
                BEAR_CUB, SIEGE_WURM, FOREST, ISLAND, MOUNTAIN, PLAINS, SWAMP,
            ],
        )
        .battlefield(P1, &[BEAR_CUB, SIEGE_WURM, PLAINS, SWAMP])
        .hand(P0, &[FOREST, BEAR_CUB])
        .hand(P1, &[MOUNTAIN, BEAR_CUB])
        .graveyard(P0, &[BEAR_CUB, BURST_LIGHTNING, FOREST])
        .graveyard(P1, &[BEAR_CUB, BURST_LIGHTNING, PLAINS])
        .library(P0, &[FOREST; 12])
        .library(P1, &[PLAINS; 12]);
    if rich {
        for mana in [
            ManaType::White,
            ManaType::Blue,
            ManaType::Black,
            ManaType::Red,
            ManaType::Green,
            ManaType::Colorless,
        ] {
            sc = sc.mana(P0, mana, 8);
        }
    }
    sc = if on_battlefield {
        let sc = sc.battlefield(P0, std::slice::from_ref(card));
        // Rule 709.5: a Room's halves have their abilities only unlocked.
        if mtg_engine::cards::card(card).is_some_and(|c| c.is_room()) {
            sc.unlocked(P0, card, &SplitHalf::BOTH)
        } else {
            sc
        }
    } else if place == Place::Graveyard {
        sc.graveyard(P0, std::slice::from_ref(card))
    } else if place == Place::Outside {
        sc.sideboard(P0, std::slice::from_ref(card))
            .permanent(P0, outside_permission())
    } else if place == Place::Exile {
        sc.exile(P0, std::slice::from_ref(card))
    } else if place == Place::HandGranted {
        sc.hand(P0, std::slice::from_ref(card))
            .permanent(P0, granting_permanent())
    } else {
        sc.hand(P0, std::slice::from_ref(card))
    };
    if place == Place::HandOnTheirTurn {
        sc = sc.active_player(P1);
    }
    let mut s = sc.build();
    if place == Place::Exile
        && let Some(id) = find_in_exile(&s, card)
    {
        play_permission(&mut s, id);
    }
    if place == Place::HandOnTheirTurn {
        // P1 passes with an empty stack: P0 holds priority.
        s = act(&s, GameAction::pass(P1));
    }
    if on_battlefield && let Some(id) = s.find_on_battlefield(P0, card) {
        // Summoning sickness shouldn't hide {T} abilities from the test.
        let turn = s.turn.number;
        if let Some(o) = s.objects.get_mut(&id) {
            o.zone_entered_turn = turn.saturating_sub(1);
        }
    }
    s
}

/// The card in exile with this oracle id.
fn find_in_exile(s: &GameState, card: &OracleId) -> Option<ObjectId> {
    s.exile
        .iter()
        .copied()
        .find(|id| s.object(*id).and_then(|o| o.card.oracle_id.as_ref()) == Some(card))
}

fn accepted(s: &GameState, action: &GameAction) -> Result<GameState, String> {
    let try_it = || apply(s, action.clone(), &ApplyFlags::NONE);
    let (tried, taken) = queries::mana_taken(try_it);
    let next = tried.map_err(|e| {
        // A refusal says why in words a player reads.
        let message = e.to_string();
        assert_readable("refusal", &message);
        assert_refusal_from_catalog("refusal", &e);
        message
    })?;
    // A decision the action leads to is worded in whole messages.
    assert_prompt_from_catalog(&format!("after {action:?}"), &next);
    if let Some(paid) = taken.paid {
        assert_within_reach(s, action, paid.least);
    }
    Ok(next)
}

/// What `apply` accepted for `paid` mana isn't said to take more or to be
/// impossible: by `queries::Reach`, and by what a cast that names no targets
/// yet tells of its cost (`queries::mana_taken`).
fn assert_within_reach(s: &GameState, action: &GameAction, paid: u32) {
    let reach = queries::Reach::new(s, P0);
    let least = match action {
        GameAction::CastSpell {
            card: CardToPlay::Object(card),
            ..
        } => reach.casting(*card),
        // (Not of a mana ability, which it says nothing of.)
        GameAction::ActivateAbility {
            source, ability, ..
        } => {
            let abilities = queries::abilities(s, *source, None);
            let this = abilities.iter().find(|info| info.index == *ability);
            if this.is_none_or(|info| info.mana_ability) {
                return;
            }
            reach.activating(*source)
        }
        _ => return,
    };
    assert!(
        !least.is_beyond(Some(paid)),
        "accepted for {paid} mana, said to take {least:?}: {action:?}"
    );
    let mut untargeted = action.clone();
    if let GameAction::CastSpell { targets, .. } = &mut untargeted {
        targets.clear();
        let try_it = || apply(s, untargeted, &ApplyFlags::NONE);
        if let (
            _,
            queries::ManaTaken {
                casting: Some(cost),
                ..
            },
        ) = queries::mana_taken(try_it)
            && !cost.by_targets
        {
            assert!(
                cost.mana <= paid + cost.payable_with_life as u32,
                "accepted for {paid} mana, said to cost {cost:?}: {action:?}"
            );
        }
    }
}

/// The text the queries give a client about `card` reads as words
/// (`common::unreadable`): `cast_info`, `abilities` and `target_options`
/// for it in hand and on the battlefield, its `card_summary`, and the
/// board's `board_view`.
fn check_text(card: &OracleId, name: &str, out: &mut Vec<String>) {
    let mut unmarked = vec![];
    let mut check = |what: String, value: serde_json::Value| {
        if let Err(e) = catch_unwind(AssertUnwindSafe(|| assert_json_readable(&what, &value))) {
            let msg = e.downcast_ref::<String>().cloned().unwrap_or_default();
            out.push(format!("{name}: {msg}"));
        }
    };
    fn json<T: serde::Serialize>(v: &T) -> serde_json::Value {
        serde_json::to_value(v).expect("a query's answer serializes")
    }
    if let Some(def) = mtg_engine::cards::card(card) {
        check("card_summary".into(), json(&queries::card_summary(&def)));
    }
    // Rule 713.1b: a meld pair's combined back face is only ever a melded
    // permanent (when both its cards are implemented).
    let places = match mtg_engine::cards::card(card).filter(|c| c.is_meld_back_face()) {
        Some(back) if mtg_engine::mechanics::meld::melded_permanent(&back).is_some() => {
            vec![Place::Battlefield]
        }
        Some(_) => vec![],
        None => vec![Place::Hand, Place::Battlefield],
    };
    let mut views_words = vec![];
    for place in places {
        let s = sandbox(card, place, true);
        let id = match place {
            Place::Battlefield => s.find_on_battlefield(P0, card),
            _ => s.find_in_hand(P0, card),
        };
        let Some(id) = id else { continue };
        if let Ok(info) = queries::cast_info(&s, id, false) {
            check(format!("cast_info ({place:?})"), json(&info));
        }
        if let Ok(options) = queries::target_options(&s, P0, &TargetQuery::spell(id)) {
            check(format!("spell target_options ({place:?})"), json(&options));
        }
        let abilities = queries::abilities(&s, id, None);
        check(format!("abilities ({place:?})"), json(&abilities));
        for info in &abilities {
            if let Ok(options) =
                queries::target_options(&s, P0, &TargetQuery::ability(id, info.index))
            {
                check(
                    format!("ability {} target_options ({place:?})", info.index),
                    json(&options),
                );
            }
        }
        check(
            format!("board_view ({place:?})"),
            json(&queries::board_view(&s)),
        );
        check_words(&s, &format!("{name} ({place:?})"), &mut views_words);
        // The same answers with the catalog's messages marked: each string a client
        // shows is one whole message or piece of card text.
        mtg_engine::i18n::marking_words(|| {
            let mut check = |what: String, value: serde_json::Value| {
                for failure in json_not_from_catalog(&what, &value) {
                    unmarked.push(format!("{name}: {failure}"));
                }
            };
            if let Ok(info) = queries::cast_info(&s, id, false) {
                check(format!("cast_info ({place:?})"), json(&info));
            }
            if let Ok(options) = queries::target_options(&s, P0, &TargetQuery::spell(id)) {
                check(format!("spell target_options ({place:?})"), json(&options));
            }
            let abilities = queries::abilities(&s, id, None);
            check(format!("abilities ({place:?})"), json(&abilities));
            for info in &abilities {
                if let Ok(options) =
                    queries::target_options(&s, P0, &TargetQuery::ability(id, info.index))
                {
                    check(
                        format!("ability {} target_options ({place:?})", info.index),
                        json(&options),
                    );
                }
            }
        });
    }
    out.extend(unmarked);
    out.extend(views_words);
}

/// How many legal choices per target the client tries.
const CHOICES_TRIED: usize = 3;

/// The targets a client picks, spec by spec in order (rule 601.2c), with
/// `pick[i]` saying which of spec `i`'s free choices: `options_for` gives
/// the specs' options given the targets chosen so far (a spec described by
/// an earlier target lists its options given it). For each "target" a
/// legal choice no earlier spec of the same word took (rule 115.3), a
/// divided total all on it (601.2d), "exactly N" the first N, and nothing
/// for an optional one; `None` when a required one has no such choice.
fn client_targets(
    options_for: &mut dyn FnMut(&[Target]) -> Option<Vec<TargetOptions>>,
    pick: &[usize],
) -> Option<Vec<Target>> {
    let mut out: Vec<Target> = vec![];
    let mut taken: Vec<(usize, Target)> = vec![];
    let mut options = options_for(&[])?;
    for (i, &k) in pick.iter().enumerate() {
        // Asked again with the targets chosen so far only for a spec
        // described by an earlier one.
        if options.get(i)?.depends_on_earlier {
            options = options_for(&out)?;
        }
        let o = options.get(i)?;
        let free: Vec<Target> = o
            .legal
            .iter()
            .copied()
            .filter(|t| !taken.contains(&(o.word, *t)))
            .collect();
        let exactly = if o.any_number && o.exact {
            o.max_count
        } else {
            None
        };
        if let Some(n) = exactly.filter(|n| *n > 0) {
            if free.len() < n as usize + k {
                return None;
            }
            // A total divided among exactly N gives each at least 1 (601.2d):
            // the first one takes what the others leave.
            let units = o.divide_total.map(|total| total.checked_sub(n - 1));
            let mut first = match units {
                Some(None) => return None,
                Some(Some(units)) => units,
                None => 1,
            };
            for t in &free[k..k + n as usize] {
                taken.push((o.word, *t));
                out.extend(std::iter::repeat_n(*t, first as usize));
                first = 1;
            }
            continue;
        }
        let divided = o.divide_total.filter(|n| *n > 0);
        if divided.is_none() && (o.optional || o.any_number) {
            if k > 0 {
                return None;
            }
            out.push(Target::Unchosen);
            continue;
        }
        // "Divided among any number of targets" may also take none (rules
        // 107.1c, 115.6): the client's choice after every legal one.
        let t = match free.get(k) {
            Some(t) => *t,
            None if divided.is_some() && o.optional && k == free.len() => {
                out.push(Target::Unchosen);
                continue;
            }
            None => return None,
        };
        taken.push((o.word, t));
        match divided {
            Some(n) => out.extend(std::iter::repeat_n(t, n as usize)),
            None => out.push(t),
        }
    }
    while out.last() == Some(&Target::Unchosen) {
        out.pop();
    }
    Some(out)
}

/// Every choice of targets the client tries, the first choices first (an
/// odometer over each spec's first `CHOICES_TRIED`): targets bound to each
/// other ("controlled by the same player") aren't always the first ones.
/// `options_for` answers `target_options` given the targets chosen so far
/// (asked once per distinct prefix).
fn client_target_choices(
    options_for: impl Fn(&[Target]) -> Option<Vec<TargetOptions>>,
) -> Vec<Vec<Target>> {
    let mut asked: Vec<(Vec<Target>, Option<Vec<TargetOptions>>)> = vec![];
    let mut cached = |chosen: &[Target]| {
        if let Some((_, o)) = asked.iter().find(|(c, _)| c == chosen) {
            return o.clone();
        }
        let o = options_for(chosen);
        asked.push((chosen.to_vec(), o.clone()));
        o
    };
    let Some(specs) = cached(&[]).map(|o| o.len()) else {
        return vec![];
    };
    let mut out = vec![];
    let mut pick = vec![0; specs];
    loop {
        if let Some(t) = client_targets(&mut cached, &pick)
            && !out.contains(&t)
        {
            out.push(t);
        }
        let mut j = 0;
        while j < pick.len() {
            pick[j] += 1;
            if pick[j] < CHOICES_TRIED {
                break;
            }
            pick[j] = 0;
            j += 1;
        }
        if j == pick.len() {
            return out;
        }
    }
}

/// What a client pays for the cost `choices` with their first candidates
/// (each cost a different object, rule 118.3); optional ones and "or pay"
/// ones with nothing to name are left to mana. `None` when one can't be
/// paid that way. `x`: the X the client announces; a cost naming X listed
/// without it (`cast_info`) gives each candidate the X it pays for
/// (`x_values`), and the client names only those for its X (rule 107.3a).
fn client_costs(s: &GameState, choices: &[CostChoice], x: u32) -> Option<Vec<AdditionalCost>> {
    let mut out: Vec<AdditionalCost> = vec![];
    let mut used: Vec<ObjectId> = vec![];
    for c in choices {
        let free: Vec<ObjectId> = c
            .candidates
            .iter()
            .enumerate()
            .filter(|(i, o)| !used.contains(o) && c.x_values.get(*i).is_none_or(|v| *v == x))
            .map(|(_, o)| *o)
            .collect();
        let first =
            |n: usize| -> Option<Vec<ObjectId>> { (free.len() >= n).then(|| free[..n].to_vec()) };
        use CostChoiceKind as K;
        let picked: Vec<AdditionalCost> = match c.kind {
            K::Sacrifice => vec![AdditionalCost::Sacrifice(*free.first()?)],
            K::Discard => first(c.count)?
                .into_iter()
                .map(AdditionalCost::Discard)
                .collect(),
            K::Exile => vec![AdditionalCost::Exile(*free.first()?)],
            // Rule 107.3a: as many as the count (none for "reveal X" with X 0).
            K::Reveal => first(c.count)?
                .into_iter()
                .map(AdditionalCost::Reveal)
                .collect(),
            K::Return => first(c.count)?
                .into_iter()
                .map(AdditionalCost::Return)
                .collect(),
            K::Unattach => vec![AdditionalCost::Unattach(*free.first()?)],
            K::PutIntoGraveyard => first(c.count)?
                .into_iter()
                .map(AdditionalCost::PutIntoGraveyard)
                .collect(),
            K::Choose => vec![AdditionalCost::Choose(*free.first()?)],
            K::Blight => vec![AdditionalCost::Blight(*free.first()?)],
            K::Tap => vec![AdditionalCost::Tap(first(c.count)?)],
            K::Untap => vec![AdditionalCost::Untap(first(c.count)?)],
            // Every free candidate, as `first_payment` does (the most
            // reduction).
            K::TapAny => vec![AdditionalCost::Tap(free.clone())],
            K::TapOrPay => free
                .first()
                .map(|o| vec![AdditionalCost::Tap(vec![*o])])
                .unwrap_or_default(),
            // Rule 118.8: the first option the client can pay.
            K::OneOf => {
                let (i, rest) = c.options.iter().enumerate().find_map(|(i, option)| {
                    let mut choices = option.choices.clone();
                    for choice in &mut choices {
                        // Each candidate with its X, if listed with one.
                        let kept: Vec<usize> = (0..choice.candidates.len())
                            .filter(|i| !used.contains(&choice.candidates[*i]))
                            .collect();
                        if !choice.x_values.is_empty() {
                            choice.x_values = kept.iter().map(|i| choice.x_values[*i]).collect();
                        }
                        choice.candidates = kept.iter().map(|i| choice.candidates[*i]).collect();
                    }
                    client_costs(s, &choices, x).map(|rest| (i, rest))
                })?;
                let mut picked = vec![AdditionalCost::OneOf(i)];
                picked.extend(rest);
                picked
            }
            K::Behold => first(c.count)?
                .into_iter()
                .map(AdditionalCost::Behold)
                .collect(),
            K::SacrificeAny => first(c.count)?
                .into_iter()
                .map(AdditionalCost::Sacrifice)
                .collect(),
            // Rule 107.3a: X cards, X as announced.
            K::ExileX => first(x as usize)?
                .into_iter()
                .map(AdditionalCost::Exile)
                .collect(),
            K::ExileAny => first(c.count)?
                .into_iter()
                .map(AdditionalCost::Exile)
                .collect(),
            K::SacrificeOrPay => free
                .first()
                .map(|o| vec![AdditionalCost::Sacrifice(*o)])
                .unwrap_or_default(),
            K::BeholdOrPay => free
                .first()
                .map(|o| vec![AdditionalCost::Behold(*o)])
                .unwrap_or_default(),
            K::DiscardOrPay => free
                .first()
                .map(|o| vec![AdditionalCost::Discard(*o)])
                .unwrap_or_default(),
            K::DiscardOrLife => free
                .first()
                .map(|o| vec![AdditionalCost::Discard(*o)])
                .unwrap_or(vec![AdditionalCost::PayLife]),
            K::BlightOrPay => free
                .first()
                .map(|o| vec![AdditionalCost::Blight(*o)])
                .unwrap_or_default(),
            K::ExileOrPay => first(c.count)
                .map(|v| v.into_iter().map(AdditionalCost::Exile).collect())
                .unwrap_or_default(),
            // Rule 702.119a: the first creature that can be sacrificed.
            K::Emerge => vec![AdditionalCost::Emerge(*free.first()?)],
            K::SacrificeOrDiscard => {
                let o = *free.first()?;
                if c.discard.contains(&o) {
                    vec![AdditionalCost::Discard(o)]
                } else {
                    vec![AdditionalCost::Sacrifice(o)]
                }
            }
            // Rule 701.59a: the first free candidates whose mana values
            // (`values`) reach N (`mana_value`; all of them when N comes
            // from the targets).
            K::CollectEvidence => {
                let mut named = vec![];
                let mut total = 0;
                for (o, v) in c.candidates.iter().zip(&c.values) {
                    if c.mana_value.is_some_and(|n| total >= n as i32) {
                        break;
                    }
                    if !used.contains(o) {
                        named.push(*o);
                        total += *v;
                    }
                }
                if c.mana_value.is_some_and(|n| total < n as i32) {
                    return None;
                }
                vec![AdditionalCost::CollectEvidence(named)]
            }
            K::Forage => match free.iter().find(|o| !c.exile.contains(o)) {
                Some(food) => vec![AdditionalCost::Sacrifice(*food)],
                None => {
                    let cards: Vec<ObjectId> = c
                        .exile
                        .iter()
                        .copied()
                        .filter(|o| !used.contains(o))
                        .collect();
                    if cards.len() >= c.count {
                        cards[..c.count]
                            .iter()
                            .map(|o| AdditionalCost::Exile(*o))
                            .collect()
                    } else if c.mana.is_some() {
                        vec![]
                    } else {
                        return None;
                    }
                }
            },
            // Rule 701.67a: permanents that make no mana help pay.
            K::Waterbend => {
                let sources: Vec<ObjectId> = queries::mana_sources(s, P0)
                    .into_iter()
                    .map(|m| m.object)
                    .collect();
                let helpers: Vec<ObjectId> = free
                    .iter()
                    .copied()
                    .filter(|o| !sources.contains(o))
                    .take(c.count)
                    .collect();
                if helpers.is_empty() {
                    vec![]
                } else {
                    vec![AdditionalCost::Waterbend(helpers)]
                }
            }
            K::RemoveCounters => {
                let mut left = c.count as u32;
                let mut named = vec![];
                // From one object: the first listed.
                let first = c.counters.first().map(|(id, ..)| *id);
                for (id, kind, n) in &c.counters {
                    if c.one_object && Some(*id) != first {
                        break;
                    }
                    let take = left.min(*n);
                    if take > 0 {
                        named.push((*id, kind.clone(), take));
                        left -= take;
                    }
                }
                if left > 0 {
                    return None;
                }
                vec![AdditionalCost::RemoveCountersOfKind(named)]
            }
            K::Crew => vec![AdditionalCost::Tap(free.clone())],
            // A creature type: the first one of the player's own creatures.
            K::CreatureType => {
                let named = s
                    .permanents_controlled_by(P0)
                    .into_iter()
                    .filter_map(|o| s.characteristics(o))
                    .flat_map(|c| c.subtypes)
                    .find(|t| mtg_engine::subtypes::creature_type_named(t).is_some())?;
                vec![AdditionalCost::CreatureType(named)]
            }
            // X = 0: nothing to tap, discard or remove; the rest are
            // optional ways to pay.
            K::TapX
            | K::DiscardX
            | K::SacrificeX
            | K::ReturnX
            | K::RemoveCountersX
            | K::Convoke
            | K::Delve
            | K::TapForMana
            | K::Casualty
            | K::Improvise
            | K::Teamwork
            | K::Conspire
            | K::Offering
            | K::Harmonize => vec![],
        };
        for p in &picked {
            match p {
                AdditionalCost::Sacrifice(o)
                | AdditionalCost::Emerge(o)
                | AdditionalCost::Discard(o)
                | AdditionalCost::Exile(o)
                | AdditionalCost::Reveal(o)
                | AdditionalCost::Return(o)
                | AdditionalCost::Choose(o)
                | AdditionalCost::Behold(o)
                | AdditionalCost::Blight(o) => used.push(*o),
                AdditionalCost::Tap(os)
                | AdditionalCost::Untap(os)
                | AdditionalCost::CollectEvidence(os) => used.extend(os.iter().copied()),
                _ => {}
            }
        }
        out.extend(picked);
    }
    Some(out)
}

/// How a cast was made: what the client chooses before targets and costs.
#[derive(Clone, Debug, Default)]
struct CastWay {
    mode: Option<usize>,
    modes: Vec<usize>,
    x: u32,
    half: Option<SplitHalf>,
    adventure: bool,
    prototyped: bool,
    /// Paying part of the cost with the first `n` candidates `cast_info`
    /// offers for each of convoke, improvise and delve listed (rules
    /// 702.51a, 702.126a, 702.66a: a spell with several of them may pay
    /// with each in the same cast); empty for mana alone.
    tap_to_pay: Vec<(CostChoiceKind, usize)>,
}

/// The ways of paying with objects the client tries: each of convoke,
/// improvise and delve, with 1 to `TAP_TO_PAY_TRIED` objects. `client` casts
/// paying one way; the first `Ok` it gives, if any. A kind with nothing to
/// pay with, or no more objects to name than one fewer named
/// (`NOTHING_MORE_TO_PAY_WITH`), is the same cast with more: the rest of
/// that kind is skipped.
fn first_tap_to_pay_way<T>(
    mut client: impl FnMut((CostChoiceKind, usize)) -> Result<T, String>,
) -> Option<T> {
    for kind in [
        CostChoiceKind::Convoke,
        CostChoiceKind::Improvise,
        CostChoiceKind::Delve,
    ] {
        for n in 1..=TAP_TO_PAY_TRIED {
            match client((kind, n)) {
                Ok(t) => return Some(t),
                Err(e) if e == NOTHING_TO_PAY_WITH || e == NOTHING_MORE_TO_PAY_WITH => break,
                Err(_) => {}
            }
        }
    }
    None
}

/// `client_cast`'s refusal when the way names no object to pay with.
const NOTHING_TO_PAY_WITH: &str = "nothing to pay with";

/// `client_cast`'s refusal when a way paying with `n` objects of one kind
/// would name the same ones as with `n - 1`: fewer are offered.
const NOTHING_MORE_TO_PAY_WITH: &str = "no more to pay with than one fewer";

/// The most objects a client names for convoke, improvise or delve when
/// `check_cast` tries paying with them.
const TAP_TO_PAY_TRIED: usize = 8;

/// The objects the client names for the way to pay with objects `kind`
/// among `choices` (convoke, improvise or delve): its first `n` candidates
/// not used by the other costs; with them, whether it named fewer than `n`
/// for each (the same as asking for `n - 1`).
fn client_tap_to_pay(
    choices: &[CostChoice],
    (kind, n): (CostChoiceKind, usize),
    used: &[AdditionalCost],
) -> (Vec<AdditionalCost>, bool) {
    let taken = |o: &ObjectId| {
        used.iter().any(|c| match c {
            AdditionalCost::Sacrifice(x)
            | AdditionalCost::Discard(x)
            | AdditionalCost::Exile(x)
            | AdditionalCost::Emerge(x)
            | AdditionalCost::Return(x) => x == o,
            AdditionalCost::Tap(xs) | AdditionalCost::CollectEvidence(xs) => xs.contains(o),
            _ => false,
        })
    };
    let mut out: Vec<AdditionalCost> = vec![];
    let mut named: Vec<ObjectId> = vec![];
    let mut fewer = true;
    for c in choices.iter().filter(|c| c.kind == kind) {
        let pay: fn(Vec<ObjectId>) -> AdditionalCost = match c.kind {
            CostChoiceKind::Convoke => AdditionalCost::Convoke,
            CostChoiceKind::Improvise => AdditionalCost::Improvise,
            CostChoiceKind::Delve => AdditionalCost::Delve,
            _ => continue,
        };
        let picked: Vec<ObjectId> = c
            .candidates
            .iter()
            .copied()
            .filter(|o| !taken(o) && !named.contains(o))
            .take(n)
            .collect();
        fewer &= picked.len() < n;
        if !picked.is_empty() {
            named.extend(picked.iter().copied());
            out.push(pay(picked));
        }
    }
    (out, fewer)
}

/// The cast a client builds for `way` from `cast_info` and
/// `target_options` alone, auto-paid; `Err` saying where it stopped.
fn client_cast(s: &GameState, card: CardToPlay, way: &CastWay) -> Result<GameState, String> {
    let full = match card {
        CardToPlay::Object(id) => queries::cast_info(s, id, false)?,
        CardToPlay::Outside { outside } => queries::cast_info_from_outside(s, P0, outside, false)?,
    };
    let info: &CastInfo = if way.adventure {
        &full.adventure.as_ref().ok_or("no adventure info")?.info
    } else if way.prototyped {
        &full.prototype.as_ref().ok_or("no prototype info")?.info
    } else if let Some(h) = way.half {
        &full
            .halves
            .iter()
            .find(|i| i.half == h)
            .ok_or("no half info")?
            .info
    } else {
        &full
    };
    let query = match card {
        CardToPlay::Object(id) => TargetQuery::spell(id),
        CardToPlay::Outside { outside } => TargetQuery::spell_from_outside(outside),
    }
    .mode(way.mode)
    .modes(way.modes.clone())
    .half(way.half)
    .adventure(way.adventure)
    .x(info.has_x.then_some(way.x));
    let mut additional = client_costs(s, &info.costs, way.x).ok_or("costs the client can't pay")?;
    for &paying in &way.tap_to_pay {
        let (n, one_way) = (paying.1, way.tap_to_pay.len() == 1);
        let (paying, fewer) = client_tap_to_pay(&info.costs, paying, &additional);
        if paying.is_empty() {
            return Err(NOTHING_TO_PAY_WITH.into());
        }
        if one_way && n > 1 && fewer {
            return Err(NOTHING_MORE_TO_PAY_WITH.into());
        }
        additional.extend(paying);
    }
    let cast = |additional: &[AdditionalCost]| {
        // Rules 601.2b-c: the targets may have to be of the type chosen.
        let query = query
            .clone()
            .creature_type(additional.iter().find_map(|c| match c {
                AdditionalCost::CreatureType(t) => Some(t.clone()),
                _ => None,
            }));
        first_accepted(s, &query, |targets| {
            let mut action = GameAction::cast(P0, card)
                .targets(targets)
                .mode(if info.modes_chosen_by_opponent {
                    None
                } else {
                    way.mode
                })
                .modes(way.modes.clone())
                .adventure(way.adventure)
                .prototyped_if(way.prototyped)
                .x(way.x)
                .payment(Payment {
                    additional: additional.to_vec(),
                    ..Payment::default()
                });
            if let Some(h) = way.half {
                action = action.half(h);
            }
            action.build()
        })
    };
    // Rules 601.2b / 601.2f: "sacrifice any number of ..." may be what makes
    // it cheap enough: as many as there are, when the fewest won't do.
    let the_most = || -> Vec<AdditionalCost> {
        let any = info
            .costs
            .iter()
            .filter(|c| c.kind == CostChoiceKind::SacrificeAny);
        any.flat_map(|c| c.candidates.iter().take(c.max.unwrap_or(usize::MAX)))
            .map(|id| AdditionalCost::Sacrifice(*id))
            .filter(|cost| !additional.contains(cost))
            .chain(additional.iter().cloned())
            .collect()
    };
    let cheaper = |refused| match the_most() {
        more if more.len() > additional.len() => cast(&more).map_err(|_| refused),
        _ => Err(refused),
    };
    // Rule 601.3c: when it can't be cast now as it is, the player takes the
    // offer to pay more for casting it as though it had flash.
    cast(&additional).or_else(cheaper).or_else(|refused| {
        if info.flash_surcharge.is_none() {
            return Err(refused);
        }
        additional.push(AdditionalCost::FlashSurcharge);
        cast(&additional)
    })
}

/// The first of the client's choices of targets for `query` (chosen in
/// order, each spec's options given the targets before it) whose action
/// (`build`), auto-paid, `apply` accepts; else the last refusal.
fn first_accepted(
    s: &GameState,
    query: &TargetQuery,
    build: impl Fn(Vec<Target>) -> GameAction,
) -> Result<GameState, String> {
    // Rule 601.2d: a total that depends on what pays the cost, asked again
    // with the first that can, as `client_costs` pays.
    let query = queries::target_options(s, P0, query)?
        .iter()
        .find_map(|o| o.divide_paid_with.first())
        .map_or(query.clone(), |id| query.clone().paid_with(vec![*id]));
    let options_for = |chosen: &[Target]| {
        queries::target_options(s, P0, &query.clone().chosen(chosen.to_vec())).ok()
    };
    let mut last = "no targets for the client".to_string();
    for targets in client_target_choices(options_for) {
        match queries::auto_payment(s, &build(targets)).and_then(|paid| accepted(s, &paid)) {
            Ok(next) => return Ok(next),
            Err(e) => last = e,
        }
    }
    Err(last)
}

/// The simplest cast the engine's own specs allow: no mode or the first,
/// the first legal target of each required spec, X 0 or 2, the mana from
/// the pool and nothing else, or flashback's cost from a graveyard (how
/// `smoke_all_cards` casts).
fn simplest_cast(s: &GameState, card: CardToPlay) -> Option<GameState> {
    let in_graveyard = match card {
        CardToPlay::Object(id) => s
            .object(id)
            .is_some_and(|o| matches!(o.zone, Zone::Graveyard(_))),
        CardToPlay::Outside { .. } => false,
    };
    let alternatives = if in_graveyard {
        vec![None, Some(AlternativeCost::Flashback)]
    } else {
        vec![None]
    };
    alternatives
        .into_iter()
        .find_map(|alternative| simplest_cast_for(s, card, alternative))
}

/// Rule 118.9: the alternative costs a cast may name that `check_cast`
/// tries; those an effect offers as it resolves (miracle, madness, an
/// offered cost) aren't chosen by a player casting a card on their own.
fn alternatives_tried() -> impl Iterator<Item = AlternativeCost> {
    queries::ALTERNATIVE_COSTS.into_iter().filter(|a| {
        !matches!(
            a,
            AlternativeCost::Offered | AlternativeCost::Miracle | AlternativeCost::Madness
        )
    })
}

/// Whether `info` offers casting the card for `alternative` (rule 118.9).
fn offers_alternative(info: &CastInfo, alternative: AlternativeCost) -> bool {
    match alternative {
        AlternativeCost::Flashback => info.flashback.is_some(),
        AlternativeCost::Printed => {
            info.alternative.is_some()
                || info
                    .keyword_costs
                    .iter()
                    .any(|k| k.alternative == alternative)
        }
        _ => info
            .keyword_costs
            .iter()
            .any(|k| k.alternative == alternative),
    }
}

/// Every way of casting or foretelling `id` that `apply` accepts is offered
/// by `cast_info`: foretelling it (rule 702.143a: accepted, auto-paid,
/// exactly when `foretell` says it may be, refused at most for its cost),
/// and with mana floating (`rich`), each alternative cost the simplest
/// cast is accepted for (rule 118.9), which `can_cast` finds castable too.
fn check_offered_ways(s: &GameState, id: ObjectId, what: &str, rich: bool, out: &mut Vec<String>) {
    let Ok(info) = queries::cast_info(s, id, false) else {
        return;
    };
    let foretell = GameAction::Foretell {
        player: P0,
        card: id,
        payment: Payment::default(),
    };
    let foretold = queries::auto_payment(s, &foretell).and_then(|paid| accepted(s, &paid));
    let offered = info.foretell.is_some() && info.labels.foretell.is_some();
    if foretold.is_ok() && !offered {
        out.push(format!(
            "{what}: foretelling it is accepted, but cast_info doesn't offer it"
        ));
    }
    if offered
        && let Err(e) = apply(s, foretell, &ApplyFlags::NONE)
        && !matches!(e, InvalidAction::CannotPayCost { .. })
    {
        out.push(format!(
            "{what}: cast_info offers foretelling it, refused: {e}"
        ));
    }
    if !rich {
        return;
    }
    for alternative in alternatives_tried() {
        if simplest_cast_for(s, id.into(), Some(alternative)).is_none() {
            continue;
        }
        if !offers_alternative(&info, alternative) {
            out.push(format!(
                "{what}: castable for {alternative:?}, but cast_info doesn't offer it"
            ));
        }
        if !queries::can_cast(s, id, false, None) {
            out.push(format!(
                "{what}: castable for {alternative:?}, but can_cast says no"
            ));
        }
    }
}

/// The simplest cast (as `simplest_cast`) for `alternative`.
fn simplest_cast_for(
    s: &GameState,
    card: CardToPlay,
    alternative: Option<AlternativeCost>,
) -> Option<GameState> {
    let (def, source) = match card {
        CardToPlay::Object(id) => (s.object(id)?.card.clone(), Some(id)),
        CardToPlay::Outside { outside } => (
            std::sync::Arc::new(s.player(P0).sideboard.get(outside)?.clone()),
            None,
        ),
    };
    [None, Some(0)].into_iter().find_map(|mode| {
        let specs = def.cast_target_specs_kicked(mode, false).ok()?;
        let mut targets = vec![];
        for spec in &specs {
            match s.legal_targets(spec, P0, source).into_iter().next() {
                Some(t) => targets.push(t),
                None if spec.optional => {}
                None => return None,
            }
        }
        [0, 2].into_iter().find_map(|x| {
            accepted(
                s,
                &GameAction::cast(P0, card)
                    .targets(targets.clone())
                    .mode(mode)
                    .x(x)
                    .payment(Payment {
                        alternative,
                        ..Payment::default()
                    })
                    .build(),
            )
            .ok()
        })
    })
}

/// The cast way of a `CastSpell` found by `cast_action`, and whether a
/// client builds it from `cast_info` alone (no alternative cost, gift, help
/// from another player or optional cost, which are offered elsewhere and
/// tested on their own).
fn way_of(action: &GameAction) -> Option<(CastWay, bool)> {
    let GameAction::CastSpell {
        mode,
        modes,
        x,
        half,
        adventure,
        prototyped,
        payment,
        ..
    } = action
    else {
        return None;
    };
    let plain = payment.alternative.is_none()
        && payment.phyrexian_life == 0
        && !payment.additional.iter().any(|a| {
            matches!(
                a,
                AdditionalCost::Gift(_)
                    | AdditionalCost::Assist(_)
                    | AdditionalCost::OptionalCost
                    | AdditionalCost::Kicker { .. }
                    | AdditionalCost::KickerAt(_)
            )
        });
    Some((
        CastWay {
            mode: *mode,
            modes: modes.clone(),
            x: *x,
            half: *half,
            adventure: *adventure,
            prototyped: *prototyped,
            // Rules 702.51a / 702.126a / 702.66a: each of convoke,
            // improvise and delve it pays with, as many objects.
            tap_to_pay: payment
                .additional
                .iter()
                .filter_map(|a| match a {
                    AdditionalCost::Convoke(os) => Some((CostChoiceKind::Convoke, os.len())),
                    AdditionalCost::Improvise(os) => Some((CostChoiceKind::Improvise, os.len())),
                    AdditionalCost::Delve(os) => Some((CostChoiceKind::Delve, os.len())),
                    _ => None,
                })
                .collect(),
        },
        plain,
    ))
}

/// How much each shard checked, printed so a silent pass can't hide an
/// empty run.
#[derive(Debug, Default)]
struct Tally {
    castable: usize,
    client_casts: usize,
    not_castable: usize,
    activatable: usize,
    not_activatable: usize,
}

/// Checks casting `card` from `place` (a hand or a graveyard) in one
/// sandbox; disagreements go in `out`.
fn check_cast(
    card: &OracleId,
    name: &str,
    place: Place,
    rich: bool,
    out: &mut Vec<String>,
    tally: &mut Tally,
) {
    let s = sandbox(card, place, rich);
    let id: Option<CardToPlay> = match place {
        Place::Graveyard => s.find_in_graveyard(P0, card).map(Into::into),
        Place::Outside => Some(CardToPlay::outside(0)),
        Place::Exile => find_in_exile(&s, card).map(Into::into),
        _ => s.find_in_hand(P0, card).map(Into::into),
    };
    let Some(id) = id else {
        return;
    };
    let where_ = format!("{}, {place:?}", if rich { "rich" } else { "lean" });
    if let CardToPlay::Object(id) = id {
        let what = format!("{name} ({where_}): cast_info");
        out.extend(check_without_words(&what, || queries::cast_info(&s, id, false)).err());
    }
    // `playable_lands` lists the card exactly when `apply` lets it be played
    // as a land, and every land it lists is accepted.
    // (by each face: rule 712.9, a modal double-faced card's back face).
    let lands = queries::playable_lands(&s, P0);
    for back_face in [false, true] {
        let play = GameAction::play_land(P0, id).back_face(back_face).build();
        let listed = lands.cards.iter().any(|c| {
            c.back_face == back_face
                && match id {
                    CardToPlay::Object(id) => c.object == id && c.outside.is_none(),
                    CardToPlay::Outside { outside } => c.outside == Some(outside),
                }
        });
        if listed != apply(&s, play, &ApplyFlags::NONE).is_ok() {
            out.push(format!(
                "{name} ({where_}, back face {back_face}): playable_lands says {listed}, PlayLand disagrees"
            ));
        }
    }
    for c in &lands.cards {
        if let Err(e) = accepted(&s, &c.action) {
            out.push(format!(
                "{name} ({where_}): playable_lands lists {}, refused: {e}",
                c.label
            ));
        }
    }
    let def = match id {
        CardToPlay::Object(id) => s.object(id).map(|o| (*o.card).clone()),
        CardToPlay::Outside { outside } => s.player(P0).sideboard.get(outside).cloned(),
    };
    if def.is_some_and(|c| c.is_land() && c.inset_spell.is_none()) {
        return;
    }
    // `cast_info`'s `keyword_costs` lists only alternative costs the card
    // may be cast for from where it is now (rules 601.3, 118.9): a cast
    // with one isn't refused as being from the wrong zone.
    if let CardToPlay::Object(obj) = id
        && let Ok(info) = queries::cast_info(&s, obj, false)
    {
        // And every alternative cost a cast the queries build is accepted
        // for (bestowed, overloaded, cleaved, with disturb) is listed.
        for (alternative, action) in [
            (AlternativeCost::Bestow, queries::bestow_action(&s, obj)),
            (AlternativeCost::Overload, queries::overload_action(&s, obj)),
            (AlternativeCost::Cleave, queries::cleave_action(&s, obj)),
            (AlternativeCost::Disturb, queries::disturb_action(&s, obj)),
        ] {
            if action.is_some_and(|a| apply(&s, a, &ApplyFlags::NONE).is_ok())
                && !info
                    .keyword_costs
                    .iter()
                    .any(|k| k.alternative == alternative)
            {
                out.push(format!(
                    "{name} ({where_}): castable for {alternative:?}, but cast_info doesn't list it"
                ));
            }
        }
        // Rule 702.96b: an overloaded spell has no targets ("each" for
        // "target"): `target_options` with `overloaded` says so wherever the
        // overloaded cast is accepted.
        if queries::overload_action(&s, obj)
            .is_some_and(|a| apply(&s, a, &ApplyFlags::NONE).is_ok())
        {
            let query = queries::TargetQuery::spell(obj).overloaded(true);
            match queries::target_options(&s, P0, &query) {
                Ok(options) if options.is_empty() => {}
                other => out.push(format!(
                    "{name} ({where_}): overloaded, target_options gives {other:?}"
                )),
            }
        }
        for k in &info.keyword_costs {
            let cast = GameAction::cast(P0, obj)
                .payment(Payment {
                    alternative: Some(k.alternative),
                    ..Payment::default()
                })
                .build();
            if let Err(e @ InvalidAction::WrongZone { .. }) = apply(&s, cast, &ApplyFlags::NONE) {
                out.push(format!(
                    "{name} ({where_}): cast_info offers {:?}, refused: {e}",
                    k.alternative
                ));
            }
        }
    }
    if let CardToPlay::Object(obj) = id {
        check_offered_ways(&s, obj, &format!("{name} ({where_})"), rich, out);
    }
    let found = match id {
        CardToPlay::Object(id) => queries::cast_action(&s, id, false, None),
        CardToPlay::Outside { outside } => {
            let found = queries::cast_action_from_outside(&s, P0, outside, false, None);
            if found.is_some() != queries::can_cast_from_outside(&s, P0, outside, false, None) {
                out.push(format!(
                    "{name} ({where_}): can_cast_from_outside disagrees with cast_action_from_outside"
                ));
            }
            found
        }
    };
    match found {
        Some(found) => {
            tally.castable += 1;
            match accepted(&s, &found) {
                Err(e) => {
                    out.push(format!(
                        "{name} ({where_}): cast_action's cast is refused: {e}"
                    ));
                    return;
                }
                Ok(cast) if rich => {
                    check_words_through_resolution(&cast, &format!("{name} ({where_}), cast"), out)
                }
                Ok(_) => {}
            }
            let Some((way, plain)) = way_of(&found) else {
                out.push(format!("{name} ({where_}): cast_action gave {found:?}"));
                return;
            };
            tally.client_casts += usize::from(plain);
            // Paying with objects for convoke, improvise or delve: the
            // client names the first candidates of a way, as many as the
            // cast found or (they may not be the same ones, or it found
            // several ways) any other way and number.
            let client = |way: &CastWay| client_cast(&s, id, way);
            let tried = |way: &CastWay| {
                let first = client(way);
                if first.is_ok() || way.tap_to_pay.is_empty() {
                    return first;
                }
                first_tap_to_pay_way(|paying| {
                    client(&CastWay {
                        tap_to_pay: vec![paying],
                        ..way.clone()
                    })
                })
                .ok_or(first.err().unwrap_or_default())
            };
            if plain && let Err(e) = tried(&way) {
                out.push(format!(
                    "{name} ({where_}): castable ({way:?}), but the client's cast from \
                     cast_info and target_options fails: {e}"
                ));
            }
        }
        None => {
            tally.not_castable += 1;
            if simplest_cast(&s, id).is_some() {
                out.push(format!(
                    "{name} ({where_}): can_cast says no, but the simplest cast is accepted"
                ));
            }
            if client_cast(&s, id, &CastWay::default()).is_ok() {
                out.push(format!(
                    "{name} ({where_}): can_cast says no, but the client's cast is accepted"
                ));
            }
            // Rules 702.51a / 702.126a / 702.66a: paying part of it with the
            // first creatures, artifacts or cards offered for convoke,
            // improvise or delve.
            let accepted_paying = first_tap_to_pay_way(|paying| {
                let way = CastWay {
                    tap_to_pay: vec![paying],
                    ..CastWay::default()
                };
                client_cast(&s, id, &way).map(|_| paying)
            });
            if let Some(paying) = accepted_paying {
                out.push(format!(
                    "{name} ({where_}): can_cast says no, but the client's cast paying \
                     with {paying:?} is accepted"
                ));
            }
        }
    }
}

/// The activation a client builds for `index` of `id` from `abilities`
/// and `target_options` alone, in `mode` with `x`, auto-paid.
fn client_activation(
    s: &GameState,
    id: ObjectId,
    index: usize,
    mode: Option<usize>,
    x: u32,
) -> Result<GameState, String> {
    let list = queries::abilities(s, id, Some(x));
    let info = list.get(index).ok_or("no such ability")?;
    let query = TargetQuery::ability(id, index).mode(mode).x(Some(x));
    let mut additional = client_costs(s, &info.costs, x).ok_or("costs the client can't pay")?;
    if info.mana_combination > 0
        && let Some(first) = info.mana_options.first()
    {
        // Rule 106.1a: so much of each of different colors, or free.
        let counts = &info.mana_combination_counts;
        let mana = match counts.is_empty() {
            true => vec![*first; info.mana_combination as usize],
            false => std::iter::zip(&info.mana_options, counts)
                .flat_map(|(option, n)| std::iter::repeat_n(*option, *n as usize))
                .collect(),
        };
        additional.push(AdditionalCost::ManaCombination {
            source: id,
            ability: index,
            mana,
        });
    }
    // Rule 106.7: "any type the sacrificed land could produce".
    let paid_with = info.mana_options_paid_with.iter().find(|p| {
        additional.iter().any(|c| match c {
            AdditionalCost::Sacrifice(id) => *id == p.object,
            AdditionalCost::Untap(ids) => ids.contains(&p.object),
            _ => false,
        })
    });
    let mana_choice = if let Some(p) = paid_with {
        p.options.first().copied()
    } else if info.mana_combination == 0 {
        info.mana_options.first().copied()
    } else {
        None
    };
    first_accepted(s, &query, |targets| {
        let mut action = GameAction::activate(P0, id, index)
            .targets(targets)
            .x(x)
            .mana_choice(mana_choice)
            .payment(Payment {
                additional: additional.clone(),
                ..Payment::default()
            });
        if let Some(m) = mode {
            action = action.mode(m);
        }
        action.build()
    })
}

/// The simplest activation from the engine's own specs (how
/// `smoke_all_cards` activates).
fn simplest_activation(s: &GameState, id: ObjectId, index: usize) -> bool {
    let Some(Ability::Activated(a)) = s.abilities_of(id).get(index).cloned() else {
        return false;
    };
    if !a.modes.is_empty() {
        return false;
    }
    let mut targets = vec![];
    for spec in &a.targets {
        match s.legal_targets(spec, P0, Some(id)).into_iter().next() {
            Some(t) => targets.push(t),
            None if spec.optional => {}
            None => return false,
        }
    }
    [0, 1].into_iter().any(|x| {
        accepted(
            s,
            &GameAction::activate(P0, id, index)
                .targets(targets.clone())
                .x(x)
                .mana_choice(s.mana_choices(id, index).first().copied())
                .build(),
        )
        .is_ok()
    })
}

/// Checks activating each ability of `card` on the battlefield, and those
/// that work from a hand or a graveyard there, in one sandbox.
fn check_abilities(
    card: &OracleId,
    name: &str,
    rich: bool,
    out: &mut Vec<String>,
    tally: &mut Tally,
) {
    let where_ = if rich { "rich" } else { "lean" };
    // Rule 713.1b: a combined back face is only on the battlefield.
    let back_face = mtg_engine::cards::card(card).is_some_and(|c| c.is_meld_back_face());
    for place in [Place::Battlefield, Place::Hand, Place::Graveyard] {
        if back_face && place != Place::Battlefield {
            continue;
        }
        let s = sandbox(card, place, rich);
        let id = match place {
            Place::Battlefield => s.find_on_battlefield(P0, card),
            Place::Graveyard => s.find_in_graveyard(P0, card),
            Place::Hand
            | Place::HandOnTheirTurn
            | Place::Outside
            | Place::Exile
            | Place::HandGranted => s.find_in_hand(P0, card),
        };
        let Some(id) = id else { continue };
        let what = format!("{name} ({where_}, {place:?}): abilities");
        out.extend(check_without_words(&what, || queries::abilities(&s, id, None)).err());
        for info in queries::abilities(&s, id, None) {
            let works_here = match place {
                Place::Battlefield => !info.from_hand && !info.from_graveyard,
                Place::Graveyard => info.from_graveyard,
                Place::Hand
                | Place::HandOnTheirTurn
                | Place::Outside
                | Place::Exile
                | Place::HandGranted => info.from_hand,
            };
            if !matches!(info.kind, AbilityKind::Activated | AbilityKind::Mana) || !works_here {
                continue;
            }
            let what = format!("{name} ({where_}, ability {} at {place:?})", info.index);
            match queries::activation_action(&s, P0, id, info.index) {
                Some(found) => {
                    tally.activatable += 1;
                    match accepted(&s, &found) {
                        Err(e) => {
                            out.push(format!("{what}: activation_action is refused: {e}"));
                            continue;
                        }
                        Ok(next) if rich => check_words_through_resolution(
                            &next,
                            &format!("{what}, activated"),
                            out,
                        ),
                        Ok(_) => {}
                    }
                    let GameAction::ActivateAbility { mode, x, .. } = &found else {
                        out.push(format!("{what}: activation_action gave {found:?}"));
                        continue;
                    };
                    if let Err(e) = client_activation(&s, id, info.index, *mode, *x) {
                        out.push(format!(
                            "{what}: activatable (mode {mode:?}, X {x}), but the client's \
                             activation from abilities and target_options fails: {e}"
                        ));
                    }
                }
                None => {
                    tally.not_activatable += 1;
                    if simplest_activation(&s, id, info.index) {
                        out.push(format!(
                            "{what}: can_activate says no, but the simplest activation is accepted"
                        ));
                    }
                    if client_activation(&s, id, info.index, None, 0).is_ok() {
                        out.push(format!(
                            "{what}: can_activate says no, but the client's activation is accepted"
                        ));
                    }
                }
            }
        }
    }
}

/// Runs the cards whose index is `shard` modulo `SHARDS`.
fn agreement(shard: usize) {
    let cards = sweep_cards();
    let mine: Vec<_> = cards.iter().skip(shard).step_by(SHARDS).collect();
    let mut failures = vec![];
    let mut tally = Tally::default();
    for (id, name) in &mine {
        let mut out = vec![];
        // Rule 713.1b: a meld pair's combined back face is only ever a
        // melded permanent (when both its cards are implemented).
        let back_face = mtg_engine::cards::card(id).filter(|c| c.is_meld_back_face());
        let result = catch_unwind(AssertUnwindSafe(|| {
            for rich in [true, false] {
                if let Some(back) = &back_face {
                    if mtg_engine::mechanics::meld::melded_permanent(back).is_some() {
                        check_abilities(id, name, rich, &mut out, &mut tally);
                    }
                    continue;
                }
                for place in [
                    Place::Hand,
                    Place::HandOnTheirTurn,
                    Place::Graveyard,
                    Place::Exile,
                    Place::HandGranted,
                ] {
                    check_cast(id, name, place, rich, &mut out, &mut tally);
                }
                // Rule 400.11b: played from outside the game.
                if rich {
                    check_cast(id, name, Place::Outside, rich, &mut out, &mut tally);
                }
                check_abilities(id, name, rich, &mut out, &mut tally);
            }
            check_text(id, name, &mut out);
        }));
        if let Err(e) = result {
            let msg = e
                .downcast_ref::<String>()
                .cloned()
                .or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string()))
                .unwrap_or_default();
            out.push(format!("{name}: panicked: {msg}"));
        }
        failures.extend(out);
    }
    eprintln!("shard {shard}: {tally:?}");
    assert!(
        failures.is_empty(),
        "{} disagreements among {} cards:\n{}",
        failures.len(),
        mine.len(),
        failures.join("\n")
    );
}

const SHARDS: usize = 16;

macro_rules! shards {
    ($($name:ident = $i:expr),* $(,)?) => {
        $(#[test]
        fn $name() {
            // It tries the same moves hundreds of times a card.
            mtg_engine::visibility::unchecked(|| agreement($i));
        })*
    };
}

shards!(
    shard_00 = 0,
    shard_01 = 1,
    shard_02 = 2,
    shard_03 = 3,
    shard_04 = 4,
    shard_05 = 5,
    shard_06 = 6,
    shard_07 = 7,
    shard_08 = 8,
    shard_09 = 9,
    shard_10 = 10,
    shard_11 = 11,
    shard_12 = 12,
    shard_13 = 13,
    shard_14 = 14,
    shard_15 = 15,
);

/// With the catalog's messages marked, every word `board_view`, `effects_view` and
/// `stack_view` give for `s` (for each viewer) is one whole message from
/// the catalog or a card's own words (`words::assert_json_from_catalog`).
fn check_words(s: &GameState, what: &str, out: &mut Vec<String>) {
    use crate::words::{BOARD_DATA, EFFECTS_DATA, STACK_DATA, assert_json_from_catalog};
    for viewer in [None, Some(P0), Some(P1)] {
        let result = catch_unwind(AssertUnwindSafe(|| {
            mtg_engine::i18n::marking_words(|| {
                let json = |v: serde_json::Result<serde_json::Value>| v.expect("serializes");
                assert_json_from_catalog(
                    "board_view",
                    &json(serde_json::to_value(queries::board_view_for(s, viewer))),
                    BOARD_DATA,
                );
                assert_json_from_catalog(
                    "effects_view",
                    &json(serde_json::to_value(queries::effects_view(s, viewer))),
                    EFFECTS_DATA,
                );
                assert_json_from_catalog(
                    "stack_view",
                    &json(serde_json::to_value(queries::stack_view(s, viewer))),
                    STACK_DATA,
                );
            })
        }));
        if let Err(e) = result {
            let msg = e
                .downcast_ref::<String>()
                .cloned()
                .or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string()))
                .unwrap_or_default();
            out.push(format!("{what}, viewer {viewer:?}: {msg}"));
        }
    }
}

/// `check_words` for `s` (a spell or ability just put on the stack)
/// and, once both players pass, for what it left (effects, the board).
fn check_words_through_resolution(s: &GameState, what: &str, out: &mut Vec<String>) {
    check_words(s, what, out);
    let resolved = apply(s, GameAction::pass(P0), &ApplyFlags::NONE)
        .and_then(|s| apply(&s, GameAction::pass(P1), &ApplyFlags::NONE));
    if let Ok(resolved) = resolved {
        check_words(&resolved, &format!("{what}, resolved"), out);
        check_offered_options(&resolved, &format!("{what}, resolved"), out, 3);
    }
}

/// A decision answered with `ChooseOption` (one some option it lists is
/// accepted for) offers only answers `apply` accepts: every option
/// `choice_order` lists is (the client shows those and nothing else).
/// Then the same for the decision after the first one, `depth` deep
/// ("choose two colors": the second leaves out the first).
fn check_offered_options(s: &GameState, what: &str, out: &mut Vec<String>, depth: usize) {
    let Some(decision) = &s.pending else {
        return;
    };
    // A choice of colors is answered with a bitmask, not an option number.
    if matches!(
        decision,
        Decision::EffectChoice {
            choice: EffectChoice::Colors,
            ..
        }
    ) {
        return;
    }
    let player = decision.player();
    let order = queries::choice_order(s);
    let answers: Vec<(usize, Result<GameState, InvalidAction>)> = order
        .iter()
        .map(|o| {
            let answer = GameAction::ChooseOption { player, option: *o };
            (*o, apply(s, answer, &ApplyFlags::NONE))
        })
        .collect();
    let Some(next) = answers.iter().find_map(|(_, r)| r.as_ref().ok()) else {
        return;
    };
    for (o, r) in &answers {
        if let Err(e) = r {
            out.push(format!(
                "{what}: choice_order offers option {o} of {:?}, refused: {e}",
                queries::choice_labels(s)
            ));
        }
    }
    if depth > 1 {
        check_offered_options(next, what, out, depth - 1);
    }
}
