//! Behaviour tests for the colorless Commander Masters (CMM) cards, each
//! checked against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

/// Zhulodok: "Colorless spells you cast from your hand with mana value 7 or
/// greater have 'Cascade, cascade.'"
#[test]
fn zhulodok_gives_big_colorless_spells_two_cascades() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[ZHULODOK_VOID_GORGER])
        .hand(P0, &[ELDRAZI_DEVASTATOR, MEMNITE, ENORMOUS_BALOTH])
        .library(P0, &[FOREST, GRIZZLY_BEARS, MOUNTAIN, CRAW_WURM, ISLAND])
        .build();
    for small_or_colored in [MEMNITE, ENORMOUS_BALOTH] {
        let s = cast(&s, P0, &small_or_colored, vec![], Payment::from_pool());
        assert_eq!(s.stack.len(), 1);
    }
    let s = cast(&s, P0, &ELDRAZI_DEVASTATOR, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 3);
    // Leaving doesn't stop them (ruling); each resolves separately.
    let s = resolve_top(&s);
    let s = cast_from(&s, P0, exiled(&s, &GRIZZLY_BEARS), vec![], free()).unwrap();
    // The Bears resolve before the second cascade.
    let s = resolve_top(&s);
    bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&s);
    let s = option(&s, P0, 0);
    assert!(s.exile.is_empty());
    assert_eq!(s.player(P0).library.len(), 4);
    let s = resolve_top(&s);
    bf(&s, P0, &ELDRAZI_DEVASTATOR);
}

/// Omarthis: "enters with X +1/+1 counters"; "Whenever you put one or more
/// +1/+1 counters on another colorless creature, you may put a +1/+1
/// counter on Omarthis" (a creature entering with them included: ruling).
#[test]
fn omarthis_grows_with_other_colorless_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[MEMNITE, GRIZZLY_BEARS])
        .hand(
            P0,
            &[
                OMARTHIS_GHOSTFIRE_INITIATE,
                WALKING_BALLISTA,
                BATTLEGROWTH,
                BATTLEGROWTH,
            ],
        )
        .mana(P0, ManaType::Green, 9)
        .build();
    let s = cast_x(
        &s,
        P0,
        &OMARTHIS_GHOSTFIRE_INITIATE,
        vec![],
        2,
        Payment::from_pool(),
    );
    assert_eq!(s.player(P0).mana_pool.total(), 5);
    let s = resolve_top(&s);
    let it = bf(&s, P0, &OMARTHIS_GHOSTFIRE_INITIATE);
    assert_eq!(pt(&s, it), (2, 2));
    assert!(s.stack.is_empty(), "not for its own counters");
    let colored = play(&s, P0, &BATTLEGROWTH, vec![obj(bf(&s, P0, &GRIZZLY_BEARS))]);
    assert!(colored.stack.is_empty());
    let itself = play(&s, P0, &BATTLEGROWTH, vec![obj(it)]);
    assert!(itself.stack.is_empty());
    let s = resolve_top(&play(
        &s,
        P0,
        &BATTLEGROWTH,
        vec![obj(bf(&s, P0, &MEMNITE))],
    ));
    assert_eq!(pt(&option(&s, P0, 0), it), (2, 2));
    let s = option(&s, P0, 1);
    assert_eq!(pt(&s, it), (3, 3));
    let s = cast_x(&s, P0, &WALKING_BALLISTA, vec![], 1, Payment::from_pool());
    let s = option(&resolve_top(&resolve_top(&s)), P0, 1);
    assert_eq!(pt(&s, it), (4, 4));
}

/// Omarthis: "When Omarthis dies, manifest a number of cards from the top
/// of your library equal to the number of counters on it": every kind.
#[test]
fn omarthis_dying_manifests_a_card_for_each_counter() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[OMARTHIS_GHOSTFIRE_INITIATE])
        .counters(
            P0,
            &OMARTHIS_GHOSTFIRE_INITIATE,
            CounterKind::PlusOnePlusOne,
            2,
        )
        .counters(
            P0,
            &OMARTHIS_GHOSTFIRE_INITIATE,
            CounterKind::Named("charge".into()),
            1,
        )
        .hand(P0, &[MURDER])
        .library(P0, &[GRIZZLY_BEARS, FOREST, SHOCK, ISLAND])
        .build();
    let it = bf(&s, P0, &OMARTHIS_GHOSTFIRE_INITIATE);
    let s = resolve_stack(&play(&s, P0, &MURDER, vec![obj(it)]));
    let manifested = s.permanents_controlled_by(P0);
    assert_eq!(manifested.len(), 3);
    assert!(manifested.iter().all(|id| pt(&s, *id) == (2, 2)));
    assert_eq!(s.player(P0).library.len(), 1);
}

