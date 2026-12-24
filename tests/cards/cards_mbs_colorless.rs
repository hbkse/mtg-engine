//! Behaviour tests for the colorless Mirrodin Besieged (MBS) cards: each
//! test casts, activates, triggers or attacks with the card and checks the
//! result against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn germs(s: &GameState) -> Vec<ObjectId> {
    s.battlefield
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().card.name == "Phyrexian Germ Token")
        .collect()
}

/// Flayer Husk: "Living weapon ... Equipped creature gets +1/+1." Ruling:
/// the Germ is equipped before state-based actions would make it die.
#[test]
fn flayer_husk_makes_a_one_one_germ() {
    let s = Scenario::new()
        .hand(P0, &[FLAYER_HUSK])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = resolve_stack(&cast(&s, P0, &FLAYER_HUSK, vec![], Payment::from_pool()));
    let s = act(&s, GameAction::pass(P0));
    let g = germs(&s);
    assert_eq!(g.len(), 1);
    assert_eq!(s.power(g[0]), Some(1));
    assert_eq!(s.toughness(g[0]), Some(1));
}

/// Flayer Husk ruling: once the Germ is no longer equipped, it dies.
#[test]
fn flayer_husk_germ_dies_when_the_equipment_moves() {
    let s = Scenario::new()
        .hand(P0, &[FLAYER_HUSK])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_stack(&cast(&s, P0, &FLAYER_HUSK, vec![], Payment::from_pool()));
    let husk = s.find_on_battlefield(P0, &FLAYER_HUSK).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    // Equip is its last ability (the living weapon text names "Equipment").
    let equip = s.abilities_of(husk).len() - 1;
    let s = activate(
        &s,
        P0,
        husk,
        equip,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&s);
    assert!(germs(&s).is_empty());
    assert_eq!(s.power(bears), Some(3));
}

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn count_named(s: &GameState, player: PlayerId, name: &str) -> usize {
    s.battlefield
        .iter()
        .filter(|id| {
            s.object(**id)
                .is_some_and(|o| o.controller == player && o.card.name == name)
        })
        .count()
}

