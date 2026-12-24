//! Jumpstart 2022 (J22) white cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Trove Warden with a Forest played: the landfall trigger's target is being
/// chosen.
fn landfall() -> GameState {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[TROVE_WARDEN])
            .graveyard(P0, &[GRIZZLY_BEARS, SOL_RING, SERRA_ANGEL, LIGHTNING_BOLT])
            .graveyard(P1, &[LLANOWAR_ELVES])
            .hand(P0, &[FOREST, MURDER, TIME_EBB, HARMLESS_OFFERING]),
        P0,
    )
    .build();
    play_land(&s, P0, &FOREST)
}

fn exile(s: &GameState, card: &OracleId) -> GameState {
    let id = s.find_in_graveyard(P0, card).unwrap();
    let s = resolve_top(&choose_targets(s, P0, vec![Target::Object(id)]));
    exiled(&s, card);
    s
}

#[test]
fn trove_warden_exiles_a_cheap_permanent_card_of_yours() {
    let s = landfall();
    for (p, bad) in [
        (P0, SERRA_ANGEL),
        (P0, LIGHTNING_BOLT),
        (P1, LLANOWAR_ELVES),
    ] {
        let id = s.find_in_graveyard(p, &bad).unwrap();
        let action = GameAction::ChooseTargets {
            player: P0,
            targets: vec![Target::Object(id)],
        };
        assert!(apply(&s, action, &ApplyFlags::NONE).is_err());
    }
    exile(&s, &SOL_RING);
}

/// When it dies, what it exiled enters; leaving otherwise, nothing does.
#[test]
fn trove_warden_gives_the_cards_back_when_it_dies() {
    let s = exile(&landfall(), &GRIZZLY_BEARS);
    let warden = bf(&s, P0, &TROVE_WARDEN);
    let died = resolve_stack(&play(&s, P0, &MURDER, vec![Target::Object(warden)]));
    assert!(died.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(died.exile.is_empty());
    let left = resolve_stack(&play(&s, P0, &TIME_EBB, vec![Target::Object(warden)]));
    assert_eq!(left.exile.len(), 1);
}

/// "Under the control of that card's owner", whoever controlled it.
#[test]
fn trove_warden_gives_the_cards_to_their_owner() {
    let s = exile(&landfall(), &GRIZZLY_BEARS);
    let warden = bf(&s, P0, &TROVE_WARDEN);
    let s = give_away(&s, P0, warden);
    let s = resolve_stack(&play(&s, P0, &MURDER, vec![Target::Object(warden)]));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// +1/+1 counters on a permanent.
fn plus(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// Angelic Cub grows the first time each turn it's targeted, by anyone, and
/// flies with three counters.
#[test]
fn angelic_cub_grows_when_first_targeted() {
    let s = plenty(plenty(Scenario::new(), P0), P1)
        .battlefield(P0, &[ANGELIC_CUB])
        .counters(P0, &ANGELIC_CUB, CounterKind::PlusOnePlusOne, 1)
        .hand(P0, &[GIANT_GROWTH, GIANT_GROWTH])
        .hand(P1, &[GIANT_GROWTH])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let cub = bf(&s, P0, &ANGELIC_CUB);
    let grow = |s: &GameState, p: PlayerId| {
        cast(
            s,
            p,
            &GIANT_GROWTH,
            vec![Target::Object(cub)],
            Payment::from_pool(),
        )
    };
    let s = grow(&s, P0);
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    assert_eq!(plus(&s, cub), 2);
    assert!(!s.has_keyword(cub, Keyword::Flying));
    let s = grow(&resolve_top(&s), P0);
    assert_eq!(s.stack.len(), 1, "only the first time this turn");
    let s = advance_until(&resolve_top(&s), |s| {
        s.turn.active_player == P1 && s.turn.step == Step::PrecombatMain
    });
    let s = plenty(Scenario::new(), P1).add_to(&s);
    let s = resolve_top(&grow(&s, P1));
    assert_eq!(plus(&s, cub), 3);
    assert!(s.has_keyword(cub, Keyword::Flying));
}

/// Chains of Custody exiles a nonland permanent until it leaves.
#[test]
fn chains_of_custody_holds_until_it_leaves() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[CHAINS_OF_CUSTODY, MURDER])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[HILL_GIANT, FOREST])
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let giant = bf(&s, P1, &HILL_GIANT);
    assert!(
        try_cast(
            &s,
            P0,
            &CHAINS_OF_CUSTODY,
            vec![Target::Object(giant)],
            Payment::from_pool()
        )
        .is_err(),
        "a creature you control"
    );
    let s = play(&s, P0, &CHAINS_OF_CUSTODY, vec![Target::Object(bear)]);
    let land = GameAction::ChooseTargets {
        player: P0,
        targets: vec![Target::Object(bf(&s, P1, &FOREST))],
    };
    assert!(apply(&s, land, &ApplyFlags::NONE).is_err());
    let s = if s.pending.is_some() {
        choose_targets(&s, P0, vec![Target::Object(giant)])
    } else {
        s
    };
    let s = resolve_top(&s);
    exiled(&s, &HILL_GIANT);
    let s = play(&s, P0, &MURDER, vec![Target::Object(bear)]);
    assert!(s.find_in_graveyard(P0, &CHAINS_OF_CUSTODY).is_some());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
}

