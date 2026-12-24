//! Behaviour tests for the multicolor Apocalypse (APC) cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// P0 casts `card` from the pool and it resolves up to its first
/// decision.
fn choices_cast(s: &GameState, card: &OracleId, targets: Vec<Target>) -> GameState {
    resolve_top(&cast(s, P0, card, targets, Payment::from_pool()))
}

// ----- Guided Passage -----

/// The opponent chooses one creature card, one land card and one other from
/// the whole library; ruling: a kind with no card is skipped.
#[test]
fn guided_passage_takes_what_an_opponent_chooses() {
    let s = pool_for(Scenario::new(), P0, "{G}{U}{R}")
        .hand(P0, &[GUIDED_PASSAGE])
        .library(P0, &[GRIZZLY_BEARS, HILL_GIANT, FOREST, ISLAND, SOL_RING])
        .build();
    let find = |c: &OracleId| find_in_library(&s, P0, c).unwrap();
    let (bears, island) = (find(&GRIZZLY_BEARS), find(&ISLAND));
    let s = choices_cast(&s, &GUIDED_PASSAGE, vec![]);
    assert!(s.visible_to(bears, P1), "the library is revealed");
    let s = choose(&s, P1, vec![bears]);
    let s = choose(&s, P1, vec![island]);
    assert!(s.pending.is_none());
    assert_eq!(s.player(P0).hand.len(), 3);
    for c in [&GRIZZLY_BEARS, &ISLAND, &SOL_RING] {
        assert!(s.find_in_hand(P0, c).is_some());
    }
    let only_lands = pool_for(Scenario::new(), P0, "{G}{U}{R}")
        .hand(P0, &[GUIDED_PASSAGE])
        .library(P0, &[FOREST])
        .build();
    let s = choices_cast(&only_lands, &GUIDED_PASSAGE, vec![]);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

// ----- Squee's Revenge -----

/// Two cards for each flip if every flip is won, else nothing; choosing 0
/// draws none.
#[test]
fn squees_revenge_draws_only_when_every_flip_is_won() {
    let drawn = |seed: u64, number: usize| {
        let s = pool_for(Scenario::new(), P0, "{1}{U}{R}")
            .seed(seed)
            .hand(P0, &[SQUEES_REVENGE])
            .unknown_library(P0, 10)
            .build();
        let s = option(&choices_cast(&s, &SQUEES_REVENGE, vec![]), P0, number);
        assert!(s.pending.is_none());
        s.player(P0).hand.len()
    };
    let mut results: Vec<usize> = (0..30).map(|seed| drawn(seed, 2)).collect();
    results.sort_unstable();
    results.dedup();
    assert_eq!(results, vec![0, 4]);
    assert_eq!(drawn(0, 0), 0);
}

fn on_battlefield(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn to_blockers(s: &GameState) -> GameState {
    advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    })
}

/// P0 casts Captain's Maneuver with `x` from `from` to `to`.
fn maneuver(s: &GameState, x: u32, from: Target, to: Target) -> Result<GameState, InvalidAction> {
    let card = s.find_in_hand(P0, &CAPTAINS_MANEUVER).unwrap();
    let action = GameAction::cast(P0, card)
        .targets(vec![from, to])
        .x(x)
        .payment(Payment::from_pool())
        .build();
    apply(s, action, &ApplyFlags::NONE)
}

fn maneuver_scenario() -> GameState {
    Scenario::new()
        .hand(P0, &[CAPTAINS_MANEUVER, LIGHTNING_BOLT, SHOCK])
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Red, 6)
        .build()
}

#[test]
fn captains_maneuver_moves_the_next_x_damage() {
    let s = maneuver_scenario();
    let giant = on_battlefield(&s, P0, &HILL_GIANT);
    let (me, you) = (Target::Player(P0), Target::Player(P1));
    assert!(maneuver(&s, 2, me, me).is_err(), "another target");
    let s = resolve_top(&maneuver(&s, 2, Target::Object(giant), you).unwrap());
    let t = vec![Target::Object(giant)];
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        t.clone(),
        Payment::from_pool(),
    ));
    assert_eq!(s.object(giant).unwrap().damage, 1);
    assert_eq!(s.player(P1).life, 18);
}

#[test]
fn captains_maneuver_does_nothing_once_the_second_target_is_gone() {
    let s = maneuver_scenario();
    let bears = Target::Object(on_battlefield(&s, P1, &GRIZZLY_BEARS));
    let me = Target::Player(P0);
    let s = resolve_top(&maneuver(&s, 3, me, bears).unwrap());
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![bears],
        Payment::from_pool(),
    ));
    let s = resolve_top(&cast(&s, P0, &SHOCK, vec![me], Payment::from_pool()));
    assert_eq!(s.player(P0).life, 18);
}

#[test]
fn putrid_warrior_changes_every_life_total() {
    let life = |mode: usize| {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[PUTRID_WARRIOR])
            .battlefield(P1, &[HILL_GIANT])
            .build();
        let warrior = on_battlefield(&s, P0, &PUTRID_WARRIOR);
        let giant = on_battlefield(&s, P1, &HILL_GIANT);
        let s = to_blockers(&attack(&s, P0, &[warrior], P1));
        // Damage to a creature counts too.
        let s = block(&s, P1, giant, warrior);
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::TriggerMode { .. }))
        });
        let s = resolve_stack(&option(&s, P0, mode));
        (s.player(P0).life, s.player(P1).life)
    };
    assert_eq!(life(0), (19, 19));
    assert_eq!(life(1), (21, 21));
}

