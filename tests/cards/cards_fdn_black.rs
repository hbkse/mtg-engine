//! Behaviour tests for the black Foundations (FDN) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

/// Casts from P0's hand, paying from the pool.
fn cast0(s: &GameState, card: &OracleId, targets: Vec<Target>) -> GameState {
    cast(s, P0, card, targets, Payment::from_pool())
}

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn in_graveyard(s: &GameState, p: PlayerId, card: &OracleId) -> bool {
    s.find_in_graveyard(p, card).is_some()
}

fn in_hand(s: &GameState, p: PlayerId, card: &OracleId) -> bool {
    s.find_in_hand(p, card).is_some()
}

fn gy(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_in_graveyard(p, card)
        .unwrap_or_else(|| panic!("{card} not in {p}'s graveyard"))
}

fn plus_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn tokens_named(s: &GameState, p: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == p && o.card.is_token && o.card.name == name)
        .map(|o| o.id)
        .collect()
}

/// Resolves the top of the stack and, if it put a triggered ability that
/// needs targets on the stack, answers with `targets`.
fn resolve_then_target(s: &GameState, targets: Vec<Target>) -> GameState {
    let s = resolve_top(s);
    assert!(
        matches!(s.pending, Some(Decision::TriggerTargets { .. })),
        "expected trigger targets, got {:?}",
        s.pending
    );
    choose_targets(&s, P0, targets)
}

/// Passes priority until the defending player is asked for blockers.
fn to_blocks(s: &GameState) -> GameState {
    advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    })
}

fn attack_with(s: &GameState, attackers: &[ObjectId]) -> GameState {
    attack(s, P0, attackers, P1)
}

// ---------------------------------------------------------------------------

#[test]
fn abyssal_harvester() {
    // A Nightmare token from an earlier activation is already out.
    let nightmare =
        CardDefinition::creature_token("Nightmare", &[Color::Black], &["Nightmare"], 2, 2);
    let mut g = Game::from(
        Scenario::new()
            .battlefield(P0, &[ABYSSAL_HARVESTER])
            .permanent(P0, nightmare)
            .battlefield(P1, &[BEAR_CUB])
            .graveyard(P1, &[SAVANNAH_LIONS])
            .library(P0, &[SWAMP; 2])
            .library(P1, &[FOREST; 2])
            .hand(P0, &[DEATHMARK]),
    );
    // Two turns later, Savannah Lions has been in the graveyard a while.
    g.advance_to(3, Step::PrecombatMain);
    let s = Scenario::new().mana(P0, ManaType::Black, 1).add_to(&g.s);
    let harvester = bf(&s, P0, &ABYSSAL_HARVESTER);
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = resolve_top(&cast0(&s, &DEATHMARK, vec![obj(bear)]));
    let dead_bear = gy(&s, P1, &BEAR_CUB);

    // A creature card put there before this turn is not a legal target.
    let lions = gy(&s, P1, &SAVANNAH_LIONS);
    assert!(activate(&s, P0, harvester, 0, vec![obj(lions)], Payment::default()).is_err());

    let s = activate(
        &s,
        P0,
        harvester,
        0,
        vec![obj(dead_bear)],
        Payment::default(),
    )
    .unwrap();
    let s = resolve_top(&s);
    assert!(s.object(harvester).unwrap().tapped);
    assert!(!in_graveyard(&s, P1, &BEAR_CUB), "the card was exiled");
    assert!(
        s.exile
            .iter()
            .any(|id| s.object(*id).unwrap().card.oracle_id == Some(BEAR_CUB))
    );
    let copy = s
        .permanents()
        .find(|o| o.controller == P0 && o.card.is_token && o.card.name == "Bear Cub")
        .map(|o| o.id)
        .expect("a token copy of Bear Cub");
    let chars = s.characteristics(copy).unwrap();
    assert!(chars.subtypes.iter().any(|t| t == "Nightmare"));
    assert!(chars.subtypes.iter().any(|t| t == "Bear"));
    assert_eq!(s.power(copy), Some(2));
    assert!(
        tokens_named(&s, P0, "Nightmare Token").is_empty(),
        "the other Nightmare token was exiled"
    );
}

#[test]
fn abyssal_harvester_needs_a_card_put_there_this_turn() {
    // A Scenario's graveyard has been there since before this turn; only
    // `graveyard_this_turn` cards were put there this turn.
    let s = Scenario::new()
        .battlefield(P0, &[ABYSSAL_HARVESTER])
        .graveyard(P1, &[SAVANNAH_LIONS])
        .graveyard_this_turn(P1, &[BEAR_CUB])
        .build();
    let harvester = bf(&s, P0, &ABYSSAL_HARVESTER);
    let lions = gy(&s, P1, &SAVANNAH_LIONS);
    let bear = gy(&s, P1, &BEAR_CUB);
    assert!(activate(&s, P0, harvester, 0, vec![obj(lions)], Payment::default()).is_err());
    let s =
        resolve_top(&activate(&s, P0, harvester, 0, vec![obj(bear)], Payment::default()).unwrap());
    assert!(!in_graveyard(&s, P1, &BEAR_CUB));
    assert_eq!(tokens_named(&s, P0, "Bear Cub").len(), 1);
}

#[test]
fn arbiter_of_woe() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[ARBITER_OF_WOE])
        .library(P0, &[SWAMP])
        .hand(P1, &[FOREST])
        .mana(P0, ManaType::Black, 6)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    // The sacrifice is required.
    assert!(try_cast(&s, P0, &ARBITER_OF_WOE, vec![], Payment::default()).is_err());
    let s = cast(
        &s,
        P0,
        &ARBITER_OF_WOE,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Sacrifice(bear)],
            ..Payment::default()
        },
    );
    assert!(in_graveyard(&s, P0, &BEAR_CUB));
    let s = resolve_top(&s);
    let arbiter = bf(&s, P0, &ARBITER_OF_WOE);
    assert!(s.has_keyword(arbiter, Keyword::Flying));
    let mut s = resolve_top(&s);
    if let Some(Decision::EffectChoice { player: P1, .. })
    | Some(Decision::Discard { player: P1, .. }) = s.pending
    {
        let card = s.player(P1).hand[0];
        s = choose(&s, P1, vec![card]);
    }
    assert!(s.player(P1).hand.is_empty(), "the opponent discarded");
    assert!(in_graveyard(&s, P1, &FOREST));
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).life, 22);
    assert!(in_hand(&s, P0, &SWAMP), "drew a card");
}

