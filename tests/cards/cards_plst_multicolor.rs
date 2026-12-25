//! Behaviour tests for the multicolour cards whose first printing in scope is
//! in The List (PLST): each test puts the card in a position and checks it
//! does what its oracle text says.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

const VALKI: OracleId = VALKI_GOD_OF_LIES_TIBALT_COSMIC_IMPOSTOR;

/// The creature card comes from the opponent's hand, and Valki becomes it.
#[test]
fn valki_becomes_the_creature_card_she_exiled() {
    let s = Scenario::new()
        .hand(P0, &[VALKI])
        .hand(P1, &[HILL_GIANT, FOREST])
        .mana(P0, ManaType::Black, 2)
        .build();
    let mut s = resolve_top(&play(&s, P0, &VALKI, vec![]));
    if s.pending.is_some() {
        let giant = s.find_in_hand(P1, &HILL_GIANT).unwrap();
        s = choose(&s, P0, vec![giant]);
    }
    exiled(&s, &HILL_GIANT);
    let s = Scenario::new().mana(P0, ManaType::Black, 4).add_to(&s);
    let valki = bf(&s, P0, &VALKI);
    let i = ability_index(&s, valki, "{X}");
    let missed = activate_x(&s, P0, valki, i, vec![], Payment::from_pool(), 3).unwrap();
    assert_eq!(pt(&resolve_top(&missed), valki), (2, 1));
    let s = resolve_top(&activate_x(&s, P0, valki, i, vec![], Payment::from_pool(), 4).unwrap());
    assert_eq!(pt(&s, valki), (3, 3));
    assert_eq!(face_name(&s, valki), "Hill Giant");
}

/// Tibalt's emblem goes on letting you play what he exiled once he's gone,
/// with mana of any color, and nothing another Tibalt exiled.
#[test]
fn tibalts_emblem_outlives_him() {
    let s = Scenario::new()
        .hand(P0, &[VALKI])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .library(P0, &[LIGHTNING_BOLT, FOREST])
        .library(P1, &[SHOCK, FOREST])
        .mana(P0, ManaType::Black, 5)
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = resolve_top(&try_cast_back_face(&s, P0, &VALKI, vec![], Payment::from_pool()).unwrap());
    let s = resolve_top(&use_ability(&s, P0, &VALKI, "+2", vec![]).unwrap());
    let tibalt = bf(&s, P0, &VALKI);
    let bolt = exiled(&s, &LIGHTNING_BOLT);
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 2)
        .hand(P0, &[VINDICATE])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 1)
        .add_to(&s);
    let s = play(&s, P0, &VINDICATE, vec![Target::Object(tibalt)]);
    assert!(s.find_on_battlefield(P0, &VALKI).is_none());
    let s = Scenario::new().mana(P0, ManaType::Green, 1).add_to(&s);
    let face = vec![Target::Player(P1)];
    let s = resolve_top(&cast_from(&s, P0, bolt, face, Payment::from_pool()).unwrap());
    assert_eq!(s.player(P1).life, 17);
}

#[test]
fn tibalts_minus_three_card_can_be_played() {
    let s = Scenario::new()
        .hand(P0, &[VALKI])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 5)
        .mana(P0, ManaType::Red, 2)
        .build();
    let bears = Target::Object(bf(&s, P1, &GRIZZLY_BEARS));
    let s = resolve_top(&try_cast_back_face(&s, P0, &VALKI, vec![], Payment::from_pool()).unwrap());
    let s = resolve_top(&use_ability(&s, P0, &VALKI, "−3", vec![bears]).unwrap());
    let s = Scenario::new().mana(P0, ManaType::Red, 2).add_to(&s);
    let card = exiled(&s, &GRIZZLY_BEARS);
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

// ----- Breena, the Demagogue ---------------------------------------------------------------

/// With one opponent there's never another with less life.
#[test]
fn breena_finds_no_other_opponent() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .life(P0, 1)
        .life(P1, 40)
        .battlefield(P0, &[BREENA_THE_DEMAGOGUE])
        .build();
    let breena = bf(&s, P0, &BREENA_THE_DEMAGOGUE);
    assert!(s.has_keyword(breena, Keyword::Flying));
    let s = attack(&s, P0, &[breena], P1);
    assert!(s.stack.is_empty() && s.pending.is_none());
}

// ----- Klauth, Unrivaled Ancient -----------------------------------------------------------

/// Every attacker's power counts; the mana lasts the turn, for spells only.
#[test]
fn klauth_adds_mana_for_the_attack() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[KLAUTH_UNRIVALED_ANCIENT, GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P0, &[SHIVAN_DRAGON])
        .hand(P0, &[SERRA_ANGEL])
        .build();
    let klauth = bf(&s, P0, &KLAUTH_UNRIVALED_ANCIENT);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let mut s = resolve_top(&attack(&s, P0, &[klauth, bears], P1));
    let mut picks = 0;
    while matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::HybridMana { .. },
            ..
        })
    ) {
        s = option(&s, P0, if picks < 2 { 0 } else { 3 });
        picks += 1;
    }
    assert_eq!(picks, 6);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::White), 2);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 4);
    // Not for the Dragon's {R}: +1/+0.
    let pump = use_ability(&s, P0, &SHIVAN_DRAGON, "+1/+0", vec![]);
    assert!(pump.is_err());
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(s.player(P0).mana_pool.total(), 6);
    let s = play(&s, P0, &SERRA_ANGEL, vec![]);
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
}

