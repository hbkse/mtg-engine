//! Dominaria (DOM): colourless cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// Navigator's Compass: 3 life as it enters; its land becomes an Island in
/// addition to its types until end of turn (keeping its own mana ability).
#[test]
fn navigators_compass_adds_a_basic_land_type() {
    let s = Scenario::new()
        .hand(P0, &[NAVIGATORS_COMPASS])
        .battlefield(P0, &[FOREST])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &NAVIGATORS_COMPASS,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 23);
    let compass = s.find_on_battlefield(P0, &NAVIGATORS_COMPASS).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let i = ability_index(&s, compass, "target land you control");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            compass,
            i,
            vec![Target::Object(forest)],
            Payment::default(),
        )
        .unwrap(),
    );
    let s = name(&s, P0, "Island");
    let c = s.characteristics(forest).unwrap();
    assert!(c.subtypes.iter().any(|t| t == "Island"));
    assert!(c.subtypes.iter().any(|t| t == "Forest"));
    assert!(
        c.abilities
            .contains(&Ability::tap_for_mana(ManaType::Green))
    );
    assert!(c.abilities.contains(&Ability::tap_for_mana(ManaType::Blue)));
}

/// Damping Sphere: a land tapped for {C}{C} makes {C}; a Forest still {G}.
#[test]
fn damping_sphere_turns_two_mana_lands_into_one_colorless() {
    let s = Scenario::new()
        .battlefield(P0, &[DAMPING_SPHERE, ARID_ARCHWAY, FOREST])
        .build();
    let archway = s.find_on_battlefield(P0, &ARID_ARCHWAY).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let abilities = &s.object(archway).unwrap().card.abilities;
    let i = abilities.iter().position(|a| a.is_mana_ability()).unwrap();
    let s = activate(&s, P0, archway, i, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Colorless), 1);
    let s = activate(&s, P0, forest, 0, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 1);
}

/// Damping Sphere: each spell costs {1} more for each other spell that
/// player cast this turn (the opponent's spells don't count for you).
#[test]
fn damping_sphere_taxes_each_spell_after_the_first() {
    let s = Scenario::new()
        .battlefield(P0, &[DAMPING_SPHERE])
        .hand(P0, &[LIGHTNING_BOLT, SHOCK])
        .mana(P0, ManaType::Red, 3)
        .build();
    // The first spell costs {R}.
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 17);
    // The second costs {1}{R}: both of the {R}{R} left.
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 15);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 0);
}

fn hand_size(s: &GameState, p: PlayerId) -> usize {
    s.player(p).hand.len()
}

fn damage_on(s: &GameState, id: ObjectId) -> i32 {
    s.object(id).unwrap().damage
}

fn counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn to_attackers(s: &GameState) -> GameState {
    advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { player: P0 }))
    })
}

fn at_blockers(s: &GameState) -> GameState {
    advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    })
}

fn can_block(s: &GameState, blocker: ObjectId, attacker: ObjectId) -> bool {
    apply(
        s,
        GameAction::declare_blockers(P1, vec![BlockDeclaration { blocker, attacker }]).build(),
        &ApplyFlags::NONE,
    )
    .is_ok()
}

fn equip_to(
    s: &GameState,
    equipment: ObjectId,
    creature: ObjectId,
    mana: &[(ManaType, u32)],
) -> GameState {
    let mut s = s.clone();
    for (m, n) in mana {
        s.player_mut(P0).mana_pool.add(*m, *n);
    }
    let idx = ability_index(&s, equipment, "Equip");
    resolve_top(
        &activate(
            &s,
            P0,
            equipment,
            idx,
            vec![Target::Object(creature)],
            Payment::from_pool(),
        )
        .unwrap(),
    )
}

fn kill_card(name_id: &str) -> CardDefinition {
    CardDefinition::instant(OracleId::new(name_id), "Test Kill", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::Destroy(Objects::Target(0)),
    )
}

// ----- Aesthir Glider, Amaranthine Wall, Pardic Wanderer -------------------------------------

