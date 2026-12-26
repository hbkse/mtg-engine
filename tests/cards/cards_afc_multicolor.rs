//! Forgotten Realms Commander (AFC): multicolor cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

use mtg_engine::rng::Rng;

/// A creature with this name, mana cost and size, and no abilities.
fn vanilla(name: &str, cost: &str, power: i32, toughness: i32) -> CardDefinition {
    let id = format!("test-{}", name.to_lowercase().replace(' ', "-"));
    CardDefinition::creature(OracleId::new(&id), name, cost, &["Test"], power, toughness)
}

/// A free sorcery with this effect.
fn sorcery(targets: Vec<TargetSpec>, effect: Effect) -> CardDefinition {
    CardDefinition::sorcery(OracleId::new("test-sorcery"), "Test Sorcery", "{0}")
        .spell(targets, effect)
}

/// `player` casts the card with this name from their hand for its cost.
fn cast_named(s: &GameState, player: PlayerId, name: &str, targets: Vec<Target>) -> GameState {
    let card = s.find_in_hand_named(player, name).unwrap();
    cast_from(s, player, card, targets, Payment::from_pool()).unwrap_or_else(|e| panic!("{e}"))
}

fn named_on(s: &GameState, player: PlayerId, name: &str) -> Option<ObjectId> {
    s.permanents()
        .find(|o| o.controller == player && o.card.name == name)
        .map(|o| o.id)
}

fn count_named(s: &GameState, player: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == player && o.card.name == name)
        .count()
}

fn plus_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn room(s: &GameState) -> Option<u32> {
    queries::dungeon_view(s, P0).map(|v| v.room)
}

fn asks_for_a_dungeon(s: &GameState) -> bool {
    matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseDungeon { .. },
            ..
        })
    )
}

// ----- Catti-brie of Mithral Hall

/// Catti-brie: a counter for each Equipment attached to it as it attacks.
#[test]
fn catti_brie_gets_a_counter_for_each_equipment_attached() {
    let build = |equipment: &[OracleId]| {
        let mut b = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[CATTI_BRIE_OF_MITHRAL_HALL, SOL_RING]);
        for e in equipment {
            b = b.attached(P0, e, P0, &CATTI_BRIE_OF_MITHRAL_HALL);
        }
        // Loose Equipment doesn't count.
        b.battlefield(P0, &[LEONIN_SCIMITAR]).build()
    };
    let s = build(&[SHORT_SWORD, BONESPLITTER]);
    let c = bf(&s, P0, &CATTI_BRIE_OF_MITHRAL_HALL);
    let t = resolve_top(&attack(&s, P0, &[c], P1));
    assert_eq!(plus_counters(&t, c), 2);
    let s = build(&[]);
    let c = bf(&s, P0, &CATTI_BRIE_OF_MITHRAL_HALL);
    let t = resolve_stack(&attack(&s, P0, &[c], P1));
    assert_eq!(plus_counters(&t, c), 0);
}

/// Catti-brie: removes every +1/+1 counter as a cost and deals that much
/// damage to an attacking or blocking creature an opponent controls; with
/// no counters it can still be activated, for 0.
#[test]
fn catti_brie_shoots_with_its_counters() {
    let build = |counters: u32| {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[CATTI_BRIE_OF_MITHRAL_HALL, GRIZZLY_BEARS, SOL_RING])
            .counters(
                P0,
                &CATTI_BRIE_OF_MITHRAL_HALL,
                CounterKind::PlusOnePlusOne,
                counters,
            )
            .battlefield(P1, &[HILL_GIANT, CRAW_WURM])
            .build();
        let bears = bf(&s, P0, &GRIZZLY_BEARS);
        let s = to_declare_blockers(&attack(&s, P0, &[bears], P1));
        block(&s, P1, bf(&s, P1, &HILL_GIANT), bears)
    };
    let shoot = |s: &GameState, target: ObjectId| {
        let c = bf(s, P0, &CATTI_BRIE_OF_MITHRAL_HALL);
        activate(
            s,
            P0,
            c,
            ability_index(s, c, "Remove all"),
            vec![Target::Object(target)],
            Payment::tap(&[bf(s, P0, &SOL_RING)]),
        )
    };
    let s = build(3);
    let c = bf(&s, P0, &CATTI_BRIE_OF_MITHRAL_HALL);
    let giant = bf(&s, P1, &HILL_GIANT);
    let t = shoot(&s, giant).unwrap();
    assert_eq!(plus_counters(&t, c), 0, "removed as a cost");
    let t = resolve_top(&t);
    assert!(t.find_in_graveyard(P1, &HILL_GIANT).is_some());
    // The Bears stay blocked.
    let t = advance_until(&t, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(t.player(P1).life, 20);
    // Neither a creature out of combat nor your own attacker.
    assert!(shoot(&s, bf(&s, P1, &CRAW_WURM)).is_err());
    assert!(shoot(&s, bf(&s, P0, &GRIZZLY_BEARS)).is_err());
    let s = build(0);
    let t = resolve_top(&shoot(&s, bf(&s, P1, &HILL_GIANT)).unwrap());
    assert_eq!(t.object(bf(&t, P1, &HILL_GIANT)).unwrap().damage, 0);
}

// ----- Dragonborn Champion

