//! Behaviour tests for the white Planar Chaos (PLC) cards: each test
//! casts, activates, triggers or attacks with the card and checks the
//! result against its oracle text and rulings.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Aven Riftwatcher: "Vanishing 3"; "When this creature enters or leaves
/// the battlefield, you gain 2 life." It gains 2 entering, loses a time
/// counter each upkeep, and gains 2 more when the last is removed.
#[test]
fn aven_riftwatcher_gains_life_coming_and_going() {
    let s = Scenario::new()
        .hand(P0, &[AVEN_RIFTWATCHER])
        .mana(P0, ManaType::White, 3)
        .step(Step::PrecombatMain)
        .unknown_library(P0, 20)
        .unknown_library(P1, 20)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &AVEN_RIFTWATCHER,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(s.player(P0).life, 22);
    let aven = s.find_on_battlefield(P0, &AVEN_RIFTWATCHER).unwrap();
    assert_eq!(s.object(aven).unwrap().counter(&CounterKind::time()), 3);
    let mut s = s;
    for turn in [3, 5, 7] {
        s = advance_until(&s, |s| s.turn.number == turn && !s.stack.is_empty());
        while !s.stack.is_empty() {
            s = resolve_top(&s);
        }
    }
    assert!(
        s.object(aven).is_none(),
        "the last counter removed: sacrificed"
    );
    assert_eq!(s.player(P0).life, 24);
}

/// Calciderm: "Shroud"; "Vanishing 4".
#[test]
fn calciderm_enters_with_four_time_counters() {
    let s = Scenario::new()
        .hand(P0, &[CALCIDERM])
        .mana(P0, ManaType::White, 4)
        .build();
    let s = resolve_top(&cast(&s, P0, &CALCIDERM, vec![], Payment::from_pool()));
    let id = s.find_on_battlefield(P0, &CALCIDERM).unwrap();
    assert_eq!(s.object(id).unwrap().counter(&CounterKind::time()), 4);
    assert!(s.has_keyword(id, Keyword::Shroud));
}

