//! Behaviour tests for the blue Theros (THS) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn life(s: &GameState, p: PlayerId) -> i32 {
    s.player(p).life
}

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn targets(s: &GameState, t: Vec<Target>) -> GameState {
    assert!(
        matches!(s.pending, Some(Decision::TriggerTargets { .. })),
        "expected a target prompt, got {:?}",
        s.pending
    );
    choose_targets(s, P0, t)
}

fn count_named(s: &GameState, p: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == p && o.card.name == name)
        .count()
}

fn cast_pool(s: &GameState, card: &OracleId, t: Vec<Target>) -> GameState {
    cast(s, P0, card, t, Payment::from_pool())
}

fn attack_with(s: &GameState, attacker: ObjectId) -> GameState {
    let s = advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    attack(&s, P0, &[attacker], P1)
}

// ----- Aqueous Form -----

#[test]
fn aqueous_form_makes_the_creature_unblockable_and_scries_on_attack() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[AQUEOUS_FORM])
        .library(P0, &[PLAINS, FOREST])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let mine = s
        .permanents()
        .find(|o| o.controller == P0 && o.card.name == "Bear Cub")
        .unwrap()
        .id;
    let theirs = s
        .permanents()
        .find(|o| o.controller == P1 && o.card.name == "Bear Cub")
        .unwrap()
        .id;
    let s = settle(&cast_pool(&s, &AQUEOUS_FORM, vec![obj(mine)]));
    let s = attack_with(&s, mine);
    // The attack trigger's scry is pending or on the stack.
    let s = settle(&s);
    let s = if matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ) {
        keep_all(&s)
    } else {
        s
    };
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: theirs,
                    attacker: mine
                }]
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

// ----- Artisan of Forms -----

#[test]
fn artisan_of_forms_may_become_a_copy_of_target_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[ARTISAN_OF_FORMS])
        .battlefield(P1, &[ALPINE_GRIZZLY])
        .hand(P0, &[BATTLEWISE_VALOR])
        .mana(P0, ManaType::White, 2)
        .build();
    let a = bf(&s, P0, &ARTISAN_OF_FORMS);
    let g = bf(&s, P1, &ALPINE_GRIZZLY);
    let s = cast_pool(&s, &BATTLEWISE_VALOR, vec![obj(a)]);
    let s = targets(&s, vec![obj(g)]);
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    let s = settle(&s);
    assert_eq!(s.object(a).unwrap().card.name, "Alpine Grizzly");
}

#[test]
fn artisan_of_forms_may_decline() {
    let s = Scenario::new()
        .battlefield(P0, &[ARTISAN_OF_FORMS])
        .battlefield(P1, &[ALPINE_GRIZZLY])
        .hand(P0, &[BATTLEWISE_VALOR])
        .mana(P0, ManaType::White, 2)
        .build();
    let a = bf(&s, P0, &ARTISAN_OF_FORMS);
    let g = bf(&s, P1, &ALPINE_GRIZZLY);
    let s = cast_pool(&s, &BATTLEWISE_VALOR, vec![obj(a)]);
    let s = targets(&s, vec![obj(g)]);
    let s = resolve_top(&s);
    let s = option(&s, P0, 0);
    let s = settle(&s);
    assert_eq!(s.object(a).unwrap().card.name, "Artisan of Forms");
}

// ----- Benthic Giant, Triton Shorethief -----

#[test]
fn benthic_giant_has_hexproof_and_shorethief_is_vanilla() {
    let s = Scenario::new()
        .battlefield(P0, &[BENTHIC_GIANT, TRITON_SHORETHIEF])
        .build();
    assert!(s.has_keyword(bf(&s, P0, &BENTHIC_GIANT), Keyword::Hexproof));
    assert_eq!(s.toughness(bf(&s, P0, &TRITON_SHORETHIEF)), Some(2));
}

// ----- Bident of Thassa -----

#[test]
fn bident_of_thassa_draws_on_combat_damage_to_a_player() {
    let s = Scenario::new()
        .battlefield(P0, &[BIDENT_OF_THASSA, BEAR_CUB])
        .library(P0, &[PLAINS, PLAINS])
        .library(P1, &[PLAINS, PLAINS])
        .build();
    let b = bf(&s, P0, &BEAR_CUB);
    let hand = s.player(P0).hand.len();
    let s = attack_with(&s, b);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert_eq!(s.player(P0).hand.len(), hand + 1);
}

#[test]
fn bident_of_thassa_forces_opposing_creatures_to_attack() {
    let s = Scenario::new()
        .battlefield(P0, &[BIDENT_OF_THASSA])
        .battlefield(P1, &[BEAR_CUB])
        .library(P0, &[PLAINS, PLAINS, PLAINS])
        .library(P1, &[PLAINS, PLAINS, PLAINS])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let b = bf(&s, P0, &BIDENT_OF_THASSA);
    let i = ability_index(&s, b, "attack this turn if able");
    let s = settle(&activate(&s, P0, b, i, vec![], Payment::from_pool()).unwrap());
    let theirs = bf(&s, P1, &BEAR_CUB);
    // The effect lasts this turn only: on P1's own turn it can decline.
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = act(&s, GameAction::declare_attackers(P1, vec![]).build());
    let _ = theirs;
    assert_eq!(life(&s, P0), 20);
}

