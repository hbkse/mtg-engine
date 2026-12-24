//! Behaviour tests for the blue Final Fantasy Commander (FIC) cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// Nothing left to do on the stack, or a decision.
fn settle(s: &GameState) -> GameState {
    resolve_stack(s)
}

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

fn plus_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn stun_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id)
        .unwrap()
        .counter(&CounterKind::Named("stun".into()))
}

/// A 1/1 of these creature types.
fn member(name: &str, types: &[&str]) -> CardDefinition {
    CardDefinition::creature(OracleId::new(name), name, "{1}", types, 1, 1)
}

/// `player`'s permanents named `name`.
fn all_named(s: &GameState, player: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == player && o.card.name == name)
        .map(|o| o.id)
        .collect()
}

fn triggers_waiting(s: &GameState) -> bool {
    matches!(s.pending, Some(Decision::TriggerTargets { .. }))
}

/// To the combat damage step's first priority, with `attackers` unblocked.
fn hit_with(s: &GameState, attackers: &[ObjectId]) -> GameState {
    let s = attack(&to_declare_attackers(s), P0, attackers, P1);
    advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    })
}

// ----- Blitzball Stadium -------------------------------------------------------

/// "When this artifact enters, support X": a +1/+1 counter on each of up to
/// X target creatures, whoever controls them, X being the spell's.
#[test]
fn blitzball_stadium_supports_up_to_x_creatures() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[BLITZBALL_STADIUM])
        .battlefield(P0, &[BEAR_CUB, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let (cub, bears) = (bf(&s, P0, &BEAR_CUB), bf(&s, P0, &GRIZZLY_BEARS));
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &BLITZBALL_STADIUM,
        vec![],
        2,
        Payment::from_pool(),
    ));
    assert!(triggers_waiting(&s), "{:?}", s.pending);
    // Three are more than X.
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![obj(cub), obj(bears), obj(giant)],
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let both = settle(&choose_targets(&s, P0, vec![obj(cub), obj(giant)]));
    assert_eq!(
        [cub, bears, giant].map(|c| plus_counters(&both, c)),
        [1, 0, 1]
    );
    let one = settle(&choose_targets(&s, P0, vec![obj(bears)]));
    assert_eq!(
        [cub, bears, giant].map(|c| plus_counters(&one, c)),
        [0, 1, 0]
    );
}

/// With X = 0 nothing is supported.
#[test]
fn blitzball_stadium_with_x_zero_supports_nothing() {
    let s = Scenario::new()
        .hand(P0, &[BLITZBALL_STADIUM])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &BLITZBALL_STADIUM,
        vec![],
        0,
        Payment::from_pool(),
    ));
    let cub = bf(&s, P0, &BEAR_CUB);
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![obj(cub)],
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = settle(&choose_targets(&s, P0, vec![]));
    assert_eq!(plus_counters(&s, cub), 0);
}

/// "Go for the Goal!": the creature can't be blocked, and its combat damage
/// to a player draws a card for each kind of counter on it (two kinds,
/// three counters: two cards); it all ends with the turn.
#[test]
fn blitzball_stadium_draws_for_each_kind_of_counter() {
    let s = Scenario::new()
        .battlefield(P0, &[BLITZBALL_STADIUM, BEAR_CUB, FOREST, FOREST, FOREST])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 2)
        .counters(P0, &BEAR_CUB, CounterKind::Named("charge".into()), 1)
        .battlefield(P1, &[HILL_GIANT])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let cub = bf(&s, P0, &BEAR_CUB);
    let giant = bf(&s, P1, &HILL_GIANT);
    let lands = all_named(&s, P0, "Forest");
    let stadium = bf(&s, P0, &BLITZBALL_STADIUM);
    let i = ability_index(&s, stadium, "Go for the Goal!");
    let s = settle(&activate(&s, P0, stadium, i, vec![obj(cub)], Payment::tap(&lands)).unwrap());
    let s = attack(&to_declare_attackers(&s), P0, &[cub], P1);
    let blocking = to_declare_blockers(&s);
    assert!(try_declare_blocks(&blocking, P1, &[(giant, cub)]).is_err());
    let s = advance_until(&blocking, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    });
    assert_eq!(s.player(P1).life, 16);
    let s = settle(&s);
    assert_eq!(s.player(P0).hand.len(), 2);
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    assert!(
        s.abilities_of(cub)
            .iter()
            .all(|a| !matches!(a, Ability::Triggered(_)))
    );
}

/// With no counters on it, no card.
#[test]
fn blitzball_stadium_draws_nothing_without_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[BLITZBALL_STADIUM, BEAR_CUB, FOREST, FOREST, FOREST])
        .unknown_library(P0, 5)
        .build();
    let cub = bf(&s, P0, &BEAR_CUB);
    let lands = all_named(&s, P0, "Forest");
    let stadium = bf(&s, P0, &BLITZBALL_STADIUM);
    let i = ability_index(&s, stadium, "Go for the Goal!");
    let s = settle(&activate(&s, P0, stadium, i, vec![obj(cub)], Payment::tap(&lands)).unwrap());
    let s = settle(&hit_with(&s, &[cub]));
    assert_eq!((s.player(P1).life, s.player(P0).hand.len()), (18, 0));
}

