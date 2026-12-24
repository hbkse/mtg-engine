//! Alliances (ALL): black cards.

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

/// The next upkeep, with something on the stack or a target to choose.
fn next_upkeep(s: &GameState) -> GameState {
    let turn = s.turn.number;
    advance_until(s, |s| {
        s.turn.number > turn
            && s.turn.step == Step::Upkeep
            && (s.pending.is_some() || !s.stack.is_empty())
    })
}

fn size(s: &GameState, id: ObjectId) -> (i32, i32) {
    (s.power(id).unwrap(), s.toughness(id).unwrap())
}

/// Casting it for this card, exiled from your hand.
fn pitch(s: &GameState, card: &OracleId) -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Printed),
        additional: vec![AdditionalCost::Exile(s.find_in_hand(P0, card).unwrap())],
        ..Payment::default()
    }
}

/// Leaves the cards being put on a library in the order they're offered.
fn in_order(s: &GameState) -> GameState {
    match &s.pending {
        Some(Decision::EffectChoice {
            player,
            choice: EffectChoice::OrderCards { cards, .. },
        }) => choose(s, *player, cards.clone()),
        other => panic!("expected an order to choose, got {other:?}"),
    }
}

/// Balduvian Dead: a creature card for a hasty 3/1 that goes at the next
/// end step.
#[test]
fn balduvian_dead_dig_up_a_graveborn() {
    let s = Scenario::new()
        .battlefield(P0, &[BALDUVIAN_DEAD])
        .graveyard(P0, &[HILL_GIANT, FOREST])
        .mana(P0, ManaType::Red, 3)
        .build();
    let dead = on(&s, P0, &BALDUVIAN_DEAD);
    let with = |c: &OracleId| {
        let card = s.find_in_graveyard(P0, c).unwrap();
        activated(
            &s,
            P0,
            dead,
            "Create",
            &[],
            vec![AdditionalCost::Exile(card)],
        )
    };
    assert!(with(&FOREST).is_err());
    let s = resolve_top(&with(&HILL_GIANT).unwrap());
    let token = s.find_on_battlefield_named(P0, "Graveborn Token").unwrap();
    assert_eq!(size(&s, token), (3, 1));
    assert!(s.has_keyword(token, Keyword::Haste));
    assert!(through_end_step(&s).object(token).is_none());
}

/// Casting of Bones: three cards, then one of those three is discarded.
#[test]
fn casting_of_bones_keeps_two_of_three() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &CASTING_OF_BONES, P0, &GRIZZLY_BEARS)
        .hand(P0, &[SHOCK, OPT])
        .library(P0, &[ISLAND, SWAMP, FOREST])
        .mana(P0, ManaType::Red, 1)
        .build();
    let at = vec![Target::Object(on(&s, P0, &GRIZZLY_BEARS))];
    let s = resolve_top(&cast(&s, P0, &SHOCK, at, Payment::from_pool()));
    let s = resolve_top(&s);
    let opt = GameAction::ChooseObjects {
        player: P0,
        objects: vec![s.find_in_hand(P0, &OPT).unwrap()],
    };
    assert!(apply(&s, opt, &ApplyFlags::NONE).is_err());
    let s = choose(&s, P0, vec![s.find_in_hand(P0, &SWAMP).unwrap()]);
    assert!(s.find_in_graveyard(P0, &SWAMP).is_some());
    assert_eq!(s.player(P0).hand.len(), 3);
}

/// Contagion: two -2/-1 counters on one creature or two, for a black card
/// and 1 life.
#[test]
fn contagion_spreads_over_one_or_two() {
    let s = Scenario::new()
        .battlefield(P1, &[AIR_ELEMENTAL, HILL_GIANT, WALL_OF_STONE])
        .hand(P0, &[CONTAGION, DARK_RITUAL])
        .build();
    let ids = [&AIR_ELEMENTAL, &HILL_GIANT, &WALL_OF_STONE].map(|c| on(&s, P1, c));
    let at = |n: &[usize]| {
        let at = n.iter().map(|i| Target::Object(ids[*i])).collect();
        try_cast(&s, P0, &CONTAGION, at, pitch(&s, &DARK_RITUAL))
    };
    assert!(at(&[0, 1, 2]).is_err());
    let both = resolve_top(&at(&[0, 1]).unwrap());
    assert_eq!((size(&both, ids[0]), size(&both, ids[1])), ((2, 3), (1, 2)));
    assert_eq!(both.player(P0).life, 19);
    assert_eq!(size(&resolve_top(&at(&[0, 0]).unwrap()), ids[0]), (0, 2));
}

