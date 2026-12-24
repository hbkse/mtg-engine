//! The Hobbit (HOB) multicolored cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// An ad-hoc test creature with these creature types.
fn test_creature(name: &str, subtypes: &[&str], power: i32, toughness: i32) -> CardDefinition {
    CardDefinition::creature(
        OracleId::new(format!("test-{name}")),
        name,
        "{0}",
        subtypes,
        power,
        toughness,
    )
}

/// A test artifact with "{0}: Draw a card."
fn drawer() -> CardDefinition {
    CardDefinition::artifact(OracleId::new("test-drawer"), "Drawer", "{0}").with_ability(
        Ability::activated(vec![], vec![], Effect::draw(1)).with_text("{0}: Draw a card."),
    )
}

/// Player 0 draws a card with the `drawer()` they control.
fn draw_one(s: &GameState) -> GameState {
    let drawer = s.find_on_battlefield_named(P0, "Drawer").unwrap();
    resolve_top(&activate(s, P0, drawer, 0, vec![], Payment::default()).unwrap())
}

/// A test artifact with "Sacrifice a creature: You gain 1 life."
fn altar() -> CardDefinition {
    CardDefinition::artifact(OracleId::new("test-altar"), "Altar", "{0}").with_ability(
        Ability::activated(
            vec![Cost::SacrificeMatching(
                ObjectFilter::creature().you_control(),
            )],
            vec![],
            Effect::gain_life(1),
        )
        .with_text("Sacrifice a creature: You gain 1 life."),
    )
}

/// Player 0 sacrifices `creature` to the `altar()` they control.
fn sacrifice(s: &GameState, creature: ObjectId) -> GameState {
    let altar = s.find_on_battlefield_named(P0, "Altar").unwrap();
    let s = activate(
        s,
        P0,
        altar,
        0,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Sacrifice(creature)],
            ..Payment::default()
        },
    )
    .unwrap();
    resolve_top(&s)
}

/// A triggered ability waiting for its targets gets them (when there was a
/// choice to make) and resolves.
fn target_and_resolve(s: &GameState, targets: Vec<Target>) -> GameState {
    let s = match &s.pending {
        Some(Decision::TriggerTargets { player, .. }) => choose_targets(s, *player, targets),
        _ => s.clone(),
    };
    resolve_top(&s)
}

/// The index of `id`'s first activated ability.
fn activated_index(s: &GameState, id: ObjectId) -> usize {
    s.abilities_of(id)
        .iter()
        .position(|a| matches!(a, Ability::Activated(_)))
        .unwrap()
}

fn plus_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// Dwalin, Weaponmaster puts a hone counter on each Equipment its
/// controller controls as it enters and as it attacks; each gives the
/// equipped creature +1/+0 (rule 122.1j).
#[test]
fn dwalin_hones_equipment() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &CELESTIAL_ARMOR, P0, &BEAR_CUB)
        .hand(P0, &[DWALIN_WEAPONMASTER])
        .mana(P0, ManaType::Red, 2)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!(s.power(bear), Some(4));
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &DWALIN_WEAPONMASTER,
        vec![],
        Payment::from_pool(),
    )));
    let armor = s.find_on_battlefield(P0, &CELESTIAL_ARMOR).unwrap();
    assert_eq!(
        s.object(armor)
            .unwrap()
            .counter(&CounterKind::Named("hone".into())),
        1
    );
    assert_eq!(s.power(bear), Some(5));

    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[DWALIN_WEAPONMASTER, BEAR_CUB])
        .attached(P0, &CELESTIAL_ARMOR, P0, &BEAR_CUB)
        .build();
    let dwalin = s.find_on_battlefield(P0, &DWALIN_WEAPONMASTER).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&attack(&s, P0, &[dwalin], P1));
    assert_eq!(s.power(bear), Some(5));
}

