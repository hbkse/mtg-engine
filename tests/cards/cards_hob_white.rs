//! Behaviour tests for the white The Hobbit (HOB) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Bilbo's Gambit: "Gift a Treasure. Return target spell to its owner's
/// hand. If the gift was promised, players can't cast spells this turn."
#[test]
fn bilbos_gambit_bounces_a_spell_and_with_the_gift_stops_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS, PLAINS, PLAINS, PLAINS])
        .hand(P0, &[SAVANNAH_LIONS, BILBOS_GAMBIT])
        .build();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let s = cast(&s, P0, &SAVANNAH_LIONS, vec![], Payment::tap(&plains[..1]));
    let lions = spell_at(&s, 0);
    let gift = Payment {
        additional: vec![AdditionalCost::Gift(P1)],
        ..Payment::tap(&plains[1..3])
    };
    let g = resolve_top(&cast(
        &s,
        P0,
        &BILBOS_GAMBIT,
        vec![Target::Object(lions)],
        gift,
    ));
    assert!(g.stack.is_empty());
    assert!(g.find_in_hand(P0, &SAVANNAH_LIONS).is_some(), "bounced");
    let treasures = g
        .permanents_controlled_by(P1)
        .into_iter()
        .filter(|id| g.object(*id).unwrap().card.name == "Treasure Token")
        .count();
    assert_eq!(treasures, 1, "the gift");
    assert!(
        try_cast(&g, P0, &SAVANNAH_LIONS, vec![], Payment::tap(&plains[3..])).is_err(),
        "players can't cast spells this turn"
    );

    let n = resolve_top(&cast(
        &s,
        P0,
        &BILBOS_GAMBIT,
        vec![Target::Object(lions)],
        Payment::tap(&plains[1..3]),
    ));
    assert!(n.find_in_hand(P0, &SAVANNAH_LIONS).is_some());
    assert!(try_cast(&n, P0, &SAVANNAH_LIONS, vec![], Payment::tap(&plains[3..])).is_ok());
}

/// Lake-town Lookout recruits when it dies (rule 701.70a): draw, discard,
/// and a 1/1 white Human Soldier only if the discarded card was nonland.
#[test]
fn lake_town_lookout_recruits_when_it_dies() {
    let dies_with = |top: OracleId| {
        let s = Scenario::new()
            .battlefield(P0, &[LAKE_TOWN_LOOKOUT])
            .hand(P0, &[LIGHTNING_BOLT])
            .library(P0, &[top])
            .mana(P0, ManaType::Red, 1)
            .build();
        let lookout = s.find_on_battlefield(P0, &LAKE_TOWN_LOOKOUT).unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Object(lookout)],
            Payment::from_pool(),
        ));
        // The dies trigger: the drawn card is the only one to discard.
        resolve_top(&s)
    };
    let s = dies_with(BEAR_CUB);
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    let soldier = s
        .find_on_battlefield_named(P0, "Human Soldier Token")
        .expect("a Human Soldier token");
    assert_eq!((s.power(soldier), s.toughness(soldier)), (Some(1), Some(1)));
    assert_eq!(
        s.characteristics(soldier).unwrap().colors,
        vec![Color::White]
    );

    let s = dies_with(FOREST);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert!(
        s.find_on_battlefield_named(P0, "Human Soldier Token")
            .is_none()
    );
}

