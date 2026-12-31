//! Behaviour tests for The Lost Caverns of Ixalan (LCI) red cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// The card a discover offers and who's asked.
fn discover_offer(s: &GameState) -> (PlayerId, ObjectId) {
    match &s.pending {
        Some(Decision::EffectChoice {
            player,
            choice: EffectChoice::CastIfAble { card, .. },
            ..
        }) => (*player, *card),
        other => panic!("expected a discover cast, got {other:?}"),
    }
}

fn treasures(s: &GameState) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Treasure Token")
        .map(|o| o.id)
        .collect()
}

/// Hit the Mother Lode: discover 10, then tapped Treasures for the
/// difference between 10 and the discovered card's mana value; with
/// Curator of Sun's Creation, the discover triggers a second discover 10,
/// once each turn.
#[test]
fn hit_the_mother_lode_with_curator_of_suns_creation() {
    let s = Scenario::new()
        .battlefield(P0, &[CURATOR_OF_SUNS_CREATION])
        .hand(P0, &[HIT_THE_MOTHER_LODE])
        .library(P0, &[FOREST, GRIZZLY_BEARS, SAVANNAH_LIONS, SWAMP])
        .mana(P0, ManaType::Red, 7)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &HIT_THE_MOTHER_LODE,
        vec![],
        Payment::from_pool(),
    ));
    let (_, bears) = discover_offer(&s);
    assert_eq!(s.object(bears).unwrap().card.name, "Grizzly Bears");
    let s = option(&s, P0, 0);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    let made = treasures(&s);
    assert_eq!(made.len(), 8, "10 - 2");
    assert!(made.iter().all(|t| s.object(*t).unwrap().tapped));

    // Curator: discover 10 again; that discover doesn't trigger it again.
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let (_, lions) = discover_offer(&s);
    assert_eq!(s.object(lions).unwrap().card.name, "Savannah Lions");
    let s = option(&s, P0, 0);
    assert!(s.find_in_hand(P0, &SAVANNAH_LIONS).is_some());
    assert!(s.stack.is_empty(), "only once each turn");
    assert_eq!(treasures(&s).len(), 8);
}

/// Zoyowa's Justice: the target's owner shuffles it into their library and
/// discovers X (its mana value) from their own library, choosing to cast.
#[test]
fn zoyowas_justice_makes_the_owner_discover() {
    let s = Scenario::new()
        .hand(P0, &[ZOYOWAS_JUSTICE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .library(P1, &[SAVANNAH_LIONS])
        .library(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Red, 2)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ZOYOWAS_JUSTICE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let (player, card) = discover_offer(&s);
    assert_eq!(player, P1);
    assert_eq!(s.object(card).unwrap().owner, P1);
    let s = option(&s, P1, 0);
    assert_eq!(s.player(P1).hand.len(), 1);
    assert_eq!(s.player(P1).library.len(), 1);
    assert_eq!(s.player(P0).library.len(), 1, "P0's library untouched");
}

/// Equips `equipment` to `creature` (equip {N} paid from the pool) and
/// resolves it.
fn equip(s: &GameState, equipment: ObjectId, creature: ObjectId) -> GameState {
    let index = ability_index(s, equipment, "Equip");
    resolve_top(
        &activate(
            s,
            P0,
            equipment,
            index,
            vec![Target::Object(creature)],
            Payment::from_pool(),
        )
        .unwrap(),
    )
}

/// Dire Flail gives +2/+0; crafted into Dire Blunderbuss (+3/+0), the
/// equipped creature's attack may sacrifice another artifact to deal
/// damage equal to its power to a creature, never the Blunderbuss itself.
#[test]
fn dire_flail_crafts_into_dire_blunderbuss() {
    let s = Scenario::new()
        .battlefield(P0, &[DIRE_FLAIL_DIRE_BLUNDERBUSS, BEAR_CUB, MIND_STONE])
        .mana(P0, ManaType::Red, 7)
        .build();
    let flail = s
        .find_on_battlefield(P0, &DIRE_FLAIL_DIRE_BLUNDERBUSS)
        .unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let stone = s.find_on_battlefield(P0, &MIND_STONE).unwrap();
    let s = equip(&s, flail, cub);
    assert_eq!(s.power(cub), Some(4));
    let s = craft(&s, P0, flail, &[stone]);
    let buss = s.find_on_battlefield_named(P0, "Dire Blunderbuss").unwrap();
    assert_eq!(s.power(cub), Some(2), "a new object, unattached");
    let s = equip(&s, buss, cub);
    assert_eq!(s.power(cub), Some(5));

    let mut g = Game::from(
        Scenario::new()
            .battlefield_transformed(P0, &[DIRE_FLAIL_DIRE_BLUNDERBUSS])
            .battlefield(P0, &[BEAR_CUB, MIND_STONE])
            .battlefield(P1, &[HILL_GIANT])
            .mana(P0, ManaType::Red, 1)
            .unknown_library(P0, 3)
            .unknown_library(P1, 3),
    );
    let buss =
        g.s.find_on_battlefield_named(P0, "Dire Blunderbuss")
            .unwrap();
    let cub = g.bf(P0, &BEAR_CUB);
    let stone = g.bf(P0, &MIND_STONE);
    let giant = g.bf(P1, &HILL_GIANT);
    g.s = equip(&g.s, buss, cub);
    g.advance_to(1, Step::DeclareAttackers);
    g.attack(P0, &[cub], P1);
    g.resolve_top();
    match &g.s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::Sacrifice { candidates, .. },
            ..
        }) => assert_eq!(
            candidates,
            &vec![stone],
            "an artifact other than the Blunderbuss"
        ),
        other => panic!("expected the sacrifice choice, got {other:?}"),
    }
    g.s = choose(&g.s, P0, vec![stone]);
    g.s = choose_targets(&g.s, P0, vec![Target::Object(giant)]);
    g.resolve_top();
    assert!(g.s.find_in_graveyard(P1, &HILL_GIANT).is_some(), "5 damage");
}

