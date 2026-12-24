//! Behaviour tests for the white Final Fantasy Commander (FIC) cards: each
//! test casts, activates, triggers or attacks with the card and checks the
//! result against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// The position with more than enough mana of every kind for both players.
fn rich(scenario: Scenario) -> GameState {
    plenty(plenty(scenario, P0), P1).build()
}

fn at(id: ObjectId) -> Vec<Target> {
    vec![Target::Object(id)]
}

fn plus_ones(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// How many tokens called this the player controls.
fn how_many(s: &GameState, player: PlayerId, name: &str) -> usize {
    tokens(s, player, name).len()
}

fn tokens(s: &GameState, player: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents_controlled_by(player)
        .into_iter()
        .filter(|id| s.object(*id).unwrap().card.name == format!("{name} Token"))
        .collect()
}

/// The candidates of the pending choice of objects.
fn offered(s: &GameState) -> Vec<ObjectId> {
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseObjects { candidates, .. },
            ..
        }) => candidates.clone(),
        other => panic!("expected a choice of objects, got {other:?}"),
    }
}

/// Auron, Venerated Guardian: "Whenever Auron attacks, put a +1/+1 counter
/// on it. When you do, exile target creature defending player controls with
/// power less than Auron's power until Auron leaves the battlefield." The
/// target is chosen after the counter (his power is 3 by then).
#[test]
fn auron_exiles_a_weaker_creature_until_he_leaves() {
    let s = rich(
        Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[AURON_VENERATED_GUARDIAN, ORNITHOPTER])
            .battlefield(P1, &[BEAR_CUB, HILL_GIANT])
            .hand(P0, &[MURDER]),
    );
    let auron = bf(&s, P0, &AURON_VENERATED_GUARDIAN);
    let s = attack(&s, P0, &[auron], P1);
    assert!(!s.object(auron).unwrap().tapped, "vigilance");
    assert!(s.pending.is_none(), "no target yet");
    let s = resolve_top(&s);
    assert_eq!(pt(&s, auron), (3, 6));
    let refused = |id| {
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: at(id),
            },
            &ApplyFlags::NONE,
        )
        .is_err()
    };
    assert!(
        refused(bf(&s, P1, &HILL_GIANT)),
        "power 3 isn't less than 3"
    );
    assert!(
        refused(bf(&s, P0, &ORNITHOPTER)),
        "not the defending player's"
    );
    let s = choose_targets(&s, P0, at(bf(&s, P1, &BEAR_CUB)));

    // Rule 610.3: Auron gone before it resolves, nothing is exiled.
    let gone = resolve_top(&cast(&s, P0, &MURDER, at(auron), Payment::from_pool()));
    let gone = resolve_top(&gone);
    assert!(gone.stack.is_empty());
    assert!(gone.find_on_battlefield(P1, &BEAR_CUB).is_some());

    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    assert_eq!(exiled_owned_by(&s, P1).len(), 1);
    let s = resolve_top(&cast(&s, P0, &MURDER, at(auron), Payment::from_pool()));
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some(), "it returns");
}

/// Auron with nothing weak enough to exile: the counter alone. And with
/// Auron gone before the first ability resolves, no counter is put on him,
/// so "when you do" doesn't happen.
#[test]
fn auron_without_a_target_or_without_a_counter() {
    let s = rich(
        Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[AURON_VENERATED_GUARDIAN])
            .battlefield(P1, &[HILL_GIANT])
            .hand(P0, &[MURDER]),
    );
    let auron = bf(&s, P0, &AURON_VENERATED_GUARDIAN);
    let s = attack(&s, P0, &[auron], P1);
    let s = resolve_top(&s);
    assert_eq!(plus_ones(&s, auron), 1);
    assert!(s.stack.is_empty() && s.pending.is_none());

    let s = rich(
        Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[AURON_VENERATED_GUARDIAN])
            .battlefield(P1, &[ORNITHOPTER])
            .hand(P0, &[MURDER]),
    );
    let auron = bf(&s, P0, &AURON_VENERATED_GUARDIAN);
    let s = attack(&s, P0, &[auron], P1);
    let s = resolve_top(&cast(&s, P0, &MURDER, at(auron), Payment::from_pool()));
    let s = resolve_top(&s);
    assert!(s.stack.is_empty() && s.pending.is_none());
}

/// Brilliant Wings: "Flash. Enchant creature you control. Enchanted creature
/// has flying and hexproof. Whenever a creature you control enters, you may
/// pay {1}. If you do, attach this Aura to that creature."
#[test]
fn brilliant_wings_moves_to_a_creature_that_enters() {
    let s = rich(
        Scenario::new()
            .active_player(P1)
            .battlefield(P0, &[BEAR_CUB])
            .battlefield(P1, &[HILL_GIANT])
            .hand(P0, &[BRILLIANT_WINGS]),
    );
    let s = act(&s, GameAction::pass(P1));
    let giant = bf(&s, P1, &HILL_GIANT);
    assert!(
        try_cast(&s, P0, &BRILLIANT_WINGS, at(giant), Payment::from_pool()).is_err(),
        "enchant creature you control"
    );
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = play(&s, P0, &BRILLIANT_WINGS, at(bear));
    assert!(s.has_keyword(bear, Keyword::Flying));
    assert!(s.has_keyword(bear, Keyword::Hexproof));

    let s = rich(
        Scenario::new()
            .battlefield(P0, &[BEAR_CUB])
            .attached(P0, &BRILLIANT_WINGS, P0, &BEAR_CUB)
            .hand(P0, &[ORNITHOPTER])
            .hand(P1, &[ORNITHOPTER]),
    );
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = play(&s, P0, &ORNITHOPTER, vec![]);
    let thopter = bf(&s, P0, &ORNITHOPTER);
    let asked = resolve_top(&s);
    let declined = pay(&asked, P0, None);
    assert!(declined.has_keyword(bear, Keyword::Hexproof));
    assert!(!declined.has_keyword(thopter, Keyword::Hexproof));
    let paid = pay(&asked, P0, Some(Payment::from_pool()));
    assert!(paid.has_keyword(thopter, Keyword::Hexproof));
    assert!(!paid.has_keyword(bear, Keyword::Hexproof));
    assert!(!paid.has_keyword(bear, Keyword::Flying));
}

/// Brilliant Wings doesn't trigger for an opponent's creature.
#[test]
fn brilliant_wings_ignores_an_opponents_creature() {
    let s = rich(
        Scenario::new()
            .active_player(P1)
            .battlefield(P0, &[BEAR_CUB])
            .attached(P0, &BRILLIANT_WINGS, P0, &BEAR_CUB)
            .hand(P1, &[ORNITHOPTER]),
    );
    let s = play(&s, P1, &ORNITHOPTER, vec![]);
    assert!(s.stack.is_empty() && s.pending.is_none());
}

/// Champions from Beyond: "When this enchantment enters, create X 1/1
/// colorless Hero creature tokens."
#[test]
fn champions_from_beyond_creates_x_heroes() {
    for x in [0, 3] {
        let s = Scenario::new()
            .hand(P0, &[CHAMPIONS_FROM_BEYOND])
            .mana(P0, ManaType::White, 2 + x)
            .build();
        let s = cast_x(
            &s,
            P0,
            &CHAMPIONS_FROM_BEYOND,
            vec![],
            x,
            Payment::from_pool(),
        );
        let s = resolve_stack(&s);
        let heroes = tokens(&s, P0, "Hero");
        assert_eq!(heroes.len(), x as usize);
        assert!(heroes.iter().all(|h| pt(&s, *h) == (1, 1)));
    }
}

/// Champions from Beyond: "Whenever you attack with four or more creatures,
/// scry 2, then draw a card. Whenever you attack with eight or more
/// creatures, those creatures get +4/+4 until end of turn." Those declared,
/// even one no longer attacking, and no other creature.
#[test]
fn champions_from_beyond_light_and_full_party() {
    let position = |n: usize| {
        let s = rich(
            Scenario::new()
                .step(Step::DeclareAttackers)
                .battlefield(P0, &[CHAMPIONS_FROM_BEYOND, HILL_GIANT])
                .battlefield(P0, &vec![BEAR_CUB; n])
                .hand(P0, &[MURDER])
                .unknown_library(P0, 5),
        );
        let bears = s.find_all_on_battlefield(P0, &BEAR_CUB);
        (attack(&s, P0, &bears, P1), bears)
    };
    let (three, _) = position(3);
    assert!(three.stack.is_empty());

    let (four, bears) = position(4);
    assert_eq!(four.stack.len(), 1);
    let hand = four.player(P0).hand.len();
    // It doesn't matter what happens to them afterwards.
    let s = resolve_top(&cast(
        &four,
        P0,
        &MURDER,
        at(bears[0]),
        Payment::from_pool(),
    ));
    let s = keep_all(&resolve_top(&s));
    assert_eq!(s.player(P0).hand.len(), hand, "Murder spent, a card drawn");

    let (eight, bears) = position(8);
    assert_eq!(eight.stack.len(), 2);
    let mut s = eight;
    while !s.stack.is_empty() {
        s = resolve_top(&s);
        if s.pending.is_some() {
            s = keep_all(&s);
        }
    }
    assert!(bears.iter().all(|b| pt(&s, *b) == (6, 6)));
    assert_eq!(pt(&s, bf(&s, P0, &HILL_GIANT)), (3, 3), "it didn't attack");
}

/// Chocobo Knights: "Whenever you attack, creatures you control with
/// counters on them gain double strike until end of turn." Any counters,
/// whether or not the creature attacks.
#[test]
fn chocobo_knights_give_double_strike_to_creatures_with_counters() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[CHOCOBO_KNIGHTS, BEAR_CUB, HILL_GIANT, ORNITHOPTER])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
        .counters(P0, &HILL_GIANT, CounterKind::shield(), 1)
        .counters(P1, &SAVANNAH_LIONS, CounterKind::PlusOnePlusOne, 1)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&attack(&s, P0, &[bear], P1));
    let double = |id| s.has_keyword(id, Keyword::DoubleStrike);
    assert!(double(bear));
    assert!(double(bf(&s, P0, &HILL_GIANT)));
    assert!(!double(bf(&s, P0, &ORNITHOPTER)));
    assert!(!double(bf(&s, P0, &CHOCOBO_KNIGHTS)));
    assert!(!double(bf(&s, P1, &SAVANNAH_LIONS)));
}

/// Cid, Freeflier Pilot: "Equipment and Vehicle spells you cast cost {1}
/// less to cast."
#[test]
fn cid_makes_equipment_and_vehicles_cheaper() {
    let position = |card: OracleId, mana: u32| {
        Scenario::new()
            .battlefield(P0, &[CID_FREEFLIER_PILOT])
            .hand(P0, &[card])
            .mana(P0, ManaType::Colorless, mana)
            .build()
    };
    let castable = |card: OracleId, mana: u32| {
        try_cast(
            &position(card.clone(), mana),
            P0,
            &card,
            vec![],
            Payment::from_pool(),
        )
        .is_ok()
    };
    assert!(castable(SMUGGLERS_COPTER, 1));
    assert!(!castable(SMUGGLERS_COPTER, 0));
    assert!(castable(BONESPLITTER, 0));
    assert!(castable(SOL_RING, 1));
    assert!(!castable(SOL_RING, 0), "neither Equipment nor Vehicle");
}

