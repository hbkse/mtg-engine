//! Behaviour tests for the green Murders at Karlov Manor (MKM) cards: each
//! test casts, activates, triggers or attacks with the card and checks the
//! result against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Airtight Alibi: "When this Aura enters, untap enchanted creature. It
/// gains hexproof until end of turn. If it's suspected, it's no longer
/// suspected." and "Enchanted creature gets +2/+2 and can't become
/// suspected."
#[test]
fn airtight_alibi_clears_a_suspect_and_keeps_it_clear() {
    let suspect = |id: &str| {
        CardDefinition::instant(OracleId::new(id), id, "{0}").spell(
            vec![TargetSpec::creature()],
            Effect::suspect(Objects::Target(0)),
        )
    };
    let s = Scenario::new()
        .battlefield_tapped(P0, &[BEAR_CUB])
        .hand(P0, &[AIRTIGHT_ALIBI])
        .card_in_hand(P0, suspect("suspect-a"))
        .card_in_hand(P0, suspect("suspect-b"))
        .mana(P0, ManaType::Green, 3)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let on_bear = vec![Target::Object(bear)];
    let s = resolve_top(&cast(
        &s,
        P0,
        &OracleId::new("suspect-a"),
        on_bear.clone(),
        Payment::from_pool(),
    ));
    assert!(s.object(bear).unwrap().suspected);
    let s = resolve_top(&cast(
        &s,
        P0,
        &AIRTIGHT_ALIBI,
        on_bear.clone(),
        Payment::from_pool(),
    ));
    // The enters trigger.
    let s = resolve_top(&s);
    let o = s.object(bear).unwrap();
    assert!(!o.tapped);
    assert!(!o.suspected);
    assert!(s.has_keyword(bear, Keyword::Hexproof));
    let c = s.characteristics(bear).unwrap();
    assert_eq!((c.power, c.toughness), (Some(4), Some(4)));
    let s = resolve_top(&cast(
        &s,
        P0,
        &OracleId::new("suspect-b"),
        on_bear,
        Payment::from_pool(),
    ));
    assert!(!s.object(bear).unwrap().suspected);
}

/// Axebane Ferox: "Ward—Collect evidence 4."
#[test]
fn axebane_ferox_wards_with_collect_evidence() {
    let s = Scenario::new()
        .battlefield(P0, &[AXEBANE_FEROX])
        .hand(P1, &[SHOCK])
        .graveyard(P1, &[MURDER, SHOCK])
        .mana(P1, ManaType::Red, 1)
        .active_player(P1)
        .build();
    let ferox = s.find_on_battlefield(P0, &AXEBANE_FEROX).unwrap();
    let s = resolve_top(&cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Object(ferox)],
        Payment::from_pool(),
    ));
    let declined = pay(&s, P1, None);
    assert!(declined.stack.is_empty(), "Shock is countered");
    let evidence = s.player(P1).graveyard.clone();
    let paid = resolve_top(&pay(
        &s,
        P1,
        Some(Payment {
            additional: vec![AdditionalCost::CollectEvidence(evidence)],
            ..Payment::default()
        }),
    ));
    assert_eq!(paid.object(ferox).unwrap().damage, 2);
}

/// Bite Down on Crime: "you may collect evidence 6. This spell costs {2}
/// less to cast if evidence was collected. ... Target creature you control
/// gets +2/+0 until end of turn. It deals damage equal to its power to
/// target creature you don't control."
#[test]
fn bite_down_on_crime_costs_less_with_evidence() {
    let s = Scenario::new()
        .hand(P0, &[BITE_DOWN_ON_CRIME])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[FORENSIC_RESEARCHER])
        .graveyard(P0, &[MURDER, MURDER])
        .mana(P0, ManaType::Green, 2)
        .build();
    let bite = s.find_in_hand(P0, &BITE_DOWN_ON_CRIME).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &FORENSIC_RESEARCHER).unwrap();
    let targets = vec![Target::Object(bear), Target::Object(theirs)];
    assert!(
        apply(
            &s,
            GameAction::cast(P0, bite)
                .targets(targets.clone())
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
        .is_err(),
        "{{3}}{{G}} without evidence"
    );
    let evidence = s.player(P0).graveyard.clone();
    let s = act(
        &s,
        GameAction::cast(P0, bite)
            .targets(targets)
            .payment(Payment {
                additional: vec![
                    AdditionalCost::OptionalCost,
                    AdditionalCost::CollectEvidence(evidence),
                ],
                ..Payment::from_pool()
            })
            .build(),
    );
    assert_eq!(s.player(P0).mana_pool.total(), 0);
    let s = resolve_top(&s);
    assert_eq!(s.power(bear), Some(4));
    assert!(s.find_on_battlefield(P1, &FORENSIC_RESEARCHER).is_none());
}

/// A Killer Among Us, cast with a Goblin and a Human token (not summoning
/// sick) and a Bear already out; P0 secretly chooses `ty`.
fn killer_among_us_chosen(ty: &str) -> GameState {
    let token = |id| mtg_engine::cards::token(id).unwrap();
    let s = Scenario::new()
        .hand(P0, &[A_KILLER_AMONG_US])
        .permanent(P0, token(&mtg_engine::cards::token_ids::GOBLIN_1_1_RED))
        .permanent(P0, token(&mtg_engine::cards::token_ids::HUMAN_1_1_WHITE))
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 5)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &A_KILLER_AMONG_US,
        vec![],
        Payment::from_pool(),
    )));
    assert!(matches!(
        &s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::CreatureTypeAmong { secretly: true, .. },
            ..
        })
    ));
    name(&s, P0, ty)
}

/// A Killer Among Us: "When this enchantment enters, create a 1/1 white
/// Human creature token, a 1/1 blue Merfolk creature token, and a 1/1 red
/// Goblin creature token. Then secretly choose Human, Merfolk, or Goblin."
/// The opponent's view doesn't show the choice.
#[test]
fn a_killer_among_us_makes_three_tokens_and_chooses_secretly() {
    let s = killer_among_us_chosen("Merfolk");
    for (name, color) in [
        ("Human Token", Color::White),
        ("Merfolk Token", Color::Blue),
        ("Goblin Token", Color::Red),
    ] {
        let made: Vec<_> = s
            .permanents()
            .filter(|o| o.card.is_token && o.card.name == name)
            .collect();
        assert!(!made.is_empty(), "{name}");
        let id = made.last().unwrap().id;
        assert_eq!((s.power(id), s.toughness(id)), (Some(1), Some(1)));
        assert_eq!(s.characteristics(id).unwrap().colors, vec![color]);
    }
    let killer = s.find_on_battlefield(P0, &A_KILLER_AMONG_US).unwrap();
    assert_eq!(
        s.object(killer).unwrap().chosen_creature_type.as_deref(),
        Some("Merfolk")
    );
    assert_eq!(
        s.view_for(P1).object(killer).unwrap().chosen_creature_type,
        None
    );
}

/// A Killer Among Us: "Sacrifice this enchantment, Reveal the creature type
/// you chose: If target attacking creature token is the chosen type, put
/// three +1/+1 counters on it and it gains deathtouch until end of turn."
/// The Goblin token (chosen) gets them; the Human token doesn't; the Bear
/// isn't a token.
#[test]
fn a_killer_among_us_pumps_an_attacking_token_of_the_chosen_type() {
    let attacking = |ty: &str| {
        let s = killer_among_us_chosen(ty);
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
        });
        let goblin = s.find_on_battlefield_named(P0, "Goblin Token").unwrap();
        let human = s.find_on_battlefield_named(P0, "Human Token").unwrap();
        let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
        let s = attack(&s, P0, &[goblin, human, bears], P1);
        (s, goblin, human, bears)
    };
    let (s, goblin, human, bears) = attacking("Goblin");
    let killer = s.find_on_battlefield(P0, &A_KILLER_AMONG_US).unwrap();
    let i = ability_index(&s, killer, "Reveal the creature type");
    let go = |target| {
        activate(
            &s,
            P0,
            killer,
            i,
            vec![Target::Object(target)],
            Payment::default(),
        )
    };
    assert!(go(bears).is_err(), "not a token");
    let hit = resolve_top(&go(goblin).unwrap());
    assert!(hit.find_on_battlefield(P0, &A_KILLER_AMONG_US).is_none());
    assert_eq!(hit.power(goblin), Some(4));
    assert!(hit.has_keyword(goblin, Keyword::Deathtouch));
    let miss = resolve_top(&go(human).unwrap());
    assert_eq!(miss.power(human), Some(1));
    assert!(!miss.has_keyword(human, Keyword::Deathtouch));
}