/// Ori, Keeper of Songs: storied (rule 702.195a) gives its controller an
/// enduring story once they control three artifacts, legendaries and/or
/// Sagas (Ori counts itself); then Ori gets +1/+0 and has vigilance. The
/// story stays for the rest of the game (702.195b).
#[test]
fn ori_keeper_of_songs_gets_an_enduring_story() {
    let s = Scenario::new()
        .battlefield(P0, &[ORI_KEEPER_OF_SONGS, CHROMATIC_SPHERE])
        .hand(P0, &[CHROMATIC_SPHERE])
        .mana(P0, ManaType::White, 1)
        .build();
    let ori = s.find_on_battlefield(P0, &ORI_KEEPER_OF_SONGS).unwrap();
    assert!(!s.player(P0).enduring_story);
    assert_eq!(s.power(ori), Some(3));
    let s = resolve_top(&cast(
        &s,
        P0,
        &CHROMATIC_SPHERE,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.player(P0).enduring_story);
    assert_eq!(s.power(ori), Some(4));
    assert!(s.has_keyword(ori, Keyword::Vigilance));
}

fn test_gear(name: &str) -> CardDefinition {
    CardDefinition::equipment(OracleId::new(format!("test-{name}")), name, "{0}", "{3}")
}

/// Kíli the Resourceful: "As long as you have an enduring story, you may
/// pay {0} rather than pay the equip cost of the first equip ability you
/// activate each turn" (rule 118.9): with three artifacts and legendaries
/// (storied), the first equip this turn is free, the second isn't; without
/// an enduring story, no free equip.
#[test]
fn kili_the_resourceful_equips_for_free_once_each_turn_with_a_story() {
    let free = Payment {
        alternative: Some(AlternativeCost::Allowed),
        ..Payment::default()
    };
    let s = Scenario::new()
        .battlefield(P0, &[KILI_THE_RESOURCEFUL])
        .permanent(P0, test_gear("Gear One"))
        .card_in_hand(P0, test_gear("Gear Two"))
        .library(P0, &[PLAINS; 2])
        .build();
    // Casting the second Equipment gives the enduring story (702.195a);
    // Kíli's draw trigger resolves too.
    let two = s.find_in_hand_named(P0, "Gear Two").unwrap();
    let s = resolve_top(&resolve_top(
        &cast_from(&s, P0, two, vec![], Payment::default()).unwrap(),
    ));
    assert!(s.player(P0).enduring_story);
    let kili = s.find_on_battlefield(P0, &KILI_THE_RESOURCEFUL).unwrap();
    let one = s.find_on_battlefield_named(P0, "Gear One").unwrap();
    let two = s.find_on_battlefield_named(P0, "Gear Two").unwrap();
    let equip = |s: &GameState, gear| {
        s.abilities_of(gear)
            .iter()
            .position(mtg_engine::mechanics::equip::is_equip)
            .unwrap()
    };
    let s1 = activate(
        &s,
        P0,
        one,
        equip(&s, one),
        vec![Target::Object(kili)],
        free.clone(),
    )
    .unwrap();
    let s1 = resolve_top(&s1);
    assert_eq!(s1.object(one).unwrap().attached_to, Some(kili));
    assert!(
        activate(
            &s1,
            P0,
            two,
            equip(&s1, two),
            vec![Target::Object(kili)],
            free.clone()
        )
        .is_err(),
        "only the first equip ability each turn"
    );

    let story_less = Scenario::new()
        .battlefield(P0, &[KILI_THE_RESOURCEFUL])
        .permanent(P0, test_gear("Gear One"))
        .build();
    let kili = story_less
        .find_on_battlefield(P0, &KILI_THE_RESOURCEFUL)
        .unwrap();
    let one = story_less
        .find_on_battlefield_named(P0, "Gear One")
        .unwrap();
    assert!(
        activate(
            &story_less,
            P0,
            one,
            equip(&story_less, one),
            vec![Target::Object(kili)],
            free
        )
        .is_err(),
        "two artifacts and legendaries: no enduring story"
    );
}

/// Kíli the Resourceful: "Whenever another Dwarf or Equipment you control
/// enters, draw a card. This ability triggers only once each turn."
#[test]
fn kili_the_resourceful_draws_for_an_entering_equipment_once_each_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[KILI_THE_RESOURCEFUL])
        .card_in_hand(P0, test_gear("Gear One"))
        .card_in_hand(P0, test_gear("Gear Two"))
        .library(P0, &[PLAINS; 3])
        .build();
    let hand = s.player(P0).hand.len();
    let one = s.find_in_hand_named(P0, "Gear One").unwrap();
    let s = resolve_top(&cast_from(&s, P0, one, vec![], Payment::default()).unwrap());
    assert_eq!(s.stack.len(), 1, "the draw trigger");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), hand, "cast one, drew one");
    let two = s.find_in_hand_named(P0, "Gear Two").unwrap();
    let s = resolve_top(&cast_from(&s, P0, two, vec![], Payment::default()).unwrap());
    assert!(s.stack.is_empty(), "once each turn");
}

/// A triggered ability waiting for its target: the target is chosen (when
/// there was a choice to make) and the ability resolves.
fn target_and_resolve(s: &GameState, targets: Vec<Target>) -> GameState {
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(s, P0, targets)
    } else {
        s.clone()
    };
    resolve_top(&s)
}

/// A {0} test sorcery with this effect.
fn test_sorcery(name: &str, effect: Effect) -> CardDefinition {
    CardDefinition::sorcery(OracleId::new(format!("test-{name}")), name, "{0}")
        .spell(vec![], effect)
}

fn plus_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn named_permanents(s: &GameState, player: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents_controlled_by(player)
        .into_iter()
        .filter(|id| s.object(*id).unwrap().card.name == name)
        .collect()
}

fn act_pass(s: &GameState) -> GameState {
    apply(s, GameAction::pass(s.priority.unwrap()), &ApplyFlags::NONE).unwrap()
}

fn declare(
    s: &GameState,
    player: PlayerId,
    attackers: &[ObjectId],
    payment: Payment,
) -> Result<GameState, InvalidAction> {
    let defender = if player == P0 { P1 } else { P0 };
    apply(
        s,
        GameAction::declare_attackers(
            player,
            attackers
                .iter()
                .map(|a| AttackDeclaration {
                    attacker: *a,
                    target: AttackTarget::Player(defender),
                })
                .collect(),
        )
        .payment(payment)
        .build(),
        &ApplyFlags::NONE,
    )
}

