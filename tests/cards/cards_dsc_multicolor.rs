//! Duskmourn: House of Horror Commander (DSC) multicolor cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

fn plus(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// Answers a pending manifest dread by manifesting the first card looked at.
fn manifest_first(s: &GameState) -> GameState {
    let Some(Decision::EffectChoice {
        player,
        choice: EffectChoice::ChooseCards { looked, .. },
        ..
    }) = &s.pending
    else {
        panic!("expected the manifest dread choice, got {:?}", s.pending);
    };
    choose(s, *player, vec![looked[0]])
}

/// Convert to Slime's Ooze (its power) after it destroys P1's Sol Ring (1),
/// a creature and Glorious Anthem (3), with this graveyard.
fn convert_to_slime(graveyard: &[OracleId], creature: &OracleId) -> (GameState, Option<i32>) {
    let s = Scenario::new()
        .hand(P0, &[CONVERT_TO_SLIME])
        .graveyard(P0, graveyard)
        .battlefield(P1, &[SOL_RING, GLORIOUS_ANTHEM])
        .battlefield(P1, std::slice::from_ref(creature))
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Green, 3)
        .build();
    let targets = [&SOL_RING, creature, &GLORIOUS_ANTHEM]
        .map(|c| obj(bf(&s, P1, c)))
        .to_vec();
    let s = play(&s, P0, &CONVERT_TO_SLIME, targets);
    let ooze = s.find_on_battlefield_named(P0, "Ooze Token");
    let size = ooze.map(|id| s.power(id).unwrap());
    (s, size)
}

/// Convert to Slime: destroys up to one of each; with delirium, an X/X Ooze,
/// X the total mana value of the permanents destroyed.
#[test]
fn convert_to_slime_makes_an_ooze_with_delirium() {
    let delirium = [GRIZZLY_BEARS, FOREST, LIGHTNING_BOLT, SOL_RING];
    let (s, size) = convert_to_slime(&delirium, &SERRA_ANGEL);
    assert_eq!(s.player(P1).graveyard.len(), 3);
    assert_eq!(size, Some(9));
    let (s, size) = convert_to_slime(&delirium[..3], &SERRA_ANGEL);
    assert_eq!(s.player(P1).graveyard.len(), 3);
    assert_eq!(size, None, "three card types");
    // An indestructible creature isn't destroyed this way.
    let (s, size) = convert_to_slime(&delirium, &DARKSTEEL_MYR);
    assert!(s.find_on_battlefield(P1, &DARKSTEEL_MYR).is_some());
    assert_eq!(size, Some(4));
}

/// Convert to Slime's rulings: your own permanents destroyed count for
/// delirium, and each mana value is as it last was on the battlefield (a
/// token copy's, which has ceased to exist).
#[test]
fn convert_to_slime_counts_your_own_permanents_and_tokens() {
    let copy = CardDefinition::sorcery(OracleId::new("test-copy"), "Test Copy", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::CreateTokenCopies {
            attached_to: None,
            of: Objects::Target(0),
            count: Amount::Fixed(1),
            extra: vec![],
            extra_subtypes: vec![],
            player: None,
            tapped: false,
            except: Default::default(),
        },
    );
    let s = Scenario::new()
        .hand(P0, &[CONVERT_TO_SLIME])
        .card_in_hand(P0, copy)
        .graveyard(P0, &[FOREST, LIGHTNING_BOLT])
        .battlefield(P0, &[SOL_RING, GLORIOUS_ANTHEM])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Green, 3)
        .build();
    let card = s.find_in_hand_named(P0, "Test Copy").unwrap();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = cast_from(&s, P0, card, vec![obj(angel)], Payment::default()).unwrap();
    let s = resolve_top(&s);
    let token = s.permanents().find(|o| o.card.is_token).unwrap().id;
    let targets = vec![
        obj(bf(&s, P0, &SOL_RING)),
        obj(token),
        obj(bf(&s, P0, &GLORIOUS_ANTHEM)),
    ];
    let s = play(&s, P0, &CONVERT_TO_SLIME, targets);
    let ooze = s.find_on_battlefield_named(P0, "Ooze Token").unwrap();
    assert_eq!(pt(&s, ooze), (9, 9));
}

