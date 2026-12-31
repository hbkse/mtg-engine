//! Behaviour tests for the black Mystery Booster Commander (MBC) cards: each
//! test plays the card and checks the result against its Oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// The tokens `p` controls with this name.
fn tokens(s: &GameState, p: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == p && o.card.is_token && o.card.name.starts_with(name))
        .map(|o| o.id)
        .collect()
}

fn counters(s: &GameState, id: ObjectId, kind: &CounterKind) -> u32 {
    s.object(id).unwrap().counter(kind)
}

#[test]
fn boss_uramon_arms_attacking_ninjas_and_rogues() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                BOSS_URAMON_SHADOWS_REACH,
                NINJA_OF_THE_DEEP_HOURS,
                GRIZZLY_BEARS,
            ],
        )
        .unknown_library(P0, 5)
        .build();
    let boss = bf(&s, P0, &BOSS_URAMON_SHADOWS_REACH);
    let ninja = bf(&s, P0, &NINJA_OF_THE_DEEP_HOURS);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert!(s.has_keyword(boss, Keyword::Shadow));
    assert!(!s.has_keyword(ninja, Keyword::Deathtouch), "not attacking");
    let s = attack(&to_declare_attackers(&s), P0, &[boss, ninja, bears], P1);
    assert!(s.has_keyword(boss, Keyword::Deathtouch));
    assert!(s.has_keyword(ninja, Keyword::Deathtouch));
    assert!(!s.has_keyword(bears, Keyword::Deathtouch));
    let mut s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && (s.pending.is_some() || !s.stack.is_empty())
    });
    while !s.stack.is_empty() || s.pending.is_some() {
        s = if s.pending.is_some() {
            option(&s, P0, 0)
        } else {
            resolve_top(&s)
        };
    }
    let rats = tokens(&s, P0, "Rat Rogue");
    assert_eq!(rats.len(), 1, "one for both of them");
    assert_eq!(pt(&s, rats[0]), (1, 1));

    // The Bears alone: nothing.
    let s = Scenario::new()
        .battlefield(P0, &[BOSS_URAMON_SHADOWS_REACH, GRIZZLY_BEARS])
        .build();
    let s = hit_unblocked(&s, bf(&s, P0, &GRIZZLY_BEARS));
    assert!(s.stack.is_empty());
}

#[test]
fn istvan_attacks_unharmed_by_creatures_and_grows_as_theirs_die() {
    let s = Scenario::new()
        .battlefield(P0, &[ISTVAN_BUTCHER_OF_ELN, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, SAVANNAH_LIONS])
        .hand(P0, &[MURDER, MURDER, LIGHTNING_BOLT])
        .mana(P0, ManaType::Black, 6)
        .mana(P0, ManaType::Red, 1)
        .build();
    let istvan = bf(&s, P0, &ISTVAN_BUTCHER_OF_ELN);
    let on = |s: &GameState, c: &OracleId, t: ObjectId| {
        resolve_stack(&cast(
            s,
            P0,
            c,
            vec![Target::Object(t)],
            Payment::from_pool(),
        ))
    };
    let grown = on(&s, &MURDER, bf(&s, P1, &SAVANNAH_LIONS));
    assert_eq!(pt(&grown, istvan), (3, 5));
    let grown = on(&grown, &MURDER, bf(&grown, P0, &GRIZZLY_BEARS));
    assert_eq!(pt(&grown, istvan), (3, 5), "your own creature");
    let bolted = on(&s, &LIGHTNING_BOLT, istvan);
    assert!(
        bolted
            .find_in_graveyard(P0, &ISTVAN_BUTCHER_OF_ELN)
            .is_some(),
        "damage from a spell isn't prevented"
    );

    let s = to_declare_attackers(&s);
    assert!(try_declare_attack(&s, P0, &[], P1).is_err(), "must attack");
    let s = to_declare_blockers(&attack(&s, P0, &[istvan], P1));
    let s = block(&s, P1, bf(&s, P1, &HILL_GIANT), istvan);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(s.object(istvan).unwrap().damage, 0);
}