/// Belladonna Took: the first resolution each turn gains 1 life, the second
/// draws a card, the third puts a +1/+1 counter on each creature you
/// control.
#[test]
fn belladonna_took_counts_its_resolutions_this_turn() {
    let maker = || {
        test_sorcery(
            "Token Maker",
            Effect::create_tokens(
                CardDefinition::creature_token("Spark", &[Color::White], &["Spark"], 1, 1),
                1,
            ),
        )
    };
    let mut s = Scenario::new()
        .battlefield(P0, &[BELLADONNA_TOOK])
        .card_in_hand(P0, maker())
        .card_in_hand(P0, maker())
        .card_in_hand(P0, maker())
        .library(P0, &[PLAINS])
        .build();
    let belladonna = s.find_on_battlefield(P0, &BELLADONNA_TOOK).unwrap();
    let life = s.player(P0).life;
    let mut after = vec![];
    for _ in 0..3 {
        let card = s.find_in_hand_named(P0, "Token Maker").unwrap();
        s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
        assert_eq!(s.stack.len(), 1, "the token's enter trigger");
        s = resolve_top(&s);
        after.push(s.clone());
    }
    assert_eq!(after[0].player(P0).life, life + 1);
    assert_eq!(after[0].player(P0).hand.len(), 2);
    assert_eq!(
        after[1].player(P0).life,
        life + 1,
        "the second time: no life"
    );
    assert_eq!(after[1].player(P0).hand.len(), 2, "cast one, drew one");
    assert_eq!(plus_counters(&after[1], belladonna), 0);
    assert_eq!(after[2].player(P0).hand.len(), 1);
    assert_eq!(plus_counters(&after[2], belladonna), 1);
    for spark in named_permanents(&after[2], P0, "Spark") {
        assert_eq!(plus_counters(&after[2], spark), 1);
    }
}

/// Bofur, Reliable Guardian // Concerted Care: the Adventure gives target
/// creature you control hexproof and indestructible, then Bofur goes on an
/// adventure (rule 716.3d) and can be cast from exile as a lifelinker.
#[test]
fn bofur_concerted_care_protects_then_bofur_is_cast_from_exile() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[BOFUR_RELIABLE_GUARDIAN_CONCERTED_CARE])
        .mana(P0, ManaType::White, 3)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let card = s
        .find_in_hand(P0, &BOFUR_RELIABLE_GUARDIAN_CONCERTED_CARE)
        .unwrap();
    let s = resolve_top(
        &cast_adventure(
            &s,
            P0,
            card,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.has_keyword(bear, Keyword::Hexproof));
    assert!(s.has_keyword(bear, Keyword::Indestructible));
    let bofur = exiled(&s, &BOFUR_RELIABLE_GUARDIAN_CONCERTED_CARE);
    let s = resolve_top(&cast_from(&s, P0, bofur, vec![], Payment::from_pool()).unwrap());
    let bofur = s
        .find_on_battlefield(P0, &BOFUR_RELIABLE_GUARDIAN_CONCERTED_CARE)
        .unwrap();
    assert!(s.has_keyword(bofur, Keyword::Lifelink));
}

/// Celebrate the Mountain-king: exiles an opponent's nonland permanent
/// until it leaves the battlefield, and recruits.
#[test]
fn celebrate_the_mountain_king_exiles_until_it_leaves_and_recruits() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[CELEBRATE_THE_MOUNTAIN_KING, THORINS_LAST_STAND])
        .library(P0, &[GIANT_GROWTH])
        .mana(P0, ManaType::White, 8)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CELEBRATE_THE_MOUNTAIN_KING,
        vec![],
        Payment::from_pool(),
    ));
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Object(bear)])
    } else {
        s
    };
    assert_eq!(s.stack.len(), 2);
    // Recruit: discard the drawn card.
    let s = resolve_top(&s);
    let growth = s.find_in_hand(P0, &GIANT_GROWTH).unwrap();
    let s = resolve_top(&choose(&s, P0, vec![growth]));
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none(), "exiled");
    assert!(
        s.find_in_graveyard(P0, &GIANT_GROWTH).is_some(),
        "recruited"
    );
    assert!(
        s.find_on_battlefield_named(P0, "Human Soldier Token")
            .is_some()
    );
    // Destroying the enchantment returns the bear (rule 610.3).
    let celebrate = s
        .find_on_battlefield(P0, &CELEBRATE_THE_MOUNTAIN_KING)
        .unwrap();
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &THORINS_LAST_STAND,
        vec![Target::Object(celebrate)],
        Payment::from_pool(),
        Some(1),
    ));
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some(), "returned");
}

/// Dáin, Lord of the Iron Hills: with an enduring story (Dáin and two
/// artifacts, rule 702.195a), creatures attacking Dáin's controller cost {1}
/// each (rule 508.1d); without one, attacking is free.
#[test]
fn dain_lord_of_the_iron_hills_taxes_attackers_with_a_story() {
    let at_attack = |spheres: usize| {
        let s = Scenario::new()
            .active_player(P1)
            .step(Step::BeginningOfCombat)
            .battlefield(P1, &[BEAR_CUB, FOREST])
            .battlefield(P0, &[DAIN_LORD_OF_THE_IRON_HILLS])
            .battlefield(P0, &vec![CHROMATIC_SPHERE; spheres])
            .build();
        advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
        })
    };
    let s = at_attack(2);
    assert!(s.player(P0).enduring_story);
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    assert!(declare(&s, P1, &[bear], Payment::default()).is_err());
    assert!(declare(&s, P1, &[bear], Payment::tap(&[forest])).is_ok());
    let s = at_attack(1);
    assert!(!s.player(P0).enduring_story);
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert!(declare(&s, P1, &[bear], Payment::default()).is_ok());
    let dain = s
        .find_on_battlefield(P0, &DAIN_LORD_OF_THE_IRON_HILLS)
        .unwrap();
    assert!(s.has_keyword(dain, Keyword::Vigilance));
}