/// Chains of Custody's ward: the opponent's spell is countered unless they
/// pay {2}.
#[test]
fn chains_of_custody_wards_the_creature() {
    let s = pool_for(Scenario::new(), P1, "{R}{2}")
        .active_player(P1)
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &CHAINS_OF_CUSTODY, P0, &BEAR_CUB)
        .hand(P1, &[SHOCK])
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    );
    let asked = resolve_top(&s);
    assert!(pay(&asked, P1, None).stack.is_empty());
    let paid = resolve_top(&pay(&asked, P1, Some(Payment::from_pool())));
    assert!(paid.find_on_battlefield(P0, &BEAR_CUB).is_none());
}

fn reprieves(s: &GameState) -> u32 {
    let magistrate = bf(s, P0, &MAGNANIMOUS_MAGISTRATE);
    s.object(magistrate)
        .unwrap()
        .counter(&CounterKind::Named("reprieve".into()))
}

/// Magnanimous Magistrate enters with five reprieve counters; a creature of
/// yours that dies comes back for its mana value in counters.
#[test]
fn magnanimous_magistrate_reprieves_a_creature() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[MAGNANIMOUS_MAGISTRATE, MURDER, MURDER])
        .battlefield(P0, &[HILL_GIANT, BEAR_CUB])
        .build();
    let s = play(&s, P0, &MAGNANIMOUS_MAGISTRATE, vec![]);
    assert_eq!(reprieves(&s), 5);
    let kill = |s: &GameState, card: &OracleId| {
        play(s, P0, &MURDER, vec![Target::Object(bf(s, P0, card))])
    };
    // Hill Giant's mana value is 4.
    let asked = resolve_top(&kill(&s, &HILL_GIANT));
    let declined = option(&asked, P0, 1);
    assert_eq!(reprieves(&declined), 5);
    assert!(declined.find_in_graveyard(P0, &HILL_GIANT).is_some());
    let s = option(&asked, P0, 0);
    assert_eq!(reprieves(&s), 1);
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some());
    // One counter left can't pay for the Bear Cub's 2.
    let s = resolve_top(&kill(&s, &BEAR_CUB));
    assert!(s.pending.is_none() && s.stack.is_empty());
    assert_eq!(reprieves(&s), 1);
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
}

/// Magnanimous Magistrate: nothing for a token, a mana value of 0 or an
/// opponent's creature; dying together with the others, it can't pay.
#[test]
fn magnanimous_magistrate_ignores_tokens_and_free_creatures() {
    let bear_token = CardDefinition::creature_token("Bear", &[Color::Green], &["Bear"], 2, 2);
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[MURDER, WRATH_OF_GOD])
        .battlefield(P0, &[MAGNANIMOUS_MAGISTRATE, MEMNITE, BEAR_CUB])
        .counters(
            P0,
            &MAGNANIMOUS_MAGISTRATE,
            CounterKind::Named("reprieve".into()),
            5,
        )
        .battlefield(P1, &[BEAR_CUB])
        .permanent(P0, bear_token)
        .build();
    let token = s
        .permanents_controlled_by(P0)
        .into_iter()
        .find(|id| s.object(*id).unwrap().card.is_token)
        .unwrap();
    for quiet in [bf(&s, P0, &MEMNITE), bf(&s, P1, &BEAR_CUB), token] {
        let s = play(&s, P0, &MURDER, vec![Target::Object(quiet)]);
        assert!(s.stack.is_empty());
    }
    let s = play(&s, P0, &WRATH_OF_GOD, vec![]);
    assert_eq!(s.stack.len(), 1, "it sees the Bear Cub die with it");
    let s = resolve_top(&s);
    assert!(s.pending.is_none());
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
}