/// Case of the Locked Hothouse: "You may play an additional land on each of
/// your turns. To solve — You control seven or more lands." Two lands in a
/// turn; seven lands solve it, six don't.
#[test]
fn case_of_the_locked_hothouse_plays_an_extra_land_and_solves_with_seven() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[CASE_OF_THE_LOCKED_HOTHOUSE, FOREST, FOREST, FOREST, FOREST],
        )
        .hand(P0, &[FOREST, FOREST, FOREST])
        .build();
    let case = s
        .find_on_battlefield(P0, &CASE_OF_THE_LOCKED_HOTHOUSE)
        .unwrap();
    let s = play_land(&play_land(&s, P0, &FOREST), P0, &FOREST);
    let third = s.find_in_hand(P0, &FOREST).unwrap();
    assert!(
        apply(
            &s,
            GameAction::play_land(P0, third).build(),
            &ApplyFlags::NONE
        )
        .is_err(),
        "only one additional land"
    );
    assert!(!is_solved(&through_end_step(&s), case), "six lands");
    let s = Scenario::new()
        .battlefield(P0, &[CASE_OF_THE_LOCKED_HOTHOUSE])
        .battlefield(P0, &[FOREST; 7])
        .build();
    assert!(is_solved(&through_end_step(&s), case_id(&s)));
}

fn case_id(s: &GameState) -> ObjectId {
    s.find_on_battlefield(P0, &CASE_OF_THE_LOCKED_HOTHOUSE)
        .unwrap()
}

/// Case of the Locked Hothouse: "Solved — You may look at the top card of
/// your library any time, and you may play lands and cast creature and
/// enchantment spells from the top of your library." Unsolved, none of it;
/// solved, the top card is seen, a Forest played and a Bear cast from
/// there, but not an instant.
#[test]
fn case_of_the_locked_hothouse_plays_from_the_top_once_solved() {
    let build = |solved: bool, library: &[OracleId]| {
        let mut sc = Scenario::new()
            .battlefield(P0, &[CASE_OF_THE_LOCKED_HOTHOUSE])
            .library(P0, library)
            .mana(P0, ManaType::Green, 2);
        if solved {
            sc = sc.solved(P0, &CASE_OF_THE_LOCKED_HOTHOUSE);
        }
        sc.build()
    };
    let s = build(false, &[FOREST, GRIZZLY_BEARS]);
    let top = s.player(P0).library[0];
    assert!(!s.visible_to(top, P0));
    let land = |s: &GameState, card| {
        apply(
            s,
            GameAction::play_land(P0, card).build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(land(&s, top).is_err());

    let s = build(true, &[FOREST, GRIZZLY_BEARS]);
    let top = s.player(P0).library[0];
    assert!(s.visible_to(top, P0));
    let s = land(&s, top).unwrap();
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
    let bears = s.player(P0).library[0];
    let s = resolve_top(&cast_from(&s, P0, bears, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());

    let s = build(true, &[GIANT_GROWTH]);
    let top = s.player(P0).library[0];
    assert!(cast_from(&s, P0, top, vec![], Payment::from_pool()).is_err());
}

/// Case of the Trampled Garden: "When this Case enters, distribute two +1/+1
/// counters among one or two target creatures you control. To solve —
/// Creatures you control have total power 8 or greater."
#[test]
fn case_of_the_trampled_garden_distributes_counters_and_solves_at_power_eight() {
    let s = Scenario::new()
        .hand(P0, &[CASE_OF_THE_TRAMPLED_GARDEN])
        .battlefield(P0, &[HILL_GIANT, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 3)
        .build();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CASE_OF_THE_TRAMPLED_GARDEN,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(
        &s,
        P0,
        vec![Target::Object(giant), Target::Object(bears)],
    ));
    assert_eq!(s.power(giant), Some(4));
    assert_eq!(s.power(bears), Some(3));
    let case = s
        .find_on_battlefield(P0, &CASE_OF_THE_TRAMPLED_GARDEN)
        .unwrap();
    assert!(!is_solved(&through_end_step(&s), case), "total power 7");

    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                CASE_OF_THE_TRAMPLED_GARDEN,
                HILL_GIANT,
                HILL_GIANT,
                GRIZZLY_BEARS,
            ],
        )
        .build();
    let case = s
        .find_on_battlefield(P0, &CASE_OF_THE_TRAMPLED_GARDEN)
        .unwrap();
    assert!(is_solved(&through_end_step(&s), case), "total power 8");
}

/// Case of the Trampled Garden: "Solved — Whenever you attack, put a +1/+1
/// counter on target attacking creature. It gains trample until end of
/// turn." Only once solved.
#[test]
fn case_of_the_trampled_garden_pumps_an_attacker_once_solved() {
    let run = |solved: bool| {
        let mut sc = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[CASE_OF_THE_TRAMPLED_GARDEN, GRIZZLY_BEARS]);
        if solved {
            sc = sc.solved(P0, &CASE_OF_THE_TRAMPLED_GARDEN);
        }
        let s = sc.build();
        let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
        (attack(&s, P0, &[bears], P1), bears)
    };
    let (s, _) = run(false);
    assert!(s.stack.is_empty() && s.pending.is_none());
    let (s, bears) = run(true);
    let s = if s.pending.is_some() {
        choose_targets(&s, P0, vec![Target::Object(bears)])
    } else {
        s
    };
    let s = resolve_top(&s);
    assert_eq!(s.power(bears), Some(3));
    assert!(s.has_keyword(bears, Keyword::Trample));
}

/// Pompous Gadabout: "During your turn, this creature has hexproof." and
/// "This creature can't be blocked by creatures that don't have a name." A
/// face-down creature has no name (708.2a); a named one blocks it.
#[test]
fn pompous_gadabout_cant_be_blocked_by_a_face_down_creature() {
    let cloak = CardDefinition::instant(OracleId::new("test-cloak"), "Test Cloak", "{G}")
        .spell(vec![], Effect::cloak_top(1));
    let s = Scenario::new()
        .battlefield(P0, &[POMPOUS_GADABOUT])
        .battlefield(P1, &[BEAR_CUB, FOREST])
        .card_in_hand(P1, cloak)
        .library(P1, &[GRIZZLY_BEARS])
        .build();
    let gadabout = s.find_on_battlefield(P0, &POMPOUS_GADABOUT).unwrap();
    assert!(s.has_keyword(gadabout, Keyword::Hexproof), "P0's turn");
    // P1 cloaks the top card of their library in P0's main phase.
    let s = act(&s, GameAction::pass(P0));
    let card = s.find_in_hand_named(P1, "Test Cloak").unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let s = resolve_top(&cast_from(&s, P1, card, vec![], Payment::tap(&[forest])).unwrap());
    let cloaked = *s.battlefield.last().unwrap();
    assert!(s.object(cloaked).unwrap().face_down);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[gadabout], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let blocked_by = |blocker: ObjectId| {
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker,
                    attacker: gadabout,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(blocked_by(cloaked).is_err(), "no name");
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert!(blocked_by(cub).is_ok());
}

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn plus_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// Resolves the stack until it's empty or a decision is pending.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// Answers a pending choice of targets for a trigger, if there is one.
fn trigger_targets(s: &GameState, targets: Vec<Target>) -> GameState {
    match &s.pending {
        Some(Decision::TriggerTargets { player, .. }) => choose_targets(s, *player, targets),
        _ => s.clone(),
    }
}

/// The oracle ids of the cards a pending search or look offers.
fn candidates(s: &GameState) -> Vec<OracleId> {
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = &s.pending
    else {
        panic!("expected a card choice, got {:?}", s.pending);
    };
    candidates
        .iter()
        .map(|c| s.object(*c).unwrap().card.oracle_id.clone().unwrap())
        .collect()
}

/// Chooses the first offered card with this oracle id.
fn pick(s: &GameState, card: &OracleId) -> GameState {
    let Some(Decision::EffectChoice {
        player,
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = &s.pending
    else {
        panic!("expected a card choice, got {:?}", s.pending);
    };
    let id = *candidates
        .iter()
        .find(|c| s.object(**c).unwrap().card.oracle_id.as_ref() == Some(card))
        .unwrap_or_else(|| panic!("{card} isn't offered"));
    choose(s, *player, vec![id])
}

fn disguise() -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Disguise),
        ..Payment::from_pool()
    }
}

/// Casts `card` face down (disguise, {3}) and resolves it.
fn cast_disguised(s: &GameState, card: &OracleId) -> (GameState, ObjectId) {
    let id = s.find_in_hand(P0, card).unwrap();
    let s = resolve_top(&act(
        s,
        GameAction::cast(P0, id).payment(disguise()).build(),
    ));
    let face_down = *s.battlefield.last().unwrap();
    assert!(s.object(face_down).unwrap().face_down);
    (s, face_down)
}

/// Turns `id` face up for its disguise cost (from the pool) and settles the
/// trigger.
fn turn_up(s: &GameState, id: ObjectId) -> GameState {
    act(
        s,
        GameAction::turn_face_up(P0, id).payment(disguise()).build(),
    )
}

