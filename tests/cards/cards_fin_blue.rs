//! Final Fantasy (FIN) blue cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// The card named `name` in `player`'s library.
fn in_library_named(s: &GameState, player: PlayerId, name: &str) -> ObjectId {
    s.player(player)
        .library
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.name == name)
        .unwrap()
}

fn names(s: &GameState, ids: &[ObjectId]) -> Vec<String> {
    ids.iter()
        .map(|id| s.object(*id).unwrap().card.name.clone())
        .collect()
}

/// Memories Returning: "Reveal the top five cards of your library. Put one
/// of them into your hand. Then choose an opponent. They put one on the
/// bottom of your library. Then you put one into your hand. Then they put
/// one on the bottom of your library. Put the other into your hand." The
/// choices alternate over the revealed cards only; a card already put on
/// the bottom isn't among them again.
#[test]
fn memories_returning_alternates_choices_over_the_revealed_cards() {
    let s = Scenario::new()
        .hand(P0, &[MEMORIES_RETURNING])
        .library(
            P0,
            &[SERRA_ANGEL, ISLAND, FOREST, MOUNTAIN, PLAINS, BEAR_CUB],
        )
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MEMORIES_RETURNING,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose(&s, P0, vec![in_library_named(&s, P0, "Serra Angel")]);
    let bottom = in_library_named(&s, P0, "Island");
    let s = choose(&s, P1, vec![bottom]);
    // The Island on the bottom isn't revealed-and-left any more; Bear Cub
    // (the sixth card) never was.
    let bear = in_library_named(&s, P0, "Bear Cub");
    let island = in_library_named(&s, P0, "Island");
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![island],
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![bear],
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose(&s, P0, vec![in_library_named(&s, P0, "Forest")]);
    let s = choose(&s, P1, vec![in_library_named(&s, P0, "Mountain")]);
    let mut hand = names(&s, &s.player(P0).hand);
    hand.sort();
    assert_eq!(hand, vec!["Forest", "Plains", "Serra Angel"]);
    assert_eq!(
        names(&s, &s.player(P0).library),
        vec!["Bear Cub", "Island", "Mountain"]
    );
}

/// With fewer cards revealed, the later instructions find what's left.
#[test]
fn memories_returning_with_a_short_library() {
    let s = Scenario::new()
        .hand(P0, &[MEMORIES_RETURNING])
        .library(P0, &[SERRA_ANGEL, ISLAND, FOREST])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MEMORIES_RETURNING,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose(&s, P0, vec![in_library_named(&s, P0, "Serra Angel")]);
    let s = choose(&s, P1, vec![in_library_named(&s, P0, "Island")]);
    // One left: taken without a choice, nothing for them to bottom.
    assert!(s.pending.is_none(), "{:?}", s.pending);
    let mut hand = names(&s, &s.player(P0).hand);
    hand.sort();
    assert_eq!(hand, vec!["Forest", "Serra Angel"]);
    assert_eq!(names(&s, &s.player(P0).library), vec!["Island"]);
}

/// +1/+1 counters on a permanent (FIN blue tests).
fn fin_blue_plus(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// Permanents `player` controls with this name (FIN blue tests).
fn fin_blue_named(s: &GameState, player: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents_controlled_by(player)
        .into_iter()
        .filter(|id| s.object(*id).unwrap().card.name == name)
        .collect()
}

/// The index of the first mana ability of a permanent (FIN blue tests).
fn fin_blue_mana_ability(s: &GameState, id: ObjectId) -> usize {
    s.characteristics(id)
        .unwrap()
        .abilities
        .iter()
        .position(|a| matches!(a, Ability::Activated(x) if x.mana_ability))
        .expect("a mana ability")
}

/// Cargo Ship: its {C} can be spent only on artifact spells and abilities
/// of artifact sources.
#[test]
fn cargo_ship_mana_is_for_artifacts_only() {
    let s = Scenario::new()
        .battlefield(P0, &[CARGO_SHIP])
        .hand(P0, &[CARGO_SHIP, IL_MHEG_PIXIE])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let ship = s.find_on_battlefield(P0, &CARGO_SHIP).unwrap();
    let i = fin_blue_mana_ability(&s, ship);
    let s = activate_for_mana(&s, P0, ship, i, Payment::default(), ManaType::Colorless).unwrap();
    assert!(
        try_cast(&s, P0, &IL_MHEG_PIXIE, vec![], Payment::from_pool()).is_err(),
        "not for a creature spell that isn't an artifact"
    );
    let s = resolve_top(&cast(&s, P0, &CARGO_SHIP, vec![], Payment::from_pool()));
    assert_eq!(s.find_all_on_battlefield(P0, &CARGO_SHIP).len(), 2);
}

/// Combat Tutorial: the target player draws two; up to one creature you
/// control gets a +1/+1 counter (the second target is optional and must be
/// yours).
#[test]
fn combat_tutorial_draws_two_and_counters_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[COMBAT_TUTORIAL])
        .library(P0, &[ISLAND, ISLAND, ISLAND])
        .library(P1, &[ISLAND, ISLAND, ISLAND])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &COMBAT_TUTORIAL,
            vec![Target::Player(P0), Target::Object(angel)],
            Payment::from_pool()
        )
        .is_err(),
        "the creature must be one you control"
    );
    let with = resolve_top(&cast(
        &s,
        P0,
        &COMBAT_TUTORIAL,
        vec![Target::Player(P0), Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert_eq!(with.player(P0).hand.len(), 2);
    assert_eq!(fin_blue_plus(&with, bear), 1);
    let without = resolve_top(&cast(
        &s,
        P0,
        &COMBAT_TUTORIAL,
        vec![Target::Player(P1), Target::Unchosen],
        Payment::from_pool(),
    ));
    assert_eq!(without.player(P1).hand.len(), 2);
    assert_eq!(without.player(P0).hand.len(), 0);
    assert_eq!(fin_blue_plus(&without, bear), 0);
}

/// Dragoon's Wyvern: its enters trigger creates a 1/1 colorless Hero.
#[test]
fn dragoons_wyvern_creates_a_hero() {
    let s = Scenario::new()
        .hand(P0, &[DRAGOONS_WYVERN])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DRAGOONS_WYVERN,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let hero = fin_blue_named(&s, P0, "Hero Token");
    assert_eq!(hero.len(), 1);
    assert_eq!((s.power(hero[0]), s.toughness(hero[0])), (Some(1), Some(1)));
    let wyvern = s.find_on_battlefield(P0, &DRAGOONS_WYVERN).unwrap();
    assert!(s.has_keyword(wyvern, Keyword::Flying));
}

/// Dreams of Laguna: surveil 1 then draw; its flashback exiles it.
#[test]
fn dreams_of_laguna_surveils_then_draws_and_flashes_back() {
    let s = Scenario::new()
        .hand(P0, &[DREAMS_OF_LAGUNA])
        .library(P0, &[ISLAND, BEAR_CUB, SERRA_ANGEL])
        .mana(P0, ManaType::Blue, 7)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DREAMS_OF_LAGUNA,
        vec![],
        Payment::from_pool(),
    ));
    let top = s.player(P0).library[0];
    let s = choose(&s, P0, vec![top]);
    assert!(
        s.find_in_graveyard(P0, &ISLAND).is_some(),
        "surveilled away"
    );
    assert!(
        s.find_in_hand(P0, &BEAR_CUB).is_some(),
        "drew the next card"
    );
    let card = s.find_in_graveyard(P0, &DREAMS_OF_LAGUNA).unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            card,
            vec![],
            Payment {
                alternative: Some(AlternativeCost::Flashback),
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    let s = keep_all(&s);
    assert!(s.find_in_hand(P0, &SERRA_ANGEL).is_some());
    assert!(s.find_in_graveyard(P0, &DREAMS_OF_LAGUNA).is_none());
}

/// Eject: returns a nonland permanent and draws; a land isn't a legal
/// target; Counterspell can't counter it.
#[test]
fn eject_bounces_a_nonland_permanent_and_cant_be_countered() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB, ISLAND])
        .hand(P0, &[EJECT])
        .hand(P1, &[COUNTERSPELL])
        .library(P0, &[SERRA_ANGEL])
        .mana(P0, ManaType::Blue, 4)
        .mana(P1, ManaType::Blue, 2)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let island = s.find_on_battlefield(P1, &ISLAND).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &EJECT,
            vec![Target::Object(island)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = cast(
        &s,
        P0,
        &EJECT,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    );
    let eject = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P0));
    let s = cast(
        &s,
        P1,
        &COUNTERSPELL,
        vec![Target::Object(eject)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P1, &BEAR_CUB).is_some(), "Eject resolved");
    assert!(s.find_in_hand(P0, &SERRA_ANGEL).is_some());
}