// ----- Blue Mage's Cane --------------------------------------------------------

/// Job select: a Hero that gets +0/+2 and is a Wizard; the Equipment stays
/// without it, and "Spirit of the Whalaqee — Equip {2}" moves it.
#[test]
fn blue_mages_cane_job_select_and_equip() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[BLUE_MAGES_CANE, LIGHTNING_BOLT])
        .battlefield(P0, &[BEAR_CUB])
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &BLUE_MAGES_CANE,
        vec![],
        Payment::from_pool(),
    ));
    let hero = all_named(&s, P0, "Hero Token")[0];
    assert_eq!(pt(&s, hero), (1, 3));
    let types = s.characteristics(hero).unwrap();
    assert!(types.has_subtype("Wizard") && types.has_subtype("Hero"));
    let s = settle(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![obj(hero)],
        Payment::from_pool(),
    ));
    assert!(s.object(hero).is_none());
    let cane = bf(&s, P0, &BLUE_MAGES_CANE);
    let cub = bf(&s, P0, &BEAR_CUB);
    let i = ability_index(&s, cane, "Equip");
    let s = settle(&activate(&s, P0, cane, i, vec![obj(cub)], Payment::from_pool()).unwrap());
    assert_eq!(pt(&s, cub), (2, 4));
}

/// P0's equipped Bear Cub attacks with these cards in the graveyards.
fn cane_attacks(theirs: &[OracleId], mana: u32) -> GameState {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &BLUE_MAGES_CANE, P0, &BEAR_CUB)
        .graveyard(P0, &[SHOCK])
        .graveyard(P1, theirs)
        .mana(P0, ManaType::Colorless, mana)
        .unknown_library(P0, 5)
        .build();
    let cub = bf(&s, P0, &BEAR_CUB);
    attack(&s, P0, &[cub], P1)
}

fn offered_copy(s: &GameState) -> ObjectId {
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::CastIfAble { card, .. },
            ..
        }) => *card,
        other => panic!("no copy offered: {other:?}"),
    }
}

fn offered() -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Offered),
        ..Payment::from_pool()
    }
}

/// "Exile up to one target instant or sorcery card from defending player's
/// graveyard. If you do, copy it. You may cast the copy by paying {3}
/// rather than paying its mana cost."
#[test]
fn blue_mages_cane_casts_a_copy_for_three() {
    let s = cane_attacks(&[DIVINATION, BEAR_CUB], 3);
    let divination = s.find_in_graveyard(P1, &DIVINATION).unwrap();
    // Not a creature card, nor a card in its controller's graveyard.
    for wrong in [
        s.find_in_graveyard(P1, &BEAR_CUB).unwrap(),
        s.find_in_graveyard(P0, &SHOCK).unwrap(),
    ] {
        assert!(
            apply(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![obj(wrong)],
                },
                &ApplyFlags::NONE
            )
            .is_err()
        );
    }
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(divination)]));
    let copy = offered_copy(&s);
    exiled(&s, &DIVINATION);
    // {3} is the only way to pay: not its mana cost.
    assert!(cast_from(&s, P0, copy, vec![], Payment::from_pool()).is_err());
    let cast_it = settle(&cast_from(&s, P0, copy, vec![], offered()).unwrap());
    assert_eq!(cast_it.player(P0).hand.len(), 2);
    assert_eq!(cast_it.exile.len(), 1, "the card itself stays exiled");
    // Declined, the copy is gone.
    let declined = settle(&option(&s, P0, 0));
    assert!(declined.object(copy).is_none());
    assert_eq!(declined.player(P0).hand.len(), 0);
    assert_eq!(declined.exile.len(), 1);
}

/// "Up to one": with no target nothing is exiled or copied. Rulings: X is 0
/// in a copy cast this way.
#[test]
fn blue_mages_cane_no_target_and_x_is_zero() {
    let s = cane_attacks(&[BLAZE], 9);
    let blaze = s.find_in_graveyard(P1, &BLAZE).unwrap();
    let none = settle(&choose_targets(&s, P0, vec![]));
    assert!(none.pending.is_none() && none.exile.is_empty());
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(blaze)]));
    let copy = offered_copy(&s);
    let with_x = |x| {
        apply(
            &s,
            GameAction::cast(P0, copy)
                .targets(vec![Target::Player(P1)])
                .x(x)
                .payment(offered())
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(with_x(1).is_err());
    assert_eq!(settle(&with_x(0).unwrap()).player(P1).life, 20);
}

// ----- Hermes, Overseer of Elpis ------------------------------------------------

/// "Whenever you cast a noncreature spell, create a 1/1 blue Bird creature
/// token with flying and vigilance", before the spell resolves; not for a
/// creature spell.
#[test]
fn hermes_makes_birds_for_noncreature_spells() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[SHOCK, BEAR_CUB])
        .battlefield(P0, &[HERMES_OVERSEER_OF_ELPIS])
        .build();
    let cub = settle(&cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()));
    assert!(all_named(&cub, P0, "Bird Token").is_empty());
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 20, "Shock is still on the stack");
    let bird = all_named(&s, P0, "Bird Token")[0];
    assert_eq!(pt(&s, bird), (1, 1));
    assert!(s.has_keyword(bird, Keyword::Flying) && s.has_keyword(bird, Keyword::Vigilance));
}