/// A `{0}` instant that moves every matching card in a graveyard to its
/// owner's hand.
fn graveyard_returner(id: &str, filter: ObjectFilter) -> CardDefinition {
    CardDefinition::instant(OracleId::new(id), id, "{0}")
        .spell(vec![], Effect::ReturnToHand(Objects::Matching(filter)))
}

/// Fanatical Strength: "Target creature gets +3/+3 and gains trample until
/// end of turn."
#[test]
fn fanatical_strength_pumps_and_grants_trample() {
    let s = Scenario::new()
        .hand(P0, &[FANATICAL_STRENGTH])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 2)
        .build();
    let cub = bf(&s, P0, &BEAR_CUB);
    let before = (s.power(cub).unwrap(), s.toughness(cub).unwrap());
    assert!(
        try_cast(
            &s,
            P0,
            &FANATICAL_STRENGTH,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err(),
        "a player isn't a creature"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &FANATICAL_STRENGTH,
        vec![obj(cub)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(cub), Some(before.0 + 3));
    assert_eq!(s.toughness(cub), Some(before.1 + 3));
    assert!(s.has_keyword(cub, Keyword::Trample));
}

/// Get a Leg Up: "Until end of turn, target creature gets +1/+1 for each
/// creature you control and gains reach." Counts only your creatures, also
/// for an opponent's target.
#[test]
fn get_a_leg_up_counts_your_creatures_whoever_it_targets() {
    let s = Scenario::new()
        .hand(P0, &[GET_A_LEG_UP, GET_A_LEG_UP])
        .battlefield(P0, &[BEAR_CUB, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, HILL_GIANT, HILL_GIANT])
        .mana(P0, ManaType::Green, 2)
        .build();
    let cub = bf(&s, P0, &BEAR_CUB);
    let giant = bf(&s, P1, &HILL_GIANT);
    let base = s.power(cub).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GET_A_LEG_UP,
        vec![obj(cub)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(cub), Some(base + 2));
    assert!(s.has_keyword(cub, Keyword::Reach));
    let giant_before = s.power(giant).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GET_A_LEG_UP,
        vec![obj(giant)],
        Payment::from_pool(),
    ));
    assert_eq!(
        s.power(giant),
        Some(giant_before + 2),
        "my two, not their three"
    );
    assert!(s.has_keyword(giant, Keyword::Reach));
}

/// Hard-Hitting Question: "Target creature you control deals damage equal to
/// its power to target creature or planeswalker you don't control." One-sided.
#[test]
fn hard_hitting_question_deals_damage_one_way() {
    let s = Scenario::new()
        .hand(P0, &[HARD_HITTING_QUESTION])
        .battlefield(P0, &[HILL_GIANT, BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .mana(P0, ManaType::Green, 1)
        .build();
    let giant = bf(&s, P0, &HILL_GIANT);
    let cub = bf(&s, P0, &BEAR_CUB);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let theirs = bf(&s, P1, &HILL_GIANT);
    let try_it = |a: ObjectId, b: ObjectId| {
        try_cast(
            &s,
            P0,
            &HARD_HITTING_QUESTION,
            vec![obj(a), obj(b)],
            Payment::from_pool(),
        )
    };
    assert!(try_it(theirs, bears).is_err(), "the source is yours");
    assert!(try_it(giant, cub).is_err(), "the recipient isn't yours");
    let s = resolve_top(&try_it(giant, bears).unwrap());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(s.object(giant).unwrap().damage, 0);
}

/// Chalk Outline: "Whenever one or more creature cards leave your graveyard,
/// create a 2/2 white and blue Detective creature token, then investigate."
/// Once for several cards; not for a land card, nor for the opponent's.
#[test]
fn chalk_outline_makes_a_detective_and_a_clue_when_creature_cards_leave() {
    let creatures = || {
        graveyard_returner(
            "test-return-creatures",
            ObjectFilter::card_in_graveyard().with_type(CardType::Creature),
        )
    };
    let lands = || {
        graveyard_returner(
            "test-return-lands",
            ObjectFilter::card_in_graveyard().with_type(CardType::Land),
        )
    };
    let position = |mine: &[OracleId], theirs: &[OracleId]| {
        Scenario::new()
            .battlefield(P0, &[CHALK_OUTLINE])
            .graveyard(P0, mine)
            .graveyard(P1, theirs)
            .card_in_hand(P0, creatures())
            .card_in_hand(P0, lands())
            .build()
    };
    let run = |s: &GameState, id: &str| {
        settle(&cast(s, P0, &OracleId::new(id), vec![], Payment::default()))
    };
    let s = run(
        &position(&[GRIZZLY_BEARS, BEAR_CUB, FOREST], &[]),
        "test-return-creatures",
    );
    let detectives = |s: &GameState| {
        s.permanents()
            .filter(|o| o.card.is_token && o.card.name == "Detective Token")
            .count()
    };
    let clues = |s: &GameState| {
        s.permanents()
            .filter(|o| o.card.is_token && o.card.name == "Clue Token")
            .count()
    };
    assert_eq!(
        (detectives(&s), clues(&s)),
        (1, 1),
        "two cards, one trigger"
    );
    let d = s
        .permanents()
        .find(|o| o.card.name == "Detective Token")
        .unwrap()
        .id;
    assert_eq!((s.power(d), s.toughness(d)), (Some(2), Some(2)));
    // A land card leaving: nothing.
    let s = run(&position(&[FOREST], &[]), "test-return-lands");
    assert_eq!((detectives(&s), clues(&s)), (0, 0));
    // The opponent's creature card leaving: nothing.
    let s = run(&position(&[], &[GRIZZLY_BEARS]), "test-return-creatures");
    assert_eq!((detectives(&s), clues(&s)), (0, 0));
}

/// Rubblebelt Maverick: "When this creature enters, surveil 2." and "{G},
/// Exile this card from your graveyard: Put a +1/+1 counter on target
/// creature. Activate only as a sorcery."
#[test]
fn rubblebelt_maverick_surveils_on_entering() {
    let s = Scenario::new()
        .hand(P0, &[RUBBLEBELT_MAVERICK])
        .library(P0, &[FOREST, ISLAND, PLAINS])
        .mana(P0, ManaType::Green, 1)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &RUBBLEBELT_MAVERICK,
        vec![],
        Payment::from_pool(),
    )));
    let top = s.player(P0).library[0];
    let s = choose(&s, P0, vec![top]);
    assert_eq!(s.player(P0).graveyard.len(), 1);
    assert_eq!(s.player(P0).library.len(), 2);
}

#[test]
fn rubblebelt_maverick_exiles_itself_from_the_graveyard_for_a_counter_at_sorcery_speed() {
    let position = |step: Step| {
        Scenario::new()
            .step(step)
            .graveyard(P0, &[RUBBLEBELT_MAVERICK])
            .battlefield(P0, &[BEAR_CUB])
            .mana(P0, ManaType::Green, 1)
            .build()
    };
    let s = position(Step::PrecombatMain);
    let card = s.find_in_graveyard(P0, &RUBBLEBELT_MAVERICK).unwrap();
    let i = ability_index(&s, card, "Exile this card");
    let cub = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&activate(&s, P0, card, i, vec![obj(cub)], Payment::from_pool()).unwrap());
    assert_eq!(plus_counters(&s, cub), 1);
    assert!(s.find_in_graveyard(P0, &RUBBLEBELT_MAVERICK).is_none());
    assert!(s.exile.iter().any(|&e| s.object(e).unwrap().owner == P0));
    let s = position(Step::BeginningOfCombat);
    let card = s.find_in_graveyard(P0, &RUBBLEBELT_MAVERICK).unwrap();
    let i = ability_index(&s, card, "Exile this card");
    let cub = bf(&s, P0, &BEAR_CUB);
    assert!(activate(&s, P0, card, i, vec![obj(cub)], Payment::from_pool()).is_err());
}

/// They Went This Way: "Search your library for a basic land card, put it
/// onto the battlefield tapped, then shuffle. Investigate."
#[test]
fn they_went_this_way_ramps_and_investigates() {
    let s = Scenario::new()
        .hand(P0, &[THEY_WENT_THIS_WAY])
        .library(P0, &[GRIZZLY_BEARS, FOREST])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &THEY_WENT_THIS_WAY,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(candidates(&s), vec![FOREST], "only basic land cards");
    let s = settle(&pick(&s, &FOREST));
    let forest = bf(&s, P0, &FOREST);
    assert!(s.object(forest).unwrap().tapped);
    assert!(s.permanents().any(|o| o.card.name == "Clue Token"));
    assert!(
        find_in_library(&s, P0, &GRIZZLY_BEARS).is_some(),
        "not a basic land"
    );
}

