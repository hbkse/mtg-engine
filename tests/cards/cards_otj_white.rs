//! Behaviour tests for the white Outlaws of Thunder Junction (OTJ) cards
//! (and the fastlands): each test casts, activates, triggers or attacks with
//! the card and checks the result against its oracle text.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// Wanted Griffin: "When this creature dies, create a 1/1 red Mercenary
/// creature token with '{T}: Target creature you control gets +1/+0 until
/// end of turn. Activate only as a sorcery.'"
#[test]
fn wanted_griffin_leaves_a_mercenary_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[WANTED_GRIFFIN])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let griffin = s.find_on_battlefield(P0, &WANTED_GRIFFIN).unwrap();
    assert!(s.find_on_battlefield_named(P0, "Mercenary Token").is_none());
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(griffin)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &WANTED_GRIFFIN).is_none(), "died");
    let s = resolve_top(&s);
    let merc = s.find_on_battlefield_named(P0, "Mercenary Token").unwrap();
    assert_eq!(s.power(merc), Some(1));
    assert_eq!(s.toughness(merc), Some(1));
    assert!(s.characteristics(merc).unwrap().has_subtype("Mercenary"));
    assert!(s.object(merc).unwrap().card.is_token);
}

/// Inspiring Vantage: "This land enters tapped unless you control two or
/// fewer other lands." Only your own lands count.
#[test]
fn inspiring_vantage_enters_tapped_with_three_other_lands() {
    let run = |mine: usize, theirs: usize| {
        let s = Scenario::new()
            .battlefield(P0, &vec![PLAINS; mine])
            .battlefield(P1, &vec![PLAINS; theirs])
            .hand(P0, &[INSPIRING_VANTAGE])
            .build();
        let s = play_land(&s, P0, &INSPIRING_VANTAGE);
        let land = s.find_on_battlefield(P0, &INSPIRING_VANTAGE).unwrap();
        s.object(land).unwrap().tapped
    };
    assert!(!run(0, 0), "first land");
    assert!(!run(2, 0), "two other lands");
    assert!(run(3, 0), "three other lands");
    assert!(!run(2, 4), "the opponent's lands don't count");
}

fn cast_final_showdown(s: &GameState, modes: Vec<usize>) -> GameState {
    let card = s.find_in_hand(P0, &FINAL_SHOWDOWN).unwrap();
    act(
        s,
        GameAction::cast(P0, card)
            .modes(modes)
            .payment(Payment::from_pool())
            .build(),
    )
}

/// Final Showdown: "+ {1} — All creatures lose all abilities until end of
/// turn. + {3}{W}{W} — Destroy all creatures." Both modes: {W} + {1} +
/// {3}{W}{W}; the angel loses flying, then every creature is destroyed.
#[test]
fn final_showdown_strips_abilities_and_destroys_all_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[SERRA_ANGEL])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[FINAL_SHOWDOWN])
        .mana(P0, ManaType::White, 7)
        .build();
    let s = cast_final_showdown(&s, vec![0, 2]);
    assert_eq!(
        s.player(P0).mana_pool.total(),
        0,
        "{{W}}+{{1}}+{{3}}{{W}}{{W}}"
    );
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_none());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
}

/// Final Showdown's first mode alone: every creature loses its abilities
/// until end of turn.
#[test]
fn final_showdown_first_mode_removes_all_abilities() {
    let s = Scenario::new()
        .battlefield(P0, &[SERRA_ANGEL])
        .hand(P0, &[FINAL_SHOWDOWN])
        .mana(P0, ManaType::White, 2)
        .build();
    let s = resolve_top(&cast_final_showdown(&s, vec![0]));
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    assert!(!s.has_keyword(angel, Keyword::Flying));
}

/// Final Showdown: "+ {1} — Choose a creature you control. It gains
/// indestructible until end of turn." with the destroy mode: the chosen
/// creature survives.
#[test]
fn final_showdown_protects_the_chosen_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[SERRA_ANGEL, SAVANNAH_LIONS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[FINAL_SHOWDOWN])
        .mana(P0, ManaType::White, 7)
        .build();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast_final_showdown(&s, vec![1, 2]));
    let s = choose(&s, P0, vec![angel]);
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
    assert!(s.find_on_battlefield(P0, &SAVANNAH_LIONS).is_none());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
}

/// Aven Interrupter: "When this creature enters, exile target spell. It
/// becomes plotted." The opponent's bolt is exiled, not resolved, and its
/// owner may cast it for free on a later turn — for {2} more ("spells your
/// opponents cast from graveyards or from exile cost {2} more").
#[test]
fn aven_interrupter_plots_a_spell_and_taxes_casting_it_from_exile() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[PLAINS, PLAINS, PLAINS])
        .hand(P0, &[AVEN_INTERRUPTER])
        .battlefield(P1, &[MOUNTAIN, MOUNTAIN])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .library(P0, &[FOREST; 5])
        .library(P1, &[FOREST; 5])
        .build();
    let bolt = s.find_in_hand(P1, &LIGHTNING_BOLT).unwrap();
    let s = act(
        &s,
        GameAction::cast(P1, bolt)
            .targets(vec![Target::Player(P0)])
            .payment(Payment::from_pool())
            .build(),
    );
    let bolt = s.stack[0].source_object();
    let s = act(&s, GameAction::pass(P1));
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let aven = s.find_in_hand(P0, &AVEN_INTERRUPTER).unwrap();
    let s = act(
        &s,
        GameAction::cast(P0, aven)
            .payment(Payment::tap(&plains))
            .build(),
    );
    let s = resolve_top(&s);
    let s = choose_targets(&s, P0, vec![Target::Object(bolt)]);
    let s = resolve_top(&s);
    assert!(s.stack.is_empty());
    assert_eq!(s.player(P0).life, 20);
    let exiled = *s.exile.last().unwrap();
    assert_eq!(s.object(exiled).unwrap().plotted_turn, Some(1));
    // On P1's next turn, the free cast costs {2}.
    let mut g = Game { s };
    g.advance_to(3, Step::PrecombatMain);
    let mountains = g.s.find_all_on_battlefield(P1, &MOUNTAIN);
    let free = |sources: &[ObjectId]| Payment {
        alternative: Some(AlternativeCost::WithoutPayingManaCost),
        ..Payment::tap(sources)
    };
    let cast_bolt = |payment: Payment| {
        GameAction::cast(P1, exiled)
            .targets(vec![Target::Player(P0)])
            .payment(payment)
            .build()
    };
    assert!(apply(&g.s, cast_bolt(free(&mountains[..1])), &ApplyFlags::NONE).is_err());
    g.act(cast_bolt(free(&mountains)));
    g.resolve_top();
    assert_eq!(g.life(P0), 17);
}

/// Steer Clear on an attacking 4/4: "deals 2 damage to target attacking or
/// blocking creature ... 4 damage to that creature instead if you
/// controlled a Mount as you cast this spell". With a Mount (Unswerving
/// Sloth) as it's cast: 4, and the angel dies.
fn steer_clear_on_attacking_angel(mount: Option<PlayerId>) -> GameState {
    let mut s = Scenario::new()
        .battlefield(P0, &[SERRA_ANGEL, PLAINS])
        .hand(P0, &[STEER_CLEAR]);
    if let Some(player) = mount {
        s = s.battlefield(player, &[UNSWERVING_SLOTH]);
    }
    let s = s.build();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[angel], P1);
    let card = s.find_in_hand(P0, &STEER_CLEAR).unwrap();
    let s = act(
        &s,
        GameAction::cast(P0, card)
            .targets(vec![Target::Object(angel)])
            .payment(Payment::tap(&plains))
            .build(),
    );
    resolve_top(&s)
}

#[test]
fn steer_clear_deals_four_with_a_mount() {
    let s = steer_clear_on_attacking_angel(Some(P0));
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_none());
}

/// Steer Clear without a Mount: 2 damage, the 4/4 survives.
#[test]
fn steer_clear_deals_two_without_a_mount() {
    let s = steer_clear_on_attacking_angel(None);
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    assert_eq!(s.object(angel).unwrap().damage, 2);
}

/// Steer Clear: "if *you* controlled a Mount": an opponent's Mount doesn't
/// count, 2 damage.
#[test]
fn steer_clear_ignores_an_opponents_mount() {
    let s = steer_clear_on_attacking_angel(Some(P1));
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    assert_eq!(s.object(angel).unwrap().damage, 2);
}

fn shuffles(s: &GameState) -> usize {
    s.history
        .this_turn
        .iter()
        .filter(|e| matches!(e, GameEvent::Shuffled { .. }))
        .count()
}

fn plains_candidates(s: &GameState) -> Vec<ObjectId> {
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => candidates.clone(),
        other => panic!("expected a search, got {other:?}"),
    }
}