// ----- Prosper, Tome-Bound -----------------------------------------------------------------

fn treasures(s: &GameState) -> usize {
    s.permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Treasure Token")
        .count()
}

/// The exiled card may be played through your next turn, and playing it, land
/// or spell, makes a Treasure.
#[test]
fn prosper_exiles_a_card_and_is_paid_for_playing_it() {
    let s = Scenario::new()
        .battlefield(P0, &[PROSPER_TOME_BOUND])
        .library(P0, &[FOREST, SHOCK, SHOCK, SHOCK, SHOCK])
        .unknown_library(P1, 5)
        .build();
    let s = through_end_step(&s);
    let forest = exiled(&s, &FOREST);
    let next = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain
    });
    let played = act(&next, GameAction::play_land(P0, forest).build());
    assert_eq!(treasures(&resolve_top(&played)), 1);
    // Gone after that turn's end, and a later one's own card is a new one.
    let late = advance_until(&next, |s| {
        s.turn.number == 5 && s.turn.step == Step::PrecombatMain
    });
    let play = GameAction::play_land(P0, forest).build();
    assert!(apply(&late, play, &ApplyFlags::NONE).is_err());
    let shock = exiled(&late, &SHOCK);
    let late = Scenario::new().mana(P0, ManaType::Red, 1).add_to(&late);
    let cast = cast_from(
        &late,
        P0,
        shock,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(treasures(&resolve_top(&cast.unwrap())), 1);
}

/// Any card played from exile, but not one from your hand or an opponent's.
#[test]
fn prosper_counts_only_cards_from_exile() {
    let s = Scenario::new()
        .battlefield(P0, &[PROSPER_TOME_BOUND])
        .hand(P0, &[FOREST, SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = play_land(&s, P0, &FOREST);
    let s = play(&s, P0, &SHOCK, vec![Target::Player(P1)]);
    assert_eq!(treasures(&resolve_stack(&s)), 0);
}

/// Isochron Scepter, cast with Shock imprinted, casts its copy of the card in
/// exile: the state with that copy on the stack.
fn shock_copy_cast_from_exile(s: &GameState) -> GameState {
    let s = resolve_top(&play(s, P0, &ISOCHRON_SCEPTER, vec![]));
    let shock = s.find_in_hand(P0, &SHOCK).unwrap();
    let s = choose(&s, P0, vec![shock]);
    let s = use_ability(&s, P0, &ISOCHRON_SCEPTER, "copy the exiled card", vec![]).unwrap();
    let s = option(&resolve_top(&s), P0, 1);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::CastCopy { copy, .. },
        ..
    }) = &s.pending
    else {
        panic!("a copy to cast: {:?}", s.pending)
    };
    cast_from(&s, P0, *copy, vec![Target::Player(P1)], free()).unwrap()
}

/// A copy of a card isn't a card (108.2): casting one from exile is no card
/// played.
#[test]
fn prosper_isnt_paid_for_a_copy_cast_from_exile() {
    let s = Scenario::new()
        .battlefield(P0, &[PROSPER_TOME_BOUND])
        .hand(P0, &[ISOCHRON_SCEPTER, SHOCK])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = resolve_stack(&shock_copy_cast_from_exile(&s));
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(treasures(&s), 0);
}

// ----- Karazikar, the Eye Tyrant -----------------------------------------------------------

/// Attacking a player taps and goads one of that player's creatures.
#[test]
fn karazikar_taps_and_goads() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[KARAZIKAR_THE_EYE_TYRANT, GRIZZLY_BEARS, SERRA_ANGEL])
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS])
        .build();
    let mine = [&GRIZZLY_BEARS, &SERRA_ANGEL].map(|c| bf(&s, P0, c));
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = attack(&s, P0, &mine, P1);
    let own = GameAction::ChooseTargets {
        player: P0,
        targets: vec![Target::Object(bf(&s, P0, &KARAZIKAR_THE_EYE_TYRANT))],
    };
    assert!(apply(&s, own, &ApplyFlags::NONE).is_err());
    let s = choose_targets(&s, P0, vec![Target::Object(giant)]);
    assert_eq!(s.stack.len(), 1, "once, for two attackers");
    let s = resolve_top(&s);
    assert!(s.object(giant).unwrap().tapped);
    assert_eq!(s.goaders(giant), vec![P0]);
    assert!(s.goaders(bf(&s, P1, &GRIZZLY_BEARS)).is_empty());
}