/// Preston, the Vanisher: a creature that enters without being cast is
/// copied as a 0/1 white Illusion with its abilities; the token, and a cast
/// creature, aren't.
#[test]
fn preston_conjures_an_illusion() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[PRESTON_THE_VANISHER, SERRA_ANGEL])
        .hand(P0, &[CLOUDSHIFT, BEAR_CUB])
        .build();
    let cast_bear = play(&s, P0, &BEAR_CUB, vec![]);
    assert!(cast_bear.stack.is_empty());
    let angel = bf(&s, P0, &SERRA_ANGEL);
    let s = play(&s, P0, &CLOUDSHIFT, vec![Target::Object(angel)]);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert!(s.stack.is_empty(), "the token doesn't trigger it again");
    let token = s
        .permanents_controlled_by(P0)
        .into_iter()
        .find(|id| s.object(*id).unwrap().card.is_token)
        .unwrap();
    assert_eq!(pt(&s, token), (0, 1));
    let c = s.characteristics(token).unwrap();
    assert_eq!(c.name, "Serra Angel");
    assert_eq!(c.colors, vec![Color::White]);
    assert!(c.has_subtype("Illusion") && !c.has_subtype("Angel"));
    assert!(s.has_keyword(token, Keyword::Flying));
}

/// Preston: a green creature's copy is white; sacrificing five Illusions
/// exiles a nonland permanent, four aren't enough.
#[test]
fn preston_makes_a_permanent_vanish() {
    let with = |n: usize| {
        (0..n)
            .fold(pool_for(Scenario::new(), P0, "{1}{W}"), |s, _| {
                let c = [Color::White];
                s.permanent(
                    P0,
                    CardDefinition::creature_token("Illusion", &c, &["Illusion"], 0, 1),
                )
            })
            .battlefield(P0, &[PRESTON_THE_VANISHER])
            .battlefield(P1, &[HILL_GIANT, FOREST])
            .build()
    };
    let vanish = |s: &GameState, at: &OracleId| {
        let preston = bf(s, P0, &PRESTON_THE_VANISHER);
        let i = ability_index(s, preston, "Sacrifice five");
        let payment = Payment {
            additional: s
                .permanents_controlled_by(P0)
                .into_iter()
                .filter(|id| *id != preston)
                .map(AdditionalCost::Sacrifice)
                .collect(),
            ..Payment::from_pool()
        };
        let at = Target::Object(bf(s, P1, at));
        activate(s, P0, preston, i, vec![at], payment)
    };
    assert!(vanish(&with(4), &HILL_GIANT).is_err());
    assert!(vanish(&with(5), &FOREST).is_err());
    let s = vanish(&with(5), &HILL_GIANT).unwrap();
    assert_eq!(s.permanents_controlled_by(P0).len(), 1);
    exiled(&resolve_top(&s), &HILL_GIANT);
}

/// Preston: a reanimated green creature is copied in white.
#[test]
fn preston_paints_the_copy_white() {
    let s = pool_for(Scenario::new(), P0, "{B}")
        .battlefield(P0, &[PRESTON_THE_VANISHER])
        .graveyard(P0, &[GIANT_LADYBUG])
        .hand(P0, &[REANIMATE])
        .build();
    let bug = s.find_in_graveyard(P0, &GIANT_LADYBUG).unwrap();
    let mut s = play(&s, P0, &REANIMATE, vec![Target::Object(bug)]);
    // Preston's trigger and the Ladybug's own search ("you may": no), and
    // the copy's search in turn.
    for _ in 0..6 {
        s = match s.pending {
            Some(_) => option(&s, P0, 0),
            None if s.stack.is_empty() => break,
            None => resolve_top(&s),
        };
    }
    let token = s
        .permanents_controlled_by(P0)
        .into_iter()
        .find(|id| s.object(*id).unwrap().card.is_token)
        .unwrap();
    let c = s.characteristics(token).unwrap();
    assert_eq!(c.colors, vec![Color::White]);
    assert_eq!(pt(&s, token), (0, 1));
    assert!(s.has_keyword(token, Keyword::Reach));
}

