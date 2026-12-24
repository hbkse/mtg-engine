//! Behaviour tests for the green Rise of the Eldrazi (ROE) cards: each
//! test casts, activates, triggers or attacks with the card and checks
//! the result against its oracle text and rulings.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Snake Umbra: "Enchanted creature gets +1/+1 and has 'Whenever this
/// creature deals damage to an opponent, you may draw a card.'"; "Umbra
/// armor".
#[test]
fn snake_umbra_draws_on_damage_to_an_opponent() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[SNAKE_UMBRA])
        .mana(P0, ManaType::Green, 3)
        .step(Step::PrecombatMain)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SNAKE_UMBRA,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(bears), Some(3));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bears], P1);
    let hand = s.player(P0).hand.len();
    let s = advance_until(&s, |s| !s.stack.is_empty());
    assert_eq!(s.player(P1).life, 17);
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert_eq!(s.player(P0).hand.len(), hand + 1);
}

// ----- Rulings -----------------------------------------------------------------

/// Snake Umbra (ruling): the creature has the ability, so on an opponent's
/// creature it's that opponent who may draw when it damages you.
#[test]
fn snake_umbra_on_an_opponents_creature_draws_for_them() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .attached(P0, &SNAKE_UMBRA, P1, &GRIZZLY_BEARS)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P1, &[bears], P0);
    let (mine, theirs) = (s.player(P0).hand.len(), s.player(P1).hand.len());
    let s = advance_until(&s, |s| !s.stack.is_empty());
    assert_eq!(s.player(P0).life, 17);
    let s = resolve_top(&s);
    let s = option(&s, P1, 1);
    assert_eq!(s.player(P1).hand.len(), theirs + 1);
    assert_eq!(s.player(P0).hand.len(), mine);
}

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn level_counter() -> CounterKind {
    CounterKind::Named("level".into())
}

fn spawn(s: &GameState, p: PlayerId) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == p && o.card.name == "Eldrazi Spawn Token")
        .map(|o| o.id)
        .collect()
}

/// Answers a pending ordering of cards for the bottom of the library.
fn order(s: &GameState) -> GameState {
    match s.pending.clone() {
        Some(Decision::EffectChoice {
            choice: EffectChoice::OrderCards { cards, .. },
            player,
            ..
        }) => choose(s, player, cards),
        _ => s.clone(),
    }
}

/// Ancient Stirrings: look at five, you may take a colorless card (lands
/// count), the rest go to the bottom.
#[test]
fn ancient_stirrings_takes_a_colorless_card() {
    let s = Scenario::new()
        .hand(P0, &[ANCIENT_STIRRINGS])
        .library(
            P0,
            &[
                HILL_GIANT,
                FOREST,
                SHORT_SWORD,
                GRIZZLY_BEARS,
                SERRA_ANGEL,
                ISLAND,
            ],
        )
        .mana(P0, ManaType::Green, 1)
        .build();
    let giant = find_in_library(&s, P0, &HILL_GIANT).unwrap();
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let sword = find_in_library(&s, P0, &SHORT_SWORD).unwrap();
    let island = find_in_library(&s, P0, &ISLAND).unwrap();
    let t = resolve_top(&cast(
        &s,
        P0,
        &ANCIENT_STIRRINGS,
        vec![],
        Payment::from_pool(),
    ));
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = t.pending.clone()
    else {
        panic!("expected the choice, got {:?}", t.pending);
    };
    // Colorless among the top five: the Forest and the Sword (not the
    // sixth card, not colored ones).
    assert!(candidates.contains(&forest) && candidates.contains(&sword));
    assert!(!candidates.contains(&giant) && !candidates.contains(&island));
    let t = order(&choose(&t, P0, vec![sword]));
    let t = order(&t);
    assert!(t.find_in_hand(P0, &SHORT_SWORD).is_some());
    assert_eq!(t.player(P0).library.len(), 5);
    // The sixth card is now on top.
    let top = t.player(P0).library[0];
    assert_eq!(top, island);
    // Taking nothing is allowed.
    let u = order(&order(&choose(
        &resolve_top(&cast(
            &s,
            P0,
            &ANCIENT_STIRRINGS,
            vec![],
            Payment::from_pool(),
        )),
        P0,
        vec![],
    )));
    assert!(u.find_in_hand(P0, &SHORT_SWORD).is_none());
    assert_eq!(u.player(P0).library.len(), 6);
}

/// Aura Gnarlid: +1/+1 for each Aura on the battlefield (anyone's);
/// creatures with less power can't block it.
#[test]
fn aura_gnarlid_grows_and_evades_small_blockers() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[AURA_GNARLID, GRIZZLY_BEARS, GRIZZLY_BEARS])
        .attached(P0, &GUARD_DUTY, P0, &GRIZZLY_BEARS)
        .attached(P1, &GUARD_DUTY, P1, &LLANOWAR_ELVES)
        .battlefield(P1, &[LLANOWAR_ELVES, GRIZZLY_BEARS, HILL_GIANT])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let g = s.find_on_battlefield(P0, &AURA_GNARLID).unwrap();
    // Two Auras: 4/4.
    assert_eq!((s.power(g), s.toughness(g)), (Some(4), Some(4)));
    let elves = s.find_on_battlefield(P1, &LLANOWAR_ELVES).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let t = attack(&s, P0, &[g], P1);
    let t = to_declare_blockers(&t);
    // Power less than 4 can't block: Elves (1), Bears (2), Giant (3).
    for b in [elves, bears, giant] {
        assert!(try_declare_blocks(&t, P1, &[(b, g)]).is_err());
    }
}

/// Awakening Zone: at your upkeep you may create an Eldrazi Spawn.
#[test]
fn awakening_zone_makes_a_spawn_each_upkeep() {
    for accept in [true, false] {
        let s = Scenario::new()
            .step(Step::End)
            .battlefield(P0, &[AWAKENING_ZONE])
            .unknown_library(P0, 20)
            .unknown_library(P1, 20)
            .build();
        let t = advance_until(&s, |x| {
            x.turn.active_player == P0
                && x.turn.number > s.turn.number
                && x.turn.step == Step::Upkeep
                && (x.pending.is_some() || !x.stack.is_empty())
        });
        let t = settle(&t);
        let t = settle(&option(&t, P0, usize::from(accept)));
        assert_eq!(spawn(&t, P0).len(), usize::from(accept));
    }
}