/// Dragonborn Champion: 5 damage at once from one of your sources, combat
/// or not, to either player, draws a card.
#[test]
fn dragonborn_champion_draws_for_five_damage_from_one_source() {
    let burn = |n: i32, to: PlayerRef| {
        sorcery(
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(to),
                amount: Amount::Fixed(n),
            },
        )
    };
    let after = |card: CardDefinition| {
        let s = Scenario::new()
            .battlefield(P0, &[DRAGONBORN_CHAMPION])
            .card_in_hand(P0, card)
            .unknown_library(P0, 5)
            .build();
        resolve_stack(&cast_named(&s, P0, "Test Sorcery", vec![]))
    };
    assert_eq!(
        after(burn(5, PlayerRef::EachOpponent))
            .player(P0)
            .hand
            .len(),
        1
    );
    assert_eq!(
        after(burn(5, PlayerRef::Controller)).player(P0).hand.len(),
        1
    );
    // One source, two players: each is dealt 5.
    assert_eq!(
        after(burn(5, PlayerRef::EachPlayer)).player(P0).hand.len(),
        2
    );
    assert_eq!(
        after(burn(4, PlayerRef::EachOpponent))
            .player(P0)
            .hand
            .len(),
        0
    );
    // 3 and then 2 aren't 5 at once.
    let deal = |n| Effect::DealDamage {
        from: Objects::This,
        to: DamageTo::Players(PlayerRef::EachOpponent),
        amount: Amount::Fixed(n),
    };
    let twice = sorcery(vec![], Effect::seq(vec![deal(3), deal(2)]));
    assert_eq!(after(twice).player(P0).hand.len(), 0);
}

/// Dragonborn Champion: its own combat damage counts; two creatures' 5 in
/// all doesn't, nor does an opponent's source or damage to a creature.
#[test]
fn dragonborn_champion_counts_each_source_alone() {
    let s = Scenario::new()
        .battlefield(P0, &[DRAGONBORN_CHAMPION, GRIZZLY_BEARS, HILL_GIANT])
        .unknown_library(P0, 5)
        .build();
    let hit = |attackers: &[ObjectId]| {
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
        });
        let s = attack(&s, P0, attackers, P1);
        advance_until(&s, |s| {
            s.turn.step == Step::CombatDamage && s.priority.is_some()
        })
    };
    let t = hit(&[bf(&s, P0, &DRAGONBORN_CHAMPION)]);
    assert_eq!(t.stack.len(), 1);
    let t = hit(&[bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P0, &HILL_GIANT)]);
    assert_eq!(t.player(P1).life, 15);
    assert!(t.stack.is_empty());

    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[DRAGONBORN_CHAMPION])
        .hand(P1, &[LAVA_AXE])
        .mana(P1, ManaType::Red, 5)
        .build();
    let t = play(&s, P1, &LAVA_AXE, vec![Target::Player(P0)]);
    assert_eq!(t.player(P0).life, 15);
    assert!(t.stack.is_empty());

    let s = Scenario::new()
        .battlefield(P0, &[DRAGONBORN_CHAMPION])
        .battlefield(P1, &[CRAW_WURM])
        .card_in_hand(
            P0,
            sorcery(vec![TargetSpec::creature()], Effect::damage(6, 0)),
        )
        .build();
    let wurm = bf(&s, P1, &CRAW_WURM);
    let t = resolve_top(&cast_named(
        &s,
        P0,
        "Test Sorcery",
        vec![Target::Object(wurm)],
    ));
    assert!(t.stack.is_empty());
}

// ----- Extract Brain

/// Extract Brain: the opponent chooses X cards; you see them, and may cast
/// one of them, no more, for free.
#[test]
fn extract_brain_casts_one_of_the_cards_they_choose() {
    let s = Scenario::new()
        .hand(P0, &[EXTRACT_BRAIN])
        .hand(P1, &[HILL_GIANT, SOL_RING, CRAW_WURM])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 3)
        .build();
    let giant = s.find_in_hand(P1, &HILL_GIANT).unwrap();
    let ring = s.find_in_hand(P1, &SOL_RING).unwrap();
    let wurm = s.find_in_hand(P1, &CRAW_WURM).unwrap();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &EXTRACT_BRAIN,
        vec![Target::Player(P1)],
        2,
        Payment::from_pool(),
    ));
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            player: P1,
            choice: EffectChoice::ChooseObjects { count: 2, .. },
            ..
        })
    ));
    let s = choose(&s, P1, vec![giant, ring]);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice { player: P0, .. })
    ));
    let seen = s.view_for(P0);
    assert_eq!(seen.object(giant).unwrap().card.name, "Hill Giant");
    assert_ne!(seen.object(wurm).unwrap().card.name, "Craw Wurm");
    assert!(cast_from(&s, P0, wurm, vec![], free()).is_err());
    let t = resolve_stack(&cast_from(&s, P0, giant, vec![], free()).unwrap());
    let mine = bf(&t, P0, &HILL_GIANT);
    assert_eq!(t.object(mine).unwrap().owner, P1);
    // Only one.
    assert!(t.pending.is_none());
    assert_eq!(t.player(P1).hand.len(), 2);
    let t = option(&s, P0, 0);
    assert!(t.stack.is_empty() && t.pending.is_none());
    assert_eq!(t.player(P1).hand.len(), 3);
}