/// Cid, Freeflier Pilot: "During your turn, Cid has flying." and "{2}, {T}:
/// Return target Equipment or Vehicle card from your graveyard to your hand."
#[test]
fn cid_flies_on_your_turn_and_returns_equipment_or_a_vehicle() {
    let scenario = || {
        Scenario::new()
            .battlefield(P0, &[CID_FREEFLIER_PILOT])
            .graveyard(P0, &[SMUGGLERS_COPTER, BONESPLITTER, SOL_RING])
            .graveyard(P1, &[BONESPLITTER])
    };
    let s = scenario().active_player(P1).build();
    assert!(!s.has_keyword(bf(&s, P0, &CID_FREEFLIER_PILOT), Keyword::Flying));
    let s = rich(scenario());
    let cid = bf(&s, P0, &CID_FREEFLIER_PILOT);
    assert!(s.has_keyword(cid, Keyword::Flying));
    let bring = |player, card: &OracleId| {
        let card = s.find_in_graveyard(player, card).unwrap();
        use_ability(&s, P0, &CID_FREEFLIER_PILOT, "Return target", at(card))
    };
    assert!(bring(P0, &SOL_RING).is_err());
    assert!(bring(P1, &BONESPLITTER).is_err());
    for card in [SMUGGLERS_COPTER, BONESPLITTER] {
        let s = resolve_top(&bring(P0, &card).unwrap());
        assert!(s.find_in_hand(P0, &card).is_some());
        assert!(s.object(cid).unwrap().tapped);
    }
}

/// Cloud's Limit Break: tiered. "Cross-Slash — {0} — Destroy target tapped
/// creature. Blade Beam — {1} — Destroy any number of target tapped
/// creatures with different controllers. Omnislash — {3}{W} — Destroy all
/// tapped creatures."
#[test]
fn clouds_limit_break_tiers() {
    let position = |white: u32, colorless: u32| {
        Scenario::new()
            .battlefield_tapped(P0, &[BEAR_CUB])
            .battlefield_tapped(P1, &[HILL_GIANT, SERRA_ANGEL])
            .battlefield(P1, &[ORNITHOPTER])
            .hand(P0, &[CLOUDS_LIMIT_BREAK])
            .mana(P0, ManaType::White, white)
            .mana(P0, ManaType::Colorless, colorless)
            .build()
    };
    let try_mode = |s: &GameState, mode: usize, targets: Vec<Target>| {
        let card = s.find_in_hand(P0, &CLOUDS_LIMIT_BREAK).unwrap();
        apply(
            s,
            GameAction::cast(P0, card)
                .targets(targets)
                .payment(Payment::from_pool())
                .mode(Some(mode))
                .build(),
            &ApplyFlags::NONE,
        )
    };
    let two = position(1, 1);
    let giant = bf(&two, P1, &HILL_GIANT);
    let angel = bf(&two, P1, &SERRA_ANGEL);
    let bear = bf(&two, P0, &BEAR_CUB);
    let thopter = bf(&two, P1, &ORNITHOPTER);
    // Cross-Slash.
    assert!(try_mode(&two, 0, at(thopter)).is_err(), "untapped");
    let s = resolve_top(&try_mode(&two, 0, at(giant)).unwrap());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
    // Blade Beam: {1} more.
    let pair = vec![Target::Object(bear), Target::Object(giant)];
    assert!(
        try_mode(&two, 1, pair.clone()).is_err(),
        "{{2}}{{W}} in all"
    );
    let three = position(1, 2);
    assert!(
        try_mode(
            &three,
            1,
            vec![Target::Object(angel), Target::Object(giant)]
        )
        .is_err(),
        "the same controller"
    );
    assert!(try_mode(&three, 1, vec![]).is_ok(), "any number: none");
    let s = resolve_top(&try_mode(&three, 1, pair).unwrap());
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
    // Omnislash: {4}{W}{W} in all.
    assert!(try_mode(&position(2, 3), 2, vec![]).is_err());
    let s = resolve_top(&try_mode(&position(2, 4), 2, vec![]).unwrap());
    assert!(s.creatures_controlled_by(P0).is_empty());
    assert_eq!(s.creatures_controlled_by(P1), [thopter]);
}

/// Cyan, Vengeful Samurai: "This spell costs {1} less to cast for each
/// creature card in your graveyard." Generic mana only.
#[test]
fn cyan_costs_less_for_creature_cards_in_your_graveyard() {
    let castable = |graveyard: &[OracleId], colorless: u32| {
        let s = Scenario::new()
            .graveyard(P0, graveyard)
            .graveyard(P1, &[BEAR_CUB])
            .hand(P0, &[CYAN_VENGEFUL_SAMURAI])
            .mana(P0, ManaType::White, 1)
            .mana(P0, ManaType::Colorless, colorless)
            .build();
        try_cast(&s, P0, &CYAN_VENGEFUL_SAMURAI, vec![], Payment::from_pool()).is_ok()
    };
    assert!(!castable(&[], 5) && castable(&[], 6));
    let two = [BEAR_CUB, HILL_GIANT, SHOCK];
    assert!(!castable(&two, 3) && castable(&two, 4));
    assert!(castable(&[BEAR_CUB; 8], 0));
}

/// Cyan, Vengeful Samurai: "Whenever one or more creature cards leave your
/// graveyard, put a +1/+1 counter on Cyan." Once for several at once
/// (the ruling); not for other cards or from another graveyard.
#[test]
fn cyan_grows_when_creature_cards_leave_your_graveyard() {
    let s = rich(
        Scenario::new()
            .battlefield(P0, &[CYAN_VENGEFUL_SAMURAI, TORMODS_CRYPT])
            .graveyard(P0, &[BEAR_CUB, HILL_GIANT, SHOCK])
            .graveyard(P1, &[BEAR_CUB])
            .hand(P0, &[CREMATE])
            .unknown_library(P0, 3),
    );
    let cyan = bf(&s, P0, &CYAN_VENGEFUL_SAMURAI);
    let crypt = |s: &GameState, whose| {
        let crypt = bf(s, P0, &TORMODS_CRYPT);
        let i = ability_index(s, crypt, "Exile");
        let s = activate(
            s,
            P0,
            crypt,
            i,
            vec![Target::Player(whose)],
            Payment::default(),
        );
        resolve_stack(&s.unwrap())
    };
    assert!(s.has_keyword(cyan, Keyword::DoubleStrike));
    assert_eq!(plus_ones(&crypt(&s, P0), cyan), 1);
    assert_eq!(plus_ones(&crypt(&s, P1), cyan), 0);
    let cremate = |card: &OracleId| {
        let card = s.find_in_graveyard(P0, card).unwrap();
        resolve_stack(&cast(&s, P0, &CREMATE, at(card), Payment::from_pool()))
    };
    assert_eq!(plus_ones(&cremate(&BEAR_CUB), cyan), 1);
    assert_eq!(plus_ones(&cremate(&SHOCK), cyan), 0);
}

/// Dancer's Chakrams: job select; "Equipped creature gets +2/+2, has
/// lifelink and "Other commanders you control get +2/+2 and have lifelink,"
/// and is a Performer in addition to its other types. Equip {3}." No other
/// creature is a commander.
#[test]
fn dancers_chakrams_dress_a_hero_then_another_creature() {
    let s = rich(
        Scenario::new()
            .battlefield(P0, &[BEAR_CUB, ISAMARU_HOUND_OF_KONDA])
            .hand(P0, &[DANCERS_CHAKRAMS]),
    );
    let s = resolve_stack(&cast(
        &s,
        P0,
        &DANCERS_CHAKRAMS,
        vec![],
        Payment::from_pool(),
    ));
    let hero = tokens(&s, P0, "Hero")[0];
    assert_eq!(pt(&s, hero), (3, 3));
    assert!(s.has_keyword(hero, Keyword::Lifelink));
    let card = s.characteristics(hero).unwrap();
    assert!(card.has_subtype("Hero") && card.has_subtype("Performer"));
    let bear = bf(&s, P0, &BEAR_CUB);
    let dog = bf(&s, P0, &ISAMARU_HOUND_OF_KONDA);
    assert_eq!((pt(&s, bear), pt(&s, dog)), ((2, 2), (2, 2)));
    let s = use_ability(&s, P0, &DANCERS_CHAKRAMS, "Equip", at(bear)).unwrap();
    let s = resolve_top(&s);
    assert_eq!((pt(&s, bear), pt(&s, hero)), ((4, 4), (1, 1)));
    assert!(s.characteristics(bear).unwrap().has_subtype("Performer"));
    assert!(!s.has_keyword(hero, Keyword::Lifelink));
}

/// Elena, Turk Recruit: "When Elena enters, return target non-Assassin
/// historic card from your graveyard to your hand."
#[test]
fn elena_returns_a_historic_card_that_isnt_an_assassin() {
    let s = rich(
        Scenario::new()
            .hand(P0, &[ELENA_TURK_RECRUIT])
            .graveyard(
                P0,
                &[
                    ELENA_TURK_RECRUIT,
                    ISAMARU_HOUND_OF_KONDA,
                    SOL_RING,
                    HISTORY_OF_BENALIA,
                    BEAR_CUB,
                ],
            )
            .graveyard(P1, &[SOL_RING]),
    );
    let s = play(&s, P0, &ELENA_TURK_RECRUIT, vec![]);
    let target = |player, card: &OracleId| {
        let card = s.find_in_graveyard(player, card).unwrap();
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: at(card),
            },
            &ApplyFlags::NONE,
        )
    };
    assert!(target(P0, &ELENA_TURK_RECRUIT).is_err(), "an Assassin");
    assert!(target(P0, &BEAR_CUB).is_err(), "not historic");
    assert!(target(P1, &SOL_RING).is_err(), "not your graveyard");
    for card in [ISAMARU_HOUND_OF_KONDA, SOL_RING, HISTORY_OF_BENALIA] {
        let s = resolve_top(&target(P0, &card).unwrap());
        assert!(s.find_in_hand(P0, &card).is_some());
    }
}

/// Elena, Turk Recruit: "Whenever you cast a historic spell, put a +1/+1
/// counter on Elena." It resolves before the spell.
#[test]
fn elena_grows_with_your_historic_spells() {
    let s = rich(
        Scenario::new()
            .battlefield(P0, &[ELENA_TURK_RECRUIT])
            .hand(P0, &[SOL_RING, HISTORY_OF_BENALIA, BEAR_CUB])
            .hand(P1, &[ORNITHOPTER]),
    );
    let elena = bf(&s, P0, &ELENA_TURK_RECRUIT);
    for (card, grows) in [(SOL_RING, 1), (HISTORY_OF_BENALIA, 1), (BEAR_CUB, 0)] {
        let cast = cast(&s, P0, &card, vec![], Payment::from_pool());
        assert_eq!(cast.stack.len(), 1 + grows as usize);
        let s = resolve_top(&cast);
        assert_eq!(plus_ones(&s, elena), grows);
    }
}

/// Fated Clash: "Target creature you control and target creature an opponent
/// controls each gain indestructible until end of turn. Then destroy all
/// creatures."
#[test]
fn fated_clash_spares_the_two_targets() {
    let s = rich(
        Scenario::new()
            .battlefield(P0, &[BEAR_CUB, ORNITHOPTER])
            .battlefield(P1, &[HILL_GIANT, SERRA_ANGEL])
            .hand(P0, &[FATED_CLASH]),
    );
    let bear = bf(&s, P0, &BEAR_CUB);
    let giant = bf(&s, P1, &HILL_GIANT);
    let attempt = |targets: &[ObjectId]| {
        let targets = targets.iter().map(|t| Target::Object(*t)).collect();
        try_cast(&s, P0, &FATED_CLASH, targets, Payment::from_pool())
    };
    assert!(attempt(&[bear]).is_err(), "two targets");
    assert!(attempt(&[giant, bear]).is_err(), "yours first");
    let s = resolve_top(&attempt(&[bear, giant]).unwrap());
    assert_eq!(s.creatures_controlled_by(P0), [bear]);
    assert_eq!(s.creatures_controlled_by(P1), [giant]);
}

/// Fated Clash: "You may cast this spell as though it had flash if a
/// creature is attacking and a creature is blocking."
#[test]
fn fated_clash_is_cast_in_combat_once_something_blocks() {
    let s = rich(
        Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[BEAR_CUB, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS])
            .battlefield(P1, &[HILL_GIANT])
            .hand(P0, &[FATED_CLASH]),
    );
    let bear = bf(&s, P0, &BEAR_CUB);
    let giant = bf(&s, P1, &HILL_GIANT);
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let attempt = |s: &GameState| {
        try_cast(
            s,
            P0,
            &FATED_CLASH,
            vec![Target::Object(bear), Target::Object(giant)],
            Payment::tap(&plains),
        )
    };
    let s = attack(&s, P0, &[bear], P1);
    assert!(attempt(&s).is_err(), "nothing is blocking");
    let s = to_declare_blockers(&s);
    let unblocked = act(&s, GameAction::declare_blockers(P1, vec![]).build());
    if unblocked.priority == Some(P0) {
        assert!(attempt(&unblocked).is_err());
    }
    let s = block(&s, P1, giant, bear);
    assert!(attempt(&s).is_ok());
}