/// Dwarven Provisioner: "{3}{W}: Creatures you control get +1/+1 until end
/// of turn."
#[test]
fn dwarven_provisioner_pumps_the_team() {
    let s = Scenario::new()
        .battlefield(P0, &[DWARVEN_PROVISIONER, BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::White, 4)
        .build();
    let provisioner = s.find_on_battlefield(P0, &DWARVEN_PROVISIONER).unwrap();
    let s = resolve_top(&activate(&s, P0, provisioner, 0, vec![], Payment::from_pool()).unwrap());
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert_eq!(
        (s.power(provisioner), s.toughness(provisioner)),
        (Some(3), Some(3))
    );
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(3), Some(3)));
    assert_eq!(s.power(theirs), Some(2));
}

/// Dwarven Shortsword: its enter trigger creates a 2/2 red Dwarf and
/// attaches the Shortsword to it (+1/+2).
#[test]
fn dwarven_shortsword_makes_a_dwarf_and_equips_it() {
    let s = Scenario::new()
        .hand(P0, &[DWARVEN_SHORTSWORD])
        .mana(P0, ManaType::White, 4)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &DWARVEN_SHORTSWORD,
        vec![],
        Payment::from_pool(),
    )));
    let dwarf = s.find_on_battlefield_named(P0, "Dwarf Token").unwrap();
    let sword = s.find_on_battlefield(P0, &DWARVEN_SHORTSWORD).unwrap();
    assert_eq!(s.object(sword).unwrap().attached_to, Some(dwarf));
    assert_eq!((s.power(dwarf), s.toughness(dwarf)), (Some(3), Some(4)));
    assert_eq!(s.characteristics(dwarf).unwrap().colors, vec![Color::Red]);
}

/// Eagle of the Great Shelf: attacking, it gets +1/+1 for each other
/// creature you control.
#[test]
fn eagle_of_the_great_shelf_grows_as_it_attacks() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[EAGLE_OF_THE_GREAT_SHELF, BEAR_CUB, BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let eagle = s
        .find_on_battlefield(P0, &EAGLE_OF_THE_GREAT_SHELF)
        .unwrap();
    assert!(s.has_keyword(eagle, Keyword::Flying));
    let s = resolve_top(&attack(&s, P0, &[eagle], P1));
    assert_eq!((s.power(eagle), s.toughness(eagle)), (Some(4), Some(7)));
}

/// The Eagles Are Coming!: unkicked, one creature you own returns to hand;
/// kicked, any number; at the next upkeep, a 4/4 white flying Bird Soldier
/// for each creature returned.
#[test]
fn the_eagles_are_coming_returns_creatures_then_birds_arrive() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, BEAR_CUB])
        .battlefield(P0, &[PLAINS; 6])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[THE_EAGLES_ARE_COMING])
        .library(P0, &[PLAINS; 3])
        .library(P1, &[PLAINS; 3])
        .build();
    let bears = s.find_all_on_battlefield(P0, &BEAR_CUB);
    let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    assert!(
        try_cast(
            &s,
            P0,
            &THE_EAGLES_ARE_COMING,
            vec![Target::Object(theirs)],
            Payment::tap(&plains[..2])
        )
        .is_err(),
        "only creatures you own"
    );
    let birds = |s: &GameState| {
        let s = advance_until(s, |s| s.turn.number == 2 && s.turn.step == Step::Draw);
        let birds = named_permanents(&s, P0, "Bird Soldier Token");
        for id in &birds {
            assert_eq!((s.power(*id), s.toughness(*id)), (Some(4), Some(4)));
            assert!(s.has_keyword(*id, Keyword::Flying));
            assert_eq!(s.characteristics(*id).unwrap().colors, vec![Color::White]);
        }
        birds.len()
    };
    let one = resolve_top(&cast(
        &s,
        P0,
        &THE_EAGLES_ARE_COMING,
        vec![Target::Object(bears[0])],
        Payment::tap(&plains[..2]),
    ));
    assert_eq!(one.player(P0).hand.len(), 1);
    assert_eq!(birds(&one), 1);
    let two = resolve_top(&cast(
        &s,
        P0,
        &THE_EAGLES_ARE_COMING,
        vec![Target::Object(bears[0]), Target::Object(bears[1])],
        kicked(&plains),
    ));
    assert_eq!(two.player(P0).hand.len(), 2);
    assert_eq!(birds(&two), 2);
}

/// Esgaroth Garrison: power equal to the number of creatures you control;
/// it recruits as it enters.
#[test]
fn esgaroth_garrison_counts_creatures_and_recruits() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[ESGAROTH_GARRISON])
        .library(P0, &[GIANT_GROWTH])
        .mana(P0, ManaType::White, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ESGAROTH_GARRISON,
        vec![],
        Payment::from_pool(),
    ));
    let garrison = s.find_on_battlefield(P0, &ESGAROTH_GARRISON).unwrap();
    assert_eq!(
        (s.power(garrison), s.toughness(garrison)),
        (Some(2), Some(5))
    );
    let s = resolve_top(&s);
    assert!(
        s.find_on_battlefield_named(P0, "Human Soldier Token")
            .is_some()
    );
    assert_eq!(s.power(garrison), Some(3));
}