fn cards_18_on(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

/// P0 casts `card` from the pool and the stack resolves.
fn cards_18_cast(s: &GameState, card: &OracleId, targets: Vec<Target>) -> GameState {
    resolve_stack(&cast(s, P0, card, targets, Payment::from_pool()))
}

fn cards_18_half(
    s: &GameState,
    card: &OracleId,
    half: SplitHalf,
    targets: Vec<Target>,
) -> Result<GameState, InvalidAction> {
    let id = s.find_in_hand(P0, card).unwrap();
    try_cast_half(s, P0, id, half, targets, 0).map(|s| resolve_stack(&s))
}

/// P0 activates the ability of `source` that `fragment` names and it
/// resolves.
fn cards_18_use(
    s: &GameState,
    source: ObjectId,
    fragment: &str,
    targets: Vec<Target>,
) -> GameState {
    let i = ability_index(s, source, fragment);
    resolve_stack(&activate(s, P0, source, i, targets, Payment::from_pool()).unwrap())
}

fn cards_18_pt(s: &GameState, id: ObjectId) -> (i32, i32) {
    (s.power(id).unwrap(), s.toughness(id).unwrap())
}

#[test]
fn jungle_barrier_draws_on_entering_and_cannot_attack() {
    let s = pool_for(Scenario::new(), P0, "{2}{G}{U}")
        .hand(P0, &[JUNGLE_BARRIER])
        .unknown_library(P0, 3)
        .build();
    let s = cards_18_cast(&s, &JUNGLE_BARRIER, vec![]);
    assert_eq!(s.player(P0).hand.len(), 1);
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[JUNGLE_BARRIER])
        .build();
    let wall = cards_18_on(&s, P0, &JUNGLE_BARRIER);
    let attack = GameAction::declare_attackers(
        P0,
        vec![AttackDeclaration {
            attacker: wall,
            target: AttackTarget::Player(P1),
        }],
    )
    .build();
    assert!(apply(&s, attack, &ApplyFlags::NONE).is_err());
}

