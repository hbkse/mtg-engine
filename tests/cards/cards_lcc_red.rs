//! Behaviour tests for The Lost Caverns of Ixalan Commander (LCC) red
//! cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn creature(name: &str, types: &[&str], power: i32, toughness: i32) -> CardDefinition {
    CardDefinition::creature(
        OracleId::new(format!("test-{name}")),
        name,
        "{1}",
        types,
        power,
        toughness,
    )
}

fn count(s: &GameState, player: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == player && o.card.name == name)
        .count()
}

fn on_bf(s: &GameState, player: PlayerId, name: &str) -> ObjectId {
    s.find_on_battlefield_named(player, name)
        .unwrap_or_else(|| panic!("no {name}"))
}

/// Broadside Bombardiers: "Boast — Sacrifice another creature or artifact:
/// This creature deals damage equal to 2 plus the sacrificed permanent's
/// mana value to any target."
#[test]
fn broadside_bombardiers_fires_the_sacrificed_permanent() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BROADSIDE_BOMBARDIERS, MIND_STONE, MIND_STONE, FOREST])
        .permanent(
            P0,
            CardDefinition::creature_token("Rat", &[], &["Rat"], 1, 1),
        )
        .build();
    let bombardiers = bf(&s, P0, &BROADSIDE_BOMBARDIERS);
    let stones = s.find_all_on_battlefield(P0, &MIND_STONE);
    let boast = |s: &GameState, sacrificed: ObjectId| {
        let i = ability_index(s, bombardiers, "Boast");
        activate(
            s,
            P0,
            bombardiers,
            i,
            vec![Target::Player(P1)],
            sacrificing(sacrificed),
        )
    };
    // It didn't attack this turn.
    let idle = act(&s, GameAction::declare_attackers(P0, vec![]).build());
    assert!(boast(&idle, stones[0]).is_err());

    let s = attack(&s, P0, &[bombardiers], P1);
    assert!(boast(&s, bombardiers).is_err(), "another");
    assert!(boast(&s, bf(&s, P0, &FOREST)).is_err());
    let hit = resolve_top(&boast(&s, stones[0]).unwrap());
    assert_eq!(hit.player(P1).life, 16);
    assert!(boast(&hit, stones[1]).is_err(), "once each turn");
    // A token has mana value 0.
    let rat = on_bf(&s, P0, "Rat Token");
    assert_eq!(resolve_top(&boast(&s, rat).unwrap()).player(P1).life, 18);
}

/// Gemcutter Buccaneer: "Whenever this creature or another Pirate you
/// control enters, create a tapped Treasure token."
#[test]
fn gemcutter_buccaneer_makes_treasures_for_pirates() {
    let s = Scenario::new()
        .hand(
            P0,
            &[GEMCUTTER_BUCCANEER, GRIZZLY_BEARS, PROSPEROUS_PIRATES],
        )
        .battlefield(P0, &[])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GEMCUTTER_BUCCANEER,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(count(&s, P0, "Treasure Token"), 1);
    let treasure = on_bf(&s, P0, "Treasure Token");
    assert!(s.object(treasure).unwrap().tapped);
    let s = Scenario::new().mana(P0, ManaType::Green, 2).add_to(&s);
    let s = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert!(s.stack.is_empty(), "not a Pirate");
    let s = Scenario::new().mana(P0, ManaType::Blue, 5).add_to(&s);
    let s = resolve_top(&cast(
        &s,
        P0,
        &PROSPEROUS_PIRATES,
        vec![],
        Payment::from_pool(),
    ));
    // Its own enters trigger makes two more.
    assert_eq!(s.stack.len(), 2);
    let s = resolve_stack(&s);
    assert_eq!(count(&s, P0, "Treasure Token"), 4);
}