/// Fíli the Pathfinder: Fíli or another nontoken Dwarf entering makes a
/// Dwarf token (the token itself doesn't trigger it); with an enduring
/// story, creatures you control get +1/+1.
#[test]
fn fili_the_pathfinder_makes_dwarves_and_pumps_with_a_story() {
    let s = Scenario::new()
        .battlefield(P0, &[CHROMATIC_SPHERE])
        .hand(
            P0,
            &[FILI_THE_PATHFINDER, DWARVEN_PROVISIONER, CHROMATIC_SPHERE],
        )
        .mana(P0, ManaType::White, 7)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FILI_THE_PATHFINDER,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 1, "Fíli's own trigger");
    let s = resolve_top(&s);
    assert!(s.stack.is_empty(), "a Dwarf token doesn't trigger it");
    let s = resolve_top(&cast(
        &s,
        P0,
        &DWARVEN_PROVISIONER,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let dwarves = named_permanents(&s, P0, "Dwarf Token");
    assert_eq!(dwarves.len(), 2);
    let fili = s.find_on_battlefield(P0, &FILI_THE_PATHFINDER).unwrap();
    assert!(!s.player(P0).enduring_story);
    assert_eq!(s.power(fili), Some(2));
    // A second artifact: Fíli and two artifacts make an enduring story.
    let s = resolve_top(&cast(
        &s,
        P0,
        &CHROMATIC_SPHERE,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.player(P0).enduring_story);
    assert_eq!((s.power(fili), s.toughness(fili)), (Some(3), Some(3)));
    assert_eq!(s.power(dwarves[0]), Some(3));
}

/// Gleaming Splendor: "{2}{W}: Two target players each draw a card"; an
/// opponent's second card drawn this turn makes you a Treasure.
#[test]
fn gleaming_splendor_draws_and_treasures_on_the_second_draw() {
    let s = Scenario::new()
        .battlefield(P0, &[GLEAMING_SPLENDOR])
        .library(P0, &[PLAINS; 3])
        .library(P1, &[PLAINS; 3])
        .mana(P0, ManaType::White, 6)
        .build();
    let splendor = s.find_on_battlefield(P0, &GLEAMING_SPLENDOR).unwrap();
    let both = vec![Target::Player(P0), Target::Player(P1)];
    assert!(
        activate(
            &s,
            P0,
            splendor,
            1,
            vec![Target::Player(P1), Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err(),
        "two different players"
    );
    let s =
        resolve_top(&activate(&s, P0, splendor, 1, both.clone(), Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P1).hand.len(), 1);
    assert!(s.stack.is_empty(), "the first card: no trigger");
    let s = resolve_top(&activate(&s, P0, splendor, 1, both, Payment::from_pool()).unwrap());
    assert_eq!(s.stack.len(), 1, "their second card");
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield_named(P0, "Treasure Token").is_some());
    assert!(s.find_on_battlefield_named(P1, "Treasure Token").is_none());
}

/// Iron Hills Blacksmith: a double striker that makes an Axe (Equipment
/// "+1/+0", equip {2}).
#[test]
fn iron_hills_blacksmith_makes_an_axe() {
    let s = Scenario::new()
        .hand(P0, &[IRON_HILLS_BLACKSMITH])
        .mana(P0, ManaType::White, 4)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &IRON_HILLS_BLACKSMITH,
        vec![],
        Payment::from_pool(),
    )));
    let smith = s.find_on_battlefield(P0, &IRON_HILLS_BLACKSMITH).unwrap();
    assert!(s.has_keyword(smith, Keyword::DoubleStrike));
    let axe = s.find_on_battlefield_named(P0, "Axe").unwrap();
    assert!(s.characteristics(axe).unwrap().colors.is_empty());
    let equip = s
        .abilities_of(axe)
        .iter()
        .position(mtg_engine::mechanics::equip::is_equip)
        .unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            axe,
            equip,
            vec![Target::Object(smith)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!((s.power(smith), s.toughness(smith)), (Some(2), Some(1)));
}

/// Lake-town Toymaker: at the beginning of combat on your turn, if you've
/// drawn two or more cards this turn, another target creature you control
/// gets +3/+0 and first strike.
#[test]
fn lake_town_toymaker_arms_a_creature_after_two_draws() {
    let at_combat = |draws: i32| {
        let s = Scenario::new()
            .battlefield(P0, &[LAKE_TOWN_TOYMAKER, BEAR_CUB])
            .card_in_hand(P0, test_sorcery("Draw Some", Effect::draw(draws)))
            .library(P0, &[PLAINS; 3])
            .build();
        let card = s.find_in_hand_named(P0, "Draw Some").unwrap();
        let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
        advance_until(&s, |s| s.turn.step == Step::BeginningOfCombat)
    };
    let s = at_combat(2);
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = target_and_resolve(&s, vec![Target::Object(bear)]);
    assert_eq!(s.power(bear), Some(5));
    assert!(s.has_keyword(bear, Keyword::FirstStrike));
    let s = at_combat(1);
    assert!(
        s.stack.is_empty() && s.pending.is_none(),
        "one card: no trigger"
    );
}

/// Magnificent End: 5 damage to target creature, {3} cheaper when the
/// target is tapped.
#[test]
fn magnificent_end_is_cheaper_against_a_tapped_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS, PLAINS])
        .battlefield(P1, &[SERRA_ANGEL])
        .battlefield_tapped(P1, &[SERRA_ANGEL])
        .hand(P0, &[MAGNIFICENT_END])
        .build();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let angels = s.find_all_on_battlefield(P1, &SERRA_ANGEL);
    let (untapped, tapped) = if s.object(angels[0]).unwrap().tapped {
        (angels[1], angels[0])
    } else {
        (angels[0], angels[1])
    };
    assert!(
        try_cast(
            &s,
            P0,
            &MAGNIFICENT_END,
            vec![Target::Object(untapped)],
            Payment::tap(&plains)
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &MAGNIFICENT_END,
        vec![Target::Object(tapped)],
        Payment::tap(&plains),
    ));
    assert_eq!(s.find_all_on_battlefield(P1, &SERRA_ANGEL), vec![untapped]);
}

