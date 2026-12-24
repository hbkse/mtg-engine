//! Behaviour tests for the colorless Modern Horizons 2 (MH2) cards, each checked
//! against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} isn't on {p}'s battlefield"))
}

fn on_bf(s: &GameState, p: PlayerId, card: &OracleId) -> bool {
    s.find_on_battlefield(p, card).is_some()
}

fn in_gy(s: &GameState, p: PlayerId, card: &OracleId) -> bool {
    s.find_in_graveyard(p, card).is_some()
}

fn pt(s: &GameState, id: ObjectId) -> (i32, i32) {
    (s.power(id).unwrap(), s.toughness(id).unwrap())
}

fn plus_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn is_type(s: &GameState, id: ObjectId, t: CardType) -> bool {
    s.characteristics(id).unwrap().has_type(t)
}

fn has_subtype(s: &GameState, id: ObjectId, subtype: &str) -> bool {
    s.characteristics(id).unwrap().has_subtype(subtype)
}

fn in_exile(s: &GameState, card: &OracleId) -> bool {
    s.exile
        .iter()
        .any(|id| s.object(*id).unwrap().card.oracle_id.as_ref() == Some(card))
}

fn germs(s: &GameState) -> Vec<ObjectId> {
    s.battlefield
        .iter()
        .copied()
        .filter(|id| has_subtype(s, *id, "Germ"))
        .collect()
}

/// Paying by discarding `card`.
fn discarding(card: ObjectId, from: Payment) -> Payment {
    Payment {
        additional: vec![AdditionalCost::Discard(card)],
        ..from
    }
}

/// `card` cast from P0's hand from the pool, and everything resolved.
fn cast_it(s: &GameState, card: &OracleId, targets: Vec<Target>) -> GameState {
    resolve_stack(&cast(s, P0, card, targets, Payment::from_pool()))
}

/// Equips `equipment` to `creature`, from P0's pool.
fn equip_to(s: &GameState, equipment: ObjectId, creature: ObjectId) -> GameState {
    let i = s
        .abilities_of(equipment)
        .iter()
        .position(|a| matches!(a, Ability::Equip(_)))
        .unwrap();
    let target = vec![Target::Object(creature)];
    resolve_stack(&activate(s, P0, equipment, i, target, Payment::from_pool()).unwrap())
}

/// The cards the pending choice of cards offers.
fn offered(s: &GameState) -> Vec<ObjectId> {
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => candidates.clone(),
        other => panic!("no cards to choose: {other:?}"),
    }
}

/// `source` tapped for one mana of `color`, by whichever of its abilities
/// makes it.
fn tapped_for(s: &GameState, p: PlayerId, source: ObjectId, color: ManaType) -> Option<GameState> {
    let before = s.player(p).mana_pool.get(color);
    (0..s.abilities_of(source).len())
        .flat_map(|i| {
            [
                activate_for_mana(s, p, source, i, Payment::default(), color),
                activate(s, p, source, i, vec![], Payment::default()),
            ]
        })
        .flatten()
        .find(|t| t.pending.is_none() && t.player(p).mana_pool.get(color) == before + 1)
}

/// A free sorcery destroying target permanent.
fn destroy_permanent() -> CardDefinition {
    CardDefinition::sorcery(OracleId::new("test-destroy"), "Test Destroy", "{0}").spell(
        vec![TargetSpec::object(ObjectFilter::permanent())],
        Effect::Destroy(Objects::Target(0)),
    )
}

/// A 1/1 creature token.
fn token(name: &str) -> CardDefinition {
    CardDefinition::creature_token(name, &[], &["Construct"], 1, 1)
}

// ----- Altar of the Goyf ---------------------------------------------------------

#[test]
fn altar_of_the_goyf_pumps_a_lone_attacker_by_the_card_types_in_all_graveyards() {
    // Creature, instant, land, artifact and kindred.
    let s = Scenario::new()
        .battlefield(P0, &[ALTAR_OF_THE_GOYF, GRIZZLY_BEARS, SAVANNAH_LIONS])
        .graveyard(P0, &[HILL_GIANT, LIGHTNING_BOLT])
        .graveyard(P1, &[FOREST, HILL_GIANT, ALTAR_OF_THE_GOYF])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let lions = bf(&s, P0, &SAVANNAH_LIONS);
    let s = to_declare_attackers(&s);
    let alone = resolve_stack(&attack(&s, P0, &[bears], P1));
    assert_eq!(pt(&alone, bears), (7, 7));
    let two = attack(&s, P0, &[bears, lions], P1);
    assert!(two.stack.is_empty());
}

#[test]
fn altar_of_the_goyf_gives_your_lhurgoyf_creatures_trample() {
    let s = Scenario::new()
        .battlefield(P0, &[ALTAR_OF_THE_GOYF, TARMOGOYF, GRIZZLY_BEARS])
        .battlefield(P1, &[TARMOGOYF])
        .build();
    assert!(s.has_keyword(bf(&s, P0, &TARMOGOYF), Keyword::Trample));
    assert!(!s.has_keyword(bf(&s, P0, &GRIZZLY_BEARS), Keyword::Trample));
    assert!(!s.has_keyword(bf(&s, P1, &TARMOGOYF), Keyword::Trample));
    let altar = bf(&s, P0, &ALTAR_OF_THE_GOYF);
    assert!(is_type(&s, altar, CardType::Kindred));
    assert!(has_subtype(&s, altar, "Lhurgoyf"));
    // It isn't a creature.
    assert!(!s.has_keyword(altar, Keyword::Trample));
}

// ----- Living weapons ------------------------------------------------------------

#[test]
fn batterbone_makes_a_germ_and_moves_off_it() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[BATTERBONE])
        .mana(P0, ManaType::Colorless, 7)
        .build();
    let s = cast_it(&s, &BATTERBONE, vec![]);
    let germ = germs(&s)[0];
    assert_eq!(pt(&s, germ), (1, 1));
    assert!(s.has_keyword(germ, Keyword::Vigilance));
    assert!(s.has_keyword(germ, Keyword::Lifelink));
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = equip_to(&s, bf(&s, P0, &BATTERBONE), bears);
    assert_eq!(pt(&s, bears), (3, 3));
    assert!(s.has_keyword(bears, Keyword::Lifelink));
    assert!(germs(&s).is_empty(), "0/0 without it");
}

#[test]
fn nettlecyst_counts_artifacts_and_enchantments_you_control_once_each() {
    // Darksteel Citadel is an artifact land; Rhystic Study an enchantment;
    // the test permanent is both; the opponent's Sol Ring doesn't count.
    let both = CardDefinition::artifact(OracleId::new("test-both"), "Test Both", "{0}")
        .also_type(CardType::Enchantment);
    let s = Scenario::new()
        .battlefield(P0, &[DARKSTEEL_CITADEL, FOREST, RHYSTIC_STUDY])
        .permanent(P0, both)
        .battlefield(P1, &[SOL_RING])
        .hand(P0, &[NETTLECYST, SOL_RING])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = cast_it(&s, &NETTLECYST, vec![]);
    let germ = germs(&s)[0];
    // Itself, the Citadel, the Study and the artifact enchantment.
    assert_eq!(pt(&s, germ), (4, 4));
    let s = cast_it(&s, &SOL_RING, vec![]);
    assert_eq!(pt(&s, germ), (5, 5), "counted continuously");
}