#[test]
fn aesthir_glider_flies_but_cant_block() {
    let s = Scenario::new()
        .battlefield(P1, &[AESTHIR_GLIDER])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .build();
    let glider = s.find_on_battlefield(P1, &AESTHIR_GLIDER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(s.has_keyword(glider, Keyword::Flying));
    let s = attack(&to_attackers(&s), P0, &[bears], P1);
    let s = at_blockers(&s);
    assert!(!can_block(&s, glider, bears));
}

#[test]
fn amaranthine_wall_gains_indestructible() {
    let s = Scenario::new()
        .battlefield(P0, &[AMARANTHINE_WALL])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let me = s.find_on_battlefield(P0, &AMARANTHINE_WALL).unwrap();
    assert!(s.has_keyword(me, Keyword::Defender));
    assert!(!s.has_keyword(me, Keyword::Indestructible));
    let idx = ability_index(&s, me, "indestructible");
    let s = resolve_top(&activate(&s, P0, me, idx, vec![], Payment::from_pool()).unwrap());
    assert!(s.has_keyword(me, Keyword::Indestructible));
}

#[test]
fn pardic_wanderer_is_a_five_five_trampler() {
    let s = Scenario::new().battlefield(P0, &[PARDIC_WANDERER]).build();
    let me = s.find_on_battlefield(P0, &PARDIC_WANDERER).unwrap();
    assert_eq!((s.power(me), s.toughness(me)), (Some(5), Some(5)));
    assert!(s.has_keyword(me, Keyword::Trample));
}

// ----- Bloodtallow Candle ------------------------------------------------------------------

#[test]
fn bloodtallow_candle_gives_minus_five() {
    let s = Scenario::new()
        .battlefield(P0, &[BLOODTALLOW_CANDLE])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let me = s.find_on_battlefield(P0, &BLOODTALLOW_CANDLE).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let idx = ability_index(&s, me, "-5/-5");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            me,
            idx,
            vec![Target::Object(angel)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P0, &BLOODTALLOW_CANDLE).is_none());
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
}

// ----- Forebear's Blade --------------------------------------------------------------------

#[test]
fn forebears_blade_pumps_and_moves_when_the_creature_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREBEARS_BLADE, GRIZZLY_BEARS, LLANOWAR_ELVES])
        .card_in_hand(P0, kill_card("dom-c-kill"))
        .build();
    let blade = s.find_on_battlefield(P0, &FOREBEARS_BLADE).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    let s = equip_to(&s, blade, bears, &[(ManaType::Colorless, 3)]);
    assert_eq!(s.power(bears), Some(5));
    assert!(s.has_keyword(bears, Keyword::Vigilance));
    assert!(s.has_keyword(bears, Keyword::Trample));
    let k = s.find_in_hand_named(P0, "Test Kill").unwrap();
    let s = cast_from(&s, P0, k, vec![Target::Object(bears)], Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    let s = choose_targets(&s, P0, vec![Target::Object(elves)]);
    let s = resolve_top(&s);
    let blade = s.find_on_battlefield(P0, &FOREBEARS_BLADE).unwrap();
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    assert_eq!(s.object(blade).unwrap().attached_to, Some(elves));
}

/// With no creature to move to, the Equipment stays unattached.
#[test]
fn forebears_blade_stays_unattached_with_no_target() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREBEARS_BLADE, GRIZZLY_BEARS])
        .card_in_hand(P0, kill_card("dom-c-kill2"))
        .build();
    let blade = s.find_on_battlefield(P0, &FOREBEARS_BLADE).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = equip_to(&s, blade, bears, &[(ManaType::Colorless, 3)]);
    let k = s.find_in_hand_named(P0, "Test Kill").unwrap();
    let s = cast_from(&s, P0, k, vec![Target::Object(bears)], Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    let s = resolve_top(&s);
    let blade = s.find_on_battlefield(P0, &FOREBEARS_BLADE).unwrap();
    assert_eq!(s.object(blade).unwrap().attached_to, None);
}