/// Moment of Glory: a +1/+1 counter on target creature you control; cast
/// from the graveyard (flashback), also one on each other creature you
/// control.
#[test]
fn moment_of_glory_counters_one_then_all_with_flashback() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, BEAR_CUB])
        .hand(P0, &[MOMENT_OF_GLORY])
        .mana(P0, ManaType::White, 6)
        .build();
    let bears = s.find_all_on_battlefield(P0, &BEAR_CUB);
    let s = resolve_top(&cast(
        &s,
        P0,
        &MOMENT_OF_GLORY,
        vec![Target::Object(bears[0])],
        Payment::from_pool(),
    ));
    assert_eq!(
        (plus_counters(&s, bears[0]), plus_counters(&s, bears[1])),
        (1, 0)
    );
    let card = s.find_in_graveyard(P0, &MOMENT_OF_GLORY).unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            card,
            vec![Target::Object(bears[0])],
            Payment {
                alternative: Some(AlternativeCost::Flashback),
                ..Payment::default()
            },
        )
        .unwrap(),
    );
    assert_eq!(
        (plus_counters(&s, bears[0]), plus_counters(&s, bears[1])),
        (2, 1)
    );
}

/// The Mountain-king's Return, chapter II: return a creature card with
/// mana value 3 or less from your graveyard to the battlefield.
#[test]
fn the_mountain_kings_return_chapter_two_reanimates() {
    let mut g = Game::from(
        Scenario::new()
            .battlefield(P0, &[THE_MOUNTAIN_KINGS_RETURN])
            .graveyard(P0, &[BEAR_CUB, SERRA_ANGEL])
            .step(Step::Draw),
    );
    g.pass();
    g.pass();
    let bear = g.s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let angel = g.s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    assert!(
        apply(
            &g.s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(angel)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "mana value 5"
    );
    g.s = target_and_resolve(&g.s, vec![Target::Object(bear)]);
    assert!(g.s.find_on_battlefield(P0, &BEAR_CUB).is_some());
}

/// The Mountain-king's Return, chapters I and III: recruit as it enters;
/// a +1/+1 counter on up to one target creature, then it's sacrificed.
#[test]
fn the_mountain_kings_return_chapters_one_and_three() {
    let s = Scenario::new()
        .hand(P0, &[THE_MOUNTAIN_KINGS_RETURN])
        .library(P0, &[GIANT_GROWTH])
        .mana(P0, ManaType::White, 3)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &THE_MOUNTAIN_KINGS_RETURN,
        vec![],
        Payment::from_pool(),
    )));
    assert!(
        s.find_on_battlefield_named(P0, "Human Soldier Token")
            .is_some()
    );

    let mut g = Game::from(
        Scenario::new()
            .battlefield(P0, &[THE_MOUNTAIN_KINGS_RETURN, BEAR_CUB])
            .counters(P0, &THE_MOUNTAIN_KINGS_RETURN, CounterKind::lore(), 1)
            .step(Step::Draw),
    );
    g.pass();
    g.pass();
    let bear = g.bf(P0, &BEAR_CUB);
    g.s = target_and_resolve(&g.s, vec![Target::Object(bear)]);
    assert_eq!(plus_counters(&g.s, bear), 1);
    assert!(
        g.s.find_on_battlefield(P0, &THE_MOUNTAIN_KINGS_RETURN)
            .is_none()
    );
}

/// The Queen of Dale: an opponent's first noncreature spell each turn makes
/// you recruit; their second doesn't.
#[test]
fn the_queen_of_dale_recruits_on_an_opponents_first_noncreature_spell() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[THE_QUEEN_OF_DALE])
        .hand(P1, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .library(P0, &[GIANT_GROWTH])
        .mana(P1, ManaType::Red, 2)
        .build();
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2, "the Queen's trigger");
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &GIANT_GROWTH).is_some());
    assert!(
        s.find_on_battlefield_named(P0, "Human Soldier Token")
            .is_some()
    );
    let s = resolve_top(&s);
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 1, "their second noncreature spell");
}