#[test]
fn kaldra_compleat_germ_attacks_at_once_and_exiles_what_it_damages() {
    let s = Scenario::new()
        .battlefield(P1, &[COLOSSUS_OF_SARDIA, HILL_GIANT])
        .hand(P0, &[KALDRA_COMPLEAT])
        .mana(P0, ManaType::Colorless, 7)
        .build();
    let s = cast_it(&s, &KALDRA_COMPLEAT, vec![]);
    let kaldra = bf(&s, P0, &KALDRA_COMPLEAT);
    assert!(s.has_keyword(kaldra, Keyword::Indestructible));
    assert!(s.object(kaldra).unwrap().card.is_legendary());
    let germ = germs(&s)[0];
    assert_eq!(pt(&s, germ), (5, 5));
    for k in [
        Keyword::FirstStrike,
        Keyword::Trample,
        Keyword::Indestructible,
        Keyword::Haste,
    ] {
        assert!(s.has_keyword(germ, k), "{k:?}");
    }
    let s = attack(&to_declare_attackers(&s), P0, &[germ], P1);
    let blocks = to_declare_blockers(&s);

    // A blocker that survives the damage is exiled, before it deals any.
    let colossus = bf(&s, P1, &COLOSSUS_OF_SARDIA);
    let b = block(&blocks, P1, colossus, germ);
    let after = advance_until(&b, |s| s.turn.step == Step::EndOfCombat);
    assert!(in_exile(&after, &COLOSSUS_OF_SARDIA));
    assert_eq!(germs(&after), vec![germ]);
    assert_eq!(after.player(P1).life, 20);

    // One that died isn't followed into the graveyard (rule 400.7), and the
    // rest tramples over.
    let giant = bf(&s, P1, &HILL_GIANT);
    let b = block(&blocks, P1, giant, germ);
    let after = advance_until(&b, |s| s.turn.step == Step::EndOfCombat);
    assert!(in_gy(&after, P1, &HILL_GIANT));
    assert_eq!(after.player(P1).life, 18);

    // Unblocked: the damage to the player exiles nothing.
    let b = try_declare_blocks(&blocks, P1, &[]).unwrap();
    let after = advance_until(&b, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(after.player(P1).life, 15);
    assert!(after.exile.is_empty());
}

#[test]
fn kaldra_compleat_exiles_only_for_combat_damage() {
    // A creature that taps to deal 1 damage, equipped.
    let pinger = CardDefinition::creature(OracleId::new("test-ping"), "Pinger", "{0}", &[], 1, 1)
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::creature()],
                Effect::damage(1, 0),
            )
            .with_text("{T}: This creature deals 1 damage to target creature."),
        );
    let s = Scenario::new()
        .permanent(P0, pinger)
        .battlefield(P0, &[KALDRA_COMPLEAT])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Colorless, 7)
        .build();
    let pinger = s.find_on_battlefield_named(P0, "Pinger").unwrap();
    let s = equip_to(&s, bf(&s, P0, &KALDRA_COMPLEAT), pinger);
    assert_eq!(pt(&s, pinger), (6, 6));
    let giant = bf(&s, P1, &HILL_GIANT);
    let i = ability_index(&s, pinger, "deals 1 damage");
    let target = vec![Target::Object(giant)];
    let s = resolve_stack(&activate(&s, P0, pinger, i, target, Payment::default()).unwrap());
    assert!(on_bf(&s, P1, &HILL_GIANT));
}

// ----- Artifact creatures --------------------------------------------------------

#[test]
fn bottle_golems_gain_life_equal_to_their_last_power() {
    let s = Scenario::new()
        .battlefield(P0, &[BOTTLE_GOLEMS])
        .counters(P0, &BOTTLE_GOLEMS, CounterKind::PlusOnePlusOne, 2)
        .card_in_hand(P0, destroy_permanent())
        .build();
    let golems = bf(&s, P0, &BOTTLE_GOLEMS);
    assert!(s.has_keyword(golems, Keyword::Trample));
    assert!(is_type(&s, golems, CardType::Artifact));
    let spell = s.find_in_hand_named(P0, "Test Destroy").unwrap();
    let target = vec![Target::Object(golems)];
    let s = resolve_stack(&cast_from(&s, P0, spell, target, Payment::default()).unwrap());
    assert!(in_gy(&s, P0, &BOTTLE_GOLEMS));
    assert_eq!(s.player(P0).life, 25);
}

#[test]
fn diamond_lion_makes_three_mana_only_as_an_instant() {
    let s = Scenario::new()
        .battlefield(P0, &[DIAMOND_LION])
        .hand(P0, &[HILL_GIANT, LIGHTNING_BOLT])
        .build();
    let lion = bf(&s, P0, &DIAMOND_LION);
    // Not while a spell is being cast.
    let paying = Payment {
        mana_sources: vec![ManaSource::new(lion, 0, Some(ManaType::Red))],
        ..Payment::default()
    };
    let face = vec![Target::Player(P1)];
    assert!(try_cast(&s, P0, &LIGHTNING_BOLT, face, paying).is_err());
    let s = activate_for_mana(&s, P0, lion, 0, Payment::default(), ManaType::Red).unwrap();
    // A mana ability: nothing on the stack.
    assert!(s.stack.is_empty());
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 3);
    assert!(s.player(P0).hand.is_empty());
    assert_eq!(s.player(P0).graveyard.len(), 3);
}

#[test]
fn diamond_lion_needs_to_tap() {
    // With an empty hand it still works; tapped or summoning sick, not.
    let s = Scenario::new().battlefield(P0, &[DIAMOND_LION]).build();
    let lion = bf(&s, P0, &DIAMOND_LION);
    assert!(activate_for_mana(&s, P0, lion, 0, Payment::default(), ManaType::Blue).is_ok());
    let s = Scenario::new()
        .battlefield_tapped(P0, &[DIAMOND_LION])
        .build();
    let lion = bf(&s, P0, &DIAMOND_LION);
    assert!(activate_for_mana(&s, P0, lion, 0, Payment::default(), ManaType::Blue).is_err());
    let s = Scenario::new()
        .hand(P0, &[DIAMOND_LION])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = cast_it(&s, &DIAMOND_LION, vec![]);
    let lion = bf(&s, P0, &DIAMOND_LION);
    assert!(activate_for_mana(&s, P0, lion, 0, Payment::default(), ManaType::Blue).is_err());
}

#[test]
fn monoskelion_enters_with_a_counter_and_shoots_it() {
    let s = Scenario::new()
        .hand(P0, &[MONOSKELION])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = cast_it(&s, &MONOSKELION, vec![]);
    let m = bf(&s, P0, &MONOSKELION);
    assert_eq!(pt(&s, m), (2, 2));
    let i = ability_index(&s, m, "deals 1 damage");
    let face = || vec![Target::Player(P1)];
    let s = resolve_stack(&activate(&s, P0, m, i, face(), Payment::from_pool()).unwrap());
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(pt(&s, m), (1, 1));
    assert!(
        activate(&s, P0, m, i, face(), Payment::from_pool()).is_err(),
        "no counter left"
    );
    // {1} is needed too.
    let s = Scenario::new()
        .battlefield(P0, &[MONOSKELION])
        .counters(P0, &MONOSKELION, CounterKind::PlusOnePlusOne, 1)
        .build();
    let m = bf(&s, P0, &MONOSKELION);
    assert!(activate(&s, P0, m, i, face(), Payment::from_pool()).is_err());
}

#[test]
fn myr_scrapling_sacrifices_itself_for_a_counter() {
    let s = Scenario::new()
        .battlefield(P0, &[MYR_SCRAPLING, GRIZZLY_BEARS])
        .build();
    let myr = bf(&s, P0, &MYR_SCRAPLING);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, myr, "Sacrifice");
    let target = |id| vec![Target::Object(id)];
    let done = resolve_stack(&activate(&s, P0, myr, i, target(bears), Payment::default()).unwrap());
    assert!(in_gy(&done, P0, &MYR_SCRAPLING));
    assert_eq!(pt(&done, bears), (3, 3));
    // Targeting itself, the ability has no target left.
    let done = resolve_stack(&activate(&s, P0, myr, i, target(myr), Payment::default()).unwrap());
    assert!(in_gy(&done, P0, &MYR_SCRAPLING));
    assert_eq!(plus_counters(&done, bears), 0);
}

#[test]
fn ornithopter_of_paradise_flies_and_makes_any_color() {
    let s = Scenario::new()
        .battlefield(P0, &[ORNITHOPTER_OF_PARADISE])
        .build();
    let thopter = bf(&s, P0, &ORNITHOPTER_OF_PARADISE);
    assert!(s.has_keyword(thopter, Keyword::Flying));
    assert!(is_type(&s, thopter, CardType::Artifact));
    for color in [
        ManaType::White,
        ManaType::Blue,
        ManaType::Black,
        ManaType::Red,
        ManaType::Green,
    ] {
        assert!(tapped_for(&s, P0, thopter, color).is_some(), "{color:?}");
    }
    assert!(tapped_for(&s, P0, thopter, ManaType::Colorless).is_none());
}

#[test]
fn sanctuary_raptor_needs_three_tokens() {
    let with_tokens = |n: usize| {
        let mut b = Scenario::new().battlefield(P0, &[SANCTUARY_RAPTOR, GRIZZLY_BEARS, SOL_RING]);
        for _ in 0..n {
            b = b.permanent(P0, token("Construct"));
        }
        // The opponent's don't count.
        let s = b.permanent(P1, token("Construct")).build();
        let raptor = bf(&s, P0, &SANCTUARY_RAPTOR);
        (attack(&to_declare_attackers(&s), P0, &[raptor], P1), raptor)
    };
    let (s, _) = with_tokens(2);
    assert!(s.stack.is_empty(), "two aren't enough");
    let (s, raptor) = with_tokens(3);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_stack(&s);
    assert_eq!(pt(&s, raptor), (4, 1));
    assert!(s.has_keyword(raptor, Keyword::FirstStrike));
    assert!(s.has_keyword(raptor, Keyword::Flying));
}

