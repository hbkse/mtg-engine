//! Behaviour tests for The Lost Caverns of Ixalan (LCI) white cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Get Lost: destroys the target; its controller creates two Map tokens,
/// whose ability makes a creature they control explore.
#[test]
fn get_lost_destroys_and_gives_its_controller_two_maps() {
    let s = Scenario::new()
        .hand(P0, &[GET_LOST])
        .battlefield(P1, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
        .library(P1, &[FOREST])
        .mana(P0, ManaType::White, 2)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GET_LOST,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    let maps: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.controller == P1 && o.card.name == "Map Token")
        .map(|o| o.id)
        .collect();
    assert_eq!(maps.len(), 2);
    assert!(
        s.permanents()
            .all(|o| o.controller == P1 || o.card.name != "Map Token")
    );
}

fn on_battlefield(s: &GameState, player: PlayerId, name: &str) -> ObjectId {
    s.find_on_battlefield_named(player, name)
        .unwrap_or_else(|| panic!("{name} not on the battlefield"))
}

/// Clay-Fired Bricks: its enters ability finds a basic Plains and gains 2
/// life; crafted with an artifact card from the graveyard, Cosmium Kiln
/// makes two Gnomes, and creatures you control get +1/+1.
#[test]
fn clay_fired_bricks_searches_and_crafts_into_cosmium_kiln() {
    let s = Scenario::new()
        .hand(P0, &[CLAY_FIRED_BRICKS_COSMIUM_KILN])
        .library(P0, &[ISLAND, PLAINS])
        .mana(P0, ManaType::White, 2)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &CLAY_FIRED_BRICKS_COSMIUM_KILN,
        vec![],
        Payment::from_pool(),
    )));
    let plains = find_in_library(&s, P0, &PLAINS).unwrap();
    let s = choose(&s, P0, vec![plains]);
    assert!(s.find_in_hand(P0, &PLAINS).is_some());
    assert_eq!(s.player(P0).life, 22);

    let s = Scenario::new()
        .battlefield(P0, &[CLAY_FIRED_BRICKS_COSMIUM_KILN, BEAR_CUB])
        .graveyard(P0, &[ORNITHOPTER])
        .mana(P0, ManaType::White, 7)
        .build();
    let bricks = s
        .find_on_battlefield(P0, &CLAY_FIRED_BRICKS_COSMIUM_KILN)
        .unwrap();
    let thopter = s.find_in_graveyard(P0, &ORNITHOPTER).unwrap();
    let s = resolve_top(&craft(&s, P0, bricks, &[thopter]));
    let kiln = on_battlefield(&s, P0, "Cosmium Kiln");
    assert!(s.object(kiln).is_some());
    let gnomes: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.name == "Gnome Token")
        .map(|o| o.id)
        .collect();
    assert_eq!(gnomes.len(), 2);
    assert_eq!(s.power(gnomes[0]), Some(2));
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!((s.power(cub), s.toughness(cub)), (Some(3), Some(3)));
}

/// Market Gnome: dying draws a card and gains 1 life; so does being exiled
/// as a craft ability's material.
#[test]
fn market_gnome_dies_or_is_crafted_away() {
    let s = Scenario::new()
        .battlefield(P0, &[MARKET_GNOME])
        .hand(P1, &[MURDER])
        .mana(P1, ManaType::Black, 3)
        .unknown_library(P0, 3)
        .active_player(P1)
        .build();
    let gnome = s.find_on_battlefield(P0, &MARKET_GNOME).unwrap();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P1,
        &MURDER,
        vec![Target::Object(gnome)],
        Payment::from_pool(),
    )));
    assert_eq!(s.player(P0).life, 21);
    assert_eq!(s.player(P0).hand.len(), 1);

    let s = Scenario::new()
        .battlefield(P0, &[OTECLAN_LANDMARK_OTECLAN_LEVITATOR, MARKET_GNOME])
        .mana(P0, ManaType::White, 3)
        .unknown_library(P0, 3)
        .build();
    let landmark = s
        .find_on_battlefield(P0, &OTECLAN_LANDMARK_OTECLAN_LEVITATOR)
        .unwrap();
    let gnome = s.find_on_battlefield(P0, &MARKET_GNOME).unwrap();
    let s = try_craft(&s, P0, landmark, &[gnome]).unwrap();
    assert_eq!(
        s.stack.len(),
        2,
        "the Gnome's trigger above the craft ability"
    );
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 21);
    assert_eq!(s.player(P0).hand.len(), 1);
    let s = resolve_top(&s);
    assert!(
        s.find_on_battlefield_named(P0, "Oteclan Levitator")
            .is_some()
    );
}

/// Oteclan Landmark crafts into Oteclan Levitator, a 1/4 flier whose attack
/// gives flying to another attacking creature without it.
#[test]
fn oteclan_levitator_lends_flying_to_an_attacker() {
    let s = Scenario::new()
        .battlefield(P0, &[OTECLAN_LANDMARK_OTECLAN_LEVITATOR, MIND_STONE])
        .mana(P0, ManaType::White, 3)
        .build();
    let landmark = s
        .find_on_battlefield(P0, &OTECLAN_LANDMARK_OTECLAN_LEVITATOR)
        .unwrap();
    let stone = s.find_on_battlefield(P0, &MIND_STONE).unwrap();
    // The landmark itself can't be its own material.
    assert!(try_craft(&s, P0, landmark, &[landmark]).is_err());
    let s = craft(&s, P0, landmark, &[stone]);
    let levitator = on_battlefield(&s, P0, "Oteclan Levitator");
    assert_eq!(
        (s.power(levitator), s.toughness(levitator)),
        (Some(1), Some(4))
    );
    assert!(s.has_keyword(levitator, Keyword::Flying));

    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield_transformed(P0, &[OTECLAN_LANDMARK_OTECLAN_LEVITATOR])
        .battlefield(P0, &[BEAR_CUB])
        .build();
    let levitator = on_battlefield(&s, P0, "Oteclan Levitator");
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = attack(&s, P0, &[levitator, cub], P1);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(cub)]));
    assert!(s.has_keyword(cub, Keyword::Flying));
}

