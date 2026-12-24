//! Behaviour tests for the colorless Scars of Mirrodin (SOM) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text and rulings.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Clone Shell: "look at the top four cards of your library, exile one
/// face down, then put the rest on the bottom" and "When this creature
/// dies, turn the exiled card face up. If it's a creature card, put it
/// onto the battlefield under your control." Hill Giant is exiled face
/// down; when the Shell dies the Giant enters.
#[test]
fn clone_shell_returns_the_imprinted_creature() {
    let s = Scenario::new()
        .hand(P0, &[CLONE_SHELL])
        .hand(P1, &[MURDER])
        .library(P0, &[HILL_GIANT, FOREST, FOREST, FOREST, ISLAND])
        .mana(P0, ManaType::Colorless, 5)
        .mana(P1, ManaType::Black, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &CLONE_SHELL, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    assert_prompt_readable("Clone Shell", &s);
    let giant = s
        .player(P0)
        .library
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.oracle_id.as_ref() == Some(&HILL_GIANT))
        .unwrap();
    let mut s = choose(&s, P0, vec![giant]);
    // The rest go to the bottom in an order the player chooses.
    for _ in 0..3 {
        if s.pending.is_none() {
            break;
        }
        assert_prompt_readable("Clone Shell order", &s);
        let Some(Decision::EffectChoice {
            choice: EffectChoice::OrderCards { cards, .. },
            ..
        }) = s.pending.clone()
        else {
            break;
        };
        s = choose(&s, P0, cards);
    }
    assert!(s.pending.is_none(), "{:?}", s.pending);
    let exiled: Vec<ObjectId> = s.objects_matching(&ObjectFilter::card_in_exile(), P0, None);
    assert_eq!(exiled.len(), 1);
    assert!(s.object(exiled[0]).unwrap().face_down);
    assert_eq!(s.player(P0).library.len(), 4);
    let shell = s.find_on_battlefield(P0, &CLONE_SHELL).unwrap();
    let s = GameState {
        priority: Some(P1),
        ..s
    };
    let s = resolve_top(&cast(
        &s,
        P1,
        &MURDER,
        vec![Target::Object(shell)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some());
}

fn charge() -> CounterKind {
    CounterKind::Named("charge".to_string())
}

fn sacrificing(id: ObjectId) -> Payment {
    Payment {
        additional: vec![AdditionalCost::Sacrifice(id)],
        ..Payment::from_pool()
    }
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

/// Argentum Armor: "Equipped creature gets +6/+6. Whenever equipped creature
/// attacks, destroy target permanent." Ruling: any permanent, resolving in
/// the declare attackers step.
#[test]
fn argentum_armor_destroys_a_permanent_when_the_creature_attacks() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .attached(P0, &ARGENTUM_ARMOR, P0, &GRIZZLY_BEARS)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(8), Some(8)));
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[bears], P1);
    let s = choose_targets(&s, P0, vec![Target::Object(giant)]);
    let s = settle(&s);
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
}

/// Auriok Replica: "{W}, Sacrifice this creature: Prevent all damage a source
/// of your choice would deal to you this turn." Ruling: only the damage dealt
/// to you; other sources still hurt.
#[test]
fn auriok_replica_prevents_one_sources_damage_to_you() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[AURIOK_REPLICA, PLAINS])
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS])
        .build();
    let replica = s.find_on_battlefield(P0, &AURIOK_REPLICA).unwrap();
    let plains = s.find_on_battlefield(P0, &PLAINS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = to_declare_attackers(&s);
    let s = attack(&s, P1, &[giant, bears], P0);
    let s = act(&s, GameAction::pass(P1));
    let i = ability_index(&s, replica, "Prevent all damage");
    let s = resolve_top(&activate(&s, P0, replica, i, vec![], Payment::tap(&[plains])).unwrap());
    assert!(
        s.find_on_battlefield(P0, &AURIOK_REPLICA).is_none(),
        "sacrificed"
    );
    let s = choose(&s, P0, vec![giant]);
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert_eq!(s.player(P0).life, 18, "only the Bears' damage");
}

/// Barbed Battlegear: "Equipped creature gets +4/-1."
#[test]
fn barbed_battlegear_gives_plus_four_minus_one() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &BARBED_BATTLEGEAR, P0, &GRIZZLY_BEARS)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(6), Some(1)));
}

/// Bladed Pinions: "Equipped creature has flying and first strike. Equip
/// {2}" - attached with the equip ability.
#[test]
fn bladed_pinions_equips_for_two_and_grants_flying_and_first_strike() {
    let s = Scenario::new()
        .battlefield(P0, &[BLADED_PINIONS, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let pinions = s.find_on_battlefield(P0, &BLADED_PINIONS).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(!s.has_keyword(bears, Keyword::Flying));
    let i = ability_index(&s, pinions, "Equip");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            pinions,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.has_keyword(bears, Keyword::Flying));
    assert!(s.has_keyword(bears, Keyword::FirstStrike));
}

/// Chimeric Mass: "enters with X charge counters. {1}: Until end of turn,
/// this artifact becomes a Construct artifact creature with 'power and
/// toughness each equal to the number of charge counters on it.'"
#[test]
fn chimeric_mass_becomes_a_creature_sized_by_its_counters() {
    let s = Scenario::new()
        .hand(P0, &[CHIMERIC_MASS])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &CHIMERIC_MASS,
        vec![],
        3,
        Payment::from_pool(),
    ));
    let mass = s.find_on_battlefield(P0, &CHIMERIC_MASS).unwrap();
    assert_eq!(s.object(mass).unwrap().counter(&charge()), 3);
    assert_eq!(s.power(mass), None, "not a creature yet");
    let i = ability_index(&s, mass, "becomes a Construct");
    let s = resolve_top(&activate(&s, P0, mass, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(mass), s.toughness(mass)), (Some(3), Some(3)));
    let c = s.characteristics(mass).unwrap();
    assert!(c.types.contains(&CardType::Artifact) && c.types.contains(&CardType::Creature));
    assert!(c.has_subtype("Construct"));
}

/// Chimeric Mass ruling: with no charge counters it becomes a 0/0 and dies.
#[test]
fn chimeric_mass_with_no_counters_dies_as_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[CHIMERIC_MASS])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let mass = s.find_on_battlefield(P0, &CHIMERIC_MASS).unwrap();
    let i = ability_index(&s, mass, "becomes a Construct");
    let s = settle(&activate(&s, P0, mass, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P0, &CHIMERIC_MASS).is_none());
}

/// Chrome Steed: "Metalcraft - This creature gets +2/+2 as long as you
/// control three or more artifacts" (it is one itself).
#[test]
fn chrome_steed_grows_with_metalcraft() {
    let s = Scenario::new()
        .battlefield(P0, &[CHROME_STEED, SOL_RING, SOL_RING])
        .build();
    let id = s.find_on_battlefield(P0, &CHROME_STEED).unwrap();
    assert_eq!((s.power(id), s.toughness(id)), (Some(4), Some(4)));
    let s = Scenario::new()
        .battlefield(P0, &[CHROME_STEED, SOL_RING])
        .build();
    let id = s.find_on_battlefield(P0, &CHROME_STEED).unwrap();
    assert_eq!((s.power(id), s.toughness(id)), (Some(2), Some(2)));
}

/// Contagion Clasp: "When this artifact enters, put a -1/-1 counter on target
/// creature. {4}, {T}: Proliferate."
#[test]
fn contagion_clasp_counters_then_proliferates() {
    let s = Scenario::new()
        .hand(P0, &[CONTAGION_CLASP])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let c = resolve_top(&cast(
        &s,
        P0,
        &CONTAGION_CLASP,
        vec![],
        Payment::from_pool(),
    ));
    let c = settle(&choose_targets(&c, P0, vec![Target::Object(giant)]));
    assert_eq!(c.power(giant), Some(2));
    let clasp = c.find_on_battlefield(P0, &CONTAGION_CLASP).unwrap();
    let s = Scenario::new()
        .battlefield(P0, &[CONTAGION_CLASP])
        .battlefield(P1, &[HILL_GIANT])
        .counters(P1, &HILL_GIANT, CounterKind::MinusOneMinusOne, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let _ = clasp;
    let clasp = s.find_on_battlefield(P0, &CONTAGION_CLASP).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let i = ability_index(&s, clasp, "Proliferate");
    let s = resolve_top(&activate(&s, P0, clasp, i, vec![], Payment::from_pool()).unwrap());
    let s = choose_targets(&s, P0, vec![Target::Object(giant)]);
    assert_eq!(
        s.object(giant)
            .unwrap()
            .counter(&CounterKind::MinusOneMinusOne),
        2
    );
}

/// Contagion Engine: "When this artifact enters, put a -1/-1 counter on each
/// creature target player controls. {4}, {T}: Proliferate twice."
#[test]
fn contagion_engine_shrinks_a_players_creatures_and_proliferates_twice() {
    let s = Scenario::new()
        .hand(P0, &[CONTAGION_ENGINE])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, SERRA_ANGEL])
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let c = resolve_top(&cast(
        &s,
        P0,
        &CONTAGION_ENGINE,
        vec![],
        Payment::from_pool(),
    ));
    let c = settle(&choose_targets(&c, P0, vec![Target::Player(P1)]));
    assert_eq!(c.power(giant), Some(2));
    assert_eq!(c.power(angel), Some(3));
    assert_eq!(c.power(bears), Some(2), "not yours");
    let s = Scenario::new()
        .battlefield(P0, &[CONTAGION_ENGINE])
        .battlefield(P1, &[SERRA_ANGEL])
        .counters(P1, &SERRA_ANGEL, CounterKind::MinusOneMinusOne, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let engine = s.find_on_battlefield(P0, &CONTAGION_ENGINE).unwrap();
    let giant = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let i = ability_index(&s, engine, "Proliferate twice");
    let s = resolve_top(&activate(&s, P0, engine, i, vec![], Payment::from_pool()).unwrap());
    let s = choose_targets(&s, P0, vec![Target::Object(giant)]);
    let s = choose_targets(&s, P0, vec![Target::Object(giant)]);
    assert_eq!(
        s.object(giant)
            .unwrap()
            .counter(&CounterKind::MinusOneMinusOne),
        3
    );
}