/// Porphyry Nodes: "At the beginning of your upkeep, destroy the creature
/// with the least power ... If two or more creatures are tied for least
/// power, you choose one of them." "When there are no creatures on the
/// battlefield, sacrifice this enchantment."
#[test]
fn porphyry_nodes_destroys_the_least_power_then_goes() {
    let s = Scenario::new()
        .battlefield(P0, &[PORPHYRY_NODES, GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .step(Step::PrecombatMain)
        .unknown_library(P0, 20)
        .unknown_library(P1, 20)
        .build();
    let s = advance_until(&s, |s| s.turn.number == 3 && !s.stack.is_empty());
    let s = resolve_top(&s);
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert_prompt_readable("Porphyry Nodes", &s);
    let s = choose(&s, P0, vec![theirs]);
    assert!(s.object(theirs).is_none());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
    assert!(s.find_on_battlefield(P0, &PORPHYRY_NODES).is_some());

    let s = Scenario::new()
        .battlefield(P0, &[PORPHYRY_NODES])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .step(Step::PrecombatMain)
        .unknown_library(P0, 20)
        .unknown_library(P1, 20)
        .build();
    let mut s = advance_until(&s, |s| s.turn.number == 3 && !s.stack.is_empty());
    for _ in 0..3 {
        if s.stack.is_empty() {
            break;
        }
        s = resolve_top(&s);
    }
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(
        s.find_on_battlefield(P0, &PORPHYRY_NODES).is_none(),
        "no creatures left: sacrificed"
    );
}

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn soldiers(s: &GameState, p: PlayerId) -> usize {
    s.battlefield
        .iter()
        .filter(|&&b| {
            s.object(b)
                .is_some_and(|o| o.card.name == "Soldier Token" && o.controller == p)
        })
        .count()
}

/// Runs P0's upkeeps, resolving every trigger (declining the free cast).
fn upkeeps(s: &GameState, n: usize) -> GameState {
    let mut s = s.clone();
    let mut turn = s.turn.number;
    for _ in 0..n {
        s = advance_until(&s, |s| {
            s.turn.active_player == P0 && s.turn.number > turn && !s.stack.is_empty()
        });
        turn = s.turn.number;
        for _ in 0..6 {
            if s.stack.is_empty() && s.pending.is_none() {
                break;
            }
            s = match &s.pending {
                Some(Decision::EffectChoice {
                    choice: EffectChoice::CastIfAble { .. },
                    ..
                }) => option(&s, P0, 0),
                _ => resolve_top(&s),
            };
        }
    }
    s
}

/// Benalish Commander: power and toughness equal the number of Soldiers you
/// control (it counts itself).
#[test]
fn benalish_commander_counts_soldiers() {
    let s = Scenario::new()
        .battlefield(P0, &[BENALISH_COMMANDER, STORMFRONT_RIDERS])
        .battlefield(P1, &[REVERED_DEAD])
        .build();
    let c = bf(&s, P0, &BENALISH_COMMANDER);
    assert_eq!((s.power(c), s.toughness(c)), (Some(2), Some(2)));
}

/// Benalish Commander: "Suspend X—{X}{W}{W}. X can't be 0."; whenever a time
/// counter is removed from it while it's exiled, create a 1/1 Soldier.
#[test]
fn benalish_commander_suspends_for_x_and_makes_soldiers() {
    let s = Scenario::new()
        .hand(P0, &[BENALISH_COMMANDER])
        .mana(P0, ManaType::White, 4)
        .unknown_library(P0, 20)
        .unknown_library(P1, 20)
        .build();
    let card = s.find_in_hand(P0, &BENALISH_COMMANDER).unwrap();
    assert!(
        apply(
            &s,
            GameAction::suspend(P0, card)
                .x(0)
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE
        )
        .is_err(),
        "X can't be 0"
    );
    let s = act(
        &s,
        GameAction::suspend(P0, card)
            .x(2)
            .payment(Payment::from_pool())
            .build(),
    );
    let id = exiled(&s, &BENALISH_COMMANDER);
    assert_eq!(s.object(id).unwrap().counter(&CounterKind::time()), 2);
    let s = upkeeps(&s, 1);
    assert_eq!(soldiers(&s, P0), 1);
}

/// Crovax, Ascendant Hero: other white creatures get +1/+1, nonwhite
/// creatures -1/-1; "Pay 2 life: Return Crovax to its owner's hand."
#[test]
fn crovax_shifts_creatures_and_bounces_for_life() {
    let s = Scenario::new()
        .battlefield(P0, &[CROVAX_ASCENDANT_HERO, SQUIRE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let crovax = bf(&s, P0, &CROVAX_ASCENDANT_HERO);
    let squire = bf(&s, P0, &SQUIRE);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    assert_eq!((s.power(crovax), s.toughness(crovax)), (Some(4), Some(4)));
    assert_eq!((s.power(squire), s.toughness(squire)), (Some(2), Some(3)));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(1), Some(1)));
    let i = ability_index(&s, crovax, "Return Crovax");
    let s = resolve_top(&activate(&s, P0, crovax, i, vec![], Payment::default()).unwrap());
    assert_eq!(s.player(P0).life, 18);
    assert!(s.find_in_hand(P0, &CROVAX_ASCENDANT_HERO).is_some());
}

/// Dawn Charm: prevent all combat damage; regenerate target creature;
/// counter target spell that targets you.
#[test]
fn dawn_charm_has_three_modes() {
    let modal = |s: &GameState, targets: Vec<Target>, mode: usize| {
        cast_mode(
            s,
            P0,
            &DAWN_CHARM,
            targets,
            Payment::from_pool(),
            Some(mode),
        )
    };
    let base = || {
        Scenario::new()
            .hand(P0, &[DAWN_CHARM])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .mana(P0, ManaType::White, 2)
            .build()
    };
    // Mode 2: regenerate target creature, so it survives lethal damage.
    let s = Scenario::new()
        .active_player(P1)
        .hand(P0, &[DAWN_CHARM])
        .hand(P1, &[SHOCK])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 2)
        .mana(P1, ManaType::Red, 1)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let s = act(&s, GameAction::pass(P1));
    let s = settle(&modal(&s, vec![Target::Object(bears)], 1));
    assert!(
        s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some(),
        "regenerated"
    );
    // Mode 3: counter a spell that targets you.
    let s = Scenario::new()
        .active_player(P1)
        .hand(P0, &[DAWN_CHARM])
        .hand(P1, &[SHOCK])
        .mana(P0, ManaType::White, 2)
        .mana(P1, ManaType::Red, 1)
        .build();
    let s = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let shock = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P1));
    let s = settle(&modal(&s, vec![Target::Object(shock)], 2));
    assert_eq!(s.player(P0).life, 20);
    // Mode 1: prevent all combat damage this turn.
    let s = base();
    let s = settle(&modal(&s, vec![], 0));
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = hit_unblocked(&s, bears);
    assert_eq!(s.player(P1).life, 20);
}