/// Idol of the Deep King deals 2 damage as it enters; Sovereign's
/// Macuahuitl attaches itself as it enters.
#[test]
fn idol_of_the_deep_king_and_sovereigns_macuahuitl() {
    let s = Scenario::new()
        .hand(P0, &[IDOL_OF_THE_DEEP_KING_SOVEREIGNS_MACUAHUITL])
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &IDOL_OF_THE_DEEP_KING_SOVEREIGNS_MACUAHUITL,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!(s.player(P1).life, 18);

    let s = Scenario::new()
        .battlefield(P0, &[IDOL_OF_THE_DEEP_KING_SOVEREIGNS_MACUAHUITL, BEAR_CUB])
        .graveyard(P0, &[MIND_STONE])
        .mana(P0, ManaType::Red, 3)
        .build();
    let idol = s
        .find_on_battlefield(P0, &IDOL_OF_THE_DEEP_KING_SOVEREIGNS_MACUAHUITL)
        .unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let stone = s.find_in_graveyard(P0, &MIND_STONE).unwrap();
    let s = craft(&s, P0, idol, &[stone]);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(cub)]));
    let weapon = s
        .find_on_battlefield_named(P0, "Sovereign's Macuahuitl")
        .unwrap();
    assert_eq!(s.object(weapon).unwrap().attached_to, Some(cub));
    assert_eq!(s.power(cub), Some(4));
}

/// Saheeli's Lattice loots two for one; crafted with Dinosaurs, Mastercraft
/// Raptor's power is the total power of the cards used to craft it.
#[test]
fn saheelis_lattice_crafts_into_mastercraft_raptor() {
    let dino = |name: &str, power: i32| {
        CardDefinition::creature(
            OracleId::new(format!("test-{name}")),
            name,
            "{2}",
            &["Dinosaur"],
            power,
            power,
        )
    };
    let s = Scenario::new()
        .hand(P0, &[SAHEELIS_LATTICE_MASTERCRAFT_RAPTOR, SHOCK])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &SAHEELIS_LATTICE_MASTERCRAFT_RAPTOR,
        vec![],
        Payment::from_pool(),
    )));
    let shock = s.find_in_hand(P0, &SHOCK).unwrap();
    let s = choose(&s, P0, vec![shock]);
    assert_eq!(s.player(P0).hand.len(), 2);

    let s = Scenario::new()
        .battlefield(P0, &[SAHEELIS_LATTICE_MASTERCRAFT_RAPTOR, BEAR_CUB])
        .permanent(P0, dino("Raptor", 3))
        .card_in_graveyard(P0, dino("Brute", 6))
        .mana(P0, ManaType::Red, 5)
        .build();
    let lattice = s
        .find_on_battlefield(P0, &SAHEELIS_LATTICE_MASTERCRAFT_RAPTOR)
        .unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let raptor = s.find_on_battlefield_named(P0, "Raptor").unwrap();
    let brute = s.find_in_graveyard_named(P0, "Brute").unwrap();
    assert!(
        try_craft(&s, P0, lattice, &[cub]).is_err(),
        "not a Dinosaur"
    );
    let s = craft(&s, P0, lattice, &[raptor, brute]);
    let crafted = s
        .find_on_battlefield_named(P0, "Mastercraft Raptor")
        .unwrap();
    assert_eq!((s.power(crafted), s.toughness(crafted)), (Some(9), Some(4)));
}

/// Sunfire Torch: the equipped creature's attack may sacrifice the Torch to
/// deal 2 damage to any target.
#[test]
fn sunfire_torch_is_sacrificed_for_two_damage() {
    let mut g = Game::from(
        Scenario::new()
            .battlefield(P0, &[SUNFIRE_TORCH, BEAR_CUB])
            .mana(P0, ManaType::Red, 1)
            .unknown_library(P0, 3)
            .unknown_library(P1, 3),
    );
    let torch = g.bf(P0, &SUNFIRE_TORCH);
    let cub = g.bf(P0, &BEAR_CUB);
    g.s = equip(&g.s, torch, cub);
    assert_eq!(g.s.power(cub), Some(3));
    g.advance_to(1, Step::DeclareAttackers);
    g.attack(P0, &[cub], P1);
    g.resolve_top();
    g.s = choose(&g.s, P0, vec![torch]);
    g.s = choose_targets(&g.s, P0, vec![Target::Player(P1)]);
    g.resolve_top();
    assert_eq!(g.s.player(P1).life, 18);
    assert!(g.s.find_in_graveyard(P0, &SUNFIRE_TORCH).is_some());
}

/// Child of the Volcano grows at your end step if you descended.
#[test]
fn child_of_the_volcano_grows_if_you_descended() {
    let s = Scenario::new()
        .battlefield(P0, &[CHILD_OF_THE_VOLCANO])
        .graveyard_this_turn(P0, &[MOUNTAIN])
        .build();
    let child = s.find_on_battlefield(P0, &CHILD_OF_THE_VOLCANO).unwrap();
    assert!(s.has_keyword(child, Keyword::Trample));
    let s = through_end_step(&s);
    assert_eq!(s.power(child), Some(4));
    let quiet = Scenario::new()
        .battlefield(P0, &[CHILD_OF_THE_VOLCANO])
        .build();
    let quiet = through_end_step(&quiet);
    assert_eq!(quiet.power(child), Some(3));
}

/// Enterprising Scallywag makes a Treasure at your end step if you
/// descended.
#[test]
fn enterprising_scallywag_makes_a_treasure_if_you_descended() {
    let s = Scenario::new()
        .battlefield(P0, &[ENTERPRISING_SCALLYWAG])
        .creature_died_this_turn(true)
        .build();
    let s = through_end_step(&s);
    assert_eq!(treasures(&s).len(), 1);
    let quiet = Scenario::new()
        .battlefield(P0, &[ENTERPRISING_SCALLYWAG])
        .build();
    let quiet = through_end_step(&quiet);
    assert!(treasures(&quiet).is_empty());
}