/// Copper Myr and Gold Myr: "{T}: Add {G}" / "{T}: Add {W}".
#[test]
fn copper_and_gold_myr_tap_for_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[COPPER_MYR, GOLD_MYR])
        .build();
    let copper = s.find_on_battlefield(P0, &COPPER_MYR).unwrap();
    let gold = s.find_on_battlefield(P0, &GOLD_MYR).unwrap();
    let mana_ability = |s: &GameState, id| {
        s.abilities_of(id)
            .iter()
            .position(|a| matches!(a, Ability::Activated(a) if a.mana_ability))
            .unwrap()
    };
    let g = activate(
        &s,
        P0,
        copper,
        mana_ability(&s, copper),
        vec![],
        Payment::default(),
    )
    .unwrap();
    assert_eq!(g.player(P0).mana_pool.get(ManaType::Green), 1);
    let w = activate(
        &s,
        P0,
        gold,
        mana_ability(&s, gold),
        vec![],
        Payment::default(),
    )
    .unwrap();
    assert_eq!(w.player(P0).mana_pool.get(ManaType::White), 1);
    assert!(
        s.characteristics(copper)
            .unwrap()
            .types
            .contains(&CardType::Artifact)
    );
}

/// Corpse Cur: "Infect. When this creature enters, you may return target
/// creature card with infect from your graveyard to your hand."
#[test]
fn corpse_cur_returns_an_infect_creature_card() {
    let s = Scenario::new()
        .hand(P0, &[CORPSE_CUR])
        .graveyard(P0, &[CONTAGIOUS_NIM, GRIZZLY_BEARS])
        .graveyard(P1, &[PLAGUE_STINGER])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let nim = s.find_in_graveyard(P0, &CONTAGIOUS_NIM).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_in_graveyard(P1, &PLAGUE_STINGER).unwrap();
    let c = resolve_top(&cast(&s, P0, &CORPSE_CUR, vec![], Payment::from_pool()));
    for bad in [bears, theirs] {
        assert!(
            apply(
                &c,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![Target::Object(bad)]
                },
                &ApplyFlags::NONE
            )
            .is_err()
        );
    }
    let c = resolve_top(&choose_targets(&c, P0, vec![Target::Object(nim)]));
    let yes = option(&c, P0, 1);
    assert!(yes.find_in_hand(P0, &CONTAGIOUS_NIM).is_some());
    let no = option(&c, P0, 0);
    assert!(no.find_in_graveyard(P0, &CONTAGIOUS_NIM).is_some());
}

/// Culling Dais: "{T}, Sacrifice a creature: Put a charge counter on this
/// artifact. {1}, Sacrifice this artifact: Draw a card for each charge
/// counter on this artifact."
#[test]
fn culling_dais_collects_counters_and_draws() {
    let s = Scenario::new()
        .battlefield(P0, &[CULLING_DAIS, GRIZZLY_BEARS])
        .library(P0, &[ISLAND, FOREST, ISLAND])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let dais = s.find_on_battlefield(P0, &CULLING_DAIS).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, dais, "Put a charge counter");
    let s = resolve_top(&activate(&s, P0, dais, i, vec![], sacrificing(bears)).unwrap());
    assert_eq!(s.object(dais).unwrap().counter(&charge()), 1);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    let loaded = Scenario::new()
        .battlefield(P0, &[CULLING_DAIS])
        .counters(P0, &CULLING_DAIS, charge(), 3)
        .library(P0, &[ISLAND, FOREST, ISLAND, FOREST])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let dais = loaded.find_on_battlefield(P0, &CULLING_DAIS).unwrap();
    let j = ability_index(&loaded, dais, "Draw a card for each");
    let d = resolve_top(&activate(&loaded, P0, dais, j, vec![], Payment::from_pool()).unwrap());
    assert_eq!(d.player(P0).hand.len(), 3, "its last counters count");
}

/// Darksteel Juggernaut: "Indestructible. Its power and toughness are each
/// equal to the number of artifacts you control. This creature attacks each
/// combat if able."
#[test]
fn darksteel_juggernaut_counts_artifacts_and_must_attack() {
    let s = Scenario::new()
        .battlefield(P0, &[DARKSTEEL_JUGGERNAUT, SOL_RING, SOL_RING])
        .battlefield(P1, &[SOL_RING])
        .build();
    let jug = s.find_on_battlefield(P0, &DARKSTEEL_JUGGERNAUT).unwrap();
    assert_eq!((s.power(jug), s.toughness(jug)), (Some(3), Some(3)));
    assert!(s.has_keyword(jug, Keyword::Indestructible));
    let s = to_declare_attackers(&s);
    assert!(try_declare_attack(&s, P0, &[], P1).is_err(), "must attack");
    assert!(try_declare_attack(&s, P0, &[jug], P1).is_ok());
}

/// Darksteel Myr: an indestructible 0/1 (it still dies at 0 toughness).
#[test]
fn darksteel_myr_survives_destroy_effects() {
    let s = Scenario::new()
        .battlefield(P0, &[DARKSTEEL_MYR])
        .hand(P1, &[MURDER])
        .active_player(P1)
        .mana(P1, ManaType::Black, 3)
        .build();
    let myr = s.find_on_battlefield(P0, &DARKSTEEL_MYR).unwrap();
    let s = settle(&cast(
        &s,
        P1,
        &MURDER,
        vec![Target::Object(myr)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &DARKSTEEL_MYR).is_some());
}

/// Darksteel Sentinel: flash, vigilance, indestructible.
#[test]
fn darksteel_sentinel_has_flash_vigilance_and_indestructible() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P0, &[DARKSTEEL_SENTINEL])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&cast(
        &s,
        P0,
        &DARKSTEEL_SENTINEL,
        vec![],
        Payment::from_pool(),
    ));
    let sentinel = s.find_on_battlefield(P0, &DARKSTEEL_SENTINEL).unwrap();
    assert!(s.has_keyword(sentinel, Keyword::Vigilance));
    assert!(s.has_keyword(sentinel, Keyword::Indestructible));
}

/// Darksteel Axe: "Indestructible. Equipped creature gets +2/+0. Equip {2}."
/// Ruling: the Equipment is indestructible, not the creature.
#[test]
fn darksteel_axe_is_indestructible_and_pumps_its_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &DARKSTEEL_AXE, P0, &GRIZZLY_BEARS)
        .hand(P1, &[SHATTER])
        .active_player(P1)
        .mana(P1, ManaType::Red, 1)
        .mana(P1, ManaType::Colorless, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let axe = s.find_on_battlefield(P0, &DARKSTEEL_AXE).unwrap();
    assert_eq!(s.power(bears), Some(4));
    assert!(!s.has_keyword(bears, Keyword::Indestructible));
    let s = settle(&cast(
        &s,
        P1,
        &SHATTER,
        vec![Target::Object(axe)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &DARKSTEEL_AXE).is_some());
}

/// Echo Circlet: "Equipped creature can block an additional creature each
/// combat."
#[test]
fn echo_circlet_lets_the_creature_block_two() {
    let build = |circlet: bool| {
        let mut sc = Scenario::new()
            .active_player(P1)
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS]);
        if circlet {
            sc = sc.attached(P0, &ECHO_CIRCLET, P0, &GRIZZLY_BEARS);
        }
        sc.build()
    };
    let go = |s: GameState| {
        let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
        let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
        let angel = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
        let blocker = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
        let _ = bears;
        let s = to_declare_attackers(&s);
        let s = attack(&s, P1, &[giant, angel], P0);
        let s = to_declare_blockers(&s);
        try_declare_blocks(&s, P0, &[(blocker, giant), (blocker, angel)]).is_ok()
    };
    assert!(go(build(true)));
    assert!(!go(build(false)));
}

/// Etched Champion: "Metalcraft - This creature has protection from each
/// color as long as you control three or more artifacts."
#[test]
fn etched_champion_has_protection_from_colors_with_metalcraft() {
    let build = |rings: usize| {
        let mut mine = vec![ETCHED_CHAMPION];
        mine.extend(std::iter::repeat_n(SOL_RING, rings));
        Scenario::new()
            .active_player(P1)
            .battlefield(P0, &mine)
            .hand(P1, &[LIGHTNING_BOLT])
            .mana(P1, ManaType::Red, 1)
            .build()
    };
    let bolt = |s: &GameState| {
        let id = s.find_on_battlefield(P0, &ETCHED_CHAMPION).unwrap();
        try_cast(
            s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Object(id)],
            Payment::from_pool(),
        )
    };
    assert!(bolt(&build(2)).is_err());
    assert!(bolt(&build(1)).is_ok());
}

/// Flight Spellbomb: "{T}, Sacrifice this artifact: Target creature gains
/// flying until end of turn. When this artifact is put into a graveyard from
/// the battlefield, you may pay {U}. If you do, draw a card."
#[test]
fn flight_spellbomb_grants_flying_and_may_cycle() {
    let s = Scenario::new()
        .battlefield(P0, &[FLIGHT_SPELLBOMB, GRIZZLY_BEARS])
        .library(P0, &[ISLAND, FOREST])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let bomb = s.find_on_battlefield(P0, &FLIGHT_SPELLBOMB).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, bomb, "gains flying");
    let c = activate(
        &s,
        P0,
        bomb,
        i,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    )
    .unwrap();
    // The graveyard trigger sits above the ability and resolves first.
    let c = resolve_top(&c);
    let paid = settle(&pay(&c, P0, Some(Payment::from_pool())));
    assert!(paid.has_keyword(bears, Keyword::Flying));
    assert_eq!(paid.player(P0).hand.len(), 1);
    let declined = settle(&pay(&c, P0, None));
    assert!(declined.has_keyword(bears, Keyword::Flying));
    assert_eq!(declined.player(P0).hand.len(), 0);
}

