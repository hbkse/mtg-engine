//! Behaviour tests for the red Time Spiral "Timeshifted" (TSB) cards: each
//! test casts, activates, triggers or attacks with the card and checks the
//! result against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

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

/// Avalanche Riders: haste; echo {3}{R}; when it enters, destroy target land.
#[test]
fn avalanche_riders_destroys_a_land_and_has_echo() {
    let s = Scenario::new()
        .hand(P0, &[AVALANCHE_RIDERS])
        .battlefield(P1, &[FOREST])
        .mana(P0, ManaType::Red, 4)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let forest = bf(&s, P1, &FOREST);
    let s = resolve_top(&cast(
        &s,
        P0,
        &AVALANCHE_RIDERS,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Object(forest)]);
    let s = settle(&s);
    assert!(s.object(forest).is_none());
    let riders = bf(&s, P0, &AVALANCHE_RIDERS);
    assert!(s.has_keyword(riders, Keyword::Haste));
    let s = advance_until(&s, |s| s.turn.number == 3 && !s.stack.is_empty());
    let s = pay(&resolve_top(&s), P0, None);
    assert!(s.object(riders).is_none(), "echo unpaid");
}

fn browbeat(p0_takes: bool, p1_takes: bool) -> GameState {
    let s = Scenario::new()
        .hand(P0, &[BROWBEAT])
        .mana(P0, ManaType::Red, 3)
        .library(P0, &[FOREST; 5])
        .library(P1, &[FOREST; 5])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BROWBEAT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = option(&s, P0, usize::from(!p0_takes));
    option(&s, P1, usize::from(!p1_takes))
}

/// Browbeat: any player may have it deal 5 damage to them; if no one does,
/// target player draws three cards.
#[test]
fn browbeat_draws_only_if_no_one_takes_the_damage() {
    let none = browbeat(false, false);
    assert_eq!(none.player(P1).hand.len(), 3);
    assert_eq!((none.player(P0).life, none.player(P1).life), (20, 20));
    let me = browbeat(true, false);
    assert_eq!(me.player(P0).life, 15);
    assert!(me.player(P1).hand.is_empty());
    let them = browbeat(false, true);
    assert_eq!(them.player(P1).life, 15);
    assert!(them.player(P1).hand.is_empty());
    assert_eq!(them.player(P0).life, 20);
    // Dash Hopes's ruling: the others are still asked.
    let both = browbeat(true, true);
    assert_eq!((both.player(P0).life, both.player(P1).life), (15, 15));
}