/// Claim Jumper enters while P1 controls `opponent_lands` lands and P0
/// none: returns the state with its trigger about to resolve.
fn claim_jumper_enters(opponent_lands: usize) -> GameState {
    let s = Scenario::new()
        .hand(P0, &[CLAIM_JUMPER])
        .mana(P0, ManaType::White, 3)
        .battlefield(P1, &vec![FOREST; opponent_lands])
        .library(P0, &[PLAINS, ISLAND, PLAINS, PLAINS])
        .build();
    let s = resolve_top(&cast(&s, P0, &CLAIM_JUMPER, vec![], Payment::from_pool()));
    assert_eq!(s.stack.len(), 1, "the enters trigger");
    resolve_top(&s)
}

fn tapped_plains(s: &GameState) -> usize {
    s.permanents()
        .filter(|o| o.controller == P0 && o.tapped && o.card.name == "Plains")
        .count()
}

/// Claim Jumper: "When this creature enters, if an opponent controls more
/// lands than you, you may search your library for a Plains card and put it
/// onto the battlefield tapped. Then if an opponent controls more lands
/// than you, repeat this process once. If you search your library this
/// way, shuffle." Three lands against none: two Plains, one shuffle.
#[test]
fn claim_jumper_searches_twice_and_shuffles_once() {
    let s = claim_jumper_enters(3);
    let s = option(&s, P0, 1);
    let s = choose(&s, P0, vec![plains_candidates(&s)[0]]);
    assert_eq!(shuffles(&s), 0);
    let s = option(&s, P0, 1);
    let s = choose(&s, P0, vec![plains_candidates(&s)[0]]);
    assert!(s.pending.is_none());
    assert_eq!(tapped_plains(&s), 2);
    assert_eq!(shuffles(&s), 1);
}

/// One land behind: after the first Plains the lands are even, so the
/// process isn't repeated; the one search still shuffles.
#[test]
fn claim_jumper_repeats_only_while_behind_on_lands() {
    let s = claim_jumper_enters(1);
    let s = option(&s, P0, 1);
    let s = choose(&s, P0, vec![plains_candidates(&s)[0]]);
    assert!(s.pending.is_none(), "no second search");
    assert_eq!(tapped_plains(&s), 1);
    assert_eq!(shuffles(&s), 1);
}

/// Declining both searches: no shuffle; and with lands even, the
/// intervening "if" stops the trigger.
#[test]
fn claim_jumper_without_a_search_doesnt_shuffle() {
    let s = claim_jumper_enters(3);
    let s = option(&s, P0, 0);
    let s = option(&s, P0, 0);
    assert!(s.pending.is_none());
    assert_eq!(shuffles(&s), 0);

    let s = Scenario::new()
        .hand(P0, &[CLAIM_JUMPER])
        .mana(P0, ManaType::White, 3)
        .library(P0, &[PLAINS])
        .build();
    let s = resolve_top(&cast(&s, P0, &CLAIM_JUMPER, vec![], Payment::from_pool()));
    assert!(s.stack.is_empty(), "no opponent has more lands");
}

// ----- helpers ---------------------------------------------------------------

fn plus_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn named_counters(s: &GameState, id: ObjectId, name: &str) -> u32 {
    s.object(id)
        .unwrap()
        .counter(&CounterKind::Named(name.to_string()))
}

fn tap_payment(creatures: &[ObjectId]) -> Payment {
    Payment {
        additional: vec![AdditionalCost::Tap(creatures.to_vec())],
        ..Payment::from_pool()
    }
}

/// Activates the Mount's saddle ability tapping `saddlers` and resolves it.
fn saddle(s: &GameState, mount: ObjectId, saddlers: &[ObjectId]) -> GameState {
    let i = ability_index(s, mount, "Saddle");
    let s = activate(s, P0, mount, i, vec![], tap_payment(saddlers)).unwrap();
    resolve_top(&s)
}

/// Saddles the Mount and attacks with it, leaving its attack triggers on
/// the stack.
fn attack_saddled(s: &GameState, mount: ObjectId, saddlers: &[ObjectId]) -> GameState {
    let s = saddle(s, mount, saddlers);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    attack(&s, P0, &[mount], P1)
}

/// Attacks with the creature without saddling it.
fn attack_with(s: &GameState, attacker: ObjectId) -> GameState {
    let s = advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    attack(&s, P0, &[attacker], P1)
}

/// Whether a trigger's target choice naming `target` is refused.
fn rejects_target(s: &GameState, target: ObjectId) -> bool {
    apply(
        s,
        GameAction::ChooseTargets {
            player: P0,
            targets: vec![Target::Object(target)],
        },
        &ApplyFlags::NONE,
    )
    .is_err()
}

fn resolve_all(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    s
}

fn object_candidates(s: &GameState) -> Vec<ObjectId> {
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseObjects { candidates, .. },
            ..
        }) => candidates.clone(),
        other => panic!("expected an object choice, got {other:?}"),
    }
}

fn card_candidates(s: &GameState) -> Vec<ObjectId> {
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => candidates.clone(),
        other => panic!("expected a card choice, got {other:?}"),
    }
}

/// Another Round: "Exile any number of creatures you control, then return
/// them to the battlefield under their owner's control. Then repeat this
/// process X more times." Each repetition chooses again; the chosen
/// creatures come back as new objects (no counters), the others stay.
#[test]
fn another_round_blinks_creatures_once_and_x_more_times() {
    let build = || {
        Scenario::new()
            .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
            .hand(P0, &[ANOTHER_ROUND])
            .mana(P0, ManaType::White, 5)
            .build()
    };
    // X = 0: the process happens once; only your creatures are offered.
    let s = build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &ANOTHER_ROUND,
        vec![],
        0,
        Payment::from_pool(),
    ));
    let mut offered = object_candidates(&s);
    offered.sort();
    let mut yours = vec![cub, lions];
    yours.sort();
    assert_eq!(offered, yours, "your creatures only");
    let s = choose(&s, P0, vec![cub]);
    assert!(s.pending.is_none() && s.stack.is_empty(), "only once");
    let new_cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_ne!(new_cub, cub, "a new object (400.7)");
    assert_eq!(plus_counters(&s, new_cub), 0, "the counter is gone");
    assert_eq!(s.find_on_battlefield(P0, &SAVANNAH_LIONS), Some(lions));

    // X = 1: twice, with a fresh choice each time; none chosen is fine.
    let s = build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &ANOTHER_ROUND,
        vec![],
        1,
        Payment::from_pool(),
    ));
    let s = choose(&s, P0, vec![cub]);
    let first_cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = choose(&s, P0, vec![first_cub, lions]);
    assert!(s.pending.is_none());
    assert_ne!(s.find_on_battlefield(P0, &BEAR_CUB), Some(first_cub));
    assert_ne!(s.find_on_battlefield(P0, &SAVANNAH_LIONS), Some(lions));
    let s2 = build();
    let s2 = resolve_top(&cast_x(
        &s2,
        P0,
        &ANOTHER_ROUND,
        vec![],
        1,
        Payment::from_pool(),
    ));
    let s2 = choose(&s2, P0, vec![]);
    let s2 = choose(&s2, P0, vec![]);
    assert!(s2.pending.is_none(), "any number includes none");
}

/// Armored Armadillo: "{3}{W}: This creature gets +X/+0 until end of turn,
/// where X is its toughness." Ward {1} counters a spell whose controller
/// doesn't pay.
#[test]
fn armored_armadillo_pumps_by_its_toughness() {
    let s = Scenario::new()
        .battlefield(P0, &[ARMORED_ARMADILLO])
        .mana(P0, ManaType::White, 4)
        .build();
    let arm = s.find_on_battlefield(P0, &ARMORED_ARMADILLO).unwrap();
    assert_eq!((s.power(arm), s.toughness(arm)), (Some(0), Some(4)));
    let i = ability_index(&s, arm, "where X is its toughness");
    let s = activate(&s, P0, arm, i, vec![], Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    assert_eq!((s.power(arm), s.toughness(arm)), (Some(4), Some(4)));

    // With a +1/+1 counter its toughness (and so X) is 5.
    let s = Scenario::new()
        .battlefield(P0, &[ARMORED_ARMADILLO])
        .counters(P0, &ARMORED_ARMADILLO, CounterKind::PlusOnePlusOne, 1)
        .mana(P0, ManaType::White, 4)
        .build();
    let arm = s.find_on_battlefield(P0, &ARMORED_ARMADILLO).unwrap();
    let i = ability_index(&s, arm, "where X is its toughness");
    let s = resolve_top(&activate(&s, P0, arm, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(arm), s.toughness(arm)), (Some(6), Some(5)));
}

#[test]
fn armored_armadillo_has_ward_one() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[ARMORED_ARMADILLO])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .build();
    let arm = s.find_on_battlefield(P0, &ARMORED_ARMADILLO).unwrap();
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(arm)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2, "the ward trigger above the Bolt");
    let s = resolve_top(&s);
    let s = if s.pending.is_some() {
        pay(&s, P1, None)
    } else {
        s
    };
    assert!(s.stack.is_empty(), "the Bolt was countered");
    assert!(s.find_on_battlefield(P0, &ARMORED_ARMADILLO).is_some());
}

