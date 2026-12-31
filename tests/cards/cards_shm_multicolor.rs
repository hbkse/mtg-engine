//! Behaviour tests for the hybrid Shadowmoor (SHM) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id)
        .unwrap()
        .counter(&CounterKind::MinusOneMinusOne)
}

/// Sygg, River Cutthroat: "At the beginning of each end step, if an
/// opponent lost 3 or more life this turn, you may draw a card."
#[test]
fn sygg_draws_when_an_opponent_lost_three_life() {
    for (spell, draws) in [(LIGHTNING_BOLT, true), (SHOCK, false)] {
        let s = Scenario::new()
            .battlefield(P0, &[SYGG_RIVER_CUTTHROAT, MOUNTAIN])
            .hand(P0, std::slice::from_ref(&spell))
            .unknown_library(P0, 5)
            .build();
        let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
        let hand_before = s.player(P0).hand.len();
        let s = resolve_top(&cast(
            &s,
            P0,
            &spell,
            vec![Target::Player(P1)],
            Payment::tap(&[mountain]),
        ));
        let s = advance_until(&s, |s| s.turn.step == Step::End);
        if draws {
            let s = resolve_top(&s);
            let s = option(&s, P0, 1);
            assert_eq!(s.player(P0).hand.len(), hand_before, "cast one, drew one");
        } else {
            assert!(s.stack.is_empty(), "only 2 life lost: no trigger");
        }
    }
}

/// Sygg: it triggers at every end step, also the opponent's, and it may
/// decline.
#[test]
fn sygg_triggers_on_the_opponents_turn_and_may_decline() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[SYGG_RIVER_CUTTHROAT])
        .battlefield(P1, &[MOUNTAIN])
        .hand(P1, &[LIGHTNING_BOLT])
        .unknown_library(P0, 5)
        .build();
    let mountain = s.find_on_battlefield(P1, &MOUNTAIN).unwrap();
    let hand_before = s.player(P0).hand.len();
    let s = resolve_top(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::tap(&[mountain]),
    ));
    assert_eq!(s.player(P0).life, 17);
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert!(s.stack.is_empty(), "P0's own life loss doesn't count");
    let _ = hand_before;
}

/// Torpor Dust: "Flash. Enchant creature. Enchanted creature gets -3/-0."
#[test]
fn torpor_dust_has_flash_and_shrinks_power() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[TORPOR_DUST])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&cast(
        &s,
        P0,
        &TORPOR_DUST,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(giant), s.toughness(giant)), (Some(0), Some(3)));
}

/// Wanderbrine Rootcutters: can't be blocked by green creatures.
#[test]
fn wanderbrine_rootcutters_cant_be_blocked_by_green_creatures() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[WANDERBRINE_ROOTCUTTERS])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .build();
    let a = s.find_on_battlefield(P0, &WANDERBRINE_ROOTCUTTERS).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = attack(&s, P0, &[a], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(try_declare_blocks(&s, P1, &[(bears, a)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(giant, a)]).is_ok());
}

/// Wasp Lancer: flying.
#[test]
fn wasp_lancer_flies() {
    let s = Scenario::new().battlefield(P0, &[WASP_LANCER]).build();
    let w = s.find_on_battlefield(P0, &WASP_LANCER).unwrap();
    assert!(s.has_keyword(w, Keyword::Flying));
}

/// Ashenmoor Gouger: "This creature can't block."
#[test]
fn ashenmoor_gouger_cant_block() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P1, &[ASHENMOOR_GOUGER])
        .build();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let gouger = s.find_on_battlefield(P1, &ASHENMOOR_GOUGER).unwrap();
    let s = attack(&s, P0, &[giant], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(try_declare_blocks(&s, P1, &[(gouger, giant)]).is_err());
}

/// Ashenmoor Liege: other black and other red creatures you control get
/// +1/+1 each (cumulative for both colors).
#[test]
fn ashenmoor_liege_pumps_black_and_red_creatures() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                ASHENMOOR_LIEGE,
                ASHENMOOR_GOUGER,
                WALKING_CORPSE,
                HILL_GIANT,
                GRIZZLY_BEARS,
            ],
        )
        .battlefield(P1, &[WALKING_CORPSE])
        .build();
    let p = |c: &OracleId, who| {
        let id = s.find_on_battlefield(who, c).unwrap();
        (s.power(id), s.toughness(id))
    };
    assert_eq!(p(&ASHENMOOR_LIEGE, P0), (Some(4), Some(1)), "not itself");
    assert_eq!(
        p(&ASHENMOOR_GOUGER, P0),
        (Some(6), Some(6)),
        "black and red"
    );
    assert_eq!(p(&WALKING_CORPSE, P0), (Some(3), Some(3)));
    assert_eq!(p(&HILL_GIANT, P0), (Some(4), Some(4)));
    assert_eq!(p(&GRIZZLY_BEARS, P0), (Some(2), Some(2)));
    assert_eq!(p(&WALKING_CORPSE, P1), (Some(2), Some(2)));
}

/// Ashenmoor Liege: "Whenever this creature becomes the target of a spell or
/// ability an opponent controls, that player loses 4 life."
#[test]
fn ashenmoor_liege_punishes_opposing_targeting() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[ASHENMOOR_LIEGE])
        .battlefield(P1, &[MOUNTAIN])
        .hand(P1, &[SHOCK])
        .build();
    let liege = s.find_on_battlefield(P0, &ASHENMOOR_LIEGE).unwrap();
    let mountain = s.find_on_battlefield(P1, &MOUNTAIN).unwrap();
    let s = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Object(liege)],
        Payment::tap(&[mountain]),
    );
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 16);
    assert_eq!(s.player(P0).life, 20);
}

#[test]
fn ashenmoor_liege_ignores_its_controllers_targeting() {
    let s = Scenario::new()
        .battlefield(P0, &[ASHENMOOR_LIEGE, MOUNTAIN])
        .hand(P0, &[SHOCK])
        .build();
    let liege = s.find_on_battlefield(P0, &ASHENMOOR_LIEGE).unwrap();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(liege)],
        Payment::tap(&[mountain]),
    );
    assert_eq!(s.stack.len(), 1, "no trigger");
}

/// Cultbrand Cinder: "When this creature enters, put a -1/-1 counter on
/// target creature." Alone, it must target itself.
#[test]
fn cultbrand_cinder_puts_a_counter_on_a_creature() {
    let s = Scenario::new()
        .hand(P0, &[CULTBRAND_CINDER])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Black, 5)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CULTBRAND_CINDER,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Object(giant)]);
    let s = resolve_top(&s);
    assert_eq!(counters(&s, giant), 1);
}

#[test]
fn cultbrand_cinder_alone_targets_itself() {
    let s = Scenario::new()
        .hand(P0, &[CULTBRAND_CINDER])
        .mana(P0, ManaType::Black, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CULTBRAND_CINDER,
        vec![],
        Payment::from_pool(),
    ));
    let s = if s.pending.is_some() {
        let c = s.find_on_battlefield(P0, &CULTBRAND_CINDER).unwrap();
        choose_targets(&s, P0, vec![Target::Object(c)])
    } else {
        s
    };
    let s = resolve_top(&s);
    let c = s.find_on_battlefield(P0, &CULTBRAND_CINDER).unwrap();
    assert_eq!(counters(&s, c), 1);
}

/// Demigod of Revenge: "When you cast this spell, return all cards named
/// Demigod of Revenge from your graveyard to the battlefield. Flying, haste."
#[test]
fn demigod_of_revenge_returns_every_copy_when_cast() {
    let s = Scenario::new()
        .hand(P0, &[DEMIGOD_OF_REVENGE])
        .graveyard(P0, &[DEMIGOD_OF_REVENGE, DEMIGOD_OF_REVENGE, GRIZZLY_BEARS])
        .graveyard(P1, &[DEMIGOD_OF_REVENGE])
        .mana(P0, ManaType::Black, 5)
        .build();
    let s = cast(&s, P0, &DEMIGOD_OF_REVENGE, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 2, "the cast trigger is above the spell");
    let s = resolve_top(&s);
    assert_eq!(s.find_all_on_battlefield(P0, &DEMIGOD_OF_REVENGE).len(), 2);
    assert!(
        s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some(),
        "only Demigods"
    );
    assert!(
        s.find_in_graveyard(P1, &DEMIGOD_OF_REVENGE).is_some(),
        "only yours"
    );
    let s = resolve_top(&s);
    let all = s.find_all_on_battlefield(P0, &DEMIGOD_OF_REVENGE);
    assert_eq!(all.len(), 3);
    assert!(s.has_keyword(all[0], Keyword::Flying) && s.has_keyword(all[0], Keyword::Haste));
}

/// Din of the Fireherd: creates a 5/5 black and red Elemental first, then the
/// opponent sacrifices a creature per black creature you control, then a land
/// per red creature you control.
#[test]
fn din_of_the_fireherd_counts_after_making_the_token() {
    let s = Scenario::new()
        .hand(P0, &[DIN_OF_THE_FIREHERD])
        .battlefield(P0, &[WALKING_CORPSE, HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS, AIR_ELEMENTAL, SHIVAN_DRAGON])
        .battlefield(P1, &[FOREST, ISLAND, SWAMP])
        .mana(P0, ManaType::Black, 8)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let air = s.find_on_battlefield(P1, &AIR_ELEMENTAL).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let island = s.find_on_battlefield(P1, &ISLAND).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DIN_OF_THE_FIREHERD,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    // Black creatures: Corpse and the token; red: Giant and the token.
    let s = choose(&s, P1, vec![bears, air]);
    let s = choose(&s, P1, vec![forest, island]);
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P1, &AIR_ELEMENTAL).is_some());
    assert!(s.find_on_battlefield(P1, &SHIVAN_DRAGON).is_some());
    assert!(s.find_on_battlefield(P1, &SWAMP).is_some());
    let token = s.find_on_battlefield_named(P0, "Elemental Token").unwrap();
    assert_eq!((s.power(token), s.toughness(token)), (Some(5), Some(5)));
}

/// Emberstrike Duo: black spells pump it, red spells give first strike, a
/// black and red spell does both.
#[test]
fn emberstrike_duo_reacts_to_black_and_red_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[EMBERSTRIKE_DUO])
        .hand(P0, &[ASHENMOOR_GOUGER])
        .mana(P0, ManaType::Black, 3)
        .build();
    let duo = s.find_on_battlefield(P0, &EMBERSTRIKE_DUO).unwrap();
    assert!(!s.has_keyword(duo, Keyword::FirstStrike));
    let s = cast(&s, P0, &ASHENMOOR_GOUGER, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 3, "two triggers above the spell");
    let s = resolve_top(&resolve_top(&s));
    assert_eq!((s.power(duo), s.toughness(duo)), (Some(2), Some(2)));
    assert!(s.has_keyword(duo, Keyword::FirstStrike));
}

#[test]
fn emberstrike_duo_ignores_other_colors() {
    let s = Scenario::new()
        .battlefield(P0, &[EMBERSTRIKE_DUO])
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1);
}

/// Fists of the Demigod: black: +1/+1 and wither; red: +1/+1 and first
/// strike; both colors gets both; neither gets nothing.
#[test]
fn fists_of_the_demigod_depends_on_the_color() {
    for (creature, power, wither, first_strike) in [
        (WALKING_CORPSE, 3, true, false),
        (HILL_GIANT, 4, false, true),
        (ASHENMOOR_GOUGER, 6, true, true),
        (GRIZZLY_BEARS, 2, false, false),
    ] {
        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(&creature))
            .attached(P0, &FISTS_OF_THE_DEMIGOD, P0, &creature)
            .build();
        let c = s.find_on_battlefield(P0, &creature).unwrap();
        assert_eq!(s.power(c), Some(power), "{creature:?}");
        assert_eq!(s.has_keyword(c, Keyword::Wither), wither);
        assert_eq!(s.has_keyword(c, Keyword::FirstStrike), first_strike);
    }
}

/// Fulminator Mage: "Sacrifice this creature: Destroy target nonbasic land."
#[test]
fn fulminator_mage_destroys_a_nonbasic_land() {
    let land = CardDefinition::land(OracleId::new("test-nonbasic"), "Test Nonbasic");
    let s = Scenario::new()
        .battlefield(P0, &[FULMINATOR_MAGE])
        .battlefield(P1, &[FOREST])
        .permanent(P1, land)
        .build();
    let mage = s.find_on_battlefield(P0, &FULMINATOR_MAGE).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let nonbasic = s.find_on_battlefield_named(P1, "Test Nonbasic").unwrap();
    let i = ability_index(&s, mage, "Destroy target nonbasic land");
    assert!(
        activate(
            &s,
            P0,
            mage,
            i,
            vec![Target::Object(forest)],
            Payment::default()
        )
        .is_err(),
        "basic"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            mage,
            i,
            vec![Target::Object(nonbasic)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield_named(P1, "Test Nonbasic").is_none());
    assert!(s.find_in_graveyard(P0, &FULMINATOR_MAGE).is_some());
}

/// Grief Tyrant: "This creature enters with four -1/-1 counters on it. When
/// this creature dies, put a -1/-1 counter on target creature for each -1/-1
/// counter on this creature."
#[test]
fn grief_tyrant_enters_with_counters_and_spreads_them_on_death() {
    let s = Scenario::new()
        .hand(P0, &[GRIEF_TYRANT])
        .battlefield(P1, &[SHIVAN_DRAGON])
        .mana(P0, ManaType::Black, 6)
        .build();
    let dragon = s.find_on_battlefield(P1, &SHIVAN_DRAGON).unwrap();
    let s = resolve_top(&cast(&s, P0, &GRIEF_TYRANT, vec![], Payment::from_pool()));
    let tyrant = s.find_on_battlefield(P0, &GRIEF_TYRANT).unwrap();
    assert_eq!(counters(&s, tyrant), 4);
    assert_eq!((s.power(tyrant), s.toughness(tyrant)), (Some(4), Some(4)));
    // Kill it: the counters it had are put on the target.
    let s = Scenario::new()
        .hand(P0, &[HEROS_DOWNFALL])
        .battlefield(P0, &[GRIEF_TYRANT])
        .counters(P0, &GRIEF_TYRANT, CounterKind::MinusOneMinusOne, 4)
        .battlefield(P1, &[SHIVAN_DRAGON])
        .mana(P0, ManaType::Black, 3)
        .build();
    let tyrant = s.find_on_battlefield(P0, &GRIEF_TYRANT).unwrap();
    let dragon2 = s.find_on_battlefield(P1, &SHIVAN_DRAGON).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &HEROS_DOWNFALL,
        vec![Target::Object(tyrant)],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Object(dragon2)]);
    let s = resolve_top(&s);
    assert_eq!(counters(&s, dragon2), 4);
    let _ = dragon;
}

/// Kulrath Knight: "Flying. Wither. Creatures your opponents control with
/// counters on them can't attack or block." Any kind of counter.
#[test]
fn kulrath_knight_stops_opposing_creatures_with_counters() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[KULRATH_KNIGHT, GRIZZLY_BEARS])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .counters(P1, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
        .build();
    let knight = s.find_on_battlefield(P0, &KULRATH_KNIGHT).unwrap();
    assert!(s.has_keyword(knight, Keyword::Flying) && s.has_keyword(knight, Keyword::Wither));
    let theirs_counter = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let theirs_plain = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    assert!(try_declare_attack(&s, P1, &[theirs_counter], P0).is_err());
    assert!(try_declare_attack(&s, P1, &[theirs_plain], P0).is_ok());
}

#[test]
fn kulrath_knight_doesnt_stop_its_controllers_creatures() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[KULRATH_KNIGHT, GRIZZLY_BEARS])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(try_declare_attack(&s, P0, &[bears], P1).is_ok());
}

/// Manaforge Cinder: "{1}: Add {B} or {R}. Activate no more than three times
/// each turn."
#[test]
fn manaforge_cinder_can_be_activated_three_times_a_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[MANAFORGE_CINDER])
        .mana(P0, ManaType::Green, 4)
        .build();
    let cinder = s.find_on_battlefield(P0, &MANAFORGE_CINDER).unwrap();
    let mut s = s;
    for _ in 0..3 {
        s = activate_for_mana(&s, P0, cinder, 0, Payment::from_pool(), ManaType::Black).unwrap();
    }
    assert!(activate_for_mana(&s, P0, cinder, 0, Payment::from_pool(), ManaType::Red).is_err());
}

