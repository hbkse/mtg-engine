//! Alliances (ALL): multicolor cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Nature's Blessing: a counter or an ability, chosen as it resolves, and
/// the ability has no duration (its ruling).
#[test]
fn natures_blessing_lasts() {
    let s = Scenario::new()
        .battlefield(P0, &[NATURES_BLESSING, GRIZZLY_BEARS])
        .hand(P0, &[FOREST])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::White, 1)
        .unknown_library(P1, 5)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, bf(&s, P0, &NATURES_BLESSING), "Put a");
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let asked = activate(
        &s,
        P0,
        bf(&s, P0, &NATURES_BLESSING),
        i,
        vec![Target::Object(bears)],
        Payment {
            additional: vec![AdditionalCost::Discard(forest)],
            ..Payment::from_pool()
        },
    )
    .unwrap();
    assert_eq!(asked.player(P0).hand.len(), 0);
    let asked = resolve_top(&asked);
    assert_eq!(pt(&option(&asked, P0, 0), bears), (3, 3));
    for (i, k) in [Keyword::Banding, Keyword::FirstStrike, Keyword::Trample]
        .into_iter()
        .enumerate()
    {
        let s = option(&asked, P0, i + 1);
        let s = advance_until(&s, |s| s.turn.active_player == P1);
        assert!(s.has_keyword(bears, k), "{k:?}");
        assert_eq!(pt(&s, bears), (2, 2));
    }
}

/// `player`'s permanent of this card.
fn on(s: &GameState, player: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(player, card)
        .unwrap_or_else(|| panic!("{card} isn't {player}'s"))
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

/// Energy Arc: untaps creatures that then neither deal nor take combat
/// damage.
#[test]
fn energy_arc_calms_a_fight() {
    let s = Scenario::new()
        .battlefield(P0, &[HILL_GIANT, ISLAND, PLAINS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[ENERGY_ARC])
        .step(Step::DeclareAttackers)
        .build();
    let (giant, bears) = (on(&s, P0, &HILL_GIANT), on(&s, P1, &GRIZZLY_BEARS));
    let lands = Payment::tap(&[on(&s, P0, &ISLAND), on(&s, P0, &PLAINS)]);
    let s = to_declare_blockers(&attack(&s, P0, &[giant], P1));
    let s = block(&s, P1, bears, giant);
    let s = resolve_top(&cast(
        &s,
        P0,
        &ENERGY_ARC,
        vec![Target::Object(giant)],
        lands,
    ));
    assert!(!s.object(giant).unwrap().tapped);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(
        s.object(giant).unwrap().damage + s.object(bears).unwrap().damage,
        0
    );
}

/// Lim-Dûl's Vault: 1 life for the next five, then a shuffle with the last
/// five on top.
#[test]
fn lim_duls_vault_digs_five_at_a_time() {
    let first = [ISLAND, ISLAND, ISLAND, ISLAND, ISLAND];
    let second = [SWAMP, SWAMP, SWAMP, SWAMP, SWAMP];
    let s = Scenario::new()
        .library(P0, &first)
        .library(P0, &second)
        .library(P0, &[FOREST, FOREST, FOREST])
        .hand(P0, &[LIM_DULS_VAULT])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .build();
    let top = |s: &GameState| {
        let named = |id: &ObjectId| s.object(*id).unwrap().card.name.clone();
        s.player(P0).library.iter().map(named).collect::<Vec<_>>()
    };
    let ends = |s: &GameState| {
        let cards = top(s);
        let first: Vec<_> = cards[..5].to_vec();
        let last: Vec<_> = cards[cards.len() - 5..].to_vec();
        (first, last)
    };
    let before = ends(&s);
    let s = resolve_top(&cast(&s, P0, &LIM_DULS_VAULT, vec![], Payment::from_pool()));
    let finish = |s: &GameState| {
        let mut s = s.clone();
        while s.pending.is_some() {
            s = match &s.pending {
                Some(Decision::EffectChoice {
                    choice: EffectChoice::PayCost { .. },
                    ..
                }) => pay(&s, P0, None),
                _ => in_order(&s),
            };
        }
        s
    };
    let kept = finish(&s);
    assert_eq!(
        (kept.player(P0).life, kept.player(P0).library.len()),
        (20, 13)
    );
    let dug = finish(&pay(&s, P0, Some(Payment::default())));
    assert_eq!(dug.player(P0).life, 19);
    let islands = vec!["Island".to_string(); 5];
    let swamps = vec!["Swamp".to_string(); 5];
    let at_top = |s: &GameState, cards: &Vec<String>| {
        if before.0 == islands {
            ends(s).0 == *cards
        } else {
            ends(s).1 == *cards
        }
    };
    assert!(at_top(&kept, &islands) && at_top(&dug, &swamps));
}

/// Lim-Dûl's Paladin: a discard each upkeep, or it goes for a card;
/// unblocked, 4 life; blocked, +6/+3.
#[test]
fn lim_duls_paladin_has_its_price() {
    let s = Scenario::new()
        .battlefield(P0, &[LIM_DULS_PALADIN])
        .battlefield(P1, &[WALL_OF_STONE])
        .hand(P0, &[SHOCK])
        .unknown_library(P0, 5)
        .active_player(P1)
        .step(Step::PostcombatMain)
        .build();
    let paladin = on(&s, P0, &LIM_DULS_PALADIN);
    let s = resolve_top(&next_upkeep(&s));
    let gone = choose(&s, P0, vec![]);
    assert!(gone.object(paladin).is_none() && gone.player(P0).hand.len() == 2);
    let s = choose(&s, P0, vec![s.find_in_hand(P0, &SHOCK).unwrap()]);
    assert!(s.object(paladin).is_some() && s.player(P0).hand.is_empty());
    let s = to_declare_blockers(&attack(&to_declare_attackers(&s), P0, &[paladin], P1));
    let wall = on(&s, P1, &WALL_OF_STONE);
    let blocked = resolve_top(&block(&s, P1, wall, paladin));
    assert_eq!(size(&blocked, paladin), (6, 6));
    let s = try_declare_blocks(&s, P1, &[]).unwrap();
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P1).life, 16);
}