/// "Whenever you attack with one or more Birds, scry 2": once for two
/// Birds, not for other creatures.
#[test]
fn hermes_scries_once_when_birds_attack() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[HERMES_OVERSEER_OF_ELPIS, BEAR_CUB])
        .permanent(P0, member("A Bird", &["Bird"]))
        .permanent(P0, member("Another Bird", &["Bird"]))
        .unknown_library(P0, 5)
        .build();
    let birds = [
        all_named(&s, P0, "A Bird")[0],
        all_named(&s, P0, "Another Bird")[0],
    ];
    let cub = bf(&s, P0, &BEAR_CUB);
    assert!(attack(&s, P0, &[cub], P1).stack.is_empty());
    let s = attack(&s, P0, &birds, P1);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert!(matches!(
        &s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ));
    assert!(keep_all(&s).stack.is_empty());
}

// ----- Hraesvelgr of the First Brood --------------------------------------------

/// "When Hraesvelgr enters and whenever you cast a noncreature spell,
/// target creature gets +1/+0 until end of turn and can't be blocked this
/// turn."
#[test]
fn hraesvelgr_pumps_on_entering_and_on_noncreature_spells() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[HRAESVELGR_OF_THE_FIRST_BROOD, SHOCK, GRIZZLY_BEARS])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[HILL_GIANT])
        .unknown_library(P1, 3)
        .build();
    let cub = bf(&s, P0, &BEAR_CUB);
    let giant = bf(&s, P1, &HILL_GIANT);
    // Its own casting is a creature spell: only the entering triggers.
    let s = cast(
        &s,
        P0,
        &HRAESVELGR_OF_THE_FIRST_BROOD,
        vec![],
        Payment::from_pool(),
    );
    assert!(s.pending.is_none() && s.stack.len() == 1);
    let s = resolve_top(&s);
    assert!(triggers_waiting(&s));
    let s = settle(&choose_targets(&s, P0, vec![obj(cub)]));
    assert_eq!(pt(&s, cub), (3, 2));
    let bears = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    assert!(bears.pending.is_none());
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(cub)]));
    assert_eq!((pt(&s, cub), s.player(P1).life), ((4, 2), 20));
    let s = settle(&s);
    let s = attack(&to_declare_attackers(&s), P0, &[cub], P1);
    let s = to_declare_blockers(&s);
    assert!(try_declare_blocks(&s, P1, &[(giant, cub)]).is_err());
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    assert_eq!(pt(&s, cub), (2, 2));
}

/// Flying, vigilance, ward {2}.
#[test]
fn hraesvelgr_has_flying_vigilance_and_ward() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[HRAESVELGR_OF_THE_FIRST_BROOD])
        .hand(P1, &[UNSUMMON])
        .mana(P1, ManaType::Blue, 3)
        .build();
    let dragon = bf(&s, P0, &HRAESVELGR_OF_THE_FIRST_BROOD);
    assert!(s.has_keyword(dragon, Keyword::Flying) && s.has_keyword(dragon, Keyword::Vigilance));
    let s = resolve_top(&cast(
        &s,
        P1,
        &UNSUMMON,
        vec![obj(dragon)],
        Payment::from_pool(),
    ));
    let countered = settle(&pay(&s, P1, None));
    assert!(countered.object(dragon).is_some());
    let paid = settle(&pay(&s, P1, Some(Payment::from_pool())));
    assert!(paid.object(dragon).is_none());
}

// ----- Lulu, Stern Guardian -----------------------------------------------------

/// "Whenever an opponent attacks you, choose target creature attacking you.
/// Put a stun counter on that creature": once for two attackers, and only
/// an attacker can be chosen.
#[test]
fn lulu_stuns_one_creature_attacking_you() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[LULU_STERN_GUARDIAN])
        .battlefield(P1, &[BEAR_CUB, HILL_GIANT, GRIZZLY_BEARS])
        .build();
    let [cub, giant, bears] = [BEAR_CUB, HILL_GIANT, GRIZZLY_BEARS].map(|c| bf(&s, P1, &c));
    let s = attack(&s, P1, &[cub, giant], P0);
    assert!(triggers_waiting(&s));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![obj(bears)],
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = settle(&choose_targets(&s, P0, vec![obj(giant)]));
    assert!(s.pending.is_none());
    assert_eq!([cub, giant].map(|c| stun_counters(&s, c)), [0, 1]);
}