/// Convert to Slime: each target is optional.
#[test]
fn convert_to_slime_may_target_only_an_enchantment() {
    let s = Scenario::new()
        .hand(P0, &[CONVERT_TO_SLIME])
        .battlefield(P1, &[SOL_RING, GLORIOUS_ANTHEM])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Green, 3)
        .build();
    let anthem = obj(bf(&s, P1, &GLORIOUS_ANTHEM));
    let s = play(
        &s,
        P0,
        &CONVERT_TO_SLIME,
        vec![Target::Unchosen, Target::Unchosen, anthem],
    );
    assert!(s.find_in_graveyard(P1, &GLORIOUS_ANTHEM).is_some());
    assert!(s.find_on_battlefield(P1, &SOL_RING).is_some());
}

/// Kianne, Corrupted Memory: noncreature spells have flash while her power
/// is even, creature spells while it's odd.
#[test]
fn kianne_gives_flash_by_the_parity_of_her_power() {
    let build = |counters| {
        let s = Scenario::new()
            .active_player(P1)
            .battlefield(P0, &[KIANNE_CORRUPTED_MEMORY])
            .counters(
                P0,
                &KIANNE_CORRUPTED_MEMORY,
                CounterKind::PlusOnePlusOne,
                counters,
            )
            .hand(P0, &[GRIZZLY_BEARS, DIVINATION])
            .mana(P0, ManaType::Green, 2)
            .mana(P0, ManaType::Blue, 3)
            .build();
        act(&s, GameAction::pass(P1))
    };
    let may = |s: &GameState, card: &OracleId| {
        try_cast(s, P0, card, vec![], Payment::from_pool()).is_ok()
    };
    for even in [0, 2] {
        let s = build(even);
        assert!(may(&s, &DIVINATION) && !may(&s, &GRIZZLY_BEARS), "{even}");
    }
    let s = build(1);
    assert!(!may(&s, &DIVINATION) && may(&s, &GRIZZLY_BEARS));
}

/// Kianne: "Whenever you draw a card, put a +1/+1 counter on Kianne."
#[test]
fn kianne_grows_with_each_card_drawn() {
    let s = Scenario::new()
        .battlefield(P0, &[KIANNE_CORRUPTED_MEMORY])
        .hand(P0, &[DIVINATION])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = resolve_stack(&play(&s, P0, &DIVINATION, vec![]));
    assert_eq!(pt(&s, bf(&s, P0, &KIANNE_CORRUPTED_MEMORY)), (4, 4));
}

/// Phenomenon Investigators cast with P0 choosing Believe (0) or Doubt (1).
fn investigators(word: usize) -> GameState {
    let s = Scenario::new()
        .hand(
            P0,
            &[PHENOMENON_INVESTIGATORS, MURDER, MURDER, HARMLESS_OFFERING],
        )
        .battlefield(P0, &[GRIZZLY_BEARS, FOREST])
        .battlefield(P1, &[SERRA_ANGEL])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 9)
        .mana(P0, ManaType::Red, 1)
        .build();
    option(&play(&s, P0, &PHENOMENON_INVESTIGATORS, vec![]), P0, word)
}

fn horrors(s: &GameState) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.card.name == "Horror Token")
        .map(|o| o.id)
        .collect()
}

/// "Believe — Whenever a nontoken creature you control dies, create a 2/2
/// black Horror enchantment creature token." Not for a token.
#[test]
fn phenomenon_investigators_believe_makes_horrors() {
    let s = investigators(0);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_stack(&play(&s, P0, &MURDER, vec![obj(bears)]));
    let made = horrors(&s);
    assert_eq!(made.len(), 1);
    assert_eq!(pt(&s, made[0]), (2, 2));
    let types = &s.characteristics(made[0]).unwrap().types;
    assert!(types.contains(&CardType::Enchantment));
    let s = resolve_stack(&play(&s, P0, &MURDER, vec![obj(made[0])]));
    assert!(horrors(&s).is_empty());
    let s = through_end_step(&s);
    assert!(s.pending.is_none(), "no Doubt");
}

/// It sees itself die.
#[test]
fn phenomenon_investigators_believe_counts_itself() {
    let s = investigators(0);
    let it = bf(&s, P0, &PHENOMENON_INVESTIGATORS);
    let s = resolve_stack(&play(&s, P0, &MURDER, vec![obj(it)]));
    assert_eq!(horrors(&s).len(), 1);
}