/// Desolation Giant: when it enters, destroy all other creatures you
/// control; kicked ({W}{W}), destroy all other creatures instead.
#[test]
fn desolation_giant_destroys_your_creatures_or_everyones() {
    let run = |kicked: bool| {
        let s = Scenario::new()
            .hand(P0, &[DESOLATION_GIANT])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[HILL_GIANT])
            .mana(P0, ManaType::Red, 4)
            .mana(P0, ManaType::White, 2)
            .build();
        let card = s.find_in_hand(P0, &DESOLATION_GIANT).unwrap();
        let mut pay = Payment::from_pool();
        if kicked {
            pay.additional = vec![AdditionalCost::Kicker { times: 1 }];
        }
        let s = act(&s, GameAction::cast(P0, card).payment(pay).build());
        settle(&s)
    };
    let plain = run(false);
    assert!(plain.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(plain.find_on_battlefield(P1, &HILL_GIANT).is_some());
    assert!(plain.find_on_battlefield(P0, &DESOLATION_GIANT).is_some());
    let kicked = run(true);
    assert!(kicked.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(kicked.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert!(kicked.find_on_battlefield(P0, &DESOLATION_GIANT).is_some());
}

/// Dragonstorm: search for a Dragon permanent card and put it onto the
/// battlefield; storm copies it for each spell cast before it.
#[test]
fn dragonstorm_fetches_dragons() {
    let s = Scenario::new()
        .hand(P0, &[DRAGONSTORM, SHOCK])
        .library(P0, &[GRIZZLY_BEARS, PARDIC_DRAGON, PARDIC_DRAGON])
        .mana(P0, ManaType::Red, 10)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = cast(&s, P0, &DRAGONSTORM, vec![], Payment::from_pool());
    let mut s = s;
    for _ in 0..8 {
        if s.stack.is_empty() && s.pending.is_none() {
            break;
        }
        s = match &s.pending {
            Some(Decision::EffectChoice {
                choice: EffectChoice::ChooseCards { candidates, .. },
                ..
            }) => {
                let pick = candidates[0];
                choose(&s, P0, vec![pick])
            }
            _ => resolve_top(&s),
        };
    }
    assert_eq!(s.find_all_on_battlefield(P0, &PARDIC_DRAGON).len(), 2);
}

/// Eron the Relentless: haste; "{R}{R}{R}: Regenerate Eron."
#[test]
fn eron_regenerates() {
    let s = Scenario::new()
        .battlefield(P0, &[ERON_THE_RELENTLESS])
        .hand(P1, &[SHOCK, SHOCK, SHOCK])
        .mana(P0, ManaType::Red, 3)
        .mana(P1, ManaType::Red, 3)
        .active_player(P1)
        .build();
    let eron = bf(&s, P0, &ERON_THE_RELENTLESS);
    assert!(s.has_keyword(eron, Keyword::Haste));
    let i = ability_index(&s, eron, "Regenerate Eron");
    let s = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Object(eron)],
        Payment::from_pool(),
    );
    let s = act(&s, GameAction::pass(P1));
    let s = activate(&s, P0, eron, i, vec![], Payment::from_pool()).unwrap();
    let s = settle(&s);
    let eron = bf(&s, P0, &ERON_THE_RELENTLESS);
    assert!(s.object(eron).unwrap().tapped, "regenerated");
}