/// Ether: tap and exile it for {U}; the next instant or sorcery spell cast
/// this turn is copied.
#[test]
fn ether_adds_blue_and_copies_the_next_instant() {
    let s = Scenario::new()
        .battlefield(P0, &[ETHER])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let ether = s.find_on_battlefield(P0, &ETHER).unwrap();
    let i = fin_blue_mana_ability(&s, ether);
    let s = activate_for_mana(&s, P0, ether, i, Payment::default(), ManaType::Blue).unwrap();
    assert!(s.find_on_battlefield(P0, &ETHER).is_none(), "exiled");
    assert_eq!(s.player(P0).mana_pool.total(), 2);
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2, "the bolt and the copy trigger");
    let mut s = s;
    loop {
        if matches!(s.pending, Some(Decision::EffectChoice { .. })) {
            s = choose_targets(&s, P0, vec![Target::Player(P1)]);
        } else if s.stack.is_empty() {
            break;
        } else {
            s = resolve_top(&s);
        }
    }
    assert_eq!(s.player(P1).life, 14, "the bolt and its copy");
}

/// Ice Flan: taps and stuns an artifact or creature an opponent controls;
/// only those are legal targets.
#[test]
fn ice_flan_taps_and_stuns_an_opponents_artifact_or_creature() {
    let s = Scenario::new()
        .hand(P0, &[ICE_FLAN])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL, ISLAND])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let island = s.find_on_battlefield(P1, &ISLAND).unwrap();
    let mine = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = cast(&s, P0, &ICE_FLAN, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    // A land and your own creature aren't legal targets.
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(island)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(mine)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose_targets(&s, P0, vec![Target::Object(angel)]);
    let s = resolve_top(&s);
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    assert!(s.object(angel).unwrap().tapped);
    assert_eq!(
        s.object(angel)
            .unwrap()
            .counter(&CounterKind::Named("stun".to_string())),
        1
    );
}

/// Ice Flan: islandcycling {2} fetches an Island.
#[test]
fn ice_flan_islandcycles() {
    let s = Scenario::new()
        .hand(P0, &[ICE_FLAN])
        .library(P0, &[BEAR_CUB, ISLAND])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let flan = s.find_in_hand(P0, &ICE_FLAN).unwrap();
    let i = ability_index(&s, flan, "ycling");
    let s = resolve_top(&activate(&s, P0, flan, i, vec![], Payment::from_pool()).unwrap());
    let island = find_in_library(&s, P0, &ISLAND).unwrap();
    let s = choose(&s, P0, vec![island]);
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    assert!(s.find_in_graveyard(P0, &ICE_FLAN).is_some());
}

/// Il Mheg Pixie: surveil 1 whenever it attacks.
#[test]
fn il_mheg_pixie_surveils_when_it_attacks() {
    let s = Scenario::new()
        .battlefield(P0, &[IL_MHEG_PIXIE])
        .library(P0, &[ISLAND, BEAR_CUB])
        .build();
    let pixie = s.find_on_battlefield(P0, &IL_MHEG_PIXIE).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[pixie], P1);
    let s = resolve_top(&s);
    let top = s.player(P0).library[0];
    let s = choose(&s, P0, vec![top]);
    assert!(s.find_in_graveyard(P0, &ISLAND).is_some());
}

/// Jill: its enters trigger returns up to one other nonland permanent; it
/// can't return itself or a land.
#[test]
fn jill_returns_another_nonland_permanent() {
    let s = Scenario::new()
        .hand(P0, &[JILL_SHIVAS_DOMINANT_SHIVA_WARDEN_OF_ICE])
        .battlefield(P1, &[BEAR_CUB, ISLAND])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let island = s.find_on_battlefield(P1, &ISLAND).unwrap();
    let s = cast(
        &s,
        P0,
        &JILL_SHIVAS_DOMINANT_SHIVA_WARDEN_OF_ICE,
        vec![],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let jill = s
        .find_on_battlefield(P0, &JILL_SHIVAS_DOMINANT_SHIVA_WARDEN_OF_ICE)
        .unwrap();
    for bad in [island, jill] {
        assert!(
            apply(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![Target::Object(bad)]
                },
                &ApplyFlags::NONE
            )
            .is_err()
        );
    }
    let s = choose_targets(&s, P0, vec![Target::Object(bear)]);
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P1, &BEAR_CUB).is_some());
}

/// Jill: {3}{U}{U}, {T} at sorcery speed transforms it into Shiva, Warden
/// of Ice, a 4/5 Saga creature whose chapter I makes a creature unblockable.
#[test]
fn jill_transforms_into_shiva() {
    let s = Scenario::new()
        .battlefield(P0, &[JILL_SHIVAS_DOMINANT_SHIVA_WARDEN_OF_ICE, BEAR_CUB])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let jill = s
        .find_on_battlefield(P0, &JILL_SHIVAS_DOMINANT_SHIVA_WARDEN_OF_ICE)
        .unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let i = ability_index(&s, jill, "Exile Jill");
    let s = resolve_top(&activate(&s, P0, jill, i, vec![], Payment::from_pool()).unwrap());
    let shiva = s
        .find_on_battlefield(P0, &JILL_SHIVAS_DOMINANT_SHIVA_WARDEN_OF_ICE)
        .unwrap();
    assert_eq!(face_name(&s, shiva), "Shiva, Warden of Ice");
    assert_eq!((s.power(shiva), s.toughness(shiva)), (Some(4), Some(5)));
    assert_eq!(s.object(shiva).unwrap().counter(&CounterKind::lore()), 1);
    let s = choose_targets(&s, P0, vec![Target::Object(bear)]);
    let s = resolve_top(&s);
    assert!(s.stack.is_empty());
}

/// Shiva, Warden of Ice, chapter III: taps the opponents' lands, then
/// exiles itself and returns as Jill (front face up).
#[test]
fn shiva_warden_of_ice_chapter_three_taps_lands_and_returns_as_jill() {
    let mut g = Game::from(
        Scenario::new()
            .battlefield_transformed(P0, &[JILL_SHIVAS_DOMINANT_SHIVA_WARDEN_OF_ICE])
            .counters(
                P0,
                &JILL_SHIVAS_DOMINANT_SHIVA_WARDEN_OF_ICE,
                CounterKind::lore(),
                1,
            )
            .battlefield(P0, &[ISLAND])
            .battlefield(P1, &[ISLAND, ISLAND])
            .step(Step::Draw),
    );
    g.pass();
    g.pass();
    while !g.s.stack.is_empty() {
        g.pass();
    }
    let jill =
        g.s.find_on_battlefield(P0, &JILL_SHIVAS_DOMINANT_SHIVA_WARDEN_OF_ICE)
            .unwrap();
    assert_eq!(face_name(&g.s, jill), "Jill, Shiva's Dominant");
    for id in g.s.find_all_on_battlefield(P1, &ISLAND) {
        assert!(g.s.object(id).unwrap().tapped);
    }
    let mine = g.s.find_on_battlefield(P0, &ISLAND).unwrap();
    assert!(!g.s.object(mine).unwrap().tapped, "only opponents' lands");
}