/// "Treasures you control are Equipment in addition to their other types
/// and have 'Equipped creature gets +2/+0,' equip Pirate {1}, and equip
/// {3}."
#[test]
fn gemcutter_buccaneer_makes_treasures_equipment() {
    let s = Scenario::new()
        .battlefield(P0, &[GEMCUTTER_BUCCANEER, GRIZZLY_BEARS])
        .permanent(P0, cards::token(&cards::token_ids::TREASURE).unwrap())
        .permanent(P1, cards::token(&cards::token_ids::TREASURE).unwrap())
        .mana(P0, ManaType::Colorless, 4)
        .hand(P0, &[MURDER])
        .build();
    let gemcutter = bf(&s, P0, &GEMCUTTER_BUCCANEER);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let treasure = on_bf(&s, P0, "Treasure Token");
    let is_equipment = |s: &GameState, id| s.characteristics(id).unwrap().is_equipment();
    assert!(is_equipment(&s, treasure));
    assert!(!is_equipment(&s, on_bf(&s, P1, "Treasure Token")));
    let equip = |s: &GameState, pirate: bool, to: ObjectId| {
        let i = s
            .abilities_of(treasure)
            .iter()
            .position(|a| match a {
                Ability::EquipQuality { .. } => pirate,
                Ability::Equip(_) => !pirate,
                _ => false,
            })
            .expect("an equip ability");
        activate(
            s,
            P0,
            treasure,
            i,
            vec![Target::Object(to)],
            Payment::from_pool(),
        )
    };
    assert!(equip(&s, true, bears).is_err(), "not a Pirate");
    let s = resolve_top(&equip(&s, true, gemcutter).unwrap());
    assert_eq!(pt(&s, gemcutter), (3, 3));
    assert_eq!(s.player(P0).mana_pool.total(), 3);
    let s = resolve_top(&equip(&s, false, bears).unwrap());
    assert_eq!(s.player(P0).mana_pool.total(), 0);
    assert_eq!(pt(&s, gemcutter), (1, 3));
    assert_eq!(pt(&s, bears), (4, 2));
    // Still a Treasure.
    assert!(s.abilities_of(treasure).iter().any(|a| a.is_mana_ability()));

    // Without the Buccaneer it's no Equipment, and comes off (704.5p).
    let s = Scenario::new().mana(P0, ManaType::Black, 3).add_to(&s);
    let s = resolve_top(&cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(gemcutter)],
        Payment::from_pool(),
    ));
    assert!(!is_equipment(&s, treasure));
    assert_eq!(s.object(treasure).unwrap().attached_to, None);
    assert_eq!(pt(&s, bears), (2, 2));
}

