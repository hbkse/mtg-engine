//! Ice Age (ICE): multicolor cards.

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

/// Chromatic Armor: damage from the last chosen color is prevented; each
/// {X} chooses again, X the sleight counters on it.
#[test]
fn chromatic_armor_turns_aside_the_last_chosen_color() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[CHROMATIC_ARMOR])
        .hand(P1, &[SHOCK, SHOCK])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Blue, 3)
        .mana(P1, ManaType::Red, 2)
        .build();
    let bears = on(&s, P0, &GRIZZLY_BEARS);
    let at = vec![Target::Object(bears)];
    let three = Payment::from_pool().with_pool(vec![0, 1, 2]);
    let s = resolve_top(&cast(&s, P0, &CHROMATIC_ARMOR, at.clone(), three));
    let red = Color::ALL.iter().position(|c| *c == Color::Red).unwrap();
    let blue = Color::ALL.iter().position(|c| *c == Color::Blue).unwrap();
    let s = option(&s, P0, red);
    let armor = on(&s, P0, &CHROMATIC_ARMOR);
    let shocked = |s: &GameState| {
        let s = act(s, GameAction::pass(P0));
        let one = Payment::from_pool().with_pool(vec![0]);
        resolve_top(&cast(&s, P1, &SHOCK, at.clone(), one))
    };
    assert!(shocked(&s).object(bears).is_some());
    let i = ability_index(&s, armor, "sleight");
    let one = Payment::from_pool().with_pool(vec![0]);
    let s = resolve_top(&activate(&s, P0, armor, i, vec![], one.clone()).unwrap());
    let s = option(&s, P0, blue);
    assert!(shocked(&s).object(bears).is_none());
    assert!(
        activate(&s, P0, armor, i, vec![], one).is_err(),
        "X is 2 now"
    );
}

/// Diabolic Vision: one of five to the hand, the others back in any order.
#[test]
fn diabolic_vision_orders_the_other_four() {
    let five = [ISLAND, SWAMP, FOREST, PLAINS, MOUNTAIN];
    let s = Scenario::new()
        .library(P0, &five)
        .hand(P0, &[DIABOLIC_VISION])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .build();
    let at = |c: &OracleId| find_in_library(&s, P0, c).unwrap();
    let (swamp, others) = (at(&SWAMP), [&MOUNTAIN, &ISLAND, &PLAINS, &FOREST].map(at));
    let s = resolve_top(&cast(
        &s,
        P0,
        &DIABOLIC_VISION,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose(&s, P0, vec![swamp]);
    assert!(s.find_in_hand(P0, &SWAMP).is_some());
    let s = choose(&s, P0, others.to_vec());
    assert!(s.pending.is_none());
    assert_eq!(s.player(P0).library.len(), 4);
}

/// Earthlink: {2} or it goes; each creature that dies costs its controller
/// a land.
#[test]
fn earthlink_buries_a_land_with_each_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[EARTHLINK])
        .battlefield(P1, &[GRIZZLY_BEARS, FOREST, ISLAND])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let at = vec![Target::Object(on(&s, P1, &GRIZZLY_BEARS))];
    let s = resolve_top(&cast(&s, P0, &SHOCK, at, Payment::from_pool()));
    let s = choose(&resolve_top(&s), P1, vec![on(&s, P1, &ISLAND)]);
    assert!(s.find_on_battlefield(P1, &ISLAND).is_none());
    on(&s, P1, &FOREST);
}

/// Elemental Augury: you order the top three of the target player's
/// library.
#[test]
fn elemental_augury_is_ordered_by_its_controller() {
    let s = Scenario::new()
        .battlefield(P0, &[ELEMENTAL_AUGURY])
        .library(P1, &[ISLAND, SWAMP, FOREST, PLAINS])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let augury = on(&s, P0, &ELEMENTAL_AUGURY);
    let i = ability_index(&s, augury, "top three");
    let at = vec![Target::Player(P1)];
    let s = resolve_top(&activate(&s, P0, augury, i, at, Payment::from_pool()).unwrap());
    assert!(matches!(&s.pending, Some(d) if d.player() == P0));
    assert_eq!(s.player(P1).library.len(), 4);
}