/// Bladed Sentinel: "{W}: This creature gains vigilance until end of turn."
#[test]
fn bladed_sentinel_gains_vigilance() {
    let s = Scenario::new()
        .battlefield(P0, &[BLADED_SENTINEL])
        .mana(P0, ManaType::White, 1)
        .build();
    let id = s.find_on_battlefield(P0, &BLADED_SENTINEL).unwrap();
    let i = ability_index(&s, id, "gains vigilance");
    let s = resolve_top(&activate(&s, P0, id, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.has_keyword(id, Keyword::Vigilance));
}

/// Blightsteel Colossus: "Trample, infect, indestructible. If it would be put
/// into a graveyard from anywhere, reveal it and shuffle it into its owner's
/// library instead."
#[test]
fn blightsteel_colossus_shuffles_into_the_library_instead_of_dying() {
    let s = Scenario::new()
        .battlefield(P0, &[BLIGHTSTEEL_COLOSSUS, DROSS_HOPPER])
        .library(P0, &[ISLAND, FOREST])
        .build();
    let colossus = s.find_on_battlefield(P0, &BLIGHTSTEEL_COLOSSUS).unwrap();
    let hopper = s.find_on_battlefield(P0, &DROSS_HOPPER).unwrap();
    for k in [Keyword::Trample, Keyword::Infect, Keyword::Indestructible] {
        assert!(s.has_keyword(colossus, k));
    }
    let i = ability_index(&s, hopper, "gains flying");
    let c = settle(
        &activate(
            &s,
            P0,
            hopper,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(colossus)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert!(c.find_on_battlefield(P0, &BLIGHTSTEEL_COLOSSUS).is_none());
    assert!(c.find_in_graveyard(P0, &BLIGHTSTEEL_COLOSSUS).is_none());
    assert!(find_in_library(&c, P0, &BLIGHTSTEEL_COLOSSUS).is_some());
}

/// Bonehoard: "Living weapon. Equipped creature gets +X/+X, where X is the
/// number of creature cards in all graveyards." Ruling: tokens never count;
/// with none, the Germ dies.
#[test]
fn bonehoard_germ_counts_creature_cards_in_all_graveyards() {
    let s = Scenario::new()
        .hand(P0, &[BONEHOARD])
        .graveyard(P0, &[GRIZZLY_BEARS, SOL_RING])
        .graveyard(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let c = settle(&resolve_top(&cast(
        &s,
        P0,
        &BONEHOARD,
        vec![],
        Payment::from_pool(),
    )));
    let germ = c
        .battlefield
        .iter()
        .copied()
        .find(|id| {
            c.object(*id)
                .is_some_and(|o| o.card.name == "Phyrexian Germ Token")
        })
        .unwrap();
    assert_eq!((c.power(germ), c.toughness(germ)), (Some(2), Some(2)));
    assert!(c.characteristics(germ).unwrap().has_subtype("Phyrexian"));
    let empty = Scenario::new()
        .hand(P0, &[BONEHOARD])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let e2 = settle(&resolve_top(&cast(
        &empty,
        P0,
        &BONEHOARD,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(
        count_named(&e2, P0, "Phyrexian Germ Token"),
        0,
        "a 0/0 Germ dies"
    );
}

/// Brass Squire: "{T}: Attach target Equipment you control to target creature
/// you control." Ruling: at instant speed.
#[test]
fn brass_squire_moves_an_equipment() {
    let s = Scenario::new()
        .battlefield(P0, &[BRASS_SQUIRE, GRIZZLY_BEARS, HILL_GIANT])
        .attached(P0, &LEONIN_SCIMITAR, P0, &GRIZZLY_BEARS)
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let squire = s.find_on_battlefield(P0, &BRASS_SQUIRE).unwrap();
    let scimitar = s.find_on_battlefield(P0, &LEONIN_SCIMITAR).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let i = ability_index(&s, squire, "Attach target Equipment");
    assert!(
        activate(
            &s,
            P0,
            squire,
            i,
            vec![Target::Object(scimitar), Target::Object(angel)],
            Payment::default()
        )
        .is_err()
    );
    let c = resolve_top(
        &activate(
            &s,
            P0,
            squire,
            i,
            vec![Target::Object(scimitar), Target::Object(giant)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(c.object(scimitar).unwrap().attached_to, Some(giant));
}

/// Copper Carapace: "Equipped creature gets +2/+2 and can't block. Equip {3}."
#[test]
fn copper_carapace_pumps_but_stops_blocking() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &COPPER_CARAPACE, P0, &GRIZZLY_BEARS)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(4), Some(4)));
    assert!(s.cant_block(bears));
}

/// Core Prowler: "Infect. When this creature dies, proliferate."
#[test]
fn core_prowler_proliferates_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[CORE_PROWLER])
        .battlefield(P1, &[SERRA_ANGEL])
        .counters(P1, &SERRA_ANGEL, CounterKind::MinusOneMinusOne, 1)
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let prowler = s.find_on_battlefield(P0, &CORE_PROWLER).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    assert!(s.has_keyword(prowler, Keyword::Infect));
    let c = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(prowler)],
        Payment::from_pool(),
    ));
    let c = resolve_top(&c);
    let c = choose_targets(&c, P0, vec![Target::Object(angel)]);
    assert_eq!(
        c.object(angel)
            .unwrap()
            .counter(&CounterKind::MinusOneMinusOne),
        2
    );
}

/// Darksteel Plate: "Indestructible. Equipped creature has indestructible."
#[test]
fn darksteel_plate_protects_itself_and_its_creature() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &DARKSTEEL_PLATE, P0, &GRIZZLY_BEARS)
        .hand(P1, &[MURDER, SHATTER])
        .mana(P1, ManaType::Black, 3)
        .mana(P1, ManaType::Red, 1)
        .mana(P1, ManaType::Colorless, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let plate = s.find_on_battlefield(P0, &DARKSTEEL_PLATE).unwrap();
    assert!(s.has_keyword(bears, Keyword::Indestructible));
    let c = settle(&cast(
        &s,
        P1,
        &MURDER,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(c.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    let c = settle(&cast(
        &c,
        P1,
        &SHATTER,
        vec![Target::Object(plate)],
        Payment::from_pool(),
    ));
    assert!(c.find_on_battlefield(P0, &DARKSTEEL_PLATE).is_some());
}

/// Decimator Web: "{4}, {T}: Target opponent loses 2 life, gets a poison
/// counter, then mills six cards."
#[test]
fn decimator_web_drains_poisons_and_mills() {
    let s = Scenario::new()
        .battlefield(P0, &[DECIMATOR_WEB])
        .unknown_library(P1, 8)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let web = s.find_on_battlefield(P0, &DECIMATOR_WEB).unwrap();
    let i = ability_index(&s, web, "Target opponent loses 2 life");
    assert!(
        activate(
            &s,
            P0,
            web,
            i,
            vec![Target::Player(P0)],
            Payment::from_pool()
        )
        .is_err()
    );
    let c = resolve_top(
        &activate(
            &s,
            P0,
            web,
            i,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(c.player(P1).life, 18);
    assert_eq!(c.player(P1).poison(), 1);
    assert_eq!(c.player(P1).library.len(), 2);
}

/// Dross Ripper: "{2}{B}: This creature gets +1/+1 until end of turn."
#[test]
fn dross_ripper_pumps() {
    let s = Scenario::new()
        .battlefield(P0, &[DROSS_RIPPER])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let id = s.find_on_battlefield(P0, &DROSS_RIPPER).unwrap();
    let i = ability_index(&s, id, "+1/+1");
    let s = resolve_top(&activate(&s, P0, id, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(id), s.toughness(id)), (Some(4), Some(4)));
}

/// Gust-Skimmer: "{U}: This creature gains flying until end of turn."
#[test]
fn gust_skimmer_gains_flying() {
    let s = Scenario::new()
        .battlefield(P0, &[GUST_SKIMMER])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let id = s.find_on_battlefield(P0, &GUST_SKIMMER).unwrap();
    let i = ability_index(&s, id, "gains flying");
    let s = resolve_top(&activate(&s, P0, id, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.has_keyword(id, Keyword::Flying));
}

/// Hexplate Golem: a vanilla 5/7.
#[test]
fn hexplate_golem_is_a_vanilla_five_seven() {
    let s = Scenario::new().battlefield(P0, &[HEXPLATE_GOLEM]).build();
    let id = s.find_on_battlefield(P0, &HEXPLATE_GOLEM).unwrap();
    assert_eq!((s.power(id), s.toughness(id)), (Some(5), Some(7)));
}

/// Ichor Wellspring: "When this artifact enters or is put into a graveyard
/// from the battlefield, draw a card."
#[test]
fn ichor_wellspring_draws_on_entering_and_on_dying() {
    let s = Scenario::new()
        .hand(P0, &[ICHOR_WELLSPRING, SHATTER])
        .library(P0, &[ISLAND, FOREST, ISLAND])
        .mana(P0, ManaType::Colorless, 3)
        .mana(P0, ManaType::Red, 1)
        .build();
    let c = settle(&resolve_top(&cast(
        &s,
        P0,
        &ICHOR_WELLSPRING,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(c.player(P0).hand.len(), 2, "Shatter and a drawn card");
    let ring = c.find_on_battlefield(P0, &ICHOR_WELLSPRING).unwrap();
    let c = settle(&cast(
        &c,
        P0,
        &SHATTER,
        vec![Target::Object(ring)],
        Payment::from_pool(),
    ));
    assert_eq!(c.player(P0).hand.len(), 2, "drew another after casting");
}

fn has_type(s: &GameState, id: ObjectId, t: CardType) -> bool {
    s.characteristics(id).unwrap().has_type(t)
}

/// Casts `card` from P0's pool and resolves it and its triggers.
fn cast_and_settle(s: &GameState, card: &OracleId) -> GameState {
    let c = cast(s, P0, card, vec![], Payment::from_pool());
    settle(&resolve_top(&c))
}

/// Lumengrid Gargoyle: a 4/4 flying artifact creature.
#[test]
fn lumengrid_gargoyle_is_a_flying_artifact_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[LUMENGRID_GARGOYLE])
        .build();
    let id = s.find_on_battlefield(P0, &LUMENGRID_GARGOYLE).unwrap();
    assert!(s.has_keyword(id, Keyword::Flying));
    assert!(has_type(&s, id, CardType::Artifact) && has_type(&s, id, CardType::Creature));
    assert_eq!((s.power(id), s.toughness(id)), (Some(4), Some(4)));
}

/// Peace Strider: "When this creature enters, you gain 3 life."
#[test]
fn peace_strider_gains_three_life() {
    let s = Scenario::new()
        .hand(P0, &[PEACE_STRIDER])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = cast_and_settle(&s, &PEACE_STRIDER);
    assert_eq!(s.player(P0).life, 23);
    assert_eq!(s.player(P1).life, 20);
}

/// Pierce Strider: "When this creature enters, target opponent loses 3 life."
#[test]
fn pierce_strider_drains_the_opponent() {
    let s = Scenario::new()
        .hand(P0, &[PIERCE_STRIDER])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let c = resolve_top(&cast(&s, P0, &PIERCE_STRIDER, vec![], Payment::from_pool()));
    let c = settle(&choose_targets(&c, P0, vec![Target::Player(P1)]));
    assert_eq!(c.player(P1).life, 17);
    assert_eq!(c.player(P0).life, 20);
}

/// Phyrexian Digester: infect; combat damage to a player is poison counters.
#[test]
fn phyrexian_digester_poisons() {
    let s = Scenario::new()
        .battlefield(P0, &[PHYREXIAN_DIGESTER])
        .build();
    let id = s.find_on_battlefield(P0, &PHYREXIAN_DIGESTER).unwrap();
    assert!(s.has_keyword(id, Keyword::Infect));
    assert!(has_type(&s, id, CardType::Artifact));
    let s = hit_unblocked(&s, id);
    assert_eq!(s.player(P1).poison(), 2);
    assert_eq!(s.player(P1).life, 20);
}

/// Phyrexian Juggernaut: "Infect. This creature attacks each combat if able."
#[test]
fn phyrexian_juggernaut_must_attack() {
    let s = Scenario::new()
        .battlefield(P0, &[PHYREXIAN_JUGGERNAUT])
        .build();
    let id = s.find_on_battlefield(P0, &PHYREXIAN_JUGGERNAUT).unwrap();
    assert!(s.has_keyword(id, Keyword::Infect));
    let s = to_declare_attackers(&s);
    // Declaring no attackers is refused: it must attack.
    assert!(try_declare_attack(&s, P0, &[], P1).is_err());
    let s = attack(&s, P0, &[id], P1);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    });
    assert_eq!(s.player(P1).poison(), 5);
}

/// Plague Myr: infect and "{T}: Add {C}".
#[test]
fn plague_myr_taps_for_colorless() {
    let s = Scenario::new().battlefield(P0, &[PLAGUE_MYR]).build();
    let id = s.find_on_battlefield(P0, &PLAGUE_MYR).unwrap();
    assert!(s.has_keyword(id, Keyword::Infect));
    let c = activate(&s, P0, id, 1, vec![], Payment::from_pool()).unwrap();
    assert_eq!(c.player(P0).mana_pool.get(ManaType::Colorless), 1);
    assert!(c.object(id).unwrap().tapped);
}

/// Razorfield Rhino: "Metalcraft — +2/+2 as long as you control three or more
/// artifacts." It is an artifact itself, and an opponent's artifacts don't count.
#[test]
fn razorfield_rhino_has_metalcraft() {
    let s = Scenario::new()
        .battlefield(P0, &[RAZORFIELD_RHINO, SOL_RING])
        .build();
    let id = s.find_on_battlefield(P0, &RAZORFIELD_RHINO).unwrap();
    assert_eq!((s.power(id), s.toughness(id)), (Some(4), Some(4)));
    let s = Scenario::new()
        .battlefield(P0, &[RAZORFIELD_RHINO, SOL_RING, FLAYER_HUSK])
        .build();
    let id = s.find_on_battlefield(P0, &RAZORFIELD_RHINO).unwrap();
    assert_eq!((s.power(id), s.toughness(id)), (Some(6), Some(6)));
    let s = Scenario::new()
        .battlefield(P0, &[RAZORFIELD_RHINO, SOL_RING])
        .battlefield(P1, &[FLAYER_HUSK])
        .build();
    let id = s.find_on_battlefield(P0, &RAZORFIELD_RHINO).unwrap();
    assert_eq!(s.power(id), Some(4));
}

/// Training Drone: "can't attack or block unless it's equipped."
#[test]
fn training_drone_needs_equipment_to_attack() {
    let s = Scenario::new().battlefield(P0, &[TRAINING_DRONE]).build();
    let drone = s.find_on_battlefield(P0, &TRAINING_DRONE).unwrap();
    let d = to_declare_attackers(&s);
    assert!(try_declare_attack(&d, P0, &[drone], P1).is_err());
    let s = Scenario::new()
        .battlefield(P0, &[TRAINING_DRONE])
        .attached(P0, &VIRIDIAN_CLAW, P0, &TRAINING_DRONE)
        .build();
    let drone = s.find_on_battlefield(P0, &TRAINING_DRONE).unwrap();
    let d = to_declare_attackers(&s);
    assert!(try_declare_attack(&d, P0, &[drone], P1).is_ok());
}

/// Training Drone can't block unless equipped.
#[test]
fn training_drone_cant_block_unequipped() {
    let s = Scenario::new().battlefield(P0, &[TRAINING_DRONE]).build();
    let drone = s.find_on_battlefield(P0, &TRAINING_DRONE).unwrap();
    assert!(s.cant_block(drone));
    let s = Scenario::new()
        .battlefield(P0, &[TRAINING_DRONE])
        .attached(P0, &VIRIDIAN_CLAW, P0, &TRAINING_DRONE)
        .build();
    let drone = s.find_on_battlefield(P0, &TRAINING_DRONE).unwrap();
    assert!(!s.cant_block(drone));
}

/// Myr Sire: "When this creature dies, create a 1/1 colorless Phyrexian Myr
/// artifact creature token."
#[test]
fn myr_sire_leaves_a_phyrexian_myr() {
    let s = Scenario::new()
        .battlefield(P0, &[MYR_SIRE])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let sire = s.find_on_battlefield(P0, &MYR_SIRE).unwrap();
    let c = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(sire)],
        Payment::from_pool(),
    ));
    let c = settle(&c);
    let token = c
        .battlefield
        .iter()
        .copied()
        .find(|id| c.object(*id).unwrap().card.is_token)
        .expect("a token");
    let ch = c.characteristics(token).unwrap();
    assert!(ch.has_subtype("Phyrexian") && ch.has_subtype("Myr"));
    assert!(ch.has_type(CardType::Artifact) && ch.has_type(CardType::Creature));
    assert_eq!((c.power(token), c.toughness(token)), (Some(1), Some(1)));
    assert!(ch.colors.is_empty());
}

fn sacrificing(id: ObjectId) -> Payment {
    Payment {
        additional: vec![AdditionalCost::Sacrifice(id)],
        ..Payment::from_pool()
    }
}

/// Mortarpod: living weapon; the Germ is a 0/1 with "Sacrifice this creature:
/// This creature deals 1 damage to any target."
#[test]
fn mortarpod_germ_sacrifices_to_ping() {
    let s = Scenario::new()
        .hand(P0, &[MORTARPOD])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = cast_and_settle(&s, &MORTARPOD);
    let germ = germs(&s)[0];
    assert_eq!((s.power(germ), s.toughness(germ)), (Some(0), Some(1)));
    let i = ability_index(&s, germ, "deals 1 damage");
    let c = settle(
        &activate(
            &s,
            P0,
            germ,
            i,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(c.player(P1).life, 19);
    assert!(germs(&c).is_empty());
    // The Equipment stays.
    assert!(c.find_on_battlefield(P0, &MORTARPOD).is_some());
}

/// Mortarpod ruling: the damage is dealt by the creature as it last existed,
/// so an infect creature gives a poison counter.
#[test]
fn mortarpod_damage_is_dealt_by_the_sacrificed_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[PHYREXIAN_DIGESTER])
        .attached(P0, &MORTARPOD, P0, &PHYREXIAN_DIGESTER)
        .build();
    let digester = s.find_on_battlefield(P0, &PHYREXIAN_DIGESTER).unwrap();
    assert_eq!(s.toughness(digester), Some(2));
    let i = ability_index(&s, digester, "deals 1 damage");
    let c = settle(
        &activate(
            &s,
            P0,
            digester,
            i,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(c.player(P1).poison(), 1);
    assert_eq!(c.player(P1).life, 20);
}

/// Piston Sledge: "When this Equipment enters, attach it to target creature
/// you control. Equipped creature gets +3/+1."
#[test]
fn piston_sledge_attaches_on_entering() {
    let s = Scenario::new()
        .hand(P0, &[PISTON_SLEDGE])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let c = resolve_top(&cast(&s, P0, &PISTON_SLEDGE, vec![], Payment::from_pool()));
    // Only a creature you control is a legal target.
    assert!(
        apply(
            &c,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(giant)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let c = settle(&choose_targets(&c, P0, vec![Target::Object(bears)]));
    assert_eq!((c.power(bears), c.toughness(bears)), (Some(5), Some(3)));
}

/// Piston Sledge ruling: with no creature to attach to, it stays unattached.
#[test]
fn piston_sledge_without_a_creature_stays_unattached() {
    let s = Scenario::new()
        .hand(P0, &[PISTON_SLEDGE])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let c = cast_and_settle(&s, &PISTON_SLEDGE);
    let sledge = c.find_on_battlefield(P0, &PISTON_SLEDGE).unwrap();
    assert_eq!(c.object(sledge).unwrap().attached_to, None);
}

/// Piston Sledge: "Equip—Sacrifice an artifact." Needs no mana, and may be
/// paid by the Sledge itself (ruling), which then never attaches.
#[test]
fn piston_sledge_equip_sacrifices_an_artifact() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, SOL_RING])
        .battlefield(P0, &[PISTON_SLEDGE])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let sledge = s.find_on_battlefield(P0, &PISTON_SLEDGE).unwrap();
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    let equip = s.abilities_of(sledge).len() - 1;
    let c = settle(
        &activate(
            &s,
            P0,
            sledge,
            equip,
            vec![Target::Object(bears)],
            sacrificing(ring),
        )
        .unwrap(),
    );
    assert!(c.find_on_battlefield(P0, &SOL_RING).is_none());
    assert_eq!(c.power(bears), Some(5));
    // Sacrificing the Sledge itself: it is gone, the creature isn't pumped.
    let c2 = settle(
        &activate(
            &s,
            P0,
            sledge,
            equip,
            vec![Target::Object(bears)],
            sacrificing(sledge),
        )
        .unwrap(),
    );
    assert!(c2.find_on_battlefield(P0, &PISTON_SLEDGE).is_none());
    assert_eq!(c2.power(bears), Some(2));
}

/// Silverskin Armor: "+1/+1 and is an artifact in addition to its other
/// types." Ruling: the creature keeps its colors.
#[test]
fn silverskin_armor_makes_the_creature_an_artifact() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &SILVERSKIN_ARMOR, P0, &GRIZZLY_BEARS)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(has_type(&s, bears, CardType::Artifact));
    assert!(has_type(&s, bears, CardType::Creature));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(3), Some(3)));
    assert_eq!(
        s.characteristics(bears).unwrap().colors,
        vec![mtg_engine::Color::Green]
    );
}