/// Louisoix's Sacrifice: counters a noncreature spell, paying {2} or
/// sacrificing a legendary creature.
#[test]
fn louisoixs_sacrifice_counters_a_noncreature_spell() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[LIGHTNING_BOLT, BEAR_CUB])
        .mana(P1, ManaType::Red, 3)
        .hand(P0, &[LOUISOIXS_SACRIFICE])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let bolt = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P1));
    let s = cast(
        &s,
        P0,
        &LOUISOIXS_SACRIFICE,
        vec![Target::Object(bolt)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert!(s.stack.is_empty(), "the bolt was countered");
    assert_eq!(s.player(P0).life, 20);
    assert!(s.find_in_graveyard(P1, &LIGHTNING_BOLT).is_some());
}

/// Louisoix's Sacrifice: a creature spell isn't a legal target.
#[test]
fn louisoixs_sacrifice_cant_target_a_creature_spell() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[BEAR_CUB])
        .mana(P1, ManaType::Green, 2)
        .hand(P0, &[LOUISOIXS_SACRIFICE])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = cast(&s, P1, &BEAR_CUB, vec![], Payment::from_pool());
    let cub = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P1));
    assert!(
        try_cast(
            &s,
            P0,
            &LOUISOIXS_SACRIFICE,
            vec![Target::Object(cub)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Magic Damper: +1/+1, hexproof and untap for a creature you control.
#[test]
fn magic_damper_pumps_untaps_and_gives_hexproof() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[MAGIC_DAMPER])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &MAGIC_DAMPER,
            vec![Target::Object(angel)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &MAGIC_DAMPER,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(3), Some(3)));
    assert!(s.has_keyword(bear, Keyword::Hexproof));
    assert!(!s.object(bear).unwrap().tapped);
}

/// Matoya: draw a card whenever you scry or surveil, not when the opponent
/// does.
#[test]
fn matoya_draws_when_you_surveil() {
    let s = Scenario::new()
        .battlefield(P0, &[MATOYA_ARCHON_ELDER])
        .hand(P0, &[DREAMS_OF_LAGUNA])
        .library(P0, &[ISLAND, BEAR_CUB, SERRA_ANGEL])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DREAMS_OF_LAGUNA,
        vec![],
        Payment::from_pool(),
    ));
    let s = keep_all(&s);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 2, "Matoya's draw and the spell's");
}

/// Qiqirn Merchant: loot for {1}, and the sacrifice ability costs {1} less
/// for each Town you control.
#[test]
fn qiqirn_merchant_loots_and_draws_three() {
    let s = Scenario::new()
        .battlefield(P0, &[QIQIRN_MERCHANT])
        .hand(P0, &[BEAR_CUB])
        .library(P0, &[ISLAND, ISLAND, ISLAND, ISLAND])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let merchant = s.find_on_battlefield(P0, &QIQIRN_MERCHANT).unwrap();
    let i = ability_index(&s, merchant, "Draw a card, then discard");
    let s = resolve_top(&activate(&s, P0, merchant, i, vec![], Payment::from_pool()).unwrap());
    let cub = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    let s = choose(&s, P0, vec![cub]);
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert_eq!(s.player(P0).hand.len(), 1);

    let s = Scenario::new()
        .battlefield(P0, &[QIQIRN_MERCHANT])
        .library(P0, &[ISLAND, ISLAND, ISLAND, ISLAND])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let merchant = s.find_on_battlefield(P0, &QIQIRN_MERCHANT).unwrap();
    let i = ability_index(&s, merchant, "Draw three cards");
    assert!(
        activate(&s, P0, merchant, i, vec![], Payment::from_pool()).is_err(),
        "costs {{7}} with no Towns"
    );
}

/// Relm's Sketching: a token copy of an artifact, a creature or a land;
/// an enchantment isn't a legal target.
#[test]
fn relms_sketching_copies_an_artifact_creature_or_land() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL, ISLAND, CARGO_SHIP])
        .hand(P0, &[RELMS_SKETCHING])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RELMS_SKETCHING,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    let copies = fin_blue_named(&s, P0, "Serra Angel");
    assert_eq!(copies.len(), 1);
    assert!(s.object(copies[0]).unwrap().card.is_token);
}

/// Retrieve the Esper: a 3/3 Robot Warrior, with two +1/+1 counters when
/// cast from a graveyard (flashback).
#[test]
fn retrieve_the_esper_makes_a_robot_warrior() {
    let s = Scenario::new()
        .hand(P0, &[RETRIEVE_THE_ESPER])
        .mana(P0, ManaType::Blue, 10)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RETRIEVE_THE_ESPER,
        vec![],
        Payment::from_pool(),
    ));
    let robots = fin_blue_named(&s, P0, "Robot Warrior Token");
    assert_eq!(robots.len(), 1);
    assert_eq!(
        (s.power(robots[0]), s.toughness(robots[0])),
        (Some(3), Some(3))
    );
    assert_eq!(fin_blue_plus(&s, robots[0]), 0);
    let card = s.find_in_graveyard(P0, &RETRIEVE_THE_ESPER).unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            card,
            vec![],
            Payment {
                alternative: Some(AlternativeCost::Flashback),
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    let robots = fin_blue_named(&s, P0, "Robot Warrior Token");
    assert_eq!(robots.len(), 2);
    let counters: Vec<u32> = robots.iter().map(|r| fin_blue_plus(&s, *r)).collect();
    assert!(counters.contains(&2) && counters.contains(&0));
}

/// Louisoix's Sacrifice: sacrificing a legendary creature pays for the
/// additional cost instead of {2}; a nonlegendary creature doesn't.
#[test]
fn louisoixs_sacrifice_can_sacrifice_a_legendary_creature() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .battlefield(P0, &[MATOYA_ARCHON_ELDER, BEAR_CUB])
        .hand(P0, &[LOUISOIXS_SACRIFICE])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let matoya = s.find_on_battlefield(P0, &MATOYA_ARCHON_ELDER).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let bolt = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P1));
    assert!(
        try_cast(
            &s,
            P0,
            &LOUISOIXS_SACRIFICE,
            vec![Target::Object(bolt)],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(bear)],
                ..Payment::from_pool()
            }
        )
        .is_err(),
        "a nonlegendary creature isn't enough"
    );
    let s = cast(
        &s,
        P0,
        &LOUISOIXS_SACRIFICE,
        vec![Target::Object(bolt)],
        Payment {
            additional: vec![AdditionalCost::Sacrifice(matoya)],
            ..Payment::from_pool()
        },
    );
    assert!(s.find_in_graveyard(P0, &MATOYA_ARCHON_ELDER).is_some());
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 20);
}