/// Ruling: "only cares about creatures attacking you, not planeswalkers you
/// control". And your own attacks don't trigger it.
#[test]
fn lulu_ignores_attacks_on_your_planeswalker_and_your_own() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[LULU_STERN_GUARDIAN])
        .permanent(P0, test_jace())
        .battlefield(P1, &[BEAR_CUB, HILL_GIANT])
        .build();
    let jace = s
        .permanents()
        .find(|o| o.card.types.contains(&CardType::Planeswalker))
        .unwrap()
        .id;
    let [cub, giant] = [BEAR_CUB, HILL_GIANT].map(|c| bf(&s, P1, &c));
    let at_jace = |attacker| AttackDeclaration {
        attacker,
        target: AttackTarget::Planeswalker(jace),
    };
    let only_jace = act(
        &s,
        GameAction::declare_attackers(P1, vec![at_jace(cub), at_jace(giant)]).build(),
    );
    assert!(only_jace.pending.is_none() && only_jace.stack.is_empty());
    // One at each: only the one attacking the player can be chosen.
    let split = act(
        &s,
        GameAction::declare_attackers(
            P1,
            vec![
                at_jace(cub),
                AttackDeclaration {
                    attacker: giant,
                    target: AttackTarget::Player(P0),
                },
            ],
        )
        .build(),
    );
    assert!(
        apply(
            &split,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![obj(cub)],
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let split = settle(&choose_targets(&split, P0, vec![obj(giant)]));
    assert_eq!(stun_counters(&split, giant), 1);

    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[LULU_STERN_GUARDIAN])
        .build();
    let s = attack(&s, P0, &[bf(&s, P0, &LULU_STERN_GUARDIAN)], P1);
    assert!(s.pending.is_none() && s.stack.is_empty());
}

/// "{3}{U}: Proliferate."
#[test]
fn lulu_proliferates() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[LULU_STERN_GUARDIAN, BEAR_CUB])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
        .battlefield(P1, &[HILL_GIANT])
        .counters(P1, &HILL_GIANT, CounterKind::Named("stun".into()), 1)
        .build();
    let (cub, giant) = (bf(&s, P0, &BEAR_CUB), bf(&s, P1, &HILL_GIANT));
    let s = resolve_top(&use_ability(&s, P0, &LULU_STERN_GUARDIAN, "Proliferate", vec![]).unwrap());
    let both = choose_targets(&s, P0, vec![obj(cub), obj(giant)]);
    assert_eq!(
        (plus_counters(&both, cub), stun_counters(&both, giant)),
        (2, 2)
    );
    let none = choose_targets(&s, P0, vec![]);
    assert_eq!(
        (plus_counters(&none, cub), stun_counters(&none, giant)),
        (1, 1)
    );
}

// ----- O'aka, Traveling Merchant -------------------------------------------------

/// "{T}, Remove a counter from a nonland permanent you control: Draw a
/// card." Any kind, but not from a land or an opponent's permanent.
#[test]
fn oaka_trades_a_counter_for_a_card() {
    let charge = || CounterKind::Named("charge".into());
    let s = Scenario::new()
        .battlefield(P0, &[OAKA_TRAVELING_MERCHANT, BLITZBALL_STADIUM, FOREST])
        .counters(P0, &BLITZBALL_STADIUM, charge(), 2)
        .counters(P0, &FOREST, charge(), 1)
        .battlefield(P1, &[HILL_GIANT])
        .counters(P1, &HILL_GIANT, charge(), 1)
        .unknown_library(P0, 3)
        .build();
    let oaka = bf(&s, P0, &OAKA_TRAVELING_MERCHANT);
    let i = ability_index(&s, oaka, "Draw a card");
    let from = |id| Payment {
        additional: vec![AdditionalCost::RemoveCountersOfKind(vec![(
            id,
            charge(),
            1,
        )])],
        ..Payment::from_pool()
    };
    let (forest, giant) = (bf(&s, P0, &FOREST), bf(&s, P1, &HILL_GIANT));
    let stadium = bf(&s, P0, &BLITZBALL_STADIUM);
    for wrong in [forest, giant] {
        assert!(activate(&s, P0, oaka, i, vec![], from(wrong)).is_err());
    }
    let s = activate(&s, P0, oaka, i, vec![], from(stadium)).unwrap();
    assert_eq!(s.object(stadium).unwrap().counter(&charge()), 1);
    let s = settle(&s);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert!(s.object(oaka).unwrap().tapped);
}

// ----- Observed Stasis ------------------------------------------------------------