/// Topiary Panther: "Trample" and "Basic landcycling {1}{G}".
#[test]
fn topiary_panther_tramples_and_basic_landcycles() {
    let s = Scenario::new().battlefield(P0, &[TOPIARY_PANTHER]).build();
    assert!(s.has_keyword(bf(&s, P0, &TOPIARY_PANTHER), Keyword::Trample));
    let s = Scenario::new()
        .hand(P0, &[TOPIARY_PANTHER])
        .library(P0, &[GRIZZLY_BEARS, FOREST])
        .mana(P0, ManaType::Green, 2)
        .build();
    let panther = s.find_in_hand(P0, &TOPIARY_PANTHER).unwrap();
    let i = ability_index(&s, panther, "cycling");
    let s = settle(&activate(&s, P0, panther, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(candidates(&s), vec![FOREST], "only basic land cards");
    let s = settle(&pick(&s, &FOREST));
    assert!(s.find_in_graveyard(P0, &TOPIARY_PANTHER).is_some());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_none());
}

/// Audience with Trostani: "Create a 0/1 green Plant creature token, then
/// draw cards equal to the number of differently named creature tokens you
/// control." Two Plants count once; the opponent's tokens and nontoken
/// creatures don't count.
#[test]
fn audience_with_trostani_draws_per_differently_named_token() {
    let token = |id| mtg_engine::cards::token(id).unwrap();
    let s = Scenario::new()
        .hand(P0, &[AUDIENCE_WITH_TROSTANI])
        .permanent(P0, token(&mtg_engine::cards::token_ids::PLANT_0_1_GREEN))
        .permanent(P0, token(&mtg_engine::cards::token_ids::HUMAN_1_1_WHITE))
        .permanent(P1, token(&mtg_engine::cards::token_ids::GOBLIN_1_1_RED))
        .battlefield(P0, &[GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Green, 3)
        .build();
    let hand = s.player(P0).hand.len();
    let s = resolve_top(&cast(
        &s,
        P0,
        &AUDIENCE_WITH_TROSTANI,
        vec![],
        Payment::from_pool(),
    ));
    let plants = s
        .permanents()
        .filter(|o| o.card.name == "Plant Token" && o.controller == P0)
        .count();
    assert_eq!(plants, 2);
    // The spell left the hand (-1), two cards drawn: Plant and Human.
    assert_eq!(s.player(P0).hand.len(), hand - 1 + 2);
    // With nothing else, just the new Plant: one card.
    let s = Scenario::new()
        .hand(P0, &[AUDIENCE_WITH_TROSTANI])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &AUDIENCE_WITH_TROSTANI,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Undergrowth Recon: "At the beginning of your upkeep, return target land
/// card from your graveyard to the battlefield tapped."
#[test]
fn undergrowth_recon_returns_a_land_card_each_upkeep() {
    let position = |graveyard: &[OracleId]| {
        Scenario::new()
            .active_player(P1)
            .step(Step::End)
            .battlefield(P0, &[UNDERGROWTH_RECON])
            .graveyard(P0, graveyard)
            .unknown_library(P0, 3)
            .unknown_library(P1, 3)
            .build()
    };
    let s = position(&[FOREST, ISLAND, GRIZZLY_BEARS]);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::Upkeep && matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let island = s.find_in_graveyard(P0, &ISLAND).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![obj(bears)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "not a land card"
    );
    let s = settle(&choose_targets(&s, P0, vec![obj(island)]));
    let returned = bf(&s, P0, &ISLAND);
    assert!(s.object(returned).unwrap().tapped);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    // No land card in the graveyard: nothing to do.
    let s = position(&[GRIZZLY_BEARS]);
    let s = advance_until(&s, |s| s.turn.step == Step::Draw);
    assert!(s.stack.is_empty());
}

fn vanilla(id: &str, power: i32, toughness: i32) -> CardDefinition {
    CardDefinition::creature(OracleId::new(id), id, "{0}", &["Test"], power, toughness)
}

/// A `{0}` instant: "Target creature untaps."
fn untapper() -> CardDefinition {
    CardDefinition::instant(OracleId::new("test-untap"), "Test Untap", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::Untap(Objects::Target(0)),
    )
}

/// A `{0}` instant: "Draw `n` cards."
fn drawer(n: i32) -> CardDefinition {
    CardDefinition::instant(OracleId::new(format!("test-draw-{n}")), "Test Draw", "{0}")
        .spell(vec![], Effect::draw(n))
}

/// Loxodon Eavesdropper: "When this creature enters, investigate." and
/// "Whenever you draw your second card each turn, this creature gets +1/+1
/// and gains vigilance until end of turn." Only the second draw.
#[test]
fn loxodon_eavesdropper_investigates_and_grows_on_the_second_draw() {
    let s = Scenario::new()
        .hand(P0, &[LOXODON_EAVESDROPPER])
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &LOXODON_EAVESDROPPER,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.permanents().any(|o| o.card.name == "Clue Token"));
    let position = |n: i32| {
        Scenario::new()
            .battlefield(P0, &[LOXODON_EAVESDROPPER])
            .card_in_hand(P0, drawer(n))
            .unknown_library(P0, 5)
            .build()
    };
    let s = position(2);
    let e = bf(&s, P0, &LOXODON_EAVESDROPPER);
    let s = settle(&cast(
        &s,
        P0,
        &OracleId::new("test-draw-2"),
        vec![],
        Payment::default(),
    ));
    assert_eq!((s.power(e), s.toughness(e)), (Some(4), Some(4)));
    assert!(s.has_keyword(e, Keyword::Vigilance));
    let s = position(1);
    let e = bf(&s, P0, &LOXODON_EAVESDROPPER);
    let s = settle(&cast(
        &s,
        P0,
        &OracleId::new("test-draw-1"),
        vec![],
        Payment::default(),
    ));
    assert_eq!(s.power(e), Some(3), "a first draw isn't the second");
    assert!(!s.has_keyword(e, Keyword::Vigilance));
}

/// Tunnel Tipster: "At the beginning of your end step, if a face-down
/// creature entered the battlefield under your control this turn, put a +1/+1
/// counter on this creature." and "{T}: Add {G}."
#[test]
fn tunnel_tipster_grows_after_a_face_down_creature_entered() {
    let position = || {
        Scenario::new()
            .battlefield(P0, &[TUNNEL_TIPSTER])
            .hand(P0, &[VENGEFUL_CREEPER])
            .mana(P0, ManaType::Green, 5)
            .build()
    };
    let to_end = |s: &GameState| {
        let s = advance_until(s, |s| s.turn.step == Step::End && s.priority.is_some());
        settle(&s)
    };
    let (s, _) = cast_disguised(&position(), &VENGEFUL_CREEPER);
    let tipster = bf(&s, P0, &TUNNEL_TIPSTER);
    assert_eq!(plus_counters(&to_end(&s), tipster), 1);
    // Cast face up, nothing.
    let s = resolve_top(&cast(
        &position(),
        P0,
        &VENGEFUL_CREEPER,
        vec![],
        Payment::from_pool(),
    ));
    let tipster = bf(&s, P0, &TUNNEL_TIPSTER);
    assert_eq!(plus_counters(&to_end(&s), tipster), 0);
    // {T}: Add {G}.
    let s = position();
    let tipster = bf(&s, P0, &TUNNEL_TIPSTER);
    let i = s
        .abilities_of(tipster)
        .iter()
        .position(|a| matches!(a, Ability::Activated(a) if a.mana_ability))
        .unwrap();
    let s = act(&s, GameAction::activate(P0, tipster, i).build());
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 6);
}

/// Sharp-Eyed Rookie: "Whenever a creature you control enters, if its power
/// is greater than this creature's power or its toughness is greater than
/// this creature's toughness, put a +1/+1 counter on this creature and
/// investigate."
#[test]
fn sharp_eyed_rookie_grows_for_a_bigger_creature() {
    let enter = |entering: CardDefinition, mine: bool| {
        let id = entering.oracle_id.clone().unwrap();
        let mut sc = Scenario::new().battlefield(P0, &[SHARP_EYED_ROOKIE]);
        sc = if mine {
            sc.card_in_hand(P0, entering)
        } else {
            sc.card_in_hand(P1, entering).active_player(P1)
        };
        let s = sc.build();
        let player = if mine { P0 } else { P1 };
        let s = settle(&cast(&s, player, &id, vec![], Payment::default()));
        let rookie = bf(&s, P0, &SHARP_EYED_ROOKIE);
        let clues = s
            .permanents()
            .filter(|o| o.card.name == "Clue Token")
            .count();
        (plus_counters(&s, rookie), clues)
    };
    assert_eq!(enter(vanilla("big-power", 3, 1), true), (1, 1));
    assert_eq!(enter(vanilla("big-toughness", 1, 3), true), (1, 1));
    assert_eq!(enter(vanilla("same", 2, 2), true), (0, 0));
    assert_eq!(enter(vanilla("small", 1, 1), true), (0, 0));
    assert_eq!(enter(vanilla("opponents", 5, 5), false), (0, 0));
}

/// Rope: "Equipped creature gets +1/+2, has reach, and can't be blocked by
/// more than one creature.", "{2}, Sacrifice this Equipment: Draw a card."
/// and "Equip {3}".
#[test]
fn rope_equips_buffs_and_limits_blockers() {
    let s = Scenario::new()
        .battlefield(P0, &[ROPE, BEAR_CUB])
        .mana(P0, ManaType::Green, 3)
        .build();
    let rope = bf(&s, P0, &ROPE);
    let cub = bf(&s, P0, &BEAR_CUB);
    let base = (s.power(cub).unwrap(), s.toughness(cub).unwrap());
    let i = s
        .abilities_of(rope)
        .iter()
        .position(|a| matches!(a, Ability::Equip(_)))
        .unwrap();
    let s = resolve_top(&activate(&s, P0, rope, i, vec![obj(cub)], Payment::from_pool()).unwrap());
    assert_eq!(s.power(cub), Some(base.0 + 1));
    assert_eq!(s.toughness(cub), Some(base.1 + 2));
    assert!(s.has_keyword(cub, Keyword::Reach));
    // Blocked by one creature, not by two.
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &ROPE, P0, &BEAR_CUB)
        .battlefield(P1, &[GRIZZLY_BEARS, GRIZZLY_BEARS])
        .build();
    let cub = bf(&s, P0, &BEAR_CUB);
    let s = attack(&s, P0, &[cub], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let blockers: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.controller == P1)
        .map(|o| o.id)
        .collect();
    let declare = |ids: &[ObjectId]| {
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                ids.iter()
                    .map(|&blocker| BlockDeclaration {
                        blocker,
                        attacker: cub,
                    })
                    .collect(),
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(declare(&blockers).is_err(), "two blockers");
    assert!(declare(&blockers[..1]).is_ok());
}

#[test]
fn rope_is_a_clue_and_sacrifices_to_draw() {
    let s = Scenario::new()
        .battlefield(P0, &[ROPE])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Green, 2)
        .build();
    let rope = bf(&s, P0, &ROPE);
    assert!(s.characteristics(rope).unwrap().has_subtype("Clue"));
    let i = ability_index(&s, rope, "Sacrifice this Equipment");
    let s = resolve_top(&activate(&s, P0, rope, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P0, &ROPE).is_none());
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Hide in Plain Sight: "Look at the top five cards of your library, cloak
/// two of them, and put the rest on the bottom of your library in a random
/// order."
#[test]
fn hide_in_plain_sight_cloaks_two_of_the_top_five() {
    let s = Scenario::new()
        .hand(P0, &[HIDE_IN_PLAIN_SIGHT])
        .library(
            P0,
            &[
                FOREST,
                ISLAND,
                GRIZZLY_BEARS,
                SHOCK,
                PLAINS,
                SWAMP,
                MOUNTAIN,
            ],
        )
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &HIDE_IN_PLAIN_SIGHT,
        vec![],
        Payment::from_pool(),
    ));
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards {
            looked, min, max, ..
        },
        ..
    }) = &s.pending
    else {
        panic!("expected a choice, got {:?}", s.pending);
    };
    assert_eq!((looked.len(), *min, *max), (5, 2, 2));
    let (a, b) = (looked[2], looked[3]);
    let s = choose(&s, P0, vec![a, b]);
    let cloaked: Vec<_> = s
        .permanents()
        .filter(|o| o.face_down && o.controller == P0)
        .collect();
    assert_eq!(cloaked.len(), 2);
    for o in &cloaked {
        assert_eq!((s.power(o.id), s.toughness(o.id)), (Some(2), Some(2)));
    }
    // 7 cards - 2 cloaked: the 3 not chosen go to the bottom.
    assert_eq!(s.player(P0).library.len(), 5);
    let bottom: Vec<_> = s.player(P0).library[2..]
        .iter()
        .map(|&id| s.object(id).unwrap().card.oracle_id.clone().unwrap())
        .collect();
    assert!(bottom.contains(&FOREST) && bottom.contains(&ISLAND) && bottom.contains(&PLAINS));
}