/// Qiqirn Merchant: each Town you control makes the draw-three ability
/// cost {1} less.
#[test]
fn qiqirn_merchant_draw_three_costs_less_for_each_town() {
    let town = || CardDefinition::land(ISLAND, "Test Town").with_subtypes(&["Town"]);
    let s = Scenario::new()
        .battlefield(P0, &[QIQIRN_MERCHANT])
        .permanent(P0, town())
        .permanent(P0, town())
        .library(P0, &[ISLAND, ISLAND, ISLAND, ISLAND])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let merchant = s.find_on_battlefield(P0, &QIQIRN_MERCHANT).unwrap();
    let i = ability_index(&s, merchant, "Draw three cards");
    let s = resolve_top(&activate(&s, P0, merchant, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).hand.len(), 3);
    assert!(s.find_in_graveyard(P0, &QIQIRN_MERCHANT).is_some());
}

/// Rook Turret: whenever another artifact you control enters, you may
/// loot; declining does nothing.
#[test]
fn rook_turret_may_loot_when_another_artifact_enters() {
    let s = Scenario::new()
        .battlefield(P0, &[ROOK_TURRET])
        .hand(P0, &[CARGO_SHIP, BEAR_CUB])
        .library(P0, &[ISLAND, SERRA_ANGEL])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &CARGO_SHIP,
        vec![],
        Payment::from_pool(),
    )));
    let s = option(&s, P0, 1);
    let cub = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    let s = choose(&s, P0, vec![cub]);
    assert!(s.find_in_hand(P0, &ISLAND).is_some(), "drew");
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some(), "discarded");

    let s = Scenario::new()
        .battlefield(P0, &[ROOK_TURRET])
        .hand(P0, &[CARGO_SHIP])
        .library(P0, &[ISLAND])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &CARGO_SHIP,
        vec![],
        Payment::from_pool(),
    )));
    let s = option(&s, P0, 0);
    assert!(s.find_in_hand(P0, &ISLAND).is_none(), "declined");
    assert!(s.pending.is_none());
}

/// Rook Turret: "another" and "you control": its own entering and an
/// opponent's artifact don't trigger it.
#[test]
fn rook_turret_ignores_its_own_and_opponents_artifacts() {
    let s = Scenario::new()
        .hand(P0, &[ROOK_TURRET])
        .library(P0, &[ISLAND])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = resolve_top(&cast(&s, P0, &ROOK_TURRET, vec![], Payment::from_pool()));
    assert!(s.stack.is_empty(), "it isn't another artifact");

    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[ROOK_TURRET])
        .hand(P1, &[CARGO_SHIP])
        .library(P0, &[ISLAND])
        .mana(P1, ManaType::Blue, 2)
        .build();
    let s = resolve_top(&cast(&s, P1, &CARGO_SHIP, vec![], Payment::from_pool()));
    assert!(s.stack.is_empty(), "an opponent's artifact");
}

/// Sahagin: with four or more mana spent on a noncreature spell it grows;
/// with less it doesn't.
#[test]
fn sahagin_grows_on_a_big_noncreature_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[SAHAGIN])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[EJECT, MAGIC_DAMPER])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let sahagin = s.find_on_battlefield(P0, &SAHAGIN).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    // One mana: nothing.
    let small = cast(
        &s,
        P0,
        &MAGIC_DAMPER,
        vec![Target::Object(sahagin)],
        Payment::from_pool(),
    );
    assert_eq!(small.stack.len(), 1, "no trigger");
    // Four mana.
    let big = cast(
        &s,
        P0,
        &EJECT,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    );
    assert_eq!(big.stack.len(), 2, "Eject and Sahagin's trigger");
    let big = resolve_top(&big);
    assert_eq!(fin_blue_plus(&big, sahagin), 1);
}

/// Sahagin's unblockable clause: a blocker can't be declared against it.
#[test]
fn sahagin_cant_be_blocked_after_the_trigger() {
    let s = Scenario::new()
        .battlefield(P0, &[SAHAGIN])
        .battlefield(P1, &[SERRA_ANGEL, BEAR_CUB])
        .hand(P0, &[EJECT])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Blue, 4)
        .build();
    let sahagin = s.find_on_battlefield(P0, &SAHAGIN).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = cast(
        &s,
        P0,
        &EJECT,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    );
    let s = resolve_top(&resolve_top(&s));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[sahagin], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    assert!(
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: angel,
                    attacker: sahagin
                }]
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

/// Scorpion Sentinel: +3/+0 only with seven or more lands you control.
#[test]
fn scorpion_sentinel_gets_bigger_with_seven_lands() {
    let six = Scenario::new()
        .battlefield(
            P0,
            &[
                SCORPION_SENTINEL,
                ISLAND,
                ISLAND,
                ISLAND,
                ISLAND,
                ISLAND,
                ISLAND,
            ],
        )
        .build();
    let id = six.find_on_battlefield(P0, &SCORPION_SENTINEL).unwrap();
    assert_eq!((six.power(id), six.toughness(id)), (Some(1), Some(4)));
    let seven = Scenario::new()
        .battlefield(
            P0,
            &[
                SCORPION_SENTINEL,
                ISLAND,
                ISLAND,
                ISLAND,
                ISLAND,
                ISLAND,
                ISLAND,
                ISLAND,
            ],
        )
        .build();
    let id = seven.find_on_battlefield(P0, &SCORPION_SENTINEL).unwrap();
    assert_eq!((seven.power(id), seven.toughness(id)), (Some(4), Some(4)));
    let theirs = Scenario::new()
        .battlefield(P0, &[SCORPION_SENTINEL])
        .battlefield(
            P1,
            &[ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND],
        )
        .build();
    let id = theirs.find_on_battlefield(P0, &SCORPION_SENTINEL).unwrap();
    assert_eq!(theirs.power(id), Some(1), "only your own lands count");
}

/// Sidequest: Card Collection: draw three, discard two as it enters.
#[test]
fn sidequest_card_collection_draws_three_and_discards_two() {
    let s = Scenario::new()
        .hand(P0, &[SIDEQUEST_CARD_COLLECTION_MAGICKED_CARD])
        .library(P0, &[ISLAND, BEAR_CUB, SERRA_ANGEL, LIGHTNING_BOLT])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SIDEQUEST_CARD_COLLECTION_MAGICKED_CARD,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let hand = s.player(P0).hand.clone();
    assert_eq!(hand.len(), 3);
    let s = choose(&s, P0, hand[..2].to_vec());
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P0).graveyard.len(), 2);
}

/// Sidequest: Card Collection: at your end step it transforms into the
/// Magicked Card Vehicle only with eight or more cards in your graveyard.
#[test]
fn sidequest_card_collection_transforms_with_eight_cards_in_the_graveyard() {
    let eight = [ISLAND; 8];
    for (cards, transformed) in [(&eight[..7], false), (&eight[..], true)] {
        let s = Scenario::new()
            .battlefield(P0, &[SIDEQUEST_CARD_COLLECTION_MAGICKED_CARD])
            .graveyard(P0, cards)
            .build();
        let s = advance_until(&s, |s| s.turn.step == Step::End);
        let s = if s.stack.is_empty() {
            s
        } else {
            resolve_top(&s)
        };
        let card = s
            .find_on_battlefield(P0, &SIDEQUEST_CARD_COLLECTION_MAGICKED_CARD)
            .unwrap();
        assert_eq!(
            face_name(&s, card),
            if transformed {
                "Magicked Card"
            } else {
                "Sidequest: Card Collection"
            }
        );
        if transformed {
            let back = s.characteristics(card).unwrap();
            assert_eq!((back.power, back.toughness), (Some(4), Some(4)));
            assert!(s.has_keyword(card, Keyword::Flying));
        }
    }
}

/// Sleep Magic: taps the creature and is sacrificed when the enchanted
/// creature is dealt damage.
#[test]
fn sleep_magic_taps_and_is_sacrificed_on_damage() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[SLEEP_MAGIC, LIGHTNING_BOLT])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = cast(
        &s,
        P0,
        &SLEEP_MAGIC,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = resolve_top(&s);
    assert!(s.object(angel).unwrap().tapped);
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &SLEEP_MAGIC).is_some());
}

