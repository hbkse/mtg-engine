//! Behaviour tests for the blue Apocalypse (APC) cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn colours_on(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

#[test]
fn jaded_response_counters_a_spell_sharing_a_color_with_your_creature() {
    let countered = |mine: &OracleId| {
        let s = Scenario::new()
            .active_player(P1)
            .battlefield(P0, std::slice::from_ref(mine))
            .battlefield(P1, &[GRAY_OGRE])
            .hand(P0, &[JADED_RESPONSE])
            .hand(P1, &[LIGHTNING_BOLT])
            .mana(P0, ManaType::Blue, 2)
            .mana(P1, ManaType::Red, 1)
            .build();
        let face = vec![Target::Player(P0)];
        let s = cast(&s, P1, &LIGHTNING_BOLT, face, Payment::from_pool());
        let bolt = Target::Object(spell_at(&s, 0));
        let s = act(&s, GameAction::pass(P1));
        let s = cast(&s, P0, &JADED_RESPONSE, vec![bolt], Payment::from_pool());
        resolve_stack(&s).player(P0).life == 20
    };
    assert!(countered(&HILL_GIANT));
    // The opponent's red creature doesn't count.
    assert!(!countered(&GRIZZLY_BEARS));
}

#[test]
fn vodalian_mystic_changes_the_color_of_an_instant_or_sorcery_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[VODALIAN_MYSTIC, WHITE_KNIGHT])
        .hand(P0, &[LIGHTNING_BOLT, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 2)
        .build();
    let mystic = colours_on(&s, P0, &VODALIAN_MYSTIC);
    let i = ability_index(&s, mystic, "becomes the color");
    let creature = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let on = vec![Target::Object(spell_at(&creature, 0))];
    assert!(activate(&creature, P0, mystic, i, on, Payment::default()).is_err());

    let face = vec![Target::Player(P1)];
    let s = cast(&s, P0, &LIGHTNING_BOLT, face, Payment::from_pool());
    let bolt = spell_at(&s, 0);
    let on = vec![Target::Object(bolt)];
    let s = resolve_top(&activate(&s, P0, mystic, i, on, Payment::default()).unwrap());
    let s = option(&s, P0, 2);
    assert_eq!(s.characteristics(bolt).unwrap().colors, vec![Color::Black]);
}

#[test]
fn unnatural_selection_sets_the_creature_type_until_end_of_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[UNNATURAL_SELECTION, GOBLIN_PIKER])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let selection = colours_on(&s, P0, &UNNATURAL_SELECTION);
    let piker = colours_on(&s, P0, &GOBLIN_PIKER);
    let i = ability_index(&s, selection, "Choose");
    let on = vec![Target::Object(piker)];
    let s = resolve_top(&activate(&s, P0, selection, i, on, Payment::from_pool()).unwrap());
    let wall = GameAction::ChooseName {
        player: P0,
        name: "Wall".to_string(),
    };
    assert!(apply(&s, wall, &ApplyFlags::NONE).is_err());
    let s = name(&s, P0, "Merfolk");
    let is = |s: &GameState, t: &str| s.characteristics(piker).unwrap().has_subtype(t);
    assert!(is(&s, "Merfolk") && !is(&s, "Goblin") && !is(&s, "Warrior"));
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    assert!(is(&s, "Goblin") && !is(&s, "Merfolk"));
}

/// Pays from the pool, kicked with the kickers at these positions.
fn costs_kick(kickers: &[usize]) -> Payment {
    Payment {
        additional: kickers
            .iter()
            .map(|i| AdditionalCost::KickerAt(*i))
            .collect(),
        ..Payment::from_pool()
    }
}

fn costs_pt(s: &GameState, id: ObjectId) -> (i32, i32) {
    let c = s.characteristics(id).unwrap();
    (c.power.unwrap(), c.toughness.unwrap())
}