// ----- Guardians of Koilos -----------------------------------------------------------------

#[test]
fn guardians_of_koilos_may_return_another_historic_permanent() {
    let s = Scenario::new()
        .hand(P0, &[GUARDIANS_OF_KOILOS])
        .mana(P0, ManaType::Colorless, 5)
        .battlefield(P0, &[SOL_RING, GRIZZLY_BEARS])
        .build();
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GUARDIANS_OF_KOILOS,
        vec![],
        Payment::from_pool(),
    ));
    // Bears aren't historic.
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(bears)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose_targets(&s, P0, vec![Target::Object(ring)]);
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert!(s.find_in_hand(P0, &SOL_RING).is_some());
}

#[test]
fn guardians_of_koilos_may_decline() {
    let s = Scenario::new()
        .hand(P0, &[GUARDIANS_OF_KOILOS])
        .mana(P0, ManaType::Colorless, 5)
        .battlefield(P0, &[SOL_RING])
        .build();
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GUARDIANS_OF_KOILOS,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Object(ring)]);
    let s = resolve_top(&s);
    let s = option(&s, P0, 0);
    assert!(s.find_on_battlefield(P0, &SOL_RING).is_some());
}

// ----- Helm of the Host --------------------------------------------------------------------

#[test]
fn helm_of_the_host_copies_the_equipped_creature_without_legendary() {
    let s = Scenario::new()
        .battlefield(P0, &[HELM_OF_THE_HOST, ADELIZ_THE_CINDER_WIND])
        .build();
    let helm = s.find_on_battlefield(P0, &HELM_OF_THE_HOST).unwrap();
    let adeliz = s.find_on_battlefield(P0, &ADELIZ_THE_CINDER_WIND).unwrap();
    let s = equip_to(&s, helm, adeliz, &[(ManaType::Colorless, 5)]);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let copies: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.is_token && o.card.name == "Adeliz, the Cinder Wind")
        .map(|o| o.id)
        .collect();
    assert_eq!(copies.len(), 1);
    let token = copies[0];
    assert!(
        !s.characteristics(token)
            .unwrap()
            .supertypes
            .contains(&Supertype::Legendary)
    );
    // The original stays (no legend rule problem) and the token has haste.
    assert!(s.find_on_battlefield(P0, &ADELIZ_THE_CINDER_WIND).is_some());
    assert!(s.has_keyword(token, Keyword::Haste));
}

#[test]
fn helm_of_the_host_unattached_makes_nothing() {
    let s = Scenario::new().battlefield(P0, &[HELM_OF_THE_HOST]).build();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    assert!(s.permanents().all(|o| !o.card.is_token));
}

// ----- Howling Golem -----------------------------------------------------------------------

#[test]
fn howling_golem_draws_for_each_player_when_attacking() {
    let s = Scenario::new()
        .battlefield(P0, &[HOWLING_GOLEM])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let me = s.find_on_battlefield(P0, &HOWLING_GOLEM).unwrap();
    let s = attack(&to_attackers(&s), P0, &[me], P1);
    let s = resolve_top(&s);
    assert_eq!((hand_size(&s, P0), hand_size(&s, P1)), (1, 1));
}

#[test]
fn howling_golem_draws_for_each_player_when_blocking() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HOWLING_GOLEM])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let golem = s.find_on_battlefield(P1, &HOWLING_GOLEM).unwrap();
    let s = attack(&to_attackers(&s), P0, &[bears], P1);
    let s = at_blockers(&s);
    let s = block(&s, P1, golem, bears);
    let s = resolve_top(&s);
    assert_eq!((hand_size(&s, P0), hand_size(&s, P1)), (1, 1));
}

// ----- Jhoira's Familiar -------------------------------------------------------------------