/// Slime Against Humanity: "Create a 0/0 green Ooze creature token with
/// trample. Put X +1/+1 counters on it, where X is two plus the total number
/// of cards you own in exile and in your graveyard that are Oozes or are
/// named Slime Against Humanity."
#[test]
fn slime_against_humanity_counts_oozes_and_slimes_in_exile_and_graveyard() {
    let ooze = |id: &str| CardDefinition::creature(OracleId::new(id), id, "{0}", &["Ooze"], 1, 1);
    let s = Scenario::new()
        .hand(P0, &[SLIME_AGAINST_HUMANITY])
        .graveyard(P0, &[SLIME_AGAINST_HUMANITY, GRIZZLY_BEARS])
        .card_in_graveyard(P0, ooze("ooze-gy"))
        .card_in_exile(P0, ooze("ooze-exile"))
        .card_in_graveyard(P1, ooze("ooze-theirs"))
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SLIME_AGAINST_HUMANITY,
        vec![],
        Payment::from_pool(),
    ));
    let token = s
        .permanents()
        .find(|o| o.card.name == "Ooze Token" && o.card.is_token)
        .unwrap()
        .id;
    // 2 + Slime + Ooze (graveyard) + Ooze (exile); not the Bear, not theirs.
    assert_eq!(plus_counters(&s, token), 5);
    assert!(s.has_keyword(token, Keyword::Trample));
    // Nothing else around: just the two.
    let s = Scenario::new()
        .hand(P0, &[SLIME_AGAINST_HUMANITY])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SLIME_AGAINST_HUMANITY,
        vec![],
        Payment::from_pool(),
    ));
    let token = s
        .permanents()
        .find(|o| o.card.name == "Ooze Token")
        .unwrap()
        .id;
    assert_eq!(plus_counters(&s, token), 2);
}

/// Aftermath Analyst: "When this creature enters, mill three cards." and
/// "{3}{G}, Sacrifice this creature: Return all land cards from your
/// graveyard to the battlefield tapped."
#[test]
fn aftermath_analyst_mills_three_on_entering() {
    let s = Scenario::new()
        .hand(P0, &[AFTERMATH_ANALYST])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &AFTERMATH_ANALYST,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).graveyard.len(), 3);
    assert_eq!(s.player(P0).library.len(), 2);
}

#[test]
fn aftermath_analyst_sacrifices_to_return_every_land_card_tapped() {
    let s = Scenario::new()
        .battlefield(P0, &[AFTERMATH_ANALYST])
        .graveyard(P0, &[FOREST, ISLAND, GRIZZLY_BEARS])
        .graveyard(P1, &[SWAMP])
        .mana(P0, ManaType::Green, 4)
        .build();
    let analyst = bf(&s, P0, &AFTERMATH_ANALYST);
    let i = ability_index(&s, analyst, "Sacrifice this creature");
    let s = resolve_top(&activate(&s, P0, analyst, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P0, &AFTERMATH_ANALYST).is_none());
    for land in [FOREST, ISLAND] {
        assert!(s.object(bf(&s, P0, &land)).unwrap().tapped);
    }
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P1, &SWAMP).is_some());
}

/// Pick Your Poison: "Choose one — • Each opponent sacrifices an artifact of
/// their choice. • ... an enchantment ... • ... a creature with flying ..."
#[test]
fn pick_your_poison_makes_the_opponent_sacrifice_the_chosen_kind() {
    let position = || {
        Scenario::new()
            .hand(P0, &[PICK_YOUR_POISON])
            .battlefield(P0, &[ROPE, CHALK_OUTLINE, DEFENESTRATED_PHANTOM])
            .battlefield(
                P1,
                &[ROPE, CHALK_OUTLINE, DEFENESTRATED_PHANTOM, GRIZZLY_BEARS],
            )
            .mana(P0, ManaType::Green, 1)
            .build()
    };
    for (mode, gone) in [(0, ROPE), (1, CHALK_OUTLINE), (2, DEFENESTRATED_PHANTOM)] {
        let s = position();
        let s = resolve_top(&cast_mode(
            &s,
            P0,
            &PICK_YOUR_POISON,
            vec![],
            Payment::from_pool(),
            Some(mode),
        ));
        assert!(s.find_on_battlefield(P1, &gone).is_none(), "mode {mode}");
        assert!(s.find_on_battlefield(P0, &gone).is_some(), "mine stay");
        assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
        assert_eq!(s.battlefield.len(), 3 + 3, "only one permanent goes");
    }
}

