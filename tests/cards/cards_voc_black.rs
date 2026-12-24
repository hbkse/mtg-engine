//! Crimson Vow Commander (VOC): black cards.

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

// ----- Doom Weaver -------------------------------------------------------

/// Doom Weaver: paired, a creature that dies draws cards equal to its power
/// as it last existed (Giant Growth's +3/+3 counted); unpaired, nothing.
#[test]
fn doom_weaver_draws_for_the_pairs_last_power() {
    let base = || {
        Scenario::new()
            .hand(P0, &[GIANT_GROWTH, MURDER])
            .unknown_library(P0, 20)
            .mana(P0, ManaType::Green, 1)
            .mana(P0, ManaType::Black, 3)
    };
    let (s, me, bears) = paired(base(), DOOM_WEAVER);
    assert!(s.has_keyword(me, Keyword::Reach));
    let s = play(&s, P0, &GIANT_GROWTH, vec![Target::Object(bears)]);
    let before = s.player(P0).hand.len();
    let s = settle(&play(&s, P0, &MURDER, vec![Target::Object(bears)]));
    assert_eq!(s.player(P0).hand.len(), before - 1 + 5);

    // Doom Weaver itself has the ability while paired.
    let (s, me, _) = paired(base(), DOOM_WEAVER);
    let before = s.player(P0).hand.len();
    let s = settle(&play(&s, P0, &MURDER, vec![Target::Object(me)]));
    assert_eq!(s.player(P0).hand.len(), before - 1 + 1);

    let s = base().battlefield(P0, &[DOOM_WEAVER]).build();
    let me = bf(&s, P0, &DOOM_WEAVER);
    let s = play(&s, P0, &MURDER, vec![Target::Object(me)]);
    assert!(s.stack.is_empty(), "unpaired");
}

// ----- Glass-Cast Heart --------------------------------------------------

fn blood() -> CardDefinition {
    cards::token(&cards::token_ids::BLOOD).unwrap()
}

/// Glass-Cast Heart: one Blood token however many Vampires attack, and none
/// for other creatures.
#[test]
fn glass_cast_heart_makes_one_blood_per_attack() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                GLASS_CAST_HEART,
                CHILD_OF_NIGHT,
                CHILD_OF_NIGHT,
                GRIZZLY_BEARS,
            ],
        )
        .step(Step::DeclareAttackers)
        .build();
    let vampires: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.name == "Child of Night")
        .map(|o| o.id)
        .collect();
    let attacked = settle(&attack(&s, P0, &vampires, P1));
    assert_eq!(tokens(&attacked, P0, "Blood Token").len(), 1);
    let bears = attack(&s, P0, &[bf(&s, P0, &GRIZZLY_BEARS)], P1);
    assert!(bears.stack.is_empty());
}

/// Glass-Cast Heart: "{B}, {T}, Pay 1 life: Create a 1/1 white and black
/// Vampire creature token with lifelink."
#[test]
fn glass_cast_heart_makes_a_vampire() {
    let s = Scenario::new()
        .battlefield(P0, &[GLASS_CAST_HEART])
        .mana(P0, ManaType::Black, 1)
        .build();
    let s = use_ability(&s, P0, &GLASS_CAST_HEART, "Pay 1 life", vec![]).unwrap();
    assert_eq!(s.player(P0).life, 19);
    let s = resolve_top(&s);
    let vampire = tokens(&s, P0, "Vampire Token")[0];
    assert_eq!(pt(&s, vampire), (1, 1));
    assert!(s.has_keyword(vampire, Keyword::Lifelink));
    assert_eq!(s.characteristics(vampire).unwrap().colors.len(), 2);
}