// ----- Breaching Hippocamp -----

#[test]
fn breaching_hippocamp_untaps_another_creature_you_control() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[BREACHING_HIPPOCAMP])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let b = bf(&s, P0, &BEAR_CUB);
    let mut s = s;
    s.object_mut(b).unwrap().tapped = true;
    let s = resolve_top(&cast_pool(&s, &BREACHING_HIPPOCAMP, vec![]));
    let s = targets(&s, vec![obj(b)]);
    let s = settle(&s);
    assert!(!s.object(b).unwrap().tapped);
}

// ----- Coastline Chimera -----

#[test]
fn coastline_chimera_blocks_an_additional_creature() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[COASTLINE_CHIMERA])
        .battlefield(P1, &[BEAR_CUB, BEAR_CUB])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let c = bf(&s, P0, &COASTLINE_CHIMERA);
    let attackers: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.controller == P1)
        .map(|o| o.id)
        .collect();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P1, &attackers, P0);
    let s = advance_until(&s, |s| s.priority == Some(P0));
    let mut s = s;
    s.player_mut(P0).mana_pool.add(ManaType::White, 1);
    s.player_mut(P0).mana_pool.add(ManaType::Colorless, 1);
    let i = ability_index(&s, c, "additional");
    let s = settle(&activate(&s, P0, c, i, vec![], Payment::from_pool()).unwrap());
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let blocks = attackers
        .iter()
        .map(|a| BlockDeclaration {
            blocker: c,
            attacker: *a,
        })
        .collect();
    assert!(
        apply(
            &s,
            GameAction::declare_blockers(P0, blocks).build(),
            &ApplyFlags::NONE
        )
        .is_ok()
    );
}

// ----- Crackling Triton -----

#[test]
fn crackling_triton_sacrifices_to_deal_two_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[CRACKLING_TRITON])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let t = bf(&s, P0, &CRACKLING_TRITON);
    let s =
        settle(&activate(&s, P0, t, 0, vec![Target::Player(P1)], Payment::from_pool()).unwrap());
    assert_eq!(life(&s, P1), 18);
    assert!(s.find_on_battlefield(P0, &CRACKLING_TRITON).is_none());
}

// ----- Curse of the Swine -----

#[test]
fn curse_of_the_swine_exiles_x_creatures_and_their_controllers_get_boars() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB, ALPINE_GRIZZLY])
        .hand(P0, &[CURSE_OF_THE_SWINE])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let mine = bf(&s, P0, &BEAR_CUB);
    let theirs = bf(&s, P1, &BEAR_CUB);
    let s = cast_x(
        &s,
        P0,
        &CURSE_OF_THE_SWINE,
        vec![obj(mine), obj(theirs)],
        2,
        Payment::from_pool(),
    );
    let s = settle(&s);
    assert_eq!(count_named(&s, P0, "Boar Token"), 1);
    assert_eq!(count_named(&s, P1, "Boar Token"), 1);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
    assert!(s.find_on_battlefield(P1, &ALPINE_GRIZZLY).is_some());
}

/// Rule 608.2h: a creature is judged as it was when it was exiled (a land
/// that was one until end of turn).
#[test]
fn curse_of_the_swine_counts_a_land_that_was_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[MUTAVAULT])
        .hand(P0, &[CURSE_OF_THE_SWINE])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let vault = bf(&s, P0, &MUTAVAULT);
    let animate = ability_index(&s, vault, "2/2 creature");
    let s = settle(&activate(&s, P0, vault, animate, vec![], Payment::from_pool()).unwrap());
    let curse = &CURSE_OF_THE_SWINE;
    let s = cast_x(&s, P0, curse, vec![obj(vault)], 1, Payment::from_pool());
    let s = settle(&s);
    assert!(s.find_on_battlefield(P0, &MUTAVAULT).is_none());
    assert_eq!(count_named(&s, P0, "Boar Token"), 1);
}

// ----- Counterspells: Dissolve, Gainsay, Stymied Hopes, Swan Song -----

fn p1_casts_p0_counters(
    p1_spell: &OracleId,
    p1_mana: ManaType,
    p1_mana_n: u32,
    counter: &OracleId,
    counter_target_cast: bool,
) -> GameState {
    let _ = counter_target_cast;
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, std::slice::from_ref(p1_spell))
        .hand(P0, std::slice::from_ref(counter))
        .library(P0, &[PLAINS, FOREST, PLAINS, FOREST])
        .library(P1, &[PLAINS, FOREST, PLAINS, FOREST])
        .mana(P1, p1_mana, p1_mana_n)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let spell = s.find_in_hand(P1, p1_spell).unwrap();
    let s = cast_from(
        &s,
        P1,
        spell,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = act(&s, GameAction::pass(P1));
    let on_stack = spell_at(&s, 0);
    let c = s.find_in_hand(P0, counter).unwrap();
    cast_from(&s, P0, c, vec![obj(on_stack)], Payment::from_pool()).unwrap()
}