/// Bard, King of Dale: every draw but the first one in each of your draw
/// steps is two draws instead (rule 614.11); tokens created under your
/// control are doubled (614.1a).
#[test]
fn bard_king_of_dale_doubles_draws_and_tokens() {
    // A draw in the main phase: two cards.
    let s = Scenario::new()
        .battlefield(P0, &[BARD_KING_OF_DALE])
        .permanent(P0, drawer())
        .library(P0, &[PLAINS; 6])
        .build();
    let s = draw_one(&s);
    assert_eq!(s.player(P0).hand.len(), 2);

    // The draw step's draw is one card; a second draw in the step, two.
    let s = Scenario::new()
        .turn(3)
        .step(Step::Upkeep)
        .battlefield(P0, &[BARD_KING_OF_DALE])
        .permanent(P0, drawer())
        .library(P0, &[PLAINS; 6])
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::Draw);
    assert_eq!(s.player(P0).hand.len(), 1, "the first draw-step draw");
    let s = draw_one(&s);
    assert_eq!(s.player(P0).hand.len(), 3);

    // Thranduil's landfall Elf token: two of them.
    let s = Scenario::new()
        .battlefield(
            P0,
            &[BARD_KING_OF_DALE, THRANDUIL_SINDARIN_LIEGE_SILVAN_RALLY],
        )
        .hand(P0, &[FOREST])
        .build();
    let s = resolve_top(&play_land(&s, P0, &FOREST));
    let elves = s
        .permanents()
        .filter(|o| o.card.name == "Elf Token")
        .count();
    assert_eq!(elves, 2);
}

/// Bard the Bowman: "Whenever you draw your second card each turn, put a
/// +1/+1 counter on target creature. It gains lifelink until end of turn."
#[test]
fn bard_the_bowman_rewards_the_second_draw() {
    let s = Scenario::new()
        .battlefield(P0, &[BARD_THE_BOWMAN, BEAR_CUB])
        .permanent(P0, drawer())
        .library(P0, &[PLAINS; 3])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = draw_one(&s);
    assert!(s.stack.is_empty() && s.pending.is_none(), "first draw");
    let drawer = s.find_on_battlefield_named(P0, "Drawer").unwrap();
    let s = activate(&s, P0, drawer, 0, vec![], Payment::default()).unwrap();
    let s = resolve_top(&s);
    let s = target_and_resolve(&s, vec![Target::Object(bear)]);
    assert_eq!(plus_counters(&s, bear), 1);
    assert!(s.has_keyword(bear, Keyword::Lifelink));
    let s = draw_one(&s);
    assert!(s.stack.is_empty() && s.pending.is_none(), "third draw");
}

/// Bard's Company: flash while you control a Human, an anthem for the
/// other creatures, and recruit as it enters (rule 701.70a).
#[test]
fn bards_company_flashes_in_and_recruits() {
    let scenario = |human: bool| {
        let sc = Scenario::new()
            .step(Step::Upkeep)
            .battlefield(P0, &[BEAR_CUB])
            .hand(P0, &[BARDS_COMPANY])
            .library(P0, &[SERRA_ANGEL])
            .mana(P0, ManaType::White, 2)
            .mana(P0, ManaType::Blue, 2);
        if human {
            sc.permanent(P0, test_creature("Villager", &["Human"], 1, 1))
                .build()
        } else {
            sc.build()
        }
    };
    let s = scenario(false);
    assert!(try_cast(&s, P0, &BARDS_COMPANY, vec![], Payment::from_pool()).is_err());
    let s = scenario(true);
    let s = resolve_top(&cast(&s, P0, &BARDS_COMPANY, vec![], Payment::from_pool()));
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let company = s.find_on_battlefield(P0, &BARDS_COMPANY).unwrap();
    assert_eq!(s.power(bear), Some(3));
    assert_eq!(s.power(company), Some(2), "only the others");
    // Recruit: draw Serra Angel, discard it (the only card), a Soldier.
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &SERRA_ANGEL).is_some());
    let soldier = s
        .find_on_battlefield_named(P0, "Human Soldier Token")
        .unwrap();
    assert_eq!(s.power(soldier), Some(2));
}

/// Bifur, Melodic Rider: with an enduring story (storied, rule 702.195),
/// a Dwarf's triggered abilities trigger an additional time (603.2d) — its
/// own attack trigger included.
#[test]
fn bifur_melodic_rider_doubles_dwarf_triggers_with_a_story() {
    let attack_with_bifur = |spheres: usize| {
        // The story is gained as a player would receive priority in the
        // main phase, before combat.
        let s = Scenario::new()
            .battlefield(P0, &[BIFUR_MELODIC_RIDER])
            .battlefield(P0, &vec![CHROMATIC_SPHERE; spheres])
            .build();
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
        });
        let bifur = s.find_on_battlefield(P0, &BIFUR_MELODIC_RIDER).unwrap();
        (attack(&s, P0, &[bifur], P1), bifur)
    };
    let (s, bifur) = attack_with_bifur(2);
    let s = choose_targets(&s, P0, vec![Target::Object(bifur)]);
    let s = choose_targets(&s, P0, vec![Target::Object(bifur)]);
    assert_eq!(s.stack.len(), 2, "triggered twice");
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(plus_counters(&s, bifur), 2);
    assert!(s.player(P0).enduring_story);

    let (s, bifur) = attack_with_bifur(1);
    let s = target_and_resolve(&s, vec![Target::Object(bifur)]);
    assert!(s.stack.is_empty());
    assert_eq!(plus_counters(&s, bifur), 1);
    assert!(!s.player(P0).enduring_story);
}