/// Brass's Tunnel-Grinder: discard any number, draw that many plus one.
#[test]
fn brasss_tunnel_grinder_discards_and_draws_one_more() {
    let s = Scenario::new()
        .hand(
            P0,
            &[BRASSS_TUNNEL_GRINDER_TECUTLAN_THE_SEARING_RIFT, MOUNTAIN],
        )
        .library(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = cast(
        &s,
        P0,
        &BRASSS_TUNNEL_GRINDER_TECUTLAN_THE_SEARING_RIFT,
        vec![],
        Payment::from_pool(),
    );
    let s = resolve_top(&resolve_top(&s));
    let mountain = s.find_in_hand(P0, &MOUNTAIN).unwrap();
    let s = choose(&s, P0, vec![mountain]);
    assert_eq!(s.player(P0).hand.len(), 2, "discarded one, drew two");
    assert_eq!(s.player(P0).library.len(), 1);
}

/// Brass's Tunnel-Grinder: a bore counter each end step you descended; at
/// three they're removed and it transforms into Tecutlan.
#[test]
fn brasss_tunnel_grinder_bores_into_tecutlan() {
    let bore = || CounterKind::Named("bore".into());
    let position = |descended: bool| {
        let s = Scenario::new()
            .battlefield(P0, &[BRASSS_TUNNEL_GRINDER_TECUTLAN_THE_SEARING_RIFT])
            .counters(
                P0,
                &BRASSS_TUNNEL_GRINDER_TECUTLAN_THE_SEARING_RIFT,
                bore(),
                1,
            );
        if descended {
            s.graveyard_this_turn(P0, &[MOUNTAIN]).build()
        } else {
            s.build()
        }
    };
    let s = position(false);
    let grinder = s
        .find_on_battlefield(P0, &BRASSS_TUNNEL_GRINDER_TECUTLAN_THE_SEARING_RIFT)
        .unwrap();
    let s = through_end_step(&s);
    assert_eq!(s.object(grinder).unwrap().counter(&bore()), 1);

    let s = through_end_step(&position(true));
    assert_eq!(s.object(grinder).unwrap().counter(&bore()), 2);
    assert_eq!(face_name(&s, grinder), "Brass's Tunnel-Grinder");

    let s = Scenario::new()
        .battlefield(P0, &[BRASSS_TUNNEL_GRINDER_TECUTLAN_THE_SEARING_RIFT])
        .counters(
            P0,
            &BRASSS_TUNNEL_GRINDER_TECUTLAN_THE_SEARING_RIFT,
            bore(),
            2,
        )
        .graveyard_this_turn(P0, &[MOUNTAIN])
        .build();
    let s = through_end_step(&s);
    assert_eq!(face_name(&s, grinder), "Tecutlan, the Searing Rift");
    assert_eq!(s.object(grinder).unwrap().counter(&bore()), 0);
}

/// Tecutlan: a permanent spell cast with its mana discovers its mana value;
/// one cast without it doesn't.
#[test]
fn tecutlan_discovers_for_a_permanent_spell_cast_with_its_mana() {
    let position = || {
        Scenario::new()
            .battlefield_transformed(P0, &[BRASSS_TUNNEL_GRINDER_TECUTLAN_THE_SEARING_RIFT])
            .battlefield(P0, &[FOREST, FOREST])
            .hand(P0, &[GRIZZLY_BEARS])
            .library(P0, &[MOUNTAIN, LLANOWAR_ELVES])
            .build()
    };
    let s = position();
    let tecutlan = s
        .find_on_battlefield(P0, &BRASSS_TUNNEL_GRINDER_TECUTLAN_THE_SEARING_RIFT)
        .unwrap();
    let forests: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.name == "Forest")
        .map(|o| o.id)
        .collect();
    let s = cast(
        &s,
        P0,
        &GRIZZLY_BEARS,
        vec![],
        Payment::tap(&[tecutlan, forests[0]]),
    );
    assert_eq!(s.stack.len(), 2, "Tecutlan's trigger above the Bears");
    let s = resolve_top(&s);
    let (player, card) = discover_offer(&s);
    assert_eq!(player, P0);
    assert_eq!(s.object(card).unwrap().card.name, "Llanowar Elves");

    let s = position();
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::tap(&forests));
    assert_eq!(s.stack.len(), 1, "no Tecutlan mana, no discover");
}

/// Ojer Axonil: a red source you control dealing less noncombat damage than
/// its power to an opponent deals its power instead; damage to a creature
/// isn't changed. Dying, it returns tapped as Temple of Power.
#[test]
fn ojer_axonil_raises_red_damage_to_its_power() {
    let position = || {
        Scenario::new()
            .battlefield(P0, &[OJER_AXONIL_DEEPEST_MIGHT_TEMPLE_OF_POWER])
            .battlefield(P1, &[COLOSSAL_DREADMAW])
            .hand(P0, &[LIGHTNING_BOLT])
            .mana(P0, ManaType::Red, 1)
            .build()
    };
    let s = position();
    let ojer = s
        .find_on_battlefield(P0, &OJER_AXONIL_DEEPEST_MIGHT_TEMPLE_OF_POWER)
        .unwrap();
    assert!(s.has_keyword(ojer, Keyword::Trample));
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 16, "3 raised to Ojer Axonil's 4");

    let s = position();
    let dreadmaw = s.find_on_battlefield(P1, &COLOSSAL_DREADMAW).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(dreadmaw)],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(dreadmaw).unwrap().damage, 3);

    let s = Scenario::new()
        .battlefield(P0, &[OJER_AXONIL_DEEPEST_MIGHT_TEMPLE_OF_POWER])
        .hand(P0, &[MURDER])
        .mana(P0, ManaType::Black, 3)
        .build();
    let ojer = s
        .find_on_battlefield(P0, &OJER_AXONIL_DEEPEST_MIGHT_TEMPLE_OF_POWER)
        .unwrap();
    let s = cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(ojer)],
        Payment::from_pool(),
    );
    let s = resolve_top(&resolve_top(&s));
    let temple = s
        .find_on_battlefield(P0, &OJER_AXONIL_DEEPEST_MIGHT_TEMPLE_OF_POWER)
        .unwrap();
    assert_eq!(face_name(&s, temple), "Temple of Power");
    assert!(s.object(temple).unwrap().tapped);
}

/// Temple of Power transforms only if red sources you controlled dealt 4
/// or more noncombat damage this turn, added up over several sources.
#[test]
fn temple_of_power_needs_four_red_noncombat_damage() {
    let position = |burn: &[OracleId]| {
        Scenario::new()
            .battlefield_transformed(P0, &[OJER_AXONIL_DEEPEST_MIGHT_TEMPLE_OF_POWER])
            .hand(P0, burn)
            .mana(P0, ManaType::Red, 6)
            .build()
    };
    let burn_and_try = |s: GameState, spells: &[OracleId]| {
        let mut s = s;
        for spell in spells {
            s = resolve_top(&cast(
                &s,
                P0,
                spell,
                vec![Target::Player(P1)],
                Payment::from_pool(),
            ));
        }
        let temple = s
            .find_on_battlefield(P0, &OJER_AXONIL_DEEPEST_MIGHT_TEMPLE_OF_POWER)
            .unwrap();
        let index = ability_index(&s, temple, "Transform this land");
        activate(&s, P0, temple, index, vec![], Payment::from_pool())
    };
    assert!(
        burn_and_try(position(&[LIGHTNING_BOLT]), &[LIGHTNING_BOLT]).is_err(),
        "3 damage"
    );
    let s = burn_and_try(position(&[LIGHTNING_BOLT, SHOCK]), &[LIGHTNING_BOLT, SHOCK]).unwrap();
    let s = resolve_top(&s);
    let ojer = s
        .find_on_battlefield(P0, &OJER_AXONIL_DEEPEST_MIGHT_TEMPLE_OF_POWER)
        .unwrap();
    assert_eq!(face_name(&s, ojer), "Ojer Axonil, Deepest Might");
}