/// Dust Elemental: flash, flying, fear; when it enters, return three
/// creatures you control to hand (fewer: all of them, itself included).
#[test]
fn dust_elemental_returns_three_creatures() {
    let s = Scenario::new()
        .hand(P0, &[DUST_ELEMENTAL])
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT, SQUIRE, MOGG_WAR_MARSHAL])
        .mana(P0, ManaType::White, 4)
        .build();
    let s = resolve_top(&cast(&s, P0, &DUST_ELEMENTAL, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseObjects { candidates, .. },
        ..
    }) = &s.pending
    else {
        panic!("choice: {:?}", s.pending)
    };
    let picks: Vec<_> = candidates.iter().copied().take(3).collect();
    let s = choose(&s, P0, picks);
    assert_eq!(s.player(P0).hand.len(), 3);
    // Alone, it must return itself.
    let s = Scenario::new()
        .hand(P0, &[DUST_ELEMENTAL])
        .mana(P0, ManaType::White, 4)
        .build();
    let s = settle(&cast(&s, P0, &DUST_ELEMENTAL, vec![], Payment::from_pool()));
    assert!(s.find_in_hand(P0, &DUST_ELEMENTAL).is_some());
}

/// Ghost Tactician: "{W}, {T}, Discard a card: Creatures you control get
/// +1/+0 until end of turn."
#[test]
fn ghost_tactician_pumps_your_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[GHOST_TACTICIAN, GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[FOREST])
        .mana(P0, ManaType::White, 1)
        .build();
    let tac = bf(&s, P0, &GHOST_TACTICIAN);
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let mine = s.find_all_on_battlefield(P0, &GRIZZLY_BEARS)[0];
    let theirs = bf(&s, P1, &GRIZZLY_BEARS);
    let i = ability_index(&s, tac, "Creatures you control get +1/+0");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            tac,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Discard(forest)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert_eq!(s.power(mine), Some(3));
    assert_eq!(s.power(tac), Some(3));
    assert_eq!(s.power(theirs), Some(2));
}

/// Heroes Remembered: gain 20 life; suspend 10—{W}.
#[test]
fn heroes_remembered_gains_twenty() {
    let s = Scenario::new()
        .hand(P0, &[HEROES_REMEMBERED])
        .mana(P0, ManaType::White, 9)
        .build();
    let card = s.find_in_hand(P0, &HEROES_REMEMBERED).unwrap();
    assert_eq!(
        queries::cast_info(&s, card, false)
            .unwrap()
            .suspend
            .as_deref(),
        Some("{W}")
    );
    let s = settle(&cast(
        &s,
        P0,
        &HEROES_REMEMBERED,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 40);
}

fn tabernacle(pay_it: bool) -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[MAGUS_OF_THE_TABERNACLE, GRIZZLY_BEARS, FOREST])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.number > 1 && !s.stack.is_empty()
    });
    // Two triggers (Magus and Bears): pay for the first, decline the second.
    let s = resolve_top(&s);
    let s = if pay_it {
        let forests = s.find_all_on_battlefield(P0, &FOREST);
        pay(&s, P0, Some(Payment::tap(&forests)))
    } else {
        pay(&s, P0, None)
    };
    let s = resolve_top(&s);
    pay(&s, P0, None)
}