/// Bolg of the North: sacrifice another creature, then Bolg deals damage
/// equal to its power to another target creature; the excess damage (rule
/// 120.4b) is amassed (701.47a).
#[test]
fn bolg_of_the_north_flings_and_amasses_the_excess() {
    let s = Scenario::new()
        .hand(P0, &[BOLG_OF_THE_NORTH])
        .permanent(P0, test_creature("Brute", &["Ogre"], 6, 6))
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Black, 3)
        .mana(P0, ManaType::Red, 2)
        .build();
    let brute = s.find_on_battlefield_named(P0, "Brute").unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BOLG_OF_THE_NORTH,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![brute]);
    let s = target_and_resolve(&s, vec![Target::Object(bear)]);
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_none());
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    let army = s
        .find_on_battlefield_named(P0, "Goblin Army Token")
        .unwrap();
    assert_eq!(s.power(army), Some(4), "6 damage to a 2/2: 4 excess");
}

/// Bolg's Company has haste only with another Goblin, and sacrifices one
/// for {B}{R}.
#[test]
fn bolgs_company_hastes_and_sacrifices_goblins_for_mana() {
    let s = Scenario::new().battlefield(P0, &[BOLGS_COMPANY]).build();
    let company = s.find_on_battlefield(P0, &BOLGS_COMPANY).unwrap();
    assert!(!s.has_keyword(company, Keyword::Haste));

    let s = Scenario::new()
        .battlefield(P0, &[BOLGS_COMPANY])
        .permanent(P0, test_creature("Grunt", &["Goblin"], 1, 1))
        .build();
    let company = s.find_on_battlefield(P0, &BOLGS_COMPANY).unwrap();
    let grunt = s.find_on_battlefield_named(P0, "Grunt").unwrap();
    assert!(s.has_keyword(company, Keyword::Haste));
    let s = activate(
        &s,
        P0,
        company,
        activated_index(&s, company),
        vec![],
        Payment {
            additional: vec![AdditionalCost::Sacrifice(grunt)],
            ..Payment::default()
        },
    )
    .unwrap();
    assert_eq!(s.player(P0).mana_pool.total(), 2);
    assert!(s.find_on_battlefield_named(P0, "Grunt").is_none());
    assert!(!s.has_keyword(company, Keyword::Haste));
}

/// The Chief Warg: ferocious — attacking while you control a creature with
/// power 4 or greater draws a card and loses 1 life.
#[test]
fn the_chief_warg_draws_when_you_attack_ferociously() {
    let attack_with = |big: bool| {
        let sc = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[THE_CHIEF_WARG])
            .library(P0, &[PLAINS]);
        let s = if big {
            sc.permanent(P0, test_creature("Brute", &["Ogre"], 4, 4))
                .build()
        } else {
            sc.build()
        };
        let warg = s.find_on_battlefield(P0, &THE_CHIEF_WARG).unwrap();
        attack(&s, P0, &[warg], P1)
    };
    let s = resolve_top(&attack_with(true));
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P0).life, 19);
    let s = attack_with(false);
    assert!(s.stack.is_empty());
}