/// Gatta and Luzzu: "When Gatta and Luzzu enters, choose target creature you
/// control. If damage would be dealt to that creature this turn, prevent
/// that damage and put that many +1/+1 counters on it."
#[test]
fn gatta_and_luzzu_turn_damage_into_counters() {
    let s = rich(
        Scenario::new()
            .active_player(P1)
            .battlefield(P0, &[BEAR_CUB, ORNITHOPTER])
            .battlefield(P1, &[HILL_GIANT])
            .hand(P0, &[GATTA_AND_LUZZU, LIGHTNING_BOLT])
            .hand(P1, &[SHOCK, LIGHTNING_BOLT, SHOCK])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5),
    );
    let s = act(&s, GameAction::pass(P1));
    let s = play(&s, P0, &GATTA_AND_LUZZU, vec![]);
    let bear = bf(&s, P0, &BEAR_CUB);
    let refused = GameAction::ChooseTargets {
        player: P0,
        targets: at(bf(&s, P1, &HILL_GIANT)),
    };
    assert!(apply(&s, refused, &ApplyFlags::NONE).is_err());
    let s = resolve_top(&choose_targets(&s, P0, at(bear)));
    let s = play(&s, P1, &LIGHTNING_BOLT, at(bear));
    assert_eq!((plus_ones(&s, bear), pt(&s, bear)), (3, (5, 5)));
    assert_eq!(s.object(bear).unwrap().damage, 0);
    // Every time this turn, not only the next, and only that creature.
    let s = play(&s, P1, &SHOCK, at(bear));
    assert_eq!(pt(&s, bear), (7, 7));
    let s = play(&s, P1, &SHOCK, at(bf(&s, P0, &ORNITHOPTER)));
    assert!(s.find_on_battlefield(P0, &ORNITHOPTER).is_none());
    // Not on the next turn.
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::PrecombatMain
    });
    let s = plenty(Scenario::new(), P0).add_to(&s);
    let s = play(&s, P0, &LIGHTNING_BOLT, at(bear));
    assert_eq!(
        (plus_ones(&s, bear), s.object(bear).unwrap().damage),
        (5, 3)
    );
}

/// Gatta and Luzzu, the ruling: damage that can't be prevented is dealt, and
/// that many counters are still put on the creature (rule 615.12).
#[test]
fn gatta_and_luzzu_still_put_counters_for_unpreventable_damage() {
    let s = rich(
        Scenario::new()
            .battlefield(P0, &[HILL_GIANT, LEYLINE_OF_PUNISHMENT])
            .hand(P0, &[GATTA_AND_LUZZU, SHOCK]),
    );
    let giant = bf(&s, P0, &HILL_GIANT);
    let s = play(&s, P0, &GATTA_AND_LUZZU, vec![]);
    let s = resolve_top(&choose_targets(&s, P0, at(giant)));
    let s = play(&s, P0, &SHOCK, at(giant));
    assert_eq!(s.object(giant).unwrap().damage, 2);
    assert_eq!((plus_ones(&s, giant), pt(&s, giant)), (2, (5, 5)));
}

/// General Leo Cristophe: "return up to one target creature card with mana
/// value 3 or less from your graveyard to the battlefield. Then put a +1/+1
/// counter on General Leo Cristophe for each creature you control", the
/// returned one and himself included.
#[test]
fn general_leo_returns_a_creature_and_counts_yours() {
    let s = rich(
        Scenario::new()
            .battlefield(P0, &[ORNITHOPTER])
            .battlefield(P1, &[ORNITHOPTER])
            .hand(P0, &[GENERAL_LEO_CRISTOPHE])
            .hand(P1, &[CREMATE])
            .unknown_library(P1, 3)
            .graveyard(P0, &[BEAR_CUB, HILL_GIANT, SHOCK]),
    );
    let s = play(&s, P0, &GENERAL_LEO_CRISTOPHE, vec![]);
    let leo = bf(&s, P0, &GENERAL_LEO_CRISTOPHE);
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let giant = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    let refused = GameAction::ChooseTargets {
        player: P0,
        targets: at(giant),
    };
    assert!(apply(&s, refused, &ApplyFlags::NONE).is_err(), "it costs 4");
    let returned = choose_targets(&s, P0, at(bear));
    let done = resolve_top(&returned);
    assert!(done.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert_eq!(plus_ones(&done, leo), 3);
    // Up to one: none, and the counters still come.
    let none = resolve_top(&choose_targets(&s, P0, vec![]));
    assert_eq!(plus_ones(&none, leo), 2);
    // The ruling: with its target gone, it doesn't resolve.
    let s = act(&returned, GameAction::pass(P0));
    let s = resolve_stack(&cast(&s, P1, &CREMATE, at(bear), Payment::from_pool()));
    assert_eq!(plus_ones(&s, leo), 0);
}

/// Heidegger, Shinra Executive: "At the beginning of combat on your turn,
/// target creature you control gets +X/+0 until end of turn, where X is the
/// number of Soldiers you control", counted once, as it resolves.
#[test]
fn heidegger_pumps_by_your_soldiers() {
    let s = rich(
        Scenario::new()
            .battlefield(P0, &[HEIDEGGER_SHINRA_EXECUTIVE, HELITROOPER, ORNITHOPTER])
            .battlefield(P1, &[HELITROOPER]),
    );
    let s = advance_until(&s, |s| s.pending.is_some());
    assert_eq!(s.turn.step, Step::BeginningOfCombat);
    let thopter = bf(&s, P0, &ORNITHOPTER);
    let s = resolve_top(&choose_targets(&s, P0, at(thopter)));
    assert_eq!(pt(&s, thopter), (2, 2));
}

/// Heidegger, Shinra Executive: "At the beginning of your end step, create a
/// number of 1/1 white Soldier creature tokens equal to the number of
/// opponents who control more creatures than you."
#[test]
fn heidegger_creates_a_soldier_when_outnumbered() {
    let soldiers = |mine: &[OracleId], theirs: usize| {
        let s = Scenario::new()
            .step(Step::PostcombatMain)
            .battlefield(P0, mine)
            .battlefield(P1, &vec![BEAR_CUB; theirs])
            .build();
        let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
        how_many(&resolve_top(&s), P0, "Soldier")
    };
    let heidegger = [HEIDEGGER_SHINRA_EXECUTIVE];
    assert_eq!(soldiers(&heidegger, 1), 0, "as many isn't more");
    assert_eq!(soldiers(&heidegger, 2), 1);
    assert_eq!(soldiers(&heidegger, 5), 1, "one opponent");
}

/// Helitrooper: "Whenever this creature attacks, another target attacking
/// creature gains flying until end of turn."
#[test]
fn helitrooper_lifts_another_attacker() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[HELITROOPER, BEAR_CUB, HILL_GIANT])
        .build();
    let trooper = bf(&s, P0, &HELITROOPER);
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = attack(&s, P0, &[trooper, bear], P1);
    for id in [trooper, bf(&s, P0, &HILL_GIANT)] {
        let refused = GameAction::ChooseTargets {
            player: P0,
            targets: at(id),
        };
        assert!(apply(&s, refused, &ApplyFlags::NONE).is_err());
    }
    let s = resolve_top(&choose_targets(&s, P0, at(bear)));
    assert!(s.has_keyword(bear, Keyword::Flying));
}

/// Helitrooper: "Equip abilities you activate that target this creature cost
/// {2} less to activate." Generic mana only.
#[test]
fn helitrooper_is_cheaper_to_equip() {
    let equips = |equipment: OracleId, to: &OracleId, mana: u32| {
        let s = Scenario::new()
            .battlefield(P0, &[HELITROOPER, BEAR_CUB, equipment.clone()])
            .mana(P0, ManaType::Colorless, mana)
            .build();
        use_ability(&s, P0, &equipment, "Equip", at(bf(&s, P0, to))).is_ok()
    };
    assert!(equips(DANCERS_CHAKRAMS, &HELITROOPER, 1));
    assert!(!equips(DANCERS_CHAKRAMS, &HELITROOPER, 0));
    assert!(!equips(DANCERS_CHAKRAMS, &BEAR_CUB, 2));
    assert!(equips(BONESPLITTER, &HELITROOPER, 0));
}

/// Hildibrand Manderville: "Creature tokens you control get +1/+1." and
/// Gentleman's Rise: "Create a 2/2 black Zombie creature token", an instant
/// Adventure, after which he's cast from exile.
#[test]
fn hildibrand_goes_on_an_adventure_and_leads_the_tokens() {
    let s = rich(
        Scenario::new()
            .active_player(P1)
            .hand(
                P0,
                &[HILDIBRAND_MANDERVILLE_GENTLEMANS_RISE, RAISE_THE_ALARM],
            )
            .battlefield(P0, &[BEAR_CUB])
            .unknown_library(P0, 3)
            .unknown_library(P1, 3),
    );
    let s = act(&s, GameAction::pass(P1));
    let card = s
        .find_in_hand(P0, &HILDIBRAND_MANDERVILLE_GENTLEMANS_RISE)
        .unwrap();
    let s = cast_adventure(&s, P0, card, vec![], Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    let zombie = tokens(&s, P0, "Zombie")[0];
    assert_eq!(pt(&s, zombie), (2, 2));
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::PrecombatMain
    });
    let s = plenty(Scenario::new(), P0).add_to(&s);
    let card = exiled(&s, &HILDIBRAND_MANDERVILLE_GENTLEMANS_RISE);
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    assert_eq!(pt(&s, zombie), (3, 3));
    assert_eq!(pt(&s, bf(&s, P0, &BEAR_CUB)), (2, 2), "not a token");
    let hildibrand = bf(&s, P0, &HILDIBRAND_MANDERVILLE_GENTLEMANS_RISE);
    assert_eq!(pt(&s, hildibrand), (2, 2));
}

/// Hildibrand Manderville: "When Hildibrand Manderville dies, you may cast it
/// from your graveyard as an Adventure until the end of your next turn." Not
/// as the creature, and not after that turn.
#[test]
fn hildibrand_dies_and_rises_as_an_adventure() {
    let s = rich(
        Scenario::new()
            .battlefield(P0, &[HILDIBRAND_MANDERVILLE_GENTLEMANS_RISE])
            .hand(P0, &[MURDER])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5),
    );
    let hildibrand = bf(&s, P0, &HILDIBRAND_MANDERVILLE_GENTLEMANS_RISE);
    let s = resolve_stack(&cast(&s, P0, &MURDER, at(hildibrand), Payment::from_pool()));
    let in_graveyard = |s: &GameState| {
        s.find_in_graveyard(P0, &HILDIBRAND_MANDERVILLE_GENTLEMANS_RISE)
            .unwrap()
    };
    let card = in_graveyard(&s);
    assert!(cast_from(&s, P0, card, vec![], Payment::from_pool()).is_err());
    let raised = cast_adventure(&s, P0, card, vec![], Payment::from_pool()).unwrap();
    let raised = resolve_top(&raised);
    assert_eq!(how_many(&raised, P0, "Zombie"), 1);
    // Then it's on an adventure: the creature may be cast from exile.
    let card = exiled(&raised, &HILDIBRAND_MANDERVILLE_GENTLEMANS_RISE);
    assert!(cast_from(&raised, P0, card, vec![], Payment::from_pool()).is_ok());

    let main_of = |s: &GameState, turn: u32| {
        let s = advance_until(s, |s| {
            s.turn.number == turn && s.turn.step == Step::PrecombatMain && s.priority.is_some()
        });
        plenty(Scenario::new(), P0).add_to(&s)
    };
    let next = main_of(&s, 3);
    assert!(queries::can_cast_as_adventure(&next, in_graveyard(&next)));
    let after = main_of(&next, 5);
    assert!(!queries::can_cast_as_adventure(
        &after,
        in_graveyard(&after)
    ));
}