#[test]
fn scion_of_draco_costs_two_less_for_each_basic_land_type_you_control() {
    // Tropical Island is a Forest and an Island; a second Forest adds
    // nothing, a Darksteel Citadel neither; the opponent's don't count.
    let affordable = |lands: &[OracleId], mana: u32| {
        let s = Scenario::new()
            .battlefield(P0, lands)
            .battlefield(P1, &[SWAMP, MOUNTAIN])
            .hand(P0, &[SCION_OF_DRACO])
            .mana(P0, ManaType::Colorless, mana)
            .build();
        try_cast(&s, P0, &SCION_OF_DRACO, vec![], Payment::from_pool()).is_ok()
    };
    for (lands, cost) in [
        (vec![], 12),
        (vec![DARKSTEEL_CITADEL], 12),
        (vec![FOREST, FOREST], 10),
        (vec![TROPICAL_ISLAND, FOREST], 8),
        (vec![PLAINS, ISLAND, SWAMP, MOUNTAIN, FOREST], 2),
    ] {
        assert!(affordable(&lands, cost), "{lands:?}");
        assert!(!affordable(&lands, cost - 1), "{lands:?}");
    }
}

#[test]
fn scion_of_draco_grants_an_ability_for_each_color() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(
            P0,
            &[
                SCION_OF_DRACO,
                SAVANNAH_LIONS,
                AIR_ELEMENTAL,
                BLACK_KNIGHT,
                HILL_GIANT,
                GRIZZLY_BEARS,
                TRANSGUILD_COURIER,
            ],
        )
        .battlefield(P1, &[HILL_GIANT])
        .hand(P1, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 2)
        .build();
    let granted = [
        Keyword::Vigilance,
        Keyword::Hexproof,
        Keyword::Lifelink,
        Keyword::FirstStrike,
        Keyword::Trample,
    ];
    let has = |id: ObjectId| -> Vec<Keyword> {
        granted
            .iter()
            .copied()
            .filter(|k| s.has_keyword(id, *k))
            .collect()
    };
    let mine = |c: &OracleId| has(bf(&s, P0, c));
    assert_eq!(mine(&SAVANNAH_LIONS), [Keyword::Vigilance]);
    assert_eq!(mine(&AIR_ELEMENTAL), [Keyword::Hexproof]);
    // Black Knight has first strike of its own.
    assert_eq!(
        mine(&BLACK_KNIGHT),
        [Keyword::Lifelink, Keyword::FirstStrike]
    );
    assert_eq!(mine(&HILL_GIANT), [Keyword::FirstStrike]);
    assert_eq!(mine(&GRIZZLY_BEARS), [Keyword::Trample]);
    assert_eq!(mine(&TRANSGUILD_COURIER), granted, "it's all colors");
    let scion = bf(&s, P0, &SCION_OF_DRACO);
    assert_eq!(has(scion), [], "colorless");
    assert!(s.has_keyword(scion, Keyword::Flying));
    assert_eq!(has(bf(&s, P1, &HILL_GIANT)), []);
    let bolt = |c: &OracleId| {
        let target = vec![Target::Object(bf(&s, P0, c))];
        try_cast(&s, P1, &LIGHTNING_BOLT, target, Payment::from_pool())
    };
    assert!(bolt(&AIR_ELEMENTAL).is_err());
    assert!(bolt(&GRIZZLY_BEARS).is_ok());
}

#[test]
fn sojourners_companion_has_affinity_for_artifacts() {
    let affordable = |mana: u32| {
        let s = Scenario::new()
            .battlefield(P0, &[DARKSTEEL_CITADEL, SOL_RING, FOREST])
            .battlefield(P1, &[SOL_RING])
            .hand(P0, &[SOJOURNERS_COMPANION])
            .mana(P0, ManaType::Colorless, mana)
            .build();
        try_cast(&s, P0, &SOJOURNERS_COMPANION, vec![], Payment::from_pool()).is_ok()
    };
    assert!(affordable(5));
    assert!(!affordable(4));
}

/// Sojourner's Companion cycled from hand over this library: the cards the
/// search offers.
fn companion_cycled() -> GameState {
    let s = Scenario::new()
        .hand(P0, &[SOJOURNERS_COMPANION])
        .library(P0, &[FOREST, SOL_RING, DARKSTEEL_CITADEL, MISTVAULT_BRIDGE])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let card = s.find_in_hand(P0, &SOJOURNERS_COMPANION).unwrap();
    let i = ability_index(&s, card, "cycling");
    let s = activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap();
    assert!(in_gy(&s, P0, &SOJOURNERS_COMPANION));
    resolve_top(&s)
}

#[test]
fn sojourners_companion_cycles_for_an_artifact_land() {
    let s = companion_cycled();
    let bridge = find_in_library(&s, P0, &MISTVAULT_BRIDGE).unwrap();
    assert!(offered(&s).contains(&bridge));
    let s = choose(&s, P0, vec![bridge]);
    assert!(s.find_in_hand(P0, &MISTVAULT_BRIDGE).is_some());
    assert_eq!(s.player(P0).library.len(), 3, "searched, not drawn");
}

#[test]
fn sojourners_companion_finds_only_artifact_lands() {
    let s = companion_cycled();
    let mut offered = offered(&s);
    offered.sort();
    let mut lands = vec![
        find_in_library(&s, P0, &DARKSTEEL_CITADEL).unwrap(),
        find_in_library(&s, P0, &MISTVAULT_BRIDGE).unwrap(),
    ];
    lands.sort();
    assert_eq!(offered, lands);
}

/// Steel Dromedary with `n` counters and P0's Grizzly Bears, at the
/// beginning of P0's combat, the trigger aimed at `target`.
fn dromedary_combat(n: u32, target: &OracleId) -> (GameState, ObjectId, ObjectId) {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield_tapped(P0, &[STEEL_DROMEDARY])
        .counters(P0, &STEEL_DROMEDARY, CounterKind::PlusOnePlusOne, n)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let camel = bf(&s, P0, &STEEL_DROMEDARY);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    assert_eq!(s.turn.step, Step::BeginningOfCombat);
    let target = bf(&s, P0, target);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(target)]));
    (s, camel, bears)
}

#[test]
fn steel_dromedary_enters_tapped_with_two_counters() {
    let s = Scenario::new()
        .hand(P0, &[STEEL_DROMEDARY])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = cast_it(&s, &STEEL_DROMEDARY, vec![]);
    let camel = bf(&s, P0, &STEEL_DROMEDARY);
    assert!(s.object(camel).unwrap().tapped);
    assert_eq!(plus_counters(&s, camel), 2);
    assert_eq!(pt(&s, camel), (4, 4));
}

#[test]
fn steel_dromedary_may_move_a_counter() {
    let (s, camel, bears) = dromedary_combat(2, &GRIZZLY_BEARS);
    let no = option(&s, P0, 0);
    assert_eq!(
        (plus_counters(&no, camel), plus_counters(&no, bears)),
        (2, 0)
    );
    let yes = option(&s, P0, 1);
    assert_eq!(
        (plus_counters(&yes, camel), plus_counters(&yes, bears)),
        (1, 1),
        "one, not all"
    );
    // Onto itself, nothing moves (rule 122.5).
    let (s, camel, _) = dromedary_combat(2, &STEEL_DROMEDARY);
    let s = if s.pending.is_some() {
        option(&s, P0, 1)
    } else {
        s
    };
    assert_eq!(plus_counters(&s, camel), 2);
}

#[test]
fn steel_dromedary_untaps_only_without_a_counter() {
    let next_turn = |s: &GameState| {
        let turn = s.turn.number;
        advance_until(s, |s| {
            s.turn.active_player == P0 && s.turn.number > turn && s.turn.step == Step::PrecombatMain
        })
    };
    let (s, camel, _) = dromedary_combat(1, &GRIZZLY_BEARS);
    let kept = next_turn(&option(&s, P0, 0));
    assert!(kept.object(camel).unwrap().tapped);
    let moved = next_turn(&option(&s, P0, 1));
    assert_eq!(plus_counters(&moved, camel), 0);
    assert!(!moved.object(camel).unwrap().tapped);
}

#[test]
fn tormods_cryptkeeper_exiles_one_players_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[TORMODS_CRYPTKEEPER])
        .graveyard(P0, &[FOREST])
        .graveyard(P1, &[HILL_GIANT, LIGHTNING_BOLT])
        .build();
    let keeper = bf(&s, P0, &TORMODS_CRYPTKEEPER);
    assert!(s.has_keyword(keeper, Keyword::Vigilance));
    let i = ability_index(&s, keeper, "Exile target player's graveyard");
    let target = vec![Target::Player(P1)];
    let s = resolve_stack(&activate(&s, P0, keeper, i, target, Payment::default()).unwrap());
    assert!(s.player(P1).graveyard.is_empty());
    assert_eq!(s.exile.len(), 2);
    assert_eq!(s.player(P0).graveyard.len(), 2, "the Forest and itself");
}

