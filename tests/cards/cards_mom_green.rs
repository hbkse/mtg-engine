//! Behaviour tests for the green March of the Machine (MOM) cards, each
//! checked against its oracle text.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn defense(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::defense())
}

/// Portent Tracker: "{T}: Choose target battle. If an opponent protects it,
/// remove a defense counter from it. Otherwise, put a defense counter on
/// it. Activate only as a sorcery."
#[test]
fn portent_tracker_moves_a_battles_defense_by_protector() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[PORTENT_TRACKER, INVASION_OF_DOMINARIA_SERRA_FAITHKEEPER],
        )
        .battlefield(P1, &[INVASION_OF_DOMINARIA_SERRA_FAITHKEEPER])
        .build();
    let tracker = s.find_on_battlefield(P0, &PORTENT_TRACKER).unwrap();
    let mine = s
        .find_on_battlefield(P0, &INVASION_OF_DOMINARIA_SERRA_FAITHKEEPER)
        .unwrap();
    let theirs = s
        .find_on_battlefield(P1, &INVASION_OF_DOMINARIA_SERRA_FAITHKEEPER)
        .unwrap();
    let index = ability_index(&s, tracker, "Choose target battle");
    let s1 = activate(
        &s,
        P0,
        tracker,
        index,
        vec![Target::Object(mine)],
        Payment::default(),
    )
    .unwrap();
    let s1 = resolve_top(&s1);
    assert_eq!(defense(&s1, mine), 4, "an opponent protects it");
    let s2 = activate(
        &s,
        P0,
        tracker,
        index,
        vec![Target::Object(theirs)],
        Payment::default(),
    )
    .unwrap();
    let s2 = resolve_top(&s2);
    assert_eq!(defense(&s2, theirs), 6, "you protect it");
}

/// Portent Tracker: "{T}: Untap target land."
#[test]
fn portent_tracker_untaps_a_land() {
    let s = Scenario::new()
        .battlefield(P0, &[PORTENT_TRACKER])
        .battlefield_tapped(P0, &[FOREST])
        .build();
    let tracker = s.find_on_battlefield(P0, &PORTENT_TRACKER).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let index = ability_index(&s, tracker, "Untap target land");
    let s = activate(
        &s,
        P0,
        tracker,
        index,
        vec![Target::Object(forest)],
        Payment::default(),
    )
    .unwrap();
    let s = resolve_top(&s);
    assert!(!s.object(forest).unwrap().tapped);
}

/// War Historian: "This creature has indestructible as long as it attacked
/// a battle this turn." Not after attacking a player.
#[test]
fn war_historian_is_indestructible_after_attacking_a_battle() {
    let build = || {
        Scenario::new()
            .battlefield(
                P0,
                &[WAR_HISTORIAN, INVASION_OF_DOMINARIA_SERRA_FAITHKEEPER],
            )
            .step(Step::DeclareAttackers)
            .build()
    };
    let s = build();
    let h = s.find_on_battlefield(P0, &WAR_HISTORIAN).unwrap();
    let b = s
        .find_on_battlefield(P0, &INVASION_OF_DOMINARIA_SERRA_FAITHKEEPER)
        .unwrap();
    assert!(!s.has_keyword(h, Keyword::Indestructible));
    let s = act(
        &s,
        GameAction::declare_attackers(
            P0,
            vec![AttackDeclaration {
                attacker: h,
                target: AttackTarget::Battle(b),
            }],
        )
        .build(),
    );
    assert!(s.has_keyword(h, Keyword::Indestructible));
    // Still so after combat.
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert!(s.has_keyword(h, Keyword::Indestructible));

    let s = build();
    let h = s.find_on_battlefield(P0, &WAR_HISTORIAN).unwrap();
    let s = attack(&s, P0, &[h], P1);
    assert!(!s.has_keyword(h, Keyword::Indestructible));
}

/// Kami of Whispered Hopes: "If one or more +1/+1 counters would be put on
/// a permanent you control, that many plus one +1/+1 counters are put on
/// that permanent instead." — an Incubator entering with three gets four
/// (Eyes of Gitaxias).
#[test]
fn kami_of_whispered_hopes_adds_one_to_an_incubators_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[KAMI_OF_WHISPERED_HOPES])
        .hand(P0, &[EYES_OF_GITAXIAS])
        .library(P0, &[ISLAND])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &EYES_OF_GITAXIAS,
        vec![],
        Payment::from_pool(),
    ));
    let incubator = s.find_on_battlefield_named(P0, "Incubator Token").unwrap();
    assert_eq!(
        s.object(incubator)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        4
    );
}

/// Kami of Whispered Hopes: "{T}: Add X mana of any one color, where X is
/// this creature's power."
#[test]
fn kami_of_whispered_hopes_adds_mana_equal_to_its_power() {
    let s = Scenario::new()
        .battlefield(P0, &[KAMI_OF_WHISPERED_HOPES])
        .build();
    let kami = s.find_on_battlefield(P0, &KAMI_OF_WHISPERED_HOPES).unwrap();
    let mut s = s;
    s.object_mut(kami)
        .unwrap()
        .counters
        .insert(CounterKind::PlusOnePlusOne, 2);
    s.object_mut(kami).unwrap().summoning_sick = false;
    let s = activate_for_mana(&s, P0, kami, 1, Payment::default(), ManaType::Green).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 3);
}

/// Ancient Imperiosaur: "This creature enters with two +1/+1 counters on it
/// for each creature that convoked it."
#[test]
fn ancient_imperiosaur_enters_with_two_counters_per_convoking_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, LLANOWAR_ELVES])
        .hand(P0, &[ANCIENT_IMPERIOSAUR])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let convokers = vec![
        s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap(),
        s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap(),
    ];
    let s = resolve_top(&cast(
        &s,
        P0,
        &ANCIENT_IMPERIOSAUR,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Convoke(convokers)],
            ..Payment::from_pool()
        },
    ));
    let dino = s.find_on_battlefield(P0, &ANCIENT_IMPERIOSAUR).unwrap();
    assert_eq!(
        s.object(dino)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        4
    );
    assert_eq!(s.characteristics(dino).unwrap().power, Some(10));
}

/// Overgrown Pest: "look at the top five cards of your library. You may
/// reveal a land or double-faced card from among them and put that card
/// into your hand. Put the rest on the bottom of your library in a random
/// order."
#[test]
fn overgrown_pest_finds_a_land_or_double_faced_card() {
    let s = Scenario::new()
        .hand(P0, &[OVERGROWN_PEST])
        .library(
            P0,
            &[
                GRIZZLY_BEARS,
                ULTIMECIA_TIME_SORCERESS_ULTIMECIA_OMNIPOTENT,
                GRIZZLY_BEARS,
            ],
        )
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &OVERGROWN_PEST,
        vec![],
        Payment::from_pool(),
    )));
    let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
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
        "neither a land nor double-faced"
    );
    let dfc = find_in_library(&s, P0, &ULTIMECIA_TIME_SORCERESS_ULTIMECIA_OMNIPOTENT).unwrap();
    let s = choose(&s, P0, vec![dfc]);
    assert!(
        s.find_in_hand(P0, &ULTIMECIA_TIME_SORCERESS_ULTIMECIA_OMNIPOTENT)
            .is_some()
    );
}

/// Fairgrounds Trumpeter: "At the beginning of each end step, if a +1/+1
/// counter was put on a permanent under your control this turn, put a
/// +1/+1 counter on this creature." An Incubator entering with counters
/// counts (rule 122.6).
#[test]
fn fairgrounds_trumpeter_grows_after_a_counter_was_put_on_your_permanent() {
    let at_end = |incubate: bool| {
        let s = Scenario::new()
            .battlefield(P0, &[FAIRGROUNDS_TRUMPETER])
            .hand(P0, &[EYES_OF_GITAXIAS])
            .library(P0, &[FOREST])
            .mana(P0, ManaType::Blue, 1)
            .mana(P0, ManaType::Colorless, 2)
            .build();
        let s = if incubate {
            resolve_top(&cast(
                &s,
                P0,
                &EYES_OF_GITAXIAS,
                vec![],
                Payment::from_pool(),
            ))
        } else {
            s
        };
        let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
        let s = resolve_top(&s);
        let me = s.find_on_battlefield(P0, &FAIRGROUNDS_TRUMPETER).unwrap();
        s.object(me).unwrap().counter(&CounterKind::PlusOnePlusOne)
    };
    assert_eq!(at_end(true), 1);
}