/// Judgment of Alexander: "Prevent all damage that would be dealt to you
/// this turn by sources your opponents control. Whenever damage from a
/// creature is prevented this way, each commander creature you control deals
/// damage equal to its power to that creature." No creature is a commander,
/// so that ability does nothing.
#[test]
fn judgment_of_alexander_prevents_your_opponents_damage() {
    let s = rich(
        Scenario::new()
            .active_player(P1)
            .step(Step::DeclareAttackers)
            .battlefield(P1, &[HILL_GIANT, BEAR_CUB])
            .battlefield(P0, &[ISAMARU_HOUND_OF_KONDA])
            .hand(P0, &[JUDGMENT_OF_ALEXANDER, SHOCK])
            .hand(P1, &[SHOCK, LIGHTNING_BOLT]),
    );
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = attack(&s, P1, &[giant, bf(&s, P1, &BEAR_CUB)], P0);
    let s = act(&s, GameAction::pass(P1));
    let s = play(&s, P0, &JUDGMENT_OF_ALEXANDER, vec![]);
    // A spell isn't a creature: prevented, with no trigger.
    let s = play(&s, P1, &SHOCK, vec![Target::Player(P0)]);
    assert_eq!(s.player(P0).life, 20);
    assert!(s.stack.is_empty());
    // Your own source's damage isn't prevented, nor damage to a creature.
    let s = play(
        &s,
        P1,
        &LIGHTNING_BOLT,
        at(bf(&s, P0, &ISAMARU_HOUND_OF_KONDA)),
    );
    assert!(s.creatures_controlled_by(P0).is_empty());
    let s = act(&s, GameAction::pass(P1));
    let s = play(&s, P0, &SHOCK, vec![Target::Player(P0)]);
    assert_eq!(s.player(P0).life, 18);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    });
    assert_eq!(s.player(P0).life, 18);
    assert_eq!(s.stack.len(), 2, "one trigger for each creature");
    let s = resolve_stack(&s);
    assert_eq!(s.object(giant).unwrap().damage, 0);
}

/// Lord Jyscal Guado: "At the beginning of each end step, if you put a
/// counter on a creature this turn, investigate."
#[test]
fn lord_jyscal_investigates_after_you_put_a_counter() {
    let clues = |active: PlayerId, by: Option<PlayerId>| {
        let s = rich(
            Scenario::new()
                .active_player(active)
                .step(Step::PostcombatMain)
                .battlefield(P0, &[LORD_JYSCAL_GUADO])
                .battlefield(P1, &[BEAR_CUB])
                .hand(P0, &[BATTLEGROWTH])
                .hand(P1, &[BATTLEGROWTH])
                .unknown_library(P0, 3)
                .unknown_library(P1, 3),
        );
        let bear = bf(&s, P1, &BEAR_CUB);
        let s = match by {
            Some(p) => {
                let s = if p == active {
                    s
                } else {
                    act(&s, GameAction::pass(active))
                };
                play(&s, p, &BATTLEGROWTH, at(bear))
            }
            None => s,
        };
        let s = advance_until(&s, |s| s.turn.step == Step::End);
        how_many(&resolve_stack(&s), P0, "Clue")
    };
    assert_eq!(clues(P0, Some(P0)), 1, "even on an opponent's creature");
    assert_eq!(clues(P1, Some(P0)), 1, "each end step");
    assert_eq!(clues(P0, Some(P1)), 0, "an opponent put it");
    assert_eq!(clues(P0, None), 0);
}

/// Protection Magic: "Put a shield counter on each of up to three target
/// creatures."
#[test]
fn protection_magic_shields_up_to_three_creatures() {
    let s = rich(
        Scenario::new()
            .battlefield(P0, &[BEAR_CUB, HILL_GIANT, ORNITHOPTER])
            .battlefield(P1, &[SERRA_ANGEL])
            .hand(P0, &[PROTECTION_MAGIC, LIGHTNING_BOLT, MURDER]),
    );
    let bear = bf(&s, P0, &BEAR_CUB);
    let giant = bf(&s, P0, &HILL_GIANT);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let attempt = |targets: &[ObjectId]| {
        let targets = targets.iter().map(|t| Target::Object(*t)).collect();
        try_cast(&s, P0, &PROTECTION_MAGIC, targets, Payment::from_pool())
    };
    assert!(attempt(&[]).is_ok());
    assert!(attempt(&[bear, giant, angel, bf(&s, P0, &ORNITHOPTER)]).is_err());
    let s = resolve_top(&attempt(&[bear, giant, angel]).unwrap());
    let shields = |s: &GameState, id| s.object(id).unwrap().counter(&CounterKind::shield());
    assert!([bear, giant, angel].iter().all(|id| shields(&s, *id) == 1));
    let s = play(&s, P0, &LIGHTNING_BOLT, at(bear));
    assert_eq!((shields(&s, bear), s.object(bear).unwrap().damage), (0, 0));
    let s = play(&s, P0, &MURDER, at(giant));
    assert_eq!(shields(&s, giant), 0);
}

/// Rinoa, Angel Wing: "At the beginning of combat on your turn, creatures
/// you control with flying get +1/+1 and gain vigilance until end of turn."
#[test]
fn rinoa_pumps_your_flyers() {
    let s = Scenario::new()
        .battlefield(P0, &[RINOA_ANGEL_WING, STORM_CROW, BEAR_CUB])
        .battlefield(P1, &[STORM_CROW])
        .build();
    let s = resolve_top(&advance_until(&s, |s| !s.stack.is_empty()));
    let crow = bf(&s, P0, &STORM_CROW);
    assert_eq!(pt(&s, crow), (2, 3));
    assert!(s.has_keyword(crow, Keyword::Vigilance));
    let bear = bf(&s, P0, &BEAR_CUB);
    assert_eq!(pt(&s, bear), (2, 2));
    assert!(!s.has_keyword(bear, Keyword::Vigilance));
    assert_eq!(pt(&s, bf(&s, P1, &STORM_CROW)), (1, 2));
}

/// Rinoa, Angel Wing: "Whenever one or more attacking creatures you control
/// die, you may return one of them to the battlefield tapped under its
/// owner's control with a flying counter on it. Do this only once each
/// turn." Declining isn't doing it; a creature that wasn't attacking and a
/// token aren't offered.
#[test]
fn rinoa_returns_one_attacker_each_turn() {
    let s = rich(
        Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(
                P0,
                &[RINOA_ANGEL_WING, BEAR_CUB, STORM_CROW, SAVANNAH_LIONS],
            )
            .battlefield(P0, &[HILL_GIANT])
            .permanent(
                P0,
                CardDefinition::creature_token("Bear", &[], &["Bear"], 2, 2),
            )
            .hand(P0, &[SHOCK, SHOCK, MURDER, LIGHTNING_BOLT]),
    );
    let bear = bf(&s, P0, &BEAR_CUB);
    let giant = bf(&s, P0, &HILL_GIANT);
    let lions = bf(&s, P0, &SAVANNAH_LIONS);
    let token = tokens(&s, P0, "Bear")[0];
    let s = attack(&s, P0, &[bear, giant, token], P1);
    // Not attacking: nothing.
    let s = play(&s, P0, &SHOCK, at(lions));
    assert!(s.stack.is_empty());
    // A token dies: it triggers, with no card to return.
    let s = resolve_top(&play(&s, P0, &SHOCK, at(token)));
    assert!(s.stack.is_empty() && s.pending.is_none());
    // Declined: it triggers again.
    let s = resolve_top(&play(&s, P0, &MURDER, at(giant)));
    assert_eq!(offered(&s).len(), 1);
    let s = choose(&s, P0, vec![]);
    let s = resolve_top(&play(&s, P0, &LIGHTNING_BOLT, at(bear)));
    let s = choose(&s, P0, offered(&s));
    let back = bf(&s, P0, &BEAR_CUB);
    let object = s.object(back).unwrap();
    assert!(object.tapped);
    assert_eq!(object.counter(&CounterKind::Named("flying".into())), 1);
    assert!(s.has_keyword(back, Keyword::Flying));
    let attacking = s.objects_matching(&ObjectFilter::creature().attacking(), P0, None);
    assert!(attacking.is_empty());
}

/// Rinoa, Angel Wing: attacking, she's among the creatures that died at the
/// same time (the ruling); only one is returned, and only once each turn; it
/// returns under its owner's control.
#[test]
fn rinoa_sees_herself_die_and_returns_one_to_its_owner() {
    let s = rich(
        Scenario::new()
            .battlefield(P0, &[RINOA_ANGEL_WING, ORNITHOPTER, MEMNITE])
            .battlefield(P1, &[BEAR_CUB])
            .hand(P0, &[ACT_OF_TREASON, DAY_OF_JUDGMENT])
            .hand(P0, &[MURDER, MURDER, MURDER]),
    );
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = play(&s, P0, &ACT_OF_TREASON, at(bear));
    let s = to_declare_attackers(&s);
    let s = plenty(Scenario::new(), P0).add_to(&s);
    let rinoa = bf(&s, P0, &RINOA_ANGEL_WING);
    let memnite = bf(&s, P0, &MEMNITE);
    let s = attack(&s, P0, &[bear, rinoa, memnite], P1);
    // The stolen creature returns to its owner.
    let s = resolve_top(&play(&s, P0, &MURDER, at(bear)));
    let s = choose(&s, P0, offered(&s));
    let back = bf(&s, P1, &BEAR_CUB);
    assert!(s.object(back).unwrap().tapped);
    assert!(s.has_keyword(back, Keyword::Flying));
    // Done for this turn.
    let s = play(&s, P0, &MURDER, at(memnite));
    assert!(s.stack.is_empty() && s.pending.is_none());

    // All of them at once, Rinoa included.
    let wipe = CardDefinition::instant(OracleId::new("test-wipe"), "Test Wipe", "{0}").spell(
        vec![],
        Effect::Destroy(Objects::Matching(ObjectFilter::creature())),
    );
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[RINOA_ANGEL_WING, BEAR_CUB, MEMNITE])
        .card_in_hand(P0, wipe)
        .build();
    let rinoa = bf(&s, P0, &RINOA_ANGEL_WING);
    let s = attack(&s, P0, &[rinoa, bf(&s, P0, &BEAR_CUB)], P1);
    let wipe = s.find_in_hand_named(P0, "Test Wipe").unwrap();
    let s = resolve_top(&cast_from(&s, P0, wipe, vec![], Payment::default()).unwrap());
    assert_eq!(s.stack.len(), 1, "once for both");
    let s = resolve_top(&s);
    let rinoa = s.find_in_graveyard(P0, &RINOA_ANGEL_WING).unwrap();
    let mut both = vec![rinoa, s.find_in_graveyard(P0, &BEAR_CUB).unwrap()];
    let mut candidates = offered(&s);
    both.sort();
    candidates.sort();
    assert_eq!(candidates, both, "not the Memnite, which didn't attack");
    let two = GameAction::ChooseObjects {
        player: P0,
        objects: both,
    };
    assert!(apply(&s, two, &ApplyFlags::NONE).is_err(), "one of them");
    let s = choose(&s, P0, vec![rinoa]);
    assert!(s.find_on_battlefield(P0, &RINOA_ANGEL_WING).is_some());
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
}