/// Magus of the Tabernacle: all creatures have "At the beginning of your
/// upkeep, sacrifice this creature unless you pay {1}."
#[test]
fn magus_of_the_tabernacle_taxes_every_creature() {
    let s = tabernacle(true);
    let kept = [MAGUS_OF_THE_TABERNACLE, GRIZZLY_BEARS]
        .iter()
        .filter(|c| s.find_on_battlefield(P0, c).is_some())
        .count();
    assert_eq!(kept, 1, "one paid for, the other sacrificed");
    let s = tabernacle(false);
    assert!(
        s.find_on_battlefield(P0, &MAGUS_OF_THE_TABERNACLE)
            .is_none()
    );
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
}

/// Mantle of Leadership: flash; whenever a creature enters, enchanted
/// creature gets +2/+2 until end of turn.
#[test]
fn mantle_of_leadership_pumps_when_creatures_enter() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[MANTLE_OF_LEADERSHIP, SQUIRE])
        .mana(P0, ManaType::White, 4)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = settle(&cast(
        &s,
        P0,
        &MANTLE_OF_LEADERSHIP,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(bears), Some(2));
    let s = settle(&cast(&s, P0, &SQUIRE, vec![], Payment::from_pool()));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(4), Some(4)));
}

/// Pallid Mycoderm: three spore counters make a Saproling; "Sacrifice a
/// Saproling: Each creature you control that's a Fungus or a Saproling gets
/// +1/+1 until end of turn."
#[test]
fn pallid_mycoderm_pumps_fungi_and_saprolings() {
    let spore = CounterKind::Named("spore".into());
    let s = Scenario::new()
        .battlefield(P0, &[PALLID_MYCODERM, THALLID, GRIZZLY_BEARS])
        .counters(P0, &PALLID_MYCODERM, spore.clone(), 3)
        .build();
    let myco = bf(&s, P0, &PALLID_MYCODERM);
    let thallid = bf(&s, P0, &THALLID);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let make = ability_index(&s, myco, "Create a 1/1 green Saproling");
    let pump = ability_index(&s, myco, "Sacrifice a Saproling");
    let s = resolve_top(&activate(&s, P0, myco, make, vec![], Payment::default()).unwrap());
    let sap = s
        .battlefield
        .iter()
        .copied()
        .find(|b| {
            s.object(*b)
                .is_some_and(|o| o.card.name == "Saproling Token")
        })
        .unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            myco,
            pump,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(sap)],
                ..Payment::default()
            },
        )
        .unwrap(),
    );
    assert_eq!((s.power(myco), s.toughness(myco)), (Some(3), Some(5)));
    assert_eq!((s.power(thallid), s.toughness(thallid)), (Some(2), Some(2)));
    assert_eq!(s.power(bears), Some(2));
}