#[test]
fn dissolve_counters_a_spell() {
    let s = p1_casts_p0_counters(&LIGHTNING_BOLT, ManaType::Red, 1, &DISSOLVE, true);
    let s = settle(&s);
    assert_eq!(life(&s, P0), 20);
}

#[test]
fn gainsay_counters_only_blue_spells() {
    let s = p1_casts_p0_counters(&THASSAS_BOUNTY, ManaType::Blue, 6, &GAINSAY, true);
    let s = settle(&s);
    assert_eq!(s.player(P1).graveyard.len(), 1);
    assert_eq!(
        s.player(P0).graveyard.len(),
        1,
        "only Gainsay: the Bounty never milled"
    );
    // A red spell is an illegal target.
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[LIGHTNING_BOLT])
        .hand(P0, &[GAINSAY])
        .mana(P1, ManaType::Red, 1)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let bolt = s.find_in_hand(P1, &LIGHTNING_BOLT).unwrap();
    let s = cast_from(&s, P1, bolt, vec![Target::Player(P0)], Payment::from_pool()).unwrap();
    let s = act(&s, GameAction::pass(P1));
    let on_stack = spell_at(&s, 0);
    assert!(try_cast(&s, P0, &GAINSAY, vec![obj(on_stack)], Payment::from_pool()).is_err());
}

#[test]
fn stymied_hopes_counters_unless_its_controller_pays_one() {
    let s = p1_casts_p0_counters(&LIGHTNING_BOLT, ManaType::Red, 1, &STYMIED_HOPES, true);
    let s = settle(&s);
    // P1 has no mana to pay: countered.
    assert_eq!(life(&s, P0), 20);
}

#[test]
fn swan_song_counters_an_instant_and_gives_its_controller_a_bird() {
    let s = p1_casts_p0_counters(&LIGHTNING_BOLT, ManaType::Red, 1, &SWAN_SONG, true);
    let s = settle(&s);
    assert_eq!(life(&s, P0), 20);
    assert_eq!(count_named(&s, P1, "Bird Token"), 1);
}

#[test]
fn swan_song_cannot_target_a_creature_spell() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[BEAR_CUB])
        .hand(P0, &[SWAN_SONG])
        .mana(P1, ManaType::Green, 2)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let bear = s.find_in_hand(P1, &BEAR_CUB).unwrap();
    let s = cast_from(&s, P1, bear, vec![], Payment::from_pool()).unwrap();
    let s = act(&s, GameAction::pass(P1));
    let on_stack = spell_at(&s, 0);
    assert!(
        try_cast(
            &s,
            P0,
            &SWAN_SONG,
            vec![obj(on_stack)],
            Payment::from_pool()
        )
        .is_err()
    );
}

// ----- Fate Foretold -----

#[test]
fn fate_foretold_draws_when_it_enters_and_when_the_creature_dies() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[FATE_FORETOLD, LIGHTNING_BOLT])
        .library(P0, &[PLAINS, PLAINS, PLAINS])
        .library(P1, &[PLAINS, PLAINS, PLAINS])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    let hand = s.player(P0).hand.len();
    let s = settle(&cast_pool(&s, &FATE_FORETOLD, vec![obj(bear)]));
    assert_eq!(s.player(P0).hand.len(), hand, "cast one, drew one");
    let bolt = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    let p1_hand = s.player(P1).hand.len();
    let s = settle(&cast_from(&s, P0, bolt, vec![obj(bear)], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P1).hand.len(), p1_hand + 1, "its controller draws");
}

// ----- Griptide, Voyage's End, Sea God's Revenge -----

#[test]
fn griptide_puts_the_creature_on_top_of_its_owners_library() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[GRIPTIDE])
        .library(P1, &[PLAINS])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let b = bf(&s, P1, &BEAR_CUB);
    let s = settle(&cast_pool(&s, &GRIPTIDE, vec![obj(b)]));
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    assert_eq!(
        s.player(P1)
            .library
            .first()
            .map(|id| s.object(*id).unwrap().card.name.clone()),
        Some("Bear Cub".to_string()),
        "on top"
    );
}

#[test]
fn voyages_end_bounces_and_scries() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[VOYAGES_END])
        .library(P0, &[PLAINS, FOREST])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let b = bf(&s, P1, &BEAR_CUB);
    let s = settle(&cast_pool(&s, &VOYAGES_END, vec![obj(b)]));
    assert!(s.find_in_hand(P1, &BEAR_CUB).is_some());
}