// ----- Other artifacts -----------------------------------------------------------

#[test]
fn brainstone_draws_three_and_puts_two_back_in_any_order() {
    let s = Scenario::new()
        .battlefield(P0, &[BRAINSTONE])
        .hand(P0, &[HILL_GIANT])
        .library(P0, &[FOREST, ISLAND, SWAMP, MOUNTAIN])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let stone = bf(&s, P0, &BRAINSTONE);
    let i = ability_index(&s, stone, "Draw three cards");
    let s = activate(&s, P0, stone, i, vec![], Payment::from_pool()).unwrap();
    assert!(in_gy(&s, P0, &BRAINSTONE));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 4);
    let giant = s.find_in_hand(P0, &HILL_GIANT).unwrap();
    let island = s.find_in_hand(P0, &ISLAND).unwrap();
    // Exactly two, one of them held before.
    let mut two_orders = vec![];
    for order in [[giant, island], [island, giant]] {
        let s = choose(&s, P0, order.to_vec());
        let s = match &s.pending {
            Some(Decision::EffectChoice {
                choice: EffectChoice::OrderCards { .. },
                ..
            }) => choose(&s, P0, order.to_vec()),
            _ => s,
        };
        assert!(s.pending.is_none());
        assert_eq!(s.player(P0).hand.len(), 2);
        assert_eq!(s.player(P0).library.len(), 3);
        let names = |i: usize| {
            let id = s.player(P0).library[i];
            s.object(id).unwrap().card.name.clone()
        };
        two_orders.push((names(0), names(1)));
        assert_eq!(names(2), "Mountain");
    }
    assert_ne!(two_orders[0], two_orders[1]);
}

#[test]
fn fodder_tosser_discards_to_deal_two() {
    let s = Scenario::new()
        .battlefield(P0, &[FODDER_TOSSER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[HILL_GIANT])
        .build();
    let tosser = bf(&s, P0, &FODDER_TOSSER);
    let i = ability_index(&s, tosser, "deals 2 damage");
    let giant = s.find_in_hand(P0, &HILL_GIANT).unwrap();
    let paid = || discarding(giant, Payment::default());
    let bears = vec![Target::Object(bf(&s, P1, &GRIZZLY_BEARS))];
    assert!(activate(&s, P0, tosser, i, bears, paid()).is_err());
    let face = || vec![Target::Player(P1)];
    let s = activate(&s, P0, tosser, i, face(), paid()).unwrap();
    assert!(in_gy(&s, P0, &HILL_GIANT));
    assert!(s.object(tosser).unwrap().tapped);
    assert_eq!(resolve_stack(&s).player(P1).life, 18);
    // With no card to discard, not at all.
    let s = Scenario::new().battlefield(P0, &[FODDER_TOSSER]).build();
    let tosser = bf(&s, P0, &FODDER_TOSSER);
    assert!(activate(&s, P0, tosser, i, face(), Payment::default()).is_err());
}

#[test]
fn liquimetal_torque_makes_a_nonland_permanent_an_artifact_this_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[LIQUIMETAL_TORQUE])
        .battlefield(P1, &[GRIZZLY_BEARS, FOREST])
        .unknown_library(P1, 5)
        .build();
    let torque = bf(&s, P0, &LIQUIMETAL_TORQUE);
    assert!(tapped_for(&s, P0, torque, ManaType::Colorless).is_some());
    let i = ability_index(&s, torque, "becomes an artifact");
    let aim = |c: &OracleId| {
        let target = vec![Target::Object(bf(&s, P1, c))];
        activate(&s, P0, torque, i, target, Payment::default())
    };
    assert!(aim(&FOREST).is_err());
    let after = resolve_stack(&aim(&GRIZZLY_BEARS).unwrap());
    let bears = bf(&after, P1, &GRIZZLY_BEARS);
    assert!(is_type(&after, bears, CardType::Artifact));
    assert!(is_type(&after, bears, CardType::Creature));
    let next = advance_until(&after, |s| s.turn.active_player == P1);
    assert!(!is_type(&next, bears, CardType::Artifact));
}

#[test]
fn sol_talisman_is_suspended_then_cast_for_free() {
    let start = |mana: u32| {
        Scenario::new()
            .hand(P0, &[SOL_TALISMAN])
            .mana(P0, ManaType::Colorless, mana)
            .unknown_library(P0, 10)
            .unknown_library(P1, 10)
            .build()
    };
    let suspend = |s: &GameState| {
        let card = s.find_in_hand(P0, &SOL_TALISMAN).unwrap();
        apply(
            s,
            GameAction::suspend(P0, card)
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
    };
    let s = start(1);
    // No mana cost: it can't be cast from hand.
    assert!(try_cast(&s, P0, &SOL_TALISMAN, vec![], Payment::from_pool()).is_err());
    assert!(suspend(&start(0)).is_err());
    let s = suspend(&s).unwrap();
    let id = exiled(&s, &SOL_TALISMAN);
    assert_eq!(s.object(id).unwrap().counter(&CounterKind::time()), 3);
    let s = advance_until(&s, |s| {
        matches!(
            s.pending,
            Some(Decision::EffectChoice {
                choice: EffectChoice::CastIfAble { .. },
                ..
            })
        )
    });
    // The third of P0's upkeeps after this turn.
    assert_eq!((s.turn.number, s.turn.active_player), (7, P0));
    let declined = option(&s, P0, 0);
    assert!(in_exile(&declined, &SOL_TALISMAN));
    let card = exiled(&s, &SOL_TALISMAN);
    let s = resolve_stack(&cast_from(&s, P0, card, vec![], free()).unwrap());
    let talisman = bf(&s, P0, &SOL_TALISMAN);
    let s = (0..s.abilities_of(talisman).len())
        .find_map(|i| activate(&s, P0, talisman, i, vec![], Payment::default()).ok())
        .expect("its mana ability");
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Colorless), 2);
}

#[test]
fn the_underworld_cookbook_makes_food_and_returns_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_UNDERWORLD_COOKBOOK])
        .hand(P0, &[LIGHTNING_BOLT])
        .graveyard(P0, &[HILL_GIANT])
        .graveyard(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let book = bf(&s, P0, &THE_UNDERWORLD_COOKBOOK);
    let bolt = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    let i = ability_index(&s, book, "Create a Food");
    let fed = activate(
        &s,
        P0,
        book,
        i,
        vec![],
        discarding(bolt, Payment::default()),
    )
    .unwrap();
    assert!(in_gy(&fed, P0, &LIGHTNING_BOLT));
    let fed = resolve_stack(&fed);
    let foods = fed
        .battlefield
        .iter()
        .filter(|id| has_subtype(&fed, **id, "Food"))
        .count();
    assert_eq!(foods, 1);

    // The other ability: a creature card in your graveyard.
    let i = ability_index(&s, book, "Return target creature card");
    let aim = |id| {
        activate(
            &s,
            P0,
            book,
            i,
            vec![Target::Object(id)],
            Payment::from_pool(),
        )
    };
    let theirs = s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap();
    assert!(aim(theirs).is_err());
    let mine = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    let s = resolve_stack(&aim(mine).unwrap());
    assert!(s.find_in_hand(P0, &HILL_GIANT).is_some());
    assert!(in_gy(&s, P0, &THE_UNDERWORLD_COOKBOOK));
}

#[test]
fn vectis_gloves_give_artifact_landwalk() {
    // An artifact and a land aren't an artifact land.
    for (theirs, blockable) in [
        (vec![DARKSTEEL_CITADEL], false),
        (vec![SOL_RING, FOREST], true),
    ] {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[GRIZZLY_BEARS, SEAT_OF_THE_SYNOD])
            .attached(P0, &VECTIS_GLOVES, P0, &GRIZZLY_BEARS)
            .battlefield(P1, &[GIANT_SPIDER])
            .battlefield(P1, &theirs)
            .build();
        let bears = bf(&s, P0, &GRIZZLY_BEARS);
        assert_eq!(pt(&s, bears), (4, 2));
        let words: Vec<String> = s
            .abilities_of(bears)
            .iter()
            .map(queries::describe::describe_ability)
            .collect();
        assert_eq!(words, ["artifact landwalk"]);
        let spider = bf(&s, P1, &GIANT_SPIDER);
        let s = to_declare_blockers(&attack(&s, P0, &[bears], P1));
        assert_eq!(
            try_declare_blocks(&s, P1, &[(spider, bears)]).is_ok(),
            blockable,
            "{theirs:?}"
        );
    }
}