/// Ancestors' Aid: +2/+0 and first strike until end of turn, and a Treasure.
#[test]
fn ancestors_aid_pumps_and_makes_a_treasure() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[ANCESTORS_AID])
        .mana(P0, ManaType::Red, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ANCESTORS_AID,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(bears), Some(4));
    assert_eq!(s.toughness(bears), Some(2));
    assert!(s.has_keyword(bears, Keyword::FirstStrike));
    assert_eq!(treasures(&s).len(), 1);
}

/// Belligerent Yearling: another Dinosaur you control entering may set its
/// base power to that creature's power until end of turn; a non-Dinosaur
/// doesn't trigger it.
#[test]
fn belligerent_yearling_copies_a_dinosaurs_power() {
    let setup = || {
        Scenario::new()
            .battlefield(P0, &[BELLIGERENT_YEARLING])
            .hand(P0, &[PANICKED_ALTISAUR, GOBLIN_TOMB_RAIDER])
            .mana(P0, ManaType::Red, 7)
            .build()
    };
    let s = setup();
    let yearling = s.find_on_battlefield(P0, &BELLIGERENT_YEARLING).unwrap();
    assert_eq!(s.power(yearling), Some(3));
    let s = resolve_top(&cast(
        &s,
        P0,
        &PANICKED_ALTISAUR,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert_eq!(s.power(yearling), Some(4));
    assert_eq!(s.toughness(yearling), Some(2), "toughness is unchanged");

    let s = resolve_top(&cast(
        &setup(),
        P0,
        &PANICKED_ALTISAUR,
        vec![],
        Payment::from_pool(),
    ));
    let s = option(&resolve_top(&s), P0, 0);
    assert_eq!(s.power(yearling), Some(3), "declined");

    let s = resolve_top(&cast(
        &setup(),
        P0,
        &GOBLIN_TOMB_RAIDER,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.stack.is_empty() && s.pending.is_none(), "not a Dinosaur");
    assert_eq!(s.power(yearling), Some(3));
}

/// Bonehoard Dracosaur: at your upkeep exile the top two cards, a Dinosaur
/// for a land, a Treasure for a nonland, both for one of each.
#[test]
fn bonehoard_dracosaur_exiles_two_and_pays_off_per_kind() {
    let upkeep = |top: &[OracleId]| {
        let s = Scenario::new()
            .step(Step::End)
            .turn(2)
            .active_player(P1)
            .battlefield(P0, &[BONEHOARD_DRACOSAUR])
            .library(P0, top)
            .unknown_library(P1, 3)
            .build();
        let s = advance_until(&s, |s| {
            s.turn.active_player == P0 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
        });
        resolve_top(&s)
    };
    let dinosaurs = |s: &GameState| {
        s.permanents()
            .filter(|o| o.controller == P0 && o.card.name == "Dinosaur Token")
            .count()
    };
    let s = upkeep(&[MOUNTAIN, GRIZZLY_BEARS, FOREST]);
    exiled(&s, &MOUNTAIN);
    exiled(&s, &GRIZZLY_BEARS);
    assert_eq!((dinosaurs(&s), treasures(&s).len()), (1, 1));
    let s = upkeep(&[MOUNTAIN, FOREST, GRIZZLY_BEARS]);
    assert_eq!((dinosaurs(&s), treasures(&s).len()), (1, 0));
    let s = upkeep(&[GRIZZLY_BEARS, BEAR_CUB, FOREST]);
    assert_eq!((dinosaurs(&s), treasures(&s).len()), (0, 1));
}

/// Brazen Blademaster gets +2/+1 when it attacks while you control two or
/// more artifacts, itself not being one.
#[test]
fn brazen_blademaster_needs_two_artifacts() {
    let attack_with = |artifacts: &[OracleId]| {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[BRAZEN_BLADEMASTER])
            .battlefield(P0, artifacts)
            .build();
        let master = s.find_on_battlefield(P0, &BRAZEN_BLADEMASTER).unwrap();
        let s = attack(&s, P0, &[master], P1);
        let s = if s.stack.is_empty() {
            s
        } else {
            resolve_top(&s)
        };
        (s.power(master), s.toughness(master))
    };
    assert_eq!(attack_with(&[MIND_STONE, MIND_STONE]), (Some(4), Some(4)));
    assert_eq!(attack_with(&[MIND_STONE]), (Some(2), Some(3)));
}

/// Breeches: each Pirate attacking chooses a mode not yet chosen this turn.
#[test]
fn breeches_chooses_a_new_mode_for_each_pirate() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BREECHES_EAGER_PILLAGER, GOBLIN_TOMB_RAIDER, BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .library(P0, &[MOUNTAIN, FOREST])
        .build();
    let breeches = s.find_on_battlefield(P0, &BREECHES_EAGER_PILLAGER).unwrap();
    let raider = s.find_on_battlefield(P0, &GOBLIN_TOMB_RAIDER).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    // The Bear Cub isn't a Pirate: two triggers.
    let s = attack(&s, P0, &[breeches, raider, cub], P1);
    let available = |s: &GameState| match &s.pending {
        Some(Decision::TriggerMode { available, .. }) => available.clone(),
        other => panic!("expected a mode choice, got {other:?}"),
    };
    assert_eq!(available(&s), vec![0, 1, 2]);
    let s = option(&s, P0, 0);
    assert_eq!(available(&s), vec![1, 2], "the Treasure mode was chosen");
    let s = option(&s, P0, 1);
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(treasures(&s).len(), 1);
    assert!(s.cant_block(bears));
}

/// Breeches' third mode exiles the top card; you may play it this turn.
#[test]
fn breeches_third_mode_exiles_the_top_card() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BREECHES_EAGER_PILLAGER])
        .library(P0, &[MOUNTAIN, FOREST])
        .build();
    let breeches = s.find_on_battlefield(P0, &BREECHES_EAGER_PILLAGER).unwrap();
    let s = attack(&s, P0, &[breeches], P1);
    let s = resolve_top(&option(&s, P0, 2));
    exiled(&s, &MOUNTAIN);
}