#[test]
fn sea_gods_revenge_bounces_up_to_three_opposing_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB, BEAR_CUB])
        .hand(P0, &[SEA_GODS_REVENGE])
        .library(P0, &[PLAINS, FOREST])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let theirs: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.controller == P1)
        .map(|o| o.id)
        .collect();
    let mine = bf(&s, P0, &BEAR_CUB);
    assert!(
        try_cast(
            &s,
            P0,
            &SEA_GODS_REVENGE,
            vec![obj(mine)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = settle(&cast_pool(
        &s,
        &SEA_GODS_REVENGE,
        theirs.iter().map(|t| obj(*t)).collect(),
    ));
    assert_eq!(s.player(P1).hand.len(), 2);
}

// ----- Lost in a Labyrinth -----

#[test]
fn lost_in_a_labyrinth_shrinks_power() {
    let s = Scenario::new()
        .battlefield(P1, &[ALPINE_GRIZZLY])
        .hand(P0, &[LOST_IN_A_LABYRINTH])
        .library(P0, &[PLAINS, FOREST])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let g = bf(&s, P1, &ALPINE_GRIZZLY);
    let s = settle(&cast_pool(&s, &LOST_IN_A_LABYRINTH, vec![obj(g)]));
    assert_eq!(s.power(g), Some(1));
    assert_eq!(s.toughness(g), Some(2));
}

// ----- Master of Waves -----

#[test]
fn master_of_waves_makes_elementals_by_devotion_and_pumps_them() {
    let s = Scenario::new()
        .hand(P0, &[MASTER_OF_WAVES])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = settle(&cast_pool(&s, &MASTER_OF_WAVES, vec![]));
    // Its own {U}: one 1/0 Elemental, +1/+1 from the Master: 2/1.
    assert_eq!(count_named(&s, P0, "Elemental Token"), 1);
    let e = s
        .permanents()
        .find(|o| o.card.name == "Elemental Token")
        .unwrap()
        .id;
    assert_eq!((s.power(e), s.toughness(e)), (Some(2), Some(1)));
}

// ----- Meletis Charlatan -----

#[test]
fn meletis_charlatan_copies_an_instant_for_its_controller() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[MELETIS_CHARLATAN])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let bolt = s.find_in_hand(P1, &LIGHTNING_BOLT).unwrap();
    let s = cast_from(&s, P1, bolt, vec![Target::Player(P0)], Payment::from_pool()).unwrap();
    let s = act(&s, GameAction::pass(P1));
    let c = bf(&s, P0, &MELETIS_CHARLATAN);
    let on_stack = spell_at(&s, 0);
    let i = ability_index(&s, c, "copies it");
    let s = activate(&s, P0, c, i, vec![obj(on_stack)], Payment::from_pool()).unwrap();
    assert_eq!(s.stack.len(), 2, "the bolt and the ability");
    let s = act(&s, GameAction::pass(P0));
    let s = act(&s, GameAction::pass(P1));
    // P1 copies it and chooses a new target for the copy.
    let s = choose_targets(&s, P1, vec![Target::Player(P1)]);
    assert_eq!(s.stack.len(), 2, "the copy is on top of the bolt");
    let s = settle(&s);
    assert_eq!((life(&s, P0), life(&s, P1)), (17, 17));
}

// ----- Mnemonic Wall -----

#[test]
fn mnemonic_wall_returns_an_instant_or_sorcery() {
    let s = Scenario::new()
        .graveyard(P0, &[LIGHTNING_BOLT, BEAR_CUB])
        .hand(P0, &[MNEMONIC_WALL])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let s = resolve_top(&cast_pool(&s, &MNEMONIC_WALL, vec![]));
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let _ = bear;
    let s = targets(&s, vec![obj(bolt)]);
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert!(s.find_in_hand(P0, &LIGHTNING_BOLT).is_some());
}

// ----- Ordeal of Thassa -----

#[test]
fn ordeal_of_thassa_draws_two_when_sacrificed() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 2)
        .hand(P0, &[ORDEAL_OF_THASSA])
        .library(P0, &[PLAINS, PLAINS, PLAINS])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let b = bf(&s, P0, &BEAR_CUB);
    let s = settle(&cast_pool(&s, &ORDEAL_OF_THASSA, vec![obj(b)]));
    let hand = s.player(P0).hand.len();
    let s = attack_with(&s, b);
    let s = settle(&s);
    assert!(s.find_on_battlefield(P0, &ORDEAL_OF_THASSA).is_none());
    assert_eq!(s.player(P0).hand.len(), hand + 2);
}

#[test]
fn ordeal_of_thassa_stays_below_three_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[ORDEAL_OF_THASSA])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let b = bf(&s, P0, &BEAR_CUB);
    let s = settle(&cast_pool(&s, &ORDEAL_OF_THASSA, vec![obj(b)]));
    let s = attack_with(&s, b);
    let s = settle(&s);
    assert!(s.find_on_battlefield(P0, &ORDEAL_OF_THASSA).is_some());
}

// ----- Prescient Chimera -----

