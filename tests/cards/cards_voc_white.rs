//! Crimson Vow Commander (VOC): white cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// Resolves the stack until a decision is pending or it's empty.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// `player`'s tokens of that name.
fn tokens(s: &GameState, player: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == player && o.card.is_token && o.card.name == name)
        .map(|o| o.id)
        .collect()
}

/// `card` (a soulbond creature) from the position `base`: Grizzly Bears is
/// cast and paired with it (702.95a). The state, the soulbond creature and
/// the Bears.
fn paired(base: Scenario, card: OracleId) -> (GameState, ObjectId, ObjectId) {
    let s = base
        .battlefield(P0, std::slice::from_ref(&card))
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = play(&s, P0, &GRIZZLY_BEARS, vec![]);
    let s = option(&resolve_top(&s), P0, 1);
    let (me, bears) = (bf(&s, P0, &card), bf(&s, P0, &GRIZZLY_BEARS));
    assert_eq!(s.object(me).unwrap().paired.map(|p| p.with), Some(bears));
    (s, me, bears)
}

// ----- Breathkeeper Seraph -----------------------------------------------

/// Breathkeeper Seraph: a paired creature that dies may return under its
/// owner's control at the beginning of your next upkeep.
#[test]
fn breathkeeper_seraph_returns_the_dead() {
    let base = Scenario::new()
        .hand(P0, &[MURDER])
        .mana(P0, ManaType::Black, 3)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5);
    let (s, me, bears) = paired(base, BREATHKEEPER_SERAPH);
    assert!(s.has_keyword(me, Keyword::Flying));
    let s = settle(&play(&s, P0, &MURDER, vec![Target::Object(bears)]));
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    // Not at the opponent's upkeep.
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.number > 1 && s.turn.step == Step::Upkeep
    });
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    let s = resolve_top(&s);
    let back = option(&s, P0, 1);
    bf(&back, P0, &GRIZZLY_BEARS);
    let stays = option(&s, P0, 0);
    assert!(stays.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

// ----- Haunted Library ---------------------------------------------------

/// Haunted Library: {1} for a Spirit when an opponent's creature dies; you
/// may decline, and your own creatures don't count.
#[test]
fn haunted_library_buys_spirits() {
    let s = Scenario::new()
        .battlefield(P0, &[HAUNTED_LIBRARY, GRIZZLY_BEARS, SWAMP])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[MURDER])
        .mana(P0, ManaType::Black, 3)
        .build();
    let theirs = vec![Target::Object(bf(&s, P1, &GRIZZLY_BEARS))];
    let asked = resolve_top(&play(&s, P0, &MURDER, theirs));
    let paid = pay(&asked, P0, Some(Payment::tap(&[bf(&s, P0, &SWAMP)])));
    let spirits = tokens(&paid, P0, "Spirit Token");
    assert_eq!(spirits.len(), 1);
    assert!(paid.has_keyword(spirits[0], Keyword::Flying));
    assert!(tokens(&pay(&asked, P0, None), P0, "Spirit Token").is_empty());
    let mine = vec![Target::Object(bf(&s, P0, &GRIZZLY_BEARS))];
    assert!(play(&s, P0, &MURDER, mine).stack.is_empty());
}

// ----- Priest of the Blessed Graf ----------------------------------------

/// Priest of the Blessed Graf: one Spirit when the opponent controls more
/// lands (not one per land), none when it's equal.
#[test]
fn priest_of_the_blessed_graf_counts_opponents_with_more_lands() {
    for (theirs, spirits) in [(vec![FOREST; 4], 1), (vec![FOREST; 1], 0)] {
        let s = Scenario::new()
            .battlefield(P0, &[PRIEST_OF_THE_BLESSED_GRAF, SWAMP])
            .battlefield(P1, &theirs)
            .build();
        let s = through_end_step(&s);
        assert_eq!(tokens(&s, P0, "Spirit Token").len(), spirits);
    }
}

// ----- Rhoda, Geist Avenger ----------------------------------------------