/// Diseased Vermin: an infection counter for each hit, and that much damage
/// each upkeep to an opponent it has hurt.
#[test]
fn diseased_vermin_infects() {
    let s = Scenario::new()
        .battlefield(P0, &[DISEASED_VERMIN])
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .active_player(P1)
        .step(Step::PostcombatMain)
        .build();
    let vermin = on(&s, P0, &DISEASED_VERMIN);
    let s = advance_until(&s, |s| {
        s.turn.number == 2 && s.turn.step == Step::PrecombatMain
    });
    assert_eq!(s.player(P1).life, 20, "nobody it has hurt");
    let s = attack(&to_declare_attackers(&s), P0, &[vermin], P1);
    let s = resolve_top(&advance_until(&s, |s| {
        s.player(P1).life == 19 && !s.stack.is_empty()
    }));
    let mut s = next_upkeep(&next_turn(&s));
    if s.pending.is_some() {
        s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    }
    assert_eq!(resolve_top(&s).player(P1).life, 18);
}

fn next_turn(s: &GameState) -> GameState {
    let turn = s.turn.number;
    advance_until(s, |s| s.turn.number > turn)
}

/// Dystopia: each player in turn gives up a green or white permanent.
#[test]
fn dystopia_thins_green_and_white() {
    let s = Scenario::new()
        .battlefield(P0, &[DYSTOPIA])
        .battlefield(P1, &[GRIZZLY_BEARS, SAVANNAH_LIONS, HILL_GIANT])
        .unknown_library(P1, 5)
        .step(Step::PostcombatMain)
        .build();
    let s = resolve_top(&next_upkeep(&s));
    let giant = GameAction::ChooseObjects {
        player: P1,
        objects: vec![on(&s, P1, &HILL_GIANT)],
    };
    assert!(apply(&s, giant, &ApplyFlags::NONE).is_err());
    let s = choose(&s, P1, vec![on(&s, P1, &SAVANNAH_LIONS)]);
    on(&s, P1, &GRIZZLY_BEARS);
    assert!(s.find_in_graveyard(P1, &SAVANNAH_LIONS).is_some());
}

/// Fatal Lore: the opponent picks the mode, you the targets, and they draw
/// up to three cards.
#[test]
fn fatal_lore_is_the_opponents_choice() {
    let s = Scenario::new()
        .hand(P0, &[FATAL_LORE])
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS])
        .battlefield(P0, &[AIR_ELEMENTAL])
        .mana(P0, ManaType::Black, 4)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let ids = [&HILL_GIANT, &GRIZZLY_BEARS].map(|c| Target::Object(on(&s, P1, c)));
    let named = try_cast(&s, P0, &FATAL_LORE, ids.to_vec(), Payment::from_pool());
    assert!(named.is_err(), "the mode comes first");
    let proposed = cast(&s, P0, &FATAL_LORE, vec![], Payment::from_pool());
    assert!(
        matches!(&proposed.pending, Some(d) if d.player() == P1),
        "{:?}",
        proposed.pending
    );
    let draw = resolve_top(&option(&proposed, P1, 0));
    assert_eq!(draw.player(P0).hand.len(), 3);
    let kill = option(&proposed, P1, 1);
    let mine = vec![Target::Object(on(&s, P0, &AIR_ELEMENTAL))];
    let aim = |targets| GameAction::ChooseTargets {
        player: P0,
        targets,
    };
    assert!(apply(&kill, aim(mine), &ApplyFlags::NONE).is_err());
    let s = resolve_top(&act(&kill, aim(ids.to_vec())));
    let s = option(&s, P1, 2);
    assert_eq!((s.battlefield.len(), s.player(P1).hand.len()), (1, 2));
}

/// Keeper of Tresserhorn: unblocked, 2 life lost in place of its damage.
#[test]
fn keeper_of_tresserhorn_drains_instead() {
    let s = Scenario::new()
        .battlefield(P0, &[KEEPER_OF_TRESSERHORN])
        .step(Step::DeclareAttackers)
        .build();
    let s = attack(&s, P0, &[on(&s, P0, &KEEPER_OF_TRESSERHORN)], P1);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P1).life, 18);
}

/// Krovikan Horror: back to your hand at the end step with a creature card
/// directly above it, not with another card between them.
#[test]
fn krovikan_horror_climbs_out_under_a_creature() {
    for (graveyard, returns) in [
        (vec![KROVIKAN_HORROR, HILL_GIANT], true),
        (vec![KROVIKAN_HORROR, FOREST], false),
        (vec![KROVIKAN_HORROR, FOREST, HILL_GIANT], false),
        (vec![HILL_GIANT, KROVIKAN_HORROR], false),
        (vec![KROVIKAN_HORROR, HILL_GIANT, FOREST], true),
    ] {
        let s = Scenario::new()
            .graveyard(P0, &graveyard)
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build();
        let s = advance_until(&s, |s| {
            s.turn.step == Step::End && !s.stack.is_empty() || s.turn.number == 2
        });
        assert_eq!(!s.stack.is_empty(), returns, "{graveyard:?}");
        if returns {
            let s = option(&resolve_top(&s), P0, 1);
            assert!(s.find_in_hand(P0, &KROVIKAN_HORROR).is_some());
        }
    }
}