/// Lord of Tresserhorn: 2 life, two creatures (itself among them), and two
/// cards for the opponent.
#[test]
fn lord_of_tresserhorn_is_expensive() {
    let s = Scenario::new()
        .hand(P0, &[LORD_OF_TRESSERHORN])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .unknown_library(P1, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LORD_OF_TRESSERHORN,
        vec![],
        Payment::from_pool(),
    ));
    let s = match s.pending {
        Some(_) => choose_targets(&s, P0, vec![Target::Player(P1)]),
        None => s,
    };
    let mut s = resolve_top(&s);
    if s.pending.is_some() {
        s = keep_all(&s);
    }
    assert!(s.battlefield.is_empty());
    assert_eq!((s.player(P0).life, s.player(P1).hand.len()), (18, 2));
}

/// Misfortune: the opponent picks which of the two happens.
#[test]
fn misfortune_is_the_opponents_choice() {
    let s = Scenario::new()
        .hand(P0, &[MISFORTUNE])
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P1, &[AIR_ELEMENTAL])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .build();
    let (giant, air) = (on(&s, P0, &HILL_GIANT), on(&s, P1, &AIR_ELEMENTAL));
    let s = cast(&s, P0, &MISFORTUNE, vec![], Payment::from_pool());
    for (mode, sizes, lives) in [
        (0, ((4, 4), (4, 4)), (24, 20)),
        (1, ((3, 3), (3, 3)), (20, 16)),
    ] {
        let s = resolve_top(&option(&s, P1, mode));
        assert_eq!((size(&s, giant), size(&s, air)), sizes);
        assert_eq!((s.player(P0).life, s.player(P1).life), lives);
    }
}

