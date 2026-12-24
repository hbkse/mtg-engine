//! Behaviour tests for the blue Ikoria: Lair of Behemoths (IKO) cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn count(s: &GameState, p: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == p && o.card.name == name)
        .count()
}

fn cycle(s: &GameState, card: &OracleId) -> GameState {
    let id = s.find_in_hand(P0, card).unwrap();
    let i = ability_index(s, id, "cycling");
    let s = activate(s, P0, id, i, vec![], Payment::from_pool()).unwrap();
    settle(&s)
}

/// Avian Oddity: flying; cycling puts a flying counter on a creature you control.
#[test]
fn avian_oddity_gives_a_flying_counter_when_cycled() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[AVIAN_ODDITY])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let id = s.find_in_hand(P0, &AVIAN_ODDITY).unwrap();
    let i = ability_index(&s, id, "cycling");
    let s = activate(&s, P0, id, i, vec![], Payment::from_pool()).unwrap();
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    let s = settle(&s);
    assert!(s.has_keyword(bears, Keyword::Flying));
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Boon of the Wish-Giver: draw four; cycling {1}.
#[test]
fn boon_of_the_wish_giver_draws_four() {
    let s = Scenario::new()
        .hand(P0, &[BOON_OF_THE_WISH_GIVER])
        .library(P0, &[FOREST, FOREST, FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BOON_OF_THE_WISH_GIVER,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), 4);
}

/// Crystacean: a 1/6 with flash.
#[test]
fn crystacean_has_flash() {
    let s = Scenario::new()
        .step(Step::BeginningOfCombat)
        .hand(P0, &[CRYSTACEAN])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &CRYSTACEAN, vec![], Payment::from_pool()));
    let c = s.find_on_battlefield(P0, &CRYSTACEAN).unwrap();
    assert_eq!((s.power(c), s.toughness(c)), (Some(1), Some(6)));
}

/// Escape Protocol: pay {1} when you cycle to flicker an artifact or creature you control.
#[test]
fn escape_protocol_flickers_when_you_pay() {
    let s = Scenario::new()
        .battlefield(P0, &[ESCAPE_PROTOCOL, GRIZZLY_BEARS])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
        .hand(P0, &[BOON_OF_THE_WISH_GIVER])
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let id = s.find_in_hand(P0, &BOON_OF_THE_WISH_GIVER).unwrap();
    let i = ability_index(&s, id, "cycling");
    let cycled = activate(&s, P0, id, i, vec![], Payment::from_pool()).unwrap();
    let paid = resolve_top(&cycled);
    let paid = pay(&paid, P0, Some(Payment::from_pool()));
    let paid = choose_targets(&paid, P0, vec![Target::Object(bears)]);
    let paid = settle(&paid);
    let back = paid.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(paid.power(back), Some(2), "it returned without its counter");
    let declined = resolve_top(&cycled);
    let declined = pay(&declined, P0, None);
    let declined = settle(&declined);
    assert_eq!(
        declined.power(declined.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap()),
        Some(3)
    );
}

/// Facet Reader: {1},{T}: loot.
#[test]
fn facet_reader_loots() {
    let s = Scenario::new()
        .battlefield(P0, &[FACET_READER])
        .hand(P0, &[FOREST])
        .library(P0, &[MOUNTAIN, MOUNTAIN])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let f = s.find_on_battlefield(P0, &FACET_READER).unwrap();
    let i = ability_index(&s, f, "Draw a card");
    let s = resolve_top(&activate(&s, P0, f, i, vec![], Payment::from_pool()).unwrap());
    let hand = s.player(P0).hand.clone();
    let s = choose(&s, P0, vec![hand[0]]);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P0).graveyard.len(), 1);
}

/// Frostveil Ambush: tap up to two creatures, which stay tapped through their next untap step.
#[test]
fn frostveil_ambush_freezes_up_to_two_creatures() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS, GRIZZLY_BEARS])
        .hand(P0, &[FROSTVEIL_AMBUSH])
        .library(P0, &[FOREST, FOREST])
        .library(P1, &[FOREST, FOREST])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let bears = s.find_all_on_battlefield(P1, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &FROSTVEIL_AMBUSH,
        bears.iter().map(|b| Target::Object(*b)).collect(),
        Payment::from_pool(),
    ));
    assert!(bears.iter().all(|b| s.object(*b).unwrap().tapped));
    let s = advance_until(&s, |n| {
        n.turn.active_player == P1 && n.turn.step == Step::PrecombatMain
    });
    assert!(
        bears.iter().all(|b| s.object(*b).unwrap().tapped),
        "didn't untap"
    );
}