/// Cast during combat: the enchanted attacker is removed from combat and
/// stays tapped (ruling), so it counts among its controller's tapped
/// creatures; it loses its abilities and can't attack or block.
#[test]
fn observed_stasis_removes_an_attacker_and_draws_for_tapped_creatures() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P1, &[WIND_DRAKE, HILL_GIANT])
        .battlefield_tapped(P1, &[GRIZZLY_BEARS, FOREST])
        .battlefield_tapped(P0, &[BEAR_CUB])
        .hand(P0, &[OBSERVED_STASIS])
        .mana(P0, ManaType::Blue, 4)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let (drake, mine) = (bf(&s, P1, &WIND_DRAKE), bf(&s, P0, &BEAR_CUB));
    let s = act(&attack(&s, P1, &[drake], P0), GameAction::pass(P1));
    // "Enchant creature an opponent controls".
    assert!(
        try_cast(
            &s,
            P0,
            &OBSERVED_STASIS,
            vec![obj(mine)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = settle(&cast(
        &s,
        P0,
        &OBSERVED_STASIS,
        vec![obj(drake)],
        Payment::from_pool(),
    ));
    // The Drake and the Bears: not the untapped Giant, the Forest or P0's Cub.
    assert_eq!(s.player(P0).hand.len(), 2);
    assert!(s.object(drake).unwrap().tapped);
    assert!(!s.has_keyword(drake, Keyword::Flying));
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert_eq!(s.player(P0).life, 20);
}

/// "Enchanted creature ... can't attack or block."
#[test]
fn observed_stasis_stops_attacking_and_blocking() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS])
        .attached(P0, &OBSERVED_STASIS, P1, &HILL_GIANT)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let cub = bf(&s, P0, &BEAR_CUB);
    let (giant, bears) = (bf(&s, P1, &HILL_GIANT), bf(&s, P1, &GRIZZLY_BEARS));
    let blocks = to_declare_blockers(&attack(&to_declare_attackers(&s), P0, &[cub], P1));
    assert!(try_declare_blocks(&blocks, P1, &[(giant, cub)]).is_err());
    assert!(try_declare_blocks(&blocks, P1, &[(bears, cub)]).is_ok());
    let theirs = advance_until(&blocks, |s| {
        s.turn.active_player == P1 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    assert!(try_declare_attack(&theirs, P1, &[giant], P0).is_err());
    assert!(try_declare_attack(&theirs, P1, &[bears], P0).is_ok());
}

/// Rule 608.2h: if the enchanted creature is gone as the trigger resolves,
/// its last controller's tapped creatures still count.
#[test]
fn observed_stasis_draws_after_the_creature_is_gone() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT])
        .battlefield_tapped(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[OBSERVED_STASIS, LIGHTNING_BOLT])
        .mana(P0, ManaType::Blue, 4)
        .mana(P0, ManaType::Red, 1)
        .unknown_library(P0, 5)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = resolve_top(&cast(
        &s,
        P0,
        &OBSERVED_STASIS,
        vec![obj(giant)],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![obj(giant)],
        Payment::from_pool(),
    ));
    assert!(s.object(giant).is_none());
    assert_eq!(settle(&s).player(P0).hand.len(), 1);
}

// ----- Rikku, Resourceful Guardian ------------------------------------------------

/// "Steal": a counter of a kind its controller chooses moves from the
/// opponent's creature to yours, and that counter put on your creature
/// makes it unblockable by your opponents' creatures this turn.
#[test]
fn rikku_steals_a_counter_and_the_creature_cant_be_blocked() {
    let shield = || CounterKind::Named("charge".into());
    let s = Scenario::new()
        .battlefield(P0, &[RIKKU_RESOURCEFUL_GUARDIAN, BEAR_CUB, FOREST])
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS])
        .counters(P1, &HILL_GIANT, CounterKind::PlusOnePlusOne, 2)
        .counters(P1, &HILL_GIANT, shield(), 1)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let rikku = bf(&s, P0, &RIKKU_RESOURCEFUL_GUARDIAN);
    let (cub, forest) = (bf(&s, P0, &BEAR_CUB), bf(&s, P0, &FOREST));
    let (giant, bears) = (bf(&s, P1, &HILL_GIANT), bf(&s, P1, &GRIZZLY_BEARS));
    let i = ability_index(&s, rikku, "Steal");
    let steal = |a, b| {
        activate(
            &s,
            P0,
            rikku,
            i,
            vec![obj(a), obj(b)],
            Payment::tap(&[forest]),
        )
    };
    assert!(steal(cub, giant).is_err());
    let s = resolve_top(&steal(giant, cub).unwrap());
    let Some(Decision::EffectChoice {
        player: P0,
        choice: EffectChoice::CounterKind { options, .. },
        ..
    }) = &s.pending
    else {
        panic!("{:?}", s.pending)
    };
    let plus = options
        .iter()
        .position(|k| *k == CounterKind::PlusOnePlusOne)
        .unwrap();
    assert_eq!(options.len(), 2);
    let s = option(&s, P0, plus);
    assert_eq!((plus_counters(&s, giant), plus_counters(&s, cub)), (1, 1));
    // One trigger, for the Cub (the Giant only lost one).
    assert_eq!(s.stack.len(), 1);
    let s = settle(&s);
    let s = to_declare_blockers(&attack(&to_declare_attackers(&s), P0, &[cub], P1));
    for blocker in [giant, bears] {
        assert!(try_declare_blocks(&s, P1, &[(blocker, cub)]).is_err());
    }
}