/// Spring-Loaded Sawblades deals 5 damage to a tapped creature an opponent
/// controls; Bladewheel Chariot becomes a creature by tapping two other
/// artifacts.
#[test]
fn spring_loaded_sawblades_and_bladewheel_chariot() {
    let s = Scenario::new()
        .hand(P0, &[SPRING_LOADED_SAWBLADES_BLADEWHEEL_CHARIOT])
        .battlefield_tapped(P1, &[HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 2)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SPRING_LOADED_SAWBLADES_BLADEWHEEL_CHARIOT,
        vec![],
        Payment::from_pool(),
    ));
    // Only a tapped creature is a legal target.
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(bears)],
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(giant)]));
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());

    let s = Scenario::new()
        .battlefield_transformed(P0, &[SPRING_LOADED_SAWBLADES_BLADEWHEEL_CHARIOT])
        .battlefield(P0, &[MIND_STONE, ORNITHOPTER])
        .build();
    let chariot = on_battlefield(&s, P0, "Bladewheel Chariot");
    let stone = s.find_on_battlefield(P0, &MIND_STONE).unwrap();
    let thopter = s.find_on_battlefield(P0, &ORNITHOPTER).unwrap();
    assert_eq!(s.power(chariot), None);
    let index = ability_index(&s, chariot, "Tap two other");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            chariot,
            index,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Tap(vec![stone, thopter])],
                ..Payment::default()
            },
        )
        .unwrap(),
    );
    assert_eq!((s.power(chariot), s.toughness(chariot)), (Some(5), Some(5)));
    assert!(s.object(stone).unwrap().tapped && s.object(thopter).unwrap().tapped);
}

/// Unstable Glyphbridge: when cast, each player keeps one creature with
/// power 2 or less of the caster's choosing; every other creature is
/// destroyed.
#[test]
fn unstable_glyphbridge_destroys_all_but_the_chosen() {
    let s = Scenario::new()
        .hand(P0, &[UNSTABLE_GLYPHBRIDGE_SANDSWIRL_WANDERGLYPH])
        .battlefield(P0, &[BEAR_CUB, HILL_GIANT])
        .battlefield(P1, &[SAVANNAH_LIONS, GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 5)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let mut s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &UNSTABLE_GLYPHBRIDGE_SANDSWIRL_WANDERGLYPH,
        vec![],
        Payment::from_pool(),
    )));
    // P0's only candidate is chosen without asking; then P1's.
    if s.pending.is_some() {
        s = choose(&s, P0, vec![bears]);
    }
    assert!(s.object(cub).is_some_and(|o| o.is_on_battlefield()));
    assert!(s.object(bears).is_some_and(|o| o.is_on_battlefield()));
    assert!(s.find_in_graveyard(P0, &HILL_GIANT).is_some());
    assert!(s.find_in_graveyard(P1, &SAVANNAH_LIONS).is_some());
}

/// Sandswirl Wanderglyph: an opponent who casts a spell on their turn
/// can't attack you that turn; one who attacked you can't cast spells.
#[test]
fn sandswirl_wanderglyph_restricts_an_opponents_turn() {
    let quick = || {
        CardDefinition::instant(OracleId::new("test-quick"), "Quick", "{0}")
            .spell(vec![], Effect::gain_life(1))
    };
    let s = Scenario::new()
        .active_player(P1)
        .battlefield_transformed(P0, &[UNSTABLE_GLYPHBRIDGE_SANDSWIRL_WANDERGLYPH])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .card_in_hand(P1, quick())
        .card_in_hand(P1, quick())
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let first = s.player(P1).hand[0];
    // Casting a spell on their turn: they can't attack P0 this turn.
    let cast_one = cast_from(&s, P1, first, vec![], Payment::from_pool()).unwrap();
    assert_eq!(cast_one.stack.len(), 2, "the Wanderglyph triggers");
    let cast_one = resolve_top(&resolve_top(&cast_one));
    let at_combat = advance_until(&cast_one, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    assert!(
        apply(
            &at_combat,
            GameAction::declare_attackers(
                P1,
                vec![AttackDeclaration {
                    attacker: bears,
                    target: AttackTarget::Player(P0),
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
        .is_err()
    );
    // Attacking P0 first: then no spells.
    let at_combat = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let attacked = attack(&at_combat, P1, &[bears], P0);
    assert!(cast_from(&attacked, P1, first, vec![], Payment::from_pool()).is_err());
}

/// Thousand Moons Smithy makes a Gnome Soldier as big as your artifacts and
/// creatures; at your first main phase you may tap five of them to
/// transform it.
#[test]
fn thousand_moons_smithy_makes_soldiers_and_transforms() {
    let s = Scenario::new()
        .hand(P0, &[THOUSAND_MOONS_SMITHY_BARRACKS_OF_THE_THOUSAND])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::White, 4)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &THOUSAND_MOONS_SMITHY_BARRACKS_OF_THE_THOUSAND,
        vec![],
        Payment::from_pool(),
    )));
    let soldier = on_battlefield(&s, P0, "Gnome Soldier Token");
    // The Smithy, the Bear Cub and itself.
    assert_eq!((s.power(soldier), s.toughness(soldier)), (Some(3), Some(3)));

    let s = Scenario::new()
        .step(Step::Upkeep)
        .turn(2)
        .battlefield(P0, &[THOUSAND_MOONS_SMITHY_BARRACKS_OF_THE_THOUSAND])
        .battlefield(P0, &[BEAR_CUB, GRIZZLY_BEARS, ORNITHOPTER, MIND_STONE])
        .unknown_library(P0, 3)
        .build();
    let smithy = s
        .find_on_battlefield(P0, &THOUSAND_MOONS_SMITHY_BARRACKS_OF_THE_THOUSAND)
        .unwrap();
    let s = advance_until(&s, |s| {
        s.turn.step == Step::PrecombatMain && !s.stack.is_empty()
    });
    let s = option(&resolve_top(&s), P0, 1);
    // Five: the Smithy itself and the four others; all of them, so nothing to choose.
    let mut s = s;
    if s.pending.is_some() {
        let all: Vec<ObjectId> = s
            .permanents()
            .filter(|o| o.controller == P0)
            .map(|o| o.id)
            .collect();
        s = choose(&s, P0, all);
    }
    assert!(
        s.find_on_battlefield_named(P0, "Barracks of the Thousand")
            .is_some()
    );
    assert!(s.object(smithy).unwrap().tapped);
}

/// Barracks of the Thousand: an artifact or creature spell cast with its
/// mana makes a Gnome Soldier; one cast with other mana doesn't.
#[test]
fn barracks_of_the_thousand_rewards_its_own_mana() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[THOUSAND_MOONS_SMITHY_BARRACKS_OF_THE_THOUSAND])
        .battlefield(P0, &[PLAINS])
        .hand(P0, &[ORNITHOPTER, SAVANNAH_LIONS])
        .build();
    let barracks = on_battlefield(&s, P0, "Barracks of the Thousand");
    let plains = s.find_on_battlefield(P0, &PLAINS).unwrap();
    let lions = s.find_in_hand(P0, &SAVANNAH_LIONS).unwrap();
    let with_barracks = cast_from(&s, P0, lions, vec![], Payment::tap(&[barracks])).unwrap();
    assert_eq!(with_barracks.stack.len(), 2, "the Barracks triggers");
    let with_barracks = resolve_top(&with_barracks);
    assert!(
        with_barracks
            .find_on_battlefield_named(P0, "Gnome Soldier Token")
            .is_some()
    );
    let with_plains = cast_from(&s, P0, lions, vec![], Payment::tap(&[plains])).unwrap();
    assert_eq!(with_plains.stack.len(), 1);
}