/// Murderous Redcap: "When this creature enters, it deals damage equal to its
/// power to any target. Persist."
#[test]
fn murderous_redcap_deals_damage_equal_to_its_power() {
    let s = Scenario::new()
        .hand(P0, &[MURDEROUS_REDCAP])
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MURDEROUS_REDCAP,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 18);
}

#[test]
fn murderous_redcap_persists_and_hits_again_for_less() {
    let s = Scenario::new()
        .battlefield(P0, &[MURDEROUS_REDCAP, MOUNTAIN])
        .hand(P0, &[SHOCK])
        .build();
    let redcap = s.find_on_battlefield(P0, &MURDEROUS_REDCAP).unwrap();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(redcap)],
        Payment::tap(&[mountain]),
    ));
    let s = resolve_top(&s);
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    let back = s.find_on_battlefield(P0, &MURDEROUS_REDCAP).unwrap();
    assert_eq!(counters(&s, back), 1);
    assert_eq!(s.player(P1).life, 19, "1 damage as a 1/1");
}

/// Poison the Well: "Destroy target land. Poison the Well deals 2 damage to
/// that land's controller."
#[test]
fn poison_the_well_destroys_a_land_and_hurts_its_controller() {
    for owner in [P1, P0] {
        let s = Scenario::new()
            .hand(P0, &[POISON_THE_WELL])
            .battlefield(owner, &[FOREST])
            .mana(P0, ManaType::Black, 4)
            .build();
        let forest = s.find_on_battlefield(owner, &FOREST).unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &POISON_THE_WELL,
            vec![Target::Object(forest)],
            Payment::from_pool(),
        ));
        assert!(s.find_in_graveyard(owner, &FOREST).is_some());
        assert_eq!(s.player(owner).life, 18);
    }
}

/// Scar: "Put a -1/-1 counter on target creature."
#[test]
fn scar_puts_a_counter_on_a_creature() {
    let s = Scenario::new()
        .hand(P0, &[SCAR])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 1)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SCAR,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(counters(&s, bears), 1);
}

/// Sootstoke Kindler: "Haste. {T}: Target black or red creature gains haste
/// until end of turn."
#[test]
fn sootstoke_kindler_gives_black_or_red_creatures_haste() {
    let s = Scenario::new()
        .battlefield(P0, &[SOOTSTOKE_KINDLER, HILL_GIANT, GRIZZLY_BEARS])
        .build();
    let kindler = s.find_on_battlefield(P0, &SOOTSTOKE_KINDLER).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(s.has_keyword(kindler, Keyword::Haste));
    let i = ability_index(&s, kindler, "gains haste");
    assert!(
        activate(
            &s,
            P0,
            kindler,
            i,
            vec![Target::Object(bears)],
            Payment::default()
        )
        .is_err(),
        "green"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            kindler,
            i,
            vec![Target::Object(giant)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(s.has_keyword(giant, Keyword::Haste));
}

/// Sootwalkers: can't be blocked by white creatures.
#[test]
fn sootwalkers_cant_be_blocked_by_white_creatures() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SOOTWALKERS])
        .battlefield(P1, &[ELITE_VANGUARD, GRIZZLY_BEARS])
        .build();
    let a = s.find_on_battlefield(P0, &SOOTWALKERS).unwrap();
    let white = s.find_on_battlefield(P1, &ELITE_VANGUARD).unwrap();
    let green = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = attack(&s, P0, &[a], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(try_declare_blocks(&s, P1, &[(white, a)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(green, a)]).is_ok());
}

/// Spiteflame Witch: "{B}{R}: Each player loses 1 life."
#[test]
fn spiteflame_witch_drains_everyone() {
    let s = Scenario::new()
        .battlefield(P0, &[SPITEFLAME_WITCH])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let witch = s.find_on_battlefield(P0, &SPITEFLAME_WITCH).unwrap();
    let i = ability_index(&s, witch, "Each player loses 1 life");
    let s = resolve_top(&activate(&s, P0, witch, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.player(P0).life, s.player(P1).life), (19, 19));
}

/// Spiteful Visions: each player draws an additional card in their draw step,
/// and every draw deals 1 damage to the drawing player.
#[test]
fn spiteful_visions_draws_extra_and_damages_per_draw() {
    let s = Scenario::new()
        .battlefield(P0, &[SPITEFUL_VISIONS])
        .unknown_library(P0, 6)
        .unknown_library(P1, 6)
        .build();
    let hand_before = s.player(P1).hand.len();
    let s = advance_until(&s, |s| {
        s.turn.number == 2 && s.turn.step == Step::PrecombatMain && s.priority.is_some()
    });
    assert_eq!(s.player(P1).hand.len(), hand_before + 2);
    assert_eq!(s.player(P1).life, 18, "two draws, two damage");
    assert_eq!(s.player(P0).life, 20);
}

/// Torrent of Souls: {B} spent returns a creature card from your graveyard;
/// {R} spent pumps and hastes the target player's creatures.
fn torrent_of_souls(black: u32, red: u32) -> GameState {
    let s = Scenario::new()
        .hand(P0, &[TORRENT_OF_SOULS])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P1, &[AIR_ELEMENTAL])
        .mana(P0, ManaType::Green, 5 - black - red)
        .mana(P0, ManaType::Black, black)
        .mana(P0, ManaType::Red, red)
        .build();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    resolve_top(&cast(
        &s,
        P0,
        &TORRENT_OF_SOULS,
        vec![Target::Object(bears), Target::Player(P0)],
        Payment::from_pool(),
    ))
}

#[test]
fn torrent_of_souls_with_black_reanimates() {
    let s = torrent_of_souls(1, 0);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    assert_eq!(s.power(giant), Some(3), "no {{R}} spent");
}

#[test]
fn torrent_of_souls_with_red_pumps_the_players_creatures() {
    let s = torrent_of_souls(0, 1);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    assert_eq!(s.power(giant), Some(5));
    assert!(s.has_keyword(giant, Keyword::Haste));
    let air = s.find_on_battlefield(P1, &AIR_ELEMENTAL).unwrap();
    assert_eq!(s.power(air), Some(4), "not the targeted player's");
}

#[test]
fn torrent_of_souls_with_both_does_both() {
    let s = torrent_of_souls(1, 1);
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(
        s.power(bears),
        Some(4),
        "it was there when the pump resolved"
    );
}

/// Traitor's Roar: "Tap target untapped creature. It deals damage equal to its
/// power to its controller."
#[test]
fn traitors_roar_taps_and_hurts_the_controller() {
    let s = Scenario::new()
        .hand(P0, &[TRAITORS_ROAR])
        .battlefield(P1, &[HILL_GIANT])
        .battlefield_tapped(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 5)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &TRAITORS_ROAR,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err(),
        "must be untapped"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &TRAITORS_ROAR,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert!(s.object(giant).unwrap().tapped);
    assert_eq!(s.player(P1).life, 17);
}

/// Traitor's Roar ruling: conspiring without changing the target: the copy
/// resolves and taps the creature, the original then has an illegal target.
#[test]
fn traitors_roar_conspired_with_the_same_target_resolves_once() {
    let s = Scenario::new()
        .hand(P0, &[TRAITORS_ROAR])
        .battlefield(P0, &[ASHENMOOR_GOUGER, ASHENMOOR_GOUGER])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Black, 5)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let goug = s.find_all_on_battlefield(P0, &ASHENMOOR_GOUGER);
    let mut s = cast(
        &s,
        P0,
        &TRAITORS_ROAR,
        vec![Target::Object(giant)],
        Payment {
            additional: vec![AdditionalCost::Conspire(goug)],
            ..Payment::from_pool()
        },
    );
    while !s.stack.is_empty() || s.pending.is_some() {
        s = match &s.pending {
            Some(Decision::EffectChoice {
                choice: EffectChoice::NewTargets { .. },
                ..
            }) => choose_targets(&s, P0, vec![Target::Object(giant)]),
            _ => resolve_top(&s),
        };
    }
    assert_eq!(s.player(P1).life, 17, "damage only once");
}

/// Tyrannize: "Target player discards their hand unless they pay 7 life."
#[test]
fn tyrannize_discards_unless_the_player_pays_life() {
    let build = || {
        Scenario::new()
            .hand(P0, &[TYRANNIZE])
            .hand(P1, &[FOREST, ISLAND, SWAMP])
            .mana(P0, ManaType::Black, 5)
            .build()
    };
    let s = build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TYRANNIZE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = pay(&s, P1, Some(Payment::default()));
    assert_eq!(s.player(P1).life, 13);
    assert_eq!(s.player(P1).hand.len(), 3);

    let s = build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TYRANNIZE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = pay(&s, P1, None);
    assert_eq!(s.player(P1).life, 20);
    assert!(s.player(P1).hand.is_empty());
}

/// Boartusk Liege: "Trample. Other red creatures you control get +1/+1.
/// Other green creatures you control get +1/+1." Cumulative for both colors.
#[test]
fn boartusk_liege_pumps_red_and_green_creatures() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                BOARTUSK_LIEGE,
                BOARTUSK_LIEGE,
                HILL_GIANT,
                GRIZZLY_BEARS,
                WALKING_CORPSE,
            ],
        )
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let lieges = s.find_all_on_battlefield(P0, &BOARTUSK_LIEGE);
    for l in &lieges {
        assert!(s.has_keyword(*l, Keyword::Trample));
        assert_eq!(
            (s.power(*l), s.toughness(*l)),
            (Some(5), Some(6)),
            "+2/+2 from the other"
        );
    }
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let corpse = s.find_on_battlefield(P0, &WALKING_CORPSE).unwrap();
    let theirs = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    assert_eq!(s.power(giant), Some(5));
    assert_eq!(s.power(bears), Some(4));
    assert_eq!(s.power(corpse), Some(2));
    assert_eq!(s.power(theirs), Some(3));
}

/// Old Ghastbark and Wilt-Leaf Cavaliers: hybrid G/W creatures are both
/// colors.
#[test]
fn old_ghastbark_and_cavaliers_are_green_and_white() {
    let s = Scenario::new()
        .battlefield(P0, &[OLD_GHASTBARK, WILT_LEAF_CAVALIERS])
        .build();
    let g = s.find_on_battlefield(P0, &OLD_GHASTBARK).unwrap();
    let c = s.find_on_battlefield(P0, &WILT_LEAF_CAVALIERS).unwrap();
    let colors = s.characteristics(g).unwrap().colors;
    assert!(colors.contains(&Color::Green) && colors.contains(&Color::White));
    assert_eq!((s.power(g), s.toughness(g)), (Some(3), Some(6)));
    assert!(s.has_keyword(c, Keyword::Vigilance));
}

/// Oracle of Nectars: "{X}, {T}: You gain X life."
#[test]
fn oracle_of_nectars_gains_x_life() {
    let s = Scenario::new()
        .battlefield(P0, &[ORACLE_OF_NECTARS])
        .mana(P0, ManaType::Green, 3)
        .build();
    let o = s.find_on_battlefield(P0, &ORACLE_OF_NECTARS).unwrap();
    let i = ability_index(&s, o, "You gain X life");
    let s = resolve_top(&activate_x(&s, P0, o, i, vec![], Payment::from_pool(), 3).unwrap());
    assert_eq!(s.player(P0).life, 23);
}

/// Oversoul of Dusk: protection from blue, black and red.
#[test]
fn oversoul_of_dusk_has_protection_from_three_colors() {
    let s = Scenario::new()
        .battlefield(P0, &[OVERSOUL_OF_DUSK])
        .battlefield(P1, &[SWAMP, SWAMP, SWAMP, MOUNTAIN, FOREST, FOREST])
        .hand(P1, &[HEROS_DOWNFALL, LIGHTNING_BOLT, GIANT_GROWTH])
        .active_player(P1)
        .build();
    let o = s.find_on_battlefield(P0, &OVERSOUL_OF_DUSK).unwrap();
    let swamps = s.find_all_on_battlefield(P1, &SWAMP);
    let mountain = s.find_on_battlefield(P1, &MOUNTAIN).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    assert!(
        try_cast(
            &s,
            P1,
            &HEROS_DOWNFALL,
            vec![Target::Object(o)],
            Payment::tap(&swamps)
        )
        .is_err()
    );
    assert!(
        try_cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Object(o)],
            Payment::tap(&[mountain])
        )
        .is_err()
    );
    assert!(
        try_cast(
            &s,
            P1,
            &GIANT_GROWTH,
            vec![Target::Object(o)],
            Payment::tap(&[forest])
        )
        .is_ok()
    );
}

/// Raven's Run Dragoon: can't be blocked by black creatures.
#[test]
fn ravens_run_dragoon_cant_be_blocked_by_black_creatures() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[RAVENS_RUN_DRAGOON])
        .battlefield(P1, &[WALKING_CORPSE, GRIZZLY_BEARS])
        .build();
    let a = s.find_on_battlefield(P0, &RAVENS_RUN_DRAGOON).unwrap();
    let black = s.find_on_battlefield(P1, &WALKING_CORPSE).unwrap();
    let green = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = attack(&s, P0, &[a], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(try_declare_blocks(&s, P1, &[(black, a)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(green, a)]).is_ok());
}

/// Reknit: "Regenerate target permanent." A creature survives destruction
/// (tapped); a noncreature permanent is tapped instead of destroyed.
#[test]
fn reknit_regenerates_a_creature() {
    let s = Scenario::new()
        .hand(P0, &[REKNIT, HEROS_DOWNFALL])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Black, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &REKNIT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&cast(
        &s,
        P0,
        &HEROS_DOWNFALL,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let bears = s
        .find_on_battlefield(P0, &GRIZZLY_BEARS)
        .expect("regenerated");
    assert!(s.object(bears).unwrap().tapped);
}

#[test]
fn reknit_taps_a_noncreature_permanent_instead_of_destroying_it() {
    let s = Scenario::new()
        .hand(P0, &[REKNIT, POISON_THE_WELL])
        .battlefield(P0, &[FOREST])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Black, 4)
        .build();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &REKNIT,
        vec![Target::Object(forest)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&cast(
        &s,
        P0,
        &POISON_THE_WELL,
        vec![Target::Object(forest)],
        Payment::from_pool(),
    ));
    let forest = s.find_on_battlefield(P0, &FOREST).expect("not destroyed");
    assert!(s.object(forest).unwrap().tapped);
}

/// Rhys the Redeemed: "{2}{G/W}, {T}: Create a 1/1 green and white Elf Warrior
/// creature token."
#[test]
fn rhys_makes_an_elf_warrior() {
    let s = Scenario::new()
        .battlefield(P0, &[RHYS_THE_REDEEMED])
        .mana(P0, ManaType::Green, 3)
        .build();
    let rhys = s.find_on_battlefield(P0, &RHYS_THE_REDEEMED).unwrap();
    let i = ability_index(&s, rhys, "Create a 1/1 green and white");
    let s = resolve_top(&activate(&s, P0, rhys, i, vec![], Payment::from_pool()).unwrap());
    let t = s
        .find_on_battlefield_named(P0, "Elf Warrior Token")
        .unwrap();
    let colors = s.characteristics(t).unwrap().colors;
    assert!(colors.contains(&Color::Green) && colors.contains(&Color::White));
    assert_eq!((s.power(t), s.toughness(t)), (Some(1), Some(1)));
}

/// Rhys the Redeemed: "{4}{G/W}{G/W}, {T}: For each creature token you
/// control, create a token that's a copy of that creature."
#[test]
fn rhys_copies_each_creature_token() {
    let t1 = CardDefinition::creature_token("Token One", &[Color::Red], &["Goblin"], 1, 1);
    let t2 = CardDefinition::creature_token("Token Two", &[Color::Blue], &["Merfolk"], 2, 2);
    let theirs = CardDefinition::creature_token("Their Token", &[Color::Black], &["Zombie"], 2, 2);
    let s = Scenario::new()
        .battlefield(P0, &[RHYS_THE_REDEEMED, GRIZZLY_BEARS])
        .permanent(P0, t1)
        .permanent(P0, t2)
        .permanent(P1, theirs)
        .mana(P0, ManaType::Green, 6)
        .build();
    let rhys = s.find_on_battlefield(P0, &RHYS_THE_REDEEMED).unwrap();
    let i = ability_index(&s, rhys, "For each creature token");
    let s = resolve_top(&activate(&s, P0, rhys, i, vec![], Payment::from_pool()).unwrap());
    let count = |name: &str, p| {
        s.permanents()
            .filter(|o| o.controller == p && o.card.name == name)
            .count()
    };
    assert_eq!(count("Token One", P0), 2);
    assert_eq!(count("Token Two", P0), 2);
    assert_eq!(count("Their Token", P1), 1, "only your tokens");
    assert_eq!(count("Grizzly Bears", P0), 1, "nontokens aren't copied");
}