/// Glint Hawk Idol: "{W}: This artifact becomes a 2/2 Bird artifact creature
/// with flying until end of turn." And its trigger on another artifact
/// entering (not itself).
#[test]
fn glint_hawk_idol_becomes_a_bird() {
    let s = Scenario::new()
        .battlefield(P0, &[GLINT_HAWK_IDOL])
        .mana(P0, ManaType::White, 1)
        .build();
    let idol = s.find_on_battlefield(P0, &GLINT_HAWK_IDOL).unwrap();
    let i = ability_index(&s, idol, "{W}: This artifact becomes");
    let s = resolve_top(&activate(&s, P0, idol, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(idol), s.toughness(idol)), (Some(2), Some(2)));
    assert!(s.has_keyword(idol, Keyword::Flying));
    let c = s.characteristics(idol).unwrap();
    assert!(c.has_subtype("Bird"));
    assert!(c.types.contains(&CardType::Artifact) && c.types.contains(&CardType::Creature));
}

#[test]
fn glint_hawk_idol_may_animate_when_another_artifact_enters() {
    let s = Scenario::new()
        .battlefield(P0, &[GLINT_HAWK_IDOL])
        .hand(P0, &[SOL_RING])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let idol = s.find_on_battlefield(P0, &GLINT_HAWK_IDOL).unwrap();
    let c = cast(&s, P0, &SOL_RING, vec![], Payment::from_pool());
    let c = resolve_top(&c);
    let c = resolve_top(&c);
    let yes = option(&c, P0, 1);
    assert_eq!(yes.power(idol), Some(2));
    let no = option(&c, P0, 0);
    assert_eq!(no.power(idol), None);
}

/// Golden Urn: "At the beginning of your upkeep, you may put a charge
/// counter on this artifact. {T}, Sacrifice this artifact: You gain life
/// equal to the number of charge counters on this artifact."
#[test]
fn golden_urn_gains_life_for_its_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[GOLDEN_URN])
        .counters(P0, &GOLDEN_URN, charge(), 4)
        .build();
    let urn = s.find_on_battlefield(P0, &GOLDEN_URN).unwrap();
    let i = ability_index(&s, urn, "gain life equal");
    let s = resolve_top(&activate(&s, P0, urn, i, vec![], Payment::default()).unwrap());
    assert_eq!(s.player(P0).life, 24, "its last counters count");
}

#[test]
fn golden_urn_may_add_a_counter_each_upkeep() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[GOLDEN_URN])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let urn = s.find_on_battlefield(P0, &GOLDEN_URN).unwrap();
    let s = advance_until(&s, |s| {
        s.turn.step == Step::Upkeep && s.turn.active_player == P0 && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    let yes = option(&s, P0, 1);
    assert_eq!(yes.object(urn).unwrap().counter(&charge()), 1);
    let no = option(&s, P0, 0);
    assert_eq!(no.object(urn).unwrap().counter(&charge()), 0);
}

/// Golem Artisan: "{2}: Target artifact creature gets +1/+1 until end of
/// turn. {2}: Target artifact creature gains your choice of flying, trample,
/// or haste until end of turn." Ruling: it may target itself; the choice is
/// made on resolution.
#[test]
fn golem_artisan_pumps_and_grants_an_artifact_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[GOLEM_ARTISAN, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let artisan = s.find_on_battlefield(P0, &GOLEM_ARTISAN).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let pump = ability_index(&s, artisan, "gets +1/+1");
    let grant = ability_index(&s, artisan, "your choice");
    assert!(
        activate(
            &s,
            P0,
            artisan,
            pump,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            artisan,
            pump,
            vec![Target::Object(artisan)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.power(artisan), Some(4));
    let s = resolve_top(
        &activate(
            &s,
            P0,
            artisan,
            grant,
            vec![Target::Object(artisan)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let flying = option(&s, P0, 0);
    assert!(flying.has_keyword(artisan, Keyword::Flying));
    let haste = option(&s, P0, 2);
    assert!(haste.has_keyword(artisan, Keyword::Haste));
}

/// Golem Foundry: "Whenever you cast an artifact spell, you may put a charge
/// counter on this artifact. Remove three charge counters from this artifact:
/// Create a 3/3 colorless Golem artifact creature token."
#[test]
fn golem_foundry_collects_counters_and_makes_a_golem() {
    let s = Scenario::new()
        .battlefield(P0, &[GOLEM_FOUNDRY])
        .hand(P0, &[SOL_RING])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let foundry = s.find_on_battlefield(P0, &GOLEM_FOUNDRY).unwrap();
    let c = resolve_top(&cast(&s, P0, &SOL_RING, vec![], Payment::from_pool()));
    let yes = option(&c, P0, 1);
    assert_eq!(yes.object(foundry).unwrap().counter(&charge()), 1);
    let no = option(&c, P0, 0);
    assert_eq!(no.object(foundry).unwrap().counter(&charge()), 0);
    let loaded = Scenario::new()
        .battlefield(P0, &[GOLEM_FOUNDRY])
        .counters(P0, &GOLEM_FOUNDRY, charge(), 3)
        .build();
    let foundry = loaded.find_on_battlefield(P0, &GOLEM_FOUNDRY).unwrap();
    let i = ability_index(&loaded, foundry, "Create a 3/3");
    let g = resolve_top(&activate(&loaded, P0, foundry, i, vec![], Payment::default()).unwrap());
    assert_eq!(count_named(&g, P0, "Golem Token"), 1);
    assert_eq!(g.object(foundry).unwrap().counter(&charge()), 0);
    let short = Scenario::new()
        .battlefield(P0, &[GOLEM_FOUNDRY])
        .counters(P0, &GOLEM_FOUNDRY, charge(), 2)
        .build();
    let foundry = short.find_on_battlefield(P0, &GOLEM_FOUNDRY).unwrap();
    assert!(activate(&short, P0, foundry, i, vec![], Payment::default()).is_err());
}

/// Auriok Replica: Oracle text is "Prevent all damage a source of your
/// choice would deal to you this turn" (not "the next time"): both strikes of
/// a double striker are prevented.
#[test]
fn auriok_replica_prevents_every_hit_from_the_chosen_source_this_turn() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[AURIOK_REPLICA, PLAINS])
        .battlefield(P1, &[AURIOK_EDGEWRIGHT, SOL_RING, SOL_RING, SOL_RING])
        .build();
    let replica = s.find_on_battlefield(P0, &AURIOK_REPLICA).unwrap();
    let plains = s.find_on_battlefield(P0, &PLAINS).unwrap();
    let edge = s.find_on_battlefield(P1, &AURIOK_EDGEWRIGHT).unwrap();
    let s = to_declare_attackers(&s);
    let s = attack(&s, P1, &[edge], P0);
    let s = act(&s, GameAction::pass(P1));
    let i = ability_index(&s, replica, "Prevent all damage");
    let s = resolve_top(&activate(&s, P0, replica, i, vec![], Payment::tap(&[plains])).unwrap());
    let s = choose(&s, P0, vec![edge]);
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert_eq!(s.player(P0).life, 20, "neither strike got through");
}

fn mana_ability_index(s: &GameState, id: ObjectId) -> usize {
    s.abilities_of(id)
        .iter()
        .position(|a| matches!(a, Ability::Activated(a) if a.mana_ability))
        .unwrap()
}

/// Golem's Heart: "Whenever a player casts an artifact spell, you may gain 1
/// life." Any player's, not just yours.
#[test]
fn golems_heart_gains_life_for_any_players_artifact_spell() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[GOLEMS_HEART])
        .hand(P1, &[SOL_RING, GRIZZLY_BEARS])
        .mana(P1, ManaType::Colorless, 1)
        .mana(P1, ManaType::Green, 2)
        .build();
    let c = cast(&s, P1, &SOL_RING, vec![], Payment::from_pool());
    let c = resolve_top(&c);
    let yes = option(&c, P0, 1);
    assert_eq!(yes.player(P0).life, 21);
    let no = option(&c, P0, 0);
    assert_eq!(no.player(P0).life, 20);
    let bears = cast(&s, P1, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    assert_eq!(bears.stack.len(), 1, "no trigger for a creature spell");
}

/// Grafted Exoskeleton: "+2/+2 and infect. Whenever this Equipment becomes
/// unattached from a permanent, sacrifice that permanent."
#[test]
fn grafted_exoskeleton_sacrifices_the_creature_it_leaves() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .attached(P0, &GRAFTED_EXOSKELETON, P0, &GRIZZLY_BEARS)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let exo = s.find_on_battlefield(P0, &GRAFTED_EXOSKELETON).unwrap();
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(4), Some(4)));
    assert!(s.has_keyword(bears, Keyword::Infect));
    let i = ability_index(&s, exo, "Equip");
    let s = settle(
        &activate(
            &s,
            P0,
            exo,
            i,
            vec![Target::Object(giant)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(
        s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none(),
        "sacrificed"
    );
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some());
}

/// Heavy Arbalest: "Equipped creature doesn't untap during its controller's
/// untap step. Equipped creature has '{T}: This creature deals 2 damage to
/// any target.'"
#[test]
fn heavy_arbalest_shoots_and_keeps_the_creature_tapped() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &HEAVY_ARBALEST, P0, &GRIZZLY_BEARS)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, bears, "2 damage to any target");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            bears,
            i,
            vec![Target::Player(P1)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 18);
    assert!(s.object(bears).unwrap().tapped);
    let s = advance_until(&s, |s| {
        s.turn.number >= 3 && s.turn.step == Step::Upkeep && s.turn.active_player == P0
    });
    assert!(s.object(bears).unwrap().tapped, "it didn't untap");
}

/// Horizon Spellbomb: "{2}, {T}, Sacrifice: Search for a basic land card, put
/// it into your hand. When put into a graveyard from the battlefield, you may
/// pay {G}. If you do, draw a card." Ruling: the draw is decided first.
#[test]
fn horizon_spellbomb_fetches_a_land_and_may_draw() {
    let s = Scenario::new()
        .battlefield(P0, &[HORIZON_SPELLBOMB])
        .library(P0, &[SOL_RING, FOREST, ISLAND])
        .mana(P0, ManaType::Colorless, 2)
        .mana(P0, ManaType::Green, 1)
        .build();
    let bomb = s.find_on_battlefield(P0, &HORIZON_SPELLBOMB).unwrap();
    let i = ability_index(&s, bomb, "basic land");
    let c = activate(&s, P0, bomb, i, vec![], Payment::from_pool()).unwrap();
    let c = resolve_top(&c);
    let paid = pay(&c, P0, Some(Payment::from_pool()));
    let paid = settle(&paid);
    let forest = find_in_library(&paid, P0, &FOREST).unwrap();
    let paid = choose(&paid, P0, vec![forest]);
    assert_eq!(paid.player(P0).hand.len(), 2, "a drawn card and the land");
    let declined = settle(&pay(&c, P0, None));
    let island = find_in_library(&declined, P0, &ISLAND).unwrap();
    let declined = choose(&declined, P0, vec![island]);
    assert_eq!(declined.player(P0).hand.len(), 1);
}