/// Fire Whip: enchant a creature you control; it has "{T}: 1 damage to any
/// target"; "Sacrifice this Aura: It deals 1 damage to any target."
#[test]
fn fire_whip_pings_two_ways() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[FIRE_WHIP])
        .mana(P0, ManaType::Red, 2)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    assert!(
        try_cast(
            &s,
            P0,
            &FIRE_WHIP,
            vec![Target::Object(giant)],
            Payment::from_pool()
        )
        .is_err(),
        "only a creature you control"
    );
    let s = settle(&cast(
        &s,
        P0,
        &FIRE_WHIP,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let whip = bf(&s, P0, &FIRE_WHIP);
    let granted = ability_index(&s, bears, "deals 1 damage to any target");
    let s = Scenario::new().add_to(&s);
    let s = resolve_top(
        &activate(
            &s,
            P0,
            bears,
            granted,
            vec![Target::Player(P1)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 19);
    let sac = ability_index(&s, whip, "Sacrifice this Aura");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            whip,
            sac,
            vec![Target::Player(P1)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 18);
    assert!(s.find_in_graveyard(P0, &FIRE_WHIP).is_some());
}

/// Goblin Snowman: whenever it blocks, prevent all combat damage dealt to
/// and by it; "{T}: 1 damage to target creature it's blocking."
#[test]
fn goblin_snowman_blocks_safely_and_pings_the_blocked_creature() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GOBLIN_SNOWMAN])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .build();
    let snowman = bf(&s, P0, &GOBLIN_SNOWMAN);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = to_declare_blockers(&attack(&s, P1, &[bears, giant], P0));
    let s = try_declare_blocks(&s, P0, &[(snowman, giant)]).unwrap();
    // P0 responds to its own trigger with the tap ability.
    let s = act(&s, GameAction::pass(P1));
    let i = ability_index(&s, snowman, "creature it's blocking");
    assert!(
        activate(
            &s,
            P0,
            snowman,
            i,
            vec![Target::Object(bears)],
            Payment::default()
        )
        .is_err(),
        "not blocking Bears"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            snowman,
            i,
            vec![Target::Object(giant)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(s.object(giant).unwrap().damage, 1);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert!(s.object(snowman).is_some(), "combat damage prevented");
    assert_eq!(s.object(giant).unwrap().damage, 1, "none dealt by combat");
    assert_eq!(s.player(P0).life, 18, "Bears was unblocked");
}

/// Kobold Taskmaster: other Kobold creatures you control get +1/+0.
#[test]
fn kobold_taskmaster_pumps_other_kobolds() {
    let s = Scenario::new()
        .battlefield(P0, &[KOBOLD_TASKMASTER, KHER_KEEP])
        .mana(P0, ManaType::Red, 2)
        .build();
    let keep = bf(&s, P0, &KHER_KEEP);
    let i = ability_index(&s, keep, "Kobolds of Kher Keep");
    let s = resolve_top(&activate(&s, P0, keep, i, vec![], Payment::from_pool()).unwrap());
    let kobold = s
        .battlefield
        .iter()
        .copied()
        .find(|b| {
            s.object(*b)
                .is_some_and(|o| o.card.name == "Kobolds of Kher Keep")
        })
        .unwrap();
    assert_eq!((s.power(kobold), s.toughness(kobold)), (Some(1), Some(1)));
    let master = bf(&s, P0, &KOBOLD_TASKMASTER);
    assert_eq!(s.power(master), Some(1), "not itself");
}

/// Orcish Librarian: look at the top eight, exile four at random, put the
/// rest back on top in any order.
#[test]
fn orcish_librarian_exiles_four_of_the_top_eight() {
    let s = Scenario::new()
        .battlefield(P0, &[ORCISH_LIBRARIAN])
        .library(
            P0,
            &[
                GRIZZLY_BEARS,
                HILL_GIANT,
                FOREST,
                MOUNTAIN,
                ISLAND,
                PLAINS,
                SHOCK,
                SQUIRE,
                FLYING_MEN,
                AURATOG,
            ],
        )
        .mana(P0, ManaType::Red, 1)
        .build();
    let librarian = bf(&s, P0, &ORCISH_LIBRARIAN);
    let i = ability_index(&s, librarian, "Look at the top eight");
    let mut s = resolve_top(&activate(&s, P0, librarian, i, vec![], Payment::from_pool()).unwrap());
    for _ in 0..6 {
        s = match &s.pending {
            Some(Decision::EffectChoice {
                choice: EffectChoice::OrderCards { cards, .. },
                ..
            }) => choose(&s, P0, cards.clone()),
            Some(_) => keep_all(&s),
            None => break,
        };
    }
    assert_eq!(s.exile.len(), 4);
    assert_eq!(s.player(P0).library.len(), 6, "ten minus four");
}

/// Pandemonium: whenever a creature enters, its controller may have it deal
/// damage equal to its power to any target of their choice (either player's
/// creature).
#[test]
fn pandemonium_lets_the_creatures_controller_choose() {
    let s = Scenario::new()
        .battlefield(P0, &[PANDEMONIUM])
        .hand(P1, &[HILL_GIANT])
        .active_player(P1)
        .mana(P1, ManaType::Red, 4)
        .build();
    let s = resolve_top(&cast(&s, P1, &HILL_GIANT, vec![], Payment::from_pool()));
    // The trigger is P0's, but P1 (the creature's controller) chooses.
    let s = choose_targets(&s, P1, vec![Target::Player(P0)]);
    let s = resolve_top(&s);
    let s = option(&s, P1, 1);
    let s = settle(&s);
    assert_eq!(s.player(P0).life, 17, "3 damage from the Giant");
    assert_eq!(s.player(P1).life, 20);
}

/// Pandemonium: the controller may decline.
#[test]
fn pandemonium_is_optional() {
    let s = Scenario::new()
        .battlefield(P0, &[PANDEMONIUM])
        .hand(P0, &[HILL_GIANT])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = resolve_top(&cast(&s, P0, &HILL_GIANT, vec![], Payment::from_pool()));
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    let s = option(&s, P0, 0);
    let s = settle(&s);
    assert_eq!(s.player(P1).life, 20);
}

/// Suq'Ata Lancer: haste and flanking.
#[test]
fn suqata_lancer_flanks() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SUQATA_LANCER])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let lancer = bf(&s, P0, &SUQATA_LANCER);
    let giant = bf(&s, P1, &HILL_GIANT);
    assert!(s.has_keyword(lancer, Keyword::Haste));
    let s = to_declare_blockers(&attack(&s, P0, &[lancer], P1));
    let s = try_declare_blocks(&s, P1, &[(giant, lancer)]).unwrap();
    let s = settle(&s);
    assert_eq!((s.power(giant), s.toughness(giant)), (Some(2), Some(2)));
}