/// Bounding Felidar: "Whenever this creature attacks while saddled, put a
/// +1/+1 counter on each other creature you control. You gain 1 life for
/// each of those creatures."
#[test]
fn bounding_felidar_grows_the_team_and_gains_life_when_saddled() {
    let s = Scenario::new()
        .battlefield(P0, &[BOUNDING_FELIDAR, BEAR_CUB, SAVANNAH_LIONS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let felidar = s.find_on_battlefield(P0, &BOUNDING_FELIDAR).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let saddled = attack_saddled(&s, felidar, &[cub]);
    let saddled = resolve_top(&saddled);
    assert_eq!(plus_counters(&saddled, cub), 1);
    assert_eq!(plus_counters(&saddled, lions), 1);
    assert_eq!(plus_counters(&saddled, felidar), 0, "other creatures");
    assert_eq!(plus_counters(&saddled, theirs), 0, "you control");
    assert_eq!(saddled.player(P0).life, 22, "1 life for each of those");

    // Not saddled: no trigger.
    let unsaddled = attack_with(&s, felidar);
    assert!(unsaddled.stack.is_empty());
}

/// Bovine Intervention: "Destroy target artifact or creature. Its
/// controller creates a 2/2 white Ox creature token."
#[test]
fn bovine_intervention_destroys_and_gives_its_controller_an_ox() {
    let build = || {
        Scenario::new()
            .battlefield(P0, &[BEAR_CUB, PLAINS])
            .battlefield(P1, &[GRIZZLY_BEARS, SOL_RING])
            .hand(P0, &[BOVINE_INTERVENTION])
            .mana(P0, ManaType::White, 2)
            .build()
    };
    let ox_of = |s: &GameState, p: PlayerId| s.find_on_battlefield_named(p, "Ox Token");
    // An opponent's creature: they get the Ox.
    let s = build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BOVINE_INTERVENTION,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    let ox = ox_of(&s, P1).expect("its controller gets the Ox");
    assert!(ox_of(&s, P0).is_none());
    assert_eq!((s.power(ox), s.toughness(ox)), (Some(2), Some(2)));
    assert!(s.object(ox).unwrap().card.is_token);
    // An artifact.
    let s = build();
    let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BOVINE_INTERVENTION,
        vec![Target::Object(ring)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &SOL_RING).is_some());
    assert!(ox_of(&s, P1).is_some());
    // Your own creature: you get the Ox.
    let s = build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BOVINE_INTERVENTION,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert!(ox_of(&s, P0).is_some());
    assert!(ox_of(&s, P1).is_none());
    // A land isn't an artifact or creature.
    let s = build();
    let plains = s.find_on_battlefield(P0, &PLAINS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &BOVINE_INTERVENTION,
            vec![Target::Object(plains)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Bridled Bighorn: "Vigilance. Whenever this creature attacks while
/// saddled, create a 1/1 white Sheep creature token."
#[test]
fn bridled_bighorn_makes_a_sheep_when_it_attacks_saddled() {
    let s = Scenario::new()
        .battlefield(P0, &[BRIDLED_BIGHORN, BEAR_CUB])
        .build();
    let bighorn = s.find_on_battlefield(P0, &BRIDLED_BIGHORN).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(s.has_keyword(bighorn, Keyword::Vigilance));
    let after = resolve_top(&attack_saddled(&s, bighorn, &[cub]));
    let sheep = after.find_on_battlefield_named(P0, "Sheep Token").unwrap();
    assert_eq!(
        (after.power(sheep), after.toughness(sheep)),
        (Some(1), Some(1))
    );
    assert!(after.object(sheep).unwrap().card.is_token);
    assert!(
        !after.object(bighorn).unwrap().tapped,
        "vigilance: it doesn't tap to attack"
    );
    let unsaddled = attack_with(&s, bighorn);
    assert!(unsaddled.stack.is_empty());
}

/// Dust Animus: "If you control five or more untapped lands, this creature
/// enters with two +1/+1 counters and a lifelink counter on it."
#[test]
fn dust_animus_enters_with_counters_given_five_untapped_lands() {
    let run = |untapped: usize, tapped: usize| {
        let s = Scenario::new()
            .battlefield(P0, &vec![PLAINS; untapped])
            .battlefield_tapped(P0, &vec![PLAINS; tapped])
            .hand(P0, &[DUST_ANIMUS])
            .mana(P0, ManaType::White, 2)
            .build();
        let s = resolve_top(&cast(&s, P0, &DUST_ANIMUS, vec![], Payment::from_pool()));
        let id = s.find_on_battlefield(P0, &DUST_ANIMUS).unwrap();
        (s, id)
    };
    let (s, id) = run(5, 0);
    assert_eq!(plus_counters(&s, id), 2);
    assert_eq!(named_counters(&s, id, "lifelink"), 1);
    assert_eq!((s.power(id), s.toughness(id)), (Some(4), Some(5)));
    assert!(s.has_keyword(id, Keyword::Lifelink));
    assert!(s.has_keyword(id, Keyword::Flying));
    let (s, id) = run(4, 0);
    assert_eq!(plus_counters(&s, id), 0, "four untapped lands");
    assert_eq!(named_counters(&s, id, "lifelink"), 0);
    let (s, id) = run(4, 3);
    assert_eq!(plus_counters(&s, id), 0, "tapped lands don't count");
    assert_eq!((s.power(id), s.toughness(id)), (Some(2), Some(3)));
}

/// Eriette's Lullaby: "Destroy target tapped creature. You gain 2 life."
#[test]
fn eriettes_lullaby_destroys_a_tapped_creature_and_gains_2() {
    let s = Scenario::new()
        .battlefield_tapped(P1, &[GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[ERIETTES_LULLABY])
        .mana(P0, ManaType::White, 2)
        .build();
    let tapped = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let untapped = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &ERIETTES_LULLABY,
            vec![Target::Object(untapped)],
            Payment::from_pool()
        )
        .is_err(),
        "an untapped creature isn't a legal target"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &ERIETTES_LULLABY,
        vec![Target::Object(tapped)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.player(P0).life, 22);
}

/// Fortune, Loyal Steed: "When Fortune enters, scry 2." and "Whenever
/// Fortune attacks while saddled, at end of combat, exile it and up to one
/// creature that saddled it this turn, then return those cards to the
/// battlefield under their owner's control."
#[test]
fn fortune_scries_two_when_it_enters() {
    let s = Scenario::new()
        .hand(P0, &[FORTUNE_LOYAL_STEED])
        .library(P0, &[FOREST, ISLAND, MOUNTAIN])
        .mana(P0, ManaType::White, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FORTUNE_LOYAL_STEED,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(matches!(s.pending, Some(Decision::EffectChoice { .. })));
    let s = keep_all(&s);
    assert!(s.pending.is_none());
}

#[test]
fn fortune_blinks_itself_and_a_saddler_at_end_of_combat() {
    let build = || {
        Scenario::new()
            .battlefield(P0, &[FORTUNE_LOYAL_STEED, BEAR_CUB, SAVANNAH_LIONS])
            .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
            .build()
    };
    let to_end_of_combat_trigger = |s: &GameState| {
        advance_until(s, |s| {
            s.turn.step == Step::EndOfCombat && !s.stack.is_empty()
        })
    };
    // Saddled by the Cub: both go away and come back.
    let s = build();
    let fortune = s.find_on_battlefield(P0, &FORTUNE_LOYAL_STEED).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&attack_saddled(&s, fortune, &[cub]));
    assert!(
        s.find_on_battlefield(P0, &FORTUNE_LOYAL_STEED) == Some(fortune),
        "nothing happens until end of combat"
    );
    let s = to_end_of_combat_trigger(&s);
    let s = resolve_top(&s);
    let mut offered = object_candidates(&s);
    offered.sort();
    assert_eq!(offered, vec![cub], "only a creature that saddled it");
    let s = choose(&s, P0, vec![cub]);
    let new_fortune = s.find_on_battlefield(P0, &FORTUNE_LOYAL_STEED).unwrap();
    let new_cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_ne!(new_fortune, fortune);
    assert_ne!(new_cub, cub);
    assert_eq!(plus_counters(&s, new_cub), 0, "it's a new object");
    assert!(!s.object(new_fortune).unwrap().tapped, "back untapped");
    assert_eq!(s.find_on_battlefield(P0, &SAVANNAH_LIONS), Some(lions));

    // Up to one: choosing none exiles and returns only Fortune.
    let s = build();
    let fortune = s.find_on_battlefield(P0, &FORTUNE_LOYAL_STEED).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&attack_saddled(&s, fortune, &[cub]));
    let s = resolve_top(&to_end_of_combat_trigger(&s));
    let s = choose(&s, P0, vec![]);
    assert_ne!(
        s.find_on_battlefield(P0, &FORTUNE_LOYAL_STEED),
        Some(fortune)
    );
    assert_eq!(s.find_on_battlefield(P0, &BEAR_CUB), Some(cub));

    // Not saddled: nothing is set up.
    let s = build();
    let fortune = s.find_on_battlefield(P0, &FORTUNE_LOYAL_STEED).unwrap();
    let s = attack_with(&s, fortune);
    assert!(s.stack.is_empty());
}

/// Frontier Seeker: "When this creature enters, look at the top five cards
/// of your library. You may reveal a Mount creature card or a Plains card
/// from among them and put it into your hand. Put the rest on the bottom
/// of your library in a random order."
#[test]
fn frontier_seeker_finds_a_mount_or_a_plains_among_the_top_five() {
    let build = || {
        Scenario::new()
            .hand(P0, &[FRONTIER_SEEKER])
            .library(
                P0,
                &[FOREST, BEAR_CUB, PLAINS, TRAINED_ARYNX, ISLAND, PLAINS],
            )
            .mana(P0, ManaType::White, 2)
            .build()
    };
    let enter = |s: &GameState| {
        let s = resolve_top(&cast(s, P0, &FRONTIER_SEEKER, vec![], Payment::from_pool()));
        resolve_top(&s)
    };
    let s = enter(&build());
    let mut offered = card_candidates(&s);
    offered.sort();
    let mut expected = vec![s.player(P0).library[2], s.player(P0).library[3]];
    expected.sort();
    assert_eq!(offered.len(), 2, "the Plains and the Mount in the top five");
    assert_eq!(offered, expected);
    // Take the Mount.
    let arynx = find_in_library(&s, P0, &TRAINED_ARYNX).unwrap();
    let s2 = choose(&s, P0, vec![arynx]);
    assert!(s2.find_in_hand(P0, &TRAINED_ARYNX).is_some());
    assert_eq!(s2.player(P0).library.len(), 5);
    // The sixth card (a Plains) stays on top; the rest go underneath.
    let top = s2.player(P0).library[0];
    assert_eq!(
        s2.object(top).unwrap().card.oracle_id.as_ref(),
        Some(&PLAINS)
    );
    // Declining puts all five on the bottom.
    let s3 = choose(&s, P0, vec![]);
    assert!(s3.find_in_hand(P0, &TRAINED_ARYNX).is_none());
    assert!(s3.find_in_hand(P0, &PLAINS).is_none());
    assert_eq!(s3.player(P0).library.len(), 6);
    let top = s3.player(P0).library[0];
    assert_eq!(
        s3.object(top).unwrap().card.oracle_id.as_ref(),
        Some(&PLAINS)
    );
}

/// High Noon: "Each player can't cast more than one spell each turn."
/// "{4}{R}, Sacrifice this enchantment: It deals 5 damage to any target."
#[test]
fn high_noon_limits_each_player_to_one_spell_a_turn() {
    for caster in [P0, P1] {
        let s = Scenario::new()
            .active_player(caster)
            .battlefield(P0, &[HIGH_NOON])
            .hand(caster, &[LIGHTNING_BOLT, SHOCK])
            .mana(caster, ManaType::Red, 2)
            .build();
        let other = if caster == P0 { P1 } else { P0 };
        let s = resolve_top(&cast(
            &s,
            caster,
            &LIGHTNING_BOLT,
            vec![Target::Player(other)],
            Payment::from_pool(),
        ));
        assert!(
            try_cast(
                &s,
                caster,
                &SHOCK,
                vec![Target::Player(other)],
                Payment::from_pool()
            )
            .is_err(),
            "a second spell"
        );
    }
}

#[test]
fn high_noon_can_be_sacrificed_to_deal_five_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[HIGH_NOON])
        .mana(P0, ManaType::Red, 5)
        .build();
    let noon = s.find_on_battlefield(P0, &HIGH_NOON).unwrap();
    let i = ability_index(&s, noon, "5 damage");
    let s = activate(
        &s,
        P0,
        noon,
        i,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    )
    .unwrap();
    assert!(
        s.find_on_battlefield(P0, &HIGH_NOON).is_none(),
        "sacrificed"
    );
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 15);
}