// ----- Void Mirror ---------------------------------------------------------------

#[test]
fn void_mirror_counters_spells_cast_without_colored_mana() {
    // Whoever controls it and whoever casts.
    for (mirror, caster) in [(P0, P0), (P0, P1), (P1, P0)] {
        let position = |colored: u32, colorless: u32| {
            Scenario::new()
                .active_player(caster)
                .battlefield(mirror, &[VOID_MIRROR])
                .hand(caster, &[MIND_STONE, MEMNITE])
                .mana(caster, ManaType::Colorless, colorless)
                .mana(caster, ManaType::Red, colored)
                .build()
        };
        let resolves = |s: &GameState, card: &OracleId| {
            let s = resolve_stack(&cast(s, caster, card, vec![], Payment::from_pool()));
            assert_ne!(on_bf(&s, caster, card), in_gy(&s, caster, card));
            on_bf(&s, caster, card)
        };
        assert!(!resolves(&position(0, 2), &MIND_STONE), "all colorless");
        assert!(resolves(&position(1, 1), &MIND_STONE), "one red");
        assert!(resolves(&position(2, 0), &MIND_STONE));
        // Free: no mana, so no colored mana, even with some floating.
        assert!(!resolves(&position(2, 0), &MEMNITE));
    }
}

#[test]
fn void_mirror_sees_the_mana_lands_made_not_their_colors() {
    let s = Scenario::new()
        .battlefield(P1, &[VOID_MIRROR])
        .battlefield(P0, &[WASTES, WASTES, FOREST])
        .hand(P0, &[MIND_STONE])
        .build();
    let lands: Vec<ObjectId> = s
        .battlefield
        .iter()
        .copied()
        .filter(|id| is_type(&s, *id, CardType::Land))
        .collect();
    let with = |pair: &[ObjectId]| {
        let s = cast(&s, P0, &MIND_STONE, vec![], Payment::tap(pair));
        on_bf(&resolve_stack(&s), P0, &MIND_STONE)
    };
    let forest = bf(&s, P0, &FOREST);
    let wastes: Vec<ObjectId> = lands.into_iter().filter(|l| *l != forest).collect();
    assert!(!with(&wastes));
    assert!(with(&[wastes[0], forest]));
}

// ----- Sword of Hearth and Home --------------------------------------------------

/// P0's Phantom Warrior, holding the Sword, has hit P1: the Sword's trigger
/// asks for its target.
fn sword_hit(scenario: Scenario) -> GameState {
    let s = scenario
        .battlefield(P0, &[PHANTOM_WARRIOR])
        .attached(P0, &SWORD_OF_HEARTH_AND_HOME, P0, &PHANTOM_WARRIOR)
        .build();
    let warrior = bf(&s, P0, &PHANTOM_WARRIOR);
    assert_eq!(pt(&s, warrior), (4, 4));
    let s = attack(&to_declare_attackers(&s), P0, &[warrior], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    assert_eq!(s.player(P1).life, 16);
    s
}

#[test]
fn sword_of_hearth_and_home_puts_the_creature_and_a_land_together() {
    // Steppe Lynx sees the land that enters with it.
    let s = sword_hit(
        Scenario::new()
            .battlefield(P0, &[STEPPE_LYNX])
            .battlefield(P1, &[HILL_GIANT])
            .library(P0, &[HILL_GIANT, TROPICAL_ISLAND, FOREST]),
    );
    let lynx = bf(&s, P0, &STEPPE_LYNX);
    let theirs = bf(&s, P1, &HILL_GIANT);
    let refused = GameAction::ChooseTargets {
        player: P0,
        targets: vec![Target::Object(theirs)],
    };
    assert!(apply(&s, refused, &ApplyFlags::NONE).is_err());
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(lynx)]));
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    assert_eq!(offered(&s), [forest], "a basic land card");
    assert!(!on_bf(&s, P0, &STEPPE_LYNX));
    let s = choose(&s, P0, vec![forest]);
    let new_lynx = bf(&s, P0, &STEPPE_LYNX);
    assert_ne!(new_lynx, lynx);
    assert!(!s.object(bf(&s, P0, &FOREST)).unwrap().tapped);
    assert_eq!(s.stack.len(), 1, "landfall");
    let s = resolve_stack(&s);
    assert_eq!(pt(&s, new_lynx), (2, 3));
    assert_eq!(s.player(P0).library.len(), 2);
}

#[test]
fn sword_of_hearth_and_home_without_a_target_or_without_a_land() {
    let hit = || {
        sword_hit(
            Scenario::new()
                .battlefield(P0, &[GRIZZLY_BEARS])
                .library(P0, &[HILL_GIANT, FOREST]),
        )
    };
    // Up to one target: with none, still the land.
    let s = resolve_top(&choose_targets(&hit(), P0, vec![]));
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert!(on_bf(&s, P0, &FOREST));
    // Finding nothing, the creature still returns.
    let s = hit();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    let s = choose(&s, P0, vec![]);
    assert!(!on_bf(&s, P0, &FOREST));
    assert_ne!(bf(&s, P0, &GRIZZLY_BEARS), bears);
}

#[test]
fn sword_of_hearth_and_home_does_nothing_when_its_target_is_gone() {
    let s = sword_hit(
        Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[ISLAND])
            .hand(P1, &[UNSUMMON])
            .library(P0, &[HILL_GIANT, FOREST]),
    );
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    let s = act(&s, GameAction::pass(P0));
    let island = bf(&s, P1, &ISLAND);
    let target = vec![Target::Object(bears)];
    let s = cast(&s, P1, &UNSUMMON, target, Payment::tap(&[island]));
    let s = resolve_stack(&s);
    assert!(s.pending.is_none(), "no search");
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.player(P0).library.len(), 2);
}

#[test]
fn sword_of_hearth_and_home_doesnt_return_a_token() {
    let s = sword_hit(
        Scenario::new()
            .permanent(P0, token("Servant"))
            .library(P0, &[HILL_GIANT, FOREST]),
    );
    let servant = s.find_on_battlefield_named(P0, "Servant").unwrap();
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(servant)]));
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = act(&choose(&s, P0, vec![forest]), GameAction::pass(P0));
    assert!(on_bf(&s, P0, &FOREST));
    assert!(s.find_on_battlefield_named(P0, "Servant").is_none());
    assert!(s.exile.is_empty(), "it ceased to exist");
}

#[test]
fn sword_of_hearth_and_home_returns_your_creature_from_an_opponents_control() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, PHANTOM_WARRIOR])
        .attached(P0, &SWORD_OF_HEARTH_AND_HOME, P0, &PHANTOM_WARRIOR)
        .hand(P0, &[HARMLESS_OFFERING])
        .mana(P0, ManaType::Red, 3)
        .library(P0, &[HILL_GIANT, FOREST])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = give_away(&s, P0, bears);
    assert!(on_bf(&s, P1, &GRIZZLY_BEARS));
    let warrior = bf(&s, P0, &PHANTOM_WARRIOR);
    let s = attack(&to_declare_attackers(&s), P0, &[warrior], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    let s = choose(&s, P0, vec![]);
    assert!(on_bf(&s, P0, &GRIZZLY_BEARS), "under your control");
}

#[test]
fn sword_of_hearth_and_home_protects_from_green_and_white() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[HILL_GIANT])
        .attached(P0, &SWORD_OF_HEARTH_AND_HOME, P0, &HILL_GIANT)
        .battlefield(P1, &[GRIZZLY_BEARS, SAVANNAH_LIONS, GRAY_OGRE])
        .build();
    let giant = bf(&s, P0, &HILL_GIANT);
    let s = to_declare_blockers(&attack(&s, P0, &[giant], P1));
    let can = |c: &OracleId| try_declare_blocks(&s, P1, &[(bf(&s, P1, c), giant)]).is_ok();
    assert!(!can(&GRIZZLY_BEARS));
    assert!(!can(&SAVANNAH_LIONS));
    assert!(can(&GRAY_OGRE));
}

// ----- Lands ---------------------------------------------------------------------