/// Roads Go Ever, Ever On: chapter I exiles up to two basic Plains with the
/// Saga and gains 2 life; chapter II puts one of them into its owner's hand.
#[test]
fn roads_go_ever_ever_on_exiles_plains_then_returns_them() {
    let s = Scenario::new()
        .hand(P0, &[ROADS_GO_EVER_EVER_ON])
        .library(P0, &[PLAINS, FOREST, PLAINS, FOREST])
        .library(P1, &[FOREST; 4])
        .mana(P0, ManaType::White, 2)
        .build();
    let life = s.player(P0).life;
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &ROADS_GO_EVER_EVER_ON,
        vec![],
        Payment::from_pool(),
    )));
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected the search, got {:?}", s.pending);
    };
    assert_eq!(candidates.len(), 2, "the two Plains");
    let s = choose(&s, P0, candidates);
    assert_eq!(s.player(P0).life, life + 2);
    assert_eq!(s.exile.len(), 2);
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain
    });
    let s = resolve_top(&s);
    let s = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseObjects { candidates, .. },
            ..
        }) => choose(&s, P0, vec![candidates[0]]),
        _ => s,
    };
    assert!(s.find_in_hand(P0, &PLAINS).is_some());
    assert_eq!(s.exile.len(), 1);
}

/// Roads Go Ever, Ever On, chapter IV: this turn, whenever you attack,
/// target creature you control gets +1/+1 for each Plains you control.
#[test]
fn roads_go_ever_ever_on_chapter_four_pumps_attackers() {
    let mut g = Game::from(
        Scenario::new()
            .battlefield(
                P0,
                &[ROADS_GO_EVER_EVER_ON, BEAR_CUB, PLAINS, PLAINS, PLAINS],
            )
            .counters(P0, &ROADS_GO_EVER_EVER_ON, CounterKind::lore(), 2)
            .step(Step::Draw),
    );
    g.pass();
    g.pass();
    g.resolve_top();
    assert!(
        g.s.find_on_battlefield(P0, &ROADS_GO_EVER_EVER_ON)
            .is_none()
    );
    let bear = g.bf(P0, &BEAR_CUB);
    let s = advance_until(&g.s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bear], P1);
    let s = target_and_resolve(&s, vec![Target::Object(bear)]);
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(5), Some(5)));
}

/// Settle the Wreckage: exiles target player's attackers; that player may
/// search for that many basic lands, put onto the battlefield tapped.
#[test]
fn settle_the_wreckage_exiles_attackers_and_gives_lands() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P1, &[BEAR_CUB, BEAR_CUB, BEAR_CUB])
        .library(P1, &[FOREST, FOREST, FOREST, SERRA_ANGEL])
        .hand(P0, &[SETTLE_THE_WRECKAGE])
        .mana(P0, ManaType::White, 4)
        .build();
    let bears = s.find_all_on_battlefield(P1, &BEAR_CUB);
    let s = declare(&s, P1, &bears[..2], Payment::default()).unwrap();
    let s = act_pass(&s);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SETTLE_THE_WRECKAGE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    // That player chooses to search.
    let s = match &s.pending {
        Some(Decision::EffectChoice {
            player,
            choice: EffectChoice::Optional { .. },
            ..
        }) => {
            assert_eq!(*player, P1);
            option(&s, P1, 1)
        }
        other => panic!("expected the optional search, got {other:?}"),
    };
    let Some(Decision::EffectChoice {
        player,
        choice: EffectChoice::ChooseCards {
            candidates, max, ..
        },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected the search, got {:?}", s.pending);
    };
    assert_eq!((player, max), (P1, 2));
    let s = choose(&s, P1, candidates[..2].to_vec());
    assert_eq!(s.find_all_on_battlefield(P1, &BEAR_CUB).len(), 1);
    let forests = s.find_all_on_battlefield(P1, &FOREST);
    assert_eq!(forests.len(), 2);
    assert!(forests.iter().all(|f| s.object(*f).unwrap().tapped));
}

/// Stone by Sunlight: destroy a creature with power 4 or greater, or make a
/// creature an indestructible artifact until end of turn.
#[test]
fn stone_by_sunlight_destroys_or_petrifies() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL, BEAR_CUB])
        .hand(P0, &[STONE_BY_SUNLIGHT])
        .mana(P0, ManaType::White, 2)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let card = s.find_in_hand(P0, &STONE_BY_SUNLIGHT).unwrap();
    let with_mode = |targets: Vec<Target>, mode: usize| {
        apply(
            &s,
            GameAction::cast(P0, card)
                .targets(targets)
                .payment(Payment::from_pool())
                .mode(Some(mode))
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(with_mode(vec![Target::Object(bear)], 0).is_err(), "power 2");
    let d = resolve_top(&with_mode(vec![Target::Object(angel)], 0).unwrap());
    assert!(d.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    let p = resolve_top(&with_mode(vec![Target::Object(bear)], 1).unwrap());
    let c = p.characteristics(bear).unwrap();
    assert!(c.types.contains(&CardType::Artifact) && c.types.contains(&CardType::Creature));
    assert!(p.has_keyword(bear, Keyword::Indestructible));
}

/// Thorin's Last Stand: creatures you control get +2/+1, or destroy an
/// artifact or enchantment and gain 2 life.
#[test]
fn thorins_last_stand_pumps_or_destroys() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[CHROMATIC_SPHERE])
        .hand(P0, &[THORINS_LAST_STAND])
        .mana(P0, ManaType::White, 4)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let sphere = s.find_on_battlefield(P1, &CHROMATIC_SPHERE).unwrap();
    let p = resolve_top(&cast_mode(
        &s,
        P0,
        &THORINS_LAST_STAND,
        vec![],
        Payment::from_pool(),
        Some(0),
    ));
    assert_eq!((p.power(bear), p.toughness(bear)), (Some(4), Some(3)));
    let d = resolve_top(&cast_mode(
        &s,
        P0,
        &THORINS_LAST_STAND,
        vec![Target::Object(sphere)],
        Payment::from_pool(),
        Some(1),
    ));
    assert!(d.find_on_battlefield(P1, &CHROMATIC_SPHERE).is_none());
    assert_eq!(d.player(P0).life, s.player(P0).life + 2);
}