/// Burning Sun Cavalry: +1/+1 on attacking or blocking only while you
/// control a Dinosaur.
#[test]
fn burning_sun_cavalry_needs_a_dinosaur() {
    let attack_with = |others: &[OracleId]| {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[BURNING_SUN_CAVALRY])
            .battlefield(P0, others)
            .build();
        let cavalry = s.find_on_battlefield(P0, &BURNING_SUN_CAVALRY).unwrap();
        let s = attack(&s, P0, &[cavalry], P1);
        let s = if s.stack.is_empty() {
            s
        } else {
            resolve_top(&s)
        };
        s.power(cavalry)
    };
    assert_eq!(attack_with(&[RAMPAGING_CERATOPS]), Some(3));
    assert_eq!(attack_with(&[GRIZZLY_BEARS]), Some(2));

    // Blocking.
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[BURNING_SUN_CAVALRY, RAMPAGING_CERATOPS])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cavalry = s.find_on_battlefield(P1, &BURNING_SUN_CAVALRY).unwrap();
    let s = attack(&s, P0, &[bears], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P1, cavalry, bears);
    let s = resolve_top(&s);
    assert_eq!(s.power(cavalry), Some(3));
}

fn test_cave(name: &str) -> CardDefinition {
    CardDefinition::land(OracleId::new(name), name).with_subtypes(&["Cave"])
}

/// Calamitous Cave-In: X damage to each creature and planeswalker, X the
/// Caves you control plus Cave cards in your graveyard (not theirs).
#[test]
fn calamitous_cave_in_counts_your_caves() {
    let s = Scenario::new()
        .hand(P0, &[CALAMITOUS_CAVE_IN])
        .permanent(P0, test_cave("test-cave-a"))
        .card_in_graveyard(P0, test_cave("test-cave-b"))
        .permanent(P1, test_cave("test-cave-c"))
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, BEAR_CUB])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CALAMITOUS_CAVE_IN,
        vec![],
        Payment::from_pool(),
    ));
    assert!(
        s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some(),
        "2 damage"
    );
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    assert!(
        s.find_on_battlefield(P1, &HILL_GIANT).is_some(),
        "3 toughness"
    );
}

/// Daring Discovery: up to three creatures can't block, then discover 4.
#[test]
fn daring_discovery_stops_blocks_and_discovers() {
    let s = Scenario::new()
        .hand(P0, &[DARING_DISCOVERY])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .library(P0, &[MOUNTAIN, SAVANNAH_LIONS])
        .mana(P0, ManaType::Red, 5)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DARING_DISCOVERY,
        vec![Target::Object(bears), Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert!(s.cant_block(bears) && s.cant_block(giant));
    let (player, card) = discover_offer(&s);
    assert_eq!(player, P0);
    assert_eq!(s.object(card).unwrap().card.name, "Savannah Lions");
    let s = option(&s, P0, 0);
    assert!(s.find_in_hand(P0, &SAVANNAH_LIONS).is_some());
}

/// Diamond Pick-Axe: indestructible, +1/+1, and the equipped creature makes
/// a Treasure whenever it attacks.
#[test]
fn diamond_pick_axe_makes_treasures_on_attack() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[DIAMOND_PICK_AXE])
        .mana(P0, ManaType::Red, 3)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DIAMOND_PICK_AXE,
        vec![],
        Payment::from_pool(),
    ));
    let axe = s.find_on_battlefield(P0, &DIAMOND_PICK_AXE).unwrap();
    assert!(s.has_keyword(axe, Keyword::Indestructible));
    let s = equip(&s, axe, cub);
    assert_eq!(s.power(cub), Some(3));

    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &DIAMOND_PICK_AXE, P0, &BEAR_CUB)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = attack(&s, P0, &[cub], P1);
    let s = resolve_top(&s);
    assert_eq!(treasures(&s).len(), 1);
}

/// Dinotomaton: when it enters, target creature you control gains menace.
#[test]
fn dinotomaton_gives_menace() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[DINOTOMATON])
        .mana(P0, ManaType::Red, 4)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(&s, P0, &DINOTOMATON, vec![], Payment::from_pool()));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert!(s.has_keyword(bears, Keyword::Menace));
    let tomaton = s.find_on_battlefield(P0, &DINOTOMATON).unwrap();
    assert!(s.has_keyword(tomaton, Keyword::Menace));
    let types = s.characteristics(tomaton).unwrap();
    assert!(types.has_subtype("Dinosaur") && types.has_subtype("Gnome"));
}

/// Dowsing Device: another artifact entering gives +1/+0 and haste; with
/// four artifacts it transforms into Geode Grotto, whose ability gives +X/+0.
#[test]
fn dowsing_device_transforms_with_four_artifacts() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                DOWSING_DEVICE_GEODE_GROTTO,
                GRIZZLY_BEARS,
                MIND_STONE,
                MIND_STONE,
            ],
        )
        .hand(P0, &[MIND_STONE])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(&s, P0, &MIND_STONE, vec![], Payment::from_pool()));
    // 4 artifacts: the trigger gives the Bears +1/+0, haste, then transforms.
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert_eq!(s.power(bears), Some(3));
    assert!(s.has_keyword(bears, Keyword::Haste));
    let grotto = s
        .find_on_battlefield(P0, &DOWSING_DEVICE_GEODE_GROTTO)
        .unwrap();
    assert_eq!(face_name(&s, grotto), "Geode Grotto");

    let s = Scenario::new()
        .battlefield_transformed(P0, &[DOWSING_DEVICE_GEODE_GROTTO])
        .battlefield(P0, &[GRIZZLY_BEARS, MIND_STONE, MIND_STONE])
        .mana(P0, ManaType::Red, 3)
        .build();
    let grotto = s
        .find_on_battlefield(P0, &DOWSING_DEVICE_GEODE_GROTTO)
        .unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let index = ability_index(&s, grotto, "{2}{R}");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            grotto,
            index,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.power(bears), Some(4), "+2 for two artifacts");
    assert!(s.has_keyword(bears, Keyword::Haste));
}

/// Dowsing Device stays an artifact below four artifacts, and the target is
/// optional.
#[test]
fn dowsing_device_below_four_artifacts_stays() {
    let s = Scenario::new()
        .battlefield(P0, &[DOWSING_DEVICE_GEODE_GROTTO, GRIZZLY_BEARS])
        .hand(P0, &[MIND_STONE])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &MIND_STONE, vec![], Payment::from_pool()));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Unchosen]));
    let device = s
        .find_on_battlefield(P0, &DOWSING_DEVICE_GEODE_GROTTO)
        .unwrap();
    assert_eq!(face_name(&s, device), "Dowsing Device");
}