#[test]
fn the_bridges_enter_tapped_and_make_their_two_colors() {
    use ManaType::*;
    let bridges = [
        (DARKMOSS_BRIDGE, [Black, Green]),
        (DROSSFORGE_BRIDGE, [Black, Red]),
        (GOLDMIRE_BRIDGE, [White, Black]),
        (MISTVAULT_BRIDGE, [Blue, Black]),
        (RAZORTIDE_BRIDGE, [White, Blue]),
        (RUSTVALE_BRIDGE, [Red, White]),
        (SILVERBLUFF_BRIDGE, [Blue, Red]),
        (SLAGWOODS_BRIDGE, [Red, Green]),
        (TANGLEPOOL_BRIDGE, [Green, Blue]),
        (THORNGLINT_BRIDGE, [Green, White]),
    ];
    for (bridge, colors) in bridges {
        let one = std::slice::from_ref(&bridge);
        let s = Scenario::new().hand(P0, one).build();
        let s = play_land(&s, P0, &bridge);
        assert!(s.object(bf(&s, P0, &bridge)).unwrap().tapped);
        let s = Scenario::new().battlefield(P0, one).build();
        let land = bf(&s, P0, &bridge);
        assert!(is_type(&s, land, CardType::Artifact));
        assert!(is_type(&s, land, CardType::Land));
        assert!(s.has_keyword(land, Keyword::Indestructible));
        for color in [White, Blue, Black, Red, Green, Colorless] {
            assert_eq!(
                tapped_for(&s, P0, land, color).is_some(),
                colors.contains(&color),
                "{bridge:?} {color:?}"
            );
        }
    }
}

/// The index of Power Depot's ability making mana of any color.
fn depot_any_color(s: &GameState, depot: ObjectId) -> usize {
    ability_index(s, depot, "Add one mana of any color")
}

#[test]
fn power_depot_colored_mana_is_only_for_artifacts() {
    let s = Scenario::new()
        .battlefield(P0, &[POWER_DEPOT, BRAINSTONE, SHIVAN_DRAGON])
        .hand(P0, &[SOL_RING, LIGHTNING_BOLT, SOJOURNERS_COMPANION])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let depot = bf(&s, P0, &POWER_DEPOT);
    assert!(tapped_for(&s, P0, depot, ManaType::Colorless).is_some());
    let i = depot_any_color(&s, depot);
    let red = || Payment {
        mana_sources: vec![ManaSource::new(depot, i, Some(ManaType::Red))],
        ..Payment::default()
    };
    let face = vec![Target::Player(P1)];
    assert!(try_cast(&s, P0, &LIGHTNING_BOLT, face, red()).is_err());
    assert!(try_cast(&s, P0, &SOL_RING, vec![], red()).is_ok());
    // Abilities of artifacts, not of other permanents ...
    let stone = bf(&s, P0, &BRAINSTONE);
    let draw = ability_index(&s, stone, "Draw three cards");
    assert!(activate(&s, P0, stone, draw, vec![], red()).is_ok());
    let dragon = bf(&s, P0, &SHIVAN_DRAGON);
    let breathe = ability_index(&s, dragon, "{R}");
    assert!(activate(&s, P0, dragon, breathe, vec![], red()).is_err());
    // ... nor of artifact cards in other zones.
    let companion = s.find_in_hand(P0, &SOJOURNERS_COMPANION).unwrap();
    let cycle = ability_index(&s, companion, "cycling");
    assert!(activate(&s, P0, companion, cycle, vec![], red()).is_err());
}

#[test]
fn power_depot_enters_tapped_with_a_counter_and_hands_it_on() {
    let s = Scenario::new()
        .battlefield(P0, &[ORNITHOPTER, GRIZZLY_BEARS])
        .hand(P0, &[POWER_DEPOT])
        .card_in_hand(P0, destroy_permanent())
        .build();
    let s = play_land(&s, P0, &POWER_DEPOT);
    let depot = bf(&s, P0, &POWER_DEPOT);
    assert!(s.object(depot).unwrap().tapped);
    assert_eq!(plus_counters(&s, depot), 1);
    assert!(!is_type(&s, depot, CardType::Creature));
    // Destroyed as a land: modular still triggers.
    let spell = s.find_in_hand_named(P0, "Test Destroy").unwrap();
    let target = vec![Target::Object(depot)];
    let s = resolve_top(&cast_from(&s, P0, spell, target, Payment::default()).unwrap());
    let thopter = bf(&s, P0, &ORNITHOPTER);
    let s = match &s.pending {
        Some(Decision::TriggerTargets { .. }) => {
            let bears = GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(bf(&s, P0, &GRIZZLY_BEARS))],
            };
            assert!(apply(&s, bears, &ApplyFlags::NONE).is_err());
            choose_targets(&s, P0, vec![Target::Object(thopter)])
        }
        _ => s,
    };
    let s = resolve_top(&s);
    assert_eq!(plus_counters(&option(&s, P0, 0), thopter), 0);
    assert_eq!(plus_counters(&option(&s, P0, 1), thopter), 1);
}

#[test]
fn yavimaya_makes_every_land_a_forest_too() {
    let s = Scenario::new()
        .battlefield(P0, &[YAVIMAYA_CRADLE_OF_GROWTH, WASTES])
        .battlefield(P1, &[ISLAND, SOL_RING])
        .hand(P0, &[SWAMP])
        .build();
    let forest = |id| has_subtype(&s, id, "Forest");
    let yavimaya = bf(&s, P0, &YAVIMAYA_CRADLE_OF_GROWTH);
    let wastes = bf(&s, P0, &WASTES);
    let island = bf(&s, P1, &ISLAND);
    assert!(forest(yavimaya) && forest(wastes) && forest(island));
    assert!(has_subtype(&s, island, "Island"));
    assert!(!forest(bf(&s, P1, &SOL_RING)));
    assert!(!forest(s.find_in_hand(P0, &SWAMP).unwrap()));
    for (land, color, makes) in [
        (yavimaya, ManaType::Green, true),
        (yavimaya, ManaType::Colorless, false),
        (wastes, ManaType::Green, true),
        (wastes, ManaType::Colorless, true),
    ] {
        assert_eq!(tapped_for(&s, P0, land, color).is_some(), makes);
    }
    // In a hand it isn't a Forest itself.
    let s = Scenario::new()
        .hand(P0, &[YAVIMAYA_CRADLE_OF_GROWTH])
        .build();
    let card = s.find_in_hand(P0, &YAVIMAYA_CRADLE_OF_GROWTH).unwrap();
    assert!(!has_subtype(&s, card, "Forest"));
}

// ----- Academy Manufactor --------------------------------------------------------

/// How many Clues, Foods and Treasures P0 controls.
fn artifact_tokens(s: &GameState) -> [usize; 3] {
    ["Clue Token", "Food Token", "Treasure Token"].map(|name| {
        s.permanents()
            .filter(|o| o.controller == P0 && o.card.is_token && o.card.name == name)
            .count()
    })
}

/// Investigating with `n` Academy Manufactors: 3^(n - 1) of each token.
#[test]
fn academy_manufactor_creates_one_of_each() {
    for (n, each) in [(1, 1), (2, 3), (3, 9)] {
        let s = Scenario::new()
            .battlefield(P0, &vec![ACADEMY_MANUFACTOR; n])
            .hand(P0, &[THRABEN_INSPECTOR])
            .mana(P0, ManaType::White, 1)
            .build();
        let s = cast_it(&s, &THRABEN_INSPECTOR, vec![]);
        assert_eq!(artifact_tokens(&s), [each; 3], "{n} Manufactors");
    }
}

/// A trigger on investigating triggers once, however many Clues. Other
/// tokens aren't replaced, nor does an opponent's Manufactor apply.
#[test]
fn academy_manufactor_isnt_investigating() {
    let s = Scenario::new()
        .battlefield(P0, &[ACADEMY_MANUFACTOR, ERDWAL_ILLUMINATOR])
        .hand(P0, &[THRABEN_INSPECTOR])
        .mana(P0, ManaType::White, 1)
        .build();
    // Investigated twice: the Inspector, and once more for the first time.
    let s = cast_it(&s, &THRABEN_INSPECTOR, vec![]);
    assert_eq!(artifact_tokens(&s), [2; 3]);

    let s = Scenario::new()
        .battlefield(P0, &[ACADEMY_MANUFACTOR])
        .battlefield(P1, &[ACADEMY_MANUFACTOR])
        .hand(P0, &[DRAGON_FODDER, THRABEN_INSPECTOR])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::White, 1)
        .build();
    let s = cast_it(&s, &DRAGON_FODDER, vec![]);
    assert_eq!(artifact_tokens(&s), [0; 3]);
    let s = cast_it(&s, &THRABEN_INSPECTOR, vec![]);
    assert_eq!(artifact_tokens(&s), [1; 3]);
}

/// With Chatterfang, whichever applies first (616.1): one of each and a
/// Squirrel for each.
#[test]
fn academy_manufactor_and_chatterfang() {
    let s = Scenario::new()
        .battlefield(P0, &[ACADEMY_MANUFACTOR, CHATTERFANG_SQUIRREL_GENERAL])
        .hand(P0, &[THRABEN_INSPECTOR])
        .mana(P0, ManaType::White, 1)
        .build();
    let s = cast_it(&s, &THRABEN_INSPECTOR, vec![]);
    assert_eq!(artifact_tokens(&s), [1; 3]);
    let squirrels = s.permanents().filter(|o| o.card.name == "Squirrel Token");
    assert_eq!(squirrels.count(), 3);
}