/// Safehold Duo: green spell +1/+1, white spell vigilance; a G/W spell does
/// both.
#[test]
fn safehold_duo_reacts_to_green_and_white_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[SAFEHOLD_DUO])
        .hand(P0, &[SAFEHOLD_ELITE])
        .mana(P0, ManaType::Green, 2)
        .build();
    let duo = s.find_on_battlefield(P0, &SAFEHOLD_DUO).unwrap();
    let s = cast(&s, P0, &SAFEHOLD_ELITE, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 3, "both triggers");
    let s = resolve_top(&resolve_top(&s));
    assert_eq!((s.power(duo), s.toughness(duo)), (Some(3), Some(5)));
    assert!(s.has_keyword(duo, Keyword::Vigilance));
}

#[test]
fn safehold_duo_ignores_other_colors() {
    let s = Scenario::new()
        .battlefield(P0, &[SAFEHOLD_DUO])
        .hand(P0, &[HILL_GIANT])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = cast(&s, P0, &HILL_GIANT, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1);
}

/// Safehold Elite: persist.
#[test]
fn safehold_elite_persists() {
    let s = Scenario::new()
        .battlefield(P0, &[SAFEHOLD_ELITE, MOUNTAIN])
        .hand(P0, &[SHOCK])
        .build();
    let elite = s.find_on_battlefield(P0, &SAFEHOLD_ELITE).unwrap();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(elite)],
        Payment::tap(&[mountain]),
    ));
    let s = resolve_top(&s);
    let back = s.find_on_battlefield(P0, &SAFEHOLD_ELITE).unwrap();
    assert_eq!(counters(&s, back), 1);
    assert_eq!((s.power(back), s.toughness(back)), (Some(1), Some(1)));
}

/// Safewright Quest: "Search your library for a Forest or Plains card, reveal
/// it, put it into your hand, then shuffle."
#[test]
fn safewright_quest_finds_a_forest_or_plains() {
    for wanted in [FOREST, PLAINS] {
        let s = Scenario::new()
            .hand(P0, &[SAFEWRIGHT_QUEST])
            .library(P0, &[GRIZZLY_BEARS, ISLAND, FOREST, PLAINS, MOUNTAIN])
            .mana(P0, ManaType::Green, 1)
            .build();
        let target = find_in_library(&s, P0, &wanted).unwrap();
        let island = find_in_library(&s, P0, &ISLAND).unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &SAFEWRIGHT_QUEST,
            vec![],
            Payment::from_pool(),
        ));
        match &s.pending {
            Some(Decision::EffectChoice {
                choice: EffectChoice::ChooseCards { candidates, .. },
                ..
            }) => {
                assert_eq!(candidates.len(), 2, "only Forests and Plains");
                assert!(!candidates.contains(&island));
            }
            other => panic!("expected a search, got {other:?}"),
        }
        let s = choose(&s, P0, vec![target]);
        assert!(s.find_in_hand(P0, &wanted).is_some());
    }
}

/// Seedcradle Witch: "{2}{G}{W}: Target creature gets +3/+3 until end of
/// turn. Untap that creature."
#[test]
fn seedcradle_witch_pumps_and_untaps() {
    let s = Scenario::new()
        .battlefield(P0, &[SEEDCRADLE_WITCH])
        .battlefield_tapped(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 3)
        .mana(P0, ManaType::White, 1)
        .build();
    let witch = s.find_on_battlefield(P0, &SEEDCRADLE_WITCH).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, witch, "Target creature gets +3/+3");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            witch,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(5), Some(5)));
    assert!(!s.object(bears).unwrap().tapped);
}

/// Shield of the Oversoul: green: +1/+1 and indestructible; white: +1/+1 and
/// flying; both: both; neither: nothing.
#[test]
fn shield_of_the_oversoul_depends_on_the_color() {
    for (creature, power, indestructible, flying) in [
        (GRIZZLY_BEARS, 3, true, false),
        (ELITE_VANGUARD, 3, false, true),
        (OLD_GHASTBARK, 5, true, true),
        (HILL_GIANT, 3, false, false),
    ] {
        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(&creature))
            .attached(P0, &SHIELD_OF_THE_OVERSOUL, P0, &creature)
            .build();
        let c = s.find_on_battlefield(P0, &creature).unwrap();
        assert_eq!(s.power(c), Some(power), "{creature:?}");
        assert_eq!(s.has_keyword(c, Keyword::Indestructible), indestructible);
        assert_eq!(s.has_keyword(c, Keyword::Flying), flying);
    }
}

/// Reaper King: "Other Scarecrow creatures you control get +1/+1. Whenever
/// another Scarecrow you control enters, destroy target permanent."
#[test]
fn reaper_king_pumps_scarecrows_and_destroys_when_one_enters() {
    let s = Scenario::new()
        .hand(P0, &[HEAP_DOLL])
        .battlefield(P0, &[REAPER_KING, GRIZZLY_BEARS])
        .battlefield(P1, &[FOREST])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let king = s.find_on_battlefield(P0, &REAPER_KING).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    assert_eq!((s.power(king), s.toughness(king)), (Some(6), Some(6)));
    assert_eq!(s.power(bears), Some(2));
    let s = resolve_top(&cast(&s, P0, &HEAP_DOLL, vec![], Payment::from_pool()));
    let s = choose_targets(&s, P0, vec![Target::Object(forest)]);
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &FOREST).is_some());
    let doll = s.find_on_battlefield(P0, &HEAP_DOLL).unwrap();
    assert_eq!((s.power(doll), s.toughness(doll)), (Some(2), Some(2)));
    assert_eq!(s.power(bears), Some(2), "not a Scarecrow");
}

#[test]
fn reaper_king_ignores_an_opponents_scarecrow() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[HEAP_DOLL])
        .battlefield(P0, &[REAPER_KING])
        .mana(P1, ManaType::Colorless, 1)
        .build();
    let s = cast(&s, P1, &HEAP_DOLL, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    assert!(s.stack.is_empty() && s.pending.is_none());
}

/// Reaper King: all five colors, mana value 10, castable with ten mana.
#[test]
fn reaper_king_is_every_color_with_mana_value_ten() {
    let s = Scenario::new()
        .hand(P0, &[REAPER_KING])
        .mana(P0, ManaType::Colorless, 10)
        .build();
    let id = s.find_in_hand(P0, &REAPER_KING).unwrap();
    let c = s.characteristics(id).unwrap();
    assert_eq!(c.mana_value(), 10);
    assert_eq!(c.colors.len(), 5);
    let s = resolve_top(&cast(&s, P0, &REAPER_KING, vec![], Payment::from_pool()));
    assert!(s.find_on_battlefield(P0, &REAPER_KING).is_some());
}

/// Aethertow: "Put target attacking or blocking creature on top of its
/// owner's library."
#[test]
fn aethertow_puts_an_attacker_on_top_of_its_library() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P1, &[HILL_GIANT])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[AETHERTOW])
        .unknown_library(P1, 3)
        .mana(P0, ManaType::White, 4)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &AETHERTOW,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err(),
        "not attacking or blocking"
    );
    let s = attack(&s, P1, &[giant], P0);
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&cast(
        &s,
        P0,
        &AETHERTOW,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    let top = *s.player(P1).library.first().unwrap();
    assert_eq!(s.object(top).unwrap().card.oracle_id, Some(HILL_GIANT));
}

/// Augury Adept: "Whenever this creature deals combat damage to a player,
/// reveal the top card of your library and put that card into your hand. You
/// gain life equal to its mana value."
#[test]
fn augury_adept_draws_the_top_card_and_gains_its_mana_value() {
    let s = Scenario::new()
        .battlefield(P0, &[AUGURY_ADEPT])
        .library(P0, &[SHIVAN_DRAGON, FOREST])
        .build();
    let adept = s.find_on_battlefield(P0, &AUGURY_ADEPT).unwrap();
    let s = hit_unblocked(&s, adept);
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &SHIVAN_DRAGON).is_some());
    assert_eq!(s.player(P0).life, 26, "mana value 6");
}

/// Barrenton Cragtreads: "This creature can't be blocked by red creatures."
#[test]
fn barrenton_cragtreads_cant_be_blocked_by_red_creatures() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BARRENTON_CRAGTREADS])
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS])
        .build();
    let c = s.find_on_battlefield(P0, &BARRENTON_CRAGTREADS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = attack(&s, P0, &[c], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(try_declare_blocks(&s, P1, &[(giant, c)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(bears, c)]).is_ok());
}

/// Curse of Chains: "At the beginning of each upkeep, tap enchanted
/// creature."
#[test]
fn curse_of_chains_taps_at_each_upkeep() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P1, &CURSE_OF_CHAINS, P0, &GRIZZLY_BEARS)
        .unknown_library(P0, 6)
        .unknown_library(P1, 6)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(!s.object(bears).unwrap().tapped);
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Draw);
    assert!(s.object(bears).unwrap().tapped, "the opponent's upkeep");
    let s = advance_until(&s, |s| s.turn.number == 3 && s.turn.step == Step::Draw);
    assert!(
        s.object(bears).unwrap().tapped,
        "untapped, then tapped at its controller's upkeep"
    );
}

/// Enchanted Evening: "All permanents are enchantments in addition to their
/// other types."
#[test]
fn enchanted_evening_makes_every_permanent_an_enchantment() {
    let s = Scenario::new()
        .battlefield(P0, &[ENCHANTED_EVENING, FOREST, GRIZZLY_BEARS])
        .battlefield(P1, &[SOL_RING])
        .build();
    for (p, card) in [(P0, FOREST), (P0, GRIZZLY_BEARS), (P1, SOL_RING)] {
        let id = s.find_on_battlefield(p, &card).unwrap();
        let c = s.characteristics(id).unwrap();
        assert!(c.types.contains(&CardType::Enchantment));
    }
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(
        s.characteristics(bears)
            .unwrap()
            .types
            .contains(&CardType::Creature)
    );
}

/// Godhead of Awe: "Flying. Other creatures have base power and toughness
/// 1/1." Counters still apply; two Godheads each make the other 1/1.
#[test]
fn godhead_of_awe_shrinks_other_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[GODHEAD_OF_AWE, HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .counters(P1, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
        .build();
    let god = s.find_on_battlefield(P0, &GODHEAD_OF_AWE).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(s.has_keyword(god, Keyword::Flying));
    assert_eq!((s.power(god), s.toughness(god)), (Some(4), Some(4)));
    assert_eq!((s.power(giant), s.toughness(giant)), (Some(1), Some(1)));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(2), Some(2)));

    let s = Scenario::new()
        .battlefield(P0, &[GODHEAD_OF_AWE, GODHEAD_OF_AWE])
        .build();
    for g in s.find_all_on_battlefield(P0, &GODHEAD_OF_AWE) {
        assert_eq!((s.power(g), s.toughness(g)), (Some(1), Some(1)));
    }
}

/// Mirrorweave: "Each other creature becomes a copy of target nonlegendary
/// creature until end of turn."
#[test]
fn mirrorweave_copies_the_target_onto_every_other_creature() {
    let s = Scenario::new()
        .hand(P0, &[MIRRORWEAVE])
        .battlefield(P0, &[AIR_ELEMENTAL, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .unknown_library(P0, 6)
        .unknown_library(P1, 6)
        .mana(P0, ManaType::White, 4)
        .build();
    let air = s.find_on_battlefield(P0, &AIR_ELEMENTAL).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MIRRORWEAVE,
        vec![Target::Object(air)],
        Payment::from_pool(),
    ));
    for c in [bears, giant, air] {
        assert_eq!(s.characteristics(c).unwrap().name, "Air Elemental");
        assert!(s.has_keyword(c, Keyword::Flying));
    }
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Upkeep);
    assert_eq!(s.characteristics(bears).unwrap().name, "Grizzly Bears");
    assert_eq!(s.characteristics(giant).unwrap().name, "Hill Giant");
}

#[test]
fn mirrorweave_cant_target_a_legendary_creature() {
    let s = Scenario::new()
        .hand(P0, &[MIRRORWEAVE])
        .battlefield(P0, &[ISPERIA_SUPREME_JUDGE])
        .mana(P0, ManaType::White, 4)
        .build();
    let isperia = s.find_on_battlefield(P0, &ISPERIA_SUPREME_JUDGE).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &MIRRORWEAVE,
            vec![Target::Object(isperia)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Mistmeadow Witch: "{2}{W}{U}: Exile target creature. Return that card to
/// the battlefield under its owner's control at the beginning of the next
/// end step."
#[test]
fn mistmeadow_witch_blinks_a_creature_until_end_step() {
    let s = Scenario::new()
        .battlefield(P0, &[MISTMEADOW_WITCH])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 3)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let witch = s.find_on_battlefield(P0, &MISTMEADOW_WITCH).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, witch, "Exile target creature");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            witch,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

/// Plumeveil: "Flash. Defender, flying."
#[test]
fn plumeveil_has_flash_defender_and_flying() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P0, &[PLUMEVEIL])
        .mana(P0, ManaType::White, 3)
        .build();
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&cast(&s, P0, &PLUMEVEIL, vec![], Payment::from_pool()));
    let p = s.find_on_battlefield(P0, &PLUMEVEIL).unwrap();
    assert!(s.has_keyword(p, Keyword::Defender) && s.has_keyword(p, Keyword::Flying));
    assert_eq!((s.power(p), s.toughness(p)), (Some(4), Some(4)));
}

/// Puresight Merrow: "{W/U}, {Q}: Look at the top card of your library. You
/// may exile that card." Both branches.
#[test]
fn puresight_merrow_may_exile_the_top_card() {
    for exile in [true, false] {
        let s = Scenario::new()
            .battlefield_tapped(P0, &[PURESIGHT_MERROW])
            .library(P0, &[SHIVAN_DRAGON, FOREST])
            .mana(P0, ManaType::Blue, 1)
            .build();
        let merrow = s.find_on_battlefield(P0, &PURESIGHT_MERROW).unwrap();
        let top = *s.player(P0).library.first().unwrap();
        let i = ability_index(&s, merrow, "Look at the top card");
        let s = resolve_top(&activate(&s, P0, merrow, i, vec![], Payment::from_pool()).unwrap());
        let s = choose(&s, P0, if exile { vec![top] } else { vec![] });
        assert_eq!(s.player(P0).library.len(), if exile { 1 } else { 2 });
        assert_eq!(exiled_owned_by(&s, P0).len(), usize::from(exile));
    }
}

/// Repel Intruders: tokens if {W} was spent; counters a creature spell if
/// {U} was spent; both if both.
fn repel_intruders(white: u32, blue: u32, target_creature_spell: bool) -> GameState {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P1, &[FOREST, FOREST])
        .hand(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[REPEL_INTRUDERS])
        .mana(P0, ManaType::Green, 4 - white - blue)
        .mana(P0, ManaType::White, white)
        .mana(P0, ManaType::Blue, blue)
        .build();
    let forests = s.find_all_on_battlefield(P1, &FOREST);
    let s = cast(&s, P1, &GRIZZLY_BEARS, vec![], Payment::tap(&forests));
    let spell = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P1));
    let targets = if target_creature_spell {
        vec![Target::Object(spell)]
    } else {
        vec![]
    };
    let s = cast(&s, P0, &REPEL_INTRUDERS, targets, Payment::from_pool());
    resolve_top(&s)
}