/// Each clause counts its own land type.
#[test]
fn last_stand_counts_each_land_type() {
    let s = pool_for(Scenario::new(), P0, "{W}{U}{B}{R}{G}")
        .hand(P0, &[LAST_STAND])
        .battlefield(P0, &[SWAMP, SWAMP, MOUNTAIN, MOUNTAIN, MOUNTAIN, FOREST])
        .battlefield(P0, &[FOREST, FOREST, PLAINS, ISLAND, ISLAND])
        .battlefield(P1, &[HILL_GIANT, SWAMP])
        .library(P0, &[GRIZZLY_BEARS, SOL_RING, FOREST])
        .build();
    let giant = cards_18_on(&s, P1, &HILL_GIANT);
    assert!(
        try_cast(
            &s,
            P0,
            &LAST_STAND,
            vec![Target::Player(P0), Target::Object(giant)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = cards_18_cast(
        &s,
        &LAST_STAND,
        vec![Target::Player(P1), Target::Object(giant)],
    );
    // Two cards drawn, then both discarded without a choice.
    assert!(s.pending.is_none(), "{:?}", s.pending);
    assert_eq!(s.player(P1).life, 16);
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert_eq!(s.player(P0).life, 22);
    assert_eq!(s.player(P0).hand.len(), 0);
    assert_eq!(s.player(P0).library.len(), 1);
    let saprolings = s
        .permanents()
        .filter(|o| o.card.name == "Saproling Token")
        .count();
    assert_eq!(saprolings, 3);
}

#[test]
fn llanowar_dead_adds_black() {
    let s = Scenario::new().battlefield(P0, &[LLANOWAR_DEAD]).build();
    let dead = cards_18_on(&s, P0, &LLANOWAR_DEAD);
    let i = s
        .abilities_of(dead)
        .iter()
        .position(|a| matches!(a, Ability::Activated(a) if a.mana_ability))
        .unwrap();
    let s = activate(&s, P0, dead, i, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.player(P0).mana_pool.total(), 1);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Black), 1);
}

/// Each use prevents 1 damage, and costs 2 life.
#[test]
fn martyrs_tomb_prevents_one_damage_for_two_life() {
    let s = Scenario::new()
        .battlefield(P0, &[MARTYRS_TOMB, RAZORFIN_HUNTER, GRIZZLY_BEARS])
        .build();
    let tomb = cards_18_on(&s, P0, &MARTYRS_TOMB);
    let bears = cards_18_on(&s, P0, &GRIZZLY_BEARS);
    let hunter = cards_18_on(&s, P0, &RAZORFIN_HUNTER);
    let s = cards_18_use(&s, tomb, "Prevent", vec![Target::Object(bears)]);
    assert_eq!(s.player(P0).life, 18);
    let s = cards_18_use(&s, hunter, "1 damage", vec![Target::Object(bears)]);
    assert_eq!(s.object(bears).unwrap().damage, 0);
    let s = cards_18_use(&s, tomb, "Prevent", vec![Target::Object(hunter)]);
    assert_eq!(s.player(P0).life, 16);
}

#[test]
fn minotaur_illusionist_shrouds_and_throws_itself() {
    let s = pool_for(Scenario::new(), P0, "{1}{U}{R}")
        .battlefield(P0, &[MINOTAUR_ILLUSIONIST])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let minotaur = cards_18_on(&s, P0, &MINOTAUR_ILLUSIONIST);
    let giant = cards_18_on(&s, P1, &HILL_GIANT);
    let shrouded = cards_18_use(&s, minotaur, "shroud", vec![]);
    assert!(shrouded.has_keyword(minotaur, Keyword::Shroud));
    let thrown = cards_18_use(&s, minotaur, "damage equal", vec![Target::Object(giant)]);
    assert!(
        thrown
            .find_on_battlefield(P0, &MINOTAUR_ILLUSIONIST)
            .is_none()
    );
    assert!(thrown.find_on_battlefield(P1, &HILL_GIANT).is_none());
}

#[test]
fn overgrown_estate_gains_three_for_a_land() {
    let s = Scenario::new()
        .battlefield(P0, &[OVERGROWN_ESTATE, FOREST])
        .battlefield(P1, &[SWAMP])
        .build();
    let estate = cards_18_on(&s, P0, &OVERGROWN_ESTATE);
    let forest = cards_18_on(&s, P0, &FOREST);
    let i = ability_index(&s, estate, "gain 3");
    let pay = |land| Payment {
        additional: vec![AdditionalCost::Sacrifice(land)],
        ..Payment::from_pool()
    };
    let swamp = cards_18_on(&s, P1, &SWAMP);
    assert!(activate(&s, P0, estate, i, vec![], pay(swamp)).is_err());
    let s = resolve_stack(&activate(&s, P0, estate, i, vec![], pay(forest)).unwrap());
    assert_eq!(s.player(P0).life, 23);
    assert!(s.find_on_battlefield(P0, &FOREST).is_none());
    assert!(s.find_on_battlefield(P1, &SWAMP).is_some());
    assert!(activate(&s, P0, estate, i, vec![], Payment::from_pool()).is_err());
}

/// Artifacts, creatures and enchantments up to X go, tokens at mana value 0;
/// lands stay.
#[test]
fn pernicious_deed_destroys_up_to_x() {
    let s = Scenario::new()
        .mana(P0, ManaType::Colorless, 2)
        .battlefield(P0, &[PERNICIOUS_DEED, FOREST, SOL_RING])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .build();
    let deed = cards_18_on(&s, P0, &PERNICIOUS_DEED);
    let i = ability_index(&s, deed, "mana value X");
    let s = resolve_stack(&activate_x(&s, P0, deed, i, vec![], Payment::from_pool(), 2).unwrap());
    assert!(s.find_on_battlefield(P0, &SOL_RING).is_none());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
    assert!(s.find_in_graveyard(P0, &PERNICIOUS_DEED).is_some());
}

#[test]
fn powerstone_minefield_damages_attackers_and_blockers() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[POWERSTONE_MINEFIELD, HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let giant = cards_18_on(&s, P0, &HILL_GIANT);
    let bears = cards_18_on(&s, P1, &GRIZZLY_BEARS);
    let s = resolve_stack(&attack(&s, P0, &[giant], P1));
    assert_eq!(s.object(giant).unwrap().damage, 2);
    let s = to_blockers(&s);
    let s = resolve_stack(&block(&s, P1, bears, giant));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(s.object(giant).unwrap().damage, 2);
}

/// 4 damage, then one of four to hand and the other three under the library
/// in the order chosen.
#[test]
fn prophetic_bolt_damages_and_digs() {
    let s = pool_for(Scenario::new(), P0, "{3}{U}{R}")
        .hand(P0, &[PROPHETIC_BOLT])
        .library(P0, &[GRIZZLY_BEARS, HILL_GIANT, FOREST, ISLAND, SOL_RING])
        .build();
    let find = |c: &OracleId| find_in_library(&s, P0, c).unwrap();
    let (bears, giant, forest, island) = (
        find(&GRIZZLY_BEARS),
        find(&HILL_GIANT),
        find(&FOREST),
        find(&ISLAND),
    );
    let s = choices_cast(&s, &PROPHETIC_BOLT, vec![Target::Player(P1)]);
    assert_eq!(s.player(P1).life, 16);
    let s = choose(&s, P0, vec![forest]);
    let s = choose(&s, P0, vec![island, bears, giant]);
    assert!(s.pending.is_none(), "{:?}", s.pending);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    let library = &s.player(P0).library;
    assert_eq!(library.len(), 4);
    assert_eq!(s.object(library[0]).unwrap().card.name, "Sol Ring");
    assert_eq!(s.object(library[3]).unwrap().card.name, "Hill Giant");
}

/// The granted ability is the creature's: it deals the damage and its
/// controller draws. It can't target a creature.
#[test]
fn quicksilver_dagger_grants_a_ping_and_a_draw() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &QUICKSILVER_DAGGER, P0, &GRIZZLY_BEARS)
        .unknown_library(P0, 3)
        .build();
    let bears = cards_18_on(&s, P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, bears, "You draw a card");
    assert!(
        activate(
            &s,
            P0,
            bears,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = cards_18_use(&s, bears, "You draw a card", vec![Target::Player(P1)]);
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert!(s.object(bears).unwrap().tapped);
}

#[test]
fn razorfin_hunter_pings() {
    let s = Scenario::new().battlefield(P0, &[RAZORFIN_HUNTER]).build();
    let hunter = cards_18_on(&s, P0, &RAZORFIN_HUNTER);
    let s = cards_18_use(&s, hunter, "1 damage", vec![Target::Player(P1)]);
    assert_eq!(s.player(P1).life, 19);
}

/// Life for damage dealt and for damage taken; both when the creature
/// damages itself.
#[test]
fn soul_link_gains_for_damage_dealt_and_taken() {
    let s = Scenario::new()
        .battlefield(P0, &[RAZORFIN_HUNTER])
        .attached(P0, &SOUL_LINK, P0, &RAZORFIN_HUNTER)
        .build();
    let hunter = cards_18_on(&s, P0, &RAZORFIN_HUNTER);
    let dealt = cards_18_use(&s, hunter, "1 damage", vec![Target::Player(P1)]);
    assert_eq!(dealt.player(P0).life, 21);
    let itself = cards_18_use(&s, hunter, "1 damage", vec![Target::Object(hunter)]);
    assert_eq!(itself.player(P0).life, 22);
}

/// A counter for damaging a creature, not a player; regeneration; and the
/// new colour replaces the old ones.
#[test]
fn spiritmonger_grows_regenerates_and_recolours() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SPIRITMONGER])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let monger = cards_18_on(&s, P0, &SPIRITMONGER);
    let giant = cards_18_on(&s, P1, &HILL_GIANT);
    let attacked = attack(&s, P0, &[monger], P1);
    let unblocked = advance_until(&attacked, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(cards_18_pt(&unblocked, monger), (6, 6));
    let blocked = block(&to_blockers(&attacked), P1, giant, monger);
    let after = advance_until(&blocked, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(cards_18_pt(&after, monger), (7, 7));

    let s = pool_for(Scenario::new(), P0, "{B}{G}")
        .battlefield(P0, &[SPIRITMONGER])
        .build();
    let monger = cards_18_on(&s, P0, &SPIRITMONGER);
    let shielded = cards_18_use(&s, monger, "Regenerate", vec![]);
    assert!(shielded.find_on_battlefield(P0, &SPIRITMONGER).is_some());

    let i = ability_index(&s, monger, "color of your choice");
    let chosen = resolve_top(&activate(&s, P0, monger, i, vec![], Payment::from_pool()).unwrap());
    // Blue, in WUBRG order.
    let chosen = option(&chosen, P0, 1);
    assert_eq!(
        chosen.characteristics(monger).unwrap().colors,
        vec![Color::Blue]
    );
}

#[test]
fn squees_embrace_pumps_and_returns_the_card() {
    let s = pool_for(Scenario::new(), P0, "{1}{W}{B}")
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &SQUEES_EMBRACE, P0, &GRIZZLY_BEARS)
        .hand(P0, &[VINDICATE])
        .build();
    let bears = cards_18_on(&s, P0, &GRIZZLY_BEARS);
    assert_eq!(cards_18_pt(&s, bears), (4, 4));
    let s = cards_18_cast(&s, &VINDICATE, vec![Target::Object(bears)]);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P0, &SQUEES_EMBRACE).is_some());
}

