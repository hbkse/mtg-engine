//! Star Trek (TRK): red cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// Q enters (cast from hand) over a library of lands and one Shock; returns
/// the state with its trigger resolved and the exiled Shock.
fn q_entered(hand: &[OracleId]) -> (GameState, ObjectId) {
    let s = Scenario::new()
        .hand(P0, &[Q_STACKING_THE_DECK])
        .hand(P0, hand)
        .library(P0, &[FOREST, FOREST, SHOCK, MOUNTAIN])
        .mana(P0, ManaType::Red, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &Q_STACKING_THE_DECK,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 1, "its enters trigger");
    let s = resolve_top(&s);
    let shock = *s
        .exile
        .iter()
        .find(|id| s.object(**id).unwrap().card.oracle_id.as_ref() == Some(&SHOCK))
        .expect("Shock exiled");
    (s, shock)
}

fn q_ability(s: &GameState, card: ObjectId) -> usize {
    s.abilities_of(card)
        .iter()
        .position(|a| matches!(a, Ability::Activated(_)))
        .expect("the granted ability")
}

/// Q's enters trigger exiles cards from the top until a nonland card, and
/// only that card gains the ability; the lands exiled before it don't.
#[test]
fn q_exiles_until_a_nonland_card_and_grants_it_the_ability() {
    let (s, shock) = q_entered(&[GRIZZLY_BEARS]);
    q_ability(&s, shock);
    for id in s.exile.iter().filter(|id| **id != shock) {
        assert!(
            !s.abilities_of(*id)
                .iter()
                .any(|a| matches!(a, Ability::Activated(_))),
            "a land exiled before it has no granted ability"
        );
    }
}

/// The exiled card's granted ability: exile a card from your hand to create
/// a copy you may cast (paying its cost); the card itself stays exiled and
/// may be used again.
#[test]
fn q_granted_ability_casts_a_copy_from_exile() {
    let (s, shock) = q_entered(&[GRIZZLY_BEARS]);
    let index = q_ability(&s, shock);
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let pay_bears = Payment {
        additional: vec![AdditionalCost::Exile(bears)],
        ..Payment::default()
    };
    assert!(activate(&s, P1, shock, index, vec![], pay_bears.clone()).is_err());
    let s = resolve_top(&activate(&s, P0, shock, index, vec![], pay_bears).unwrap());
    assert!(
        s.find_in_hand(P0, &GRIZZLY_BEARS).is_none(),
        "exiled as the cost"
    );
    let copy = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::CastCopy { copy, .. },
            ..
        }) => *copy,
        other => panic!("expected a cast-copy decision, got {other:?}"),
    };
    let s = resolve_top(
        &cast_from(&s, P0, copy, vec![Target::Player(P1)], Payment::from_pool()).unwrap(),
    );
    assert_eq!(s.player(P1).life, 18);
    assert!(s.exile.contains(&shock), "the card stays exiled");
}

/// Q's granted ability: only during your turn.
#[test]
fn q_granted_ability_only_during_your_turn() {
    let (s, shock) = q_entered(&[GRIZZLY_BEARS]);
    let index = q_ability(&s, shock);
    let mut theirs = s.clone();
    theirs.turn.active_player = P1;
    theirs.priority = Some(P0);
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let pay_bears = Payment {
        additional: vec![AdditionalCost::Exile(bears)],
        ..Payment::default()
    };
    assert!(activate(&theirs, P0, shock, index, vec![], pay_bears).is_err());
}

/// Q's granted ability needs a card in hand to exile.
#[test]
fn q_granted_ability_needs_a_card_to_exile() {
    let (s, shock) = q_entered(&[]);
    let index = q_ability(&s, shock);
    assert!(!queries::can_activate(&s, P0, shock, index));
    assert!(activate(&s, P0, shock, index, vec![], Payment::default()).is_err());
}

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

fn red(s: Scenario, n: u32) -> Scenario {
    s.mana(P0, ManaType::Red, n)
}

fn plus(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn quest() -> CounterKind {
    CounterKind::Named("quest".into())
}

fn resolve_all(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() {
        assert!(s.pending.is_none(), "unexpected decision {:?}", s.pending);
        s = resolve_top(&s);
    }
    s
}

fn try_mode(
    s: &GameState,
    card: &OracleId,
    targets: Vec<Target>,
    mode: usize,
) -> Result<GameState, InvalidAction> {
    let id = s.find_in_hand(P0, card).unwrap();
    apply(
        s,
        GameAction::cast(P0, id)
            .targets(targets)
            .payment(Payment::from_pool())
            .mode(Some(mode))
            .build(),
        &ApplyFlags::NONE,
    )
}

fn officers(s: &GameState) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == P0 && o.card.is_token && o.card.name == "Officer Token")
        .map(|o| o.id)
        .collect()
}

fn trigger_pending(s: &GameState) -> bool {
    matches!(
        s.pending,
        Some(Decision::TriggerTargets { .. }) | Some(Decision::TriggerMode { .. })
    )
}

/// Academy Instructor: "This creature gets +1/+0 for each Officer token you
/// control. Whenever you cast a noncreature spell, create a 1/1 red Officer
/// creature token."
#[test]
fn academy_instructor_counts_officer_tokens_and_makes_them() {
    let s = red(Scenario::new(), 1)
        .hand(P0, &[LIGHTNING_BOLT])
        .battlefield(P0, &[ACADEMY_INSTRUCTOR, TACTICAL_OFFICER])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let me = s.find_on_battlefield(P0, &ACADEMY_INSTRUCTOR).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    assert_eq!(s.power(me), Some(0), "a nontoken Officer doesn't count");
    let s = resolve_all(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![obj(angel)],
        Payment::from_pool(),
    ));
    assert_eq!(officers(&s).len(), 1);
    assert_eq!(s.power(me), Some(1));
    // A creature spell doesn't make one.
    let s = red(Scenario::new(), 3)
        .hand(P0, &[ACADEMY_INSTRUCTOR])
        .battlefield(P0, &[ACADEMY_INSTRUCTOR])
        .build();
    let s = cast(&s, P0, &ACADEMY_INSTRUCTOR, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1);
}

/// Beckett Mariner, Impetuous Ensign: "First strike. Reckless Behavior —
/// Whenever Beckett Mariner becomes tapped, put a promotion counter on her.
/// Then if there are three or more promotion counters on her, remove those
/// counters and she deals 2 damage to each opponent."
#[test]
fn beckett_mariner_promotes_then_burns_at_three_counters() {
    let promotion = || CounterKind::Named("promotion".into());
    let attack_with = |counters: u32| {
        let mut s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[BECKETT_MARINER_IMPETUOUS_ENSIGN]);
        if counters > 0 {
            s = s.counters(P0, &BECKETT_MARINER_IMPETUOUS_ENSIGN, promotion(), counters);
        }
        let s = s.build();
        let beckett = s
            .find_on_battlefield(P0, &BECKETT_MARINER_IMPETUOUS_ENSIGN)
            .unwrap();
        assert!(s.has_keyword(beckett, Keyword::FirstStrike));
        let s = resolve_all(&attack(&s, P0, &[beckett], P1));
        (
            s.player(P1).life,
            s.object(beckett).unwrap().counter(&promotion()),
        )
    };
    assert_eq!(attack_with(0), (20, 1));
    assert_eq!(attack_with(1), (20, 2));
    assert_eq!(attack_with(2), (18, 0), "removes all three, 2 damage");
}