fn plus_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

const SHOCK: OracleId = OracleId::from_static("test-mom-g-shock");

/// "Test Shock" {0}: deals 2 damage to any target.
fn shock() -> CardDefinition {
    CardDefinition::instant(SHOCK, "Test Shock", "{0}").spell(
        vec![TargetSpec::any_target()],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Target(0),
            amount: Amount::Fixed(2),
        },
    )
}

const GROW: OracleId = OracleId::from_static("test-mom-g-grow");

/// "Test Grow" {0}: put a +1/+1 counter on target creature.
fn grow() -> CardDefinition {
    CardDefinition::instant(GROW, "Test Grow", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::PutCounters {
            on: Objects::Target(0),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(1),
        },
    )
}

fn token_named(s: &GameState, p: PlayerId, name: &str) -> Vec<ObjectId> {
    s.battlefield
        .iter()
        .copied()
        .filter(|id| {
            let o = s.object(*id).unwrap();
            o.controller == p && o.card.name == name
        })
        .collect()
}

/// Arachnoid Adaptation: "Target creature gets +2/+2 and gains reach until
/// end of turn. Untap it."
#[test]
fn arachnoid_adaptation_pumps_gives_reach_and_untaps() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[ARACHNOID_ADAPTATION])
        .mana(P0, ManaType::Green, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ARACHNOID_ADAPTATION,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(4), Some(4)));
    assert!(s.has_keyword(bears, Keyword::Reach));
    assert!(!s.object(bears).unwrap().tapped);
}

/// Atraxa's Fall: "Destroy target artifact, battle, enchantment, or creature
/// with flying." A creature without flying isn't a legal target.
#[test]
fn atraxas_fall_destroys_the_four_kinds_and_refuses_a_ground_creature() {
    let s = Scenario::new()
        .hand(P0, &[ATRAXAS_FALL])
        .battlefield(
            P1,
            &[
                ORNITHOPTER,
                SERRA_ANGEL,
                GRIZZLY_BEARS,
                PACIFISM,
                INVASION_OF_DOMINARIA_SERRA_FAITHKEEPER,
            ],
        )
        .mana(P0, ManaType::Green, 2)
        .build();
    let on = |card: &OracleId| s.find_on_battlefield(P1, card).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &ATRAXAS_FALL,
            vec![Target::Object(on(&GRIZZLY_BEARS))],
            Payment::from_pool()
        )
        .is_err()
    );
    for card in [
        ORNITHOPTER,
        SERRA_ANGEL,
        PACIFISM,
        INVASION_OF_DOMINARIA_SERRA_FAITHKEEPER,
    ] {
        let s = resolve_top(&cast(
            &s,
            P0,
            &ATRAXAS_FALL,
            vec![Target::Object(on(&card))],
            Payment::from_pool(),
        ));
        assert!(s.find_on_battlefield(P1, &card).is_none());
    }
}

/// Blighted Burgeoning: "Enchant land. When this Aura enters, incubate 2.
/// Whenever enchanted land is tapped for mana, its controller adds an
/// additional one mana of any color."
#[test]
fn blighted_burgeoning_incubates_and_adds_a_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST])
        .hand(P0, &[BLIGHTED_BURGEONING])
        .mana(P0, ManaType::Green, 3)
        .build();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BLIGHTED_BURGEONING,
        vec![Target::Object(forest)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let incubator = s.find_on_battlefield_named(P0, "Incubator Token").unwrap();
    assert_eq!(plus_counters(&s, incubator), 2);
    let s = Scenario::new()
        .battlefield(P0, &[FOREST])
        .attached(P0, &BLIGHTED_BURGEONING, P0, &FOREST)
        .build();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let s = act(
        &s,
        GameAction::activate(P0, forest, 0)
            .payment(Payment {
                additional: vec![AdditionalCost::TriggeredManaChoice {
                    source: forest,
                    mana: vec![ManaType::Red],
                }],
                ..Payment::default()
            })
            .build(),
    );
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 1);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 1);
}

/// Bonded Herdbeast: "{4}{R/P}: Transform this creature." Plated Kilnbeast
/// has menace.
#[test]
fn bonded_herdbeast_transforms_into_a_menace_kilnbeast() {
    let s = Scenario::new()
        .battlefield(P0, &[BONDED_HERDBEAST_PLATED_KILNBEAST])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let beast = s
        .find_on_battlefield(P0, &BONDED_HERDBEAST_PLATED_KILNBEAST)
        .unwrap();
    let i = ability_index(&s, beast, "Transform this creature");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            beast,
            i,
            vec![],
            Payment {
                phyrexian_life: 1,
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert_eq!(face_name(&s, beast), "Plated Kilnbeast");
    assert_eq!((s.power(beast), s.toughness(beast)), (Some(7), Some(5)));
    assert!(s.has_keyword(beast, Keyword::Menace));
    assert_eq!(s.player(P0).life, 18);
}

/// Chomping Kavu: "Backup 1. This creature can't be blocked by creatures
/// with power 2 or less."
#[test]
fn chomping_kavu_cant_be_blocked_by_small_creatures() {
    let blocked_by = |blocker: OracleId| {
        let s = Scenario::new()
            .battlefield(P0, &[CHOMPING_KAVU])
            .battlefield(P1, std::slice::from_ref(&blocker))
            .step(Step::DeclareAttackers)
            .build();
        let kavu = s.find_on_battlefield(P0, &CHOMPING_KAVU).unwrap();
        let blocker = s.find_on_battlefield(P1, &blocker).unwrap();
        let s = attack(&s, P0, &[kavu], P1);
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
        });
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker,
                    attacker: kavu,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
        .is_ok()
    };
    assert!(!blocked_by(GRIZZLY_BEARS), "power 2");
    assert!(blocked_by(CRAW_WURM), "power 6");
}