/// Chief Warg's Company can't attack without two other Wolves (rule
/// 508.1c) and makes a Wolf in each of your upkeeps.
#[test]
fn chief_wargs_company_needs_a_pack() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[CHIEF_WARGS_COMPANY, DUSKWATCH_HUNTER])
        .build();
    let company = s.find_on_battlefield(P0, &CHIEF_WARGS_COMPANY).unwrap();
    assert!(
        apply(
            &s,
            GameAction::declare_attackers(
                P0,
                vec![AttackDeclaration {
                    attacker: company,
                    target: AttackTarget::Player(P1),
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
        .is_err()
    );
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(
            P0,
            &[CHIEF_WARGS_COMPANY, DUSKWATCH_HUNTER, DUSKWATCH_HUNTER],
        )
        .build();
    let company = s.find_on_battlefield(P0, &CHIEF_WARGS_COMPANY).unwrap();
    let s = attack(&s, P0, &[company], P1);
    assert!(s.object(company).unwrap().tapped);

    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[CHIEF_WARGS_COMPANY])
        .library(P0, &[PLAINS; 2])
        .build();
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    let wolf = s.find_on_battlefield_named(P0, "Wolf Token").unwrap();
    assert_eq!((s.power(wolf), s.toughness(wolf)), (Some(2), Some(2)));
    assert_eq!(s.characteristics(wolf).unwrap().colors, vec![Color::Green]);
}

/// Dáin's Company: lifelink with another Dwarf; as it enters, a Dwarf or
/// Equipment card from the top four goes to hand, the rest to the bottom.
#[test]
fn dains_company_digs_for_a_dwarf() {
    let s = Scenario::new()
        .hand(P0, &[DAINS_COMPANY])
        .library(
            P0,
            &[PLAINS, NORI_TELLER_OF_TALES, BEAR_CUB, PLAINS, SERRA_ANGEL],
        )
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::White, 1)
        .build();
    let s = resolve_top(&cast(&s, P0, &DAINS_COMPANY, vec![], Payment::from_pool()));
    let company = s.find_on_battlefield(P0, &DAINS_COMPANY).unwrap();
    assert!(!s.has_keyword(company, Keyword::Lifelink));
    let s = resolve_top(&s);
    let nori = s
        .player(P0)
        .library
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.oracle_id == Some(NORI_TELLER_OF_TALES))
        .unwrap();
    let s = choose(&s, P0, vec![nori]);
    assert!(s.find_in_hand(P0, &NORI_TELLER_OF_TALES).is_some());
    assert_eq!(s.player(P0).library.len(), 4);
    let top = s.player(P0).library[0];
    assert_eq!(
        s.object(top).unwrap().card.oracle_id,
        Some(SERRA_ANGEL),
        "the rest below"
    );

    let s = Scenario::new()
        .battlefield(P0, &[DAINS_COMPANY, NORI_TELLER_OF_TALES])
        .build();
    let company = s.find_on_battlefield(P0, &DAINS_COMPANY).unwrap();
    assert!(s.has_keyword(company, Keyword::Lifelink));
}

/// Duskwatch Hunter: a +1/+1 counter as it enters; tokens can't block it.
#[test]
fn duskwatch_hunter_cant_be_blocked_by_tokens() {
    let s = Scenario::new()
        .hand(P0, &[DUSKWATCH_HUNTER])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Black, 3)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DUSKWATCH_HUNTER,
        vec![],
        Payment::from_pool(),
    ));
    let s = target_and_resolve(&s, vec![Target::Object(bear)]);
    assert_eq!(plus_counters(&s, bear), 1);

    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[DUSKWATCH_HUNTER])
        .permanent(
            P1,
            CardDefinition::creature_token("Soldier", &[Color::White], &["Soldier"], 1, 1),
        )
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let hunter = s.find_on_battlefield(P0, &DUSKWATCH_HUNTER).unwrap();
    let token = s.find_on_battlefield_named(P1, "Soldier Token").unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = attack(&s, P0, &[hunter], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: token,
                    attacker: hunter,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
        .is_err()
    );
    block(&s, P1, bear, hunter);
}