/// Glimmerbell: flying; {1}{U}: untap.
#[test]
fn glimmerbell_untaps() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[GLIMMERBELL])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let g = s.find_on_battlefield(P0, &GLIMMERBELL).unwrap();
    assert!(s.has_keyword(g, Keyword::Flying));
    let i = ability_index(&s, g, "Untap this creature");
    let s = resolve_top(&activate(&s, P0, g, i, vec![], Payment::from_pool()).unwrap());
    assert!(!s.object(g).unwrap().tapped);
}

/// Gust of Wind: bounce a nonland permanent you don't control and draw; cheaper with a flier.
#[test]
fn gust_of_wind_is_cheaper_with_a_flier() {
    let build = |flier: bool| {
        let mut b = Scenario::new()
            .battlefield(P1, &[GRIZZLY_BEARS, FOREST])
            .hand(P0, &[GUST_OF_WIND])
            .library(P0, &[FOREST])
            .mana(P0, ManaType::Blue, 1)
            .mana(P0, ManaType::Colorless, 1);
        if flier {
            b = b.battlefield(P0, &[GLIMMERBELL]);
        }
        b.build()
    };
    let s = build(false);
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &GUST_OF_WIND,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = build(true);
    assert!(
        try_cast(
            &s,
            P0,
            &GUST_OF_WIND,
            vec![Target::Object(forest)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &GUST_OF_WIND,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Hampering Snare: -2/-0 to your opponents' creatures.
#[test]
fn hampering_snare_shrinks_the_opposing_team() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[HAMPERING_SNARE])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &HAMPERING_SNARE,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(theirs), Some(0));
    assert_eq!(s.power(mine), Some(2));
}

/// Keep Safe: counters a spell that targets a permanent you control, and draws.
#[test]
fn keep_safe_counters_a_spell_aimed_at_your_permanent() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P1, &[SHOCK, SHOCK])
        .hand(P0, &[KEEP_SAFE])
        .library(P0, &[FOREST])
        .mana(P1, ManaType::Red, 2)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let at_face = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let face_spell = spell_at(&at_face, 0);
    let at_face = act(&at_face, GameAction::pass(P1));
    assert!(
        try_cast(
            &at_face,
            P0,
            &KEEP_SAFE,
            vec![Target::Object(face_spell)],
            Payment::from_pool()
        )
        .is_err()
    );
    let aimed = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let spell = spell_at(&aimed, 0);
    let aimed = act(&aimed, GameAction::pass(P1));
    let aimed = cast(
        &aimed,
        P0,
        &KEEP_SAFE,
        vec![Target::Object(spell)],
        Payment::from_pool(),
    );
    let aimed = settle(&aimed);
    assert!(aimed.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(aimed.find_in_hand(P0, &FOREST).is_some());
}

/// Mystic Subdual: flash Aura; -2/-0 and loses all abilities.
#[test]
fn mystic_subdual_shrinks_and_silences() {
    let s = Scenario::new()
        .battlefield(P1, &[LUMINOUS_BROODMOTH])
        .hand(P0, &[MYSTIC_SUBDUAL])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let m = s.find_on_battlefield(P1, &LUMINOUS_BROODMOTH).unwrap();
    assert!(s.has_keyword(m, Keyword::Flying));
    let s = resolve_top(&cast(
        &s,
        P0,
        &MYSTIC_SUBDUAL,
        vec![Target::Object(m)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(m), s.toughness(m)), (Some(1), Some(4)));
    assert!(!s.has_keyword(m, Keyword::Flying));
}

/// Mythos of Illuna: a token copy of a permanent; with {R}{G} the copy fights on entering.
#[test]
fn mythos_of_illuna_copies_a_permanent() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[MYTHOS_OF_ILLUNA])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MYTHOS_OF_ILLUNA,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(count(&s, P0, "Grizzly Bears"), 1);
    assert_eq!(count(&s, P1, "Grizzly Bears"), 1, "the original stays");
}

#[test]
fn mythos_of_illuna_with_red_and_green_fights() {
    let s = Scenario::new()
        .battlefield(P0, &[AKOUM_WARRIOR_AKOUM_TEETH])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[MYTHOS_OF_ILLUNA])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .build();
    let warrior = s
        .find_on_battlefield(P0, &AKOUM_WARRIOR_AKOUM_TEETH)
        .unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MYTHOS_OF_ILLUNA,
        vec![Target::Object(warrior)],
        Payment::from_pool(),
    ));
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Object(bears)])
    } else {
        s
    };
    let s = settle(&s);
    assert_eq!(count(&s, P0, "Akoum Warrior"), 2);
    assert!(
        s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none(),
        "the copy fought and won"
    );
}