/// Brazen Bluff: "Choose target noncreature spell an opponent controls. That
/// player may exile it. If they don't, you may cast a noncreature spell from
/// your hand without paying its mana cost."
#[test]
fn brazen_bluff_offers_the_exile_or_a_free_spell() {
    let position = |spell: &OracleId, targets: Vec<Target>| {
        let s = Scenario::new()
            .active_player(P1)
            .mana(P0, ManaType::Red, 2)
            .mana(P1, ManaType::Red, 1)
            .mana(P1, ManaType::Green, 2)
            .hand(P0, &[BRAZEN_BLUFF, SET_PHASERS_TO, SAVANNAH_LIONS])
            .hand(P1, std::slice::from_ref(spell))
            .battlefield(P0, &[BEAR_CUB])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build();
        let s = cast(&s, P1, spell, targets, Payment::from_pool());
        act(&s, GameAction::pass(P1))
    };
    let bolt = || position(&LIGHTNING_BOLT, vec![Target::Player(P0)]);
    let s = bolt();
    let target = s.stack.last().unwrap().source_object();
    let s = cast(
        &s,
        P0,
        &BRAZEN_BLUFF,
        vec![obj(target)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    // The opponent chooses whether to exile it.
    assert!(
        matches!(s.pending, Some(Decision::EffectChoice { player: P1, .. })),
        "{:?}",
        s.pending
    );
    let exiled_it = option(&s, P1, 1);
    exiled(&exiled_it, &LIGHTNING_BOLT);
    assert!(
        exiled_it.pending.is_none(),
        "no free spell when they exile it"
    );
    assert!(exiled_it.stack.is_empty());
    // They decline: I may cast a noncreature spell from hand for free.
    let declined = option(&s, P1, 0);
    assert!(
        declined.pending.is_some(),
        "{:?}: asks which spell to cast",
        declined.pending
    );
    let phasers = declined.find_in_hand(P0, &SET_PHASERS_TO).unwrap();
    let lions = declined.find_in_hand(P0, &SAVANNAH_LIONS).unwrap();
    assert!(
        cast_from(&declined, P0, lions, vec![], free()).is_err(),
        "a noncreature spell"
    );
    let bear = declined.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let cast_free = apply(
        &declined,
        GameAction::cast(P0, phasers)
            .targets(vec![obj(bear)])
            .payment(free())
            .mode(Some(0))
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    assert_eq!(cast_free.stack.len(), 2);
    // A creature spell can't be targeted.
    let creature = position(&GRIZZLY_BEARS, vec![]);
    let spell = creature.stack.last().unwrap().source_object();
    assert!(
        try_cast(
            &creature,
            P0,
            &BRAZEN_BLUFF,
            vec![obj(spell)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Rules 601.2b-c / 716.3 (Adventure): "a noncreature spell" is the spell
/// as proposed, so Bonecrusher Giant's Stomp (an instant Adventure) can be
/// cast free, and the Giant (a creature spell) can't.
#[test]
fn brazen_bluff_casts_an_adventure_creatures_noncreature_half() {
    let s = Scenario::new()
        .active_player(P1)
        .mana(P0, ManaType::Red, 2)
        .mana(P1, ManaType::Red, 1)
        .hand(P0, &[BRAZEN_BLUFF, BONECRUSHER_GIANT_STOMP, SET_PHASERS_TO])
        .hand(P1, &[LIGHTNING_BOLT])
        .battlefield(P0, &[BEAR_CUB])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let s = act(&s, GameAction::pass(P1));
    let bolt = s.stack.last().unwrap().source_object();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BRAZEN_BLUFF,
        vec![obj(bolt)],
        Payment::from_pool(),
    ));
    let declined = option(&s, P1, 0);
    let giant = declined.find_in_hand(P0, &BONECRUSHER_GIANT_STOMP).unwrap();
    assert!(
        cast_from(&declined, P0, giant, vec![], free()).is_err(),
        "the Giant is a creature spell"
    );
    let stomp = cast_adventure(&declined, P0, giant, vec![Target::Player(P1)], free())
        .expect("Stomp is a noncreature spell");
    assert_eq!(stomp.stack.len(), 2, "Stomp above the bolt");
    // "A noncreature spell": only one.
    let phasers = stomp.find_in_hand(P0, &SET_PHASERS_TO).unwrap();
    let bear = stomp.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(
        apply(
            &stomp,
            GameAction::cast(P0, phasers)
                .targets(vec![obj(bear)])
                .payment(free())
                .mode(Some(0))
                .build(),
            &ApplyFlags::NONE,
        )
        .is_err(),
        "one spell only"
    );
}

/// Cantankerous Captain: "At the beginning of combat on your turn, target
/// creature you control gets +1/+0 until end of turn. Then that creature
/// gains menace until end of turn if creatures you control have total power
/// 8 or greater."
#[test]
fn cantankerous_captain_grants_menace_at_total_power_eight() {
    let run = |others: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, &[CANTANKEROUS_CAPTAIN])
            .battlefield(P0, others)
            .build();
        let captain = s.find_on_battlefield(P0, &CANTANKEROUS_CAPTAIN).unwrap();
        let s = advance_until(&s, trigger_pending);
        let s = resolve_top(&choose_targets(&s, P0, vec![obj(captain)]));
        (s.power(captain), s.has_keyword(captain, Keyword::Menace))
    };
    // 2 + 4 = 6, 7 after the pump.
    assert_eq!(run(&[SERRA_ANGEL]), (Some(3), false));
    // 2 + 4 + 1 = 7, 8 after the pump: counted after the +1/+0.
    assert_eq!(run(&[SERRA_ANGEL, FEDERATION_PROBE]), (Some(3), true));
    assert_eq!(run(&[SERRA_ANGEL, SERRA_ANGEL]), (Some(3), true));
}

/// Captain James T. Kirk: "Whenever Captain Kirk enters or attacks, choose
/// one. If you have no cards in hand, choose one or more instead. —
/// Discard a card, then draw a card. — Create a 1/1 red Officer creature
/// token. — Creatures you control get +1/+0 until end of turn."
#[test]
fn captain_kirk_chooses_one_or_more_with_an_empty_hand() {
    let kirk_enters = |hand: &[OracleId]| {
        let s = red(Scenario::new(), 3)
            .hand(P0, &[CAPTAIN_JAMES_T_KIRK])
            .hand(P0, hand)
            .battlefield(P0, &[BEAR_CUB])
            .unknown_library(P0, 5)
            .build();
        resolve_top(&cast(
            &s,
            P0,
            &CAPTAIN_JAMES_T_KIRK,
            vec![],
            Payment::from_pool(),
        ))
    };
    // A card in hand: exactly one mode.
    let s = kirk_enters(&[FOREST]);
    assert!(matches!(s.pending, Some(Decision::TriggerMode { .. })));
    let s = resolve_all(&option(&s, P0, 1));
    assert_eq!(officers(&s).len(), 1);
    let s = kirk_enters(&[FOREST]);
    let s = resolve_all(&option(&s, P0, 2));
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!(s.power(bear), Some(3));
    // No cards in hand: one or more.
    let s = kirk_enters(&[]);
    let s = option(&option(&s, P0, 1), P0, 2);
    let s = if matches!(s.pending, Some(Decision::TriggerMode { .. })) {
        // Stop choosing: the option after the last mode.
        let stop = match &s.pending {
            Some(Decision::TriggerMode { choose_none, .. }) => choose_none.unwrap(),
            _ => unreachable!(),
        };
        option(&s, P0, stop)
    } else {
        s
    };
    let s = resolve_all(&s);
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!(officers(&s).len(), 1);
    assert_eq!(s.power(bear), Some(3));
}

/// Captain Kirk: it triggers when he attacks too.
#[test]
fn captain_kirk_triggers_when_attacking() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[CAPTAIN_JAMES_T_KIRK])
        .hand(P0, &[FOREST])
        .build();
    let kirk = s.find_on_battlefield(P0, &CAPTAIN_JAMES_T_KIRK).unwrap();
    let s = attack(&s, P0, &[kirk], P1);
    assert!(matches!(s.pending, Some(Decision::TriggerMode { .. })));
    let s = resolve_all(&option(&s, P0, 2));
    assert_eq!(s.power(kirk), Some(3));
}

/// Captain Michael Burnham (and Erica Ortegas): "Landfall — Whenever a land
/// you control enters, Captain Burnham deals 1 damage to each opponent. If
/// this is the second time this ability has resolved this turn, put a +1/+1
/// counter on Captain Burnham." / "Whenever Erica Ortegas becomes tapped,
/// you may put a land card from your hand onto the battlefield. If you do,
/// return a land you control to its owner's hand at the beginning of the
/// next end step."
#[test]
fn burnham_grows_on_the_second_landfall_and_erica_cycles_a_land() {
    let s = Scenario::new()
        .battlefield(P0, &[CAPTAIN_MICHAEL_BURNHAM, ERICA_ORTEGAS_PLUCKY_PILOT])
        .hand(P0, &[PLAINS, FOREST])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let burnham = s.find_on_battlefield(P0, &CAPTAIN_MICHAEL_BURNHAM).unwrap();
    let erica = s
        .find_on_battlefield(P0, &ERICA_ORTEGAS_PLUCKY_PILOT)
        .unwrap();
    assert!(s.has_keyword(burnham, Keyword::Trample));
    let s = resolve_all(&play_land(&s, P0, &PLAINS));
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(plus(&s, burnham), 0, "the first time");
    // Erica becomes tapped (attacking): the Forest from hand is a second land.
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = resolve_top(&attack(&s, P0, &[erica], P1));
    assert!(
        matches!(s.pending, Some(Decision::EffectChoice { .. })),
        "{:?}",
        s.pending
    );
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    let s = resolve_all(&s);
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(plus(&s, burnham), 1, "the second time this turn");
    // At the end step a land you control returns to hand.
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let lands_before = s
        .permanents()
        .filter(|o| {
            o.controller == P0
                && o.card.name != "Captain Michael Burnham"
                && o.card.types.contains(&CardType::Land)
        })
        .count();
    assert_eq!(lands_before, 2);
    let s = resolve_top(&s);
    let s = if s.pending.is_some() {
        let land = s.find_on_battlefield(P0, &FOREST).unwrap();
        choose(&s, P0, vec![land])
    } else {
        s
    };
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Captain's Tutelage: "Flash. Enchant creature. When this Aura enters,
/// enchanted creature gains first strike until end of turn. Enchanted
/// creature gets +2/+0."
#[test]
fn captains_tutelage_pumps_with_flash_and_first_strike() {
    let s = red(Scenario::new(), 2)
        .active_player(P1)
        .hand(P0, &[CAPTAINS_TUTELAGE])
        .battlefield(P0, &[BEAR_CUB])
        .build();
    let s = if s.priority == Some(P1) {
        act(&s, GameAction::pass(P1))
    } else {
        s
    };
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_all(&cast(
        &s,
        P0,
        &CAPTAINS_TUTELAGE,
        vec![obj(bear)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(bear), Some(4));
    assert!(s.has_keyword(bear, Keyword::FirstStrike));
}

/// D-7 Battle Cruiser: "Station. 3+ | At the beginning of combat on your
/// turn, create a 2/1 red Klingon Warrior creature token with haste.
/// Sacrifice it at the beginning of the next end step. 8+ | Flying"
#[test]
fn d7_battle_cruiser_makes_a_temporary_warrior_from_three_charge() {
    let position = |counters: u32| {
        let mut s = Scenario::new().battlefield(P0, &[D_7_BATTLE_CRUISER]);
        if counters > 0 {
            s = s.counters(
                P0,
                &D_7_BATTLE_CRUISER,
                mtg_engine::mechanics::station::charge(),
                counters,
            );
        }
        s.build()
    };
    let s = advance_until(&position(2), |s| s.turn.step == Step::EndOfCombat);
    assert!(
        s.permanents()
            .all(|o| o.card.name != "Klingon Warrior Token"),
        "below 3"
    );
    let s = advance_until(&position(3), |s| {
        s.turn.step == Step::BeginningOfCombat && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    let warrior = s
        .permanents()
        .find(|o| o.card.name == "Klingon Warrior Token")
        .map(|o| o.id)
        .unwrap();
    assert_eq!((s.power(warrior), s.toughness(warrior)), (Some(2), Some(1)));
    assert!(s.has_keyword(warrior, Keyword::Haste));
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert!(
        s.permanents()
            .all(|o| o.card.name != "Klingon Warrior Token"),
        "sacrificed at the end step"
    );
}

/// Dahar Master: "When this creature enters, you may sacrifice another
/// nonland permanent. When you do, this creature deals 2 damage to any
/// target."
#[test]
fn dahar_master_sacrifices_for_two_damage() {
    let position = || {
        red(Scenario::new(), 4)
            .hand(P0, &[DAHAR_MASTER])
            .battlefield(P0, &[BEAR_CUB, FOREST])
            .battlefield(P1, &[SERRA_ANGEL])
            .build()
    };
    let s = position();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let s = resolve_top(&cast(&s, P0, &DAHAR_MASTER, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![forest]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "a nonland permanent"
    );
    let s = choose(&s, P0, vec![bear]);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!(s.player(P1).life, 18);
    let _ = angel;
    // Declining: no damage and no target.
    let s = position();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &DAHAR_MASTER,
        vec![],
        Payment::from_pool(),
    )));
    let s = choose(&s, P0, vec![]);
    assert!(s.pending.is_none() && s.stack.is_empty());
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
}

/// Dominion Infiltration: "Choose X target creatures your opponents control.
/// For each of them, create a token that's a copy of that creature, except
/// it has changeling. Those tokens gain haste. Exile those tokens at the
/// beginning of the next end step."
#[test]
fn dominion_infiltration_copies_opposing_creatures_for_a_turn() {
    let s = red(Scenario::new(), 5)
        .hand(P0, &[DOMINION_INFILTRATION])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL, SAVANNAH_LIONS])
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let id = s.find_in_hand(P0, &DOMINION_INFILTRATION).unwrap();
    let cast_x = |targets: Vec<Target>, x: u32| {
        apply(
            &s,
            GameAction::cast(P0, id)
                .targets(targets)
                .x(x)
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(cast_x(vec![obj(angel)], 2).is_err(), "exactly X targets");
    assert!(
        cast_x(vec![obj(bear), obj(angel)], 2).is_err(),
        "opponents'"
    );
    let after = resolve_top(&cast_x(vec![obj(angel), obj(lions)], 2).unwrap());
    let copies: Vec<ObjectId> = after
        .permanents()
        .filter(|o| o.controller == P0 && o.card.is_token)
        .map(|o| o.id)
        .collect();
    assert_eq!(copies.len(), 2);
    for &c in &copies {
        assert!(after.has_keyword(c, Keyword::Haste));
        assert!(
            after.characteristics(c).unwrap().has_subtype("Goblin"),
            "changeling"
        );
    }
    assert!(
        copies
            .iter()
            .any(|&c| after.has_keyword(c, Keyword::Flying)),
        "a copy of the Angel"
    );
    // The originals are untouched; the tokens are exiled at the end step.
    assert!(after.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
    let end = advance_until(&after, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let end = resolve_top(&end);
    assert!(
        end.permanents()
            .all(|o| !(o.controller == P0 && o.card.is_token))
    );
}

/// Encounter the Unknown: "Choose one — Come in Peace: exile the top two
/// cards of your library. Until the end of your next turn, you may play
/// those cards. Shoot to Kill: 2 damage to each creature and each player."
#[test]
fn encounter_the_unknown_exiles_for_play_or_burns_everything() {
    let s = red(Scenario::new(), 3)
        .hand(P0, &[ENCOUNTER_THE_UNKNOWN])
        .battlefield(P0, &[BEAR_CUB, SERRA_ANGEL])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .library(P0, &[PLAINS, FOREST, ISLAND])
        .unknown_library(P1, 3)
        .build();
    let a = resolve_top(&try_mode(&s, &ENCOUNTER_THE_UNKNOWN, vec![], 0).unwrap());
    let plains = exiled(&a, &PLAINS);
    exiled(&a, &FOREST);
    assert_eq!(a.player(P0).library.len(), 1);
    let played = act(&a, GameAction::play_land(P0, plains).build());
    assert!(played.find_on_battlefield(P0, &PLAINS).is_some());
    let b = resolve_top(&try_mode(&s, &ENCOUNTER_THE_UNKNOWN, vec![], 1).unwrap());
    assert_eq!(b.player(P0).life, 18);
    assert_eq!(b.player(P1).life, 18);
    assert!(b.find_on_battlefield(P0, &BEAR_CUB).is_none());
    assert!(b.find_on_battlefield(P1, &SAVANNAH_LIONS).is_none());
    let angel = b.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    assert_eq!(b.object(angel).unwrap().damage, 2);
}

/// Exploratory Mission: "Landfall — Whenever a land you control enters, put a
/// quest counter on this enchantment. Then exile cards from the top of your
/// library until you exile a nonland card. You may play that card this turn.
/// If this enchantment has five or more quest counters on it, add {R}{R}."
#[test]
fn exploratory_mission_digs_and_adds_mana_at_five_counters() {
    let position = |counters: u32| {
        let mut s = Scenario::new()
            .hand(P0, &[PLAINS])
            .battlefield(P0, &[EXPLORATORY_MISSION])
            .library(P0, &[FOREST, SWAMP, BEAR_CUB, ISLAND, ISLAND]);
        if counters > 0 {
            s = s.counters(P0, &EXPLORATORY_MISSION, quest(), counters);
        }
        s.build()
    };
    let s = resolve_all(&play_land(&position(0), P0, &PLAINS));
    let mission = s.find_on_battlefield(P0, &EXPLORATORY_MISSION).unwrap();
    assert_eq!(s.object(mission).unwrap().counter(&quest()), 1);
    assert_eq!(s.player(P0).mana_pool.total(), 0);
    let bear = exiled(&s, &BEAR_CUB);
    exiled(&s, &FOREST);
    exiled(&s, &SWAMP);
    assert_eq!(s.player(P0).library.len(), 2);
    // "You may play that card this turn": the Bear needs {1}{G}.
    assert!(
        cast_from(&s, P0, bear, vec![], Payment::from_pool()).is_err(),
        "no mana"
    );
    // Five counters: add {R}{R}.
    let s = resolve_all(&play_land(&position(4), P0, &PLAINS));
    assert_eq!(s.player(P0).mana_pool.total(), 2);
}

/// Genesis Effect: "Genesis Effect deals 6 damage to target creature.
/// Destroy target land you control. Create a tapped Planet land token named
/// New Planet with "{T}: Add one mana of any color.""
#[test]
fn genesis_effect_burns_a_creature_and_swaps_a_land() {
    let s = red(Scenario::new(), 5)
        .hand(P0, &[GENESIS_EFFECT])
        .battlefield(P0, &[FOREST])
        .battlefield(P1, &[SERRA_ANGEL, MOUNTAIN])
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let their_land = s.find_on_battlefield(P1, &MOUNTAIN).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &GENESIS_EFFECT,
            vec![obj(angel), obj(their_land)],
            Payment::from_pool()
        )
        .is_err(),
        "a land you control"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &GENESIS_EFFECT,
        vec![obj(angel), obj(forest)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert!(s.find_on_battlefield(P0, &FOREST).is_none());
    let planet = s
        .permanents()
        .find(|o| o.controller == P0 && o.card.is_token && o.card.name == "New Planet")
        .unwrap();
    assert!(planet.tapped);
    assert!(s.characteristics(planet.id).unwrap().has_subtype("Planet"));
}

/// Horta: "Trample. Basic landcycling {2}"
#[test]
fn horta_tramples_and_cycles_for_a_basic_land() {
    let s = red(Scenario::new(), 2)
        .hand(P0, &[HORTA])
        .battlefield(P0, &[HORTA])
        .library(P0, &[SERRA_ANGEL, FOREST])
        .build();
    let on_bf = s.find_on_battlefield(P0, &HORTA).unwrap();
    assert!(s.has_keyword(on_bf, Keyword::Trample));
    let me = s.find_in_hand(P0, &HORTA).unwrap();
    let i = s
        .abilities_of(me)
        .iter()
        .position(|a| matches!(a, Ability::Cycling { .. }))
        .unwrap();
    let s = resolve_top(&activate(&s, P0, me, i, vec![], Payment::from_pool()).unwrap());
    let forest = s.player(P0).library[1];
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Infinite Diversity: "Federation — Exile target instant or sorcery card
/// from your graveyard. Copy that card X times, where X is the number of
/// creature types among non-Borg creatures you control. You may cast the
/// copies without paying their mana costs. Exile Infinite Diversity."
#[test]
fn infinite_diversity_casts_one_copy_per_creature_type() {
    let s = red(Scenario::new(), 9)
        .hand(P0, &[INFINITE_DIVERSITY])
        .graveyard(P0, &[LIGHTNING_BOLT, BEAR_CUB])
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS, VEXING_DRONE])
        .build();
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let bear_card = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &INFINITE_DIVERSITY,
            vec![obj(bear_card)],
            Payment::from_pool()
        )
        .is_err(),
        "an instant or sorcery card"
    );
    let mut s = resolve_top(&cast(
        &s,
        P0,
        &INFINITE_DIVERSITY,
        vec![obj(bolt)],
        Payment::from_pool(),
    ));
    // Bear and Cat (the Borg is ignored): two copies, each cast at a target.
    exiled(&s, &LIGHTNING_BOLT);
    let mut casts = 0;
    while let Some(Decision::EffectChoice {
        choice: EffectChoice::CastCopy { copy, .. },
        ..
    }) = &s.pending
    {
        s = cast_from(&s, P0, *copy, vec![Target::Player(P1)], free()).unwrap();
        casts += 1;
    }
    s = resolve_all(&s);
    assert_eq!(casts, 2, "one copy per creature type");
    assert_eq!(s.player(P1).life, 14, "two Lightning Bolts");
    // Infinite Diversity itself is exiled, not in the graveyard.
    assert!(s.find_in_graveyard(P0, &INFINITE_DIVERSITY).is_none());
    exiled(&s, &INFINITE_DIVERSITY);
}

/// Khaaaaaaaaaaaannn!: "deals twice X damage to target creature. If that
/// creature would die this turn, exile it instead."
#[test]
fn khaaaaaaaaaaaannn_deals_double_x_and_exiles() {
    let s = red(Scenario::new(), 6)
        .hand(P0, &[KHAAAAAAAAAAAANNN])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let lethal = resolve_top(&cast_x(
        &s,
        P0,
        &KHAAAAAAAAAAAANNN,
        vec![obj(angel)],
        2,
        Payment::from_pool(),
    ));
    assert!(lethal.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert!(lethal.find_in_graveyard(P1, &SERRA_ANGEL).is_none());
    exiled(&lethal, &SERRA_ANGEL);
    let survives = resolve_top(&cast_x(
        &s,
        P0,
        &KHAAAAAAAAAAAANNN,
        vec![obj(angel)],
        1,
        Payment::from_pool(),
    ));
    assert_eq!(survives.object(angel).unwrap().damage, 2);
}

/// Khan, Despot by Design: "Trample. When Khan enters, he deals 1 damage to
/// each opponent and each creature your opponents control."
#[test]
fn khan_damages_each_opponent_and_their_creatures() {
    let s = red(Scenario::new(), 5)
        .hand(P0, &[KHAN_DESPOT_BY_DESIGN])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS, SERRA_ANGEL])
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_all(&cast(
        &s,
        P0,
        &KHAN_DESPOT_BY_DESIGN,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P0).life, 20);
    assert!(s.find_on_battlefield(P1, &SAVANNAH_LIONS).is_none());
    assert_eq!(s.object(angel).unwrap().damage, 1);
    assert_eq!(s.object(bear).unwrap().damage, 0);
}

fn token(id: &OracleId) -> CardDefinition {
    cards::token(id).unwrap()
}

fn count_of(s: &GameState, p: PlayerId, id: &OracleId) -> usize {
    s.permanents()
        .filter(|o| o.controller == p && o.card.oracle_id.as_ref() == Some(id))
        .count()
}

fn in_hand(s: &GameState, p: PlayerId, id: &OracleId) -> usize {
    s.player(p)
        .hand
        .iter()
        .filter(|h| s.object(**h).unwrap().card.oracle_id.as_ref() == Some(id))
        .count()
}

/// Resolves the stack until it is empty or a decision is pending.
fn drain(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn cast_on(s: &GameState, card: &OracleId, target: Target) -> GameState {
    drain(&cast(s, P0, card, vec![target], Payment::from_pool()))
}

fn blocks(
    s: &GameState,
    blocker: ObjectId,
    attacker: ObjectId,
) -> Result<GameState, InvalidAction> {
    apply(
        s,
        GameAction::declare_blockers(P1, vec![BlockDeclaration { blocker, attacker }]).build(),
        &ApplyFlags::NONE,
    )
}

/// La'An Noonien-Singh, Security: "Whenever you attack while creatures you
/// control have total power 8 or greater, target creature can't block this
/// turn."
#[test]
fn laan_makes_a_creature_unable_to_block_at_total_power_eight() {
    let s = Scenario::new()
        .battlefield(P0, &[LAAN_NOONIEN_SINGH_SECURITY, SHIVAN_DRAGON])
        .battlefield(P1, &[BEAR_CUB, GRIZZLY_BEARS])
        .unknown_library(P1, 5)
        .build();
    let laan = s
        .find_on_battlefield(P0, &LAAN_NOONIEN_SINGH_SECURITY)
        .unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let grizzly = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let a = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let a = attack(&a, P0, &[laan], P1);
    let a = drain(&choose_targets(&a, P0, vec![obj(bear)]));
    let a = advance_until(&a, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(blocks(&a, bear, laan).is_err(), "can't block");
    assert!(blocks(&a, grizzly, laan).is_ok());
    // Below eight: no trigger.
    let small = Scenario::new()
        .battlefield(P0, &[LAAN_NOONIEN_SINGH_SECURITY])
        .unknown_library(P1, 5)
        .build();
    let laan = small
        .find_on_battlefield(P0, &LAAN_NOONIEN_SINGH_SECURITY)
        .unwrap();
    let a = advance_until(&small, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let a = attack(&a, P0, &[laan], P1);
    assert!(a.stack.is_empty());
}

/// Lwaxana Troi, Charming Guest: "{2}, {T}: Choose another target creature
/// you control. For as long as Lwaxana Troi remains tapped, if a triggered
/// ability of that creature triggers, that ability triggers an additional
/// time."
#[test]
fn lwaxana_troi_doubles_a_creatures_triggers_while_she_stays_tapped() {
    let s = Scenario::new()
        .mana(P0, ManaType::Colorless, 2)
        .battlefield(P0, &[LWAXANA_TROI_CHARMING_GUEST, PLANETARY_PATROL])
        .hand(P0, &[PLAINS])
        .build();
    let lwaxana = s
        .find_on_battlefield(P0, &LWAXANA_TROI_CHARMING_GUEST)
        .unwrap();
    let patrol = s.find_on_battlefield(P0, &PLANETARY_PATROL).unwrap();
    assert!(
        activate(
            &s,
            P0,
            lwaxana,
            ability_index(&s, lwaxana, "additional time"),
            vec![obj(lwaxana)],
            Payment::from_pool()
        )
        .is_err(),
        "another creature"
    );
    let i = ability_index(&s, lwaxana, "additional time");
    let c = resolve_top(
        &activate(&s, P0, lwaxana, i, vec![obj(patrol)], Payment::from_pool()).unwrap(),
    );
    let c = drain(&play_land(&c, P0, &PLAINS));
    assert_eq!(c.power(patrol), Some(4), "two landfall triggers: +2/+2");
    // Without her ability, one trigger.
    let plain = Scenario::new()
        .battlefield(P0, &[PLANETARY_PATROL])
        .hand(P0, &[PLAINS])
        .build();
    let patrol = plain.find_on_battlefield(P0, &PLANETARY_PATROL).unwrap();
    let c = drain(&play_land(&plain, P0, &PLAINS));
    assert_eq!(c.power(patrol), Some(3));
}

/// Lwaxana Troi: the effect lasts only "for as long as Lwaxana Troi remains
/// tapped" (rule 611.2b): once she untaps it ends, tapping her again
/// doesn't bring it back, and if she untaps before the ability resolves it
/// does nothing.
#[test]
fn lwaxana_troi_ends_when_she_untaps() {
    let s = Scenario::new()
        .mana(P0, ManaType::Colorless, 3)
        .mana(P0, ManaType::White, 3)
        .battlefield(P0, &[LWAXANA_TROI_CHARMING_GUEST, PLANETARY_PATROL])
        .hand(P0, &[PLAINS, ACROBATIC_LEAP, PRESSURE_POINT])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let lwaxana = s
        .find_on_battlefield(P0, &LWAXANA_TROI_CHARMING_GUEST)
        .unwrap();
    let patrol = s.find_on_battlefield(P0, &PLANETARY_PATROL).unwrap();
    let i = ability_index(&s, lwaxana, "additional time");
    let activated = activate(&s, P0, lwaxana, i, vec![obj(patrol)], Payment::from_pool()).unwrap();
    let landfall = |s: &GameState| drain(&play_land(s, P0, &PLAINS)).power(patrol);
    // Untapped (Acrobatic Leap: "Untap it.") after the ability resolved.
    let doubled = resolve_top(&activated);
    assert!(doubled.object(lwaxana).unwrap().tapped);
    let untapped = cast_on(&doubled, &ACROBATIC_LEAP, obj(lwaxana));
    assert!(!untapped.object(lwaxana).unwrap().tapped);
    assert_eq!(landfall(&untapped), Some(3), "one landfall trigger");
    // Tapped again (Pressure Point): still one.
    let retapped = cast_on(&untapped, &PRESSURE_POINT, obj(lwaxana));
    assert!(retapped.object(lwaxana).unwrap().tapped);
    assert_eq!(landfall(&retapped), Some(3), "not revived");
    // Untapped in response: the ability does nothing.
    let leap = cast(
        &activated,
        P0,
        &ACROBATIC_LEAP,
        vec![obj(lwaxana)],
        Payment::from_pool(),
    );
    let s = resolve_top(&leap);
    assert!(!s.object(lwaxana).unwrap().tapped);
    let s = resolve_top(&s);
    assert!(s.stack.is_empty());
    assert_eq!(landfall(&s), Some(3), "the effect never began");
}

/// Munitions Enthusiast: "Trample. When this creature dies, it deals 1 damage
/// to any target."
#[test]
fn munitions_enthusiast_pings_when_it_dies() {
    let s = red(Scenario::new(), 1)
        .battlefield(P0, &[MUNITIONS_ENTHUSIAST])
        .hand(P0, &[SHOCK])
        .build();
    let me = s.find_on_battlefield(P0, &MUNITIONS_ENTHUSIAST).unwrap();
    assert!(s.has_keyword(me, Keyword::Trample));
    let c = resolve_top(&cast(&s, P0, &SHOCK, vec![obj(me)], Payment::from_pool()));
    let c = drain(&choose_targets(&c, P0, vec![Target::Player(P1)]));
    assert_eq!(c.player(P1).life, 19);
}

/// The Naked Time: "I — Search your library for a basic Mountain card, put it
/// onto the battlefield tapped, then shuffle. II — Whenever a creature you
/// control enters this turn, put a +1/+1 counter on it and it gains haste
/// until end of turn. III — Sacrifice a land."
#[test]
fn the_naked_time_runs_its_three_chapters() {
    let mut deck = vec![MOUNTAIN, SHOCK];
    deck.extend(vec![PLAINS; 12]);
    let s = red(Scenario::new(), 2)
        .battlefield(P0, &[FOREST, FOREST])
        .hand(P0, &[THE_NAKED_TIME, GRIZZLY_BEARS, GRIZZLY_BEARS])
        .library(P0, &deck)
        .unknown_library(P1, 12)
        .build();
    let c = resolve_top(&cast(&s, P0, &THE_NAKED_TIME, vec![], Payment::from_pool()));
    let c = resolve_top(&c);
    let mountain = find_in_library(&c, P0, &MOUNTAIN).unwrap();
    let c = choose(&c, P0, vec![mountain]);
    let m = c.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    assert!(c.object(m).unwrap().tapped, "enters tapped");
    // Chapter II next turn: creatures entering get a counter and haste.
    let c = advance_until(&c, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain && s.stack.len() == 1
    });
    let c = resolve_top(&c);
    let forests = c.find_all_on_battlefield(P0, &FOREST);
    let c = drain(&cast(
        &c,
        P0,
        &GRIZZLY_BEARS,
        vec![],
        Payment::tap(&forests),
    ));
    let bears = c.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(plus(&c, bears), 1);
    assert!(c.has_keyword(bears, Keyword::Haste));
    // Chapter III: sacrifice a land.
    let c = advance_until(&c, |s| {
        s.turn.number == 5 && s.turn.step == Step::PrecombatMain && s.stack.len() == 1
    });
    let lands = |s: &GameState| {
        s.permanents()
            .filter(|o| {
                o.controller == P0 && s.characteristics(o.id).unwrap().has_type(CardType::Land)
            })
            .count()
    };
    let before = lands(&c);
    let c = resolve_top(&c);
    let victim = c.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let c = choose(&c, P0, vec![victim]);
    assert_eq!(lands(&c), before - 1);
}

/// Pah-Wraith: "First strike, haste. Whenever this creature attacks, creatures
/// you control get +X/+0 until end of turn, where X is the number of
/// differently named lands you control."
#[test]
fn pah_wraith_pumps_the_team_by_land_names() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[PAH_WRAITH, BEAR_CUB, PLAINS, PLAINS, ISLAND, MOUNTAIN],
        )
        .unknown_library(P1, 5)
        .build();
    let pah = s.find_on_battlefield(P0, &PAH_WRAITH).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(s.has_keyword(pah, Keyword::FirstStrike) && s.has_keyword(pah, Keyword::Haste));
    let a = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let a = drain(&attack(&a, P0, &[pah], P1));
    assert_eq!(a.power(pah), Some(7));
    assert_eq!(a.power(bear), Some(5));
}

/// Perils of the Past: "Choose one — Use the Relic — Target creature gets
/// +3/+2 until end of turn. / Destroy the Relic — Destroy target artifact."
#[test]
fn perils_of_the_past_pumps_or_destroys_an_artifact() {
    let s = red(Scenario::new(), 4)
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SWIFTFOOT_BOOTS])
        .hand(P0, &[PERILS_OF_THE_PAST, PERILS_OF_THE_PAST])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let boots = s.find_on_battlefield(P1, &SWIFTFOOT_BOOTS).unwrap();
    let c = resolve_top(&cast_mode(
        &s,
        P0,
        &PERILS_OF_THE_PAST,
        vec![obj(bear)],
        Payment::from_pool(),
        Some(0),
    ));
    assert_eq!((c.power(bear), c.toughness(bear)), (Some(5), Some(4)));
    let c = resolve_top(&cast_mode(
        &s,
        P0,
        &PERILS_OF_THE_PAST,
        vec![obj(boots)],
        Payment::from_pool(),
        Some(1),
    ));
    assert!(c.find_on_battlefield(P1, &SWIFTFOOT_BOOTS).is_none());
}