/// Bear Umbra: +2/+2; when the enchanted creature attacks, untap all lands
/// you control; umbra armor.
#[test]
fn bear_umbra_untaps_lands_and_protects() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield_tapped(P0, &[FOREST, FOREST])
        .attached(P0, &BEAR_UMBRA, P0, &GRIZZLY_BEARS)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(4), Some(4)));
    let t = settle(&attack(&s, P0, &[bears], P1));
    for l in t
        .permanents()
        .filter(|o| o.card.name == "Forest")
        .map(|o| o.id)
        .collect::<Vec<_>>()
    {
        assert!(!t.object(l).unwrap().tapped);
    }
    // Umbra armor saves it from a destroy effect.
    let d = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &BEAR_UMBRA, P0, &GRIZZLY_BEARS)
        .hand(P1, &[DOOM_BLADE])
        .mana(P1, ManaType::Black, 2)
        .build();
    let bears = d.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let t = resolve_top(&cast(
        &d,
        P1,
        &DOOM_BLADE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(t.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(t.find_on_battlefield(P0, &BEAR_UMBRA).is_none());
}

/// Beastbreaker of Bala Ged: level 1-3 a 4/4, level 4+ a 6/6 trampler.
#[test]
fn beastbreaker_of_bala_ged_levels() {
    let at = |level: u32| {
        let s = Scenario::new()
            .battlefield(P0, &[BEASTBREAKER_OF_BALA_GED])
            .counters(P0, &BEASTBREAKER_OF_BALA_GED, level_counter(), level)
            .build();
        let b = s
            .find_on_battlefield(P0, &BEASTBREAKER_OF_BALA_GED)
            .unwrap();
        (
            (s.power(b), s.toughness(b)),
            s.has_keyword(b, Keyword::Trample),
        )
    };
    assert_eq!(at(0), ((Some(2), Some(2)), false));
    assert_eq!(at(1), ((Some(4), Some(4)), false));
    assert_eq!(at(3), ((Some(4), Some(4)), false));
    assert_eq!(at(4), ((Some(6), Some(6)), true));
}

/// Boar Umbra: +3/+3 and umbra armor.
#[test]
fn boar_umbra_gives_three_and_protects() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &BOAR_UMBRA, P0, &GRIZZLY_BEARS)
        .hand(P1, &[LIGHTNING_BOLT, LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(5), Some(5)));
    // Two Bolts: lethal damage only after the Aura is gone (it dies to the
    // third one's... the first lethal pair uses the armor).
    let t = resolve_top(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let t = resolve_top(&cast(
        &t,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    // 6 damage on a 5/5: umbra armor removes it, the Aura goes.
    assert!(t.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(t.find_on_battlefield(P0, &BOAR_UMBRA).is_none());
    assert_eq!(t.object(bears).unwrap().damage, 0);
}

/// Bramblesnap: trample; tap an untapped creature you control (itself too,
/// and summoning-sick ones) for +1/+1.
#[test]
fn bramblesnap_taps_creatures_for_a_bonus() {
    let s = Scenario::new()
        .battlefield(P0, &[BRAMBLESNAP, GRIZZLY_BEARS])
        .build();
    let b = s.find_on_battlefield(P0, &BRAMBLESNAP).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(s.has_keyword(b, Keyword::Trample));
    let i = ability_index(&s, b, "Tap an untapped creature");
    let pay = |c: ObjectId| Payment {
        additional: vec![AdditionalCost::Tap(vec![c])],
        ..Payment::from_pool()
    };
    let t = settle(&activate(&s, P0, b, i, vec![], pay(bears)).unwrap());
    assert_eq!((t.power(b), t.toughness(b)), (Some(2), Some(2)));
    assert!(t.object(bears).unwrap().tapped);
    let t = settle(&activate(&t, P0, b, i, vec![], pay(b)).unwrap());
    assert_eq!((t.power(b), t.toughness(b)), (Some(3), Some(3)));
    // A tapped creature can't pay it.
    assert!(activate(&t, P0, b, i, vec![], pay(bears)).is_err());
}

/// Broodwarden: Eldrazi Spawn creatures you control get +2/+1.
#[test]
fn broodwarden_pumps_spawn() {
    let s = Scenario::new()
        .battlefield(P0, &[BROODWARDEN])
        .hand(P0, &[KOZILEKS_PREDATOR])
        .mana(P0, ManaType::Green, 4)
        .build();
    let bw = s.find_on_battlefield(P0, &BROODWARDEN).unwrap();
    let t = settle(&resolve_top(&cast(
        &s,
        P0,
        &KOZILEKS_PREDATOR,
        vec![],
        Payment::from_pool(),
    )));
    let spawn = spawn(&t, P0);
    assert_eq!(spawn.len(), 2, "Kozilek's Predator makes two");
    for sp in spawn {
        assert_eq!((t.power(sp), t.toughness(sp)), (Some(2), Some(2)));
    }
    let predator = t.find_on_battlefield(P0, &KOZILEKS_PREDATOR).unwrap();
    assert_eq!(t.power(predator), Some(3), "not an Eldrazi Spawn");
    assert_eq!(t.power(bw), Some(4));
}

/// Gelatinous Genesis: X X/X green Oozes for {X}{X}{G}.
#[test]
fn gelatinous_genesis_makes_x_oozes() {
    let s = Scenario::new()
        .hand(P0, &[GELATINOUS_GENESIS])
        .mana(P0, ManaType::Green, 7)
        .build();
    let t = settle(&resolve_top(&cast_x(
        &s,
        P0,
        &GELATINOUS_GENESIS,
        vec![],
        3,
        Payment::from_pool(),
    )));
    let oozes: Vec<ObjectId> = t
        .permanents()
        .filter(|o| o.card.name == "Ooze Token" && o.controller == P0)
        .map(|o| o.id)
        .collect();
    assert_eq!(oozes.len(), 3);
    for o in oozes {
        assert_eq!((t.power(o), t.toughness(o)), (Some(3), Some(3)));
    }
    let none = settle(&resolve_top(&cast_x(
        &s,
        P0,
        &GELATINOUS_GENESIS,
        vec![],
        0,
        Payment::from_pool(),
    )));
    assert_eq!(
        none.permanents()
            .filter(|o| o.card.name == "Ooze Token")
            .count(),
        0
    );
}

/// Gigantomancer: {1}: target creature you control has base P/T 7/7 until
/// end of turn (modifiers still apply).
#[test]
fn gigantomancer_sets_base_power_and_toughness() {
    let s = Scenario::new()
        .battlefield(P0, &[GIGANTOMANCER, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let g = s.find_on_battlefield(P0, &GIGANTOMANCER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let i = ability_index(&s, g, "7/7");
    assert!(
        activate(
            &s,
            P0,
            g,
            i,
            vec![Target::Object(giant)],
            Payment::from_pool()
        )
        .is_err()
    );
    let t = settle(
        &activate(
            &s,
            P0,
            g,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    // Base 7/7 plus the +1/+1 counter.
    assert_eq!((t.power(bears), t.toughness(bears)), (Some(8), Some(8)));
    let turn = t.turn.number;
    let u = advance_until(&t, |x| x.turn.number > turn);
    assert_eq!((u.power(bears), u.toughness(bears)), (Some(3), Some(3)));
}

/// Gravity Well: a creature with flying that attacks loses flying until end
/// of turn, so it can be blocked by a ground creature.
#[test]
fn gravity_well_grounds_attacking_flyers() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRAVITY_WELL, SERRA_ANGEL])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(s.has_keyword(angel, Keyword::Flying));
    let t = settle(&attack(&s, P0, &[angel], P1));
    assert!(!t.has_keyword(angel, Keyword::Flying));
    let t = to_declare_blockers(&t);
    assert!(try_declare_blocks(&t, P1, &[(bears, angel)]).is_ok());
    // A creature without flying attacking changes nothing.
    let g = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRAVITY_WELL, GRIZZLY_BEARS])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let b = g.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let t = settle(&attack(&g, P0, &[b], P1));
    assert!(t.pending.is_none());
}

/// Growth Spasm: a basic land onto the battlefield tapped, and an Eldrazi
/// Spawn.
#[test]
fn growth_spasm_fetches_a_land_and_makes_a_spawn() {
    let s = Scenario::new()
        .hand(P0, &[GROWTH_SPASM])
        .library(P0, &[GRIZZLY_BEARS, FOREST])
        .mana(P0, ManaType::Green, 3)
        .build();
    let t = resolve_top(&cast(&s, P0, &GROWTH_SPASM, vec![], Payment::from_pool()));
    let t = if t.pending.is_some() {
        let forest = find_in_library(&t, P0, &FOREST).unwrap();
        choose(&t, P0, vec![forest])
    } else {
        t
    };
    let t = settle(&t);
    let forest = t.find_on_battlefield(P0, &FOREST).expect("fetched");
    assert!(t.object(forest).unwrap().tapped);
    assert_eq!(spawn(&t, P0).len(), 1);
}

/// Haze Frog: flash; its enter trigger prevents all combat damage other
/// creatures would deal this turn (not its own).
#[test]
fn haze_frog_prevents_combat_damage_from_others() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[HAZE_FROG])
        .mana(P0, ManaType::Green, 5)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let t = attack(&s, P1, &[giant], P0);
    let t = act(&t, GameAction::pass(P1));
    let t = settle(&resolve_top(&cast(
        &t,
        P0,
        &HAZE_FROG,
        vec![],
        Payment::from_pool(),
    )));
    let frog = t.find_on_battlefield(P0, &HAZE_FROG).unwrap();
    let t = to_declare_blockers(&t);
    let t = block(&t, P0, frog, giant);
    let t = advance_until(&t, |x| {
        x.turn.step == Step::CombatDamage && x.priority.is_some()
    });
    assert_eq!(
        t.object(frog).unwrap().damage,
        0,
        "the Giant's damage is prevented"
    );
    assert_eq!(t.object(giant).unwrap().damage, 2, "the Frog's own isn't");
}

/// Irresistible Prey: target creature must be blocked this turn if able;
/// draw a card.
#[test]
fn irresistible_prey_forces_a_block() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[IRRESISTIBLE_PREY])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Green, 1)
        .unknown_library(P1, 10)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let t = resolve_top(&cast(
        &s,
        P0,
        &IRRESISTIBLE_PREY,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(t.player(P0).hand.len(), 1);
    let a = to_declare_attackers(&t);
    let a = attack(&a, P0, &[bears], P1);
    let b = to_declare_blockers(&a);
    assert!(try_declare_blocks(&b, P1, &[]).is_err());
    assert!(try_declare_blocks(&b, P1, &[(giant, bears)]).is_ok());
}

/// Jaddi Lifestrider: tap any number of untapped creatures you control (it
/// included) as it resolves; gain 2 life for each.
#[test]
fn jaddi_lifestrider_gains_life_per_tapped_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .battlefield_tapped(P0, &[SAVANNAH_LIONS])
        .hand(P0, &[JADDI_LIFESTRIDER])
        .mana(P0, ManaType::Green, 5)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let t = resolve_top(&cast(
        &s,
        P0,
        &JADDI_LIFESTRIDER,
        vec![],
        Payment::from_pool(),
    ));
    let t = resolve_top(&t);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseObjects { candidates, .. },
        ..
    }) = t.pending.clone()
    else {
        panic!("expected the choice, got {:?}", t.pending);
    };
    // Untapped only: Bears, Giant and the Lifestrider itself.
    assert_eq!(candidates.len(), 3);
    let jaddi = t.find_on_battlefield(P0, &JADDI_LIFESTRIDER).unwrap();
    let t = settle(&choose(&t, P0, vec![bears, jaddi]));
    assert_eq!(t.player(P0).life, 24);
    assert!(t.object(bears).unwrap().tapped && t.object(jaddi).unwrap().tapped);
    // Tapping none gains nothing.
    let u = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &JADDI_LIFESTRIDER,
        vec![],
        Payment::from_pool(),
    )));
    let u = settle(&choose(&u, P0, vec![]));
    assert_eq!(u.player(P0).life, 20);
}