/// Eagle's Rescue: +2/+2 and flying; from the graveyard it returns
/// attached to a creature you control with power 1 or less (rule 303.4f).
#[test]
fn eagles_rescue_returns_attached_to_a_small_creature() {
    let s = Scenario::new()
        .hand(P0, &[EAGLES_RESCUE])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::White, 4)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &EAGLES_RESCUE,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(4), Some(4)));
    assert!(s.has_keyword(bear, Keyword::Flying));

    let s = Scenario::new()
        .graveyard(P0, &[EAGLES_RESCUE])
        .battlefield(P0, &[BEAR_CUB])
        .permanent(P0, test_creature("Squire", &["Human"], 1, 1))
        .mana(P0, ManaType::Blue, 4)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let squire = s.find_on_battlefield_named(P0, "Squire").unwrap();
    let rescue = s.find_in_graveyard(P0, &EAGLES_RESCUE).unwrap();
    let index = activated_index(&s, rescue);
    assert!(
        activate(
            &s,
            P0,
            rescue,
            index,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err(),
        "power 2"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            rescue,
            index,
            vec![Target::Object(squire)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let aura = s.find_on_battlefield(P0, &EAGLES_RESCUE).unwrap();
    assert_eq!(s.object(aura).unwrap().attached_to, Some(squire));
    assert_eq!(s.power(squire), Some(3));
    assert!(s.has_keyword(squire, Keyword::Flying));
}

/// Fearsome Goblin Pair amasses Goblins 4 as it dies (rule 701.47a).
#[test]
fn fearsome_goblin_pair_amasses_as_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[FEARSOME_GOBLIN_PAIR])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let pair = s.find_on_battlefield(P0, &FEARSOME_GOBLIN_PAIR).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(pair)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let army = s
        .find_on_battlefield_named(P0, "Goblin Army Token")
        .unwrap();
    assert_eq!((s.power(army), s.toughness(army)), (Some(4), Some(4)));
}

/// Goblin Plate Mail amasses Goblins 1 as it enters, then attaches itself
/// to the amassed Army (rule 701.47c): +1/+0 and menace.
#[test]
fn goblin_plate_mail_suits_up_the_amassed_army() {
    let s = Scenario::new()
        .hand(P0, &[GOBLIN_PLATE_MAIL])
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GOBLIN_PLATE_MAIL,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let army = s
        .find_on_battlefield_named(P0, "Goblin Army Token")
        .unwrap();
    let mail = s.find_on_battlefield(P0, &GOBLIN_PLATE_MAIL).unwrap();
    assert_eq!(s.object(mail).unwrap().attached_to, Some(army));
    assert_eq!((s.power(army), s.toughness(army)), (Some(2), Some(1)));
    assert!(s.has_keyword(army, Keyword::Menace));
}

/// The Great Goblin: counters you put on your Army deal 2 damage to an
/// opponent; another Goblin dying exiles your top card, playable until the
/// end of your next turn.
#[test]
fn the_great_goblin_rewards_counters_and_deaths() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_GREAT_GOBLIN])
        .hand(P0, &[GOBLIN_PLATE_MAIL])
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GOBLIN_PLATE_MAIL,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let s = target_and_resolve(&s, vec![Target::Player(P1)]);
    assert_eq!(s.player(P1).life, 18);

    let s = Scenario::new()
        .battlefield(P0, &[THE_GREAT_GOBLIN])
        .permanent(P0, altar())
        .permanent(P0, test_creature("Grunt", &["Goblin"], 1, 1))
        .permanent(P0, test_creature("Squire", &["Human"], 1, 1))
        .library(P0, &[FOREST, PLAINS])
        .build();
    let squire = s.find_on_battlefield_named(P0, "Squire").unwrap();
    let s = sacrifice(&s, squire);
    assert!(s.stack.is_empty(), "not a Goblin");
    let grunt = s.find_on_battlefield_named(P0, "Grunt").unwrap();
    let s = resolve_top(&sacrifice(&s, grunt));
    let forest = exiled(&s, &FOREST);
    let s = apply(
        &s,
        GameAction::play_land(P0, forest).build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
}

/// Large Bear: a 5/5 with reach, trample and haste.
#[test]
fn large_bear_has_reach_trample_and_haste() {
    let s = Scenario::new().battlefield(P0, &[LARGE_BEAR]).build();
    let bear = s.find_on_battlefield(P0, &LARGE_BEAR).unwrap();
    for k in [Keyword::Reach, Keyword::Trample, Keyword::Haste] {
        assert!(s.has_keyword(bear, k));
    }
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(5), Some(5)));
}