/// Ice Cave: the player who didn't cast the spell, its controller or not,
/// may pay the spell's mana cost, colors and the X chosen included, to
/// counter it.
#[test]
fn costs_ice_cave_counters_for_the_mana_cost() {
    let run = |caster: PlayerId, mana: ManaType, n: u32| {
        let other = if caster == P0 { P1 } else { P0 };
        let s = Scenario::new()
            .active_player(caster)
            .battlefield(P0, &[ICE_CAVE])
            .hand(caster, &[BEAR_CUB])
            .mana(caster, ManaType::Green, 2)
            .mana(other, mana, n)
            .build();
        let s = cast(&s, caster, &BEAR_CUB, vec![], Payment::from_pool());
        let s = resolve_top(&s);
        let accept = GameAction::PayCost {
            player: other,
            payment: Some(Payment::from_pool()),
        };
        (
            pay(&s, other, None),
            apply(&s, accept, &ApplyFlags::NONE),
            caster,
        )
    };
    for caster in [P0, P1] {
        let (declined, paid, p) = run(caster, ManaType::Green, 2);
        let declined = resolve_stack(&declined);
        assert!(declined.find_on_battlefield(p, &BEAR_CUB).is_some());
        let paid = paid.unwrap();
        assert!(paid.stack.is_empty());
        assert_eq!(paid.player(p).graveyard.len(), 1);
    }
    // {1}{G} needs green.
    assert!(run(P1, ManaType::Red, 2).1.is_err());
}

/// Ice Cave: a spell's {X} is the value chosen for it.
#[test]
fn costs_ice_cave_pays_the_x_chosen() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[ICE_CAVE])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P1, &[ILLUMINATE])
        .mana(P1, ManaType::Red, 3)
        .mana(P0, ManaType::Red, 2)
        .build();
    let bear = Target::Object(s.find_on_battlefield(P1, &BEAR_CUB).unwrap());
    let s = cast_x(&s, P1, &ILLUMINATE, vec![bear], 2, Payment::from_pool());
    let s = resolve_top(&s);
    let accept = |s: &GameState| {
        apply(
            s,
            GameAction::PayCost {
                player: P0,
                payment: Some(Payment::from_pool()),
            },
            &ApplyFlags::NONE,
        )
    };
    assert!(accept(&s).is_err(), "{{2}}{{R}} takes three");
    let s = Scenario::new().mana(P0, ManaType::Red, 1).add_to(&s);
    assert!(accept(&s).unwrap().stack.is_empty());
}

/// Cetavolver: {1}{R} two counters and first strike, {G} one and trample.
#[test]
fn costs_cetavolver_kickers() {
    let run = |kickers: &[usize]| {
        let s = Scenario::new()
            .hand(P0, &[CETAVOLVER])
            .mana(P0, ManaType::Blue, 3)
            .mana(P0, ManaType::Red, 1)
            .mana(P0, ManaType::Green, 1)
            .build();
        let s = resolve_top(&cast(&s, P0, &CETAVOLVER, vec![], costs_kick(kickers)));
        let id = s.find_on_battlefield(P0, &CETAVOLVER).unwrap();
        let has = |k| s.has_keyword(id, k);
        (
            costs_pt(&s, id).0,
            has(Keyword::FirstStrike),
            has(Keyword::Trample),
        )
    };
    assert_eq!(run(&[]), (1, false, false));
    assert_eq!(run(&[0]), (3, true, false));
    assert_eq!(run(&[1]), (2, false, true));
    assert_eq!(run(&[0, 1]), (4, true, true));
}

fn cards_15_blue_use(
    s: &GameState,
    source: ObjectId,
    fragment: &str,
    targets: Vec<Target>,
) -> Result<GameState, InvalidAction> {
    let i = ability_index(s, source, fragment);
    activate(s, P0, source, i, targets, Payment::from_pool())
}

fn cards_15_blue_mana_ability(s: &GameState, id: ObjectId) -> usize {
    s.abilities_of(id)
        .iter()
        .position(|a| matches!(a, Ability::Activated(a) if a.mana_ability))
        .unwrap()
}