/// Abstruse Archaic: "{1}, {T}: Copy target activated or triggered ability
/// you control from a colorless source."
#[test]
fn abstruse_archaic_copies_an_ability_from_a_colorless_source() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[ABSTRUSE_ARCHAIC, MIND_STONE])
        .hand(P0, &[HELPFUL_HUNTER, ICHOR_WELLSPRING])
        .unknown_library(P0, 9)
        .build();
    let copy = |s: &GameState| {
        let ability = s.stack[0].ability_id.unwrap();
        use_ability(s, P0, &ABSTRUSE_ARCHAIC, "Copy target", vec![obj(ability)])
    };
    // The Hunter is white.
    assert!(copy(&play(&s, P0, &HELPFUL_HUNTER, vec![])).is_err());
    let wellspring = play(&s, P0, &ICHOR_WELLSPRING, vec![]);
    let drew = resolve_stack(&copy(&wellspring).unwrap());
    assert_eq!(drew.player(P0).hand.len(), 1 + 2);
    // A source its own cost sacrificed, as it last existed (rule 113.7a).
    let stone = use_ability(&s, P0, &MIND_STONE, "Draw a card", vec![]).unwrap();
    assert!(stone.find_in_graveyard(P0, &MIND_STONE).is_some());
    let drew = resolve_stack(&copy(&stone).unwrap());
    assert_eq!(drew.player(P0).hand.len(), 2 + 2);
}

fn revealing(s: &GameState, card: &OracleId) -> Payment {
    Payment {
        additional: vec![AdditionalCost::Reveal(s.find_in_hand(P0, card).unwrap())],
        ..Payment::from_pool()
    }
}

/// Calamity of the Titans: "reveal a colorless creature card from your
/// hand. Exile each creature and planeswalker with mana value less than the
/// revealed card's mana value."
#[test]
fn calamity_of_the_titans_exiles_what_costs_less() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[GRIZZLY_BEARS, SOL_RING])
        .battlefield(P1, &[ELDRAZI_DEVASTATOR, JACE_BELEREN, ORNITHOPTER])
        .hand(
            P0,
            &[
                CALAMITY_OF_THE_TITANS,
                ELDRAZI_DEVASTATOR,
                MEMNITE,
                CRAW_WURM,
            ],
        )
        .build();
    let aimed =
        |card: &OracleId| try_cast(&s, P0, &CALAMITY_OF_THE_TITANS, vec![], revealing(&s, card));
    assert!(aimed(&CRAW_WURM).is_err());
    assert!(
        try_cast(
            &s,
            P0,
            &CALAMITY_OF_THE_TITANS,
            vec![],
            Payment::from_pool()
        )
        .is_err()
    );
    let check = |s: &GameState| {
        assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
        assert!(s.find_on_battlefield(P1, &JACE_BELEREN).is_none());
        assert!(s.find_on_battlefield(P1, &ORNITHOPTER).is_none());
        bf(s, P1, &ELDRAZI_DEVASTATOR);
        bf(s, P0, &SOL_RING);
    };
    let after = resolve_top(&aimed(&ELDRAZI_DEVASTATOR).unwrap());
    check(&after);
    assert!(after.find_in_hand(P0, &ELDRAZI_DEVASTATOR).is_some());
    // Nothing costs less than 0.
    let zero = resolve_top(&aimed(&MEMNITE).unwrap());
    assert!(zero.exile.is_empty());
    bf(&zero, P1, &ORNITHOPTER);
}

/// Desecrate Reality: exile up to one target permanent an opponent controls
/// with an even mana value; with adamant, return a permanent card with an
/// odd one from your graveyard to the battlefield.
#[test]
fn desecrate_reality_exiles_even_and_returns_odd() {
    let with = |mana: ManaType| {
        Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[FOREST, GRIZZLY_BEARS, ELVISH_MYSTIC])
            .graveyard(P0, &[ELVISH_MYSTIC, SHOCK, GRIZZLY_BEARS, LLANOWAR_ELVES])
            .hand(P0, &[DESECRATE_REALITY])
            .mana(P0, mana, 7)
            .build()
    };
    let s = with(ManaType::Colorless);
    let aimed = |id| {
        try_cast(
            &s,
            P0,
            &DESECRATE_REALITY,
            vec![obj(id)],
            Payment::from_pool(),
        )
    };
    assert!(aimed(bf(&s, P1, &ELVISH_MYSTIC)).is_err());
    assert!(aimed(bf(&s, P0, &GRIZZLY_BEARS)).is_err());
    // Zero is even.
    let s = resolve_top(&aimed(bf(&s, P1, &FOREST)).unwrap());
    exiled(&s, &FOREST);
    for card in [SHOCK, GRIZZLY_BEARS] {
        let choice = GameAction::ChooseObjects {
            player: P0,
            objects: vec![s.find_in_graveyard(P0, &card).unwrap()],
        };
        assert!(apply(&s, choice, &ApplyFlags::NONE).is_err());
    }
    let mystic = s.find_in_graveyard(P0, &ELVISH_MYSTIC).unwrap();
    let s = choose(&s, P0, vec![mystic]);
    bf(&s, P0, &ELVISH_MYSTIC);
    // No colorless mana, no target: nothing happens.
    let s = with(ManaType::Blue);
    let s = play(&s, P0, &DESECRATE_REALITY, vec![]);
    assert!(s.pending.is_none());
    assert_eq!(s.permanents_controlled_by(P0).len(), 1);
    assert!(s.exile.is_empty());
}