#[test]
fn suffocating_blast_counters_and_burns() {
    let s = pool_for(Scenario::new(), P0, "{1}{U}{U}{R}")
        .mana(P0, ManaType::Green, 2)
        .hand(P0, &[GRIZZLY_BEARS, SUFFOCATING_BLAST])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let giant = cards_18_on(&s, P1, &HILL_GIANT);
    let paid = Payment::from_pool();
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], paid.clone());
    let spell = s.stack[0].source_object();
    assert!(
        try_cast(
            &s,
            P0,
            &SUFFOCATING_BLAST,
            vec![Target::Object(spell)],
            paid.clone()
        )
        .is_err()
    );
    let s = cards_18_cast(
        &s,
        &SUFFOCATING_BLAST,
        vec![Target::Object(spell), Target::Object(giant)],
    );
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
}

#[test]
fn temporal_spring_puts_a_permanent_on_top() {
    let s = pool_for(Scenario::new(), P0, "{1}{G}{U}")
        .hand(P0, &[TEMPORAL_SPRING])
        .battlefield(P1, &[FOREST])
        .library(P1, &[ISLAND])
        .build();
    let forest = cards_18_on(&s, P1, &FOREST);
    let s = cards_18_cast(&s, &TEMPORAL_SPRING, vec![Target::Object(forest)]);
    let top = s.player(P1).library[0];
    assert_eq!(s.object(top).unwrap().card.name, "Forest");
}

#[test]
fn vindicate_destroys_a_land() {
    let s = pool_for(Scenario::new(), P0, "{1}{W}{B}")
        .hand(P0, &[VINDICATE])
        .battlefield(P1, &[FOREST])
        .build();
    let forest = cards_18_on(&s, P1, &FOREST);
    let s = cards_18_cast(&s, &VINDICATE, vec![Target::Object(forest)]);
    assert!(s.find_in_graveyard(P1, &FOREST).is_some());
}