/// Ore-Rich Stalactite: "{T}: Add {R}. Spend this mana only to cast an
/// instant or sorcery spell."
#[test]
fn ore_rich_stalactite_pays_for_instants() {
    let s = Scenario::new()
        .battlefield(P0, &[ORE_RICH_STALACTITE_COSMIUM_CATALYST])
        .hand(P0, &[SHOCK, RAGING_GOBLIN])
        .build();
    let stalactite = bf(&s, P0, &ORE_RICH_STALACTITE_COSMIUM_CATALYST);
    let s = activate(&s, P0, stalactite, 0, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 1);
    assert!(try_cast(&s, P0, &RAGING_GOBLIN, vec![], Payment::from_pool()).is_err());
    assert!(
        try_cast(
            &s,
            P0,
            &SHOCK,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_ok()
    );
}

/// "Craft with four or more red instant and/or sorcery cards {3}{R}{R}";
/// Cosmium Catalyst: "Choose an exiled card used to craft this artifact at
/// random. You may cast that card without paying its mana cost."
#[test]
fn cosmium_catalyst_casts_a_random_material() {
    let s = Scenario::new()
        .battlefield(P0, &[ORE_RICH_STALACTITE_COSMIUM_CATALYST])
        .graveyard(P0, &[SHOCK, SHOCK, SHOCK, PYROCLASM, OPT, RAGING_GOBLIN])
        .mana(P0, ManaType::Red, 7)
        .build();
    let stalactite = bf(&s, P0, &ORE_RICH_STALACTITE_COSMIUM_CATALYST);
    let red: Vec<ObjectId> = s.player(P0).graveyard[..4].to_vec();
    let with = |other: &OracleId| {
        let mut m = red[..3].to_vec();
        m.push(s.find_in_graveyard(P0, other).unwrap());
        m
    };
    assert!(try_craft(&s, P0, stalactite, &red[..3]).is_err(), "four");
    assert!(try_craft(&s, P0, stalactite, &with(&OPT)).is_err(), "red");
    assert!(try_craft(&s, P0, stalactite, &with(&RAGING_GOBLIN)).is_err());
    let s = craft(&s, P0, stalactite, &red);
    let catalyst = on_bf(&s, P0, "Cosmium Catalyst");
    let i = ability_index(&s, catalyst, "at random");
    let s = resolve_top(&activate(&s, P0, catalyst, i, vec![], Payment::from_pool()).unwrap());
    let card = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::CastIfAble { card, .. },
            ..
        }) => *card,
        other => panic!("expected a cast, got {other:?}"),
    };
    let shock = s.object(card).unwrap().card.name == "Shock";
    let targets = if shock {
        vec![Target::Player(P1)]
    } else {
        vec![]
    };
    let taken = resolve_top(&cast_from(&s, P0, card, targets, free()).unwrap());
    assert_eq!(taken.player(P1).life, if shock { 18 } else { 20 });
    assert!(
        taken.find_in_graveyard(P0, &SHOCK).is_some() == shock,
        "the spell goes to the graveyard"
    );
    assert_eq!(exiled_owned_by(&taken, P0).len(), 3);
    let declined = option(&s, P0, 0);
    assert_eq!(exiled_owned_by(&declined, P0).len(), 4);
    assert_eq!(declined.player(P1).life, 20);
}

/// Wrathful Raptors: "Whenever a Dinosaur you control is dealt damage, it
/// deals that much damage to any target that isn't a Dinosaur."
#[test]
fn wrathful_raptors_pass_damage_on() {
    let s = Scenario::new()
        .battlefield(P0, &[WRATHFUL_RAPTORS, GRIZZLY_BEARS])
        .permanent(P0, creature("Longneck", &["Dinosaur"], 1, 1))
        .permanent(P1, creature("Hornback", &["Dinosaur"], 3, 3))
        .hand(P0, &[PYROCLASM, SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let raptors = bf(&s, P0, &WRATHFUL_RAPTORS);
    let longneck = on_bf(&s, P0, "Longneck");
    assert!(s.has_keyword(raptors, Keyword::Trample));
    // Lethal damage to the Longneck: it still deals it.
    let shock = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(longneck)],
        Payment::from_pool(),
    ));
    assert_eq!(count(&shock, P0, "Longneck"), 0);
    let hornback = on_bf(&shock, P1, "Hornback");
    let at = |target| {
        apply(
            &shock,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![target],
            },
            &ApplyFlags::NONE,
        )
    };
    assert!(at(Target::Object(hornback)).is_err(), "a Dinosaur");
    assert!(at(Target::Object(raptors)).is_err(), "a Dinosaur");
    let bears = bf(&shock, P0, &GRIZZLY_BEARS);
    assert!(at(Target::Object(bears)).is_ok());
    let s2 = resolve_top(&at(Target::Player(P1)).unwrap());
    assert_eq!(s2.player(P1).life, 18);

    // Each Dinosaur you control dealt damage at once triggers it, not the
    // opponent's.
    let s = Scenario::new().mana(P0, ManaType::Red, 1).add_to(&s);
    let s = resolve_top(&cast(&s, P0, &PYROCLASM, vec![], Payment::from_pool()));
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    assert!(s.pending.is_none());
    assert_eq!(s.stack.len(), 2);
    assert_eq!(resolve_stack(&s).player(P1).life, 16);
}