/// Extract Brain: with X above their hand they choose every card; a land
/// can't be cast; X = 0 does nothing.
#[test]
fn extract_brain_with_few_cards_and_lands() {
    let build = |hand: &[OracleId]| {
        Scenario::new()
            .hand(P0, &[EXTRACT_BRAIN])
            .hand(P1, hand)
            .mana(P0, ManaType::Blue, 1)
            .mana(P0, ManaType::Black, 6)
            .build()
    };
    let cast_it = |s: &GameState, x| {
        resolve_top(&cast_x(
            s,
            P0,
            &EXTRACT_BRAIN,
            vec![Target::Player(P1)],
            x,
            Payment::from_pool(),
        ))
    };
    let s = build(&[SOL_RING]);
    let t = cast_it(&s, 5);
    let ring = t.find_in_hand(P1, &SOL_RING).unwrap();
    let t = resolve_stack(&cast_from(&t, P0, ring, vec![], free()).unwrap());
    assert!(t.find_on_battlefield(P0, &SOL_RING).is_some());
    let t = cast_it(&build(&[ISLAND]), 1);
    assert!(t.pending.is_none());
    assert!(t.find_in_hand(P1, &ISLAND).is_some());
    let t = cast_it(&s, 0);
    assert!(t.pending.is_none());
    assert!(t.find_in_hand(P1, &SOL_RING).is_some());
}

// ----- Fevered Suspicion

/// Fevered Suspicion: the opponent exiles down to a nonland card, which you
/// may cast free then or never; it rebounds in your next upkeep.
#[test]
fn fevered_suspicion_casts_their_nonland_card_and_rebounds() {
    let s = Scenario::new()
        .hand(P0, &[FEVERED_SUSPICION])
        .library(P1, &[ISLAND, HILL_GIANT, FOREST, SOL_RING, FOREST])
        .library(P0, &[GRIZZLY_BEARS, FOREST, FOREST])
        .mana(P0, ManaType::Black, 4)
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FEVERED_SUSPICION,
        vec![],
        Payment::from_pool(),
    ));
    exiled(&s, &ISLAND);
    let giant = exiled(&s, &HILL_GIANT);
    assert_eq!(s.player(P0).library.len(), 3, "only opponents exile");
    // Not cast now, it stays exiled for good.
    let t = option(&s, P0, 0);
    let giant_left = exiled(&t, &HILL_GIANT);
    assert!(cast_from(&t, P0, giant_left, vec![], free()).is_err());
    let t = resolve_stack(&cast_from(&s, P0, giant, vec![], free()).unwrap());
    assert!(t.find_on_battlefield(P0, &HILL_GIANT).is_some());
    exiled(&t, &FEVERED_SUSPICION);
    // P0's next upkeep: cast it again. P1 drew the Forest.
    let t = advance_until(&t, |s| {
        s.turn.number == 3 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    let t = resolve_top(&t);
    let card = exiled(&t, &FEVERED_SUSPICION);
    let t = resolve_top(&cast_from(&t, P0, card, vec![], free()).unwrap());
    let ring = exiled(&t, &SOL_RING);
    let t = resolve_stack(&cast_from(&t, P0, ring, vec![], free()).unwrap());
    assert!(t.find_on_battlefield(P0, &SOL_RING).is_some());
    assert!(t.find_in_graveyard(P0, &FEVERED_SUSPICION).is_some());
}

// ----- Hurl Through Hell

/// Hurl Through Hell: you may cast the exiled creature, with mana of any
/// colour, until the end of your next turn, at the usual times.
#[test]
fn hurl_through_hell_lets_you_cast_the_creature_until_your_next_turns_end() {
    let s = Scenario::new()
        .turn(2)
        .active_player(P1)
        .hand(P0, &[HURL_THROUGH_HELL])
        .battlefield(P0, &[ISLAND, ISLAND, SWAMP, SWAMP])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 3)
        .mana(P0, ManaType::Red, 1)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = act(&s, GameAction::pass(P1));
    let s = play(&s, P0, &HURL_THROUGH_HELL, vec![Target::Object(bears)]);
    let card = exiled(&s, &GRIZZLY_BEARS);
    let islands: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.name == "Island")
        .map(|o| o.id)
        .collect();
    let try_it = |s: &GameState| cast_from(s, P0, card, vec![], Payment::tap(&islands));
    // Not as an instant on their turn.
    assert!(try_it(&s).is_err());
    let main = |s: &GameState, turn: u32| {
        advance_until(s, |s| {
            s.turn.number == turn && s.turn.step == Step::PrecombatMain && s.priority == Some(P0)
        })
    };
    let mine = main(&s, 3);
    let t = resolve_top(&try_it(&mine).unwrap());
    let bears = bf(&t, P0, &GRIZZLY_BEARS);
    assert_eq!(t.object(bears).unwrap().owner, P1);
    // Two turns later, it's too late.
    assert!(try_it(&main(&s, 5)).is_err());
}

/// Hurl Through Hell on an animated land: it can't be played.
#[test]
fn hurl_through_hell_doesnt_let_you_play_a_land() {
    let animated = CardDefinition::creature(
        OracleId::new("test-land-creature"),
        "Test Land Creature",
        "",
        &["Test"],
        1,
        1,
    )
    .also_type(CardType::Land);
    let s = Scenario::new()
        .hand(P0, &[HURL_THROUGH_HELL])
        .permanent(P1, animated)
        .mana(P0, ManaType::Black, 3)
        .mana(P0, ManaType::Red, 1)
        .build();
    let land = named_on(&s, P1, "Test Land Creature").unwrap();
    let s = play(&s, P0, &HURL_THROUGH_HELL, vec![Target::Object(land)]);
    let card = exiled_owned_by(&s, P1)[0];
    assert!(
        apply(
            &s,
            GameAction::play_land(P0, card).build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
    assert!(cast_from(&s, P0, card, vec![], Payment::from_pool()).is_err());
}

// ----- Klauth's Will

fn klauths_will() -> GameState {
    Scenario::new()
        .hand(P0, &[KLAUTHS_WILL])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, SERRA_ANGEL, SOL_RING, GLORIOUS_ANTHEM])
        .mana(P0, ManaType::Red, 5)
        .mana(P0, ManaType::Green, 1)
        .build()
}