/// An opponent attacking you isn't attacking another of your opponents.
#[test]
fn karazikar_draws_only_when_opponents_fight() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[KARAZIKAR_THE_EYE_TYRANT])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let s = attack(&s, P1, &[bf(&s, P1, &HILL_GIANT)], P0);
    assert!(s.stack.is_empty() && s.pending.is_none());

    let p2 = PlayerId(2);
    let s = Scenario::new()
        .players(3)
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[KARAZIKAR_THE_EYE_TYRANT])
        .battlefield(P1, &[HILL_GIANT])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .unknown_library(p2, 5)
        .build();
    let s = resolve_top(&attack(&s, P1, &[bf(&s, P1, &HILL_GIANT)], p2));
    for (p, drawn) in [(P0, 1), (P1, 1), (p2, 0)] {
        assert_eq!(s.player(p).hand.len(), drawn);
        assert_eq!(s.player(p).life, 20 - drawn as i32);
    }
}

/// Giada, Font of Hope: "each Angel you already control" counts Giada, and
/// not the Angel entering, wherever it enters from (rule 614.12).
#[test]
fn giada_counts_herself_for_an_angel_from_the_graveyard() {
    let back = CardDefinition::instant(OracleId::new("Back"), "Back", "{0}").spell(
        vec![TargetSpec::object(ObjectFilter::card_in_graveyard())],
        Effect::put_onto_battlefield(Objects::Target(0)),
    );
    let s = Scenario::new()
        .battlefield(P0, &[GIADA_FONT_OF_HOPE])
        .graveyard(P0, &[SERRA_ANGEL])
        .card_in_hand(P0, back)
        .build();
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let s = play(&s, P0, &OracleId::new("Back"), vec![Target::Object(angel)]);
    assert_eq!(pt(&s, bf(&s, P0, &SERRA_ANGEL)), (5, 5));
}

#[test]
fn aesi_gives_a_land_drop_and_a_card() {
    let s = Scenario::new()
        .battlefield(P0, &[AESI_TYRANT_OF_GYRE_STRAIT])
        .hand(P0, &[FOREST, FOREST, FOREST])
        .unknown_library(P0, 5)
        .build();
    let s = resolve_top(&play_land(&s, P0, &FOREST));
    let s = option(&s, P0, 1);
    assert_eq!(s.player(P0).hand.len(), 3);
    let s = resolve_top(&play_land(&s, P0, &FOREST));
    let s = option(&s, P0, 0);
    assert_eq!(s.player(P0).hand.len(), 2);
    let third = GameAction::play_land(P0, s.find_in_hand(P0, &FOREST).unwrap()).build();
    assert!(apply(&s, third, &ApplyFlags::NONE).is_err());
}

fn hans_attacks(top: OracleId, others: Scenario) -> (GameState, ObjectId) {
    let s = plenty(others, P0)
        .battlefield(P0, &[HANS_ERIKSSON])
        .library(P0, &[top, FOREST])
        .build();
    let hans = bf(&s, P0, &HANS_ERIKSSON);
    let s = attack(&to_declare_attackers(&s), P0, &[hans], P1);
    (resolve_top(&s), hans)
}

#[test]
fn hans_eriksson_finds_a_creature_and_fights_it() {
    let (s, hans) = hans_attacks(HILL_GIANT, Scenario::new());
    let giant = bf(&s, P0, &HILL_GIANT);
    let o = s.object(giant).unwrap();
    assert!(o.tapped);
    assert_eq!(o.attacking, Some(AttackTarget::Player(P1)));
    // The fight is another ability, on the stack.
    assert_eq!((o.damage, s.stack.len()), (0, 1));
    let s = resolve_top(&s);
    assert_eq!(s.object(giant).unwrap().damage, 1);
    assert_eq!(s.object(hans).unwrap().damage, 3);
    // Anything else goes to the hand.
    let (s, hans) = hans_attacks(SHOCK, Scenario::new());
    assert!(s.find_in_hand(P0, &SHOCK).is_some());
    assert!(s.stack.is_empty());
    assert_eq!(s.object(hans).unwrap().damage, 0);
}

#[test]
fn hans_eriksson_and_the_fight_may_miss() {
    // Hans is gone: no damage is dealt.
    let (s, hans) = hans_attacks(HILL_GIANT, Scenario::new());
    let s = Scenario::new()
        .hand(P0, &[UNSUMMON])
        .mana(P0, ManaType::Blue, 1)
        .add_to(&s);
    let s = resolve_top(&play(&s, P0, &UNSUMMON, vec![Target::Object(hans)]));
    assert_eq!(s.object(bf(&s, P0, &HILL_GIANT)).unwrap().damage, 0);
}

/// "Defending player or a planeswalker they control": its controller's
/// choice.
#[test]
fn hans_erikssons_creature_may_attack_a_planeswalker() {
    let (s, _) = hans_attacks(HILL_GIANT, Scenario::new().battlefield(P1, &[JACE_BELEREN]));
    let options = match &s.pending {
        Some(Decision::EffectChoice {
            player: P0,
            choice: EffectChoice::AttackTarget { options, .. },
            ..
        }) => options.clone(),
        other => panic!("expected what it attacks, got {other:?}"),
    };
    let jace = AttackTarget::Planeswalker(bf(&s, P1, &JACE_BELEREN));
    let i = options.iter().position(|t| *t == jace).unwrap();
    let s = option(&s, P0, i);
    let giant = s.object(bf(&s, P0, &HILL_GIANT)).unwrap();
    assert_eq!(giant.attacking, Some(jace));
}