/// "Doubt — At the beginning of your end step, you may return a nonland
/// permanent you own to your hand. If you do, draw a card."
#[test]
fn phenomenon_investigators_doubt_returns_a_permanent_and_draws() {
    let s = investigators(1);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let quiet = resolve_stack(&play(&s, P0, &MURDER, vec![obj(bears)]));
    assert!(horrors(&quiet).is_empty(), "no Believe");
    let hand = s.player(P0).hand.len();
    let s = through_end_step(&s);
    let no = option(&s, P0, 1);
    assert_eq!(no.player(P0).hand.len(), hand);
    let yes = option(&s, P0, 0);
    let refuse = |id| {
        let pick = GameAction::ChooseObjects {
            player: P0,
            objects: vec![id],
        };
        apply(&yes, pick, &ApplyFlags::NONE).is_err()
    };
    assert!(refuse(bf(&s, P0, &FOREST)) && refuse(bf(&s, P1, &SERRA_ANGEL)));
    let yes = choose(&yes, P0, vec![bears]);
    assert!(yes.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(yes.player(P0).hand.len(), hand + 2);
}

/// Doubt: "you own", even one an opponent controls.
#[test]
fn phenomenon_investigators_doubt_takes_back_a_permanent_you_own() {
    let s = investigators(1);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = give_away(&s, P0, bears);
    let s = option(&through_end_step(&s), P0, 0);
    let s = choose(&s, P0, vec![bears]);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
}

/// The Lord of Pain: "Whenever a player casts their first spell each turn,
/// choose another target player": the one who didn't cast it.
#[test]
fn the_lord_of_pain_punishes_the_player_who_did_not_cast() {
    let build = |active| {
        Scenario::new()
            .active_player(active)
            .battlefield(P0, &[THE_LORD_OF_PAIN])
            .hand(active, &[HILL_GIANT, GRIZZLY_BEARS])
            .mana(active, ManaType::Red, 4)
            .mana(active, ManaType::Green, 2)
            .build()
    };
    for (caster, other) in [(P0, P1), (P1, P0)] {
        let s = cast(
            &build(caster),
            caster,
            &HILL_GIANT,
            vec![],
            Payment::from_pool(),
        );
        let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
            let bad = GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Player(caster)],
            };
            assert!(apply(&s, bad, &ApplyFlags::NONE).is_err());
            choose_targets(&s, P0, vec![Target::Player(other)])
        } else {
            s
        };
        let s = resolve_top(&s);
        assert_eq!(s.player(other).life, 16);
        assert_eq!(s.player(caster).life, 20);
        assert_eq!(s.stack.len(), 1, "before the spell resolves");
        let s = resolve_top(&s);
        let s = cast(&s, caster, &GRIZZLY_BEARS, vec![], Payment::from_pool());
        assert_eq!(s.stack.len(), 1, "only the first spell each turn");
        assert!(s.pending.is_none());
    }
}

/// The Lord of Pain: "Your opponents can't gain life."
#[test]
fn the_lord_of_pain_stops_opponents_life_gain() {
    let s = Scenario::new().battlefield(P0, &[THE_LORD_OF_PAIN]).build();
    assert!(s.cant_gain_life(P1) && !s.cant_gain_life(P0));
    assert!(s.has_keyword(bf(&s, P0, &THE_LORD_OF_PAIN), Keyword::Menace));
}

/// The Master of Keys: "put X +1/+1 counters on it and mill twice X cards."
#[test]
fn the_master_of_keys_enters_with_x() {
    let s = Scenario::new()
        .hand(P0, &[THE_MASTER_OF_KEYS])
        .library(P0, &[FOREST; 6])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = cast_x(&s, P0, &THE_MASTER_OF_KEYS, vec![], 2, Payment::from_pool());
    let s = resolve_top(&s);
    let master = bf(&s, P0, &THE_MASTER_OF_KEYS);
    assert_eq!(pt(&s, master), (3, 3));
    let s = resolve_top(&s);
    assert_eq!(pt(&s, master), (5, 5));
    assert_eq!(s.player(P0).graveyard.len(), 4);
}