/// SOLDIER Military Program: "At the beginning of combat on your turn, choose
/// one. If you control a commander, you may choose both instead. Create a
/// 1/1 white Soldier creature token. Put a +1/+1 counter on each of up to two
/// Soldiers you control." With no commander, only one.
#[test]
fn soldier_military_program_chooses_one() {
    let s = Scenario::new()
        .battlefield(P0, &[SOLDIER_MILITARY_PROGRAM, BEAR_CUB, HELITROOPER])
        .battlefield(P0, &[HEIDEGGER_SHINRA_EXECUTIVE, HELITROOPER])
        .battlefield(P1, &[HELITROOPER])
        .step(Step::PrecombatMain)
        .build();
    let s = advance_until(&s, |s| s.pending.is_some());
    // Heidegger's own trigger asks for its target too.
    let mut s = s;
    let mut made = None;
    while s.pending.is_some() {
        s = match &s.pending {
            Some(Decision::TriggerMode { available, .. }) => {
                assert_eq!(available.len(), 2);
                made = Some(option(&s, P0, 0));
                option(&s, P0, 1)
            }
            _ => choose_targets(&s, P0, at(bf(&s, P0, &BEAR_CUB))),
        };
    }
    let resolve = |mut s: GameState| {
        while s.pending.is_some() || !s.stack.is_empty() {
            s = match &s.pending {
                Some(Decision::TriggerTargets { .. }) => {
                    choose_targets(&s, P0, at(bf(&s, P0, &BEAR_CUB)))
                }
                Some(Decision::EffectChoice { .. }) => return s,
                Some(other) => panic!("only one mode: {other:?}"),
                None => resolve_top(&s),
            };
        }
        s
    };
    let made = resolve(made.expect("the mode is asked"));
    assert_eq!(how_many(&made, P0, "Soldier"), 1);
    let s = resolve(s);
    let soldiers = offered(&s);
    assert_eq!(soldiers.len(), 3, "your Soldiers");
    let three = GameAction::ChooseObjects {
        player: P0,
        objects: soldiers.clone(),
    };
    assert!(apply(&s, three, &ApplyFlags::NONE).is_err(), "up to two");
    let none = choose(&s, P0, vec![]);
    assert!(soldiers.iter().all(|id| plus_ones(&none, *id) == 0));
    let two = choose(&s, P0, soldiers[..2].to_vec());
    let counters: Vec<u32> = soldiers.iter().map(|id| plus_ones(&two, *id)).collect();
    assert_eq!(counters, [1, 1, 0]);
    assert_eq!(how_many(&two, P0, "Soldier"), 0);
}

/// Search for Dagger: "Whenever your commander enters or attacks": no
/// creature is a commander, legendary or not.
#[test]
fn search_for_dagger_waits_for_a_commander() {
    let s = rich(
        Scenario::new()
            .battlefield(P0, &[SEARCH_FOR_DAGGER, ELENA_TURK_RECRUIT])
            .hand(P0, &[ISAMARU_HOUND_OF_KONDA])
            .library(P0, &[ISAMARU_HOUND_OF_KONDA; 7]),
    );
    let s = resolve_stack(&play(&s, P0, &ISAMARU_HOUND_OF_KONDA, vec![]));
    assert!(s.pending.is_none());
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[bf(&s, P0, &ELENA_TURK_RECRUIT)], P1);
    assert!(s.stack.is_empty());
}

/// `card` on P0's battlefield with `lore` counters, at the start of P0's main
/// phase: the next chapter has triggered.
fn next_chapter(scenario: Scenario, saga: &OracleId, lore: u32) -> GameState {
    // It starts with its first lore counter.
    let s = scenario
        .turn(3)
        .step(Step::Draw)
        .battlefield(P0, std::slice::from_ref(saga))
        .counters(P0, saga, CounterKind::lore(), lore - 1)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = advance_until(&s, |s| {
        s.turn.step == Step::PrecombatMain && (!s.stack.is_empty() || s.pending.is_some())
    });
    let id = bf(&s, P0, saga);
    let counters = s.object(id).unwrap().counter(&CounterKind::lore());
    assert_eq!(counters, lore + 1);
    plenty(plenty(Scenario::new(), P0), P1).add_to(&s)
}

/// Summon: Good King Mog XII: "I — Create two 1/2 white Moogle creature
/// tokens with lifelink." Flying, lifelink.
#[test]
fn good_king_mog_brings_two_moogles() {
    let s = rich(Scenario::new().hand(P0, &[SUMMON_GOOD_KING_MOG_XII]));
    let s = resolve_stack(&play(&s, P0, &SUMMON_GOOD_KING_MOG_XII, vec![]));
    let moogles = tokens(&s, P0, "Moogle");
    assert_eq!(moogles.len(), 2);
    assert_eq!(pt(&s, moogles[0]), (1, 2));
    assert!(s.has_keyword(moogles[0], Keyword::Lifelink));
    let mog = bf(&s, P0, &SUMMON_GOOD_KING_MOG_XII);
    assert_eq!(pt(&s, mog), (4, 4));
    assert!(s.has_keyword(mog, Keyword::Flying) && s.has_keyword(mog, Keyword::Lifelink));
}

/// Summon: Good King Mog XII: "II, III — Whenever you cast a noncreature
/// spell this turn, create a token that's a copy of a non-Saga token you
/// control." Every one of them, before the spell resolves; not a Saga token,
/// an opponent's or a card.
#[test]
fn good_king_mog_copies_a_token_for_each_noncreature_spell() {
    let mut saga = CardDefinition::saga(OracleId::new("test-saga"), "Test Saga", "").with_ability(
        Ability::chapter(&[1, 2, 3, 4, 5, 6, 7], vec![], Effect::draw(1)).with_text("Draw a card."),
    );
    saga.is_token = true;
    for lore in [1, 2] {
        let s = next_chapter(
            Scenario::new()
                .permanent(P0, CardDefinition::artifact_token("Relic", &["Relic"]))
                .permanent(
                    P0,
                    CardDefinition::creature_token("Bear", &[], &["Bear"], 2, 2),
                )
                .permanent(
                    P1,
                    CardDefinition::creature_token("Wolf", &[], &["Wolf"], 2, 2),
                )
                .permanent(P0, saga.clone())
                .battlefield(P0, &[BEAR_CUB])
                .hand(P0, &[SHOCK, SOL_RING, ORNITHOPTER]),
            &SUMMON_GOOD_KING_MOG_XII,
            lore,
        );
        let s = resolve_stack(&s);
        let s = cast(
            &s,
            P0,
            &SHOCK,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        );
        assert_eq!(s.stack.len(), 2);
        let s = resolve_top(&s);
        let bear = tokens(&s, P0, "Bear")[0];
        let relic = tokens(&s, P0, "Relic")[0];
        let mut candidates = offered(&s);
        candidates.sort();
        let mut expected = vec![bear, relic];
        expected.sort();
        assert_eq!(candidates, expected);
        let s = choose(&s, P0, vec![relic]);
        assert_eq!(how_many(&s, P0, "Relic"), 2);
        assert_eq!(s.stack.len(), 1, "the spell is still to resolve");
        let s = resolve_top(&s);
        // Again for the next, not for a creature spell.
        let s = resolve_top(&cast(&s, P0, &SOL_RING, vec![], Payment::from_pool()));
        let s = resolve_top(&choose(&s, P0, vec![bear]));
        assert_eq!(how_many(&s, P0, "Bear"), 2);
        let s = cast(&s, P0, &ORNITHOPTER, vec![], Payment::from_pool());
        assert_eq!(s.stack.len(), 1);
    }
}

/// Summon: Good King Mog XII: with no token to copy, nothing; and the effect
/// is for that turn only.
#[test]
fn good_king_mog_copies_nothing_without_a_token_or_on_another_turn() {
    let s = next_chapter(
        Scenario::new().active_player(P0).hand(P0, &[SHOCK, SHOCK]),
        &SUMMON_GOOD_KING_MOG_XII,
        1,
    );
    let s = resolve_stack(&s);
    let permanents = s.permanents_controlled_by(P0).len();
    let s = resolve_stack(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.permanents_controlled_by(P0).len(), permanents);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.priority == Some(P0) && s.turn.step == Step::Upkeep
    });
    let s = plenty(Scenario::new(), P0).add_to(&s);
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 1);
}

/// Summon: Good King Mog XII: "IV — Put two +1/+1 counters on each other
/// Moogle you control."
#[test]
fn good_king_mog_ends_with_counters_on_the_other_moogles() {
    let s = next_chapter(
        Scenario::new()
            .battlefield(P0, &[SUMMON_CHOCO_MOG, BEAR_CUB])
            .battlefield(P1, &[SUMMON_CHOCO_MOG]),
        &SUMMON_GOOD_KING_MOG_XII,
        3,
    );
    let counted = |s: &GameState, player, card: &OracleId| plus_ones(s, bf(s, player, card));
    // Choco/Mog's own chapter is on the stack too.
    let s = resolve_stack(&s);
    assert_eq!(counted(&s, P0, &SUMMON_CHOCO_MOG), 2);
    assert_eq!(counted(&s, P0, &BEAR_CUB), 0);
    assert_eq!(counted(&s, P1, &SUMMON_CHOCO_MOG), 0);
    let mog = s.find_in_graveyard(P0, &SUMMON_GOOD_KING_MOG_XII);
    assert!(mog.is_some(), "sacrificed after IV");
}

/// Summon: Ixion: "I — Exile target creature an opponent controls until this
/// Saga leaves the battlefield." Gone before it resolves, nothing is exiled.
#[test]
fn ixion_exiles_a_creature_until_it_leaves() {
    let s = rich(
        Scenario::new()
            .battlefield(P0, &[ORNITHOPTER])
            .battlefield(P1, &[HILL_GIANT])
            .hand(P0, &[SUMMON_IXION, MURDER]),
    );
    let s = play(&s, P0, &SUMMON_IXION, vec![]);
    let ixion = bf(&s, P0, &SUMMON_IXION);
    assert!(s.has_keyword(ixion, Keyword::FirstStrike));
    let refused = GameAction::ChooseTargets {
        player: P0,
        targets: at(bf(&s, P0, &ORNITHOPTER)),
    };
    assert!(apply(&s, refused, &ApplyFlags::NONE).is_err());
    let s = choose_targets(&s, P0, at(bf(&s, P1, &HILL_GIANT)));
    let murder = |s: &GameState| cast(s, P0, &MURDER, at(ixion), Payment::from_pool());
    let early = resolve_stack(&murder(&s));
    assert!(early.find_on_battlefield(P1, &HILL_GIANT).is_some());
    let s = resolve_top(&s);
    assert!(s.creatures_controlled_by(P1).is_empty());
    let s = resolve_stack(&murder(&s));
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
}

/// Summon: Ixion: "II, III — Put a +1/+1 counter on each of up to two target
/// creatures you control. You gain 2 life." Without targets the life is still
/// gained; with every target gone, it isn't (the ruling).
#[test]
fn ixion_strengthens_up_to_two_creatures() {
    for lore in [1, 2] {
        let s = next_chapter(
            Scenario::new()
                .battlefield(P0, &[BEAR_CUB, HILL_GIANT])
                .battlefield(P1, &[ORNITHOPTER])
                .hand(P0, &[MURDER]),
            &SUMMON_IXION,
            lore,
        );
        let bear = bf(&s, P0, &BEAR_CUB);
        let giant = bf(&s, P0, &HILL_GIANT);
        let refused = GameAction::ChooseTargets {
            player: P0,
            targets: at(bf(&s, P1, &ORNITHOPTER)),
        };
        assert!(apply(&s, refused, &ApplyFlags::NONE).is_err());
        let both = choose_targets(&s, P0, vec![Target::Object(bear), Target::Object(giant)]);
        let done = resolve_top(&both);
        assert_eq!((plus_ones(&done, bear), plus_ones(&done, giant)), (1, 1));
        assert_eq!(done.player(P0).life, 22);
        let none = resolve_top(&choose_targets(&s, P0, vec![]));
        assert_eq!(none.player(P0).life, 22);
        let one = choose_targets(&s, P0, at(bear));
        let one = plenty(Scenario::new(), P0).add_to(&one);
        let gone = resolve_stack(&cast(&one, P0, &MURDER, at(bear), Payment::from_pool()));
        assert_eq!(gone.player(P0).life, 20);
    }
}