fn cast_klauths_will(
    s: &GameState,
    modes: Vec<usize>,
    targets: Vec<Target>,
    x: u32,
) -> Result<GameState, InvalidAction> {
    let card = s.find_in_hand(P0, &KLAUTHS_WILL).unwrap();
    let cast = GameAction::cast(P0, card);
    let cast = match modes[..] {
        [one] => cast.mode(Some(one)),
        _ => cast.modes(modes),
    };
    apply(
        s,
        cast.targets(targets)
            .x(x)
            .payment(Payment::from_pool())
            .build(),
        &ApplyFlags::NONE,
    )
}

/// Klauth's Will: X damage to each creature without flying, or up to X
/// target artifacts and/or enchantments destroyed.
#[test]
fn klauths_will_burns_or_smashes() {
    let s = klauths_will();
    let ring = Target::Object(bf(&s, P1, &SOL_RING));
    let anthem = Target::Object(bf(&s, P1, &GLORIOUS_ANTHEM));
    let giant = Target::Object(bf(&s, P1, &HILL_GIANT));
    let t = resolve_top(&cast_klauths_will(&s, vec![0], vec![], 3).unwrap());
    // Their Glorious Anthem makes the Giant a 4/4.
    assert_eq!(t.object(bf(&t, P1, &HILL_GIANT)).unwrap().damage, 3);
    assert_eq!(t.object(bf(&t, P1, &SERRA_ANGEL)).unwrap().damage, 0);
    assert!(t.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    let t = resolve_top(&cast_klauths_will(&s, vec![1], vec![ring, anthem], 3).unwrap());
    assert!(t.find_in_graveyard(P1, &SOL_RING).is_some());
    assert!(t.find_in_graveyard(P1, &GLORIOUS_ANTHEM).is_some());
    assert!(cast_klauths_will(&s, vec![1], vec![ring, anthem], 1).is_err());
    assert!(cast_klauths_will(&s, vec![1], vec![giant], 1).is_err());
    assert!(cast_klauths_will(&s, vec![1], vec![], 0).is_ok());
}

/// Klauth's Will: both modes take a commander, which this game has none of.
#[test]
fn klauths_will_chooses_one_without_a_commander() {
    assert!(cast_klauths_will(&klauths_will(), vec![0, 1], vec![], 1).is_err());
}

// ----- Midnight Pathlighter

/// Midnight Pathlighter: only a legendary creature can block your creatures.
#[test]
fn midnight_pathlighter_leaves_only_legendary_blockers() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[MIDNIGHT_PATHLIGHTER, HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS, ISAMARU_HOUND_OF_KONDA])
        .build();
    let giant = bf(&s, P0, &HILL_GIANT);
    let t = to_declare_blockers(&attack(&s, P0, &[giant], P1));
    let blocks =
        |blocker: OracleId| try_declare_blocks(&t, P1, &[(bf(&t, P1, &blocker), giant)]).is_ok();
    assert!(!blocks(GRIZZLY_BEARS));
    assert!(blocks(ISAMARU_HOUND_OF_KONDA));
}

/// Midnight Pathlighter: one venture for all the creatures that connect at
/// once, and another for a second strike.
#[test]
fn midnight_pathlighter_ventures_once_per_combat_damage() {
    let striker = vanilla("Striker", "{1}", 1, 1).with_keywords(&[Keyword::DoubleStrike]);
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[MIDNIGHT_PATHLIGHTER, HILL_GIANT])
        .permanent(P0, striker)
        .library(P0, &[ISLAND, ISLAND, ISLAND])
        .build();
    let path = bf(&s, P0, &MIDNIGHT_PATHLIGHTER);
    let giant = bf(&s, P0, &HILL_GIANT);
    let striker = named_on(&s, P0, "Striker").unwrap();
    let hit = |attackers: &[ObjectId], step: Step| {
        advance_until(&attack(&s, P0, attackers, P1), |s| {
            s.turn.step == step && s.priority.is_some()
        })
    };
    let t = hit(&[path, giant], Step::CombatDamage);
    assert_eq!(t.stack.len(), 1);
    let t = resolve_top(&t);
    assert!(asks_for_a_dungeon(&t));
    assert_eq!(room(&option(&t, P0, 0)), Some(0));
    let t = hit(&[striker, giant], Step::FirstStrikeCombatDamage);
    assert_eq!(t.stack.len(), 1);
}

// ----- Nihiloor

fn nihiloor(theirs: &[OracleId]) -> GameState {
    plenty(Scenario::new(), P0)
        .hand(P0, &[NIHILOOR, MURDER])
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P1, theirs)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build()
}

/// Nihiloor: taps up to one untapped creature of yours; when you do, takes
/// a creature with power at most the tapped one's, while you control it.
#[test]
fn nihiloor_takes_a_creature_no_stronger_than_the_one_tapped() {
    let s = nihiloor(&[GRIZZLY_BEARS, CRAW_WURM]);
    let s = resolve_top(&play(&s, P0, &NIHILOOR, vec![]));
    let giant = bf(&s, P0, &HILL_GIANT);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let wurm = bf(&s, P1, &CRAW_WURM);
    let t = choose(&s, P0, vec![giant]);
    assert!(t.object(giant).unwrap().tapped);
    assert!(matches!(t.pending, Some(Decision::TriggerTargets { .. })));
    let too_strong = GameAction::ChooseTargets {
        player: P0,
        targets: vec![Target::Object(wurm)],
    };
    assert!(apply(&t, too_strong, &ApplyFlags::NONE).is_err());
    let t = choose_targets(&t, P0, vec![Target::Object(bears)]);
    // The Giant dying doesn't matter: its power as it last existed.
    let dead = resolve_top(&play(&t, P0, &MURDER, vec![Target::Object(giant)]));
    assert_eq!(dead.object(bears).unwrap().controller, P0);
    // Nihiloor gone first: nothing is taken.
    let n = bf(&t, P0, &NIHILOOR);
    let gone = resolve_top(&play(&t, P0, &MURDER, vec![Target::Object(n)]));
    assert_eq!(gone.object(bears).unwrap().controller, P1);
    // Nihiloor gone later: it goes back.
    let t = resolve_top(&t);
    assert_eq!(t.object(bears).unwrap().controller, P0);
    let t = play(&t, P0, &MURDER, vec![Target::Object(n)]);
    assert_eq!(t.object(bears).unwrap().controller, P1);
    // "Up to one": none.
    let t = choose(&s, P0, vec![]);
    assert!(t.pending.is_none() && t.stack.is_empty());
}