#[test]
fn chomping_kavu_backs_up_the_restriction_onto_another_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[CHOMPING_KAVU])
        .mana(P0, ManaType::Green, 4)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(&s, P0, &CHOMPING_KAVU, vec![], Payment::from_pool()));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert_eq!(plus_counters(&s, bears), 1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bears], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let r = apply(
        &s,
        GameAction::declare_blockers(
            P1,
            vec![BlockDeclaration {
                blocker: cub,
                attacker: bears,
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    );
    assert!(r.is_err());
}

/// Converter Beast: "When this creature enters, incubate 5."
#[test]
fn converter_beast_incubates_five() {
    let s = Scenario::new()
        .hand(P0, &[CONVERTER_BEAST])
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CONVERTER_BEAST,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let incubator = s.find_on_battlefield_named(P0, "Incubator Token").unwrap();
    assert_eq!(plus_counters(&s, incubator), 5);
}

/// Copper Host Crusher: "Trample. Hexproof."
#[test]
fn copper_host_crusher_has_hexproof() {
    let s = Scenario::new()
        .battlefield(P0, &[COPPER_HOST_CRUSHER])
        .card_in_hand(P1, shock())
        .active_player(P1)
        .build();
    let crusher = s.find_on_battlefield(P0, &COPPER_HOST_CRUSHER).unwrap();
    assert!(s.has_keyword(crusher, Keyword::Trample));
    assert!(
        try_cast(
            &s,
            P1,
            &SHOCK,
            vec![Target::Object(crusher)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Cosmic Hunger: "Target creature you control deals damage equal to its
/// power to another target creature, planeswalker, or battle."
#[test]
fn cosmic_hunger_has_your_creature_deal_damage_to_another_target() {
    let s = Scenario::new()
        .battlefield(P0, &[CRAW_WURM])
        .battlefield(
            P1,
            &[GRIZZLY_BEARS, INVASION_OF_DOMINARIA_SERRA_FAITHKEEPER],
        )
        .permanent(P1, test_jace())
        .hand(P0, &[COSMIC_HUNGER])
        .mana(P0, ManaType::Green, 2)
        .build();
    let wurm = s.find_on_battlefield(P0, &CRAW_WURM).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let jace = s
        .find_on_battlefield(P1, &OracleId::new("test-jace"))
        .unwrap();
    let battle = s
        .find_on_battlefield(P1, &INVASION_OF_DOMINARIA_SERRA_FAITHKEEPER)
        .unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &COSMIC_HUNGER,
            vec![Target::Object(wurm), Target::Object(wurm)],
            Payment::from_pool()
        )
        .is_err(),
        "another target"
    );
    assert!(
        try_cast(
            &s,
            P0,
            &COSMIC_HUNGER,
            vec![Target::Object(bears), Target::Object(wurm)],
            Payment::from_pool()
        )
        .is_err(),
        "a creature you control"
    );
    let cast_at = |target: ObjectId| {
        resolve_top(&cast(
            &s,
            P0,
            &COSMIC_HUNGER,
            vec![Target::Object(wurm), Target::Object(target)],
            Payment::from_pool(),
        ))
    };
    assert!(
        cast_at(bears)
            .find_on_battlefield(P1, &GRIZZLY_BEARS)
            .is_none()
    );
    assert!(
        cast_at(jace)
            .find_on_battlefield(P1, &OracleId::new("test-jace"))
            .is_none()
    );
    let after = cast_at(battle);
    assert_eq!(
        defense(&after, battle),
        defense(&s, battle).saturating_sub(6)
    );
}

/// Crystal Carapace: "Enchant creature. Enchanted creature gets +3/+3 and
/// has ward {2}. Cycling {2}"
#[test]
fn crystal_carapace_pumps_and_grants_ward_and_cycles() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &CRYSTAL_CARAPACE, P0, &GRIZZLY_BEARS)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(5), Some(5)));
    assert!(
        s.abilities_of(bears)
            .iter()
            .any(|a| matches!(a, Ability::Triggered(t) if t.text.as_deref().is_some_and(|t| t.starts_with("Ward"))))
    );
    let s = Scenario::new()
        .hand(P0, &[CRYSTAL_CARAPACE])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let aura = s.find_in_hand(P0, &CRYSTAL_CARAPACE).unwrap();
    let i = ability_index(&s, aura, "cycling");
    let s = resolve_top(&activate(&s, P0, aura, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Deeproot Wayfinder: "Whenever this creature deals combat damage to a
/// player or battle, surveil 1, then you may return a land card from your
/// graveyard to the battlefield tapped."
#[test]
fn deeproot_wayfinder_surveils_then_returns_a_land() {
    let s = Scenario::new()
        .battlefield(P0, &[DEEPROOT_WAYFINDER])
        .graveyard(P0, &[FOREST, GRIZZLY_BEARS])
        .library(P0, &[MOUNTAIN, ISLAND])
        .build();
    let wayfinder = s.find_on_battlefield(P0, &DEEPROOT_WAYFINDER).unwrap();
    let s = hit_unblocked(&s, wayfinder);
    let s = resolve_top(&s);
    // Surveil: put the Mountain into the graveyard.
    let top = s.player(P0).library[0];
    let s = choose(&s, P0, vec![top]);
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    let land = s.find_on_battlefield(P0, &FOREST).unwrap();
    assert!(s.object(land).unwrap().tapped);
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

/// Doomskar Warrior: "Backup 1. Trample. Whenever this creature deals combat
/// damage to a player or battle, look at that many cards from the top of
/// your library. You may reveal a creature or land card from among them and
/// put it into your hand. Put the rest on the bottom of your library in a
/// random order."
#[test]
fn doomskar_warrior_looks_at_as_many_cards_as_damage_dealt() {
    let s = Scenario::new()
        .battlefield(P0, &[DOOMSKAR_WARRIOR])
        .library(
            P0,
            &[
                LIGHTNING_BOLT,
                LIGHTNING_BOLT,
                LIGHTNING_BOLT,
                LIGHTNING_BOLT,
                BEAR_CUB,
            ],
        )
        .build();
    let warrior = s.find_on_battlefield(P0, &DOOMSKAR_WARRIOR).unwrap();
    assert!(s.has_keyword(warrior, Keyword::Trample));
    let s = hit_unblocked(&s, warrior);
    let s = resolve_top(&s);
    // Four cards are looked at: no creature or land among them.
    let s = match s.pending {
        Some(Decision::EffectChoice { .. }) => choose(&s, P0, vec![]),
        _ => s,
    };
    // The Bear Cub, fifth from the top, wasn't looked at; the four Bolts
    // went to the bottom.
    let top = s.player(P0).library[0];
    assert_eq!(s.object(top).unwrap().card.oracle_id, Some(BEAR_CUB));
    assert_eq!(s.player(P0).library.len(), 5);
}

#[test]
fn doomskar_warrior_puts_a_creature_among_them_into_hand() {
    let s = Scenario::new()
        .battlefield(P0, &[DOOMSKAR_WARRIOR])
        .library(
            P0,
            &[
                LIGHTNING_BOLT,
                BEAR_CUB,
                LIGHTNING_BOLT,
                LIGHTNING_BOLT,
                FOREST,
            ],
        )
        .build();
    let warrior = s.find_on_battlefield(P0, &DOOMSKAR_WARRIOR).unwrap();
    let s = hit_unblocked(&s, warrior);
    let s = resolve_top(&s);
    let cub = find_in_library(&s, P0, &BEAR_CUB).unwrap();
    let s = choose(&s, P0, vec![cub]);
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert_eq!(s.player(P0).library.len(), 4);
    assert_eq!(
        s.player(P0).library[0],
        find_in_library(&s, P0, &FOREST).unwrap(),
        "the fifth card wasn't looked at"
    );
}

#[test]
fn doomskar_warrior_backup_grants_trample_and_the_trigger() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[DOOMSKAR_WARRIOR])
        .mana(P0, ManaType::Green, 4)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DOOMSKAR_WARRIOR,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert!(s.has_keyword(bears, Keyword::Trample));
    assert!(
        s.abilities_of(bears)
            .iter()
            .any(|a| matches!(a, Ability::Triggered(t) if t.text.as_deref().is_some_and(|t| t.contains("look at that many"))))
    );
}

/// Fertilid's Favor: "Target player searches their library for a basic land
/// card, puts it onto the battlefield tapped, then shuffles. Put two +1/+1
/// counters on up to one target artifact or creature."
#[test]
fn fertilids_favor_ramps_the_target_player_and_grows_a_creature() {
    let s = Scenario::new()
        .hand(P0, &[FERTILIDS_FAVOR])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .library(P1, &[FOREST, MOUNTAIN])
        .mana(P0, ManaType::Green, 4)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FERTILIDS_FAVOR,
        vec![Target::Player(P1), Target::Object(bears)],
        Payment::from_pool(),
    ));
    let mountain = find_in_library(&s, P1, &MOUNTAIN).unwrap();
    let s = choose(&s, P1, vec![mountain]);
    let land = s.find_on_battlefield(P1, &MOUNTAIN).unwrap();
    assert!(s.object(land).unwrap().tapped);
    assert_eq!(plus_counters(&s, bears), 2);
}

/// Glistening Dawn: "Incubate X twice, where X is the number of lands you
/// control."
#[test]
fn glistening_dawn_incubates_twice_for_each_land() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST, FOREST, MOUNTAIN])
        .hand(P0, &[GLISTENING_DAWN])
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GLISTENING_DAWN,
        vec![],
        Payment::from_pool(),
    ));
    let incubators = token_named(&s, P0, "Incubator Token");
    assert_eq!(incubators.len(), 2);
    for i in incubators {
        assert_eq!(plus_counters(&s, i), 3);
    }
}

/// Gnottvold Hermit: "{5}{U/P}: Transform this creature." Chrome Host Hulk:
/// "Whenever this creature attacks, up to one other target creature has base
/// power and toughness 5/5 until end of turn."
#[test]
fn gnottvold_hermit_transforms_and_sets_a_creatures_size() {
    let s = Scenario::new()
        .battlefield(P0, &[GNOTTVOLD_HERMIT_CHROME_HOST_HULK, BEAR_CUB])
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let hermit = s
        .find_on_battlefield(P0, &GNOTTVOLD_HERMIT_CHROME_HOST_HULK)
        .unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let i = ability_index(&s, hermit, "Transform this creature");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            hermit,
            i,
            vec![],
            Payment {
                phyrexian_life: 1,
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert_eq!(face_name(&s, hermit), "Chrome Host Hulk");
    assert_eq!((s.power(hermit), s.toughness(hermit)), (Some(5), Some(5)));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[hermit], P1);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(cub)]));
    assert_eq!((s.power(cub), s.toughness(cub)), (Some(5), Some(5)));
}