/// Holy Cow: "Flash. Flying. When this creature enters, you gain 2 life and
/// scry 1."
#[test]
fn holy_cow_has_flash_and_gains_2_and_scries() {
    let s = Scenario::new()
        .step(Step::End)
        .hand(P0, &[HOLY_COW])
        .library(P0, &[FOREST, ISLAND])
        .mana(P0, ManaType::White, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &HOLY_COW, vec![], Payment::from_pool()));
    let cow = s
        .find_on_battlefield(P0, &HOLY_COW)
        .expect("cast at instant speed");
    assert!(s.has_keyword(cow, Keyword::Flying));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 22);
    assert!(matches!(s.pending, Some(Decision::EffectChoice { .. })));
    let s = keep_all(&s);
    assert!(s.pending.is_none());
}

/// Inventive Wingsmith: "At the beginning of your end step, if you haven't
/// cast a spell from your hand this turn and this creature doesn't have a
/// flying counter on it, put a flying counter on it."
#[test]
fn inventive_wingsmith_gets_a_flying_counter_only_once() {
    let at_end_step =
        |s: &GameState| advance_until(s, |s| s.turn.step == Step::End && s.priority.is_some());
    let s = Scenario::new()
        .battlefield(P0, &[INVENTIVE_WINGSMITH])
        .build();
    let smith = s.find_on_battlefield(P0, &INVENTIVE_WINGSMITH).unwrap();
    assert!(!s.has_keyword(smith, Keyword::Flying));
    let s = at_end_step(&s);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(named_counters(&s, smith, "flying"), 1);
    assert!(s.has_keyword(smith, Keyword::Flying));

    // Already has one: no trigger.
    let s = Scenario::new()
        .battlefield(P0, &[INVENTIVE_WINGSMITH])
        .counters(
            P0,
            &INVENTIVE_WINGSMITH,
            CounterKind::Named("flying".into()),
            1,
        )
        .build();
    let s = at_end_step(&s);
    assert!(s.stack.is_empty());

    // A spell cast from the hand this turn: no trigger.
    let s = Scenario::new()
        .battlefield(P0, &[INVENTIVE_WINGSMITH])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = at_end_step(&s);
    assert!(s.stack.is_empty());
}

/// Lassoed by the Law: "When this enchantment enters, exile target nonland
/// permanent an opponent controls until this enchantment leaves the
/// battlefield." and "When this enchantment enters, create a 1/1 red
/// Mercenary creature token ..."
#[test]
fn lassoed_by_the_law_exiles_until_it_leaves_and_makes_a_mercenary() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS, PLAINS])
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[LASSOED_BY_THE_LAW, DISENCHANT])
        .mana(P0, ManaType::White, 6)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let plains = s.find_on_battlefield(P1, &PLAINS).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LASSOED_BY_THE_LAW,
        vec![],
        Payment::from_pool(),
    ));
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    for bad in [plains, cub] {
        assert!(rejects_target(&s, bad), "a land / your own permanent");
    }
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    let s = resolve_all(&s);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield_named(P0, "Mercenary Token").is_some());
    // The enchantment leaving returns the creature.
    let lasso = s.find_on_battlefield(P0, &LASSOED_BY_THE_LAW).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DISENCHANT,
        vec![Target::Object(lasso)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

/// Mystical Tether: "You may cast this spell as though it had flash if you
/// pay {2} more to cast it. When this enchantment enters, exile target
/// artifact or creature an opponent controls until this enchantment leaves
/// the battlefield."
#[test]
fn mystical_tether_exiles_an_artifact_or_creature_until_it_leaves() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS, SOL_RING, PLAINS])
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[MYSTICAL_TETHER, DISENCHANT])
        .mana(P0, ManaType::White, 6)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    let plains = s.find_on_battlefield(P1, &PLAINS).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MYSTICAL_TETHER,
        vec![],
        Payment::from_pool(),
    ));
    for bad in [plains, cub] {
        assert!(rejects_target(&s, bad), "a land / your own creature");
    }
    let s = choose_targets(&s, P0, vec![Target::Object(ring)]);
    let s = resolve_all(&s);
    assert!(s.find_on_battlefield(P1, &SOL_RING).is_none(), "exiled");
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
    let tether = s.find_on_battlefield(P0, &MYSTICAL_TETHER).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DISENCHANT,
        vec![Target::Object(tether)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &SOL_RING).is_some(), "returns");
    let _ = bears;
}