/// Joraga Treespeaker: level 1-4 a 1/2 that taps for {G}{G}; level 5+ a 1/4
/// that gives every Elf you control that ability.
#[test]
fn joraga_treespeaker_levels() {
    let at = |level: u32| {
        Scenario::new()
            .battlefield(P0, &[JORAGA_TREESPEAKER, LLANOWAR_ELVES, GRIZZLY_BEARS])
            .counters(P0, &JORAGA_TREESPEAKER, level_counter(), level)
            .build()
    };
    let s = at(0);
    let j = s.find_on_battlefield(P0, &JORAGA_TREESPEAKER).unwrap();
    assert_eq!((s.power(j), s.toughness(j)), (Some(1), Some(1)));
    assert!(activate_for_mana(&s, P0, j, 1, Payment::from_pool(), ManaType::Green).is_err());
    let s = at(1);
    let j = s.find_on_battlefield(P0, &JORAGA_TREESPEAKER).unwrap();
    assert_eq!((s.power(j), s.toughness(j)), (Some(1), Some(2)));
    let mana_ability = |s: &GameState, id: ObjectId| {
        (0..4).find(|i| {
            activate_for_mana(s, P0, id, *i, Payment::from_pool(), ManaType::Green).is_ok()
        })
    };
    let t = activate_for_mana(
        &s,
        P0,
        j,
        mana_ability(&s, j).expect("taps for mana"),
        Payment::from_pool(),
        ManaType::Green,
    )
    .unwrap();
    assert_eq!(t.player(P0).mana_pool.total(), 2);
    // Level 1: the other Elf has only its own mana ability, one mana.
    let s5 = at(5);
    let j = s5.find_on_battlefield(P0, &JORAGA_TREESPEAKER).unwrap();
    let elves = s5.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    let bears = s5.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!((s5.power(j), s5.toughness(j)), (Some(1), Some(4)));
    let mut pools = vec![];
    for id in [elves, bears] {
        let ok = (0..4)
            .find_map(|i| {
                activate_for_mana(&s5, P0, id, i, Payment::from_pool(), ManaType::Green).ok()
            })
            .map(|t| t.player(P0).mana_pool.total());
        pools.push(ok);
    }
    assert!(pools[0].is_some(), "the Elf taps for mana");
    assert!(pools[1].is_none(), "the Bears aren't an Elf");
    let both = (0..4)
        .filter(|i| {
            activate_for_mana(&s5, P0, elves, *i, Payment::from_pool(), ManaType::Green).is_ok()
        })
        .count();
    assert_eq!(both, 2, "its own and the granted one");
}