/// Its ruling: gone as the ability resolves, you still mill twice X; it gets
/// no counters.
#[test]
fn the_master_of_keys_killed_in_response_still_mills() {
    let s = Scenario::new()
        .hand(P0, &[THE_MASTER_OF_KEYS, MURDER])
        .library(P0, &[FOREST; 6])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 6)
        .build();
    let s = cast_x(&s, P0, &THE_MASTER_OF_KEYS, vec![], 2, Payment::from_pool());
    let s = resolve_top(&s);
    let master = bf(&s, P0, &THE_MASTER_OF_KEYS);
    let s = resolve_stack(&play(&s, P0, &MURDER, vec![obj(master)]));
    assert_eq!(s.player(P0).graveyard.len(), 6);
    let dead = s.find_in_graveyard(P0, &THE_MASTER_OF_KEYS).unwrap();
    assert_eq!(plus(&s, dead), 0);
}

/// "Each enchantment card in your graveyard has escape. The escape cost is
/// equal to the card's mana cost plus exile three other cards from your
/// graveyard."
#[test]
fn the_master_of_keys_gives_enchantment_cards_escape() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_MASTER_OF_KEYS])
        .graveyard(P0, &[GLORIOUS_ANTHEM, GRIZZLY_BEARS, FOREST, ISLAND, SWAMP])
        .mana(P0, ManaType::White, 3)
        .mana(P0, ManaType::Green, 2)
        .build();
    let escape = |cards: &[&OracleId]| Payment {
        alternative: Some(AlternativeCost::Escape),
        additional: cards
            .iter()
            .map(|c| AdditionalCost::Exile(s.find_in_graveyard(P0, c).unwrap()))
            .collect(),
        ..Payment::from_pool()
    };
    let lands = [&FOREST, &ISLAND, &SWAMP];
    let anthem = s.find_in_graveyard(P0, &GLORIOUS_ANTHEM).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    assert!(cast_from(&s, P0, anthem, vec![], escape(&lands[..2])).is_err());
    assert!(cast_from(&s, P0, bears, vec![], escape(&lands)).is_err());
    let s = resolve_top(&cast_from(&s, P0, anthem, vec![], escape(&lands)).unwrap());
    assert!(s.find_on_battlefield(P0, &GLORIOUS_ANTHEM).is_some());
    assert_eq!(s.player(P0).graveyard.len(), 1);
}

/// The Master of Keys: a Room card's half, cast by escape, costs that half's
/// mana cost (709.3a).
#[test]
fn the_master_of_keys_lets_a_room_escape_by_the_half_cast() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_MASTER_OF_KEYS])
        .graveyard(P0, &[BOTTOMLESS_POOL_LOCKER_ROOM, FOREST, ISLAND, SWAMP])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let cast = |half| {
        let additional = [&FOREST, &ISLAND, &SWAMP]
            .map(|c| AdditionalCost::Exile(s.find_in_graveyard(P0, c).unwrap()))
            .to_vec();
        let payment = Payment {
            alternative: Some(AlternativeCost::Escape),
            additional,
            ..Payment::from_pool()
        };
        let card = s.find_in_graveyard(P0, &BOTTOMLESS_POOL_LOCKER_ROOM);
        let action = GameAction::cast(P0, card.unwrap()).half(half);
        apply(&s, action.payment(payment).build(), &ApplyFlags::NONE)
    };
    assert!(
        cast(SplitHalf::Right).is_err(),
        "Locker Room costs {{4}}{{U}}"
    );
    let s = cast(SplitHalf::Left).unwrap();
    assert_eq!(s.player(P0).mana_pool.total(), 0);
    let room = resolve_top(&s).find_on_battlefield(P0, &BOTTOMLESS_POOL_LOCKER_ROOM);
    assert!(room.is_some());
}

/// Valgavoth: "Whenever an opponent loses life for the first time during
/// each of their turns, put a +1/+1 counter on Valgavoth and draw a card."
#[test]
fn valgavoth_triggers_on_the_first_life_loss_of_the_opponents_turn() {
    let build = |active| {
        Scenario::new()
            .active_player(active)
            .battlefield(P0, &[VALGAVOTH_HARROWER_OF_SOULS])
            .hand(P0, &[SHOCK, SHOCK])
            .mana(P0, ManaType::Red, 2)
            .unknown_library(P0, 5)
            .build()
    };
    let face = || vec![Target::Player(P1)];
    let s = act(&build(P1), GameAction::pass(P1));
    let s = play(&s, P0, &SHOCK, face());
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let valgavoth = bf(&s, P0, &VALGAVOTH_HARROWER_OF_SOULS);
    assert_eq!(pt(&s, valgavoth), (5, 5));
    assert_eq!(s.player(P0).hand.len(), 2, "drew a card");
    let s = act(&s, GameAction::pass(P1));
    let s = play(&s, P0, &SHOCK, face());
    assert!(s.stack.is_empty(), "the second time this turn");
    // On your own turn it doesn't trigger.
    let s = play(&build(P0), P0, &SHOCK, face());
    assert!(s.stack.is_empty());
}