/// An Unexpected Party // At the Door: the Adventure makes X Dwarves; the
/// enchantment, cast from exile, gives creatures of the chosen type +2/+2.
#[test]
fn an_unexpected_party_makes_dwarves_then_pumps_them() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[AN_UNEXPECTED_PARTY_AT_THE_DOOR])
        .mana(P0, ManaType::White, 9)
        .build();
    let card = s
        .find_in_hand(P0, &AN_UNEXPECTED_PARTY_AT_THE_DOOR)
        .unwrap();
    let s = resolve_top(
        &apply(
            &s,
            GameAction::cast(P0, card)
                .adventure(true)
                .x(2)
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
        .unwrap(),
    );
    let dwarves = named_permanents(&s, P0, "Dwarf Token");
    assert_eq!(dwarves.len(), 2);
    let party = exiled(&s, &AN_UNEXPECTED_PARTY_AT_THE_DOOR);
    let s = resolve_top(&cast_from(&s, P0, party, vec![], Payment::from_pool()).unwrap());
    let s = name(&s, P0, "Dwarf");
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!(
        (s.power(dwarves[0]), s.toughness(dwarves[0])),
        (Some(4), Some(4))
    );
    assert_eq!(s.power(bear), Some(2));
}

/// Velvetwing Butterflies // Gaze in Wonder: the Adventure taps one or two
/// target creatures; the flier is cast later from exile.
#[test]
fn velvetwing_butterflies_gaze_in_wonder_taps_two() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB, BEAR_CUB])
        .hand(P0, &[VELVETWING_BUTTERFLIES_GAZE_IN_WONDER])
        .mana(P0, ManaType::White, 5)
        .build();
    let bears = s.find_all_on_battlefield(P1, &BEAR_CUB);
    let card = s
        .find_in_hand(P0, &VELVETWING_BUTTERFLIES_GAZE_IN_WONDER)
        .unwrap();
    let s = resolve_top(
        &cast_adventure(
            &s,
            P0,
            card,
            bears.iter().map(|b| Target::Object(*b)).collect(),
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(bears.iter().all(|b| s.object(*b).unwrap().tapped));
    let butterflies = exiled(&s, &VELVETWING_BUTTERFLIES_GAZE_IN_WONDER);
    let s = resolve_top(&cast_from(&s, P0, butterflies, vec![], Payment::from_pool()).unwrap());
    let b = s
        .find_on_battlefield(P0, &VELVETWING_BUTTERFLIES_GAZE_IN_WONDER)
        .unwrap();
    assert!(s.has_keyword(b, Keyword::Flying));
}

/// Vow to Erebor: untap target creature you control, +2/+2; if it's a
/// Dwarf, you may attach an Equipment you control to it.
#[test]
fn vow_to_erebor_untaps_pumps_and_equips_a_dwarf() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[DWARVEN_PROVISIONER])
        .battlefield(P0, &[BEAR_CUB, DWARVEN_SHORTSWORD])
        .hand(P0, &[VOW_TO_EREBOR])
        .mana(P0, ManaType::White, 2)
        .build();
    let dwarf = s.find_on_battlefield(P0, &DWARVEN_PROVISIONER).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let sword = s.find_on_battlefield(P0, &DWARVEN_SHORTSWORD).unwrap();
    let d = resolve_top(&cast(
        &s,
        P0,
        &VOW_TO_EREBOR,
        vec![Target::Object(dwarf)],
        Payment::from_pool(),
    ));
    let d = choose(&d, P0, vec![sword]);
    assert!(!d.object(dwarf).unwrap().tapped);
    assert_eq!(d.object(sword).unwrap().attached_to, Some(dwarf));
    assert_eq!((d.power(dwarf), d.toughness(dwarf)), (Some(5), Some(6)));
    let b = resolve_top(&cast(
        &s,
        P0,
        &VOW_TO_EREBOR,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert!(b.pending.is_none(), "not a Dwarf: no Equipment moves");
    assert_eq!(b.power(bear), Some(4));
    assert_eq!(b.object(sword).unwrap().attached_to, None);
}
