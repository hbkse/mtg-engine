//! Rise of the Eldrazi (ROE): colorless cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn spawnsire(colorless: u32) -> GameState {
    Scenario::new()
        .battlefield(P0, &[SPAWNSIRE_OF_ULAMOG])
        .battlefield(P1, &[BEAR_CUB, FOREST])
        .sideboard(P0, &[VOID_WINNOWER, GRIZZLY_BEARS, SIRE_OF_SEVEN_DEATHS])
        .mana(P0, ManaType::Colorless, colorless)
        .build()
}

/// Spawnsire of Ulamog: annihilator 1 (rule 702.86a): attacking, the
/// defending player sacrifices a permanent of their choice.
#[test]
fn spawnsire_of_ulamog_annihilates_one() {
    let mut s = spawnsire(0);
    let sire = s.find_on_battlefield(P0, &SPAWNSIRE_OF_ULAMOG).unwrap();
    let turn = s.turn.number;
    if let Some(o) = s.objects.get_mut(&sire) {
        o.zone_entered_turn = turn.saturating_sub(1);
    }
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[sire], P1);
    let s = resolve_top(&s);
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let s = choose(&s, P1, vec![forest]);
    assert!(s.find_on_battlefield(P1, &FOREST).is_none());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
}

/// "{4}: Create two 0/1 colorless Eldrazi Spawn creature tokens. They have
/// 'Sacrifice this token: Add {C}.'"
#[test]
fn spawnsire_of_ulamog_makes_two_eldrazi_spawn() {
    let s = spawnsire(4);
    let sire = s.find_on_battlefield(P0, &SPAWNSIRE_OF_ULAMOG).unwrap();
    let s = resolve_top(&act(
        &s,
        GameAction::activate(P0, sire, 1)
            .payment(Payment::from_pool())
            .build(),
    ));
    let spawn: Vec<ObjectId> = s
        .battlefield
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().card.name == "Eldrazi Spawn Token")
        .collect();
    assert_eq!(spawn.len(), 2);
    assert_eq!(
        (s.power(spawn[0]), s.toughness(spawn[0])),
        (Some(0), Some(1))
    );
    assert!(s.object(spawn[0]).unwrap().card.colors.is_empty());
}

/// "{20}: Cast any number of Eldrazi spells from among cards you own
/// outside the game without paying their mana costs" (rules 400.11b,
/// 608.2g): the Eldrazi cards of the sideboard are offered, cast one at a
/// time for free; the rest stay outside the game.
#[test]
fn spawnsire_of_ulamog_casts_eldrazi_from_outside_the_game() {
    let s = spawnsire(20);
    let sire = s.find_on_battlefield(P0, &SPAWNSIRE_OF_ULAMOG).unwrap();
    let s = resolve_top(&act(
        &s,
        GameAction::activate(P0, sire, 2)
            .payment(Payment::from_pool())
            .build(),
    ));
    let pending = queries::pending_cast(&s).expect("Eldrazi offered");
    assert_eq!(pending.cards.len(), 2, "not the Grizzly Bears");
    let winnower = pending
        .cards
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.name == "Void Winnower")
        .unwrap();
    let s = act(&s, GameAction::cast(P0, winnower).payment(free()).build());
    let s = option(&s, P0, 0);
    assert_eq!(s.stack.len(), 1);
    assert_eq!(s.player(P0).sideboard.len(), 2);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &VOID_WINNOWER).is_some());
}

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn alt(additional: Vec<AdditionalCost>) -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Printed),
        additional,
        ..Payment::from_pool()
    }
}

/// Attacks with `card` into eight Forests; the defender chooses what to
/// sacrifice to annihilator (rule 702.86a).
fn annihilated(card: &OracleId) -> usize {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, std::slice::from_ref(card))
        .battlefield(P1, &[FOREST; 8])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let a = s.find_on_battlefield(P0, card).unwrap();
    let t = attack(&s, P0, &[a], P1);
    let t = resolve_top(&t);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::Sacrifice {
            candidates, count, ..
        },
        player,
        ..
    }) = t.pending.clone()
    else {
        panic!("expected the sacrifice choice, got {:?}", t.pending);
    };
    assert_eq!(player, P1);
    let t = choose(&t, P1, candidates[..count].to_vec());
    8 - t
        .permanents()
        .filter(|o| o.controller == P1 && o.card.name == "Forest")
        .count()
}

/// Annihilator N on each Eldrazi that has it (rule 702.86a).
#[test]
fn annihilator_counts() {
    for (card, n) in [
        (ARTISAN_OF_KOZILEK, 2),
        (HAND_OF_EMRAKUL, 1),
        (KOZILEK_BUTCHER_OF_TRUTH, 4),
        (IT_THAT_BETRAYS, 2),
        (PATHRAZER_OF_ULAMOG, 3),
        (ULAMOGS_CRUSHER, 2),
        (ULAMOG_THE_INFINITE_GYRE, 4),
        (EMRAKUL_THE_AEONS_TORN, 6),
    ] {
        assert_eq!(annihilated(&card), n, "{card}");
    }
}