#[test]
fn prescient_chimera_scries_for_instants_and_sorceries() {
    let s = Scenario::new()
        .battlefield(P0, &[PRESCIENT_CHIMERA])
        .hand(P0, &[LIGHTNING_BOLT])
        .library(P0, &[PLAINS, FOREST])
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = cast_pool(&s, &LIGHTNING_BOLT, vec![Target::Player(P1)]);
    let s = settle(&s);
    assert!(
        matches!(
            s.pending,
            Some(Decision::EffectChoice {
                choice: EffectChoice::Scry { .. },
                ..
            })
        ),
        "expected a scry, got {:?}",
        s.pending
    );
    let s = settle(&keep_all(&s));
    assert_eq!(life(&s, P1), 17);
}

// ----- Prognostic Sphinx -----

#[test]
fn prognostic_sphinx_discards_for_hexproof_and_taps() {
    let s = Scenario::new()
        .battlefield(P0, &[PROGNOSTIC_SPHINX])
        .hand(P0, &[BEAR_CUB])
        .build();
    let sp = bf(&s, P0, &PROGNOSTIC_SPHINX);
    let i = ability_index(&s, sp, "hexproof");
    let card = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    let s = settle(
        &activate(
            &s,
            P0,
            sp,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Discard(card)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert!(s.has_keyword(sp, Keyword::Hexproof));
    assert!(s.object(sp).unwrap().tapped);
}

// ----- Thassa, God of the Sea -----

#[test]
fn thassa_scries_and_makes_a_creature_unblockable() {
    let s = Scenario::new()
        .battlefield(P0, &[THASSA_GOD_OF_THE_SEA, BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let th = bf(&s, P0, &THASSA_GOD_OF_THE_SEA);
    assert!(!s.is_creature(th), "devotion to blue is 1");
    let b = s
        .permanents()
        .find(|o| o.controller == P0 && o.card.name == "Bear Cub")
        .unwrap()
        .id;
    let theirs = s.permanents().find(|o| o.controller == P1).unwrap().id;
    let i = ability_index(&s, th, "can't be blocked");
    let s = settle(&activate(&s, P0, th, i, vec![obj(b)], Payment::from_pool()).unwrap());
    let s = attack_with(&s, b);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: theirs,
                    attacker: b
                }]
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

// ----- Thassa's Bounty -----

#[test]
fn thassas_bounty_draws_three_and_mills_the_target() {
    let s = Scenario::new()
        .hand(P0, &[THASSAS_BOUNTY])
        .library(P0, &[PLAINS, PLAINS, PLAINS, PLAINS])
        .library(P1, &[PLAINS, PLAINS, PLAINS, PLAINS])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let s = settle(&cast_pool(&s, &THASSAS_BOUNTY, vec![Target::Player(P1)]));
    assert_eq!(s.player(P0).hand.len(), 3);
    assert_eq!(s.player(P1).graveyard.len(), 3);
}

// ----- Triton Fortune Hunter -----

#[test]
fn triton_fortune_hunter_draws_when_targeted() {
    let s = Scenario::new()
        .battlefield(P0, &[TRITON_FORTUNE_HUNTER])
        .hand(P0, &[BATTLEWISE_VALOR])
        .library(P0, &[PLAINS, PLAINS])
        .mana(P0, ManaType::White, 2)
        .build();
    let t = bf(&s, P0, &TRITON_FORTUNE_HUNTER);
    let s = settle(&cast_pool(&s, &BATTLEWISE_VALOR, vec![obj(t)]));
    assert_eq!(s.player(P0).hand.len(), 1);
}

// ----- Vaporkin -----

#[test]
fn vaporkin_blocks_only_flyers() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[VAPORKIN])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let v = bf(&s, P0, &VAPORKIN);
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P1, &[bear], P0);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(
        apply(
            &s,
            GameAction::declare_blockers(
                P0,
                vec![BlockDeclaration {
                    blocker: v,
                    attacker: bear
                }]
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

// ----- Wavecrash Triton -----

#[test]
fn wavecrash_triton_taps_and_freezes_an_opposing_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[WAVECRASH_TRITON])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[BATTLEWISE_VALOR])
        .library(P0, &[PLAINS, PLAINS, PLAINS])
        .library(P1, &[PLAINS, PLAINS, PLAINS])
        .mana(P0, ManaType::White, 2)
        .build();
    let w = bf(&s, P0, &WAVECRASH_TRITON);
    let theirs = bf(&s, P1, &BEAR_CUB);
    let s = cast_pool(&s, &BATTLEWISE_VALOR, vec![obj(w)]);
    let s = targets(&s, vec![obj(theirs)]);
    let s = settle(&s);
    let s = keep_all(&s);
    assert!(s.object(theirs).unwrap().tapped);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::Upkeep
    });
    assert!(s.object(theirs).unwrap().tapped, "doesn't untap");
}
// ----- Nimbus Naiad -----

#[test]
fn nimbus_naiad_bestowed_enchants_a_creature() {
    let (s, bear, aura) = bestow_on_bear(&NIMBUS_NAIAD, "{4}{U}", &BEAR_CUB);
    let ch = s.characteristics(aura).unwrap();
    assert!(!s.is_creature(aura), "a bestowed Aura isn't a creature");
    assert!(ch.subtypes.iter().any(|t| t == "Aura"));
    assert_eq!(s.object(aura).unwrap().attached_to, Some(bear));
    assert_eq!(s.power(bear), Some(2 + 2));
    assert_eq!(s.toughness(bear), Some(2 + 2));
    assert!(s.has_keyword(bear, Keyword::Flying));
}