/// Nihil Spellbomb: "{T}, Sacrifice this artifact: Exile target player's
/// graveyard." Ruling: any player, even with an empty graveyard.
#[test]
fn nihil_spellbomb_exiles_a_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[NIHIL_SPELLBOMB])
        .graveyard(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .build();
    let bomb = s.find_on_battlefield(P0, &NIHIL_SPELLBOMB).unwrap();
    let i = ability_index(&s, bomb, "Exile target player's graveyard");
    let c = activate(
        &s,
        P0,
        bomb,
        i,
        vec![Target::Player(P1)],
        Payment::default(),
    )
    .unwrap();
    let c = resolve_top(&c);
    let c = pay(&c, P0, None);
    let c = settle(&c);
    assert!(c.player(P1).graveyard.is_empty());
    assert_eq!(c.exile.len(), 2);
}

/// Origin Spellbomb: "{1}, {T}, Sacrifice this artifact: Create a 1/1
/// colorless Myr artifact creature token."
#[test]
fn origin_spellbomb_makes_a_myr() {
    let s = Scenario::new()
        .battlefield(P0, &[ORIGIN_SPELLBOMB])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let bomb = s.find_on_battlefield(P0, &ORIGIN_SPELLBOMB).unwrap();
    let i = ability_index(&s, bomb, "Create a 1/1");
    let c = activate(&s, P0, bomb, i, vec![], Payment::from_pool()).unwrap();
    let c = resolve_top(&c);
    let c = settle(&pay(&c, P0, None));
    assert_eq!(count_named(&c, P0, "Myr Token"), 1);
}

/// Panic Spellbomb: "{T}, Sacrifice this artifact: Target creature can't
/// block this turn."
#[test]
fn panic_spellbomb_stops_a_creature_blocking() {
    let s = Scenario::new()
        .battlefield(P0, &[PANIC_SPELLBOMB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let bomb = s.find_on_battlefield(P0, &PANIC_SPELLBOMB).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, bomb, "can't block");
    let c = activate(
        &s,
        P0,
        bomb,
        i,
        vec![Target::Object(bears)],
        Payment::default(),
    )
    .unwrap();
    let c = resolve_top(&c);
    let c = settle(&pay(&c, P0, None));
    assert!(c.cant_block(bears));
}

/// Ichorclaw Myr: "Infect. Whenever this creature becomes blocked, it gets
/// +2/+2 until end of turn." Ruling: once, however many block it.
#[test]
fn ichorclaw_myr_grows_once_when_blocked() {
    let s = Scenario::new()
        .battlefield(P0, &[ICHORCLAW_MYR])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .build();
    let myr = s.find_on_battlefield(P0, &ICHORCLAW_MYR).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    assert!(s.has_keyword(myr, Keyword::Infect));
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[myr], P1);
    let s = to_declare_blockers(&s);
    let s = act(
        &s,
        GameAction::declare_blockers(
            P1,
            vec![
                BlockDeclaration {
                    blocker: bears,
                    attacker: myr,
                },
                BlockDeclaration {
                    blocker: giant,
                    attacker: myr,
                },
            ],
        )
        .build(),
    );
    let s = settle(&s);
    assert_eq!((s.power(myr), s.toughness(myr)), (Some(3), Some(3)));
}

/// Infiltration Lens: "Whenever equipped creature becomes blocked by a
/// creature, you may draw two cards."
#[test]
fn infiltration_lens_draws_when_the_creature_is_blocked() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .attached(P0, &INFILTRATION_LENS, P0, &GRIZZLY_BEARS)
        .library(P0, &[ISLAND, FOREST, ISLAND])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[bears], P1);
    let s = to_declare_blockers(&s);
    let s = block(&s, P1, giant, bears);
    let s = settle(&s);
    let yes = option(&s, P0, 1);
    assert_eq!(yes.player(P0).hand.len(), 2);
    let no = option(&s, P0, 0);
    assert_eq!(no.player(P0).hand.len(), 0);
}

/// Iron Myr and Leaden Myr: "{T}: Add {R}" / "{T}: Add {B}".
#[test]
fn iron_and_leaden_myr_tap_for_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[IRON_MYR, LEADEN_MYR])
        .build();
    let iron = s.find_on_battlefield(P0, &IRON_MYR).unwrap();
    let leaden = s.find_on_battlefield(P0, &LEADEN_MYR).unwrap();
    let r = activate(
        &s,
        P0,
        iron,
        mana_ability_index(&s, iron),
        vec![],
        Payment::default(),
    )
    .unwrap();
    assert_eq!(r.player(P0).mana_pool.get(ManaType::Red), 1);
    let b = activate(
        &s,
        P0,
        leaden,
        mana_ability_index(&s, leaden),
        vec![],
        Payment::default(),
    )
    .unwrap();
    assert_eq!(b.player(P0).mana_pool.get(ManaType::Black), 1);
}

/// Kuldotha Forgemaster: "{T}, Sacrifice three artifacts: Search your library
/// for an artifact card, put it onto the battlefield, then shuffle." Ruling:
/// it may be one of the three.
#[test]
fn kuldotha_forgemaster_sacrifices_three_artifacts_to_fetch_one() {
    let s = Scenario::new()
        .battlefield(P0, &[KULDOTHA_FORGEMASTER, SOL_RING, SOL_RING])
        .library(P0, &[ORNITHOPTER, FOREST])
        .build();
    let forge = s.find_on_battlefield(P0, &KULDOTHA_FORGEMASTER).unwrap();
    let rings = s.find_all_on_battlefield(P0, &SOL_RING);
    let i = ability_index(&s, forge, "Search your library for an artifact");
    let pay_three = |ids: &[ObjectId]| Payment {
        additional: ids
            .iter()
            .map(|id| AdditionalCost::Sacrifice(*id))
            .collect(),
        ..Payment::from_pool()
    };
    let c = activate(
        &s,
        P0,
        forge,
        i,
        vec![],
        pay_three(&[forge, rings[0], rings[1]]),
    )
    .unwrap();
    let c = resolve_top(&c);
    let thopter = find_in_library(&c, P0, &ORNITHOPTER).unwrap();
    let c = choose(&c, P0, vec![thopter]);
    assert!(c.find_on_battlefield(P0, &ORNITHOPTER).is_some());
    assert!(c.find_on_battlefield(P0, &KULDOTHA_FORGEMASTER).is_none());
    assert!(activate(&s, P0, forge, i, vec![], pay_three(&[forge, rings[0]])).is_err());
}

/// Liquimetal Coating: "{T}: Target permanent becomes an artifact in addition
/// to its other types until end of turn." Ruling: colors don't change.
#[test]
fn liquimetal_coating_adds_the_artifact_type() {
    let s = Scenario::new()
        .battlefield(P0, &[LIQUIMETAL_COATING, GRIZZLY_BEARS, FOREST])
        .build();
    let coating = s.find_on_battlefield(P0, &LIQUIMETAL_COATING).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, coating, "becomes an artifact");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            coating,
            i,
            vec![Target::Object(bears)],
            Payment::default(),
        )
        .unwrap(),
    );
    let c = s.characteristics(bears).unwrap();
    assert!(c.types.contains(&CardType::Artifact) && c.types.contains(&CardType::Creature));
    assert_eq!(c.colors, vec![Color::Green]);
}

/// Livewire Lash: "Equipped creature gets +2/+0 and has 'Whenever this
/// creature becomes the target of a spell, this creature deals 2 damage to
/// any target.'" Resolves before the spell.
#[test]
fn livewire_lash_zaps_when_the_creature_is_targeted() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &LIVEWIRE_LASH, P0, &GRIZZLY_BEARS)
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(s.power(bears), Some(4));
    let c = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let c = choose_targets(&c, P0, vec![Target::Player(P1)]);
    assert_eq!(c.stack.len(), 2, "above the spell");
    let c = settle(&c);
    assert_eq!(c.player(P1).life, 18);
}