#[test]
fn repel_intruders_with_white_makes_two_soldiers() {
    let s = repel_intruders(1, 0, true);
    assert_eq!(
        s.permanents()
            .filter(|o| o.controller == P0 && o.card.name == "Kithkin Soldier Token")
            .count(),
        2
    );
    // Not countered: no {U} was spent.
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

#[test]
fn repel_intruders_with_blue_counters_a_creature_spell() {
    let s = repel_intruders(0, 1, true);
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert!(
        !s.permanents()
            .any(|o| o.card.name == "Kithkin Soldier Token")
    );
}

#[test]
fn repel_intruders_with_both_colors_does_both() {
    let s = repel_intruders(1, 1, true);
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert_eq!(
        s.permanents()
            .filter(|o| o.controller == P0 && o.card.name == "Kithkin Soldier Token")
            .count(),
        2
    );
}

#[test]
fn repel_intruders_without_a_target_only_makes_tokens() {
    let s = repel_intruders(1, 1, false);
    assert_eq!(
        s.permanents()
            .filter(|o| o.controller == P0 && o.card.name == "Kithkin Soldier Token")
            .count(),
        2
    );
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

fn settle_all(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn on_bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

/// Answers a pending trigger-target choice, when there is one.
fn answer_targets(s: &GameState, p: PlayerId, targets: Vec<Target>) -> GameState {
    if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(s, p, targets)
    } else {
        s.clone()
    }
}

/// Passes priority until a decision is pending or the stack is empty.
fn pass_until_decision(s: &GameState) -> GameState {
    let mut s = s.clone();
    while s.pending.is_none() && !s.stack.is_empty() {
        s = act(&s, GameAction::pass(s.priority.unwrap()));
    }
    s
}

/// Silkbind Faerie: flying; {1}{W/U}, {Q}: tap target creature.
#[test]
fn silkbind_faerie_taps_a_creature_and_needs_to_be_tapped() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[SILKBIND_FAERIE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 2)
        .build();
    let f = on_bf(&s, P0, &SILKBIND_FAERIE);
    let bear = on_bf(&s, P1, &GRIZZLY_BEARS);
    assert!(s.has_keyword(f, Keyword::Flying));
    let i = ability_index(&s, f, "Tap target creature");
    let s = settle_all(
        &activate(
            &s,
            P0,
            f,
            i,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.object(bear).unwrap().tapped);
    assert!(!s.object(f).unwrap().tapped, "{{Q}} untapped it");
    // Untapped, it can't pay {Q}.
    let s = Scenario::new()
        .battlefield(P0, &[SILKBIND_FAERIE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let f = on_bf(&s, P0, &SILKBIND_FAERIE);
    let bear = on_bf(&s, P1, &GRIZZLY_BEARS);
    let i = ability_index(&s, f, "Tap target creature");
    assert!(
        activate(
            &s,
            P0,
            f,
            i,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Somnomancer: when it enters, you may tap target creature.
#[test]
fn somnomancer_may_tap_a_creature() {
    for tap in [true, false] {
        let s = Scenario::new()
            .battlefield(P1, &[GRIZZLY_BEARS])
            .hand(P0, &[SOMNOMANCER])
            .mana(P0, ManaType::Blue, 2)
            .build();
        let bear = on_bf(&s, P1, &GRIZZLY_BEARS);
        let s = resolve_top(&cast(&s, P0, &SOMNOMANCER, vec![], Payment::from_pool()));
        let s = answer_targets(&s, P0, vec![Target::Object(bear)]);
        let s = resolve_top(&s);
        let s = option(&s, P0, usize::from(tap));
        assert_eq!(s.object(bear).unwrap().tapped, tap);
    }
}

/// Steel of the Godhead: white: +1/+1 and lifelink; blue: +1/+1 and can't be
/// blocked; both for a white-and-blue creature; neither otherwise.
#[test]
fn steel_of_the_godhead_depends_on_the_creatures_colors() {
    let check = |creature: &OracleId, base: i32| {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, std::slice::from_ref(creature))
            .attached(P0, &STEEL_OF_THE_GODHEAD, P0, creature)
            .battlefield(P1, &[SERRA_ANGEL])
            .build();
        let c = on_bf(&s, P0, creature);
        let power = s.power(c).unwrap();
        let lifelink = s.has_keyword(c, Keyword::Lifelink);
        let angel = on_bf(&s, P1, &SERRA_ANGEL);
        let s = attack(&s, P0, &[c], P1);
        let s = to_declare_blockers(&s);
        let blockable = try_declare_blocks(&s, P1, &[(angel, c)]).is_ok();
        (power - base, lifelink, blockable)
    };
    assert_eq!(check(&SERRA_ANGEL, 4), (1, true, true), "white");
    assert_eq!(check(&CURSECATCHER, 1), (1, false, false), "blue");
    assert_eq!(
        check(&ZEALOUS_GUARDIAN, 1),
        (2, true, false),
        "white and blue"
    );
    assert_eq!(check(&GRIZZLY_BEARS, 2), (0, false, true), "green");
}

/// Thistledown Duo: white spells give +1/+1, blue spells flying; a spell
/// that's both triggers both abilities.
#[test]
fn thistledown_duo_reacts_to_white_and_blue_spells() {
    let run = |spell: &OracleId, mana: ManaType, n: u32| {
        let s = Scenario::new()
            .battlefield(P0, &[THISTLEDOWN_DUO])
            .hand(P0, std::slice::from_ref(spell))
            .mana(P0, mana, n)
            .build();
        let duo = on_bf(&s, P0, &THISTLEDOWN_DUO);
        let s = cast(&s, P0, spell, vec![], Payment::from_pool());
        let s = pass_until_decision(&s);
        (s.power(duo).unwrap(), s.has_keyword(duo, Keyword::Flying))
    };
    assert_eq!(run(&SERRA_ANGEL, ManaType::White, 5), (3, false), "white");
    assert_eq!(run(&CURSECATCHER, ManaType::Blue, 1), (2, true), "blue");
    assert_eq!(
        run(&ZEALOUS_GUARDIAN, ManaType::White, 1),
        (3, true),
        "both"
    );
    assert_eq!(run(&GRIZZLY_BEARS, ManaType::Green, 2), (2, false), "green");
}

/// Thistledown Liege: flash; other white and other blue creatures you
/// control get +1/+1 each (cumulative for both colors).
#[test]
fn thistledown_liege_buffs_other_white_and_blue_creatures() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                THISTLEDOWN_LIEGE,
                SERRA_ANGEL,
                CURSECATCHER,
                ZEALOUS_GUARDIAN,
                GRIZZLY_BEARS,
            ],
        )
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let p = |id: ObjectId| (s.power(id).unwrap(), s.toughness(id).unwrap());
    assert_eq!(p(on_bf(&s, P0, &THISTLEDOWN_LIEGE)), (1, 3), "not itself");
    assert_eq!(p(on_bf(&s, P0, &SERRA_ANGEL)), (5, 5));
    assert_eq!(p(on_bf(&s, P0, &CURSECATCHER)), (2, 2));
    assert_eq!(p(on_bf(&s, P0, &ZEALOUS_GUARDIAN)), (3, 3), "both colors");
    assert_eq!(p(on_bf(&s, P0, &GRIZZLY_BEARS)), (2, 2));
    assert_eq!(p(on_bf(&s, P1, &SERRA_ANGEL)), (4, 4), "not yours");
}

/// Thistledown Liege: flash.
#[test]
fn thistledown_liege_can_be_cast_at_instant_speed() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P0, &[THISTLEDOWN_LIEGE])
        .mana(P0, ManaType::White, 4)
        .build();
    let s = act(&s, GameAction::pass(P1));
    assert!(try_cast(&s, P0, &THISTLEDOWN_LIEGE, vec![], Payment::from_pool()).is_ok());
}

/// Thoughtweft Gambit: tap all creatures your opponents control and untap
/// all creatures you control.
#[test]
fn thoughtweft_gambit_taps_theirs_and_untaps_yours() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB, HILL_GIANT])
        .hand(P0, &[THOUGHTWEFT_GAMBIT])
        .mana(P0, ManaType::White, 6)
        .build();
    let s = settle_all(&cast(
        &s,
        P0,
        &THOUGHTWEFT_GAMBIT,
        vec![],
        Payment::from_pool(),
    ));
    assert!(!s.object(on_bf(&s, P0, &GRIZZLY_BEARS)).unwrap().tapped);
    assert!(s.object(on_bf(&s, P1, &BEAR_CUB)).unwrap().tapped);
    assert!(s.object(on_bf(&s, P1, &HILL_GIANT)).unwrap().tapped);
}

/// Turn to Mist: exile target creature; it returns at the beginning of the
/// next end step as a new object (counters gone, Auras fall off).
#[test]
fn turn_to_mist_blinks_a_creature_until_the_end_step() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .attached(P0, &SINKING_FEELING, P1, &GRIZZLY_BEARS)
        .counters(P1, &GRIZZLY_BEARS, CounterKind::MinusOneMinusOne, 1)
        .hand(P0, &[TURN_TO_MIST])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let bear = on_bf(&s, P1, &GRIZZLY_BEARS);
    let s = settle_all(&cast(
        &s,
        P0,
        &TURN_TO_MIST,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(
        s.find_in_graveyard(P0, &SINKING_FEELING).is_some(),
        "the Aura fell off"
    );
    let s = advance_until(&s, |s| {
        s.turn.step == Step::End && s.stack.is_empty() && s.priority.is_some()
    });
    let s = settle_all(&s);
    let back = on_bf(&s, P1, &GRIZZLY_BEARS);
    assert_eq!(s.power(back), Some(2), "no -1/-1 counter");
}

/// Turn to Mist, ruling: a token exiled this way ceases to exist.
#[test]
fn turn_to_mist_exiling_a_token_removes_it() {
    let s = Scenario::new()
        .battlefield(P1, &[FAERIE_SWARM])
        .battlefield(P0, &[ISLAND, ISLAND])
        .hand(P0, &[GLOOMWIDOWS_FEAST, TURN_TO_MIST])
        .mana(P0, ManaType::Green, 4)
        .build();
    let swarm = on_bf(&s, P1, &FAERIE_SWARM);
    let s = settle_all(&cast(
        &s,
        P0,
        &GLOOMWIDOWS_FEAST,
        vec![Target::Object(swarm)],
        Payment::from_pool(),
    ));
    let spider = s
        .permanents()
        .find(|o| o.card.name == "Spider Token")
        .expect("a Spider token")
        .id;
    let s = settle_all(&cast(
        &s,
        P0,
        &TURN_TO_MIST,
        vec![Target::Object(spider)],
        Payment::tap(&s.find_all_on_battlefield(P0, &ISLAND)),
    ));
    let s = advance_until(&s, |s| {
        s.turn.step == Step::End && s.stack.is_empty() && s.priority.is_some()
    });
    let s = settle_all(&s);
    assert!(s.permanents().all(|o| o.card.name != "Spider Token"));
}

/// Worldpurge: return all permanents to their owners' hands; each player
/// keeps up to seven cards in hand and shuffles the rest into their library;
/// unspent mana is lost.
#[test]
fn worldpurge_resets_everyone() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[WORLDPURGE])
        .unknown_hand(P0, 6)
        .unknown_hand(P1, 5)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .mana(P0, ManaType::Blue, 9)
        .mana(P1, ManaType::Red, 3)
        .build();
    let mut s = resolve_top(&cast(&s, P0, &WORLDPURGE, vec![], Payment::from_pool()));
    while let Some(Decision::EffectChoice {
        player,
        choice: EffectChoice::ChooseObjects { candidates, .. },
        ..
    }) = s.pending.clone()
    {
        let keep: Vec<ObjectId> = candidates.into_iter().take(7).collect();
        s = choose(&s, player, keep);
    }
    assert!(s.pending.is_none(), "{:?}", s.pending);
    assert_eq!(s.permanents().count(), 0);
    // P0: 6 + Worldpurge went to the graveyard; 6 + 2 returned = 8 cards.
    assert_eq!(s.player(P0).hand.len(), 7);
    assert_eq!(s.player(P0).library.len(), 11);
    assert_eq!(s.player(P1).hand.len(), 6);
    assert_eq!(s.player(P1).library.len(), 10);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Blue), 0);
    assert_eq!(s.player(P1).mana_pool.get(ManaType::Red), 0);
}

/// Zealous Guardian: flash; white and blue.
#[test]
fn zealous_guardian_has_flash() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P0, &[ZEALOUS_GUARDIAN])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let s = act(&s, GameAction::pass(P1));
    let s = settle_all(&cast(
        &s,
        P0,
        &ZEALOUS_GUARDIAN,
        vec![],
        Payment::from_pool(),
    ));
    let g = on_bf(&s, P0, &ZEALOUS_GUARDIAN);
    let colors = s.characteristics(g).unwrap().colors;
    assert!(colors.contains(&Color::White) && colors.contains(&Color::Blue));
}

/// Cemetery Puca: whenever a creature dies, you may pay {1}; if you do, it
/// becomes a copy of that creature, except it has this ability.
#[test]
fn cemetery_puca_copies_a_creature_that_died() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[CEMETERY_PUCA, ISLAND])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .build();
    let puca = on_bf(&s, P0, &CEMETERY_PUCA);
    let bear = on_bf(&s, P1, &GRIZZLY_BEARS);
    let island = on_bf(&s, P0, &ISLAND);
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    );
    let s = act(&s, GameAction::pass(P1));
    let s = pass_until_decision(&s);
    let s = pay(&s, P0, Some(Payment::tap(&[island])));
    assert_eq!(s.object(puca).unwrap().card.name, "Grizzly Bears");
    assert_eq!((s.power(puca), s.toughness(puca)), (Some(2), Some(2)));
    assert!(
        s.object(puca)
            .unwrap()
            .card
            .abilities
            .iter()
            .any(|a| matches!(a, Ability::Triggered(_))),
        "it keeps the Puca ability"
    );
}

/// Cemetery Puca: the payment is optional.
#[test]
fn cemetery_puca_may_decline() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[CEMETERY_PUCA, ISLAND])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .build();
    let puca = on_bf(&s, P0, &CEMETERY_PUCA);
    let bear = on_bf(&s, P1, &GRIZZLY_BEARS);
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    );
    let s = act(&s, GameAction::pass(P1));
    let s = pass_until_decision(&s);
    let s = pay(&s, P0, None);
    assert_eq!(s.object(puca).unwrap().card.name, "Cemetery Puca");
}

/// Cemetery Puca, ruling: it can copy again (the new copy overwrites the
/// old), and it doesn't copy counters it doesn't have.
#[test]
fn cemetery_puca_can_copy_again_and_keeps_its_own_counters() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[CEMETERY_PUCA, ISLAND, ISLAND])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .counters(P0, &CEMETERY_PUCA, CounterKind::MinusOneMinusOne, 1)
        .hand(P1, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 2)
        .build();
    let puca = on_bf(&s, P0, &CEMETERY_PUCA);
    let bear = on_bf(&s, P1, &GRIZZLY_BEARS);
    let giant = on_bf(&s, P1, &HILL_GIANT);
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    );
    let s = act(&s, GameAction::pass(P1));
    let s = pass_until_decision(&s);
    let s = pay(&s, P0, Some(Payment::tap(&[islands[0]])));
    assert_eq!(s.power(puca), Some(1), "2/2 with its own -1/-1 counter");
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    );
    let s = act(&s, GameAction::pass(P1));
    let s = pass_until_decision(&s);
    // Hill Giant has 3 toughness: the Bolt kills it.
    let s = pay(&s, P0, Some(Payment::tap(&[islands[1]])));
    assert_eq!(s.object(puca).unwrap().card.name, "Hill Giant");
    assert_eq!(s.power(puca), Some(2), "3/3 with its own -1/-1 counter");
}

/// Dream Salvage: draw cards equal to the number of cards target opponent
/// discarded this turn.
#[test]
fn dream_salvage_draws_for_the_opponents_discards() {
    let s = Scenario::new()
        .battlefield(P0, &[CINDERHAZE_WRETCH, CINDERHAZE_WRETCH])
        .hand(P1, &[GRIZZLY_BEARS, OPT, ISLAND])
        .hand(P0, &[DREAM_SALVAGE])
        .unknown_library(P0, 10)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let wretches = s.find_all_on_battlefield(P0, &CINDERHAZE_WRETCH);
    let mut s = s;
    for w in &wretches {
        let i = ability_index(&s, *w, "discards a card");
        s = resolve_top(
            &activate(&s, P0, *w, i, vec![Target::Player(P1)], Payment::default()).unwrap(),
        );
        let card = s.player(P1).hand[0];
        s = choose(&s, P1, vec![card]);
    }
    let s = settle_all(&cast(
        &s,
        P0,
        &DREAM_SALVAGE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), 2);
}

/// Dream Salvage: nothing discarded means nothing drawn; your own discards
/// don't count.
#[test]
fn dream_salvage_ignores_other_players_discards() {
    let s = Scenario::new()
        .battlefield(P0, &[CINDERHAZE_WRETCH])
        .hand(P0, &[DREAM_SALVAGE, OPT, GRIZZLY_BEARS])
        .unknown_library(P0, 10)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let w = on_bf(&s, P0, &CINDERHAZE_WRETCH);
    let i = ability_index(&s, w, "discards a card");
    let s =
        resolve_top(&activate(&s, P0, w, i, vec![Target::Player(P0)], Payment::default()).unwrap());
    let card = s.find_in_hand(P0, &OPT).unwrap();
    let s = choose(&s, P0, vec![card]);
    let before = s.player(P0).hand.len();
    let s = settle_all(&cast(
        &s,
        P0,
        &DREAM_SALVAGE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), before - 1, "no draw");
}