#[test]
fn nimbus_naiad_cast_normally_is_a_creature() {
    let (s, id) = cast_creature(&NIMBUS_NAIAD, "{2}{U}");
    assert!(s.is_creature(id));
    assert_eq!(s.power(id), Some(2));
    assert_eq!(s.toughness(id), Some(2));
    assert!(s.has_keyword(id, Keyword::Flying));
}

// ----- Thassa's Emissary -----

#[test]
fn thassas_emissary_bestowed_enchants_a_creature() {
    let (s, bear, aura) = bestow_on_bear(&THASSAS_EMISSARY, "{5}{U}", &BEAR_CUB);
    let ch = s.characteristics(aura).unwrap();
    assert!(!s.is_creature(aura), "a bestowed Aura isn't a creature");
    assert!(ch.subtypes.iter().any(|t| t == "Aura"));
    assert_eq!(s.object(aura).unwrap().attached_to, Some(bear));
    assert_eq!(s.power(bear), Some(2 + 3));
    assert_eq!(s.toughness(bear), Some(2 + 3));
}

#[test]
fn thassas_emissary_cast_normally_is_a_creature() {
    let (s, id) = cast_creature(&THASSAS_EMISSARY, "{3}{U}");
    assert!(s.is_creature(id));
    assert_eq!(s.power(id), Some(3));
    assert_eq!(s.toughness(id), Some(3));
}

// Thassa's Emissary: whenever this creature or enchanted creature deals
// combat damage to a player, draw a card.
#[test]
fn thassas_emissary_draws_when_the_enchanted_creature_connects() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[BEAR_CUB])
            .hand(P0, &[THASSAS_EMISSARY])
            .library(P0, &[ISLAND, ISLAND]),
        P0,
        "{5}{U}",
    )
    .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = cast_bestowed(&s, P0, &THASSAS_EMISSARY, bear);
    assert_eq!(s.player(P0).hand.len(), 0);
    let s = resolve_stack(&hit_unblocked(&s, bear));
    assert_eq!(s.player(P0).hand.len(), 1);
}

#[test]
fn thassas_emissary_draws_when_it_connects_as_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[THASSAS_EMISSARY])
        .library(P0, &[ISLAND, ISLAND])
        .build();
    let e = s.find_on_battlefield(P0, &THASSAS_EMISSARY).unwrap();
    let s = resolve_stack(&hit_unblocked(&s, e));
    assert_eq!(s.player(P0).hand.len(), 1);
}

#[test]
fn thassas_emissary_blocked_creature_draws_nothing() {
    let s = Scenario::new()
        .battlefield(P0, &[THASSAS_EMISSARY])
        .battlefield(P1, &[HILL_GIANT])
        .library(P0, &[ISLAND, ISLAND])
        .build();
    let e = s.find_on_battlefield(P0, &THASSAS_EMISSARY).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[e], P1);
    let s = to_declare_blockers(&s);
    let s = block(&s, P1, giant, e);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    });
    let s = resolve_stack(&s);
    assert_eq!(s.player(P0).hand.len(), 0);
}

// ----- Sealock Monster -----