/// Sleep Magic: the enchanted creature doesn't untap during its
/// controller's untap step.
#[test]
fn sleep_magic_keeps_the_creature_tapped_through_the_untap_step() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[SLEEP_MAGIC])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &SLEEP_MAGIC,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    )));
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::PrecombatMain
    });
    assert!(s.object(angel).unwrap().tapped);
}

/// Stuck in Summoner's Sanctum: flash; taps an artifact or creature, which
/// can't use its activated abilities (Dragon Hatchling's firebreathing).
#[test]
fn stuck_in_summoners_sanctum_taps_and_stops_activated_abilities() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P1, &[DRAGON_HATCHLING])
        .hand(P0, &[STUCK_IN_SUMMONERS_SANCTUM])
        .mana(P0, ManaType::Blue, 3)
        .mana(P1, ManaType::Red, 1)
        .build();
    let dragon = s.find_on_battlefield(P1, &DRAGON_HATCHLING).unwrap();
    let i = ability_index(&s, dragon, "+1/+0");
    assert!(activate(&s, P1, dragon, i, vec![], Payment::from_pool()).is_ok());
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &STUCK_IN_SUMMONERS_SANCTUM,
        vec![Target::Object(dragon)],
        Payment::from_pool(),
    )));
    assert!(s.object(dragon).unwrap().tapped);
    assert!(activate(&s, P1, dragon, i, vec![], Payment::from_pool()).is_err());
}

/// Stuck in Summoner's Sanctum: a land isn't a legal target.
#[test]
fn stuck_in_summoners_sanctum_cant_enchant_a_land() {
    let s = Scenario::new()
        .battlefield(P1, &[ISLAND])
        .hand(P0, &[STUCK_IN_SUMMONERS_SANCTUM])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let island = s.find_on_battlefield(P1, &ISLAND).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &STUCK_IN_SUMMONERS_SANCTUM,
            vec![Target::Object(island)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Summon: Leviathan, chapter I: returns each creature that isn't a
/// Kraken, Leviathan, Merfolk, Octopus or Serpent, whoever controls it.
#[test]
fn summon_leviathan_chapter_one_returns_the_other_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, SAHAGIN])
        .battlefield(P1, &[SERRA_ANGEL, ULTROS_OBNOXIOUS_OCTOPUS])
        .hand(P0, &[SUMMON_LEVIATHAN])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SUMMON_LEVIATHAN,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_hand(P1, &SERRA_ANGEL).is_some());
    assert!(s.find_on_battlefield(P0, &SAHAGIN).is_some(), "a Merfolk");
    assert!(
        s.find_on_battlefield(P1, &ULTROS_OBNOXIOUS_OCTOPUS)
            .is_some(),
        "an Octopus"
    );
    assert!(
        s.find_on_battlefield(P0, &SUMMON_LEVIATHAN).is_some(),
        "a Leviathan"
    );
}

/// Summon: Leviathan, chapter II: until end of turn, whenever one of those
/// creature types attacks you draw a card; other attackers don't.
#[test]
fn summon_leviathan_chapter_two_draws_when_sea_creatures_attack() {
    let s = Scenario::new()
        .battlefield(P0, &[SUMMON_LEVIATHAN, SAHAGIN, BEAR_CUB])
        .library(P0, &[ISLAND, ISLAND, ISLAND])
        .step(Step::Upkeep)
        .build();
    // The lore counter is added at the start of the main phase: chapter II.
    let s = advance_until(&s, |s| {
        s.turn.step == Step::PrecombatMain && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    let hand_before = s.player(P0).hand.len();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let sahagin = s.find_on_battlefield(P0, &SAHAGIN).unwrap();
    let s = attack(&s, P0, &[bear, sahagin], P1);
    let s = resolve_top(&s);
    assert_eq!(
        s.player(P0).hand.len(),
        hand_before + 1,
        "only the Merfolk drew"
    );
}

/// Summon: Shiva, chapter I: tap target creature an opponent controls and
/// stun it.
#[test]
fn summon_shiva_chapter_one_taps_and_stuns() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[SUMMON_SHIVA])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let mine = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(&s, P0, &SUMMON_SHIVA, vec![], Payment::from_pool()));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(mine)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "an opponent's creature only"
    );
    let s = choose_targets(&s, P0, vec![Target::Object(angel)]);
    let s = resolve_top(&s);
    assert!(s.object(angel).unwrap().tapped);
    assert_eq!(
        s.object(angel)
            .unwrap()
            .counter(&CounterKind::Named("stun".to_string())),
        1
    );
}

/// Summon: Shiva, chapter III: draw a card for each tapped creature your
/// opponents control (not the untapped or your own); then it's sacrificed.
#[test]
fn summon_shiva_chapter_three_draws_for_tapped_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[SUMMON_SHIVA])
        .battlefield_tapped(P0, &[BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .battlefield_tapped(P1, &[BEAR_CUB, BEAR_CUB])
        .counters(P0, &SUMMON_SHIVA, CounterKind::lore(), 1)
        .library(P0, &[ISLAND, ISLAND, ISLAND, ISLAND, ISLAND])
        .step(Step::Upkeep)
        .build();
    let s = advance_until(&s, |s| {
        s.turn.step == Step::PrecombatMain && !s.stack.is_empty()
    });
    let hand_before = s.player(P0).hand.len();
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), hand_before + 2);
    assert!(s.find_in_graveyard(P0, &SUMMON_SHIVA).is_some());
}