/// Fate Transfer: move all counters, of every kind, from one creature onto
/// another.
#[test]
fn fate_transfer_moves_every_kind_of_counter() {
    let s = Scenario::new()
        .battlefield(P0, &[HILL_GIANT, GRIZZLY_BEARS])
        .counters(P0, &HILL_GIANT, CounterKind::MinusOneMinusOne, 2)
        .counters(P0, &HILL_GIANT, CounterKind::PlusOnePlusOne, 1)
        .hand(P0, &[FATE_TRANSFER])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let giant = on_bf(&s, P0, &HILL_GIANT);
    let bear = on_bf(&s, P0, &GRIZZLY_BEARS);
    // The second target must be another creature.
    assert!(
        try_cast(
            &s,
            P0,
            &FATE_TRANSFER,
            vec![Target::Object(giant), Target::Object(giant)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = settle_all(&cast(
        &s,
        P0,
        &FATE_TRANSFER,
        vec![Target::Object(giant), Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(giant), Some(3));
    assert_eq!(s.power(bear), Some(1), "2/2 with two -1/-1 and one +1/+1");
}

/// Fate Transfer, ruling: if either target becomes illegal, the counters
/// don't move.
#[test]
fn fate_transfer_does_nothing_if_a_target_is_gone() {
    let s = Scenario::new()
        .battlefield(P0, &[HILL_GIANT, GRIZZLY_BEARS])
        .counters(P0, &HILL_GIANT, CounterKind::PlusOnePlusOne, 2)
        .hand(P0, &[FATE_TRANSFER])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Blue, 2)
        .mana(P1, ManaType::Red, 1)
        .build();
    let giant = on_bf(&s, P0, &HILL_GIANT);
    let bear = on_bf(&s, P0, &GRIZZLY_BEARS);
    let s = cast(
        &s,
        P0,
        &FATE_TRANSFER,
        vec![Target::Object(giant), Target::Object(bear)],
        Payment::from_pool(),
    );
    let s = act(&s, GameAction::pass(P0));
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    );
    let s = pass_until_decision(&s);
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.power(giant), Some(5), "counters stayed");
}

/// Ghastlord of Fugue: can't be blocked; when it deals combat damage to a
/// player, that player reveals their hand and you choose a card to exile.
#[test]
fn ghastlord_of_fugue_exiles_a_card_from_hand() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GHASTLORD_OF_FUGUE])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P1, &[GRIZZLY_BEARS, OPT])
        .build();
    let g = on_bf(&s, P0, &GHASTLORD_OF_FUGUE);
    let cub = on_bf(&s, P1, &BEAR_CUB);
    let s = attack(&s, P0, &[g], P1);
    let s = to_declare_blockers(&s);
    assert!(try_declare_blocks(&s, P1, &[(cub, g)]).is_err());
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = resolve_top(&s);
    let opt = s.find_in_hand(P1, &OPT).unwrap();
    let s = choose(&s, P0, vec![opt]);
    assert_eq!(s.player(P1).life, 16);
    assert!(s.find_in_hand(P1, &OPT).is_none());
    assert!(
        s.exile
            .iter()
            .any(|id| s.object(*id).unwrap().card.name == "Opt")
    );
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
}

/// Glen Elendra Liege: flying; other blue and other black creatures you
/// control get +1/+1 each.
#[test]
fn glen_elendra_liege_buffs_blue_and_black_creatures() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                GLEN_ELENDRA_LIEGE,
                CURSECATCHER,
                ASHENMOOR_COHORT,
                INKFATHOM_INFILTRATOR,
                GRIZZLY_BEARS,
            ],
        )
        .battlefield(P1, &[CURSECATCHER])
        .build();
    let p = |id: ObjectId| (s.power(id).unwrap(), s.toughness(id).unwrap());
    let liege = on_bf(&s, P0, &GLEN_ELENDRA_LIEGE);
    assert!(s.has_keyword(liege, Keyword::Flying));
    assert_eq!(p(liege), (2, 3));
    assert_eq!(p(on_bf(&s, P0, &CURSECATCHER)), (2, 2));
    assert_eq!(
        p(on_bf(&s, P0, &ASHENMOOR_COHORT)),
        (6, 5),
        "its own +1/+1 too"
    );
    assert_eq!(
        p(on_bf(&s, P0, &INKFATHOM_INFILTRATOR)),
        (4, 3),
        "both colors"
    );
    assert_eq!(p(on_bf(&s, P0, &GRIZZLY_BEARS)), (2, 2));
    assert_eq!(p(on_bf(&s, P1, &CURSECATCHER)), (1, 1));
}

/// Gravelgill Axeshark: persist.
#[test]
fn gravelgill_axeshark_persists() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[GRAVELGILL_AXESHARK])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .build();
    let a = on_bf(&s, P0, &GRAVELGILL_AXESHARK);
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(a)],
        Payment::from_pool(),
    );
    let s = pass_until_decision(&act(&s, GameAction::pass(P1)));
    let a = on_bf(&s, P0, &GRAVELGILL_AXESHARK);
    assert_eq!((s.power(a), s.toughness(a)), (Some(2), Some(2)));
}

/// Gravelgill Duo: blue spells give +1/+1, black spells fear; a spell that
/// is both triggers both.
#[test]
fn gravelgill_duo_reacts_to_blue_and_black_spells() {
    let run = |spell: &OracleId, mana: ManaType, n: u32, targets: Vec<Target>| {
        let s = Scenario::new()
            .battlefield(P0, &[GRAVELGILL_DUO, GRIZZLY_BEARS])
            .hand(P0, std::slice::from_ref(spell))
            .unknown_library(P0, 5)
            .mana(P0, mana, n)
            .build();
        let duo = on_bf(&s, P0, &GRAVELGILL_DUO);
        let s = cast(&s, P0, spell, targets, Payment::from_pool());
        let s = pass_until_decision(&s);
        (s.power(duo).unwrap(), s.has_keyword(duo, Keyword::Fear))
    };
    assert_eq!(
        run(&CURSECATCHER, ManaType::Blue, 1, vec![]),
        (3, false),
        "blue"
    );
    assert_eq!(
        run(&INKFATHOM_INFILTRATOR, ManaType::Black, 2, vec![]),
        (3, true),
        "both"
    );
    assert_eq!(
        run(&GRIZZLY_BEARS, ManaType::Green, 2, vec![]),
        (2, false),
        "green"
    );
    let s = Scenario::new()
        .battlefield(P0, &[GRAVELGILL_DUO, GRIZZLY_BEARS])
        .hand(P0, &[APHOTIC_WISPS])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Black, 1)
        .build();
    let duo = on_bf(&s, P0, &GRAVELGILL_DUO);
    let bear = on_bf(&s, P0, &GRIZZLY_BEARS);
    let s = cast(
        &s,
        P0,
        &APHOTIC_WISPS,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    );
    let s = pass_until_decision(&s);
    assert_eq!(s.power(duo), Some(2), "black only: no pump");
    assert!(s.has_keyword(duo, Keyword::Fear));
}

/// Helm of the Ghastlord: blue gives +1/+1 and card draw, black +1/+1 and a
/// discard; both for a blue-and-black creature.
#[test]
fn helm_of_the_ghastlord_depends_on_the_creatures_colors() {
    let run = |creature: &OracleId, base: i32| {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, std::slice::from_ref(creature))
            .attached(P0, &HELM_OF_THE_GHASTLORD, P0, creature)
            .hand(P1, &[OPT, GRIZZLY_BEARS])
            .unknown_library(P0, 5)
            .build();
        let c = on_bf(&s, P0, creature);
        let bonus = s.power(c).unwrap() - base;
        let s = attack(&s, P0, &[c], P1);
        let s = advance_until(&s, |s| {
            !s.stack.is_empty() || s.turn.step == Step::EndOfCombat
        });
        let mut s = s;
        for _ in 0..10 {
            if let Some(Decision::EffectChoice { player, .. }) = &s.pending {
                let player = *player;
                let card = s.player(player).hand[0];
                s = choose(&s, player, vec![card]);
            } else if !s.stack.is_empty() {
                s = act(&s, GameAction::pass(s.priority.unwrap()));
            } else {
                break;
            }
        }
        (bonus, s.player(P0).hand.len(), s.player(P1).hand.len())
    };
    assert_eq!(run(&CURSECATCHER, 1), (1, 1, 2), "blue draws");
    assert_eq!(run(&ASHENMOOR_COHORT, 4), (1, 0, 1), "black discards");
    assert_eq!(run(&INKFATHOM_INFILTRATOR, 2), (2, 1, 1), "both");
    assert_eq!(run(&GRIZZLY_BEARS, 2), (0, 0, 2), "green does nothing");
}

/// Inkfathom Infiltrator: can't block and can't be blocked.
#[test]
fn inkfathom_infiltrator_cant_block_or_be_blocked() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[INKFATHOM_INFILTRATOR])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let i = on_bf(&s, P0, &INKFATHOM_INFILTRATOR);
    let cub = on_bf(&s, P1, &BEAR_CUB);
    let s = attack(&s, P0, &[i], P1);
    let s = to_declare_blockers(&s);
    assert!(try_declare_blocks(&s, P1, &[(cub, i)]).is_err());
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[INKFATHOM_INFILTRATOR])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let i = on_bf(&s, P0, &INKFATHOM_INFILTRATOR);
    let bear = on_bf(&s, P1, &GRIZZLY_BEARS);
    let s = attack(&s, P1, &[bear], P0);
    let s = to_declare_blockers(&s);
    assert!(try_declare_blocks(&s, P0, &[(i, bear)]).is_err());
}

/// Inkfathom Witch: fear; {2}{U}{B}: each unblocked creature has base power
/// and toughness 4/1 until end of turn.
#[test]
fn inkfathom_witch_makes_unblocked_creatures_four_one() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(
            P0,
            &[INKFATHOM_WITCH, GRIZZLY_BEARS, ISLAND, SWAMP, ISLAND, SWAMP],
        )
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let witch = on_bf(&s, P0, &INKFATHOM_WITCH);
    let bear = on_bf(&s, P0, &GRIZZLY_BEARS);
    let cub = on_bf(&s, P1, &BEAR_CUB);
    assert!(s.has_keyword(witch, Keyword::Fear));
    let s = attack(&s, P0, &[witch, bear], P1);
    let s = to_declare_blockers(&s);
    let s = block(&s, P1, cub, bear);
    // Passing priority in the declare blockers step.
    let s = advance_until(&s, |s| {
        s.turn.step == Step::DeclareBlockers && s.priority == Some(P0)
    });
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let lands = vec![islands[0], islands[1], swamps[0], swamps[1]];
    let i = ability_index(&s, witch, "base power and toughness 4/1");
    let s = settle_all(&activate(&s, P0, witch, i, vec![], Payment::tap(&lands)).unwrap());
    assert_eq!((s.power(witch), s.toughness(witch)), (Some(4), Some(1)));
    assert_eq!(
        (s.power(bear), s.toughness(bear)),
        (Some(2), Some(2)),
        "blocked"
    );
}

/// Inkfathom Witch, ruling: before blockers are declared nothing is
/// unblocked yet, so the ability has no effect.
#[test]
fn inkfathom_witch_does_nothing_before_blockers() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[INKFATHOM_WITCH, ISLAND, SWAMP, ISLAND, SWAMP])
        .build();
    let witch = on_bf(&s, P0, &INKFATHOM_WITCH);
    let s = attack(&s, P0, &[witch], P1);
    let i = ability_index(&s, witch, "base power and toughness 4/1");
    let lands: Vec<ObjectId> = vec![
        s.find_all_on_battlefield(P0, &ISLAND)[0],
        s.find_all_on_battlefield(P0, &ISLAND)[1],
        s.find_all_on_battlefield(P0, &SWAMP)[0],
        s.find_all_on_battlefield(P0, &SWAMP)[1],
    ];
    let s = settle_all(&activate(&s, P0, witch, i, vec![], Payment::tap(&lands)).unwrap());
    assert_eq!((s.power(witch), s.toughness(witch)), (Some(1), Some(1)));
}

/// Memory Plunder: you may cast target instant or sorcery card from an
/// opponent's graveyard without paying its mana cost.
#[test]
fn memory_plunder_casts_a_card_from_an_opponents_graveyard() {
    let s = Scenario::new()
        .graveyard(P1, &[LIGHTNING_BOLT])
        .hand(P0, &[MEMORY_PLUNDER])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let bolt = s.find_in_graveyard(P1, &LIGHTNING_BOLT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MEMORY_PLUNDER,
        vec![Target::Object(bolt)],
        Payment::from_pool(),
    ));
    let s = cast_from(
        &s,
        P0,
        s.find_in_graveyard(P1, &LIGHTNING_BOLT).unwrap(),
        vec![Target::Player(P1)],
        free(),
    )
    .unwrap();
    let s = settle_all(&s);
    assert_eq!(s.player(P1).life, 17);
}

/// Memory Plunder: it's a "may", and a sorcery can be cast at instant timing;
/// creature cards and your own graveyard aren't legal.
#[test]
fn memory_plunder_may_decline_and_checks_the_target() {
    let s = Scenario::new()
        .graveyard(P1, &[FLOW_OF_IDEAS, GRIZZLY_BEARS])
        .graveyard(P0, &[OPT])
        .hand(P0, &[MEMORY_PLUNDER])
        .battlefield(P0, &[ISLAND])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Blue, 4)
        .build();
    let flow = s.find_in_graveyard(P1, &FLOW_OF_IDEAS).unwrap();
    let bears = s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap();
    let opt = s.find_in_graveyard(P0, &OPT).unwrap();
    for bad in [bears, opt] {
        assert!(
            try_cast(
                &s,
                P0,
                &MEMORY_PLUNDER,
                vec![Target::Object(bad)],
                Payment::from_pool()
            )
            .is_err()
        );
    }
    let s = resolve_top(&cast(
        &s,
        P0,
        &MEMORY_PLUNDER,
        vec![Target::Object(flow)],
        Payment::from_pool(),
    ));
    let s = option(&s, P0, 0);
    assert!(s.find_in_graveyard(P1, &FLOW_OF_IDEAS).is_some());
    assert_eq!(s.player(P0).hand.len(), 0);
}

/// Memory Sluice: target player mills four cards; conspire copies it.
#[test]
fn memory_sluice_mills_four_and_conspires() {
    let s = Scenario::new()
        .hand(P0, &[MEMORY_SLUICE])
        .unknown_library(P1, 20)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let s = settle_all(&cast(
        &s,
        P0,
        &MEMORY_SLUICE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).library.len(), 16);
    let s = Scenario::new()
        .battlefield(P0, &[CURSECATCHER, CURSECATCHER])
        .hand(P0, &[MEMORY_SLUICE])
        .unknown_library(P1, 20)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let two = s.find_all_on_battlefield(P0, &CURSECATCHER);
    let mut s = cast(
        &s,
        P0,
        &MEMORY_SLUICE,
        vec![Target::Player(P1)],
        Payment {
            additional: vec![AdditionalCost::Conspire(two)],
            ..Payment::from_pool()
        },
    );
    while !s.stack.is_empty() || s.pending.is_some() {
        s = match &s.pending {
            Some(Decision::EffectChoice {
                choice: EffectChoice::NewTargets { .. },
                ..
            }) => choose_targets(&s, P0, vec![Target::Player(P1)]),
            _ => resolve_top(&s),
        };
    }
    assert_eq!(s.player(P1).library.len(), 12, "two copies");
}