/// Essence Vortex: life equal to its toughness, or destroyed for good.
#[test]
fn essence_vortex_asks_for_life() {
    let s = Scenario::new()
        .battlefield(P1, &[WALL_OF_PINE_NEEDLES])
        .hand(P0, &[ESSENCE_VORTEX])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 2)
        .build();
    let wall = on(&s, P1, &WALL_OF_PINE_NEEDLES);
    let at = vec![Target::Object(wall)];
    let s = resolve_top(&cast(&s, P0, &ESSENCE_VORTEX, at, Payment::from_pool()));
    let paid = pay(&s, P1, Some(Payment::default()));
    assert!(paid.object(wall).is_some() && paid.player(P1).life == 17);
    let s = pay(&s, P1, None);
    assert!(s.object(wall).is_none() && s.player(P1).life == 20);
}

/// Fire Covenant: X life, X damage divided among creatures.
#[test]
fn fire_covenant_trades_life_for_damage() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .hand(P0, &[FIRE_COVENANT])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Black, 2)
        .build();
    let card = s.find_in_hand(P0, &FIRE_COVENANT).unwrap();
    let bears = Target::Object(on(&s, P1, &GRIZZLY_BEARS));
    let giant = Target::Object(on(&s, P1, &HILL_GIANT));
    let action = GameAction::cast(P0, card)
        .targets(vec![bears, bears, giant, giant, giant])
        .x(5)
        .payment(Payment::from_pool())
        .build();
    let s = resolve_top(&act(&s, action));
    assert_eq!(s.player(P0).life, 15);
    assert!(s.battlefield.is_empty());
}

/// Flooded Woodlands and Reclamation: a land for each attacker of the
/// color, paid as attackers are declared.
#[test]
fn woodlands_and_reclamation_tax_attackers_in_lands() {
    for (tax, taxed, free) in [
        (FLOODED_WOODLANDS, GRIZZLY_BEARS, HILL_GIANT),
        (RECLAMATION, DRUDGE_SKELETONS, GRIZZLY_BEARS),
    ] {
        let s = Scenario::new()
            .battlefield(P1, &[tax])
            .battlefield(P0, &[taxed.clone(), free.clone(), FOREST])
            .step(Step::DeclareAttackers)
            .build();
        let forest = on(&s, P0, &FOREST);
        assert!(try_declare_attack(&s, P0, &[on(&s, P0, &free)], P1).is_ok());
        let taxed = on(&s, P0, &taxed);
        assert!(try_declare_attack(&s, P0, &[taxed], P1).is_err());
        let paying = GameAction::DeclareAttackers {
            player: P0,
            attackers: vec![AttackDeclaration {
                attacker: taxed,
                target: AttackTarget::Player(P1),
            }],
            enlist: vec![],
            exert: vec![],
            bands: vec![],
            payment: Payment {
                additional: vec![AdditionalCost::Sacrifice(forest)],
                ..Payment::default()
            },
        };
        let s = act(&s, paying);
        assert!(s.object(forest).is_none() && s.object(taxed).unwrap().tapped);
    }
}

/// Ghostly Flame: a black permanent deals colorless damage, which
/// protection from black doesn't prevent.
#[test]
fn ghostly_flame_bleaches_red_and_black_damage() {
    let board = [WITHERING_WISPS, SNOW_COVERED_SWAMP, WHITE_KNIGHT];
    for flame in [true, false] {
        let s = Scenario::new()
            .battlefield(P0, &board)
            .mana(P0, ManaType::Black, 1);
        let s = if flame {
            s.battlefield(P1, &[GHOSTLY_FLAME])
        } else {
            s
        }
        .build();
        let wisps = on(&s, P0, &WITHERING_WISPS);
        let s = resolve_top(&activated(&s, P0, wisps, "1 damage", &[], vec![]).unwrap());
        let knight = s.object(on(&s, P0, &WHITE_KNIGHT)).unwrap();
        assert_eq!(knight.damage, i32::from(flame));
    }
}

/// Giant Trap Door Spider goes with a flightless creature attacking you.
#[test]
fn giant_trap_door_spider_drags_an_attacker_along() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P1, &[HILL_GIANT, AIR_ELEMENTAL, GRIZZLY_BEARS])
        .battlefield(P0, &[GIANT_TRAP_DOOR_SPIDER, FOREST, MOUNTAIN, MOUNTAIN])
        .step(Step::DeclareAttackers)
        .build();
    let ids = [&HILL_GIANT, &AIR_ELEMENTAL, &GRIZZLY_BEARS].map(|c| on(&s, P1, c));
    let spider = on(&s, P0, &GIANT_TRAP_DOOR_SPIDER);
    let mut lands = s.find_all_on_battlefield(P0, &MOUNTAIN);
    lands.push(on(&s, P0, &FOREST));
    let s = act(&attack(&s, P1, &ids[..2], P0), GameAction::pass(P1));
    let at = |id| {
        activate(
            &s,
            P0,
            spider,
            0,
            vec![Target::Object(id)],
            Payment::tap(&lands),
        )
    };
    assert!(at(ids[1]).is_err() && at(ids[2]).is_err());
    let s = resolve_top(&at(ids[0]).unwrap());
    assert!(s.object(spider).is_none() && s.object(ids[0]).is_none());
    assert_eq!(
        exiled_owned_by(&s, P0).len() + exiled_owned_by(&s, P1).len(),
        2
    );
}