// ----- Zabaz, the Glimmerwasp ----------------------------------------------------

/// `card` (modular, `n` counters) under `player` is destroyed and its
/// counters go on P0's Ornithopter: how many arrive, Zabaz on P0's side.
fn modular_to_ornithopter(player: PlayerId, card: &OracleId, n: u32) -> u32 {
    let mut sc = Scenario::new()
        .battlefield(P0, &[ORNITHOPTER])
        .battlefield(player, std::slice::from_ref(card))
        .counters(player, card, CounterKind::PlusOnePlusOne, n)
        .card_in_hand(P0, destroy_permanent());
    if *card != ZABAZ_THE_GLIMMERWASP {
        sc = sc.battlefield(P0, &[ZABAZ_THE_GLIMMERWASP]).counters(
            P0,
            &ZABAZ_THE_GLIMMERWASP,
            CounterKind::PlusOnePlusOne,
            1,
        );
    }
    let s = sc.build();
    let spell = s.find_in_hand_named(P0, "Test Destroy").unwrap();
    let target = vec![Target::Object(bf(&s, player, card))];
    let s = resolve_top(&cast_from(&s, P0, spell, target, Payment::default()).unwrap());
    let thopter = bf(&s, P0, &ORNITHOPTER);
    let s = match s.pending {
        Some(_) => choose_targets(&s, player, vec![Target::Object(thopter)]),
        None => s,
    };
    let s = option(&resolve_top(&s), player, 1);
    plus_counters(&s, thopter)
}

/// One more counter from a modular triggered ability, whoever controls it;
/// not from Zabaz's own as it dies (it isn't on the battlefield).
#[test]
fn zabaz_adds_a_counter_to_what_modular_puts() {
    assert_eq!(modular_to_ornithopter(P0, &ARCBOUND_WHELP, 2), 3);
    assert_eq!(modular_to_ornithopter(P1, &ARCBOUND_WHELP, 2), 3);
    assert_eq!(modular_to_ornithopter(P0, &ZABAZ_THE_GLIMMERWASP, 2), 2);
}

/// Other counters get no more: those it enters with, those of a spell.
#[test]
fn zabaz_leaves_other_counters_alone() {
    let s = Scenario::new()
        .battlefield(P0, &[ORNITHOPTER])
        .hand(P0, &[ZABAZ_THE_GLIMMERWASP, ARCBOUND_WHELP, BATTLEGROWTH])
        .mana(P0, ManaType::Red, 5)
        .mana(P0, ManaType::Green, 1)
        .build();
    let s = cast_it(
        &s,
        &BATTLEGROWTH,
        vec![Target::Object(bf(&s, P0, &ORNITHOPTER))],
    );
    assert_eq!(plus_counters(&s, bf(&s, P0, &ORNITHOPTER)), 1);
    let s = cast_it(&s, &ZABAZ_THE_GLIMMERWASP, vec![]);
    assert_eq!(pt(&s, bf(&s, P0, &ZABAZ_THE_GLIMMERWASP)), (1, 1));
    let s = cast_it(&s, &ARCBOUND_WHELP, vec![]);
    assert_eq!(plus_counters(&s, bf(&s, P0, &ARCBOUND_WHELP)), 2);
}

/// {R}: destroy target artifact you control; {W}: flying.
#[test]
fn zabaz_destroys_your_artifacts_and_flies() {
    let s = Scenario::new()
        .battlefield(P0, &[ZABAZ_THE_GLIMMERWASP, SOL_RING])
        .counters(P0, &ZABAZ_THE_GLIMMERWASP, CounterKind::PlusOnePlusOne, 1)
        .battlefield(P1, &[ORNITHOPTER])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::White, 1)
        .unknown_library(P1, 5)
        .build();
    let zabaz = bf(&s, P0, &ZABAZ_THE_GLIMMERWASP);
    let smash = |s: &GameState, target: ObjectId| {
        let i = ability_index(s, zabaz, "Destroy target artifact");
        let target = vec![Target::Object(target)];
        activate(s, P0, zabaz, i, target, Payment::from_pool())
    };
    assert!(smash(&s, bf(&s, P1, &ORNITHOPTER)).is_err());
    let s = resolve_top(&smash(&s, bf(&s, P0, &SOL_RING)).unwrap());
    assert!(in_gy(&s, P0, &SOL_RING));
    let i = ability_index(&s, zabaz, "gains flying");
    let s = resolve_top(&activate(&s, P0, zabaz, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.has_keyword(zabaz, Keyword::Flying));
    let s = advance_until(&s, |s| s.turn.number == 2);
    assert!(!s.has_keyword(zabaz, Keyword::Flying));
}

// ----- Dermotaxi -----------------------------------------------------------------

/// Dermotaxi cast with these cards in P1's graveyard, P0's two creatures
/// ready to be tapped.
fn dermotaxi_cast(graveyard: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, MEMNITE])
        .graveyard(P1, graveyard)
        .hand(P0, &[DERMOTAXI])
        .mana(P0, ManaType::Red, 3)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    resolve_top(&cast(&s, P0, &DERMOTAXI, vec![], Payment::from_pool()))
}

/// Dermotaxi's ability, tapping the two creatures.
fn ride(s: &GameState) -> GameState {
    let taxi = bf(s, P0, &DERMOTAXI);
    let i = ability_index(s, taxi, "Tap two untapped creatures");
    let two = vec![bf(s, P0, &GRIZZLY_BEARS), bf(s, P0, &MEMNITE)];
    let payment = Payment {
        additional: vec![AdditionalCost::Tap(two)],
        ..Payment::default()
    };
    resolve_top(&activate(s, P0, taxi, i, vec![], payment).unwrap())
}