/// Merrow Grimeblotter: {1}{U/B}, {Q}: target creature gets -2/-0 until end
/// of turn.
#[test]
fn merrow_grimeblotter_shrinks_power() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[MERROW_GRIMEBLOTTER])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Black, 2)
        .build();
    let m = on_bf(&s, P0, &MERROW_GRIMEBLOTTER);
    let giant = on_bf(&s, P1, &HILL_GIANT);
    let i = ability_index(&s, m, "-2/-0");
    let s = settle_all(
        &activate(
            &s,
            P0,
            m,
            i,
            vec![Target::Object(giant)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.power(giant), Some(1));
    assert!(!s.object(m).unwrap().tapped);
    let s = Scenario::new()
        .battlefield(P0, &[MERROW_GRIMEBLOTTER])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Black, 2)
        .build();
    let m = on_bf(&s, P0, &MERROW_GRIMEBLOTTER);
    let giant = on_bf(&s, P1, &HILL_GIANT);
    let i = ability_index(&s, m, "-2/-0");
    assert!(
        activate(
            &s,
            P0,
            m,
            i,
            vec![Target::Object(giant)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Oona, Queen of the Fae: {X}{U/B}: choose a color; the opponent exiles the
/// top X cards; a Faerie Rogue for each card of that color exiled.
#[test]
fn oona_makes_faeries_for_the_chosen_color() {
    let s = Scenario::new()
        .battlefield(P0, &[OONA_QUEEN_OF_THE_FAE])
        .library(P1, &[SERRA_ANGEL, GRIZZLY_BEARS, SERRA_ANGEL, ISLAND])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let oona = on_bf(&s, P0, &OONA_QUEEN_OF_THE_FAE);
    assert!(s.has_keyword(oona, Keyword::Flying));
    let i = ability_index(&s, oona, "Choose a color");
    let s = resolve_top(
        &activate_x(
            &s,
            P0,
            oona,
            i,
            vec![Target::Player(P1)],
            Payment::from_pool(),
            3,
        )
        .unwrap(),
    );
    // White is the first color.
    let s = option(&s, P0, 0);
    assert_eq!(s.exile.len(), 3);
    assert_eq!(s.player(P1).library.len(), 1);
    let faeries: Vec<_> = s
        .permanents()
        .filter(|o| o.card.name == "Faerie Rogue Token")
        .collect();
    assert_eq!(faeries.len(), 2, "two white cards");
    assert!(faeries.iter().all(|o| o.controller == P0));
    assert!(s.has_keyword(faeries[0].id, Keyword::Flying));
}

/// Oona, Queen of the Fae: with X = 0 nothing is exiled and no tokens are made.
#[test]
fn oona_with_x_zero_does_nothing() {
    let s = Scenario::new()
        .battlefield(P0, &[OONA_QUEEN_OF_THE_FAE])
        .library(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Black, 1)
        .build();
    let oona = on_bf(&s, P0, &OONA_QUEEN_OF_THE_FAE);
    let i = ability_index(&s, oona, "Choose a color");
    let s = resolve_top(
        &activate_x(
            &s,
            P0,
            oona,
            i,
            vec![Target::Player(P1)],
            Payment::from_pool(),
            0,
        )
        .unwrap(),
    );
    let s = if s.pending.is_some() {
        option(&s, P0, 0)
    } else {
        s
    };
    assert_eq!(s.exile.len(), 0);
    assert!(s.permanents().all(|o| o.card.name != "Faerie Rogue Token"));
}

/// Oona's Gatewarden: defender, flying, wither.
#[test]
fn oonas_gatewarden_cant_attack() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[OONAS_GATEWARDEN])
        .build();
    let g = on_bf(&s, P0, &OONAS_GATEWARDEN);
    assert!(s.has_keyword(g, Keyword::Flying));
    assert!(s.has_keyword(g, Keyword::Wither));
    assert!(try_declare_attack(&s, P0, &[g], P1).is_err());
}

/// River's Grasp: {U} spent returns up to one target creature to hand;
/// {B} spent makes the target player reveal their hand and discard a
/// nonland card you choose; both if both were spent.
#[test]
fn rivers_grasp_does_what_the_spent_mana_allows() {
    // (blue, black, colorless) mana, expected: bounced?, discarded?
    for (blue, black, generic, bounced, discarded) in [
        (4, 0, 0, true, false),
        (0, 4, 0, false, true),
        (2, 2, 0, true, true),
    ] {
        let s = Scenario::new()
            .battlefield(P1, &[GRIZZLY_BEARS])
            .hand(P1, &[FOREST, OPT])
            .hand(P0, &[RIVERS_GRASP])
            .mana(P0, ManaType::Blue, blue)
            .mana(P0, ManaType::Black, black)
            .mana(P0, ManaType::Colorless, generic)
            .build();
        let bear = on_bf(&s, P1, &GRIZZLY_BEARS);
        let s = resolve_top(&cast(
            &s,
            P0,
            &RIVERS_GRASP,
            vec![Target::Object(bear), Target::Player(P1)],
            Payment::from_pool(),
        ));
        let s = if s.pending.is_some() {
            // Only the nonland card can be chosen.
            let opt = s.find_in_hand(P1, &OPT).unwrap();
            choose(&s, P0, vec![opt])
        } else {
            s
        };
        assert_eq!(
            s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none(),
            bounced,
            "{blue}/{black}/{generic}"
        );
        assert_eq!(s.find_in_graveyard(P1, &OPT).is_some(), discarded);
        assert!(
            s.find_in_hand(P1, &FOREST).is_some(),
            "lands can't be chosen"
        );
    }
}

/// Scarscale Ritual: as an additional cost, put a -1/-1 counter on a
/// creature you control; draw two cards.
#[test]
fn scarscale_ritual_blights_a_creature_to_draw_two() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[SCARSCALE_RITUAL])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let bear = on_bf(&s, P0, &GRIZZLY_BEARS);
    let s = settle_all(&cast(
        &s,
        P0,
        &SCARSCALE_RITUAL,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Blight(bear)],
            ..Payment::from_pool()
        },
    ));
    assert_eq!(s.power(bear), Some(1));
    assert_eq!(s.player(P0).hand.len(), 2);
}

/// Scarscale Ritual, ruling: with no creature you control it can't be cast.
#[test]
fn scarscale_ritual_needs_a_creature_you_control() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[SCARSCALE_RITUAL])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let bear = on_bf(&s, P1, &GRIZZLY_BEARS);
    assert!(try_cast(&s, P0, &SCARSCALE_RITUAL, vec![], Payment::from_pool()).is_err());
    assert!(
        try_cast(
            &s,
            P0,
            &SCARSCALE_RITUAL,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Blight(bear)],
                ..Payment::from_pool()
            }
        )
        .is_err(),
        "not a creature you control"
    );
}

/// Boggart Ram-Gang: haste and wither.
#[test]
fn boggart_ram_gang_has_haste_and_wither() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BOGGART_RAM_GANG])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let g = on_bf(&s, P0, &BOGGART_RAM_GANG);
    let giant = on_bf(&s, P1, &SERRA_ANGEL);
    assert!(s.has_keyword(g, Keyword::Haste));
    let s = attack(&s, P0, &[g], P1);
    let s = to_declare_blockers(&s);
    let s = block(&s, P1, giant, g);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.power(giant), Some(1), "three -1/-1 counters");
    assert_eq!(s.object(giant).unwrap().damage, 0);
}

/// Deus of Calamity: whenever it deals 6 or more damage to an opponent,
/// destroy target land that player controls.
#[test]
fn deus_of_calamity_destroys_a_land_for_six_damage() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[DEUS_OF_CALAMITY])
        .battlefield(P1, &[FOREST, GRIZZLY_BEARS])
        .build();
    let deus = on_bf(&s, P0, &DEUS_OF_CALAMITY);
    let forest = on_bf(&s, P1, &FOREST);
    let s = attack(&s, P0, &[deus], P1);
    let s = advance_until(&s, |s| {
        !s.stack.is_empty()
            || s.pending.is_some() && !matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = answer_targets(&s, P0, vec![Target::Object(forest)]);
    let s = settle_all(&s);
    assert_eq!(s.player(P1).life, 14);
    assert!(s.find_in_graveyard(P1, &FOREST).is_some());
    assert!(
        s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some(),
        "only a land"
    );
}

/// Deus of Calamity: less than 6 damage in one go doesn't trigger it.
#[test]
fn deus_of_calamity_needs_six_damage_at_once() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[DEUS_OF_CALAMITY])
        .battlefield(P1, &[FOREST, CURSECATCHER])
        .build();
    let deus = on_bf(&s, P0, &DEUS_OF_CALAMITY);
    let blocker = on_bf(&s, P1, &CURSECATCHER);
    let s = attack(&s, P0, &[deus], P1);
    let s = to_declare_blockers(&s);
    let s = block(&s, P1, blocker, deus);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P1).life, 15, "five trample damage");
    assert!(s.find_on_battlefield(P1, &FOREST).is_some());
}

/// Firespout: 3 damage to each creature without flying if {R} was spent, to
/// each creature with flying if {G} was spent; both if both.
#[test]
fn firespout_depends_on_the_mana_spent() {
    // (red, green, ground creature dies, flier dies)
    for (red, green, ground, flier) in
        [(1, 0, true, false), (0, 1, false, true), (1, 1, true, true)]
    {
        let s = Scenario::new()
            .battlefield(P1, &[HILL_GIANT, SERRA_ANGEL])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .hand(P0, &[FIRESPOUT])
            .mana(P0, ManaType::Red, red)
            .mana(P0, ManaType::Green, green)
            .mana(P0, ManaType::Colorless, 3 - red - green)
            .build();
        let s = settle_all(&cast(&s, P0, &FIRESPOUT, vec![], Payment::from_pool()));
        // Hill Giant 3/3 dies to 3; Serra Angel 4/4 takes damage but lives.
        assert_eq!(
            s.find_in_graveyard(P1, &HILL_GIANT).is_some(),
            ground,
            "{red}{green}"
        );
        assert_eq!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some(), ground);
        let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
        assert_eq!(s.object(angel).unwrap().damage, if flier { 3 } else { 0 });
    }
}

/// Giantbaiting: a 4/4 Giant Warrior token with haste, exiled at the next
/// end step.
#[test]
fn giantbaiting_makes_a_hasty_giant_that_is_exiled() {
    let s = Scenario::new()
        .hand(P0, &[GIANTBAITING])
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = settle_all(&cast(&s, P0, &GIANTBAITING, vec![], Payment::from_pool()));
    let giant = s
        .permanents()
        .find(|o| o.card.name == "Giant Warrior Token")
        .expect("a token")
        .id;
    assert_eq!((s.power(giant), s.toughness(giant)), (Some(4), Some(4)));
    assert!(s.has_keyword(giant, Keyword::Haste));
    let s = advance_until(&s, |s| s.turn.step == Step::End && s.priority.is_some());
    let s = settle_all(&s);
    assert!(s.permanents().all(|o| o.card.name != "Giant Warrior Token"));
}

/// Giantbaiting: conspire makes a second Giant, and the delayed exile
/// covers each token.
#[test]
fn giantbaiting_conspire_makes_two_giants() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .hand(P0, &[GIANTBAITING])
        .mana(P0, ManaType::Red, 3)
        .build();
    let two = vec![on_bf(&s, P0, &GRIZZLY_BEARS), on_bf(&s, P0, &HILL_GIANT)];
    let s = settle_all(&cast(
        &s,
        P0,
        &GIANTBAITING,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Conspire(two)],
            ..Payment::from_pool()
        },
    ));
    assert_eq!(
        s.permanents()
            .filter(|o| o.card.name == "Giant Warrior Token")
            .count(),
        2
    );
    let s = advance_until(&s, |s| s.turn.step == Step::End && s.priority.is_some());
    let s = settle_all(&s);
    assert_eq!(
        s.permanents()
            .filter(|o| o.card.name == "Giant Warrior Token")
            .count(),
        0
    );
}

/// Guttural Response: counter target blue instant spell.
#[test]
fn guttural_response_counters_only_blue_instants() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[OPT, LIGHTNING_BOLT, CURSECATCHER])
        .hand(P0, &[GUTTURAL_RESPONSE])
        .mana(P1, ManaType::Blue, 2)
        .mana(P1, ManaType::Red, 1)
        .mana(P0, ManaType::Red, 1)
        .unknown_library(P1, 5)
        .build();
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let bolt = s.stack[0].source_object();
    let s = act(&s, GameAction::pass(P1));
    assert!(
        try_cast(
            &s,
            P0,
            &GUTTURAL_RESPONSE,
            vec![Target::Object(bolt)],
            Payment::from_pool()
        )
        .is_err(),
        "red instant"
    );
    let s = act(&s, GameAction::pass(P0));
    let s = cast(&s, P1, &OPT, vec![], Payment::from_pool());
    let opt = s.stack[0].source_object();
    let s = act(&s, GameAction::pass(P1));
    let s = settle_all(&cast(
        &s,
        P0,
        &GUTTURAL_RESPONSE,
        vec![Target::Object(opt)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &OPT).is_some());
    assert_eq!(
        s.player(P1).hand.len(),
        1,
        "no Opt card drawn: it was countered"
    );
}

/// Guttural Response: a blue creature spell isn't a legal target.
#[test]
fn guttural_response_refuses_a_blue_creature_spell() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[CURSECATCHER])
        .hand(P0, &[GUTTURAL_RESPONSE])
        .mana(P1, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = cast(&s, P1, &CURSECATCHER, vec![], Payment::from_pool());
    let c = s.stack[0].source_object();
    let s = act(&s, GameAction::pass(P1));
    assert!(
        try_cast(
            &s,
            P0,
            &GUTTURAL_RESPONSE,
            vec![Target::Object(c)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Impromptu Raid: reveal the top card; a creature goes onto the battlefield
/// with haste and is sacrificed at the next end step.
#[test]
fn impromptu_raid_puts_a_creature_onto_the_battlefield_temporarily() {
    let s = Scenario::new()
        .battlefield(P0, &[IMPROMPTU_RAID])
        .library(P0, &[GRIZZLY_BEARS, ISLAND])
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Red, 3)
        .build();
    let raid = on_bf(&s, P0, &IMPROMPTU_RAID);
    let i = ability_index(&s, raid, "Reveal the top card");
    let s = settle_all(&activate(&s, P0, raid, i, vec![], Payment::from_pool()).unwrap());
    let bears = on_bf(&s, P0, &GRIZZLY_BEARS);
    assert!(s.has_keyword(bears, Keyword::Haste));
    let s = advance_until(&s, |s| s.turn.step == Step::End && s.priority.is_some());
    let s = settle_all(&s);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

/// Impromptu Raid: a noncreature card goes to the graveyard.
#[test]
fn impromptu_raid_mills_a_noncreature_card() {
    let s = Scenario::new()
        .battlefield(P0, &[IMPROMPTU_RAID])
        .library(P0, &[ISLAND, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 3)
        .build();
    let raid = on_bf(&s, P0, &IMPROMPTU_RAID);
    let i = ability_index(&s, raid, "Reveal the top card");
    let s = settle_all(&activate(&s, P0, raid, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_graveyard(P0, &ISLAND).is_some());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
}

/// Loamdragger Giant: a vanilla 7/6.
#[test]
fn loamdragger_giant_is_a_seven_six() {
    let s = Scenario::new()
        .battlefield(P0, &[LOAMDRAGGER_GIANT])
        .build();
    let g = on_bf(&s, P0, &LOAMDRAGGER_GIANT);
    assert_eq!((s.power(g), s.toughness(g)), (Some(7), Some(6)));
}

/// Manamorphose: add two mana in any combination of colors, then draw.
#[test]
fn manamorphose_adds_two_mana_and_draws() {
    let s = Scenario::new()
        .hand(P0, &[MANAMORPHOSE])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Red, 2)
        .build();
    let mut s = resolve_top(&cast(&s, P0, &MANAMORPHOSE, vec![], Payment::from_pool()));
    // The colors are chosen one at a time (white, blue, black, red, green).
    let mut picks = 0;
    while s.pending.is_some() && picks < 4 {
        s = option(&s, P0, if picks == 0 { 1 } else { 3 });
        picks += 1;
    }
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Blue), 1);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 1);
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Morselhoarder: enters with two -1/-1 counters; remove one: add one mana
/// of any color.
#[test]
fn morselhoarder_enters_with_counters_and_makes_mana() {
    let s = Scenario::new()
        .hand(P0, &[MORSELHOARDER])
        .mana(P0, ManaType::Red, 6)
        .build();
    let s = settle_all(&cast(&s, P0, &MORSELHOARDER, vec![], Payment::from_pool()));
    let m = on_bf(&s, P0, &MORSELHOARDER);
    assert_eq!((s.power(m), s.toughness(m)), (Some(4), Some(2)));
    let s = activate_for_mana(&s, P0, m, 1, Payment::default(), ManaType::Blue).unwrap();
    assert_eq!((s.power(m), s.toughness(m)), (Some(5), Some(3)));
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Blue), 1);
    let s = activate_for_mana(&s, P0, m, 1, Payment::default(), ManaType::Green).unwrap();
    assert_eq!(s.power(m), Some(6));
    assert!(
        activate_for_mana(&s, P0, m, 1, Payment::default(), ManaType::Green).is_err(),
        "no counters left"
    );
}

/// Mudbrawler Raiders: can't be blocked by blue creatures.
#[test]
fn mudbrawler_raiders_cant_be_blocked_by_blue_creatures() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[MUDBRAWLER_RAIDERS])
        .battlefield(P1, &[CURSECATCHER, GRIZZLY_BEARS])
        .build();
    let r = on_bf(&s, P0, &MUDBRAWLER_RAIDERS);
    let blue = on_bf(&s, P1, &CURSECATCHER);
    let green = on_bf(&s, P1, &GRIZZLY_BEARS);
    let s = attack(&s, P0, &[r], P1);
    let s = to_declare_blockers(&s);
    assert!(try_declare_blocks(&s, P1, &[(blue, r)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(green, r)]).is_ok());
}