/// Phelddagrif: a gift to the opponent with every trick.
#[test]
fn phelddagrif_shares() {
    let s = Scenario::new()
        .battlefield(P0, &[PHELDDAGRIF])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .unknown_library(P1, 5)
        .build();
    let hippo = on(&s, P0, &PHELDDAGRIF);
    let trick = |text| {
        let i = ability_index(&s, hippo, text);
        let at = vec![Target::Player(P1)];
        resolve_top(&activate(&s, P0, hippo, i, at, Payment::from_pool()).unwrap())
    };
    let green = trick("trample");
    assert!(green.has_keyword(hippo, Keyword::Trample));
    assert!(green.find_on_battlefield_named(P1, "Hippo Token").is_some());
    let white = trick("flying");
    assert!(white.has_keyword(hippo, Keyword::Flying) && white.player(P1).life == 22);
    let blue = option(&trick("Return"), P1, 1);
    assert!(blue.find_in_hand(P0, &PHELDDAGRIF).is_some());
    assert_eq!(blue.player(P1).hand.len(), 1);
}

/// Surge of Strength: a red or green card for trample and its mana value
/// in power.
#[test]
fn surge_of_strength_burns_a_card() {
    let s = Scenario::new()
        .hand(P0, &[SURGE_OF_STRENGTH, SHOCK, OPT])
        .battlefield(P0, &[HILL_GIANT])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .build();
    let giant = on(&s, P0, &HILL_GIANT);
    let with = |c: &OracleId| {
        let payment = Payment {
            additional: vec![AdditionalCost::Discard(s.find_in_hand(P0, c).unwrap())],
            ..Payment::from_pool()
        };
        try_cast(
            &s,
            P0,
            &SURGE_OF_STRENGTH,
            vec![Target::Object(giant)],
            payment,
        )
    };
    assert!(with(&OPT).is_err());
    let s = resolve_top(&with(&SHOCK).unwrap());
    assert_eq!(size(&s, giant), (7, 3));
    assert!(s.has_keyword(giant, Keyword::Trample));
}

/// Wandering Mage: {W} and 1 life for a creature, {U} for a Cleric or
/// Wizard, {B} and a -1/-1 counter for a player.
#[test]
fn wandering_mage_guards_three_ways() {
    let s = Scenario::new()
        .battlefield(P0, &[WANDERING_MAGE, HILL_GIANT])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .build();
    let (mage, giant) = (on(&s, P0, &WANDERING_MAGE), on(&s, P0, &HILL_GIANT));
    let use_it = |text, target, additional| {
        let i = ability_index(&s, mage, text);
        let payment = Payment {
            additional,
            ..Payment::from_pool()
        };
        activate(&s, P0, mage, i, vec![target], payment)
    };
    let (mage, creature) = (Target::Object(mage), Target::Object(giant));
    assert_eq!(
        use_it("target creature this turn", creature, vec![])
            .unwrap()
            .player(P0)
            .life,
        19
    );
    assert!(use_it("Cleric or Wizard", creature, vec![]).is_err());
    assert!(use_it("Cleric or Wizard", mage, vec![]).is_ok());
    let blight = vec![AdditionalCost::Blight(giant)];
    let s = use_it("player or planeswalker", Target::Player(P0), blight).unwrap();
    assert_eq!(size(&s, giant), (2, 2));
}

/// Winter's Night: one more mana of a type a snow land gave, and that land
/// stays tapped through its controller's next untap step.
#[test]
fn winters_night_doubles_snow_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[WINTERS_NIGHT])
        .battlefield(P1, &[SNOW_COVERED_FOREST, FOREST])
        .active_player(P1)
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .build();
    let (snow, plain) = (on(&s, P1, &SNOW_COVERED_FOREST), on(&s, P1, &FOREST));
    let s = activate(&s, P1, snow, 0, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P1).mana_pool.get(ManaType::Green), 2);
    let s = activate(&s, P1, plain, 0, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P1).mana_pool.get(ManaType::Green), 3);
    let main = |s: &GameState, turn| {
        advance_until(s, |s| {
            s.turn.number == turn && s.turn.step == Step::PrecombatMain
        })
    };
    let s = main(&s, 3);
    assert!(s.object(snow).unwrap().tapped && !s.object(plain).unwrap().tapped);
    assert!(!main(&s, 5).object(snow).unwrap().tapped);
}