/// All Is Dust: each player sacrifices every colored permanent they
/// control; colorless permanents (lands, artifacts) stay.
#[test]
fn all_is_dust_sacrifices_colored_permanents() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, PLAINS, SHORT_SWORD, SERRA_ANGEL])
        .battlefield(P1, &[HILL_GIANT, FOREST, LEONIN_SCIMITAR])
        .hand(P0, &[ALL_IS_DUST])
        .mana(P0, ManaType::Colorless, 7)
        .build();
    let t = resolve_top(&cast(&s, P0, &ALL_IS_DUST, vec![], Payment::from_pool()));
    assert!(t.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(t.find_on_battlefield(P0, &SERRA_ANGEL).is_none());
    assert!(t.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert!(t.find_in_graveyard(P1, &HILL_GIANT).is_some());
    for (p, c) in [
        (P0, PLAINS),
        (P0, SHORT_SWORD),
        (P1, FOREST),
        (P1, LEONIN_SCIMITAR),
    ] {
        assert!(t.find_on_battlefield(p, &c).is_some(), "{c} stays");
    }
}

/// Artisan of Kozilek: when you cast it, you may return a creature card
/// from your graveyard to the battlefield; the trigger resolves before the
/// spell does.
#[test]
fn artisan_of_kozilek_reanimates_on_cast() {
    for accept in [true, false] {
        let s = Scenario::new()
            .hand(P0, &[ARTISAN_OF_KOZILEK])
            .graveyard(P0, &[HILL_GIANT, FOREST])
            .mana(P0, ManaType::Colorless, 9)
            .build();
        let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
        let t = cast(&s, P0, &ARTISAN_OF_KOZILEK, vec![], Payment::from_pool());
        // Only creature cards are legal.
        assert!(
            apply(
                &t,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![Target::Object(forest)]
                },
                &ApplyFlags::NONE
            )
            .is_err()
        );
        let giant = t.find_in_graveyard(P0, &HILL_GIANT).unwrap();
        let t = choose_targets(&t, P0, vec![Target::Object(giant)]);
        let t = resolve_top(&t);
        let t = option(&t, P0, usize::from(accept));
        // The Artisan is still on the stack.
        assert!(t.find_on_battlefield(P0, &ARTISAN_OF_KOZILEK).is_none());
        assert_eq!(t.find_on_battlefield(P0, &HILL_GIANT).is_some(), accept);
        let t = settle(&t);
        assert!(t.find_on_battlefield(P0, &ARTISAN_OF_KOZILEK).is_some());
    }
}

/// Eldrazi Conscription: +10/+10, trample and annihilator 2 on the
/// enchanted creature; it doesn't make it an Eldrazi.
#[test]
fn eldrazi_conscription_grants_annihilator() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[FOREST; 5])
        .hand(P0, &[ELDRAZI_CONSCRIPTION])
        .mana(P0, ManaType::Colorless, 8)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let t = resolve_top(&cast(
        &s,
        P0,
        &ELDRAZI_CONSCRIPTION,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!((t.power(bears), t.toughness(bears)), (Some(12), Some(12)));
    assert!(t.has_keyword(bears, Keyword::Trample));
    assert!(!t.characteristics(bears).unwrap().has_subtype("Eldrazi"));
    let t = advance_until(&t, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let t = attack(&t, P0, &[bears], P1);
    let t = resolve_top(&t);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::Sacrifice {
            candidates, count, ..
        },
        ..
    }) = t.pending.clone()
    else {
        panic!("expected the sacrifice choice, got {:?}", t.pending);
    };
    assert_eq!(count, 2);
    let t = choose(&t, P1, candidates[..2].to_vec());
    assert_eq!(t.permanents().filter(|o| o.controller == P1).count(), 3);
}