/// Glass-Cast Heart: thirteen Blood tokens and itself are sacrificed, each
/// opponent loses 13 life and you gain 13; twelve don't pay it.
#[test]
fn glass_cast_heart_sacrifices_thirteen_blood_tokens() {
    let mut base =
        Scenario::new()
            .battlefield(P0, &[GLASS_CAST_HEART])
            .mana(P0, ManaType::Black, 2);
    for _ in 0..14 {
        base = base.permanent(P0, blood());
    }
    let s = base.build();
    let heart = bf(&s, P0, &GLASS_CAST_HEART);
    let bloods = tokens(&s, P0, "Blood Token");
    let i = ability_index(&s, heart, "thirteen Blood");
    let paying = |n: usize| Payment {
        additional: bloods[..n]
            .iter()
            .map(|id| AdditionalCost::Sacrifice(*id))
            .collect(),
        ..Payment::from_pool()
    };
    assert!(activate(&s, P0, heart, i, vec![], paying(12)).is_err());
    assert!(activate(&s, P0, heart, i, vec![], paying(14)).is_err());
    let s = activate(&s, P0, heart, i, vec![], paying(13)).unwrap();
    assert!(s.find_on_battlefield(P0, &GLASS_CAST_HEART).is_none());
    assert_eq!(tokens(&s, P0, "Blood Token").len(), 1);
    let s = resolve_top(&s);
    assert_eq!((s.player(P0).life, s.player(P1).life), (33, 7));
}

// ----- Kamber, the Plunderer ---------------------------------------------

/// Kamber: "Partner with Laurine" lets the target player search for Laurine
/// (702.124j): they may find it, or not search at all.
#[test]
fn kamber_partner_with_finds_laurine_for_the_target_player() {
    for target in [P0, P1] {
        let s = pool_for(Scenario::new(), P0, "{3}{B}")
            .hand(P0, &[KAMBER_THE_PLUNDERER])
            .library(target, &[FOREST, GRIZZLY_BEARS, LAURINE_THE_DIVERSION])
            .build();
        let s = play(&s, P0, &KAMBER_THE_PLUNDERER, vec![]);
        let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(target)]));
        let declined = option(&s, target, 0);
        assert!(declined.pending.is_none());
        assert!(declined.player(target).hand.is_empty());
        let s = option(&s, target, 1);
        let card = find_in_library(&s, target, &LAURINE_THE_DIVERSION).unwrap();
        let bears = find_in_library(&s, target, &GRIZZLY_BEARS).unwrap();
        assert!(
            apply(
                &s,
                GameAction::ChooseObjects {
                    player: target,
                    objects: vec![bears],
                },
                &ApplyFlags::NONE,
            )
            .is_err(),
            "only a card named Laurine"
        );
        let s = choose(&s, target, vec![card]);
        assert_eq!(s.player(target).hand.len(), 1);
        assert_eq!(s.player(target).library.len(), 2);
        assert!(s.stack.is_empty() && s.pending.is_none());
    }
}

/// Kamber: an opponent's creature dying gains 1 life and makes a Blood
/// token; your own creature's doesn't.
#[test]
fn kamber_profits_from_opponents_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[KAMBER_THE_PLUNDERER, GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[MURDER])
        .mana(P0, ManaType::Black, 3)
        .build();
    let me = bf(&s, P0, &KAMBER_THE_PLUNDERER);
    assert!(s.has_keyword(me, Keyword::Lifelink));
    assert!(s.has_keyword(me, Keyword::Partner));
    let theirs = vec![Target::Object(bf(&s, P1, &GRIZZLY_BEARS))];
    let killed = settle(&play(&s, P0, &MURDER, theirs));
    assert_eq!(killed.player(P0).life, 21);
    assert_eq!(tokens(&killed, P0, "Blood Token").len(), 1);
    let mine = vec![Target::Object(bf(&s, P0, &GRIZZLY_BEARS))];
    assert!(play(&s, P0, &MURDER, mine).stack.is_empty());
}

// ----- Olivia's Wrath ----------------------------------------------------