/// "Activate only as a sorcery."
#[test]
fn rikku_steals_only_as_a_sorcery() {
    let s = Scenario::new()
        .step(Step::BeginningOfCombat)
        .battlefield(P0, &[RIKKU_RESOURCEFUL_GUARDIAN])
        .battlefield(P1, &[HILL_GIANT])
        .counters(P1, &HILL_GIANT, CounterKind::PlusOnePlusOne, 1)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let targets = vec![
        obj(bf(&s, P1, &HILL_GIANT)),
        obj(bf(&s, P0, &RIKKU_RESOURCEFUL_GUARDIAN)),
    ];
    assert!(use_ability(&s, P0, &RIKKU_RESOURCEFUL_GUARDIAN, "Steal", targets).is_err());
}

/// "Can't be blocked by creatures your opponents control": an opponent's
/// creature you put a counter on can still be blocked by your creatures.
/// A counter an opponent puts on a creature doesn't count, and several
/// counters at once trigger it once.
#[test]
fn rikku_only_stops_your_opponents_creatures_from_blocking() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[RIKKU_RESOURCEFUL_GUARDIAN, BEAR_CUB])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[BURST_OF_STRENGTH])
        .hand(P1, &[BURST_OF_STRENGTH])
        .mana(P0, ManaType::Green, 1)
        .mana(P1, ManaType::Green, 1)
        .unknown_library(P1, 5)
        .build();
    let (cub, giant) = (bf(&s, P0, &BEAR_CUB), bf(&s, P1, &HILL_GIANT));
    let theirs = resolve_top(&cast(
        &s,
        P1,
        &BURST_OF_STRENGTH,
        vec![obj(giant)],
        Payment::from_pool(),
    ));
    assert_eq!(plus_counters(&theirs, giant), 1);
    assert!(theirs.stack.is_empty(), "an opponent put it there");
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&cast(
        &s,
        P0,
        &BURST_OF_STRENGTH,
        vec![obj(giant)],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 1);
    let s = settle(&s);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = to_declare_blockers(&attack(&s, P1, &[giant], P0));
    assert!(try_declare_blocks(&s, P0, &[(cub, giant)]).is_ok());
}

/// Counters a creature enters with are put on it by its controller (rules
/// 122.6, 122.6a).
#[test]
fn rikku_sees_counters_your_creatures_enter_with() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[RIKKU_RESOURCEFUL_GUARDIAN, VEDALKEN_ORRERY])
        .hand(P0, &[FERAL_HYDRA])
        .hand(P1, &[FERAL_HYDRA]);
    let s = plenty(plenty(s, P0), P1).build();
    let hydra = |s: &GameState, p| {
        let card = s.find_in_hand(p, &FERAL_HYDRA).unwrap();
        let cast = GameAction::cast(p, card)
            .x(2)
            .payment(Payment::from_pool())
            .build();
        let s = resolve_top(&act(s, cast));
        assert_eq!(plus_counters(&s, bf(&s, p, &FERAL_HYDRA)), 2);
        s.stack.len()
    };
    assert_eq!(hydra(&s, P1), 0);
    assert_eq!(hydra(&act(&s, GameAction::pass(P1)), P0), 1);
}

/// "Your opponents" are still yours once Rikku is gone.
#[test]
fn rikku_gone_the_creature_still_cant_be_blocked() {
    let s = Scenario::new()
        .battlefield(P0, &[RIKKU_RESOURCEFUL_GUARDIAN, BEAR_CUB])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[BURST_OF_STRENGTH, LIGHTNING_BOLT]);
    let s = plenty(s, P0).build();
    let (cub, giant) = (bf(&s, P0, &BEAR_CUB), bf(&s, P1, &HILL_GIANT));
    let burst = cast(
        &s,
        P0,
        &BURST_OF_STRENGTH,
        vec![obj(cub)],
        Payment::from_pool(),
    );
    let s = resolve_top(&burst);
    assert_eq!(s.stack.len(), 1);
    let rikku = bf(&s, P0, &RIKKU_RESOURCEFUL_GUARDIAN);
    let bolt = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![obj(rikku)],
        Payment::from_pool(),
    );
    let s = settle(&bolt);
    assert!(s.object(rikku).is_none());
    let s = to_declare_blockers(&attack(&to_declare_attackers(&s), P0, &[cub], P1));
    assert!(try_declare_blocks(&s, P1, &[(giant, cub)]).is_err());
}