/// Swallowed by Leviathan: surveil 2, then the spell is countered unless
/// its controller pays {1} for each card in your graveyard.
#[test]
fn swallowed_by_leviathan_counters_unless_paid() {
    let setup = |spare: u32| {
        let s = Scenario::new()
            .active_player(P1)
            .hand(P1, &[LIGHTNING_BOLT])
            .mana(P1, ManaType::Red, 1 + spare)
            .hand(P0, &[SWALLOWED_BY_LEVIATHAN])
            .graveyard(P0, &[ISLAND])
            .library(P0, &[BEAR_CUB, SERRA_ANGEL, ISLAND])
            .mana(P0, ManaType::Blue, 3)
            .build();
        let s = cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Player(P0)],
            Payment::from_pool(),
        );
        let bolt = spell_at(&s, 0);
        let s = act(&s, GameAction::pass(P1));
        let s = cast(
            &s,
            P0,
            &SWALLOWED_BY_LEVIATHAN,
            vec![Target::Object(bolt)],
            Payment::from_pool(),
        );
        let s = resolve_top(&s);
        // Surveil 2: put the top card into the graveyard, so two cards.
        let top = s.player(P0).library[0];
        choose(&s, P0, vec![top])
    };
    // Two mana is enough for two cards.
    let s = setup(2);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::PayCost { .. },
            ..
        })
    ));
    let paid = pay(&s, P1, Some(Payment::from_pool()));
    let paid = resolve_top(&paid);
    assert_eq!(paid.player(P0).life, 17, "paid, the bolt resolved");
    // Declining counters it.
    let declined = pay(&s, P1, None);
    assert_eq!(declined.player(P0).life, 20);
    assert!(declined.find_in_graveyard(P1, &LIGHTNING_BOLT).is_some());
    // One spare mana isn't enough for two cards.
    let s = setup(1);
    assert!(
        apply(
            &s,
            GameAction::PayCost {
                player: P1,
                payment: Some(Payment::from_pool())
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

/// Syncopate: countered unless its controller pays {X}; a countered spell
/// is exiled instead of going to the graveyard.
#[test]
fn syncopate_counters_and_exiles_unless_paid() {
    let setup = |spare: u32| {
        let s = Scenario::new()
            .active_player(P1)
            .hand(P1, &[LIGHTNING_BOLT])
            .mana(P1, ManaType::Red, 1 + spare)
            .hand(P0, &[SYNCOPATE])
            .mana(P0, ManaType::Blue, 3)
            .build();
        let s = cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Player(P0)],
            Payment::from_pool(),
        );
        let bolt = spell_at(&s, 0);
        let s = act(&s, GameAction::pass(P1));
        let s = cast_x(
            &s,
            P0,
            &SYNCOPATE,
            vec![Target::Object(bolt)],
            2,
            Payment::from_pool(),
        );
        resolve_top(&s)
    };
    // Pays {2}: the bolt resolves.
    let s = setup(2);
    let paid = pay(&s, P1, Some(Payment::from_pool()));
    let paid = resolve_top(&paid);
    assert_eq!(paid.player(P0).life, 17);
    // Declines: countered and exiled.
    let declined = pay(&s, P1, None);
    assert_eq!(declined.player(P0).life, 20);
    assert!(declined.find_in_graveyard(P1, &LIGHTNING_BOLT).is_none());
    exiled(&declined, &LIGHTNING_BOLT);
}

/// The Lunar Whale: the top card of your library may be played only as long
/// as the Whale attacked this turn (crew it, then attack).
#[test]
fn the_lunar_whale_plays_the_top_card_after_attacking() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_LUNAR_WHALE, BEAR_CUB])
        .library(P0, &[ISLAND, ISLAND])
        .step(Step::PrecombatMain)
        .build();
    let whale = s.find_on_battlefield(P0, &THE_LUNAR_WHALE).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(s.may_look_at_top_of_library(P0));
    let top = s.player(P0).library[0];
    assert!(
        apply(
            &s,
            GameAction::play_land(P0, top).build(),
            &ApplyFlags::NONE
        )
        .is_err(),
        "the Whale hasn't attacked yet"
    );
    let i = ability_index(&s, whale, "Crew");
    let crew = Payment {
        additional: vec![AdditionalCost::Tap(vec![bear])],
        ..Payment::from_pool()
    };
    let s = resolve_top(&activate(&s, P0, whale, i, vec![], crew).unwrap());
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[whale], P1);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::PostcombatMain && s.pending.is_none() && s.priority.is_some()
    });
    let top = s.player(P0).library[0];
    let s = act(&s, GameAction::play_land(P0, top).build());
    assert_eq!(s.find_all_on_battlefield(P0, &ISLAND).len(), 1);
}

/// The Prima Vista: with four or more mana spent on a noncreature spell it
/// becomes an artifact creature until end of turn; with less it doesn't.
#[test]
fn the_prima_vista_becomes_a_creature_on_a_big_noncreature_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_PRIMA_VISTA, BEAR_CUB])
        .hand(P0, &[EJECT, MAGIC_DAMPER])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Blue, 5)
        .build();
    let vista = s.find_on_battlefield(P0, &THE_PRIMA_VISTA).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let small = cast(
        &s,
        P0,
        &MAGIC_DAMPER,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    );
    assert_eq!(small.stack.len(), 1, "no trigger");
    assert!(!small.characteristics(vista).unwrap().is_creature());
    let big = cast(
        &s,
        P0,
        &EJECT,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    );
    let big = resolve_top(&big);
    assert!(big.characteristics(vista).unwrap().is_creature());
    assert_eq!((big.power(vista), big.toughness(vista)), (Some(5), Some(3)));
}

/// Travel the Overworld: affinity for Towns, then draw four.
#[test]
fn travel_the_overworld_costs_less_for_each_town_and_draws_four() {
    let town = || CardDefinition::land(ISLAND, "Test Town").with_subtypes(&["Town"]);
    let s = Scenario::new()
        .permanent(P0, town())
        .permanent(P0, town())
        .hand(P0, &[TRAVEL_THE_OVERWORLD])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Blue, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TRAVEL_THE_OVERWORLD,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), 4);
    let none = Scenario::new()
        .hand(P0, &[TRAVEL_THE_OVERWORLD])
        .mana(P0, ManaType::Blue, 5)
        .build();
    assert!(
        try_cast(
            &none,
            P0,
            &TRAVEL_THE_OVERWORLD,
            vec![],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Valkyrie Aerial Unit: affinity for artifacts, then surveil 2 as it
/// enters.
#[test]
fn valkyrie_aerial_unit_costs_less_for_artifacts_and_surveils() {
    let s = Scenario::new()
        .battlefield(P0, &[CARGO_SHIP, ETHER])
        .hand(P0, &[VALKYRIE_AERIAL_UNIT])
        .library(P0, &[ISLAND, BEAR_CUB, SERRA_ANGEL])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &VALKYRIE_AERIAL_UNIT,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let top = s.player(P0).library[0];
    let s = choose(&s, P0, vec![top, s.player(P0).library[1]]);
    assert_eq!(s.player(P0).graveyard.len(), 2);
    let unit = s.find_on_battlefield(P0, &VALKYRIE_AERIAL_UNIT).unwrap();
    assert!(s.has_keyword(unit, Keyword::Flying));
    let too_few = Scenario::new()
        .battlefield(P0, &[CARGO_SHIP])
        .hand(P0, &[VALKYRIE_AERIAL_UNIT])
        .mana(P0, ManaType::Blue, 5)
        .build();
    assert!(
        try_cast(
            &too_few,
            P0,
            &VALKYRIE_AERIAL_UNIT,
            vec![],
            Payment::from_pool()
        )
        .is_err(),
        "one artifact isn't enough"
    );
}

/// Ultimecia, Temporal Threat: taps every creature your opponents control
/// as it enters, and draws a card for each creature you control that deals
/// combat damage to a player.
#[test]
fn ultimecia_temporal_threat_taps_their_creatures_and_draws_on_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL, BEAR_CUB])
        .hand(P0, &[ULTIMECIA_TEMPORAL_THREAT])
        .library(P0, &[ISLAND, ISLAND])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let mine = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ULTIMECIA_TEMPORAL_THREAT,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    for id in s.permanents_controlled_by(P1) {
        assert!(s.object(id).unwrap().tapped, "all their creatures");
    }
    assert!(!s.object(mine).unwrap().tapped);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[mine], P1);
    let hand_before = s.player(P0).hand.len();
    let s = advance_until(&s, |s| s.player(P1).life < 20);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), hand_before + 1);
}

/// Ultros: four or more mana spent on a noncreature spell taps and stuns
/// an opposing creature; eight or more also gives it eight counters.
#[test]
fn ultros_taps_and_stuns_with_four_mana_and_grows_with_eight() {
    let s = Scenario::new()
        .battlefield(P0, &[ULTROS_OBNOXIOUS_OCTOPUS])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[EJECT, MAGIC_DAMPER])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Blue, 5)
        .build();
    let ultros = s
        .find_on_battlefield(P0, &ULTROS_OBNOXIOUS_OCTOPUS)
        .unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let small = cast(
        &s,
        P0,
        &MAGIC_DAMPER,
        vec![Target::Object(ultros)],
        Payment::from_pool(),
    );
    assert_eq!(small.stack.len(), 1, "no trigger under four mana");
    let big = cast(
        &s,
        P0,
        &EJECT,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    );
    let big = choose_targets(&big, P0, vec![Target::Object(angel)]);
    // The trigger is on top of Eject: it resolves first.
    let big = resolve_top(&big);
    let tapped = big.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    assert!(big.object(tapped).unwrap().tapped);
    assert_eq!(
        big.object(tapped)
            .unwrap()
            .counter(&CounterKind::Named("stun".to_string())),
        1
    );
    assert_eq!(fin_blue_plus(&big, ultros), 0, "four mana isn't eight");
}