/// Summon: Yojimbo: "I — Exile target artifact, enchantment, or tapped
/// creature an opponent controls."
#[test]
fn yojimbo_exiles_an_artifact_an_enchantment_or_a_tapped_creature() {
    let s = rich(
        Scenario::new()
            .battlefield(P0, &[SOL_RING])
            .battlefield(P1, &[SOL_RING, GLORIOUS_ANTHEM, BEAR_CUB, FOREST])
            .battlefield_tapped(P1, &[HILL_GIANT])
            .hand(P0, &[SUMMON_YOJIMBO]),
    );
    let s = play(&s, P0, &SUMMON_YOJIMBO, vec![]);
    let yojimbo = bf(&s, P0, &SUMMON_YOJIMBO);
    assert!(s.has_keyword(yojimbo, Keyword::Vigilance));
    let target = |player, card: &OracleId| {
        let action = GameAction::ChooseTargets {
            player: P0,
            targets: at(bf(&s, player, card)),
        };
        apply(&s, action, &ApplyFlags::NONE)
    };
    assert!(target(P1, &BEAR_CUB).is_err(), "untapped");
    assert!(target(P1, &FOREST).is_err());
    assert!(target(P0, &SOL_RING).is_err(), "yours");
    for card in [SOL_RING, GLORIOUS_ANTHEM, HILL_GIANT] {
        let s = resolve_top(&target(P1, &card).unwrap());
        assert!(s.find_on_battlefield(P1, &card).is_none());
        assert_eq!(exiled_owned_by(&s, P1).len(), 1);
    }
}

/// Summon: Yojimbo: "II, III — Until your next turn, creatures can't attack
/// you unless their controller pays {2} for each of those creatures." Your
/// planeswalkers can still be attacked for free.
#[test]
fn yojimbo_charges_attackers_until_your_next_turn() {
    let s = next_chapter(
        Scenario::new()
            .battlefield(P0, &[AJANI_GOLDMANE])
            .battlefield(P1, &[BEAR_CUB, HILL_GIANT, PLAINS, PLAINS]),
        &SUMMON_YOJIMBO,
        2,
    );
    let s = resolve_stack(&s);
    let their_attack = |s: &GameState| {
        advance_until(s, |s| {
            s.turn.active_player == P1
                && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
        })
    };
    let declare = |s: &GameState, attacks: &[(ObjectId, AttackTarget)], payment: Payment| {
        let attacks = attacks
            .iter()
            .map(|(attacker, target)| AttackDeclaration {
                attacker: *attacker,
                target: *target,
            })
            .collect();
        let action = GameAction::declare_attackers(P1, attacks).payment(payment);
        apply(s, action.build(), &ApplyFlags::NONE)
    };
    let s = their_attack(&s);
    let you = AttackTarget::Player(P0);
    let ajani = AttackTarget::Planeswalker(bf(&s, P0, &AJANI_GOLDMANE));
    let bear = bf(&s, P1, &BEAR_CUB);
    let giant = bf(&s, P1, &HILL_GIANT);
    let plains = s.find_all_on_battlefield(P1, &PLAINS);
    assert!(declare(&s, &[(bear, you)], Payment::default()).is_err());
    assert!(declare(&s, &[(bear, ajani)], Payment::default()).is_ok());
    assert!(declare(&s, &[(bear, you), (giant, ajani)], Payment::tap(&plains)).is_ok());
    let both = [(bear, you), (giant, you)];
    assert!(declare(&s, &both, Payment::tap(&plains)).is_err());
    // Chapter IV on your next turn; the turn after, attacking is free.
    let s = declare(&s, &[], Payment::default()).unwrap();
    let s = their_attack(&advance_until(&s, |s| s.turn.active_player == P0));
    assert!(declare(&s, &both, Payment::default()).is_ok());
}

/// Summon: Yojimbo: "IV — Create X Treasure tokens, where X is the number of
/// opponents who control a creature with power 4 or greater."
#[test]
fn yojimbo_is_paid_for_an_opponents_big_creature() {
    let treasures = |theirs: &[OracleId]| {
        let s = next_chapter(
            Scenario::new()
                .battlefield(P0, &[SERRA_ANGEL])
                .battlefield(P1, theirs),
            &SUMMON_YOJIMBO,
            3,
        );
        let s = resolve_stack(&s);
        assert!(s.find_in_graveyard(P0, &SUMMON_YOJIMBO).is_some());
        how_many(&s, P0, "Treasure")
    };
    assert_eq!(treasures(&[HILL_GIANT]), 0);
    assert_eq!(treasures(&[SERRA_ANGEL]), 1);
    assert_eq!(treasures(&[SERRA_ANGEL, SERRA_ANGEL]), 1, "one opponent");
}

/// Summoner's Sending: "At the beginning of your end step, you may exile
/// target creature card from a graveyard. If you do, create a 1/1 white
/// Spirit creature token with flying. Put a +1/+1 counter on it if the exiled
/// card's mana value is 4 or greater." An {X} in its cost is 0 (the ruling).
#[test]
fn summoners_sending_makes_a_spirit_of_a_creature_card() {
    let s = Scenario::new()
        .step(Step::PostcombatMain)
        .battlefield(P0, &[SUMMONERS_SENDING])
        .graveyard(P0, &[BEAR_CUB, SHOCK, HANGARBACK_WALKER])
        .graveyard(P1, &[HILL_GIANT])
        .build();
    let s = advance_until(&s, |s| s.pending.is_some());
    assert_eq!(s.turn.step, Step::End);
    let target = |player, card: &OracleId| {
        let action = GameAction::ChooseTargets {
            player: P0,
            targets: at(s.find_in_graveyard(player, card).unwrap()),
        };
        apply(&s, action, &ApplyFlags::NONE).map(|s| resolve_top(&s))
    };
    assert!(target(P0, &SHOCK).is_err());
    for (player, card, size) in [
        (P0, BEAR_CUB, 1),
        (P0, HANGARBACK_WALKER, 1),
        (P1, HILL_GIANT, 2),
    ] {
        let asked = target(player, &card).unwrap();
        let declined = option(&asked, P0, 0);
        assert_eq!(how_many(&declined, P0, "Spirit"), 0);
        assert!(declined.find_in_graveyard(player, &card).is_some());
        let s = option(&asked, P0, 1);
        assert!(s.find_in_graveyard(player, &card).is_none());
        let spirit = tokens(&s, P0, "Spirit")[0];
        assert_eq!(pt(&s, spirit), (size, size));
        assert!(s.has_keyword(spirit, Keyword::Flying));
    }
}

/// Tataru Taru: "When Tataru Taru enters, you draw a card and target opponent
/// may draw a card. Whenever an opponent draws a card, if it isn't that
/// player's turn, create a tapped Treasure token. This ability triggers only
/// once each turn."
#[test]
fn tataru_taru_shares_a_card_for_a_treasure() {
    let s = rich(
        Scenario::new()
            .hand(P0, &[TATARU_TARU])
            .hand(P1, &[ANCESTRAL_RECALL])
            .unknown_library(P0, 10)
            .unknown_library(P1, 10),
    );
    let s = play(&s, P0, &TATARU_TARU, vec![]);
    let s = match &s.pending {
        Some(Decision::TriggerTargets { .. }) => choose_targets(&s, P0, vec![Target::Player(P1)]),
        _ => s,
    };
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 1);
    let declined = option(&s, P1, 0);
    assert_eq!(declined.player(P1).hand.len(), 1);
    assert!(declined.stack.is_empty());
    let s = option(&s, P1, 1);
    assert_eq!(s.player(P1).hand.len(), 2);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let treasure = tokens(&s, P0, "Treasure")[0];
    assert!(s.object(treasure).unwrap().tapped);
    // Once each turn.
    let recall = |s: &GameState| {
        cast(
            s,
            P1,
            &ANCESTRAL_RECALL,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
    };
    let s = resolve_stack(&recall(&act(&s, GameAction::pass(P0))));
    assert_eq!(how_many(&s, P0, "Treasure"), 1);
    // Not on their own turn, their draw step included.
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::PrecombatMain
    });
    assert_eq!(how_many(&s, P0, "Treasure"), 1);
}

/// Tataru Taru: an opponent who draws several cards at once, on your turn,
/// makes one Treasure; your own draws make none.
#[test]
fn tataru_taru_triggers_once_for_several_cards() {
    let drawn_by = |player| {
        let s = rich(
            Scenario::new()
                .battlefield(P0, &[TATARU_TARU])
                .hand(P0, &[ANCESTRAL_RECALL])
                .unknown_library(P0, 5)
                .unknown_library(P1, 5),
        );
        let s = cast(
            &s,
            P0,
            &ANCESTRAL_RECALL,
            vec![Target::Player(player)],
            Payment::from_pool(),
        );
        how_many(&resolve_stack(&s), P0, "Treasure")
    };
    assert_eq!(drawn_by(P1), 1);
    assert_eq!(drawn_by(P0), 0);
}

/// Thancred Waters: "When Thancred Waters enters, another target legendary
/// permanent you control gains indestructible for as long as you control
/// Thancred Waters."
#[test]
fn thancred_guards_another_legendary_permanent() {
    let position = || {
        let s = rich(
            Scenario::new()
                .active_player(P1)
                .battlefield(P0, &[ELENA_TURK_RECRUIT, BEAR_CUB])
                .battlefield(P1, &[ISAMARU_HOUND_OF_KONDA])
                .hand(P0, &[THANCRED_WATERS])
                .hand(P1, &[UNSUMMON]),
        );
        // Elena's trigger (a historic spell) resolves first.
        resolve_stack(&play(
            &act(&s, GameAction::pass(P1)),
            P0,
            &THANCRED_WATERS,
            vec![],
        ))
    };
    let s = position();
    let elena = bf(&s, P0, &ELENA_TURK_RECRUIT);
    let thancred = bf(&s, P0, &THANCRED_WATERS);
    let dog = bf(&s, P1, &ISAMARU_HOUND_OF_KONDA);
    for id in [thancred, dog, bf(&s, P0, &BEAR_CUB)] {
        let refused = GameAction::ChooseTargets {
            player: P0,
            targets: at(id),
        };
        assert!(apply(&s, refused, &ApplyFlags::NONE).is_err());
    }
    let s = choose_targets(&s, P0, at(elena));
    let unsummon = |s: &GameState| cast(s, P1, &UNSUMMON, at(thancred), Payment::from_pool());
    // Gone before it resolves: not at all (the ruling).
    let early = resolve_top(&unsummon(&s));
    let early = resolve_top(&early);
    assert!(!early.has_keyword(elena, Keyword::Indestructible));
    let s = resolve_top(&s);
    assert!(s.has_keyword(elena, Keyword::Indestructible));
    let s = resolve_top(&unsummon(&s));
    assert!(!s.has_keyword(elena, Keyword::Indestructible));
}

/// Thancred Waters: "Whenever you cast a noncreature spell, Thancred Waters
/// gains indestructible until end of turn", before the spell resolves.
#[test]
fn thancred_is_indestructible_after_a_noncreature_spell() {
    let s = rich(
        Scenario::new()
            .battlefield(P0, &[THANCRED_WATERS])
            .hand(P0, &[DAY_OF_JUDGMENT, ORNITHOPTER]),
    );
    let thancred = bf(&s, P0, &THANCRED_WATERS);
    let creature = cast(&s, P0, &ORNITHOPTER, vec![], Payment::from_pool());
    assert_eq!(creature.stack.len(), 1);
    let s = cast(&s, P0, &DAY_OF_JUDGMENT, vec![], Payment::from_pool());
    let s = resolve_stack(&s);
    assert_eq!(s.creatures_controlled_by(P0), [thancred]);
}