/// Poultice Sliver: every Sliver has "{2}, {T}: Regenerate target Sliver."
#[test]
fn poultice_sliver_regenerates_slivers() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[POULTICE_SLIVER, TWO_HEADED_SLIVER])
        .hand(P1, &[SHOCK])
        .mana(P0, ManaType::Colorless, 2)
        .mana(P1, ManaType::Red, 1)
        .build();
    let poultice = bf(&s, P0, &POULTICE_SLIVER);
    let other = bf(&s, P0, &TWO_HEADED_SLIVER);
    let i = ability_index(&s, other, "Regenerate target Sliver");
    let s = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Object(other)],
        Payment::from_pool(),
    );
    let s = act(&s, GameAction::pass(P1));
    let s = settle(
        &activate(
            &s,
            P0,
            other,
            i,
            vec![Target::Object(other)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let _ = poultice;
    assert!(
        s.find_on_battlefield(P0, &TWO_HEADED_SLIVER).is_some(),
        "regenerated"
    );
}

/// Rebuff the Wicked: counter target spell that targets a permanent you
/// control (not one aimed elsewhere).
#[test]
fn rebuff_the_wicked_counters_a_spell_aimed_at_your_permanent() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P1, &[SHOCK, SHOCK])
        .hand(P0, &[REBUFF_THE_WICKED])
        .mana(P1, ManaType::Red, 2)
        .mana(P0, ManaType::White, 1)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    );
    let elsewhere = spell_at(&s, 0);
    let s = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let at_mine = spell_at(&s, 1);
    let s = act(&s, GameAction::pass(P1));
    assert!(
        try_cast(
            &s,
            P0,
            &REBUFF_THE_WICKED,
            vec![Target::Object(elsewhere)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = settle(&cast(
        &s,
        P0,
        &REBUFF_THE_WICKED,
        vec![Target::Object(at_mine)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// Retether: return each Aura card from your graveyard to the battlefield;
/// only creatures can be enchanted this way (an Aura that can't enchant a
/// creature stays).
#[test]
fn retether_returns_auras_onto_creatures_only() {
    let s = Scenario::new()
        .hand(P0, &[RETETHER])
        .graveyard(P0, &[ASPECT_OF_MONGOOSE, URBAN_UTOPIA])
        .battlefield(P0, &[GRIZZLY_BEARS, FOREST])
        .mana(P0, ManaType::White, 4)
        .build();
    let s = cast(&s, P0, &RETETHER, vec![], Payment::from_pool());
    let mut s = resolve_top(&s);
    for _ in 0..4 {
        s = match &s.pending {
            Some(Decision::EffectChoice {
                choice: EffectChoice::ChooseObjects { candidates, .. },
                ..
            }) => {
                let pick = candidates[0];
                choose(&s, P0, vec![pick])
            }
            Some(_) => keep_all(&s),
            None => break,
        };
    }
    let s = settle(&s);
    let aura = bf(&s, P0, &ASPECT_OF_MONGOOSE);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert_eq!(s.object(aura).unwrap().attached_to, Some(bears));
    assert!(
        s.find_in_graveyard(P0, &URBAN_UTOPIA).is_some(),
        "can't enchant a creature"
    );
}

/// Riftmarked Knight: protection from black; flanking; suspend 3—{1}{W}{W};
/// when the last time counter is removed while it's exiled, create a 2/2
/// black Knight token with flanking, protection from white and haste.
#[test]
fn riftmarked_knight_leaves_a_knight_token() {
    let s = Scenario::new()
        .hand(P0, &[RIFTMARKED_KNIGHT])
        .mana(P0, ManaType::White, 3)
        .unknown_library(P0, 30)
        .unknown_library(P1, 30)
        .build();
    let card = s.find_in_hand(P0, &RIFTMARKED_KNIGHT).unwrap();
    let s = act(
        &s,
        GameAction::suspend(P0, card)
            .payment(Payment::from_pool())
            .build(),
    );
    let s = upkeeps(&s, 3);
    let token = s
        .battlefield
        .iter()
        .copied()
        .find(|b| {
            s.object(*b)
                .is_some_and(|o| o.card.name == "Knight Token" && o.card.is_token)
        })
        .expect("the Knight token");
    assert_eq!((s.power(token), s.toughness(token)), (Some(2), Some(2)));
    assert!(s.has_keyword(token, Keyword::Haste));
}

/// Saltblast and Sunlance: nonwhite targets only.
#[test]
fn saltblast_and_sunlance_skip_white_targets() {
    let s = Scenario::new()
        .hand(P0, &[SALTBLAST, SUNLANCE])
        .battlefield(P1, &[GRIZZLY_BEARS, SQUIRE])
        .mana(P0, ManaType::White, 6)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let squire = bf(&s, P1, &SQUIRE);
    for spell in [SALTBLAST, SUNLANCE] {
        assert!(
            try_cast(
                &s,
                P0,
                &spell,
                vec![Target::Object(squire)],
                Payment::from_pool()
            )
            .is_err()
        );
    }
    let s = settle(&cast(
        &s,
        P0,
        &SUNLANCE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.object(bears).is_none(), "3 damage");
    let s = Scenario::new()
        .hand(P0, &[SALTBLAST])
        .battlefield(P1, &[FOREST])
        .mana(P0, ManaType::White, 5)
        .build();
    let forest = bf(&s, P1, &FOREST);
    let s = settle(&cast(
        &s,
        P0,
        &SALTBLAST,
        vec![Target::Object(forest)],
        Payment::from_pool(),
    ));
    assert!(s.object(forest).is_none(), "any nonwhite permanent");
}

/// Saltfield Recluse: "{T}: Target creature gets -2/-0 until end of turn."
#[test]
fn saltfield_recluse_shrinks_power() {
    let s = Scenario::new()
        .battlefield(P0, &[SALTFIELD_RECLUSE])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let recluse = bf(&s, P0, &SALTFIELD_RECLUSE);
    let giant = bf(&s, P1, &HILL_GIANT);
    let i = ability_index(&s, recluse, "-2/-0");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            recluse,
            i,
            vec![Target::Object(giant)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!((s.power(giant), s.toughness(giant)), (Some(1), Some(3)));
}

/// Serra's Boon: +1/+2 on a white creature; -2/-1 otherwise.
#[test]
fn serras_boon_depends_on_the_creatures_color() {
    let s = Scenario::new()
        .battlefield(P0, &[SQUIRE, GRIZZLY_BEARS])
        .attached(P0, &SERRAS_BOON, P0, &SQUIRE)
        .build();
    let squire = bf(&s, P0, &SQUIRE);
    assert_eq!((s.power(squire), s.toughness(squire)), (Some(2), Some(4)));
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &SERRAS_BOON, P0, &GRIZZLY_BEARS)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(0), Some(1)));
}

/// Shade of Trokair: "{W}: +1/+1 until end of turn"; suspend 3—{W}.
#[test]
fn shade_of_trokair_pumps_and_suspends() {
    let s = Scenario::new()
        .battlefield(P0, &[SHADE_OF_TROKAIR])
        .hand(P0, &[SHADE_OF_TROKAIR])
        .mana(P0, ManaType::White, 2)
        .build();
    let on_bf = bf(&s, P0, &SHADE_OF_TROKAIR);
    let i = ability_index(&s, on_bf, "+1/+1");
    let s = resolve_top(&activate(&s, P0, on_bf, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(on_bf), s.toughness(on_bf)), (Some(2), Some(3)));
    let card = s.find_in_hand(P0, &SHADE_OF_TROKAIR).unwrap();
    let s = act(
        &s,
        GameAction::suspend(P0, card)
            .payment(Payment::from_pool())
            .build(),
    );
    let id = exiled(&s, &SHADE_OF_TROKAIR);
    assert_eq!(s.object(id).unwrap().counter(&CounterKind::time()), 3);
}

/// Stonecloaker: flash, flying; when it enters, return a creature you control
/// to hand (it may return itself) and exile target card from a graveyard.
#[test]
fn stonecloaker_bounces_a_creature_and_exiles_a_card() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .graveyard(P1, &[HILL_GIANT])
        .hand(P0, &[STONECLOAKER])
        .mana(P0, ManaType::White, 3)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let target = s.find_in_graveyard(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(&s, P0, &STONECLOAKER, vec![], Payment::from_pool()));
    let mut s = s;
    for _ in 0..6 {
        if s.stack.is_empty() && s.pending.is_none() {
            break;
        }
        s = match &s.pending {
            Some(Decision::EffectChoice {
                choice: EffectChoice::ChooseObjects { .. },
                ..
            }) => choose(&s, P0, vec![bears]),
            Some(Decision::TriggerTargets { .. }) => {
                choose_targets(&s, P0, vec![Target::Object(target)])
            }
            _ => resolve_top(&s),
        };
    }
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    exiled(&s, &HILL_GIANT);
    assert!(s.has_keyword(bf(&s, P0, &STONECLOAKER), Keyword::Flying));
}

/// Stormfront Riders: when it enters, return two creatures you control to
/// hand; whenever it or another creature is returned to your hand from the
/// battlefield, create a 1/1 white Soldier token.
#[test]
fn stormfront_riders_makes_soldiers_for_each_bounced_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .hand(P0, &[STORMFRONT_RIDERS])
        .mana(P0, ManaType::White, 5)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P0, &HILL_GIANT);
    let mut s = resolve_top(&cast(
        &s,
        P0,
        &STORMFRONT_RIDERS,
        vec![],
        Payment::from_pool(),
    ));
    for _ in 0..8 {
        if s.stack.is_empty() && s.pending.is_none() {
            break;
        }
        s = match &s.pending {
            Some(Decision::EffectChoice {
                choice: EffectChoice::ChooseObjects { .. },
                ..
            }) => choose(&s, P0, vec![bears, giant]),
            _ => resolve_top(&s),
        };
    }
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(soldiers(&s, P0), 2);
}

/// Voidstone Gargoyle: spells with the chosen name can't be cast.
#[test]
fn voidstone_gargoyle_blocks_a_name() {
    let s = Scenario::new()
        .hand(P0, &[VOIDSTONE_GARGOYLE, SHOCK])
        .mana(P0, ManaType::White, 5)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &VOIDSTONE_GARGOYLE,
        vec![],
        Payment::from_pool(),
    ));
    let s = name(&s, P0, "Shock");
    let s = settle(&s);
    assert!(
        try_cast(
            &s,
            P0,
            &SHOCK,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err(),
        "Shock can't be cast"
    );
}

/// Whitemane Lion: flash; when it enters, return a creature you control to
/// hand (it may return itself, and must if it's the only one).
#[test]
fn whitemane_lion_returns_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[WHITEMANE_LION])
        .mana(P0, ManaType::White, 2)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(&s, P0, &WHITEMANE_LION, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![bears]);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P0, &WHITEMANE_LION).is_some());
    let s = Scenario::new()
        .hand(P0, &[WHITEMANE_LION])
        .mana(P0, ManaType::White, 2)
        .build();
    let s = settle(&cast(&s, P0, &WHITEMANE_LION, vec![], Payment::from_pool()));
    assert!(
        s.find_in_hand(P0, &WHITEMANE_LION).is_some(),
        "alone: returns itself"
    );
}