#[test]
fn bloodtithe_collector() {
    // No opponent lost life this turn: no trigger.
    let s = Scenario::new()
        .hand(P0, &[BLOODTITHE_COLLECTOR])
        .hand(P1, &[FOREST])
        .mana(P0, ManaType::Black, 5)
        .build();
    let s = resolve_top(&cast0(&s, &BLOODTITHE_COLLECTOR, vec![]));
    assert!(s.stack.is_empty());
    assert!(s.has_keyword(bf(&s, P0, &BLOODTITHE_COLLECTOR), Keyword::Flying));
    assert_eq!(s.player(P1).hand.len(), 1);

    // After the opponent lost life, each opponent discards a card.
    let s = Scenario::new()
        .hand(P0, &[VAMPIRE_SPAWN, BLOODTITHE_COLLECTOR])
        .hand(P1, &[FOREST])
        .mana(P0, ManaType::Black, 8)
        .build();
    let s = resolve_top(&resolve_top(&cast0(&s, &VAMPIRE_SPAWN, vec![])));
    assert_eq!(s.player(P1).life, 18);
    let mut s = resolve_top(&resolve_top(&cast0(&s, &BLOODTITHE_COLLECTOR, vec![])));
    if s.pending.is_some() {
        let card = s.player(P1).hand[0];
        s = choose(&s, P1, vec![card]);
    }
    assert!(s.player(P1).hand.is_empty());
    assert!(in_graveyard(&s, P1, &FOREST));
}

#[test]
fn cemetery_recruitment() {
    // A Zombie card: return it and draw.
    let s = Scenario::new()
        .graveyard(P0, &[MAALFELD_TWINS, BEAR_CUB])
        .library(P0, &[SWAMP])
        .hand(P0, &[CEMETERY_RECRUITMENT])
        .mana(P0, ManaType::Black, 2)
        .build();
    let twins = gy(&s, P0, &MAALFELD_TWINS);
    let bear = gy(&s, P0, &BEAR_CUB);
    let after = resolve_top(&cast0(&s, &CEMETERY_RECRUITMENT, vec![obj(twins)]));
    assert!(in_hand(&after, P0, &MAALFELD_TWINS));
    assert!(in_hand(&after, P0, &SWAMP), "a Zombie card: draw a card");
    // A non-Zombie creature card: return it only.
    let after = resolve_top(&cast0(&s, &CEMETERY_RECRUITMENT, vec![obj(bear)]));
    assert!(in_hand(&after, P0, &BEAR_CUB));
    assert!(!in_hand(&after, P0, &SWAMP));
}

#[test]
fn crossway_troublemakers() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(
            P0,
            &[CROSSWAY_TROUBLEMAKERS, PULSE_TRACKER, VAMPIRE_NEONATE],
        )
        .build();
    let tracker = bf(&s, P0, &PULSE_TRACKER);
    let neonate = bf(&s, P0, &VAMPIRE_NEONATE);
    assert!(!s.has_keyword(tracker, Keyword::Deathtouch));
    let s = attack_with(&s, &[tracker]);
    assert!(s.has_keyword(tracker, Keyword::Deathtouch));
    assert!(s.has_keyword(tracker, Keyword::Lifelink));
    assert!(!s.has_keyword(neonate, Keyword::Lifelink), "not attacking");

    // Whenever a Vampire you control dies, you may pay 2 life to draw.
    let s = Scenario::new()
        .battlefield(P0, &[CROSSWAY_TROUBLEMAKERS, PULSE_TRACKER])
        .hand(P0, &[MOMENT_OF_CRAVING])
        .library(P0, &[SWAMP])
        .mana(P0, ManaType::Black, 2)
        .build();
    let tracker = bf(&s, P0, &PULSE_TRACKER);
    let s = resolve_top(&cast0(&s, &MOMENT_OF_CRAVING, vec![obj(tracker)]));
    assert!(in_graveyard(&s, P0, &PULSE_TRACKER));
    assert_eq!(s.player(P0).life, 22);
    let s = resolve_top(&s);
    let paid = pay(&s, P0, Some(Payment::default()));
    assert_eq!(paid.player(P0).life, 20);
    assert!(in_hand(&paid, P0, &SWAMP));
    let declined = pay(&s, P0, None);
    assert_eq!(declined.player(P0).life, 22);
    assert!(!in_hand(&declined, P0, &SWAMP));
}

#[test]
fn crypt_feaster() {
    let base = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[CRYPT_FEASTER]);
    let s = base.clone().graveyard(P0, &[SWAMP; 7]).build();
    let feaster = bf(&s, P0, &CRYPT_FEASTER);
    assert!(s.has_keyword(feaster, Keyword::Menace));
    let s = resolve_top(&attack_with(&s, &[feaster]));
    assert_eq!(s.power(feaster), Some(5), "threshold: +2/+0");
    assert_eq!(s.toughness(feaster), Some(4));

    let s = base.graveyard(P0, &[SWAMP; 6]).build();
    let s = attack_with(&s, &[feaster]);
    assert!(s.stack.is_empty(), "only six cards: no trigger");
    assert_eq!(s.power(feaster), Some(3));
}

#[test]
fn deadly_plot() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL])
        .graveyard(P0, &[MAALFELD_TWINS, BEAR_CUB])
        .hand(P0, &[DEADLY_PLOT])
        .mana(P0, ManaType::Black, 4)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let after = resolve_top(&cast_mode(
        &s,
        P0,
        &DEADLY_PLOT,
        vec![obj(angel)],
        Payment::default(),
        Some(0),
    ));
    assert!(in_graveyard(&after, P1, &SERRA_ANGEL));

    let twins = gy(&s, P0, &MAALFELD_TWINS);
    let after = resolve_top(&cast_mode(
        &s,
        P0,
        &DEADLY_PLOT,
        vec![obj(twins)],
        Payment::default(),
        Some(1),
    ));
    let twins = bf(&after, P0, &MAALFELD_TWINS);
    assert!(after.object(twins).unwrap().tapped, "returned tapped");
    // Only Zombie creature cards.
    let bear = gy(&s, P0, &BEAR_CUB);
    let card = s.find_in_hand(P0, &DEADLY_PLOT).unwrap();
    let err = apply(
        &s,
        GameAction::cast(P0, card)
            .targets(vec![obj(bear)])
            .mode(1)
            .build(),
        &ApplyFlags::NONE,
    );
    assert!(err.is_err());
}