/// Archdruid's Charm, first mode: "Search your library for a creature or
/// land card and reveal it. Put it onto the battlefield tapped if it's a land
/// card. Otherwise, put it into your hand. Then shuffle."
#[test]
fn archdruids_charm_search_puts_a_land_tapped_and_a_creature_in_hand() {
    let position = || {
        Scenario::new()
            .hand(P0, &[ARCHDRUIDS_CHARM])
            .library(P0, &[SHOCK, GRIZZLY_BEARS, FOREST])
            .mana(P0, ManaType::Green, 3)
            .build()
    };
    let start = |s: &GameState| {
        resolve_top(&cast_mode(
            s,
            P0,
            &ARCHDRUIDS_CHARM,
            vec![],
            Payment::from_pool(),
            Some(0),
        ))
    };
    let s = start(&position());
    assert_eq!(candidates(&s), vec![GRIZZLY_BEARS, FOREST], "no instants");
    let s = settle(&pick(&s, &FOREST));
    assert!(s.object(bf(&s, P0, &FOREST)).unwrap().tapped);
    assert!(s.find_in_hand(P0, &FOREST).is_none());
    let s = settle(&pick(&start(&position()), &GRIZZLY_BEARS));
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
}

fn try_charm(s: &GameState, targets: Vec<Target>, mode: usize) -> Result<GameState, InvalidAction> {
    let card = s.find_in_hand(P0, &ARCHDRUIDS_CHARM).unwrap();
    apply(
        s,
        GameAction::cast(P0, card)
            .targets(targets)
            .payment(Payment::from_pool())
            .mode(Some(mode))
            .build(),
        &ApplyFlags::NONE,
    )
}

/// Archdruid's Charm, second and third modes: a +1/+1 counter, then "It
/// deals damage equal to its power to target creature you don't control"; and
/// "Exile target artifact or enchantment."
#[test]
fn archdruids_charm_bites_and_exiles() {
    let s = Scenario::new()
        .hand(P0, &[ARCHDRUIDS_CHARM])
        .battlefield(P0, &[GRIZZLY_BEARS, BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS, ROPE, CHALK_OUTLINE])
        .mana(P0, ManaType::Green, 3)
        .build();
    let mine = bf(&s, P0, &GRIZZLY_BEARS);
    let cub = bf(&s, P0, &BEAR_CUB);
    let theirs = bf(&s, P1, &GRIZZLY_BEARS);
    assert!(
        try_charm(&s, vec![obj(theirs), obj(mine)], 1).is_err(),
        "order matters"
    );
    assert!(
        try_charm(&s, vec![obj(mine), obj(cub)], 1).is_err(),
        "not theirs"
    );
    let s1 = resolve_top(&try_charm(&s, vec![obj(mine), obj(theirs)], 1).unwrap());
    assert_eq!(plus_counters(&s1, mine), 1);
    assert!(s1.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(s1.object(mine).unwrap().damage, 0);
    let rope = bf(&s, P1, &ROPE);
    let chalk = bf(&s, P1, &CHALK_OUTLINE);
    assert!(
        try_charm(&s, vec![obj(theirs)], 2).is_err(),
        "not an artifact"
    );
    for t in [rope, chalk] {
        let s2 = resolve_top(&try_charm(&s, vec![obj(t)], 2).unwrap());
        assert!(s2.object(t).is_none());
        assert!(s2.exile.iter().any(|&e| s2.object(e).unwrap().owner == P1));
    }
}

/// Analyze the Pollen: "As an additional cost to cast this spell, you may
/// collect evidence 8. Search your library for a basic land card. If
/// evidence was collected, instead search your library for a creature or
/// land card. Reveal that card, put it into your hand, then shuffle."
#[test]
fn analyze_the_pollen_searches_wider_with_evidence() {
    let position = || {
        Scenario::new()
            .hand(P0, &[ANALYZE_THE_POLLEN])
            .library(P0, &[SHOCK, GRIZZLY_BEARS, CITY_OF_BRASS, FOREST])
            .graveyard(P0, &[MURDER, MURDER, MURDER])
            .mana(P0, ManaType::Green, 1)
            .build()
    };
    let s = resolve_top(&cast(
        &position(),
        P0,
        &ANALYZE_THE_POLLEN,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(candidates(&s), vec![FOREST], "basic lands only");
    let s = settle(&pick(&s, &FOREST));
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert_eq!(s.player(P0).graveyard.len(), 4, "nothing exiled");
    // Evidence collected (3 + 3 + 3 >= 8).
    let s = position();
    let evidence = s.player(P0).graveyard.clone();
    let card = s.find_in_hand(P0, &ANALYZE_THE_POLLEN).unwrap();
    let with = |ids: Vec<ObjectId>| {
        apply(
            &s,
            GameAction::cast(P0, card)
                .payment(Payment {
                    additional: vec![
                        AdditionalCost::OptionalCost,
                        AdditionalCost::CollectEvidence(ids),
                    ],
                    ..Payment::from_pool()
                })
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(with(evidence[..2].to_vec()).is_err(), "6 isn't 8");
    let s = resolve_top(&with(evidence).unwrap());
    assert_eq!(
        candidates(&s),
        vec![GRIZZLY_BEARS, CITY_OF_BRASS, FOREST],
        "creature or land cards"
    );
    let s = settle(&pick(&s, &GRIZZLY_BEARS));
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.exile.len(), 3, "the evidence");
}

/// Vitu-Ghazi Inspector: "As an additional cost to cast this spell, you may
/// collect evidence 6." and "When this creature enters, if evidence was
/// collected, put a +1/+1 counter on target creature and you gain 2 life."
#[test]
fn vitu_ghazi_inspector_rewards_evidence() {
    let position = || {
        Scenario::new()
            .hand(P0, &[VITU_GHAZI_INSPECTOR])
            .battlefield(P0, &[BEAR_CUB])
            .graveyard(P0, &[MURDER, MURDER])
            .mana(P0, ManaType::Green, 2)
            .build()
    };
    // Without evidence: no trigger at all.
    let s = settle(&cast(
        &position(),
        P0,
        &VITU_GHAZI_INSPECTOR,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.pending.is_none() && s.stack.is_empty());
    assert_eq!(s.player(P0).life, 20);
    assert_eq!(plus_counters(&s, bf(&s, P0, &BEAR_CUB)), 0);
    // With evidence.
    let s = position();
    let card = s.find_in_hand(P0, &VITU_GHAZI_INSPECTOR).unwrap();
    let cub = bf(&s, P0, &BEAR_CUB);
    let evidence = s.player(P0).graveyard.clone();
    let s = act(
        &s,
        GameAction::cast(P0, card)
            .payment(Payment {
                additional: vec![
                    AdditionalCost::OptionalCost,
                    AdditionalCost::CollectEvidence(evidence),
                ],
                ..Payment::from_pool()
            })
            .build(),
    );
    let s = resolve_top(&s);
    let s = settle(&trigger_targets(&s, vec![obj(cub)]));
    assert_eq!(plus_counters(&s, cub), 1);
    assert_eq!(s.player(P0).life, 22);
    assert!(s.player(P0).graveyard.is_empty());
    assert!(s.has_keyword(bf(&s, P0, &VITU_GHAZI_INSPECTOR), Keyword::Reach));
}

/// Sample Collector: "Whenever this creature attacks, you may collect
/// evidence 3. When you do, put a +1/+1 counter on target creature you
/// control."
#[test]
fn sample_collector_collects_evidence_for_a_counter() {
    let position = || {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[SAMPLE_COLLECTOR, BEAR_CUB])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .graveyard(P0, &[MURDER])
            .build();
        let collector = bf(&s, P0, &SAMPLE_COLLECTOR);
        let s = attack(&s, P0, &[collector], P1);
        (resolve_top(&s), collector)
    };
    let (s, collector) = position();
    let cub = bf(&s, P0, &BEAR_CUB);
    let evidence = s.player(P0).graveyard.clone();
    let s = pay(
        &s,
        P0,
        Some(Payment {
            additional: vec![AdditionalCost::CollectEvidence(evidence)],
            ..Payment::default()
        }),
    );
    // The reflexive trigger: a creature you control, not the opponent's.
    let theirs = bf(&s, P1, &GRIZZLY_BEARS);
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![obj(theirs)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = settle(&trigger_targets(&s, vec![obj(cub)]));
    assert_eq!(plus_counters(&s, cub), 1);
    assert_eq!(plus_counters(&s, collector), 0);
    assert!(s.player(P0).graveyard.is_empty());
    // Declined: nothing happens and the card stays.
    let (s, collector) = position();
    let s = pay(&s, P0, None);
    let s = settle(&s);
    assert_eq!(plus_counters(&s, collector), 0);
    assert_eq!(plus_counters(&s, bf(&s, P0, &BEAR_CUB)), 0);
    assert_eq!(s.player(P0).graveyard.len(), 1);
}

/// Hedge Whisperer: "You may choose not to untap this creature during your
/// untap step." and "{3}{G}, {T}, Collect evidence 4: Target land you control
/// becomes a 5/5 green Plant Boar creature with haste for as long as this
/// creature remains tapped. It's still a land. Activate only as a sorcery."
#[test]
fn hedge_whisperer_animates_a_land_while_it_stays_tapped() {
    let position = |step: Step| {
        Scenario::new()
            .step(step)
            .battlefield(P0, &[HEDGE_WHISPERER, FOREST])
            .battlefield(P1, &[FOREST])
            .graveyard(P0, &[MURDER, MURDER])
            .card_in_hand(P0, untapper())
            .mana(P0, ManaType::Green, 4)
            .build()
    };
    let activate_on = |s: &GameState, target: ObjectId, evidence: Vec<ObjectId>| {
        let whisperer = bf(s, P0, &HEDGE_WHISPERER);
        let i = ability_index(s, whisperer, "Collect evidence 4");
        activate(
            s,
            P0,
            whisperer,
            i,
            vec![obj(target)],
            Payment {
                additional: vec![AdditionalCost::CollectEvidence(evidence)],
                ..Payment::from_pool()
            },
        )
    };
    let s = position(Step::PrecombatMain);
    let whisperer = bf(&s, P0, &HEDGE_WHISPERER);
    let forest = bf(&s, P0, &FOREST);
    let theirs = bf(&s, P1, &FOREST);
    let evidence = s.player(P0).graveyard.clone();
    assert!(
        activate_on(&s, theirs, evidence.clone()).is_err(),
        "your land"
    );
    assert!(
        activate_on(&s, forest, evidence[..1].to_vec()).is_err(),
        "3 isn't 4"
    );
    assert!(
        activate_on(&position(Step::BeginningOfCombat), forest, evidence.clone()).is_err(),
        "sorcery speed"
    );
    let s = resolve_top(&activate_on(&s, forest, evidence).unwrap());
    assert!(s.object(whisperer).unwrap().tapped);
    let c = s.characteristics(forest).unwrap();
    assert_eq!((c.power, c.toughness), (Some(5), Some(5)));
    assert!(c.types.contains(&CardType::Creature) && c.types.contains(&CardType::Land));
    assert!(c.has_subtype("Plant") && c.has_subtype("Boar") && c.has_subtype("Forest"));
    assert_eq!(c.colors, vec![Color::Green]);
    assert!(s.has_keyword(forest, Keyword::Haste));
    assert!(s.player(P0).graveyard.is_empty());
    // It untaps: the land stops being a creature.
    let s = resolve_top(&cast(
        &s,
        P0,
        &OracleId::new("test-untap"),
        vec![obj(whisperer)],
        Payment::default(),
    ));
    assert!(!s.object(whisperer).unwrap().tapped);
    let c = s.characteristics(forest).unwrap();
    assert!(!c.types.contains(&CardType::Creature));
    assert_eq!(s.power(forest), None);
}

#[test]
fn hedge_whisperer_may_stay_tapped_in_the_untap_step() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield_tapped(P0, &[HEDGE_WHISPERER])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let whisperer = bf(&s, P0, &HEDGE_WHISPERER);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::UntapStep { .. }))
    });
    let Some(Decision::UntapStep { optional, .. }) = &s.pending else {
        unreachable!()
    };
    assert!(optional.contains(&whisperer), "it may stay tapped");
    let kept = choose(&s, P0, vec![]);
    assert!(kept.object(whisperer).unwrap().tapped);
    let untapped = choose(&s, P0, vec![whisperer]);
    assert!(!untapped.object(whisperer).unwrap().tapped);
}

