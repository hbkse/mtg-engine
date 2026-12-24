//! Forgotten Realms Commander (AFC): white cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// The game's next dice, with `sides` sides, come up `naturals`.
fn rigged(s: &GameState, sides: u64, naturals: &[u64]) -> GameState {
    let seed = (0..200_000u64)
        .find(|seed| {
            let mut r = mtg_engine::rng::Rng::new(*seed);
            naturals.iter().all(|n| r.below(sides) + 1 == *n)
        })
        .expect("a seed");
    let mut s = s.clone();
    s.rng = mtg_engine::rng::Rng::new(seed);
    s
}

fn at_attack() -> Scenario {
    plenty(Scenario::new().step(Step::DeclareAttackers), P0)
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
}

/// Resolves the stack, choosing Lost Mine of Phandelver for a dungeon and
/// keeping a scry's cards.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    loop {
        s = match &s.pending {
            None if s.stack.is_empty() => return s,
            None => resolve_top(&s),
            Some(Decision::EffectChoice {
                choice: EffectChoice::ChooseDungeon { options, .. },
                ..
            }) => {
                let i = options
                    .iter()
                    .position(|d| *d == mtg_engine::mechanics::dungeon::LOST_MINE_OF_PHANDELVER)
                    .unwrap();
                option(&s, P0, i)
            }
            Some(Decision::EffectChoice {
                choice: EffectChoice::Scry { .. },
                ..
            }) => keep_all(&s),
            Some(_) => return s,
        };
    }
}

fn room(s: &GameState) -> Option<u32> {
    queries::dungeon_view(s, P0).map(|v| v.room)
}

// ----- Fey Steed

/// The attack trigger targets another attacking creature of yours, only.
#[test]
fn fey_steed_makes_another_attacker_indestructible() {
    let s = at_attack()
        .battlefield(P0, &[FEY_STEED, GRIZZLY_BEARS, HILL_GIANT])
        .build();
    let [steed, bears, giant] = [&FEY_STEED, &GRIZZLY_BEARS, &HILL_GIANT].map(|c| bf(&s, P0, c));
    let s = attack(&s, P0, &[steed, bears], P1);
    for wrong in [steed, giant] {
        let action = GameAction::ChooseTargets {
            player: P0,
            targets: vec![Target::Object(wrong)],
        };
        assert!(apply(&s, action, &ApplyFlags::NONE).is_err());
    }
    let s = match s.pending {
        Some(Decision::TriggerTargets { .. }) => {
            choose_targets(&s, P0, vec![Target::Object(bears)])
        }
        _ => s,
    };
    let s = resolve_top(&s);
    assert!(s.has_keyword(bears, Keyword::Indestructible));
    assert!(!s.has_keyword(steed, Keyword::Indestructible));
    // Attacking alone, it has nothing to target.
    let alone = at_attack()
        .battlefield(P0, &[FEY_STEED, GRIZZLY_BEARS])
        .build();
    let steed = bf(&alone, P0, &FEY_STEED);
    let alone = attack(&alone, P0, &[steed], P1);
    assert!(
        alone.stack.is_empty() && !matches!(alone.pending, Some(Decision::TriggerTargets { .. }))
    );
}

/// "Creature or planeswalker you control", "an opponent controls", "may".
#[test]
fn fey_steed_draws_when_an_opponent_targets_your_creature_or_planeswalker() {
    let s = plenty(plenty(Scenario::new().active_player(P1), P1), P0)
        .battlefield(P0, &[FEY_STEED])
        .permanent(P0, test_jace())
        .battlefield(P0, &[SOL_RING])
        .hand(P1, &[LIGHTNING_BOLT, DISENCHANT])
        .hand(P0, &[LIGHTNING_BOLT])
        .library(P0, &[ISLAND, ISLAND])
        .build();
    let steed = bf(&s, P0, &FEY_STEED);
    let jace = s
        .permanents()
        .find(|o| o.card.types.contains(&CardType::Planeswalker))
        .unwrap()
        .id;
    let ring = bf(&s, P0, &SOL_RING);
    for target in [steed, jace] {
        let on_stack = cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Object(target)],
            Payment::from_pool(),
        );
        assert_eq!(on_stack.stack.len(), 2);
        let asked = resolve_top(&on_stack);
        assert!(option(&asked, P0, 1).find_in_hand(P0, &ISLAND).is_some());
        assert!(option(&asked, P0, 0).find_in_hand(P0, &ISLAND).is_none());
    }
    let artifact = cast(
        &s,
        P1,
        &DISENCHANT,
        vec![Target::Object(ring)],
        Payment::from_pool(),
    );
    assert_eq!(
        artifact.stack.len(),
        1,
        "neither a creature nor a planeswalker"
    );
    let own = act(&s, GameAction::pass(P1));
    let own = cast(
        &own,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(steed)],
        Payment::from_pool(),
    );
    assert_eq!(own.stack.len(), 1, "your own spell");
}