/// Herbology Instructor: "When this creature enters, you gain 3 life.
/// {6}{B/P}: Transform this creature." Malady Invoker: "When this creature
/// transforms into Malady Invoker, target creature an opponent controls gets
/// -0/-X until end of turn, where X is this creature's power."
#[test]
fn herbology_instructor_gains_life_and_transforms_into_malady_invoker() {
    let s = Scenario::new()
        .hand(P0, &[HERBOLOGY_INSTRUCTOR_MALADY_INVOKER])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &HERBOLOGY_INSTRUCTOR_MALADY_INVOKER,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 23);

    let s = Scenario::new()
        .battlefield(P0, &[HERBOLOGY_INSTRUCTOR_MALADY_INVOKER])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let instructor = s
        .find_on_battlefield(P0, &HERBOLOGY_INSTRUCTOR_MALADY_INVOKER)
        .unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let i = ability_index(&s, instructor, "Transform this creature");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            instructor,
            i,
            vec![],
            Payment {
                phyrexian_life: 1,
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    assert_eq!(s.toughness(angel), Some(1), "-0/-3 on a 4/4");
}

/// Iridescent Blademaster: "{3}{G}: This creature gets +2/+2 until end of
/// turn."
#[test]
fn iridescent_blademaster_pumps() {
    let s = Scenario::new()
        .battlefield(P0, &[IRIDESCENT_BLADEMASTER])
        .mana(P0, ManaType::Green, 4)
        .build();
    let blademaster = s.find_on_battlefield(P0, &IRIDESCENT_BLADEMASTER).unwrap();
    let i = ability_index(&s, blademaster, "+2/+2");
    let s = resolve_top(&activate(&s, P0, blademaster, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(
        (s.power(blademaster), s.toughness(blademaster)),
        (Some(4), Some(4))
    );
}

/// Ozolith, the Shattered Spire: "If one or more +1/+1 counters would be put
/// on an artifact or creature you control, that many plus one +1/+1 counters
/// are put on it instead. {1}{G}, {T}: Put a +1/+1 counter on target
/// artifact or creature you control. Activate only as a sorcery."
#[test]
fn ozolith_adds_a_counter_to_counters_on_your_artifacts_and_creatures() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[OZOLITH_THE_SHATTERED_SPIRE, GRIZZLY_BEARS, ORNITHOPTER],
        )
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 2)
        .card_in_hand(P0, grow())
        .card_in_hand(P0, grow())
        .build();
    let ozolith = s
        .find_on_battlefield(P0, &OZOLITH_THE_SHATTERED_SPIRE)
        .unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let thopter = s.find_on_battlefield(P0, &ORNITHOPTER).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let i = ability_index(&s, ozolith, "Put a +1/+1 counter");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            ozolith,
            i,
            vec![Target::Object(thopter)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(plus_counters(&s, thopter), 2);
    let s = resolve_top(&cast(
        &s,
        P0,
        &GROW,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(plus_counters(&s, bears), 2);
    let s = resolve_top(&cast(
        &s,
        P0,
        &GROW,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert_eq!(plus_counters(&s, cub), 1, "not under your control");
}

/// Placid Rottentail: "Vigilance. {2}{G}, Exile this card from your
/// graveyard: Put two +1/+1 counters on target creature. Activate only as a
/// sorcery."
#[test]
fn placid_rottentail_exiles_itself_from_the_graveyard_for_counters() {
    let s = Scenario::new()
        .graveyard(P0, &[PLACID_ROTTENTAIL])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 3)
        .build();
    let tail = s.find_in_graveyard(P0, &PLACID_ROTTENTAIL).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, tail, "Exile this card");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            tail,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(plus_counters(&s, bears), 2);
    assert!(s.find_in_graveyard(P0, &PLACID_ROTTENTAIL).is_none());
}

/// Ravenous Sailback: "When this creature enters, choose one — • This
/// creature gains haste until end of turn. • Destroy target artifact or
/// enchantment."
#[test]
fn ravenous_sailback_chooses_haste_or_destroy() {
    let s = Scenario::new()
        .hand(P0, &[RAVENOUS_SAILBACK])
        .battlefield(P1, &[ORNITHOPTER])
        .mana(P0, ManaType::Green, 5)
        .build();
    let thopter = s.find_on_battlefield(P1, &ORNITHOPTER).unwrap();
    let s1 = resolve_top(&cast(
        &s,
        P0,
        &RAVENOUS_SAILBACK,
        vec![],
        Payment::from_pool(),
    ));
    let s1 = resolve_top(&option(&s1, P0, 0));
    let sailback = s1.find_on_battlefield(P0, &RAVENOUS_SAILBACK).unwrap();
    assert!(s1.has_keyword(sailback, Keyword::Haste));
    let s2 = resolve_top(&cast(
        &s,
        P0,
        &RAVENOUS_SAILBACK,
        vec![],
        Payment::from_pool(),
    ));
    let s2 = option(&s2, P0, 1);
    let s2 = resolve_top(&choose_targets(&s2, P0, vec![Target::Object(thopter)]));
    assert!(s2.find_on_battlefield(P1, &ORNITHOPTER).is_none());
}

/// Sandstalker Moloch: "Flash. When this creature enters, if an opponent cast
/// a blue and/or black spell this turn, look at the top four cards of your
/// library. You may reveal a permanent card from among them and put it into
/// your hand. Put the rest on the bottom of your library in a random order."
#[test]
fn sandstalker_moloch_digs_only_after_an_opponent_cast_blue_or_black() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P0, &[SANDSTALKER_MOLOCH])
        .hand(P1, &[BRAINSTORM])
        .library(
            P0,
            &[
                LIGHTNING_BOLT,
                BEAR_CUB,
                LIGHTNING_BOLT,
                LIGHTNING_BOLT,
                FOREST,
            ],
        )
        .unknown_library(P1, 5)
        .mana(P1, ManaType::Blue, 1)
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = cast(&s, P1, &BRAINSTORM, vec![], Payment::from_pool());
    let s = act(&s, GameAction::pass(P1));
    let s = cast(&s, P0, &SANDSTALKER_MOLOCH, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let s = resolve_top(&s);
    let cub = find_in_library(&s, P0, &BEAR_CUB).unwrap();
    let s = choose(&s, P0, vec![cub]);
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());

    let s = Scenario::new()
        .hand(P0, &[SANDSTALKER_MOLOCH])
        .library(P0, &[LIGHTNING_BOLT, BEAR_CUB, FOREST])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SANDSTALKER_MOLOCH,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.stack.is_empty() && s.pending.is_none());
    assert_eq!(s.player(P0).library.len(), 3);
}

/// Seed of Hope: "Mill two cards. You may put a permanent card from among the
/// milled cards into your hand. You gain 2 life."
#[test]
fn seed_of_hope_mills_two_and_may_take_a_permanent() {
    let s = Scenario::new()
        .hand(P0, &[SEED_OF_HOPE])
        .library(P0, &[LIGHTNING_BOLT, BEAR_CUB, FOREST])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 1)
        .build();
    let s = resolve_top(&cast(&s, P0, &SEED_OF_HOPE, vec![], Payment::from_pool()));
    let cub = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    // Only the milled permanent is offered: not the Grizzly Bears that was
    // already in the graveyard, nor the Bolt.
    let s2 = choose(&s, P0, vec![cub]);
    assert!(s2.find_in_hand(P0, &BEAR_CUB).is_some());
    assert_eq!(s2.player(P0).life, 22);
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![bears]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

/// Serpent-Blade Assailant: "Backup 1. Deathtouch"
#[test]
fn serpent_blade_assailant_backs_up_deathtouch() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[SERPENT_BLADE_ASSAILANT])
        .mana(P0, ManaType::Green, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SERPENT_BLADE_ASSAILANT,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert_eq!(plus_counters(&s, bears), 1);
    assert!(s.has_keyword(bears, Keyword::Deathtouch));
}