#[test]
fn ceta_disciple_pumps_or_makes_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[CETA_DISCIPLE, HILL_GIANT])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .build();
    let disciple = colours_on(&s, P0, &CETA_DISCIPLE);
    let giant = colours_on(&s, P0, &HILL_GIANT);
    let on = vec![Target::Object(giant)];
    let pumped = resolve_top(&cards_15_blue_use(&s, disciple, "+2/+0", on).unwrap());
    assert_eq!(pumped.power(giant), Some(5));
    let i = cards_15_blue_mana_ability(&s, disciple);
    let s = activate_for_mana(&s, P0, disciple, i, Payment::from_pool(), ManaType::White).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::White), 1);
}

#[test]
fn ceta_sanctuary_draws_one_or_two_then_discards_one() {
    let after = |mine: &[OracleId]| {
        let mut all = vec![CETA_SANCTUARY];
        all.extend_from_slice(mine);
        let s = Scenario::new()
            .turn(2)
            .active_player(P1)
            .step(Step::End)
            .battlefield(P0, &all)
            .hand(P0, &[FOREST])
            .library(P0, &[ISLAND, SWAMP, PLAINS, MOUNTAIN])
            .unknown_library(P1, 3)
            .build();
        let s = advance_until(&s, |s| {
            s.turn.active_player == P0 && s.turn.step == Step::Upkeep
        });
        let mut s = resolve_stack(&s);
        if s.pending.is_some() {
            let card = s.player(P0).hand[0];
            s = choose(&s, P0, vec![card]);
        }
        (s.player(P0).hand.len(), s.player(P0).graveyard.len())
    };
    assert_eq!(after(&[]), (1, 0));
    assert_eq!(after(&[SCATHE_ZOMBIES]), (1, 0));
    assert_eq!(after(&[GOBLIN_PIKER]), (1, 1));
    assert_eq!(after(&[GRIZZLY_BEARS]), (1, 1));
    assert_eq!(after(&[GOBLIN_PIKER, GRIZZLY_BEARS]), (2, 1));
}