#[test]
fn jhoiras_familiar_reduces_historic_spells_only() {
    let s = Scenario::new()
        .battlefield(P0, &[JHOIRAS_FAMILIAR])
        .hand(P0, &[SOL_RING, GRIZZLY_BEARS, JHOIRAS_FAMILIAR])
        .build();
    // Sol Ring ({1}, an artifact) costs {0}.
    assert!(try_cast(&s, P0, &SOL_RING, vec![], Payment::from_pool()).is_ok());
    // The Bears aren't historic.
    assert!(try_cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()).is_err());
    // A second Familiar in hand isn't reduced by itself, but is by the first.
    let s2 = Scenario::new()
        .hand(P0, &[JHOIRAS_FAMILIAR])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    assert!(try_cast(&s2, P0, &JHOIRAS_FAMILIAR, vec![], Payment::from_pool()).is_err());
    let s3 = Scenario::new()
        .battlefield(P0, &[JHOIRAS_FAMILIAR])
        .hand(P0, &[JHOIRAS_FAMILIAR])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    assert!(try_cast(&s3, P0, &JHOIRAS_FAMILIAR, vec![], Payment::from_pool()).is_ok());
}

// ----- Jousting Lance ----------------------------------------------------------------------

#[test]
fn jousting_lance_gives_first_strike_only_on_your_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[JOUSTING_LANCE, GRIZZLY_BEARS])
        .build();
    let lance = s.find_on_battlefield(P0, &JOUSTING_LANCE).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = equip_to(&s, lance, bears, &[(ManaType::Colorless, 3)]);
    assert_eq!(s.power(bears), Some(4));
    assert!(s.has_keyword(bears, Keyword::FirstStrike));
    // On the opponent's turn it has none.
    let theirs = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &JOUSTING_LANCE, P0, &GRIZZLY_BEARS)
        .active_player(P1)
        .build();
    let bears = theirs.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(theirs.power(bears), Some(4));
    assert!(!theirs.has_keyword(bears, Keyword::FirstStrike));
}

// ----- Mishra's Self-Replicator ------------------------------------------------------------

#[test]
fn mishras_self_replicator_copies_itself_for_a_historic_spell_and_a_mana() {
    for pays in [true, false] {
        let s = Scenario::new()
            .battlefield(P0, &[MISHRAS_SELF_REPLICATOR])
            .hand(P0, &[SOL_RING])
            .mana(P0, ManaType::Colorless, 2)
            .build();
        let s = cast(&s, P0, &SOL_RING, vec![], Payment::from_pool());
        assert_eq!(s.stack.len(), 2);
        let s = resolve_top(&s);
        let s = pay(&s, P0, pays.then(Payment::from_pool));
        let copies = s
            .find_all_on_battlefield(P0, &MISHRAS_SELF_REPLICATOR)
            .len();
        assert_eq!(copies, if pays { 2 } else { 1 }, "paid: {pays}");
    }
}

#[test]
fn mishras_self_replicator_ignores_a_nonhistoric_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[MISHRAS_SELF_REPLICATOR])
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1);
}

// ----- Mox Amber ---------------------------------------------------------------------------

#[test]
fn mox_amber_adds_a_colour_among_legendary_creatures_and_planeswalkers() {
    let combo = |s: &GameState, mox: ObjectId, mana: Vec<ManaType>| {
        activate(
            s,
            P0,
            mox,
            0,
            vec![],
            Payment {
                additional: vec![AdditionalCost::ManaCombination {
                    source: mox,
                    ability: 0,
                    mana,
                }],
                ..Payment::default()
            },
        )
    };
    // No legendary creature: no mana.
    let none = Scenario::new().battlefield(P0, &[MOX_AMBER]).build();
    let mox = none.find_on_battlefield(P0, &MOX_AMBER).unwrap();
    let a = combo(&none, mox, vec![]).unwrap();
    assert_eq!(a.player(P0).mana_pool.total(), 0);
    assert!(combo(&none, mox, vec![ManaType::Blue]).is_err());
    // Adeliz is blue and red: one mana of either, nothing else.
    let s = Scenario::new()
        .battlefield(P0, &[MOX_AMBER, ADELIZ_THE_CINDER_WIND])
        .build();
    let mox = s.find_on_battlefield(P0, &MOX_AMBER).unwrap();
    let blue = combo(&s, mox, vec![ManaType::Blue]).unwrap();
    assert_eq!(blue.player(P0).mana_pool.get(ManaType::Blue), 1);
    assert_eq!(blue.player(P0).mana_pool.total(), 1);
    assert!(combo(&s, mox, vec![ManaType::Green]).is_err());
    // A colourless legendary creature gives no colour.
    let karn = Scenario::new()
        .battlefield(P0, &[MOX_AMBER, TRAXOS_SCOURGE_OF_KROOG])
        .build();
    let mox = karn.find_on_battlefield(P0, &MOX_AMBER).unwrap();
    assert!(combo(&karn, mox, vec![ManaType::Blue]).is_err());
}