/// Flayer of Loyalties: "When you cast this spell, gain control of target
/// creature until end of turn. Untap that creature. Until end of turn, it
/// has base power and toughness 10/10 and gains trample, annihilator 2, and
/// haste."
#[test]
fn flayer_of_loyalties_borrows_a_creature_as_a_titan() {
    let s = Scenario::new()
        .battlefield_tapped(P1, &[GRIZZLY_BEARS])
        .battlefield(P1, &[FOREST, FOREST, FOREST])
        .hand(P0, &[FLAYER_OF_LOYALTIES])
        .mana(P0, ManaType::Colorless, 10)
        .unknown_library(P1, 3)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = cast(&s, P0, &FLAYER_OF_LOYALTIES, vec![], Payment::from_pool());
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(bears)]));
    assert_eq!(s.stack.len(), 1, "before the spell");
    let o = s.object(bears).unwrap();
    assert_eq!(o.controller, P0);
    assert!(!o.tapped);
    assert_eq!(pt(&s, bears), (10, 10));
    assert!(s.has_keyword(bears, Keyword::Trample) && s.has_keyword(bears, Keyword::Haste));
    let s = to_declare_attackers(&resolve_top(&s));
    let s = resolve_top(&attack(&s, P0, &[bears], P1));
    let lands = s.find_all_on_battlefield(P1, &FOREST);
    let s = choose(&s, P1, lands[..2].to_vec());
    assert_eq!(s.find_all_on_battlefield(P1, &FOREST).len(), 1);
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    assert_eq!(s.object(bears).unwrap().controller, P1);
    assert_eq!(pt(&s, bears), (2, 2));
}

/// Rise of the Eldrazi: can't be countered; "Destroy target permanent.
/// Target player draws four cards. Take an extra turn after this one. Exile
/// Rise of the Eldrazi."
#[test]
fn rise_of_the_eldrazi_does_it_all() {
    let s = Scenario::new()
        .battlefield(P1, &[FOREST])
        .hand(P0, &[RISE_OF_THE_ELDRAZI])
        .hand(P1, &[COUNTERSPELL])
        .mana(P0, ManaType::Colorless, 12)
        .mana(P1, ManaType::Blue, 2)
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .build();
    let targets = vec![obj(bf(&s, P1, &FOREST)), Target::Player(P0)];
    let s = cast(&s, P0, &RISE_OF_THE_ELDRAZI, targets, Payment::from_pool());
    let spell = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P0));
    let s = play(&s, P1, &COUNTERSPELL, vec![obj(spell)]);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &FOREST).is_some());
    assert_eq!(s.player(P0).hand.len(), 4);
    exiled(&s, &RISE_OF_THE_ELDRAZI);
    let s = advance_until(&s, |s| s.turn.number == 2);
    assert_eq!(s.turn.active_player, P0);
}

/// Skittering Cicada: "You may cast colorless spells as though they had
/// flash. Whenever you cast a colorless spell, until end of turn, this
/// creature gains trample and gets +X/+X, where X is that spell's mana
/// value."
#[test]
fn skittering_cicada_grows_and_gives_colorless_spells_flash() {
    let s = plenty(Scenario::new(), P0)
        .active_player(P1)
        .battlefield(P0, &[SKITTERING_CICADA])
        .hand(P0, &[ELDRAZI_DEVASTATOR, GRIZZLY_BEARS, SHOCK])
        .build();
    let s = act(&s, GameAction::pass(P1));
    let it = bf(&s, P0, &SKITTERING_CICADA);
    assert!(try_cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()).is_err());
    let shock = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(shock.stack.len(), 1);
    assert!(!s.has_keyword(it, Keyword::Trample));
    let s = resolve_top(&cast(
        &s,
        P0,
        &ELDRAZI_DEVASTATOR,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 1, "before the spell");
    assert_eq!(pt(&s, it), (10, 10));
    assert!(s.has_keyword(it, Keyword::Trample));
}