/// The Destined White Mage: "{W}, {T}: Another target creature you control
/// gains lifelink until end of turn."
#[test]
fn the_destined_white_mage_shares_lifelink() {
    let s = rich(
        Scenario::new()
            .battlefield(P0, &[THE_DESTINED_WHITE_MAGE, BEAR_CUB])
            .battlefield(P1, &[HILL_GIANT]),
    );
    let mage = bf(&s, P0, &THE_DESTINED_WHITE_MAGE);
    let bear = bf(&s, P0, &BEAR_CUB);
    let give = |id| {
        use_ability(
            &s,
            P0,
            &THE_DESTINED_WHITE_MAGE,
            "Another target creature",
            at(id),
        )
    };
    assert!(give(mage).is_err());
    assert!(give(bf(&s, P1, &HILL_GIANT)).is_err());
    let s = resolve_top(&give(bear).unwrap());
    assert!(s.has_keyword(bear, Keyword::Lifelink));
    assert!(s.has_keyword(mage, Keyword::Lifelink));
}

/// The Destined White Mage: "Whenever you gain life, put a +1/+1 counter on
/// target creature you control. If you have a full party, put three +1/+1
/// counters on that creature instead": a Cleric, a Rogue, a Warrior and a
/// Wizard, judged as it resolves.
#[test]
fn the_destined_white_mage_counters_and_a_full_party() {
    let counters = |others: &[OracleId], respond: bool| {
        let s = rich(
            Scenario::new()
                .battlefield(P0, &[THE_DESTINED_WHITE_MAGE, BEAR_CUB])
                .battlefield(P0, others)
                .hand(P0, &[ANGELS_MERCY, MURDER]),
        );
        let bear = bf(&s, P0, &BEAR_CUB);
        let s = play(&s, P0, &ANGELS_MERCY, vec![]);
        let s = choose_targets(&s, P0, at(bear));
        assert_eq!(s.stack.len(), 1, "once for 7 life");
        let s = if respond {
            let wizard = at(bf(&s, P0, &FUGITIVE_WIZARD));
            resolve_top(&cast(&s, P0, &MURDER, wizard, Payment::from_pool()))
        } else {
            s
        };
        plus_ones(&resolve_top(&s), bear)
    };
    let party = [FUGITIVE_WIZARD, CENTAUR_COURSER, MERFOLK_SPY];
    assert_eq!(counters(&[], false), 1);
    assert_eq!(counters(&party[..2], false), 1);
    assert_eq!(counters(&party, false), 3);
    assert_eq!(counters(&party, true), 1, "the Wizard died in response");
}

/// Ultimate Magic: Holy: "Permanents you control gain indestructible until
/// end of turn. If this spell was cast from exile, prevent all damage that
/// would be dealt to you this turn." From hand, only the first part.
#[test]
fn ultimate_magic_holy_from_hand() {
    let s = rich(
        Scenario::new()
            .battlefield(P0, &[BEAR_CUB, SOL_RING, PLAINS])
            .battlefield(P1, &[ORNITHOPTER])
            .hand(P0, &[ULTIMATE_MAGIC_HOLY, SHOCK]),
    );
    let s = play(&s, P0, &ULTIMATE_MAGIC_HOLY, vec![]);
    for card in [BEAR_CUB, SOL_RING, PLAINS] {
        assert!(s.has_keyword(bf(&s, P0, &card), Keyword::Indestructible));
    }
    let theirs = bf(&s, P1, &ORNITHOPTER);
    assert!(!s.has_keyword(theirs, Keyword::Indestructible));
    let s = play(&s, P0, &SHOCK, vec![Target::Player(P0)]);
    assert_eq!(s.player(P0).life, 18);
}

/// Ultimate Magic: Holy: "Foretell {2}{W}": cast from exile, it also prevents
/// all damage that would be dealt to you this turn, whoever deals it.
#[test]
fn ultimate_magic_holy_foretold_prevents_damage_to_you() {
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS; 3])
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[ULTIMATE_MAGIC_HOLY])
        .hand(P1, &[SHOCK, SHOCK])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let foretell = GameAction::Foretell {
        player: P0,
        card: s.find_in_hand(P0, &ULTIMATE_MAGIC_HOLY).unwrap(),
        payment: Payment::tap(&plains[..2]),
    };
    let s = act(&s, foretell);
    let card = exiled(&s, &ULTIMATE_MAGIC_HOLY);
    let foretold = |lands: &[ObjectId]| Payment {
        alternative: Some(AlternativeCost::Foretell),
        ..Payment::tap(lands)
    };
    // An instant: castable on the next player's turn, their upkeep say.
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.priority == Some(P0) && s.turn.step == Step::Upkeep
    });
    let s = plenty(Scenario::new(), P1).add_to(&s);
    let one_land = foretold(&plains[2..]);
    assert!(
        cast_from(&s, P0, card, vec![], one_land).is_err(),
        "{{2}}{{W}}"
    );
    let s = Scenario::new().mana(P0, ManaType::White, 3).add_to(&s);
    let paid = Payment {
        alternative: Some(AlternativeCost::Foretell),
        ..Payment::from_pool()
    };
    let s = resolve_top(&cast_from(&s, P0, card, vec![], paid).unwrap());
    let bear = bf(&s, P0, &BEAR_CUB);
    assert!(s.has_keyword(bear, Keyword::Indestructible));
    let s = resolve_top(&cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 20);
    let s = resolve_top(&cast(&s, P1, &SHOCK, at(bear), Payment::from_pool()));
    assert_eq!(s.object(bear).unwrap().damage, 2, "only damage to you");
}

/// Warrior's Resolve: "Creatures you control have training."
#[test]
fn warriors_resolve_gives_training() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(
            P0,
            &[WARRIORS_RESOLVE, SAVANNAH_LIONS, BEAR_CUB, HILL_GIANT],
        )
        .build();
    let lions = bf(&s, P0, &SAVANNAH_LIONS);
    let bear = bf(&s, P0, &BEAR_CUB);
    let giant = bf(&s, P0, &HILL_GIANT);
    let alone = attack(&s, P0, &[lions, bear], P1);
    assert!(alone.stack.is_empty(), "both have power 2");
    let s = resolve_stack(&attack(&s, P0, &[lions, bear, giant], P1));
    let counters = [lions, bear, giant].map(|id| plus_ones(&s, id));
    assert_eq!(counters, [1, 1, 0]);
}

/// Warrior's Resolve: "At the beginning of your end step, if you control a
/// creature with a +1/+1 counter on it that attacked this turn, draw a card."
/// The counter needn't have been there as it attacked (the ruling).
#[test]
fn warriors_resolve_draws_for_a_countered_attacker() {
    let drawn = |attacks: bool, counter_on: Option<OracleId>| {
        let s = rich(
            Scenario::new()
                .step(Step::DeclareAttackers)
                .battlefield(P0, &[WARRIORS_RESOLVE, BEAR_CUB, ORNITHOPTER])
                .hand(P0, &[BATTLEGROWTH])
                .unknown_library(P0, 3),
        );
        let bear = bf(&s, P0, &BEAR_CUB);
        let attackers: &[ObjectId] = if attacks { &[bear] } else { &[] };
        let s = attack(&s, P0, attackers, P1);
        let s = match counter_on {
            Some(card) => {
                let s = if s.priority.is_some() {
                    s
                } else {
                    advance_until(&s, |s| s.priority == Some(P0))
                };
                let s = plenty(Scenario::new(), P0).add_to(&s);
                play(&s, P0, &BATTLEGROWTH, at(bf(&s, P0, &card)))
            }
            None => s,
        };
        let library = s.player(P0).library.len();
        let s = resolve_stack(&advance_until(&s, |s| s.turn.step == Step::End));
        library - s.player(P0).library.len()
    };
    assert_eq!(drawn(true, Some(BEAR_CUB)), 1);
    assert_eq!(drawn(true, None), 0);
    assert_eq!(drawn(true, Some(ORNITHOPTER)), 0, "it didn't attack");
    assert_eq!(drawn(false, Some(BEAR_CUB)), 0);
}

/// Alisaie Leveilleur: first strike; "The second spell you cast each turn
/// costs {2} less to cast", neither the first nor the third.
#[test]
fn alisaie_makes_only_the_second_spell_cheaper() {
    let s = Scenario::new()
        .battlefield(P0, &[ALISAIE_LEVEILLEUR])
        .hand(P0, &[MIND_STONE, MIND_STONE, MIND_STONE])
        .build();
    assert!(s.has_keyword(bf(&s, P0, &ALISAIE_LEVEILLEUR), Keyword::FirstStrike));
    let stone = |s: &GameState, mana: u32| {
        let s = Scenario::new()
            .mana(P0, ManaType::Colorless, mana)
            .add_to(s);
        try_cast(&s, P0, &MIND_STONE, vec![], Payment::from_pool()).map(|s| resolve_top(&s))
    };
    assert!(stone(&s, 1).is_err(), "the first");
    let s = stone(&s, 2).unwrap();
    let s = stone(&s, 0).unwrap();
    assert!(stone(&s, 1).is_err(), "the third");
}

/// Alisaie Leveilleur: "Partner with Alphinaud Leveilleur".
#[test]
fn alisaie_brings_alphinaud() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[ALISAIE_LEVEILLEUR])
        .library(P0, &[PLAINS, ALPHINAUD_LEVEILLEUR])
        .build();
    let s = play(&s, P0, &ALISAIE_LEVEILLEUR, vec![]);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P0)]));
    let s = option(&s, P0, 1);
    let brother = find_in_library(&s, P0, &ALPHINAUD_LEVEILLEUR).unwrap();
    let s = choose(&s, P0, vec![brother]);
    assert!(s.find_in_hand(P0, &ALPHINAUD_LEVEILLEUR).is_some());
}

/// Hildibrand Manderville: "you may cast it from *your* graveyard": one that
/// died under your control but went to its owner's graveyard can be cast by
/// neither player.
#[test]
fn hildibrand_stolen_dies_to_another_graveyard() {
    let s = rich(
        Scenario::new()
            .battlefield(P1, &[HILDIBRAND_MANDERVILLE_GENTLEMANS_RISE])
            .hand(P0, &[ACT_OF_TREASON, MURDER])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5),
    );
    let hildibrand = bf(&s, P1, &HILDIBRAND_MANDERVILLE_GENTLEMANS_RISE);
    let s = play(&s, P0, &ACT_OF_TREASON, at(hildibrand));
    let s = resolve_stack(&play(&s, P0, &MURDER, at(hildibrand)));
    let card = s
        .find_in_graveyard(P1, &HILDIBRAND_MANDERVILLE_GENTLEMANS_RISE)
        .unwrap();
    assert!(cast_adventure(&s, P0, card, vec![], Payment::from_pool()).is_err());
    let s = act(&s, GameAction::pass(P0));
    assert!(cast_adventure(&s, P1, card, vec![], Payment::from_pool()).is_err());
}

/// Cyan, Vengeful Samurai: what leaves is a creature card, even if the
/// permanent it becomes isn't a creature (The Warring Triad); a noncreature
/// card never counts.
#[test]
fn cyan_counts_a_creature_card_that_enters_as_a_noncreature() {
    let raise = CardDefinition::instant(OracleId::new("test-raise"), "Test Raise", "{0}").spell(
        vec![TargetSpec::object(ObjectFilter::card_in_graveyard())],
        Effect::put_onto_battlefield(Objects::Target(0)),
    );
    let s = Scenario::new()
        .battlefield(P0, &[CYAN_VENGEFUL_SAMURAI])
        .graveyard(P0, &[THE_WARRING_TRIAD, SOL_RING])
        .card_in_hand(P0, raise)
        .build();
    let cyan = bf(&s, P0, &CYAN_VENGEFUL_SAMURAI);
    let raise = s.find_in_hand_named(P0, "Test Raise").unwrap();
    for (card, counters) in [(THE_WARRING_TRIAD, 1), (SOL_RING, 0)] {
        let target = at(s.find_in_graveyard(P0, &card).unwrap());
        let s = resolve_stack(&cast_from(&s, P0, raise, target, Payment::default()).unwrap());
        assert!(!s.is_creature(bf(&s, P0, &card)));
        assert_eq!(plus_ones(&s, cyan), counters);
    }
}