#[test]
fn death_baron() {
    let s = Scenario::new()
        .battlefield(P0, &[SKELETON_ARCHER, MAALFELD_TWINS, BEAR_CUB])
        .battlefield(P1, &[CRYPT_FEASTER])
        .hand(P0, &[DEATH_BARON])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = resolve_top(&cast0(&s, &DEATH_BARON, vec![]));
    let baron = bf(&s, P0, &DEATH_BARON);
    let archer = bf(&s, P0, &SKELETON_ARCHER);
    let twins = bf(&s, P0, &MAALFELD_TWINS);
    let bear = bf(&s, P0, &BEAR_CUB);
    let theirs = bf(&s, P1, &CRYPT_FEASTER);
    assert_eq!((s.power(archer), s.toughness(archer)), (Some(4), Some(4)));
    assert!(s.has_keyword(archer, Keyword::Deathtouch));
    assert_eq!((s.power(twins), s.toughness(twins)), (Some(5), Some(5)));
    assert!(s.has_keyword(twins, Keyword::Deathtouch));
    assert_eq!(s.power(baron), Some(2), "not itself");
    assert!(!s.has_keyword(baron, Keyword::Deathtouch));
    assert_eq!(s.power(bear), Some(2));
    assert_eq!(s.power(theirs), Some(3), "only Zombies you control");
}

#[test]
fn deathmark() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB, SAVANNAH_LIONS, PULSE_TRACKER])
        .hand(P0, &[DEATHMARK])
        .mana(P0, ManaType::Black, 1)
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let tracker = bf(&s, P1, &PULSE_TRACKER);
    assert!(in_graveyard(
        &resolve_top(&cast0(&s, &DEATHMARK, vec![obj(bear)])),
        P1,
        &BEAR_CUB
    ));
    assert!(in_graveyard(
        &resolve_top(&cast0(&s, &DEATHMARK, vec![obj(lions)])),
        P1,
        &SAVANNAH_LIONS
    ));
    assert!(try_cast(&s, P0, &DEATHMARK, vec![obj(tracker)], Payment::default()).is_err());
}

#[test]
fn demonic_pact() {
    let mut g = Game::from(
        Scenario::new()
            .active_player(P1)
            .turn(2)
            .step(Step::End)
            .battlefield(P0, &[DEMONIC_PACT])
            .library(P0, &[SWAMP; 5])
            .library(P1, &[FOREST; 5]),
    );
    g.advance_to(3, Step::Upkeep);
    let Some(Decision::TriggerMode { available, .. }) = g.s.pending.clone() else {
        panic!("expected a mode choice, got {:?}", g.s.pending);
    };
    assert_eq!(available, vec![0, 1, 2, 3]);
    // Draw two cards.
    let hand = g.s.player(P0).hand.len();
    g.act(GameAction::ChooseOption {
        player: P0,
        option: 2,
    });
    g.resolve_top();
    assert_eq!(g.s.player(P0).hand.len(), hand + 2);

    // Next upkeep: that mode is gone. Deal 4 to the opponent and gain 4.
    g.advance_to(5, Step::Upkeep);
    let Some(Decision::TriggerMode { available, .. }) = g.s.pending.clone() else {
        panic!("expected a mode choice, got {:?}", g.s.pending);
    };
    assert_eq!(available, vec![0, 1, 3]);
    g.act(GameAction::ChooseOption {
        player: P0,
        option: 0,
    });
    if matches!(g.s.pending, Some(Decision::TriggerTargets { .. })) {
        g.act(GameAction::ChooseTargets {
            player: P0,
            targets: vec![Target::Player(P1)],
        });
    }
    g.resolve_top();
    assert_eq!(g.life(P1), 16);
    assert_eq!(g.life(P0), 24);
}

#[test]
fn demonic_pact_last_mode_loses_the_game() {
    let mut g = Game::from(
        Scenario::new()
            .active_player(P1)
            .turn(2)
            .step(Step::End)
            .battlefield(P0, &[DEMONIC_PACT])
            .library(P0, &[SWAMP; 10])
            .library(P1, &[FOREST; 5])
            .hand(P1, &[FOREST, FOREST, FOREST]),
    );
    g.advance_to(3, Step::Upkeep);
    g.act(GameAction::ChooseOption {
        player: P0,
        option: 1,
    });
    if matches!(g.s.pending, Some(Decision::TriggerTargets { .. })) {
        g.act(GameAction::ChooseTargets {
            player: P0,
            targets: vec![Target::Player(P1)],
        });
    }
    g.resolve_top();
    if let Some(Decision::EffectChoice { player: P1, .. })
    | Some(Decision::Discard { player: P1, .. }) = g.s.pending
    {
        let two = g.s.player(P1).hand[..2].to_vec();
        g.act(GameAction::ChooseObjects {
            player: P1,
            objects: two,
        });
    }
    assert_eq!(
        g.s.player(P1).hand.len(),
        1,
        "target opponent discarded two cards"
    );
    for (turn, option) in [(5, 2), (7, 0)] {
        g.advance_to(turn, Step::Upkeep);
        g.act(GameAction::ChooseOption { player: P0, option });
        if matches!(g.s.pending, Some(Decision::TriggerTargets { .. })) {
            g.act(GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Player(P1)],
            });
        }
        g.resolve_top();
    }
    g.advance_to(9, Step::Upkeep);
    let Some(Decision::TriggerMode { available, .. }) = g.s.pending.clone() else {
        panic!("expected a mode choice, got {:?}", g.s.pending);
    };
    assert_eq!(available, vec![3]);
    g.act(GameAction::ChooseOption {
        player: P0,
        option: 3,
    });
    g.resolve_top();
    assert!(g.s.is_finished());
    assert_eq!(g.s.player(P0).status, PlayerStatus::Lost);
}

#[test]
fn desecration_demon() {
    let mut g = Game::from(
        Scenario::new()
            .battlefield(P0, &[DESECRATION_DEMON])
            .battlefield(P1, &[BEAR_CUB]),
    );
    let demon = g.bf(P0, &DESECRATION_DEMON);
    assert!(g.s.has_keyword(demon, Keyword::Flying));
    g.advance_to(1, Step::BeginningOfCombat);
    assert_eq!(g.s.stack.len(), 1);
    g.resolve_top();
    let bear = g.bf(P1, &BEAR_CUB);
    // The opponent may decline.
    let mut declined = Game { s: g.s.clone() };
    declined.act(GameAction::ChooseObjects {
        player: P1,
        objects: vec![],
    });
    assert!(!declined.s.object(demon).unwrap().tapped);
    assert_eq!(plus_counters(&declined.s, demon), 0);
    // Or sacrifice a creature: tap the Demon and put a +1/+1 counter on it.
    g.act(GameAction::ChooseObjects {
        player: P1,
        objects: vec![bear],
    });
    assert!(in_graveyard(&g.s, P1, &BEAR_CUB));
    assert!(g.s.object(demon).unwrap().tapped);
    assert_eq!(plus_counters(&g.s, demon), 1);
    assert_eq!(g.s.power(demon), Some(7));

    // Each combat, the opponent's too.
    let mut g = Game::from(
        Scenario::new()
            .active_player(P1)
            .battlefield(P0, &[DESECRATION_DEMON])
            .battlefield(P1, &[BEAR_CUB]),
    );
    g.advance_to(1, Step::BeginningOfCombat);
    assert_eq!(g.s.stack.len(), 1);
}