/// Valgavoth: "an opponent": your own life loss does nothing. Ward—Pay 2
/// life.
#[test]
fn valgavoth_ignores_your_life_loss_and_has_ward() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[VALGAVOTH_HARROWER_OF_SOULS])
        .hand(P1, &[SHOCK, SHOCK])
        .mana(P1, ManaType::Red, 2)
        .unknown_library(P0, 5)
        .build();
    let mine = play(&s, P1, &SHOCK, vec![Target::Player(P0)]);
    assert!(mine.stack.is_empty());
    let valgavoth = bf(&s, P0, &VALGAVOTH_HARROWER_OF_SOULS);
    let s = cast(&s, P1, &SHOCK, vec![obj(valgavoth)], Payment::from_pool());
    let s = resolve_top(&s);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::PayCost { .. },
            ..
        })
    ));
    // Paying the 2 life is the first loss of that player's turn.
    let paid = pay(&s, P1, Some(Payment::default()));
    assert_eq!(paid.player(P1).life, 18);
    assert_eq!(paid.stack.len(), 2);
}

/// Zimone, Mystery Unraveler: "manifest dread if this is the first time this
/// ability has resolved this turn. Otherwise, you may turn a permanent you
/// control face up."
#[test]
fn zimone_manifests_then_turns_face_up() {
    let rampant = |n: usize| {
        CardDefinition::sorcery(
            OracleId::new(format!("test-land-{n}")),
            &format!("Test Land {n}"),
            "{0}",
        )
        .spell(
            vec![],
            Effect::put_onto_battlefield(Objects::Matching(
                ObjectFilter::card_in_hand()
                    .you_own()
                    .named(["Forest", "Island"][n]),
            )),
        )
    };
    let s = Scenario::new()
        .battlefield(P0, &[ZIMONE_MYSTERY_UNRAVELER])
        .hand(P0, &[FOREST, ISLAND])
        .card_in_hand(P0, rampant(0))
        .card_in_hand(P0, rampant(1))
        .library(P0, &[SERRA_ANGEL, SWAMP])
        .build();
    let land = |s: &GameState, n: usize| {
        let card = s.find_in_hand_named(P0, &format!("Test Land {n}")).unwrap();
        let s = cast_from(s, P0, card, vec![], Payment::default()).unwrap();
        resolve_top(&resolve_top(&s))
    };
    let s = manifest_first(&land(&s, 0));
    let angel = s.permanents().find(|o| o.face_down).unwrap().id;
    let s = land(&s, 1);
    let declined = choose(&s, P0, vec![]);
    assert!(declined.object(angel).unwrap().face_down);
    let s = choose(&s, P0, vec![angel]);
    assert!(!s.object(angel).unwrap().face_down);
    assert_eq!(pt(&s, angel), (4, 4));
}

fn birds(s: &GameState, player: PlayerId) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == player && o.card.name == "Bird Token")
        .map(|o| o.id)
        .collect()
}

/// Rendmaw: as it enters each player gets a tapped Bird, goaded by you for
/// the rest of the game, yours too.
#[test]
fn rendmaw_gives_each_player_a_goaded_bird() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[RENDMAW_CREAKING_NEST])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = resolve_stack(&play(&s, P0, &RENDMAW_CREAKING_NEST, vec![]));
    let (yours, theirs) = (birds(&s, P0), birds(&s, P1));
    assert_eq!(
        (yours.len(), theirs.len()),
        (1, 1),
        "once, not for casting it"
    );
    for bird in [yours[0], theirs[0]] {
        assert!(s.object(bird).unwrap().tapped);
        assert!(s.has_keyword(bird, Keyword::Flying));
        assert_eq!(pt(&s, bird), (2, 2));
        assert_eq!(s.goaders(bird), vec![P0]);
    }
    let mut s = s;
    for turn in 2..=5 {
        s = advance_until(&s, |s| {
            s.turn.number == turn && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
        });
        let (player, bird, other) = match turn % 2 {
            0 => (P1, theirs[0], P0),
            _ => (P0, yours[0], P1),
        };
        assert!(try_declare_attack(&s, player, &[], other).is_err());
        s = attack(&s, player, &[bird], other);
    }
}