/// Planetary Bombardment: "... deals 2 damage to target creature. ... deals 4
/// damage to that creature instead if a creature died this turn."
#[test]
fn planetary_bombardment_deals_four_after_a_death() {
    let base = red(Scenario::new(), 1)
        .battlefield(P1, &[SHIVAN_DRAGON])
        .hand(P0, &[PLANETARY_BOMBARDMENT]);
    let s = base.clone().build();
    let dragon = s.find_on_battlefield(P1, &SHIVAN_DRAGON).unwrap();
    let c = cast_on(&s, &PLANETARY_BOMBARDMENT, obj(dragon));
    assert_eq!(c.object(dragon).unwrap().damage, 2);
    let s = base.creature_died_this_turn(true).build();
    let dragon = s.find_on_battlefield(P1, &SHIVAN_DRAGON).unwrap();
    let c = cast_on(&s, &PLANETARY_BOMBARDMENT, obj(dragon));
    assert_eq!(c.object(dragon).unwrap().damage, 4);
}

/// Planetary Patrol: "Landfall — Whenever a land you control enters, this
/// creature gets +1/+1 until end of turn."
#[test]
fn planetary_patrol_grows_on_landfall() {
    let s = Scenario::new()
        .battlefield(P0, &[PLANETARY_PATROL])
        .hand(P0, &[PLAINS])
        .build();
    let patrol = s.find_on_battlefield(P0, &PLANETARY_PATROL).unwrap();
    let c = drain(&play_land(&s, P0, &PLAINS));
    assert_eq!((c.power(patrol), c.toughness(patrol)), (Some(3), Some(3)));
}