#[test]
fn dread_summons() {
    let s = Scenario::new()
        .library(P0, &[BEAR_CUB, SWAMP])
        .library(P1, &[SAVANNAH_LIONS, SERRA_ANGEL, FOREST])
        .hand(P0, &[DREAD_SUMMONS])
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &DREAD_SUMMONS,
        vec![],
        2,
        Payment::default(),
    ));
    assert_eq!(s.player(P0).graveyard.len(), 3, "milled two plus the spell");
    assert_eq!(s.player(P1).graveyard.len(), 2);
    assert_eq!(s.player(P1).library.len(), 1);
    let zombies = tokens_named(&s, P0, "Zombie Token");
    assert_eq!(zombies.len(), 3, "three creature cards were milled");
    for z in zombies {
        assert!(s.object(z).unwrap().tapped);
        assert_eq!((s.power(z), s.toughness(z)), (Some(2), Some(2)));
        assert_eq!(s.object(z).unwrap().card.colors, vec![Color::Black]);
    }
}

#[test]
fn driver_of_the_dead() {
    let s = Scenario::new()
        .battlefield(P0, &[DRIVER_OF_THE_DEAD])
        .graveyard(P0, &[BEAR_CUB, SERRA_ANGEL])
        .hand(P0, &[MOMENT_OF_CRAVING])
        .mana(P0, ManaType::Black, 2)
        .build();
    let driver = bf(&s, P0, &DRIVER_OF_THE_DEAD);
    let angel = gy(&s, P0, &SERRA_ANGEL);
    let bear = gy(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast0(&s, &MOMENT_OF_CRAVING, vec![obj(driver)]));
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    // Mana value 2 or less only.
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![obj(angel)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(bear)]));
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
}

#[test]
fn duress() {
    let s = Scenario::new()
        .hand(P1, &[BEAR_CUB, FOREST, DEATHMARK, LIGHTNING_BOLT])
        .hand(P0, &[DURESS])
        .mana(P0, ManaType::Black, 1)
        .build();
    let s = resolve_top(&cast0(&s, &DURESS, vec![Target::Player(P1)]));
    let Some(Decision::EffectChoice {
        player: P0,
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected a card choice, got {:?}", s.pending);
    };
    let deathmark = s.find_in_hand(P1, &DEATHMARK).unwrap();
    let bolt = s.find_in_hand(P1, &LIGHTNING_BOLT).unwrap();
    assert_eq!(candidates.len(), 2, "noncreature, nonland cards only");
    assert!(candidates.contains(&deathmark) && candidates.contains(&bolt));
    let s = choose(&s, P0, vec![deathmark]);
    assert!(in_graveyard(&s, P1, &DEATHMARK));
    assert_eq!(s.player(P1).hand.len(), 3);
}

#[test]
fn exsanguinate() {
    let s = Scenario::new()
        .hand(P0, &[EXSANGUINATE])
        .mana(P0, ManaType::Black, 5)
        .build();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &EXSANGUINATE,
        vec![],
        3,
        Payment::default(),
    ));
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(s.player(P0).life, 23);
}

#[test]
fn fake_your_own_death() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[FAKE_YOUR_OWN_DEATH, DEATHMARK])
        .mana(P0, ManaType::Black, 3)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast0(&s, &FAKE_YOUR_OWN_DEATH, vec![obj(bear)]));
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(4), Some(2)));
    let s = resolve_top(&cast0(&s, &DEATHMARK, vec![obj(bear)]));
    assert_eq!(s.stack.len(), 1, "the granted dies trigger");
    let s = resolve_top(&s);
    let bear = bf(&s, P0, &BEAR_CUB);
    assert!(s.object(bear).unwrap().tapped, "returned tapped");
    assert_eq!(s.power(bear), Some(2), "a new object without the pump");
    assert_eq!(tokens_named(&s, P0, "Treasure Token").len(), 1);
}

#[test]
fn gatekeeper_of_malakir() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[GATEKEEPER_OF_MALAKIR])
        .mana(P0, ManaType::Black, 3)
        .build();
    // Unkicked: no trigger.
    let plain = resolve_top(&cast0(&s, &GATEKEEPER_OF_MALAKIR, vec![]));
    assert!(plain.stack.is_empty() && plain.pending.is_none());
    assert!(plain.find_on_battlefield(P1, &BEAR_CUB).is_some());
    // Kicked: target player sacrifices a creature.
    let s = cast(&s, P0, &GATEKEEPER_OF_MALAKIR, vec![], kicked(&[]));
    let mut s = resolve_then_target(&s, vec![Target::Player(P1)]);
    s = resolve_top(&s);
    if let Some(Decision::EffectChoice { player: P1, .. }) = s.pending {
        let bear = bf(&s, P1, &BEAR_CUB);
        s = choose(&s, P1, vec![bear]);
    }
    assert!(in_graveyard(&s, P1, &BEAR_CUB));
    assert!(s.find_on_battlefield(P0, &GATEKEEPER_OF_MALAKIR).is_some());
}

#[test]
fn high_society_hunter() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[HIGH_SOCIETY_HUNTER, BEAR_CUB])
        .library(P0, &[SWAMP])
        .build();
    let hunter = bf(&s, P0, &HIGH_SOCIETY_HUNTER);
    let bear = bf(&s, P0, &BEAR_CUB);
    assert!(s.has_keyword(hunter, Keyword::Flying));
    let s = resolve_top(&attack_with(&s, &[hunter]));
    let Some(Decision::EffectChoice { player: P0, .. }) = s.pending else {
        panic!("expected the sacrifice choice, got {:?}", s.pending);
    };
    // Declining changes nothing.
    let declined = choose(&s, P0, vec![]);
    assert_eq!(plus_counters(&declined, hunter), 0);
    // Sacrificing: a +1/+1 counter, and the nontoken death draws a card.
    let s = choose(&s, P0, vec![bear]);
    assert!(in_graveyard(&s, P0, &BEAR_CUB));
    assert_eq!(plus_counters(&s, hunter), 1);
    assert_eq!(s.power(hunter), Some(6));
    let s = resolve_top(&s);
    assert!(in_hand(&s, P0, &SWAMP));
}

#[test]
fn high_society_hunter_ignores_tokens_dying() {
    let s = Scenario::new()
        .battlefield(P0, &[HIGH_SOCIETY_HUNTER])
        .permanent(
            P1,
            CardDefinition::creature_token("Goblin", &[Color::Red], &["Goblin"], 1, 1),
        )
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[MOMENT_OF_CRAVING, DEATHMARK])
        .library(P0, &[SWAMP, SWAMP])
        .mana(P0, ManaType::Black, 3)
        .build();
    let goblin = tokens_named(&s, P1, "Goblin Token")[0];
    let s = resolve_top(&cast0(&s, &MOMENT_OF_CRAVING, vec![obj(goblin)]));
    assert!(s.stack.is_empty(), "a token died: no draw");
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = resolve_top(&resolve_top(&cast0(&s, &DEATHMARK, vec![obj(bear)])));
    assert_eq!(
        s.player(P0).hand.len(),
        1,
        "an opponent's nontoken creature died: draw"
    );
}