#[test]
fn mystical_tether_can_be_cast_at_instant_speed_by_paying_two_more() {
    let s = Scenario::new()
        .step(Step::End)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[MYSTICAL_TETHER])
        .mana(P0, ManaType::White, 5)
        .build();
    let cast_it = |s: &GameState, payment: Payment| {
        let card = s.find_in_hand(P0, &MYSTICAL_TETHER).unwrap();
        apply(
            s,
            GameAction::cast(P0, card).payment(payment).build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(
        cast_it(&s, Payment::from_pool()).is_err(),
        "no flash without paying the surcharge"
    );
    let paid = Payment {
        additional: vec![AdditionalCost::FlashSurcharge],
        ..Payment::from_pool()
    };
    let s = cast_it(&s, paid).unwrap();
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &MYSTICAL_TETHER).is_some());
}

/// Nurturing Pixie: "Flying. When this creature enters, return up to one
/// target non-Faerie, nonland permanent you control to its owner's hand. If
/// a permanent was returned this way, put a +1/+1 counter on this
/// creature."
#[test]
fn nurturing_pixie_returns_a_permanent_and_grows() {
    let build = || {
        Scenario::new()
            .battlefield(P0, &[BEAR_CUB, NURTURING_PIXIE, PLAINS])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .hand(P0, &[NURTURING_PIXIE])
            .mana(P0, ManaType::White, 1)
            .build()
    };
    let s = build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let old_pixie = s.find_on_battlefield(P0, &NURTURING_PIXIE).unwrap();
    let plains = s.find_on_battlefield(P0, &PLAINS).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &NURTURING_PIXIE,
        vec![],
        Payment::from_pool(),
    ));
    for bad in [old_pixie, plains, theirs] {
        assert!(
            rejects_target(&s, bad),
            "a Faerie, a land or an opponent's permanent"
        );
    }
    let s = choose_targets(&s, P0, vec![Target::Object(cub)]);
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    let new_pixie = s
        .find_all_on_battlefield(P0, &NURTURING_PIXIE)
        .into_iter()
        .find(|p| *p != old_pixie)
        .unwrap();
    assert_eq!(plus_counters(&s, new_pixie), 1);
    assert!(s.has_keyword(new_pixie, Keyword::Flying));

    // Up to one: no target, no counter.
    let s = build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &NURTURING_PIXIE,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![]);
    let s = resolve_all(&s);
    let new_pixie = s
        .find_all_on_battlefield(P0, &NURTURING_PIXIE)
        .into_iter()
        .find(|p| *p != old_pixie)
        .unwrap();
    assert_eq!(plus_counters(&s, new_pixie), 0, "nothing was returned");
}

/// Outlaw Medic: "Lifelink. When this creature dies, draw a card."
#[test]
fn outlaw_medic_draws_a_card_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[OUTLAW_MEDIC])
        .hand(P1, &[LIGHTNING_BOLT])
        .library(P0, &[FOREST, ISLAND])
        .active_player(P1)
        .mana(P1, ManaType::Red, 1)
        .build();
    let medic = s.find_on_battlefield(P0, &OUTLAW_MEDIC).unwrap();
    assert!(s.has_keyword(medic, Keyword::Lifelink));
    let s = resolve_top(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(medic)],
        Payment::from_pool(),
    ));
    let s = resolve_all(&s);
    assert!(s.find_in_graveyard(P0, &OUTLAW_MEDIC).is_some());
    assert_eq!(s.player(P0).hand.len(), 1, "drew a card");
}

/// Prairie Dog: "Lifelink. At the beginning of your end step, if you haven't
/// cast a spell from your hand this turn, put a +1/+1 counter on this
/// creature. {4}{W}: Until end of turn, if you would put one or more +1/+1
/// counters on a creature you control, put that many plus one +1/+1
/// counters on it instead."
#[test]
fn prairie_dog_grows_only_if_no_spell_was_cast_from_hand() {
    let at_end_step =
        |s: &GameState| advance_until(s, |s| s.turn.step == Step::End && s.priority.is_some());
    let s = Scenario::new().battlefield(P0, &[PRAIRIE_DOG]).build();
    let dog = s.find_on_battlefield(P0, &PRAIRIE_DOG).unwrap();
    assert!(s.has_keyword(dog, Keyword::Lifelink));
    let s = resolve_top(&at_end_step(&s));
    assert_eq!(plus_counters(&s, dog), 1);

    let s = Scenario::new()
        .battlefield(P0, &[PRAIRIE_DOG])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = at_end_step(&s);
    assert!(s.stack.is_empty(), "a spell was cast from the hand");
}

#[test]
fn prairie_dog_adds_one_more_counter_for_the_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[PRAIRIE_DOG, BEAR_CUB])
        .mana(P0, ManaType::White, 5)
        .build();
    let dog = s.find_on_battlefield(P0, &PRAIRIE_DOG).unwrap();
    let i = ability_index(&s, dog, "plus one");
    let s = resolve_top(&activate(&s, P0, dog, i, vec![], Payment::from_pool()).unwrap());
    // The end step's counter becomes two.
    let s = advance_until(&s, |s| s.turn.step == Step::End && s.priority.is_some());
    let s = resolve_top(&s);
    assert_eq!(plus_counters(&s, dog), 2);
}

/// Prosperity Tycoon: "When this creature enters, create a 1/1 red Mercenary
/// creature token ... {2}, Sacrifice a token: This creature gains
/// indestructible until end of turn. Tap it."
#[test]
fn prosperity_tycoon_makes_a_mercenary_and_can_sacrifice_a_token() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[PROSPERITY_TYCOON])
        .mana(P0, ManaType::White, 6)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_all(&cast(
        &s,
        P0,
        &PROSPERITY_TYCOON,
        vec![],
        Payment::from_pool(),
    ));
    let merc = s.find_on_battlefield_named(P0, "Mercenary Token").unwrap();
    let tycoon = s.find_on_battlefield(P0, &PROSPERITY_TYCOON).unwrap();
    let i = ability_index(&s, tycoon, "Sacrifice a token");
    let sacrificing = |what: ObjectId| Payment {
        additional: vec![AdditionalCost::Sacrifice(what)],
        ..Payment::from_pool()
    };
    assert!(
        activate(&s, P0, tycoon, i, vec![], sacrificing(cub)).is_err(),
        "only a token may be sacrificed"
    );
    assert!(!s.has_keyword(tycoon, Keyword::Indestructible));
    let s = activate(&s, P0, tycoon, i, vec![], sacrificing(merc)).unwrap();
    assert!(s.find_on_battlefield_named(P0, "Mercenary Token").is_none());
    let s = resolve_top(&s);
    assert!(s.has_keyword(tycoon, Keyword::Indestructible));
    assert!(s.object(tycoon).unwrap().tapped);
}

/// Shepherd of the Clouds: "When this creature enters, return target
/// permanent card with mana value 3 or less from your graveyard to your
/// hand. Return that card to the battlefield instead if you control a
/// Mount."
#[test]
fn shepherd_of_the_clouds_returns_a_cheap_permanent_card() {
    let build = |mount: bool| {
        let mut sc = Scenario::new()
            .graveyard(P0, &[BEAR_CUB, SERRA_ANGEL, LIGHTNING_BOLT])
            .graveyard(P1, &[GRIZZLY_BEARS])
            .hand(P0, &[SHEPHERD_OF_THE_CLOUDS])
            .mana(P0, ManaType::White, 5);
        if mount {
            sc = sc.battlefield(P0, &[TRAINED_ARYNX]);
        }
        let s = sc.build();
        resolve_top(&cast(
            &s,
            P0,
            &SHEPHERD_OF_THE_CLOUDS,
            vec![],
            Payment::from_pool(),
        ))
    };
    let s = build(false);
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let theirs = s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap();
    for bad in [angel, bolt, theirs] {
        assert!(
            rejects_target(&s, bad),
            "mana value 5, an instant, an opponent's graveyard"
        );
    }
    let cub = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(cub)]));
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some(), "no Mount: to hand");
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());

    let s = build(true);
    let cub = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(cub)]));
    assert!(
        s.find_on_battlefield(P0, &BEAR_CUB).is_some(),
        "a Mount: to the battlefield"
    );
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_none());
}