/// Plasma Cascade: "... deals 3 damage to any target. You may discard a card.
/// If you do, draw a card."
#[test]
fn plasma_cascade_loots_only_if_you_discard() {
    let s = red(Scenario::new(), 3)
        .hand(P0, &[PLASMA_CASCADE, SHOCK])
        .library(P0, &[PLAINS])
        .build();
    let c = resolve_top(&cast(
        &s,
        P0,
        &PLASMA_CASCADE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(c.player(P1).life, 17);
    let shock = c.find_in_hand(P0, &SHOCK).unwrap();
    let discarded = choose(&c, P0, vec![shock]);
    assert_eq!(in_hand(&discarded, P0, &PLAINS), 1);
    assert!(discarded.find_in_graveyard(P0, &SHOCK).is_some());
    let declined = choose(&c, P0, vec![]);
    assert_eq!(in_hand(&declined, P0, &PLAINS), 0);
    assert_eq!(in_hand(&declined, P0, &SHOCK), 1);
}

/// Quark, Humble Proprietor: "You can't sacrifice Treasure tokens. At the
/// beginning of each upkeep, create a Treasure token."
#[test]
fn quark_makes_treasure_each_upkeep_and_forbids_sacrificing_them() {
    let s = Scenario::new()
        .step(Step::End)
        .battlefield(P0, &[QUARK_HUMBLE_PROPRIETOR])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let c = advance_until(&s, |s| s.turn.step == Step::Upkeep && s.stack.len() == 1);
    let c = resolve_top(&c);
    assert_eq!(
        count_of(&c, P0, &cards::token_ids::TREASURE),
        1,
        "the opponent's upkeep too"
    );
    // Its controller can't sacrifice the Treasure; without Quark it can.
    let treasure = c
        .permanents()
        .find(|o| o.card.oracle_id == Some(cards::token_ids::TREASURE))
        .unwrap()
        .id;
    let i = c
        .abilities_of(treasure)
        .iter()
        .position(|a| matches!(a, Ability::Activated(_)))
        .unwrap();
    let c = Scenario::new()
        .active_player(P0)
        .battlefield(P0, &[QUARK_HUMBLE_PROPRIETOR])
        .permanent(P0, token(&cards::token_ids::TREASURE))
        .build();
    let treasure = c
        .permanents()
        .find(|o| o.card.oracle_id == Some(cards::token_ids::TREASURE))
        .unwrap()
        .id;
    assert!(activate_for_mana(&c, P0, treasure, i, Payment::default(), ManaType::Red).is_err());
    let free = Scenario::new()
        .permanent(P0, token(&cards::token_ids::TREASURE))
        .build();
    let treasure = free
        .permanents()
        .find(|o| o.card.oracle_id == Some(cards::token_ids::TREASURE))
        .unwrap()
        .id;
    assert!(activate_for_mana(&free, P0, treasure, i, Payment::default(), ManaType::Red).is_ok());
}

/// Ravenous Cosmozoan: "This spell costs {1} less to cast for each
/// noncreature, nonland card in your graveyard. Flying, haste"
#[test]
fn ravenous_cosmozoan_costs_less_per_noncreature_nonland_card() {
    let s = red(Scenario::new(), 4)
        .graveyard(P0, &[SHOCK, SWIFTFOOT_BOOTS, PLAINS, BEAR_CUB])
        .hand(P0, &[RAVENOUS_COSMOZOAN])
        .build();
    let c = resolve_top(&cast(
        &s,
        P0,
        &RAVENOUS_COSMOZOAN,
        vec![],
        Payment::from_pool(),
    ));
    let id = c.find_on_battlefield(P0, &RAVENOUS_COSMOZOAN).unwrap();
    assert!(c.has_keyword(id, Keyword::Flying) && c.has_keyword(id, Keyword::Haste));
    // Two such cards: {3}{R}, so three mana isn't enough.
    let short = red(Scenario::new(), 3)
        .graveyard(P0, &[SHOCK, PLAINS, BEAR_CUB])
        .hand(P0, &[RAVENOUS_COSMOZOAN])
        .build();
    assert!(
        try_cast(
            &short,
            P0,
            &RAVENOUS_COSMOZOAN,
            vec![],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Red Alert!: "This spell costs {2} less to cast if a creature is attacking
/// you. Creatures you control get +2/+0 until end of turn."
#[test]
fn red_alert_is_cheaper_when_attacked() {
    let s = red(Scenario::new(), 1)
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[RED_ALERT])
        .unknown_library(P0, 5)
        .build();
    let attacker = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(
        try_cast(&s, P0, &RED_ALERT, vec![], Payment::from_pool()).is_err(),
        "not attacked yet (and not P0's priority)"
    );
    let a = attack(&s, P1, &[attacker], P0);
    let a = act(&a, GameAction::pass(P1));
    let c = resolve_top(&cast(&a, P0, &RED_ALERT, vec![], Payment::from_pool()));
    assert_eq!(c.power(bear), Some(4));
    // Not attacked: full price.
    let idle = red(Scenario::new(), 1).hand(P0, &[RED_ALERT]).build();
    assert!(try_cast(&idle, P0, &RED_ALERT, vec![], Payment::from_pool()).is_err());
}

/// Sarcophagus, Ship of the Dead: "Other creatures you control get +1/+0.
/// Whenever a creature dies, if Sarcophagus isn't a creature, put a charge
/// counter on it. Station. 10+ | Flying"
#[test]
fn sarcophagus_gathers_charge_while_not_a_creature() {
    let s = red(Scenario::new(), 1)
        .battlefield(P0, &[SARCOPHAGUS_SHIP_OF_THE_DEAD, BEAR_CUB])
        .hand(P0, &[SHOCK])
        .build();
    let ship = s
        .find_on_battlefield(P0, &SARCOPHAGUS_SHIP_OF_THE_DEAD)
        .unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!(s.power(bear), Some(3), "other creatures +1/+0");
    let c = cast_on(&s, &SHOCK, obj(bear));
    assert_eq!(
        c.object(ship)
            .unwrap()
            .counter(&mtg_engine::mechanics::station::charge()),
        1
    );
}

#[test]
fn sarcophagus_is_a_flying_creature_at_ten_charge_and_stops_counting() {
    let s = red(Scenario::new(), 1)
        .battlefield(P0, &[SARCOPHAGUS_SHIP_OF_THE_DEAD, BEAR_CUB])
        .counters(
            P0,
            &SARCOPHAGUS_SHIP_OF_THE_DEAD,
            mtg_engine::mechanics::station::charge(),
            10,
        )
        .hand(P0, &[SHOCK])
        .build();
    let ship = s
        .find_on_battlefield(P0, &SARCOPHAGUS_SHIP_OF_THE_DEAD)
        .unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(s.is_creature(ship) && s.has_keyword(ship, Keyword::Flying));
    assert_eq!((s.power(ship), s.toughness(ship)), (Some(4), Some(4)));
    let c = cast_on(&s, &SHOCK, obj(bear));
    assert_eq!(
        c.object(ship)
            .unwrap()
            .counter(&mtg_engine::mechanics::station::charge()),
        10,
        "no counter while it is a creature"
    );
}

/// Savvy Profiteer: "{T}: Add {R}. {3}, {T}: Create a Treasure token."
#[test]
fn savvy_profiteer_taps_for_red_or_makes_treasure() {
    let s = Scenario::new()
        .mana(P0, ManaType::Colorless, 3)
        .battlefield(P0, &[SAVVY_PROFITEER])
        .build();
    let id = s.find_on_battlefield(P0, &SAVVY_PROFITEER).unwrap();
    let i = ability_index(&s, id, "Create a Treasure");
    let c = resolve_top(&activate(&s, P0, id, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(count_of(&c, P0, &cards::token_ids::TREASURE), 1);
    let mana_i = s
        .abilities_of(id)
        .iter()
        .position(|a| matches!(a, Ability::Activated(a) if a.mana_ability))
        .unwrap();
    let m = activate(&s, P0, id, mana_i, vec![], Payment::default()).unwrap();
    assert_eq!(
        m.player(P0).mana_pool.units.len(),
        4,
        "3 colorless and one red"
    );
}

/// Silicate Surveyor: "Reach. When this creature enters, exile the top card of
/// your library. Until the end of your next turn, you may play that card."
#[test]
fn silicate_surveyor_lets_you_play_the_exiled_card() {
    let s = red(Scenario::new(), 5)
        .hand(P0, &[SILICATE_SURVEYOR])
        .library(P0, &[PLAINS, SHOCK])
        .build();
    let c = drain(&cast(
        &s,
        P0,
        &SILICATE_SURVEYOR,
        vec![],
        Payment::from_pool(),
    ));
    let plains = exiled(&c, &PLAINS);
    let c = act(&c, GameAction::play_land(P0, plains).build());
    assert!(c.find_on_battlefield(P0, &PLAINS).is_some());
}

/// Starfleet Security: "Haste. When this creature dies during your turn,
/// investigate."
#[test]
fn starfleet_security_investigates_only_on_your_turn() {
    let mine = red(Scenario::new(), 1)
        .battlefield(P0, &[STARFLEET_SECURITY])
        .hand(P0, &[SHOCK])
        .build();
    let sec = mine.find_on_battlefield(P0, &STARFLEET_SECURITY).unwrap();
    let c = cast_on(&mine, &SHOCK, obj(sec));
    assert_eq!(count_of(&c, P0, &cards::token_ids::CLUE), 1);
    let theirs = Scenario::new()
        .active_player(P1)
        .mana(P1, ManaType::Red, 1)
        .battlefield(P0, &[STARFLEET_SECURITY])
        .hand(P1, &[SHOCK])
        .build();
    let sec = theirs.find_on_battlefield(P0, &STARFLEET_SECURITY).unwrap();
    let c = drain(&cast(
        &theirs,
        P1,
        &SHOCK,
        vec![obj(sec)],
        Payment::from_pool(),
    ));
    assert!(c.find_on_battlefield(P0, &STARFLEET_SECURITY).is_none());
    assert_eq!(count_of(&c, P0, &cards::token_ids::CLUE), 0);
}

/// Tal Shiar Analyst: "{T}: This creature deals 1 damage to each opponent.
/// Whenever you cast a noncreature spell, untap this creature."
#[test]
fn tal_shiar_analyst_pings_and_untaps_on_noncreature_spells() {
    let s = red(Scenario::new(), 3)
        .battlefield(P0, &[TAL_SHIAR_ANALYST])
        .hand(P0, &[SHOCK, GRIZZLY_BEARS])
        .build();
    let id = s.find_on_battlefield(P0, &TAL_SHIAR_ANALYST).unwrap();
    let i = ability_index(&s, id, "1 damage to each opponent");
    let c = resolve_top(&activate(&s, P0, id, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(c.player(P1).life, 19);
    assert!(c.object(id).unwrap().tapped);
    let c = drain(&cast(
        &c,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert!(
        !c.object(id).unwrap().tapped,
        "untapped by the noncreature spell"
    );
}

#[test]
fn tal_shiar_analyst_ignores_creature_spells() {
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 2)
        .battlefield_tapped(P0, &[TAL_SHIAR_ANALYST])
        .hand(P0, &[GRIZZLY_BEARS])
        .build();
    let id = s.find_on_battlefield(P0, &TAL_SHIAR_ANALYST).unwrap();
    let c = drain(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert!(c.object(id).unwrap().tapped);
}

/// Targ Wrangler: "Menace. At the beginning of your end step, if this creature
/// attacked this turn, sacrifice a nonland permanent."
#[test]
fn targ_wrangler_sacrifices_a_nonland_permanent_after_attacking() {
    let s = Scenario::new()
        .battlefield(P0, &[TARG_WRANGLER, BEAR_CUB, PLAINS])
        .unknown_library(P1, 5)
        .build();
    let wrangler = s.find_on_battlefield(P0, &TARG_WRANGLER).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let a = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let a = attack(&a, P0, &[wrangler], P1);
    let a = advance_until(&a, |s| s.turn.step == Step::End && s.stack.len() == 1);
    let a = resolve_top(&a);
    let a = choose(&a, P0, vec![bear]);
    assert!(a.find_on_battlefield(P0, &BEAR_CUB).is_none());
    assert!(a.find_on_battlefield(P0, &PLAINS).is_some());
    // No attack: nothing.
    let b = advance_until(&s, |s| s.turn.step == Step::End && s.priority.is_some());
    assert!(b.stack.is_empty());
}

/// Tasha Yar, Out of Time: "Haste. When Tasha Yar dies, exile the top card of
/// your library. Until the end of your next turn, you may play that card.
/// {2}{R}, Exile this card from your graveyard: Create a token that's a copy
/// of this card. Sacrifice it at the beginning of the next end step. Activate
/// only as a sorcery."
#[test]
fn tasha_yar_dies_and_you_may_play_the_top_card() {
    let s = red(Scenario::new(), 1)
        .battlefield(P0, &[TASHA_YAR_OUT_OF_TIME])
        .hand(P0, &[SHOCK])
        .library(P0, &[PLAINS])
        .build();
    let tasha = s.find_on_battlefield(P0, &TASHA_YAR_OUT_OF_TIME).unwrap();
    assert!(s.has_keyword(tasha, Keyword::Haste));
    let c = cast_on(&s, &SHOCK, obj(tasha));
    let plains = exiled(&c, &PLAINS);
    let c = act(&c, GameAction::play_land(P0, plains).build());
    assert!(c.find_on_battlefield(P0, &PLAINS).is_some());
}

#[test]
fn tasha_yar_returns_from_the_graveyard_for_a_turn() {
    let s = red(Scenario::new(), 3)
        .graveyard(P0, &[TASHA_YAR_OUT_OF_TIME])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let tasha = s.find_in_graveyard(P0, &TASHA_YAR_OUT_OF_TIME).unwrap();
    let i = ability_index(&s, tasha, "Create a token that's a copy");
    let c = resolve_top(&activate(&s, P0, tasha, i, vec![], Payment::from_pool()).unwrap());
    exiled(&c, &TASHA_YAR_OUT_OF_TIME);
    let copy = c
        .permanents()
        .find(|o| o.card.is_token && o.card.name == "Tasha Yar, Out of Time")
        .expect("a token copy")
        .id;
    assert!(c.has_keyword(copy, Keyword::Haste));
    let c = advance_until(&c, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let c = drain(&c);
    assert!(
        !c.permanents()
            .any(|o| o.card.is_token && o.card.name == "Tasha Yar, Out of Time")
    );
}

/// Test of Identity: "Choose one — I Am Klingon — Target Klingon gets +1/+1
/// and gains double strike until end of turn. / I Am Starfleet — Discard a
/// card. If you do, draw two cards."
#[test]
fn test_of_identity_buffs_a_klingon() {
    let s = red(Scenario::new(), 2)
        .battlefield(P0, &[MUNITIONS_ENTHUSIAST, BEAR_CUB])
        .hand(P0, &[TEST_OF_IDENTITY])
        .build();
    let klingon = s.find_on_battlefield(P0, &MUNITIONS_ENTHUSIAST).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let id = s.find_in_hand(P0, &TEST_OF_IDENTITY).unwrap();
    let bad = apply(
        &s,
        GameAction::cast(P0, id)
            .targets(vec![obj(bear)])
            .payment(Payment::from_pool())
            .mode(Some(0))
            .build(),
        &ApplyFlags::NONE,
    );
    assert!(bad.is_err(), "Klingons only");
    let c = resolve_top(&cast_mode(
        &s,
        P0,
        &TEST_OF_IDENTITY,
        vec![obj(klingon)],
        Payment::from_pool(),
        Some(0),
    ));
    assert_eq!((c.power(klingon), c.toughness(klingon)), (Some(4), Some(3)));
    assert!(c.has_keyword(klingon, Keyword::DoubleStrike));
}

#[test]
fn test_of_identity_discards_then_draws_two() {
    let s = red(Scenario::new(), 2)
        .hand(P0, &[TEST_OF_IDENTITY, SHOCK])
        .library(P0, &[PLAINS, ISLAND])
        .build();
    let c = resolve_top(&cast_mode(
        &s,
        P0,
        &TEST_OF_IDENTITY,
        vec![],
        Payment::from_pool(),
        Some(1),
    ));
    assert_eq!(c.player(P0).hand.len(), 2);
    assert!(c.find_in_graveyard(P0, &SHOCK).is_some());
    // With an empty hand nothing is discarded, so nothing is drawn.
    let empty = red(Scenario::new(), 2)
        .hand(P0, &[TEST_OF_IDENTITY])
        .library(P0, &[PLAINS, ISLAND])
        .build();
    let c = resolve_top(&cast_mode(
        &empty,
        P0,
        &TEST_OF_IDENTITY,
        vec![],
        Payment::from_pool(),
        Some(1),
    ));
    assert_eq!(c.player(P0).hand.len(), 0);
}

/// Will Riker, First in the Field: "At the beginning of combat on your turn,
/// reveal cards from the top of your library until you reveal two land cards.
/// Put those land cards onto the battlefield and the rest on the bottom of
/// your library in a random order. Sacrifice those lands at the beginning of
/// your next end step."
#[test]
fn will_riker_ramps_two_lands_for_a_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[WILL_RIKER_FIRST_IN_THE_FIELD])
        .library(P0, &[SHOCK, PLAINS, BEAR_CUB, ISLAND, TERROR])
        .unknown_library(P1, 5)
        .build();
    let c = advance_until(&s, |s| {
        s.turn.step == Step::BeginningOfCombat && s.stack.len() == 1
    });
    let c = resolve_top(&c);
    assert!(c.find_on_battlefield(P0, &PLAINS).is_some());
    assert!(c.find_on_battlefield(P0, &ISLAND).is_some());
    assert_eq!(
        c.player(P0).library.len(),
        3,
        "the revealed rest went to the bottom"
    );
    assert_eq!(c.player(P0).hand.len(), 0);
    let c = advance_until(&c, |s| s.turn.step == Step::End && s.stack.len() == 1);
    let c = resolve_top(&c);
    assert!(c.find_on_battlefield(P0, &PLAINS).is_none());
    assert!(c.find_on_battlefield(P0, &ISLAND).is_none());
}

/// Worf, Intelligence Contractor: "When Worf enters, ... gain control of up to
/// one target creature that player controls with mana value 3 or less until end
/// of turn. Untap those creatures. Until end of turn, they become Warriors in
/// addition to their other types and gain haste."
#[test]
fn worf_borrows_a_cheap_creature_for_the_turn() {
    let s = red(Scenario::new(), 3)
        .battlefield_tapped(P1, &[BEAR_CUB])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[WORF_INTELLIGENCE_CONTRACTOR])
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let c = resolve_top(&cast(
        &s,
        P0,
        &WORF_INTELLIGENCE_CONTRACTOR,
        vec![],
        Payment::from_pool(),
    ));
    assert!(
        apply(
            &c,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![obj(giant)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "mana value 4"
    );
    let c = drain(&choose_targets(&c, P0, vec![obj(bear)]));
    let mine = c
        .find_on_battlefield(P0, &BEAR_CUB)
        .expect("controlled by P0");
    assert!(!c.object(mine).unwrap().tapped);
    assert!(c.has_keyword(mine, Keyword::Haste));
    assert!(c.characteristics(mine).unwrap().has_subtype("Warrior"));
    assert!(c.characteristics(mine).unwrap().has_subtype("Bear"));
}

/// The Wrath of Khan: "I — This Saga deals 4 damage to target creature an
/// opponent controls. At the beginning of the next combat this turn, gain
/// control of that creature until end of turn. Untap it. It gains haste until
/// end of turn. II — You may exile a card from your hand. If you do, draw a
/// card. III — Each opponent sacrifices a nontoken permanent of their choice."
#[test]
fn the_wrath_of_khan_steals_the_survivor_at_combat() {
    let s = red(Scenario::new(), 3)
        .battlefield(P1, &[SHIVAN_DRAGON])
        .hand(P0, &[THE_WRATH_OF_KHAN])
        .unknown_library(P0, 12)
        .unknown_library(P1, 12)
        .build();
    let dragon = s.find_on_battlefield(P1, &SHIVAN_DRAGON).unwrap();
    let c = resolve_top(&cast(
        &s,
        P0,
        &THE_WRATH_OF_KHAN,
        vec![],
        Payment::from_pool(),
    ));
    let c = drain(&choose_targets(&c, P0, vec![obj(dragon)]));
    assert_eq!(
        c.object(c.find_on_battlefield(P1, &SHIVAN_DRAGON).unwrap())
            .unwrap()
            .damage,
        4
    );
    let c = advance_until(&c, |s| {
        s.turn.step == Step::BeginningOfCombat && s.stack.len() == 1
    });
    let c = resolve_top(&c);
    let mine = c
        .find_on_battlefield(P0, &SHIVAN_DRAGON)
        .expect("gained control");
    assert!(c.has_keyword(mine, Keyword::Haste));
}

#[test]
fn the_wrath_of_khan_exile_and_draw_then_sacrifice() {
    let s = red(Scenario::new(), 3)
        .battlefield(P1, &[GRIZZLY_BEARS, SWIFTFOOT_BOOTS])
        .permanent(P1, token(&cards::token_ids::BORG))
        .hand(P0, &[THE_WRATH_OF_KHAN, SHOCK])
        .unknown_library(P0, 12)
        .unknown_library(P1, 12)
        .build();
    let grizzly = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let c = resolve_top(&cast(
        &s,
        P0,
        &THE_WRATH_OF_KHAN,
        vec![],
        Payment::from_pool(),
    ));
    let c = drain(&choose_targets(&c, P0, vec![obj(grizzly)]));
    assert!(
        c.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none(),
        "4 damage kills it"
    );
    let c = advance_until(&c, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain && s.stack.len() == 1
    });
    let c = resolve_top(&c);
    let shock = c.find_in_hand(P0, &SHOCK).unwrap();
    let hand = c.player(P0).hand.len();
    let declined = choose(&c, P0, vec![]);
    assert_eq!(declined.player(P0).hand.len(), hand);
    let c = choose(&c, P0, vec![shock]);
    exiled(&c, &SHOCK);
    assert_eq!(c.player(P0).hand.len(), hand, "exiled one, drew one");
    let c = advance_until(&c, |s| {
        s.turn.number == 5 && s.turn.step == Step::PrecombatMain && s.stack.len() == 1
    });
    let c = resolve_top(&c);
    // The Borg token isn't eligible: only the Boots go.
    assert!(c.find_on_battlefield(P1, &SWIFTFOOT_BOOTS).is_none());
    assert_eq!(count_of(&c, P1, &cards::token_ids::BORG), 1);
}

/// Beam me up (rule 702.196a): the payment of a beam me up cast, returning
/// `returned` to its owner's hand.
fn pay(returned: ObjectId) -> Payment {
    Payment {
        alternative: Some(AlternativeCost::BeamMeUp),
        additional: vec![AdditionalCost::Return(returned)],
        ..Payment::from_pool()
    }
}

fn is_exiled(s: &GameState, card: &OracleId) -> bool {
    s.exile
        .iter()
        .any(|id| s.object(*id).unwrap().card.oracle_id.as_ref() == Some(card))
}

/// Boarding Action: "Create a 2/1 red Klingon Warrior creature token with
/// haste. Beam me up {2}{R}"
#[test]
fn boarding_action_makes_a_warrior_from_hand_or_by_beaming_up() {
    let position = |graveyard: bool| {
        let s = red(Scenario::new(), 3).battlefield(P0, &[BEAR_CUB]);
        let s = if graveyard {
            s.graveyard(P0, &[BOARDING_ACTION])
        } else {
            s.hand(P0, &[BOARDING_ACTION])
        };
        s.build()
    };
    let warriors = |s: &GameState| {
        s.permanents()
            .filter(|o| {
                o.controller == P0 && o.card.is_token && o.card.name == "Klingon Warrior Token"
            })
            .map(|o| o.id)
            .collect::<Vec<_>>()
    };
    let s = resolve_top(&cast(
        &position(false),
        P0,
        &BOARDING_ACTION,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(warriors(&s).len(), 1);
    assert!(s.has_keyword(warriors(&s)[0], Keyword::Haste));
    let s = position(true);
    let card = s.find_in_graveyard(P0, &BOARDING_ACTION).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(cast_from(&s, P0, card, vec![], Payment::from_pool()).is_err());
    let cast = cast_from(&s, P0, card, vec![], pay(bear)).unwrap();
    assert!(cast.player(P0).mana_pool.is_empty(), "{{2}}{{R}} paid");
    assert!(cast.find_in_hand(P0, &BEAR_CUB).is_some(), "returned");
    let s = resolve_top(&cast);
    assert_eq!(warriors(&s).len(), 1);
    assert!(s.find_in_graveyard(P0, &BOARDING_ACTION).is_none());
    assert!(is_exiled(&s, &BOARDING_ACTION));
}

/// Transporter Malfunction: "Transporter Malfunction deals 3 damage to any
/// target. Beam me up {3}{R}{R}{R}"
#[test]
fn transporter_malfunction_deals_three_damage_from_hand_or_beamed_up() {
    let position = |graveyard: bool, mana: u32| {
        let s = red(Scenario::new(), mana).battlefield(P0, &[BEAR_CUB]);
        let s = if graveyard {
            s.graveyard(P0, &[TRANSPORTER_MALFUNCTION])
        } else {
            s.hand(P0, &[TRANSPORTER_MALFUNCTION])
        };
        s.build()
    };
    let s = resolve_top(&cast(
        &position(false, 2),
        P0,
        &TRANSPORTER_MALFUNCTION,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 17);
    // Beam me up costs {3}{R}{R}{R}: six mana.
    let s = position(true, 5);
    let card = s.find_in_graveyard(P0, &TRANSPORTER_MALFUNCTION).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(
        cast_from(&s, P0, card, vec![Target::Player(P1)], pay(bear)).is_err(),
        "five mana isn't enough"
    );
    let s = position(true, 6);
    let card = s.find_in_graveyard(P0, &TRANSPORTER_MALFUNCTION).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let cast = cast_from(&s, P0, card, vec![Target::Player(P1)], pay(bear)).unwrap();
    assert!(cast.player(P0).mana_pool.is_empty());
    assert!(cast.find_in_hand(P0, &BEAR_CUB).is_some(), "returned");
    let s = resolve_top(&cast);
    assert_eq!(s.player(P1).life, 17);
    assert!(s.find_in_graveyard(P0, &TRANSPORTER_MALFUNCTION).is_none());
    assert!(is_exiled(&s, &TRANSPORTER_MALFUNCTION));
}