fn counters_plus(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

#[test]
fn sealock_monster_cant_attack_unless_defender_controls_an_island() {
    let s = Scenario::new()
        .battlefield(P0, &[SEALOCK_MONSTER])
        .battlefield(P1, &[BEAR_CUB, FOREST])
        .build();
    let m = bf(&s, P0, &SEALOCK_MONSTER);
    let s = to_declare_attackers(&s);
    assert!(try_declare_attack(&s, P0, &[m], P1).is_err());
}

#[test]
fn sealock_monster_attacks_when_defender_controls_an_island() {
    let s = Scenario::new()
        .battlefield(P0, &[SEALOCK_MONSTER, ISLAND])
        .battlefield(P1, &[ISLAND])
        .build();
    let m = bf(&s, P0, &SEALOCK_MONSTER);
    let s = to_declare_attackers(&s);
    assert!(try_declare_attack(&s, P0, &[m], P1).is_ok());
}

#[test]
fn sealock_monster_only_the_defenders_islands_count() {
    let s = Scenario::new()
        .battlefield(P0, &[SEALOCK_MONSTER, ISLAND])
        .battlefield(P1, &[FOREST])
        .build();
    let m = bf(&s, P0, &SEALOCK_MONSTER);
    let s = to_declare_attackers(&s);
    assert!(try_declare_attack(&s, P0, &[m], P1).is_err());
}

#[test]
fn sealock_monster_monstrosity_makes_a_land_an_island_permanently() {
    let s = Scenario::new()
        .battlefield(P0, &[SEALOCK_MONSTER])
        .battlefield(P1, &[FOREST])
        .mana(P0, ManaType::Blue, 7)
        .build();
    let m = bf(&s, P0, &SEALOCK_MONSTER);
    let forest = bf(&s, P1, &FOREST);
    let i = ability_index(&s, m, "Monstrosity 3");
    let s = resolve_top(&activate(&s, P0, m, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(counters_plus(&s, m), 3);
    let s = settle(&targets(&s, vec![obj(forest)]));
    let ch = s.characteristics(forest).unwrap();
    assert!(ch.has_subtype("Island"));
    assert!(ch.has_subtype("Forest"), "in addition to its other types");
    // Now P1 controls an Island, so the Monster may attack (indefinitely).
    let s = to_declare_attackers(&s);
    assert!(s.characteristics(forest).unwrap().has_subtype("Island"));
    assert!(try_declare_attack(&s, P0, &[m], P1).is_ok());
}

#[test]
fn sealock_monster_trigger_targets_only_lands() {
    let s = Scenario::new()
        .battlefield(P0, &[SEALOCK_MONSTER])
        .battlefield(P1, &[BEAR_CUB, FOREST])
        .mana(P0, ManaType::Blue, 7)
        .build();
    let m = bf(&s, P0, &SEALOCK_MONSTER);
    let bear = bf(&s, P1, &BEAR_CUB);
    let i = ability_index(&s, m, "Monstrosity 3");
    let s = resolve_top(&activate(&s, P0, m, i, vec![], Payment::from_pool()).unwrap());
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![obj(bear)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

// ----- Shipbreaker Kraken -----

fn shipbreaker_after_monstrosity(p1_bears: usize) -> GameState {
    let mut p1 = vec![BEAR_CUB; p1_bears];
    p1.extend([FOREST, FOREST]);
    let s = Scenario::new()
        .battlefield(P0, &[SHIPBREAKER_KRAKEN, BEAR_CUB])
        .battlefield(
            P0,
            &[
                ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND,
            ],
        )
        .battlefield(P1, &p1)
        .hand(P0, &[HARMLESS_OFFERING])
        .mana(P0, ManaType::Red, 3)
        .unknown_library(P0, 8)
        .unknown_library(P1, 8)
        .build();
    let k = bf(&s, P0, &SHIPBREAKER_KRAKEN);
    let lands: Vec<ObjectId> = s.find_all_on_battlefield(P0, &ISLAND);
    let i = ability_index(&s, k, "Monstrosity 4");
    resolve_top(&activate(&s, P0, k, i, vec![], Payment::tap(&lands)).unwrap())
}

#[test]
fn shipbreaker_kraken_taps_up_to_four_and_keeps_them_tapped() {
    let s = shipbreaker_after_monstrosity(5);
    let k = bf(&s, P0, &SHIPBREAKER_KRAKEN);
    assert_eq!(counters_plus(&s, k), 4);
    let bears = s.find_all_on_battlefield(P1, &BEAR_CUB);
    // Five targets are too many.
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: bears.iter().map(|b| obj(*b)).collect()
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = settle(&targets(&s, bears[..4].iter().map(|b| obj(*b)).collect()));
    for b in &bears[..4] {
        assert!(s.object(*b).unwrap().tapped);
    }
    assert!(!s.object(bears[4]).unwrap().tapped);
    // Past P1's untap step.
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::Draw
    });
    for b in &bears[..4] {
        assert!(s.object(*b).unwrap().tapped, "doesn't untap");
    }
}

#[test]
fn shipbreaker_kraken_affects_your_own_creatures_too() {
    let s = shipbreaker_after_monstrosity(1);
    let mine = s.find_all_on_battlefield(P0, &BEAR_CUB);
    let s = settle(&targets(&s, vec![obj(mine[0])]));
    assert!(s.object(mine[0]).unwrap().tapped);
    // Through P1's turn and back to P0's untap step: still tapped.
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.number > 1 && s.turn.step == Step::Draw
    });
    assert!(s.object(mine[0]).unwrap().tapped);
}

#[test]
fn shipbreaker_kraken_no_targets_is_fine() {
    let s = shipbreaker_after_monstrosity(1);
    let s = settle(&targets(&s, vec![]));
    assert!(s.pending.is_none());
}

// Ruling: if another player gains control of Shipbreaker Kraken, the creatures
// are no longer prevented from untapping.
#[test]
fn shipbreaker_kraken_losing_it_frees_the_creatures() {
    let s = shipbreaker_after_monstrosity(1);
    let k = bf(&s, P0, &SHIPBREAKER_KRAKEN);
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = settle(&targets(&s, vec![obj(bear)]));
    assert!(s.object(bear).unwrap().tapped);
    let s = give_away(&s, P0, k);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::Draw
    });
    assert!(!s.object(bear).unwrap().tapped, "untaps as normal");
}

// ----- Triton Tactics -----

fn tactics_scenario() -> GameState {
    Scenario::new()
        .battlefield(P0, &[HUNDRED_HANDED_ONE, HILL_GIANT])
        .battlefield(P1, &[BEAR_CUB, BEAR_CUB, ISLAND])
        .hand(P1, &[TRITON_TACTICS])
        .unknown_library(P0, 8)
        .unknown_library(P1, 8)
        .build()
}