/// Lux Cannon: "{T}: Put a charge counter on this artifact. {T}, Remove three
/// charge counters from this artifact: Destroy target permanent."
#[test]
fn lux_cannon_charges_and_destroys() {
    let s = Scenario::new()
        .battlefield(P0, &[LUX_CANNON])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let cannon = s.find_on_battlefield(P0, &LUX_CANNON).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let charge_i = ability_index(&s, cannon, "Put a charge counter");
    let c = resolve_top(&activate(&s, P0, cannon, charge_i, vec![], Payment::default()).unwrap());
    assert_eq!(c.object(cannon).unwrap().counter(&charge()), 1);
    let fire = ability_index(&s, cannon, "Destroy target permanent");
    assert!(
        activate(
            &s,
            P0,
            cannon,
            fire,
            vec![Target::Object(giant)],
            Payment::default()
        )
        .is_err()
    );
    let loaded = Scenario::new()
        .battlefield(P0, &[LUX_CANNON])
        .counters(P0, &LUX_CANNON, charge(), 3)
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let cannon = loaded.find_on_battlefield(P0, &LUX_CANNON).unwrap();
    let giant = loaded.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let d = resolve_top(
        &activate(
            &loaded,
            P0,
            cannon,
            fire,
            vec![Target::Object(giant)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(d.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert_eq!(d.object(cannon).unwrap().counter(&charge()), 0);
}

/// Memnite: a free 1/1 artifact creature.
#[test]
fn memnite_costs_nothing() {
    let s = Scenario::new().hand(P0, &[MEMNITE]).build();
    let s = resolve_top(&cast(&s, P0, &MEMNITE, vec![], Payment::from_pool()));
    let id = s.find_on_battlefield(P0, &MEMNITE).unwrap();
    assert_eq!((s.power(id), s.toughness(id)), (Some(1), Some(1)));
}

/// Molten-Tail Masticore: "At the beginning of your upkeep, sacrifice this
/// creature unless you discard a card." Discarding keeps it; declining or
/// having no card sacrifices it.
#[test]
fn molten_tail_masticore_needs_a_discard_each_upkeep() {
    let build = |hand: &[OracleId]| {
        Scenario::new()
            .active_player(P1)
            .step(Step::End)
            .battlefield(P0, &[MOLTEN_TAIL_MASTICORE])
            .hand(P0, hand)
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build()
    };
    let to_upkeep = |s: &GameState| {
        advance_until(s, |s| {
            s.turn.step == Step::Upkeep && s.turn.active_player == P0 && !s.stack.is_empty()
        })
    };
    let s = resolve_top(&to_upkeep(&build(&[ISLAND])));
    let hand = s.player(P0).hand.clone();
    let kept = choose(&s, P0, hand[..1].to_vec());
    assert!(
        kept.find_on_battlefield(P0, &MOLTEN_TAIL_MASTICORE)
            .is_some()
    );
    let declined = choose(&s, P0, vec![]);
    assert!(
        declined
            .find_on_battlefield(P0, &MOLTEN_TAIL_MASTICORE)
            .is_none()
    );
}

/// Molten-Tail Masticore: "{4}, Exile a creature card from your graveyard:
/// This creature deals 4 damage to any target. {2}: Regenerate."
#[test]
fn molten_tail_masticore_shoots_and_regenerates() {
    let s = Scenario::new()
        .battlefield(P0, &[MOLTEN_TAIL_MASTICORE])
        .graveyard(P0, &[GRIZZLY_BEARS, SOL_RING])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let masticore = s.find_on_battlefield(P0, &MOLTEN_TAIL_MASTICORE).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let ring = s.find_in_graveyard(P0, &SOL_RING).unwrap();
    let i = ability_index(&s, masticore, "4 damage");
    let pay_exile = |id| Payment {
        additional: vec![AdditionalCost::Exile(id)],
        ..Payment::from_pool()
    };
    assert!(
        activate(
            &s,
            P0,
            masticore,
            i,
            vec![Target::Player(P1)],
            pay_exile(ring)
        )
        .is_err()
    );
    let c = resolve_top(
        &activate(
            &s,
            P0,
            masticore,
            i,
            vec![Target::Player(P1)],
            pay_exile(bears),
        )
        .unwrap(),
    );
    assert_eq!(c.player(P1).life, 16);
    let r = ability_index(&s, masticore, "Regenerate");
    assert!(r != i);
}

/// Moriok Replica: "{1}{B}, Sacrifice this creature: You draw two cards and
/// you lose 2 life."
#[test]
fn moriok_replica_draws_two_for_two_life() {
    let s = Scenario::new()
        .battlefield(P0, &[MORIOK_REPLICA])
        .library(P0, &[ISLAND, FOREST, ISLAND])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let replica = s.find_on_battlefield(P0, &MORIOK_REPLICA).unwrap();
    let i = ability_index(&s, replica, "draw two cards");
    let s = resolve_top(&activate(&s, P0, replica, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.player(P0).life, 18);
    assert!(s.find_on_battlefield(P0, &MORIOK_REPLICA).is_none());
}

/// Mox Opal: "Metalcraft - {T}: Add one mana of any color. Activate only if
/// you control three or more artifacts."
#[test]
fn mox_opal_needs_metalcraft() {
    let s = Scenario::new()
        .battlefield(P0, &[MOX_OPAL, SOL_RING, SOL_RING])
        .build();
    let mox = s.find_on_battlefield(P0, &MOX_OPAL).unwrap();
    let i = mana_ability_index(&s, mox);
    let c = activate_for_mana(&s, P0, mox, i, Payment::default(), ManaType::Red).unwrap();
    assert_eq!(c.player(P0).mana_pool.get(ManaType::Red), 1);
    let two = Scenario::new()
        .battlefield(P0, &[MOX_OPAL, SOL_RING])
        .build();
    let mox = two.find_on_battlefield(P0, &MOX_OPAL).unwrap();
    assert!(activate_for_mana(&two, P0, mox, i, Payment::default(), ManaType::Red).is_err());
}

/// Myr Galvanizer: "Other Myr creatures you control get +1/+1. {1}, {T}:
/// Untap each other Myr you control."
#[test]
fn myr_galvanizer_pumps_and_untaps_other_myr() {
    let s = Scenario::new()
        .battlefield(P0, &[MYR_GALVANIZER, GRIZZLY_BEARS])
        .battlefield_tapped(P0, &[COPPER_MYR, GOLD_MYR])
        .battlefield_tapped(P1, &[IRON_MYR])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let galvanizer = s.find_on_battlefield(P0, &MYR_GALVANIZER).unwrap();
    let copper = s.find_on_battlefield(P0, &COPPER_MYR).unwrap();
    let gold = s.find_on_battlefield(P0, &GOLD_MYR).unwrap();
    let iron = s.find_on_battlefield(P1, &IRON_MYR).unwrap();
    assert_eq!(s.power(galvanizer), Some(2));
    assert_eq!(s.power(copper), Some(2));
    assert_eq!(s.power(iron), Some(1), "not yours");
    let i = ability_index(&s, galvanizer, "Untap each other Myr");
    let s = resolve_top(&activate(&s, P0, galvanizer, i, vec![], Payment::from_pool()).unwrap());
    assert!(!s.object(copper).unwrap().tapped);
    assert!(!s.object(gold).unwrap().tapped);
    assert!(s.object(iron).unwrap().tapped);
}

/// Myr Propagator: "{3}, {T}: Create a token that's a copy of this creature."
#[test]
fn myr_propagator_copies_itself() {
    let s = Scenario::new()
        .battlefield(P0, &[MYR_PROPAGATOR])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let prop = s.find_on_battlefield(P0, &MYR_PROPAGATOR).unwrap();
    let i = ability_index(&s, prop, "Create a token");
    let s = resolve_top(&activate(&s, P0, prop, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(count_named(&s, P0, "Myr Propagator"), 2);
    let token = s
        .find_all_on_battlefield(P0, &MYR_PROPAGATOR)
        .into_iter()
        .find(|id| *id != prop);
    let token = token.or_else(|| {
        s.battlefield.iter().copied().find(|id| {
            *id != prop
                && s.object(*id)
                    .is_some_and(|o| o.card.name == "Myr Propagator")
        })
    });
    let token = token.unwrap();
    assert!(s.object(token).unwrap().card.is_token);
    assert!(s
        .abilities_of(token)
        .iter()
        .any(|a| matches!(a, Ability::Activated(a) if a.text.as_deref().is_some_and(|t| t.contains("Create a token")))));
}

/// Myr Reservoir: "{T}: Add {C}{C}. Spend this mana only to cast Myr spells
/// or activate abilities of Myr. {3}, {T}: Return target Myr card from your
/// graveyard to your hand."
#[test]
fn myr_reservoir_mana_is_for_myr_only() {
    let s = Scenario::new()
        .battlefield(P0, &[MYR_RESERVOIR])
        .hand(P0, &[COPPER_MYR, GRIZZLY_BEARS])
        .build();
    let reservoir = s.find_on_battlefield(P0, &MYR_RESERVOIR).unwrap();
    let i = mana_ability_index(&s, reservoir);
    let c = activate(&s, P0, reservoir, i, vec![], Payment::default()).unwrap();
    assert_eq!(c.player(P0).mana_pool.get(ManaType::Colorless), 2);
    assert!(try_cast(&c, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()).is_err());
    let c = resolve_top(&cast(&c, P0, &COPPER_MYR, vec![], Payment::from_pool()));
    assert!(c.find_on_battlefield(P0, &COPPER_MYR).is_some());
}

#[test]
fn myr_reservoir_returns_a_myr_card() {
    let s = Scenario::new()
        .battlefield(P0, &[MYR_RESERVOIR])
        .graveyard(P0, &[COPPER_MYR, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let reservoir = s.find_on_battlefield(P0, &MYR_RESERVOIR).unwrap();
    let myr = s.find_in_graveyard(P0, &COPPER_MYR).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, reservoir, "Return target Myr");
    assert!(
        activate(
            &s,
            P0,
            reservoir,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let c = resolve_top(
        &activate(
            &s,
            P0,
            reservoir,
            i,
            vec![Target::Object(myr)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(c.find_in_hand(P0, &COPPER_MYR).is_some());
}

/// Necrogen Censer: "enters with two charge counters. {T}, Remove a charge
/// counter: Target player loses 2 life."
#[test]
fn necrogen_censer_drains_twice() {
    let s = Scenario::new()
        .hand(P0, &[NECROGEN_CENSER])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &NECROGEN_CENSER,
        vec![],
        Payment::from_pool(),
    ));
    let censer = s.find_on_battlefield(P0, &NECROGEN_CENSER).unwrap();
    assert_eq!(s.object(censer).unwrap().counter(&charge()), 2);
    let i = ability_index(&s, censer, "loses 2 life");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            censer,
            i,
            vec![Target::Player(P1)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.object(censer).unwrap().counter(&charge()), 1);
}

/// Necropede: "Infect. When this creature dies, you may put a -1/-1 counter on
/// target creature."
#[test]
fn necropede_shrinks_a_creature_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[NECROPEDE])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let necropede = s.find_on_battlefield(P0, &NECROPEDE).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    assert!(s.has_keyword(necropede, Keyword::Infect));
    let c = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(necropede)],
        Payment::from_pool(),
    );
    let c = resolve_top(&c);
    let c = choose_targets(&c, P0, vec![Target::Object(giant)]);
    let c = resolve_top(&c);
    let yes = option(&c, P0, 1);
    assert_eq!(yes.power(giant), Some(2));
    let no = option(&c, P0, 0);
    assert_eq!(no.power(giant), Some(3));
}

/// Neurok Replica: "{1}{U}, Sacrifice this creature: Return target creature to
/// its owner's hand." Ruling: targeting itself fizzles.
#[test]
fn neurok_replica_bounces_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[NEUROK_REPLICA])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let replica = s.find_on_battlefield(P0, &NEUROK_REPLICA).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let i = ability_index(&s, replica, "Return target creature");
    let c = settle(
        &activate(
            &s,
            P0,
            replica,
            i,
            vec![Target::Object(giant)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(c.find_in_hand(P1, &HILL_GIANT).is_some());
    let own = settle(
        &activate(
            &s,
            P0,
            replica,
            i,
            vec![Target::Object(replica)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(
        own.find_in_hand(P0, &NEUROK_REPLICA).is_none(),
        "it fizzled"
    );
    assert!(own.find_on_battlefield(P1, &HILL_GIANT).is_some());
}

/// Nim Deathmantle: "+2/+2, intimidate, and is a black Zombie." Ruling: its
/// colors and creature types are replaced.
#[test]
fn nim_deathmantle_makes_a_black_zombie() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &NIM_DEATHMANTLE, P0, &GRIZZLY_BEARS)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(4), Some(4)));
    assert!(s.has_keyword(bears, Keyword::Intimidate));
    let c = s.characteristics(bears).unwrap();
    assert_eq!(c.colors, vec![Color::Black]);
    assert!(c.has_subtype("Zombie") && !c.has_subtype("Bear"));
}

/// Nim Deathmantle: "Whenever a nontoken creature is put into your graveyard
/// from the battlefield, you may pay {4}. If you do, return that card to the
/// battlefield and attach this Equipment to it." Only yours.
#[test]
fn nim_deathmantle_returns_a_dead_creature_with_itself_attached() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, NIM_DEATHMANTLE])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let theirs = settle(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert!(
        theirs.pending.is_none(),
        "an opponent's creature: no trigger"
    );
    let c = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let c = resolve_top(&c);
    let c = resolve_top(&c);
    let paid = settle(&pay(&c, P0, Some(Payment::from_pool())));
    let back = paid.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let nim = paid.find_on_battlefield(P0, &NIM_DEATHMANTLE).unwrap();
    assert_eq!(paid.object(nim).unwrap().attached_to, Some(back));
    let declined = settle(&pay(&c, P0, None));
    assert!(declined.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
}

/// Perilous Myr: "When this creature dies, it deals 2 damage to any target."
#[test]
fn perilous_myr_pings_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[PERILOUS_MYR])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let myr = s.find_on_battlefield(P0, &PERILOUS_MYR).unwrap();
    let c = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(myr)],
        Payment::from_pool(),
    );
    let c = resolve_top(&c);
    let c = choose_targets(&c, P0, vec![Target::Player(P1)]);
    let c = settle(&c);
    assert_eq!(c.player(P1).life, 18);
}

fn golems(s: &GameState, player: PlayerId) -> Vec<ObjectId> {
    s.battlefield
        .iter()
        .copied()
        .filter(|id| {
            s.object(*id).is_some_and(|o| o.controller == player)
                && s.characteristics(*id)
                    .is_some_and(|c| c.has_subtype("Golem"))
        })
        .collect()
}

/// Precursor Golem: "When this creature enters, create two 3/3 colorless
/// Golem artifact creature tokens."
#[test]
fn precursor_golem_makes_two_golem_tokens() {
    let s = Scenario::new()
        .hand(P0, &[PRECURSOR_GOLEM])
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PRECURSOR_GOLEM,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(golems(&s, P0).len(), 3);
    for id in golems(&s, P0) {
        assert_eq!((s.power(id), s.toughness(id)), (Some(3), Some(3)));
    }
}

/// Precursor Golem: "Whenever a player casts an instant or sorcery spell that
/// targets only a single Golem, that player copies that spell for each other
/// Golem that spell could target." Lightning Bolt aimed at one Golem hits
/// them all; aimed at a player or a non-Golem, nothing is copied.
#[test]
fn precursor_golem_copies_a_spell_for_every_other_golem() {
    let s = Scenario::new()
        .battlefield(P0, &[PRECURSOR_GOLEM, DARKSTEEL_SENTINEL])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let all = golems(&s, P0);
    assert_eq!(all.len(), 2);
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let to_bears = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    assert_eq!(to_bears.stack.len(), 1, "not a Golem: no trigger");
    let c = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(all[0])],
        Payment::from_pool(),
    );
    assert_eq!(c.stack.len(), 2, "the trigger is above the spell");
    let c = settle(&c);
    // The Sentinel is indestructible; the Precursor Golem (3/3) dies to either
    // copy or the original.
    assert!(c.find_on_battlefield(P0, &PRECURSOR_GOLEM).is_none());
    assert!(c.find_on_battlefield(P0, &DARKSTEEL_SENTINEL).is_some());
    assert_eq!(c.object(all[1]).map(|o| o.damage).unwrap_or(0), 3);
}