/// Dreadmaw's Ire: +2/+2, trample, and a combat-damage trigger that destroys
/// an artifact the damaged player controls; only an attacking creature can
/// be targeted.
#[test]
fn dreadmaws_ire_destroys_an_artifact_on_damage() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[MIND_STONE])
        .hand(P0, &[DREADMAWS_IRE])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &DREADMAWS_IRE,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err(),
        "not attacking yet"
    );
    let s = attack(&s, P0, &[bears], P1);
    let s = resolve_top(&cast(
        &s,
        P0,
        &DREADMAWS_IRE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(bears), Some(4));
    assert!(s.has_keyword(bears, Keyword::Trample));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let stone = s.find_on_battlefield(P1, &MIND_STONE).unwrap();
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(stone)]));
    assert!(s.find_in_graveyard(P1, &MIND_STONE).is_some());
    assert_eq!(s.player(P1).life, 16);
}

/// Etali's Favor: enchant a creature you control; discover 3 as it enters;
/// +1/+1 and trample.
#[test]
fn etalis_favor_discovers_and_buffs() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .hand(P0, &[ETALIS_FAVOR])
        .library(P0, &[MOUNTAIN, SAVANNAH_LIONS])
        .mana(P0, ManaType::Red, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let opposing = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[ETALIS_FAVOR])
        .mana(P0, ManaType::Red, 3)
        .build();
    let theirs = opposing.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &opposing,
            P0,
            &ETALIS_FAVOR,
            vec![Target::Object(theirs)],
            Payment::from_pool()
        )
        .is_err(),
        "creature you control only"
    );
    let _ = giant;
    let s = resolve_top(&cast(
        &s,
        P0,
        &ETALIS_FAVOR,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(bears), Some(3));
    assert!(s.has_keyword(bears, Keyword::Trample));
    let s = resolve_top(&s);
    let (_, card) = discover_offer(&s);
    assert_eq!(s.object(card).unwrap().card.name, "Savannah Lions");
}

/// Geological Appraiser discovers 3 when cast.
#[test]
fn geological_appraiser_discovers_when_cast() {
    let s = Scenario::new()
        .hand(P0, &[GEOLOGICAL_APPRAISER])
        .library(P0, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GEOLOGICAL_APPRAISER,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let (player, card) = discover_offer(&s);
    assert_eq!(player, P0);
    assert_eq!(s.object(card).unwrap().card.name, "Savannah Lions");
}

/// Goblin Tomb Raider: +1/+0 and haste only while you control an artifact.
#[test]
fn goblin_tomb_raider_needs_an_artifact() {
    let s = Scenario::new()
        .battlefield(P0, &[GOBLIN_TOMB_RAIDER, MIND_STONE])
        .battlefield(P1, &[MIND_STONE])
        .build();
    let raider = s.find_on_battlefield(P0, &GOBLIN_TOMB_RAIDER).unwrap();
    assert_eq!(s.power(raider), Some(2));
    assert!(s.has_keyword(raider, Keyword::Haste));
    let s = Scenario::new()
        .battlefield(P0, &[GOBLIN_TOMB_RAIDER])
        .battlefield(P1, &[MIND_STONE])
        .build();
    let raider = s.find_on_battlefield(P0, &GOBLIN_TOMB_RAIDER).unwrap();
    assert_eq!(s.power(raider), Some(1), "their artifact doesn't count");
    assert!(!s.has_keyword(raider, Keyword::Haste));
}

/// Goldfury Strider: tap two untapped artifacts and/or creatures (itself
/// included) for +2/+0 on a creature, at sorcery speed.
#[test]
fn goldfury_strider_taps_two_for_a_pump() {
    let s = Scenario::new()
        .battlefield(P0, &[GOLDFURY_STRIDER, MIND_STONE, GRIZZLY_BEARS])
        .build();
    let strider = s.find_on_battlefield(P0, &GOLDFURY_STRIDER).unwrap();
    let stone = s.find_on_battlefield(P0, &MIND_STONE).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let index = ability_index(&s, strider, "Tap two untapped");
    let go = |tapped: &[ObjectId]| {
        activate(
            &s,
            P0,
            strider,
            index,
            vec![Target::Object(bears)],
            Payment {
                additional: vec![AdditionalCost::Tap(tapped.to_vec())],
                ..Payment::default()
            },
        )
    };
    assert!(go(&[stone]).is_err(), "two are required");
    let after = resolve_top(&go(&[stone, strider]).unwrap());
    assert_eq!(after.power(bears), Some(4));
    assert!(after.object(stone).unwrap().tapped);
}

/// Hotfoot Gnome gives another creature haste, never itself.
#[test]
fn hotfoot_gnome_gives_another_creature_haste() {
    let s = Scenario::new()
        .battlefield(P0, &[HOTFOOT_GNOME, GRIZZLY_BEARS])
        .build();
    let gnome = s.find_on_battlefield(P0, &HOTFOOT_GNOME).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let index = ability_index(&s, gnome, "Another target creature");
    assert!(
        activate(
            &s,
            P0,
            gnome,
            index,
            vec![Target::Object(gnome)],
            Payment::default()
        )
        .is_err(),
        "another creature"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            gnome,
            index,
            vec![Target::Object(bears)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(s.has_keyword(bears, Keyword::Haste));
}

/// Inti: discard on attack for a +1/+1 counter and trample on an attacker;
/// discarding exiles the top card, playable until your next end step.
#[test]
fn inti_discards_for_a_counter_and_exiles_the_top_card() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[INTI_SENESCHAL_OF_THE_SUN, GRIZZLY_BEARS])
        .hand(P0, &[FOREST])
        .library(P0, &[MOUNTAIN, SWAMP])
        .build();
    let inti = s
        .find_on_battlefield(P0, &INTI_SENESCHAL_OF_THE_SUN)
        .unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = attack(&s, P0, &[bears], P1);
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![s.find_in_hand(P0, &FOREST).unwrap()]);
    // The discard trigger and the reflexive trigger are both on the stack.
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Object(bears)])
    } else {
        s
    };
    let mut s = s;
    while !s.stack.is_empty() {
        s = match &s.pending {
            Some(Decision::TriggerTargets { .. }) => {
                choose_targets(&s, P0, vec![Target::Object(bears)])
            }
            _ => resolve_top(&s),
        };
    }
    assert_eq!(s.power(bears), Some(3));
    assert!(s.has_keyword(bears, Keyword::Trample));
    exiled(&s, &MOUNTAIN);
    let _ = inti;

    // Declined: nothing happens.
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[INTI_SENESCHAL_OF_THE_SUN, GRIZZLY_BEARS])
        .hand(P0, &[FOREST])
        .library(P0, &[MOUNTAIN])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = attack(&s, P0, &[bears], P1);
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![]);
    assert!(s.stack.is_empty());
    assert_eq!(s.power(bears), Some(2));
}

