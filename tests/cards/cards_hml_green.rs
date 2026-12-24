//! Homelands (HML): green cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// `player`'s permanent of this card.
fn on(s: &GameState, player: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(player, card)
        .unwrap_or_else(|| panic!("{card} isn't {player}'s"))
}

/// Activates the ability with this text, paying from the pool.
fn activated(
    s: &GameState,
    player: PlayerId,
    source: ObjectId,
    text: &str,
    targets: &[ObjectId],
    additional: Vec<AdditionalCost>,
) -> Result<GameState, InvalidAction> {
    let payment = Payment {
        additional,
        ..Payment::from_pool()
    };
    let targets = targets.iter().map(|t| Target::Object(*t)).collect();
    activate(
        s,
        player,
        source,
        ability_index(s, source, text),
        targets,
        payment,
    )
}

fn size(s: &GameState, id: ObjectId) -> (i32, i32) {
    (s.power(id).unwrap(), s.toughness(id).unwrap())
}

/// Autumn Willow: the target player alone can target it, as though it had
/// no shroud, this turn.
#[test]
fn autumn_willow_bends_for_one_player() {
    let s = Scenario::new()
        .battlefield(P0, &[AUTUMN_WILLOW, PRODIGAL_SORCERER])
        .battlefield(P1, &[PRODIGAL_SORCERER])
        .mana(P0, ManaType::Green, 1)
        .unknown_library(P1, 5)
        .build();
    let willow = on(&s, P0, &AUTUMN_WILLOW);
    let ping = |s: &GameState, p| {
        let source = on(s, p, &PRODIGAL_SORCERER);
        let i = ability_index(s, source, "1 damage");
        activate(
            s,
            p,
            source,
            i,
            vec![Target::Object(willow)],
            Payment::default(),
        )
        .is_ok()
    };
    assert!(!ping(&s, P0));
    let i = ability_index(&s, willow, "Until end of turn");
    let at = vec![Target::Player(P1)];
    let s = resolve_top(&activate(&s, P0, willow, i, at, Payment::from_pool()).unwrap());
    assert!(!ping(&s, P0) && s.has_keyword(willow, Keyword::Shroud));
    assert!(ping(&act(&s, GameAction::pass(P0)), P1));
    let s = advance_until(&s, |s| {
        s.turn.number == 2 && s.turn.step == Step::PrecombatMain
    });
    assert!(!ping(&s, P1));
}

/// Daughter of Autumn takes 1 damage for a white creature.
#[test]
fn daughter_of_autumn_shields_the_white() {
    let s = Scenario::new()
        .battlefield(P0, &[DAUGHTER_OF_AUTUMN, SAVANNAH_LIONS, GRIZZLY_BEARS])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let (daughter, lions) = (on(&s, P0, &DAUGHTER_OF_AUTUMN), on(&s, P0, &SAVANNAH_LIONS));
    let white = |id| {
        let one = Payment::from_pool().with_pool(vec![0]);
        activate(&s, P0, daughter, 0, vec![Target::Object(id)], one)
    };
    assert!(white(on(&s, P0, &GRIZZLY_BEARS)).is_err());
    let s = resolve_top(&white(lions).unwrap());
    let at = vec![Target::Object(lions)];
    let s = resolve_top(&cast(&s, P0, &SHOCK, at, Payment::from_pool()));
    assert_eq!(s.object(daughter).unwrap().damage, 1);
    assert!(s.object(lions).is_none());
}

/// Joven's Ferrets: what blocked them is tapped at end of combat and stays
/// tapped through its controller's next untap step.
#[test]
fn jovens_ferrets_tangle_their_blockers() {
    let s = Scenario::new()
        .battlefield(P0, &[JOVENS_FERRETS, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, WALL_OF_STONE])
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .step(Step::DeclareAttackers)
        .build();
    let (ferrets, bears) = (on(&s, P0, &JOVENS_FERRETS), on(&s, P0, &GRIZZLY_BEARS));
    let (giant, wall) = (on(&s, P1, &HILL_GIANT), on(&s, P1, &WALL_OF_STONE));
    let s = resolve_top(&attack(&s, P0, &[ferrets, bears], P1));
    assert_eq!(size(&s, ferrets), (1, 3));
    let s = to_declare_blockers(&s);
    let s = try_declare_blocks(&s, P1, &[(wall, ferrets), (giant, bears)]).unwrap();
    let main = |s: &GameState, turn, step| {
        advance_until(s, |s| s.turn.number == turn && s.turn.step == step)
    };
    let s = main(&s, 1, Step::PostcombatMain);
    assert!(s.object(wall).unwrap().tapped && !s.object(giant).unwrap().tapped);
    let s = main(&s, 2, Step::PrecombatMain);
    assert!(s.object(wall).unwrap().tapped);
    let s = main(&s, 4, Step::PrecombatMain);
    assert!(!s.object(wall).unwrap().tapped);
}