/// Razorfield Thresher: a vanilla 6/4.
#[test]
fn razorfield_thresher_is_a_vanilla_six_four() {
    let s = Scenario::new()
        .battlefield(P0, &[RAZORFIELD_THRESHER])
        .build();
    let id = s.find_on_battlefield(P0, &RAZORFIELD_THRESHER).unwrap();
    assert_eq!((s.power(id), s.toughness(id)), (Some(6), Some(4)));
}

/// Rust Tick: "{1}, {T}: Tap target artifact. It doesn't untap during its
/// controller's untap step for as long as this creature remains tapped."
#[test]
fn rust_tick_locks_down_an_artifact_while_it_stays_tapped() {
    let s = Scenario::new()
        .battlefield(P0, &[RUST_TICK])
        .battlefield(P1, &[SOL_RING])
        .mana(P0, ManaType::Colorless, 1)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let tick = s.find_on_battlefield(P0, &RUST_TICK).unwrap();
    let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    let i = ability_index(&s, tick, "Tap target artifact");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            tick,
            i,
            vec![Target::Object(ring)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.object(ring).unwrap().tapped);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::Upkeep
    });
    assert!(s.object(ring).unwrap().tapped, "it didn't untap");
}

/// Rusted Relic: "Metalcraft - This artifact is a 5/5 Golem artifact creature
/// as long as you control three or more artifacts."
#[test]
fn rusted_relic_becomes_a_golem_with_metalcraft() {
    let s = Scenario::new()
        .battlefield(P0, &[RUSTED_RELIC, SOL_RING, SOL_RING])
        .build();
    let id = s.find_on_battlefield(P0, &RUSTED_RELIC).unwrap();
    assert_eq!((s.power(id), s.toughness(id)), (Some(5), Some(5)));
    let c = s.characteristics(id).unwrap();
    assert!(c.types.contains(&CardType::Creature) && c.has_subtype("Golem"));
    let s = Scenario::new()
        .battlefield(P0, &[RUSTED_RELIC, SOL_RING])
        .build();
    let id = s.find_on_battlefield(P0, &RUSTED_RELIC).unwrap();
    assert_eq!(s.power(id), None, "not a creature");
}

/// Saberclaw Golem: "{R}: This creature gains first strike until end of turn."
#[test]
fn saberclaw_golem_gains_first_strike() {
    let s = Scenario::new()
        .battlefield(P0, &[SABERCLAW_GOLEM])
        .mana(P0, ManaType::Red, 1)
        .build();
    let id = s.find_on_battlefield(P0, &SABERCLAW_GOLEM).unwrap();
    let i = ability_index(&s, id, "first strike");
    let s = resolve_top(&activate(&s, P0, id, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.has_keyword(id, Keyword::FirstStrike));
}

/// Silver Myr: "{T}: Add {U}."
#[test]
fn silver_myr_taps_for_blue() {
    let s = Scenario::new().battlefield(P0, &[SILVER_MYR]).build();
    let id = s.find_on_battlefield(P0, &SILVER_MYR).unwrap();
    let i = mana_ability_index(&s, id);
    let c = activate(&s, P0, id, i, vec![], Payment::default()).unwrap();
    assert_eq!(c.player(P0).mana_pool.get(ManaType::Blue), 1);
}

/// Snapsail Glider: "Metalcraft - This creature has flying as long as you
/// control three or more artifacts."
#[test]
fn snapsail_glider_flies_with_metalcraft() {
    let s = Scenario::new()
        .battlefield(P0, &[SNAPSAIL_GLIDER, SOL_RING, SOL_RING])
        .build();
    let id = s.find_on_battlefield(P0, &SNAPSAIL_GLIDER).unwrap();
    assert!(s.has_keyword(id, Keyword::Flying));
    let s = Scenario::new()
        .battlefield(P0, &[SNAPSAIL_GLIDER, SOL_RING])
        .build();
    let id = s.find_on_battlefield(P0, &SNAPSAIL_GLIDER).unwrap();
    assert!(!s.has_keyword(id, Keyword::Flying));
}

/// Soliton: "{U}: Untap this creature."
#[test]
fn soliton_untaps_itself() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[SOLITON])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let id = s.find_on_battlefield(P0, &SOLITON).unwrap();
    let i = ability_index(&s, id, "Untap this creature");
    let s = resolve_top(&activate(&s, P0, id, i, vec![], Payment::from_pool()).unwrap());
    assert!(!s.object(id).unwrap().tapped);
}

/// Strata Scythe: "Imprint - When this Equipment enters, search your library
/// for a land card, exile it, then shuffle. Equipped creature gets +1/+1 for
/// each land on the battlefield with the same name as the exiled card."
/// Ruling: all lands, whoever controls them.
#[test]
fn strata_scythe_counts_lands_with_the_exiled_cards_name() {
    let s = Scenario::new()
        .hand(P0, &[STRATA_SCYTHE])
        .battlefield(P0, &[GRIZZLY_BEARS, FOREST, ISLAND])
        .battlefield(P1, &[FOREST])
        .library(P0, &[ISLAND, FOREST])
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let c = resolve_top(&cast(&s, P0, &STRATA_SCYTHE, vec![], Payment::from_pool()));
    let c = resolve_top(&c);
    let forest = find_in_library(&c, P0, &FOREST).unwrap();
    let c = choose(&c, P0, vec![forest]);
    let scythe = c.find_on_battlefield(P0, &STRATA_SCYTHE).unwrap();
    let i = ability_index(&c, scythe, "Equip");
    let c = resolve_top(
        &activate(
            &c,
            P0,
            scythe,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(
        (c.power(bears), c.toughness(bears)),
        (Some(4), Some(4)),
        "two Forests"
    );
}

/// Sword of Body and Mind: "+2/+2 and protection from green and from blue.
/// Whenever equipped creature deals combat damage to a player, you create a
/// 2/2 green Wolf creature token and that player mills ten cards."
#[test]
fn sword_of_body_and_mind_makes_a_wolf_and_mills() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &SWORD_OF_BODY_AND_MIND, P0, &GRIZZLY_BEARS)
        .unknown_library(P1, 12)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(4), Some(4)));
    let s = settle(&hit_unblocked(&s, bears));
    assert_eq!(count_named(&s, P0, "Wolf Token"), 1);
    assert_eq!(s.player(P1).library.len(), 2);
    assert_eq!(s.player(P1).life, 16);
}