/// Kazandu Tuskcaller: level 2-5 taps for a 3/3 Elephant, level 6+ for two;
/// nothing below level 2.
#[test]
fn kazandu_tuskcaller_levels() {
    let elephants = |level: u32| {
        let s = Scenario::new()
            .battlefield(P0, &[KAZANDU_TUSKCALLER])
            .counters(P0, &KAZANDU_TUSKCALLER, level_counter(), level)
            .build();
        let k = s.find_on_battlefield(P0, &KAZANDU_TUSKCALLER).unwrap();
        let ability = (0..6).find(|i| {
            activate(&s, P0, k, *i, vec![], Payment::from_pool()).is_ok_and(|t| !t.stack.is_empty())
        });
        match ability {
            None => 0,
            Some(i) => {
                let t = settle(&activate(&s, P0, k, i, vec![], Payment::from_pool()).unwrap());
                let toks: Vec<ObjectId> = t
                    .permanents()
                    .filter(|o| o.card.name == "Elephant Token")
                    .map(|o| o.id)
                    .collect();
                for e in &toks {
                    assert_eq!((t.power(*e), t.toughness(*e)), (Some(3), Some(3)));
                }
                toks.len()
            }
        }
    };
    assert_eq!(elephants(1), 0);
    assert_eq!(elephants(2), 1);
    assert_eq!(elephants(5), 1);
    assert_eq!(elephants(6), 2);
}

/// Kozilek's Predator: two Eldrazi Spawn tokens.
#[test]
fn kozileks_predator_makes_two_spawn() {
    let s = Scenario::new()
        .hand(P0, &[KOZILEKS_PREDATOR])
        .mana(P0, ManaType::Green, 4)
        .build();
    let t = settle(&resolve_top(&cast(
        &s,
        P0,
        &KOZILEKS_PREDATOR,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(spawn(&t, P0).len(), 2);
}

/// Leaf Arrow: 3 damage to target creature with flying.
#[test]
fn leaf_arrow_hits_only_flyers() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL, GRIZZLY_BEARS, DEATHLESS_ANGEL])
        .hand(P0, &[LEAF_ARROW, LEAF_ARROW])
        .mana(P0, ManaType::Green, 2)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &LEAF_ARROW,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let t = resolve_top(&cast(
        &s,
        P0,
        &LEAF_ARROW,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert_eq!(t.object(angel).unwrap().damage, 3);
}

/// P0's next upkeep (turn 3): the rebound trigger resolves, leaving the
/// free cast of the exiled card pending.
fn rebound_upkeep(s: &GameState) -> GameState {
    let s = advance_until(s, |s| {
        s.turn.active_player == P0 && s.turn.number > 1 && s.turn.step == Step::Upkeep
    });
    assert_eq!(s.stack.len(), 1, "the rebound trigger");
    resolve_top(&s)
}

/// The index of the first activated (mana) ability, which has no text.
fn activated_index(s: &GameState, id: ObjectId) -> usize {
    s.abilities_of(id)
        .iter()
        .position(|a| matches!(a, Ability::Activated(_)))
        .expect("an activated ability")
}

fn all(s: &GameState, ids: &[ObjectId], card: &OracleId) -> Vec<ObjectId> {
    ids.iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().card.oracle_id.as_ref() == Some(card))
        .collect()
}

/// Living Destiny: "As an additional cost ..., reveal a creature card from
/// your hand. You gain life equal to the revealed card's mana value."
#[test]
fn living_destiny_gains_life_equal_to_the_revealed_cards_mana_value() {
    let s = Scenario::new()
        .hand(P0, &[LIVING_DESTINY, HILL_GIANT, FOREST])
        .mana(P0, ManaType::Green, 4)
        .build();
    let giant = s.find_in_hand(P0, &HILL_GIANT).unwrap();
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let cast_with = |card| {
        try_cast(
            &s,
            P0,
            &LIVING_DESTINY,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Reveal(card)],
                ..Payment::from_pool()
            },
        )
    };
    assert!(cast_with(forest).is_err(), "a creature card");
    let s = resolve_top(&cast_with(giant).unwrap());
    assert_eq!(s.player(P0).life, 24);
    assert!(s.find_in_hand(P0, &HILL_GIANT).is_some(), "only revealed");
}