/// It exiles a creature card from any graveyard as it enters, and becomes a
/// copy of it until end of turn, still an artifact Vehicle.
#[test]
fn dermotaxi_becomes_a_copy_of_the_exiled_card() {
    let s = dermotaxi_cast(&[SHIVAN_DRAGON, SHOCK, HILL_GIANT]);
    let Some(Decision::EnterExiling {
        candidates, min, ..
    }) = &s.pending
    else {
        panic!("a card to exile: {:?}", s.pending);
    };
    assert_eq!(
        (candidates.len(), *min),
        (2, 1),
        "creature cards; one of them"
    );
    let dragon = s.find_in_graveyard(P1, &SHIVAN_DRAGON).unwrap();
    let s = choose(&s, P0, vec![dragon]);
    assert!(in_exile(&s, &SHIVAN_DRAGON));
    let taxi = bf(&s, P0, &DERMOTAXI);
    assert!(!is_type(&s, taxi, CardType::Creature));

    let s = ride(&s);
    let chars = s.characteristics(taxi).unwrap();
    assert_eq!(chars.name, "Shivan Dragon");
    assert_eq!(pt(&s, taxi), (5, 5));
    assert!(s.has_keyword(taxi, Keyword::Flying));
    assert!(is_type(&s, taxi, CardType::Artifact) && is_type(&s, taxi, CardType::Creature));
    assert!(has_subtype(&s, taxi, "Vehicle") && has_subtype(&s, taxi, "Dragon"));
    // The copy has the Dragon's ability, and only that.
    let i = ability_index(&s, taxi, "{R}");
    let s = resolve_top(&activate(&s, P0, taxi, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(pt(&s, taxi), (6, 5));
    assert_eq!(s.abilities_of(taxi).len(), 2, "flying and firebreathing");

    let s = advance_until(&s, |s| s.turn.number == 2);
    assert_eq!(s.characteristics(taxi).unwrap().name, "Dermotaxi");
    assert!(!is_type(&s, taxi, CardType::Creature));
}

/// With no creature card in a graveyard it enters all the same, and its
/// ability does nothing.
#[test]
fn dermotaxi_without_a_card_does_nothing() {
    let s = dermotaxi_cast(&[SHOCK]);
    assert!(s.pending.is_none());
    let s = ride(&s);
    let taxi = bf(&s, P0, &DERMOTAXI);
    assert_eq!(s.characteristics(taxi).unwrap().name, "Dermotaxi");
    assert!(!is_type(&s, taxi, CardType::Creature));
    assert!(s.object(bf(&s, P0, &MEMNITE)).unwrap().tapped);
}

// ----- Urza's Saga ---------------------------------------------------------------

/// Advances to the next chapter ability of P0's Saga and resolves it.
fn next_chapter(s: &GameState) -> GameState {
    resolve_top(&advance_until(s, |s| !s.stack.is_empty()))
}

/// Chapters I and II: abilities it keeps; III finds an artifact card whose
/// mana cost is {0} or {1}, not one that merely has mana value 0 or 1, and
/// the Saga is sacrificed.
#[test]
fn urzas_saga_through_its_chapters() {
    let s = Scenario::new()
        .hand(P0, &[URZAS_SAGA])
        .battlefield(P0, &[MEMNITE])
        .library(
            P0,
            &[
                FOREST,
                FOREST,
                FOREST,
                SOL_RING,
                ORNITHOPTER,
                AETHER_SPELLBOMB,
                GINGERBRUTE,
                HANGARBACK_WALKER,
                LOTUS_BLOOM,
                VAULT_SKIRGE,
                LLANOWAR_ELVES,
                DARKSTEEL_CITADEL,
                FOREST,
            ],
        )
        .unknown_library(P1, 10)
        .build();
    let s = play_land(&s, P0, &URZAS_SAGA);
    let saga = bf(&s, P0, &URZAS_SAGA);
    assert!(is_type(&s, saga, CardType::Enchantment) && is_type(&s, saga, CardType::Land));
    assert!(has_subtype(&s, saga, "Urza's") && has_subtype(&s, saga, "Saga"));
    assert!(tapped_for(&s, P0, saga, ManaType::Colorless).is_none());
    let s = next_chapter(&s);
    assert!(tapped_for(&s, P0, saga, ManaType::Colorless).is_some());

    let s = next_chapter(&s);
    assert_eq!(s.turn.number, 3);
    assert!(
        tapped_for(&s, P0, saga, ManaType::Colorless).is_some(),
        "kept"
    );
    let s = plenty_of_colorless(&s);
    let i = s.abilities_of(saga).len() - 1;
    let s = resolve_top(&activate(&s, P0, saga, i, vec![], Payment::from_pool()).unwrap());
    let construct = s
        .permanents()
        .find(|o| o.card.name == "Construct Token")
        .unwrap()
        .id;
    assert_eq!(pt(&s, construct), (2, 2), "Memnite and itself");

    let s = next_chapter(&s);
    let mut found = offered(&s);
    found.sort();
    let mut fitting: Vec<_> = [&SOL_RING, &ORNITHOPTER, &AETHER_SPELLBOMB, &GINGERBRUTE]
        .map(|card| find_in_library(&s, P0, card).unwrap())
        .into();
    fitting.sort();
    assert_eq!(
        found, fitting,
        "not {{X}}{{X}}, {{B}}/{{P}}, no cost, a land, a creature"
    );
    let ring = find_in_library(&s, P0, &SOL_RING).unwrap();
    let s = choose(&s, P0, vec![ring]);
    assert!(on_bf(&s, P0, &SOL_RING));
    assert!(in_gy(&s, P0, &URZAS_SAGA), "sacrificed after III");
}

/// Under Blood Moon it's a Mountain that is still a Saga (305.7): without
/// chapter abilities it's never sacrificed, and it keeps the abilities its
/// chapters gave it.
#[test]
fn urzas_saga_under_blood_moon() {
    let s = Scenario::new()
        .hand(P0, &[URZAS_SAGA, BLOOD_MOON])
        .mana(P0, ManaType::Red, 3)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let s = next_chapter(&play_land(&s, P0, &URZAS_SAGA));
    let s = cast_it(&s, &BLOOD_MOON, vec![]);
    let saga = bf(&s, P0, &URZAS_SAGA);
    assert!(has_subtype(&s, saga, "Mountain") && has_subtype(&s, saga, "Saga"));
    let s = advance_until(&s, |s| s.turn.number == 9);
    assert!(on_bf(&s, P0, &URZAS_SAGA));
    assert!(tapped_for(&s, P0, saga, ManaType::Red).is_some());
    assert!(tapped_for(&s, P0, saga, ManaType::Colorless).is_some());
}

/// Two colorless mana in P0's pool.
fn plenty_of_colorless(s: &GameState) -> GameState {
    let mut s = s.clone();
    s.player_mut(P0).mana_pool.add(ManaType::Colorless, 2);
    s
}

/// Dermotaxi's ability is linked to its imprint alone (ruling, rule 607.2a):
/// as a Constable of the Realm it exiles a Sol Ring, which it never becomes a
/// copy of, not even with the Constable's card gone from exile. Returns the
/// game on P0's next turn, ready to ride again.
fn dermotaxi_that_exiled_a_sol_ring() -> GameState {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[GRIZZLY_BEARS, MEMNITE])
        .battlefield(P1, &[SOL_RING])
        .graveyard(P1, &[CONSTABLE_OF_THE_REALM])
        .hand(P0, &[DERMOTAXI, BREAK_TIES, PULL_FROM_ETERNITY])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = cast_it(&s, &DERMOTAXI, vec![]);
    let s = if s.pending.is_some() {
        let constable = s.find_in_graveyard(P1, &CONSTABLE_OF_THE_REALM).unwrap();
        choose(&s, P0, vec![constable])
    } else {
        s
    };
    let taxi = bf(&s, P0, &DERMOTAXI);
    let s = ride(&s);
    let card = s.find_in_hand(P0, &BREAK_TIES).unwrap();
    let i = ability_index(&s, card, "Reinforce");
    let on = vec![Target::Object(taxi)];
    let s = resolve_top(&activate(&s, P0, card, i, on, Payment::from_pool()).unwrap());
    let ring = vec![Target::Object(bf(&s, P1, &SOL_RING))];
    let s = resolve_top(&choose_targets(&s, P0, ring));
    assert!(in_exile(&s, &SOL_RING));
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain && s.priority.is_some()
    });
    assert_eq!(s.characteristics(taxi).unwrap().name, "Dermotaxi");
    assert!(in_exile(&s, &SOL_RING), "it hasn't left the battlefield");
    plenty(Scenario::new(), P0).add_to(&s)
}

#[test]
fn dermotaxi_copies_its_imprinted_card_not_one_it_exiled_later() {
    let s = dermotaxi_that_exiled_a_sol_ring();
    let taxi = bf(&s, P0, &DERMOTAXI);
    let s = ride(&s);
    assert_eq!(
        s.characteristics(taxi).unwrap().name,
        "Constable of the Realm"
    );
}

/// Rule 607.2a: "the exiled card" is the one its first ability exiled, not
/// one it exiled as a copy of Constable of the Realm.
#[test]
fn dermotaxi_does_nothing_once_its_imprinted_card_left_exile() {
    let s = dermotaxi_that_exiled_a_sol_ring();
    let constable = *s
        .exile
        .iter()
        .find(|id| s.object(**id).unwrap().card.oracle_id == Some(CONSTABLE_OF_THE_REALM))
        .unwrap();
    let on = vec![Target::Object(constable)];
    let s = cast_it(&s, &PULL_FROM_ETERNITY, on);
    assert!(in_gy(&s, P1, &CONSTABLE_OF_THE_REALM));
    let taxi = bf(&s, P0, &DERMOTAXI);
    let s = ride(&s);
    assert_eq!(s.characteristics(taxi).unwrap().name, "Dermotaxi");
}

/// Rule 613.8: under Blood Moon Yavimaya is a Mountain with no ability,
/// whichever came first.
#[test]
fn yavimaya_under_blood_moon_makes_no_forests() {
    for cards in [
        [BLOOD_MOON, YAVIMAYA_CRADLE_OF_GROWTH, ISLAND],
        [YAVIMAYA_CRADLE_OF_GROWTH, BLOOD_MOON, ISLAND],
    ] {
        let s = Scenario::new().battlefield(P0, &cards).build();
        for land in [&YAVIMAYA_CRADLE_OF_GROWTH, &ISLAND] {
            assert!(!has_subtype(&s, bf(&s, P0, land), "Forest"));
        }
        let yavimaya = bf(&s, P0, &YAVIMAYA_CRADLE_OF_GROWTH);
        assert!(has_subtype(&s, yavimaya, "Mountain"));
    }
}

/// Rule 702.51a: tapping a creature for convoke spends no mana.
#[test]
fn void_mirror_counters_a_spell_paid_for_with_convoke() {
    let s = Scenario::new()
        .battlefield(P1, &[VOID_MIRROR])
        .battlefield(P0, &[HILL_GIANT; 4])
        .hand(P0, &[STOKE_THE_FLAMES])
        .build();
    let convoke = Payment {
        additional: vec![AdditionalCost::Convoke(
            s.find_all_on_battlefield(P0, &HILL_GIANT),
        )],
        ..Payment::default()
    };
    let target = vec![Target::Player(P1)];
    let s = resolve_stack(&cast(&s, P0, &STOKE_THE_FLAMES, target, convoke));
    assert!(in_gy(&s, P0, &STOKE_THE_FLAMES));
    assert_eq!(s.player(P1).life, 20);
}