/// Counters `spell` (on the stack under P0's cast) with P1's Cancel while
/// its "when you cast" trigger is on the stack: the trigger still resolves.
fn cast_and_cancel(
    card: &OracleId,
    mana: u32,
    targets: Vec<Target>,
    choose_target: Option<&OracleId>,
) -> GameState {
    let s = Scenario::new()
        .hand(P0, std::slice::from_ref(card))
        .hand(P1, &[CANCEL])
        .battlefield(P1, &[HILL_GIANT])
        .graveyard(P0, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
        .library(P0, &[FOREST, FOREST, FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Colorless, mana)
        .mana(P1, ManaType::Blue, 3)
        .build();
    let t = cast(&s, P0, card, targets, Payment::from_pool());
    let t = match choose_target {
        Some(id) => {
            let target = t.find_on_battlefield(P1, id).unwrap();
            choose_targets(&t, P0, vec![Target::Object(target)])
        }
        None => t,
    };
    // I pass; P1 counters the spell (the bottom of the stack).
    let t = act(&t, GameAction::pass(P0));
    // The spell is the bottom of the stack, under its cast trigger.
    let spell = spell_at(&t, 0);
    let t = cast(
        &t,
        P1,
        &CANCEL,
        vec![Target::Object(spell)],
        Payment::from_pool(),
    );
    resolve_stack(&t)
}

/// Kozilek: draw four when you cast it, even if it's countered; countered, it
/// goes to the graveyard and its owner shuffles their graveyard away.
#[test]
fn kozilek_draws_when_cast_and_shuffles_when_countered() {
    let t = cast_and_cancel(&KOZILEK_BUTCHER_OF_TRUTH, 10, vec![], None);
    assert!(
        t.find_on_battlefield(P0, &KOZILEK_BUTCHER_OF_TRUTH)
            .is_none()
    );
    // Four drawn from five; Kozilek, Bears and Lions shuffled in.
    assert_eq!(t.player(P0).hand.len(), 4);
    assert!(t.player(P0).graveyard.is_empty());
    assert_eq!(t.player(P0).library.len(), 1 + 3);
}

/// Ulamog, the Infinite Gyre: destroys the target permanent when cast, even
/// if the spell is countered, then shuffles.
#[test]
fn ulamog_destroys_when_cast_and_shuffles_when_countered() {
    let t = cast_and_cancel(&ULAMOG_THE_INFINITE_GYRE, 11, vec![], Some(&HILL_GIANT));
    assert!(t.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert!(t.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert!(
        t.find_on_battlefield(P0, &ULAMOG_THE_INFINITE_GYRE)
            .is_none()
    );
    assert!(t.player(P0).graveyard.is_empty());
    assert_eq!(t.player(P0).library.len(), 5 + 3);
}

/// Emrakul: can't be countered (Cancel resolves without effect), and its cast
/// trigger takes an extra turn.
#[test]
fn emrakul_resists_counterspells_and_takes_an_extra_turn() {
    let s = Scenario::new()
        .hand(P0, &[EMRAKUL_THE_AEONS_TORN])
        .hand(P1, &[CANCEL])
        .mana(P0, ManaType::Colorless, 15)
        .mana(P1, ManaType::Blue, 3)
        .unknown_library(P0, 20)
        .unknown_library(P1, 20)
        .build();
    let t = cast(
        &s,
        P0,
        &EMRAKUL_THE_AEONS_TORN,
        vec![],
        Payment::from_pool(),
    );
    let t = act(&t, GameAction::pass(P0));
    let spell = spell_at(&t, 0);
    let t = cast(
        &t,
        P1,
        &CANCEL,
        vec![Target::Object(spell)],
        Payment::from_pool(),
    );
    let t = resolve_stack(&t);
    let emrakul = t
        .find_on_battlefield(P0, &EMRAKUL_THE_AEONS_TORN)
        .expect("not countered");
    assert!(t.has_keyword(emrakul, Keyword::Flying));
    assert_eq!(t.player(P1).hand.len(), 0, "Cancel was cast");
    // The turn after this one is mine again.
    let turn = t.turn.number;
    let u = advance_until(&t, |s| s.turn.number > turn);
    assert_eq!(u.turn.active_player, P0);
    let u = advance_until(&u, |s| s.turn.number > turn + 1);
    assert_eq!(u.turn.active_player, P1);
}

/// Emrakul: protection from spells that are one or more colors (not from
/// colorless ones), and a graveyard-bound Emrakul shuffles its owner's
/// graveyard into their library from the battlefield and from the hand.
#[test]
fn emrakul_protection_and_shuffle() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[EMRAKUL_THE_AEONS_TORN])
        .graveyard(P0, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
        .hand(P1, &[DOOM_BLADE, WRATH_OF_GOD])
        .library(P0, &[FOREST, FOREST])
        .mana(P1, ManaType::White, 4)
        .mana(P1, ManaType::Black, 2)
        .build();
    let emrakul = s.find_on_battlefield(P0, &EMRAKUL_THE_AEONS_TORN).unwrap();
    assert!(
        try_cast(
            &s,
            P1,
            &DOOM_BLADE,
            vec![Target::Object(emrakul)],
            Payment::from_pool()
        )
        .is_err()
    );
    // Wrath of God doesn't target: it destroys Emrakul.
    let t = settle(&resolve_top(&cast(
        &s,
        P1,
        &WRATH_OF_GOD,
        vec![],
        Payment::from_pool(),
    )));
    let t = settle(&t);
    assert!(t.find_on_battlefield(P0, &EMRAKUL_THE_AEONS_TORN).is_none());
    assert!(t.player(P0).graveyard.is_empty());
    assert_eq!(t.player(P0).library.len(), 2 + 3);
    // From the hand: discarded to Mind Rot.
    let d = Scenario::new()
        .active_player(P1)
        .hand(P0, &[EMRAKUL_THE_AEONS_TORN])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .hand(P1, &[MIND_ROT])
        .mana(P1, ManaType::Black, 3)
        .build();
    let t = settle(&resolve_top(&cast(
        &d,
        P1,
        &MIND_ROT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    )));
    assert!(t.player(P0).graveyard.is_empty());
    assert_eq!(t.player(P0).library.len(), 2);
}

/// Hand of Emrakul: rather than pay its mana cost, sacrifice four Eldrazi
/// Spawn.
#[test]
fn hand_of_emrakul_sacrifices_four_spawn() {
    let s = Scenario::new()
        .hand(P0, &[SKITTERING_INVASION, HAND_OF_EMRAKUL])
        .mana(P0, ManaType::Colorless, 7)
        .build();
    let t = resolve_top(&cast(
        &s,
        P0,
        &SKITTERING_INVASION,
        vec![],
        Payment::from_pool(),
    ));
    let spawn: Vec<ObjectId> = t
        .permanents()
        .filter(|o| o.card.name == "Eldrazi Spawn Token")
        .map(|o| o.id)
        .collect();
    assert_eq!(spawn.len(), 5);
    let sac = |n: usize| {
        alt(spawn[..n]
            .iter()
            .map(|id| AdditionalCost::Sacrifice(*id))
            .collect())
    };
    assert!(try_cast(&t, P0, &HAND_OF_EMRAKUL, vec![], sac(3)).is_err());
    assert!(try_cast(&t, P0, &HAND_OF_EMRAKUL, vec![], sac(0)).is_err());
    let u = settle(&try_cast(&t, P0, &HAND_OF_EMRAKUL, vec![], sac(4)).unwrap());
    assert!(u.find_on_battlefield(P0, &HAND_OF_EMRAKUL).is_some());
    let left = u
        .permanents()
        .filter(|o| o.card.name == "Eldrazi Spawn Token")
        .count();
    assert_eq!(left, 1);
    // Without the alternative cost it costs {9}.
    assert!(try_cast(&t, P0, &HAND_OF_EMRAKUL, vec![], Payment::from_pool()).is_err());
}

/// It That Betrays: each nontoken permanent an opponent sacrifices (here to
/// annihilator 2) is put onto the battlefield under your control.
#[test]
fn it_that_betrays_steals_sacrificed_permanents() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[IT_THAT_BETRAYS])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let it = s.find_on_battlefield(P0, &IT_THAT_BETRAYS).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let t = attack(&s, P0, &[it], P1);
    // Both permanents are forced: no choice to make.
    let t = settle(&resolve_top(&t));
    let _ = (bears, giant);
    assert!(t.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(t.find_on_battlefield(P0, &HILL_GIANT).is_some());
    assert!(t.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(t.player(P1).graveyard.is_empty());
}

/// Not of This World: counters a spell or ability that targets a permanent
/// you control; {7} less if it targets a creature you control with power 7+.
#[test]
fn not_of_this_world_counters_spells_targeting_your_permanents() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[GRIZZLY_BEARS, ULAMOGS_CRUSHER])
        .hand(P1, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .hand(P0, &[NOT_OF_THIS_WORLD])
        .mana(P1, ManaType::Red, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let crusher = s.find_on_battlefield(P0, &ULAMOGS_CRUSHER).unwrap();
    let bolt_at = |s: &GameState, target: Target| {
        act(
            &cast(s, P1, &LIGHTNING_BOLT, vec![target], Payment::from_pool()),
            GameAction::pass(P1),
        )
    };
    // Bolt at me (no permanent): not a legal target; at the Bears: full price.
    let at_me = bolt_at(&s, Target::Player(P0));
    let bolt = spell_at(&at_me, 0);
    assert!(
        try_cast(
            &at_me,
            P0,
            &NOT_OF_THIS_WORLD,
            vec![Target::Object(bolt)],
            Payment::from_pool()
        )
        .is_err()
    );
    let at_bears = bolt_at(&s, Target::Object(bears));
    let bolt = spell_at(&at_bears, 0);
    assert!(
        try_cast(
            &at_bears,
            P0,
            &NOT_OF_THIS_WORLD,
            vec![Target::Object(bolt)],
            Payment::from_pool()
        )
        .is_err()
    );
    // At the 8/8 Crusher: free.
    let at_crusher = bolt_at(&s, Target::Object(crusher));
    let bolt = spell_at(&at_crusher, 0);
    let t = try_cast(
        &at_crusher,
        P0,
        &NOT_OF_THIS_WORLD,
        vec![Target::Object(bolt)],
        Payment::from_pool(),
    )
    .expect("costs {7} less");
    let t = resolve_stack(&t);
    assert!(t.stack.is_empty());
    assert_eq!(t.object(crusher).unwrap().damage, 0);
    // Full price, at the Bears: countered.
    let paid = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P1, &[LIGHTNING_BOLT])
        .hand(P0, &[NOT_OF_THIS_WORLD])
        .mana(P1, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 7)
        .build();
    let bears = paid.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let t = bolt_at(&paid, Target::Object(bears));
    let bolt = spell_at(&t, 0);
    let t = cast(
        &t,
        P0,
        &NOT_OF_THIS_WORLD,
        vec![Target::Object(bolt)],
        Payment::from_pool(),
    );
    let t = resolve_stack(&t);
    assert!(t.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// Pathrazer of Ulamog: can't be blocked except by three or more creatures.
#[test]
fn pathrazer_needs_three_blockers() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[PATHRAZER_OF_ULAMOG])
        .battlefield(
            P1,
            &[
                GRIZZLY_BEARS,
                HILL_GIANT,
                SAVANNAH_LIONS,
                FOREST,
                FOREST,
                FOREST,
            ],
        )
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let p = s.find_on_battlefield(P0, &PATHRAZER_OF_ULAMOG).unwrap();
    let blockers: Vec<ObjectId> = [GRIZZLY_BEARS, HILL_GIANT, SAVANNAH_LIONS]
        .iter()
        .map(|c| s.find_on_battlefield(P1, c).unwrap())
        .collect();
    let forests: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.name == "Forest")
        .map(|o| o.id)
        .collect();
    let t = attack(&s, P0, &[p], P1);
    let t = resolve_top(&t);
    // Annihilator 3: the defender gives up the three Forests.
    let t = choose(&t, P1, forests);
    let t = to_declare_blockers(&t);
    assert!(try_declare_blocks(&t, P1, &[(blockers[0], p)]).is_err());
    assert!(try_declare_blocks(&t, P1, &[(blockers[0], p), (blockers[1], p)]).is_err());
    assert!(
        try_declare_blocks(
            &t,
            P1,
            &[(blockers[0], p), (blockers[1], p), (blockers[2], p)]
        )
        .is_ok()
    );
}

/// Skittering Invasion: five 0/1 colorless Eldrazi Spawn tokens.
#[test]
fn skittering_invasion_makes_five_spawn() {
    let s = Scenario::new()
        .hand(P0, &[SKITTERING_INVASION])
        .mana(P0, ManaType::Colorless, 7)
        .build();
    let t = resolve_top(&cast(
        &s,
        P0,
        &SKITTERING_INVASION,
        vec![],
        Payment::from_pool(),
    ));
    let spawn: Vec<ObjectId> = t
        .permanents()
        .filter(|o| o.card.name == "Eldrazi Spawn Token" && o.controller == P0)
        .map(|o| o.id)
        .collect();
    assert_eq!(spawn.len(), 5);
    assert_eq!(
        (t.power(spawn[0]), t.toughness(spawn[0])),
        (Some(0), Some(1))
    );
    // "Sacrifice this token: Add {C}."
    let i = 0;
    let u = activate_for_mana(
        &t,
        P0,
        spawn[0],
        i,
        Payment::from_pool(),
        ManaType::Colorless,
    )
    .unwrap();
    assert!(u.object(spawn[0]).is_none());
    assert_eq!(u.player(P0).mana_pool.total(), 1);
}

/// Ulamog's Crusher: annihilator 2 and it attacks each combat if able.
#[test]
fn ulamogs_crusher_must_attack() {
    let s = Scenario::new()
        .battlefield(P0, &[ULAMOGS_CRUSHER, GRIZZLY_BEARS])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let crusher = s.find_on_battlefield(P0, &ULAMOGS_CRUSHER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let t = to_declare_attackers(&s);
    assert!(try_declare_attack(&t, P0, &[], P1).is_err());
    assert!(try_declare_attack(&t, P0, &[bears], P1).is_err());
    assert!(try_declare_attack(&t, P0, &[crusher], P1).is_ok());
}

// ----- Rulings -----------------------------------------------------------------

/// It That Betrays: only a nontoken permanent the opponent sacrifices comes
/// back under your control; a token they sacrifice doesn't.
#[test]
fn it_that_betrays_ignores_sacrificed_tokens() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[IT_THAT_BETRAYS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .permanent(
            P1,
            CardDefinition::creature_token("Soldier", &[Color::White], &["Soldier"], 1, 1),
        )
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let it = s.find_on_battlefield(P0, &IT_THAT_BETRAYS).unwrap();
    let t = attack(&s, P0, &[it], P1);
    let t = settle(&resolve_top(&t));
    assert!(t.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(
        t.permanents().all(|o| o.card.name != "Soldier Token"),
        "the token isn't returned"
    );
}

/// Equips `equipment` to `creature` through its equip ability, in play.
fn equip(s: &GameState, equipment: ObjectId, creature: ObjectId) -> GameState {
    let i = ability_index(s, equipment, "Equip");
    resolve_top(
        &activate(
            s,
            P0,
            equipment,
            i,
            vec![Target::Object(creature)],
            Payment::from_pool(),
        )
        .unwrap(),
    )
}

/// Angelheart Vial: "Whenever you're dealt damage, you may put that many
/// charge counters on this artifact": all of them, or none.
#[test]
fn angelheart_vial_collects_counters_for_damage() {
    for (answer, counters) in [(1, 3), (0, 0)] {
        let s = Scenario::new()
            .battlefield(P0, &[ANGELHEART_VIAL])
            .hand(P1, &[LIGHTNING_BOLT])
            .active_player(P1)
            .mana(P1, ManaType::Red, 1)
            .build();
        let vial = s.find_on_battlefield(P0, &ANGELHEART_VIAL).unwrap();
        let s = cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Player(P0)],
            Payment::from_pool(),
        );
        let s = resolve_top(&s);
        let s = resolve_top(&s);
        let s = option(&s, P0, answer);
        assert_eq!(
            s.object(vial)
                .unwrap()
                .counters
                .get(&CounterKind::Named("charge".into()))
                .copied()
                .unwrap_or(0),
            counters
        );
        assert_eq!(s.player(P0).life, 17);
    }
}

/// Angelheart Vial: "{2}, {T}, Remove four charge counters: You gain 2 life
/// and draw a card": not with only three.
#[test]
fn angelheart_vial_cashes_in_four_counters() {
    let build = |n: u32| {
        Scenario::new()
            .battlefield(P0, &[ANGELHEART_VIAL])
            .counters(P0, &ANGELHEART_VIAL, CounterKind::Named("charge".into()), n)
            .library(P0, &[FOREST])
            .mana(P0, ManaType::Colorless, 2)
            .build()
    };
    let s = build(3);
    let vial = s.find_on_battlefield(P0, &ANGELHEART_VIAL).unwrap();
    let i = ability_index(&s, vial, "Remove four");
    assert!(activate(&s, P0, vial, i, vec![], Payment::from_pool()).is_err());
    let s = build(5);
    let vial = s.find_on_battlefield(P0, &ANGELHEART_VIAL).unwrap();
    let s = resolve_top(&activate(&s, P0, vial, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).life, 22);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(
        s.object(vial)
            .unwrap()
            .counters
            .get(&CounterKind::Named("charge".into()))
            .copied(),
        Some(1)
    );
}

/// Dreamstone Hedron: "{T}: Add {C}{C}{C}." and "{3}, {T}, Sacrifice this
/// artifact: Draw three cards."
#[test]
fn dreamstone_hedron_makes_three_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[DREAMSTONE_HEDRON])
        .build();
    let id = s.find_on_battlefield(P0, &DREAMSTONE_HEDRON).unwrap();
    let s = activate(&s, P0, id, 0, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).mana_pool.total(), 3);
}