/// Nor may it attack a battle: a Siege of Hans's controller isn't offered.
#[test]
fn hans_erikssons_creature_cant_attack_a_battle() {
    let (s, _) = hans_attacks(
        HILL_GIANT,
        Scenario::new().battlefield(P0, &[INVASION_OF_ZENDIKAR_AWAKENED_SKYCLAVE]),
    );
    assert!(s.pending.is_none(), "{:?}", s.pending);
    let giant = s.object(bf(&s, P0, &HILL_GIANT)).unwrap();
    assert_eq!(giant.attacking, Some(AttackTarget::Player(P1)));
}

#[test]
fn imoti_gives_cascade_to_your_big_spells() {
    let base = |card: OracleId| {
        plenty(Scenario::new(), P0)
            .battlefield(P0, &[IMOTI_CELEBRANT_OF_BOUNTY])
            .hand(P0, &[card])
            .library(P0, &[MEMNITE, FOREST])
            .build()
    };
    let cast_it =
        |card: OracleId| cast(&base(card.clone()), P0, &card, vec![], Payment::from_pool());
    assert_eq!(cast_it(DAMNATION).stack.len(), 1, "mana value 4");
    // Aesi's mana value is 6, Imoti's 5 but has its own cascade.
    assert_eq!(cast_it(IMOTI_CELEBRANT_OF_BOUNTY).stack.len(), 2);
    let s = cast_it(AESI_TYRANT_OF_GYRE_STRAIT);
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    let memnite = exiled(&s, &MEMNITE);
    let s = resolve_top(&cast_from(&s, P0, memnite, vec![], free()).unwrap());
    assert!(s.find_on_battlefield(P0, &MEMNITE).is_some());
}

#[test]
fn kwain_offers_each_player_a_card() {
    let s = Scenario::new()
        .battlefield(P0, &[KWAIN_ITINERANT_MEDDLER])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let s =
        resolve_top(&use_ability(&s, P0, &KWAIN_ITINERANT_MEDDLER, "may draw", vec![]).unwrap());
    let after = |a: usize, b: usize| {
        let s = option(&option(&s, P0, a), P1, b);
        [P0, P1].map(|p| (s.player(p).hand.len(), s.player(p).life))
    };
    assert_eq!(after(1, 1), [(1, 21), (1, 21)]);
    assert_eq!(after(1, 0), [(1, 21), (0, 20)]);
    assert_eq!(after(0, 1), [(0, 20), (1, 21)]);
    assert_eq!(after(0, 0), [(0, 20), (0, 20)]);
    // Rule 101.4: P1 decides before P0 draws.
    assert!(option(&s, P0, 1).player(P0).hand.is_empty());
}

#[test]
fn reyav_gives_double_strike_to_enchanted_or_equipped_attackers() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[REYAV_MASTER_SMITH, GRIZZLY_BEARS, HILL_GIANT, MEMNITE],
        )
        .attached(P0, &BONESPLITTER, P0, &GRIZZLY_BEARS)
        .attached(P0, &HOLY_STRENGTH, P0, &GRIZZLY_BEARS)
        .attached(P1, &HOLY_STRENGTH, P0, &HILL_GIANT)
        .build();
    let [bears, giant, memnite] = [GRIZZLY_BEARS, HILL_GIANT, MEMNITE].map(|c| bf(&s, P0, &c));
    let s = attack(&to_declare_attackers(&s), P0, &[bears, giant, memnite], P1);
    assert_eq!(s.stack.len(), 2, "once for each creature");
    let s = resolve_top(&resolve_top(&s));
    let strikes = |id| s.has_keyword(id, Keyword::DoubleStrike);
    assert!(strikes(bears) && strikes(giant) && !strikes(memnite));
}

fn zara_attacks() -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[ZARA_RENEGADE_RECRUITER])
        .hand(P0, &[GRIZZLY_BEARS])
        .hand(P1, &[HILL_GIANT, SHOCK])
        .unknown_library(P1, 3)
        .build();
    let zara = bf(&s, P0, &ZARA_RENEGADE_RECRUITER);
    resolve_top(&attack(&to_declare_attackers(&s), P0, &[zara], P1))
}

#[test]
fn zara_borrows_a_creature_from_the_defending_players_hand() {
    let s = zara_attacks();
    let shock = s.find_in_hand(P1, &SHOCK).unwrap();
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    for wrong in [shock, bears] {
        let refused = GameAction::ChooseObjects {
            player: P0,
            objects: vec![wrong],
        };
        assert!(apply(&s, refused, &ApplyFlags::NONE).is_err());
    }
    let declined = choose(&s, P0, vec![]);
    assert_eq!(declined.player(P1).hand.len(), 2);
    let giant = s.find_in_hand(P1, &HILL_GIANT).unwrap();
    let s = choose(&s, P0, vec![giant]);
    let giant = s.object(bf(&s, P0, &HILL_GIANT)).unwrap();
    assert!(giant.tapped);
    assert_eq!(giant.attacking, Some(AttackTarget::Player(P1)));
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(s.player(P1).life, 13);
    // Back to its owner's hand.
    let s = through_end_step(&s);
    assert!(s.find_in_hand(P1, &HILL_GIANT).is_some());
}