/// Neutralize: counter target spell; cycling {2}.
#[test]
fn neutralize_counters_a_spell() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[NEUTRALIZE])
        .mana(P1, ManaType::Green, 2)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = cast(&s, P1, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let spell = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P1));
    let s = settle(&cast(
        &s,
        P0,
        &NEUTRALIZE,
        vec![Target::Object(spell)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    let c = Scenario::new()
        .hand(P0, &[NEUTRALIZE])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    assert!(cycle(&c, &NEUTRALIZE).find_in_hand(P0, &FOREST).is_some());
}

/// Of One Mind: costs {2} less with a Human and a non-Human.
#[test]
fn of_one_mind_needs_a_human_and_a_non_human() {
    let build = |others: &[OracleId]| {
        Scenario::new()
            .battlefield(P0, others)
            .hand(P0, &[OF_ONE_MIND])
            .library(P0, &[FOREST, FOREST])
            .mana(P0, ManaType::Blue, 1)
            .build()
    };
    for (others, ok) in [
        (vec![CHECKPOINT_OFFICER], false),
        (vec![GRIZZLY_BEARS], false),
        (vec![CHECKPOINT_OFFICER, GRIZZLY_BEARS], true),
    ] {
        let s = build(&others);
        let r = try_cast(&s, P0, &OF_ONE_MIND, vec![], Payment::from_pool());
        assert_eq!(r.is_ok(), ok, "{others:?}");
    }
    let s = resolve_top(&cast(
        &build(&[CHECKPOINT_OFFICER, GRIZZLY_BEARS]),
        P0,
        &OF_ONE_MIND,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), 2);
}

/// Ominous Seas: counts draws; eight make an 8/8 Kraken.
#[test]
fn ominous_seas_makes_a_kraken_after_eight_draws() {
    let foreshadow = CounterKind::Named("foreshadow".into());
    let s = Scenario::new()
        .battlefield(P0, &[OMINOUS_SEAS])
        .hand(P0, &[BOON_OF_THE_WISH_GIVER])
        .library(P0, &[FOREST, FOREST, FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let seas = s.find_on_battlefield(P0, &OMINOUS_SEAS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &BOON_OF_THE_WISH_GIVER,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(seas).unwrap().counter(&foreshadow), 4);
    let full = Scenario::new()
        .battlefield(P0, &[OMINOUS_SEAS])
        .counters(P0, &OMINOUS_SEAS, foreshadow.clone(), 8)
        .build();
    let seas = full.find_on_battlefield(P0, &OMINOUS_SEAS).unwrap();
    let i = ability_index(&full, seas, "Create an 8/8");
    let full = resolve_top(&activate(&full, P0, seas, i, vec![], Payment::default()).unwrap());
    let kraken = full.find_on_battlefield_named(P0, "Kraken Token").unwrap();
    assert_eq!(
        (full.power(kraken), full.toughness(kraken)),
        (Some(8), Some(8))
    );
    assert_eq!(full.object(seas).unwrap().counter(&foreshadow), 0);
}

/// Phase Dolphin: another attacking creature can't be blocked.
#[test]
fn phase_dolphin_makes_another_attacker_unblockable() {
    let s = Scenario::new()
        .battlefield(P0, &[PHASE_DOLPHIN, GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let dolphin = s.find_on_battlefield(P0, &PHASE_DOLPHIN).unwrap();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let blocker = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = advance_until(&s, |n| {
        matches!(n.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[dolphin, mine], P1);
    let s = choose_targets(&s, P0, vec![Target::Object(mine)]);
    let s = settle(&s);
    let s = advance_until(&s, |n| {
        matches!(n.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker,
                    attacker: mine
                }]
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
    assert!(
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker,
                    attacker: dolphin
                }]
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_ok()
    );
}

/// Reconnaissance Mission: may draw when a creature you control deals combat damage to a player.
#[test]
fn reconnaissance_mission_draws_on_combat_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[RECONNAISSANCE_MISSION, GRIZZLY_BEARS])
        .library(P0, &[FOREST, FOREST])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = advance_until(&s, |n| {
        matches!(n.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bears], P1);
    let s = advance_until(&s, |n| {
        n.turn.step == Step::CombatDamage && n.priority.is_some()
    });
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Shark Typhoon: sharks for noncreature spells, and X sharks when cycled.
#[test]
fn shark_typhoon_makes_sharks() {
    let s = Scenario::new()
        .battlefield(P0, &[SHARK_TYPHOON])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let shark = s.find_on_battlefield_named(P0, "Shark Token").unwrap();
    assert_eq!((s.power(shark), s.toughness(shark)), (Some(1), Some(1)));
    assert!(s.has_keyword(shark, Keyword::Flying));
}

#[test]
fn shark_typhoon_cycled_for_x_makes_an_x_x_shark() {
    let s = Scenario::new()
        .hand(P0, &[SHARK_TYPHOON])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let id = s.find_in_hand(P0, &SHARK_TYPHOON).unwrap();
    let i = ability_index(&s, id, "cycling");
    let s = settle(&activate_x(&s, P0, id, i, vec![], Payment::from_pool(), 3).unwrap());
    let shark = s.find_on_battlefield_named(P0, "Shark Token").unwrap();
    assert_eq!((s.power(shark), s.toughness(shark)), (Some(3), Some(3)));
}

/// Startling Development: until end of turn, a blue Serpent 4/4.
#[test]
fn startling_development_makes_a_blue_serpent() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[STARTLING_DEVELOPMENT])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &STARTLING_DEVELOPMENT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(4), Some(4)));
    let c = s.characteristics(bears).unwrap();
    assert!(c.has_subtype("Serpent") && !c.has_subtype("Bear"));
    assert_eq!(c.colors, vec![Color::Blue]);
}

/// Wingspan Mentor: a flying counter on a non-Human; counters on creatures with flying.
#[test]
fn wingspan_mentor_grants_and_rewards_flying() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, CHECKPOINT_OFFICER])
        .hand(P0, &[WINGSPAN_MENTOR])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let human = s.find_on_battlefield(P0, &CHECKPOINT_OFFICER).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &WINGSPAN_MENTOR,
        vec![],
        Payment::from_pool(),
    ));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(human)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    let s = settle(&s);
    assert!(s.has_keyword(bears, Keyword::Flying));
    let s = Scenario::new()
        .battlefield(P0, &[WINGSPAN_MENTOR, GRIZZLY_BEARS, CHECKPOINT_OFFICER])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::Named("flying".into()), 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let m = s.find_on_battlefield(P0, &WINGSPAN_MENTOR).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let human = s.find_on_battlefield(P0, &CHECKPOINT_OFFICER).unwrap();
    let i = ability_index(&s, m, "Put a +1/+1 counter");
    let s = resolve_top(&activate(&s, P0, m, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(bears), Some(3));
    assert_eq!(s.power(human), Some(1));
}