/// Ugin's Mastery: "Whenever you cast a colorless creature spell, manifest
/// the top card of your library"; "Whenever you attack with creatures with
/// total power 6 or greater, you may turn a face-down creature you control
/// face up."
#[test]
fn ugins_mastery_manifests_and_turns_face_up() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[UGINS_MASTERY, CRAW_WURM])
        .hand(P0, &[MEMNITE, MIND_STONE, GRIZZLY_BEARS])
        .library(P0, &[LLANOWAR_ELVES, FOREST])
        .build();
    for other in [MIND_STONE, GRIZZLY_BEARS] {
        let s = cast(&s, P0, &other, vec![], Payment::from_pool());
        assert_eq!(s.stack.len(), 1);
    }
    let s = resolve_stack(&cast(&s, P0, &MEMNITE, vec![], Payment::from_pool()));
    let face_down = s
        .permanents_controlled_by(P0)
        .into_iter()
        .find(|id| s.object(*id).unwrap().face_down)
        .expect("a manifested card");
    assert_eq!(pt(&s, face_down), (2, 2));
    let s = to_declare_attackers(&s);
    let wurm = bf(&s, P0, &CRAW_WURM);
    let s = attack(&s, P0, &[wurm], P1);
    let s = resolve_top(&s);
    let no = choose(&s, P0, vec![]);
    assert_eq!(pt(&no, face_down), (2, 2));
    let s = choose(&s, P0, vec![face_down]);
    assert_eq!(pt(&s, face_down), (1, 1));
}

/// Ugin's Mastery: the total power is judged as the attack happens (rule
/// 603.2): less than 6 doesn't trigger; losing the attacker later doesn't
/// stop it.
#[test]
fn ugins_mastery_judges_the_attack_as_it_happens() {
    let s = plenty(Scenario::new(), P0)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[UGINS_MASTERY, CRAW_WURM, GRIZZLY_BEARS])
        .hand(P0, &[MURDER])
        .build();
    let (wurm, bears) = (bf(&s, P0, &CRAW_WURM), bf(&s, P0, &GRIZZLY_BEARS));
    assert!(attack(&s, P0, &[bears], P1).stack.is_empty());
    let s = attack(&s, P0, &[wurm], P1);
    assert_eq!(s.stack.len(), 1);
    let s = play(&s, P0, &MURDER, vec![obj(wurm)]);
    assert_eq!(s.stack.len(), 1);
}

/// Darksteel Monolith: "Once each turn, you may pay {0} rather than pay the
/// mana cost for a colorless spell you cast from your hand."
#[test]
fn darksteel_monolith_casts_one_colorless_spell_free() {
    let s = Scenario::new()
        .battlefield(P0, &[DARKSTEEL_MONOLITH])
        .hand(P0, &[ELDRAZI_DEVASTATOR, MIND_STONE, GRIZZLY_BEARS])
        .build();
    let zero = || Payment {
        alternative: Some(AlternativeCost::Allowed),
        ..Payment::default()
    };
    assert!(s.has_keyword(bf(&s, P0, &DARKSTEEL_MONOLITH), Keyword::Indestructible));
    assert!(try_cast(&s, P0, &GRIZZLY_BEARS, vec![], zero()).is_err());
    let s = resolve_top(&cast(&s, P0, &ELDRAZI_DEVASTATOR, vec![], zero()));
    bf(&s, P0, &ELDRAZI_DEVASTATOR);
    assert!(try_cast(&s, P0, &MIND_STONE, vec![], zero()).is_err());
}

/// Calamity of the Titans, ruling: "The colorless creature card you reveal
/// doesn't have to still be in your hand as Calamity of the Titans
/// resolves. If it's not, use its mana value as it last existed in your
/// hand" (rule 608.2h).
#[test]
fn calamity_of_the_titans_remembers_a_revealed_card_that_left_the_hand() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .permanent(P0, discarder())
        .hand(P0, &[CALAMITY_OF_THE_TITANS, ELDRAZI_DEVASTATOR])
        .build();
    let paid = revealing(&s, &ELDRAZI_DEVASTATOR);
    let s = cast(&s, P0, &CALAMITY_OF_THE_TITANS, vec![], paid);
    let card = s.find_in_hand(P0, &ELDRAZI_DEVASTATOR).unwrap();
    let s = resolve_top(&discard_for_life(&s, card));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
}