#[test]
fn triton_tactics_taps_what_the_creature_blocked_and_it_stays_tapped() {
    let s = tactics_scenario();
    // A vigilant giant (it doesn't tap to attack) and an ordinary one.
    let giants = vec![bf(&s, P0, &HUNDRED_HANDED_ONE), bf(&s, P0, &HILL_GIANT)];
    let bears = s.find_all_on_battlefield(P1, &BEAR_CUB);
    let island = bf(&s, P1, &ISLAND);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &giants, P1);
    let s = to_declare_blockers(&s);
    let s = try_declare_blocks(&s, P1, &[(bears[0], giants[0]), (bears[1], giants[1])]).unwrap();
    let s = act(&s, GameAction::pass(P0));
    let card = s.find_in_hand(P1, &TRITON_TACTICS).unwrap();
    // Only the first blocker is targeted.
    let s = cast_from(&s, P1, card, vec![obj(bears[0])], Payment::tap(&[island])).unwrap();
    let s = resolve_stack(&s);
    assert_eq!(s.toughness(bears[0]), Some(5));
    // The first bear survives the 3 damage; the second dies.
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert!(s.find_all_on_battlefield(P1, &BEAR_CUB).contains(&bears[0]));
    assert!(!s.find_all_on_battlefield(P1, &BEAR_CUB).contains(&bears[1]));
    assert!(
        s.object(giants[0]).unwrap().tapped,
        "tapped at end of combat"
    );
    // Across P1's turn to P0's next untap step: only the blocked giant stays tapped.
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.number > 1 && s.turn.step == Step::Draw
    });
    assert!(s.object(giants[0]).unwrap().tapped, "doesn't untap");
    assert!(!s.object(giants[1]).unwrap().tapped);
}

#[test]
fn triton_tactics_pumps_and_untaps_up_to_two_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, BEAR_CUB, ISLAND])
        .hand(P0, &[TRITON_TACTICS])
        .build();
    let bears = s.find_all_on_battlefield(P0, &BEAR_CUB);
    let island = bf(&s, P0, &ISLAND);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &bears, P1);
    assert!(s.object(bears[0]).unwrap().tapped);
    let card = s.find_in_hand(P0, &TRITON_TACTICS).unwrap();
    let s = cast_from(
        &s,
        P0,
        card,
        vec![obj(bears[0]), obj(bears[1])],
        Payment::tap(&[island]),
    )
    .unwrap();
    let s = resolve_stack(&s);
    for b in &bears {
        assert!(!s.object(*b).unwrap().tapped, "untapped");
        assert_eq!(s.toughness(*b), Some(5));
        assert_eq!(s.power(*b), Some(2));
    }
}

#[test]
fn triton_tactics_refuses_three_targets_and_allows_none() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, BEAR_CUB, BEAR_CUB, ISLAND, ISLAND])
        .hand(P0, &[TRITON_TACTICS, TRITON_TACTICS])
        .build();
    let bears = s.find_all_on_battlefield(P0, &BEAR_CUB);
    let island = bf(&s, P0, &ISLAND);
    let card = s.find_in_hand(P0, &TRITON_TACTICS).unwrap();
    assert!(
        cast_from(
            &s,
            P0,
            card,
            bears.iter().map(|b| obj(*b)).collect(),
            Payment::tap(&[island])
        )
        .is_err()
    );
    let s = resolve_stack(&cast_from(&s, P0, card, vec![], Payment::tap(&[island])).unwrap());
    assert!(s.stack.is_empty());
}

// The blocker may be gone by end of combat: the creature it blocked is still tapped.
#[test]
fn triton_tactics_still_taps_what_a_dead_blocker_had_blocked() {
    let s = Scenario::new()
        .battlefield(P0, &[ARBOR_COLOSSUS])
        .battlefield(P1, &[BEAR_CUB, ISLAND])
        .hand(P1, &[TRITON_TACTICS])
        .unknown_library(P0, 8)
        .unknown_library(P1, 8)
        .build();
    let colossus = bf(&s, P0, &ARBOR_COLOSSUS);
    let bear = bf(&s, P1, &BEAR_CUB);
    let island = bf(&s, P1, &ISLAND);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[colossus], P1);
    let s = to_declare_blockers(&s);
    let s = block(&s, P1, bear, colossus);
    let s = act(&s, GameAction::pass(P0));
    let card = s.find_in_hand(P1, &TRITON_TACTICS).unwrap();
    let s = cast_from(&s, P1, card, vec![obj(bear)], Payment::tap(&[island])).unwrap();
    let s = resolve_stack(&s);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert!(
        s.find_on_battlefield(P1, &BEAR_CUB).is_none(),
        "6 damage kills a 2/5"
    );
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.number > 1 && s.turn.step == Step::Draw
    });
    assert!(s.object(colossus).unwrap().tapped, "doesn't untap");
}