// ----- Powerstone Shard --------------------------------------------------------------------

#[test]
fn powerstone_shard_counts_shards_you_control() {
    let s = Scenario::new()
        .battlefield(P0, &[POWERSTONE_SHARD, POWERSTONE_SHARD, POWERSTONE_SHARD])
        .battlefield(P1, &[POWERSTONE_SHARD])
        .build();
    let shard = s.find_all_on_battlefield(P0, &POWERSTONE_SHARD)[0];
    let s = activate_for_mana(&s, P0, shard, 0, Payment::default(), ManaType::Colorless).unwrap();
    assert_eq!(s.player(P0).mana_pool.total(), 3);
}

// ----- Shield of the Realm -----------------------------------------------------------------

#[test]
fn shield_of_the_realm_prevents_two_from_each_source() {
    let s = Scenario::new()
        .battlefield(P0, &[SHIELD_OF_THE_REALM, SERRA_ANGEL])
        .card_in_hand(
            P1,
            CardDefinition::instant(OracleId::new("dom-c-bolt2"), "Test Bolt", "{0}")
                .spell(vec![TargetSpec::creature()], Effect::damage(3, 0)),
        )
        .build();
    let shield = s.find_on_battlefield(P0, &SHIELD_OF_THE_REALM).unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let s = equip_to(&s, shield, angel, &[(ManaType::Colorless, 1)]);
    let s = act(&s, GameAction::pass(P0));
    let bolt = s.find_in_hand_named(P1, "Test Bolt").unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P1,
            bolt,
            vec![Target::Object(angel)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(damage_on(&s, angel), 1);
}

// ----- Sorcerer's Wand ---------------------------------------------------------------------

#[test]
fn sorcerers_wand_pings_one_or_two_for_a_wizard() {
    let s = Scenario::new()
        .battlefield(P0, &[SORCERERS_WAND, GRIZZLY_BEARS, ADELIZ_THE_CINDER_WIND])
        .build();
    let wand = s.find_on_battlefield(P0, &SORCERERS_WAND).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let adeliz = s.find_on_battlefield(P0, &ADELIZ_THE_CINDER_WIND).unwrap();
    let s = equip_to(&s, wand, bears, &[(ManaType::Colorless, 3)]);
    let idx = ability_index(&s, bears, "1 damage to target player");
    let a = resolve_top(
        &activate(
            &s,
            P0,
            bears,
            idx,
            vec![Target::Player(P1)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(a.player(P1).life, 19);
    // A creature isn't a legal target.
    assert!(
        activate(
            &s,
            P0,
            bears,
            idx,
            vec![Target::Object(adeliz)],
            Payment::default()
        )
        .is_err()
    );
    // Moved to a Wizard: 2 damage.
    let s = equip_to(&s, wand, adeliz, &[(ManaType::Colorless, 3)]);
    let idx = ability_index(&s, adeliz, "1 damage to target player");
    let b = resolve_top(
        &activate(
            &s,
            P0,
            adeliz,
            idx,
            vec![Target::Player(P1)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(b.player(P1).life, 18);
}

// ----- Sparring Construct ------------------------------------------------------------------

#[test]
fn sparring_construct_passes_on_a_counter_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[SPARRING_CONSTRUCT, GRIZZLY_BEARS])
        .card_in_hand(P0, kill_card("dom-c-kill3"))
        .build();
    let me = s.find_on_battlefield(P0, &SPARRING_CONSTRUCT).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let k = s.find_in_hand_named(P0, "Test Kill").unwrap();
    let s =
        resolve_top(&cast_from(&s, P0, k, vec![Target::Object(me)], Payment::from_pool()).unwrap());
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    let s = resolve_top(&s);
    assert_eq!(counters(&s, bears), 1);
}

// ----- Thran Temporal Gateway --------------------------------------------------------------

#[test]
fn thran_temporal_gateway_puts_a_historic_permanent_in_from_hand() {
    let s = Scenario::new()
        .battlefield(P0, &[THRAN_TEMPORAL_GATEWAY])
        .hand(P0, &[SOL_RING, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let me = s.find_on_battlefield(P0, &THRAN_TEMPORAL_GATEWAY).unwrap();
    let idx = ability_index(&s, me, "historic permanent card");
    let s = resolve_top(&activate(&s, P0, me, idx, vec![], Payment::from_pool()).unwrap());
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![bears]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "not historic"
    );
    let ring = s.find_in_hand(P0, &SOL_RING).unwrap();
    let s = choose(&s, P0, vec![ring]);
    assert!(s.find_on_battlefield(P0, &SOL_RING).is_some());
}

// ----- Traxos ------------------------------------------------------------------------------

#[test]
fn traxos_enters_tapped_and_untaps_for_a_historic_spell() {
    let s = Scenario::new()
        .hand(P0, &[TRAXOS_SCOURGE_OF_KROOG, SOL_RING, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 6)
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TRAXOS_SCOURGE_OF_KROOG,
        vec![],
        Payment::from_pool(),
    ));
    let me = s.find_on_battlefield(P0, &TRAXOS_SCOURGE_OF_KROOG).unwrap();
    assert!(s.object(me).unwrap().tapped);
    // A nonhistoric spell leaves it tapped.
    let s = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert!(s.object(me).unwrap().tapped);
    // A historic spell untaps it.
    let s = resolve_top(&cast(&s, P0, &SOL_RING, vec![], Payment::from_pool()));
    assert!(!s.object(me).unwrap().tapped);
}

#[test]
fn traxos_does_not_untap_during_your_untap_step() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[TRAXOS_SCOURGE_OF_KROOG])
        .step(Step::End)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let me = s.find_on_battlefield(P0, &TRAXOS_SCOURGE_OF_KROOG).unwrap();
    let s = advance_until(&s, |s| {
        s.turn.number >= 3 && s.turn.step == Step::PrecombatMain
    });
    assert_eq!(s.turn.active_player, P0);
    assert!(s.object(me).unwrap().tapped);
}

// ----- Urza's Tome -------------------------------------------------------------------------

#[test]
fn urzas_tome_exiles_a_historic_card_or_discards() {
    let setup = |gy: &[OracleId]| {
        Scenario::new()
            .battlefield(P0, &[URZAS_TOME])
            .hand(P0, &[GRIZZLY_BEARS])
            .graveyard(P0, gy)
            .mana(P0, ManaType::Colorless, 3)
            .unknown_library(P0, 5)
            .build()
    };
    // Exile the historic card: no discard.
    let s = setup(&[SOL_RING]);
    let me = s.find_on_battlefield(P0, &URZAS_TOME).unwrap();
    let idx = ability_index(&s, me, "Draw a card");
    let ring = s.find_in_graveyard(P0, &SOL_RING).unwrap();
    let a = resolve_top(&activate(&s, P0, me, idx, vec![], Payment::from_pool()).unwrap());
    let a = choose(&a, P0, vec![ring]);
    assert_eq!(hand_size(&a, P0), 2);
    assert!(a.find_in_graveyard(P0, &SOL_RING).is_none());
    // Decline the exile: discard a card instead (allowed even with one there).
    let b = resolve_top(&activate(&s, P0, me, idx, vec![], Payment::from_pool()).unwrap());
    let b = choose(&b, P0, vec![]);
    assert!(b.pending.is_some(), "asks which card to discard");
    let hand = b.player(P0).hand.clone();
    let b = choose(&b, P0, vec![hand[0]]);
    assert_eq!(hand_size(&b, P0), 1);
    assert!(b.find_in_graveyard(P0, &SOL_RING).is_some());
    // No historic card at all: discard.
    let s = setup(&[]);
    let me = s.find_on_battlefield(P0, &URZAS_TOME).unwrap();
    let c = resolve_top(&activate(&s, P0, me, idx, vec![], Payment::from_pool()).unwrap());
    let hand = c.player(P0).hand.clone();
    let c = if c.pending.is_some() {
        choose(&c, P0, vec![hand[0]])
    } else {
        c
    };
    assert_eq!(hand_size(&c, P0), 1);
}

// ----- Voltaic Servant ---------------------------------------------------------------------

#[test]
fn voltaic_servant_untaps_an_artifact_at_your_end_step() {
    let s = Scenario::new()
        .battlefield(P0, &[VOLTAIC_SERVANT])
        .battlefield_tapped(P0, &[SOL_RING])
        .step(Step::PostcombatMain)
        .build();
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. })) || s.turn.step == Step::End
    });
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Object(ring)])
    } else {
        s
    };
    let s = resolve_top(&s);
    assert!(!s.object(ring).unwrap().tapped);
}