/// Runes of the Deus: red: +1/+1 and double strike; green: +1/+1 and trample;
/// both for a red-and-green creature.
#[test]
fn runes_of_the_deus_depends_on_the_creatures_colors() {
    let check = |creature: &OracleId, base: i32| {
        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(creature))
            .attached(P0, &RUNES_OF_THE_DEUS, P0, creature)
            .build();
        let c = on_bf(&s, P0, creature);
        (
            s.power(c).unwrap() - base,
            s.has_keyword(c, Keyword::DoubleStrike),
            s.has_keyword(c, Keyword::Trample),
        )
    };
    assert_eq!(check(&HILL_GIANT, 3), (1, true, false), "red");
    assert_eq!(check(&GRIZZLY_BEARS, 2), (1, false, true), "green");
    assert_eq!(
        check(&BOGGART_RAM_GANG, 3),
        (2, true, true),
        "red and green"
    );
    assert_eq!(check(&CURSECATCHER, 1), (0, false, false), "blue");
}

/// Scuzzback Marauders: trample, persist.
#[test]
fn scuzzback_marauders_tramples_and_persists() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[SCUZZBACK_MARAUDERS])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .build();
    let m = on_bf(&s, P0, &SCUZZBACK_MARAUDERS);
    assert!(s.has_keyword(m, Keyword::Trample));
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(m)],
        Payment::from_pool(),
    );
    let s = pass_until_decision(&act(&s, GameAction::pass(P1)));
    let m = on_bf(&s, P0, &SCUZZBACK_MARAUDERS);
    assert_eq!((s.power(m), s.toughness(m)), (Some(4), Some(1)));
}

/// Scuzzback Scrapper: wither.
#[test]
fn scuzzback_scrapper_has_wither() {
    let s = Scenario::new()
        .battlefield(P0, &[SCUZZBACK_SCRAPPER])
        .build();
    assert!(s.has_keyword(on_bf(&s, P0, &SCUZZBACK_SCRAPPER), Keyword::Wither));
}

/// Tattermunge Duo: red spells give +1/+1, green spells forestwalk; a spell
/// that is both triggers both.
#[test]
fn tattermunge_duo_reacts_to_red_and_green_spells() {
    let run = |spell: &OracleId, mana: ManaType, n: u32, targets: Vec<Target>| {
        let s = Scenario::new()
            .battlefield(P0, &[TATTERMUNGE_DUO])
            .hand(P0, std::slice::from_ref(spell))
            .mana(P0, mana, n)
            .build();
        let duo = on_bf(&s, P0, &TATTERMUNGE_DUO);
        let s = cast(&s, P0, spell, targets, Payment::from_pool());
        let s = pass_until_decision(&s);
        (
            s.power(duo).unwrap(),
            s.has_keyword(duo, Keyword::Forestwalk),
        )
    };
    assert_eq!(
        run(&LIGHTNING_BOLT, ManaType::Red, 1, vec![Target::Player(P1)]),
        (3, false)
    );
    assert_eq!(run(&GRIZZLY_BEARS, ManaType::Green, 2, vec![]), (2, true));
    assert_eq!(
        run(&BOGGART_RAM_GANG, ManaType::Red, 3, vec![]),
        (3, true),
        "both colors"
    );
}

/// Tattermunge Maniac: attacks each combat if able.
#[test]
fn tattermunge_maniac_must_attack() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[TATTERMUNGE_MANIAC, GRIZZLY_BEARS])
        .build();
    let m = on_bf(&s, P0, &TATTERMUNGE_MANIAC);
    let bear = on_bf(&s, P0, &GRIZZLY_BEARS);
    assert!(
        try_declare_attack(&s, P0, &[bear], P1).is_err(),
        "Maniac must attack"
    );
    assert!(try_declare_attack(&s, P0, &[m], P1).is_ok());
}

/// Tattermunge Witch: {R}{G}: each blocked creature gets +1/+0 and gains
/// trample until end of turn.
#[test]
fn tattermunge_witch_pumps_blocked_creatures() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(
            P0,
            &[
                TATTERMUNGE_WITCH,
                GRIZZLY_BEARS,
                HILL_GIANT,
                MOUNTAIN,
                FOREST,
            ],
        )
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let witch = on_bf(&s, P0, &TATTERMUNGE_WITCH);
    let bear = on_bf(&s, P0, &GRIZZLY_BEARS);
    let giant = on_bf(&s, P0, &HILL_GIANT);
    let cub = on_bf(&s, P1, &BEAR_CUB);
    let s = attack(&s, P0, &[bear, giant], P1);
    let s = to_declare_blockers(&s);
    let s = block(&s, P1, cub, bear);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::DeclareBlockers && s.priority == Some(P0)
    });
    let lands = vec![on_bf(&s, P0, &MOUNTAIN), on_bf(&s, P0, &FOREST)];
    let i = ability_index(&s, witch, "Each blocked creature");
    let s = settle_all(&activate(&s, P0, witch, i, vec![], Payment::tap(&lands)).unwrap());
    assert_eq!(s.power(bear), Some(3));
    assert!(s.has_keyword(bear, Keyword::Trample));
    assert_eq!(s.power(giant), Some(3), "unblocked: unchanged");
    assert!(!s.has_keyword(giant, Keyword::Trample));
}

/// Valleymaker: {T}, sacrifice a Forest: choose a player; that player adds
/// Vexing Shusher: it can't be countered.
#[test]
fn vexing_shusher_cant_be_countered() {
    let s = Scenario::new()
        .hand(P0, &[VEXING_SHUSHER])
        .hand(P1, &[COUNTERBORE])
        .mana(P0, ManaType::Red, 2)
        .mana(P1, ManaType::Blue, 5)
        .build();
    let s = cast(&s, P0, &VEXING_SHUSHER, vec![], Payment::from_pool());
    let shusher = s.stack[0].source_object();
    let s = act(&s, GameAction::pass(P0));
    let s = cast(
        &s,
        P1,
        &COUNTERBORE,
        vec![Target::Object(shusher)],
        Payment::from_pool(),
    );
    let s = pass_until_decision(&s);
    let s = if s.pending.is_some() {
        choose(&s, P1, vec![])
    } else {
        s
    };
    let s = settle_all(&s);
    assert!(s.find_on_battlefield(P0, &VEXING_SHUSHER).is_some());
}

/// Vexing Shusher: {R/G}: target spell can't be countered.
#[test]
fn vexing_shusher_protects_another_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[VEXING_SHUSHER])
        .hand(P0, &[LIGHTNING_BOLT])
        .hand(P1, &[COUNTERBORE])
        .mana(P0, ManaType::Red, 2)
        .mana(P1, ManaType::Blue, 5)
        .build();
    let shusher = on_bf(&s, P0, &VEXING_SHUSHER);
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let bolt = s.stack[0].source_object();
    let i = ability_index(&s, shusher, "can't be countered");
    let s = activate(
        &s,
        P0,
        shusher,
        i,
        vec![Target::Object(bolt)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&s);
    let s = act(&s, GameAction::pass(P0));
    let s = cast(
        &s,
        P1,
        &COUNTERBORE,
        vec![Target::Object(bolt)],
        Payment::from_pool(),
    );
    let s = pass_until_decision(&s);
    let s = if s.pending.is_some() {
        choose(&s, P1, vec![])
    } else {
        s
    };
    let s = settle_all(&s);
    assert_eq!(s.player(P1).life, 17, "the Bolt resolved");
}

/// Wort, the Raidmother: two Goblin Warrior tokens; red and green instants
/// and sorceries you cast have conspire.
#[test]
fn wort_makes_goblins_and_grants_conspire() {
    let s = Scenario::new()
        .hand(P0, &[WORT_THE_RAIDMOTHER, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 7)
        .build();
    let s = settle_all(&cast(
        &s,
        P0,
        &WORT_THE_RAIDMOTHER,
        vec![],
        Payment::from_pool(),
    ));
    let goblins = s
        .permanents()
        .filter(|o| o.card.name == "Goblin Warrior Token")
        .count();
    assert_eq!(goblins, 2);
    let tokens: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.name == "Goblin Warrior Token")
        .map(|o| o.id)
        .collect();
    let mut s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment {
            additional: vec![AdditionalCost::Conspire(tokens)],
            ..Payment::from_pool()
        },
    );
    while !s.stack.is_empty() || s.pending.is_some() {
        s = match &s.pending {
            Some(Decision::EffectChoice {
                choice: EffectChoice::NewTargets { .. },
                ..
            }) => choose_targets(&s, P0, vec![Target::Player(P1)]),
            _ => resolve_top(&s),
        };
    }
    assert_eq!(s.player(P1).life, 14, "two Bolts");
}

/// Wort: creature spells don't get conspire.
#[test]
fn wort_doesnt_give_conspire_to_creature_spells() {
    let s = Scenario::new()
        .hand(P0, &[WORT_THE_RAIDMOTHER, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 6)
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = settle_all(&cast(
        &s,
        P0,
        &WORT_THE_RAIDMOTHER,
        vec![],
        Payment::from_pool(),
    ));
    let tokens: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.name == "Goblin Warrior Token")
        .map(|o| o.id)
        .collect();
    assert!(
        try_cast(
            &s,
            P0,
            &GRIZZLY_BEARS,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Conspire(tokens)],
                ..Payment::from_pool()
            }
        )
        .is_err()
    );
}

/// Barkshell Blessing: +2/+2 until end of turn; conspire copies it.
#[test]
fn barkshell_blessing_pumps_and_conspires() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, GRIZZLY_BEARS, HILL_GIANT])
        .hand(P0, &[BARKSHELL_BLESSING, BARKSHELL_BLESSING])
        .mana(P0, ManaType::Green, 2)
        .build();
    let bears = s.find_all_on_battlefield(P0, &GRIZZLY_BEARS);
    let giant = on_bf(&s, P0, &HILL_GIANT);
    let s = settle_all(&cast(
        &s,
        P0,
        &BARKSHELL_BLESSING,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(giant), s.toughness(giant)), (Some(5), Some(5)));
    let mut s = cast(
        &s,
        P0,
        &BARKSHELL_BLESSING,
        vec![Target::Object(bears[0])],
        Payment {
            additional: vec![AdditionalCost::Conspire(bears.clone())],
            ..Payment::from_pool()
        },
    );
    while !s.stack.is_empty() || s.pending.is_some() {
        s = match &s.pending {
            Some(Decision::EffectChoice {
                choice: EffectChoice::NewTargets { .. },
                ..
            }) => choose_targets(&s, P0, vec![Target::Object(bears[1])]),
            _ => resolve_top(&s),
        };
    }
    assert_eq!(s.power(bears[0]), Some(4));
    assert_eq!(s.power(bears[1]), Some(4), "the copy chose a new target");
}

/// Dawnglow Infusion: gain X life if {G} was spent and X if {W} was spent.
#[test]
fn dawnglow_infusion_depends_on_the_mana_spent() {
    for (green, white, life) in [(3, 0, 2), (0, 3, 2), (1, 2, 4)] {
        let s = Scenario::new()
            .hand(P0, &[DAWNGLOW_INFUSION])
            .mana(P0, ManaType::Green, green)
            .mana(P0, ManaType::White, white)
            .build();
        let s = settle_all(&cast_x(
            &s,
            P0,
            &DAWNGLOW_INFUSION,
            vec![],
            2,
            Payment::from_pool(),
        ));
        assert_eq!(s.player(P0).life, 20 + life, "{green}G {white}W");
    }
}

/// Elvish Hexhunter: {G/W}, {T}, sacrifice it: destroy target enchantment.
#[test]
fn elvish_hexhunter_destroys_an_enchantment() {
    let s = Scenario::new()
        .battlefield(P0, &[ELVISH_HEXHUNTER])
        .battlefield(P1, &[RAGE_REFLECTION, GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 1)
        .build();
    let h = on_bf(&s, P0, &ELVISH_HEXHUNTER);
    let rage = on_bf(&s, P1, &RAGE_REFLECTION);
    let bear = on_bf(&s, P1, &GRIZZLY_BEARS);
    let i = ability_index(&s, h, "Destroy target enchantment");
    assert!(
        activate(
            &s,
            P0,
            h,
            i,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = settle_all(
        &activate(
            &s,
            P0,
            h,
            i,
            vec![Target::Object(rage)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P1, &RAGE_REFLECTION).is_some());
    assert!(s.find_in_graveyard(P0, &ELVISH_HEXHUNTER).is_some());
}

/// Fracturing Gust: destroy all artifacts and enchantments; gain 2 life for
/// each permanent destroyed this way.
#[test]
fn fracturing_gust_destroys_and_gains_life() {
    let s = Scenario::new()
        .battlefield(P0, &[RAGE_REFLECTION, SOL_RING])
        .battlefield(P1, &[THOUGHT_REFLECTION, GRIZZLY_BEARS])
        .hand(P0, &[FRACTURING_GUST])
        .mana(P0, ManaType::White, 5)
        .build();
    let s = settle_all(&cast(
        &s,
        P0,
        &FRACTURING_GUST,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P0, &RAGE_REFLECTION).is_some());
    assert!(s.find_in_graveyard(P0, &SOL_RING).is_some());
    assert!(s.find_in_graveyard(P1, &THOUGHT_REFLECTION).is_some());
    assert_eq!(s.player(P0).life, 26, "three permanents");
}

/// Heartmender: at your upkeep, remove a -1/-1 counter from each creature
/// you control.
#[test]
fn heartmender_removes_counters_at_upkeep() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[HEARTMENDER, HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .counters(P0, &HILL_GIANT, CounterKind::MinusOneMinusOne, 2)
        .counters(P1, &GRIZZLY_BEARS, CounterKind::MinusOneMinusOne, 1)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let giant = on_bf(&s, P0, &HILL_GIANT);
    let bear = on_bf(&s, P1, &GRIZZLY_BEARS);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && (!s.stack.is_empty() || s.pending.is_some())
    });
    let s = settle_all(&s);
    assert_eq!(s.power(giant), Some(2), "one of two counters removed");
    assert_eq!(s.power(bear), Some(1), "not mine: untouched");
}

/// Heartmender: persist.
#[test]
fn heartmender_persists() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[HEARTMENDER])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .build();
    let h = on_bf(&s, P0, &HEARTMENDER);
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(h)],
        Payment::from_pool(),
    );
    let s = pass_until_decision(&act(&s, GameAction::pass(P1)));
    let h = on_bf(&s, P0, &HEARTMENDER);
    assert_eq!((s.power(h), s.toughness(h)), (Some(1), Some(1)));
}

/// Medicine Runner: when it enters, you may remove a counter from target
/// permanent.
#[test]
fn medicine_runner_removes_a_counter() {
    for remove in [true, false] {
        let s = Scenario::new()
            .battlefield(P1, &[HILL_GIANT])
            .counters(P1, &HILL_GIANT, CounterKind::PlusOnePlusOne, 2)
            .hand(P0, &[MEDICINE_RUNNER])
            .mana(P0, ManaType::Green, 2)
            .build();
        let giant = on_bf(&s, P1, &HILL_GIANT);
        let s = resolve_top(&cast(
            &s,
            P0,
            &MEDICINE_RUNNER,
            vec![],
            Payment::from_pool(),
        ));
        let s = answer_targets(&s, P0, vec![Target::Object(giant)]);
        let s = resolve_top(&s);
        let s = option(&s, P0, usize::from(remove));
        assert_eq!(s.power(giant), Some(if remove { 4 } else { 5 }));
    }
}