/// Streetwise Negotiator: "Backup 1. This creature assigns combat damage
/// equal to its toughness rather than its power."
#[test]
fn streetwise_negotiator_deals_combat_damage_equal_to_its_toughness() {
    let s = Scenario::new()
        .battlefield(P0, &[STREETWISE_NEGOTIATOR])
        .build();
    let negotiator = s.find_on_battlefield(P0, &STREETWISE_NEGOTIATOR).unwrap();
    assert_eq!(s.power(negotiator), Some(0));
    let s = hit_unblocked(&s, negotiator);
    assert_eq!(s.player(P1).life, 18);
}

/// Tangled Skyline: "When this enchantment enters, you gain 5 life and
/// incubate 5. Phyrexians you control have reach."
#[test]
fn tangled_skyline_gains_life_incubates_and_grants_reach_to_phyrexians() {
    let s = Scenario::new()
        .battlefield(P0, &[CONVERTER_BEAST, GRIZZLY_BEARS])
        .hand(P0, &[TANGLED_SKYLINE])
        .mana(P0, ManaType::Green, 5)
        .build();
    let beast = s.find_on_battlefield(P0, &CONVERTER_BEAST).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TANGLED_SKYLINE,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 25);
    let incubator = s.find_on_battlefield_named(P0, "Incubator Token").unwrap();
    assert_eq!(plus_counters(&s, incubator), 5);
    assert!(s.has_keyword(beast, Keyword::Reach));
    assert!(!s.has_keyword(bears, Keyword::Reach));
}

/// Timberland Ancient: "Reach, trample. Forestcycling {2}"
#[test]
fn timberland_ancient_forestcycles() {
    let s = Scenario::new()
        .hand(P0, &[TIMBERLAND_ANCIENT])
        .library(P0, &[MOUNTAIN, FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let ancient = s.find_in_hand(P0, &TIMBERLAND_ANCIENT).unwrap();
    let i = ability_index(&s, ancient, "cycling");
    let s = resolve_top(&activate(&s, P0, ancient, i, vec![], Payment::from_pool()).unwrap());
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Tribute to the World Tree: "Whenever a creature you control enters, draw a
/// card if its power is 3 or greater. Otherwise, put two +1/+1 counters on
/// it."
#[test]
fn tribute_to_the_world_tree_draws_for_big_creatures_and_grows_small_ones() {
    let s = Scenario::new()
        .battlefield(P0, &[TRIBUTE_TO_THE_WORLD_TREE])
        .hand(P0, &[CRAW_WURM, GRIZZLY_BEARS])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Green, 8)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &CRAW_WURM,
        vec![],
        Payment::from_pool(),
    )));
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &GRIZZLY_BEARS,
        vec![],
        Payment::from_pool(),
    )));
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(plus_counters(&s, bears), 2);
}

/// Wildwood Escort: "When this creature enters, return target creature or
/// battle card from your graveyard to your hand. If this creature would die,
/// exile it instead."
#[test]
fn wildwood_escort_returns_a_creature_and_exiles_itself_when_it_would_die() {
    let s = Scenario::new()
        .hand(P0, &[WILDWOOD_ESCORT, LIGHTNING_BOLT])
        .graveyard(P0, &[GRIZZLY_BEARS, FOREST])
        .mana(P0, ManaType::Green, 5)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &WILDWOOD_ESCORT,
        vec![],
        Payment::from_pool(),
    ));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(forest)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "a land card isn't a creature or battle card"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    let escort = s.find_on_battlefield(P0, &WILDWOOD_ESCORT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(escort)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &WILDWOOD_ESCORT).is_none());
    assert!(s.find_in_graveyard(P0, &WILDWOOD_ESCORT).is_none());
}

/// Ruins Recluse: "Reach, deathtouch. {3}{G}: Put a +1/+1 counter on this
/// creature."
#[test]
fn ruins_recluse_grows() {
    let s = Scenario::new()
        .battlefield(P0, &[RUINS_RECLUSE])
        .mana(P0, ManaType::Green, 4)
        .build();
    let recluse = s.find_on_battlefield(P0, &RUINS_RECLUSE).unwrap();
    assert!(s.has_keyword(recluse, Keyword::Reach));
    assert!(s.has_keyword(recluse, Keyword::Deathtouch));
    let i = ability_index(&s, recluse, "Put a +1/+1 counter");
    let s = resolve_top(&activate(&s, P0, recluse, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(plus_counters(&s, recluse), 1);
}

/// Surrak and Goreclaw: "Trample. Other creatures you control have trample.
/// Whenever another nontoken creature you control enters, put a +1/+1
/// counter on it. It gains haste until end of turn."
#[test]
fn surrak_and_goreclaw_boosts_other_creatures_that_enter() {
    let s = Scenario::new()
        .battlefield(P0, &[SURRAK_AND_GORECLAW, LLANOWAR_ELVES])
        .hand(P0, &[GRIZZLY_BEARS, RALS_REINFORCEMENTS])
        .mana(P0, ManaType::Green, 4)
        .mana(P0, ManaType::Red, 2)
        .build();
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    assert!(s.has_keyword(elves, Keyword::Trample));
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &GRIZZLY_BEARS,
        vec![],
        Payment::from_pool(),
    )));
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(plus_counters(&s, bears), 1);
    assert!(s.has_keyword(bears, Keyword::Haste));
    let s = resolve_top(&cast(
        &s,
        P0,
        &RALS_REINFORCEMENTS,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.stack.is_empty(), "tokens don't trigger it");
}

fn human() -> CardDefinition {
    CardDefinition::creature(
        OracleId::from_static("test-mom-g-human"),
        "Test Human",
        "{1}",
        &["Human"],
        1,
        1,
    )
}

/// Invasion of Ikoria: "When this Siege enters, search your library and/or
/// graveyard for a non-Human creature card with mana value X or less and put
/// it onto the battlefield. If you search your library this way, shuffle."
#[test]
fn invasion_of_ikoria_finds_a_non_human_creature_with_mana_value_x_or_less() {
    let s = Scenario::new()
        .hand(P0, &[INVASION_OF_IKORIA_ZILORTHA_APEX_OF_IKORIA])
        .library(P0, &[SERRA_ANGEL, GRIZZLY_BEARS, FOREST])
        .card_in_graveyard(P0, human())
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &INVASION_OF_IKORIA_ZILORTHA_APEX_OF_IKORIA,
        vec![],
        2,
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    // Library only: Serra Angel's mana value 5 is above X.
    let s = option(&s, P0, 0);
    let angel = find_in_library(&s, P0, &SERRA_ANGEL).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![angel]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
    let s = choose(&s, P0, vec![bears]);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

#[test]
fn invasion_of_ikoria_cant_take_a_human_from_the_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[INVASION_OF_IKORIA_ZILORTHA_APEX_OF_IKORIA])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .card_in_graveyard(P0, human())
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &INVASION_OF_IKORIA_ZILORTHA_APEX_OF_IKORIA,
        vec![],
        2,
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    let human_card = s
        .player(P0)
        .graveyard
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.name == "Test Human")
        .unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![human_card]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = choose(&s, P0, vec![bears]);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// Zilortha, Apex of Ikoria: "Reach. For each non-Human creature you
/// control, you may have that creature assign its combat damage as though it
/// weren't blocked."
#[test]
fn zilortha_lets_a_blocked_creature_assign_its_damage_to_the_player() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[INVASION_OF_IKORIA_ZILORTHA_APEX_OF_IKORIA])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[WALL_OF_AIR])
        .step(Step::DeclareAttackers)
        .build();
    let zilortha = s
        .find_on_battlefield(P0, &INVASION_OF_IKORIA_ZILORTHA_APEX_OF_IKORIA)
        .unwrap();
    assert!(s.has_keyword(zilortha, Keyword::Reach));
    assert_eq!(
        (s.power(zilortha), s.toughness(zilortha)),
        (Some(8), Some(8))
    );
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let wall = s.find_on_battlefield(P1, &WALL_OF_AIR).unwrap();
    let s = attack(&s, P0, &[bears], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P1, wall, bears);
    let s = advance_until(&s, |s| {
        s.pending.is_some() && !matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let Some(Decision::AssignCombatDamage {
        amount,
        as_though_unblocked: Some(to),
        ..
    }) = s.pending.clone()
    else {
        panic!(
            "expected the as-though-unblocked choice, got {:?}",
            s.pending
        );
    };
    let s = act(
        &s,
        GameAction::AssignCombatDamage {
            player: P0,
            assignment: vec![DamageAssignment { target: to, amount }],
        },
    );
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.object(wall).unwrap().damage, 0);
}