// ----- Holy Avenger

/// Double strike: it triggers for each of the two times, and the Aura goes
/// on the creature that dealt the damage; one that can't enchant it stays
/// in hand (303.4i).
#[test]
fn holy_avenger_puts_auras_onto_the_creature() {
    let s = at_attack()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &HOLY_AVENGER, P0, &GRIZZLY_BEARS)
        .hand(P0, &[HOLY_STRENGTH, WILD_GROWTH, ISLAND])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let strength = s.find_in_hand(P0, &HOLY_STRENGTH).unwrap();
    let growth = s.find_in_hand(P0, &WILD_GROWTH).unwrap();
    let island = s.find_in_hand(P0, &ISLAND).unwrap();
    assert!(s.has_keyword(bears, Keyword::DoubleStrike));
    let s = attack(&s, P0, &[bears], P1);
    let s = advance_until(&s, |s| !s.stack.is_empty());
    assert_eq!(s.player(P1).life, 18, "first-strike damage");
    let s = resolve_top(&s);
    let not_an_aura = GameAction::ChooseObjects {
        player: P0,
        objects: vec![island],
    };
    assert!(apply(&s, not_an_aura, &ApplyFlags::NONE).is_err());
    let with = choose(&s, P0, vec![strength]);
    let aura = bf(&with, P0, &HOLY_STRENGTH);
    assert_eq!(with.object(aura).unwrap().attached_to, Some(bears));
    let again = advance_until(&with, |s| !s.stack.is_empty());
    assert_eq!(again.player(P1).life, 15, "3 more, from the Aura's bonus");
    let declined = choose(&resolve_top(&again), P0, vec![]);
    assert!(declined.find_in_hand(P0, &WILD_GROWTH).is_some());
    let cant = choose(&s, P0, vec![growth]);
    assert!(cant.find_in_hand(P0, &WILD_GROWTH).is_some());
}

// ----- Immovable Rod

/// The target loses its abilities and can't attack for as long as the Rod
/// stays tapped; untapping ventures. "Another" permanent.
#[test]
fn immovable_rod_holds_a_permanent_while_tapped() {
    let s = plenty(Scenario::new().turn(2), P0)
        .battlefield(P0, &[IMMOVABLE_ROD])
        .battlefield(P1, &[SERRA_ANGEL])
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .build();
    let rod = bf(&s, P0, &IMMOVABLE_ROD);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let i = ability_index(&s, rod, "another target");
    let hold = |t| {
        activate(
            &s,
            P0,
            rod,
            i,
            vec![Target::Object(t)],
            Payment::from_pool(),
        )
    };
    assert!(hold(rod).is_err(), "another");
    let s = resolve_top(&hold(angel).unwrap());
    assert!(!s.has_keyword(angel, Keyword::Flying));
    let theirs = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { player: P1 })) || s.turn.number == 4
    });
    assert!(
        theirs.turn.number == 4 || try_declare_attack(&theirs, P1, &[angel], P0).is_err(),
        "it can't attack"
    );
    let untap = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::UntapStep { .. }))
    });
    let kept = choose(&untap, P0, vec![]);
    assert!(kept.stack.is_empty() && !kept.has_keyword(angel, Keyword::Flying));
    let freed = choose(&untap, P0, vec![rod]);
    assert!(freed.has_keyword(angel, Keyword::Flying));
    let freed = advance_until(&freed, |s| !s.stack.is_empty());
    assert_eq!(room(&settle(&freed)), Some(0));
}