/// Ultros: eight mana spent on a noncreature spell puts eight counters on it.
#[test]
fn ultros_gets_eight_counters_with_eight_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[ULTROS_OBNOXIOUS_OCTOPUS])
        .hand(P0, &[SYNCOPATE])
        .active_player(P1)
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .mana(P0, ManaType::Blue, 8)
        .build();
    let ultros = s
        .find_on_battlefield(P0, &ULTROS_OBNOXIOUS_OCTOPUS)
        .unwrap();
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let bolt = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P1));
    let s = cast_x(
        &s,
        P0,
        &SYNCOPATE,
        vec![Target::Object(bolt)],
        7,
        Payment::from_pool(),
    );
    // The four-mana trigger wants a target: P1 has no creature, so only the
    // eight-counter trigger goes on the stack.
    assert_eq!(s.stack.len(), 3, "Bolt, Syncopate and the counters trigger");
    let s = resolve_top(&s);
    assert_eq!(fin_blue_plus(&s, ultros), 8);
}

/// Y'shtola Rhul: at your end step she blinks a creature you control; if it
/// is the first end step of the turn there is an additional one (the second
/// doesn't add a third).
#[test]
fn yshtola_rhul_blinks_and_adds_an_additional_end_step() {
    let s = Scenario::new()
        .battlefield(P0, &[YSHTOLA_RHUL, BEAR_CUB])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .step(Step::PostcombatMain)
        .build();
    let old_bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let mut s = advance_until(&s, |s| s.turn.step == Step::End && s.pending.is_some());
    let mut triggers = 0;
    // Play out the end steps: the trigger asks for its target once in each.
    for _ in 0..30 {
        if s.turn.active_player != P0 {
            break;
        }
        if let Some(Decision::TriggerTargets { .. }) = s.pending {
            triggers += 1;
            let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
            s = choose_targets(&s, P0, vec![Target::Object(bear)]);
        } else if !s.stack.is_empty() {
            s = resolve_top(&s);
        } else if s.pending.is_none() {
            s = act(&s, GameAction::pass(s.priority.unwrap()));
        } else {
            break;
        }
    }
    assert_eq!(triggers, 2, "the end step and the additional end step");
    let new_bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_ne!(new_bear, old_bear, "it was exiled and returned");
}

/// Stolen Uniform: the opponent's Equipment is ours until end of turn,
/// attached to our creature; when control goes back in the cleanup step,
/// it's unattached (not left on our creature).
#[test]
fn stolen_uniform_borrows_an_equipment_and_unattaches_it_as_it_goes_back() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB])
        .attached(P1, &FIRESHRIEKER, P1, &BEAR_CUB)
        .hand(P0, &[STOLEN_UNIFORM])
        .mana(P0, ManaType::Blue, 1)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let blade = s.find_on_battlefield(P1, &FIRESHRIEKER).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &STOLEN_UNIFORM,
        vec![Target::Object(bears), Target::Object(blade)],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(blade).unwrap().controller, P0);
    assert_eq!(s.object(blade).unwrap().attached_to, Some(bears));
    assert!(s.has_keyword(bears, Keyword::DoubleStrike));
    let s = advance_until(&s, |s| s.turn.active_player == P1 && s.stack.is_empty());
    let blade = s.object(blade).unwrap();
    assert_eq!(blade.controller, P1);
    assert_eq!(blade.attached_to, None, "unattached from our creature");
    assert!(!s.has_keyword(bears, Keyword::DoubleStrike));
}

/// The Water Crystal: blue spells cost {1} less; its ability mills the
/// opponent a card per card in our hand, plus four.
#[test]
fn the_water_crystal_mills_that_many_plus_four() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_WATER_CRYSTAL])
        .hand(P0, &[BEAR_CUB, FOREST])
        .unknown_library(P1, 20)
        .mana(P0, ManaType::Blue, 6)
        .build();
    let crystal = s.find_on_battlefield(P0, &THE_WATER_CRYSTAL).unwrap();
    let index = ability_index(&s, crystal, "Each opponent mills");
    let s = resolve_top(&activate(&s, P0, crystal, index, vec![], Payment::from_pool()).unwrap());
    assert_eq!(
        s.player(P1).graveyard.len(),
        6,
        "two cards in hand, plus four"
    );
}

/// The Water Crystal: "Blue spells you cast cost {1} less to cast": a
/// Divination ({2}{U}) for two mana; a green Grizzly Bears ({1}{G}) still
/// costs two.
#[test]
fn the_water_crystal_makes_blue_spells_cheaper() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_WATER_CRYSTAL])
        .hand(P0, &[DIVINATION, GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &DIVINATION, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).hand.len(), 3, "the Bears and two cards");
    let s = Scenario::new()
        .battlefield(P0, &[THE_WATER_CRYSTAL])
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 1)
        .build();
    assert!(try_cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()).is_err());
}

/// Edgar, King of Figaro: entering, it draws a card for each artifact we
/// control.
#[test]
fn edgar_draws_for_each_artifact() {
    let s = Scenario::new()
        .battlefield(P0, &[ORNITHOPTER, ORNITHOPTER, FIRESHRIEKER])
        .battlefield(P1, &[ORNITHOPTER])
        .hand(P0, &[EDGAR_KING_OF_FIGARO])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Blue, 6)
        .build();
    let s = cast(&s, P0, &EDGAR_KING_OF_FIGARO, vec![], Payment::from_pool());
    let s = advance_until(&s, |s| s.stack.is_empty());
    assert_eq!(s.player(P0).hand.len(), 3);
}

/// Edgar, King of Figaro: "Two-Headed Coin — The first time you flip one
/// or more coins each turn, those coins come up heads and you win those
/// flips": the first flip each turn is won, whatever the seed.
#[test]
fn edgar_wins_the_first_coin_flip_each_turn() {
    let gamble = CardDefinition::sorcery(OracleId::new("gamble"), "Gamble", "{0}").spell(
        vec![],
        Effect::flip_coin(Some(Effect::gain_life(1)), Some(Effect::gain_life(10))),
    );
    for seed in 0..10 {
        let s = Scenario::new()
            .seed(seed)
            .battlefield(P0, &[EDGAR_KING_OF_FIGARO])
            .card_in_hand(P0, gamble.clone())
            .build();
        let s = resolve_top(&cast(
            &s,
            P0,
            &OracleId::new("gamble"),
            vec![],
            Payment::from_pool(),
        ));
        assert_eq!(s.player(P0).life, 21);
    }
}