/// Invasion of Ixalan: "When this Siege enters, look at the top five cards of
/// your library. You may reveal a permanent card from among them and put it
/// into your hand. Put the rest on the bottom of your library in a random
/// order."
#[test]
fn invasion_of_ixalan_takes_a_permanent_from_the_top_five() {
    let s = Scenario::new()
        .hand(P0, &[INVASION_OF_IXALAN_BELLIGERENT_REGISAUR])
        .library(
            P0,
            &[
                LIGHTNING_BOLT,
                BEAR_CUB,
                LIGHTNING_BOLT,
                LIGHTNING_BOLT,
                LIGHTNING_BOLT,
                FOREST,
            ],
        )
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &INVASION_OF_IXALAN_BELLIGERENT_REGISAUR,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let cub = find_in_library(&s, P0, &BEAR_CUB).unwrap();
    let bolt = find_in_library(&s, P0, &LIGHTNING_BOLT).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![bolt]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "an instant isn't a permanent card"
    );
    let s = choose(&s, P0, vec![cub]);
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert_eq!(s.player(P0).library.len(), 5);
    assert_eq!(
        s.object(s.player(P0).library[0]).unwrap().card.oracle_id,
        Some(FOREST),
        "the sixth card wasn't looked at"
    );
}

/// Belligerent Regisaur: "Trample. Whenever you cast a spell, this creature
/// gains indestructible until end of turn."
#[test]
fn belligerent_regisaur_becomes_indestructible_when_you_cast_a_spell() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[INVASION_OF_IXALAN_BELLIGERENT_REGISAUR])
        .card_in_hand(P0, shock())
        .build();
    let regisaur = s
        .find_on_battlefield(P0, &INVASION_OF_IXALAN_BELLIGERENT_REGISAUR)
        .unwrap();
    assert!(!s.has_keyword(regisaur, Keyword::Indestructible));
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert!(s.has_keyword(regisaur, Keyword::Indestructible));
    assert!(s.has_keyword(regisaur, Keyword::Trample));
}

/// Invasion of Muraganda: "When this Siege enters, put a +1/+1 counter on
/// target creature you control. Then that creature fights up to one target
/// creature you don't control."
#[test]
fn invasion_of_muraganda_grows_a_creature_and_fights() {
    let s = Scenario::new()
        .hand(P0, &[INVASION_OF_MURAGANDA_PRIMORDIAL_PLASM])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 5)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &INVASION_OF_MURAGANDA_PRIMORDIAL_PLASM,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(
        &s,
        P0,
        vec![Target::Object(bears), Target::Object(cub)],
    ));
    assert_eq!(plus_counters(&s, bears), 1);
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    assert_eq!(s.object(bears).unwrap().damage, 2);
}

#[test]
fn invasion_of_muraganda_fights_nobody_with_no_second_target() {
    let s = Scenario::new()
        .hand(P0, &[INVASION_OF_MURAGANDA_PRIMORDIAL_PLASM])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 5)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &INVASION_OF_MURAGANDA_PRIMORDIAL_PLASM,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(
        &s,
        P0,
        vec![Target::Object(bears), Target::Unchosen],
    ));
    assert_eq!(plus_counters(&s, bears), 1);
}

/// Primordial Plasm: "At the beginning of combat on your turn, another
/// target creature gets +2/+2 and loses all abilities until end of turn."
#[test]
fn primordial_plasm_shrinks_an_creatures_abilities_at_combat() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[INVASION_OF_MURAGANDA_PRIMORDIAL_PLASM])
        .battlefield(P1, &[SERRA_ANGEL])
        .step(Step::PrecombatMain)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    assert_eq!((s.power(angel), s.toughness(angel)), (Some(6), Some(6)));
    assert!(!s.has_keyword(angel, Keyword::Flying));
    assert!(!s.has_keyword(angel, Keyword::Vigilance));
}

/// Invasion of Shandalar: "When this Siege enters, return up to three target
/// permanent cards from your graveyard to your hand."
#[test]
fn invasion_of_shandalar_returns_up_to_three_permanent_cards() {
    let s = Scenario::new()
        .hand(P0, &[INVASION_OF_SHANDALAR_LEYLINE_SURGE])
        .graveyard(P0, &[GRIZZLY_BEARS, FOREST, ORNITHOPTER, LIGHTNING_BOLT])
        .mana(P0, ManaType::Green, 5)
        .build();
    let take = |card: &OracleId| s.find_in_graveyard(P0, card).unwrap();
    let targets: Vec<Target> = [GRIZZLY_BEARS, FOREST, ORNITHOPTER]
        .iter()
        .map(|c| Target::Object(take(c)))
        .collect();
    let cast_it = resolve_top(&cast(
        &s,
        P0,
        &INVASION_OF_SHANDALAR_LEYLINE_SURGE,
        vec![],
        Payment::from_pool(),
    ));
    let bolt = Target::Object(take(&LIGHTNING_BOLT));
    assert!(
        apply(
            &cast_it,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![bolt]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "an instant isn't a permanent card"
    );
    let s = resolve_top(&choose_targets(&cast_it, P0, targets));
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert!(s.find_in_hand(P0, &ORNITHOPTER).is_some());
    assert!(s.find_in_graveyard(P0, &LIGHTNING_BOLT).is_some());
}

/// Leyline Surge: "At the beginning of your upkeep, you may put a permanent
/// card from your hand onto the battlefield."
#[test]
fn leyline_surge_puts_a_permanent_from_hand_onto_the_battlefield() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[INVASION_OF_SHANDALAR_LEYLINE_SURGE])
        .hand(P0, &[GRIZZLY_BEARS, LIGHTNING_BOLT])
        .active_player(P1)
        .step(Step::End)
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::Upkeep && !s.stack.is_empty());
    let s = resolve_top(&s);
    let bolt = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![bolt]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let s = choose(&s, P0, vec![bears]);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// Invasion of Zendikar: "When this Siege enters, search your library for up
/// to two basic land cards, put them onto the battlefield tapped, then
/// shuffle."
#[test]
fn invasion_of_zendikar_fetches_two_basic_lands_tapped() {
    let s = Scenario::new()
        .hand(P0, &[INVASION_OF_ZENDIKAR_AWAKENED_SKYCLAVE])
        .library(P0, &[FOREST, MOUNTAIN, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &INVASION_OF_ZENDIKAR_AWAKENED_SKYCLAVE,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let mountain = find_in_library(&s, P0, &MOUNTAIN).unwrap();
    let s = choose(&s, P0, vec![forest, mountain]);
    for card in [FOREST, MOUNTAIN] {
        let land = s.find_on_battlefield(P0, &card).unwrap();
        assert!(s.object(land).unwrap().tapped);
    }
    assert_eq!(s.player(P0).library.len(), 1);
}

/// Awakened Skyclave: "Vigilance, haste. As long as this creature is on the
/// battlefield, it's a land in addition to its other types. {T}: Add one
/// mana of any color."
#[test]
fn awakened_skyclave_is_a_creature_land_that_taps_for_any_color() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[INVASION_OF_ZENDIKAR_AWAKENED_SKYCLAVE])
        .build();
    let skyclave = s
        .find_on_battlefield(P0, &INVASION_OF_ZENDIKAR_AWAKENED_SKYCLAVE)
        .unwrap();
    let c = s.characteristics(skyclave).unwrap();
    assert!(c.is_creature() && c.types.contains(&CardType::Land));
    assert_eq!(
        (s.power(skyclave), s.toughness(skyclave)),
        (Some(4), Some(4))
    );
    assert!(s.has_keyword(skyclave, Keyword::Vigilance));
    assert!(s.has_keyword(skyclave, Keyword::Haste));
    let i = s
        .abilities_of(skyclave)
        .iter()
        .position(|a| matches!(a, Ability::Activated(a) if a.mana_ability))
        .unwrap();
    let s = activate_for_mana(&s, P0, skyclave, i, Payment::default(), ManaType::Blue).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Blue), 1);
}