/// "This creature enters with your choice of ..." (rules 614.1c, 614.12).
#[test]
fn wingfold_pteron_enters_with_the_chosen_counter() {
    let s = Scenario::new()
        .hand(P0, &[WINGFOLD_PTERON])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &WINGFOLD_PTERON,
        vec![],
        Payment::from_pool(),
    ));
    let s = option(&s, P0, 0);
    assert!(s.pending.is_none());
    let id = s.find_on_battlefield(P0, &WINGFOLD_PTERON).unwrap();
    assert!(s.has_keyword(id, Keyword::Flying));
    assert!(!s.has_keyword(id, Keyword::Hexproof));
}

/// Archipelagore, the second to mutate: up to two target creatures are
/// tapped and stay so through their controller's next untap step.
#[test]
fn archipelagore_taps_as_many_as_it_has_mutated() {
    let sc = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL, LLANOWAR_ELVES])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .hand(P0, &[ARCHIPELAGORE]);
    let (s, id) = mutate_onto_bear(sc, &DREAMTAIL_HERON, &GRIZZLY_BEARS, true);
    let s = mutate(&settle(&s), P0, &ARCHIPELAGORE, id, true);
    // Its trigger and Dreamtail Heron's: only Archipelagore's has targets.
    let (angel, elves) = (bf(&s, P1, &SERRA_ANGEL), bf(&s, P1, &LLANOWAR_ELVES));
    let targets = vec![Target::Object(angel), Target::Object(elves)];
    let s = settle(&choose_targets(&s, P0, targets));
    assert_eq!(pt(&s, id), (7, 7));
    assert!(s.object(angel).unwrap().tapped && s.object(elves).unwrap().tapped);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::Draw
    });
    assert!(s.object(angel).unwrap().tapped && s.object(elves).unwrap().tapped);
}