/// Ruling: a creature that left the battlefield stays where it is.
#[test]
fn zara_returns_nothing_that_already_left() {
    let s = zara_attacks();
    let giant = s.find_in_hand(P1, &HILL_GIANT).unwrap();
    let s = choose(&s, P0, vec![giant]);
    let s = plenty(Scenario::new(), P0).hand(P0, &[MURDER]).add_to(&s);
    let giant = Target::Object(bf(&s, P0, &HILL_GIANT));
    let s = play(&s, P0, &MURDER, vec![giant]);
    let s = through_end_step(&s);
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
}

// ----- Liesa, Shroud of Dusk -----

/// Ruling: the life is lost before the spell resolves. Its own cost is only
/// its mana cost: there's no commander tax to pay with life.
#[test]
fn liesa_costs_each_caster_two_life() {
    let s = Scenario::new()
        .hand(P0, &[LIESA_SHROUD_OF_DUSK, SHOCK])
        .hand(P1, &[SHOCK])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 3)
        .mana(P1, ManaType::Red, 1)
        .build();
    let s = play(&s, P0, &LIESA_SHROUD_OF_DUSK, vec![]);
    let liesa = bf(&s, P0, &LIESA_SHROUD_OF_DUSK);
    assert_eq!(s.player(P0).life, 20);
    assert!(s.has_keyword(liesa, Keyword::Flying) && s.has_keyword(liesa, Keyword::Lifelink));
    let s = play(&s, P0, &SHOCK, vec![Target::Player(P1)]);
    assert_eq!((s.player(P0).life, s.player(P1).life), (18, 20));
    let s = resolve_top(&s);
    let s = act(&s, GameAction::pass(P0));
    let s = play(&s, P1, &SHOCK, vec![Target::Player(P0)]);
    assert_eq!((s.player(P0).life, s.player(P1).life), (18, 16));
}

/// The cost exiles another card, the target gains encore for its mana cost,
/// and only until end of turn.
#[test]
fn araumi_gives_encore_at_the_mana_cost() {
    let s = Scenario::new()
        .battlefield(P0, &[ARAUMI_OF_THE_DEAD_TIDE])
        .graveyard(P0, &[GRIZZLY_BEARS, FOREST])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .mana(P0, ManaType::Green, 2)
        .build();
    let araumi = bf(&s, P0, &ARAUMI_OF_THE_DEAD_TIDE);
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let i = ability_index(&s, araumi, "gains encore");
    let gain = |exile: Vec<ObjectId>| {
        let payment = Payment {
            additional: exile.into_iter().map(AdditionalCost::Exile).collect(),
            ..Payment::default()
        };
        activate(&s, P0, araumi, i, vec![Target::Object(bears)], payment)
    };
    assert!(gain(vec![]).is_err());
    let s = resolve_top(&gain(vec![forest]).unwrap());
    assert_eq!(s.exile.len(), 1);
    let i = ability_index(&s, bears, "Encore");
    let spent = activate(&s, P0, bears, i, vec![], Payment::from_pool()).unwrap();
    assert_eq!(spent.player(P0).mana_pool.total(), 0);
    let s2 = resolve_top(&spent);
    assert!(s2.has_keyword(bf(&s2, P0, &GRIZZLY_BEARS), Keyword::Haste));
    let later = advance_until(&s, |s| s.turn.number > 1 && s.priority.is_some());
    assert!(
        !later
            .abilities_of(bears)
            .iter()
            .any(|a| matches!(a, Ability::Encore(_)))
    );
}

/// Up to as many counters as the life gained this turn, among other
/// creatures; none in a turn without.
#[test]
fn lathiel_hands_out_the_life_gained() {
    let start = |spells: &[OracleId]| {
        Scenario::new()
            .battlefield(P0, &[LATHIEL_THE_BOUNTEOUS_DAWN, GRIZZLY_BEARS])
            .battlefield(P1, &[HILL_GIANT])
            .hand(P0, spells)
            .mana(P0, ManaType::White, 1)
            .build()
    };
    let end = |s: &GameState| advance_until(s, |s| s.turn.step == Step::End);
    let s = end(&start(&[]));
    assert!(s.stack.is_empty() && s.pending.is_none());
    let s = start(&[HEALING_SALVE]);
    let you = vec![Target::Player(P0)];
    let s = cast_mode(&s, P0, &HEALING_SALVE, you, Payment::from_pool(), Some(0));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 23);
    let s = end(&s);
    let lathiel = bf(&s, P0, &LATHIEL_THE_BOUNTEOUS_DAWN);
    let (bears, giant) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P1, &HILL_GIANT));
    let hand_out = |to: &[ObjectId]| {
        let action = GameAction::ChooseTargets {
            player: P0,
            targets: to.iter().copied().map(Target::Object).collect(),
        };
        apply(&s, action, &ApplyFlags::NONE)
    };
    assert!(hand_out(&[lathiel]).is_err());
    assert!(hand_out(&[bears, bears, bears, giant]).is_err());
    let all = resolve_top(&hand_out(&[bears, giant, bears]).unwrap());
    assert_eq!((pt(&all, bears), pt(&all, giant)), ((4, 4), (4, 4)));
    let some = resolve_top(&hand_out(&[bears, bears]).unwrap());
    assert_eq!((pt(&some, bears), pt(&some, giant)), ((4, 4), (3, 3)));
    assert!(hand_out(&[]).is_ok());
}

