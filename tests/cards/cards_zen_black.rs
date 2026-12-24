//! Behaviour tests for the black Zendikar (ZEN) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text and rulings.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn kicked(extra: Vec<AdditionalCost>) -> Payment {
    let mut additional = vec![AdditionalCost::Kicker { times: 1 }];
    additional.extend(extra);
    Payment {
        additional,
        ..Payment::from_pool()
    }
}

fn modes(
    s: &GameState,
    card: &OracleId,
    modes: Vec<usize>,
    targets: Vec<Target>,
) -> Result<GameState, InvalidAction> {
    let id = s.find_in_hand(P0, card).unwrap();
    apply(
        s,
        GameAction::cast(P0, id)
            .targets(targets)
            .payment(Payment::from_pool())
            .modes(modes)
            .build(),
        &ApplyFlags::NONE,
    )
}

/// Can `blocker` block `attacker` when P0's `attacker` is declared against
/// P1?
fn can_block(s: &GameState, blocker: ObjectId, attacker: ObjectId) -> bool {
    let t = advance_until(&attack(s, P0, &[attacker], P1), |s| {
        s.turn.step == Step::DeclareBlockers
    });
    try_declare_blocks(&t, P1, &[(blocker, attacker)]).is_ok()
}

/// Bala Ged Thief: the target player reveals as many cards as you control
/// Allies, you choose one of them and they discard it.
#[test]
fn bala_ged_thief_discards_one_of_the_revealed_cards() {
    let setup = |allies: &[OracleId]| {
        Scenario::new()
            .battlefield(P0, allies)
            .hand(P0, &[BALA_GED_THIEF])
            .hand(P1, &[FOREST, ISLAND, SWAMP])
            .mana(P0, ManaType::Black, 1)
            .mana(P0, ManaType::Colorless, 3)
            .build()
    };
    for (allies, revealed) in [(vec![], 1usize), (vec![UMARA_RAPTOR], 2)] {
        let s = setup(&allies);
        let mut t = resolve_top(&cast(&s, P0, &BALA_GED_THIEF, vec![], Payment::from_pool()));
        // Resolve the other Ally's own trigger first when there is one.
        for _ in 0..6 {
            t = match t.pending.clone() {
                Some(Decision::TriggerTargets { player, .. }) => {
                    choose_targets(&t, player, vec![Target::Player(P1)])
                }
                None if !t.stack.is_empty() => resolve_top(&t),
                _ => break,
            };
        }
        // Raptor's optional counter, if any, is declined.
        if let Some(Decision::EffectChoice {
            choice: EffectChoice::Optional { .. },
            player,
            ..
        }) = t.pending.clone()
        {
            t = settle(&option(&t, player, 0));
        }
        let Some(Decision::EffectChoice {
            player: P1,
            choice:
                EffectChoice::ChooseObjects {
                    candidates, count, ..
                },
            ..
        }) = t.pending.clone()
        else {
            panic!("expected P1 to reveal, got {:?}", t.pending);
        };
        assert_eq!(count, revealed, "{} Allies", allies.len() + 1);
        let shown: Vec<ObjectId> = candidates.iter().copied().take(count).collect();
        let t = choose(&t, P1, shown.clone());
        // The caster picks one of the revealed cards (no choice with one).
        let t = if revealed > 1 {
            let Some(Decision::EffectChoice {
                player: P0,
                choice: EffectChoice::ChooseObjects { candidates, .. },
                ..
            }) = t.pending.clone()
            else {
                panic!("expected P0 to choose, got {:?}", t.pending);
            };
            assert_eq!(candidates.len(), revealed);
            choose(&t, P0, vec![shown[0]])
        } else {
            t
        };
        let t = settle(&t);
        assert_eq!(t.player(P1).hand.len(), 2, "exactly one card discarded");
        assert_eq!(t.player(P1).graveyard.len(), 1);
    }
}