/// Skinwing: living weapon; the Germ is a 2/2 flier.
#[test]
fn skinwing_germ_flies() {
    let s = Scenario::new()
        .hand(P0, &[SKINWING])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = cast_and_settle(&s, &SKINWING);
    let germ = germs(&s)[0];
    assert_eq!((s.power(germ), s.toughness(germ)), (Some(2), Some(2)));
    assert!(s.has_keyword(germ, Keyword::Flying));
}

/// Skinwing's equip {6} moves it, and the Germ without it dies.
#[test]
fn skinwing_equip_costs_six() {
    let s = Scenario::new()
        .hand(P0, &[SKINWING])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 10)
        .build();
    let c = cast_and_settle(&s, &SKINWING);
    let skinwing = c.find_on_battlefield(P0, &SKINWING).unwrap();
    let bears = c.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let equip = ability_index(&c, skinwing, "Equip");
    let c = settle(
        &activate(
            &c,
            P0,
            skinwing,
            equip,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(germs(&c).is_empty());
    assert_eq!((c.power(bears), c.toughness(bears)), (Some(4), Some(4)));
    assert!(c.has_keyword(bears, Keyword::Flying));
    // Equip {6}: four mana left isn't enough for a second activation.
    assert_eq!(c.player(P0).mana_pool.get(ManaType::Colorless), 0);
}

/// Strandwalker: living weapon; the Germ is a 2/4 with reach.
#[test]
fn strandwalker_germ_has_reach() {
    let s = Scenario::new()
        .hand(P0, &[STRANDWALKER])
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let s = cast_and_settle(&s, &STRANDWALKER);
    let germ = germs(&s)[0];
    assert_eq!((s.power(germ), s.toughness(germ)), (Some(2), Some(4)));
    assert!(s.has_keyword(germ, Keyword::Reach));
}

/// Viridian Claw: "+1/+0 and first strike. Equip {1}."
#[test]
fn viridian_claw_gives_first_strike() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, VIRIDIAN_CLAW])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let claw = s.find_on_battlefield(P0, &VIRIDIAN_CLAW).unwrap();
    assert!(!s.has_keyword(bears, Keyword::FirstStrike));
    let equip = ability_index(&s, claw, "Equip");
    let c = settle(
        &activate(
            &s,
            P0,
            claw,
            equip,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(c.has_keyword(bears, Keyword::FirstStrike));
    assert_eq!((c.power(bears), c.toughness(bears)), (Some(3), Some(2)));
}

/// Sword of Feast and Famine: "+2/+2, protection from black and from green.
/// Whenever equipped creature deals combat damage to a player, that player
/// discards a card and you untap all lands you control."
#[test]
fn sword_of_feast_and_famine_discards_and_untaps() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &SWORD_OF_FEAST_AND_FAMINE, P0, &GRIZZLY_BEARS)
        .battlefield_tapped(P0, &[FOREST, MOUNTAIN])
        .hand(P1, &[ISLAND, SOL_RING])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(4), Some(4)));
    let c = resolve_top(&hit_unblocked(&s, bears));
    // The discard is P1's choice among two cards.
    let c = choose(&c, P1, vec![c.find_in_hand(P1, &ISLAND).unwrap()]);
    let c = settle(&c);
    assert_eq!(c.player(P1).hand.len(), 1);
    assert!(c.find_in_graveyard(P1, &ISLAND).is_some());
    for land in [FOREST, MOUNTAIN] {
        let id = c.find_on_battlefield(P0, &land).unwrap();
        assert!(!c.object(id).unwrap().tapped, "{land:?} untapped");
    }
}