/// Olivia's Wrath: each non-Vampire creature, whoever controls it, gets
/// -X/-X for your Vampires (the opponent's don't count).
#[test]
fn olivias_wrath_shrinks_non_vampires() {
    let s = pool_for(Scenario::new(), P0, "{4}{B}")
        .battlefield(P0, &[CHILD_OF_NIGHT, CHILD_OF_NIGHT, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, CHILD_OF_NIGHT])
        .hand(P0, &[OLIVIAS_WRATH])
        .build();
    let s = play(&s, P0, &OLIVIAS_WRATH, vec![]);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert_eq!(pt(&s, bf(&s, P1, &HILL_GIANT)), (1, 1));
    assert_eq!(pt(&s, bf(&s, P0, &CHILD_OF_NIGHT)), (2, 1));
    assert_eq!(pt(&s, bf(&s, P1, &CHILD_OF_NIGHT)), (2, 1));
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert_eq!(pt(&s, bf(&s, P1, &HILL_GIANT)), (1, 1));
}

// ----- Predators' Hour ---------------------------------------------------

/// Predators' Hour: your creatures gain menace; one that connects exiles
/// that player's top card face down, which you may look at and cast with
/// mana of any color, for as long as it stays exiled.
#[test]
fn predators_hour_steals_the_top_card() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, SWAMP, SWAMP])
        .hand(P0, &[PREDATORS_HOUR])
        .library(P1, &[SAVANNAH_LIONS, FOREST])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Black, 2)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = play(&s, P0, &PREDATORS_HOUR, vec![]);
    assert!(s.has_keyword(bears, Keyword::Menace));
    let s = settle(&hit_unblocked(&s, bears));
    let card = exiled(&s, &SAVANNAH_LIONS);
    assert!(s.object(card).unwrap().face_down);
    assert!(s.visible_to(card, P0) && !s.visible_to(card, P1));
    // Normal timing: not during combat.
    let swamp = bf(&s, P0, &SWAMP);
    assert!(cast_from(&s, P0, card, vec![], Payment::tap(&[swamp])).is_err());
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    let cast_it = resolve_top(&cast_from(&s, P0, card, vec![], Payment::tap(&[swamp])).unwrap());
    let lions = bf(&cast_it, P0, &SAVANNAH_LIONS);
    assert_eq!(cast_it.object(lions).unwrap().owner, P1);
    // Turns later it may still be cast, and the creatures have lost the rest.
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.number > 1 && s.turn.step == Step::PrecombatMain
    });
    assert!(!s.has_keyword(bears, Keyword::Menace));
    assert!(cast_from(&s, P0, card, vec![], Payment::tap(&[swamp])).is_ok());
}

/// Predators' Hour: a land exiled this way may be played as a land play.
#[test]
fn predators_hour_may_play_a_land() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[PREDATORS_HOUR, SWAMP])
        .library(P1, &[FOREST])
        .mana(P0, ManaType::Black, 2)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = settle(&hit_unblocked(
        &play(&s, P0, &PREDATORS_HOUR, vec![]),
        bears,
    ));
    let land = exiled(&s, &FOREST);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    let play_it = |s: &GameState| {
        apply(
            s,
            GameAction::play_land(P0, land).build(),
            &ApplyFlags::NONE,
        )
    };
    let played = play_it(&s).unwrap();
    assert!(played.find_on_battlefield(P0, &FOREST).is_some());
    // The ruling: only one land a turn.
    assert!(play_it(&play_land(&s, P0, &SWAMP)).is_err());
}

// ----- Timothar, Baron of Bats -------------------------------------------

fn timothar(vampire_owner_swamps: u32) -> GameState {
    let swamps = vec![SWAMP; vampire_owner_swamps as usize];
    let s = Scenario::new()
        .battlefield(P0, &[TIMOTHAR_BARON_OF_BATS, CHILD_OF_NIGHT])
        .battlefield(P0, &swamps)
        .hand(P0, &[MURDER])
        .mana(P0, ManaType::Black, 3)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let child = bf(&s, P0, &CHILD_OF_NIGHT);
    resolve_top(&play(&s, P0, &MURDER, vec![Target::Object(child)]))
}