#[test]
fn dreamstone_hedron_sacrifices_to_draw_three() {
    let s = Scenario::new()
        .battlefield(P0, &[DREAMSTONE_HEDRON])
        .library(P0, &[FOREST, FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let id = s.find_on_battlefield(P0, &DREAMSTONE_HEDRON).unwrap();
    let i = ability_index(&s, id, "Draw three");
    let s = resolve_top(&activate(&s, P0, id, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).hand.len(), 3);
    assert!(s.find_on_battlefield(P0, &DREAMSTONE_HEDRON).is_none());
}

/// Enatu Golem: "When this creature dies, you gain 4 life."
#[test]
fn enatu_golem_gains_four_life_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[ENATU_GOLEM])
        .hand(P1, &[MURDER])
        .mana(P1, ManaType::Black, 3)
        .build();
    let id = s.find_on_battlefield(P0, &ENATU_GOLEM).unwrap();
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_stack(&cast(
        &s,
        P1,
        &MURDER,
        vec![Target::Object(id)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 24);
}

/// Hedron Matrix: "Equipped creature gets +X/+X, where X is its mana value":
/// equip {4}, in play; it re-reads the creature's mana value.
#[test]
fn hedron_matrix_grows_by_mana_value() {
    let s = Scenario::new()
        .battlefield(P0, &[HEDRON_MATRIX, GRIZZLY_BEARS, HILL_GIANT])
        .mana(P0, ManaType::Colorless, 8)
        .build();
    let matrix = s.find_on_battlefield(P0, &HEDRON_MATRIX).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let s = equip(&s, matrix, bears);
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(4), Some(4)));
    let s = equip(&s, matrix, giant);
    assert_eq!((s.power(giant), s.toughness(giant)), (Some(7), Some(7)));
    assert_eq!(s.power(bears), Some(2));
}