/// Fabrication Foundry exiles artifacts with total mana value X to return
/// an artifact card with mana value X or less.
#[test]
fn fabrication_foundry_returns_an_artifact() {
    let s = Scenario::new()
        .battlefield(P0, &[FABRICATION_FOUNDRY, MIND_STONE, ORNITHOPTER])
        .graveyard(P0, &[PALLADIUM_MYR, SOL_RING])
        .mana(P0, ManaType::White, 3)
        .build();
    let foundry = s.find_on_battlefield(P0, &FABRICATION_FOUNDRY).unwrap();
    let stone = s.find_on_battlefield(P0, &MIND_STONE).unwrap();
    let thopter = s.find_on_battlefield(P0, &ORNITHOPTER).unwrap();
    let ring = s.find_in_graveyard(P0, &SOL_RING).unwrap();
    let myr = s.find_in_graveyard(P0, &PALLADIUM_MYR).unwrap();
    let index = ability_index(&s, foundry, "Exile one or more");
    let go = |exiled: &[ObjectId], target: ObjectId, x: u32| {
        activate_x(
            &s,
            P0,
            foundry,
            index,
            vec![Target::Object(target)],
            Payment {
                additional: exiled.iter().map(|id| AdditionalCost::Exile(*id)).collect(),
                ..Payment::from_pool()
            },
            x,
        )
    };
    // Mind Stone (2) + Ornithopter (0) = 2: Sol Ring (1) comes back, not the Myr (3).
    assert!(go(&[stone, thopter], myr, 2).is_err());
    let s = resolve_top(&go(&[stone, thopter], ring, 2).unwrap());
    assert!(s.find_on_battlefield(P0, &SOL_RING).is_some());
    assert_eq!(s.exile.len(), 2);
}

/// Ojer Taq triples the creature tokens created under your control (not an
/// opponent's); dying, it returns tapped as Temple of Civilization.
#[test]
fn ojer_taq_triples_creature_tokens_and_returns_as_a_temple() {
    let s = Scenario::new()
        .battlefield(P0, &[OJER_TAQ_DEEPEST_FOUNDATION_TEMPLE_OF_CIVILIZATION])
        .hand(P0, &[RAISE_THE_ALARM])
        .hand(P1, &[RAISE_THE_ALARM])
        .mana(P0, ManaType::White, 2)
        .mana(P1, ManaType::White, 2)
        .build();
    let taq = s
        .find_on_battlefield(P0, &OJER_TAQ_DEEPEST_FOUNDATION_TEMPLE_OF_CIVILIZATION)
        .unwrap();
    assert!(s.has_keyword(taq, Keyword::Vigilance));
    let soldiers = |s: &GameState, p: PlayerId| {
        s.permanents()
            .filter(|o| o.controller == p && o.card.name == "Soldier Token")
            .count()
    };
    let mine = resolve_top(&cast(
        &s,
        P0,
        &RAISE_THE_ALARM,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(soldiers(&mine, P0), 6);
    // The opponent casts it once P0 passes priority.
    let theirs = act(&s, GameAction::pass(P0));
    let theirs = resolve_top(&cast(
        &theirs,
        P1,
        &RAISE_THE_ALARM,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(soldiers(&theirs, P1), 2);

    let s = Scenario::new()
        .battlefield(P0, &[OJER_TAQ_DEEPEST_FOUNDATION_TEMPLE_OF_CIVILIZATION])
        .hand(P0, &[MURDER])
        .mana(P0, ManaType::Black, 3)
        .build();
    let taq = s
        .find_on_battlefield(P0, &OJER_TAQ_DEEPEST_FOUNDATION_TEMPLE_OF_CIVILIZATION)
        .unwrap();
    let s = cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(taq)],
        Payment::from_pool(),
    );
    let s = resolve_top(&resolve_top(&s));
    let temple = s
        .find_on_battlefield(P0, &OJER_TAQ_DEEPEST_FOUNDATION_TEMPLE_OF_CIVILIZATION)
        .unwrap();
    assert_eq!(face_name(&s, temple), "Temple of Civilization");
    assert!(s.object(temple).unwrap().tapped);
}

/// Temple of Civilization transforms only if you attacked with three or
/// more creatures this turn.
#[test]
fn temple_of_civilization_needs_three_attackers() {
    let position = |attackers: usize| {
        let s = Scenario::new()
            .battlefield_transformed(P0, &[OJER_TAQ_DEEPEST_FOUNDATION_TEMPLE_OF_CIVILIZATION])
            .battlefield(P0, &vec![GRIZZLY_BEARS; attackers])
            .battlefield(P0, &[PLAINS, PLAINS, PLAINS])
            .step(Step::DeclareAttackers)
            .build();
        let bears: Vec<ObjectId> = s
            .permanents()
            .filter(|o| o.card.name == "Grizzly Bears")
            .map(|o| o.id)
            .collect();
        let s = attack(&s, P0, &bears, P1);
        advance_until(&s, |s| s.turn.step == Step::PostcombatMain)
    };
    let s = position(2);
    let temple = s
        .find_on_battlefield(P0, &OJER_TAQ_DEEPEST_FOUNDATION_TEMPLE_OF_CIVILIZATION)
        .unwrap();
    let plains: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.name == "Plains")
        .map(|o| o.id)
        .collect();
    let index = ability_index(&s, temple, "Transform this land");
    assert!(activate(&s, P0, temple, index, vec![], Payment::tap(&plains)).is_err());
    let s = position(3);
    let temple = s
        .find_on_battlefield(P0, &OJER_TAQ_DEEPEST_FOUNDATION_TEMPLE_OF_CIVILIZATION)
        .unwrap();
    let plains: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.name == "Plains")
        .map(|o| o.id)
        .collect();
    let s = resolve_top(&activate(&s, P0, temple, index, vec![], Payment::tap(&plains)).unwrap());
    assert_eq!(face_name(&s, temple), "Ojer Taq, Deepest Foundation");
}