#[test]
fn infestation_sage() {
    let s = Scenario::new()
        .battlefield(P0, &[INFESTATION_SAGE])
        .hand(P0, &[MOMENT_OF_CRAVING])
        .mana(P0, ManaType::Black, 2)
        .build();
    let sage = bf(&s, P0, &INFESTATION_SAGE);
    let s = resolve_top(&resolve_top(&cast0(
        &s,
        &MOMENT_OF_CRAVING,
        vec![obj(sage)],
    )));
    let insects = tokens_named(&s, P0, "Insect Token");
    assert_eq!(insects.len(), 1);
    let insect = insects[0];
    assert_eq!((s.power(insect), s.toughness(insect)), (Some(1), Some(1)));
    assert!(s.has_keyword(insect, Keyword::Flying));
    let colors = &s.object(insect).unwrap().card.colors;
    assert!(colors.contains(&Color::Black) && colors.contains(&Color::Green));
}

#[test]
fn knight_of_malice() {
    let s = Scenario::new().battlefield(P0, &[KNIGHT_OF_MALICE]).build();
    let knight = bf(&s, P0, &KNIGHT_OF_MALICE);
    assert!(s.has_keyword(knight, Keyword::FirstStrike));
    assert_eq!(s.power(knight), Some(2), "no white permanent");

    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[KNIGHT_OF_MALICE])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P1, &[PACIFISM, MOMENT_OF_CRAVING])
        .mana(P1, ManaType::White, 2)
        .mana(P1, ManaType::Black, 2)
        .build();
    let knight = bf(&s, P0, &KNIGHT_OF_MALICE);
    assert_eq!(
        (s.power(knight), s.toughness(knight)),
        (Some(3), Some(2)),
        "any player's white permanent: +1/+0"
    );
    // Hexproof from white: a white spell can't target it; a black one can.
    assert!(try_cast(&s, P1, &PACIFISM, vec![obj(knight)], Payment::default()).is_err());
    let s = resolve_top(&cast(
        &s,
        P1,
        &MOMENT_OF_CRAVING,
        vec![obj(knight)],
        Payment::default(),
    ));
    assert!(in_graveyard(&s, P0, &KNIGHT_OF_MALICE));
}

#[test]
fn maalfeld_twins() {
    let s = Scenario::new()
        .battlefield(P0, &[MAALFELD_TWINS])
        .hand(P0, &[HEROS_DOWNFALL])
        .mana(P0, ManaType::Black, 3)
        .build();
    let twins = bf(&s, P0, &MAALFELD_TWINS);
    let s = resolve_top(&resolve_top(&cast0(&s, &HEROS_DOWNFALL, vec![obj(twins)])));
    let zombies = tokens_named(&s, P0, "Zombie Token");
    assert_eq!(zombies.len(), 2);
    for z in zombies {
        assert_eq!((s.power(z), s.toughness(z)), (Some(2), Some(2)));
        assert_eq!(s.object(z).unwrap().card.colors, vec![Color::Black]);
    }
}

#[test]
fn macabre_waltz() {
    let s = Scenario::new()
        .graveyard(P0, &[BEAR_CUB, SERRA_ANGEL, SWAMP])
        .hand(P0, &[MACABRE_WALTZ, FOREST])
        .mana(P0, ManaType::Black, 2)
        .build();
    let bear = gy(&s, P0, &BEAR_CUB);
    let angel = gy(&s, P0, &SERRA_ANGEL);
    let s = resolve_top(&cast0(&s, &MACABRE_WALTZ, vec![obj(bear), obj(angel)]));
    assert!(in_hand(&s, P0, &BEAR_CUB) && in_hand(&s, P0, &SERRA_ANGEL));
    // Then discard a card.
    let Some(Decision::EffectChoice { player: P0, .. }) = s.pending else {
        panic!("expected a discard, got {:?}", s.pending);
    };
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert!(in_graveyard(&s, P0, &FOREST));
    assert_eq!(s.player(P0).hand.len(), 2);
}

#[test]
fn midnight_snack() {
    // Raid: attacked this turn, so the end step makes a Food.
    let mut g = Game::from(
        Scenario::new()
            .step(Step::PostcombatMain)
            .attacked_this_turn(true)
            .battlefield(P0, &[MIDNIGHT_SNACK]),
    );
    g.advance_to(1, Step::End);
    g.resolve_top();
    assert_eq!(tokens_named(&g.s, P0, "Food Token").len(), 1);
    let mut g = Game::from(
        Scenario::new()
            .step(Step::PostcombatMain)
            .battlefield(P0, &[MIDNIGHT_SNACK]),
    );
    g.advance_to(1, Step::End);
    assert!(g.s.stack.is_empty(), "no attack: no trigger");

    // {2}{B}, sacrifice: target opponent loses life equal to life gained.
    let s = Scenario::new()
        .battlefield(P0, &[MIDNIGHT_SNACK])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[MOMENT_OF_CRAVING])
        .mana(P0, ManaType::Black, 5)
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = resolve_top(&cast0(&s, &MOMENT_OF_CRAVING, vec![obj(bear)]));
    let snack = bf(&s, P0, &MIDNIGHT_SNACK);
    let s = activate(
        &s,
        P0,
        snack,
        1,
        vec![Target::Player(P1)],
        Payment::default(),
    )
    .unwrap();
    assert!(
        in_graveyard(&s, P0, &MIDNIGHT_SNACK),
        "sacrificed as a cost"
    );
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 18);
}

#[test]
fn moment_of_craving() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB, SERRA_ANGEL])
        .hand(P0, &[MOMENT_OF_CRAVING])
        .mana(P0, ManaType::Black, 2)
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let after = resolve_top(&cast0(&s, &MOMENT_OF_CRAVING, vec![obj(bear)]));
    assert!(in_graveyard(&after, P1, &BEAR_CUB));
    assert_eq!(after.player(P0).life, 22);
    let after = resolve_top(&cast0(&s, &MOMENT_OF_CRAVING, vec![obj(angel)]));
    assert_eq!(
        (after.power(angel), after.toughness(angel)),
        (Some(2), Some(2))
    );
}