/// Keening Stone: "{5}, {T}: Target player mills X cards, where X is the
/// number of cards in that player's graveyard" (counted as it resolves).
#[test]
fn keening_stone_mills_as_many_as_the_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[KEENING_STONE])
        .graveyard(P1, &[FOREST, FOREST, FOREST])
        .library(P1, &[ISLAND, ISLAND, ISLAND, ISLAND, ISLAND])
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let id = s.find_on_battlefield(P0, &KEENING_STONE).unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            id,
            0,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).graveyard.len(), 6);
    assert_eq!(s.player(P1).library.len(), 2);
}

/// Ogre's Cleaver: "Equipped creature gets +5/+0." Equip {5}.
#[test]
fn ogres_cleaver_adds_five_power() {
    let s = Scenario::new()
        .battlefield(P0, &[OGRES_CLEAVER, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let cleaver = s.find_on_battlefield(P0, &OGRES_CLEAVER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = equip(&s, cleaver, bears);
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(7), Some(2)));
}

/// Pennon Blade: +1/+1 for each creature you control (itself included), as
/// the count changes.
#[test]
fn pennon_blade_counts_your_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[PENNON_BLADE, GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P1, &[MURDER])
        .mana(P0, ManaType::Colorless, 4)
        .mana(P1, ManaType::Black, 3)
        .build();
    let blade = s.find_on_battlefield(P0, &PENNON_BLADE).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let s = equip(&s, blade, bears);
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(4), Some(4)));
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_stack(&cast(
        &s,
        P1,
        &MURDER,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(bears), Some(3));
}