#[test]
fn kuroki_offers_four_cards_for_a_look_at_their_hand() {
    let build = || {
        Scenario::new()
            .battlefield(P0, &[KUROKI_THIEF_OF_TALENTS])
            .hand(P1, &[GRIZZLY_BEARS])
            .library(P1, &[LIGHTNING_BOLT, FOREST, FOREST, FOREST])
            .step(Step::PostcombatMain)
            .build()
    };
    let mut s = advance_until(&build(), |s| {
        s.turn.step == Step::End && (s.pending.is_some() || !s.stack.is_empty())
    });
    if s.pending.is_some() {
        s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    }
    let s = resolve_top(&s);
    let kuroki = bf(&s, P0, &KUROKI_THIEF_OF_TALENTS);
    let refused = option(&s, P1, 1);
    assert_eq!(pt(&refused, kuroki), (6, 6));
    assert_eq!(refused.player(P1).hand.len(), 1);

    let s = option(&s, P1, 0);
    assert_eq!(s.player(P1).hand.len(), 5);
    assert_eq!(counters(&s, kuroki, &CounterKind::PlusOnePlusOne), 0);
    let bears = s.find_in_hand(P1, &GRIZZLY_BEARS).unwrap();
    let cast = cast_from(&s, P0, bears, vec![], free()).unwrap();
    assert!(cast.pending.is_none(), "one spell");
    let cast = resolve_top(&cast);
    assert!(cast.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(cast.player(P1).hand.len(), 4);
}

#[test]
fn miss_highwater_trades_a_hand_for_a_contract() {
    let contract = CounterKind::Named("contract".into());
    let has = |s: &GameState| s.player(P1).counters.get(&contract).copied().unwrap_or(0);
    let build = |contracts: u32| {
        let mut s = Scenario::new()
            .battlefield(P0, &[MISS_HIGHWATER])
            .hand(P1, &[GRIZZLY_BEARS, FOREST])
            .unknown_library(P1, 9)
            .build();
        if contracts > 0 {
            s.players[1].counters.insert(contract.clone(), contracts);
        }
        let demon = bf(&s, P0, &MISS_HIGHWATER);
        hit_unblocked(&s, demon)
    };
    let s = build(0);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let signed = option(&s, P1, 0);
    assert_eq!(signed.player(P1).graveyard.len(), 2);
    assert_eq!(signed.player(P1).hand.len(), 7);
    assert_eq!(has(&signed), 1);
    let refused = option(&s, P1, 1);
    assert_eq!((refused.player(P1).hand.len(), has(&refused)), (2, 0));
    assert!(build(1).stack.is_empty(), "they already have a contract");
}

#[test]
fn olinda_leaves_a_lasting_odor() {
    let odor = CounterKind::Named("odor".into());
    let s = Scenario::new()
        .hand(P0, &[OLINDA_THE_OBLIVIOUS, MURDER])
        .battlefield(P0, &[VAMPIRE_HEXMAGE])
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 7)
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = play(&s, P0, &OLINDA_THE_OBLIVIOUS, vec![]);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(giant)]));
    assert_eq!(counters(&s, giant, &odor), 1);
    // The ability is the creature's: its controller loses the life, even
    // after Olinda is gone.
    let olinda = bf(&s, P0, &OLINDA_THE_OBLIVIOUS);
    let s = play(&s, P0, &MURDER, vec![Target::Object(olinda)]);
    let upkeep = |s: &GameState| {
        let turn = s.turn.number;
        advance_until(s, |s| s.turn.number > turn && s.turn.step == Step::Upkeep)
    };
    let theirs = upkeep(&s);
    assert_eq!(theirs.stack.len(), 1);
    let theirs = resolve_top(&theirs);
    assert_eq!((theirs.player(P0).life, theirs.player(P1).life), (20, 18));
    // Without the counter, the ability is gone.
    let hexed = resolve_top(
        &use_ability(
            &s,
            P0,
            &VAMPIRE_HEXMAGE,
            "Sacrifice",
            vec![Target::Object(giant)],
        )
        .unwrap(),
    );
    assert_eq!(counters(&hexed, giant, &odor), 0);
    assert!(upkeep(&hexed).stack.is_empty());

    // Attacking: a creature that already smells can't be chosen.
    let s = Scenario::new()
        .battlefield(P0, &[OLINDA_THE_OBLIVIOUS])
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS])
        .counters(P1, &HILL_GIANT, odor.clone(), 1)
        .step(Step::DeclareAttackers)
        .build();
    let (olinda, giant) = (bf(&s, P0, &OLINDA_THE_OBLIVIOUS), bf(&s, P1, &HILL_GIANT));
    let s = attack(&s, P0, &[olinda], P1);
    let pick = |t| GameAction::ChooseTargets {
        player: P0,
        targets: vec![Target::Object(t)],
    };
    assert!(apply(&s, pick(giant), &ApplyFlags::NONE).is_err());
    let s = resolve_top(&act(&s, pick(bf(&s, P1, &GRIZZLY_BEARS))));
    assert_eq!(counters(&s, bf(&s, P1, &GRIZZLY_BEARS), &odor), 1);
}