/// Sheriff of Safe Passage: "This creature enters with a +1/+1 counter on
/// it plus an additional +1/+1 counter on it for each other creature you
/// control."
#[test]
fn sheriff_of_safe_passage_counts_your_other_creatures() {
    let enter = |mine: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, mine)
            .battlefield(P1, &[GRIZZLY_BEARS, GRIZZLY_BEARS])
            .hand(P0, &[SHERIFF_OF_SAFE_PASSAGE])
            .mana(P0, ManaType::White, 3)
            .build();
        let s = resolve_top(&cast(
            &s,
            P0,
            &SHERIFF_OF_SAFE_PASSAGE,
            vec![],
            Payment::from_pool(),
        ));
        let sheriff = s.find_on_battlefield(P0, &SHERIFF_OF_SAFE_PASSAGE).unwrap();
        (plus_counters(&s, sheriff), s.power(sheriff))
    };
    assert_eq!(enter(&[]), (1, Some(1)), "alone");
    assert_eq!(enter(&[BEAR_CUB, SAVANNAH_LIONS]), (3, Some(3)));
}

/// Stagecoach Security: "When this creature enters, creatures you control
/// get +1/+1 and gain vigilance until end of turn."
#[test]
fn stagecoach_security_pumps_your_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[STAGECOACH_SECURITY])
        .mana(P0, ManaType::White, 5)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_all(&cast(
        &s,
        P0,
        &STAGECOACH_SECURITY,
        vec![],
        Payment::from_pool(),
    ));
    let me = s.find_on_battlefield(P0, &STAGECOACH_SECURITY).unwrap();
    assert_eq!((s.power(cub), s.toughness(cub)), (Some(3), Some(3)));
    assert!(s.has_keyword(cub, Keyword::Vigilance));
    assert_eq!((s.power(me), s.toughness(me)), (Some(5), Some(6)));
    assert!(s.has_keyword(me, Keyword::Vigilance));
    assert_eq!((s.power(theirs), s.toughness(theirs)), (Some(2), Some(2)));
    assert!(!s.has_keyword(theirs, Keyword::Vigilance));
}

/// Sterling Keykeeper: "{2}, {T}: Tap target non-Mount creature."
#[test]
fn sterling_keykeeper_taps_a_non_mount_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[STERLING_KEYKEEPER])
        .battlefield(P1, &[GRIZZLY_BEARS, TRAINED_ARYNX])
        .mana(P0, ManaType::White, 2)
        .build();
    let keeper = s.find_on_battlefield(P0, &STERLING_KEYKEEPER).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let mount = s.find_on_battlefield(P1, &TRAINED_ARYNX).unwrap();
    let i = ability_index(&s, keeper, "Tap target non-Mount");
    assert!(
        activate(
            &s,
            P0,
            keeper,
            i,
            vec![Target::Object(mount)],
            Payment::from_pool()
        )
        .is_err(),
        "a Mount can't be targeted"
    );
    let s = activate(
        &s,
        P0,
        keeper,
        i,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    )
    .unwrap();
    assert!(s.object(keeper).unwrap().tapped);
    let s = resolve_top(&s);
    assert!(s.object(bears).unwrap().tapped);
}

/// Sterling Supplier: "Flying. When this creature enters, put a +1/+1
/// counter on another target creature you control."
#[test]
fn sterling_supplier_puts_a_counter_on_another_creature_you_control() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[STERLING_SUPPLIER])
        .mana(P0, ManaType::White, 5)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &STERLING_SUPPLIER,
        vec![],
        Payment::from_pool(),
    ));
    let me = s.find_on_battlefield(P0, &STERLING_SUPPLIER).unwrap();
    assert!(s.has_keyword(me, Keyword::Flying));
    assert!(rejects_target(&s, me), "another creature");
    assert!(rejects_target(&s, theirs), "you control");
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(cub)]));
    assert_eq!(plus_counters(&s, cub), 1);
    assert_eq!(plus_counters(&s, me), 0);
}

/// Thunder Lasso: "When this Equipment enters, attach it to target creature
/// you control. Equipped creature gets +1/+1. Whenever equipped creature
/// attacks, tap target creature defending player controls. Equip {2}"
#[test]
fn thunder_lasso_attaches_and_taps_a_defender_when_the_creature_attacks() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[THUNDER_LASSO])
        .mana(P0, ManaType::White, 3)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(&s, P0, &THUNDER_LASSO, vec![], Payment::from_pool()));
    assert!(rejects_target(&s, theirs), "a creature you control");
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(cub)]));
    assert_eq!((s.power(cub), s.toughness(cub)), (Some(3), Some(3)));
    // Attack: tap target creature defending player controls.
    let s = attack_with(&s, cub);
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    assert!(
        rejects_target(&s, cub),
        "a creature defending player controls"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(theirs)]));
    assert!(s.object(theirs).unwrap().tapped);
}

/// Trained Arynx: "Whenever this creature attacks while saddled, it gains
/// first strike until end of turn. Scry 1."
#[test]
fn trained_arynx_gains_first_strike_and_scries_when_saddled() {
    let s = Scenario::new()
        .battlefield(P0, &[TRAINED_ARYNX, BEAR_CUB])
        .library(P0, &[FOREST, ISLAND])
        .build();
    let arynx = s.find_on_battlefield(P0, &TRAINED_ARYNX).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let after = resolve_top(&attack_saddled(&s, arynx, &[cub]));
    assert!(after.has_keyword(arynx, Keyword::FirstStrike));
    let after = keep_all(&after);
    assert!(after.pending.is_none());
    let unsaddled = attack_with(&s, arynx);
    assert!(unsaddled.stack.is_empty());
    assert!(!unsaddled.has_keyword(arynx, Keyword::FirstStrike));
}