#[test]
fn coastal_drake_returns_only_a_kavu() {
    let s = Scenario::new()
        .battlefield(P0, &[COASTAL_DRAKE])
        .battlefield(P1, &[KAVU_SCOUT, GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let drake = colours_on(&s, P0, &COASTAL_DRAKE);
    let bears = colours_on(&s, P1, &GRIZZLY_BEARS);
    let kavu = colours_on(&s, P1, &KAVU_SCOUT);
    assert!(cards_15_blue_use(&s, drake, "Kavu", vec![Target::Object(bears)]).is_err());
    let s = resolve_top(&cards_15_blue_use(&s, drake, "Kavu", vec![Target::Object(kavu)]).unwrap());
    assert!(s.find_in_hand(P1, &KAVU_SCOUT).is_some());
}

#[test]
fn evasive_action_taxes_one_for_each_basic_land_type() {
    let position = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[ISLAND, FOREST, FOREST])
        .hand(P0, &[EVASIVE_ACTION])
        .hand(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 2)
        .mana(P1, ManaType::Green, 2)
        .mana(P1, ManaType::Colorless, 2)
        .build();
    let s = cast(&position, P1, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let bears = vec![Target::Object(spell_at(&s, 0))];
    let s = act(&s, GameAction::pass(P1));
    let s = cast(&s, P0, &EVASIVE_ACTION, bears, Payment::from_pool());
    let s = resolve_top(&s);
    let paid = resolve_stack(&pay(&s, P1, Some(Payment::from_pool())));
    assert!(paid.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
    // Two basic land types (not three lands).
    assert_eq!(paid.player(P1).mana_pool.total(), 0);
    let declined = resolve_stack(&pay(&s, P1, None));
    assert!(declined.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(declined.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
}

fn cards_15_jilt_position() -> GameState {
    Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS, GOBLIN_PIKER])
        .hand(P0, &[JILT])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Colorless, 1)
        .build()
}

#[test]
fn jilt_returns_a_creature_and_when_kicked_damages_another() {
    let s = cards_15_jilt_position();
    let bears = colours_on(&s, P1, &GRIZZLY_BEARS);
    let piker = colours_on(&s, P1, &GOBLIN_PIKER);
    let both = vec![Target::Object(bears), Target::Object(piker)];
    // Unkicked: a single target.
    assert!(try_cast(&s, P0, &JILT, both.clone(), Payment::from_pool()).is_err());
    let one = vec![Target::Object(bears)];
    let plain = resolve_top(&cast(&s, P0, &JILT, one, Payment::from_pool()));
    assert!(plain.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
    assert!(plain.find_on_battlefield(P1, &GOBLIN_PIKER).is_some());

    let card = s.find_in_hand(P0, &JILT).unwrap();
    let kicked = |targets: Vec<Target>| {
        apply(
            &s,
            GameAction::cast(P0, card)
                .targets(targets)
                .payment(Payment {
                    additional: vec![AdditionalCost::Kicker { times: 1 }],
                    ..Payment::from_pool()
                })
                .build(),
            &ApplyFlags::NONE,
        )
    };
    let same = vec![Target::Object(bears), Target::Object(bears)];
    assert!(kicked(same).is_err());
    let done = resolve_top(&kicked(both).unwrap());
    assert!(done.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
    assert!(done.find_in_graveyard(P1, &GOBLIN_PIKER).is_some());
}

#[test]
fn living_airship_regenerates() {
    let s = Scenario::new()
        .battlefield(P0, &[LIVING_AIRSHIP])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let ship = colours_on(&s, P0, &LIVING_AIRSHIP);
    let s = resolve_top(&cards_15_blue_use(&s, ship, "Regenerate", vec![]).unwrap());
    let on = vec![Target::Object(ship)];
    let s = resolve_top(&cast(&s, P0, &LIGHTNING_BOLT, on, Payment::from_pool()));
    assert!(s.find_on_battlefield(P0, &LIVING_AIRSHIP).is_some());
    assert!(s.object(ship).unwrap().tapped);
}

fn cards_15_is_island(s: &GameState, land: ObjectId) -> bool {
    let c = s.characteristics(land).unwrap();
    c.has_subtype("Island") && !c.has_subtype("Forest")
}

#[test]
fn reef_shaman_changes_a_land_until_end_of_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[REEF_SHAMAN, FOREST])
        .unknown_library(P1, 3)
        .build();
    let shaman = colours_on(&s, P0, &REEF_SHAMAN);
    let forest = colours_on(&s, P0, &FOREST);
    let on = vec![Target::Object(forest)];
    let s = cards_15_blue_use(&s, shaman, "basic land type", on).unwrap();
    let s = resolve_top(&s);
    let s = name(&s, P0, "Island");
    assert!(cards_15_is_island(&s, forest));
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    assert!(!cards_15_is_island(&s, forest));
}

#[test]
fn shimmering_mirage_changes_a_land_and_draws() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST])
        .hand(P0, &[SHIMMERING_MIRAGE])
        .library(P0, &[SWAMP])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let forest = colours_on(&s, P0, &FOREST);
    let on = vec![Target::Object(forest)];
    let s = resolve_top(&cast(&s, P0, &SHIMMERING_MIRAGE, on, Payment::from_pool()));
    let s = name(&s, P0, "Island");
    assert!(cards_15_is_island(&s, forest));
    assert!(s.find_in_hand(P0, &SWAMP).is_some());
}

#[test]
fn tidal_courier_takes_the_merfolk_and_flies() {
    let s = Scenario::new()
        .hand(P0, &[TIDAL_COURIER])
        .library(
            P0,
            &[
                MERFOLK_OF_THE_PEARL_TRIDENT,
                GRIZZLY_BEARS,
                HILL_GIANT,
                MERFOLK_OF_THE_PEARL_TRIDENT,
                FOREST,
            ],
        )
        .mana(P0, ManaType::Blue, 8)
        .build();
    let s = cast(&s, P0, &TIDAL_COURIER, vec![], Payment::from_pool());
    let s = resolve_top(&resolve_top(&s));
    let rest: Vec<ObjectId> = [HILL_GIANT, GRIZZLY_BEARS]
        .iter()
        .map(|c| find_in_library(&s, P0, c).unwrap())
        .collect();
    let s = choose(&s, P0, rest);
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.player(P0).library.len(), 3);
    let courier = colours_on(&s, P0, &TIDAL_COURIER);
    let flies = |s: &GameState| s.has_keyword(courier, Keyword::Flying);
    assert!(!flies(&s));
    let s = resolve_top(&cards_15_blue_use(&s, courier, "gains flying", vec![]).unwrap());
    assert!(flies(&s));
}