/// Magmatic Galleon: 5 damage to an opponent's creature as it enters; excess
/// noncombat damage to their creatures makes a Treasure (once for several
/// creatures); it crews 2.
#[test]
fn magmatic_galleon_deals_damage_and_makes_treasures_from_excess() {
    let s = Scenario::new()
        .hand(P0, &[MAGMATIC_GALLEON])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .mana(P0, ManaType::Red, 5)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MAGMATIC_GALLEON,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    // The excess trigger from its own damage.
    let s = if s.stack.is_empty() {
        s
    } else {
        resolve_top(&s)
    };
    assert_eq!(treasures(&s).len(), 1);

    // Exactly lethal isn't excess; a creature I control isn't counted.
    let s = Scenario::new()
        .battlefield(P0, &[MAGMATIC_GALLEON, GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 2)
        .build();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(theirs)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert!(treasures(&s).is_empty(), "2 damage to a 2/2 isn't excess");
    let galleon = s.find_on_battlefield(P0, &MAGMATIC_GALLEON).unwrap();
    assert_eq!(s.characteristics(galleon).unwrap().power, Some(5));
}

/// Panicked Altisaur: reach, and {T}: 2 damage to each opponent.
#[test]
fn panicked_altisaur_pings_each_opponent() {
    let s = Scenario::new()
        .battlefield(P0, &[PANICKED_ALTISAUR])
        .build();
    let dino = s.find_on_battlefield(P0, &PANICKED_ALTISAUR).unwrap();
    assert!(s.has_keyword(dino, Keyword::Reach));
    let index = ability_index(&s, dino, "deals 2 damage");
    let s = resolve_top(&activate(&s, P0, dino, index, vec![], Payment::default()).unwrap());
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).life, 20);
}

/// Plundering Pirate makes a Treasure as it enters.
#[test]
fn plundering_pirate_makes_a_treasure() {
    let s = Scenario::new()
        .hand(P0, &[PLUNDERING_PIRATE])
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PLUNDERING_PIRATE,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(treasures(&s).len(), 1);
}

/// Poetic Ingenuity: a Treasure for each attacking Dinosaur; a 3/1 Dinosaur
/// for the first artifact spell each turn only.
#[test]
fn poetic_ingenuity_rewards_dinosaurs_and_artifact_spells() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(
            P0,
            &[
                POETIC_INGENUITY,
                SCYTHECLAW_RAPTOR,
                RAMPAGING_CERATOPS,
                GRIZZLY_BEARS,
            ],
        )
        .build();
    let raptor = s.find_on_battlefield(P0, &SCYTHECLAW_RAPTOR).unwrap();
    let ceratops = s.find_on_battlefield(P0, &RAMPAGING_CERATOPS).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = attack(&s, P0, &[raptor, ceratops, bears], P1);
    assert_eq!(s.stack.len(), 1, "one trigger for the group");
    let s = resolve_top(&s);
    assert_eq!(treasures(&s).len(), 2, "two Dinosaurs attacked");

    let s = Scenario::new()
        .battlefield(P0, &[POETIC_INGENUITY])
        .hand(P0, &[MIND_STONE, MIND_STONE])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = resolve_top(&cast(&s, P0, &MIND_STONE, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    let dinosaurs = |s: &GameState| {
        s.permanents()
            .filter(|o| o.controller == P0 && o.card.name == "Dinosaur Token")
            .count()
    };
    assert_eq!(dinosaurs(&s), 1);
    let s = cast(&s, P0, &MIND_STONE, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1, "once each turn");
}

/// Rampaging Ceratops can't be blocked except by three or more creatures.
#[test]
fn rampaging_ceratops_needs_three_blockers() {
    let setup = |blockers: &[OracleId]| {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[RAMPAGING_CERATOPS])
            .battlefield(P1, blockers)
            .build();
        let ceratops = s.find_on_battlefield(P0, &RAMPAGING_CERATOPS).unwrap();
        let s = attack(&s, P0, &[ceratops], P1);
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
        });
        let blockers: Vec<ObjectId> = s.permanents_controlled_by(P1);
        (s, ceratops, blockers)
    };
    let declare = |s: &GameState, blockers: &[ObjectId], ceratops: ObjectId| {
        apply(
            s,
            GameAction::declare_blockers(
                P1,
                blockers
                    .iter()
                    .map(|b| BlockDeclaration {
                        blocker: *b,
                        attacker: ceratops,
                    })
                    .collect(),
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    let (s, ceratops, blockers) = setup(&[GRIZZLY_BEARS, BEAR_CUB, SAVANNAH_LIONS]);
    assert!(declare(&s, &blockers[..2], ceratops).is_err());
    assert!(declare(&s, &blockers[..1], ceratops).is_err());
    assert!(declare(&s, &blockers, ceratops).is_ok());
}

/// Rumbling Rockslide: damage equal to the lands you control (not theirs).
#[test]
fn rumbling_rockslide_counts_your_lands() {
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN, FOREST])
        .battlefield(P1, &[HILL_GIANT, FOREST, FOREST, FOREST, FOREST])
        .hand(P0, &[RUMBLING_ROCKSLIDE])
        .mana(P0, ManaType::Red, 4)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RUMBLING_ROCKSLIDE,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some(), "4 damage");
}

/// Scytheclaw Raptor: 4 damage to a player who casts a spell on someone
/// else's turn; none for a spell cast on their own turn.
#[test]
fn scytheclaw_raptor_punishes_casting_out_of_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[SCYTHECLAW_RAPTOR])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 1, "on your own turn: nothing");

    let s = Scenario::new()
        .battlefield(P0, &[SCYTHECLAW_RAPTOR])
        .hand(P1, &[SHOCK])
        .mana(P1, ManaType::Red, 1)
        .active_player(P1)
        .build();
    let s = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 1, "their turn: they may cast freely");

    let s = Scenario::new()
        .battlefield(P0, &[SCYTHECLAW_RAPTOR])
        .hand(P1, &[SHOCK])
        .mana(P1, ManaType::Red, 1)
        .build();
    let s = act(&s, GameAction::pass(P0));
    let s = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2, "your turn, their spell: the trigger");
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 16);
}