/// Mammoth Harness: grounded, and whatever it fights strikes first.
#[test]
fn mammoth_harness_gives_the_other_creature_first_strike() {
    for attacking in [true, false] {
        let (mine, theirs) = if attacking {
            (AIR_ELEMENTAL, HILL_GIANT)
        } else {
            (HILL_GIANT, AIR_ELEMENTAL)
        };
        let owner = if attacking { P0 } else { P1 };
        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(&mine))
            .battlefield(P1, std::slice::from_ref(&theirs))
            .attached(P1, &MAMMOTH_HARNESS, owner, &AIR_ELEMENTAL)
            .step(Step::DeclareAttackers)
            .build();
        let (a, b) = (on(&s, P0, &mine), on(&s, P1, &theirs));
        let air = on(&s, owner, &AIR_ELEMENTAL);
        let giant = if attacking { b } else { a };
        assert!(!s.has_keyword(air, Keyword::Flying));
        let s = to_declare_blockers(&attack(&s, P0, &[a], P1));
        let s = resolve_top(&block(&s, P1, b, a));
        assert!(s.has_keyword(giant, Keyword::FirstStrike));
        assert!(!s.has_keyword(air, Keyword::FirstStrike));
    }
}

/// Roots holds a creature without flying.
#[test]
fn roots_hold_a_grounded_creature() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT, AIR_ELEMENTAL])
        .hand(P0, &[ROOTS])
        .mana(P0, ManaType::Green, 4)
        .unknown_library(P1, 5)
        .build();
    let at = |c: &OracleId| {
        let at = vec![Target::Object(on(&s, P1, c))];
        try_cast(&s, P0, &ROOTS, at, Payment::from_pool())
    };
    assert!(at(&AIR_ELEMENTAL).is_err());
    let s = resolve_top(&resolve_top(&at(&HILL_GIANT).unwrap()));
    let giant = on(&s, P1, &HILL_GIANT);
    assert!(s.object(giant).unwrap().tapped);
    let s = advance_until(&s, |s| {
        s.turn.number == 2 && s.turn.step == Step::PrecombatMain
    });
    assert!(s.object(giant).unwrap().tapped);
}

/// Rysorian Badger: unblocked, up to two creature cards for life in place
/// of its combat damage.
#[test]
fn rysorian_badger_digs_up_the_dead() {
    let s = Scenario::new()
        .battlefield(P0, &[RYSORIAN_BADGER])
        .graveyard(P1, &[HILL_GIANT, GRIZZLY_BEARS, FOREST])
        .step(Step::DeclareAttackers)
        .build();
    let badger = on(&s, P0, &RYSORIAN_BADGER);
    let cards = [&HILL_GIANT, &GRIZZLY_BEARS].map(|c| s.find_in_graveyard(P1, c).unwrap());
    let s = to_declare_blockers(&attack(&s, P0, &[badger], P1));
    let s = try_declare_blocks(&s, P1, &[]).unwrap();
    let s = resolve_top(&choose_targets(&s, P0, cards.map(Target::Object).to_vec()));
    for (yes, mine, theirs) in [(1, 22, 20), (0, 20, 18)] {
        let s = option(&s, P0, yes);
        let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
        assert_eq!((s.player(P0).life, s.player(P1).life), (mine, theirs));
    }
}

/// Spectral Bears stay tapped unless the defender has a black nontoken
/// permanent.
#[test]
fn spectral_bears_sleep_without_a_black_foe() {
    for (foe, tapped) in [(HILL_GIANT, true), (DRUDGE_SKELETONS, false)] {
        let s = Scenario::new()
            .battlefield(P0, &[SPECTRAL_BEARS])
            .battlefield(P1, &[foe])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .step(Step::DeclareAttackers)
            .build();
        let bears = on(&s, P0, &SPECTRAL_BEARS);
        let s = attack(&s, P0, &[bears], P1);
        assert_eq!(s.stack.is_empty(), !tapped);
        let s = advance_until(&s, |s| {
            s.turn.number == 3 && s.turn.step == Step::PrecombatMain
        });
        assert_eq!(s.object(bears).unwrap().tapped, tapped);
    }
}

/// Willow Priestess: a Faerie card from the hand, and protection from
/// black for a green creature.
#[test]
fn willow_priestess_calls_the_fae() {
    let s = Scenario::new()
        .battlefield(P0, &[WILLOW_PRIESTESS, HILL_GIANT])
        .hand(P0, &[WILLOW_FAERIE, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 3)
        .build();
    let priestess = on(&s, P0, &WILLOW_PRIESTESS);
    let s2 = resolve_top(&activated(&s, P0, priestess, "Faerie", &[], vec![]).unwrap());
    let bears = GameAction::ChooseObjects {
        player: P0,
        objects: vec![s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap()],
    };
    assert!(apply(&s2, bears, &ApplyFlags::NONE).is_err());
    let faerie = s.find_in_hand(P0, &WILLOW_FAERIE).unwrap();
    let s2 = choose(&s2, P0, vec![faerie]);
    on(&s2, P0, &WILLOW_FAERIE);
    let giant = on(&s, P0, &HILL_GIANT);
    assert!(activated(&s, P0, priestess, "protection", &[giant], vec![]).is_err());
}