/// Sword of Feast and Famine ruling: the lands untap even if the player has
/// no card to discard.
#[test]
fn sword_of_feast_and_famine_untaps_even_with_an_empty_hand() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &SWORD_OF_FEAST_AND_FAMINE, P0, &GRIZZLY_BEARS)
        .battlefield_tapped(P0, &[FOREST])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let c = settle(&hit_unblocked(&s, bears));
    let forest = c.find_on_battlefield(P0, &FOREST).unwrap();
    assert!(!c.object(forest).unwrap().tapped);
}

/// Sword of Feast and Famine: protection from black and from green, but not
/// from other colors.
#[test]
fn sword_of_feast_and_famine_protects_from_black_and_green() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &SWORD_OF_FEAST_AND_FAMINE, P0, &GRIZZLY_BEARS)
        .hand(P1, &[MURDER, LIGHTNING_BOLT])
        .mana(P1, ManaType::Black, 3)
        .mana(P1, ManaType::Red, 1)
        .active_player(P1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P1,
            &MURDER,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    assert!(
        try_cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_ok()
    );
}

/// Rusted Slasher: "Sacrifice an artifact: Regenerate this creature."
#[test]
fn rusted_slasher_regenerates_by_sacrificing_an_artifact() {
    let s = Scenario::new()
        .battlefield(P0, &[RUSTED_SLASHER, SOL_RING])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let slasher = s.find_on_battlefield(P0, &RUSTED_SLASHER).unwrap();
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    let c = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(slasher)],
        Payment::from_pool(),
    );
    let i = ability_index(&c, slasher, "Regenerate");
    let c = resolve_top(&activate(&c, P0, slasher, i, vec![], sacrificing(ring)).unwrap());
    let c = settle(&resolve_top(&c));
    let slasher = c
        .find_on_battlefield(P0, &RUSTED_SLASHER)
        .expect("regenerated");
    assert!(c.object(slasher).unwrap().tapped);
    assert!(c.find_on_battlefield(P0, &SOL_RING).is_none());
}

/// Rusted Slasher ruling: sacrificing it to pay for its own regeneration just
/// sends it to the graveyard.
#[test]
fn rusted_slasher_can_sacrifice_itself_but_doesnt_regenerate() {
    let s = Scenario::new().battlefield(P0, &[RUSTED_SLASHER]).build();
    let slasher = s.find_on_battlefield(P0, &RUSTED_SLASHER).unwrap();
    let i = ability_index(&s, slasher, "Regenerate");
    let c = settle(&activate(&s, P0, slasher, i, vec![], sacrificing(slasher)).unwrap());
    assert!(c.find_on_battlefield(P0, &RUSTED_SLASHER).is_none());
    assert!(c.find_in_graveyard(P0, &RUSTED_SLASHER).is_some());
}

/// Rusted Slasher: only an artifact can be sacrificed to pay for it.
#[test]
fn rusted_slasher_refuses_a_nonartifact_sacrifice() {
    let s = Scenario::new()
        .battlefield(P0, &[RUSTED_SLASHER, GRIZZLY_BEARS])
        .build();
    let slasher = s.find_on_battlefield(P0, &RUSTED_SLASHER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, slasher, "Regenerate");
    assert!(activate(&s, P0, slasher, i, vec![], sacrificing(bears)).is_err());
}

/// Tangle Hulk: "{2}{G}: Regenerate this creature."
#[test]
fn tangle_hulk_regenerates() {
    let s = Scenario::new()
        .battlefield(P0, &[TANGLE_HULK])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let hulk = s.find_on_battlefield(P0, &TANGLE_HULK).unwrap();
    assert_eq!((s.power(hulk), s.toughness(hulk)), (Some(5), Some(3)));
    // Three damage kills it without a shield.
    let bolt = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(hulk)],
        Payment::from_pool(),
    );
    let dead = settle(&resolve_top(&bolt));
    assert!(dead.find_on_battlefield(P0, &TANGLE_HULK).is_none());
    let i = ability_index(&bolt, hulk, "Regenerate");
    let c = resolve_top(&activate(&bolt, P0, hulk, i, vec![], Payment::from_pool()).unwrap());
    let c = settle(&resolve_top(&c));
    assert!(c.find_on_battlefield(P0, &TANGLE_HULK).is_some());
}

/// Shimmer Myr: "Flash. You may cast artifact spells as though they had
/// flash." Not other spells.
#[test]
fn shimmer_myr_gives_artifacts_flash() {
    let build = |myr: bool| {
        let mut sc = Scenario::new()
            .active_player(P1)
            .hand(P0, &[SOL_RING, GRIZZLY_BEARS])
            .mana(P0, ManaType::Colorless, 6)
            .mana(P0, ManaType::Green, 2);
        if myr {
            sc = sc.battlefield(P0, &[SHIMMER_MYR]);
        }
        let s = sc.build();
        act(&s, GameAction::pass(P1))
    };
    let with = build(true);
    assert!(try_cast(&with, P0, &SOL_RING, vec![], Payment::from_pool()).is_ok());
    assert!(try_cast(&with, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()).is_err());
    let without = build(false);
    assert!(try_cast(&without, P0, &SOL_RING, vec![], Payment::from_pool()).is_err());
}

/// Shimmer Myr has flash itself.
#[test]
fn shimmer_myr_has_flash() {
    let s = Scenario::new().battlefield(P0, &[SHIMMER_MYR]).build();
    let id = s.find_on_battlefield(P0, &SHIMMER_MYR).unwrap();
    assert!(s.has_keyword(id, Keyword::Flash));
}