/// Timothar: paying {1} exiles the Vampire and makes a Bat; once the Bat
/// connects it's sacrificed and the card comes back tapped.
#[test]
fn timothar_bat_brings_the_vampire_back() {
    let s = timothar(1);
    let swamp = bf(&s, P0, &SWAMP);
    let s = pay(&s, P0, Some(Payment::tap(&[swamp])));
    exiled(&s, &CHILD_OF_NIGHT);
    let bat = tokens(&s, P0, "Bat Token")[0];
    assert_eq!(pt(&s, bat), (1, 1));
    assert!(s.has_keyword(bat, Keyword::Flying));
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.number > 1 && s.turn.step == Step::PrecombatMain
    });
    let s = settle(&hit_unblocked(&s, bat));
    assert!(tokens(&s, P0, "Bat Token").is_empty());
    let child = bf(&s, P0, &CHILD_OF_NIGHT);
    assert!(s.object(child).unwrap().tapped);
}

/// Timothar: declining leaves the card in the graveyard with no Bat; a
/// token Vampire and Timothar itself don't trigger it.
#[test]
fn timothar_declined_and_not_triggered() {
    let s = pay(&timothar(1), P0, None);
    assert!(s.find_in_graveyard(P0, &CHILD_OF_NIGHT).is_some());
    assert!(tokens(&s, P0, "Bat Token").is_empty());

    let vampire = cards::token(&cards::token_ids::VAMPIRE_1_1_WHITE_BLACK).unwrap();
    let s = Scenario::new()
        .battlefield(P0, &[TIMOTHAR_BARON_OF_BATS])
        .permanent(P0, vampire)
        .hand(P0, &[MURDER])
        .mana(P0, ManaType::Black, 3)
        .build();
    let token = tokens(&s, P0, "Vampire Token")[0];
    assert!(
        play(&s, P0, &MURDER, vec![Target::Object(token)])
            .stack
            .is_empty()
    );
    let me = bf(&s, P0, &TIMOTHAR_BARON_OF_BATS);
    assert!(
        play(&s, P0, &MURDER, vec![Target::Object(me)])
            .stack
            .is_empty()
    );
}

/// Timothar's ruling: with the card gone from the graveyard, {1} can't be
/// paid and there's no token.
#[test]
fn timothar_with_the_card_gone_asks_nothing() {
    let s = Scenario::new()
        .battlefield(P0, &[TIMOTHAR_BARON_OF_BATS, CHILD_OF_NIGHT, SWAMP])
        .battlefield(P1, &[TORMODS_CRYPT])
        .hand(P0, &[MURDER])
        .mana(P0, ManaType::Black, 3)
        .build();
    let child = bf(&s, P0, &CHILD_OF_NIGHT);
    let s = play(&s, P0, &MURDER, vec![Target::Object(child)]);
    assert_eq!(s.stack.len(), 1);
    let s = act(&s, GameAction::pass(P0));
    let crypt = bf(&s, P1, &TORMODS_CRYPT);
    let i = ability_index(&s, crypt, "Exile target player's graveyard");
    let s = activate(
        &s,
        P1,
        crypt,
        i,
        vec![Target::Player(P0)],
        Payment::default(),
    )
    .unwrap();
    let s = settle(&s);
    assert!(s.pending.is_none() && s.stack.is_empty());
    assert!(tokens(&s, P0, "Bat Token").is_empty());
}