#[test]
fn thomil_makes_zombies_mana_and_a_demon() {
    let s = Scenario::new()
        .battlefield(P0, &[THOMIL_THE_DESTROYER, GRIZZLY_BEARS])
        .counters(P0, &THOMIL_THE_DESTROYER, CounterKind::Loyalty, 1)
        .build();
    let run =
        |f: &str| resolve_top(&use_ability(&s, P0, &THOMIL_THE_DESTROYER, f, vec![]).unwrap());
    let zombie = run("Zombie");
    assert_eq!(pt(&zombie, tokens(&zombie, P0, "Zombie")[0]), (2, 2));

    let asked = run("sacrifice a creature");
    let bears = bf(&asked, P0, &GRIZZLY_BEARS);
    let paid = choose(&asked, P0, vec![bears]);
    assert!(paid.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(paid.player(P0).mana_pool.get(ManaType::Black), 3);
    let kept = choose(&asked, P0, vec![]);
    assert_eq!(kept.player(P0).mana_pool.total(), 0);

    let demon = run("Lord of the Pit");
    let demon = (bf(&demon, P0, &LORD_OF_THE_PIT), demon);
    assert_eq!(pt(&demon.1, demon.0), (7, 7));
    assert!(demon.1.object(demon.0).unwrap().card.is_token);
}

#[test]
fn valko_gives_your_phyrexian_creatures_menace_and_lifelink() {
    let s = Scenario::new()
        .battlefield(P0, &[VALKO_INDORIAN, ICHORCLAW_MYR])
        .battlefield(P1, &[ICHORCLAW_MYR])
        .build();
    let has = |id| s.has_keyword(id, Keyword::Menace) && s.has_keyword(id, Keyword::Lifelink);
    assert!(has(bf(&s, P0, &ICHORCLAW_MYR)));
    assert!(!has(bf(&s, P0, &VALKO_INDORIAN)), "a Human Wizard");
    assert!(!has(bf(&s, P1, &ICHORCLAW_MYR)));
}

/// Sahir: its upkeep trigger works from the command zone too, where the
/// other doesn't, and from nowhere else.
#[test]
fn sahir_deals_damage_from_the_command_zone() {
    let s = Scenario::new()
        .command_zone(P0, &[SAHIR_VISITOR_IN_DARKNESS])
        .library(P0, &[FOREST; 9]);
    let s = resolve_top(&at_upkeep_of(s, P0));
    assert_eq!((s.player(P0).life, s.stack.len()), (19, 0));
    let s = Scenario::new()
        .graveyard(P0, &[SAHIR_VISITOR_IN_DARKNESS])
        .library(P0, &[FOREST; 9]);
    assert!(at_upkeep_of(s, P0).stack.is_empty());
}

#[test]
fn sahir_grows_from_exactly_one_damage_or_life() {
    let s = at_upkeep_of(
        plenty(Scenario::new(), P0)
            .battlefield(P0, &[SAHIR_VISITOR_IN_DARKNESS, MANA_CONFLUENCE])
            .hand(P0, &[PHYREXIAN_RAGER, SIGN_IN_BLOOD])
            .library(P0, &[FOREST; 9]),
        P0,
    );
    let sahir = bf(&s, P0, &SAHIR_VISITOR_IN_DARKNESS);
    let size = |s: &GameState| pt(s, sahir).0;
    // 1 damage in the upkeep: a counter.
    let s = resolve_top(&s);
    assert_eq!((s.player(P0).life, s.stack.len()), (19, 1));
    let s = resolve_top(&s);
    assert_eq!(size(&s), 4);
    let s = advance_until(&s, |s| s.turn.step == Step::PrecombatMain);
    // Life paid isn't lost to an ability.
    let land = bf(&s, P0, &MANA_CONFLUENCE);
    let s = activate_for_mana(&s, P0, land, 0, Payment::default(), ManaType::Black).unwrap();
    assert_eq!((s.player(P0).life, s.stack.len()), (18, 0));
    // 2 life isn't exactly 1.
    let mut s = s;
    for mana in [ManaType::Black, ManaType::Colorless] {
        s.player_mut(P0).mana_pool.add(mana, 9);
    }
    let s = play(&s, P0, &SIGN_IN_BLOOD, vec![Target::Player(P0)]);
    assert_eq!((s.player(P0).life, s.stack.len()), (16, 0));
    // The second time in a turn, a card too: the Rager's, then Sahir's.
    let s = resolve_top(&play(&s, P0, &PHYREXIAN_RAGER, vec![]));
    let hand = s.player(P0).hand.len();
    assert_eq!((s.player(P0).life, s.stack.len()), (15, 1));
    let s = resolve_top(&s);
    assert_eq!(size(&s), 5);
    assert_eq!(s.player(P0).hand.len(), hand + 1);
}

/// Sahir: where it is matters only as the ability triggers (its own words;
/// rule 603.4 checks an "if" again, and there's none).
#[test]
fn sahir_deals_its_damage_even_once_its_gone() {
    let s = Scenario::new()
        .battlefield(P0, &[SAHIR_VISITOR_IN_DARKNESS])
        .hand(P0, &[UNSUMMON]);
    let mut s = at_upkeep_of(s, P0);
    s.player_mut(P0).mana_pool.add(ManaType::Blue, 1);
    let sahir = bf(&s, P0, &SAHIR_VISITOR_IN_DARKNESS);
    let s = play(&s, P0, &UNSUMMON, vec![Target::Object(sahir)]);
    assert!(s.object(sahir).is_none());
    assert_eq!(resolve_top(&s).player(P0).life, 19);
}