/// Ruin-Lurker Bat: "At the beginning of your end step, if you descended
/// this turn, scry 1."
#[test]
fn ruin_lurker_bat_scries_if_you_descended() {
    let quiet = Scenario::new()
        .battlefield(P0, &[RUIN_LURKER_BAT])
        .library(P0, &[PLAINS, PLAINS])
        .build();
    let bat = quiet.find_on_battlefield(P0, &RUIN_LURKER_BAT).unwrap();
    assert!(quiet.has_keyword(bat, Keyword::Flying));
    assert!(quiet.has_keyword(bat, Keyword::Lifelink));
    let quiet = through_end_step(&quiet);
    assert!(quiet.pending.is_none(), "no descent, no scry");

    let s = Scenario::new()
        .battlefield(P0, &[RUIN_LURKER_BAT])
        .library(P0, &[PLAINS, PLAINS])
        .graveyard_this_turn(P0, &[PLAINS])
        .build();
    let s = through_end_step(&s);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ));
    let _ = keep_all(&s);
}

/// Abuelo's Awakening returns an artifact (or non-Aura enchantment) card
/// with X more counters, as a 1/1 Spirit creature with flying; an Aura or
/// a creature card isn't a legal target.
#[test]
fn abuelos_awakening_returns_a_nonaura_permanent_as_a_spirit() {
    let s = Scenario::new()
        .hand(P0, &[ABUELOS_AWAKENING])
        .graveyard(P0, &[MIND_STONE, PACIFISM, GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 6)
        .build();
    for bad in [PACIFISM, GRIZZLY_BEARS] {
        let id = s.find_in_graveyard(P0, &bad).unwrap();
        assert!(
            try_cast(
                &s,
                P0,
                &ABUELOS_AWAKENING,
                vec![Target::Object(id)],
                Payment::from_pool()
            )
            .is_err()
        );
    }
    let stone = s.find_in_graveyard(P0, &MIND_STONE).unwrap();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &ABUELOS_AWAKENING,
        vec![Target::Object(stone)],
        2,
        Payment::from_pool(),
    ));
    let stone = s.find_on_battlefield(P0, &MIND_STONE).unwrap();
    assert!(s.is_creature(stone));
    assert_eq!((s.power(stone), s.toughness(stone)), (Some(3), Some(3)));
    assert!(s.has_keyword(stone, Keyword::Flying));
}

/// Acrobatic Leap: +1/+3, flying, and untaps the creature.
#[test]
fn acrobatic_leap_pumps_and_untaps() {
    let s = Scenario::new()
        .hand(P0, &[ACROBATIC_LEAP])
        .battlefield_tapped(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ACROBATIC_LEAP,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(3), Some(5)));
    assert!(s.has_keyword(bears, Keyword::Flying));
    assert!(!s.object(bears).unwrap().tapped);
}

/// Adaptive Gemguard: tapping two untapped artifacts and/or creatures
/// (itself too) puts a +1/+1 counter on it; one isn't enough.
#[test]
fn adaptive_gemguard_taps_two_for_a_counter() {
    let s = Scenario::new()
        .battlefield(P0, &[ADAPTIVE_GEMGUARD, BEAR_CUB, MIND_STONE])
        .build();
    let gem = s.find_on_battlefield(P0, &ADAPTIVE_GEMGUARD).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let stone = s.find_on_battlefield(P0, &MIND_STONE).unwrap();
    let index = ability_index(&s, gem, "Tap two untapped");
    let tap = |ids: &[ObjectId]| {
        activate(
            &s,
            P0,
            gem,
            index,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Tap(ids.to_vec())],
                ..Payment::from_pool()
            },
        )
    };
    assert!(tap(&[cub]).is_err(), "two are required");
    let after = resolve_top(&tap(&[cub, stone]).unwrap());
    assert_eq!((after.power(gem), after.toughness(gem)), (Some(4), Some(4)));
    // Itself may be one of the two.
    let after = resolve_top(&tap(&[gem, cub]).unwrap());
    assert_eq!((after.power(gem), after.toughness(gem)), (Some(4), Some(4)));
}

/// Attentive Sunscribe scries 1 whenever it becomes tapped (attacking here).
#[test]
fn attentive_sunscribe_scries_when_tapped() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ATTENTIVE_SUNSCRIBE])
        .unknown_library(P0, 3)
        .build();
    let scribe = s.find_on_battlefield(P0, &ATTENTIVE_SUNSCRIBE).unwrap();
    let s = attack(&s, P0, &[scribe], P1);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ));
}

/// Bat Colony: a Bat for each mana from a Cave spent to cast it, and a
/// counter whenever a Cave enters.
#[test]
fn bat_colony_counts_mana_from_caves() {
    let s = Scenario::new()
        .hand(P0, &[BAT_COLONY])
        .battlefield(P0, &[SECRET_TUNNEL, PLAINS, PLAINS])
        .build();
    let tunnel = s.find_on_battlefield(P0, &SECRET_TUNNEL).unwrap();
    let plains: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.oracle_id.as_ref() == Some(&PLAINS))
        .map(|o| o.id)
        .collect();
    let bats = |s: &GameState| {
        s.permanents()
            .filter(|o| o.card.name == "Bat Token" && o.controller == P0)
            .count()
    };
    let with_cave = resolve_top(&cast(
        &s,
        P0,
        &BAT_COLONY,
        vec![],
        Payment {
            // The tunnel's mana ability is its second (after "can't be blocked").
            mana_sources: vec![
                ManaSource::new(tunnel, 1, None),
                ManaSource::new(plains[0], 0, None),
                ManaSource::new(plains[1], 0, None),
            ],
            ..Payment::default()
        },
    ));
    let with_cave = resolve_top(&with_cave);
    assert_eq!(bats(&with_cave), 1);

    let s = Scenario::new()
        .battlefield(P0, &[BAT_COLONY, BEAR_CUB])
        .hand(P0, &[SECRET_TUNNEL])
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = play_land(&s, P0, &SECRET_TUNNEL);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(cub)]));
    assert_eq!((s.power(cub), s.toughness(cub)), (Some(3), Some(3)));
}