/// Malach of the Dawn and Revered Dead regenerate.
#[test]
fn malach_and_revered_dead_regenerate() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[REVERED_DEAD])
        .hand(P1, &[SHOCK])
        .mana(P0, ManaType::White, 1)
        .mana(P1, ManaType::Red, 1)
        .build();
    let dead = bf(&s, P0, &REVERED_DEAD);
    let i = ability_index(&s, dead, "Regenerate this creature");
    let s = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Object(dead)],
        Payment::from_pool(),
    );
    let s = act(&s, GameAction::pass(P1));
    let s = settle(&activate(&s, P0, dead, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P0, &REVERED_DEAD).is_some());
    let s = Scenario::new()
        .battlefield(P0, &[MALACH_OF_THE_DAWN])
        .build();
    let malach = bf(&s, P0, &MALACH_OF_THE_DAWN);
    assert!(s.has_keyword(malach, Keyword::Flying));
    ability_index(&s, malach, "Regenerate this creature");
}

/// Mana Tithe: counter target spell unless its controller pays {1}.
#[test]
fn mana_tithe_counters_unless_paid() {
    let run = |pay_it: bool| {
        let s = Scenario::new()
            .active_player(P1)
            .hand(P1, &[SHOCK])
            .hand(P0, &[MANA_TITHE])
            .mana(P1, ManaType::Red, if pay_it { 2 } else { 1 })
            .mana(P0, ManaType::White, 1)
            .build();
        let s = cast(
            &s,
            P1,
            &SHOCK,
            vec![Target::Player(P0)],
            Payment::from_pool(),
        );
        let shock = spell_at(&s, 0);
        let s = act(&s, GameAction::pass(P1));
        let s = cast(
            &s,
            P0,
            &MANA_TITHE,
            vec![Target::Object(shock)],
            Payment::from_pool(),
        );
        let s = resolve_top(&s);
        let s = if s.pending.is_some() {
            if pay_it {
                pay(&s, P1, Some(Payment::from_pool()))
            } else {
                pay(&s, P1, None)
            }
        } else {
            s
        };
        settle(&s).player(P0).life
    };
    assert_eq!(run(true), 18, "paid: Shock resolves");
    assert_eq!(run(false), 20, "unpaid: countered");
}