#[test]
fn whirlpool_rider_reshuffles_your_hand_and_draws_that_many() {
    let s = Scenario::new()
        .hand(P0, &[WHIRLPOOL_RIDER, FOREST, FOREST])
        .hand(P1, &[SWAMP])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = cast(&s, P0, &WHIRLPOOL_RIDER, vec![], Payment::from_pool());
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.player(P0).library.len(), 5);
    assert_eq!(s.player(P1).hand.len(), 1);
}

#[test]
fn whirlpool_drake_reshuffles_when_it_enters_and_when_it_dies() {
    let s = Scenario::new()
        .hand(P0, &[WHIRLPOOL_DRAKE, LIGHTNING_BOLT, FOREST, FOREST])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Blue, 4)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = cast(&s, P0, &WHIRLPOOL_DRAKE, vec![], Payment::from_pool());
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.player(P0).hand.len(), 3);
    assert_eq!(s.player(P0).library.len(), 5);

    // Again when it dies.
    let s = Scenario::new()
        .battlefield(P0, &[WHIRLPOOL_DRAKE])
        .hand(P0, &[LIGHTNING_BOLT, FOREST, FOREST])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Red, 1)
        .build();
    let drake = colours_on(&s, P0, &WHIRLPOOL_DRAKE);
    let on = vec![Target::Object(drake)];
    let s = resolve_stack(&cast(&s, P0, &LIGHTNING_BOLT, on, Payment::from_pool()));
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.player(P0).library.len(), 5);
}

#[test]
fn whirlpool_warrior_reshuffles_you_then_both_players_when_sacrificed() {
    let s = Scenario::new()
        .hand(P0, &[WHIRLPOOL_WARRIOR, FOREST])
        .hand(P1, &[SWAMP, SWAMP, SWAMP])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Blue, 3)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = cast(&s, P0, &WHIRLPOOL_WARRIOR, vec![], Payment::from_pool());
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P1).hand.len(), 3);
    let warrior = colours_on(&s, P0, &WHIRLPOOL_WARRIOR);
    let s = resolve_top(&cards_15_blue_use(&s, warrior, "Each player", vec![]).unwrap());
    assert!(s.find_in_graveyard(P0, &WHIRLPOOL_WARRIOR).is_some());
    for p in [P0, P1] {
        assert_eq!(s.player(p).library.len(), 5);
    }
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P1).hand.len(), 3);
}

/// Whirlpool Warrior: every player's cards are shuffled in before anyone draws
/// (rule 608.2e).
#[test]
fn whirlpool_warrior_shuffles_both_hands_before_the_draws() {
    let s = Scenario::new()
        .battlefield(P0, &[WHIRLPOOL_WARRIOR])
        .hand(P0, &[FOREST])
        .hand(P1, &[MOUNTAIN, MOUNTAIN])
        .graveyard(P0, &[DARKBLAST])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = {
        let warrior = colours_on(&s, P0, &WHIRLPOOL_WARRIOR);
        resolve_top(&cards_15_blue_use(&s, warrior, "Each player", vec![]).unwrap())
    };
    // The first player's draw, which dredge may replace.
    assert!(s.pending.is_some());
    assert_eq!((s.player(P0).hand.len(), s.player(P1).hand.len()), (0, 0));
    let s = option(&s, P0, 0);
    assert_eq!((s.player(P0).hand.len(), s.player(P1).hand.len()), (1, 2));
}