/// Cosmium Blast: 4 damage to an attacking or blocking creature only.
#[test]
fn cosmium_blast_hits_creatures_in_combat() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .hand(P0, &[COSMIUM_BLAST])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::White, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &COSMIUM_BLAST,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = attack(&s, P0, &[bears], P1);
    assert!(
        try_cast(
            &s,
            P0,
            &COSMIUM_BLAST,
            vec![Target::Object(cub)],
            Payment::from_pool()
        )
        .is_err(),
        "not attacking or blocking"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &COSMIUM_BLAST,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

/// Dauntless Dismantler: opponents' artifacts enter tapped (yours don't);
/// {X}{X}{W}, sacrifice: destroys each artifact with mana value X.
#[test]
fn dauntless_dismantler_taps_their_artifacts_and_destroys_by_value() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[DAUNTLESS_DISMANTLER])
        .hand(P1, &[MIND_STONE])
        .mana(P1, ManaType::Colorless, 2)
        .build();
    let s = resolve_top(&cast(&s, P1, &MIND_STONE, vec![], Payment::from_pool()));
    let stone = s.find_on_battlefield(P1, &MIND_STONE).unwrap();
    assert!(s.object(stone).unwrap().tapped);

    let s = Scenario::new()
        .battlefield(
            P0,
            &[DAUNTLESS_DISMANTLER, SOL_RING, MIND_STONE, ORNITHOPTER],
        )
        .battlefield(P1, &[SOL_RING])
        .mana(P0, ManaType::White, 3)
        .build();
    let dismantler = s.find_on_battlefield(P0, &DAUNTLESS_DISMANTLER).unwrap();
    let index = ability_index(&s, dismantler, "Destroy each artifact");
    let s = resolve_top(
        &activate_x(&s, P0, dismantler, index, vec![], Payment::from_pool(), 1).unwrap(),
    );
    assert!(s.find_in_graveyard(P0, &SOL_RING).is_some());
    assert!(s.find_in_graveyard(P1, &SOL_RING).is_some());
    assert!(s.find_in_graveyard(P0, &DAUNTLESS_DISMANTLER).is_some());
    assert!(s.find_on_battlefield(P0, &MIND_STONE).is_some());
    assert!(s.find_on_battlefield(P0, &ORNITHOPTER).is_some());
}

/// Deconstruction Hammer: equipped creature gets +1/+1 and can pay {3},
/// {T}, sacrifice the Hammer to destroy an artifact or enchantment.
#[test]
fn deconstruction_hammer_equips_and_destroys() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[MIND_STONE, GRIZZLY_BEARS])
        .battlefield(P0, &[DECONSTRUCTION_HAMMER])
        .mana(P0, ManaType::White, 4)
        .build();
    let hammer = s.find_on_battlefield(P0, &DECONSTRUCTION_HAMMER).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let stone = s.find_on_battlefield(P1, &MIND_STONE).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let equip = ability_index(&s, hammer, "Equip");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            hammer,
            equip,
            vec![Target::Object(cub)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!((s.power(cub), s.toughness(cub)), (Some(3), Some(3)));
    let granted = s
        .abilities_of(cub)
        .iter()
        .position(|a| matches!(a, Ability::Activated(_)))
        .unwrap();
    assert!(
        activate(
            &s,
            P0,
            cub,
            granted,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err(),
        "a creature isn't an artifact or enchantment"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            cub,
            granted,
            vec![Target::Object(stone)],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(hammer)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P1, &MIND_STONE).is_some());
    assert!(s.find_in_graveyard(P0, &DECONSTRUCTION_HAMMER).is_some());
}

/// Dusk Rose Reliquary: sacrificed as an additional cost, it exiles an
/// opponent's artifact or creature until it leaves.
#[test]
fn dusk_rose_reliquary_exiles_until_it_leaves() {
    let s = Scenario::new()
        .hand(P0, &[DUSK_ROSE_RELIQUARY])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 1)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(&s, P0, &DUSK_ROSE_RELIQUARY, vec![], Payment::from_pool()).is_err(),
        "a sacrifice is required"
    );
    let s = cast(
        &s,
        P0,
        &DUSK_ROSE_RELIQUARY,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Sacrifice(cub)],
            ..Payment::from_pool()
        },
    );
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    let s = resolve_top(&s);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P0, &DUSK_ROSE_RELIQUARY).is_some());
}

/// Envoy of Okinec Ahau: {4}{W} makes a Gnome.
#[test]
fn envoy_of_okinec_ahau_makes_gnomes() {
    let s = Scenario::new()
        .battlefield(P0, &[ENVOY_OF_OKINEC_AHAU])
        .mana(P0, ManaType::White, 5)
        .build();
    let envoy = s.find_on_battlefield(P0, &ENVOY_OF_OKINEC_AHAU).unwrap();
    let index = ability_index(&s, envoy, "Create a 1/1");
    let s = resolve_top(&activate(&s, P0, envoy, index, vec![], Payment::from_pool()).unwrap());
    let gnome = on_battlefield(&s, P0, "Gnome Token");
    assert_eq!((s.power(gnome), s.toughness(gnome)), (Some(1), Some(1)));
}

/// Family Reunion: +1/+1 for your creatures, or hexproof for them.
#[test]
fn family_reunion_pumps_or_protects_the_team() {
    let s = Scenario::new()
        .hand(P0, &[FAMILY_REUNION])
        .battlefield(P0, &[BEAR_CUB, GRIZZLY_BEARS])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::White, 2)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let pumped = resolve_top(&cast_mode(
        &s,
        P0,
        &FAMILY_REUNION,
        vec![],
        Payment::from_pool(),
        Some(0),
    ));
    assert_eq!(
        (pumped.power(cub), pumped.toughness(cub)),
        (Some(3), Some(3))
    );
    assert_eq!(pumped.power(lions), Some(2));
    let guarded = resolve_top(&cast_mode(
        &s,
        P0,
        &FAMILY_REUNION,
        vec![],
        Payment::from_pool(),
        Some(1),
    ));
    assert!(guarded.has_keyword(cub, Keyword::Hexproof));
    assert!(!guarded.has_keyword(lions, Keyword::Hexproof));
}

/// Glorifier of Suffering: sacrificing another creature or artifact puts a
/// +1/+1 counter on each of up to two target creatures.
#[test]
fn glorifier_of_suffering_sacrifices_for_counters() {
    let s = Scenario::new()
        .hand(P0, &[GLORIFIER_OF_SUFFERING])
        .battlefield(P0, &[MIND_STONE, BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 3)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let stone = s.find_on_battlefield(P0, &MIND_STONE).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &GLORIFIER_OF_SUFFERING,
        vec![],
        Payment::from_pool(),
    )));
    let s = choose(&s, P0, vec![stone]);
    let s = choose_targets(&s, P0, vec![Target::Object(cub), Target::Object(bears)]);
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &MIND_STONE).is_some());
    assert_eq!((s.power(cub), s.toughness(cub)), (Some(3), Some(3)));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(3), Some(3)));

    // Declining the sacrifice does nothing.
    let s = Scenario::new()
        .hand(P0, &[GLORIFIER_OF_SUFFERING])
        .battlefield(P0, &[MIND_STONE, BEAR_CUB])
        .mana(P0, ManaType::White, 3)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &GLORIFIER_OF_SUFFERING,
        vec![],
        Payment::from_pool(),
    )));
    let s = choose(&s, P0, vec![]);
    assert!(s.pending.is_none() && s.stack.is_empty());
    assert!(s.find_on_battlefield(P0, &MIND_STONE).is_some());
}