/// Mirkwood Nurturer returns up to one other permanent you control; if it
/// does, it gets a +1/+1 counter.
#[test]
fn mirkwood_nurturer_bounces_for_a_counter() {
    let setup = || {
        Scenario::new()
            .hand(P0, &[MIRKWOOD_NURTURER])
            .battlefield(P0, &[BEAR_CUB])
            .mana(P0, ManaType::Green, 3)
            .build()
    };
    let s = setup();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MIRKWOOD_NURTURER,
        vec![],
        Payment::from_pool(),
    ));
    let s = target_and_resolve(&s, vec![Target::Object(bear)]);
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    let nurturer = s.find_on_battlefield(P0, &MIRKWOOD_NURTURER).unwrap();
    assert_eq!(plus_counters(&s, nurturer), 1);

    let s = setup();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MIRKWOOD_NURTURER,
        vec![],
        Payment::from_pool(),
    ));
    let s = target_and_resolve(&s, vec![]);
    let nurturer = s.find_on_battlefield(P0, &MIRKWOOD_NURTURER).unwrap();
    assert_eq!(plus_counters(&s, nurturer), 0, "nothing returned");
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
}

/// Nori, Teller of Tales gives an attacking creature first strike.
#[test]
fn nori_teller_of_tales_gives_first_strike() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[NORI_TELLER_OF_TALES, BEAR_CUB])
        .build();
    let nori = s.find_on_battlefield(P0, &NORI_TELLER_OF_TALES).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = attack(&s, P0, &[nori, bear], P1);
    let s = target_and_resolve(&s, vec![Target::Object(bear)]);
    assert!(s.has_keyword(bear, Keyword::FirstStrike));
    assert!(!s.has_keyword(nori, Keyword::FirstStrike));
}

/// Patient Instructor recruits as it enters (rule 701.70a); a land
/// discarded makes no Soldier.
#[test]
fn patient_instructor_recruits() {
    let s = Scenario::new()
        .hand(P0, &[PATIENT_INSTRUCTOR])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PATIENT_INSTRUCTOR,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert!(
        s.find_on_battlefield_named(P0, "Human Soldier Token")
            .is_none()
    );
    let instructor = s.find_on_battlefield(P0, &PATIENT_INSTRUCTOR).unwrap();
    assert!(s.has_keyword(instructor, Keyword::Vigilance));
}

/// Silvan Reveler: a land discarded as it enters goes onto the battlefield
/// tapped; from the graveyard, landfall may pay {1}{G}{U} to return it.
#[test]
fn silvan_reveler_ramps_and_returns_on_landfall() {
    let s = Scenario::new()
        .hand(P0, &[SILVAN_REVELER])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &SILVAN_REVELER, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    let forest = s
        .find_on_battlefield(P0, &FOREST)
        .expect("put onto the battlefield");
    assert!(s.object(forest).unwrap().tapped);

    let s = Scenario::new()
        .graveyard(P0, &[SILVAN_REVELER])
        .hand(P0, &[FOREST])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let s = resolve_top(&play_land(&s, P0, &FOREST));
    let s = pay(&s, P0, Some(Payment::from_pool()));
    assert!(s.find_in_hand(P0, &SILVAN_REVELER).is_some());
}

/// Thorin Oakenshield: with an enduring story (storied, rule 702.195),
/// your artifacts and creatures have ward {1}.
#[test]
fn thorin_oakenshield_wards_the_company_with_a_story() {
    let has_ward = |s: &GameState, id| {
        s.abilities_of(id)
            .iter()
            .any(|a| matches!(a, Ability::Triggered(t) if t.text.as_deref().is_some_and(|t| t.starts_with("Ward"))))
    };
    let with_spheres = |n: usize| {
        let s = Scenario::new()
            .battlefield(P0, &[THORIN_OAKENSHIELD, BEAR_CUB])
            .battlefield(P0, &vec![CHROMATIC_SPHERE; n])
            .build();
        // The story is gained as a player would receive priority.
        advance_until(&s, |s| s.turn.step == Step::BeginningOfCombat)
    };
    let s = with_spheres(1);
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(!has_ward(&s, bear));
    let s = with_spheres(2);
    assert!(s.player(P0).enduring_story);
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let sphere = s.find_on_battlefield(P0, &CHROMATIC_SPHERE).unwrap();
    assert!(has_ward(&s, bear) && has_ward(&s, sphere));
}