/// Krovikan Plague: taps your creature for 1 damage and a -0/-1 counter.
#[test]
fn krovikan_plague_wears_out_its_host() {
    let s = Scenario::new()
        .battlefield(P0, &[HILL_GIANT])
        .attached(P0, &KROVIKAN_PLAGUE, P0, &HILL_GIANT)
        .build();
    let (giant, plague) = (on(&s, P0, &HILL_GIANT), on(&s, P0, &KROVIKAN_PLAGUE));
    let i = ability_index(&s, plague, "1 damage");
    let ping = |s: &GameState| {
        let payment = Payment {
            additional: vec![AdditionalCost::Tap(vec![giant])],
            ..Payment::default()
        };
        activate(s, P0, plague, i, vec![Target::Player(P1)], payment)
    };
    let s = resolve_top(&ping(&s).unwrap());
    assert_eq!((s.player(P1).life, size(&s, giant)), (19, (3, 2)));
    assert!(ping(&s).is_err());
}

/// Misinformation orders the opponent's cards; you choose the order.
#[test]
fn misinformation_stacks_the_opponents_library() {
    let s = Scenario::new()
        .graveyard(P1, &[FOREST, SHOCK])
        .graveyard(P0, &[HILL_GIANT])
        .hand(P0, &[MISINFORMATION])
        .mana(P0, ManaType::Black, 1)
        .unknown_library(P1, 2)
        .build();
    let mine = vec![Target::Object(
        s.find_in_graveyard(P0, &HILL_GIANT).unwrap(),
    )];
    assert!(try_cast(&s, P0, &MISINFORMATION, mine, Payment::from_pool()).is_err());
    let at = [&FOREST, &SHOCK].map(|c| Target::Object(s.find_in_graveyard(P1, c).unwrap()));
    let s = resolve_top(&cast(
        &s,
        P0,
        &MISINFORMATION,
        at.to_vec(),
        Payment::from_pool(),
    ));
    assert!(matches!(&s.pending, Some(d) if d.player() == P0));
    assert_eq!(in_order(&s).player(P1).library.len(), 4);
}

/// Phantasmal Fiend: the switch comes after every other change.
#[test]
fn phantasmal_fiend_switches_last() {
    let s = Scenario::new()
        .battlefield(P0, &[PHANTASMAL_FIEND])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Black, 2)
        .build();
    let fiend = on(&s, P0, &PHANTASMAL_FIEND);
    let mut s = s;
    for (text, units, is) in [
        ("+1/-1", vec![2], (2, 4)),
        ("Switch", vec![0, 1], (4, 2)),
        ("+1/-1", vec![0], (3, 3)),
    ] {
        let i = ability_index(&s, fiend, text);
        let payment = Payment::from_pool().with_pool(units);
        s = resolve_top(&activate(&s, P0, fiend, i, vec![], payment).unwrap());
        assert_eq!(size(&s, fiend), is);
    }
}

/// Phyrexian Boon: +2/+1 on a black creature, -1/-2 on another.
#[test]
fn phyrexian_boon_favors_black() {
    for (host, is) in [(DRUDGE_SKELETONS, (3, 2)), (HILL_GIANT, (2, 1))] {
        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(&host))
            .attached(P0, &PHYREXIAN_BOON, P0, &host)
            .build();
        assert_eq!(size(&s, on(&s, P0, &host)), is);
    }
}

/// Soldevi Adnate: the sacrificed creature's mana value in {B}.
#[test]
fn soldevi_adnate_burns_black_and_artifact_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[SOLDEVI_ADNATE, CLOCKWORK_SWARM, HILL_GIANT, SOL_RING])
        .build();
    let adnate = on(&s, P0, &SOLDEVI_ADNATE);
    let i = s
        .abilities_of(adnate)
        .iter()
        .position(|a| matches!(a, Ability::Activated(_)))
        .unwrap();
    let with = |c: &OracleId| {
        let payment = Payment {
            additional: vec![AdditionalCost::Sacrifice(on(&s, P0, c))],
            ..Payment::default()
        };
        activate(&s, P0, adnate, i, vec![], payment)
    };
    assert!(with(&HILL_GIANT).is_err() && with(&SOL_RING).is_err());
    assert!(with(&SOLDEVI_ADNATE).is_ok());
    let s = with(&CLOCKWORK_SWARM).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Black), 4);
}

/// Stromgald Spy: the defending player's hand is open while the Spy stays,
/// for its combat damage.
#[test]
fn stromgald_spy_reads_a_hand() {
    let s = Scenario::new()
        .battlefield(P0, &[STROMGALD_SPY])
        .hand(P1, &[SHOCK])
        .step(Step::DeclareAttackers)
        .build();
    let s = to_declare_blockers(&attack(&s, P0, &[on(&s, P0, &STROMGALD_SPY)], P1));
    let s = resolve_top(&try_declare_blocks(&s, P1, &[]).unwrap());
    for (yes, life) in [(1, 20), (0, 18)] {
        let s = option(&s, P0, yes);
        assert_eq!(s.visible_to(s.player(P1).hand[0], P0), yes == 1);
        let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
        assert_eq!(s.player(P1).life, life);
    }
}