#[test]
fn yavimayas_embrace_steals_and_pumps() {
    let s = pool_for(Scenario::new(), P0, "{5}{G}{U}{U}")
        .hand(P0, &[YAVIMAYAS_EMBRACE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let bears = cards_18_on(&s, P1, &GRIZZLY_BEARS);
    let s = cards_18_cast(&s, &YAVIMAYAS_EMBRACE, vec![Target::Object(bears)]);
    assert_eq!(cards_18_on(&s, P0, &GRIZZLY_BEARS), bears);
    assert_eq!(cards_18_pt(&s, bears), (4, 4));
    assert!(s.has_keyword(bears, Keyword::Trample));
}

#[test]
fn fire_ice_divides_damage_or_taps_and_draws() {
    let s = pool_for(Scenario::new(), P0, "{1}{U}{R}")
        .hand(P0, &[FIRE_ICE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .unknown_library(P0, 3)
        .build();
    let bears = cards_18_on(&s, P1, &GRIZZLY_BEARS);
    let split = vec![Target::Object(bears), Target::Player(P1)];
    let fired = cards_18_half(&s, &FIRE_ICE, SplitHalf::Left, split).unwrap();
    assert_eq!(fired.player(P1).life, 19);
    assert_eq!(fired.object(bears).unwrap().damage, 1);
    let both = vec![Target::Player(P1); 2];
    let fired = cards_18_half(&s, &FIRE_ICE, SplitHalf::Left, both).unwrap();
    assert_eq!(fired.player(P1).life, 18);
    let iced = cards_18_half(&s, &FIRE_ICE, SplitHalf::Right, vec![Target::Object(bears)]).unwrap();
    assert!(iced.object(bears).unwrap().tapped);
    assert_eq!(iced.player(P0).hand.len(), 1);
}

#[test]
fn illusion_reality_recolours_or_destroys_an_artifact() {
    let s = pool_for(Scenario::new(), P0, "{2}{G}{U}")
        .hand(P0, &[ILLUSION_REALITY])
        .battlefield(P1, &[GRIZZLY_BEARS, SOL_RING])
        .build();
    let bears = cards_18_on(&s, P1, &GRIZZLY_BEARS);
    let ring = cards_18_on(&s, P1, &SOL_RING);
    let illusion = cards_18_half(
        &s,
        &ILLUSION_REALITY,
        SplitHalf::Left,
        vec![Target::Object(bears)],
    )
    .unwrap();
    // Red, in WUBRG order.
    let illusion = option(&illusion, P0, 3);
    assert_eq!(
        illusion.characteristics(bears).unwrap().colors,
        vec![Color::Red]
    );
    assert!(
        cards_18_half(
            &s,
            &ILLUSION_REALITY,
            SplitHalf::Right,
            vec![Target::Object(bears)]
        )
        .is_err()
    );
    let real = cards_18_half(
        &s,
        &ILLUSION_REALITY,
        SplitHalf::Right,
        vec![Target::Object(ring)],
    )
    .unwrap();
    assert!(real.find_in_graveyard(P1, &SOL_RING).is_some());
}

/// Life: your lands become 1/1 creatures that are still lands; Death: the
/// creature returns and you lose its mana value.
#[test]
fn life_death_animates_lands_or_reanimates() {
    let s = pool_for(Scenario::new(), P0, "{1}{B}{G}")
        .hand(P0, &[LIFE_DEATH])
        .battlefield(P0, &[FOREST])
        .battlefield(P1, &[SWAMP])
        .graveyard(P0, &[HILL_GIANT])
        .graveyard(P1, &[GRIZZLY_BEARS])
        .build();
    let forest = cards_18_on(&s, P0, &FOREST);
    let swamp = cards_18_on(&s, P1, &SWAMP);
    let lived = cards_18_half(&s, &LIFE_DEATH, SplitHalf::Left, vec![]).unwrap();
    assert_eq!(cards_18_pt(&lived, forest), (1, 1));
    assert!(
        lived
            .characteristics(forest)
            .unwrap()
            .types
            .contains(&CardType::Land)
    );
    assert!(lived.power(swamp).is_none());
    let giant = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    let bears = s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        cards_18_half(
            &s,
            &LIFE_DEATH,
            SplitHalf::Right,
            vec![Target::Object(bears)]
        )
        .is_err()
    );
    let died = cards_18_half(
        &s,
        &LIFE_DEATH,
        SplitHalf::Right,
        vec![Target::Object(giant)],
    )
    .unwrap();
    assert!(died.find_on_battlefield(P0, &HILL_GIANT).is_some());
    assert_eq!(died.player(P0).life, 16);
}

#[test]
fn night_day_shrinks_one_or_pumps_a_side() {
    let s = pool_for(Scenario::new(), P0, "{2}{W}{B}")
        .hand(P0, &[NIGHT_DAY])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let bears = cards_18_on(&s, P0, &GRIZZLY_BEARS);
    let giant = cards_18_on(&s, P1, &HILL_GIANT);
    let night =
        cards_18_half(&s, &NIGHT_DAY, SplitHalf::Left, vec![Target::Object(giant)]).unwrap();
    assert_eq!(cards_18_pt(&night, giant), (2, 2));
    let day = cards_18_half(&s, &NIGHT_DAY, SplitHalf::Right, vec![Target::Player(P0)]).unwrap();
    assert_eq!(cards_18_pt(&day, bears), (3, 3));
    assert_eq!(cards_18_pt(&day, giant), (3, 3));
}

/// Order exiles only an attacker; Chaos stops blocks, also by creatures
/// that arrive later.
#[test]
fn order_chaos_exiles_an_attacker_or_stops_blocks() {
    let order = pool_for(Scenario::new(), P0, "{3}{W}")
        .hand(P0, &[ORDER_CHAOS])
        .battlefield(P0, &[HILL_GIANT]);
    let main = order.clone().build();
    let giant = cards_18_on(&main, P0, &HILL_GIANT);
    assert!(
        cards_18_half(
            &main,
            &ORDER_CHAOS,
            SplitHalf::Left,
            vec![Target::Object(giant)]
        )
        .is_err()
    );
    let base = order.step(Step::DeclareAttackers).build();
    let giant = cards_18_on(&base, P0, &HILL_GIANT);
    let attacked = attack(&base, P0, &[giant], P1);
    let ordered = cards_18_half(
        &attacked,
        &ORDER_CHAOS,
        SplitHalf::Left,
        vec![Target::Object(giant)],
    )
    .unwrap();
    assert!(ordered.find_on_battlefield(P0, &HILL_GIANT).is_none());
    assert!(ordered.exile.len() == 1);

    let s = pool_for(Scenario::new(), P0, "{2}{R}")
        .hand(P0, &[ORDER_CHAOS])
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let giant = cards_18_on(&s, P0, &HILL_GIANT);
    let bears = cards_18_on(&s, P1, &GRIZZLY_BEARS);
    let s = cards_18_half(&s, &ORDER_CHAOS, SplitHalf::Right, vec![]).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = to_blockers(&attack(&s, P0, &[giant], P1));
    let block = GameAction::declare_blockers(
        P1,
        vec![BlockDeclaration {
            blocker: bears,
            attacker: giant,
        }],
    )
    .build();
    assert!(apply(&s, block, &ApplyFlags::NONE).is_err());
}

// ----- Gold cards -----

fn cards_17_pt(s: &GameState, id: ObjectId) -> (i32, i32) {
    (s.power(id).unwrap(), s.toughness(id).unwrap())
}

fn cards_17_count(s: &GameState, p: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == p && o.card.name == name)
        .count()
}

fn cards_17_cast(s: &GameState, card: &OracleId, targets: Vec<Target>) -> GameState {
    resolve_top(&cast(s, P0, card, targets, Payment::from_pool()))
}

#[test]
fn aether_mutation_bounces_and_makes_saprolings_for_the_mana_value() {
    let s = pool_for(Scenario::new(), P0, "{3}{G}{U}")
        .hand(P0, &[AETHER_MUTATION])
        .battlefield(P1, &[FUNGAL_SHAMBLER])
        .build();
    let beast = s.find_on_battlefield(P1, &FUNGAL_SHAMBLER).unwrap();
    let s = cards_17_cast(&s, &AETHER_MUTATION, vec![Target::Object(beast)]);
    assert!(s.find_in_hand(P1, &FUNGAL_SHAMBLER).is_some());
    assert_eq!(cards_17_count(&s, P0, "Saproling Token"), 7);
}

#[test]
fn consume_strength_needs_two_different_creatures() {
    let s = pool_for(Scenario::new(), P0, "{1}{B}{G}")
        .hand(P0, &[CONSUME_STRENGTH])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let same = vec![Target::Object(mine), Target::Object(mine)];
    assert!(try_cast(&s, P0, &CONSUME_STRENGTH, same, Payment::from_pool()).is_err());
    let s = cards_17_cast(
        &s,
        &CONSUME_STRENGTH,
        vec![Target::Object(mine), Target::Object(theirs)],
    );
    assert_eq!(cards_17_pt(&s, mine), (4, 4));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
}

/// Rule 608.2b: "another target creature" is still another one once the first
/// is gone.
#[test]
fn consume_strength_still_shrinks_when_the_first_target_is_gone() {
    let s = pool_for(pool_for(Scenario::new(), P0, "{1}{B}{G}"), P0, "{2}{B}")
        .hand(P0, &[CONSUME_STRENGTH, DARK_BANISHING])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let mine = Target::Object(s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap());
    let theirs = Target::Object(s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap());
    let targets = vec![mine, theirs];
    let s = cast(&s, P0, &CONSUME_STRENGTH, targets, Payment::from_pool());
    let s = cards_17_cast(&s, &DARK_BANISHING, vec![mine]);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
}

#[test]
fn cromat_destroys_only_what_it_is_in_combat_with() {
    let s = Scenario::new()
        .battlefield(P0, &[CROMAT, PLAINS, SWAMP])
        .battlefield(P1, &[GRIZZLY_BEARS, GRIZZLY_BEARS])
        .build();
    let cromat = s.find_on_battlefield(P0, &CROMAT).unwrap();
    let bears = s.find_all_on_battlefield(P1, &GRIZZLY_BEARS);
    let lands = [
        s.find_on_battlefield(P0, &PLAINS).unwrap(),
        s.find_on_battlefield(P0, &SWAMP).unwrap(),
    ];
    let i = ability_index(&s, cromat, "Destroy target");
    let kill = |s: &GameState, bear: ObjectId| {
        activate(
            s,
            P0,
            cromat,
            i,
            vec![Target::Object(bear)],
            Payment::tap(&lands),
        )
    };
    assert!(kill(&s, bears[0]).is_err());
    let combat = attack(&to_declare_attackers(&s), P0, &[cromat], P1);
    let blocks = to_declare_blockers(&combat);
    let blocked = try_declare_blocks(&blocks, P1, &[(bears[0], cromat)]).unwrap();
    assert!(kill(&blocked, bears[1]).is_err());
    let done = resolve_top(&kill(&blocked, bears[0]).unwrap());
    assert!(done.object(bears[0]).is_none());
    // It was blocked: no damage gets through (509.1h).
    let after = advance_until(&done, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(after.player(P1).life, 20);
}

#[test]
fn cromat_flies_regenerates_grows_and_goes_back_on_top() {
    let s = pool_for(Scenario::new(), P0, "{U}{R}{B}{G}{R}{W}{G}{U}{2}{B}")
        .battlefield(P0, &[CROMAT])
        .hand(P0, &[DARK_BANISHING])
        .build();
    let cromat = s.find_on_battlefield(P0, &CROMAT).unwrap();
    let use_it = |s: &GameState, text: &str| {
        let i = ability_index(s, cromat, text);
        resolve_top(&activate(s, P0, cromat, i, vec![], Payment::from_pool()).unwrap())
    };
    let s = use_it(&s, "flying");
    assert!(s.has_keyword(cromat, Keyword::Flying));
    let s = use_it(&s, "Regenerate");
    let s = use_it(&s, "+1/+1");
    assert_eq!(cards_17_pt(&s, cromat), (6, 6));
    let top = use_it(&s, "on top");
    assert!(top.find_on_battlefield(P0, &CROMAT).is_none());
    let first = top.player(P0).library.last().copied();
    let found = find_in_library(&top, P0, &CROMAT);
    assert!(found.is_some() && (first == found || top.player(P0).library.len() == 1));
}

#[test]
fn death_grasp_deals_x_and_gains_x() {
    let s = pool_for(Scenario::new(), P0, "{3}{W}{B}")
        .hand(P0, &[DEATH_GRASP])
        .build();
    let cast = cast_x(
        &s,
        P0,
        &DEATH_GRASP,
        vec![Target::Player(P1)],
        3,
        Payment::from_pool(),
    );
    let s = resolve_top(&cast);
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(s.player(P0).life, 23);
}

#[test]
fn death_mutation_destroys_a_nonblack_creature_and_counts_its_mana_value() {
    let s = pool_for(Scenario::new(), P0, "{6}{B}{G}")
        .hand(P0, &[DEATH_MUTATION])
        .battlefield(P1, &[GRIZZLY_BEARS, DIREGRAF_GHOUL])
        .build();
    let ghoul = s.find_on_battlefield(P1, &DIREGRAF_GHOUL).unwrap();
    let black = vec![Target::Object(ghoul)];
    assert!(try_cast(&s, P0, &DEATH_MUTATION, black, Payment::from_pool()).is_err());
    let bear = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = cards_17_cast(&s, &DEATH_MUTATION, vec![Target::Object(bear)]);
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert_eq!(cards_17_count(&s, P0, "Saproling Token"), 2);
}

#[test]
fn ebony_treefolk_pumps_repeatedly() {
    let s = pool_for(Scenario::new(), P0, "{B}{G}{B}{G}")
        .battlefield(P0, &[EBONY_TREEFOLK])
        .build();
    let id = s.find_on_battlefield(P0, &EBONY_TREEFOLK).unwrap();
    let i = ability_index(&s, id, "+1/+1");
    let once = resolve_top(&activate(&s, P0, id, i, vec![], Payment::from_pool()).unwrap());
    let twice = resolve_top(&activate(&once, P0, id, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(cards_17_pt(&twice, id), (5, 5));
}

#[test]
fn fervent_charge_and_flowstone_charger_change_attackers() {
    let s = Scenario::new()
        .battlefield(P0, &[FERVENT_CHARGE, GRIZZLY_BEARS])
        .build();
    let bear = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&attack(&to_declare_attackers(&s), P0, &[bear], P1));
    assert_eq!(cards_17_pt(&s, bear), (4, 4));

    let s = Scenario::new()
        .battlefield(P0, &[FLOWSTONE_CHARGER])
        .build();
    let beast = s.find_on_battlefield(P0, &FLOWSTONE_CHARGER).unwrap();
    let s = resolve_top(&attack(&to_declare_attackers(&s), P0, &[beast], P1));
    assert_eq!(cards_17_pt(&s, beast), (5, 2));
}

#[test]
fn fungal_shambler_draws_and_makes_the_damaged_opponent_discard() {
    let s = Scenario::new()
        .battlefield(P0, &[FUNGAL_SHAMBLER])
        .hand(P1, &[FOREST])
        .library(P0, &[ISLAND])
        .build();
    let beast = s.find_on_battlefield(P0, &FUNGAL_SHAMBLER).unwrap();
    let s = attack(&to_declare_attackers(&s), P0, &[beast], P1);
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    assert!(s.find_in_graveyard(P1, &FOREST).is_some());
    assert!(s.find_in_hand(P1, &FOREST).is_none());
}

#[test]
fn gaeas_skyfolk_flies() {
    let s = Scenario::new().battlefield(P0, &[GAEAS_SKYFOLK]).build();
    let id = s.find_on_battlefield(P0, &GAEAS_SKYFOLK).unwrap();
    assert!(s.has_keyword(id, Keyword::Flying));
}

#[test]
fn gerrards_verdict_gains_three_per_land_discarded() {
    for (hand, life) in [
        (vec![FOREST, ISLAND], 26),
        (vec![FOREST, GRIZZLY_BEARS], 23),
        (vec![GRIZZLY_BEARS, GRIZZLY_BEARS], 20),
        (vec![FOREST], 23),
        (vec![], 20),
    ] {
        let s = pool_for(Scenario::new(), P0, "{W}{B}")
            .hand(P0, &[GERRARDS_VERDICT])
            .hand(P1, &hand)
            .build();
        let s = cards_17_cast(&s, &GERRARDS_VERDICT, vec![Target::Player(P1)]);
        assert_eq!(s.player(P0).life, life, "{hand:?}");
        assert!(s.player(P1).hand.is_empty());
    }
}

#[test]
fn goblin_legionnaire_shocks_or_prevents() {
    let s = pool_for(Scenario::new(), P0, "{R}{W}")
        .battlefield(P0, &[GOBLIN_LEGIONNAIRE, GOBLIN_LEGIONNAIRE])
        .build();
    let ids = s.find_all_on_battlefield(P0, &GOBLIN_LEGIONNAIRE);
    let damage = ability_index(&s, ids[0], "deals 2 damage");
    let prevent = ability_index(&s, ids[1], "Prevent");
    let shield = activate(
        &s,
        P0,
        ids[1],
        prevent,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    )
    .unwrap();
    let shield = resolve_top(&shield);
    let shock = activate(
        &shield,
        P0,
        ids[0],
        damage,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    )
    .unwrap();
    assert!(shock.find_on_battlefield(P0, &GOBLIN_LEGIONNAIRE).is_none());
    assert_eq!(resolve_top(&shock).player(P1).life, 20);
    let bare = activate(
        &s,
        P0,
        ids[0],
        damage,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    )
    .unwrap();
    assert_eq!(resolve_top(&bare).player(P1).life, 18);
}

#[test]
fn goblin_trenches_trades_a_land_for_two_goblin_soldiers() {
    let s = pool_for(Scenario::new(), P0, "{2}")
        .battlefield(P0, &[GOBLIN_TRENCHES, FOREST])
        .build();
    let id = s.find_on_battlefield(P0, &GOBLIN_TRENCHES).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let i = ability_index(&s, id, "Goblin Soldier");
    let pay = Payment {
        additional: vec![AdditionalCost::Sacrifice(forest)],
        ..Payment::from_pool()
    };
    let s = resolve_top(&activate(&s, P0, id, i, vec![], pay).unwrap());
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert_eq!(cards_17_count(&s, P0, "Goblin Soldier Token"), 2);
}

/// Rulings: with the target illegal on resolution, neither mutation makes a
/// token.
#[test]
fn mutations_with_an_illegal_target_make_no_saprolings() {
    for (card, cost) in [
        (&AETHER_MUTATION, "{3}{G}{U}"),
        (&DEATH_MUTATION, "{6}{B}{G}"),
    ] {
        let s = pool_for(pool_for(Scenario::new(), P0, cost), P0, "{2}{B}")
            .hand(P0, &[card.clone(), DARK_BANISHING])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .build();
        let bear = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
        let target = vec![Target::Object(bear)];
        let first = cast(&s, P0, card, target.clone(), Payment::from_pool());
        let response = cast(&first, P0, &DARK_BANISHING, target, Payment::from_pool());
        let done = resolve_top(&resolve_top(&response));
        assert!(done.stack.is_empty());
        assert_eq!(cards_17_count(&done, P0, "Saproling Token"), 0);
    }
}

/// Death: the life lost is the mana value of the card in the graveyard, not
/// of what it entered as a copy of (Reanimate's ruling).
#[test]
fn death_costs_the_mana_value_of_the_card_in_the_graveyard() {
    let s = pool_for(Scenario::new(), P0, "{1}{B}")
        .hand(P0, &[LIFE_DEATH])
        .battlefield(P0, &[ESSENCE_OF_THE_WILD])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .build();
    let bears = vec![Target::Object(
        s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap(),
    )];
    let s = cards_18_half(&s, &LIFE_DEATH, SplitHalf::Right, bears).unwrap();
    assert_eq!(s.find_all_on_battlefield(P0, &ESSENCE_OF_THE_WILD).len(), 2);
    assert_eq!(s.player(P0).life, 18);
}

/// Rule 709.3b: only the half cast is judged: Thornscape Familiar discounts
/// red Fire, not blue Ice.
#[test]
fn fire_ice_is_discounted_by_the_half_cast() {
    let base = |mana: &str| {
        pool_for(Scenario::new(), P0, mana)
            .hand(P0, &[FIRE_ICE])
            .battlefield(P0, &[THORNSCAPE_FAMILIAR])
            .unknown_library(P0, 3)
            .build()
    };
    let red = base("{R}");
    let both = vec![Target::Player(P1); 2];
    let fired = cards_18_half(&red, &FIRE_ICE, SplitHalf::Left, both).unwrap();
    assert_eq!(fired.player(P1).life, 18);
    let blue = base("{U}");
    let familiar = vec![Target::Object(cards_18_on(&blue, P0, &THORNSCAPE_FAMILIAR))];
    assert!(cards_18_half(&blue, &FIRE_ICE, SplitHalf::Right, familiar).is_err());
}

/// Rules 601.2d / 608.2b: a target that's gone takes its share with it.
#[test]
fn fire_ice_keeps_the_division_when_a_target_is_gone() {
    let s = pool_for(Scenario::new(), P0, "{1}{R}{R}")
        .hand(P0, &[FIRE_ICE, LIGHTNING_BOLT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let bears = Target::Object(cards_18_on(&s, P1, &GRIZZLY_BEARS));
    let id = s.find_in_hand(P0, &FIRE_ICE).unwrap();
    let split = vec![bears, Target::Player(P1)];
    let s = try_cast_half(&s, P0, id, SplitHalf::Left, split, 0).unwrap();
    let s = cards_18_cast(&s, &LIGHTNING_BOLT, vec![bears]);
    let s = resolve_stack(&s);
    assert_eq!(s.player(P1).life, 19);
}

/// Rule 400.7a: a permanent spell recoloured on the stack is that color on
/// the battlefield.
#[test]
fn illusion_recolours_a_creature_spell_and_the_permanent_it_becomes() {
    let s = pool_for(Scenario::new(), P0, "{1}{G}{U}")
        .hand(P0, &[GRIZZLY_BEARS, ILLUSION_REALITY])
        .build();
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let spell = s.stack[0].source_object();
    let s = cards_18_half(
        &s,
        &ILLUSION_REALITY,
        SplitHalf::Left,
        vec![Target::Object(spell)],
    )
    .unwrap();
    let s = resolve_stack(&option(&s, P0, 3)); // Red.
    let bears = cards_18_on(&s, P0, &GRIZZLY_BEARS);
    assert_eq!(s.characteristics(bears).unwrap().colors, vec![Color::Red]);
}

/// Rules 614.9 / 615.7: X of all the damage two attackers deal at once.
#[test]
fn captains_maneuver_moves_x_of_simultaneous_combat_damage() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .hand(P0, &[CAPTAINS_MANEUVER])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Red, 5)
        .build();
    let attackers = [GRIZZLY_BEARS, HILL_GIANT].map(|c| on_battlefield(&s, P1, &c));
    let s = act(&attack(&s, P1, &attackers, P0), GameAction::pass(P1));
    let s = maneuver(&s, 4, Target::Player(P0), Target::Player(P1)).unwrap();
    let mut s = resolve_top(&s);
    s = advance_until(&s, |s| {
        s.turn.step == Step::EndOfCombat
            || (s.turn.step == Step::CombatDamage && s.pending.is_some())
    });
    // Rule 615.7: P0 chooses which damage it applies to first.
    if s.pending.is_some() {
        s = option(&s, P0, 0);
    }
    assert_eq!((s.player(P0).life, s.player(P1).life), (19, 16));
}

/// A card that's both a creature and a land may be chosen as each.
#[test]
fn guided_passage_offers_a_creature_land_as_either() {
    let s = pool_for(Scenario::new(), P0, "{G}{U}{R}")
        .hand(P0, &[GUIDED_PASSAGE])
        .library(P0, &[DRYAD_ARBOR, FOREST, SOL_RING])
        .build();
    let find = |c: &OracleId| find_in_library(&s, P0, c).unwrap();
    let (arbor, forest) = (find(&DRYAD_ARBOR), find(&FOREST));
    // The only creature card is taken; the land is the opponent's choice.
    let s = choices_cast(&s, &GUIDED_PASSAGE, vec![]);
    let both = choose(&s, P1, vec![arbor]);
    assert_eq!(both.player(P0).hand.len(), 2);
    let three = choose(&s, P1, vec![forest]);
    assert_eq!(three.player(P0).hand.len(), 3);
}

/// Rule 400.7: the mana value is the card's in the graveyard, not the
/// permanent's: Clone's 4, not the 2 of what it copies.
#[test]
fn death_loses_the_cards_mana_value_not_the_copys() {
    let s = pool_for(Scenario::new(), P0, "{1}{B}")
        .hand(P0, &[LIFE_DEATH])
        .graveyard(P0, &[CLONE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let clone = vec![Target::Object(s.find_in_graveyard(P0, &CLONE).unwrap())];
    let bears = cards_18_on(&s, P1, &GRIZZLY_BEARS);
    let s = cards_18_half(&s, &LIFE_DEATH, SplitHalf::Right, clone).unwrap();
    let s = choose(&s, P0, vec![bears]);
    assert_eq!(s.player(P0).life, 16);
}

/// The same for "that card's mana value", and with nothing to choose as it
/// enters (Essence of the Wild, mana value 6).
#[test]
fn reanimating_a_copy_counts_the_cards_mana_value() {
    for (card, targets_card) in [
        (REANIMATE, CLONE),
        (SHEOLDREDS_RESTORATION, CLONE),
        (REANIMATE, GRIZZLY_BEARS),
        (SHEOLDREDS_RESTORATION, GRIZZLY_BEARS),
    ] {
        let is_clone = targets_card == CLONE;
        let s = pool_for(Scenario::new(), P0, "{3}{B}")
            .hand(P0, std::slice::from_ref(&card))
            .graveyard(P0, std::slice::from_ref(&targets_card))
            .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS]);
        let s = if is_clone {
            s
        } else {
            s.battlefield(P0, &[ESSENCE_OF_THE_WILD])
        }
        .build();
        let dead = s.find_in_graveyard(P0, &targets_card).unwrap();
        let bears = cards_18_on(&s, P1, &GRIZZLY_BEARS);
        let mut s = cards_18_cast(&s, &card, vec![Target::Object(dead)]);
        if is_clone {
            s = choose(&s, P0, vec![bears]);
        }
        let lost = if is_clone { 4 } else { 2 };
        assert_eq!(s.player(P0).life, 20 - lost, "{card} on {targets_card}");
    }
}