// ----- Summon: Valefor --------------------------------------------------------------

/// Chapter I: the opponent chooses among their creatures with the greatest
/// mana value, and only they are returned; your creatures stay.
#[test]
fn summon_valefor_returns_the_greatest_mana_value_the_opponent_chooses() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[SUMMON_VALEFOR])
        .battlefield(P0, &[SERRA_ANGEL])
        .battlefield(P1, &[HILL_GIANT, GIANT_SPIDER, BEAR_CUB])
        .build();
    let [giant, spider, cub] = [HILL_GIANT, GIANT_SPIDER, BEAR_CUB].map(|c| bf(&s, P1, &c));
    let s = resolve_top(&cast(&s, P0, &SUMMON_VALEFOR, vec![], Payment::from_pool()));
    let valefor = bf(&s, P0, &SUMMON_VALEFOR);
    assert_eq!(pt(&s, valefor), (5, 4));
    assert!(s.has_keyword(valefor, Keyword::Flying));
    let s = resolve_top(&s);
    let choose_it = |id| {
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P1,
                objects: vec![id],
            },
            &ApplyFlags::NONE,
        )
    };
    // Hill Giant and Giant Spider tie at 4; Bear Cub is 2.
    assert!(choose_it(cub).is_err());
    let s = settle(&choose_it(spider).unwrap());
    assert!(s.find_in_hand(P1, &GIANT_SPIDER).is_some());
    assert!(s.object(giant).is_some() && s.object(cub).is_some());
    bf(&s, P0, &SERRA_ANGEL);
}

/// Chapters II, III and IV: "Tap up to one target creature and put a stun
/// counter on it"; the Saga is sacrificed after IV, not before.
#[test]
fn summon_valefor_stuns_then_is_sacrificed_after_iv() {
    let s = Scenario::new()
        .turn(3)
        .step(Step::Upkeep)
        .battlefield(P0, &[SUMMON_VALEFOR])
        .battlefield(P1, &[HILL_GIANT])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let valefor = bf(&s, P0, &SUMMON_VALEFOR);
    let s = advance_until(&s, triggers_waiting);
    let s = settle(&choose_targets(&s, P0, vec![obj(giant)]));
    assert!(s.object(giant).unwrap().tapped);
    assert_eq!(stun_counters(&s, giant), 1);
    // Chapter III with no target.
    let s = advance_until(&s, triggers_waiting);
    let s = settle(&choose_targets(&s, P0, vec![]));
    assert!(s.object(valefor).is_some());
    // Chapter IV.
    let s = advance_until(&s, triggers_waiting);
    let s = settle(&choose_targets(&s, P0, vec![obj(giant)]));
    assert!(s.object(valefor).is_none());
    assert!(s.find_in_graveyard(P0, &SUMMON_VALEFOR).is_some());
}

// ----- The Destined Thief --------------------------------------------------------------

/// "The Destined Thief can't be blocked" and "{U}, {T}: Another target
/// creature you control can't be blocked this turn."
#[test]
fn the_destined_thief_and_another_creature_cant_be_blocked() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_DESTINED_THIEF, BEAR_CUB, ISLAND])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let (thief, cub) = (bf(&s, P0, &THE_DESTINED_THIEF), bf(&s, P0, &BEAR_CUB));
    let giant = bf(&s, P1, &HILL_GIANT);
    let own = to_declare_blockers(&attack(&to_declare_attackers(&s), P0, &[thief, cub], P1));
    assert!(try_declare_blocks(&own, P1, &[(giant, thief)]).is_err());
    assert!(try_declare_blocks(&own, P1, &[(giant, cub)]).is_ok());
    let i = ability_index(&s, thief, "Another target creature");
    let island = bf(&s, P0, &ISLAND);
    let on = |t| activate(&s, P0, thief, i, vec![obj(t)], Payment::tap(&[island]));
    assert!(on(thief).is_err() && on(giant).is_err());
    let s = settle(&on(cub).unwrap());
    let s = to_declare_blockers(&attack(&to_declare_attackers(&s), P0, &[cub], P1));
    assert!(try_declare_blocks(&s, P1, &[(giant, cub)]).is_err());
}

/// "Whenever one or more creatures you control deal combat damage to one or
/// more players, draw a card, then discard a card": once for two creatures.
#[test]
fn the_destined_thief_loots_without_a_full_party() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_DESTINED_THIEF, BEAR_CUB])
        // A Cleric Wizard fills only one slot: a party of three at most.
        .permanent(P0, member("Mage", &["Cleric", "Wizard"]))
        .permanent(P0, member("Fighter", &["Warrior"]))
        .library(P0, &[FOREST, ISLAND, MOUNTAIN, SWAMP])
        .hand(P0, &[SHOCK])
        .build();
    let (thief, cub) = (bf(&s, P0, &THE_DESTINED_THIEF), bf(&s, P0, &BEAR_CUB));
    let s = hit_with(&s, &[thief, cub]);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 2);
    let shock = s.find_in_hand(P0, &SHOCK).unwrap();
    let s = choose(&s, P0, vec![shock]);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert!(s.find_in_graveyard(P0, &SHOCK).is_some());
    assert!(s.stack.is_empty() && s.pending.is_none());
}