#[test]
fn sword_of_body_and_mind_gives_protection_from_green_and_blue() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &SWORD_OF_BODY_AND_MIND, P0, &GRIZZLY_BEARS)
        .battlefield(P1, &[PLATED_SEASTRIDER, HILL_GIANT])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let seastrider = s.find_on_battlefield(P1, &PLATED_SEASTRIDER).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[bears], P1);
    let s = to_declare_blockers(&s);
    assert!(try_declare_blocks(&s, P1, &[(seastrider, bears)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(giant, bears)]).is_ok());
}

/// Sylvok Lifestaff: "Equipped creature gets +1/+0. Whenever equipped
/// creature dies, you gain 3 life."
#[test]
fn sylvok_lifestaff_gains_life_when_the_creature_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &SYLVOK_LIFESTAFF, P0, &GRIZZLY_BEARS)
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(s.power(bears), Some(3));
    let s = settle(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 23);
}

/// Throne of Geth: "{T}, Sacrifice an artifact: Proliferate." It may be the
/// sacrificed artifact.
#[test]
fn throne_of_geth_proliferates() {
    let s = Scenario::new()
        .battlefield(P0, &[THRONE_OF_GETH, SOL_RING])
        .battlefield(P1, &[SERRA_ANGEL])
        .counters(P1, &SERRA_ANGEL, CounterKind::MinusOneMinusOne, 1)
        .build();
    let throne = s.find_on_battlefield(P0, &THRONE_OF_GETH).unwrap();
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let i = ability_index(&s, throne, "Proliferate");
    let c = resolve_top(&activate(&s, P0, throne, i, vec![], sacrificing(ring)).unwrap());
    let c = choose_targets(&c, P0, vec![Target::Object(angel)]);
    assert_eq!(
        c.object(angel)
            .unwrap()
            .counter(&CounterKind::MinusOneMinusOne),
        2
    );
    assert!(c.find_on_battlefield(P0, &SOL_RING).is_none());
}

/// Tower of Calamities: "{8}, {T}: This artifact deals 12 damage to target
/// creature."
#[test]
fn tower_of_calamities_deals_twelve() {
    let s = Scenario::new()
        .battlefield(P0, &[TOWER_OF_CALAMITIES])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Colorless, 8)
        .build();
    let tower = s.find_on_battlefield(P0, &TOWER_OF_CALAMITIES).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let i = ability_index(&s, tower, "12 damage");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            tower,
            i,
            vec![Target::Object(giant)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
}

/// Tumble Magnet: "enters with three charge counters. {T}, Remove a charge
/// counter: Tap target artifact or creature." Ruling: stays when empty.
#[test]
fn tumble_magnet_taps_artifacts_and_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[TUMBLE_MAGNET])
        .counters(P0, &TUMBLE_MAGNET, charge(), 1)
        .battlefield(P1, &[HILL_GIANT, SOL_RING])
        .build();
    let magnet = s.find_on_battlefield(P0, &TUMBLE_MAGNET).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    let i = ability_index(&s, magnet, "Tap target artifact or creature");
    let c = resolve_top(
        &activate(
            &s,
            P0,
            magnet,
            i,
            vec![Target::Object(giant)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(c.object(giant).unwrap().tapped);
    assert!(
        c.find_on_battlefield(P0, &TUMBLE_MAGNET).is_some(),
        "stays empty"
    );
    assert!(
        activate(
            &s,
            P0,
            magnet,
            i,
            vec![Target::Object(ring)],
            Payment::default()
        )
        .is_ok()
    );
}

/// Vector Asp: "{B}: This creature gains infect until end of turn."
#[test]
fn vector_asp_gains_infect() {
    let s = Scenario::new()
        .battlefield(P0, &[VECTOR_ASP])
        .mana(P0, ManaType::Black, 1)
        .build();
    let id = s.find_on_battlefield(P0, &VECTOR_ASP).unwrap();
    let i = ability_index(&s, id, "gains infect");
    let s = resolve_top(&activate(&s, P0, id, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.has_keyword(id, Keyword::Infect));
    let s = hit_unblocked(&s, id);
    assert_eq!(s.player(P1).poison(), 1);
}

/// Venser's Journal: "At the beginning of your upkeep, you gain 1 life for
/// each card in your hand."
#[test]
fn vensers_journal_gains_life_for_cards_in_hand() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[VENSERS_JOURNAL])
        .hand(P0, &[ISLAND, FOREST, ISLAND])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = advance_until(&s, |s| {
        s.turn.step == Step::Upkeep && s.turn.active_player == P0 && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 23);
}

/// Vulshok Replica: "{1}{R}, Sacrifice this creature: It deals 3 damage to
/// target player or planeswalker."
#[test]
fn vulshok_replica_burns_a_player_but_not_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[VULSHOK_REPLICA])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let id = s.find_on_battlefield(P0, &VULSHOK_REPLICA).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, id, "3 damage");
    assert!(
        activate(
            &s,
            P0,
            id,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            id,
            i,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 17);
}

/// Wall of Tanglecord: "Defender. {G}: This creature gains reach until end of
/// turn."
#[test]
fn wall_of_tanglecord_gains_reach() {
    let s = Scenario::new()
        .battlefield(P0, &[WALL_OF_TANGLECORD])
        .mana(P0, ManaType::Green, 1)
        .build();
    let id = s.find_on_battlefield(P0, &WALL_OF_TANGLECORD).unwrap();
    assert!(s.has_keyword(id, Keyword::Defender));
    assert!(!s.has_keyword(id, Keyword::Reach));
    let i = ability_index(&s, id, "gains reach");
    let s = resolve_top(&activate(&s, P0, id, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.has_keyword(id, Keyword::Reach));
}

/// Wurmcoil Engine: "Deathtouch, lifelink. When this creature dies, create a
/// 3/3 colorless Phyrexian Wurm artifact creature token with deathtouch and a
/// 3/3 colorless Phyrexian Wurm artifact creature token with lifelink."
#[test]
fn wurmcoil_engine_leaves_two_wurms() {
    let s = Scenario::new()
        .battlefield(P0, &[WURMCOIL_ENGINE])
        .hand(P1, &[MURDER])
        .active_player(P1)
        .mana(P1, ManaType::Black, 3)
        .build();
    let engine = s.find_on_battlefield(P0, &WURMCOIL_ENGINE).unwrap();
    assert!(s.has_keyword(engine, Keyword::Deathtouch));
    assert!(s.has_keyword(engine, Keyword::Lifelink));
    let s = settle(&cast(
        &s,
        P1,
        &MURDER,
        vec![Target::Object(engine)],
        Payment::from_pool(),
    ));
    let wurms: Vec<ObjectId> = s
        .battlefield
        .iter()
        .copied()
        .filter(|id| {
            s.object(*id)
                .is_some_and(|o| o.card.name == "Phyrexian Wurm Token")
        })
        .collect();
    assert_eq!(wurms.len(), 2);
    for id in &wurms {
        let c = s.characteristics(*id).unwrap();
        assert!(c.has_subtype("Phyrexian") && c.has_subtype("Wurm"));
        assert!(c.types.contains(&CardType::Artifact));
        assert_eq!((s.power(*id), s.toughness(*id)), (Some(3), Some(3)));
    }
    assert_eq!(
        wurms
            .iter()
            .filter(|id| s.has_keyword(**id, Keyword::Deathtouch))
            .count(),
        1
    );
    assert_eq!(
        wurms
            .iter()
            .filter(|id| s.has_keyword(**id, Keyword::Lifelink))
            .count(),
        1
    );
}

/// Glimmerpost: "When this land enters, you gain 1 life for each Locus on the
/// battlefield." Ruling: any controller's Locus.
#[test]
fn glimmerpost_gains_life_for_each_locus() {
    let s = Scenario::new()
        .hand(P0, &[GLIMMERPOST])
        .battlefield(P1, &[GLIMMERPOST])
        .build();
    let s = play_land(&s, P0, &GLIMMERPOST);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 22, "itself and the opponent's");
}

/// Prototype Portal: "Imprint - When this artifact enters, you may exile an
/// artifact card from your hand. {X}, {T}: Create a token that's a copy of
/// the exiled card. X is the mana value of that card." Ruling: X is defined
/// by the ability, not chosen.
#[test]
fn prototype_portal_copies_the_exiled_artifact() {
    let s = Scenario::new()
        .hand(P0, &[PROTOTYPE_PORTAL, SOL_RING])
        .battlefield(P0, &[MOUNTAIN])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let c = resolve_top(&cast(
        &s,
        P0,
        &PROTOTYPE_PORTAL,
        vec![],
        Payment::from_pool(),
    ));
    let c = resolve_top(&c);
    let ring = c.find_in_hand(P0, &SOL_RING).unwrap();
    let c = choose(&c, P0, vec![ring]);
    assert!(c.find_in_hand(P0, &SOL_RING).is_none(), "exiled");
    let portal = c.find_on_battlefield(P0, &PROTOTYPE_PORTAL).unwrap();
    let i = ability_index(&c, portal, "Create a token that's a copy");
    let t = resolve_top(&activate(&c, P0, portal, i, vec![], Payment::tap(&[mountain])).unwrap());
    let rings = t.find_all_on_battlefield(P0, &SOL_RING);
    assert_eq!(rings.len(), 1);
    assert!(t.object(rings[0]).unwrap().card.is_token);
}