/// A held creature can't block.
#[test]
fn immovable_rod_stops_a_blocker() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[IMMOVABLE_ROD, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, SERRA_ANGEL])
        .build();
    let [rod, bears] = [&IMMOVABLE_ROD, &GRIZZLY_BEARS].map(|c| bf(&s, P0, c));
    let [giant, angel] = [&HILL_GIANT, &SERRA_ANGEL].map(|c| bf(&s, P1, c));
    let i = ability_index(&s, rod, "another target");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            rod,
            i,
            vec![Target::Object(giant)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let s = to_declare_blockers(&attack(&to_declare_attackers(&s), P0, &[bears], P1));
    assert!(try_declare_blocks(&s, P1, &[(giant, bears)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(angel, bears)]).is_ok());
}

// ----- Mantle of the Ancients

/// Any number of Aura and Equipment cards return attached to the enchanted
/// creature; an Aura that can't enchant it stays (303.4i). The bonus counts
/// each Aura and Equipment, the Mantle too.
#[test]
fn mantle_of_the_ancients_returns_auras_and_equipment() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[MANTLE_OF_THE_ANCIENTS])
        .graveyard(P0, &[HOLY_STRENGTH, BONESPLITTER, WILD_GROWTH, SOL_RING])
        .graveyard(P1, &[HOLY_STRENGTH])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let gy = |c: &OracleId| s.find_in_graveyard(P0, c).unwrap();
    let theirs = s.find_in_graveyard(P1, &HOLY_STRENGTH).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &MANTLE_OF_THE_ANCIENTS,
            vec![Target::Object(giant)],
            Payment::from_pool()
        )
        .is_err()
    );
    let cast_it = cast(
        &s,
        P0,
        &MANTLE_OF_THE_ANCIENTS,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let entered = resolve_top(&cast_it);
    for wrong in [gy(&SOL_RING), theirs] {
        let action = GameAction::ChooseTargets {
            player: P0,
            targets: vec![Target::Object(wrong)],
        };
        assert!(apply(&entered, action, &ApplyFlags::NONE).is_err());
    }
    let none = resolve_stack(&choose_targets(&entered, P0, vec![]));
    assert_eq!(pt(&none, bears), (3, 3), "the Mantle alone");
    let targets = [&HOLY_STRENGTH, &BONESPLITTER, &WILD_GROWTH].map(|c| Target::Object(gy(c)));
    let all = resolve_stack(&choose_targets(&entered, P0, targets.to_vec()));
    for c in [&HOLY_STRENGTH, &BONESPLITTER] {
        assert_eq!(
            all.object(bf(&all, P0, c)).unwrap().attached_to,
            Some(bears)
        );
    }
    assert!(all.find_in_graveyard(P0, &WILD_GROWTH).is_some());
    // 2/2, +3/+3 for three attached, +1/+2 and +2/+0.
    assert_eq!(pt(&all, bears), (8, 7));
}

/// If the Mantle leaves first, the creature it was attached to is the
/// enchanted creature.
#[test]
fn mantle_of_the_ancients_remembers_the_creature_after_it_leaves() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[MANTLE_OF_THE_ANCIENTS, DISENCHANT])
        .graveyard(P0, &[HOLY_STRENGTH])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let strength = s.find_in_graveyard(P0, &HOLY_STRENGTH).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MANTLE_OF_THE_ANCIENTS,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Object(strength)]);
    let mantle = bf(&s, P0, &MANTLE_OF_THE_ANCIENTS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &DISENCHANT,
        vec![Target::Object(mantle)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &MANTLE_OF_THE_ANCIENTS).is_none());
    let s = resolve_stack(&s);
    assert_eq!(
        s.object(bf(&s, P0, &HOLY_STRENGTH)).unwrap().attached_to,
        Some(bears)
    );
    assert_eq!(pt(&s, bears), (3, 4));
}

// ----- Radiant Solar