/// "If you have a full party, instead draw three cards": no discard. The
/// Cleric Wizard counts as the Cleric beside a Wizard.
#[test]
fn the_destined_thief_draws_three_with_a_full_party() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_DESTINED_THIEF])
        .permanent(P0, member("Mage", &["Cleric", "Wizard"]))
        .permanent(P0, member("Fighter", &["Warrior"]))
        .permanent(P0, member("Scholar", &["Wizard"]))
        .library(P0, &[FOREST, ISLAND, MOUNTAIN, SWAMP])
        .build();
    let thief = bf(&s, P0, &THE_DESTINED_THIEF);
    let s = settle(&hit_with(&s, &[thief]));
    assert!(s.pending.is_none());
    assert_eq!(s.player(P0).hand.len(), 3);
    assert!(s.player(P0).graveyard.is_empty());
}

// ----- Flash Photography -------------------------------------------------------

/// "You may cast this spell as though it had flash if it targets a permanent
/// you control": on the opponent's turn only your own permanents, on yours
/// any; the token is a copy of it.
#[test]
fn flash_photography_has_flash_only_for_your_own_permanent() {
    let theirs = plenty(Scenario::new(), P0)
        .active_player(P1)
        .hand(P0, &[FLASH_PHOTOGRAPHY])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let theirs = act(&theirs, GameAction::pass(P1));
    let (cub, giant) = (bf(&theirs, P0, &BEAR_CUB), bf(&theirs, P1, &HILL_GIANT));
    assert!(
        try_cast(
            &theirs,
            P0,
            &FLASH_PHOTOGRAPHY,
            vec![obj(giant)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(
        &try_cast(
            &theirs,
            P0,
            &FLASH_PHOTOGRAPHY,
            vec![obj(cub)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(all_named(&s, P0, "Bear Cub").len(), 2);

    let yours = plenty(Scenario::new(), P0)
        .hand(P0, &[FLASH_PHOTOGRAPHY])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let giant = bf(&yours, P1, &HILL_GIANT);
    let s = resolve_top(
        &try_cast(
            &yours,
            P0,
            &FLASH_PHOTOGRAPHY,
            vec![obj(giant)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(all_named(&s, P0, "Hill Giant").len(), 1);
}

/// With flashback {4}{U}{U}, too; then it's exiled.
#[test]
fn flash_photography_flashes_back_with_the_same_condition() {
    let s = plenty(Scenario::new(), P0)
        .active_player(P1)
        .graveyard(P0, &[FLASH_PHOTOGRAPHY])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let s = act(&s, GameAction::pass(P1));
    let card = s.find_in_graveyard(P0, &FLASH_PHOTOGRAPHY).unwrap();
    let flashback = |target| {
        let payment = Payment {
            alternative: Some(AlternativeCost::Flashback),
            ..Payment::from_pool()
        };
        cast_from(&s, P0, card, vec![obj(target)], payment)
    };
    assert!(flashback(bf(&s, P1, &HILL_GIANT)).is_err());
    let s = resolve_top(&flashback(bf(&s, P0, &BEAR_CUB)).unwrap());
    assert_eq!(all_named(&s, P0, "Bear Cub").len(), 2);
    assert!(s.find_in_graveyard(P0, &FLASH_PHOTOGRAPHY).is_none());
}

// ----- Alphinaud Leveilleur -----------------------------------------------------

/// Vigilance; "Whenever you cast your second spell each turn, draw a card."
/// Ruling: cast first himself, the next spell is the second.
#[test]
fn alphinaud_draws_on_the_second_spell_only() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[ALPHINAUD_LEVEILLEUR, MIND_STONE, MIND_STONE])
        .library(P0, &[ISLAND, ISLAND, ISLAND])
        .build();
    let s = play(&s, P0, &ALPHINAUD_LEVEILLEUR, vec![]);
    // Partner with Alisaie Leveilleur: declined.
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P0)]));
    let s = option(&s, P0, 0);
    assert!(s.has_keyword(bf(&s, P0, &ALPHINAUD_LEVEILLEUR), Keyword::Vigilance));
    assert_eq!(s.player(P0).library.len(), 3, "the first spell");
    let s = settle(&play(&s, P0, &MIND_STONE, vec![]));
    assert_eq!(s.player(P0).library.len(), 2, "the second");
    let s = settle(&play(&s, P0, &MIND_STONE, vec![]));
    assert_eq!(s.player(P0).library.len(), 2, "the third");
}