/// Mycologist: spore counters; sacrifice a Saproling: gain 2 life.
#[test]
fn mycologist_makes_and_eats_saprolings() {
    let spore = CounterKind::Named("spore".into());
    let s = Scenario::new()
        .battlefield(P0, &[MYCOLOGIST])
        .counters(P0, &MYCOLOGIST, spore, 3)
        .build();
    let myco = bf(&s, P0, &MYCOLOGIST);
    let make = ability_index(&s, myco, "Create a 1/1 green Saproling");
    let eat = ability_index(&s, myco, "You gain 2 life");
    let s = resolve_top(&activate(&s, P0, myco, make, vec![], Payment::default()).unwrap());
    let sap = s
        .battlefield
        .iter()
        .copied()
        .find(|b| {
            s.object(*b)
                .is_some_and(|o| o.card.name == "Saproling Token")
        })
        .unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            myco,
            eat,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(sap)],
                ..Payment::default()
            },
        )
        .unwrap(),
    );
    assert_eq!(s.player(P0).life, 22);
}

/// Sinew Sliver: all Sliver creatures get +1/+1, its own included.
#[test]
fn sinew_sliver_pumps_every_sliver() {
    let s = Scenario::new()
        .battlefield(P0, &[SINEW_SLIVER])
        .battlefield(P1, &[TWO_HEADED_SLIVER])
        .build();
    let me = bf(&s, P0, &SINEW_SLIVER);
    let theirs = bf(&s, P1, &TWO_HEADED_SLIVER);
    assert_eq!((s.power(me), s.toughness(me)), (Some(2), Some(2)));
    assert_eq!((s.power(theirs), s.toughness(theirs)), (Some(2), Some(2)));
}