// ----- Weatherlight ------------------------------------------------------------------------

#[test]
fn weatherlight_crewed_hits_and_digs_for_a_historic_card() {
    let s = Scenario::new()
        .battlefield(P0, &[WEATHERLIGHT, SERRA_ANGEL])
        .library(P0, &[FOREST, ISLAND, SOL_RING, PLAINS, MOUNTAIN, SWAMP])
        .build();
    let me = s.find_on_battlefield(P0, &WEATHERLIGHT).unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let idx = ability_index(&s, me, "Crew");
    let crew = Payment {
        additional: vec![AdditionalCost::Tap(vec![angel])],
        ..Payment::from_pool()
    };
    let s = resolve_top(&activate(&s, P0, me, idx, vec![], crew).unwrap());
    let s = act(&s, GameAction::pass(s.priority.unwrap()));
    assert_eq!((s.power(me), s.toughness(me)), (Some(4), Some(5)));
    assert!(s.has_keyword(me, Keyword::Flying));
    let s = hit_unblocked(&s, me);
    let s = resolve_top(&s);
    let ring = s.player(P0).library[2];
    let s = choose(&s, P0, vec![ring]);
    assert!(s.find_in_hand(P0, &SOL_RING).is_some());
}

// ----- Teferi's Sentinel -------------------------------------------------------------------