/// Tribal Flames: X damage to any target, X the number of basic land types
/// among lands you control.
#[test]
fn tribal_flames_counts_basic_land_types() {
    let s = Scenario::new()
        .hand(P0, &[TRIBAL_FLAMES])
        .battlefield(P0, &[FOREST, FOREST, MOUNTAIN, ISLAND])
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &TRIBAL_FLAMES,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 17);
}

/// Wildfire Emissary: protection from white; "{1}{R}: +1/+0 until end of
/// turn."
#[test]
fn wildfire_emissary_has_protection_and_pumps() {
    let s = Scenario::new()
        .battlefield(P0, &[WILDFIRE_EMISSARY])
        .mana(P0, ManaType::Red, 2)
        .build();
    let emissary = bf(&s, P0, &WILDFIRE_EMISSARY);
    let i = ability_index(&s, emissary, "+1/+0");
    let s = resolve_top(&activate(&s, P0, emissary, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(
        (s.power(emissary), s.toughness(emissary)),
        (Some(3), Some(4))
    );
    let blocked = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[WILDFIRE_EMISSARY])
        .battlefield(P1, &[SQUIRE])
        .build();
    let e = bf(&blocked, P0, &WILDFIRE_EMISSARY);
    let squire = bf(&blocked, P1, &SQUIRE);
    let s = to_declare_blockers(&attack(&blocked, P0, &[e], P1));
    assert!(
        try_declare_blocks(&s, P1, &[(squire, e)]).is_err(),
        "white can't block it"
    );
}

/// Goblin Snowman: an attacker that regenerated left combat, so Snowman isn't
/// blocking it any more (rule 506.4).
#[test]
fn goblin_snowman_cant_ping_an_attacker_that_left_combat() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GOBLIN_SNOWMAN])
        .battlefield(P1, &[DRUDGE_SKELETONS, SWAMP, MOUNTAIN])
        .hand(P1, &[LIGHTNING_BOLT])
        .build();
    let snowman = bf(&s, P0, &GOBLIN_SNOWMAN);
    let skeletons = bf(&s, P1, &DRUDGE_SKELETONS);
    let swamp = bf(&s, P1, &SWAMP);
    let mountain = bf(&s, P1, &MOUNTAIN);
    let s = to_declare_blockers(&attack(&s, P1, &[skeletons], P0));
    let s = resolve_top(&try_declare_blocks(&s, P0, &[(snowman, skeletons)]).unwrap());
    let i = ability_index(&s, skeletons, "Regenerate");
    let s = activate(&s, P1, skeletons, i, vec![], Payment::tap(&[swamp])).unwrap();
    let s = resolve_top(&s);
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(skeletons)],
        Payment::tap(&[mountain]),
    );
    let s = act(&resolve_top(&s), GameAction::pass(P1));
    assert!(!s.object(skeletons).unwrap().is_attacking());
    let i = ability_index(&s, snowman, "creature it's blocking");
    let target = vec![Target::Object(skeletons)];
    assert!(activate(&s, P0, snowman, i, target, Payment::default()).is_err());
}