/// Thranduil, Sindarin Liege pumps your other Elves and makes an Elf on
/// landfall; Silvan Rally mills four and takes up to two lands.
#[test]
fn thranduil_sindarin_liege_and_silvan_rally() {
    let s = Scenario::new()
        .battlefield(P0, &[THRANDUIL_SINDARIN_LIEGE_SILVAN_RALLY])
        .hand(P0, &[FOREST])
        .build();
    let s = resolve_top(&play_land(&s, P0, &FOREST));
    let elf = s.find_on_battlefield_named(P0, "Elf Token").unwrap();
    assert_eq!((s.power(elf), s.toughness(elf)), (Some(2), Some(2)));
    let thranduil = s
        .find_on_battlefield(P0, &THRANDUIL_SINDARIN_LIEGE_SILVAN_RALLY)
        .unwrap();
    assert_eq!(s.power(thranduil), Some(2), "only the other Elves");

    let s = Scenario::new()
        .hand(P0, &[THRANDUIL_SINDARIN_LIEGE_SILVAN_RALLY])
        .library(P0, &[FOREST, BEAR_CUB, ISLAND, PLAINS, SWAMP])
        .mana(P0, ManaType::Green, 3)
        .build();
    let card = s
        .find_in_hand(P0, &THRANDUIL_SINDARIN_LIEGE_SILVAN_RALLY)
        .unwrap();
    let s = resolve_top(&cast_adventure(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let island = s.find_in_graveyard(P0, &ISLAND).unwrap();
    let s = choose(&s, P0, vec![forest, island]);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    assert!(s.find_in_graveyard(P0, &PLAINS).is_some());
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert_eq!(s.player(P0).library.len(), 1);
    exiled(&s, &THRANDUIL_SINDARIN_LIEGE_SILVAN_RALLY);
}

/// Thranduil, the Elvenking has the activated abilities of the Elf cards
/// in your graveyard (rule 613.1f) and loots when another legendary Elf
/// enters.
#[test]
fn thranduil_the_elvenking_borrows_from_fallen_elves() {
    let s = Scenario::new()
        .battlefield(P0, &[THRANDUIL_THE_ELVENKING])
        .graveyard(P0, &[LLANOWAR_ELVES])
        .build();
    let thranduil = s.find_on_battlefield(P0, &THRANDUIL_THE_ELVENKING).unwrap();
    let index = activated_index(&s, thranduil);
    let s = activate(&s, P0, thranduil, index, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).mana_pool.total(), 1);

    let s = Scenario::new()
        .battlefield(P0, &[THRANDUIL_THE_ELVENKING])
        .hand(P0, &[THRANDUIL_SINDARIN_LIEGE_SILVAN_RALLY])
        .library(P0, &[PLAINS, FOREST])
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &THRANDUIL_SINDARIN_LIEGE_SILVAN_RALLY,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let plains = s.find_in_hand(P0, &PLAINS).unwrap();
    let s = choose(&s, P0, vec![plains]);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert!(s.find_in_graveyard(P0, &PLAINS).is_some());
}

/// Thranduil's Company: an additional land each turn with another Elf;
/// landfall puts two +1/+1 counters on a creature, which gains vigilance.
#[test]
fn thranduils_company_plays_extra_lands() {
    let s = Scenario::new()
        .battlefield(P0, &[THRANDUILS_COMPANY, MIRKWOOD_NURTURER])
        .hand(P0, &[FOREST, ISLAND])
        .build();
    let company = s.find_on_battlefield(P0, &THRANDUILS_COMPANY).unwrap();
    let s = target_and_resolve(&play_land(&s, P0, &FOREST), vec![Target::Object(company)]);
    assert_eq!(plus_counters(&s, company), 2);
    assert!(s.has_keyword(company, Keyword::Vigilance));
    let s = target_and_resolve(&play_land(&s, P0, &ISLAND), vec![Target::Object(company)]);
    assert_eq!(plus_counters(&s, company), 4);

    let s = Scenario::new()
        .battlefield(P0, &[THRANDUILS_COMPANY])
        .hand(P0, &[FOREST, ISLAND])
        .build();
    let company = s.find_on_battlefield(P0, &THRANDUILS_COMPANY).unwrap();
    let s = target_and_resolve(&play_land(&s, P0, &FOREST), vec![Target::Object(company)]);
    let island = s.find_in_hand(P0, &ISLAND).unwrap();
    assert!(
        apply(
            &s,
            GameAction::play_land(P0, island).build(),
            &ApplyFlags::NONE,
        )
        .is_err(),
        "no other Elf"
    );
}

/// Tom, Bert, and William draw for the sacrificed creature's power, and
/// return as an artifact (no longer a creature) when they die; as an
/// artifact they don't return.
#[test]
fn tom_bert_and_william_return_as_an_artifact() {
    let s = Scenario::new()
        .battlefield(P0, &[TOM_BERT_AND_WILLIAM, BEAR_CUB])
        .library(P0, &[PLAINS, FOREST])
        .mana(P0, ManaType::Black, 1)
        .build();
    let trolls = s.find_on_battlefield(P0, &TOM_BERT_AND_WILLIAM).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = activate(
        &s,
        P0,
        trolls,
        activated_index(&s, trolls),
        vec![],
        Payment {
            additional: vec![AdditionalCost::Sacrifice(bear)],
            ..Payment::from_pool()
        },
    )
    .unwrap();
    let s = resolve_top(&s);
    let plains = s.find_in_hand(P0, &PLAINS).unwrap();
    let s = choose(&s, P0, vec![plains]);
    assert_eq!(s.player(P0).hand.len(), 1, "drew two, discarded one");

    let s = Scenario::new()
        .battlefield(P0, &[TOM_BERT_AND_WILLIAM])
        .permanent(P0, altar())
        .hand(P0, &[DISENCHANT])
        .mana(P0, ManaType::White, 2)
        .build();
    let trolls = s.find_on_battlefield(P0, &TOM_BERT_AND_WILLIAM).unwrap();
    let s = resolve_top(&sacrifice(&s, trolls));
    let trolls = s.find_on_battlefield(P0, &TOM_BERT_AND_WILLIAM).unwrap();
    let c = s.characteristics(trolls).unwrap();
    assert!(c.has_type(CardType::Artifact));
    assert!(!c.has_type(CardType::Creature));
    let s = resolve_top(&cast(
        &s,
        P0,
        &DISENCHANT,
        vec![Target::Object(trolls)],
        Payment::from_pool(),
    ));
    assert!(s.stack.is_empty(), "an artifact dying doesn't return");
    assert!(s.find_in_graveyard(P0, &TOM_BERT_AND_WILLIAM).is_some());
}

// ----- Smaug, Wicked Worm ----------------------------------------------------

/// "When Smaug enters, create X tapped Treasure tokens, where X is the
/// number of artifacts your opponents control."
#[test]
fn smaug_wicked_worm_makes_a_tapped_treasure_per_opposing_artifact() {
    let s = Scenario::new()
        .hand(P0, &[SMAUG_WICKED_WORM])
        .battlefield(P1, &[GOBLIN_FIREBOMB, GOBLIN_FIREBOMB])
        .battlefield(P0, &[GOBLIN_FIREBOMB])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &SMAUG_WICKED_WORM,
        vec![],
        Payment::from_pool(),
    )));
    let treasures: Vec<_> = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Treasure Token")
        .collect();
    assert_eq!(treasures.len(), 2);
    assert!(treasures.iter().all(|t| t.tapped));
}