/// The Pride of Hull Clade: "This spell costs {X} less to cast, where X is
/// the total toughness of creatures you control."
#[test]
fn the_pride_of_hull_clade_costs_less_by_total_toughness() {
    let position = |creatures: &[OracleId], green: u32| {
        Scenario::new()
            .hand(P0, &[THE_PRIDE_OF_HULL_CLADE])
            .battlefield(P0, creatures)
            .battlefield(P1, &[HILL_GIANT, HILL_GIANT, HILL_GIANT, HILL_GIANT])
            .mana(P0, ManaType::Green, green)
            .build()
    };
    // 3 + 3 + 3 + 2 = 11 toughness: {10}{G} costs {G}.
    let giants = [HILL_GIANT, HILL_GIANT, HILL_GIANT, GRIZZLY_BEARS];
    let s = resolve_top(&cast(
        &position(&giants, 1),
        P0,
        &THE_PRIDE_OF_HULL_CLADE,
        vec![],
        Payment::from_pool(),
    ));
    assert!(
        s.find_on_battlefield(P0, &THE_PRIDE_OF_HULL_CLADE)
            .is_some()
    );
    // 3 + 3 + 3 = 9: {1}{G}, so one mana isn't enough, two are.
    let nine = [HILL_GIANT, HILL_GIANT, HILL_GIANT];
    assert!(
        try_cast(
            &position(&nine, 1),
            P0,
            &THE_PRIDE_OF_HULL_CLADE,
            vec![],
            Payment::from_pool()
        )
        .is_err()
    );
    assert!(
        try_cast(
            &position(&nine, 2),
            P0,
            &THE_PRIDE_OF_HULL_CLADE,
            vec![],
            Payment::from_pool()
        )
        .is_ok()
    );
    // Only your own creatures count.
    assert!(
        try_cast(
            &position(&[], 1),
            P0,
            &THE_PRIDE_OF_HULL_CLADE,
            vec![],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// The Pride of Hull Clade: "Defender" and "{2}{U}{U}: Until end of turn,
/// target creature you control gets +1/+0, gains "Whenever this creature
/// deals combat damage to a player, draw cards equal to its toughness," and
/// can attack as though it didn't have defender."
#[test]
fn the_pride_of_hull_clade_lends_a_draw_trigger_and_lets_a_defender_attack() {
    let position = || {
        Scenario::new()
            .battlefield(P0, &[THE_PRIDE_OF_HULL_CLADE, BEAR_CUB])
            .unknown_library(P0, 10)
            .mana(P0, ManaType::Blue, 2)
            .mana(P0, ManaType::Green, 2)
            .build()
    };
    let s = position();
    let pride = bf(&s, P0, &THE_PRIDE_OF_HULL_CLADE);
    let cub = bf(&s, P0, &BEAR_CUB);
    let i = ability_index(&s, pride, "{2}{U}{U}");
    // Not a creature of yours: an opponent's creature isn't a legal target.
    let s2 = Scenario::new()
        .battlefield(P0, &[THE_PRIDE_OF_HULL_CLADE])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Green, 2)
        .build();
    let theirs = bf(&s2, P1, &BEAR_CUB);
    assert!(
        activate(&s2, P0, pride, i, vec![obj(theirs)], Payment::from_pool()).is_err(),
        "creature you control"
    );
    let base = s.power(cub).unwrap();
    let s = resolve_top(&activate(&s, P0, pride, i, vec![obj(cub)], Payment::from_pool()).unwrap());
    assert_eq!(s.power(cub), Some(base + 1));
    let hand = s.player(P0).hand.len();
    let toughness = s.toughness(cub).unwrap() as usize;
    let s = hit_unblocked(&s, cub);
    let s = settle(&s);
    assert_eq!(s.player(P0).hand.len(), hand + toughness);
    assert_eq!(s.player(P1).life, 20 - (base + 1));
}

#[test]
fn the_pride_of_hull_clade_defender_attacks_once_granted() {
    let position = |grant: bool| {
        let s = Scenario::new()
            .battlefield(P0, &[THE_PRIDE_OF_HULL_CLADE])
            .mana(P0, ManaType::Blue, 2)
            .mana(P0, ManaType::Green, 2)
            .build();
        let pride = bf(&s, P0, &THE_PRIDE_OF_HULL_CLADE);
        let s = if grant {
            let i = ability_index(&s, pride, "{2}{U}{U}");
            resolve_top(
                &activate(&s, P0, pride, i, vec![obj(pride)], Payment::from_pool()).unwrap(),
            )
        } else {
            s
        };
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
        });
        (s, pride)
    };
    let (s, pride) = position(true);
    assert!(
        apply(
            &s,
            GameAction::declare_attackers(
                P0,
                vec![AttackDeclaration {
                    attacker: pride,
                    target: AttackTarget::Player(P1)
                }]
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_ok()
    );
    let (s, pride) = position(false);
    assert!(
        apply(
            &s,
            GameAction::declare_attackers(
                P0,
                vec![AttackDeclaration {
                    attacker: pride,
                    target: AttackTarget::Player(P1)
                }]
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

/// Culvert Ambusher: "When this creature enters or is turned face up, target
/// creature blocks this turn if able." and "Disguise {4}{G}".
#[test]
fn culvert_ambusher_forces_a_block_on_entering_and_on_turning_face_up() {
    // Cast face up: the target must block.
    let s = Scenario::new()
        .hand(P0, &[CULVERT_AMBUSHER])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 5)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let cub = bf(&s, P1, &BEAR_CUB);
    let s = act(
        &s,
        GameAction::cast(P0, s.find_in_hand(P0, &CULVERT_AMBUSHER).unwrap())
            .payment(Payment::from_pool())
            .build(),
    );
    let s = resolve_top(&s);
    let s = settle(&trigger_targets(&s, vec![obj(cub)]));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bears], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(
        apply(
            &s,
            GameAction::declare_blockers(P1, vec![]).build(),
            &ApplyFlags::NONE
        )
        .is_err(),
        "the Bear Cub must block"
    );
    assert!(block(&s, P1, cub, bears).pending.is_none());
    // Cast face down: no enters trigger; turning it face up triggers.
    let s = Scenario::new()
        .hand(P0, &[CULVERT_AMBUSHER])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 8)
        .build();
    let (s, down) = cast_disguised(&s, &CULVERT_AMBUSHER);
    assert!(
        s.stack.is_empty() && s.pending.is_none(),
        "face down: no abilities"
    );
    let s = turn_up(&s, down);
    assert_eq!((s.power(down), s.toughness(down)), (Some(4), Some(5)));
    let cub = bf(&s, P1, &BEAR_CUB);
    let s = trigger_targets(&s, vec![obj(cub)]);
    assert_eq!(s.stack.len(), 1, "the turned-face-up trigger");
}

/// Vengeful Creeper: "Disguise {5}{G}" and "When this creature is turned
/// face up, destroy target artifact or enchantment an opponent controls."
#[test]
fn vengeful_creeper_destroys_an_opponents_artifact_or_enchantment() {
    let s = Scenario::new()
        .hand(P0, &[VENGEFUL_CREEPER])
        .battlefield(P0, &[ROPE])
        .battlefield(P1, &[ROPE, CHALK_OUTLINE, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 9)
        .build();
    let (s, down) = cast_disguised(&s, &VENGEFUL_CREEPER);
    let mine = bf(&s, P0, &ROPE);
    let rope = bf(&s, P1, &ROPE);
    let chalk = bf(&s, P1, &CHALK_OUTLINE);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = turn_up(&s, down);
    for refused in [mine, bears] {
        assert!(
            apply(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![obj(refused)]
                },
                &ApplyFlags::NONE
            )
            .is_err()
        );
    }
    let a = settle(&choose_targets(&s, P0, vec![obj(rope)]));
    assert!(a.object(rope).is_none() && a.object(chalk).is_some());
    let b = settle(&choose_targets(&s, P0, vec![obj(chalk)]));
    assert!(b.object(chalk).is_none() && b.object(rope).is_some());
}

/// Greenbelt Radical: "Disguise {5}{G}{G}" and "When this creature is turned
/// face up, put a +1/+1 counter on each creature you control. Creatures you
/// control gain trample until end of turn." A creature that enters later
/// doesn't gain trample.
#[test]
fn greenbelt_radical_pumps_the_team_when_turned_face_up() {
    let s = Scenario::new()
        .hand(P0, &[GREENBELT_RADICAL, GRIZZLY_BEARS])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Green, 12)
        .build();
    let cub = bf(&s, P0, &BEAR_CUB);
    let giant = bf(&s, P1, &HILL_GIANT);
    let (s, down) = cast_disguised(&s, &GREENBELT_RADICAL);
    let s = settle(&turn_up(&s, down));
    assert_eq!(plus_counters(&s, cub), 1);
    assert_eq!(plus_counters(&s, down), 1);
    assert_eq!(plus_counters(&s, giant), 0);
    assert!(s.has_keyword(cub, Keyword::Trample) && s.has_keyword(down, Keyword::Trample));
    assert!(!s.has_keyword(giant, Keyword::Trample));
    assert_eq!((s.power(down), s.toughness(down)), (Some(5), Some(5)));
    let s = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    let late = bf(&s, P0, &GRIZZLY_BEARS);
    assert!(!s.has_keyword(late, Keyword::Trample), "arrived later");
}

/// Nervous Gardener: "Disguise {G}" and "When this creature is turned face
/// up, search your library for a land card with a basic land type, reveal it,
/// put it into your hand, then shuffle."
#[test]
fn nervous_gardener_fetches_a_land_with_a_basic_land_type() {
    let s = Scenario::new()
        .hand(P0, &[NERVOUS_GARDENER])
        .library(
            P0,
            &[GRIZZLY_BEARS, CITY_OF_BRASS, BREEDING_POOL, FOREST, SHOCK],
        )
        .mana(P0, ManaType::Green, 4)
        .build();
    let (s, down) = cast_disguised(&s, &NERVOUS_GARDENER);
    let s = turn_up(&s, down);
    let s = settle(&s);
    assert_eq!(candidates(&s), vec![BREEDING_POOL, FOREST]);
    let s = settle(&pick(&s, &BREEDING_POOL));
    assert!(s.find_in_hand(P0, &BREEDING_POOL).is_some());
    assert_eq!((s.power(down), s.toughness(down)), (Some(2), Some(2)));
    assert!(s.player(P0).mana_pool.is_empty(), "{{3}} then {{G}}");
}

/// Flourishing Bloom-Kin: "This creature gets +1/+1 for each Forest you
/// control.", "Disguise {4}{G}" and "When this creature is turned face up,
/// search your library for up to two Forest cards and reveal them. Put one of
/// them onto the battlefield tapped and the other into your hand, then
/// shuffle."
#[test]
fn flourishing_bloom_kin_grows_with_forests_and_fetches_two() {
    let s = Scenario::new()
        .battlefield(P0, &[FLOURISHING_BLOOM_KIN, FOREST, FOREST, ISLAND])
        .battlefield(P1, &[FOREST])
        .build();
    let kin = bf(&s, P0, &FLOURISHING_BLOOM_KIN);
    assert_eq!((s.power(kin), s.toughness(kin)), (Some(2), Some(2)));
    let s = Scenario::new()
        .hand(P0, &[FLOURISHING_BLOOM_KIN])
        .battlefield(P0, &[FOREST])
        .library(P0, &[FOREST, GRIZZLY_BEARS, ISLAND, FOREST])
        .mana(P0, ManaType::Green, 8)
        .build();
    let (s, down) = cast_disguised(&s, &FLOURISHING_BLOOM_KIN);
    let s = settle(&turn_up(&s, down));
    assert_eq!(candidates(&s), vec![FOREST, FOREST], "Forest cards only");
    let Some(Decision::EffectChoice {
        player,
        choice: EffectChoice::ChooseCards {
            candidates: found, ..
        },
        ..
    }) = s.pending.clone()
    else {
        unreachable!()
    };
    let s = choose(&s, player, found.clone());
    // Which one goes to the battlefield is chosen.
    let s = choose(&s, P0, vec![found[0]]);
    assert_eq!(
        s.permanents()
            .filter(|o| o.controller == P0 && o.card.oracle_id.as_ref() == Some(&FOREST))
            .count(),
        2
    );
    let new_forest = s
        .permanents()
        .find(|o| o.card.oracle_id.as_ref() == Some(&FOREST) && o.tapped)
        .unwrap();
    assert!(new_forest.tapped);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert_eq!(s.player(P0).library.len(), 2);
    // Now 2 Forests: 2/2 (face up).
    assert_eq!((s.power(down), s.toughness(down)), (Some(2), Some(2)));
}

/// Glint Weaver: "Reach" and "When this creature enters, distribute three
/// +1/+1 counters among one, two, or three target creatures, then you gain
/// life equal to the greatest toughness among creatures you control."
#[test]
fn glint_weaver_distributes_counters_then_gains_life() {
    let position = || {
        Scenario::new()
            .hand(P0, &[GLINT_WEAVER])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[HILL_GIANT])
            .mana(P0, ManaType::Green, 7)
            .build()
    };
    let s = position();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = resolve_top(&cast(&s, P0, &GLINT_WEAVER, vec![], Payment::from_pool()));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![obj(bears); 4]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "at most three"
    );
    let s = settle(&choose_targets(
        &s,
        P0,
        vec![obj(bears), obj(bears), obj(giant)],
    ));
    assert_eq!(plus_counters(&s, bears), 2);
    assert_eq!(plus_counters(&s, giant), 1);
    // Greatest toughness among creatures you control: Bears 2 + 2 = 4
    // (the opponent's Giant doesn't count).
    assert_eq!(s.player(P0).life, 24);
    assert!(s.has_keyword(bf(&s, P0, &GLINT_WEAVER), Keyword::Reach));
    // All three on one creature.
    let s = position();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(&s, P0, &GLINT_WEAVER, vec![], Payment::from_pool()));
    let s = settle(&choose_targets(&s, P0, vec![obj(bears); 3]));
    assert_eq!(plus_counters(&s, bears), 3);
    assert_eq!(s.player(P0).life, 25);
}