fn hydra() -> CardDefinition {
    CardDefinition::creature(
        OracleId::from_static("test-mom-g-hydra"),
        "Test Hydra",
        "{1}",
        &["Hydra"],
        2,
        2,
    )
}

/// Polukranos Reborn: "Reach. {6}{W/P}: Transform Polukranos Reborn."
/// Polukranos, Engine of Ruin: "Whenever Polukranos or another nontoken Hydra
/// you control dies, create a 3/3 green and white Phyrexian Hydra creature
/// token with reach and a 3/3 green and white Phyrexian Hydra creature token
/// with lifelink."
#[test]
fn polukranos_transforms_and_leaves_two_hydra_tokens_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[POLUKRANOS_REBORN_POLUKRANOS_ENGINE_OF_RUIN])
        .mana(P0, ManaType::Colorless, 6)
        .card_in_hand(P0, shock())
        .build();
    let polukranos = s
        .find_on_battlefield(P0, &POLUKRANOS_REBORN_POLUKRANOS_ENGINE_OF_RUIN)
        .unwrap();
    assert!(s.has_keyword(polukranos, Keyword::Reach));
    let i = ability_index(&s, polukranos, "Transform Polukranos Reborn");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            polukranos,
            i,
            vec![],
            Payment {
                phyrexian_life: 1,
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert_eq!(face_name(&s, polukranos), "Polukranos, Engine of Ruin");
    assert_eq!(
        (s.power(polukranos), s.toughness(polukranos)),
        (Some(6), Some(6))
    );
    assert!(s.has_keyword(polukranos, Keyword::Lifelink));
}

#[test]
fn polukranos_dying_makes_a_reach_hydra_and_a_lifelink_hydra() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[POLUKRANOS_REBORN_POLUKRANOS_ENGINE_OF_RUIN])
        .card_in_hand(P0, destroyer())
        .build();
    let polukranos = s
        .find_on_battlefield(P0, &POLUKRANOS_REBORN_POLUKRANOS_ENGINE_OF_RUIN)
        .unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DESTROYER,
        vec![Target::Object(polukranos)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let hydras = token_named(&s, P0, "Phyrexian Hydra Token");
    assert_eq!(hydras.len(), 2);
    assert!(hydras.iter().any(|h| s.has_keyword(*h, Keyword::Reach)));
    assert!(hydras.iter().any(|h| s.has_keyword(*h, Keyword::Lifelink)));
    for h in hydras {
        assert_eq!((s.power(h), s.toughness(h)), (Some(3), Some(3)));
    }
}

#[test]
fn polukranos_triggers_for_another_nontoken_hydra_but_not_a_token_or_a_non_hydra() {
    let build = || {
        Scenario::new()
            .battlefield_transformed(P0, &[POLUKRANOS_REBORN_POLUKRANOS_ENGINE_OF_RUIN])
            .permanent(P0, hydra())
            .battlefield(P0, &[GRIZZLY_BEARS])
            .card_in_hand(P0, destroyer())
            .card_in_hand(P0, destroyer())
            .build()
    };
    let kill = |s: &GameState, target: ObjectId| {
        resolve_top(&resolve_top(&cast(
            s,
            P0,
            &DESTROYER,
            vec![Target::Object(target)],
            Payment::from_pool(),
        )))
    };
    let s = build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let after = kill(&s, bears);
    assert!(token_named(&after, P0, "Phyrexian Hydra Token").is_empty());
    let the_hydra = s
        .find_on_battlefield(P0, &OracleId::from_static("test-mom-g-hydra"))
        .unwrap();
    let after = kill(&s, the_hydra);
    let tokens = token_named(&after, P0, "Phyrexian Hydra Token");
    assert_eq!(tokens.len(), 2);
    // A token Hydra dying doesn't trigger it again.
    let after = kill(&after, tokens[0]);
    assert_eq!(token_named(&after, P0, "Phyrexian Hydra Token").len(), 1);
}

const DESTROYER: OracleId = OracleId::from_static("test-mom-g-destroyer");

/// "Test Destroyer" {0}: destroy target creature.
fn destroyer() -> CardDefinition {
    CardDefinition::instant(DESTROYER, "Test Destroyer", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::Destroy(Objects::Target(0)),
    )
}

/// Storm the Seedcore: "Distribute four +1/+1 counters among up to four
/// target creatures you control. Creatures you control gain vigilance and
/// trample until end of turn."
#[test]
fn storm_the_seedcore_distributes_counters_and_gives_vigilance_and_trample() {
    let s = Scenario::new()
        .hand(P0, &[STORM_THE_SEEDCORE])
        .battlefield(P0, &[GRIZZLY_BEARS, BEAR_CUB, LLANOWAR_ELVES])
        .mana(P0, ManaType::Green, 4)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &STORM_THE_SEEDCORE,
        // The division is the listing: a target named twice gets two.
        vec![
            Target::Object(bears),
            Target::Object(bears),
            Target::Object(cub),
            Target::Object(cub),
        ],
        Payment::from_pool(),
    ));
    assert_eq!(plus_counters(&s, bears), 2);
    assert_eq!(plus_counters(&s, cub), 2);
    assert_eq!(plus_counters(&s, elves), 0);
    for id in [bears, cub, elves] {
        assert!(s.has_keyword(id, Keyword::Vigilance));
        assert!(s.has_keyword(id, Keyword::Trample));
    }
}

/// Tandem Takedown: "Up to two target creatures you control each get +1/+0
/// until end of turn. They each deal damage equal to their power to another
/// target creature, planeswalker, or battle."
#[test]
fn tandem_takedown_has_both_creatures_deal_their_power() {
    let s = Scenario::new()
        .hand(P0, &[TANDEM_TAKEDOWN])
        .battlefield(P0, &[GRIZZLY_BEARS, BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Green, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TANDEM_TAKEDOWN,
        vec![
            Target::Object(bears),
            Target::Object(cub),
            Target::Object(angel),
        ],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(bears), Some(3));
    assert_eq!(s.power(cub), Some(3));
    assert!(
        s.find_on_battlefield(P1, &SERRA_ANGEL).is_none(),
        "3 + 3 damage kills the 4/4"
    );
    // Rule 120.4a: they deal it at the same time, one damage event.
    let dealt: Vec<i32> = s
        .history
        .this_turn
        .iter()
        .filter_map(|e| match e {
            GameEvent::RecipientDealtDamage {
                object: Some(o),
                amount,
                ..
            } if *o == angel => Some(*amount),
            _ => None,
        })
        .collect();
    assert_eq!(dealt, vec![6]);
}

#[test]
fn tandem_takedown_works_with_one_creature_and_refuses_a_shared_target() {
    let s = Scenario::new()
        .hand(P0, &[TANDEM_TAKEDOWN])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &TANDEM_TAKEDOWN,
            vec![
                Target::Object(bears),
                Target::Unchosen,
                Target::Object(bears)
            ],
            Payment::from_pool()
        )
        .is_err(),
        "another target"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &TANDEM_TAKEDOWN,
        vec![Target::Object(bears), Target::Unchosen, Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
}

/// Vengeant Earth: "Target creature or land you control becomes a 4/4
/// Elemental creature with haste in addition to its other types until end of
/// turn. It must be blocked this turn if able."
#[test]
fn vengeant_earth_animates_a_land() {
    let s = Scenario::new()
        .hand(P0, &[VENGEANT_EARTH])
        .battlefield(P0, &[FOREST])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 2)
        .build();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &VENGEANT_EARTH,
        vec![Target::Object(forest)],
        Payment::from_pool(),
    ));
    let c = s.characteristics(forest).unwrap();
    assert!(c.is_creature() && c.types.contains(&CardType::Land));
    assert!(c.has_subtype("Elemental") && c.has_subtype("Forest"));
    assert_eq!((s.power(forest), s.toughness(forest)), (Some(4), Some(4)));
    assert!(s.has_keyword(forest, Keyword::Haste));
    // It must be blocked if able: the Cub can't stay out of the block.
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[forest], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let r = apply(
        &s,
        GameAction::declare_blockers(P1, vec![]).build(),
        &ApplyFlags::NONE,
    );
    assert!(r.is_err(), "{cub:?} must block it");
}