/// "Whenever you cast a spell, if mana from a Treasure was spent to cast
/// it, you draw a card and lose 1 life."
#[test]
fn smaug_wicked_worm_draws_when_treasure_mana_is_spent() {
    let s = Scenario::new()
        .battlefield(P0, &[SMAUG_WICKED_WORM, FOREST])
        .permanent(P0, cards::token(&cards::token_ids::TREASURE).unwrap())
        .hand(P0, &[BEAR_CUB])
        .library(P0, &[SWAMP])
        .build();
    let treasure = s.find_on_battlefield_named(P0, "Treasure Token").unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let payment = Payment {
        mana_sources: vec![
            ManaSource::new(treasure, 0, Some(ManaType::Green)),
            ManaSource::new(forest, 0, None),
        ],
        ..Payment::default()
    };
    let s = resolve_top(&cast(&s, P0, &BEAR_CUB, vec![], payment));
    assert!(s.find_in_hand(P0, &SWAMP).is_some(), "drew a card");
    assert_eq!(s.player(P0).life, 19);
}

/// No Treasure mana, no trigger.
#[test]
fn smaug_wicked_worm_ignores_spells_cast_without_treasure_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[SMAUG_WICKED_WORM, FOREST, FOREST])
        .permanent(P0, cards::token(&cards::token_ids::TREASURE).unwrap())
        .hand(P0, &[BEAR_CUB])
        .library(P0, &[SWAMP])
        .build();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let s = cast(&s, P0, &BEAR_CUB, vec![], Payment::tap(&forests));
    assert_eq!(s.stack.len(), 1, "no trigger");
    assert_eq!(s.player(P0).life, 20);
}