/// It and other nontoken creatures venture as they enter; tokens don't.
#[test]
fn radiant_solar_ventures_for_nontoken_creatures() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[RADIANT_SOLAR, RAISE_THE_ALARM, GRIZZLY_BEARS])
        .library(P0, &[ISLAND, ISLAND, ISLAND])
        .build();
    let s = settle(&cast(&s, P0, &RADIANT_SOLAR, vec![], Payment::from_pool()));
    assert_eq!(room(&s), Some(0), "itself");
    let s = settle(&cast(
        &s,
        P0,
        &RAISE_THE_ALARM,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!((room(&s), s.pending.is_none()), (Some(0), true), "tokens");
    let s = settle(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert!(s.pending.is_some(), "a choice of the next room");
}

/// A token copy of it triggers for itself, but not the original.
#[test]
fn radiant_solar_token_copy_triggers_only_itself() {
    let copy = CardDefinition::sorcery(OracleId::new("test-copy"), "Test Copy", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::CreateTokenCopies {
            of: Objects::Target(0),
            count: Amount::Fixed(1),
            extra: vec![],
            extra_subtypes: vec![],
            player: None,
            except: Default::default(),
            tapped: false,
            attached_to: None,
        },
    );
    let s = Scenario::new()
        .battlefield(P0, &[RADIANT_SOLAR])
        .card_in_hand(P0, copy)
        .build();
    let solar = bf(&s, P0, &RADIANT_SOLAR);
    let card = s.find_in_hand_named(P0, "Test Copy").unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            card,
            vec![Target::Object(solar)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.stack.len(), 1);
}

/// Discarded for {W}: a venture and 3 life.
#[test]
fn radiant_solar_discarded_ventures_and_gains_life() {
    let s = Scenario::new()
        .hand(P0, &[RADIANT_SOLAR])
        .library(P0, &[ISLAND, ISLAND])
        .mana(P0, ManaType::White, 1)
        .build();
    let solar = s.find_in_hand(P0, &RADIANT_SOLAR).unwrap();
    let i = ability_index(&s, solar, "Discard this card");
    let s = activate(&s, P0, solar, i, vec![], Payment::from_pool()).unwrap();
    assert!(s.find_in_graveyard(P0, &RADIANT_SOLAR).is_some());
    let s = settle(&s);
    assert_eq!((room(&s), s.player(P0).life), (Some(0), 23));
}

// ----- Revivify

/// One creature died: a natural 13 returns it to hand, a 14 (15) to the
/// battlefield. A creature card there from elsewhere isn't counted or
/// returned.
#[test]
fn revivify_returns_the_creatures_that_died_this_turn() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .graveyard_this_turn(P0, &[HILL_GIANT])
        .hand(P0, &[LIGHTNING_BOLT, REVIVIFY])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let s = cast(&s, P0, &REVIVIFY, vec![], Payment::from_pool());
    let low = resolve_top(&rigged(&s, 20, &[13]));
    assert!(low.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    let high = resolve_top(&rigged(&s, 20, &[14]));
    assert!(high.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    for s in [low, high] {
        assert!(s.find_in_graveyard(P0, &HILL_GIANT).is_some());
    }
}

// ----- Robe of Stars

/// +0/+3; the creature phases out with the Robe, out of combat, before an
/// equip in response could move it, and both phase in together.
#[test]
fn robe_of_stars_phases_out_with_its_creature() {
    let s = plenty(Scenario::new().turn(2), P0)
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .attached(P0, &ROBE_OF_STARS, P0, &GRIZZLY_BEARS)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let [robe, bears, giant] = [&ROBE_OF_STARS, &GRIZZLY_BEARS, &HILL_GIANT].map(|c| bf(&s, P0, c));
    assert_eq!(pt(&s, bears), (2, 5));
    let equip = ability_index(&s, robe, "Equip");
    let s = activate(
        &s,
        P0,
        robe,
        equip,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    )
    .unwrap();
    let i = ability_index(&s, robe, "phases out");
    let s = resolve_top(&activate(&s, P0, robe, i, vec![], Payment::from_pool()).unwrap());
    let out = |s: &GameState, id| s.object(id).unwrap().phased_out.is_some();
    assert!(out(&s, bears) && out(&s, robe));
    let s = resolve_stack(&s);
    assert_eq!(pt(&s, giant), (3, 3), "the equip did nothing");
    let s = advance_until(&s, |s| s.turn.number == 4 && s.turn.step == Step::Upkeep);
    assert!(!out(&s, bears) && !out(&s, robe));
    assert_eq!(s.object(robe).unwrap().attached_to, Some(bears));
}

/// An attacker that phases out deals no damage.
#[test]
fn robe_of_stars_removes_an_attacker_from_combat() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS, PLAINS, PLAINS])
        .attached(P0, &ROBE_OF_STARS, P0, &GRIZZLY_BEARS)
        .build();
    let [robe, bears] = [&ROBE_OF_STARS, &GRIZZLY_BEARS].map(|c| bf(&s, P0, c));
    let plains: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.name == "Plains")
        .map(|o| o.id)
        .collect();
    let s = attack(&s, P0, &[bears], P1);
    let i = ability_index(&s, robe, "phases out");
    let s = resolve_top(&activate(&s, P0, robe, i, vec![], Payment::tap(&plains)).unwrap());
    let s = advance_until(&s, |s| {
        s.turn.step == Step::EndOfCombat || s.turn.step == Step::PostcombatMain
    });
    assert_eq!(s.player(P1).life, 20);
}