/// Reinforced Bulwark: defender; "{T}: Prevent the next 1 damage that would
/// be dealt to you this turn."
#[test]
fn reinforced_bulwark_prevents_one_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[REINFORCED_BULWARK])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .build();
    let id = s.find_on_battlefield(P0, &REINFORCED_BULWARK).unwrap();
    assert!(s.has_keyword(id, Keyword::Defender));
    let i = ability_index(&s, id, "Prevent");
    let s = resolve_top(&activate(&s, P0, id, i, vec![], Payment::default()).unwrap());
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_top(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 18, "3 damage, 1 prevented");
}

/// Sphinx-Bone Wand: each instant or sorcery you cast may put a charge
/// counter on it, and then it deals damage equal to the counters.
#[test]
fn sphinx_bone_wand_grows_with_each_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[SPHINX_BONE_WAND])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let wand = s.find_on_battlefield(P0, &SPHINX_BONE_WAND).unwrap();
    let bolts = s
        .player(P0)
        .hand
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().card.name == "Lightning Bolt")
        .collect::<Vec<_>>();
    // First Bolt: the trigger puts a counter and pings for 1 (then the Bolt 3).
    let s = cast_from(
        &s,
        P0,
        bolts[0],
        vec![Target::Player(P1)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert_eq!(s.player(P1).life, 19);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 16);
    // Second Bolt: two counters, 2 damage.
    let s = cast_from(
        &s,
        P0,
        bolts[1],
        vec![Target::Player(P1)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert_eq!(s.player(P1).life, 14);
    assert_eq!(
        s.object(wand)
            .unwrap()
            .counters
            .get(&CounterKind::Named("charge".into()))
            .copied(),
        Some(2)
    );
}

/// Sphinx-Bone Wand: declining the counter means no damage.
#[test]
fn sphinx_bone_wand_may_decline() {
    let s = Scenario::new()
        .battlefield(P0, &[SPHINX_BONE_WAND])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bolt = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    let s = cast_from(&s, P0, bolt, vec![Target::Player(P1)], Payment::from_pool()).unwrap();
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    let s = option(&s, P0, 0);
    assert_eq!(s.player(P1).life, 20);
}

/// Warmonger's Chariot: +2/+2; an equipped creature with defender may attack
/// (it keeps defender), and a defender without it can't.
#[test]
fn warmongers_chariot_lets_a_defender_attack() {
    let s = Scenario::new()
        .battlefield(P0, &[WARMONGERS_CHARIOT, WALL_OF_OMENS, WALL_OF_OMENS])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let chariot = s.find_on_battlefield(P0, &WARMONGERS_CHARIOT).unwrap();
    let walls = s.find_all_on_battlefield(P0, &WALL_OF_OMENS);
    let s = equip(&s, chariot, walls[0]);
    assert_eq!(
        (s.power(walls[0]), s.toughness(walls[0])),
        (Some(2), Some(6))
    );
    assert!(s.has_keyword(walls[0], Keyword::Defender));
    let s = to_declare_attackers(&s);
    assert!(try_declare_attack(&s, P0, &[walls[1]], P1).is_err());
    assert!(try_declare_attack(&s, P0, &[walls[0]], P1).is_ok());
}

/// Warmonger's Chariot: a creature without defender is just +2/+2.
#[test]
fn warmongers_chariot_pumps_any_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[WARMONGERS_CHARIOT, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let chariot = s.find_on_battlefield(P0, &WARMONGERS_CHARIOT).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = equip(&s, chariot, bears);
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(4), Some(4)));
}