/// Dawn Charm mode 1 lasts the whole turn: a first striker and a regular
/// attacker, unblocked, deal nothing in either combat damage step.
#[test]
fn dawn_charm_prevents_damage_in_both_combat_damage_steps() {
    let s = Scenario::new()
        .hand(P0, &[DAWN_CHARM])
        .battlefield(P0, &[ANAX_AND_CYMEDE, GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 2)
        .step(Step::PrecombatMain)
        .unknown_library(P0, 20)
        .unknown_library(P1, 20)
        .build();
    let anax = bf(&s, P0, &ANAX_AND_CYMEDE);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = settle(&cast_mode(
        &s,
        P0,
        &DAWN_CHARM,
        vec![],
        Payment::from_pool(),
        Some(0),
    ));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[anax, bears], P1);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P1).life, 20);
}

/// Voidstone Gargoyle: activated abilities of sources with the chosen name
/// can't be activated, mana abilities included.
#[test]
fn voidstone_gargoyle_stops_activated_and_mana_abilities() {
    let s = Scenario::new()
        .hand(P0, &[VOIDSTONE_GARGOYLE])
        .battlefield(P0, &[SOL_RING])
        .mana(P0, ManaType::White, 5)
        .build();
    let ring = bf(&s, P0, &SOL_RING);
    assert!(
        activate_for_mana(&s, P0, ring, 0, Payment::default(), ManaType::Colorless).is_ok(),
        "control: activatable before the Gargoyle names it"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &VOIDSTONE_GARGOYLE,
        vec![],
        Payment::from_pool(),
    ));
    let s = settle(&name(&s, P0, "Sol Ring"));
    assert!(activate_for_mana(&s, P0, ring, 0, Payment::default(), ManaType::Colorless).is_err());
}