/// Nihiloor: the target must still be no stronger than the tapped creature
/// as the ability resolves; Nihiloor itself may be tapped.
#[test]
fn nihiloor_checks_the_powers_again() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[NIHILOOR, GIANT_GROWTH])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let s = resolve_top(&play(&s, P0, &NIHILOOR, vec![]));
    let n = bf(&s, P0, &NIHILOOR);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = choose_targets(&choose(&s, P0, vec![n]), P0, vec![Target::Object(giant)]);
    let t = resolve_top(&s);
    assert_eq!(t.object(giant).unwrap().controller, P0);
    let grown = play(&s, P0, &GIANT_GROWTH, vec![Target::Object(giant)]);
    let t = resolve_top(&grown);
    assert_eq!(t.object(giant).unwrap().controller, P1);
}

/// Nihiloor: each attacking creature an opponent owns drains them for 2.
#[test]
fn nihiloor_drains_for_each_attacker_an_opponent_owns() {
    let s = Scenario::new()
        .battlefield(P0, &[NIHILOOR, HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[ACT_OF_TREASON])
        .mana(P0, ManaType::Red, 3)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let giant = bf(&s, P0, &HILL_GIANT);
    let s = to_declare_attackers(&play(&s, P0, &ACT_OF_TREASON, vec![Target::Object(bears)]));
    let t = attack(&s, P0, &[bears, giant], P1);
    assert_eq!(t.stack.len(), 1);
    let t = resolve_top(&t);
    assert_eq!((t.player(P0).life, t.player(P1).life), (22, 18));
    assert!(attack(&s, P0, &[giant], P1).stack.is_empty());
}

// ----- Ride the Avalanche

/// Ride the Avalanche: the next spell may be cast as though it had flash,
/// and gives a creature counters equal to its mana value, once.
#[test]
fn ride_the_avalanche_flashes_the_next_spell_and_adds_its_mana_value() {
    let s = plenty(Scenario::new(), P0)
        .active_player(P1)
        .hand(P0, &[RIDE_THE_AVALANCHE, HILL_GIANT, SOL_RING])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .build();
    let s = act(&s, GameAction::pass(P1));
    assert!(try_cast(&s, P0, &HILL_GIANT, vec![], Payment::from_pool()).is_err());
    let s = play(&s, P0, &RIDE_THE_AVALANCHE, vec![]);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = act(&s, GameAction::pass(P1));
    let s = cast(&s, P0, &HILL_GIANT, vec![], Payment::from_pool());
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    let t = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert_eq!(plus_counters(&t, bears), 4);
    // "Up to one": none.
    let none = resolve_stack(&choose_targets(&s, P0, vec![]));
    assert_eq!(plus_counters(&none, bears), 0);
    // The spell after it has neither.
    let t = resolve_top(&t);
    assert!(t.find_on_battlefield(P0, &HILL_GIANT).is_some());
    let t = act(&t, GameAction::pass(P1));
    assert!(try_cast(&t, P0, &SOL_RING, vec![], Payment::from_pool()).is_err());
}

/// Ride the Avalanche: X in the spell counts; the trigger lasts this turn.
#[test]
fn ride_the_avalanche_counts_x_and_ends_with_the_turn() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[RIDE_THE_AVALANCHE, FIREBALL, SOL_RING])
        .battlefield(P0, &[GRIZZLY_BEARS, FOREST])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = play(&s, P0, &RIDE_THE_AVALANCHE, vec![]);
    let t = cast_x(
        &s,
        P0,
        &FIREBALL,
        vec![Target::Player(P1)],
        3,
        Payment::from_pool(),
    );
    let t = resolve_top(&choose_targets(&t, P0, vec![Target::Object(bears)]));
    assert_eq!(plus_counters(&t, bears), 4);
    let t = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain
    });
    let t = cast(
        &t,
        P0,
        &SOL_RING,
        vec![],
        Payment::tap(&[bf(&t, P0, &FOREST)]),
    );
    assert!(t.pending.is_none());
    assert_eq!(t.stack.len(), 1);
}

// ----- Sefris of the Hidden Ways