/// Afterlife Insurance: "Creatures you control gain afterlife 1 until end of
/// turn. Draw a card."
#[test]
fn afterlife_insurance_leaves_spirits_behind() {
    let s = Scenario::new()
        .hand(P0, &[AFTERLIFE_INSURANCE, SHOCK, SHOCK])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &AFTERLIFE_INSURANCE,
        vec![],
        Payment {
            pool: Some(vec![0, 1]),
            ..Payment::default()
        },
    ));
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    let mut s = s;
    for (player, spirits) in [(P1, 0), (P0, 1)] {
        let bears = bf(&s, player, &GRIZZLY_BEARS);
        let shock = cast(
            &s,
            P0,
            &SHOCK,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        );
        s = resolve_stack(&shock);
        assert!(s.find_on_battlefield(player, &GRIZZLY_BEARS).is_none());
        let made: Vec<_> = s.permanents().filter(|o| o.card.is_token).collect();
        assert_eq!(made.len(), spirits);
        for spirit in made {
            assert_eq!(spirit.controller, P0);
            assert!(s.has_keyword(spirit.id, Keyword::Flying));
        }
    }
}

/// Portal Manipulator: entering during the declare attackers step, "choose
/// target player and any number of target attacking creatures their opponents
/// control. Those creatures are now attacking that player"; at any other
/// time nothing triggers.
#[test]
fn portal_manipulator_draws_the_attack_to_its_player() {
    let main = plenty(Scenario::new(), P0)
        .hand(P0, &[PORTAL_MANIPULATOR])
        .build();
    let main = play(&main, P0, &PORTAL_MANIPULATOR, vec![]);
    assert!(main.pending.is_none() && main.stack.is_empty());
    let s = plenty(Scenario::new().active_player(P1), P0)
        .step(Step::DeclareAttackers)
        .hand(P0, &[PORTAL_MANIPULATOR])
        .battlefield(P0, &[JACE_BELEREN])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .build();
    let jace = bf(&s, P0, &JACE_BELEREN);
    let (bears, giant) = (bf(&s, P1, &GRIZZLY_BEARS), bf(&s, P1, &HILL_GIANT));
    let at_jace = [bears, giant].map(|attacker| AttackDeclaration {
        attacker,
        target: AttackTarget::Planeswalker(jace),
    });
    let s = act(
        &s,
        GameAction::declare_attackers(P1, at_jace.to_vec()).build(),
    );
    let s = act(&s, GameAction::pass(P1));
    let s = play(&s, P0, &PORTAL_MANIPULATOR, vec![]);
    let targets = vec![Target::Player(P0), Target::Object(giant)];
    let s = resolve_top(&choose_targets(&s, P0, targets));
    let attacks = |id: ObjectId| s.object(id).unwrap().attacking;
    assert_eq!(attacks(giant), Some(AttackTarget::Player(P0)));
    assert_eq!(attacks(bears), Some(AttackTarget::Planeswalker(jace)));
}

/// Conclave Evangelist: myriad makes nothing against the only opponent
/// (its ruling); connecting makes a copy of it.
#[test]
fn conclave_evangelist_copies_itself_when_it_connects() {
    let s = Scenario::new()
        .battlefield(P0, &[CONCLAVE_EVANGELIST])
        .build();
    let me = s.find_on_battlefield(P0, &CONCLAVE_EVANGELIST).unwrap();
    let s = attack(&to_declare_attackers(&s), P0, &[me], P1);
    let s = resolve_top(&s);
    assert_eq!(s.battlefield.len(), 1);
    let s = advance_until(&s, |s| !s.stack.is_empty());
    assert_eq!(s.player(P1).life, 16);
    let s = resolve_top(&s);
    assert_eq!(s.find_all_on_battlefield(P0, &CONCLAVE_EVANGELIST).len(), 2);
}

/// Sumala Rumblers: its power is the number of creatures its controller has.
#[test]
fn sumala_rumblers_counts_your_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[SUMALA_RUMBLERS, GRIZZLY_BEARS, FOREST])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let me = s.find_on_battlefield(P0, &SUMALA_RUMBLERS).unwrap();
    assert_eq!(s.power(me), Some(2));
    assert_eq!(s.toughness(me), Some(4));
    let s = attack(&to_declare_attackers(&s), P0, &[me], P1);
    assert_eq!(s.stack.len(), 1, "myriad");
}