/// Seismic Monstrosaur: sacrifice a land to draw; Mountaincycling {2}.
#[test]
fn seismic_monstrosaur_draws_and_cycles() {
    let s = Scenario::new()
        .battlefield(P0, &[SEISMIC_MONSTROSAUR, FOREST])
        .library(P0, &[SWAMP])
        .mana(P0, ManaType::Red, 3)
        .build();
    let dino = s.find_on_battlefield(P0, &SEISMIC_MONSTROSAUR).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let index = ability_index(&s, dino, "Sacrifice a land");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            dino,
            index,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(forest)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert!(s.find_in_hand(P0, &SWAMP).is_some());
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());

    let s = Scenario::new()
        .hand(P0, &[SEISMIC_MONSTROSAUR])
        .library(P0, &[SWAMP, MOUNTAIN])
        .mana(P0, ManaType::Red, 2)
        .build();
    let card = s.find_in_hand(P0, &SEISMIC_MONSTROSAUR).unwrap();
    let index = ability_index(&s, card, "cycling");
    let s = activate(&s, P0, card, index, vec![], Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    let mountain = find_in_library(&s, P0, &MOUNTAIN).unwrap();
    let s = choose(&s, P0, vec![mountain]);
    assert!(s.find_in_hand(P0, &MOUNTAIN).is_some());
}

/// Sunshot Militia: tap two untapped artifacts and/or creatures you control
/// for 1 damage to each opponent.
#[test]
fn sunshot_militia_pings_for_two_taps() {
    let s = Scenario::new()
        .battlefield(P0, &[SUNSHOT_MILITIA, MIND_STONE, GRIZZLY_BEARS])
        .build();
    let militia = s.find_on_battlefield(P0, &SUNSHOT_MILITIA).unwrap();
    let stone = s.find_on_battlefield(P0, &MIND_STONE).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let index = ability_index(&s, militia, "Tap two untapped");
    let go = |tapped: &[ObjectId]| {
        activate(
            &s,
            P0,
            militia,
            index,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Tap(tapped.to_vec())],
                ..Payment::default()
            },
        )
    };
    assert!(go(&[bears]).is_err());
    let after = resolve_top(&go(&[stone, bears]).unwrap());
    assert_eq!(after.player(P1).life, 19);
}

/// Tectonic Hazard: 1 damage to each opponent and each creature they control.
#[test]
fn tectonic_hazard_hits_them_only() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS, GOBLIN_TOMB_RAIDER])
        .hand(P0, &[TECTONIC_HAZARD])
        .mana(P0, ManaType::Red, 1)
        .build();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TECTONIC_HAZARD,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P0).life, 20);
    assert!(
        s.find_in_graveyard(P1, &GOBLIN_TOMB_RAIDER).is_none(),
        "1/2"
    );
    assert_eq!(s.object(mine).unwrap().damage, 0);
}

/// Triumphant Chomp: 2, or the greatest power among your Dinosaurs.
#[test]
fn triumphant_chomp_uses_the_greatest_dinosaur_power() {
    let chomp = |mine: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, mine)
            .battlefield(P1, &[HILL_GIANT])
            .hand(P0, &[TRIUMPHANT_CHOMP])
            .mana(P0, ManaType::Red, 1)
            .build();
        let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &TRIUMPHANT_CHOMP,
            vec![Target::Object(giant)],
            Payment::from_pool(),
        ));
        s.find_in_graveyard(P1, &HILL_GIANT).is_some()
    };
    assert!(!chomp(&[]), "2 damage to a 3/3");
    assert!(!chomp(&[GRIZZLY_BEARS]), "not a Dinosaur");
    assert!(chomp(&[SCYTHECLAW_RAPTOR]), "4 damage");
}

/// Trumpeting Carnosaur: discover 5 as it enters; from hand, {2}{R} and
/// discard it for 3 damage to a creature or planeswalker.
#[test]
fn trumpeting_carnosaur_discovers_and_pings_from_hand() {
    let s = Scenario::new()
        .hand(P0, &[TRUMPETING_CARNOSAUR])
        .library(P0, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::Red, 6)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TRUMPETING_CARNOSAUR,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let (_, card) = discover_offer(&s);
    assert_eq!(s.object(card).unwrap().card.name, "Savannah Lions");

    let s = Scenario::new()
        .hand(P0, &[TRUMPETING_CARNOSAUR])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Red, 3)
        .build();
    let card = s.find_in_hand(P0, &TRUMPETING_CARNOSAUR).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let index = ability_index(&s, card, "Discard this card");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            card,
            index,
            vec![Target::Object(giant)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert!(s.find_in_graveyard(P0, &TRUMPETING_CARNOSAUR).is_some());
}

/// Volatile Wanderglyph: whenever it becomes tapped, you may discard a card;
/// if you do, draw a card.
#[test]
fn volatile_wanderglyph_loots_when_tapped() {
    let setup = || {
        Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[VOLATILE_WANDERGLYPH])
            .hand(P0, &[FOREST])
            .library(P0, &[SWAMP])
            .build()
    };
    let s = setup();
    let glyph = s.find_on_battlefield(P0, &VOLATILE_WANDERGLYPH).unwrap();
    let s = resolve_top(&attack(&s, P0, &[glyph], P1));
    let s = choose(&s, P0, vec![s.find_in_hand(P0, &FOREST).unwrap()]);
    assert!(s.find_in_hand(P0, &SWAMP).is_some());
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());

    let s = setup();
    let glyph = s.find_on_battlefield(P0, &VOLATILE_WANDERGLYPH).unwrap();
    let s = resolve_top(&attack(&s, P0, &[glyph], P1));
    let s = choose(&s, P0, vec![]);
    assert!(s.find_in_hand(P0, &SWAMP).is_none(), "declined: no draw");
}

/// Tecutlan: the spell's mana is what it was cast with (rule 608.2h), so
/// countering the spell doesn't stop the discover.
#[test]
fn tecutlan_discovers_for_a_countered_spell() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[BRASSS_TUNNEL_GRINDER_TECUTLAN_THE_SEARING_RIFT])
        .battlefield(P0, &[FOREST])
        .hand(P0, &[GRIZZLY_BEARS])
        .hand(P1, &[COUNTERSPELL])
        .mana(P1, ManaType::Blue, 2)
        .library(P0, &[MOUNTAIN, LLANOWAR_ELVES])
        .build();
    let find = |c: &OracleId| s.find_on_battlefield(P0, c).unwrap();
    let tecutlan = find(&BRASSS_TUNNEL_GRINDER_TECUTLAN_THE_SEARING_RIFT);
    let pay = Payment::tap(&[tecutlan, find(&FOREST)]);
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], pay);
    let s = act(&s, GameAction::pass(P0));
    let bears = vec![Target::Object(spell_at(&s, 0))];
    let s = resolve_top(&cast(&s, P1, &COUNTERSPELL, bears, Payment::from_pool()));
    let s = resolve_top(&s);
    let (_, card) = discover_offer(&s);
    assert_eq!(s.object(card).unwrap().card.name, "Llanowar Elves");
}