/// Sefris: creature cards put into your graveyard, together or from
/// anywhere, venture once each turn.
#[test]
fn sefris_ventures_once_each_turn() {
    let mill = |n: i32, who: PlayerRef| {
        sorcery(
            vec![],
            Effect::Mill {
                player: who,
                count: Amount::Fixed(n),
            },
        )
    };
    let build = |card: CardDefinition| {
        Scenario::new()
            .battlefield(P0, &[SEFRIS_OF_THE_HIDDEN_WAYS])
            .card_in_hand(P0, card)
            .hand(P0, &[LIGHTNING_BOLT])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .library(P0, &[HILL_GIANT, CRAW_WURM, ISLAND, ISLAND])
            .library(P1, &[HILL_GIANT, CRAW_WURM, ISLAND])
            .mana(P0, ManaType::Red, 1)
            .build()
    };
    let s = build(mill(3, PlayerRef::Controller));
    let t = resolve_top(&cast_named(&s, P0, "Test Sorcery", vec![]));
    assert_eq!(t.stack.len(), 1);
    let t = resolve_top(&t);
    assert!(asks_for_a_dungeon(&t));
    let t = option(&t, P0, 0);
    assert_eq!(room(&t), Some(0));
    let t = keep_all_scries(&t);
    // Again this turn: nothing.
    let bears = bf(&t, P0, &GRIZZLY_BEARS);
    let t = play(&t, P0, &LIGHTNING_BOLT, vec![Target::Object(bears)]);
    assert!(t.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert!(t.stack.is_empty() && t.pending.is_none());
    // Not for an opponent's graveyard.
    let s = build(mill(3, PlayerRef::EachOpponent));
    let t = resolve_top(&cast_named(&s, P0, "Test Sorcery", vec![]));
    assert!(t.stack.is_empty());
    // Not for Sefris itself dying, even with others.
    let wrath = || {
        sorcery(
            vec![],
            Effect::Destroy(Objects::Matching(ObjectFilter::creature())),
        )
    };
    let s = build(wrath());
    let t = resolve_top(&cast_named(&s, P0, "Test Sorcery", vec![]));
    assert!(t.stack.is_empty() && t.pending.is_none());
    // Whichever entered first.
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, SEFRIS_OF_THE_HIDDEN_WAYS])
        .card_in_hand(P0, wrath())
        .build();
    let t = resolve_top(&cast_named(&s, P0, "Test Sorcery", vec![]));
    assert!(t.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert!(t.stack.is_empty() && t.pending.is_none());
}

/// Resolves the stack, keeping every scry where it is.
fn keep_all_scries(s: &GameState) -> GameState {
    let mut s = resolve_stack(s);
    while matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ) {
        s = resolve_stack(&keep_all(&s));
    }
    s
}

/// Sefris: completing a dungeon returns a creature card from your graveyard
/// to the battlefield.
#[test]
fn sefris_returns_a_creature_when_a_dungeon_is_completed() {
    use mtg_engine::mechanics::dungeon::LOST_MINE_OF_PHANDELVER;
    let mut b = Scenario::new()
        .battlefield(P0, &[SEFRIS_OF_THE_HIDDEN_WAYS])
        .graveyard(P0, &[CRAW_WURM, SOL_RING])
        .graveyard(P1, &[HILL_GIANT])
        .library(P0, &[ISLAND, ISLAND, ISLAND]);
    for _ in 0..4 {
        b = b.card_in_hand(P0, sorcery(vec![], Effect::venture()));
    }
    let s = b.build();
    let venture = |s: &GameState| resolve_top(&cast_named(s, P0, "Test Sorcery", vec![]));
    let t = venture(&s);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseDungeon { options, .. },
        ..
    }) = &t.pending
    else {
        panic!("expected a dungeon choice, got {:?}", t.pending);
    };
    let i = options
        .iter()
        .position(|d| *d == LOST_MINE_OF_PHANDELVER)
        .unwrap();
    // Cave Entrance, Goblin Lair, Dark Pool, Temple of Dumathoin.
    let t = keep_all_scries(&option(&t, P0, i));
    let t = resolve_stack(&option(&venture(&t), P0, 0));
    let t = resolve_stack(&option(&venture(&t), P0, 1));
    let t = resolve_stack(&venture(&t));
    assert!(matches!(t.pending, Some(Decision::TriggerTargets { .. })));
    let theirs = t.find_in_graveyard(P1, &HILL_GIANT).unwrap();
    let wrong = GameAction::ChooseTargets {
        player: P0,
        targets: vec![Target::Object(theirs)],
    };
    assert!(apply(&t, wrong, &ApplyFlags::NONE).is_err());
    let wurm = t.find_in_graveyard(P0, &CRAW_WURM).unwrap();
    let t = resolve_stack(&choose_targets(&t, P0, vec![Target::Object(wurm)]));
    assert!(t.find_on_battlefield(P0, &CRAW_WURM).is_some());
}

// ----- Storvald, Frost Giant Jarl

/// Storvald: 7/7, 1/1 or both, in that order; bonuses still apply.
#[test]
fn storvald_sets_base_power_and_toughness() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[STORVALD_FROST_GIANT_JARL])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
        .battlefield(P1, &[CRAW_WURM])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let wurm = bf(&s, P1, &CRAW_WURM);
    let s = play(&s, P0, &STORVALD_FROST_GIANT_JARL, vec![]);
    let with_both = |targets: Vec<ObjectId>| {
        let t = option(&option(&s, P0, 0), P0, 1);
        let targets = targets.into_iter().map(Target::Object).collect();
        resolve_top(&choose_targets(&t, P0, targets))
    };
    let t = with_both(vec![bears, wurm]);
    assert_eq!(pt(&t, bears), (8, 8));
    assert_eq!(pt(&t, wurm), (1, 1));
    // The same creature twice: the later wins.
    let t = with_both(vec![bears, bears]);
    assert_eq!(pt(&t, bears), (2, 2));
    let one = option(&s, P0, 1);
    let Some(Decision::TriggerMode {
        choose_none: Some(stop),
        ..
    }) = one.pending
    else {
        panic!("expected to be able to stop, got {:?}", one.pending);
    };
    let t = option(&one, P0, stop);
    let t = resolve_top(&choose_targets(&t, P0, vec![Target::Object(wurm)]));
    assert_eq!(pt(&t, wurm), (1, 1));
    assert_eq!(pt(&t, bears), (3, 3));
}