// ----- Thorough Investigation

/// One Clue per attack, however many attack; sacrificing the Clue ventures.
#[test]
fn thorough_investigation_investigates_and_ventures() {
    let s = plenty(Scenario::new().step(Step::DeclareAttackers), P0)
        .battlefield(P0, &[THOROUGH_INVESTIGATION, GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P0, &[PLAINS, PLAINS])
        .library(P0, &[ISLAND, ISLAND])
        .build();
    let attackers = [&GRIZZLY_BEARS, &HILL_GIANT].map(|c| bf(&s, P0, c));
    let plains: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.name == "Plains")
        .map(|o| o.id)
        .collect();
    let s = resolve_stack(&attack(&s, P0, &attackers, P1));
    let clues: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.subtypes.contains(&"Clue".to_string()))
        .map(|o| o.id)
        .collect();
    assert_eq!(clues.len(), 1);
    let i = ability_index(&s, clues[0], "Sacrifice this token");
    let s = activate(&s, P0, clues[0], i, vec![], Payment::tap(&plains)).unwrap();
    assert_eq!(s.stack.len(), 2, "the venture above the draw");
    let s = settle(&s);
    assert_eq!(room(&s), Some(0));
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
}

/// Ruling: a creature that loses the ability that sets its power has power 0.
#[test]
fn immovable_rod_takes_a_characteristic_defining_ability() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[IMMOVABLE_ROD, BRONZE_GUARDIAN, SOL_RING])
        .build();
    let (rod, guardian) = (bf(&s, P0, &IMMOVABLE_ROD), bf(&s, P0, &BRONZE_GUARDIAN));
    assert_eq!(pt(&s, guardian), (3, 5));
    let i = ability_index(&s, rod, "another target permanent");
    let target = vec![Target::Object(guardian)];
    let s = activate(&s, P0, rod, i, target, Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    assert_eq!(pt(&s, guardian).0, 0);
}

// ----- Valiant Endeavor

/// Everyone's creatures with that much power or more; the Knights, made
/// after, live.
#[test]
fn valiant_endeavor_destroys_then_knights_arrive() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, AIR_ELEMENTAL])
        .hand(P0, &[VALIANT_ENDEAVOR])
        .build();
    let s = cast(&s, P0, &VALIANT_ENDEAVOR, vec![], Payment::from_pool());
    let s = resolve_top(&rigged(&s, 6, &[3, 2]));
    let count = |s: &GameState| {
        let creatures = s.permanents().filter(|o| s.is_creature(o.id));
        let knights = creatures.filter(|o| o.card.is_token).inspect(|o| {
            assert_eq!(o.controller, P0);
            assert_eq!(pt(s, o.id), (2, 2));
            assert!(s.has_keyword(o.id, Keyword::Vigilance));
        });
        knights.count()
    };
    let three = option(&s, P0, 0);
    assert!(three.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(three.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert!(three.find_on_battlefield(P1, &AIR_ELEMENTAL).is_none());
    assert_eq!(count(&three), 2);
    let two = option(&s, P0, 1);
    assert!(two.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert_eq!(count(&two), 3);
}