#[test]
fn myojin_of_nights_reach() {
    let s = Scenario::new()
        .hand(P0, &[MYOJIN_OF_NIGHTS_REACH, HEROS_DOWNFALL])
        .hand(P1, &[FOREST, BEAR_CUB, DEATHMARK])
        .mana(P0, ManaType::Black, 11)
        .build();
    let s = resolve_top(&cast0(&s, &MYOJIN_OF_NIGHTS_REACH, vec![]));
    let myojin = bf(&s, P0, &MYOJIN_OF_NIGHTS_REACH);
    let divinity = CounterKind::Named("divinity".into());
    assert_eq!(
        s.object(myojin).unwrap().counter(&divinity),
        1,
        "cast from hand"
    );
    assert!(s.has_keyword(myojin, Keyword::Indestructible));
    // Indestructible: destroy does nothing.
    let survived = resolve_top(&cast0(&s, &HEROS_DOWNFALL, vec![obj(myojin)]));
    assert!(
        survived
            .find_on_battlefield(P0, &MYOJIN_OF_NIGHTS_REACH)
            .is_some()
    );

    let s = activate(&s, P0, myojin, 2, vec![], Payment::default()).unwrap();
    assert_eq!(s.object(myojin).unwrap().counter(&divinity), 0);
    assert!(!s.has_keyword(myojin, Keyword::Indestructible));
    let s = resolve_top(&s);
    assert!(
        s.player(P1).hand.is_empty(),
        "each opponent discarded their hand"
    );
    assert_eq!(s.player(P1).graveyard.len(), 3);
    assert_eq!(s.player(P0).hand.len(), 1);
}

#[test]
fn myojin_of_nights_reach_put_onto_the_battlefield_has_no_counter() {
    let s = Scenario::new()
        .graveyard(P0, &[MYOJIN_OF_NIGHTS_REACH])
        .hand(P0, &[ZOMBIFY])
        .mana(P0, ManaType::Black, 4)
        .build();
    let card = gy(&s, P0, &MYOJIN_OF_NIGHTS_REACH);
    let s = resolve_top(&cast0(&s, &ZOMBIFY, vec![obj(card)]));
    let myojin = bf(&s, P0, &MYOJIN_OF_NIGHTS_REACH);
    assert_eq!(
        s.object(myojin)
            .unwrap()
            .counter(&CounterKind::Named("divinity".into())),
        0
    );
    assert!(!s.has_keyword(myojin, Keyword::Indestructible));
}

#[test]
fn nullpriest_of_oblivion() {
    let s = Scenario::new()
        .graveyard(P0, &[SERRA_ANGEL])
        .graveyard(P1, &[BEAR_CUB])
        .hand(P0, &[NULLPRIEST_OF_OBLIVION])
        .mana(P0, ManaType::Black, 6)
        .build();
    // Unkicked: just a 2/1 lifelink menace.
    let plain = resolve_top(&cast0(&s, &NULLPRIEST_OF_OBLIVION, vec![]));
    let priest = bf(&plain, P0, &NULLPRIEST_OF_OBLIVION);
    assert!(plain.has_keyword(priest, Keyword::Lifelink));
    assert!(plain.has_keyword(priest, Keyword::Menace));
    assert!(plain.stack.is_empty() && plain.pending.is_none());
    // Kicked: return a creature card from your graveyard.
    let s = cast(&s, P0, &NULLPRIEST_OF_OBLIVION, vec![], kicked(&[]));
    let s = resolve_top(&s);
    let bear = gy(&s, P1, &BEAR_CUB);
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![obj(bear)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "only your graveyard"
    );
    let angel = gy(&s, P0, &SERRA_ANGEL);
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(angel)]));
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
}

#[test]
fn offer_immortality() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[OFFER_IMMORTALITY, HEROS_DOWNFALL])
        .mana(P0, ManaType::Black, 5)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast0(&s, &OFFER_IMMORTALITY, vec![obj(bear)]));
    assert!(s.has_keyword(bear, Keyword::Deathtouch));
    assert!(s.has_keyword(bear, Keyword::Indestructible));
    let s = resolve_top(&cast0(&s, &HEROS_DOWNFALL, vec![obj(bear)]));
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
}

#[test]
fn pulse_tracker() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[PULSE_TRACKER])
        .build();
    let tracker = bf(&s, P0, &PULSE_TRACKER);
    let s = resolve_top(&attack_with(&s, &[tracker]));
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P0).life, 20);
}

#[test]
fn revenge_of_the_rats() {
    let s = Scenario::new()
        .graveyard(P0, &[BEAR_CUB, SERRA_ANGEL, SWAMP])
        .graveyard(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[REVENGE_OF_THE_RATS])
        .mana(P0, ManaType::Black, 8)
        .build();
    let s = resolve_top(&cast0(&s, &REVENGE_OF_THE_RATS, vec![]));
    let rats = tokens_named(&s, P0, "Rat Token");
    assert_eq!(rats.len(), 2, "two creature cards in your graveyard");
    for r in &rats {
        assert!(s.object(*r).unwrap().tapped);
        assert_eq!((s.power(*r), s.toughness(*r)), (Some(1), Some(1)));
    }
    // Flashback {2}{B}{B}.
    let card = gy(&s, P0, &REVENGE_OF_THE_RATS);
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            card,
            vec![],
            Payment {
                alternative: Some(AlternativeCost::Flashback),
                ..Payment::default()
            },
        )
        .unwrap(),
    );
    assert_eq!(tokens_named(&s, P0, "Rat Token").len(), 4);
    assert!(
        !in_graveyard(&s, P0, &REVENGE_OF_THE_RATS),
        "exiled by flashback"
    );
}

#[test]
fn rise_of_the_dark_realms() {
    let s = Scenario::new()
        .graveyard(P0, &[BEAR_CUB, SWAMP])
        .graveyard(P1, &[SERRA_ANGEL, SAVANNAH_LIONS])
        .hand(P0, &[RISE_OF_THE_DARK_REALMS])
        .mana(P0, ManaType::Black, 9)
        .build();
    let s = resolve_top(&cast0(&s, &RISE_OF_THE_DARK_REALMS, vec![]));
    for card in [BEAR_CUB, SERRA_ANGEL, SAVANNAH_LIONS] {
        assert!(
            s.find_on_battlefield(P0, &card).is_some(),
            "{card} under your control"
        );
    }
    assert!(in_graveyard(&s, P0, &SWAMP));
    let angel = bf(&s, P0, &SERRA_ANGEL);
    assert_eq!(s.object(angel).unwrap().owner, P1);
}