/// Storvald triggers as it attacks too.
#[test]
fn storvald_triggers_on_attack() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[STORVALD_FROST_GIANT_JARL])
        .build();
    let storvald = bf(&s, P0, &STORVALD_FROST_GIANT_JARL);
    let t = attack(&s, P0, &[storvald], P1);
    assert!(matches!(t.pending, Some(Decision::TriggerMode { .. })));
}

/// Storvald and your other creatures have ward {3}, each paid for.
#[test]
fn storvald_wards_your_creatures() {
    let build = |mana: u32| {
        Scenario::new()
            .active_player(P1)
            .battlefield(P0, &[STORVALD_FROST_GIANT_JARL, GRIZZLY_BEARS])
            .battlefield(P1, &[HILL_GIANT])
            .hand(P1, &[LIGHTNING_BOLT])
            .mana(P1, ManaType::Red, mana)
            .build()
    };
    for card in [STORVALD_FROST_GIANT_JARL, GRIZZLY_BEARS] {
        let s = build(4);
        let target = Target::Object(bf(&s, P0, &card));
        let s = cast(&s, P1, &LIGHTNING_BOLT, vec![target], Payment::from_pool());
        assert_eq!(s.stack.len(), 2);
        let s = resolve_top(&s);
        assert_eq!(pay(&s, P1, None).stack.len(), 0);
        let paid = pay(&s, P1, Some(Payment::from_pool()));
        assert_eq!(paid.stack.len(), 1);
    }
    let s = build(4);
    let target = Target::Object(bf(&s, P1, &HILL_GIANT));
    let s = cast(&s, P1, &LIGHTNING_BOLT, vec![target], Payment::from_pool());
    assert_eq!(s.stack.len(), 1);
}

// ----- Vrondiss, Rage of Ancients

/// Vrondiss: damage dealt to it, or its own 1 for your die rolls, may make a
/// Dragon Spirit, which is sacrificed when it deals damage.
#[test]
fn vrondiss_makes_dragon_spirits_when_dealt_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[VRONDISS_RAGE_OF_ANCIENTS])
        .hand(P0, &[CONTACT_OTHER_PLANE, LIGHTNING_BOLT])
        .mana(P0, ManaType::Blue, 4)
        .mana(P0, ManaType::Red, 1)
        .unknown_library(P0, 9)
        .build();
    let v = bf(&s, P0, &VRONDISS_RAGE_OF_ANCIENTS);
    let mut t = cast(&s, P0, &CONTACT_OTHER_PLANE, vec![], Payment::from_pool());
    // A roll under 10: only cards are drawn.
    let seed = (0..1000u64)
        .find(|seed| Rng::new(*seed).below(20) + 1 == 5)
        .unwrap();
    t.rng = Rng::new(seed);
    let t = resolve_top(&t);
    assert_eq!(t.stack.len(), 1, "the roll triggers it");
    let asked = resolve_top(&t);
    let no = option(&asked, P0, 0);
    assert_eq!(no.object(v).unwrap().damage, 0);
    let yes = option(&asked, P0, 1);
    assert_eq!(yes.object(v).unwrap().damage, 1);
    let asked = resolve_top(&yes);
    assert_eq!(
        count_named(&option(&asked, P0, 0), P0, "Dragon Spirit Token"),
        0
    );
    let t = option(&asked, P0, 1);
    let spirit = named_on(&t, P0, "Dragon Spirit Token").unwrap();
    assert_eq!(pt(&t, spirit), (5, 4));

    let t = play(&s, P0, &LIGHTNING_BOLT, vec![Target::Object(v)]);
    let t = option(&resolve_top(&t), P0, 1);
    assert_eq!(count_named(&t, P0, "Dragon Spirit Token"), 1);
}

/// The Dragon Spirit token is sacrificed once it deals damage, combat
/// damage included.
#[test]
fn vrondiss_dragon_spirit_is_sacrificed_when_it_deals_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[VRONDISS_RAGE_OF_ANCIENTS])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let v = Target::Object(bf(&s, P0, &VRONDISS_RAGE_OF_ANCIENTS));
    let t = option(&resolve_top(&play(&s, P0, &LIGHTNING_BOLT, vec![v])), P0, 1);
    let t = advance_until(&t, |s| s.turn.number == 3);
    let spirit = named_on(&t, P0, "Dragon Spirit Token").unwrap();
    let t = hit_unblocked(&t, spirit);
    assert_eq!(t.player(P1).life, 15);
    let t = resolve_stack(&t);
    assert_eq!(count_named(&t, P0, "Dragon Spirit Token"), 0);
}

/// Sefris: a token isn't a card (rule 108.2b).
#[test]
fn sefris_ignores_tokens() {
    let token = CardDefinition::creature_token("Test Spirit", &[], &["Spirit"], 1, 1)
        .also_type(CardType::Land);
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[SEFRIS_OF_THE_HIDDEN_WAYS])
        .permanent(P0, token)
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .build();
    let token = s.permanents().find(|o| o.card.is_token).unwrap().id;
    let s = resolve_top(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(token)],
        Payment::from_pool(),
    ));
    assert!(s.object(token).is_none(), "it died");
    assert!(s.stack.is_empty() && s.pending.is_none());
}