/// Casts a job select Equipment from P0's hand and resolves it and its
/// trigger (rule 702.182a): the state, the Hero and the Equipment, attached
/// to it.
fn job_select(s: &GameState, card: &OracleId) -> (GameState, ObjectId, ObjectId) {
    let s = resolve_top(&cast(s, P0, card, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    let hero = s
        .find_on_battlefield_named(P0, "Hero Token")
        .expect("a Hero");
    let equipment = s.find_on_battlefield(P0, card).unwrap();
    assert_eq!(s.object(equipment).unwrap().attached_to, Some(hero));
    (s, hero, equipment)
}

#[test]
fn astrologians_planisphere_counter_on_noncreature_spell_and_third_draw() {
    let s = Scenario::new()
        .hand(P0, &[ASTROLOGIANS_PLANISPHERE, OPT])
        .library(P0, &[ISLAND, ISLAND, ISLAND, ISLAND])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let (s, hero, _) = job_select(&s, &ASTROLOGIANS_PLANISPHERE);
    assert!(s.characteristics(hero).unwrap().has_subtype("Wizard"));
    assert_eq!(s.power(hero), Some(1));
    // Opt is a noncreature spell (+1), and scrying then drawing is the first draw.
    let s = cast(&s, P0, &OPT, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    assert_eq!(s.power(hero), Some(2));
    let s = resolve_top(&s);
    let s = keep_all(&s);
    assert_eq!(s.power(hero), Some(2), "the first draw doesn't count");
}

#[test]
fn astrologians_planisphere_counts_the_third_draw_each_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &ASTROLOGIANS_PLANISPHERE, P0, &BEAR_CUB)
        .hand(P0, &[ANCESTRAL_RECALL])
        .library(P0, &[ISLAND, ISLAND, ISLAND])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = cast(
        &s,
        P0,
        &ANCESTRAL_RECALL,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    // The cast trigger resolves first (+1), then three draws: the third (+1).
    let s = resolve_top(&s);
    assert_eq!(s.power(bear), Some(3));
    let s = resolve_top(&s);
    let s = resolve_top(&s);
    assert_eq!(s.power(bear), Some(4));
}

#[test]
fn gogo_copies_an_ability_x_times_with_new_targets() {
    let s = Scenario::new()
        .battlefield(P0, &[GOGO_MASTER_OF_MIMICRY, PRODIGAL_PYROMANCER])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let gogo = s.find_on_battlefield(P0, &GOGO_MASTER_OF_MIMICRY).unwrap();
    let pyromancer = s.find_on_battlefield(P0, &PRODIGAL_PYROMANCER).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let ping = ability_index(&s, pyromancer, "damage");
    let s = activate(
        &s,
        P0,
        pyromancer,
        ping,
        vec![Target::Player(P1)],
        Payment::default(),
    )
    .unwrap();
    let ability = s.stack.last().unwrap().ability_id.unwrap();
    let copy = ability_index(&s, gogo, "Copy target");
    let gogo_with = |x| {
        activate_x(
            &s,
            P0,
            gogo,
            copy,
            vec![Target::Object(ability)],
            Payment::from_pool(),
            x,
        )
    };
    assert!(gogo_with(0).is_err(), "X can't be 0");
    let s = resolve_top(&gogo_with(2).unwrap());
    // Each copy may have new targets: the first at the Bear, the second
    // at P1 again.
    let s = choose_targets(&s, P0, vec![Target::Object(bear)]);
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    assert_eq!(s.stack.len(), 3);
    let mut s = s;
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    assert_eq!(s.player(P1).life, 18);
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_none(), "1 damage");
    assert_eq!(s.object(bear).unwrap().damage, 1);
}

#[test]
fn gogos_ability_cant_be_copied() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                GOGO_MASTER_OF_MIMICRY,
                PRODIGAL_PYROMANCER,
                LITHOFORM_ENGINE,
            ],
        )
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let gogo = s.find_on_battlefield(P0, &GOGO_MASTER_OF_MIMICRY).unwrap();
    let pyromancer = s.find_on_battlefield(P0, &PRODIGAL_PYROMANCER).unwrap();
    let engine = s.find_on_battlefield(P0, &LITHOFORM_ENGINE).unwrap();
    let ping = ability_index(&s, pyromancer, "damage");
    let s = activate(
        &s,
        P0,
        pyromancer,
        ping,
        vec![Target::Player(P1)],
        Payment::default(),
    )
    .unwrap();
    let ability = s.stack.last().unwrap().ability_id.unwrap();
    let copy = ability_index(&s, gogo, "Copy target");
    let s = activate_x(
        &s,
        P0,
        gogo,
        copy,
        vec![Target::Object(ability)],
        Payment::from_pool(),
        1,
    )
    .unwrap();
    let gogos = s.stack.last().unwrap().ability_id.unwrap();
    let s = activate(
        &s,
        P0,
        engine,
        0,
        vec![Target::Object(gogos)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.stack.len(), 2, "Gogo's ability wasn't copied");
}

#[test]
fn quistis_trepe_casts_an_opponents_instant_with_any_mana_then_exiles_it() {
    let s = Scenario::new()
        .hand(P0, &[QUISTIS_TREPE])
        .graveyard(P1, &[SHOCK])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = resolve_top(&cast(&s, P0, &QUISTIS_TREPE, vec![], Payment::from_pool()));
    let shock = s.find_in_graveyard(P1, &SHOCK).unwrap();
    let s = choose_targets(&s, P0, vec![Target::Object(shock)]);
    let s = resolve_top(&s);
    // Blue mana pays Shock's {R}.
    let s = cast_from(
        &s,
        P0,
        shock,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 18);
    assert!(s.find_in_graveyard(P1, &SHOCK).is_none());
    assert!(
        s.exile
            .iter()
            .any(|id| s.object(*id).unwrap().card.name == "Shock")
    );
}

fn ice_magic(mode: usize, blue: u32, colorless: u32) -> GameState {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB])
        .library(P1, &[FOREST, FOREST])
        .hand(P0, &[ICE_MAGIC])
        .mana(P0, ManaType::Blue, blue)
        .mana(P0, ManaType::Colorless, colorless)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    cast_mode(
        &s,
        P0,
        &ICE_MAGIC,
        vec![Target::Object(bear)],
        Payment::from_pool(),
        Some(mode),
    )
}

#[test]
fn ice_magic_blizzard_bounces_a_creature() {
    let s = resolve_top(&ice_magic(0, 2, 0));
    assert!(s.find_in_hand(P1, &BEAR_CUB).is_some());
}

#[test]
fn ice_magic_blizzara_owner_puts_it_on_top_or_bottom() {
    let s = ice_magic(1, 2, 2);
    assert_eq!(s.player(P0).mana_pool.total(), 0, "{{1}}{{U}} + {{2}}");
    let s = resolve_top(&s);
    // The owner chooses: 1 is the bottom.
    let s = option(&s, P1, 1);
    let bottom = *s.player(P1).library.last().unwrap();
    assert_eq!(s.object(bottom).unwrap().card.name, "Bear Cub");
}

#[test]
fn ice_magic_blizzaga_shuffles_it_into_its_owners_library() {
    let s = resolve_top(&ice_magic(2, 3, 5));
    assert_eq!(s.player(P1).library.len(), 3);
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
}

#[test]
fn sages_nouliths_untaps_an_attacking_creature() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &SAGES_NOULITHS, P0, &BEAR_CUB)
        .battlefield(P0, &[SAVANNAH_LIONS])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(3), Some(2)));
    assert!(s.characteristics(bear).unwrap().has_subtype("Cleric"));
    let s = attack(&s, P0, &[bear, lions], P1);
    let s = choose_targets(&s, P0, vec![Target::Object(lions)]);
    let s = resolve_top(&s);
    assert!(!s.object(lions).unwrap().tapped);
    assert!(s.object(bear).unwrap().tapped);
}

#[test]
fn thiefs_knife_draws_on_combat_damage_to_a_player() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &THIEFS_KNIFE, P0, &BEAR_CUB)
        .library(P0, &[ISLAND])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(3), Some(3)));
    assert!(s.characteristics(bear).unwrap().has_subtype("Rogue"));
    let s = resolve_top(&hit_unblocked(&s, bear));
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(s.player(P0).hand.len(), 1);
}

#[test]
fn thiefs_knife_job_select() {
    let s = Scenario::new()
        .hand(P0, &[THIEFS_KNIFE])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let (s, hero, _) = job_select(&s, &THIEFS_KNIFE);
    assert_eq!((s.power(hero), s.toughness(hero)), (Some(2), Some(2)));
}