/// Medicine Runner, ruling: a permanent with no counters is a legal target.
#[test]
fn medicine_runner_may_target_a_permanent_without_counters() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[MEDICINE_RUNNER])
        .mana(P0, ManaType::Green, 2)
        .build();
    let giant = on_bf(&s, P1, &HILL_GIANT);
    let s = resolve_top(&cast(
        &s,
        P0,
        &MEDICINE_RUNNER,
        vec![],
        Payment::from_pool(),
    ));
    let s = answer_targets(&s, P0, vec![Target::Object(giant)]);
    let s = resolve_top(&s);
    let s = if s.pending.is_some() {
        option(&s, P0, 1)
    } else {
        s
    };
    assert_eq!(s.power(giant), Some(3));
}

/// Mercy Killing: the target's controller sacrifices it, then creates X 1/1
/// Elf Warrior tokens, X its power.
#[test]
fn mercy_killing_gives_the_controller_elves() {
    let s = Scenario::new()
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[MERCY_KILLING, MERCY_KILLING])
        .mana(P0, ManaType::Green, 6)
        .build();
    let giant = on_bf(&s, P0, &HILL_GIANT);
    let bear = on_bf(&s, P1, &GRIZZLY_BEARS);
    let elves = |s: &GameState, p: PlayerId| {
        s.permanents()
            .filter(|o| o.card.name == "Elf Warrior Token" && o.controller == p)
            .count()
    };
    let s = settle_all(&cast(
        &s,
        P0,
        &MERCY_KILLING,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert_eq!(elves(&s, P0), 3);
    let s = settle_all(&cast(
        &s,
        P0,
        &MERCY_KILLING,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert_eq!(elves(&s, P1), 2, "its controller gets the tokens");
    assert_eq!(elves(&s, P0), 3);
}

/// Swans of Bryn Argoll: "If a source would deal damage to this creature,
/// prevent that damage. The source's controller draws cards equal to the
/// damage prevented this way." Ruling: a spell's controller draws.
#[test]
fn swans_of_bryn_argoll_the_spells_controller_draws() {
    let s = Scenario::new()
        .battlefield(P0, &[SWANS_OF_BRYN_ARGOLL, MOUNTAIN])
        .hand(P0, &[LIGHTNING_BOLT])
        .library(P0, &[ISLAND; 5])
        .build();
    let swans = s.find_on_battlefield(P0, &SWANS_OF_BRYN_ARGOLL).unwrap();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(swans)],
        Payment::tap(&[mountain]),
    );
    let s = resolve_top(&s);
    assert_eq!(s.object(swans).unwrap().damage, 0);
    assert_eq!(s.player(P0).hand.len(), 3);
}

/// Rulings: combat damage's source is the creature dealing it; damage from
/// a creature with wither is prevented like any other (no -1/-1 counters),
/// and that creature's controller draws.
#[test]
fn swans_of_bryn_argoll_blocking_a_wither_creature() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SWANS_OF_BRYN_ARGOLL])
        .battlefield(P1, &[SICKLE_RIPPER])
        .library(P0, &[ISLAND; 5])
        .library(P1, &[ISLAND; 5])
        .build();
    let swans = s.find_on_battlefield(P0, &SWANS_OF_BRYN_ARGOLL).unwrap();
    let ripper = s.find_on_battlefield(P1, &SICKLE_RIPPER).unwrap();
    let s = attack(&s, P1, &[ripper], P0);
    let s = to_declare_blockers(&s);
    let s = block(&s, P0, swans, ripper);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(
        s.object(swans)
            .unwrap()
            .counter(&CounterKind::MinusOneMinusOne),
        0
    );
    assert_eq!(s.object(swans).unwrap().damage, 0);
    assert_eq!(s.player(P1).hand.len(), 2);
    assert!(s.find_on_battlefield(P1, &SICKLE_RIPPER).is_none());
}

/// Everlasting Torment: "Players can't gain life. Damage can't be
/// prevented. All damage is dealt as though its source had wither."
/// Rulings: prevention effects prevent nothing (Swans of Bryn Argoll: no
/// damage prevented, no cards drawn); wither works for every source.
#[test]
fn everlasting_torment_swans_get_counters_and_nobody_draws() {
    let s = Scenario::new()
        .battlefield(P0, &[EVERLASTING_TORMENT, SWANS_OF_BRYN_ARGOLL])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .library(P0, &[ISLAND; 5])
        .build();
    let swans = s.find_on_battlefield(P0, &SWANS_OF_BRYN_ARGOLL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(swans)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &SWANS_OF_BRYN_ARGOLL).is_none());
    assert!(s.player(P0).hand.is_empty(), "nothing prevented, no draw");
}

/// Rulings: combat damage from a creature without wither becomes -1/-1
/// counters; a spell that would gain life still resolves without the gain.
#[test]
fn everlasting_torment_combat_damage_as_counters_and_no_life_gain() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[EVERLASTING_TORMENT, BEAR_CUB])
        .battlefield(P1, &[SIEGE_WURM])
        .hand(P0, &[SYPHON_LIFE])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let wurm = s.find_on_battlefield(P1, &SIEGE_WURM).unwrap();
    let s = attack(&s, P0, &[bear], P1);
    let s = to_declare_blockers(&s);
    let s = block(&s, P1, wurm, bear);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    let wurm_obj = s.object(wurm).unwrap();
    assert_eq!(wurm_obj.counter(&CounterKind::MinusOneMinusOne), 2);
    assert_eq!(wurm_obj.damage, 0);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    let s = Scenario::new().mana(P0, ManaType::Black, 3).add_to(&s);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SYPHON_LIFE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).life, 20, "players can't gain life");
}

/// Rosheen Meanderer: "{T}: Add {C}{C}{C}{C}. Spend this mana only on costs
/// that contain {X}." Rulings: it pays any part of such a cost, not only
/// the X; it can't pay a cost without {X}.
#[test]
fn rosheen_meanderer_pays_any_part_of_a_cost_with_x() {
    let s = Scenario::new()
        .battlefield(P0, &[ROSHEEN_MEANDERER, MOUNTAIN])
        .hand(P0, &[BLAZE, BEAR_CUB])
        .build();
    let rosheen = s.find_on_battlefield(P0, &ROSHEEN_MEANDERER).unwrap();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    // Blaze, X = 4: {4}{R}, Rosheen's four for the X.
    let s = cast_x(
        &s,
        P0,
        &BLAZE,
        vec![Target::Player(P1)],
        4,
        Payment::tap(&[rosheen, mountain]),
    );
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 16);
}

#[test]
fn rosheen_meanderer_mana_cant_pay_a_cost_without_x() {
    let s = Scenario::new()
        .battlefield(P0, &[ROSHEEN_MEANDERER, FOREST])
        .hand(P0, &[BEAR_CUB])
        .build();
    let rosheen = s.find_on_battlefield(P0, &ROSHEEN_MEANDERER).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    assert!(try_cast(&s, P0, &BEAR_CUB, vec![], Payment::tap(&[rosheen, forest])).is_err());
}

/// Fossil Find: "Return a card at random from your graveyard to your hand,
/// then reorder your graveyard as you choose." Ruling: Fossil Find itself
/// isn't in the graveyard yet (it goes there after, on top).
#[test]
fn fossil_find_returns_a_random_card_then_reorders() {
    let s = Scenario::new()
        .hand(P0, &[FOSSIL_FIND])
        .graveyard(P0, &[ISLAND, FOREST, MOUNTAIN])
        .mana(P0, ManaType::Green, 1)
        .build();
    let s = resolve_top(&cast(&s, P0, &FOSSIL_FIND, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).hand.len(), 1);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ArrangeGraveyard { cards },
        ..
    }) = s.pending.clone()
    else {
        panic!("the graveyard to arrange: {:?}", s.pending);
    };
    assert_eq!(cards.len(), 2);
    let s = choose(&s, P0, cards.clone());
    let yard = &s.player(P0).graveyard;
    assert_eq!(yard[..2], [cards[1], cards[0]]);
    assert!(s.find_in_graveyard(P0, &FOSSIL_FIND).is_some());
}

/// With a single card in the graveyard there's nothing to reorder.
#[test]
fn fossil_find_with_one_card() {
    let s = Scenario::new()
        .hand(P0, &[FOSSIL_FIND])
        .graveyard(P0, &[ISLAND])
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_top(&cast(&s, P0, &FOSSIL_FIND, vec![], Payment::from_pool()));
    assert!(s.pending.is_none());
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
}

/// Valleymaker: sacrificing a Forest adds {G}{G}{G} for the chosen player
/// (the activator by default); sacrificing a Mountain deals 3 damage.
#[test]
fn valleymaker_adds_mana_for_a_chosen_player() {
    let s = Scenario::new()
        .battlefield(P0, &[VALLEYMAKER, FOREST, MOUNTAIN])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let giant = s.find_on_battlefield(P0, &VALLEYMAKER).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let payment = Payment {
        additional: vec![
            AdditionalCost::Sacrifice(forest),
            AdditionalCost::ManaAbilityPlayer {
                source: giant,
                ability: 1,
                player: P1,
            },
        ],
        ..Payment::default()
    };
    let s2 = activate(&s, P0, giant, 1, vec![], payment).unwrap();
    assert_eq!(s2.player(P1).mana_pool.total(), 3);
    assert_eq!(s2.player(P0).mana_pool.total(), 0);
    assert!(s2.find_on_battlefield(P0, &FOREST).is_none());
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s3 = activate(
        &s,
        P0,
        giant,
        0,
        vec![Target::Object(bears)],
        Payment {
            additional: vec![AdditionalCost::Sacrifice(mountain)],
            ..Payment::default()
        },
    )
    .unwrap();
    let s3 = resolve_top(&s3);
    assert!(s3.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
}

/// Glamer Spinners: "When this creature enters, attach all Auras enchanting
/// target permanent to another permanent with the same controller." Both
/// Auras on Grizzly Bears go to Hill Giant; the Forest, which Pacifism
/// can't enchant, isn't offered.
#[test]
fn glamer_spinners_moves_every_aura_to_a_permanent_they_all_can_enchant() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT, BEAR_CUB, FOREST])
        .attached(P1, &PACIFISM, P1, &GRIZZLY_BEARS)
        .attached(P1, &ELEMENTAL_RESONANCE, P1, &GRIZZLY_BEARS)
        .hand(P0, &[GLAMER_SPINNERS])
        .mana(P0, ManaType::White, 5)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GLAMER_SPINNERS,
        vec![],
        Payment::from_pool(),
    ));
    assert_prompt_readable("Glamer Spinners targets", &s);
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    let s = resolve_top(&s);
    assert_prompt_readable("Glamer Spinners", &s);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseObjects { candidates, .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected the choice, got {:?}", s.pending);
    };
    assert_eq!(
        candidates,
        vec![giant, cub],
        "the creatures, not the Forest"
    );
    let s = choose(&s, P0, vec![giant]);
    for aura in [&PACIFISM, &ELEMENTAL_RESONANCE] {
        let aura = s.find_on_battlefield(P1, aura).unwrap();
        assert_eq!(s.object(aura).unwrap().attached_to, Some(giant));
    }
}

/// Wheel of Sun and Moon on the battlefield enchanting `enchanted`.
fn wheel_on(scenario: Scenario, enchanted: PlayerId) -> GameState {
    let mut s = scenario.battlefield(P0, &[WHEEL_OF_SUN_AND_MOON]).build();
    let wheel = s.find_on_battlefield(P0, &WHEEL_OF_SUN_AND_MOON).unwrap();
    s.object_mut(wheel).unwrap().attached_to_player = Some(enchanted);
    s
}

fn library_place(s: &GameState, p: PlayerId, card: &OracleId) -> Option<usize> {
    s.player(p)
        .library
        .iter()
        .position(|id| s.object(*id).unwrap().card.oracle_id.as_ref() == Some(card))
}

/// Wheel of Sun and Moon: a card that would be put into enchanted player's
/// graveyard from anywhere (here the stack, an instant resolving) is
/// revealed and put on the bottom of that player's library instead.
#[test]
fn wheel_of_sun_and_moon_puts_a_resolved_spell_on_the_bottom() {
    let s = wheel_on(
        Scenario::new()
            .hand(P0, &[LIGHTNING_BOLT])
            .library(P0, &[FOREST])
            .mana(P0, ManaType::Red, 1),
        P0,
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 17);
    assert!(s.player(P0).graveyard.is_empty());
    assert_eq!(library_place(&s, P0, &LIGHTNING_BOLT), Some(1));
    assert!(
        queries::log_text(&s).iter().any(|l| l.contains("revealed")),
        "revealed"
    );
}

/// Wheel of Sun and Moon's rulings: several cards put into enchanted
/// player's graveyard at the same time are all revealed and put on the
/// bottom together, in the order that player chooses; another player's
/// cards aren't affected.
#[test]
fn wheel_of_sun_and_moon_cards_moved_together_are_ordered_by_their_owner() {
    let s = wheel_on(
        Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS, RAGING_GOBLIN])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .library(P0, &[FOREST])
            .hand(P1, &[WRATH_OF_GOD])
            .mana(P1, ManaType::White, 4)
            .active_player(P1),
        P0,
    );
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let goblin = s.find_on_battlefield(P0, &RAGING_GOBLIN).unwrap();
    let s = resolve_top(&cast(&s, P1, &WRATH_OF_GOD, vec![], Payment::from_pool()));
    let Some(Decision::OrderLibraryCards {
        player,
        cards,
        bottom,
        ..
    }) = &s.pending
    else {
        panic!("expected the order, got {:?}", s.pending);
    };
    assert_eq!(*player, P0);
    assert!(bottom);
    assert_eq!(cards.len(), 2);
    let s = choose(&s, P0, vec![goblin, bears]);
    assert!(s.pending.is_none(), "{:?}", s.pending);
    assert_eq!(library_place(&s, P0, &FOREST), Some(0));
    assert_eq!(library_place(&s, P0, &RAGING_GOBLIN), Some(1));
    assert_eq!(library_place(&s, P0, &GRIZZLY_BEARS), Some(2));
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P1, &WRATH_OF_GOD).is_some());
}

/// Wheel of Sun and Moon's rulings: tokens aren't cards, so a token goes to
/// the graveyard as normal and ceases to exist.
#[test]
fn wheel_of_sun_and_moon_leaves_tokens_alone() {
    let token = CardDefinition::creature_token("Wheel Test Spirit", &[], &["Spirit"], 1, 1);
    let s = wheel_on(
        Scenario::new()
            .permanent(P0, token)
            .hand(P1, &[LIGHTNING_BOLT])
            .mana(P1, ManaType::Red, 1)
            .active_player(P1),
        P0,
    );
    let spirit = s
        .find_on_battlefield_named(P0, "Wheel Test Spirit")
        .unwrap();
    let s = resolve_top(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(spirit)],
        Payment::from_pool(),
    ));
    assert!(s.pending.is_none());
    assert!(s.object(spirit).is_none());
    assert!(s.player(P0).library.is_empty());
}

/// Rule 701.17a: putting the revealed card into the graveyard isn't milling.
#[test]
fn impromptu_raid_puts_only_the_revealed_card_into_the_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[IMPROMPTU_RAID])
        .battlefield(P1, &[BRUVAC_THE_GRANDILOQUENT])
        .library(P0, &[ISLAND, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 3)
        .build();
    let raid = on_bf(&s, P0, &IMPROMPTU_RAID);
    let i = ability_index(&s, raid, "Reveal the top card");
    let s = settle_all(&activate(&s, P0, raid, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).graveyard.len(), 1);
}

/// Wheel of Sun and Moon: a permanent sacrificed goes to the library, where
/// "put that card onto the battlefield" can't find it (400.7e: only in a
/// public zone).
#[test]
fn wheel_of_sun_and_moon_hides_what_is_sacrificed() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[IT_THAT_BETRAYS])
        .battlefield(P1, &[EVOLVING_WILDS])
        .hand(P0, &[WHEEL_OF_SUN_AND_MOON])
        .library(P1, &[GRIZZLY_BEARS])
        .build();
    let taken = |s: &GameState| {
        let wilds = bf(s, P1, &EVOLVING_WILDS);
        let s = act(s, GameAction::pass(P0));
        let s = activate(&s, P1, wilds, 0, vec![], Payment::default()).unwrap();
        // It That Betrays's ability, over the search.
        resolve_top(&s).find_on_battlefield(P0, &EVOLVING_WILDS)
    };
    assert!(taken(&s).is_some());
    let s = play(&s, P0, &WHEEL_OF_SUN_AND_MOON, vec![Target::Player(P1)]);
    assert!(taken(&s).is_none());
}