/// Kitt Kanto: on each player's turn, two creatures tapped give a creature of
/// that player's +2/+2, trample and a goad.
#[test]
fn kitt_kanto_performs_on_each_turn() {
    for active in [P0, P1] {
        let s = Scenario::new()
            .active_player(active)
            .battlefield(P0, &[KITT_KANTO_MAYHEM_DIVA, GRIZZLY_BEARS])
            .battlefield(P1, &[HILL_GIANT])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build();
        let (kitt, bears) = (
            bf(&s, P0, &KITT_KANTO_MAYHEM_DIVA),
            bf(&s, P0, &GRIZZLY_BEARS),
        );
        let giant = bf(&s, P1, &HILL_GIANT);
        let s = advance_until(&s, |s| {
            s.turn.step == Step::BeginningOfCombat && !s.stack.is_empty()
        });
        let s = resolve_top(&s);
        // The only two creatures P0 controls.
        let s = option(&s, P0, 1);
        assert!([kitt, bears].iter().all(|id| s.object(*id).unwrap().tapped));
        let (its, other) = if active == P0 {
            (bears, giant)
        } else {
            (giant, bears)
        };
        let wrong = GameAction::ChooseTargets {
            player: P0,
            targets: vec![Target::Object(other)],
        };
        assert!(apply(&s, wrong, &ApplyFlags::NONE).is_err());
        let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(its)]));
        let base = if active == P0 { 2 } else { 3 };
        assert_eq!(pt(&s, its), (base + 2, base + 2));
        assert!(s.has_keyword(its, Keyword::Trample));
        if active == P1 {
            let s = to_declare_attackers(&s);
            assert!(try_declare_attack(&s, P1, &[], P0).is_err(), "goaded");
        }
    }
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[KITT_KANTO_MAYHEM_DIVA])
        .build();
    let s = resolve_top(&play(&s, P0, &KITT_KANTO_MAYHEM_DIVA, vec![]));
    assert!(s.find_on_battlefield_named(P0, "Citizen Token").is_some());
}

/// Rule 701.38d: "you may vote an additional time" when Tivit enters and when
/// it deals combat damage to a player; the votes may differ.
#[test]
fn tivit_seller_of_secrets_votes_twice() {
    let counted = |s: &GameState| {
        ["Clue", "Treasure"].map(|name| {
            s.battlefield
                .iter()
                .filter(|id| s.object(**id).unwrap().name() == format!("{name} Token"))
                .count()
        })
    };
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[TIVIT_SELLER_OF_SECRETS])
        .build();
    let s = resolve_top(&play(&s, P0, &TIVIT_SELLER_OF_SECRETS, vec![]));
    assert_eq!(queries::choice_labels(&s), ["evidence", "bribery"]);
    let first = option(&s, P0, 0);
    // Not voting again.
    let once = option(&option(&first, P0, 0), P1, 1);
    assert_eq!(counted(&once), [1, 1]);
    let twice = option(&option(&option(&first, P0, 1), P0, 0), P1, 0);
    assert_eq!(counted(&twice), [3, 0]);

    let s = Scenario::new()
        .battlefield(P0, &[TIVIT_SELLER_OF_SECRETS])
        .build();
    let tivit = bf(&s, P0, &TIVIT_SELLER_OF_SECRETS);
    let s = attack(&to_declare_attackers(&s), P0, &[tivit], P1);
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = option(&resolve_top(&s), P0, 1);
    let s = option(&option(&option(&s, P0, 1), P0, 1), P1, 1);
    assert_eq!((s.player(P1).life, counted(&s)), (14, [0, 3]));
}

/// The opponent is crowned, and you can't be this turn; with a second Jared
/// Carthalion of theirs in the way, the monarch stays who it was (ruling).
#[test]
fn jared_carthalion_crowns_an_opponent() {
    let jared = |monarch: Option<PlayerId>| {
        let s = Scenario::new()
            .hand(P0, &[JARED_CARTHALION_TRUE_HEIR, STAUNCH_THRONEGUARD])
            .mana(P0, ManaType::Red, 6)
            .mana(P0, ManaType::Green, 1)
            .mana(P0, ManaType::White, 1)
            .unknown_library(P0, 5)
            .unknown_library(P1, 5);
        match monarch {
            Some(p) => s.monarch(p),
            None => s,
        }
        .build()
    };
    let s = play(&jared(Some(P0)), P0, &JARED_CARTHALION_TRUE_HEIR, vec![]);
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    assert_eq!(s.monarch, Some(P1));
    let s = resolve_top(&play(&s, P0, &STAUNCH_THRONEGUARD, vec![]));
    assert_eq!(s.monarch, Some(P1), "not this turn");
}

/// Damage becomes counters for the monarch only; damage that can't be
/// prevented is dealt and gives the counters too (rule 615.12).
#[test]
fn jared_carthalion_grows_on_damage_to_the_monarchs_heir() {
    let shocked = |monarch: PlayerId, first: Option<OracleId>| {
        let s = Scenario::new()
            .battlefield(P0, &[JARED_CARTHALION_TRUE_HEIR])
            .hand(P0, &[SHOCK, SKULLCRACK])
            .mana(P0, ManaType::Red, 3)
            .monarch(monarch)
            .build();
        let jared = bf(&s, P0, &JARED_CARTHALION_TRUE_HEIR);
        let s = match first {
            Some(card) => play(&s, P0, &card, vec![Target::Player(P1)]),
            None => s,
        };
        let s = play(&s, P0, &SHOCK, vec![Target::Object(jared)]);
        (pt(&s, jared), s.object(jared).unwrap().damage)
    };
    assert_eq!(shocked(P0, None), ((5, 5), 0));
    assert_eq!(shocked(P1, None), ((3, 3), 2));
    assert_eq!(shocked(P0, Some(SKULLCRACK)), ((5, 5), 2));
}