/// Rhoda: an opponent's creature becoming tapped gives it a counter, unless
/// it's being declared as an attacker; your own creatures don't.
#[test]
fn rhoda_grows_as_opposing_creatures_tap() {
    let s = Scenario::new()
        .battlefield(P0, &[RHODA_GEIST_AVENGER, ICY_MANIPULATOR, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let me = bf(&s, P0, &RHODA_GEIST_AVENGER);
    assert!(s.has_keyword(me, Keyword::Vigilance));
    assert!(s.has_keyword(me, Keyword::Partner));
    let icy = |target: ObjectId| {
        let icy = bf(&s, P0, &ICY_MANIPULATOR);
        let i = ability_index(&s, icy, "Tap target");
        settle(
            &activate(
                &s,
                P0,
                icy,
                i,
                vec![Target::Object(target)],
                Payment::from_pool(),
            )
            .unwrap(),
        )
    };
    assert_eq!(pt(&icy(bf(&s, P1, &HILL_GIANT)), me), (4, 4));
    assert_eq!(pt(&icy(bf(&s, P0, &GRIZZLY_BEARS)), me), (3, 3));

    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[RHODA_GEIST_AVENGER])
        .battlefield(P1, &[HILL_GIANT])
        .step(Step::DeclareAttackers)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = attack(&s, P1, &[giant], P0);
    assert!(s.object(giant).unwrap().tapped);
    assert!(s.stack.is_empty());
}

/// Rhoda: partner with Timin; the other player may be the one to search,
/// and may find nothing.
#[test]
fn rhoda_partner_with_timin() {
    let s = pool_for(Scenario::new(), P0, "{3}{W}")
        .hand(P0, &[RHODA_GEIST_AVENGER])
        .library(P1, &[FOREST, TIMIN_YOUTHFUL_GEIST])
        .build();
    let s = play(&s, P0, &RHODA_GEIST_AVENGER, vec![]);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    let s = option(&s, P1, 1);
    let none = choose(&s, P1, vec![]);
    assert!(none.player(P1).hand.is_empty());
    let timin = find_in_library(&s, P1, &TIMIN_YOUTHFUL_GEIST).unwrap();
    let s = choose(&s, P1, vec![timin]);
    assert!(s.find_in_hand(P1, &TIMIN_YOUTHFUL_GEIST).is_some());
}

// ----- Storm of Souls ----------------------------------------------------

/// Storm of Souls: every creature card in your graveyard returns as a 1/1
/// flying Spirit in addition to its types; Storm of Souls is exiled.
#[test]
fn storm_of_souls_returns_spirits() {
    let s = pool_for(Scenario::new(), P0, "{4}{W}{W}")
        .hand(P0, &[STORM_OF_SOULS])
        .graveyard(P0, &[HILL_GIANT, GRIZZLY_BEARS, SHOCK])
        .graveyard(P1, &[CHILD_OF_NIGHT])
        .build();
    let s = play(&s, P0, &STORM_OF_SOULS, vec![]);
    for card in [HILL_GIANT, GRIZZLY_BEARS] {
        let id = bf(&s, P0, &card);
        assert_eq!(pt(&s, id), (1, 1));
        assert!(s.has_keyword(id, Keyword::Flying));
        assert!(s.characteristics(id).unwrap().has_subtype("Spirit"));
    }
    let giant = bf(&s, P0, &HILL_GIANT);
    assert!(s.characteristics(giant).unwrap().has_subtype("Giant"));
    assert!(s.find_in_graveyard(P0, &SHOCK).is_some());
    assert!(s.find_in_graveyard(P1, &CHILD_OF_NIGHT).is_some());
    exiled(&s, &STORM_OF_SOULS);
}

// ----- Sudden Salvation --------------------------------------------------

/// Sudden Salvation: permanent cards put into graveyards from the
/// battlefield this turn return tapped to their owners; you draw one card
/// for the opponent who controls any, however many.
#[test]
fn sudden_salvation_returns_and_draws() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, CHILD_OF_NIGHT])
        .graveyard(P1, &[WIND_DRAKE])
        .hand(P0, &[WRATH_OF_GOD, SUDDEN_SALVATION])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::White, 8)
        .build();
    let s = play(&s, P0, &WRATH_OF_GOD, vec![]);
    let gy = |p, c: &OracleId| Target::Object(s.find_in_graveyard(p, c).unwrap());
    let old = vec![gy(P1, &WIND_DRAKE)];
    assert!(try_cast(&s, P0, &SUDDEN_SALVATION, old, Payment::from_pool()).is_err());
    let (bears, giant, child) = (
        gy(P0, &GRIZZLY_BEARS),
        gy(P1, &HILL_GIANT),
        gy(P1, &CHILD_OF_NIGHT),
    );
    let all = play(&s, P0, &SUDDEN_SALVATION, vec![bears, giant, child]);
    for (p, c) in [(P0, GRIZZLY_BEARS), (P1, HILL_GIANT), (P1, CHILD_OF_NIGHT)] {
        assert!(all.object(bf(&all, p, &c)).unwrap().tapped);
    }
    assert_eq!(all.player(P0).hand.len(), 1);
    let mine = play(&s, P0, &SUDDEN_SALVATION, vec![bears]);
    assert!(mine.player(P0).hand.is_empty());
}