/// Guardian of the Great Door: tap four untapped artifacts, creatures
/// and/or lands as an additional cost.
#[test]
fn guardian_of_the_great_door_taps_four() {
    let s = Scenario::new()
        .hand(P0, &[GUARDIAN_OF_THE_GREAT_DOOR])
        .battlefield(P0, &[PLAINS, PLAINS, BEAR_CUB, MIND_STONE])
        .mana(P0, ManaType::White, 2)
        .build();
    let ids: Vec<ObjectId> = s.permanents_controlled_by(P0);
    assert_eq!(ids.len(), 4);
    let go = |tapped: &[ObjectId]| {
        try_cast(
            &s,
            P0,
            &GUARDIAN_OF_THE_GREAT_DOOR,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Tap(tapped.to_vec())],
                ..Payment::from_pool()
            },
        )
    };
    assert!(go(&ids[..3]).is_err(), "four are required");
    let s = resolve_top(&go(&ids).unwrap());
    let guardian = s
        .find_on_battlefield(P0, &GUARDIAN_OF_THE_GREAT_DOOR)
        .unwrap();
    assert!(s.has_keyword(guardian, Keyword::Flying));
    assert!(ids.iter().all(|id| s.object(*id).unwrap().tapped));
}

/// Helping Hand: a creature card with mana value 3 or less returns tapped.
#[test]
fn helping_hand_returns_a_cheap_creature_tapped() {
    let s = Scenario::new()
        .hand(P0, &[HELPING_HAND])
        .graveyard(P0, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .mana(P0, ManaType::White, 1)
        .build();
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &HELPING_HAND,
            vec![Target::Object(angel)],
            Payment::from_pool()
        )
        .is_err()
    );
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &HELPING_HAND,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(s.object(bears).unwrap().tapped);
}

/// Ironpaw Aspirant puts a +1/+1 counter on any target creature.
#[test]
fn ironpaw_aspirant_puts_a_counter_on_any_creature() {
    let s = Scenario::new()
        .hand(P0, &[IRONPAW_ASPIRANT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 2)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &IRONPAW_ASPIRANT,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(3), Some(3)));
}

/// Kinjalli's Dawnrunner: double strike; its explore puts a land in hand
/// or, for a nonland card, a +1/+1 counter.
#[test]
fn kinjallis_dawnrunner_explores_when_it_enters() {
    let setup = |top: OracleId| {
        Scenario::new()
            .hand(P0, &[KINJALLIS_DAWNRUNNER])
            .library(P0, &[top])
            .mana(P0, ManaType::White, 3)
            .build()
    };
    let s = setup(FOREST);
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &KINJALLIS_DAWNRUNNER,
        vec![],
        Payment::from_pool(),
    )));
    let runner = s.find_on_battlefield(P0, &KINJALLIS_DAWNRUNNER).unwrap();
    assert!(s.has_keyword(runner, Keyword::DoubleStrike));
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert_eq!(s.power(runner), Some(1));

    let s = setup(GRIZZLY_BEARS);
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &KINJALLIS_DAWNRUNNER,
        vec![],
        Payment::from_pool(),
    )));
    let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
    let s = choose(&s, P0, vec![bears]);
    let runner = s.find_on_battlefield(P0, &KINJALLIS_DAWNRUNNER).unwrap();
    assert_eq!(s.power(runner), Some(2));
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

/// Kutzil's Flanker: flash; counters for each creature that left under
/// your control this turn, or 2 life and scry 2, or exile a graveyard.
#[test]
fn kutzils_flanker_modes() {
    let setup = || {
        Scenario::new()
            .hand(P0, &[KUTZILS_FLANKER, SHOCK])
            .battlefield(P0, &[BEAR_CUB, GRIZZLY_BEARS])
            .graveyard(P1, &[SHOCK])
            .unknown_library(P0, 5)
            .mana(P0, ManaType::White, 3)
            .mana(P0, ManaType::Red, 1)
            .build()
    };
    let enter =
        |s: &GameState| resolve_top(&cast(s, P0, &KUTZILS_FLANKER, vec![], Payment::from_pool()));
    // Mode 1: one creature left (it died), so one counter.
    let s = setup();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    let s = enter(&s);
    let s = option(&s, P0, 0);
    let s = resolve_top(&s);
    let flanker = s.find_on_battlefield(P0, &KUTZILS_FLANKER).unwrap();
    assert_eq!((s.power(flanker), s.toughness(flanker)), (Some(4), Some(2)));

    // Mode 2: 2 life and scry 2.
    let s = setup();
    let s = enter(&s);
    let s = option(&s, P0, 1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 22);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ));

    // Mode 3: exile target player's graveyard.
    let s = setup();
    let s = enter(&s);
    let s = option(&s, P0, 2);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert!(s.find_in_graveyard(P1, &SHOCK).is_none());
    assert_eq!(s.exile.len(), 1);
}

/// Malamet War Scribe: your creatures get +2/+1 until end of turn.
#[test]
fn malamet_war_scribe_pumps_your_team() {
    let s = Scenario::new()
        .hand(P0, &[MALAMET_WAR_SCRIBE])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::White, 5)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &MALAMET_WAR_SCRIBE,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!((s.power(cub), s.toughness(cub)), (Some(4), Some(3)));
    let scribe = s.find_on_battlefield(P0, &MALAMET_WAR_SCRIBE).unwrap();
    assert_eq!((s.power(scribe), s.toughness(scribe)), (Some(6), Some(4)));
    assert_eq!(s.power(lions), Some(2));
}

/// Might of the Ancestors: at the beginning of combat on your turn only.
#[test]
fn might_of_the_ancestors_pumps_at_your_combat() {
    let s = Scenario::new()
        .battlefield(P0, &[MIGHT_OF_THE_ANCESTORS, BEAR_CUB])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(cub)]));
    assert_eq!((s.power(cub), s.toughness(cub)), (Some(4), Some(2)));
    assert!(s.has_keyword(cub, Keyword::Vigilance));

    let theirs = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[MIGHT_OF_THE_ANCESTORS, BEAR_CUB])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let theirs = advance_until(&theirs, |s| s.turn.step == Step::BeginningOfCombat);
    assert!(theirs.stack.is_empty());
}

/// Miner's Guidewing: flying, vigilance; when it dies, a creature you
/// control explores.
#[test]
fn miners_guidewing_explores_when_it_dies() {
    let s = Scenario::new()
        .hand(P0, &[SHOCK])
        .battlefield(P0, &[MINERS_GUIDEWING, BEAR_CUB])
        .library(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 1)
        .build();
    let wing = s.find_on_battlefield(P0, &MINERS_GUIDEWING).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(s.has_keyword(wing, Keyword::Flying) && s.has_keyword(wing, Keyword::Vigilance));
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(wing)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(cub)]));
    let s = choose(&s, P0, vec![]);
    assert_eq!((s.power(cub), s.toughness(cub)), (Some(3), Some(3)));
}