/// Rendmaw: cards you play with two card types, lands included; not one
/// type, however many supertypes, not a land put onto the battlefield
/// unplayed, and not an opponent's.
#[test]
fn rendmaw_counts_the_card_types_you_play() {
    let ready =
        || plenty(plenty(Scenario::new(), P0), P1).battlefield(P0, &[RENDMAW_CREAKING_NEST]);
    for (card, triggers) in [
        (ORNITHOPTER, true),
        (GRIZZLY_BEARS, false),
        (ISAMARU_HOUND_OF_KONDA, false),
    ] {
        let s = ready().hand(P0, std::slice::from_ref(&card)).build();
        let s = cast(&s, P0, &card, vec![], Payment::from_pool());
        assert_eq!(s.stack.len(), 1 + usize::from(triggers));
    }
    for (land, triggers) in [
        (SEAT_OF_THE_SYNOD, true),
        (DRYAD_ARBOR, true),
        (FOREST, false),
    ] {
        let s = ready().hand(P0, std::slice::from_ref(&land)).build();
        let s = play_land(&s, P0, &land);
        assert_eq!(s.stack.len(), usize::from(triggers));
    }
    let s = ready()
        .active_player(P1)
        .hand(P1, &[ORNITHOPTER, SEAT_OF_THE_SYNOD])
        .build();
    let s = play_land(&s, P1, &SEAT_OF_THE_SYNOD);
    assert!(s.stack.is_empty());
    let s = cast(&s, P1, &ORNITHOPTER, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1);
}

/// Winter with these cards in their controller's graveyard, at the end
/// step, its ability resolved.
fn winter_at_the_end(graveyard: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .step(Step::PostcombatMain)
        .battlefield(P0, &[WINTER_CYNICAL_OPPORTUNIST])
        .graveyard(P0, graveyard)
        .build();
    resolve_top(&advance_until(&s, |s| !s.stack.is_empty()))
}

/// Winter, Cynical Opportunist: "whenever Winter attacks, mill three cards."
#[test]
fn winter_mills_three_when_attacking() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[WINTER_CYNICAL_OPPORTUNIST])
        .unknown_library(P0, 5)
        .build();
    let winter = bf(&s, P0, &WINTER_CYNICAL_OPPORTUNIST);
    let s = resolve_top(&attack(&s, P0, &[winter], P1));
    assert_eq!(s.player(P0).graveyard.len(), 3);
}

/// Winter, Cynical Opportunist: "you may exile any number of cards from
/// your graveyard with four or more card types among them. If you do, put a
/// permanent card from among them onto the battlefield with a finality
/// counter on it."
#[test]
fn winter_exiles_four_card_types_for_a_permanent() {
    let s = winter_at_the_end(&[LIGHTNING_BOLT, GRIZZLY_BEARS, SOL_RING, FOREST, HILL_GIANT]);
    let find = |id| s.find_in_graveyard(P0, id).unwrap();
    let [bolt, bears, ring, forest, giant] = [
        &LIGHTNING_BOLT,
        &GRIZZLY_BEARS,
        &SOL_RING,
        &FOREST,
        &HILL_GIANT,
    ]
    .map(find);
    let s = option(&s, P0, 1);
    let exiling = |objects: Vec<ObjectId>| {
        let player = P0;
        apply(
            &s,
            GameAction::ChooseObjects { player, objects },
            &ApplyFlags::NONE,
        )
    };
    assert!(exiling(vec![]).is_err());
    assert!(exiling(vec![bears, giant, ring, forest]).is_err());
    let s = exiling(vec![bolt, bears, ring, forest]).unwrap();
    assert_eq!(s.exile.len(), 4);
    assert!(s.find_in_graveyard(P0, &HILL_GIANT).is_some());
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseObjects { candidates, .. },
        ..
    }) = &s.pending
    else {
        panic!("{:?}", s.pending)
    };
    assert_eq!(candidates.len(), 3, "not the instant");
    let s = choose(&s, P0, vec![exiled(&s, &GRIZZLY_BEARS)]);
    let bears = s.object(bf(&s, P0, &GRIZZLY_BEARS)).unwrap();
    assert_eq!(bears.counter(&CounterKind::finality()), 1);
    assert_eq!(s.exile.len(), 3);
}