/// Kirri, Talented Sprout: "Other Plants and Treefolk you control get +2/+0."
#[test]
fn kirri_pumps_your_other_plants_and_treefolk() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                KIRRI_TALENTED_SPROUT,
                WALL_OF_BLOSSOMS,
                WOODFALL_PRIMUS,
                GRIZZLY_BEARS,
            ],
        )
        .battlefield(P1, &[WALL_OF_BLOSSOMS])
        .build();
    assert_eq!(pt(&s, bf(&s, P0, &KIRRI_TALENTED_SPROUT)), (0, 3));
    assert_eq!(pt(&s, bf(&s, P0, &WALL_OF_BLOSSOMS)), (2, 4));
    assert_eq!(pt(&s, bf(&s, P0, &WOODFALL_PRIMUS)), (8, 6));
    assert_eq!(pt(&s, bf(&s, P0, &GRIZZLY_BEARS)), (2, 2));
    assert_eq!(pt(&s, bf(&s, P1, &WALL_OF_BLOSSOMS)), (0, 4));
}

/// "At the beginning of each of your postcombat main phases, return target
/// Plant, Treefolk, or land card from your graveyard to your hand."
#[test]
fn kirri_returns_a_plant_treefolk_or_land_card() {
    let s = Scenario::new()
        .battlefield(P0, &[KIRRI_TALENTED_SPROUT])
        .graveyard(
            P0,
            &[WALL_OF_BLOSSOMS, WOODFALL_PRIMUS, FOREST, GRIZZLY_BEARS],
        )
        .graveyard(P1, &[SWAMP])
        .build();
    let s = advance_until(&s, |s| {
        s.pending.is_some() && s.turn.step == Step::PostcombatMain
    });
    let target = |id: ObjectId| {
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(id)],
            },
            &ApplyFlags::NONE,
        )
    };
    assert!(target(s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap()).is_err());
    assert!(target(s.find_in_graveyard(P1, &SWAMP).unwrap()).is_err());
    for card in [WALL_OF_BLOSSOMS, WOODFALL_PRIMUS, FOREST] {
        let s = resolve_top(&target(s.find_in_graveyard(P0, &card).unwrap()).unwrap());
        assert!(s.find_in_hand(P0, &card).is_some());
    }
}

/// The opponent's creatures are assigned first; each ability uses the
/// sectors, and without Space Beleren there are none.
#[test]
fn space_beleren_divides_the_battlefield() {
    let s = Scenario::new()
        .hand(P0, &[SPACE_BELEREN])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::White, 2)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, CRAW_WURM])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let (giant, wurm) = (bf(&s, P1, &HILL_GIANT), bf(&s, P1, &CRAW_WURM));
    let s = play(&s, P0, &SPACE_BELEREN, vec![]);
    let s = [(P1, giant, 0), (P1, wurm, 1), (P0, bears, 0)]
        .into_iter()
        .fold(s, |s, (chooser, creature, sector)| {
            let Some(Decision::ChooseSector { player, object, .. }) = s.pending else {
                panic!("{:?}", s.pending);
            };
            assert_eq!((player, object), (chooser, creature));
            option(&s, player, sector)
        });
    assert_eq!(s.pending, None);
    let jace = bf(&s, P0, &SPACE_BELEREN);
    let use_it = |s: &GameState, text: &str| {
        let i = ability_index(s, jace, text);
        resolve_top(&activate(s, P0, jace, i, vec![], Payment::default()).unwrap())
    };
    let grown = option(&use_it(&s, "+1/+1 counter"), P0, 0);
    assert_eq!(pt(&grown, bears), (3, 3));
    assert_eq!((pt(&grown, giant), pt(&grown, wurm)), ((4, 4), (6, 4)));
    // -5, with the loyalty for it: he's gone, and the sectors with him.
    let mut rich = s.clone();
    let jaces = rich.objects.get_mut(&jace).unwrap();
    jaces.counters.insert(CounterKind::Loyalty, 5);
    let destroyed = option(&use_it(&rich, "Destroy all creatures"), P0, 0);
    assert!(destroyed.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(destroyed.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert_eq!(destroyed.object(wurm).unwrap().sector, None);
    // +1: only the Giant, in alpha too, may block the Bears.
    let s = use_it(&s, "can be blocked");
    let s = attack(&to_declare_attackers(&s), P0, &[bears], P1);
    let s = to_declare_blockers(&s);
    assert!(try_declare_blocks(&s, P1, &[(wurm, bears)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(giant, bears)]).is_ok());
}