/// Blood Tribute: half their life, rounded up; kicked (tapping a Vampire)
/// you gain that much.
#[test]
fn blood_tribute_halves_life_and_drains_when_kicked() {
    let s = Scenario::new()
        .battlefield(P0, &[GUUL_DRAZ_VAMPIRE])
        .hand(P0, &[BLOOD_TRIBUTE])
        .life(P1, 19)
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let vamp = bf(&s, P0, &GUUL_DRAZ_VAMPIRE);
    let t = resolve_top(&cast(
        &s,
        P0,
        &BLOOD_TRIBUTE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!((t.player(P1).life, t.player(P0).life), (9, 20));
    let t = resolve_top(&cast(
        &s,
        P0,
        &BLOOD_TRIBUTE,
        vec![Target::Player(P1)],
        kicked(vec![AdditionalCost::Tap(vec![vamp])]),
    ));
    assert_eq!((t.player(P1).life, t.player(P0).life), (9, 30));
    assert!(t.object(vamp).unwrap().tapped);
}

/// Bloodchief Ascension: a quest counter at an end step if an opponent lost
/// 2 or more life this turn; with three counters, a card going to an
/// opponent's graveyard lets you drain 2.
#[test]
fn bloodchief_ascension_counts_and_drains() {
    let quest = CounterKind::Named("quest".into());
    let setup = |counters: u32| {
        Scenario::new()
            .battlefield(P0, &[BLOODCHIEF_ASCENSION])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .counters(P0, &BLOODCHIEF_ASCENSION, quest.clone(), counters)
            .hand(P0, &[LIGHTNING_BOLT])
            .mana(P0, ManaType::Red, 1)
            .unknown_library(P0, 10)
            .unknown_library(P1, 10)
            .build()
    };
    let bolt_face = |s: &GameState| {
        resolve_top(&cast(
            s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        ))
    };
    // The opponent lost 3 life: a counter at the end step.
    let s = setup(0);
    let a = bf(&s, P0, &BLOODCHIEF_ASCENSION);
    let t = bolt_face(&s);
    let t = advance_until(&t, |s| !s.stack.is_empty() && s.turn.step == Step::End);
    let t = settle(&option(&resolve_top(&t), P0, 1));
    assert_eq!(t.object(a).unwrap().counter(&quest), 1);
    // No life lost: no trigger.
    let s = setup(0);
    let t = advance_until(&s, |s| s.turn.step == Step::End);
    assert!(t.stack.is_empty());
    // Three counters: a card hitting the opponent's graveyard drains 2.
    let s = setup(3);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let t = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let t = settle(&t);
    let t = settle(&option(&t, P0, 1));
    assert_eq!((t.player(P1).life, t.player(P0).life), (18, 22));
    // Two counters: nothing.
    let s = setup(2);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let t = settle(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(t.pending.is_none());
    assert_eq!((t.player(P1).life, t.player(P0).life), (20, 20));
}

/// Bog Tatters: swampwalk (unblockable while the defender controls a Swamp).
#[test]
fn bog_tatters_has_swampwalk() {
    let run = |theirs: OracleId| {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[BOG_TATTERS])
            .battlefield(P1, &[GRIZZLY_BEARS, theirs])
            .unknown_library(P0, 10)
            .unknown_library(P1, 10)
            .build();
        let a = bf(&s, P0, &BOG_TATTERS);
        let b = bf(&s, P1, &GRIZZLY_BEARS);
        can_block(&s, b, a)
    };
    assert!(run(FOREST));
    assert!(!run(SWAMP));
}

/// Crypt Ripper: haste, and {B}: +1/+1 each time.
#[test]
fn crypt_ripper_pumps() {
    let s = Scenario::new()
        .battlefield(P0, &[CRYPT_RIPPER])
        .mana(P0, ManaType::Black, 2)
        .build();
    let c = bf(&s, P0, &CRYPT_RIPPER);
    assert!(s.has_keyword(c, Keyword::Haste));
    let i = ability_index(&s, c, "+1/+1");
    let t = resolve_top(&activate(&s, P0, c, i, vec![], Payment::from_pool()).unwrap());
    let t = resolve_top(&activate(&t, P0, c, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((t.power(c), t.toughness(c)), (Some(4), Some(4)));
}

/// Desecrated Earth: destroy a land; its controller discards a card.
#[test]
fn desecrated_earth_destroys_a_land_and_discards() {
    let s = Scenario::new()
        .battlefield(P1, &[FOREST])
        .hand(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[DESECRATED_EARTH])
        .mana(P0, ManaType::Black, 5)
        .build();
    let forest = bf(&s, P1, &FOREST);
    assert!(
        try_cast(
            &s,
            P0,
            &DESECRATED_EARTH,
            vec![Target::Object(forest)],
            Payment::from_pool()
        )
        .is_ok()
    );
    let t = settle(&cast(
        &s,
        P0,
        &DESECRATED_EARTH,
        vec![Target::Object(forest)],
        Payment::from_pool(),
    ));
    assert!(t.find_on_battlefield(P1, &FOREST).is_none());
    assert!(t.player(P1).hand.is_empty());
    assert!(t.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert!(t.find_in_graveyard(P1, &FOREST).is_some());
}

/// Feast of Blood: castable only with two or more Vampires; destroys a
/// creature and gains 4.
#[test]
fn feast_of_blood_needs_two_vampires() {
    let setup = |vampires: usize| {
        let all = [GUUL_DRAZ_VAMPIRE, MALAKIR_BLOODWITCH];
        Scenario::new()
            .battlefield(P0, &all[..vampires])
            .battlefield(P1, &[HILL_GIANT])
            .hand(P0, &[FEAST_OF_BLOOD])
            .mana(P0, ManaType::Black, 2)
            .build()
    };
    let s = setup(1);
    let giant = bf(&s, P1, &HILL_GIANT);
    assert!(
        try_cast(
            &s,
            P0,
            &FEAST_OF_BLOOD,
            vec![Target::Object(giant)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = setup(2);
    let t = resolve_top(&cast(
        &s,
        P0,
        &FEAST_OF_BLOOD,
        vec![Target::Object(giant_of(&s))],
        Payment::from_pool(),
    ));
    assert!(t.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert_eq!(t.player(P0).life, 24);
}

fn giant_of(s: &GameState) -> ObjectId {
    bf(s, P1, &HILL_GIANT)
}

/// Grim Discovery: one or both of a creature card and a land card from your
/// graveyard; a mode needs a legal target.
#[test]
fn grim_discovery_modes() {
    let s = Scenario::new()
        .graveyard(P0, &[GRIZZLY_BEARS, FOREST])
        .hand(P0, &[GRIM_DISCOVERY])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let both = resolve_top(
        &modes(
            &s,
            &GRIM_DISCOVERY,
            vec![0, 1],
            vec![Target::Object(bears), Target::Object(forest)],
        )
        .unwrap(),
    );
    assert!(both.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(both.find_in_hand(P0, &FOREST).is_some());
    let only_land =
        resolve_top(&modes(&s, &GRIM_DISCOVERY, vec![1], vec![Target::Object(forest)]).unwrap());
    assert!(only_land.find_in_hand(P0, &FOREST).is_some());
    assert!(only_land.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    // The creature mode can't take a land.
    assert!(modes(&s, &GRIM_DISCOVERY, vec![0], vec![Target::Object(forest)]).is_err());
    // No land card in the graveyard: that mode is unavailable.
    let s = Scenario::new()
        .graveyard(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[GRIM_DISCOVERY])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    assert!(modes(&s, &GRIM_DISCOVERY, vec![1], vec![Target::Object(bears)]).is_err());
}

/// Guul Draz Specter: flying; +3/+3 while an opponent has no cards in hand;
/// combat damage to a player makes them discard.
#[test]
fn guul_draz_specter_punishes_the_opponents_hand() {
    let setup = |hand: &[OracleId]| {
        Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[GUUL_DRAZ_SPECTER])
            .hand(P1, hand)
            .unknown_library(P0, 10)
            .unknown_library(P1, 10)
            .build()
    };
    let s = setup(&[FOREST, ISLAND]);
    let sp = bf(&s, P0, &GUUL_DRAZ_SPECTER);
    assert!(s.has_keyword(sp, Keyword::Flying));
    assert_eq!((s.power(sp), s.toughness(sp)), (Some(2), Some(2)));
    let t = advance_until(&attack(&s, P0, &[sp], P1), |s| !s.stack.is_empty());
    let t = settle(&t);
    let t = if t.pending.is_some() {
        // The opponent chooses what to discard.
        let c = t.player(P1).hand[0];
        choose(&t, P1, vec![c])
    } else {
        t
    };
    assert_eq!(t.player(P1).life, 18);
    assert_eq!(t.player(P1).hand.len(), 1);
    assert_eq!(t.player(P1).graveyard.len(), 1);
    // An empty hand: a 5/5.
    let s = setup(&[]);
    let sp = bf(&s, P0, &GUUL_DRAZ_SPECTER);
    assert_eq!((s.power(sp), s.toughness(sp)), (Some(5), Some(5)));
}

/// Guul Draz Vampire: +2/+1 and intimidate while an opponent has 10 or
/// less life.
#[test]
fn guul_draz_vampire_gets_scary_at_ten_life() {
    for (life, scary) in [(11, false), (10, true), (3, true)] {
        let s = Scenario::new()
            .battlefield(P0, &[GUUL_DRAZ_VAMPIRE])
            .life(P1, life)
            .build();
        let v = bf(&s, P0, &GUUL_DRAZ_VAMPIRE);
        let expected = if scary { (3, 2) } else { (1, 1) };
        assert_eq!(
            (s.power(v), s.toughness(v)),
            (Some(expected.0), Some(expected.1)),
            "life {life}"
        );
        assert_eq!(s.has_keyword(v, Keyword::Intimidate), scary, "life {life}");
    }
}

/// Hagra Crocodile: can't block; landfall +2/+2 until end of turn.
#[test]
fn hagra_crocodile_cant_block_and_grows() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HAGRA_CROCODILE])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let croc = bf(&s, P1, &HAGRA_CROCODILE);
    assert!(!can_block(&s, croc, bears));
    let s = Scenario::new()
        .battlefield(P0, &[HAGRA_CROCODILE])
        .hand(P0, &[SWAMP])
        .build();
    let croc = bf(&s, P0, &HAGRA_CROCODILE);
    assert_eq!((s.power(croc), s.toughness(croc)), (Some(3), Some(1)));
    let t = settle(&play_land(&s, P0, &SWAMP));
    assert_eq!((t.power(croc), t.toughness(croc)), (Some(5), Some(3)));
}

/// Hagra Diabolist: you may have target player lose life equal to the
/// number of Allies you control.
#[test]
fn hagra_diabolist_drains_per_ally() {
    let setup = |allies: &[OracleId]| {
        Scenario::new()
            .battlefield(P0, allies)
            .hand(P0, &[HAGRA_DIABOLIST])
            .mana(P0, ManaType::Black, 1)
            .mana(P0, ManaType::Colorless, 4)
            .build()
    };
    for (allies, loss) in [(vec![], 1), (vec![ONDU_CLERIC, KAZANDU_BLADEMASTER], 3)] {
        let s = setup(&allies);
        let mut t = resolve_top(&cast(
            &s,
            P0,
            &HAGRA_DIABOLIST,
            vec![],
            Payment::from_pool(),
        ));
        for _ in 0..8 {
            t = match t.pending.clone() {
                Some(Decision::TriggerTargets { player, .. }) => {
                    choose_targets(&t, player, vec![Target::Player(P1)])
                }
                Some(Decision::EffectChoice {
                    choice: EffectChoice::Optional { text, .. },
                    player,
                    ..
                }) => {
                    // Take the drain, skip everyone else's optional extras.
                    let yes = text.as_deref().is_some_and(|t| t.contains("lose life"));
                    option(&t, player, usize::from(yes))
                }
                None if !t.stack.is_empty() => resolve_top(&t),
                _ => break,
            };
        }
        assert_eq!(
            t.player(P1).life,
            20 - loss,
            "{} other Allies",
            allies.len()
        );
    }
}

/// Halo Hunter: intimidate; destroys target Angel when it enters.
#[test]
fn halo_hunter_destroys_an_angel() {
    let s = Scenario::new()
        .battlefield(P1, &[EMERIA_ANGEL, GRIZZLY_BEARS])
        .hand(P0, &[HALO_HUNTER])
        .mana(P0, ManaType::Black, 3)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let angel = bf(&s, P1, &EMERIA_ANGEL);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let t = resolve_top(&cast(&s, P0, &HALO_HUNTER, vec![], Payment::from_pool()));
    assert!(
        apply(
            &t,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(bears)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let t = settle(&choose_targets(&t, P0, vec![Target::Object(angel)]));
    assert!(t.find_on_battlefield(P1, &EMERIA_ANGEL).is_none());
    assert!(t.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
    let h = bf(&t, P0, &HALO_HUNTER);
    assert!(t.has_keyword(h, Keyword::Intimidate));
    assert_eq!((t.power(h), t.toughness(h)), (Some(6), Some(3)));
}

/// Heartstabber Mosquito: flying; kicked, it destroys target creature.
#[test]
fn heartstabber_mosquito_kicked_destroys() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[HEARTSTABBER_MOSQUITO])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let t = resolve_top(&cast(
        &s,
        P0,
        &HEARTSTABBER_MOSQUITO,
        vec![],
        kicked(vec![]),
    ));
    let t = settle(&choose_targets(&t, P0, vec![Target::Object(giant)]));
    assert!(t.find_on_battlefield(P1, &HILL_GIANT).is_none());
    let m = bf(&t, P0, &HEARTSTABBER_MOSQUITO);
    assert!(t.has_keyword(m, Keyword::Flying));
    let t = resolve_top(&cast(
        &s,
        P0,
        &HEARTSTABBER_MOSQUITO,
        vec![],
        Payment::from_pool(),
    ));
    assert!(t.pending.is_none() && t.stack.is_empty());
    assert!(t.find_on_battlefield(P1, &HILL_GIANT).is_some());
}

/// Hideous End: destroys a nonblack creature and its controller loses 2.
#[test]
fn hideous_end_needs_a_nonblack_creature() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT, ROTTING_RATS])
        .hand(P0, &[HIDEOUS_END])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let rats = bf(&s, P1, &ROTTING_RATS);
    assert!(
        try_cast(
            &s,
            P0,
            &HIDEOUS_END,
            vec![Target::Object(rats)],
            Payment::from_pool()
        )
        .is_err()
    );
    let t = resolve_top(&cast(
        &s,
        P0,
        &HIDEOUS_END,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert!(t.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert_eq!(t.player(P1).life, 18);
}

/// Kalitas: {B}{B}{B},{T}: destroy a creature; if it dies you get a black
/// Vampire with its power and toughness (none if it survives).
#[test]
fn kalitas_makes_a_vampire_from_the_dead_creature() {
    let setup = |victim: OracleId| {
        Scenario::new()
            .battlefield(P0, &[KALITAS_BLOODCHIEF_OF_GHET])
            .battlefield(P1, &[victim])
            .mana(P0, ManaType::Black, 3)
            .build()
    };
    let s = setup(HILL_GIANT);
    let k = bf(&s, P0, &KALITAS_BLOODCHIEF_OF_GHET);
    let giant = bf(&s, P1, &HILL_GIANT);
    let t = settle(
        &activate(
            &s,
            P0,
            k,
            0,
            vec![Target::Object(giant)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(t.find_on_battlefield(P1, &HILL_GIANT).is_none());
    let tokens: Vec<ObjectId> = t
        .permanents()
        .filter(|o| o.card.name == "Vampire Token" && o.card.is_token)
        .map(|o| o.id)
        .collect();
    assert_eq!(tokens.len(), 1);
    assert_eq!(t.object(tokens[0]).unwrap().controller, P0);
    assert_eq!(
        (t.power(tokens[0]), t.toughness(tokens[0])),
        (Some(3), Some(3))
    );
    // An indestructible creature doesn't die: no token.
    let s = setup(SPEARBREAKER_BEHEMOTH);
    let k = bf(&s, P0, &KALITAS_BLOODCHIEF_OF_GHET);
    let b = bf(&s, P1, &SPEARBREAKER_BEHEMOTH);
    let t = settle(&activate(&s, P0, k, 0, vec![Target::Object(b)], Payment::from_pool()).unwrap());
    assert!(t.find_on_battlefield(P1, &SPEARBREAKER_BEHEMOTH).is_some());
    assert!(t.permanents().all(|o| o.card.name != "Vampire Token"));
}

/// Malakir Bloodwitch: flying, protection from white; each opponent loses
/// life equal to your Vampires and you gain that much.
#[test]
fn malakir_bloodwitch_drains_per_vampire() {
    for (others, drained) in [(vec![], 1), (vec![GUUL_DRAZ_VAMPIRE], 2)] {
        let s = Scenario::new()
            .battlefield(P0, &others)
            .hand(P0, &[MALAKIR_BLOODWITCH])
            .mana(P0, ManaType::Black, 2)
            .mana(P0, ManaType::Colorless, 3)
            .build();
        let t = settle(&resolve_top(&cast(
            &s,
            P0,
            &MALAKIR_BLOODWITCH,
            vec![],
            Payment::from_pool(),
        )));
        assert_eq!(t.player(P1).life, 20 - drained);
        assert_eq!(t.player(P0).life, 20 + drained);
    }
    let s = Scenario::new()
        .battlefield(P0, &[MALAKIR_BLOODWITCH])
        .hand(P1, &[PATH_TO_EXILE])
        .mana(P1, ManaType::White, 1)
        .active_player(P1)
        .build();
    let m = bf(&s, P0, &MALAKIR_BLOODWITCH);
    assert!(s.has_keyword(m, Keyword::Flying));
    assert!(
        try_cast(
            &s,
            P1,
            &PATH_TO_EXILE,
            vec![Target::Object(m)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Marsh Casualties: -1/-1 to the target player's creatures; kicked, -2/-2.
#[test]
fn marsh_casualties_shrinks_their_team() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
        .hand(P0, &[MARSH_CASUALTIES])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let mine = bf(&s, P0, &GRIZZLY_BEARS);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let t = settle(&cast(
        &s,
        P0,
        &MARSH_CASUALTIES,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!((t.power(bears), t.toughness(bears)), (Some(1), Some(1)));
    assert!(t.find_on_battlefield(P1, &SAVANNAH_LIONS).is_none());
    assert_eq!(t.power(mine), Some(2));
    let t = settle(&cast(
        &s,
        P0,
        &MARSH_CASUALTIES,
        vec![Target::Player(P1)],
        kicked(vec![]),
    ));
    assert!(t.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(t.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// Mindless Null: can't block unless you control a Vampire.
#[test]
fn mindless_null_blocks_only_with_a_vampire() {
    let setup = |extra: &[OracleId]| {
        Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[MINDLESS_NULL])
            .battlefield(P1, extra)
            .unknown_library(P0, 10)
            .unknown_library(P1, 10)
            .build()
    };
    let s = setup(&[]);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let null = bf(&s, P1, &MINDLESS_NULL);
    assert!(!can_block(&s, null, bears));
    let s = setup(&[GUUL_DRAZ_VAMPIRE]);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let null = bf(&s, P1, &MINDLESS_NULL);
    assert!(can_block(&s, null, bears));
}

// ----- Rulings ---------------------------------------------------------------

/// Bloodchief Ascension (rulings): the opponent losing exactly 2 life this
/// turn is enough for a quest counter; losing 1 isn't.
#[test]
fn zka_bloodchief_ascension_two_life_is_enough_one_isnt() {
    let prick = CardDefinition::instant(OracleId::new("test-prick"), "Prick", "{0}").spell(
        vec![TargetSpec::player()],
        Effect::LoseLife {
            player: PlayerRef::Target(0),
            amount: Amount::Fixed(1),
        },
    );
    let quest = CounterKind::Named("quest".into());
    // Shock: 2 life.
    let s = Scenario::new()
        .battlefield(P0, &[BLOODCHIEF_ASCENSION])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let a = bf(&s, P0, &BLOODCHIEF_ASCENSION);
    let t = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(t.player(P1).life, 18);
    let t = advance_until(&t, |s| !s.stack.is_empty() && s.turn.step == Step::End);
    let t = settle(&option(&resolve_top(&t), P0, 1));
    assert_eq!(t.object(a).unwrap().counter(&quest), 1);
    // One life: no trigger.
    let s = Scenario::new()
        .battlefield(P0, &[BLOODCHIEF_ASCENSION])
        .card_in_hand(P0, prick)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let card = s.find_in_hand_named(P0, "Prick").unwrap();
    let t = resolve_top(
        &cast_from(&s, P0, card, vec![Target::Player(P1)], Payment::default()).unwrap(),
    );
    assert_eq!(t.player(P1).life, 19);
    let t = advance_until(&t, |s| s.turn.step == Step::End);
    assert!(t.stack.is_empty());
}

/// Bloodchief Ascension (ruling): destroyed at the same time as a permanent
/// an opponent owns, it doesn't look back in time: no drain.
#[test]
fn zka_bloodchief_ascension_destroyed_with_the_card_doesnt_trigger() {
    // "Destroy all nonland permanents": one event.
    let cleanse = CardDefinition::sorcery(OracleId::new("test-cleanse"), "Cleanse", "{0}").spell(
        vec![],
        Effect::Destroy(Objects::Matching(
            ObjectFilter::permanent().not_type(CardType::Land),
        )),
    );
    let quest = CounterKind::Named("quest".into());
    let s = Scenario::new()
        .battlefield(P0, &[BLOODCHIEF_ASCENSION])
        .counters(P0, &BLOODCHIEF_ASCENSION, quest, 3)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .card_in_hand(P0, cleanse)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let card = s.find_in_hand_named(P0, "Cleanse").unwrap();
    let t = settle(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    assert!(t.find_in_graveyard(P0, &BLOODCHIEF_ASCENSION).is_some());
    assert!(t.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert!(t.pending.is_none() && t.stack.is_empty(), "no trigger");
    assert_eq!((t.player(P1).life, t.player(P0).life), (20, 20));
}

fn land_attack_blockers(s: &GameState, attacker: ObjectId, blocker: ObjectId) -> bool {
    let t = advance_until(
        &attack(&to_declare_attackers(s), P0, &[attacker], P1),
        |s| s.turn.step == Step::DeclareBlockers,
    );
    try_declare_blocks(&t, P1, &[(blocker, attacker)]).is_ok()
}

/// Bloodchief Ascension counts only turns on which one opponent lost 2 or
/// more life: exactly 2 counts, exactly 1 doesn't.
#[test]
fn bloodchief_ascension_two_life_counts_one_does_not() {
    let quest = CounterKind::Named("quest".into());
    let run = |card: OracleId, mana: &[(ManaType, u32)], targets: Vec<Target>| {
        let mut sc = Scenario::new()
            .battlefield(P0, &[BLOODCHIEF_ASCENSION])
            .hand(P0, std::slice::from_ref(&card))
            .unknown_library(P0, 10)
            .unknown_library(P1, 10);
        for (m, n) in mana {
            sc = sc.mana(P0, *m, *n);
        }
        let s = sc.build();
        let a = bf(&s, P0, &BLOODCHIEF_ASCENSION);
        let mut t = resolve_top(&cast(&s, P0, &card, targets, Payment::from_pool()));
        // Hagra Diabolist's own trigger: take the drain.
        for _ in 0..4 {
            t = match t.pending.clone() {
                Some(Decision::TriggerTargets { player, .. }) => {
                    choose_targets(&t, player, vec![Target::Player(P1)])
                }
                Some(Decision::EffectChoice {
                    choice: EffectChoice::Optional { .. },
                    player,
                    ..
                }) => option(&t, player, 1),
                None if !t.stack.is_empty() && t.turn.step != Step::End => resolve_top(&t),
                _ => break,
            };
        }
        let t = advance_until(&t, |s| s.turn.step == Step::End);
        let t = if t.stack.is_empty() {
            t
        } else {
            let t = resolve_top(&t);
            if t.pending.is_some() {
                settle(&option(&t, P0, 1))
            } else {
                t
            }
        };
        t.object(a)
            .unwrap()
            .counter(&CounterKind::Named("quest".into()))
    };
    let _ = &quest;
    // Shock: exactly 2 life lost.
    assert_eq!(
        run(SHOCK, &[(ManaType::Red, 1)], vec![Target::Player(P1)]),
        1
    );
    // Hagra Diabolist alone drains exactly 1: no counter.
    assert_eq!(run(HAGRA_DIABOLIST, &[(ManaType::Black, 5)], vec![]), 0);
}

/// Mire Blight: when the enchanted creature is dealt damage (any kind),
/// destroy it, even damage that wouldn't have killed it.
#[test]
fn mire_blight_destroys_a_damaged_creature() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[MIRE_BLIGHT, SHOCK])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    // Without the Aura a Shock doesn't kill a 3/3.
    let plain = settle(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert!(plain.find_on_battlefield(P1, &HILL_GIANT).is_some());
    let t = resolve_top(&cast(
        &s,
        P0,
        &MIRE_BLIGHT,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert!(t.find_on_battlefield(P1, &HILL_GIANT).is_some());
    let t = settle(&cast(
        &t,
        P0,
        &SHOCK,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert!(t.find_on_battlefield(P1, &HILL_GIANT).is_none());
}

/// Needlebite Trap: {B} instead only if an opponent gained life this turn;
/// target player loses 5 and you gain 5.
#[test]
fn needlebite_trap_needs_opposing_life_gain() {
    let setup = |gained: bool| {
        let s = Scenario::new()
            .active_player(P1)
            .battlefield(P1, &[GRIZZLY_BEARS])
            .hand(P1, &[NARROW_ESCAPE])
            .hand(P0, &[NEEDLEBITE_TRAP])
            .mana(P1, ManaType::White, 3)
            .mana(P0, ManaType::Black, 1)
            .build();
        let bears = bf(&s, P1, &GRIZZLY_BEARS);
        let s = if gained {
            resolve_top(&cast(
                &s,
                P1,
                &NARROW_ESCAPE,
                vec![Target::Object(bears)],
                Payment::from_pool(),
            ))
        } else {
            s
        };
        act(&s, GameAction::pass(P1))
    };
    let alt = Payment {
        alternative: Some(AlternativeCost::Printed),
        ..Payment::from_pool()
    };
    let s = setup(false);
    assert!(
        try_cast(
            &s,
            P0,
            &NEEDLEBITE_TRAP,
            vec![Target::Player(P1)],
            alt.clone()
        )
        .is_err()
    );
    let s = setup(true);
    let t = resolve_top(
        &try_cast(&s, P0, &NEEDLEBITE_TRAP, vec![Target::Player(P1)], alt)
            .expect("alternative cost allowed"),
    );
    // P1 gained 4 (24), then lost 5; P0 gained 5.
    assert_eq!((t.player(P1).life, t.player(P0).life), (19, 25));
}

/// Nimana Sell-Sword: Ally trigger, a counter when it or another Ally
/// enters.
#[test]
fn nimana_sell_sword_grows() {
    let s = Scenario::new()
        .hand(P0, &[NIMANA_SELL_SWORD])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let t = settle(&cast(
        &s,
        P0,
        &NIMANA_SELL_SWORD,
        vec![],
        Payment::from_pool(),
    ));
    let n = bf(&t, P0, &NIMANA_SELL_SWORD);
    assert_eq!(t.power(n), Some(2));
    let t = settle(&option(&t, P0, 1));
    assert_eq!((t.power(n), t.toughness(n)), (Some(3), Some(3)));
    let u = settle(&option(
        &settle(&cast(
            &s,
            P0,
            &NIMANA_SELL_SWORD,
            vec![],
            Payment::from_pool(),
        )),
        P0,
        0,
    ));
    assert_eq!(u.power(bf(&u, P0, &NIMANA_SELL_SWORD)), Some(2));
}

/// Ob Nixilis, the Fallen: landfall, you may have a player lose 3; if you
/// do, three +1/+1 counters.
#[test]
fn ob_nixilis_drains_on_landfall() {
    for accept in [true, false] {
        let s = Scenario::new()
            .battlefield(P0, &[OB_NIXILIS_THE_FALLEN])
            .hand(P0, &[SWAMP])
            .build();
        let ob = bf(&s, P0, &OB_NIXILIS_THE_FALLEN);
        let t = play_land(&s, P0, &SWAMP);
        let t = choose_targets(&t, P0, vec![Target::Player(P1)]);
        let t = settle(&t);
        let t = settle(&option(&t, P0, usize::from(accept)));
        if accept {
            assert_eq!(t.player(P1).life, 17);
            assert_eq!((t.power(ob), t.toughness(ob)), (Some(6), Some(6)));
        } else {
            assert_eq!(t.player(P1).life, 20);
            assert_eq!(t.power(ob), Some(3));
        }
    }
}

/// Quest for the Gravelord: a quest counter (may) whenever any creature
/// dies; three counters and a sacrifice make a 5/5 Zombie Giant.
#[test]
fn quest_for_the_gravelord_makes_a_giant() {
    let quest = CounterKind::Named("quest".into());
    let s = Scenario::new()
        .battlefield(P0, &[QUEST_FOR_THE_GRAVELORD])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let q = bf(&s, P0, &QUEST_FOR_THE_GRAVELORD);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let t = settle(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let t = settle(&option(&t, P0, 1));
    assert_eq!(t.object(q).unwrap().counter(&quest), 1);
    // Activation: three counters needed.
    for (n, ok) in [(2, false), (3, true)] {
        let s = Scenario::new()
            .battlefield(P0, &[QUEST_FOR_THE_GRAVELORD])
            .counters(P0, &QUEST_FOR_THE_GRAVELORD, quest.clone(), n)
            .build();
        let q = bf(&s, P0, &QUEST_FOR_THE_GRAVELORD);
        let i = ability_index(&s, q, "Zombie Giant");
        let r = activate(&s, P0, q, i, vec![], Payment::default());
        assert_eq!(r.is_ok(), ok, "{n} counters");
        if let Ok(r) = r {
            let t = settle(&r);
            let giants: Vec<ObjectId> = t
                .permanents()
                .filter(|o| o.card.name == "Zombie Giant Token")
                .map(|o| o.id)
                .collect();
            assert_eq!(giants.len(), 1);
            assert_eq!(
                (t.power(giants[0]), t.toughness(giants[0])),
                (Some(5), Some(5))
            );
            assert!(
                t.find_on_battlefield(P0, &QUEST_FOR_THE_GRAVELORD)
                    .is_none()
            );
        }
    }
}

/// Ravenous Trap: {0} only if an opponent had three or more cards put into
/// their graveyard this turn; exiles target player's graveyard.
#[test]
fn ravenous_trap_exiles_a_graveyard() {
    let setup = |lions: usize| {
        let all = [SAVANNAH_LIONS, SAVANNAH_LIONS, SAVANNAH_LIONS];
        let s = Scenario::new()
            .battlefield(P1, &all[..lions])
            .graveyard(P1, &[FOREST])
            .hand(P0, &[MARSH_CASUALTIES, RAVENOUS_TRAP])
            .mana(P0, ManaType::Black, 2)
            .mana(P0, ManaType::Colorless, 3)
            .build();
        // Kicked Marsh Casualties kills every 2/1 Lion.
        settle(&cast(
            &s,
            P0,
            &MARSH_CASUALTIES,
            vec![Target::Player(P1)],
            kicked(vec![]),
        ))
    };
    let alt = Payment {
        alternative: Some(AlternativeCost::Printed),
        ..Payment::default()
    };
    // Two cards this turn (plus an older one): not enough.
    let s = setup(2);
    assert_eq!(s.player(P1).graveyard.len(), 3);
    assert!(
        try_cast(
            &s,
            P0,
            &RAVENOUS_TRAP,
            vec![Target::Player(P1)],
            alt.clone()
        )
        .is_err()
    );
    let s = setup(3);
    assert_eq!(s.player(P1).graveyard.len(), 4);
    let t = settle(
        &try_cast(&s, P0, &RAVENOUS_TRAP, vec![Target::Player(P1)], alt)
            .expect("free with three cards this turn"),
    );
    assert!(t.player(P1).graveyard.is_empty());
    assert!(exiled_owned_by(&t, P1).len() >= 4);
}

/// Sadistic Sacrament: up to three cards from target player's library
/// (fifteen kicked), exiled; the library is shuffled.
#[test]
fn sadistic_sacrament_exiles_from_a_library() {
    let s = Scenario::new()
        .hand(P0, &[SADISTIC_SACRAMENT])
        .library(P1, &[FOREST; 20])
        .mana(P0, ManaType::Black, 3)
        .mana(P0, ManaType::Colorless, 7)
        .build();
    let t = resolve_top(&cast(
        &s,
        P0,
        &SADISTIC_SACRAMENT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = t.pending.clone()
    else {
        panic!("expected the search, got {:?}", t.pending);
    };
    // Four is too many.
    assert!(
        apply(
            &t,
            GameAction::ChooseObjects {
                player: P0,
                objects: candidates.iter().copied().take(4).collect()
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let u = choose(&t, P0, candidates.iter().copied().take(3).collect());
    assert_eq!(u.player(P1).library.len(), 17);
    assert_eq!(exiled_owned_by(&u, P1).len(), 3);
    // Kicked: up to fifteen.
    let t = resolve_top(&cast(
        &s,
        P0,
        &SADISTIC_SACRAMENT,
        vec![Target::Player(P1)],
        Payment {
            additional: vec![AdditionalCost::Kicker { times: 1 }],
            ..Payment::from_pool()
        },
    ));
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = t.pending.clone()
    else {
        panic!("expected the search, got {:?}", t.pending);
    };
    let u = choose(&t, P0, candidates.iter().copied().take(15).collect());
    assert_eq!(u.player(P1).library.len(), 5);
}

/// Soul Stair Expedition: landfall quest counters; three counters and a
/// sacrifice return up to two creature cards from your graveyard.
#[test]
fn soul_stair_expedition_returns_creatures() {
    let quest = CounterKind::Named("quest".into());
    let s = Scenario::new()
        .battlefield(P0, &[SOUL_STAIR_EXPEDITION])
        .hand(P0, &[SWAMP])
        .build();
    let e = bf(&s, P0, &SOUL_STAIR_EXPEDITION);
    let t = play_land(&s, P0, &SWAMP);
    let t = settle(&option(&resolve_top(&t), P0, 1));
    assert_eq!(t.object(e).unwrap().counter(&quest), 1);
    for (n, ok) in [(2, false), (3, true)] {
        let s = Scenario::new()
            .battlefield(P0, &[SOUL_STAIR_EXPEDITION])
            .counters(P0, &SOUL_STAIR_EXPEDITION, quest.clone(), n)
            .graveyard(P0, &[GRIZZLY_BEARS, HILL_GIANT, SAVANNAH_LIONS, FOREST])
            .build();
        let e = bf(&s, P0, &SOUL_STAIR_EXPEDITION);
        let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
        let giant = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
        let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
        let go = |targets: Vec<Target>| activate(&s, P0, e, 1, targets, Payment::default());
        if !ok {
            assert!(go(vec![Target::Object(bears)]).is_err());
            continue;
        }
        // Not a land card, nor three cards.
        assert!(go(vec![Target::Object(forest)]).is_err());
        let lions = s.find_in_graveyard(P0, &SAVANNAH_LIONS).unwrap();
        assert!(
            go(vec![
                Target::Object(bears),
                Target::Object(giant),
                Target::Object(lions)
            ])
            .is_err()
        );
        let t = settle(&go(vec![Target::Object(bears), Target::Object(giant)]).unwrap());
        assert!(t.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
        assert!(t.find_in_hand(P0, &HILL_GIANT).is_some());
        assert!(t.find_in_graveyard(P0, &SAVANNAH_LIONS).is_some());
        assert!(t.find_on_battlefield(P0, &SOUL_STAIR_EXPEDITION).is_none());
    }
}

/// Surrakar Marauder: landfall gives it intimidate this turn (a green
/// creature can block it before, not after).
#[test]
fn surrakar_marauder_gains_intimidate_on_landfall() {
    let run = |land: bool| {
        let s = Scenario::new()
            .battlefield(P0, &[SURRAKAR_MARAUDER])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .hand(P0, &[SWAMP])
            .unknown_library(P0, 10)
            .unknown_library(P1, 10)
            .build();
        let m = bf(&s, P0, &SURRAKAR_MARAUDER);
        let bears = bf(&s, P1, &GRIZZLY_BEARS);
        let s = if land {
            settle(&play_land(&s, P0, &SWAMP))
        } else {
            s
        };
        land_attack_blockers(&s, m, bears)
    };
    assert!(run(false));
    assert!(!run(true));
}

/// Vampire Hexmage: first strike; sacrifice it to remove all counters from
/// a permanent.
#[test]
fn vampire_hexmage_removes_all_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[VAMPIRE_HEXMAGE, GRIZZLY_BEARS])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 3)
        .build();
    let h = bf(&s, P0, &VAMPIRE_HEXMAGE);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert!(s.has_keyword(h, Keyword::FirstStrike));
    assert_eq!(s.power(bears), Some(5));
    let i = ability_index(&s, h, "Remove all counters");
    let t = settle(
        &activate(
            &s,
            P0,
            h,
            i,
            vec![Target::Object(bears)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!((t.power(bears), t.toughness(bears)), (Some(2), Some(2)));
    assert!(t.find_on_battlefield(P0, &VAMPIRE_HEXMAGE).is_none());
}

/// Vampire Lacerator: lose 1 at your upkeep unless an opponent has 10 or
/// less life.
#[test]
fn vampire_lacerator_costs_life_unless_the_opponent_is_low() {
    for (opp_life, my_life) in [(20, 19), (11, 19), (10, 20), (3, 20)] {
        let s = Scenario::new()
            .battlefield(P0, &[VAMPIRE_LACERATOR])
            .life(P1, opp_life)
            .unknown_library(P0, 10)
            .unknown_library(P1, 10)
            .build();
        let turn = s.turn.number;
        let t = advance_until(&s, |s| {
            s.turn.active_player == P0 && s.turn.number > turn && s.turn.step == Step::Upkeep
        });
        let t = settle(&t);
        assert_eq!(t.player(P0).life, my_life, "opponent at {opp_life}");
    }
}

/// Vampire's Bite: +3/+0; kicked, lifelink too.
#[test]
fn vampires_bite_kicked_gives_lifelink() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[VAMPIRES_BITE])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let t = resolve_top(&cast(
        &s,
        P0,
        &VAMPIRES_BITE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!((t.power(bears), t.toughness(bears)), (Some(5), Some(2)));
    assert!(!t.has_keyword(bears, Keyword::Lifelink));
    let t = resolve_top(&cast(
        &s,
        P0,
        &VAMPIRES_BITE,
        vec![Target::Object(bears)],
        kicked(vec![]),
    ));
    assert_eq!(t.power(bears), Some(5));
    assert!(t.has_keyword(bears, Keyword::Lifelink));
}

// ----- Rulings ---------------------------------------------------------------

/// Mire Blight (ruling): the creature it enchanted as the ability triggered
/// is destroyed, even if Mire Blight has left the battlefield by then.
#[test]
fn zkb_mire_blight_destroys_the_creature_after_it_is_gone() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT])
        .attached(P0, &MIRE_BLIGHT, P1, &HILL_GIANT)
        .hand(P0, &[SHOCK, DISENCHANT])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 1)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let blight = bf(&s, P0, &MIRE_BLIGHT);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 1, "the Blight's trigger");
    let s = resolve_top(&cast(
        &s,
        P0,
        &DISENCHANT,
        vec![Target::Object(blight)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &MIRE_BLIGHT).is_some());
    let s = settle(&s);
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
}

fn sorin(loyalty: i32) -> (GameState, ObjectId) {
    let s = Scenario::new()
        .battlefield(P0, &[SORIN_MARKOV])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .counters(P0, &SORIN_MARKOV, CounterKind::Loyalty, loyalty as u32)
        .unknown_library(P1, 5)
        .build();
    let id = s.find_on_battlefield(P0, &SORIN_MARKOV).unwrap();
    (s, id)
}

fn sorins(s: &GameState, id: ObjectId, text: &str, target: Target) -> GameState {
    let i = ability_index(s, id, text);
    resolve_top(&activate(s, P0, id, i, vec![target], Payment::default()).unwrap())
}

/// +2: 2 damage to any target and 2 life.
#[test]
fn sorin_markov_drains_any_target() {
    let (s, id) = sorin(0);
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let after = sorins(&s, id, "deals 2 damage", Target::Object(bears));
    assert!(after.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert_eq!(after.player(P0).life, 22);
    let after = sorins(&s, id, "deals 2 damage", Target::Player(P1));
    assert_eq!((after.player(P0).life, after.player(P1).life), (22, 18));
}

/// −3: the opponent's life total becomes 10, a gain or a loss; not yours.
#[test]
fn sorin_markov_sets_an_opponents_life_total() {
    let (s, id) = sorin(0);
    let after = sorins(&s, id, "life total becomes 10", Target::Player(P1));
    assert_eq!(after.player(P1).life, 10);
    assert_eq!(after.object(id).unwrap().counter(&CounterKind::Loyalty), 1);
    let i = ability_index(&s, id, "life total becomes 10");
    assert!(activate(&s, P0, id, i, vec![Target::Player(P0)], Payment::default()).is_err());
}

/// −7: you control the player during their next turn.
#[test]
fn sorin_markov_controls_a_players_next_turn() {
    let (s, id) = sorin(3);
    let s = sorins(&s, id, "You control target player", Target::Player(P1));
    assert!(s.find_in_graveyard(P0, &SORIN_MARKOV).is_some());
    let s = advance_until(&s, |s| {
        s.turn.number == 2 && s.turn.step == mtg_engine::turn::Step::Upkeep
    });
    assert_eq!(s.decides_for(P1), P0);
}

/// Ravenous Trap: tokens aren't cards (rule 108.2b).
#[test]
fn ravenous_trap_doesnt_count_tokens() {
    let token = || CardDefinition::creature_token("Test Spirit", &[], &["Spirit"], 2, 1);
    let s = Scenario::new()
        .battlefield(P1, &[SAVANNAH_LIONS, SAVANNAH_LIONS])
        .permanent(P1, token())
        .permanent(P1, token())
        .hand(P0, &[MARSH_CASUALTIES, RAVENOUS_TRAP])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &MARSH_CASUALTIES,
        vec![Target::Player(P1)],
        kicked(vec![]),
    ));
    assert_eq!(s.player(P1).graveyard.len(), 2);
    let free = Payment {
        alternative: Some(AlternativeCost::Printed),
        ..Payment::default()
    };
    assert!(
        try_cast(&s, P0, &RAVENOUS_TRAP, vec![Target::Player(P1)], free).is_err(),
        "two cards"
    );
}