/// Rule 120.7 / 608.2h: a source sacrificed for its ability's cost is one you
/// control if you controlled it, whoever owns it.
#[test]
fn dragonborn_champion_knows_who_controlled_a_sacrificed_source() {
    let bomb = CardDefinition::creature(OracleId::new("test-bomb"), "Bomb", "{1}", &["Test"], 1, 1)
        .with_ability(
            Ability::activated(
                vec![Cost::SacrificeThis],
                vec![TargetSpec::player()],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: Amount::Fixed(5),
                },
            )
            .with_text("Sacrifice this creature: It deals 5 damage to target player."),
        );
    for (owner, controller, draws) in [(P1, P0, 1), (P0, P1, 0)] {
        let mut s = Scenario::new()
            .active_player(controller)
            .battlefield(P0, &[DRAGONBORN_CHAMPION])
            .permanent(owner, bomb.clone())
            .unknown_library(P0, 3)
            .build();
        let id = named_on(&s, owner, "Bomb").unwrap();
        s.object_mut(id).unwrap().controller = controller;
        let other = if controller == P0 { P1 } else { P0 };
        let i = ability_index(&s, id, "5 damage");
        let target = vec![Target::Player(other)];
        let s = activate(&s, controller, id, i, target, Payment::default()).unwrap();
        let s = resolve_stack(&s);
        assert_eq!(s.player(other).life, 15);
        assert_eq!(s.player(P0).hand.len(), draws);
    }
}

/// Galea: Auras and Equipment from the top of the library; an Equipment
/// cast this way attaches as it enters, one cast from the hand doesn't.
#[test]
fn galea_casts_equipment_from_the_library_that_attaches() {
    let game = |top: OracleId| {
        Scenario::new()
            .battlefield(P0, &[GALEA_KINDLER_OF_HOPE])
            .library(P0, &[top, FOREST])
            .hand(P0, &[BONESPLITTER])
            .mana(P0, ManaType::White, 2)
            .build()
    };
    let s = game(BONESPLITTER);
    let galea = s.find_on_battlefield(P0, &GALEA_KINDLER_OF_HOPE).unwrap();
    let hand = s.player(P0).hand[0];
    let t = cast_from(&s, P0, hand, vec![], Payment::from_pool()).unwrap();
    assert_eq!(t.stack.len(), 1, "not cast this way");

    let top = s.player(P0).library[0];
    let t = cast_from(&s, P0, top, vec![], Payment::from_pool()).unwrap();
    assert_eq!(t.stack.len(), 2);
    let mut t = resolve_top(&resolve_top(&t));
    if t.pending.is_some() {
        t = choose_targets(&t, P0, vec![Target::Object(galea)]);
    }
    let t = resolve_top(&t);
    let axe = t.find_on_battlefield(P0, &BONESPLITTER).unwrap();
    assert_eq!(t.object(axe).unwrap().attached_to, Some(galea));

    // An Aura may be cast from there too, and nothing triggers; another
    // card can't be.
    let s = game(PACIFISM);
    let top = s.player(P0).library[0];
    let at = vec![Target::Object(galea)];
    let t = cast_from(&s, P0, top, at, Payment::from_pool()).unwrap();
    assert_eq!(t.stack.len(), 1);
    let s = game(LLANOWAR_ELVES);
    let top = s.player(P0).library[0];
    assert!(cast_from(&s, P0, top, vec![], Payment::from_pool()).is_err());
}

/// Wulfgar of Icewind Dale: melee triggers an additional time as he attacks
/// (ruling), and so does another ability your creature's attack triggers.
#[test]
fn wulfgar_doubles_what_your_attacks_trigger() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[WULFGAR_OF_ICEWIND_DALE])
        .build();
    let wulfgar = s.find_on_battlefield(P0, &WULFGAR_OF_ICEWIND_DALE).unwrap();
    let s = attack(&s, P0, &[wulfgar], P1);
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&resolve_top(&s));
    assert_eq!((s.power(wulfgar), s.toughness(wulfgar)), (Some(6), Some(6)));
}

/// Wulfgar's second ability: only a creature you control attacking makes an
/// ability trigger again, not an opponent's.
#[test]
fn wulfgar_ignores_the_opponents_attacks() {
    for (attacker, defender, life) in [(P0, P1, 22), (P1, P0, 21)] {
        let s = Scenario::new()
            .active_player(attacker)
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[WULFGAR_OF_ICEWIND_DALE, RIGHTEOUS_CAUSE])
            .battlefield(attacker, &[GRIZZLY_BEARS])
            .build();
        let bears = s.find_on_battlefield(attacker, &GRIZZLY_BEARS).unwrap();
        let mut s = attack(&s, attacker, &[bears], defender);
        while !s.stack.is_empty() {
            s = resolve_top(&s);
        }
        assert_eq!(s.player(P0).life, life);
    }
}

/// Ruling: the card's type in the graveyard counts, not what it was before:
/// an animated land dying doesn't trigger it.
#[test]
fn sefris_ignores_an_animated_land() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[SEFRIS_OF_THE_HIDDEN_WAYS, MISHRAS_FACTORY])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Colorless, 1)
        .mana(P1, ManaType::Red, 1)
        .build();
    let factory = bf(&s, P0, &MISHRAS_FACTORY);
    let i = ability_index(&s, factory, "becomes a 2/2");
    let s = act(&s, GameAction::pass(P1));
    let s = activate(&s, P0, factory, i, vec![], Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    assert_eq!(pt(&s, factory), (2, 2));
    let s = play(&s, P1, &LIGHTNING_BOLT, vec![Target::Object(factory)]);
    assert!(s.find_in_graveyard(P0, &MISHRAS_FACTORY).is_some());
    assert!(s.stack.is_empty() && s.pending.is_none());
}