/// Sphinx-Bone Wand: a creature spell doesn't trigger it.
#[test]
fn sphinx_bone_wand_ignores_creature_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[SPHINX_BONE_WAND])
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1);
}

// ----- Rulings -----------------------------------------------------------------

fn charge_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id)
        .unwrap()
        .counters
        .get(&CounterKind::Named("charge".into()))
        .copied()
        .unwrap_or(0)
}

/// Angelheart Vial: combat damage from two creatures is one damage event
/// (rules 510.2, 603.2c): it triggers once, for the total.
#[test]
fn angelheart_vial_triggers_once_for_simultaneous_combat_damage() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ANGELHEART_VIAL])
        .battlefield(P1, &[GRIZZLY_BEARS, GRIZZLY_BEARS])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let vial = s.find_on_battlefield(P0, &ANGELHEART_VIAL).unwrap();
    let bears = s.find_all_on_battlefield(P1, &GRIZZLY_BEARS);
    let t = attack(&s, P1, &bears, P0);
    let t = advance_until(&t, |x| !x.stack.is_empty());
    assert_eq!(t.player(P0).life, 16);
    assert_eq!(t.stack.len(), 1, "one trigger");
    let t = option(&resolve_top(&t), P0, 1);
    assert_eq!(charge_counters(&t, vial), 4);
}