/// Oltec Archaeologists: return an artifact card, or scry 3.
#[test]
fn oltec_archaeologists_modes() {
    let setup = || {
        Scenario::new()
            .hand(P0, &[OLTEC_ARCHAEOLOGISTS])
            .graveyard(P0, &[MIND_STONE, GRIZZLY_BEARS])
            .unknown_library(P0, 5)
            .mana(P0, ManaType::White, 5)
            .build()
    };
    let enter = |s: &GameState| {
        resolve_top(&cast(
            s,
            P0,
            &OLTEC_ARCHAEOLOGISTS,
            vec![],
            Payment::from_pool(),
        ))
    };
    let s = setup();
    let stone = s.find_in_graveyard(P0, &MIND_STONE).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = option(&enter(&s), P0, 0);
    let s = choose_targets(&s, P0, vec![Target::Object(stone)]);
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &MIND_STONE).is_some());
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    let _ = bears;

    let s = option(&enter(&setup()), P0, 1);
    let s = resolve_top(&s);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ));
}

/// Oltec Cloud Guard: a flier that makes a Gnome.
#[test]
fn oltec_cloud_guard_makes_a_gnome() {
    let s = Scenario::new()
        .hand(P0, &[OLTEC_CLOUD_GUARD])
        .mana(P0, ManaType::White, 4)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &OLTEC_CLOUD_GUARD,
        vec![],
        Payment::from_pool(),
    )));
    let guard = s.find_on_battlefield(P0, &OLTEC_CLOUD_GUARD).unwrap();
    assert!(s.has_keyword(guard, Keyword::Flying));
    on_battlefield(&s, P0, "Gnome Token");
}

/// Petrify: an artifact or creature can't attack or block and its
/// activated abilities (mana abilities too) can't be activated.
#[test]
fn petrify_stops_attacks_blocks_and_abilities() {
    let s = Scenario::new()
        .hand(P0, &[PETRIFY])
        .battlefield(P1, &[MIND_STONE, GRIZZLY_BEARS, PLAINS])
        .mana(P0, ManaType::White, 2)
        .build();
    let stone = s.find_on_battlefield(P1, &MIND_STONE).unwrap();
    let plains = s.find_on_battlefield(P1, &PLAINS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &PETRIFY,
            vec![Target::Object(plains)],
            Payment::from_pool()
        )
        .is_err(),
        "a land is neither an artifact nor a creature"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &PETRIFY,
        vec![Target::Object(stone)],
        Payment::from_pool(),
    ));
    let mana = s
        .abilities_of(stone)
        .iter()
        .position(|a| matches!(a, Ability::Activated(_)))
        .unwrap();
    assert!(
        activate(
            &Scenario::new().active_player(P1).add_to(&s),
            P1,
            stone,
            mana,
            vec![],
            Payment::from_pool()
        )
        .is_err()
    );

    // On a creature: can't attack.
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
        .attached(P0, &PETRIFY, P0, &GRIZZLY_BEARS)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let attack_with = |id| {
        apply(
            &s,
            GameAction::declare_attackers(
                P0,
                vec![AttackDeclaration {
                    attacker: id,
                    target: AttackTarget::Player(P1),
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(attack_with(bears).is_err());
    assert!(attack_with(lions).is_ok());

    // And can't block.
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .active_player(P1)
        .battlefield(P1, &[SAVANNAH_LIONS])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &PETRIFY, P0, &GRIZZLY_BEARS)
        .build();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = attack(&s, P1, &[lions], P0);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(
        apply(
            &s,
            GameAction::declare_blockers(
                P0,
                vec![BlockDeclaration {
                    blocker: bears,
                    attacker: lions
                }]
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

/// Quicksand Whirlpool costs {3} less if it targets a tapped creature.
#[test]
fn quicksand_whirlpool_is_cheaper_against_a_tapped_creature() {
    let s = Scenario::new()
        .hand(P0, &[QUICKSAND_WHIRLPOOL])
        .battlefield_tapped(P1, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::White, 3)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &QUICKSAND_WHIRLPOOL,
            vec![Target::Object(lions)],
            Payment::from_pool()
        )
        .is_err(),
        "an untapped creature costs the full six"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &QUICKSAND_WHIRLPOOL,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(s.exile.len(), 1);
}

/// Sanguine Evangelist: battle cry, and a Bat when it enters or dies.
#[test]
fn sanguine_evangelist_battle_cry_and_bats() {
    let s = Scenario::new()
        .hand(P0, &[SANGUINE_EVANGELIST, SHOCK])
        .mana(P0, ManaType::White, 3)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &SANGUINE_EVANGELIST,
        vec![],
        Payment::from_pool(),
    )));
    let evangelist = s.find_on_battlefield(P0, &SANGUINE_EVANGELIST).unwrap();
    let bats = |s: &GameState| {
        s.permanents()
            .filter(|o| o.card.name == "Bat Token" && o.controller == P0)
            .count()
    };
    assert_eq!(bats(&s), 1);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(evangelist)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(bats(&s), 2);

    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SANGUINE_EVANGELIST, BEAR_CUB])
        .build();
    let evangelist = s.find_on_battlefield(P0, &SANGUINE_EVANGELIST).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&attack(&s, P0, &[evangelist, cub], P1));
    assert_eq!(s.power(cub), Some(3));
    assert_eq!(s.power(evangelist), Some(2), "only the others");
}

/// Soaring Sandwing: gains 3 life on entering; plainscycling {2}.
#[test]
fn soaring_sandwing_gains_life_and_cycles_for_a_plains() {
    let s = Scenario::new()
        .hand(P0, &[SOARING_SANDWING])
        .mana(P0, ManaType::White, 6)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &SOARING_SANDWING,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(s.player(P0).life, 23);

    let s = Scenario::new()
        .hand(P0, &[SOARING_SANDWING])
        .library(P0, &[GRIZZLY_BEARS, PLAINS])
        .mana(P0, ManaType::White, 2)
        .build();
    let card = s.find_in_hand(P0, &SOARING_SANDWING).unwrap();
    let index = ability_index(&s, card, "cycling");
    let s = resolve_top(&activate(&s, P0, card, index, vec![], Payment::from_pool()).unwrap());
    let plains = find_in_library(&s, P0, &PLAINS).unwrap();
    let s = choose(&s, P0, vec![plains]);
    assert!(s.find_in_hand(P0, &PLAINS).is_some());
    assert!(s.find_in_graveyard(P0, &SOARING_SANDWING).is_some());
}