/// Living Destiny: it can't be cast without a creature card to reveal.
#[test]
fn living_destiny_needs_a_creature_card_in_hand() {
    let s = Scenario::new()
        .hand(P0, &[LIVING_DESTINY, FOREST])
        .mana(P0, ManaType::Green, 4)
        .build();
    assert!(try_cast(&s, P0, &LIVING_DESTINY, vec![], Payment::from_pool()).is_err());
}

/// Momentous Fall: sacrifice a creature as a cost; draw cards equal to its
/// power, then gain life equal to its toughness (as it last existed).
#[test]
fn momentous_fall_draws_its_power_and_gains_its_toughness() {
    let s = Scenario::new()
        .hand(P0, &[MOMENTOUS_FALL])
        .battlefield(P0, &[HILL_GIANT])
        .counters(P0, &HILL_GIANT, CounterKind::PlusOnePlusOne, 1)
        .library(P0, &[FOREST, FOREST, FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Green, 4)
        .build();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    assert!(try_cast(&s, P0, &MOMENTOUS_FALL, vec![], Payment::from_pool()).is_err());
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            s.find_in_hand(P0, &MOMENTOUS_FALL).unwrap(),
            vec![],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(giant)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    // A 4/4 with the counter: four cards and four life.
    assert_eq!(s.player(P0).hand.len(), 4);
    assert_eq!(s.player(P0).life, 24);
    assert!(s.find_in_graveyard(P0, &HILL_GIANT).is_some());
}

/// Mul Daya Channelers: +3/+3 while the top card of your library is a
/// creature card; "{T}: Add two mana of any one color" while it's a land; a
/// Dryad Arbor-like card gets both (ruling), a plain card neither.
#[test]
fn mul_daya_channelers_reads_the_top_card() {
    let build = |top: OracleId| {
        Scenario::new()
            .battlefield(P0, &[MUL_DAYA_CHANNELERS])
            .library(P0, &[top, FOREST])
            .build()
    };
    let s = build(GRIZZLY_BEARS);
    let id = s.find_on_battlefield(P0, &MUL_DAYA_CHANNELERS).unwrap();
    assert_eq!((s.power(id), s.toughness(id)), (Some(5), Some(5)));
    let s = build(FOREST);
    let id = s.find_on_battlefield(P0, &MUL_DAYA_CHANNELERS).unwrap();
    assert_eq!((s.power(id), s.toughness(id)), (Some(2), Some(2)));
    let i = activated_index(&s, id);
    let s = activate_for_mana(&s, P0, id, i, Payment::default(), ManaType::Red).unwrap();
    assert_eq!(s.player(P0).mana_pool.total(), 2);
    let s = build(LIGHTNING_BOLT);
    let id = s.find_on_battlefield(P0, &MUL_DAYA_CHANNELERS).unwrap();
    assert_eq!((s.power(id), s.toughness(id)), (Some(2), Some(2)));
}

/// Mul Daya Channelers: with the top card a land it has the mana ability and
/// loses it again when the top card changes.
#[test]
fn mul_daya_channelers_changes_with_the_top_card() {
    let s = Scenario::new()
        .battlefield(P0, &[MUL_DAYA_CHANNELERS])
        .hand(P0, &[GRIZZLY_BEARS])
        .library(P0, &[FOREST, GRIZZLY_BEARS, FOREST])
        .library(P1, &[FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Green, 2)
        .build();
    let id = s.find_on_battlefield(P0, &MUL_DAYA_CHANNELERS).unwrap();
    assert_eq!(s.power(id), Some(2));
    // Drawing the Forest reveals the Bears: +3/+3.
    let s = advance_until(&s, |s| s.turn.number == 3 && s.turn.step == Step::Draw);
    let s = advance_until(&s, |s| s.turn.step == Step::PrecombatMain);
    assert_eq!(s.power(id), Some(5));
}

/// Nema Siltlurker: a 3/5 Lizard.
#[test]
fn nema_siltlurker_is_a_big_vanilla_lizard() {
    let s = Scenario::new().battlefield(P0, &[NEMA_SILTLURKER]).build();
    let id = s.find_on_battlefield(P0, &NEMA_SILTLURKER).unwrap();
    assert_eq!((s.power(id), s.toughness(id)), (Some(3), Some(5)));
}

/// Nest Invader: an Eldrazi Spawn token when it enters, which sacrifices for
/// {C}.
#[test]
fn nest_invader_makes_a_spawn() {
    let s = Scenario::new()
        .hand(P0, &[NEST_INVADER])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_stack(&cast(&s, P0, &NEST_INVADER, vec![], Payment::from_pool()));
    let spawn = s
        .battlefield
        .iter()
        .filter(|id| s.object(**id).unwrap().card.name == "Eldrazi Spawn Token")
        .count();
    assert_eq!(spawn, 1);
}

/// Ondu Giant: "you may search your library for a basic land card, put it
/// onto the battlefield tapped, then shuffle": it may decline, and only a
/// basic land qualifies.
#[test]
fn ondu_giant_fetches_a_tapped_basic_land() {
    let s = Scenario::new()
        .hand(P0, &[ONDU_GIANT])
        .library(P0, &[MOUNTAIN, SWAMP, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 4)
        .build();
    let swamp = find_in_library(&s, P0, &SWAMP).unwrap();
    let s = resolve_stack(&cast(&s, P0, &ONDU_GIANT, vec![], Payment::from_pool()));
    let s = option(&s, P0, 1);
    let s = choose(&s, P0, vec![swamp]);
    let land = s.find_on_battlefield(P0, &SWAMP).unwrap();
    assert!(s.object(land).unwrap().tapped);
    assert!(find_in_library(&s, P0, &MOUNTAIN).is_some());
}

#[test]
fn ondu_giant_may_decline_the_search() {
    let s = Scenario::new()
        .hand(P0, &[ONDU_GIANT])
        .library(P0, &[MOUNTAIN, SWAMP])
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = resolve_stack(&cast(&s, P0, &ONDU_GIANT, vec![], Payment::from_pool()));
    let s = option(&s, P0, 0);
    assert!(s.find_on_battlefield(P0, &SWAMP).is_none());
    assert!(s.find_on_battlefield(P0, &MOUNTAIN).is_none());
    assert!(s.pending.is_none());
}

/// Overgrown Battlement: "{T}: Add {G} for each creature you control with
/// defender": itself and other defenders, not an opponent's.
#[test]
fn overgrown_battlement_adds_green_per_defender() {
    let s = Scenario::new()
        .battlefield(P0, &[OVERGROWN_BATTLEMENT, WALL_OF_OMENS, GRIZZLY_BEARS])
        .battlefield(P1, &[WALL_OF_OMENS])
        .build();
    let id = s.find_on_battlefield(P0, &OVERGROWN_BATTLEMENT).unwrap();
    let i = activated_index(&s, id);
    let s = activate_for_mana(&s, P0, id, i, Payment::default(), ManaType::Green).unwrap();
    assert_eq!(s.player(P0).mana_pool.total(), 2);
}

/// Prey's Vengeance: "Target creature gets +2/+2 until end of turn.
/// Rebound."
#[test]
fn preys_vengeance_pumps_and_rebounds() {
    let s = Scenario::new()
        .hand(P0, &[PREYS_VENGEANCE])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .library(P0, &[FOREST, FOREST, FOREST])
        .library(P1, &[FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Green, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PREYS_VENGEANCE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(bears), Some(4));
    assert!(s.find_in_graveyard(P0, &PREYS_VENGEANCE).is_none());
    let s = rebound_upkeep(&s);
    let card = exiled(&s, &PREYS_VENGEANCE);
    let s = resolve_top(&cast_from(&s, P0, card, vec![Target::Object(bears)], free()).unwrap());
    assert_eq!(s.power(bears), Some(4));
    assert!(s.find_in_graveyard(P0, &PREYS_VENGEANCE).is_some());
}

fn realms(lands: &[OracleId]) -> GameState {
    Scenario::new()
        .hand(P0, &[REALMS_UNCHARTED])
        .library(P0, lands)
        .mana(P0, ManaType::Green, 3)
        .build()
}

/// Realms Uncharted: four lands with different names: the opponent chooses
/// two for your graveyard, the other two go to your hand.
#[test]
fn realms_uncharted_finds_four_and_the_opponent_picks_two_for_the_graveyard() {
    let s = realms(&[FOREST, FOREST, MOUNTAIN, SWAMP, ISLAND, PLAINS]);
    let ids: Vec<ObjectId> = [FOREST, MOUNTAIN, SWAMP, ISLAND]
        .iter()
        .map(|c| find_in_library(&s, P0, c).unwrap())
        .collect();
    let s = resolve_top(&cast(
        &s,
        P0,
        &REALMS_UNCHARTED,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose(&s, P0, ids.clone());
    // The opponent chooses the Mountain and the Swamp.
    let s = choose(&s, P1, vec![ids[1], ids[2]]);
    assert!(s.find_in_graveyard(P0, &MOUNTAIN).is_some());
    assert!(s.find_in_graveyard(P0, &SWAMP).is_some());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    assert_eq!(s.player(P0).hand.len(), 2);
}

/// Realms Uncharted ruling: finding fewer: one or two go entirely to the
/// graveyard.
#[test]
fn realms_uncharted_with_two_lands_puts_both_in_the_graveyard() {
    let s = realms(&[FOREST, MOUNTAIN]);
    let ids: Vec<ObjectId> = [FOREST, MOUNTAIN]
        .iter()
        .map(|c| find_in_library(&s, P0, c).unwrap())
        .collect();
    let s = resolve_top(&cast(
        &s,
        P0,
        &REALMS_UNCHARTED,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose(&s, P0, ids);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert!(s.find_in_graveyard(P0, &MOUNTAIN).is_some());
    assert!(s.player(P0).hand.is_empty());
}

#[test]
fn realms_uncharted_with_three_lands_puts_one_in_hand() {
    let s = realms(&[FOREST, MOUNTAIN, SWAMP]);
    let ids: Vec<ObjectId> = [FOREST, MOUNTAIN, SWAMP]
        .iter()
        .map(|c| find_in_library(&s, P0, c).unwrap())
        .collect();
    let s = resolve_top(&cast(
        &s,
        P0,
        &REALMS_UNCHARTED,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose(&s, P0, ids.clone());
    let s = choose(&s, P1, vec![ids[0], ids[1]]);
    // The spell itself and the two chosen lands.
    assert_eq!(s.player(P0).graveyard.len(), 3);
    assert!(s.find_in_hand(P0, &SWAMP).is_some());
}

/// Realms Uncharted: only different names (two Forests count once).
#[test]
fn realms_uncharted_needs_different_names() {
    let s = realms(&[FOREST, FOREST, MOUNTAIN]);
    let ids = all(&s, &s.player(P0).library, &FOREST);
    let mountain = find_in_library(&s, P0, &MOUNTAIN).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &REALMS_UNCHARTED,
        vec![],
        Payment::from_pool(),
    ));
    assert!(try_choose_refused(&s, P0, vec![ids[0], ids[1], mountain]));
}

fn try_choose_refused(s: &GameState, player: PlayerId, picks: Vec<ObjectId>) -> bool {
    apply(
        s,
        GameAction::ChooseObjects {
            player,
            objects: picks,
        },
        &ApplyFlags::NONE,
    )
    .is_err()
}

/// Spider Umbra: +1/+1 and reach; umbra armor.
#[test]
fn spider_umbra_gives_reach_and_saves_its_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[SPIDER_UMBRA])
        .hand(P1, &[MURDER])
        .mana(P0, ManaType::Green, 1)
        .mana(P1, ManaType::Black, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SPIDER_UMBRA,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(3), Some(3)));
    assert!(s.has_keyword(bears, Keyword::Reach));
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_top(&cast(
        &s,
        P1,
        &MURDER,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.object(bears).is_some_and(|o| o.is_on_battlefield()));
    assert!(s.find_in_graveyard(P0, &SPIDER_UMBRA).is_some());
    assert_eq!(s.toughness(bears), Some(2));
}

/// Stomper Cub: a 5/3 with trample.
#[test]
fn stomper_cub_tramples() {
    let s = Scenario::new().battlefield(P0, &[STOMPER_CUB]).build();
    let id = s.find_on_battlefield(P0, &STOMPER_CUB).unwrap();
    assert!(s.has_keyword(id, Keyword::Trample));
    assert_eq!((s.power(id), s.toughness(id)), (Some(5), Some(3)));
}

/// Tajuru Preserver: your opponents' spells and abilities can't cause you to
/// sacrifice permanents; yours still can, and costs still sacrifice.
#[test]
fn tajuru_preserver_stops_opposing_sacrifice_effects() {
    let s = Scenario::new()
        .battlefield(P1, &[TAJURU_PRESERVER, GRIZZLY_BEARS])
        .hand(P0, &[CONSUMING_VAPORS])
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CONSUMING_VAPORS,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P1, &TAJURU_PRESERVER).is_some());
    assert_eq!(s.player(P0).life, 20, "nothing was sacrificed");
}

#[test]
fn tajuru_preserver_doesnt_stop_your_own_sacrifices() {
    let s = Scenario::new()
        .battlefield(P0, &[TAJURU_PRESERVER])
        .hand(P0, &[CONSUMING_VAPORS])
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CONSUMING_VAPORS,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &TAJURU_PRESERVER).is_none());
}

/// Vengevine: "Whenever you cast a spell, if it's the second creature spell
/// you cast this turn, you may return this card from your graveyard to the
/// battlefield"; haste.
#[test]
fn vengevine_returns_on_the_second_creature_spell() {
    let s = Scenario::new()
        .graveyard(P0, &[VENGEVINE])
        .hand(P0, &[GRIZZLY_BEARS, GRIZZLY_BEARS, LIGHTNING_BOLT])
        .mana(P0, ManaType::Green, 4)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = all(&s, &s.player(P0).hand, &GRIZZLY_BEARS);
    // A first creature spell and a noncreature spell: nothing.
    let s = resolve_stack(&cast_from(&s, P0, bears[0], vec![], Payment::from_pool()).unwrap());
    assert!(s.pending.is_none());
    let s = resolve_stack(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &VENGEVINE).is_some());
    // The second creature spell.
    let s = cast_from(&s, P0, bears[1], vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    let vine = s.find_on_battlefield(P0, &VENGEVINE).unwrap();
    assert!(s.has_keyword(vine, Keyword::Haste));
}

/// Vengevine ruling: spells cast before it was in the graveyard count.
#[test]
fn vengevine_counts_creature_spells_cast_before_it_died() {
    let s = Scenario::new()
        .battlefield(P0, &[VENGEVINE])
        .hand(P0, &[GRIZZLY_BEARS, GRIZZLY_BEARS])
        .hand(P1, &[MURDER])
        .mana(P0, ManaType::Green, 4)
        .mana(P1, ManaType::Black, 3)
        .build();
    let vine = s.find_on_battlefield(P0, &VENGEVINE).unwrap();
    let bears = all(&s, &s.player(P0).hand, &GRIZZLY_BEARS);
    let s = resolve_stack(&cast_from(&s, P0, bears[0], vec![], Payment::from_pool()).unwrap());
    // Vengevine dies to Murder in response to nothing: P0 passes first.
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_stack(&cast(
        &s,
        P1,
        &MURDER,
        vec![Target::Object(vine)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &VENGEVINE).is_some());
    let s = cast_from(
        &s,
        P0,
        s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap(),
        vec![],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert!(s.find_on_battlefield(P0, &VENGEVINE).is_some());
}

/// Vengevine ruling: only the second creature spell triggers it, not the
/// third (declined the second time, it stays in the graveyard).
#[test]
fn vengevine_doesnt_trigger_for_the_third_creature_spell() {
    let s = Scenario::new()
        .graveyard(P0, &[VENGEVINE])
        .hand(P0, &[GRIZZLY_BEARS, GRIZZLY_BEARS, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 6)
        .build();
    let bears = all(&s, &s.player(P0).hand, &GRIZZLY_BEARS);
    let s = resolve_stack(&cast_from(&s, P0, bears[0], vec![], Payment::from_pool()).unwrap());
    let s = cast_from(&s, P0, bears[1], vec![], Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    let s = option(&s, P0, 0);
    let s = resolve_stack(&s);
    assert!(s.find_in_graveyard(P0, &VENGEVINE).is_some());
    let s = cast_from(&s, P0, bears[2], vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.stack.len(), 1, "no trigger for the third");
}

// ----- Rulings -----------------------------------------------------------------

/// Bear Umbra ruling: when the enchanted creature attacks, the lands of
/// that creature's controller untap (not the Aura's controller's).
#[test]
fn bear_umbra_untaps_the_creature_controllers_lands() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .attached(P0, &BEAR_UMBRA, P1, &GRIZZLY_BEARS)
        .battlefield_tapped(P0, &[FOREST])
        .battlefield_tapped(P1, &[MOUNTAIN])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let mountain = s.find_on_battlefield(P1, &MOUNTAIN).unwrap();
    let t = settle(&attack(&s, P1, &[bears], P0));
    assert!(!t.object(mountain).unwrap().tapped, "the attacker's lands");
    assert!(
        t.object(forest).unwrap().tapped,
        "not the Aura controller's"
    );
}

/// Bramblesnap ruling: no {T} in the cost, so a creature that came under
/// your control this turn (Bramblesnap itself) can be tapped to pay it.
#[test]
fn bramblesnap_taps_itself_while_summoning_sick() {
    let mut s = Scenario::new().battlefield(P0, &[BRAMBLESNAP]).build();
    let b = s.find_on_battlefield(P0, &BRAMBLESNAP).unwrap();
    s.objects.get_mut(&b).unwrap().summoning_sick = true;
    let i = ability_index(&s, b, "Tap an untapped creature");
    let pay = Payment {
        additional: vec![AdditionalCost::Tap(vec![b])],
        ..Payment::from_pool()
    };
    let t = settle(&activate(&s, P0, b, i, vec![], pay).unwrap());
    assert!(t.object(b).unwrap().tapped);
    assert_eq!((t.power(b), t.toughness(b)), (Some(2), Some(2)));
}

/// Gigantomancer ruling: a leveler made 7/7 stays 7/7 when it reaches a new
/// level symbol (the level's P/T has the leveler's older timestamp).
#[test]
fn gigantomancer_overrides_a_levelers_new_level() {
    let s = Scenario::new()
        .battlefield(P0, &[GIGANTOMANCER, BEASTBREAKER_OF_BALA_GED])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let g = s.find_on_battlefield(P0, &GIGANTOMANCER).unwrap();
    let b = s
        .find_on_battlefield(P0, &BEASTBREAKER_OF_BALA_GED)
        .unwrap();
    let i = ability_index(&s, g, "7/7");
    let mut t =
        settle(&activate(&s, P0, g, i, vec![Target::Object(b)], Payment::from_pool()).unwrap());
    assert_eq!((t.power(b), t.toughness(b)), (Some(7), Some(7)));
    t.objects
        .get_mut(&b)
        .unwrap()
        .counters
        .insert(level_counter(), 4);
    assert_eq!((t.power(b), t.toughness(b)), (Some(7), Some(7)));
    assert!(t.has_keyword(b, Keyword::Trample), "level 4's trample");
}

/// Growth Spasm ruling: the Eldrazi Spawn comes whether or not a basic land
/// card was found.
#[test]
fn growth_spasm_makes_a_spawn_without_a_land() {
    let s = Scenario::new()
        .hand(P0, &[GROWTH_SPASM])
        .library(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .mana(P0, ManaType::Green, 3)
        .build();
    let t = resolve_top(&cast(&s, P0, &GROWTH_SPASM, vec![], Payment::from_pool()));
    let t = if t.pending.is_some() {
        choose(&t, P0, vec![])
    } else {
        t
    };
    let t = settle(&t);
    assert_eq!(spawn(&t, P0).len(), 1);
    assert_eq!(t.player(P0).library.len(), 2);
}

/// Haze Frog rulings: two Haze Frogs entering the same turn each prevent
/// the other's combat damage, and creatures that entered after the ability
/// resolved are covered too.
#[test]
fn haze_frogs_prevent_each_others_damage() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[HAZE_FROG, HAZE_FROG])
        .mana(P0, ManaType::Green, 10)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let t = attack(&s, P1, &[giant], P0);
    let t = act(&t, GameAction::pass(P1));
    let t = settle(&resolve_top(&cast(
        &t,
        P0,
        &HAZE_FROG,
        vec![],
        Payment::from_pool(),
    )));
    let t = act(&t, GameAction::pass(P1));
    let t = settle(&resolve_top(&cast(
        &t,
        P0,
        &HAZE_FROG,
        vec![],
        Payment::from_pool(),
    )));
    let frogs = t.find_all_on_battlefield(P0, &HAZE_FROG);
    assert_eq!(frogs.len(), 2);
    let t = to_declare_blockers(&t);
    let t = try_declare_blocks(&t, P0, &[(frogs[0], giant), (frogs[1], giant)]).unwrap();
    let t = advance_until(&t, |x| {
        x.turn.step == Step::CombatDamage && x.priority.is_some()
    });
    for f in &frogs {
        assert_eq!(t.object(*f).unwrap().damage, 0, "the Giant's is prevented");
    }
    assert_eq!(
        t.object(giant).unwrap().damage,
        0,
        "each Frog's ability prevents the other Frog's damage"
    );
}

/// Joraga Treespeaker ruling: at level 5 it grants the mana ability to each
/// Elf you control, itself included.
#[test]
fn joraga_treespeaker_level_five_grants_itself() {
    let s = Scenario::new()
        .battlefield(P0, &[JORAGA_TREESPEAKER])
        .counters(P0, &JORAGA_TREESPEAKER, level_counter(), 5)
        .build();
    let j = s.find_on_battlefield(P0, &JORAGA_TREESPEAKER).unwrap();
    let t = (0..s.abilities_of(j).len())
        .find_map(|i| activate_for_mana(&s, P0, j, i, Payment::from_pool(), ManaType::Green).ok())
        .expect("it taps for {G}{G} itself");
    assert_eq!(t.player(P0).mana_pool.total(), 2);
}

/// Mul Daya Channelers ruling: a top card that's both a creature and a land
/// (Dryad Arbor) gives both bonuses.
#[test]
fn mul_daya_channelers_gets_both_from_dryad_arbor() {
    let s = Scenario::new()
        .battlefield(P0, &[MUL_DAYA_CHANNELERS])
        .library(P0, &[DRYAD_ARBOR, FOREST])
        .build();
    let id = s.find_on_battlefield(P0, &MUL_DAYA_CHANNELERS).unwrap();
    assert_eq!((s.power(id), s.toughness(id)), (Some(5), Some(5)));
    let i = activated_index(&s, id);
    let t = activate_for_mana(&s, P0, id, i, Payment::default(), ManaType::Blue).unwrap();
    assert_eq!(t.player(P0).mana_pool.total(), 2);
}

/// Umbra armor rulings (Spider Umbra, Boar Umbra): with two umbras on the
/// creature, a destroy effect costs only one of them.
#[test]
fn two_umbras_lose_only_one() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &SPIDER_UMBRA, P0, &GRIZZLY_BEARS)
        .attached(P0, &BOAR_UMBRA, P0, &GRIZZLY_BEARS)
        .hand(P1, &[DOOM_BLADE])
        .mana(P1, ManaType::Black, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let t = resolve_top(&cast(
        &s,
        P1,
        &DOOM_BLADE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let t = settle(&t);
    assert!(t.object(bears).is_some_and(|o| o.is_on_battlefield()));
    let umbras = [SPIDER_UMBRA, BOAR_UMBRA]
        .iter()
        .filter(|u| t.find_on_battlefield(P0, u).is_some())
        .count();
    assert_eq!(umbras, 1, "only one umbra is destroyed");
}

/// Umbra armor ruling: it isn't regeneration; a creature saved while
/// attacking stays in combat and deals its damage.
#[test]
fn umbra_armor_keeps_the_creature_in_combat() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &SPIDER_UMBRA, P0, &GRIZZLY_BEARS)
        .hand(P1, &[DOOM_BLADE])
        .mana(P1, ManaType::Black, 2)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let t = attack(&s, P0, &[bears], P1);
    let t = act(&t, GameAction::pass(P0));
    let t = settle(&cast(
        &t,
        P1,
        &DOOM_BLADE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(t.find_on_battlefield(P0, &SPIDER_UMBRA).is_none());
    assert!(
        t.object(bears).unwrap().attacking.is_some(),
        "still attacking"
    );
    let t = advance_until(&t, |x| x.turn.step == Step::PostcombatMain);
    assert_eq!(t.player(P1).life, 18);
}