/// Signal Pest: "Battle cry. This creature can't be blocked except by
/// creatures with flying or reach."
#[test]
fn signal_pest_battle_cry_and_evasion() {
    let s = Scenario::new()
        .battlefield(P0, &[SIGNAL_PEST, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, SERRA_ANGEL])
        .build();
    let pest = s.find_on_battlefield(P0, &SIGNAL_PEST).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let a = attack(&to_declare_attackers(&s), P0, &[pest, bears], P1);
    // The battle cry trigger: each other attacking creature gets +1/+0.
    let a = resolve_top(&a);
    assert_eq!(a.power(bears), Some(3));
    assert_eq!(a.power(pest), Some(0));
    let b = advance_until(&a, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(try_declare_blocks(&b, P1, &[(giant, pest)]).is_err());
    assert!(try_declare_blocks(&b, P1, &[(angel, pest)]).is_ok());
    // A non-evasive creature is blockable.
    assert!(try_declare_blocks(&b, P1, &[(giant, bears)]).is_ok());
}

/// Spin Engine: "{R}: Target creature can't block this creature this turn."
#[test]
fn spin_engine_stops_a_blocker() {
    let s = Scenario::new()
        .battlefield(P0, &[SPIN_ENGINE])
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 1)
        .build();
    let engine = s.find_on_battlefield(P0, &SPIN_ENGINE).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, engine, "can't block this creature");
    let c = resolve_top(
        &activate(
            &s,
            P0,
            engine,
            i,
            vec![Target::Object(giant)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let a = attack(&to_declare_attackers(&c), P0, &[engine], P1);
    let b = advance_until(&a, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(try_declare_blocks(&b, P1, &[(giant, engine)]).is_err());
    assert!(try_declare_blocks(&b, P1, &[(bears, engine)]).is_ok());
}

/// Magnetic Mine: "Whenever another artifact is put into a graveyard from the
/// battlefield, this artifact deals 2 damage to that artifact's controller."
#[test]
fn magnetic_mine_damages_the_artifacts_controller() {
    let s = Scenario::new()
        .battlefield(P0, &[MAGNETIC_MINE, SOL_RING])
        .battlefield(P1, &[FLAYER_HUSK])
        .hand(P0, &[SHATTER, SHATTER])
        .mana(P0, ManaType::Red, 4)
        .build();
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    let husk = s.find_on_battlefield(P1, &FLAYER_HUSK).unwrap();
    let c = settle(&resolve_top(&cast(
        &s,
        P0,
        &SHATTER,
        vec![Target::Object(husk)],
        Payment::from_pool(),
    )));
    assert_eq!(c.player(P1).life, 18);
    assert_eq!(c.player(P0).life, 20);
    let c = settle(&resolve_top(&cast(
        &c,
        P0,
        &SHATTER,
        vec![Target::Object(ring)],
        Payment::from_pool(),
    )));
    assert_eq!(c.player(P0).life, 18);
}

/// Magnetic Mine ruling: it doesn't trigger for itself.
#[test]
fn magnetic_mine_ignores_its_own_death() {
    let s = Scenario::new()
        .battlefield(P0, &[MAGNETIC_MINE])
        .hand(P0, &[SHATTER])
        .mana(P0, ManaType::Red, 2)
        .build();
    let mine = s.find_on_battlefield(P0, &MAGNETIC_MINE).unwrap();
    let c = settle(&resolve_top(&cast(
        &s,
        P0,
        &SHATTER,
        vec![Target::Object(mine)],
        Payment::from_pool(),
    )));
    assert_eq!(c.player(P0).life, 20);
}

/// Magnetic Mine ruling: it triggers for another artifact that dies at the
/// same time as itself.
#[test]
fn magnetic_mine_sees_artifacts_dying_with_it() {
    let s = Scenario::new()
        .battlefield(P0, &[MAGNETIC_MINE, SOL_RING])
        .battlefield(P1, &[FLAYER_HUSK])
        .hand(P0, &[SHATTERSTORM])
        .mana(P0, ManaType::Red, 3)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let c = settle(&resolve_top(&cast(
        &s,
        P0,
        &SHATTERSTORM,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(c.player(P0).life, 18);
    assert_eq!(c.player(P1).life, 18);
}

/// Psychosis Crawler: "P/T each equal to the number of cards in your hand.
/// Whenever you draw a card, each opponent loses 1 life." Ruling: drawing
/// several cards triggers it that many times.
#[test]
fn psychosis_crawler_scales_with_hand_and_drains_per_draw() {
    let s = Scenario::new()
        .battlefield(P0, &[PSYCHOSIS_CRAWLER])
        .hand(P0, &[CONCENTRATE, ISLAND])
        .library(P0, &[FOREST, FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let crawler = s.find_on_battlefield(P0, &PSYCHOSIS_CRAWLER).unwrap();
    assert_eq!((s.power(crawler), s.toughness(crawler)), (Some(2), Some(2)));
    let c = cast(&s, P0, &CONCENTRATE, vec![], Payment::from_pool());
    // Concentrate left the hand: one card (Island).
    assert_eq!(c.power(crawler), Some(1));
    let c = settle(&resolve_top(&c));
    assert_eq!(c.player(P1).life, 17);
    assert_eq!(c.player(P0).life, 20);
    assert_eq!(c.power(crawler), Some(4));
}

/// Psychosis Crawler counts only your hand's cards: with an empty hand it is
/// 0/0 and dies.
#[test]
fn psychosis_crawler_with_an_empty_hand_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[PSYCHOSIS_CRAWLER])
        .build();
    let s = act(&s, GameAction::pass(P0));
    assert!(s.find_on_battlefield(P0, &PSYCHOSIS_CRAWLER).is_none());
}

fn charge() -> CounterKind {
    CounterKind::Named("charge".to_string())
}

fn all_on_battlefield(s: &GameState, player: PlayerId, card: &OracleId) -> Vec<ObjectId> {
    s.battlefield
        .iter()
        .copied()
        .filter(|id| {
            s.object(*id)
                .is_some_and(|o| o.controller == player && o.card.oracle_id.as_ref() == Some(card))
        })
        .collect()
}

/// Sphere of the Suns: "Enters tapped and with three charge counters.
/// {T}, Remove a charge counter: Add one mana of any color."
#[test]
fn sphere_of_the_suns_enters_tapped_and_runs_out() {
    let s = Scenario::new()
        .hand(P0, &[SPHERE_OF_THE_SUNS])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let c = cast_and_settle(&s, &SPHERE_OF_THE_SUNS);
    let sphere = c.find_on_battlefield(P0, &SPHERE_OF_THE_SUNS).unwrap();
    assert!(c.object(sphere).unwrap().tapped);
    assert_eq!(c.object(sphere).unwrap().counter(&charge()), 3);
    // Untapped with one counter left: one more mana, then it is empty.
    let s = Scenario::new()
        .battlefield(P0, &[SPHERE_OF_THE_SUNS])
        .counters(P0, &SPHERE_OF_THE_SUNS, charge(), 1)
        .build();
    let sphere = s.find_on_battlefield(P0, &SPHERE_OF_THE_SUNS).unwrap();
    let i = s.abilities_of(sphere).len() - 1;
    let c = activate_for_mana(&s, P0, sphere, i, Payment::from_pool(), ManaType::Blue).unwrap();
    assert_eq!(c.player(P0).mana_pool.get(ManaType::Blue), 1);
    assert_eq!(c.object(sphere).unwrap().counter(&charge()), 0);
}

/// Sphere of the Suns with no counters can't be tapped for mana.
#[test]
fn sphere_of_the_suns_without_counters_makes_no_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[SPHERE_OF_THE_SUNS])
        .build();
    let sphere = s.find_on_battlefield(P0, &SPHERE_OF_THE_SUNS).unwrap();
    let i = s.abilities_of(sphere).len() - 1;
    assert!(activate_for_mana(&s, P0, sphere, i, Payment::from_pool(), ManaType::Red).is_err());
}

/// Shriekhorn: "Enters with three charge counters. {T}, Remove a charge
/// counter: Target player mills two cards."
#[test]
fn shriekhorn_mills_two_per_counter() {
    let s = Scenario::new()
        .hand(P0, &[SHRIEKHORN])
        .library(P1, &[FOREST, ISLAND, SOL_RING, MURDER])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let c = cast_and_settle(&s, &SHRIEKHORN);
    let horn = c.find_on_battlefield(P0, &SHRIEKHORN).unwrap();
    assert_eq!(c.object(horn).unwrap().counter(&charge()), 3);
    let i = ability_index(&c, horn, "mills two");
    let c = settle(
        &activate(
            &c,
            P0,
            horn,
            i,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(c.player(P1).library.len(), 2);
    assert_eq!(c.player(P1).graveyard.len(), 2);
    assert_eq!(c.object(horn).unwrap().counter(&charge()), 2);
}

/// Shriekhorn with no counters can't be activated.
#[test]
fn shriekhorn_needs_a_counter() {
    let s = Scenario::new()
        .battlefield(P0, &[SHRIEKHORN])
        .library(P1, &[FOREST, ISLAND])
        .build();
    let horn = s.find_on_battlefield(P0, &SHRIEKHORN).unwrap();
    let i = ability_index(&s, horn, "mills two");
    assert!(
        activate(
            &s,
            P0,
            horn,
            i,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Titan Forge: "{3}, {T}: Put a charge counter. {T}, Remove three charge
/// counters: Create a 9/9 colorless Golem artifact creature token."
#[test]
fn titan_forge_charges_then_makes_a_golem() {
    let s = Scenario::new()
        .battlefield(P0, &[TITAN_FORGE])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let forge = s.find_on_battlefield(P0, &TITAN_FORGE).unwrap();
    let i = ability_index(&s, forge, "Put a charge counter");
    let c = settle(&activate(&s, P0, forge, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(c.object(forge).unwrap().counter(&charge()), 1);
    // Not enough counters yet.
    let j = ability_index(&c, forge, "Remove three");
    let s = Scenario::new()
        .battlefield(P0, &[TITAN_FORGE])
        .counters(P0, &TITAN_FORGE, charge(), 2)
        .build();
    let forge2 = s.find_on_battlefield(P0, &TITAN_FORGE).unwrap();
    assert!(activate(&s, P0, forge2, j, vec![], Payment::from_pool()).is_err());
    let s = Scenario::new()
        .battlefield(P0, &[TITAN_FORGE])
        .counters(P0, &TITAN_FORGE, charge(), 3)
        .build();
    let forge3 = s.find_on_battlefield(P0, &TITAN_FORGE).unwrap();
    let c = settle(&activate(&s, P0, forge3, j, vec![], Payment::from_pool()).unwrap());
    let golem = c
        .battlefield
        .iter()
        .copied()
        .find(|id| c.object(*id).unwrap().card.is_token)
        .expect("a Golem");
    assert_eq!((c.power(golem), c.toughness(golem)), (Some(9), Some(9)));
    assert!(has_type(&c, golem, CardType::Artifact));
    assert!(c.characteristics(golem).unwrap().has_subtype("Golem"));
    assert_eq!(c.object(forge3).unwrap().counter(&charge()), 0);
}

/// Myr Turbine: "{T}: Create a 1/1 colorless Myr artifact creature token."
#[test]
fn myr_turbine_makes_myr() {
    let s = Scenario::new().battlefield(P0, &[MYR_TURBINE]).build();
    let turbine = s.find_on_battlefield(P0, &MYR_TURBINE).unwrap();
    let i = ability_index(&s, turbine, "Create a 1/1");
    let c = settle(&activate(&s, P0, turbine, i, vec![], Payment::from_pool()).unwrap());
    let token = c
        .battlefield
        .iter()
        .copied()
        .find(|id| c.object(*id).unwrap().card.is_token)
        .expect("a Myr");
    let ch = c.characteristics(token).unwrap();
    assert!(ch.has_subtype("Myr") && !ch.has_subtype("Phyrexian"));
    assert!(ch.has_type(CardType::Artifact));
}

/// Myr Turbine: "{T}, Tap five untapped Myr you control: Search your library
/// for a Myr creature card, put it onto the battlefield, then shuffle."
/// Ruling: Myr that haven't been under your control since your turn began can
/// be tapped for the cost.
#[test]
fn myr_turbine_tutors_a_myr() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                MYR_TURBINE,
                MYR_SIRE,
                MYR_SIRE,
                MYR_SIRE,
                MYR_SIRE,
                MYR_SIRE,
            ],
        )
        .library(P0, &[SOL_RING, MYR_SIRE, FOREST])
        .build();
    let turbine = s.find_on_battlefield(P0, &MYR_TURBINE).unwrap();
    let myr = all_on_battlefield(&s, P0, &MYR_SIRE);
    assert_eq!(myr.len(), 5);
    let i = ability_index(&s, turbine, "Search your library");
    let pay5 = |ids: &[ObjectId]| Payment {
        additional: vec![AdditionalCost::Tap(ids.to_vec())],
        ..Payment::from_pool()
    };
    // Four Myr aren't enough.
    assert!(activate(&s, P0, turbine, i, vec![], pay5(&myr[..4])).is_err());
    let c = resolve_top(&activate(&s, P0, turbine, i, vec![], pay5(&myr)).unwrap());
    let sire = find_in_library(&c, P0, &MYR_SIRE).unwrap();
    let c = settle(&choose(&c, P0, vec![sire]));
    assert_eq!(all_on_battlefield(&c, P0, &MYR_SIRE).len(), 6);
    assert!(
        find_in_library(&c, P0, &SOL_RING).is_some(),
        "Sol Ring is not a Myr"
    );
    for id in &myr {
        assert!(c.object(*id).unwrap().tapped);
    }
}

/// Myr Welder: "Imprint — {T}: Exile target artifact card from a graveyard.
/// This creature has all activated abilities of all cards exiled with it."
/// Only artifact cards may be exiled.
#[test]
fn myr_welder_exiles_artifacts_and_gains_their_activated_abilities() {
    let s = Scenario::new()
        .battlefield(P0, &[MYR_WELDER])
        .graveyard(P1, &[TANGLE_HULK, LIGHTNING_BOLT])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let welder = s.find_on_battlefield(P0, &MYR_WELDER).unwrap();
    let hulk = s.find_in_graveyard(P1, &TANGLE_HULK).unwrap();
    let bolt = s.find_in_graveyard(P1, &LIGHTNING_BOLT).unwrap();
    let i = ability_index(&s, welder, "Exile target artifact card");
    assert!(
        activate(
            &s,
            P0,
            welder,
            i,
            vec![Target::Object(bolt)],
            Payment::from_pool()
        )
        .is_err(),
        "an instant isn't an artifact card"
    );
    let c = settle(
        &activate(
            &s,
            P0,
            welder,
            i,
            vec![Target::Object(hulk)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(c.find_in_graveyard(P1, &TANGLE_HULK).is_none());
    // It now has Tangle Hulk's "{2}{G}: Regenerate this creature."
    let regen = ability_index(&c, welder, "Regenerate");
    let c = settle(&activate(&c, P0, welder, regen, vec![], Payment::from_pool()).unwrap());
    assert!(c.find_on_battlefield(P0, &MYR_WELDER).is_some());
}

/// Myr Welder ruling: it has only the activated abilities of the exiled
/// cards, not Phyrexian Juggernaut's infect or its other abilities.
#[test]
fn myr_welder_gains_only_activated_abilities() {
    let s = Scenario::new()
        .battlefield(P0, &[MYR_WELDER])
        .graveyard(P1, &[PHYREXIAN_JUGGERNAUT])
        .build();
    let welder = s.find_on_battlefield(P0, &MYR_WELDER).unwrap();
    let jug = s.find_in_graveyard(P1, &PHYREXIAN_JUGGERNAUT).unwrap();
    let i = ability_index(&s, welder, "Exile target artifact card");
    let c = settle(
        &activate(
            &s,
            P0,
            welder,
            i,
            vec![Target::Object(jug)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(c.find_in_graveyard(P1, &PHYREXIAN_JUGGERNAUT).is_none());
    assert!(!c.has_keyword(welder, Keyword::Infect));
}

/// Thopter Assembly: "At the beginning of your upkeep, if you control no
/// Thopters other than this creature, return this creature to its owner's
/// hand and create five 1/1 colorless Thopter artifact creature tokens with
/// flying."
#[test]
fn thopter_assembly_returns_and_makes_five_thopters() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[THOPTER_ASSEMBLY])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = advance_until(&s, |s| {
        s.turn.step == Step::Upkeep && s.turn.active_player == P0 && !s.stack.is_empty()
    });
    let c = settle(&s);
    assert!(c.find_on_battlefield(P0, &THOPTER_ASSEMBLY).is_none());
    assert!(c.find_in_hand(P0, &THOPTER_ASSEMBLY).is_some());
    let tokens: Vec<ObjectId> = c
        .battlefield
        .iter()
        .copied()
        .filter(|id| c.object(*id).unwrap().card.is_token)
        .collect();
    assert_eq!(tokens.len(), 5);
    for t in tokens {
        assert!(c.has_keyword(t, Keyword::Flying));
        assert!(c.characteristics(t).unwrap().has_subtype("Thopter"));
        assert_eq!((c.power(t), c.toughness(t)), (Some(1), Some(1)));
    }
}

/// Thopter Assembly ruling: any Thopter you control (not only tokens) stops
/// the ability from triggering; an opponent's Thopter doesn't.
#[test]
fn thopter_assembly_does_nothing_with_another_thopter() {
    let upkeep = |own: bool| {
        let mut sc = Scenario::new()
            .active_player(P1)
            .step(Step::End)
            .battlefield(P0, &[THOPTER_ASSEMBLY])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5);
        sc = if own {
            sc.battlefield(P0, &[ORNITHOPTER])
        } else {
            sc.battlefield(P1, &[ORNITHOPTER])
        };
        let s = sc.build();
        advance_until(&s, |s| {
            s.turn.step == Step::Draw && s.turn.active_player == P0
        })
    };
    let own = upkeep(true);
    assert!(own.find_on_battlefield(P0, &THOPTER_ASSEMBLY).is_some());
    let theirs = upkeep(false);
    // The trigger went on the stack and has yet to resolve.
    let theirs = settle(&theirs);
    assert!(theirs.find_in_hand(P0, &THOPTER_ASSEMBLY).is_some());
}

/// Spine of Ish Sah: "When this artifact enters, destroy target permanent.
/// When this artifact is put into a graveyard from the battlefield, return
/// it to its owner's hand."
#[test]
fn spine_of_ish_sah_destroys_and_comes_back() {
    let s = Scenario::new()
        .hand(P0, &[SPINE_OF_ISH_SAH, SHATTER])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Colorless, 7)
        .mana(P0, ManaType::Red, 2)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let c = resolve_top(&cast(
        &s,
        P0,
        &SPINE_OF_ISH_SAH,
        vec![],
        Payment::from_pool(),
    ));
    let c = settle(&choose_targets(&c, P0, vec![Target::Object(giant)]));
    assert!(c.find_on_battlefield(P1, &HILL_GIANT).is_none());
    let spine = c.find_on_battlefield(P0, &SPINE_OF_ISH_SAH).unwrap();
    let c = settle(&resolve_top(&cast(
        &c,
        P0,
        &SHATTER,
        vec![Target::Object(spine)],
        Payment::from_pool(),
    )));
    assert!(c.find_on_battlefield(P0, &SPINE_OF_ISH_SAH).is_none());
    assert!(c.find_in_hand(P0, &SPINE_OF_ISH_SAH).is_some());
}

/// Contested War Zone: "Whenever a creature deals combat damage to you, that
/// creature's controller gains control of this land." It doesn't change hands
/// when its own controller's creature hits the opponent.
#[test]
fn contested_war_zone_changes_hands_on_combat_damage() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[CONTESTED_WAR_ZONE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let a = attack(&to_declare_attackers(&s), P1, &[bears], P0);
    let a = advance_until(&a, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    });
    let c = settle(&a);
    assert!(c.find_on_battlefield(P1, &CONTESTED_WAR_ZONE).is_some());
    assert!(c.find_on_battlefield(P0, &CONTESTED_WAR_ZONE).is_none());
    assert_eq!(c.player(P0).life, 18);
}

/// Contested War Zone stays put when its controller's creature hits the
/// opponent, and when its controller blocks the attacker.
#[test]
fn contested_war_zone_stays_without_damage_to_its_controller() {
    let s = Scenario::new()
        .battlefield(P0, &[CONTESTED_WAR_ZONE, GRIZZLY_BEARS])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let c = settle(&hit_unblocked(&s, bears));
    assert!(c.find_on_battlefield(P0, &CONTESTED_WAR_ZONE).is_some());
}

/// Contested War Zone: "{1}, {T}: Attacking creatures get +1/+0 until end of
/// turn." Ruling: every attacking creature, not just yours.
#[test]
fn contested_war_zone_pumps_all_attackers() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[CONTESTED_WAR_ZONE, FOREST])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let zone = s.find_on_battlefield(P0, &CONTESTED_WAR_ZONE).unwrap();
    let a = attack(&to_declare_attackers(&s), P1, &[bears], P0);
    let i = ability_index(&a, zone, "Attacking creatures get");
    // P1 has priority first; pass it to P0 only after the declaration.
    let a = if a.priority == Some(P0) {
        a
    } else {
        act(&a, GameAction::pass(P1))
    };
    let c = resolve_top(&activate(&a, P0, zone, i, vec![], Payment::tap(&[forest])).unwrap());
    assert_eq!(c.power(bears), Some(3));
    // A creature that wasn't attacking isn't affected.
    assert_eq!(c.power(giant), Some(3));
}

/// Inkmoth Nexus: "{1}: becomes a 1/1 Phyrexian Blinkmoth artifact creature
/// with flying and infect until end of turn. It's still a land."
#[test]
fn inkmoth_nexus_becomes_an_infect_flier() {
    let s = Scenario::new()
        .battlefield(P0, &[INKMOTH_NEXUS])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let nexus = s.find_on_battlefield(P0, &INKMOTH_NEXUS).unwrap();
    let i = ability_index(&s, nexus, "becomes a 1/1");
    let c = resolve_top(&activate(&s, P0, nexus, i, vec![], Payment::from_pool()).unwrap());
    let ch = c.characteristics(nexus).unwrap();
    assert!(ch.has_type(CardType::Land) && ch.has_type(CardType::Creature));
    assert!(ch.has_type(CardType::Artifact));
    assert!(ch.has_subtype("Phyrexian") && ch.has_subtype("Blinkmoth"));
    assert_eq!((c.power(nexus), c.toughness(nexus)), (Some(1), Some(1)));
    assert!(c.has_keyword(nexus, Keyword::Flying));
    assert!(c.has_keyword(nexus, Keyword::Infect));
    let hit = hit_unblocked(&c, nexus);
    assert_eq!(hit.player(P1).poison(), 1);
}

/// Inkmoth Nexus ruling: if it entered this turn it can't attack, but as a
/// land it taps for mana.
#[test]
fn inkmoth_nexus_that_just_entered_cant_attack() {
    let s = Scenario::new()
        .hand(P0, &[INKMOTH_NEXUS])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let c = play_land(&s, P0, &INKMOTH_NEXUS);
    let nexus = c.find_on_battlefield(P0, &INKMOTH_NEXUS).unwrap();
    let i = ability_index(&c, nexus, "becomes a 1/1");
    let c = resolve_top(&activate(&c, P0, nexus, i, vec![], Payment::from_pool()).unwrap());
    let d = to_declare_attackers(&c);
    assert!(try_declare_attack(&d, P0, &[nexus], P1).is_err());
}

/// Mirrorworks: "Whenever another nontoken artifact you control enters, you
/// may pay {2}. If you do, create a token that's a copy of that artifact."
#[test]
fn mirrorworks_copies_an_artifact_for_two() {
    let s = Scenario::new()
        .battlefield(P0, &[MIRRORWORKS])
        .hand(P0, &[SOL_RING])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let c = resolve_top(&cast(&s, P0, &SOL_RING, vec![], Payment::from_pool()));
    // The Ring entered; the trigger is on the stack.
    let c = resolve_top(&c);
    let yes = settle(&pay(&c, P0, Some(Payment::from_pool())));
    let rings = all_on_battlefield(&yes, P0, &SOL_RING);
    assert_eq!(rings.len(), 2);
    assert_eq!(
        rings
            .iter()
            .filter(|id| yes.object(**id).unwrap().card.is_token)
            .count(),
        1
    );
    // Declining the payment makes no token, and the copy itself (a token)
    // doesn't trigger another.
    let no = settle(&pay(&c, P0, None));
    assert_eq!(all_on_battlefield(&no, P0, &SOL_RING).len(), 1);
}

/// Mirrorworks isn't triggered by itself or by an opponent's artifact.
#[test]
fn mirrorworks_ignores_itself_and_opponents() {
    let s = Scenario::new()
        .hand(P0, &[MIRRORWORKS])
        .mana(P0, ManaType::Colorless, 7)
        .build();
    let c = settle(&resolve_top(&cast(
        &s,
        P0,
        &MIRRORWORKS,
        vec![],
        Payment::from_pool(),
    )));
    assert!(c.pending.is_none());
    assert_eq!(count_named(&c, P0, "Mirrorworks"), 1);
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[MIRRORWORKS])
        .hand(P1, &[SOL_RING])
        .mana(P1, ManaType::Colorless, 3)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let c = settle(&resolve_top(&cast(
        &s,
        P1,
        &SOL_RING,
        vec![],
        Payment::from_pool(),
    )));
    assert!(c.pending.is_none());
    assert_eq!(all_on_battlefield(&c, P1, &SOL_RING).len(), 1);
    assert!(all_on_battlefield(&c, P0, &SOL_RING).is_empty());
}

/// Mirrorworks ruling: if the artifact left the battlefield before the
/// ability resolves, you can still pay and get a copy of it as it last
/// existed.
#[test]
fn mirrorworks_copies_an_artifact_that_already_left() {
    let s = Scenario::new()
        .battlefield(P0, &[MIRRORWORKS])
        .hand(P0, &[SOL_RING, SHATTER])
        .mana(P0, ManaType::Colorless, 3)
        .mana(P0, ManaType::Red, 2)
        .build();
    let c = resolve_top(&cast(&s, P0, &SOL_RING, vec![], Payment::from_pool()));
    let ring = c.find_on_battlefield(P0, &SOL_RING).unwrap();
    // The trigger is on the stack; destroy the Ring in response.
    let c = resolve_top(&cast(
        &c,
        P0,
        &SHATTER,
        vec![Target::Object(ring)],
        Payment::from_pool(),
    ));
    assert!(c.find_on_battlefield(P0, &SOL_RING).is_none());
    let c = settle(&pay(&resolve_top(&c), P0, Some(Payment::from_pool())));
    let copies = all_on_battlefield(&c, P0, &SOL_RING);
    assert_eq!(copies.len(), 1);
    assert!(c.object(copies[0]).unwrap().card.is_token);
}
/// Knowledge Pool in play, its imprint resolved: each library lost its three
/// cards to it (P0's are `lib0`, P1's `lib1`). P0 holds
/// `hand0` and P1 `hand1`; P0 has mana for the Pool and two spells.
fn knowledge_pool_game(
    hand0: &[OracleId],
    hand1: &[OracleId],
    lib0: &[OracleId],
    lib1: &[OracleId],
) -> GameState {
    let s = Scenario::new()
        .hand(P0, &[&[KNOWLEDGE_POOL][..], hand0].concat())
        .hand(P1, hand1)
        .library(P0, lib0)
        .library(P1, lib1)
        .battlefield(P0, &[DARING_APPRENTICE])
        .mana(P0, ManaType::Colorless, 6)
        .mana(P0, ManaType::Red, 2)
        .mana(P1, ManaType::Red, 2)
        .build();
    cast_and_settle(&s, &KNOWLEDGE_POOL)
}

fn exiled_with_pool(s: &GameState) -> Vec<ObjectId> {
    let pool = s.find_on_battlefield(P0, &KNOWLEDGE_POOL).unwrap();
    s.object(pool).unwrap().exiled_with.clone()
}

/// Knowledge Pool: "Imprint — When this artifact enters, each player exiles
/// the top three cards of their library."
#[test]
fn knowledge_pool_exiles_three_from_each_library() {
    let c = knowledge_pool_game(
        &[],
        &[],
        &[GRIZZLY_BEARS, HILL_GIANT, SOL_RING, FOREST],
        &[ISLAND, FOREST, SERRA_ANGEL],
    );
    assert_eq!(c.player(P0).library.len(), 1);
    assert_eq!(c.player(P1).library.len(), 0);
    assert_eq!(exiled_with_pool(&c).len(), 6);
}

/// Knowledge Pool: a spell cast from a hand is exiled (it doesn't resolve),
/// and its caster may cast a different exiled card for free. The just-exiled
/// spell isn't among the choices, and lands can't be cast.
#[test]
fn knowledge_pool_swaps_the_spell_for_another_exiled_card() {
    let c = knowledge_pool_game(
        &[LIGHTNING_BOLT],
        &[],
        &[GRIZZLY_BEARS, ISLAND, HILL_GIANT],
        &[ISLAND, FOREST, SERRA_ANGEL],
    );
    let c = resolve_top(&cast(
        &c,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    // The Bolt is exiled, not resolved.
    assert_eq!(c.player(P1).life, 20);
    assert!(c.find_in_graveyard(P0, &LIGHTNING_BOLT).is_none());
    let bolt = exiled(&c, &LIGHTNING_BOLT);
    let bears = exiled(&c, &GRIZZLY_BEARS);
    let angel = exiled(&c, &SERRA_ANGEL);
    let giant = exiled(&c, &HILL_GIANT);
    match c.pending.clone() {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseObjects { candidates, .. },
            ..
        }) => {
            let mut got = candidates.clone();
            got.sort();
            let mut want = vec![bears, angel, giant];
            want.sort();
            assert_eq!(got, want, "no lands, and not the Bolt");
            assert!(!candidates.contains(&bolt));
        }
        other => panic!("expected a choice among exiled cards, got {other:?}"),
    }
    // Cast the opponent's Serra Angel for free.
    let c = choose(&c, P0, vec![angel]);
    let c = free_cast_offer(&c, P0);
    let c = settle(&c);
    assert!(c.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
    assert_eq!(c.player(P1).life, 20);
    // Cast from exile, not from a hand: the Pool doesn't trigger again.
    assert!(c.pending.is_none() && c.stack.is_empty());
}

/// Answers a pending free-cast offer by casting the offered card.
fn free_cast_offer(s: &GameState, player: PlayerId) -> GameState {
    match s.pending.clone() {
        Some(Decision::EffectChoice {
            choice: EffectChoice::CastIfAble { card, .. },
            ..
        }) => cast_from(s, player, card, vec![], free()).unwrap(),
        other => panic!("expected a cast offer, got {other:?}"),
    }
}

/// Knowledge Pool: the caster may decline to cast anything ("may").
#[test]
fn knowledge_pool_cast_is_optional() {
    let c = knowledge_pool_game(
        &[LIGHTNING_BOLT],
        &[],
        &[GRIZZLY_BEARS, ISLAND, HILL_GIANT],
        &[ISLAND, FOREST, SERRA_ANGEL],
    );
    let c = resolve_top(&cast(
        &c,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let c = choose(&c, P0, vec![]);
    assert!(c.pending.is_none());
    assert!(c.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    // The spell stays exiled.
    exiled(&c, &LIGHTNING_BOLT);
}

/// Knowledge Pool: an opponent's spell cast from their hand is exiled too, and
/// that opponent (not the Pool's controller) casts the other card.
#[test]
fn knowledge_pool_works_for_the_opponent() {
    let c = knowledge_pool_game(
        &[],
        &[LIGHTNING_BOLT],
        &[GRIZZLY_BEARS, ISLAND, HILL_GIANT],
        &[ISLAND, FOREST, SERRA_ANGEL],
    );
    // P0 passes with an empty stack: P1 may cast an instant.
    let c = act(&c, GameAction::pass(P0));
    let c = resolve_top(&cast(
        &c,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    assert_eq!(c.player(P0).life, 20, "the Bolt was exiled");
    let giant = exiled(&c, &HILL_GIANT);
    let c = choose(&c, P1, vec![giant]);
    let c = settle(&free_cast_offer(&c, P1));
    assert!(c.find_on_battlefield(P1, &HILL_GIANT).is_some());
    assert!(c.find_on_battlefield(P0, &HILL_GIANT).is_none());
}

/// Knowledge Pool ruling: if the original spell isn't exiled (it was
/// countered first), the ability does nothing and no card is cast.
#[test]
fn knowledge_pool_does_nothing_if_the_spell_was_countered_first() {
    let c = knowledge_pool_game(
        &[LIGHTNING_BOLT],
        &[],
        &[GRIZZLY_BEARS, ISLAND, HILL_GIANT],
        &[ISLAND, FOREST, SERRA_ANGEL],
    );
    let apprentice = c.find_on_battlefield(P0, &DARING_APPRENTICE).unwrap();
    let c = cast(
        &c,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let bolt = spell_at(&c, 0);
    let i = ability_index(&c, apprentice, "Counter target spell");
    let c = activate(
        &c,
        P0,
        apprentice,
        i,
        vec![Target::Object(bolt)],
        Payment::from_pool(),
    )
    .unwrap();
    // The Apprentice's ability resolves first, then the Pool's trigger.
    let c = resolve_top(&c);
    assert!(c.find_in_graveyard(P0, &LIGHTNING_BOLT).is_some());
    let c = resolve_top(&c);
    assert!(c.pending.is_none(), "no cast is offered");
    assert!(c.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(c.find_in_graveyard(P0, &LIGHTNING_BOLT).is_some());
}

/// Knowledge Pool ruling: with no nonland cards exiled, the original spell is
/// still exiled.
#[test]
fn knowledge_pool_exiles_the_spell_even_with_nothing_to_cast() {
    let c = knowledge_pool_game(
        &[LIGHTNING_BOLT],
        &[],
        &[ISLAND, FOREST, ISLAND],
        &[ISLAND, FOREST, ISLAND],
    );
    let c = resolve_top(&cast(
        &c,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert!(c.pending.is_none(), "nothing to cast");
    assert_eq!(c.player(P1).life, 20);
    exiled(&c, &LIGHTNING_BOLT);
}

/// Training Drone ruling: if it was declared as an attacker and stops being
/// equipped later in combat, it keeps attacking.
#[test]
fn training_drone_keeps_attacking_when_unequipped_mid_combat() {
    let s = Scenario::new()
        .battlefield(P0, &[TRAINING_DRONE, MOUNTAIN, MOUNTAIN])
        .attached(P0, &VIRIDIAN_CLAW, P0, &TRAINING_DRONE)
        .hand(P0, &[SHATTER])
        .build();
    let drone = s.find_on_battlefield(P0, &TRAINING_DRONE).unwrap();
    let claw = s.find_on_battlefield(P0, &VIRIDIAN_CLAW).unwrap();
    let mountains = all_on_battlefield(&s, P0, &MOUNTAIN);
    let a = attack(&to_declare_attackers(&s), P0, &[drone], P1);
    let a = resolve_top(&cast(
        &a,
        P0,
        &SHATTER,
        vec![Target::Object(claw)],
        Payment::tap(&mountains),
    ));
    assert!(a.find_on_battlefield(P0, &VIRIDIAN_CLAW).is_none());
    let c = advance_until(&a, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    });
    // 4 damage (the Claw's +1/+0 is gone).
    assert_eq!(c.player(P1).life, 16);
}