/// Thousand Moons Crackshot: pay {2}{W} when it attacks to tap a creature.
#[test]
fn thousand_moons_crackshot_taps_when_paid() {
    let setup = || {
        Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[THOUSAND_MOONS_CRACKSHOT])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .mana(P0, ManaType::White, 3)
            .build()
    };
    let s = setup();
    let crackshot = s
        .find_on_battlefield(P0, &THOUSAND_MOONS_CRACKSHOT)
        .unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&attack(&s, P0, &[crackshot], P1));
    let s = pay(&s, P0, Some(Payment::from_pool()));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert!(s.object(bears).unwrap().tapped);

    let s = setup();
    let crackshot = s
        .find_on_battlefield(P0, &THOUSAND_MOONS_CRACKSHOT)
        .unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&attack(&s, P0, &[crackshot], P1));
    let s = pay(&s, P0, None);
    assert!(s.stack.is_empty());
    assert!(!s.object(bears).unwrap().tapped);
}

/// Thousand Moons Infantry untaps during each other player's untap step.
#[test]
fn thousand_moons_infantry_untaps_on_their_turn() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[THOUSAND_MOONS_INFANTRY, GRIZZLY_BEARS])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let infantry = s.find_on_battlefield(P0, &THOUSAND_MOONS_INFANTRY).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::Upkeep
    });
    assert!(!s.object(infantry).unwrap().tapped);
    assert!(s.object(bears).unwrap().tapped);
}

/// Tinker's Tote: two Gnomes; {W}, sacrifice: gain 3 life.
#[test]
fn tinkers_tote_makes_gnomes_and_gains_life() {
    let s = Scenario::new()
        .hand(P0, &[TINKERS_TOTE])
        .mana(P0, ManaType::White, 3)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &TINKERS_TOTE,
        vec![],
        Payment::from_pool(),
    )));
    let gnomes = s
        .permanents()
        .filter(|o| o.card.name == "Gnome Token" && o.controller == P0)
        .count();
    assert_eq!(gnomes, 2);

    let s = Scenario::new()
        .battlefield(P0, &[TINKERS_TOTE])
        .mana(P0, ManaType::White, 1)
        .build();
    let tote = s.find_on_battlefield(P0, &TINKERS_TOTE).unwrap();
    let index = ability_index(&s, tote, "gain 3 life");
    let s = resolve_top(&activate(&s, P0, tote, index, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).life, 23);
    assert!(s.find_in_graveyard(P0, &TINKERS_TOTE).is_some());
}

/// Vanguard of the Rose: sacrifice another creature or artifact for
/// indestructible and tap it; it can't sacrifice itself.
#[test]
fn vanguard_of_the_rose_sacrifices_another() {
    let s = Scenario::new()
        .battlefield(P0, &[VANGUARD_OF_THE_ROSE, BEAR_CUB])
        .mana(P0, ManaType::White, 1)
        .build();
    let vanguard = s.find_on_battlefield(P0, &VANGUARD_OF_THE_ROSE).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let index = ability_index(&s, vanguard, "indestructible");
    let go = |sacrificed: ObjectId| {
        activate(
            &s,
            P0,
            vanguard,
            index,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(sacrificed)],
                ..Payment::from_pool()
            },
        )
    };
    assert!(go(vanguard).is_err(), "another creature or artifact");
    let s = resolve_top(&go(cub).unwrap());
    assert!(s.has_keyword(vanguard, Keyword::Indestructible));
    assert!(s.object(vanguard).unwrap().tapped);
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
}

/// Warden of the Inner Sky: tap three for a counter and a scry; with three
/// counters it flies and has vigilance.
#[test]
fn warden_of_the_inner_sky_grows_and_flies() {
    let s = Scenario::new()
        .battlefield(P0, &[WARDEN_OF_THE_INNER_SKY, BEAR_CUB, MIND_STONE])
        .unknown_library(P0, 3)
        .build();
    let warden = s.find_on_battlefield(P0, &WARDEN_OF_THE_INNER_SKY).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let stone = s.find_on_battlefield(P0, &MIND_STONE).unwrap();
    assert!(!s.has_keyword(warden, Keyword::Flying));
    let index = ability_index(&s, warden, "Tap three");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            warden,
            index,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Tap(vec![warden, cub, stone])],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert_eq!(s.power(warden), Some(2));
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ));

    let s = Scenario::new()
        .battlefield(P0, &[WARDEN_OF_THE_INNER_SKY])
        .counters(P0, &WARDEN_OF_THE_INNER_SKY, CounterKind::PlusOnePlusOne, 3)
        .build();
    let warden = s.find_on_battlefield(P0, &WARDEN_OF_THE_INNER_SKY).unwrap();
    assert!(s.has_keyword(warden, Keyword::Flying) && s.has_keyword(warden, Keyword::Vigilance));
}

/// Temple of Civilization counts the creatures you attacked with over the
/// whole turn, each once: the same two again in a second combat aren't
/// three, a third one is.
#[test]
fn temple_of_civilization_counts_each_attacker_once() {
    let again = CardDefinition::sorcery(OracleId::new("test-again"), "Again", "{0}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Untap(Objects::Matching(ObjectFilter::creature().you_control())),
            Effect::additional_combat_and_main_phase(),
        ]),
    );
    let god = OJER_TAQ_DEEPEST_FOUNDATION_TEMPLE_OF_CIVILIZATION;
    for (second, transforms) in [(vec![0, 1], false), (vec![2], true)] {
        let attackers = [GIANT_SPIDER, BEAR_CUB, HILL_GIANT];
        let s = Scenario::new()
            .battlefield(P0, &attackers)
            .battlefield_transformed(P0, std::slice::from_ref(&god))
            .card_in_hand(P0, again.clone())
            .build();
        let temple = s.find_on_battlefield(P0, &god).unwrap();
        let ids = attackers.map(|c| s.find_on_battlefield(P0, &c).unwrap());
        let main = |s: &GameState| advance_until(s, |s| s.turn.step == Step::PostcombatMain);
        let s = main(&attack(&to_declare_attackers(&s), P0, &ids[..2], P1));
        let card = s.find_in_hand_named(P0, "Again").unwrap();
        let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
        let second: Vec<ObjectId> = second.iter().map(|i| ids[*i]).collect();
        let s = main(&attack(&to_declare_attackers(&s), P0, &second, P1));
        let s = Scenario::new().mana(P0, ManaType::White, 3).add_to(&s);
        let used = apply(
            &s,
            GameAction::activate(P0, temple, 1)
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        );
        assert_eq!(used.is_ok(), transforms);
    }
}