#[test]
fn teferis_sentinel_gets_plus_four_with_a_teferi_planeswalker() {
    let with = Scenario::new()
        .battlefield(P0, &[TEFERIS_SENTINEL, TEFERI_HERO_OF_DOMINARIA])
        .build();
    let me = with.find_on_battlefield(P0, &TEFERIS_SENTINEL).unwrap();
    assert_eq!(with.power(me), Some(6));
    let without = Scenario::new()
        .battlefield(P0, &[TEFERIS_SENTINEL, DOMRI_CITY_SMASHER])
        .battlefield(P1, &[TEFERI_TIMEBENDER])
        .build();
    let me = without.find_on_battlefield(P0, &TEFERIS_SENTINEL).unwrap();
    assert_eq!(without.power(me), Some(2), "only your own Teferi counts");
}

fn silver_in_exile(s: &GameState) -> Vec<ObjectId> {
    s.exile
        .iter()
        .copied()
        .filter(|id| {
            s.object(*id).is_some_and(|o| {
                o.counters
                    .get(&CounterKind::Named("silver".into()))
                    .copied()
                    .unwrap_or(0)
                    > 0
            })
        })
        .collect()
}

/// Karn, Scion of Urza +1: reveal the top two cards; an opponent chooses
/// one for your hand, the other is exiled with a silver counter.
#[test]
fn karn_scion_of_urza_plus_one_splits_the_top_two() {
    let s = Scenario::new()
        .battlefield(P0, &[KARN_SCION_OF_URZA])
        .library(P0, &[GRIZZLY_BEARS, HILL_GIANT, FOREST])
        .build();
    let karn = s.find_on_battlefield(P0, &KARN_SCION_OF_URZA).unwrap();
    let i = ability_index(&s, karn, "Reveal the top two");
    let c = resolve_top(&activate(&s, P0, karn, i, vec![], Payment::default()).unwrap());
    assert!(
        matches!(&c.pending, Some(Decision::EffectChoice { player, .. }) if *player == P1),
        "the opponent chooses: {:?}",
        c.pending
    );
    let giant = find_in_library(&c, P0, &HILL_GIANT).unwrap();
    let forest = find_in_library(&c, P0, &FOREST).unwrap();
    assert!(
        apply(
            &c,
            GameAction::ChooseObjects {
                player: P1,
                objects: vec![forest]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "only one of the two revealed cards"
    );
    let c = choose(&c, P1, vec![giant]);
    assert!(c.find_in_hand(P0, &HILL_GIANT).is_some());
    let silver = silver_in_exile(&c);
    assert_eq!(silver.len(), 1);
    assert_eq!(c.object(silver[0]).unwrap().card.name, "Grizzly Bears");
    assert_eq!(c.player(P0).library.len(), 1);
    assert_eq!(c.object(karn).unwrap().counter(&CounterKind::Loyalty), 6);
}

/// Karn −1: put a card you own with a silver counter from exile into
/// your hand (on a later turn); −2: a Construct that counts itself, and
/// artifacts, but not Karn.
#[test]
fn karn_scion_of_urza_minus_one_and_minus_two() {
    let s = Scenario::new()
        .battlefield(P0, &[KARN_SCION_OF_URZA])
        .library(P0, &[GRIZZLY_BEARS, HILL_GIANT, FOREST, FOREST, FOREST])
        .unknown_library(P1, 10)
        .build();
    let karn = s.find_on_battlefield(P0, &KARN_SCION_OF_URZA).unwrap();
    let i = ability_index(&s, karn, "Reveal the top two");
    let c = resolve_top(&activate(&s, P0, karn, i, vec![], Payment::default()).unwrap());
    let giant = find_in_library(&c, P0, &HILL_GIANT).unwrap();
    let c = choose(&c, P1, vec![giant]);
    // Next turn of yours: -1 returns the exiled Grizzly Bears.
    let c = advance_until(&c, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain
    });
    let karn = c.find_on_battlefield(P0, &KARN_SCION_OF_URZA).unwrap();
    let m = ability_index(&c, karn, "silver counter on it from exile");
    let c = resolve_top(&activate(&c, P0, karn, m, vec![], Payment::default()).unwrap());
    if c.pending.is_some() {
        panic!("a single card needs no choice: {:?}", c.pending);
    }
    assert!(c.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(silver_in_exile(&c).is_empty());

    let t = Scenario::new()
        .battlefield(P0, &[KARN_SCION_OF_URZA, SOL_RING])
        .build();
    let karn = t.find_on_battlefield(P0, &KARN_SCION_OF_URZA).unwrap();
    let k = ability_index(&t, karn, "Construct");
    let t = resolve_top(&activate(&t, P0, karn, k, vec![], Payment::default()).unwrap());
    let construct = t.find_on_battlefield_named(P0, "Construct Token").unwrap();
    assert!(t.object(construct).unwrap().card.is_token);
    assert_eq!(
        (t.power(construct), t.toughness(construct)),
        (Some(2), Some(2))
    );
}