/// Agrus Kos, Eternal Soldier: "whenever Agrus Kos becomes the target of an
/// ability that targets only it, you may pay {1}{R/W}. If you do, copy that
/// ability for each other creature you control that ability could target";
/// declined, only the original resolves; a spell doesn't count.
#[test]
fn agrus_kos_shares_an_ability_he_is_the_target_of() {
    let drum = CardDefinition::artifact(OracleId::new("test-drum"), "Drum", "{0}").with_ability(
        Ability::activated(vec![], vec![TargetSpec::creature()], Effect::pump(0, 1, 1))
            .with_text("Target creature gets +1/+1 until end of turn."),
    );
    let s = Scenario::new()
        .battlefield(P0, &[AGRUS_KOS_ETERNAL_SOLDIER, GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P1, &[BEAR_CUB])
        .permanent(P0, drum)
        .hand(P0, &[GIANT_GROWTH])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Green, 1)
        .build();
    let kos = bf(&s, P0, &AGRUS_KOS_ETERNAL_SOLDIER);
    let sizes = |s: &GameState| {
        [&AGRUS_KOS_ETERNAL_SOLDIER, &GRIZZLY_BEARS, &HILL_GIANT].map(|c| pt(s, bf(s, P0, c)).0)
    };
    let drum = s.find_on_battlefield_named(P0, "Drum").unwrap();
    let targeted = activate(
        &s,
        P0,
        drum,
        0,
        vec![Target::Object(kos)],
        Payment::default(),
    );
    let asked = resolve_top(&targeted.unwrap());
    let declined = resolve_stack(&pay(&asked, P0, None));
    assert_eq!(sizes(&declined), [4, 2, 3]);
    let paid = resolve_stack(&pay(&asked, P0, Some(Payment::from_pool())));
    assert_eq!(sizes(&paid), [4, 3, 4]);
    assert_eq!(pt(&paid, bf(&paid, P1, &BEAR_CUB)), (2, 2));
    // Another creature's targeting, or a spell's, doesn't trigger it.
    let bears = vec![Target::Object(bf(&s, P0, &GRIZZLY_BEARS))];
    let other = activate(&s, P0, drum, 0, bears, Payment::default()).unwrap();
    assert_eq!(other.stack.len(), 1);
    let kos = vec![Target::Object(kos)];
    let spell = cast(&s, P0, &GIANT_GROWTH, kos, Payment::from_pool());
    assert_eq!(spell.stack.len(), 1);
}

/// Lita, Mechanical Engineer: a 5/5 flying Zeppelin with crew 3, and "at the
/// beginning of your end step, untap each other artifact creature you
/// control": not itself, nor an artifact that isn't a creature then.
#[test]
fn lita_builds_a_zeppelin_and_untaps_artifact_creatures() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[LITA_MECHANICAL_ENGINEER, HILL_GIANT, SOL_RING])
        .battlefield_tapped(P0, &[ORNITHOPTER, GRIZZLY_BEARS])
        .unknown_library(P0, 3)
        .build();
    let s = use_ability(&s, P0, &LITA_MECHANICAL_ENGINEER, "Zeppelin", vec![]).unwrap();
    let s = resolve_top(&s);
    let ship = s.find_on_battlefield_named(P0, "Zeppelin").unwrap();
    assert!(!s.characteristics(ship).unwrap().is_creature());
    let crew = tapping(&[bf(&s, P0, &HILL_GIANT)]);
    let i = ability_index(&s, ship, "Crew 3");
    let flying = resolve_top(&activate(&s, P0, ship, i, vec![], crew).unwrap());
    assert!(flying.characteristics(ship).unwrap().is_creature());
    assert_eq!(pt(&flying, ship), (5, 5));
    assert!(flying.has_keyword(ship, Keyword::Flying));
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    let tapped = |c: &OracleId| s.object(bf(&s, P0, c)).unwrap().tapped;
    assert!(!tapped(&ORNITHOPTER));
    assert!(tapped(&GRIZZLY_BEARS), "no artifact");
    assert!(tapped(&LITA_MECHANICAL_ENGINEER), "not itself");
}