#[test]
fn sanguine_indulgence() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB])
        .graveyard(P0, &[SERRA_ANGEL, SAVANNAH_LIONS])
        .hand(P0, &[VAMPIRE_SPAWN, MOMENT_OF_CRAVING, SANGUINE_INDULGENCE])
        .mana(P0, ManaType::Black, 6)
        .build();
    // Only {B} left and no life gained: can't afford {3}{B}.
    let s = resolve_top(&cast0(&s, &VAMPIRE_SPAWN, vec![]));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 22);
    let angel = gy(&s, P0, &SERRA_ANGEL);
    let lions = gy(&s, P0, &SAVANNAH_LIONS);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Black), 3);
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = resolve_top(&cast0(&s, &MOMENT_OF_CRAVING, vec![obj(bear)]));
    assert_eq!(s.player(P0).life, 24, "gained 4 life this turn");
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Black), 1);
    let s = resolve_top(&cast0(
        &s,
        &SANGUINE_INDULGENCE,
        vec![obj(angel), obj(lions)],
    ));
    assert!(in_hand(&s, P0, &SERRA_ANGEL) && in_hand(&s, P0, &SAVANNAH_LIONS));
}

#[test]
fn sanguine_indulgence_full_cost_without_life_gain() {
    let s = Scenario::new()
        .graveyard(P0, &[SERRA_ANGEL])
        .hand(P0, &[SANGUINE_INDULGENCE])
        .mana(P0, ManaType::Black, 1)
        .build();
    let angel = gy(&s, P0, &SERRA_ANGEL);
    assert!(
        try_cast(
            &s,
            P0,
            &SANGUINE_INDULGENCE,
            vec![obj(angel)],
            Payment::default()
        )
        .is_err()
    );
}

#[test]
fn seekers_folly() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS, SERRA_ANGEL])
        .hand(P1, &[FOREST, FOREST, FOREST])
        .hand(P0, &[SEEKERS_FOLLY])
        .mana(P0, ManaType::Black, 3)
        .build();
    let mut after = resolve_top(&cast_mode(
        &s,
        P0,
        &SEEKERS_FOLLY,
        vec![Target::Player(P1)],
        Payment::default(),
        Some(0),
    ));
    if after.pending.is_some() {
        let two = after.player(P1).hand[..2].to_vec();
        after = choose(&after, P1, two);
    }
    assert_eq!(after.player(P1).hand.len(), 1, "discarded two");

    let after = resolve_top(&cast_mode(
        &s,
        P0,
        &SEEKERS_FOLLY,
        vec![],
        Payment::default(),
        Some(1),
    ));
    assert!(in_graveyard(&after, P1, &SAVANNAH_LIONS));
    let angel = bf(&after, P1, &SERRA_ANGEL);
    assert_eq!(
        (after.power(angel), after.toughness(angel)),
        (Some(3), Some(3))
    );
    let bear = bf(&after, P0, &BEAR_CUB);
    assert_eq!(after.power(bear), Some(2), "only opponents' creatures");
}

#[test]
fn skeleton_archer() {
    let s = Scenario::new()
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[SKELETON_ARCHER])
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = cast0(&s, &SKELETON_ARCHER, vec![]);
    let to_player = resolve_top(&resolve_then_target(&s, vec![Target::Player(P1)]));
    assert_eq!(to_player.player(P1).life, 19);
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let to_creature = resolve_top(&resolve_then_target(&s, vec![obj(lions)]));
    assert!(in_graveyard(&to_creature, P1, &SAVANNAH_LIONS));
}

#[test]
fn soul_shackled_zombie() {
    let s = Scenario::new()
        .graveyard(P1, &[BEAR_CUB, FOREST, DEATHMARK])
        .hand(P0, &[SOUL_SHACKLED_ZOMBIE])
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = cast0(&s, &SOUL_SHACKLED_ZOMBIE, vec![]);
    let bear = gy(&s, P1, &BEAR_CUB);
    let forest = gy(&s, P1, &FOREST);
    let deathmark = gy(&s, P1, &DEATHMARK);
    let with_creature = resolve_top(&resolve_then_target(&s, vec![obj(forest), obj(bear)]));
    assert_eq!(with_creature.player(P1).graveyard.len(), 1);
    assert_eq!(with_creature.player(P1).life, 18);
    assert_eq!(with_creature.player(P0).life, 22);
    let without = resolve_top(&resolve_then_target(&s, vec![obj(forest), obj(deathmark)]));
    assert_eq!(without.player(P1).graveyard.len(), 1);
    assert_eq!(without.player(P1).life, 20, "no creature card exiled");
}

#[test]
fn soul_shackled_zombie_targets_a_single_graveyard() {
    let s = Scenario::new()
        .graveyard(P0, &[SAVANNAH_LIONS])
        .graveyard(P1, &[BEAR_CUB])
        .hand(P0, &[SOUL_SHACKLED_ZOMBIE])
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = resolve_top(&cast0(&s, &SOUL_SHACKLED_ZOMBIE, vec![]));
    let lions = gy(&s, P0, &SAVANNAH_LIONS);
    let bear = gy(&s, P1, &BEAR_CUB);
    let two_graveyards = GameAction::ChooseTargets {
        player: P0,
        targets: vec![obj(bear), obj(lions)],
    };
    assert!(
        matches!(
            apply(&s, two_graveyards, &ApplyFlags::NONE),
            Err(InvalidAction::IllegalTarget { index: 1, .. })
        ),
        "the two cards must come from a single graveyard"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(bear)]));
    assert!(!in_graveyard(&s, P1, &BEAR_CUB));
    assert_eq!(s.player(P1).life, 18);
}

#[test]
fn stromkirk_bloodthief() {
    let scenario = || {
        Scenario::new()
            .step(Step::PostcombatMain)
            .battlefield(P0, &[STROMKIRK_BLOODTHIEF, VAMPIRE_NEONATE])
            .mana(P0, ManaType::Black, 2)
    };
    let mut g = Game::from(scenario());
    let neonate = g.bf(P0, &VAMPIRE_NEONATE);
    g.act(GameAction::activate(P0, neonate, 0).build());
    g.resolve_top();
    assert_eq!(g.life(P1), 19);
    g.advance_to(1, Step::End);
    assert!(matches!(g.s.pending, Some(Decision::TriggerTargets { .. })));
    g.act(GameAction::ChooseTargets {
        player: P0,
        targets: vec![Target::Object(neonate)],
    });
    g.resolve_top();
    assert_eq!(plus_counters(&g.s, neonate), 1);

    // No life lost: no trigger.
    let mut g = Game::from(scenario());
    g.advance_to(1, Step::End);
    assert!(g.s.stack.is_empty() && g.s.pending.is_none());
}

#[test]
fn vampire_neonate() {
    let s = Scenario::new()
        .battlefield(P0, &[VAMPIRE_NEONATE])
        .mana(P0, ManaType::Black, 2)
        .build();
    let neonate = bf(&s, P0, &VAMPIRE_NEONATE);
    assert_eq!((s.power(neonate), s.toughness(neonate)), (Some(0), Some(3)));
    let s = activate(&s, P0, neonate, 0, vec![], Payment::default()).unwrap();
    assert!(s.object(neonate).unwrap().tapped);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P0).life, 21);
}