/// Winter, Cynical Opportunist: declined, nothing is exiled; with three card
/// types in the graveyard there's nothing to choose.
#[test]
fn winter_exiles_nothing_when_declined_or_short_of_types() {
    let s = winter_at_the_end(&[LIGHTNING_BOLT, GRIZZLY_BEARS, SOL_RING, FOREST]);
    let s = option(&s, P0, 0);
    assert!(s.pending.is_none() && s.exile.is_empty());
    let s = winter_at_the_end(&[LIGHTNING_BOLT, SHOCK, SOL_RING, FOREST]);
    assert!(s.pending.is_none() && s.stack.is_empty());
}

/// At P0's upkeep with Aminatou, `library` on top (past the surveil), P0
/// stops at the first draw's question, if it asks one.
fn aminatou_draws(library: &[OracleId], hand: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .turn(3)
        .step(Step::Upkeep)
        .battlefield(P0, &[AMINATOU_VEIL_PIERCER, PLAINS, PLAINS, ISLAND])
        .hand(P0, hand)
        .library(P0, library)
        .build();
    advance_until(&s, |s| s.pending.is_some() || s.turn.step == Step::Draw)
}

fn for_miracle(lands: &[ObjectId]) -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Miracle),
        ..Payment::tap(lands)
    }
}

/// Aminatou, Veil Piercer: an enchantment card drawn first in a turn may be
/// cast for its mana cost less {4}; only generic mana is reduced.
#[test]
fn aminatou_gives_enchantments_miracle() {
    let s = aminatou_draws(&[GLORIOUS_ANTHEM, FOREST], &[]);
    let anthem = s.find_in_hand(P0, &GLORIOUS_ANTHEM).unwrap();
    assert!(matches!(&s.pending, Some(Decision::Miracle { card, .. }) if *card == anthem));
    let s = resolve_top(&option(&s, P0, 1));
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    assert!(cast_from(&s, P0, anthem, vec![], for_miracle(&plains[..1])).is_err());
    let s = resolve_top(&cast_from(&s, P0, anthem, vec![], for_miracle(&plains)).unwrap());
    assert!(s.find_on_battlefield(P0, &GLORIOUS_ANTHEM).is_some());
    let s = aminatou_draws(&[GRIZZLY_BEARS, FOREST], &[GLORIOUS_ANTHEM]);
    assert!(s.pending.is_none(), "not an enchantment");
}

/// Aminatou, Veil Piercer: a Room's half is cast for its own cost less {4}
/// (rule 709.3a).
#[test]
fn aminatou_reduces_the_half_of_a_room_cast() {
    let s = aminatou_draws(&[CENTRAL_ELEVATOR_PROMISING_STAIRS, FOREST], &[]);
    let room = s
        .find_in_hand(P0, &CENTRAL_ELEVATOR_PROMISING_STAIRS)
        .unwrap();
    let s = resolve_top(&option(&s, P0, 1));
    let island = s.find_all_on_battlefield(P0, &ISLAND);
    for half in [SplitHalf::Left, SplitHalf::Right] {
        let cast = GameAction::cast(P0, room).half(half);
        let cast = cast.payment(for_miracle(&island)).build();
        assert!(apply(&s, cast, &ApplyFlags::NONE).is_ok(), "{half:?}");
    }
}

/// Aminatou, Veil Piercer surveils 2 at your upkeep, not the opponent's.
#[test]
fn aminatou_surveils_at_your_upkeep() {
    let ready = || {
        Scenario::new()
            .battlefield(P0, &[AMINATOU_VEIL_PIERCER])
            .library(P0, &[FOREST, ISLAND, SWAMP])
    };
    let s = resolve_top(&at_upkeep_of(ready(), P0));
    let Some(Decision::EffectChoice { choice, .. }) = &s.pending else {
        panic!("{:?}", s.pending)
    };
    assert!(format!("{choice:?}").contains("Surveil"), "{choice:?}");
    assert!(at_upkeep_of(ready(), P1).stack.is_empty());
}