/// Semblance Anvil: "Imprint - exile a nonland card from your hand. Spells you
/// cast that share a card type with the exiled card cost {2} less to cast."
/// Ruling: only generic mana is reduced; unrelated spells aren't.
#[test]
fn semblance_anvil_discounts_spells_sharing_a_type() {
    let s = Scenario::new()
        .hand(
            P0,
            &[SEMBLANCE_ANVIL, LIGHTNING_BOLT, MURDER, GRIZZLY_BEARS],
        )
        .battlefield(P0, &[SWAMP, SWAMP, FOREST])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let c = resolve_top(&cast(
        &s,
        P0,
        &SEMBLANCE_ANVIL,
        vec![],
        Payment::from_pool(),
    ));
    let c = resolve_top(&c);
    let bolt = c.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    let c = choose(&c, P0, vec![bolt]);
    assert!(c.find_in_hand(P0, &LIGHTNING_BOLT).is_none(), "exiled");
    assert!(
        try_cast(&c, P0, &GRIZZLY_BEARS, vec![], Payment::tap(&[forest])).is_err(),
        "a creature: no discount"
    );
    // Murder ({1}{B}{B}) is an instant: it costs {B}{B}.
    let m = resolve_top(&cast(
        &c,
        P0,
        &MURDER,
        vec![Target::Object(giant)],
        Payment::tap(&swamps),
    ));
    assert!(m.find_on_battlefield(P1, &HILL_GIANT).is_none());
}

/// Sylvok Replica: "{G}, Sacrifice this creature: Destroy target artifact or
/// enchantment." Ruling: it may target itself and fizzle.
#[test]
fn sylvok_replica_destroys_an_artifact_or_enchantment() {
    let s = Scenario::new()
        .battlefield(P0, &[SYLVOK_REPLICA])
        .battlefield(P1, &[SOL_RING, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 1)
        .build();
    let replica = s.find_on_battlefield(P0, &SYLVOK_REPLICA).unwrap();
    let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, replica, "Destroy target artifact or enchantment");
    assert!(
        activate(
            &s,
            P0,
            replica,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let c = settle(
        &activate(
            &s,
            P0,
            replica,
            i,
            vec![Target::Object(ring)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(c.find_on_battlefield(P1, &SOL_RING).is_none());
    let own = settle(
        &activate(
            &s,
            P0,
            replica,
            i,
            vec![Target::Object(replica)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(own.find_on_battlefield(P1, &SOL_RING).is_some());
}

/// Trigons: "enters with three charge counters; {C}{C}, {T}: Put a charge
/// counter; {2}, {T}, Remove a charge counter: [effect]".
fn trigon(card: OracleId, land: OracleId) -> (GameState, ObjectId, Vec<ObjectId>) {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[card.clone(), land.clone(), land.clone(), land.clone(), land],
        )
        .counters(P0, &card, charge(), 3)
        .battlefield(P1, &[SERRA_ANGEL])
        .library(P0, &[ISLAND, FOREST, ISLAND])
        .build();
    let id = s.find_on_battlefield(P0, &card).unwrap();
    let lands: Vec<ObjectId> = s
        .battlefield
        .iter()
        .copied()
        .filter(|o| *o != id && s.object(*o).is_some_and(|x| x.controller == P0))
        .collect();
    (s, id, lands)
}

#[test]
fn trigons_enter_with_three_charge_counters() {
    let s = Scenario::new()
        .hand(P0, &[TRIGON_OF_MENDING])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TRIGON_OF_MENDING,
        vec![],
        Payment::from_pool(),
    ));
    let id = s.find_on_battlefield(P0, &TRIGON_OF_MENDING).unwrap();
    assert_eq!(s.object(id).unwrap().counter(&charge()), 3);
}

#[test]
fn trigon_of_corruption_shrinks_a_creature_and_recharges() {
    let (s, id, lands) = trigon(TRIGON_OF_CORRUPTION, SWAMP);
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let use_i = ability_index(&s, id, "Put a -1/-1 counter");
    let charge_i = ability_index(&s, id, "Put a charge counter");
    let shot = resolve_top(
        &activate(
            &s,
            P0,
            id,
            use_i,
            vec![Target::Object(angel)],
            Payment::tap(&lands[..2]),
        )
        .unwrap(),
    );
    assert_eq!(shot.power(angel), Some(3));
    assert_eq!(shot.object(id).unwrap().counter(&charge()), 2);
    let charged =
        resolve_top(&activate(&s, P0, id, charge_i, vec![], Payment::tap(&lands[..2])).unwrap());
    assert_eq!(charged.object(id).unwrap().counter(&charge()), 4);
}

#[test]
fn trigon_of_infestation_makes_a_phyrexian_insect() {
    let (s, id, lands) = trigon(TRIGON_OF_INFESTATION, FOREST);
    let i = ability_index(&s, id, "Create a 1/1");
    let c = resolve_top(&activate(&s, P0, id, i, vec![], Payment::tap(&lands[..2])).unwrap());
    let insect = c
        .battlefield
        .iter()
        .copied()
        .find(|o| {
            c.object(*o)
                .is_some_and(|x| x.card.name == "Phyrexian Insect Token")
        })
        .unwrap();
    assert!(c.has_keyword(insect, Keyword::Infect));
    assert!(c.characteristics(insect).unwrap().has_subtype("Phyrexian"));
    assert_eq!(c.object(id).unwrap().counter(&charge()), 2);
}

#[test]
fn trigon_of_mending_gains_three_life() {
    let (s, id, lands) = trigon(TRIGON_OF_MENDING, PLAINS);
    let i = ability_index(&s, id, "gains 3 life");
    let c = resolve_top(
        &activate(
            &s,
            P0,
            id,
            i,
            vec![Target::Player(P0)],
            Payment::tap(&lands[..2]),
        )
        .unwrap(),
    );
    assert_eq!(c.player(P0).life, 23);
}

#[test]
fn trigon_of_rage_pumps_a_creature() {
    let (s, id, lands) = trigon(TRIGON_OF_RAGE, MOUNTAIN);
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let i = ability_index(&s, id, "+3/+0");
    let c = resolve_top(
        &activate(
            &s,
            P0,
            id,
            i,
            vec![Target::Object(angel)],
            Payment::tap(&lands[..2]),
        )
        .unwrap(),
    );
    assert_eq!(c.power(angel), Some(7));
}

#[test]
fn trigon_of_thought_draws_a_card() {
    let (s, id, lands) = trigon(TRIGON_OF_THOUGHT, ISLAND);
    let i = ability_index(&s, id, "Draw a card");
    let c = resolve_top(&activate(&s, P0, id, i, vec![], Payment::tap(&lands[..2])).unwrap());
    assert_eq!(c.player(P0).hand.len(), 1);
    assert_eq!(c.object(id).unwrap().counter(&charge()), 2);
}

/// Prototype Portal can't be activated with no card exiled with it (X would
/// be undefined, 107.3c).
#[test]
fn prototype_portal_needs_an_exiled_card() {
    let bare = Scenario::new()
        .battlefield(P0, &[PROTOTYPE_PORTAL, MOUNTAIN])
        .build();
    let portal = bare.find_on_battlefield(P0, &PROTOTYPE_PORTAL).unwrap();
    let mountain = bare.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let i = ability_index(&bare, portal, "Create a token that's a copy");
    assert!(activate(&bare, P0, portal, i, vec![], Payment::tap(&[mountain])).is_err());
}

/// Advances until `done`, untapping everything (yes) at each untap step's
/// "choose not to untap" decision.
fn advance_untapping(s: &GameState, done: impl Fn(&GameState) -> bool) -> GameState {
    let mut s = s.clone();
    for _ in 0..20 {
        s = advance_until(&s, |s| {
            done(s) || matches!(s.pending, Some(Decision::UntapStep { .. }))
        });
        match s.pending.clone() {
            Some(Decision::UntapStep {
                player, candidates, ..
            }) => s = choose(&s, player, candidates),
            _ => return s,
        }
    }
    panic!("never reached the condition");
}

/// Rust Tick: the lock lasts "for as long as this creature remains tapped"
/// (611.2b): once the Tick untaps the effect is over for good, so the artifact
/// untaps normally even if the Tick is tapped again for another artifact.
#[test]
fn rust_tick_lock_ends_when_the_tick_untaps() {
    let s = Scenario::new()
        .battlefield(P0, &[RUST_TICK, MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[SOL_RING, SOL_RING])
        .unknown_library(P0, 8)
        .unknown_library(P1, 8)
        .build();
    let tick = s.find_on_battlefield(P0, &RUST_TICK).unwrap();
    let rings = s.find_all_on_battlefield(P1, &SOL_RING);
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let i = ability_index(&s, tick, "Tap target artifact");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            tick,
            i,
            vec![Target::Object(rings[0])],
            Payment::tap(&mountains[..1]),
        )
        .unwrap(),
    );
    // P1's turn: the Tick is still tapped, the Ring stays tapped.
    let s = advance_untapping(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::Upkeep
    });
    assert!(
        s.object(rings[0]).unwrap().tapped,
        "locked through P1's turn"
    );
    // P0's next turn: the Tick untaps.
    let s = advance_untapping(&s, |s| {
        s.turn.active_player == P0 && s.turn.number >= 3 && s.turn.step == Step::PrecombatMain
    });
    assert!(!s.object(tick).unwrap().tapped, "the Tick untapped");
    // Tap the Tick again, locking the other Ring this time.
    let s = resolve_top(
        &activate(
            &s,
            P0,
            tick,
            i,
            vec![Target::Object(rings[1])],
            Payment::tap(&mountains[1..]),
        )
        .unwrap(),
    );
    assert!(s.object(tick).unwrap().tapped);
    let s = advance_untapping(&s, |s| {
        s.turn.active_player == P1 && s.turn.number >= 4 && s.turn.step == Step::Upkeep
    });
    assert!(!s.object(rings[0]).unwrap().tapped, "the first lock ended");
    assert!(s.object(rings[1]).unwrap().tapped, "the new lock holds");
}