#[test]
fn vampire_nighthawk() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[VAMPIRE_NIGHTHAWK])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let hawk = bf(&s, P0, &VAMPIRE_NIGHTHAWK);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    for k in [Keyword::Flying, Keyword::Deathtouch, Keyword::Lifelink] {
        assert!(s.has_keyword(hawk, k));
    }
    let s = attack_with(&s, &[hawk]);
    let s = to_blocks(&s);
    let s = block(&s, P1, angel, hawk);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert!(in_graveyard(&s, P1, &SERRA_ANGEL), "deathtouch");
    assert_eq!(s.player(P0).life, 22, "lifelink");
    assert!(in_graveyard(&s, P0, &VAMPIRE_NIGHTHAWK));
}

#[test]
fn vampire_soulcaller() {
    let s = Scenario::new()
        .graveyard(P0, &[BEAR_CUB])
        .hand(P0, &[VAMPIRE_SOULCALLER])
        .mana(P0, ManaType::Black, 5)
        .build();
    let bear = gy(&s, P0, &BEAR_CUB);
    let s = cast0(&s, &VAMPIRE_SOULCALLER, vec![]);
    let s = resolve_top(&resolve_then_target(&s, vec![obj(bear)]));
    assert!(in_hand(&s, P0, &BEAR_CUB));
    let caller = bf(&s, P0, &VAMPIRE_SOULCALLER);
    assert!(s.has_keyword(caller, Keyword::Flying));
    assert!(s.cant_block(caller));
}

#[test]
fn vampire_soulcaller_cant_block() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[VAMPIRE_SOULCALLER])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let caller = bf(&s, P0, &VAMPIRE_SOULCALLER);
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = attack(&s, P1, &[bear], P0);
    let err = apply(
        &s,
        GameAction::declare_blockers(
            P0,
            vec![BlockDeclaration {
                blocker: caller,
                attacker: bear,
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    );
    assert!(err.is_err());
}

#[test]
fn vampire_spawn() {
    let s = Scenario::new()
        .hand(P0, &[VAMPIRE_SPAWN])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = resolve_top(&resolve_top(&cast0(&s, &VAMPIRE_SPAWN, vec![])));
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).life, 22);
}

#[test]
fn vampiric_rites() {
    let s = Scenario::new()
        .battlefield(P0, &[VAMPIRIC_RITES, BEAR_CUB])
        .library(P0, &[SWAMP])
        .mana(P0, ManaType::Black, 2)
        .build();
    let rites = bf(&s, P0, &VAMPIRIC_RITES);
    let bear = bf(&s, P0, &BEAR_CUB);
    assert!(
        activate(&s, P0, rites, 0, vec![], Payment::default()).is_err(),
        "must sacrifice"
    );
    let s = activate(
        &s,
        P0,
        rites,
        0,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Sacrifice(bear)],
            ..Payment::default()
        },
    )
    .unwrap();
    assert!(in_graveyard(&s, P0, &BEAR_CUB));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 21);
    assert!(in_hand(&s, P0, &SWAMP));
}

#[test]
fn vile_entomber() {
    let s = Scenario::new()
        .library(P0, &[SWAMP, SERRA_ANGEL, FOREST])
        .hand(P0, &[VILE_ENTOMBER])
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = resolve_top(&resolve_top(&cast0(&s, &VILE_ENTOMBER, vec![])));
    assert!(s.has_keyword(bf(&s, P0, &VILE_ENTOMBER), Keyword::Deathtouch));
    let Some(Decision::EffectChoice { player: P0, .. }) = s.pending else {
        panic!("expected the search, got {:?}", s.pending);
    };
    let angel = s
        .player(P0)
        .library
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.oracle_id == Some(SERRA_ANGEL))
        .unwrap();
    let s = choose(&s, P0, vec![angel]);
    assert!(in_graveyard(&s, P0, &SERRA_ANGEL));
    assert_eq!(s.player(P0).library.len(), 2);
}

#[test]
fn wishclaw_talisman() {
    let s = Scenario::new()
        .library(P0, &[SWAMP, SERRA_ANGEL, FOREST])
        .hand(P0, &[WISHCLAW_TALISMAN])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = resolve_top(&cast0(&s, &WISHCLAW_TALISMAN, vec![]));
    let talisman = bf(&s, P0, &WISHCLAW_TALISMAN);
    let wish = CounterKind::Named("wish".into());
    assert_eq!(s.object(talisman).unwrap().counter(&wish), 3);
    let s = activate(&s, P0, talisman, 1, vec![], Payment::default()).unwrap();
    assert_eq!(s.object(talisman).unwrap().counter(&wish), 2);
    let s = resolve_top(&s);
    let angel = s
        .player(P0)
        .library
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.oracle_id == Some(SERRA_ANGEL))
        .unwrap();
    let s = choose(&s, P0, vec![angel]);
    assert!(in_hand(&s, P0, &SERRA_ANGEL));
    assert_eq!(
        s.object(talisman).unwrap().controller,
        P1,
        "an opponent gains control"
    );
    assert!(s.object(talisman).unwrap().tapped);
}

#[test]
fn wishclaw_talisman_only_during_your_turn() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[WISHCLAW_TALISMAN])
        .counters(P0, &WISHCLAW_TALISMAN, CounterKind::Named("wish".into()), 3)
        .mana(P0, ManaType::Black, 1)
        .build();
    let talisman = bf(&s, P0, &WISHCLAW_TALISMAN);
    let mut g = Game { s };
    g.pass();
    assert!(activate(&g.s, P0, talisman, 1, vec![], Payment::default()).is_err());
}

#[test]
fn zombify() {
    let s = Scenario::new()
        .graveyard(P0, &[SERRA_ANGEL])
        .hand(P0, &[ZOMBIFY])
        .mana(P0, ManaType::Black, 4)
        .build();
    let angel = gy(&s, P0, &SERRA_ANGEL);
    let s = resolve_top(&cast0(&s, &ZOMBIFY, vec![obj(angel)]));
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
}

/// Sanguine Syphoner: "each opponent loses 1 life and you gain 1 life": you
/// gain 1, though Bloodletter of Aclazotz makes them lose 2.
#[test]
fn sanguine_syphoner_gains_one_however_much_is_lost() {
    let s = Scenario::new()
        .battlefield(P0, &[SANGUINE_SYPHONER, BLOODLETTER_OF_ACLAZOTZ])
        .build();
    let syphoner = bf(&s, P0, &SANGUINE_SYPHONER);
    let s = attack(&to_declare_attackers(&s), P0, &[syphoner], P1);
    let s = resolve_top(&s);
    assert_eq!((s.player(P0).life, s.player(P1).life), (21, 18));
}