/// Having mutated once, Archipelagore can't choose two.
#[test]
fn archipelagore_chooses_one_the_first_time() {
    let sc = Scenario::new().battlefield(P1, &[SERRA_ANGEL, LLANOWAR_ELVES]);
    let (s, _) = mutate_onto_bear(sc, &ARCHIPELAGORE, &GRIZZLY_BEARS, true);
    let both = vec![
        Target::Object(bf(&s, P1, &SERRA_ANGEL)),
        Target::Object(bf(&s, P1, &LLANOWAR_ELVES)),
    ];
    let action = GameAction::ChooseTargets {
        player: P0,
        targets: both.clone(),
    };
    assert!(apply(&s, action, &ApplyFlags::NONE).is_err());
    let s = settle(&choose_targets(&s, P0, both[..1].to_vec()));
    assert_eq!(s.permanents().filter(|o| o.tapped).count(), 1);
}

/// Dreamtail Heron draws a card.
#[test]
fn dreamtail_heron_draws() {
    let sc = Scenario::new().unknown_library(P0, 2);
    let (s, id) = mutate_onto_bear(sc, &DREAMTAIL_HERON, &GRIZZLY_BEARS, true);
    let s = settle(&s);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert!(s.has_keyword(id, Keyword::Flying));
}

/// Pollywog Symbiote: a creature spell with mutate costs {1} less whatever
/// it's cast for, and loots; one without does neither.
#[test]
fn pollywog_symbiote_helps_creatures_with_mutate() {
    let setup = |colorless: u32| {
        Scenario::new()
            .battlefield(P0, &[POLLYWOG_SYMBIOTE])
            .hand(P0, &[DREAMTAIL_HERON, LLANOWAR_ELVES])
            .unknown_library(P0, 3)
            .mana(P0, ManaType::Blue, 1)
            .mana(P0, ManaType::Green, 1)
            .mana(P0, ManaType::Colorless, colorless)
            .build()
    };
    // {4}{U} for {3}{U}.
    let s = cast(
        &setup(3),
        P0,
        &DREAMTAIL_HERON,
        vec![],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2, "the trigger is above the spell");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 2);
    let elves = s.find_in_hand(P0, &LLANOWAR_ELVES).unwrap();
    let s = settle(&choose(&s, P0, vec![elves]));
    assert_eq!(count(&s, P0, "Dreamtail Heron"), 1);
    // Mutate {3}{U} for {2}{U}, onto the Symbiote itself.
    let s = setup(2);
    let s = cast_mutating(&s, P0, &DREAMTAIL_HERON, bf(&s, P0, &POLLYWOG_SYMBIOTE));
    assert_eq!(s.stack.len(), 2);
    let s = cast(&setup(0), P0, &LLANOWAR_ELVES, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1, "no mutate, no trigger");
}

/// Pouncing Shoreshark on the opponent's turn: "you may return target
/// creature an opponent controls".
#[test]
fn pouncing_shoreshark_may_bounce_with_flash() {
    let s = plenty(
        Scenario::new()
            .active_player(P1)
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[SERRA_ANGEL])
            .hand(P0, &[POUNCING_SHORESHARK]),
        P0,
    )
    .build();
    let s = act(&s, GameAction::pass(P1));
    let bear = bf(&s, P0, &GRIZZLY_BEARS);
    let s = mutate(&s, P0, &POUNCING_SHORESHARK, bear, true);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let asked = settle(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    let s = settle(&option(&asked, P0, 1));
    assert!(s.find_in_hand(P1, &SERRA_ANGEL).is_some());
    let s = settle(&option(&asked, P0, 0));
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
}

/// Sea-Dasher Octopus under an attacking bear, before damage: the bear draws
/// a card when it connects.
#[test]
fn sea_dasher_octopus_draws_from_under_an_attacker() {
    let s = plenty(
        Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[GRIZZLY_BEARS])
            .hand(P0, &[SEA_DASHER_OCTOPUS])
            .unknown_library(P0, 3),
        P0,
    )
    .build();
    let bear = bf(&s, P0, &GRIZZLY_BEARS);
    let s = attack(&s, P0, &[bear], P1);
    let s = mutate(&s, P0, &SEA_DASHER_OCTOPUS, bear, false);
    let s = settle(&advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    }));
    assert_eq!(s.player(P1).life, 18, "still attacking, still 2/2");
    assert_eq!(s.player(P0).hand.len(), 1);
}