/// Glaciers: Mountains are Plains and make only {W}.
#[test]
fn glaciers_turn_mountains_into_plains() {
    let s = Scenario::new()
        .battlefield(P1, &[GLACIERS])
        .battlefield(P0, &[MOUNTAIN])
        .build();
    let mountain = on(&s, P0, &MOUNTAIN);
    let s = activate(&s, P0, mountain, 0, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::White), 1);
}

/// Kjeldoran Frostbeast destroys what blocked it at end of combat.
#[test]
fn kjeldoran_frostbeast_freezes_its_opponents() {
    let s = Scenario::new()
        .battlefield(P0, &[KJELDORAN_FROSTBEAST])
        .battlefield(P1, &[WALL_OF_STONE, HILL_GIANT])
        .step(Step::DeclareAttackers)
        .build();
    let (beast, wall) = (
        on(&s, P0, &KJELDORAN_FROSTBEAST),
        on(&s, P1, &WALL_OF_STONE),
    );
    let s = to_declare_blockers(&attack(&s, P0, &[beast], P1));
    let s = block(&s, P1, wall, beast);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert!(s.object(wall).is_none());
    on(&s, P1, &HILL_GIANT);
}

/// Monsoon: only the untapped Islands count.
#[test]
fn monsoon_drowns_untapped_islands() {
    let s = Scenario::new()
        .battlefield(P1, &[MONSOON])
        .battlefield(P0, &[ISLAND, ISLAND, FOREST])
        .battlefield_tapped(P0, &[ISLAND])
        .build();
    let s = through_end_step(&s);
    assert_eq!(s.player(P0).life, 18);
    assert!(!s.object(on(&s, P0, &FOREST)).unwrap().tapped);
}

/// Mountain Titan grows for each black spell this turn.
#[test]
fn mountain_titan_grows_with_black_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN_TITAN])
        .hand(P0, &[DARK_RITUAL, SHOCK])
        .mana(P0, ManaType::Red, 4)
        .mana(P0, ManaType::Black, 1)
        .build();
    let titan = on(&s, P0, &MOUNTAIN_TITAN);
    let three = Payment::from_pool().with_pool(vec![0, 1, 2]);
    let s = resolve_top(&activate(&s, P0, titan, 0, vec![], three).unwrap());
    let one = |n| Payment::from_pool().with_pool(vec![n]);
    let red = cast(&s, P0, &SHOCK, vec![Target::Player(P1)], one(0));
    assert_eq!(red.stack.len(), 1);
    let s = resolve_top(&cast(&s, P0, &DARK_RITUAL, vec![], one(1)));
    assert_eq!(size(&s, titan), (3, 3));
}

/// Skeleton Ship: sacrificed without Islands.
#[test]
fn skeleton_ship_needs_an_island() {
    let s = Scenario::new()
        .battlefield(P0, &[SKELETON_SHIP, GRIZZLY_BEARS])
        .battlefield(P1, &[ISLAND])
        .build();
    let s = resolve_top(&act(&s, GameAction::pass(P0)));
    assert!(s.find_in_graveyard(P0, &SKELETON_SHIP).is_some());
}

/// Spectral Shield stops spells, not abilities.
#[test]
fn spectral_shield_stops_spells_only() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, STORM_SPIRIT])
        .attached(P0, &SPECTRAL_SHIELD, P0, &GRIZZLY_BEARS)
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let (bears, spirit) = (on(&s, P0, &GRIZZLY_BEARS), on(&s, P0, &STORM_SPIRIT));
    assert_eq!(size(&s, bears), (2, 4));
    let at = vec![Target::Object(bears)];
    assert!(try_cast(&s, P0, &SHOCK, at, Payment::from_pool()).is_err());
    let s = resolve_top(&activated(&s, P0, spirit, "2 damage", &[bears], vec![]).unwrap());
    assert_eq!(s.object(bears).unwrap().damage, 2);
}