/// Pennon Blade ruling: it counts the creatures its controller controls,
/// whoever controls the equipped creature.
#[test]
fn pennon_blade_counts_its_controllers_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[HILL_GIANT, HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .attached(P0, &PENNON_BLADE, P1, &GRIZZLY_BEARS)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(4), Some(4)));
}

/// Sphinx-Bone Wand ruling: if it leaves the battlefield before its ability
/// resolves, no counter can be put on it, so it deals no damage.
#[test]
fn sphinx_bone_wand_gone_deals_no_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[SPHINX_BONE_WAND])
        .counters(
            P0,
            &SPHINX_BONE_WAND,
            CounterKind::Named("charge".into()),
            3,
        )
        .hand(P0, &[GIANT_GROWTH, SHATTER])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Red, 2)
        .build();
    let wand = s.find_on_battlefield(P0, &SPHINX_BONE_WAND).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let t = cast(
        &s,
        P0,
        &GIANT_GROWTH,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let t = choose_targets(&t, P0, vec![Target::Player(P1)]);
    // In response, Shatter the Wand (its own trigger declined).
    let t = cast(
        &t,
        P0,
        &SHATTER,
        vec![Target::Object(wand)],
        Payment::from_pool(),
    );
    let t = choose_targets(&t, P0, vec![Target::Player(P1)]);
    let t = option(&resolve_top(&t), P0, 0);
    let t = resolve_top(&t);
    assert!(t.find_on_battlefield(P0, &SPHINX_BONE_WAND).is_none());
    // The first trigger: no counter can be put, so no damage.
    let t = resolve_top(&t);
    let t = if t.pending.is_some() {
        option(&t, P0, 1)
    } else {
        t
    };
    assert_eq!(t.player(P1).life, 20);
}

/// "Protection from spells that are one or more colors": a colored creature may block.
#[test]
fn aeons_torn_can_be_blocked_by_a_colored_creature() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[EMRAKUL_THE_AEONS_TORN])
        .battlefield(
            P1,
            &[SERRA_ANGEL, FOREST, FOREST, FOREST, FOREST, FOREST, FOREST],
        )
        .build();
    let (e, a) = (
        bf(&s, P0, &EMRAKUL_THE_AEONS_TORN),
        bf(&s, P1, &SERRA_ANGEL),
    );
    let s = resolve_top(&attack(&s, P0, &[e], P1));
    let lands = s
        .permanents_controlled_by(P1)
        .into_iter()
        .filter(|x| *x != a)
        .collect();
    let s = to_declare_blockers(&choose(&s, P1, lands));
    block(&s, P1, a, e);
}