/// Timothar's rulings: with token doubling every Bat has the linked
/// ability, and if the card has left exile the Bat is still sacrificed.
#[test]
fn timothar_doubled_bats_share_the_card() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                TIMOTHAR_BARON_OF_BATS,
                CHILD_OF_NIGHT,
                SWAMP,
                PARALLEL_LIVES,
            ],
        )
        .hand(P0, &[MURDER])
        .mana(P0, ManaType::Black, 3)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let child = bf(&s, P0, &CHILD_OF_NIGHT);
    let s = resolve_top(&play(&s, P0, &MURDER, vec![Target::Object(child)]));
    let s = pay(&s, P0, Some(Payment::tap(&[bf(&s, P0, &SWAMP)])));
    let bats = tokens(&s, P0, "Bat Token");
    assert_eq!(bats.len(), 2);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.number > 1 && s.turn.step == Step::PrecombatMain
    });
    for bat in &bats {
        let s = settle(&hit_unblocked(&s, *bat));
        assert!(s.find_on_battlefield(P0, &CHILD_OF_NIGHT).is_some());
        assert_eq!(tokens(&s, P0, "Bat Token").len(), 1);
    }
    // Both at once: the first returns it, the second is sacrificed too.
    let s = attack(&to_declare_attackers(&s), P0, &bats, P1);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    });
    let s = settle(&s);
    assert!(s.find_on_battlefield(P0, &CHILD_OF_NIGHT).is_some());
    assert!(tokens(&s, P0, "Bat Token").is_empty());
}

// ----- Shadowgrange Archfiend --------------------------------------------

/// Shadowgrange Archfiend: the opponent chooses among their creatures tied
/// for the greatest power, and you gain life equal to that power as it last
/// existed (its counter included).
#[test]
fn shadowgrange_archfiend_takes_the_greatest() {
    let s = pool_for(Scenario::new(), P0, "{6}{B}")
        .hand(P0, &[SHADOWGRANGE_ARCHFIEND])
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS, ORNITHOPTER])
        .counters(P1, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
        .build();
    let (giant, bears) = (bf(&s, P1, &HILL_GIANT), bf(&s, P1, &GRIZZLY_BEARS));
    let thopter = bf(&s, P1, &ORNITHOPTER);
    let s = resolve_top(&play(&s, P0, &SHADOWGRANGE_ARCHFIEND, vec![]));
    let pick = |id: ObjectId| {
        let action = GameAction::ChooseObjects {
            player: P1,
            objects: vec![id],
        };
        apply(&s, action, &ApplyFlags::NONE)
    };
    assert!(pick(thopter).is_err());
    assert!(pick(giant).is_ok());
    let s = pick(bears).unwrap();
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert_eq!((s.player(P0).life, s.player(P1).life), (23, 20));

    // Nothing to sacrifice: no life.
    let s = pool_for(Scenario::new(), P0, "{6}{B}")
        .hand(P0, &[SHADOWGRANGE_ARCHFIEND])
        .build();
    let s = settle(&play(&s, P0, &SHADOWGRANGE_ARCHFIEND, vec![]));
    assert_eq!(s.player(P0).life, 20);
}

/// Shadowgrange Archfiend: "Madness—{2}{B}, Pay 8 life": both, or it goes
/// to the graveyard.
#[test]
fn shadowgrange_archfiend_madness_costs_life_too() {
    let discarded = |life: i32| {
        let s = pool_for(Scenario::new(), P0, "{2}{B}")
            .permanent(P0, discarder())
            .hand(P0, &[SHADOWGRANGE_ARCHFIEND])
            .life(P0, life)
            .build();
        let card = s.find_in_hand(P0, &SHADOWGRANGE_ARCHFIEND).unwrap();
        // The madness trigger, above the discarder's ability.
        discard_for_life(&s, card)
    };
    let madness = || Payment {
        alternative: Some(AlternativeCost::Madness),
        ..Payment::from_pool()
    };
    let s = discarded(20);
    let card = exiled(&s, &SHADOWGRANGE_ARCHFIEND);
    let s = cast_from(&s, P0, card, vec![], madness()).unwrap();
    assert_eq!(s.player(P0).life, 12);
    assert_eq!(s.player(P0).mana_pool.total(), 0);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &SHADOWGRANGE_ARCHFIEND).is_some());

    let s = discarded(7);
    let card = exiled(&s, &SHADOWGRANGE_ARCHFIEND);
    assert!(cast_from(&s, P0, card, vec![], madness()).is_err());
    let s = option(&s, P0, 0);
    assert!(s.find_in_graveyard(P0, &SHADOWGRANGE_ARCHFIEND).is_some());
}