/// Vengeful Townsfolk: "Whenever one or more other creatures you control
/// die, put a +1/+1 counter on this creature." One counter however many die
/// together; its own death and an opponent's creature dying don't count.
#[test]
fn vengeful_townsfolk_grows_once_when_others_die() {
    let s = Scenario::new()
        .battlefield(P0, &[VENGEFUL_TOWNSFOLK, BEAR_CUB, SAVANNAH_LIONS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[PYROCLASM])
        .mana(P0, ManaType::Red, 2)
        .build();
    let folk = s.find_on_battlefield(P0, &VENGEFUL_TOWNSFOLK).unwrap();
    let after = resolve_all(&cast(&s, P0, &PYROCLASM, vec![], Payment::from_pool()));
    assert!(after.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert!(after.find_in_graveyard(P0, &SAVANNAH_LIONS).is_some());
    assert!(after.find_on_battlefield(P0, &VENGEFUL_TOWNSFOLK).is_some());
    assert_eq!(plus_counters(&after, folk), 1, "one counter for both");

    // Dying one at a time: a counter each time. An opponent's creature doesn't count.
    let s = Scenario::new()
        .battlefield(P0, &[VENGEFUL_TOWNSFOLK, BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P1, &[LIGHTNING_BOLT, SHOCK])
        .active_player(P1)
        .mana(P1, ManaType::Red, 2)
        .build();
    let folk = s.find_on_battlefield(P0, &VENGEFUL_TOWNSFOLK).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_all(&cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Object(theirs)],
        Payment::from_pool(),
    ));
    assert_eq!(plus_counters(&s, folk), 0, "an opponent's creature died");
    let s = resolve_all(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert_eq!(plus_counters(&s, folk), 1);
}

// ----- Fastlands -----------------------------------------------------------

/// "This land enters tapped unless you control two or fewer other lands.
/// {T}: Add {A} or {B}."
fn fastland_check(land: OracleId, colors: [ManaType; 2]) {
    let run = |mine: usize, theirs: usize| {
        let s = Scenario::new()
            .battlefield(P0, &vec![PLAINS; mine])
            .battlefield(P1, &vec![PLAINS; theirs])
            .hand(P0, std::slice::from_ref(&land))
            .build();
        let s = play_land(&s, P0, &land);
        let id = s.find_on_battlefield(P0, &land).unwrap();
        (s.object(id).unwrap().tapped, s, id)
    };
    assert!(!run(0, 0).0, "first land");
    assert!(!run(2, 0).0, "two other lands");
    assert!(run(3, 0).0, "three other lands");
    assert!(!run(2, 5).0, "the opponent's lands don't count");
    let (_, s, id) = run(0, 0);
    let index = s
        .abilities_of(id)
        .iter()
        .position(|a| matches!(a, Ability::Activated(_)))
        .expect("a mana ability");
    for color in colors {
        let paid = activate_for_mana(&s, P0, id, index, Payment::from_pool(), color).unwrap();
        assert_eq!(paid.player(P0).mana_pool.get(color), 1);
        assert_eq!(paid.player(P0).mana_pool.total(), 1);
    }
    let other = [
        ManaType::White,
        ManaType::Blue,
        ManaType::Black,
        ManaType::Red,
        ManaType::Green,
    ]
    .into_iter()
    .find(|c| !colors.contains(c))
    .unwrap();
    assert!(
        activate_for_mana(&s, P0, id, index, Payment::from_pool(), other).is_err(),
        "only its two colors"
    );
}

#[test]
fn blooming_marsh_is_a_fastland_for_black_and_green() {
    fastland_check(BLOOMING_MARSH, [ManaType::Black, ManaType::Green]);
}

#[test]
fn botanical_sanctum_is_a_fastland_for_green_and_blue() {
    fastland_check(BOTANICAL_SANCTUM, [ManaType::Green, ManaType::Blue]);
}

#[test]
fn concealed_courtyard_is_a_fastland_for_white_and_black() {
    fastland_check(CONCEALED_COURTYARD, [ManaType::White, ManaType::Black]);
}

#[test]
fn spirebluff_canal_is_a_fastland_for_blue_and_red() {
    fastland_check(SPIREBLUFF_CANAL, [ManaType::Blue, ManaType::Red]);
}

// ----- Plot ----------------------------------------------------------------

/// Plots the card from hand paying exactly `mana` of `color` (one less is
/// refused), checks it can't be cast the turn it was plotted, and casts it
/// without paying its mana cost on the controller's next turn. Returns the
/// state with that spell on the stack.
fn plot_then_cast_free(card: OracleId, color: ManaType, mana: u32) -> GameState {
    let build = |n: u32| {
        Scenario::new()
            .hand(P0, std::slice::from_ref(&card))
            .library(P0, &[FOREST; 8])
            .library(P1, &[FOREST; 8])
            .mana(P0, color, n)
            .build()
    };
    let plot = |s: &GameState| {
        let c = s.find_in_hand(P0, &card).unwrap();
        apply(
            s,
            GameAction::plot(P0, c)
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(plot(&build(mana - 1)).is_err(), "one mana short");
    let plotted = plot(&build(mana)).unwrap();
    let exiled_card = exiled(&plotted, &card);
    assert_eq!(plotted.object(exiled_card).unwrap().plotted_turn, Some(1));
    assert!(
        cast_from(&plotted, P0, exiled_card, vec![], free()).is_err(),
        "not the turn it was plotted"
    );
    let mut g = Game { s: plotted };
    g.advance_to(3, Step::PrecombatMain);
    g.act(GameAction::cast(P0, exiled_card).payment(free()).build());
    g.s
}

/// Dust Animus: "Plot {1}{W}" (a plotted cast with fewer than five untapped
/// lands enters without counters).
#[test]
fn dust_animus_can_be_plotted() {
    let s = plot_then_cast_free(DUST_ANIMUS, ManaType::White, 2);
    let s = resolve_top(&s);
    let animus = s.find_on_battlefield(P0, &DUST_ANIMUS).unwrap();
    assert_eq!(plus_counters(&s, animus), 0);
}

/// Sheriff of Safe Passage: "Plot {1}{W}"
#[test]
fn sheriff_of_safe_passage_can_be_plotted() {
    let s = plot_then_cast_free(SHERIFF_OF_SAFE_PASSAGE, ManaType::White, 2);
    let s = resolve_top(&s);
    let sheriff = s.find_on_battlefield(P0, &SHERIFF_OF_SAFE_PASSAGE).unwrap();
    assert_eq!(plus_counters(&s, sheriff), 1);
}

/// Stagecoach Security: "Plot {3}{W}"
#[test]
fn stagecoach_security_can_be_plotted() {
    let s = plot_then_cast_free(STAGECOACH_SECURITY, ManaType::White, 4);
    let s = resolve_all(&s);
    let me = s.find_on_battlefield(P0, &STAGECOACH_SECURITY).unwrap();
    assert_eq!((s.power(me), s.toughness(me)), (Some(5), Some(6)));
}

/// Casts a spree spell from P0's hand with the chosen modes (indices) and
/// the targets of those modes in order, paying from the pool.
fn spree_cast(
    s: &GameState,
    card: &OracleId,
    modes: Vec<usize>,
    targets: Vec<Target>,
) -> GameState {
    let id = s.find_in_hand(P0, card).unwrap();
    act(
        s,
        GameAction::cast(P0, id)
            .modes(modes)
            .targets(targets)
            .payment(Payment::from_pool())
            .build(),
    )
}

/// Whether casting the spree spell this way is refused.
fn spree_refused(s: &GameState, card: &OracleId, modes: Vec<usize>, targets: Vec<Target>) -> bool {
    let id = s.find_in_hand(P0, card).unwrap();
    apply(
        s,
        GameAction::cast(P0, id)
            .modes(modes)
            .targets(targets)
            .payment(Payment::from_pool())
            .build(),
        &ApplyFlags::NONE,
    )
    .is_err()
}

/// Omenport Vigilante: "This creature has double strike as long as you've
/// committed a crime this turn."
#[test]
fn omenport_vigilante_has_double_strike_after_a_crime() {
    let s = Scenario::new()
        .battlefield(P0, &[OMENPORT_VIGILANTE])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let vigilante = s.find_on_battlefield(P0, &OMENPORT_VIGILANTE).unwrap();
    assert!(!s.has_keyword(vigilante, Keyword::DoubleStrike));
    // Targeting yourself isn't a crime.
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    assert!(!s.has_keyword(vigilante, Keyword::DoubleStrike));
    // Targeting an opponent is.
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert!(s.has_keyword(vigilante, Keyword::DoubleStrike));
}

/// Getaway Glamer, first mode ({W} + {1}): exile a nontoken creature and it
/// returns under its owner's control at the beginning of the next end step.
#[test]
fn getaway_glamer_flickers_a_nontoken_creature_at_end_step() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[GETAWAY_GLAMER])
        .mana(P0, ManaType::White, 2)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = spree_cast(&s, &GETAWAY_GLAMER, vec![0], vec![Target::Object(bears)]);
    assert_eq!(s.player(P0).mana_pool.total(), 0, "{{W}}+{{1}}");
    let s = resolve_top(&s);
    assert!(
        s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none(),
        "exiled"
    );
    let s = advance_until(&s, |s| s.turn.step == Step::End && s.priority.is_some());
    let s = resolve_all(&s);
    assert!(
        s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some(),
        "back under its owner's control"
    );
}

/// Getaway Glamer: the first mode targets nontoken creatures only.
#[test]
fn getaway_glamer_refuses_a_token() {
    let s = Scenario::new()
        .permanent(
            P1,
            mtg_engine::cards::tokens::token(&mtg_engine::cards::token_ids::MERCENARY).unwrap(),
        )
        .hand(P0, &[GETAWAY_GLAMER])
        .mana(P0, ManaType::White, 2)
        .build();
    let token = s.find_on_battlefield_named(P1, "Mercenary Token").unwrap();
    assert!(spree_refused(
        &s,
        &GETAWAY_GLAMER,
        vec![0],
        vec![Target::Object(token)]
    ));
}

/// Getaway Glamer, second mode ({W} + {2}): "Destroy target creature if no
/// other creature has greater power." The 4/4 dies; a 2/2 doesn't while a
/// bigger creature is around; a tie with another creature still destroys.
#[test]
fn getaway_glamer_destroys_only_a_creature_with_the_greatest_power() {
    let run = |mine: &[OracleId], theirs: &[OracleId], who: PlayerId, target: OracleId| {
        let s = Scenario::new()
            .battlefield(P0, mine)
            .battlefield(P1, theirs)
            .hand(P0, &[GETAWAY_GLAMER])
            .mana(P0, ManaType::White, 3)
            .build();
        let id = s.find_on_battlefield(who, &target).unwrap();
        let s = resolve_top(&spree_cast(
            &s,
            &GETAWAY_GLAMER,
            vec![1],
            vec![Target::Object(id)],
        ));
        s.object(id).is_none() || s.find_on_battlefield(who, &target).is_none()
    };
    let both = [GRIZZLY_BEARS, SAVANNAH_LIONS];
    assert!(run(&[SERRA_ANGEL], &both, P0, SERRA_ANGEL), "the greatest");
    assert!(
        !run(&[SERRA_ANGEL], &both, P1, GRIZZLY_BEARS),
        "the angel has more power"
    );
    assert!(
        run(&[GRIZZLY_BEARS], &[GRIZZLY_BEARS], P1, GRIZZLY_BEARS),
        "equal power isn't greater"
    );
}

/// One Last Job: "+ {2} — Return target creature card from your graveyard
/// to the battlefield." ({2}{W} + {2}); not an opponent's graveyard.
#[test]
fn one_last_job_returns_a_creature_card() {
    let s = Scenario::new()
        .graveyard(P0, &[GRIZZLY_BEARS])
        .graveyard(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[ONE_LAST_JOB])
        .mana(P0, ManaType::White, 6)
        .build();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_in_graveyard(P1, &SAVANNAH_LIONS).unwrap();
    assert!(
        spree_refused(&s, &ONE_LAST_JOB, vec![0], vec![Target::Object(theirs)]),
        "their graveyard"
    );
    let s = spree_cast(&s, &ONE_LAST_JOB, vec![0], vec![Target::Object(bears)]);
    assert_eq!(s.player(P0).mana_pool.total(), 1, "{{2}}{{W}} + {{2}}");
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// One Last Job: "+ {1} — Return target Mount or Vehicle card from your
/// graveyard" and "+ {1} — … Aura or Equipment card … attached to a
/// creature you control", together ({2}{W} + {1} + {1}).
#[test]
fn one_last_job_returns_a_mount_and_attaches_an_aura() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .graveyard(P0, &[UNSWERVING_SLOTH, PACIFISM, ADVENTURERS_AIRSHIP])
        .hand(P0, &[ONE_LAST_JOB])
        .mana(P0, ManaType::White, 5)
        .build();
    let sloth = s.find_in_graveyard(P0, &UNSWERVING_SLOTH).unwrap();
    let aura = s.find_in_graveyard(P0, &PACIFISM).unwrap();
    let airship = s.find_in_graveyard(P0, &ADVENTURERS_AIRSHIP).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    // A Vehicle is a legal target of the second mode too, an Aura isn't.
    assert!(!spree_refused(
        &s,
        &ONE_LAST_JOB,
        vec![1],
        vec![Target::Object(airship)]
    ));
    assert!(spree_refused(
        &s,
        &ONE_LAST_JOB,
        vec![1],
        vec![Target::Object(aura)]
    ));
    let s = spree_cast(
        &s,
        &ONE_LAST_JOB,
        vec![1, 2],
        vec![Target::Object(sloth), Target::Object(aura)],
    );
    assert_eq!(
        s.player(P0).mana_pool.total(),
        0,
        "{{2}}{{W}} + {{1}} + {{1}}"
    );
    let mut s = resolve_top(&s);
    if matches!(s.pending, Some(Decision::EffectChoice { .. })) {
        s = choose(&s, P0, vec![bears]);
    }
    assert!(s.find_on_battlefield(P0, &UNSWERVING_SLOTH).is_some());
    let aura = s.find_on_battlefield(P0, &PACIFISM).unwrap();
    assert_eq!(s.object(aura).unwrap().attached_to, Some(bears));
}

/// One Last Job: "The Aura or Equipment must be able to be legally attached
/// to the creature you choose" (ruling): Black Knight (protection from
/// white) can't be chosen for Pacifism, so it goes on the Bears with no
/// choice; an Equipment goes on a creature.
#[test]
fn one_last_job_chooses_only_a_creature_it_can_attach_to() {
    let position = |card: OracleId| {
        Scenario::new()
            .battlefield(P0, &[BLACK_KNIGHT, GRIZZLY_BEARS])
            .graveyard(P0, &[card])
            .hand(P0, &[ONE_LAST_JOB])
            .mana(P0, ManaType::White, 4)
            .build()
    };
    let s = position(PACIFISM);
    let aura = s.find_in_graveyard(P0, &PACIFISM).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&spree_cast(
        &s,
        &ONE_LAST_JOB,
        vec![2],
        vec![Target::Object(aura)],
    ));
    assert!(s.pending.is_none(), "only the Bears: {:?}", s.pending);
    let aura = s.find_on_battlefield(P0, &PACIFISM).unwrap();
    assert_eq!(s.object(aura).unwrap().attached_to, Some(bears));

    let s = position(LEONIN_SCIMITAR);
    let gear = s.find_in_graveyard(P0, &LEONIN_SCIMITAR).unwrap();
    let knight = s.find_on_battlefield(P0, &BLACK_KNIGHT).unwrap();
    let s = resolve_top(&spree_cast(
        &s,
        &ONE_LAST_JOB,
        vec![2],
        vec![Target::Object(gear)],
    ));
    let s = choose(&s, P0, vec![knight]);
    let gear = s.find_on_battlefield(P0, &LEONIN_SCIMITAR).unwrap();
    assert_eq!(s.object(gear).unwrap().attached_to, Some(knight));
}

/// Requisition Raid: "+ {1} — Destroy target artifact. + {1} — Destroy
/// target enchantment. + {1} — Put a +1/+1 counter on each creature target
/// player controls." All three: {W} + {1} + {1} + {1}.
#[test]
fn requisition_raid_destroys_and_counters() {
    let s = Scenario::new()
        .battlefield(P1, &[SOL_RING, GRIZZLY_BEARS, SAVANNAH_LIONS])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P1, &PACIFISM, P1, &GRIZZLY_BEARS)
        .hand(P0, &[REQUISITION_RAID])
        .mana(P0, ManaType::White, 4)
        .build();
    let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    let pacifism = s.find_on_battlefield(P1, &PACIFISM).unwrap();
    let theirs = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = spree_cast(
        &s,
        &REQUISITION_RAID,
        vec![0, 1, 2],
        vec![
            Target::Object(ring),
            Target::Object(pacifism),
            Target::Player(P1),
        ],
    );
    assert_eq!(s.player(P0).mana_pool.total(), 0);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P1, &SOL_RING).is_none());
    assert!(s.find_on_battlefield(P1, &PACIFISM).is_none());
    assert_eq!(plus_counters(&s, theirs), 1);
    assert_eq!(plus_counters(&s, mine), 0, "only target player's creatures");
}