/// Vorinclex: "Reach, trample. When Vorinclex enters, search your library for
/// up to two Forest cards, reveal them, put them into your hand, then
/// shuffle. {6}{G}{G}: Exile Vorinclex, then return it to the battlefield
/// transformed under its owner's control. Activate only as a sorcery."
#[test]
fn vorinclex_searches_for_two_forests() {
    let s = Scenario::new()
        .hand(P0, &[VORINCLEX_THE_GRAND_EVOLUTION])
        .library(P0, &[FOREST, MOUNTAIN, FOREST])
        .mana(P0, ManaType::Green, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &VORINCLEX_THE_GRAND_EVOLUTION,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let forests: Vec<ObjectId> = s
        .player(P0)
        .library
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().card.oracle_id.as_ref() == Some(&FOREST))
        .collect();
    let s = choose(&s, P0, forests);
    assert_eq!(s.player(P0).hand.len(), 2);
}

/// The Grand Evolution: "I — Mill ten cards. Put up to two creature cards
/// from among the milled cards onto the battlefield. II — Distribute seven
/// +1/+1 counters among any number of target creatures you control. III —
/// Until end of turn, creatures you control gain '{1}: This creature fights
/// target creature you don't control.' Exile this Saga, then return it to the
/// battlefield (front face up)."
#[test]
fn vorinclex_transforms_into_the_grand_evolution_and_runs_its_chapters() {
    let s = Scenario::new()
        .battlefield(P0, &[VORINCLEX_THE_GRAND_EVOLUTION])
        .library(
            P0,
            &[
                GRIZZLY_BEARS,
                FOREST,
                BEAR_CUB,
                FOREST,
                FOREST,
                FOREST,
                FOREST,
                FOREST,
                FOREST,
                FOREST,
                MOUNTAIN,
            ],
        )
        .mana(P0, ManaType::Green, 8)
        .build();
    let vorinclex = s
        .find_on_battlefield(P0, &VORINCLEX_THE_GRAND_EVOLUTION)
        .unwrap();
    let i = ability_index(&s, vorinclex, "Exile Vorinclex");
    let s = resolve_top(&activate(&s, P0, vorinclex, i, vec![], Payment::from_pool()).unwrap());
    let saga = s
        .find_on_battlefield(P0, &VORINCLEX_THE_GRAND_EVOLUTION)
        .unwrap();
    assert_eq!(face_name(&s, saga), "The Grand Evolution");
    // Chapter I triggered as it entered: mill ten, then up to two creatures.
    let s = resolve_top(&s);
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let s = choose(&s, P0, vec![bears, cub]);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
}

/// Wrenn and Realmbreaker: "Lands you control have '{T}: Add one mana of any
/// color.'"
#[test]
fn wrenn_and_realmbreaker_makes_lands_tap_for_any_color() {
    let s = Scenario::new()
        .battlefield(P0, &[WRENN_AND_REALMBREAKER, MOUNTAIN])
        .battlefield(P1, &[FOREST])
        .build();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let i = s
        .abilities_of(mountain)
        .iter()
        .enumerate()
        .filter(|(_, a)| matches!(a, Ability::Activated(a) if a.mana_ability))
        .map(|(i, _)| i)
        .next_back()
        .unwrap();
    let s2 = activate_for_mana(&s, P0, mountain, i, Payment::default(), ManaType::Blue).unwrap();
    assert_eq!(s2.player(P0).mana_pool.get(ManaType::Blue), 1);
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    assert_eq!(
        s.abilities_of(forest)
            .iter()
            .filter(|a| matches!(a, Ability::Activated(a) if a.mana_ability))
            .count(),
        1,
        "only your lands"
    );
}

/// Wrenn and Realmbreaker +1: "Up to one target land you control becomes a
/// 3/3 Elemental creature with vigilance, hexproof, and haste until your next
/// turn. It's still a land."
#[test]
fn wrenn_and_realmbreaker_plus_one_animates_a_land() {
    let s = Scenario::new()
        .battlefield(P0, &[WRENN_AND_REALMBREAKER, MOUNTAIN])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let wrenn = s.find_on_battlefield(P0, &WRENN_AND_REALMBREAKER).unwrap();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let i = ability_index(&s, wrenn, "+1:");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            wrenn,
            i,
            vec![Target::Object(mountain)],
            Payment::default(),
        )
        .unwrap(),
    );
    let c = s.characteristics(mountain).unwrap();
    assert!(c.is_creature() && c.types.contains(&CardType::Land));
    assert_eq!(
        (s.power(mountain), s.toughness(mountain)),
        (Some(3), Some(3))
    );
    for k in [Keyword::Vigilance, Keyword::Hexproof, Keyword::Haste] {
        assert!(s.has_keyword(mountain, k), "{k:?}");
    }
    // Until your next turn.
    let s = advance_until(&s, |s| s.turn.number >= 3 && s.turn.step == Step::Upkeep);
    assert!(!s.characteristics(mountain).unwrap().is_creature());
}

/// Wrenn and Realmbreaker −2: "Mill three cards. You may put a permanent card
/// from among the milled cards into your hand."
#[test]
fn wrenn_and_realmbreaker_minus_two_mills_and_takes_a_permanent() {
    let s = Scenario::new()
        .battlefield(P0, &[WRENN_AND_REALMBREAKER])
        .library(P0, &[LIGHTNING_BOLT, BEAR_CUB, FOREST])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .build();
    let wrenn = s.find_on_battlefield(P0, &WRENN_AND_REALMBREAKER).unwrap();
    let i = ability_index(&s, wrenn, "−2:");
    let s = resolve_top(&activate(&s, P0, wrenn, i, vec![], Payment::default()).unwrap());
    assert_eq!(s.player(P0).graveyard.len(), 4);
    let old = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![old]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "only the milled cards"
    );
    let cub = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let s = choose(&s, P0, vec![cub]);
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
}

/// Wrenn and Realmbreaker −7: "You get an emblem with 'You may play lands and
/// cast permanent spells from your graveyard.'"
#[test]
fn wrenn_and_realmbreaker_minus_seven_lets_you_play_from_the_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[WRENN_AND_REALMBREAKER])
        .counters(P0, &WRENN_AND_REALMBREAKER, CounterKind::Loyalty, 3)
        .graveyard(P0, &[GRIZZLY_BEARS, FOREST, LIGHTNING_BOLT])
        .mana(P0, ManaType::Green, 2)
        .build();
    let wrenn = s.find_on_battlefield(P0, &WRENN_AND_REALMBREAKER).unwrap();
    let i = ability_index(&s, wrenn, "−7:");
    let s = resolve_top(&activate(&s, P0, wrenn, i, vec![], Payment::default()).unwrap());
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    assert!(cast_from(&s, P0, bears, vec![], Payment::from_pool()).is_ok());
    assert!(cast_from(&s, P0, bolt, vec![Target::Player(P1)], Payment::from_pool()).is_err());
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let s = act(&s, GameAction::play_land(P0, forest).build());
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
}

/// The Grand Evolution chapter II ("Distribute seven +1/+1 counters among
/// any number of target creatures you control") and chapter III (creatures
/// gain "{1}: This creature fights target creature you don't control";
/// exile the Saga, then return it front face up as Vorinclex).
#[test]
fn the_grand_evolution_chapters_two_and_three() {
    let build = |lore: u32| {
        Scenario::new()
            .battlefield_transformed(P0, &[VORINCLEX_THE_GRAND_EVOLUTION])
            .battlefield(P0, &[GRIZZLY_BEARS, FOREST])
            .battlefield(P1, &[BEAR_CUB])
            .counters(
                P0,
                &VORINCLEX_THE_GRAND_EVOLUTION,
                CounterKind::lore(),
                lore,
            )
            .active_player(P1)
            .step(Step::End)
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build()
    };
    // Chapter II: seven counters on the Bears.
    let s = build(0);
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears); 7]));
    assert_eq!(plus_counters(&s, bears), 7);

    // Chapter III: fight ability, then the Saga returns as Vorinclex.
    let s = build(1);
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = resolve_top(&s);
    let vorinclex = s
        .find_on_battlefield(P0, &VORINCLEX_THE_GRAND_EVOLUTION)
        .unwrap();
    assert_eq!(face_name(&s, vorinclex), "Vorinclex");
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let i = ability_index(&s, bears, "fights target creature");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            bears,
            i,
            vec![Target::Object(cub)],
            Payment::tap(&[forest]),
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
}