/// Gatta and Luzzu: the effect lasts for the turn without them.
#[test]
fn gatta_and_luzzu_protect_after_they_are_gone() {
    let s = rich(
        Scenario::new()
            .battlefield(P0, &[BEAR_CUB])
            .hand(P0, &[GATTA_AND_LUZZU, MURDER, SHOCK]),
    );
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = play(&s, P0, &GATTA_AND_LUZZU, vec![]);
    let s = resolve_top(&choose_targets(&s, P0, at(bear)));
    let s = play(&s, P0, &MURDER, at(bf(&s, P0, &GATTA_AND_LUZZU)));
    let s = play(&s, P0, &SHOCK, at(bear));
    assert_eq!(pt(&s, bear), (4, 4));
}

/// Lord Jyscal Guado: the creature that got the counter may have died since;
/// a creature that entered with a counter you put on it counts too (rule
/// 122.6).
#[test]
fn lord_jyscal_remembers_a_dead_creature() {
    let s = rich(
        Scenario::new()
            .step(Step::PostcombatMain)
            .battlefield(P0, &[LORD_JYSCAL_GUADO, BEAR_CUB])
            .hand(P0, &[BATTLEGROWTH, MURDER])
            .unknown_library(P0, 3),
    );
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = play(&s, P0, &BATTLEGROWTH, at(bear));
    let s = play(&s, P0, &MURDER, at(bear));
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert_eq!(how_many(&resolve_stack(&s), P0, "Clue"), 1);

    let s = Scenario::new()
        .step(Step::PostcombatMain)
        .battlefield(P0, &[LORD_JYSCAL_GUADO, TROMELL_SEYMOURS_BUTLER])
        .hand(P0, &[MEMNITE])
        .build();
    let s = play(&s, P0, &MEMNITE, vec![]);
    assert_eq!(plus_ones(&s, bf(&s, P0, &MEMNITE)), 1);
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert_eq!(how_many(&resolve_stack(&s), P0, "Clue"), 1);
}

/// Judgment of Alexander, were every creature a commander: "Whenever damage
/// from a creature is prevented this way, each commander creature you control
/// deals damage equal to its power to that creature."
#[test]
fn judgment_of_alexander_strikes_back_with_commanders() {
    let s = plenty(
        Scenario::new()
            .active_player(P1)
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[BEAR_CUB, HILL_GIANT])
            .battlefield(P1, &[SERRA_ANGEL])
            .card_in_hand(P0, with_commanders(&JUDGMENT_OF_ALEXANDER)),
        P0,
    )
    .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = act(&attack(&s, P1, &[angel], P0), GameAction::pass(P1));
    let card = s.find_in_hand_named(P0, "Judgment of Alexander").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && !s.stack.is_empty()
    });
    assert_eq!((s.player(P0).life, s.stack.len()), (20, 1));
    let s = resolve_stack(&s);
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some(), "2 and 3");
}

/// SOLDIER Military Program, were every permanent a commander: "you may
/// choose both instead", or only one.
#[test]
fn soldier_military_program_with_a_commander_chooses_one_or_both() {
    let s = Scenario::new()
        .permanent(P0, with_commanders(&SOLDIER_MILITARY_PROGRAM))
        .battlefield(P0, &[HELITROOPER])
        .build();
    let s = advance_until(&s, |s| s.pending.is_some());
    let trooper = bf(&s, P0, &HELITROOPER);
    let first = option(&s, P0, 0);
    assert!(first.pending.is_some(), "the other as well?");
    let both = resolve_top(&option(&first, P0, 1));
    // The Soldier just created may be chosen too.
    assert_eq!(offered(&both).len(), 2);
    let both = choose(&both, P0, offered(&both));
    assert_eq!(plus_ones(&both, trooper), 1);
    let token = tokens(&both, P0, "Soldier")[0];
    assert_eq!(pt(&both, token), (2, 2));
}

/// Dancer's Chakrams, were every permanent a commander: "Other commanders you
/// control get +2/+2 and have lifelink": not the equipped creature again,
/// nor an opponent's.
#[test]
fn dancers_chakrams_with_commanders() {
    let s = rich(
        Scenario::new()
            .permanent(P0, with_commanders(&DANCERS_CHAKRAMS))
            .battlefield(P0, &[BEAR_CUB, HILL_GIANT])
            .battlefield(P1, &[SERRA_ANGEL]),
    );
    let (bear, giant) = (bf(&s, P0, &BEAR_CUB), bf(&s, P0, &HILL_GIANT));
    let chakrams = s
        .permanents_controlled_by(P0)
        .into_iter()
        .find(|id| s.object(*id).unwrap().card.name == "Dancer's Chakrams")
        .unwrap();
    let i = ability_index(&s, chakrams, "Equip");
    let s = activate(&s, P0, chakrams, i, at(bear), Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    assert_eq!((pt(&s, bear), pt(&s, giant)), ((4, 4), (5, 5)));
    assert!(s.has_keyword(giant, Keyword::Lifelink));
    assert_eq!(pt(&s, bf(&s, P1, &SERRA_ANGEL)), (4, 4));
}

/// Search for Dagger, were every permanent a commander: "Whenever your
/// commander enters or attacks, look at the top six cards of your library.
/// You may reveal a legendary creature card from among them and put it into
/// your hand." A commander of yours, whoever controls it.
#[test]
fn search_for_dagger_with_a_commander() {
    let s = rich(
        Scenario::new()
            .step(Step::DeclareAttackers)
            .permanent(P0, with_commanders(&SEARCH_FOR_DAGGER))
            .battlefield(P0, &[BEAR_CUB])
            .library(
                P0,
                &[
                    HILL_GIANT,
                    ISAMARU_HOUND_OF_KONDA,
                    THE_WARRING_TRIAD,
                    SOL_RING,
                    FOREST,
                    FOREST,
                    CYAN_VENGEFUL_SAMURAI,
                ],
            ),
    );
    let s = attack(&s, P0, &[bf(&s, P0, &BEAR_CUB)], P1);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let card = |id: &OracleId| find_in_library(&s, P0, id).unwrap();
    let refuse = |objects| {
        let action = GameAction::ChooseObjects {
            player: P0,
            objects,
        };
        assert!(apply(&s, action, &ApplyFlags::NONE).is_err());
    };
    refuse(vec![card(&HILL_GIANT)]);
    refuse(vec![card(&CYAN_VENGEFUL_SAMURAI)]);
    refuse(vec![
        card(&ISAMARU_HOUND_OF_KONDA),
        card(&THE_WARRING_TRIAD),
    ]);
    let s = choose(&s, P0, vec![card(&THE_WARRING_TRIAD)]);
    assert!(s.find_in_hand(P0, &THE_WARRING_TRIAD).is_some());
    let library = &s.player(P0).library;
    assert_eq!(library.len(), 6);
    assert_eq!(library.first(), Some(&card(&CYAN_VENGEFUL_SAMURAI)));
}

/// Ultimate Magic: Holy: a copy of a foretold one wasn't cast from exile
/// (rule 707.10).
#[test]
fn ultimate_magic_holy_copied_prevents_nothing() {
    let s = rich(
        Scenario::new()
            .hand(P0, &[ULTIMATE_MAGIC_HOLY])
            .hand(P1, &[TWINCAST, SHOCK])
            .hand(P0, &[SHOCK])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5),
    );
    let s = act(
        &s,
        GameAction::Foretell {
            player: P0,
            card: s.find_in_hand(P0, &ULTIMATE_MAGIC_HOLY).unwrap(),
            payment: Payment::from_pool(),
        },
    );
    let s = advance_until(&s, |s| s.turn.number == 3 && s.turn.step == Step::Upkeep);
    let s = plenty(plenty(Scenario::new(), P0), P1).add_to(&s);
    let foretold = Payment {
        alternative: Some(AlternativeCost::Foretell),
        ..Payment::from_pool()
    };
    let card = exiled(&s, &ULTIMATE_MAGIC_HOLY);
    let s = cast_from(&s, P0, card, vec![], foretold).unwrap();
    let s = act(&s, GameAction::pass(P0));
    let s = cast(&s, P1, &TWINCAST, at(spell_at(&s, 0)), Payment::from_pool());
    let s = resolve_stack(&s);
    let you = vec![Target::Player(P1)];
    let s = play(&s, P0, &SHOCK, you);
    assert_eq!(s.player(P1).life, 18, "the copy was not cast from exile");
    let s = act(&s, GameAction::pass(P0));
    let s = play(&s, P1, &SHOCK, vec![Target::Player(P0)]);
    assert_eq!(s.player(P0).life, 20);
}

/// Summon: Yojimbo, the ruling: a creature that attacks each combat if able
/// needn't when that costs mana (rule 508.1d).
#[test]
fn yojimbo_forces_nobody_to_pay_for_an_attack() {
    let s = next_chapter(
        Scenario::new().battlefield(P1, &[JUGGERNAUT, PLAINS, PLAINS]),
        &SUMMON_YOJIMBO,
        2,
    );
    let theirs = |s: &GameState| {
        advance_until(s, |s| {
            s.turn.active_player == P1
                && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
        })
    };
    let nobody = |s: &GameState| {
        let none = GameAction::declare_attackers(P1, vec![]).build();
        apply(s, none, &ApplyFlags::NONE)
    };
    let s = nobody(&theirs(&resolve_stack(&s))).expect("it would cost {2}");
    let s = advance_until(&s, |s| s.turn.active_player == P0);
    assert!(nobody(&theirs(&s)).is_err(), "free again");
}

// ----- Coin of Fate ------------------------------------------------------------

/// "When this artifact enters, surveil 1."
#[test]
fn coin_of_fate_surveils() {
    let s = rich(
        Scenario::new()
            .hand(P0, &[COIN_OF_FATE])
            .library(P0, &[FOREST, ISLAND]),
    );
    let s = resolve_stack(&play(&s, P0, &COIN_OF_FATE, vec![]));
    assert_eq!(s.pending.as_ref().unwrap().player(), P0);
    let forest = s.player(P0).library[0];
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
}

/// "An opponent chooses one of the exiled cards. You put that card on the
/// bottom of your library and return the other to the battlefield tapped. You
/// become the monarch." The Coin itself is never one of them, though it goes
/// to exile too with Rest in Peace.
#[test]
fn coin_of_fate_returns_the_card_the_opponent_leaves() {
    for peace in [false, true] {
        let mut b = Scenario::new()
            .battlefield(P0, &[COIN_OF_FATE])
            .graveyard(P0, &[GRIZZLY_BEARS, BEAR_CUB, SHOCK])
            .library(P0, &[FOREST, ISLAND]);
        if peace {
            b = b.battlefield(P1, &[REST_IN_PEACE]);
        }
        let s = rich(b);
        let coin = s.find_on_battlefield(P0, &COIN_OF_FATE).unwrap();
        let [bears, cub, shock] =
            [GRIZZLY_BEARS, BEAR_CUB, SHOCK].map(|c| s.find_in_graveyard(P0, &c).unwrap());
        let i = ability_index(&s, coin, "Exile two creature cards");
        let paying = |cards: [ObjectId; 2]| {
            let payment = Payment {
                additional: cards.map(AdditionalCost::Exile).to_vec(),
                ..Payment::from_pool()
            };
            activate(&s, P0, coin, i, vec![], payment)
        };
        assert!(paying([bears, shock]).is_err(), "two creature cards");
        let s = resolve_top(&paying([bears, cub]).unwrap());
        assert_eq!(s.pending.as_ref().unwrap().player(), P1);
        let mut choices = offered(&s);
        choices.sort();
        let (bears, cub) = (exiled(&s, &GRIZZLY_BEARS), exiled(&s, &BEAR_CUB));
        let mut both = vec![bears, cub];
        both.sort();
        assert_eq!(choices, both);
        let s = choose(&s, P1, vec![bears]);
        let last = *s.player(P0).library.last().unwrap();
        assert_eq!(s.object(last).unwrap().card.oracle_id, Some(GRIZZLY_BEARS));
        let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
        assert!(s.object(cub).unwrap().tapped);
        assert!(s.find_on_battlefield(P0, &COIN_OF_FATE).is_none());
        assert_eq!(s.monarch, Some(P0));
    }
}