// ----- Wedding Ring ------------------------------------------------------

/// Wedding Ring: cast, the target opponent gets a copy, which wasn't cast
/// and makes no more.
#[test]
fn wedding_ring_gives_a_copy_when_cast() {
    let s = pool_for(Scenario::new(), P0, "{2}{W}{W}")
        .hand(P0, &[WEDDING_RING])
        .build();
    let s = play(&s, P0, &WEDDING_RING, vec![]);
    let s = if s.pending.is_some() {
        choose_targets(&s, P0, vec![Target::Player(P1)])
    } else {
        s
    };
    let s = resolve_top(&s);
    assert_eq!(tokens(&s, P1, "Wedding Ring").len(), 1);
    assert!(s.stack.is_empty() && s.pending.is_none());
}

/// Wedding Ring: the opponent with a Wedding Ring drawing or gaining life
/// during their own turn does the same for you; not on your turn, nor
/// without a Ring of their own.
#[test]
fn wedding_ring_shares_draws_and_life() {
    let position = |rings: &[OracleId], active: PlayerId| {
        Scenario::new()
            .active_player(active)
            .battlefield(P0, &[WEDDING_RING])
            .battlefield(P1, rings)
            .hand(P1, &[THINK_TWICE, HEALING_SALVE])
            .mana(P1, ManaType::Blue, 2)
            .mana(P1, ManaType::White, 1)
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build()
    };
    let run = |rings: &[OracleId], active: PlayerId| {
        let mut s = position(rings, active);
        if active == P0 {
            s = act(&s, GameAction::pass(P0));
        }
        let s = settle(&cast(&s, P1, &THINK_TWICE, vec![], Payment::from_pool()));
        let s = if active == P0 {
            act(&s, GameAction::pass(P0))
        } else {
            s
        };
        let salve = s.find_in_hand(P1, &HEALING_SALVE).unwrap();
        let s = act(
            &s,
            GameAction::cast(P1, salve)
                .mode(Some(0))
                .targets(vec![Target::Player(P1)])
                .payment(Payment::from_pool())
                .build(),
        );
        let s = settle(&s);
        assert_eq!(s.player(P1).life, 23);
        (s.player(P0).hand.len(), s.player(P0).life)
    };
    assert_eq!(run(&[WEDDING_RING], P1), (1, 23));
    assert_eq!(run(&[], P1), (0, 20));
    assert_eq!(run(&[WEDDING_RING], P0), (0, 20));
}

/// Drogskol Reinforcements: it and your other Spirits have melee, and
/// noncombat damage to your Spirits is prevented, not to another creature.
#[test]
fn drogskol_reinforcements_give_spirits_melee_and_protect_them() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(
            P0,
            &[DROGSKOL_REINFORCEMENTS, SUPREME_PHANTOM, GRIZZLY_BEARS],
        )
        .hand(P0, &[SHOCK, SHOCK])
        .mana(P0, ManaType::Red, 2)
        .build();
    let on = |id| s.find_on_battlefield(P0, id).unwrap();
    let (drogskol, phantom, bears) = (
        on(&DROGSKOL_REINFORCEMENTS),
        on(&SUPREME_PHANTOM),
        on(&GRIZZLY_BEARS),
    );
    let t = attack(&s, P0, &[drogskol, phantom, bears], P1);
    assert_eq!(t.stack.len(), 2);
    let t = settle(&t);
    let powers = [drogskol, phantom, bears].map(|id| t.power(id));
    assert_eq!(powers, [Some(4), Some(2), Some(2)]);

    let shock = |at: ObjectId| {
        settle(&cast(
            &t,
            P0,
            &SHOCK,
            vec![Target::Object(at)],
            Payment::from_pool(),
        ))
    };
    assert_eq!(shock(phantom).object(phantom).unwrap().damage, 0);
    assert!(shock(bears).object(bears).is_none());
}