/// Requisition Raid: choosing no mode is refused, and the first mode needs
/// an artifact.
#[test]
fn requisition_raid_needs_a_mode_and_a_legal_target() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[REQUISITION_RAID])
        .mana(P0, ManaType::White, 2)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        spree_refused(&s, &REQUISITION_RAID, vec![], vec![]),
        "no mode"
    );
    assert!(
        spree_refused(&s, &REQUISITION_RAID, vec![0], vec![Target::Object(bears)]),
        "a creature isn't an artifact"
    );
}

/// Rustler Rampage: "+ {1} — Untap all creatures target player controls.
/// + {1} — Target creature gains double strike until end of turn."
#[test]
fn rustler_rampage_untaps_and_gives_double_strike() {
    let s = Scenario::new()
        .battlefield_tapped(P1, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
        .battlefield(P0, &[SERRA_ANGEL])
        .hand(P0, &[RUSTLER_RAMPAGE])
        .mana(P0, ManaType::White, 3)
        .build();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let s = spree_cast(
        &s,
        &RUSTLER_RAMPAGE,
        vec![0, 1],
        vec![Target::Player(P1), Target::Object(angel)],
    );
    assert_eq!(s.player(P0).mana_pool.total(), 0, "{{W}}+{{1}}+{{1}}");
    let s = resolve_top(&s);
    for id in s.find_all_on_battlefield(P1, &GRIZZLY_BEARS) {
        assert!(!s.object(id).unwrap().tapped);
    }
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    assert!(!s.object(lions).unwrap().tapped);
    assert!(s.has_keyword(angel, Keyword::DoubleStrike));
}

/// One Last Job's third mode with no creature to attach to: an Aura can't
/// enter (303.4i) and stays in the graveyard; an Equipment enters
/// unattached (301.5c).
#[test]
fn one_last_job_with_no_creature_to_attach_to() {
    let run = |card: OracleId| {
        let s = Scenario::new()
            .graveyard(P0, std::slice::from_ref(&card))
            .hand(P0, &[ONE_LAST_JOB])
            .mana(P0, ManaType::White, 4)
            .build();
        let target = s.find_in_graveyard(P0, &card).unwrap();
        let s = resolve_top(&spree_cast(
            &s,
            &ONE_LAST_JOB,
            vec![2],
            vec![Target::Object(target)],
        ));
        (
            s.find_on_battlefield(P0, &card).is_some(),
            s.find_in_graveyard(P0, &card).is_some(),
        )
    };
    assert_eq!(run(PACIFISM), (false, true), "the Aura stays");
    assert_eq!(
        run(BLACKBLADE_REFORGED),
        (true, false),
        "the Equipment enters"
    );
}

/// Dust Animus with Vorinclex and Winding Constrictor: each kind of counter
/// it enters with is doubled and gets one more, in the order chosen (616.1).
#[test]
fn dust_animus_enters_with_modified_counters() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[VORINCLEX_MONSTROUS_RAIDER, WINDING_CONSTRICTOR])
        .battlefield(P0, &[PLAINS; 5])
        .hand(P0, &[DUST_ANIMUS])
        .build();
    let mut s = play(&s, P0, &DUST_ANIMUS, vec![]);
    while s.pending.is_some() {
        s = option(&s, P0, 0);
    }
    let animus = s.object(bf(&s, P0, &DUST_ANIMUS)).unwrap();
    let counters = |kind| animus.counter(&kind);
    let (plus, lifelink) = (
        counters(CounterKind::PlusOnePlusOne),
        counters(CounterKind::Named("lifelink".into())),
    );
    assert!(
        matches!((plus, lifelink), (5, 3) | (6, 4)),
        "{plus} {lifelink}"
    );
}
