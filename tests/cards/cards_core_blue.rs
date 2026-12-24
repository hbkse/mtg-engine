//! Behaviour tests for blue cards of the core sets (Alpha to Core Set 2021).
//! Each test checks the card against its oracle text (quoted in its file in
//! the card store, `crates/cards/sets/`).

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

fn top_of_library(s: &GameState, p: PlayerId) -> Option<OracleId> {
    s.player(p)
        .library
        .first()
        .and_then(|id| s.object(*id))
        .and_then(|o| o.card.oracle_id.clone())
}

fn bottom_of_library(s: &GameState, p: PlayerId) -> Option<OracleId> {
    s.player(p)
        .library
        .last()
        .and_then(|id| s.object(*id))
        .and_then(|o| o.card.oracle_id.clone())
}

fn owner_chooses_top_or_bottom(s: &GameState, owner: PlayerId) -> bool {
    matches!(
        s.pending,
        Some(Decision::EffectChoice {
            player,
            choice: EffectChoice::TopOrBottom { .. },
            ..
        }) if player == owner
    )
}

/// "When this Aura enters, untap enchanted creature. You control enchanted
/// creature. When enchanted creature dies, return that card to the
/// battlefield under its owner's control."
#[test]
fn abduction_steals_and_untaps_and_returns_the_creature_to_its_owner_when_it_dies() {
    let s = Scenario::new()
        .hand(P0, &[ABDUCTION, LIGHTNING_BOLT])
        .battlefield_tapped(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Blue, 4)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = cast(
        &s,
        P0,
        &ABDUCTION,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    // The untap trigger.
    let s = resolve_top(&s);
    let bear = s
        .find_on_battlefield(P0, &BEAR_CUB)
        .expect("P0 controls it");
    assert!(
        !s.object(bear).unwrap().tapped,
        "untapped as the Aura entered"
    );

    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    // The dies trigger.
    let s = resolve_top(&s);
    assert!(
        s.find_on_battlefield(P1, &BEAR_CUB).is_some(),
        "back under its owner's control"
    );
    assert!(s.find_in_graveyard(P0, &ABDUCTION).is_some());
}

/// "When this creature enters, you may put an Aura card from your hand onto
/// the battlefield attached to this creature."
#[test]
fn academy_researchers_puts_an_aura_from_hand_onto_itself() {
    let s = Scenario::new()
        .hand(P0, &[ACADEMY_RESEARCHERS, PACIFISM])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = cast(&s, P0, &ACADEMY_RESEARCHERS, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let s = resolve_top(&s);
    let pacifism = s.find_in_hand(P0, &PACIFISM).unwrap();
    let s = choose(&s, P0, vec![pacifism]);
    let researchers = s.find_on_battlefield(P0, &ACADEMY_RESEARCHERS).unwrap();
    let aura = s
        .find_on_battlefield(P0, &PACIFISM)
        .expect("Pacifism entered");
    assert_eq!(s.object(aura).unwrap().attached_to, Some(researchers));
}

/// "This creature has flying as long as you control an artifact."
#[test]
fn aeronaut_tinkerer_flies_only_with_an_artifact() {
    let s = Scenario::new()
        .battlefield(P0, &[AERONAUT_TINKERER])
        .build();
    let tinkerer = s.find_on_battlefield(P0, &AERONAUT_TINKERER).unwrap();
    assert!(!s.has_keyword(tinkerer, Keyword::Flying));

    let s = Scenario::new()
        .battlefield(P0, &[AERONAUT_TINKERER, GILDED_LOTUS])
        .build();
    let tinkerer = s.find_on_battlefield(P0, &AERONAUT_TINKERER).unwrap();
    assert!(s.has_keyword(tinkerer, Keyword::Flying));

    // An opponent's artifact doesn't count.
    let s = Scenario::new()
        .battlefield(P0, &[AERONAUT_TINKERER])
        .battlefield(P1, &[GILDED_LOTUS])
        .build();
    let tinkerer = s.find_on_battlefield(P0, &AERONAUT_TINKERER).unwrap();
    assert!(!s.has_keyword(tinkerer, Keyword::Flying));
}

/// "When this creature enters, return target creature to its owner's hand."
#[test]
fn aether_adept_bounces_a_creature_on_entering() {
    let s = Scenario::new()
        .hand(P0, &[AETHER_ADEPT])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(&s, P0, &AETHER_ADEPT, vec![], Payment::from_pool()));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert!(s.find_in_hand(P1, &SERRA_ANGEL).is_some());
}

/// "Choose target spell or permanent that's red or green. Its owner puts it
/// on their choice of the top or bottom of their library."
#[test]
fn aether_gust_tucks_a_red_or_green_spell_or_permanent() {
    // A green permanent, to the top.
    let s = Scenario::new()
        .hand(P0, &[AETHER_GUST])
        .battlefield(P1, &[BEAR_CUB])
        .library(P1, &[ISLAND, ISLAND])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &AETHER_GUST,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert!(owner_chooses_top_or_bottom(&s, P1));
    let s = option(&s, P1, 0);
    assert_eq!(top_of_library(&s, P1), Some(BEAR_CUB));

    // A red spell on the stack, to the bottom (the verify item: a spell put
    // into its owner's library).
    let s = Scenario::new()
        .hand(P0, &[AETHER_GUST])
        .hand(P1, &[LIGHTNING_BOLT])
        .library(P1, &[ISLAND, ISLAND])
        .mana(P0, ManaType::Blue, 2)
        .mana(P1, ManaType::Red, 1)
        .active_player(P1)
        .build();
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let bolt = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P1));
    let s = cast(
        &s,
        P0,
        &AETHER_GUST,
        vec![Target::Object(bolt)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert!(owner_chooses_top_or_bottom(&s, P1));
    let s = option(&s, P1, 1);
    assert!(s.stack.is_empty(), "the bolt left the stack");
    assert_eq!(bottom_of_library(&s, P1), Some(LIGHTNING_BOLT));
    assert_eq!(s.player(P0).life, 20);

    // Neither red nor green: not a legal target.
    let s = Scenario::new()
        .hand(P0, &[AETHER_GUST])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &AETHER_GUST,
            vec![Target::Object(angel)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// "Enchanted creature gets +1/+0 and can't be blocked."
#[test]
fn aether_tunnel_pumps_and_makes_unblockable() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &AETHER_TUNNEL, P0, &BEAR_CUB)
        .battlefield(P1, &[SERRA_ANGEL])
        .step(Step::DeclareAttackers)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    assert_eq!(s.power(bear), Some(3));
    assert_eq!(s.toughness(bear), Some(2));
    let s = attack(&s, P0, &[bear], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let blocked = apply(
        &s,
        GameAction::declare_blockers(
            P1,
            vec![BlockDeclaration {
                blocker: angel,
                attacker: bear,
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    );
    assert!(blocked.is_err(), "can't be blocked");
}

/// "For each attacking creature, its owner puts it on their choice of the
/// top or bottom of their library."
#[test]
fn aetherspouts_puts_each_attacker_on_top_or_bottom_as_its_owner_chooses() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS, LLANOWAR_ELVES])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .library(P0, &[FOREST])
        .hand(P0, &[AETHERSPOUTS])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    let s = attack(&s, P0, &[bear, lions, elves], P1);
    let s = resolve_top(&cast(&s, P0, &AETHERSPOUTS, vec![], Payment::from_pool()));
    assert!(matches!(
        &s.pending,
        Some(Decision::EffectChoice {
            player: P0,
            choice: EffectChoice::LibraryPositions { top: None, cards, .. },
            ..
        }) if cards.len() == 3
    ));
    // The Bear Cub on top; the other two on the bottom, the Lions higher.
    let s = choose(&s, P0, vec![bear]);
    assert!(
        s.find_on_battlefield(P0, &BEAR_CUB).is_some(),
        "all move at once"
    );
    let s = choose(&s, P0, vec![lions, elves]);
    let names: Vec<_> = s
        .player(P0)
        .library
        .iter()
        .map(|id| s.object(*id).unwrap().card.oracle_id.clone().unwrap())
        .collect();
    assert_eq!(
        names,
        vec![BEAR_CUB, FOREST, SAVANNAH_LIONS, LLANOWAR_ELVES]
    );
    assert!(
        s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some(),
        "not attacking"
    );
}

/// "Enchant artifact. As long as enchanted artifact isn't a creature, it's
/// an artifact creature with power and toughness each equal to its mana
/// value."
#[test]
fn animate_artifact_makes_a_noncreature_artifact_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[VEDALKEN_ORRERY])
        .hand(P0, &[ANIMATE_ARTIFACT])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let orrery = s.find_on_battlefield(P0, &VEDALKEN_ORRERY).unwrap();
    assert!(!s.is_creature(orrery));
    let s = resolve_top(&cast(
        &s,
        P0,
        &ANIMATE_ARTIFACT,
        vec![Target::Object(orrery)],
        Payment::from_pool(),
    ));
    assert!(s.is_creature(orrery));
    assert_eq!((s.power(orrery), s.toughness(orrery)), (Some(4), Some(4)));
}

/// An artifact that's already a creature keeps its own power and toughness.
#[test]
fn animate_artifact_leaves_an_artifact_creature_alone() {
    let s = Scenario::new()
        .battlefield(P0, &[BRASS_MAN, ANIMATE_ARTIFACT])
        .attached(P0, &ANIMATE_ARTIFACT, P0, &BRASS_MAN)
        .build();
    let brass = s.find_on_battlefield(P0, &BRASS_MAN).unwrap();
    assert_eq!((s.power(brass), s.toughness(brass)), (Some(1), Some(3)));
}

/// "When this creature enters, gain control of target permanent. At the
/// beginning of your end step, if you control three or more permanents you
/// don't own, draw three cards."
#[test]
fn agent_of_treachery_steals_and_draws_three_with_three_stolen_permanents() {
    let setup = |stolen_before: bool| {
        let mut s = Scenario::new()
            .hand(P0, &[AGENT_OF_TREACHERY, ABDUCTION, ABDUCTION])
            .battlefield(P1, &[SERRA_ANGEL, BEAR_CUB, LLANOWAR_ELVES])
            .library(P0, &[ISLAND; 5])
            .mana(P0, ManaType::Blue, 15)
            .build();
        if stolen_before {
            // Two creatures stolen with Abduction first.
            for card in [BEAR_CUB, LLANOWAR_ELVES] {
                let victim = s.find_on_battlefield(P1, &card).unwrap();
                s = resolve_top(&cast(
                    &s,
                    P0,
                    &ABDUCTION,
                    vec![Target::Object(victim)],
                    Payment::from_pool(),
                ));
                s = resolve_top(&s);
            }
        }
        let s = s;
        let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &AGENT_OF_TREACHERY,
            vec![],
            Payment::from_pool(),
        ));
        let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(angel)]));
        assert!(
            s.find_on_battlefield(P0, &SERRA_ANGEL).is_some(),
            "gained control of the Angel"
        );
        s
    };

    let s = setup(true);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 3, "drew three");

    // Only one permanent it doesn't own: no trigger.
    let s = setup(false);
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert!(s.stack.is_empty());
    assert_eq!(s.player(P0).hand.len(), 2, "only the two Abductions");
}

/// "Flying"
#[test]
fn air_elemental_flies() {
    let s = Scenario::new().battlefield(P0, &[AIR_ELEMENTAL]).build();
    let elemental = s.find_on_battlefield(P0, &AIR_ELEMENTAL).unwrap();
    assert!(s.has_keyword(elemental, Keyword::Flying));
    assert_eq!(s.power(elemental), Some(4));
}

/// "{2}{U}: Tap target creature with flying."
#[test]
fn air_servant_taps_a_creature_with_flying() {
    let s = Scenario::new()
        .battlefield(P0, &[AIR_SERVANT])
        .battlefield(P1, &[SERRA_ANGEL, BEAR_CUB])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let servant = s.find_on_battlefield(P0, &AIR_SERVANT).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let index = ability_index(&s, servant, "Tap target creature");
    assert!(
        activate(
            &s,
            P0,
            servant,
            index,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err(),
        "no flying"
    );
    let s = activate(
        &s,
        P0,
        servant,
        index,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&s);
    assert!(s.object(angel).unwrap().tapped);
}

/// Alluring Siren (rule 508.1d): "attacks you if able" is one requirement,
/// obeyed only by attacking you; when attacking you costs something
/// (Propaganda) and only your planeswalker is free, it needn't attack.
#[test]
fn alluring_siren_doesnt_force_an_attack_on_your_planeswalker() {
    let walker = CardDefinition::planeswalker(
        OracleId::new("test-walker"),
        "Test Walker",
        "{0}",
        "Gideon",
        3,
    );
    let s = Scenario::new()
        .battlefield(P0, &[ALLURING_SIREN, PROPAGANDA])
        .permanent(P0, walker)
        .battlefield(P1, &[BEAR_CUB])
        .active_player(P1)
        .build();
    let siren = s.find_on_battlefield(P0, &ALLURING_SIREN).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = act(&s, GameAction::pass(P1));
    let index = ability_index(&s, siren, "attacks you");
    let s = activate(
        &s,
        P0,
        siren,
        index,
        vec![Target::Object(bear)],
        Payment::default(),
    )
    .unwrap();
    let s = resolve_top(&s);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    assert!(
        apply(
            &s,
            GameAction::declare_attackers(P1, vec![]).build(),
            &ApplyFlags::NONE
        )
        .is_ok(),
        "not attacking is allowed"
    );
}

/// "{T}: Target creature an opponent controls attacks you this turn if
/// able."
#[test]
fn alluring_siren_forces_an_opposing_creature_to_attack() {
    let s = Scenario::new()
        .battlefield(P0, &[ALLURING_SIREN])
        .battlefield(P1, &[BEAR_CUB])
        .active_player(P1)
        .build();
    let siren = s.find_on_battlefield(P0, &ALLURING_SIREN).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = act(&s, GameAction::pass(P1));
    let index = ability_index(&s, siren, "attacks you");
    let s = activate(
        &s,
        P0,
        siren,
        index,
        vec![Target::Object(bear)],
        Payment::default(),
    )
    .unwrap();
    let s = resolve_top(&s);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    assert!(
        apply(
            &s,
            GameAction::declare_attackers(P1, vec![]).build(),
            &ApplyFlags::NONE
        )
        .is_err(),
        "it must attack"
    );
    let s = attack(&s, P1, &[bear], P0);
    assert!(s.object(bear).unwrap().is_attacking());

    // Without the Siren's effect, it needn't attack.
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB])
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .build();
    assert!(
        apply(
            &s,
            GameAction::declare_attackers(P1, vec![]).build(),
            &ApplyFlags::NONE
        )
        .is_ok()
    );
}

/// "{3}: Target player mills three cards."
#[test]
fn ambassador_laquatus_mills_three() {
    let s = Scenario::new()
        .battlefield(P0, &[AMBASSADOR_LAQUATUS])
        .library(P1, &[ISLAND; 5])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let laquatus = s.find_on_battlefield(P0, &AMBASSADOR_LAQUATUS).unwrap();
    let index = ability_index(&s, laquatus, "mills three");
    let s = activate(
        &s,
        P0,
        laquatus,
        index,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).library.len(), 2);
    assert_eq!(s.player(P1).graveyard.len(), 3);
}

/// Vanilla 2/4.
#[test]
fn amphin_cutthroat_is_a_vanilla_two_four() {
    let s = Scenario::new().battlefield(P0, &[AMPHIN_CUTTHROAT]).build();
    let cutthroat = s.find_on_battlefield(P0, &AMPHIN_CUTTHROAT).unwrap();
    assert_eq!(s.power(cutthroat), Some(2));
    assert_eq!(s.toughness(cutthroat), Some(4));
}

/// "{2}{U}: Target creature can't be blocked this turn."
#[test]
fn amphin_pathmage_makes_a_creature_unblockable_this_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[AMPHIN_PATHMAGE, BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let pathmage = s.find_on_battlefield(P0, &AMPHIN_PATHMAGE).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let index = ability_index(&s, pathmage, "can't be blocked");
    let s = activate(
        &s,
        P0,
        pathmage,
        index,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&s);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bear], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let blocked = apply(
        &s,
        GameAction::declare_blockers(
            P1,
            vec![BlockDeclaration {
                blocker: angel,
                attacker: bear,
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    );
    assert!(blocked.is_err(), "can't be blocked");
}

/// "Look at the top seven cards of your library. Put two of them into your
/// hand and the rest into your graveyard."
#[test]
fn ancestral_memories_keeps_two_of_seven() {
    let s = Scenario::new()
        .hand(P0, &[ANCESTRAL_MEMORIES])
        .library(
            P0,
            &[
                ISLAND,
                FOREST,
                SWAMP,
                BEAR_CUB,
                ISLAND,
                SERRA_ANGEL,
                ISLAND,
                MOUNTAIN,
            ],
        )
        .mana(P0, ManaType::Blue, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ANCESTRAL_MEMORIES,
        vec![],
        Payment::from_pool(),
    ));
    let bear = find_in_library(&s, P0, &BEAR_CUB).unwrap();
    let angel = find_in_library(&s, P0, &SERRA_ANGEL).unwrap();
    let s = choose(&s, P0, vec![bear, angel]);
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_hand(P0, &SERRA_ANGEL).is_some());
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.player(P0).graveyard.len(), 6, "five cards and the spell");
    assert_eq!(top_of_library(&s, P0), Some(MOUNTAIN));
}

/// "Target player draws three cards."
#[test]
fn ancestral_recall_makes_the_target_player_draw_three() {
    let s = Scenario::new()
        .hand(P0, &[ANCESTRAL_RECALL])
        .library(P1, &[ISLAND; 4])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ANCESTRAL_RECALL,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).hand.len(), 3);
    assert_eq!(s.player(P1).library.len(), 1);
}

/// "Put target creature on top of its owner's library. Scry 1."
#[test]
fn anchor_to_the_aether_puts_a_creature_on_top_then_scries() {
    let s = Scenario::new()
        .hand(P0, &[ANCHOR_TO_THE_AETHER])
        .battlefield(P1, &[SERRA_ANGEL])
        .library(P0, &[FOREST, ISLAND])
        .library(P1, &[ISLAND])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ANCHOR_TO_THE_AETHER,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert_eq!(top_of_library(&s, P1), Some(SERRA_ANGEL));
    // Scry 1 on the caster's library: the Forest to the bottom.
    let forest = s.player(P0).library[0];
    let s = choose(&s, P0, vec![forest]);
    assert_eq!(top_of_library(&s, P0), Some(ISLAND));
    assert_eq!(bottom_of_library(&s, P0), Some(FOREST));
}

/// "Enchant land. You control enchanted land."
#[test]
fn annex_steals_a_land() {
    let s = Scenario::new()
        .hand(P0, &[ANNEX])
        .battlefield(P1, &[FOREST])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ANNEX,
        vec![Target::Object(forest)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
    assert!(s.find_on_battlefield(P1, &FOREST).is_none());
}

/// "Look at the top three cards of your library. Put one of them into your
/// hand and the rest on the bottom of your library in any order."
#[test]
fn anticipate_takes_one_and_bottoms_the_rest_in_any_order() {
    let s = Scenario::new()
        .hand(P0, &[ANTICIPATE])
        .library(P0, &[BEAR_CUB, SERRA_ANGEL, SWAMP, FOREST])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &ANTICIPATE, vec![], Payment::from_pool()));
    let angel = s.player(P0).library[1];
    let s = choose(&s, P0, vec![angel]);
    assert!(s.find_in_hand(P0, &SERRA_ANGEL).is_some());
    let rest: Vec<ObjectId> = s.player(P0).library[..2].to_vec();
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::OrderCards { bottom: true, .. },
            ..
        })
    ));
    // The Swamp higher than Bear Cub.
    let s = choose(&s, P0, vec![rest[1], rest[0]]);
    assert_eq!(top_of_library(&s, P0), Some(FOREST));
    assert_eq!(bottom_of_library(&s, P0), Some(BEAR_CUB));
    assert_eq!(s.player(P0).library.len(), 3);
}

/// "{U}, {T}: Add {C}{C}{C}."
#[test]
fn apprentice_wizard_turns_blue_into_three_colorless() {
    let s = Scenario::new()
        .battlefield(P0, &[APPRENTICE_WIZARD])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let wizard = s.find_on_battlefield(P0, &APPRENTICE_WIZARD).unwrap();
    let s = activate(&s, P0, wizard, 0, vec![], Payment::from_pool()).unwrap();
    assert!(s.object(wizard).unwrap().tapped);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Colorless), 3);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Blue), 0);
}

/// "When this creature enters, return target instant or sorcery card from
/// your graveyard to your hand."
#[test]
fn archaeomancer_returns_an_instant_or_sorcery() {
    let s = Scenario::new()
        .hand(P0, &[ARCHAEOMANCER])
        .graveyard(P0, &[OPT, BEAR_CUB])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let opt = s.find_in_graveyard(P0, &OPT).unwrap();
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(&s, P0, &ARCHAEOMANCER, vec![], Payment::from_pool()));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(bear)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "a creature card isn't a legal target"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(opt)]));
    assert!(s.find_in_hand(P0, &OPT).is_some());
}

#[test]
fn peek_looks_at_a_hand_and_draws() {
    let s = Scenario::new()
        .mana(P0, ManaType::Blue, 1)
        .hand(P0, &[PEEK])
        .hand(P1, &[BEAR_CUB, FOREST])
        .library(P0, &[ISLAND])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PEEK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert!(
        s.log
            .iter()
            .map(|l| l.render())
            .any(|l| l.contains("looks at 2 cards"))
    );
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
}

#[test]
fn telepathy_reveals_opponents_hands() {
    let s = Scenario::new()
        .mana(P0, ManaType::Blue, 1)
        .hand(P0, &[TELEPATHY, FOREST])
        .hand(P1, &[BEAR_CUB])
        .build();
    let bear = s.find_in_hand(P1, &BEAR_CUB).unwrap();
    assert!(!s.visible_to(bear, P0));
    let s = resolve_top(&cast(&s, P0, &TELEPATHY, vec![], Payment::from_pool()));
    assert!(s.visible_to(bear, P0));
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    assert!(!s.visible_to(forest, P1));
}

/// Zur's Weirding: every hand is revealed; each draw is revealed instead
/// and the other player may pay 2 life to mill it, else it's drawn.
#[test]
fn zurs_weirding_lets_the_opponent_veto_draws() {
    let s = Scenario::new()
        .battlefield(P0, &[ZURS_WEIRDING])
        .hand(P0, &[DIVINATION])
        .hand(P1, &[BEAR_CUB])
        .library(P0, &[FOREST, SWAMP, ISLAND])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let bear = s.find_in_hand(P1, &BEAR_CUB).unwrap();
    let divination = s.find_in_hand(P0, &DIVINATION).unwrap();
    assert!(s.visible_to(bear, P0) && s.visible_to(divination, P1));
    let s = resolve_top(&cast(&s, P0, &DIVINATION, vec![], Payment::from_pool()));
    let s = pay(&s, P1, Some(Payment::default()));
    assert_eq!(s.player(P1).life, 18);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    let s = pay(&s, P1, None);
    assert!(s.find_in_hand(P0, &SWAMP).is_some());
    assert!(s.pending.is_none());
}

#[test]
fn alhammarret_stops_opponents_casting_a_revealed_name() {
    let s = Scenario::new()
        .mana(P0, ManaType::Blue, 7)
        .hand(P0, &[ALHAMMARRET_HIGH_ARBITER])
        .hand(P1, &[LIGHTNING_BOLT, FOREST])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ALHAMMARRET_HIGH_ARBITER,
        vec![],
        Payment::from_pool(),
    ));
    let s = name(&s, P0, "Lightning Bolt");
    let s = act(&s, GameAction::pass(P0));
    let s = Scenario::new().mana(P1, ManaType::Red, 1).add_to(&s);
    let bolt = s.find_in_hand(P1, &LIGHTNING_BOLT).unwrap();
    assert!(
        cast_from(&s, P1, bolt, vec![Target::Player(P0)], Payment::from_pool()).is_err(),
        "can't cast spells with the chosen name"
    );
}

#[test]
fn conundrum_sphinx_rewards_each_player_who_names_their_top_card() {
    let s = Scenario::new()
        .battlefield(P0, &[CONUNDRUM_SPHINX])
        .library(P0, &[FOREST, ISLAND])
        .library(P1, &[BEAR_CUB, ISLAND])
        .step(Step::DeclareAttackers)
        .build();
    let sphinx = s.find_on_battlefield(P0, &CONUNDRUM_SPHINX).unwrap();
    let s = attack(&s, P0, &[sphinx], P1);
    let s = resolve_top(&s);
    let s = name(&s, P0, "Island");
    let s = name(&s, P1, "Bear Cub");
    assert!(s.find_in_hand(P1, &BEAR_CUB).is_some());
    assert!(s.find_in_hand(P0, &FOREST).is_none());
    assert_eq!(
        s.player(P0).library.last(),
        find_in_library(&s, P0, &FOREST).as_ref()
    );
}

/// Sphinx Ambassador: dealing combat damage, it finds a card in that
/// player's library; they name a card; a creature card they didn't name
/// may enter under its controller's control; named, it stays.
#[test]
fn sphinx_ambassador_steals_a_creature_they_didnt_name() {
    let base = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SPHINX_AMBASSADOR])
        .library(P1, &[FOREST, BEAR_CUB, ISLAND])
        .build();
    let sphinx = base.find_on_battlefield(P0, &SPHINX_AMBASSADOR).unwrap();
    let s = attack(&base, P0, &[sphinx], P1);
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = resolve_top(&s);
    let bear = find_in_library(&s, P1, &BEAR_CUB).unwrap();
    let s = choose(&s, P0, vec![bear]);
    let named = |card: &str| name(&s, P1, card);
    let stolen = option(&named("Forest"), P0, 1);
    let cub = stolen.find_on_battlefield(P0, &BEAR_CUB);
    assert!(cub.is_some_and(|c| stolen.object(c).unwrap().owner == P1));
    let guessed = named("Bear Cub");
    assert!(guessed.pending.is_none());
    assert!(find_in_library(&guessed, P1, &BEAR_CUB).is_some());
}

#[test]
fn sphinx_of_uthuun_has_an_opponent_separate_the_piles() {
    let s = Scenario::new()
        .mana(P0, ManaType::Blue, 7)
        .hand(P0, &[SPHINX_OF_UTHUUN])
        .library(
            P0,
            &[FOREST, ISLAND, BEAR_CUB, LIGHTNING_BOLT, PLAINS, SWAMP],
        )
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SPHINX_OF_UTHUUN,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    // Rule 700.3: the opponent separates.
    let cards = match &s.pending {
        Some(Decision::EffectChoice {
            player: P1,
            choice: EffectChoice::SeparatePiles { cards, chooser, .. },
            ..
        }) => {
            assert_eq!(*chooser, P0);
            cards.clone()
        }
        other => panic!("expected P1 to separate, got {other:?}"),
    };
    assert_eq!(cards.len(), 5);
    let s = choose(&s, P1, cards[..1].to_vec());
    // The controller picks a pile: the four-card one.
    let s = option(&s, P0, 1);
    assert_eq!(s.player(P0).hand.len(), 4);
    assert_eq!(s.player(P0).graveyard.len(), 1);
}

#[test]
fn library_of_lat_nam_lets_an_opponent_choose_the_mode() {
    let s = Scenario::new()
        .mana(P0, ManaType::Blue, 5)
        .hand(P0, &[LIBRARY_OF_LAT_NAM])
        .library(P0, &[FOREST, ISLAND, BEAR_CUB, SWAMP])
        .build();
    let card = s.find_in_hand(P0, &LIBRARY_OF_LAT_NAM).unwrap();
    let s = act(
        &s,
        GameAction::cast(P0, card)
            .payment(Payment::from_pool())
            .build(),
    );
    let s = option(&s, P1, 0); // draw three next upkeep
    let s = resolve_top(&s);
    let hand = s.player(P0).hand.len();
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), hand + 3);
}

#[test]
fn master_of_predicaments_casts_the_card_when_the_guess_is_wrong() {
    let s = Scenario::new()
        .battlefield(P0, &[MASTER_OF_PREDICAMENTS])
        .hand(P0, &[BEAR_CUB, SERRA_ANGEL])
        .step(Step::DeclareAttackers)
        .build();
    let master = s.find_on_battlefield(P0, &MASTER_OF_PREDICAMENTS).unwrap();
    let s = attack(&s, P0, &[master], P1);
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = resolve_top(&s);
    let cub = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    let s = choose(&s, P0, vec![cub]);
    // P1 guesses "greater than 4": wrong.
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            player: P1,
            choice: EffectChoice::ChoiceOf { .. },
            ..
        })
    ));
    let s = option(&s, P1, 0);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            player: P0,
            choice: EffectChoice::CastIfAble { .. },
            ..
        })
    ));
    let s = cast_from(&s, P0, cub, vec![], free()).unwrap();
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
}

fn is_tapped(s: &GameState, id: ObjectId) -> bool {
    s.object(id).unwrap().tapped
}

fn at_step(turn: u32, step: Step) -> impl Fn(&GameState) -> bool {
    move |s| s.turn.number == turn && s.turn.step == step
}

/// Exhaustion: the opponent's creatures and lands, those they get after it
/// resolved included (611.2c), stay tapped through their next untap step;
/// their other permanents untap, and the effect ends with that step.
#[test]
fn exhaustion_keeps_creatures_and_lands_tapped_even_ones_arriving_later() {
    let s = Scenario::new()
        .mana(P0, ManaType::Blue, 3)
        .hand(P0, &[EXHAUSTION])
        .battlefield_tapped(P1, &[BEAR_CUB, FOREST, NUTRIENT_BLOCK])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &EXHAUSTION,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));

    // A creature and a land P1 gets afterwards.
    let s = Scenario::new()
        .battlefield_tapped(P1, &[SAVANNAH_LIONS, ISLAND])
        .add_to(&s);
    let s = advance_until(&s, at_step(2, Step::Upkeep));
    for card in [BEAR_CUB, FOREST, SAVANNAH_LIONS, ISLAND] {
        let id = s.find_on_battlefield(P1, &card).unwrap();
        assert!(is_tapped(&s, id), "{card:?} stays tapped");
    }
    let ring = s.find_on_battlefield(P1, &NUTRIENT_BLOCK).unwrap();
    assert!(!is_tapped(&s, ring), "an artifact untaps");
    let s = advance_until(&s, at_step(4, Step::Upkeep));
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    assert!(!is_tapped(&s, lions), "only their next untap step");
}

/// Frost Breath: both targets are tapped and stay tapped through their
/// controller's next untap step, untapping in the one after.
#[test]
fn frost_breath_keeps_two_creatures_tapped_through_the_next_untap_step() {
    let s = Scenario::new()
        .step(Step::PrecombatMain)
        .mana(P0, ManaType::Blue, 3)
        .hand(P0, &[FROST_BREATH])
        .battlefield(P1, &[BEAR_CUB, BEAR_CUB])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bears = s.find_all_on_battlefield(P1, &BEAR_CUB);
    let targets = bears.iter().map(|b| Target::Object(*b)).collect();
    let s = resolve_top(&cast(&s, P0, &FROST_BREATH, targets, Payment::from_pool()));
    assert!(bears.iter().all(|b| is_tapped(&s, *b)));
    let s = advance_until(&s, at_step(2, Step::Upkeep));
    assert!(bears.iter().all(|b| is_tapped(&s, *b)));
    let s = advance_until(&s, at_step(4, Step::Upkeep));
    assert!(bears.iter().all(|b| !is_tapped(&s, *b)));
}

/// Frost Lynx: entering, it taps an opponent's creature, which doesn't
/// untap during its controller's next untap step.
#[test]
fn frost_lynx_freezes_an_opponents_creature() {
    let s = Scenario::new()
        .step(Step::PrecombatMain)
        .mana(P0, ManaType::Blue, 3)
        .hand(P0, &[FROST_LYNX])
        .battlefield(P1, &[BEAR_CUB])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(&s, P0, &FROST_LYNX, vec![], Payment::from_pool()));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    assert!(is_tapped(&s, bear));
    let s = advance_until(&s, at_step(2, Step::Upkeep));
    assert!(is_tapped(&s, bear));
}

/// Sleep: all of the target player's creatures are tapped and stay tapped
/// through that player's next untap step; the caster's aren't touched.
#[test]
fn sleep_taps_all_creatures_of_a_player_through_their_untap_step() {
    let s = Scenario::new()
        .step(Step::PrecombatMain)
        .mana(P0, ManaType::Blue, 4)
        .hand(P0, &[SLEEP])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB, BEAR_CUB])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let mine = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_all_on_battlefield(P1, &BEAR_CUB);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SLEEP,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert!(!is_tapped(&s, mine));
    let s = advance_until(&s, at_step(2, Step::Upkeep));
    assert!(theirs.iter().all(|b| is_tapped(&s, *b)));
    let s = advance_until(&s, at_step(4, Step::Upkeep));
    assert!(theirs.iter().all(|b| !is_tapped(&s, *b)));
}

/// Send to Sleep: without spell mastery the creatures only get tapped; with
/// two instants and/or sorceries in the graveyard they stay tapped too.
#[test]
fn send_to_sleep_freezes_only_with_spell_mastery() {
    let run = |graveyard: &[OracleId]| {
        let s = Scenario::new()
            .step(Step::PrecombatMain)
            .mana(P0, ManaType::Blue, 2)
            .hand(P0, &[SEND_TO_SLEEP])
            .graveyard(P0, graveyard)
            .battlefield(P1, &[BEAR_CUB])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build();
        let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &SEND_TO_SLEEP,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        ));
        assert!(is_tapped(&s, bear));
        is_tapped(&advance_until(&s, at_step(2, Step::Upkeep)), bear)
    };
    assert!(!run(&[LIGHTNING_BOLT]));
    assert!(run(&[LIGHTNING_BOLT, LIGHTNING_BOLT]));
}

/// Homarid Warrior: {U} gives it shroud, taps it, and it stays tapped
/// through its controller's next untap step.
#[test]
fn homarid_warrior_hides_and_stays_tapped() {
    let s = Scenario::new()
        .step(Step::PrecombatMain)
        .mana(P0, ManaType::Blue, 1)
        .battlefield(P0, &[HOMARID_WARRIOR])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let warrior = s.find_on_battlefield(P0, &HOMARID_WARRIOR).unwrap();
    let s = resolve_top(&activate(&s, P0, warrior, 0, vec![], Payment::from_pool()).unwrap());
    assert!(is_tapped(&s, warrior));
    assert!(s.has_keyword(warrior, Keyword::Shroud));
    let s = advance_until(&s, at_step(3, Step::Upkeep));
    assert!(is_tapped(&s, warrior));
    let s = advance_until(&s, at_step(5, Step::Upkeep));
    assert!(!is_tapped(&s, warrior));
}

/// Labyrinth Minotaur and Wall of Frost: the creature each blocks doesn't
/// untap during its controller's next untap step.
#[test]
fn labyrinth_minotaur_and_wall_of_frost_freeze_what_they_block() {
    for wall in [LABYRINTH_MINOTAUR, WALL_OF_FROST] {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[BEAR_CUB])
            .battlefield(P1, std::slice::from_ref(&wall))
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build();
        let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
        let blocker = s.find_on_battlefield(P1, &wall).unwrap();
        let s = advance_until(&attack(&s, P0, &[bear], P1), |s| {
            matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
        });
        let s = resolve_top(&block(&s, P1, blocker, bear));
        let s = advance_until(&s, at_step(3, Step::Upkeep));
        assert!(is_tapped(&s, bear), "{wall:?}");
        let s = advance_until(&s, at_step(5, Step::Upkeep));
        assert!(!is_tapped(&s, bear));
    }
}

/// Mana Short: the target player's lands are tapped and their unspent mana
/// is gone.
#[test]
fn mana_short_taps_lands_and_empties_the_pool() {
    let s = Scenario::new()
        .active_player(P1)
        .mana(P0, ManaType::Blue, 3)
        .mana(P1, ManaType::Red, 2)
        .hand(P0, &[MANA_SHORT])
        .battlefield(P1, &[MOUNTAIN, MOUNTAIN])
        .build();
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&cast(
        &s,
        P0,
        &MANA_SHORT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).mana_pool.total(), 0);
    assert!(
        s.find_all_on_battlefield(P1, &MOUNTAIN)
            .iter()
            .all(|m| is_tapped(&s, *m))
    );
}

// ----- Combat -----

fn declare_attack(s: &GameState, attackers: &[ObjectId]) -> Result<GameState, InvalidAction> {
    apply(
        s,
        GameAction::declare_attackers(
            P0,
            attackers
                .iter()
                .map(|a| AttackDeclaration {
                    attacker: *a,
                    target: AttackTarget::Player(P1),
                })
                .collect(),
        )
        .build(),
        &ApplyFlags::NONE,
    )
}

#[test]
fn sea_monster_attacks_only_a_player_with_an_island() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SEA_MONSTER])
        .build();
    let monster = s.find_on_battlefield(P0, &SEA_MONSTER).unwrap();
    assert!(declare_attack(&s, &[monster]).is_err());
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SEA_MONSTER])
        .battlefield(P1, &[ISLAND])
        .build();
    let monster = s.find_on_battlefield(P0, &SEA_MONSTER).unwrap();
    assert!(declare_attack(&s, &[monster]).is_ok());
}

#[test]
fn courtly_provocateur_makes_a_creature_attack() {
    let s = Scenario::new()
        .battlefield(P0, &[COURTLY_PROVOCATEUR, BEAR_CUB])
        .build();
    let provocateur = s.find_on_battlefield(P0, &COURTLY_PROVOCATEUR).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = act(
        &s,
        GameAction::activate(P0, provocateur, ability_index(&s, provocateur, "attacks"))
            .targets(vec![Target::Object(bear)])
            .build(),
    );
    let s = resolve_top(&s);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    assert!(declare_attack(&s, &[]).is_err());
    assert!(declare_attack(&s, &[bear]).is_ok());
}

#[test]
fn courtly_provocateur_makes_a_creature_block() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[COURTLY_PROVOCATEUR, BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let provocateur = s.find_on_battlefield(P0, &COURTLY_PROVOCATEUR).unwrap();
    let mine = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    // On P1's turn, P1 attacks; P0 makes its own Bear Cub block.
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P1, &[theirs], P0);
    let s = act(&s, GameAction::pass(P1));
    let s = act(
        &s,
        GameAction::activate(P0, provocateur, ability_index(&s, provocateur, "blocks"))
            .targets(vec![Target::Object(mine)])
            .build(),
    );
    let s = resolve_top(&s);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let declare = |blocks: Vec<BlockDeclaration>| {
        apply(
            &s,
            GameAction::declare_blockers(P0, blocks).build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(declare(vec![]).is_err());
    assert!(
        declare(vec![BlockDeclaration {
            blocker: mine,
            attacker: theirs,
        }])
        .is_ok()
    );
}

/// The cards a pending "put them on the bottom in any order" asks about.
fn order_to_bottom(s: &GameState) -> Vec<ObjectId> {
    match &s.pending {
        Some(Decision::EffectChoice {
            choice:
                EffectChoice::OrderCards {
                    cards,
                    bottom: true,
                },
            ..
        }) => cards.clone(),
        other => panic!("expected an order to the bottom, got {other:?}"),
    }
}

fn thopters(s: &GameState, p: PlayerId) -> usize {
    s.permanents()
        .filter(|o| o.controller == p && o.card.is_token && o.card.name == "Thopter Token")
        .count()
}

/// "{T}: Draw a card."
#[test]
fn archivist_taps_to_draw() {
    let s = Scenario::new()
        .battlefield(P0, &[ARCHIVIST])
        .library(P0, &[ISLAND, FOREST])
        .build();
    let archivist = s.find_on_battlefield(P0, &ARCHIVIST).unwrap();
    let index = ability_index(&s, archivist, "Draw a card");
    let s = activate(&s, P0, archivist, index, vec![], Payment::from_pool()).unwrap();
    assert!(s.object(archivist).unwrap().tapped);
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// "Flying. This creature gets +1/+1 as long as you control a Plains. {W}:
/// This creature gains lifelink until end of turn."
#[test]
fn arctic_aven_grows_with_a_plains_and_gains_lifelink() {
    let s = Scenario::new().battlefield(P0, &[ARCTIC_AVEN]).build();
    let aven = s.find_on_battlefield(P0, &ARCTIC_AVEN).unwrap();
    assert!(s.has_keyword(aven, Keyword::Flying));
    assert_eq!((s.power(aven), s.toughness(aven)), (Some(2), Some(1)));

    // An opponent's Plains doesn't count.
    let s = Scenario::new()
        .battlefield(P0, &[ARCTIC_AVEN])
        .battlefield(P1, &[PLAINS])
        .build();
    let aven = s.find_on_battlefield(P0, &ARCTIC_AVEN).unwrap();
    assert_eq!(s.power(aven), Some(2));

    let s = Scenario::new()
        .battlefield(P0, &[ARCTIC_AVEN, PLAINS])
        .mana(P0, ManaType::White, 1)
        .build();
    let aven = s.find_on_battlefield(P0, &ARCTIC_AVEN).unwrap();
    assert_eq!((s.power(aven), s.toughness(aven)), (Some(3), Some(2)));
    assert!(!s.has_keyword(aven, Keyword::Lifelink));
    let index = ability_index(&s, aven, "lifelink");
    let s = activate(&s, P0, aven, index, vec![], Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    assert!(s.has_keyword(aven, Keyword::Lifelink));
}

/// Vanilla 2/5.
#[test]
fn armored_cancrix_is_a_vanilla_two_five() {
    let s = Scenario::new().battlefield(P0, &[ARMORED_CANCRIX]).build();
    let crab = s.find_on_battlefield(P0, &ARMORED_CANCRIX).unwrap();
    assert_eq!((s.power(crab), s.toughness(crab)), (Some(2), Some(5)));
}

/// "Draw two cards. If you control no artifacts, discard a card."
#[test]
fn artificers_epiphany_discards_only_without_an_artifact() {
    // With an artifact: keep both.
    let s = Scenario::new()
        .hand(P0, &[ARTIFICERS_EPIPHANY])
        .battlefield(P0, &[GILDED_LOTUS])
        .library(P0, &[ISLAND, FOREST, SWAMP])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ARTIFICERS_EPIPHANY,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.pending.is_none());
    assert_eq!(s.player(P0).hand.len(), 2);

    // Without one (an opponent's doesn't count): draw two, discard one.
    let s = Scenario::new()
        .hand(P0, &[ARTIFICERS_EPIPHANY])
        .battlefield(P1, &[GILDED_LOTUS])
        .library(P0, &[ISLAND, FOREST, SWAMP])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ARTIFICERS_EPIPHANY,
        vec![],
        Payment::from_pool(),
    ));
    let forest = s.find_in_hand(P0, &FOREST).expect("drew two");
    let s = choose(&s, P0, vec![forest]);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
}

/// "Flying. When this creature enters, create a 1/1 colorless Thopter
/// artifact creature token with flying."
#[test]
fn aspiring_aeronaut_makes_a_thopter() {
    let s = Scenario::new()
        .hand(P0, &[ASPIRING_AERONAUT])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ASPIRING_AERONAUT,
        vec![],
        Payment::from_pool(),
    ));
    let aeronaut = s.find_on_battlefield(P0, &ASPIRING_AERONAUT).unwrap();
    assert!(s.has_keyword(aeronaut, Keyword::Flying));
    let s = resolve_top(&s);
    assert_eq!(thopters(&s, P0), 1);
    let thopter = s.find_on_battlefield_named(P0, "Thopter Token").unwrap();
    assert!(s.has_keyword(thopter, Keyword::Flying));
}

/// "{2}{U}, {T}: Draw two cards, then discard a card."
#[test]
fn atemsis_loots_two_for_one() {
    let s = Scenario::new()
        .battlefield(P0, &[ATEMSIS_ALL_SEEING])
        .library(P0, &[ISLAND, FOREST, SWAMP])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let atemsis = s.find_on_battlefield(P0, &ATEMSIS_ALL_SEEING).unwrap();
    let index = ability_index(&s, atemsis, "Draw two cards");
    let s = activate(&s, P0, atemsis, index, vec![], Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    let island = s.find_in_hand(P0, &ISLAND).unwrap();
    let s = choose(&s, P0, vec![island]);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert!(s.find_in_graveyard(P0, &ISLAND).is_some());
}

fn atemsis_hits(hand: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[ATEMSIS_ALL_SEEING])
        .hand(P0, hand)
        .library(P0, &[ISLAND])
        .library(P1, &[ISLAND])
        .build();
    let atemsis = s.find_on_battlefield(P0, &ATEMSIS_ALL_SEEING).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[atemsis], P1);
    let s = advance_until(&s, |s| {
        matches!(
            s.pending,
            Some(Decision::EffectChoice {
                choice: EffectChoice::Optional { .. },
                ..
            })
        )
    });
    assert_eq!(s.player(P1).life, 16);
    option(&s, P0, 1)
}

/// "Whenever Atemsis deals damage to an opponent, you may reveal your hand.
/// If cards with at least six different mana values are revealed this way,
/// that player loses the game."
#[test]
fn atemsis_wins_with_six_different_mana_values_in_hand() {
    // 0, 1, 2, 3, 4 and 5.
    let s = atemsis_hits(&[
        ISLAND,
        LIGHTNING_BOLT,
        BEAR_CUB,
        AVIATION_PIONEER,
        ASPIRING_AERONAUT,
        SERRA_ANGEL,
    ]);
    assert!(
        s.log
            .iter()
            .map(|l| l.render())
            .any(|l| l == "Serra Angel is revealed")
    );
    assert_eq!(s.player(P1).status, PlayerStatus::Lost);

    // Six cards, five mana values: no win.
    let s = atemsis_hits(&[
        ISLAND,
        FOREST,
        LIGHTNING_BOLT,
        BEAR_CUB,
        AVIATION_PIONEER,
        ASPIRING_AERONAUT,
    ]);
    assert!(
        s.log
            .iter()
            .map(|l| l.render())
            .any(|l| l == "Bear Cub is revealed")
    );
    assert_eq!(s.player(P1).status, PlayerStatus::InGame);
}

/// "When this creature enters, look at the top three cards of your library.
/// You may reveal an instant or sorcery card from among them and put it into
/// your hand. Put the rest on the bottom of your library in any order."
#[test]
fn augur_of_bolas_takes_an_instant_and_bottoms_the_rest() {
    let s = Scenario::new()
        .hand(P0, &[AUGUR_OF_BOLAS])
        .library(P0, &[BEAR_CUB, LIGHTNING_BOLT, SWAMP, FOREST])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &AUGUR_OF_BOLAS, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    let bear = s.player(P0).library[0];
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![bear]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "only an instant or sorcery card"
    );
    let bolt = s.player(P0).library[1];
    let s = choose(&s, P0, vec![bolt]);
    assert!(s.find_in_hand(P0, &LIGHTNING_BOLT).is_some());
    let rest = order_to_bottom(&s);
    assert_eq!(rest.len(), 2);
    let bear = find_in_library(&s, P0, &BEAR_CUB).unwrap();
    let swamp = find_in_library(&s, P0, &SWAMP).unwrap();
    // The Swamp higher than Bear Cub.
    let s = choose(&s, P0, vec![swamp, bear]);
    assert_eq!(top_of_library(&s, P0), Some(FOREST));
    assert_eq!(bottom_of_library(&s, P0), Some(BEAR_CUB));

    // No instant or sorcery among them (so nothing to choose): all three go
    // to the bottom.
    let s = Scenario::new()
        .hand(P0, &[AUGUR_OF_BOLAS])
        .library(P0, &[BEAR_CUB, ISLAND, SWAMP, FOREST])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &AUGUR_OF_BOLAS, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    let rest = order_to_bottom(&s);
    assert_eq!(rest.len(), 3);
    let s = choose(&s, P0, rest);
    assert_eq!(top_of_library(&s, P0), Some(FOREST));
    assert_eq!(s.player(P0).hand.len(), 0);
}

/// "Flying. When this creature enters, scry 3."
#[test]
fn augury_owl_scries_three() {
    let s = Scenario::new()
        .hand(P0, &[AUGURY_OWL])
        .library(P0, &[BEAR_CUB, ISLAND, SWAMP, FOREST])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &AUGURY_OWL, vec![], Payment::from_pool()));
    let owl = s.find_on_battlefield(P0, &AUGURY_OWL).unwrap();
    assert!(s.has_keyword(owl, Keyword::Flying));
    let s = resolve_top(&s);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::Scry { looked },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected a scry, got {:?}", s.pending);
    };
    assert_eq!(looked.len(), 3);
    let s = choose(&s, P0, looked.clone());
    // Three to the bottom: asked for their order when it matters.
    let s = if s.pending.is_some() {
        choose(&s, P0, looked)
    } else {
        s
    };
    assert_eq!(top_of_library(&s, P0), Some(FOREST));
}

/// "Flying. When this creature dies, you may draw a card."
#[test]
fn aven_fisher_may_draw_when_it_dies() {
    for (answer, drawn) in [(1, 1), (0, 0)] {
        let s = Scenario::new()
            .battlefield(P0, &[AVEN_FISHER])
            .hand(P0, &[LIGHTNING_BOLT])
            .library(P0, &[ISLAND])
            .mana(P0, ManaType::Red, 1)
            .build();
        let fisher = s.find_on_battlefield(P0, &AVEN_FISHER).unwrap();
        assert!(s.has_keyword(fisher, Keyword::Flying));
        let s = resolve_top(&cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Object(fisher)],
            Payment::from_pool(),
        ));
        let s = resolve_top(&s);
        let s = option(&s, P0, answer);
        assert_eq!(s.player(P0).hand.len(), drawn);
    }
}

/// "Flying. Hexproof."
#[test]
fn aven_fleetwing_has_flying_and_hexproof() {
    let s = Scenario::new()
        .battlefield(P0, &[AVEN_FLEETWING])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .active_player(P1)
        .build();
    let aven = s.find_on_battlefield(P0, &AVEN_FLEETWING).unwrap();
    assert!(s.has_keyword(aven, Keyword::Flying));
    assert!(
        try_cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Object(aven)],
            Payment::from_pool()
        )
        .is_err(),
        "an opponent can't target it"
    );
}

/// "Flying. Whenever you cast an instant or sorcery spell, this creature
/// gets +1/+1 until end of turn."
#[test]
fn aven_wind_mage_grows_on_instants() {
    let s = Scenario::new()
        .battlefield(P0, &[AVEN_WIND_MAGE])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let mage = s.find_on_battlefield(P0, &AVEN_WIND_MAGE).unwrap();
    assert!(s.has_keyword(mage, Keyword::Flying));
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert_eq!((s.power(mage), s.toughness(mage)), (Some(3), Some(3)));
}

/// "Flying. {1}{U}: Target player reveals the top card of their library."
#[test]
fn aven_windreader_reveals_the_top_card_of_a_library() {
    let s = Scenario::new()
        .battlefield(P0, &[AVEN_WINDREADER])
        .library(P1, &[SERRA_ANGEL, ISLAND])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let aven = s.find_on_battlefield(P0, &AVEN_WINDREADER).unwrap();
    assert!(s.has_keyword(aven, Keyword::Flying));
    let index = ability_index(&s, aven, "reveals the top card");
    let s = activate(
        &s,
        P0,
        aven,
        index,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&s);
    assert!(
        s.log
            .iter()
            .map(|l| l.render())
            .any(|l| l == "Serra Angel is revealed")
    );
    assert!(
        !s.log
            .iter()
            .map(|l| l.render())
            .any(|l| l == "Island is revealed")
    );
    assert_eq!(top_of_library(&s, P1), Some(SERRA_ANGEL), "it stays");
}

/// "When this creature enters, create a 1/1 colorless Thopter artifact
/// creature token with flying."
#[test]
fn aviation_pioneer_makes_a_thopter() {
    let s = Scenario::new()
        .hand(P0, &[AVIATION_PIONEER])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &AVIATION_PIONEER,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(thopters(&s, P0), 1);
}

/// "Flying" 2/4.
#[test]
fn azure_drake_is_a_flying_two_four() {
    let s = Scenario::new().battlefield(P0, &[AZURE_DRAKE]).build();
    let drake = s.find_on_battlefield(P0, &AZURE_DRAKE).unwrap();
    assert!(s.has_keyword(drake, Keyword::Flying));
    assert_eq!((s.power(drake), s.toughness(drake)), (Some(2), Some(4)));
}

/// "{3}{U}: Draw a card."
#[test]
fn azure_mage_draws_for_four() {
    let s = Scenario::new()
        .battlefield(P0, &[AZURE_MAGE])
        .library(P0, &[ISLAND])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let mage = s.find_on_battlefield(P0, &AZURE_MAGE).unwrap();
    let index = ability_index(&s, mage, "Draw a card");
    let s = activate(&s, P0, mage, index, vec![], Payment::from_pool()).unwrap();
    assert!(!s.object(mage).unwrap().tapped);
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
}

/// "Whenever enchanted creature deals damage to you, this Aura deals that
/// much damage to that creature's controller."
#[test]
fn backfire_returns_damage_to_the_enchanted_creatures_controller() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB])
        .attached(P0, &BACKFIRE, P1, &BEAR_CUB)
        .library(P0, &[ISLAND])
        .library(P1, &[ISLAND])
        .active_player(P1)
        .turn(2)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P1, &[bear], P0);
    let s = advance_until(&s, |s| s.player(P1).life < 20);
    assert_eq!(s.player(P0).life, 18);
    assert_eq!(s.player(P1).life, 18);
}

/// "If target opponent has more cards in hand than you, draw cards equal to
/// the difference."
#[test]
fn balance_of_power_draws_the_difference() {
    let s = Scenario::new()
        .hand(P0, &[BALANCE_OF_POWER, ISLAND])
        .unknown_hand(P1, 5)
        .library(P0, &[FOREST, FOREST, FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BALANCE_OF_POWER,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    // One card in hand against five: four drawn.
    assert_eq!(s.player(P0).hand.len(), 5);

    // Fewer cards than you: nothing.
    let s = Scenario::new()
        .hand(P0, &[BALANCE_OF_POWER, ISLAND, ISLAND, ISLAND])
        .unknown_hand(P1, 1)
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BALANCE_OF_POWER,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), 3);
}

/// "Target opponent reveals their hand. You draw a card for each Mountain
/// and red card in it."
#[test]
fn baleful_stare_draws_for_mountains_and_red_cards() {
    let s = Scenario::new()
        .hand(P0, &[BALEFUL_STARE])
        .hand(P1, &[MOUNTAIN, LIGHTNING_BOLT, BEAR_CUB, ISLAND])
        .library(P0, &[FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BALEFUL_STARE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert!(
        s.log
            .iter()
            .map(|l| l.render())
            .any(|l| l == "Bear Cub is revealed")
    );
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.player(P1).hand.len(), 4);
}

/// "When Barrin enters, return up to one other target creature or
/// planeswalker to its owner's hand. At the beginning of your end step, if a
/// permanent was put into your hand from the battlefield this turn, draw a
/// card."
#[test]
fn barrin_bounces_and_draws_if_a_permanent_came_back_to_your_hand() {
    // Your own creature: it comes to your hand, so you draw.
    let s = Scenario::new()
        .hand(P0, &[BARRIN_TOLARIAN_ARCHMAGE])
        .battlefield(P0, &[BEAR_CUB])
        .library(P0, &[ISLAND])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BARRIN_TOLARIAN_ARCHMAGE,
        vec![],
        Payment::from_pool(),
    ));
    let barrin = s
        .find_on_battlefield(P0, &BARRIN_TOLARIAN_ARCHMAGE)
        .unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(barrin)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "another creature"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    let s = resolve_top(&s);
    assert!(
        s.find_in_hand(P0, &ISLAND).is_some(),
        "drew at the end step"
    );

    // An opponent's creature goes to their hand: no draw.
    let s = Scenario::new()
        .hand(P0, &[BARRIN_TOLARIAN_ARCHMAGE])
        .battlefield(P1, &[BEAR_CUB])
        .library(P0, &[ISLAND])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BARRIN_TOLARIAN_ARCHMAGE,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    assert!(s.find_in_hand(P1, &BEAR_CUB).is_some());
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert!(s.stack.is_empty(), "no trigger");
    assert!(s.find_in_hand(P0, &ISLAND).is_none());
}

/// "At the beginning of your upkeep, if you have 200 or more cards in your
/// library, you win the game."
#[test]
fn battle_of_wits_wins_with_two_hundred_cards_in_library() {
    let s = Scenario::new()
        .battlefield(P0, &[BATTLE_OF_WITS])
        .unknown_library(P0, 200)
        .unknown_library(P1, 5)
        .active_player(P1)
        .turn(2)
        .step(Step::End)
        .build();
    let s = advance_until(&s, |s| s.player(P1).status == PlayerStatus::Lost);
    assert_eq!(s.turn.step, Step::Upkeep);

    let s = Scenario::new()
        .battlefield(P0, &[BATTLE_OF_WITS])
        .unknown_library(P0, 199)
        .unknown_library(P1, 5)
        .active_player(P1)
        .turn(2)
        .step(Step::End)
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::Draw);
    assert_eq!(s.player(P1).status, PlayerStatus::InGame);
}

/// "Target creature gets -4/-0 until end of turn. Draw a card."
#[test]
fn befuddle_shrinks_and_draws() {
    let s = Scenario::new()
        .hand(P0, &[BEFUDDLE])
        .battlefield(P1, &[SERRA_ANGEL])
        .library(P0, &[ISLAND])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BEFUDDLE,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(angel), s.toughness(angel)), (Some(0), Some(4)));
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
}

/// "Islandwalk" 7/6.
#[test]
fn benthic_behemoth_has_islandwalk() {
    let s = Scenario::new().battlefield(P0, &[BENTHIC_BEHEMOTH]).build();
    let behemoth = s.find_on_battlefield(P0, &BENTHIC_BEHEMOTH).unwrap();
    assert!(s.has_keyword(behemoth, Keyword::Islandwalk));
    assert_eq!(
        (s.power(behemoth), s.toughness(behemoth)),
        (Some(7), Some(6))
    );
}

/// Boreal Elemental: an opponent's spell targeting it costs {2} more
/// (judged with the chosen targets, 601.2f after 601.2c); aimed elsewhere,
/// or cast by its controller, it doesn't.
#[test]
fn boreal_elemental_taxes_opponents_spells_that_target_it() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[BOREAL_ELEMENTAL, BEAR_CUB])
        .hand(P1, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .build();
    let elemental = s.find_on_battlefield(P0, &BOREAL_ELEMENTAL).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let bolt = |s: &GameState, p, target| {
        try_cast(
            s,
            p,
            &LIGHTNING_BOLT,
            vec![Target::Object(target)],
            Payment::from_pool(),
        )
    };
    assert!(bolt(&s, P1, elemental).is_err(), "{{R}} isn't enough");
    assert!(bolt(&s, P1, bear).is_ok());
    let rich = Scenario::new().mana(P1, ManaType::Colorless, 2).add_to(&s);
    assert!(bolt(&rich, P1, elemental).is_ok(), "{{2}}{{R}} is");
    // Its controller's own spell isn't taxed.
    let mine = Scenario::new()
        .battlefield(P0, &[BOREAL_ELEMENTAL])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let elemental = mine.find_on_battlefield(P0, &BOREAL_ELEMENTAL).unwrap();
    assert!(bolt(&mine, P0, elemental).is_ok());
}

/// "You control enchanted creature. Enchanted creature gets +0/+1."
#[test]
fn binding_grasp_steals_and_toughens() {
    let s = Scenario::new()
        .hand(P0, &[BINDING_GRASP])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BINDING_GRASP,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    let bear = s
        .find_on_battlefield(P0, &BEAR_CUB)
        .expect("P0 controls it");
    assert_eq!(s.toughness(bear), Some(3));
}

/// "At the beginning of your upkeep, sacrifice this Aura unless you pay
/// {1}{U}."
#[test]
fn binding_grasp_upkeep_costs_one_and_blue() {
    let start = || {
        Scenario::new()
            .battlefield(P0, &[ISLAND, ISLAND])
            .battlefield(P1, &[BEAR_CUB])
            .attached(P0, &BINDING_GRASP, P1, &BEAR_CUB)
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .active_player(P1)
            .turn(2)
            .step(Step::End)
            .build()
    };
    let at_upkeep = |s: &GameState| {
        advance_until(s, |s| {
            matches!(
                s.pending,
                Some(Decision::EffectChoice {
                    choice: EffectChoice::PayCost { .. },
                    ..
                })
            )
        })
    };
    // Paid: it stays.
    let s = at_upkeep(&start());
    let islands: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.oracle_id.as_ref() == Some(&ISLAND))
        .map(|o| o.id)
        .collect();
    let s = pay(&s, P0, Some(Payment::tap(&islands)));
    assert!(s.find_on_battlefield(P0, &BINDING_GRASP).is_some());

    // Declined: sacrificed.
    let s = at_upkeep(&start());
    let s = pay(&s, P0, None);
    assert!(s.find_on_battlefield(P0, &BINDING_GRASP).is_none());
    assert!(s.find_in_graveyard(P0, &BINDING_GRASP).is_some());
}

/// "Choose one — • Counter target red spell. • Destroy target red
/// permanent."
#[test]
fn blue_elemental_blast_counters_or_destroys_red() {
    // Counter a red spell.
    let s = Scenario::new()
        .hand(P0, &[BLUE_ELEMENTAL_BLAST])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Blue, 1)
        .mana(P1, ManaType::Red, 1)
        .active_player(P1)
        .build();
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let bolt = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P1));
    let s = cast_mode(
        &s,
        P0,
        &BLUE_ELEMENTAL_BLAST,
        vec![Target::Object(bolt)],
        Payment::from_pool(),
        Some(0),
    );
    let s = resolve_top(&s);
    assert!(s.stack.is_empty());
    assert!(s.find_in_graveyard(P1, &LIGHTNING_BOLT).is_some());
    assert_eq!(s.player(P0).life, 20);

    // Destroy a red permanent, not a green one.
    let s = Scenario::new()
        .hand(P0, &[BLUE_ELEMENTAL_BLAST])
        .battlefield(P1, &[ALI_BABA, BEAR_CUB])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let ali = s.find_on_battlefield(P1, &ALI_BABA).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let card = s.find_in_hand(P0, &BLUE_ELEMENTAL_BLAST).unwrap();
    assert!(
        apply(
            &s,
            GameAction::cast(P0, card)
                .targets(vec![Target::Object(bear)])
                .payment(Payment::from_pool())
                .mode(Some(1))
                .build(),
            &ApplyFlags::NONE
        )
        .is_err(),
        "not red"
    );
    let s = cast_mode(
        &s,
        P0,
        &BLUE_ELEMENTAL_BLAST,
        vec![Target::Object(ali)],
        Payment::from_pool(),
        Some(1),
    );
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &ALI_BABA).is_some());
}

// ----- Teferi, Timeless Voyager ------------------------------------------------

/// "+1: Draw a card." / "−3: Put target creature on top of its owner's
/// library." (The −8 is in `rules_phasing`.)
#[test]
fn teferi_timeless_voyager_draws_and_tucks() {
    let s = Scenario::new()
        .battlefield(P0, &[TEFERI_TIMELESS_VOYAGER])
        .battlefield(P1, &[BEAR_CUB])
        .unknown_library(P0, 2)
        .build();
    let teferi = s.find_on_battlefield(P0, &TEFERI_TIMELESS_VOYAGER).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let plus = ability_index(&s, teferi, "Draw a card");
    let drew = resolve_top(&activate(&s, P0, teferi, plus, vec![], Payment::default()).unwrap());
    assert_eq!(drew.player(P0).hand.len(), 1);
    let minus = ability_index(&s, teferi, "top of its owner's library");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            teferi,
            minus,
            vec![Target::Object(bear)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    assert_eq!(
        find_in_library(&s, P1, &BEAR_CUB),
        s.player(P1).library.first().copied()
    );
}

// ----- Teferi, Master of Time --------------------------------------------------

/// Its loyalty abilities work on the opponent's turn at instant speed
/// (the 606.3 exception), still once each turn; the −3 phases out a
/// creature its controller doesn't control.
#[test]
fn teferi_master_of_time_activates_on_the_opponents_turn() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[TEFERI_MASTER_OF_TIME])
        .counters(P0, &TEFERI_MASTER_OF_TIME, CounterKind::Loyalty, 3)
        .battlefield(P1, &[BEAR_CUB])
        .unknown_library(P0, 2)
        .build();
    let teferi = s.find_on_battlefield(P0, &TEFERI_MASTER_OF_TIME).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = act(&s, GameAction::pass(P1));
    let minus = ability_index(&s, teferi, "phases out");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            teferi,
            minus,
            vec![Target::Object(bear)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(s.object(bear).unwrap().phased_out.is_some());
    let plus = ability_index(&s, teferi, "Draw a card");
    let s = act(&s, GameAction::pass(P1));
    assert!(
        activate(&s, P0, teferi, plus, vec![], Payment::default()).is_err(),
        "once each turn"
    );
}

/// The +1 draws then discards; the −10 takes two extra turns.
#[test]
fn teferi_master_of_time_loots_and_takes_two_extra_turns() {
    let s = Scenario::new()
        .battlefield(P0, &[TEFERI_MASTER_OF_TIME])
        .counters(P0, &TEFERI_MASTER_OF_TIME, CounterKind::Loyalty, 7)
        .hand(P0, &[FOREST])
        .unknown_library(P0, 2)
        .build();
    let teferi = s.find_on_battlefield(P0, &TEFERI_MASTER_OF_TIME).unwrap();
    let plus = ability_index(&s, teferi, "Draw a card");
    let looted = resolve_top(&activate(&s, P0, teferi, plus, vec![], Payment::default()).unwrap());
    let forest = looted.find_in_hand(P0, &FOREST).unwrap();
    let looted = choose(&looted, P0, vec![forest]);
    assert_eq!(looted.player(P0).hand.len(), 1);
    assert!(looted.find_in_graveyard(P0, &FOREST).is_some());
    let ultimate = ability_index(&s, teferi, "two extra turns");
    let s = resolve_top(&activate(&s, P0, teferi, ultimate, vec![], Payment::default()).unwrap());
    assert_eq!(s.turn.extra_turns.len(), 2);
}

// ----- Tezzeret, Cruel Machinist ----------------------------------------------

/// "0: Until your next turn, target artifact you control becomes a 5/5
/// creature in addition to its other types." (The −7 is in
/// `rules_face_down`.)
#[test]
fn tezzeret_cruel_machinist_animates_an_artifact() {
    let s = Scenario::new()
        .battlefield(P0, &[TEZZERET_CRUEL_MACHINIST, REQUIEM_MONOLITH])
        .build();
    let tezzeret = s
        .find_on_battlefield(P0, &TEZZERET_CRUEL_MACHINIST)
        .unwrap();
    let thopter = s.find_on_battlefield(P0, &REQUIEM_MONOLITH).unwrap();
    let index = ability_index(&s, tezzeret, "5/5 creature");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            tezzeret,
            index,
            vec![Target::Object(thopter)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!((s.power(thopter), s.toughness(thopter)), (Some(5), Some(5)));
    // It lasts through the end of this turn.
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert_eq!(s.power(thopter), Some(5));
}

/// Disciple of the Ring: "{1}, Exile an instant or sorcery card from your
/// graveyard: Choose one — ... • Tap target creature." The mode is chosen
/// as it's activated.
#[test]
fn disciple_of_the_ring_chooses_a_mode_as_it_activates() {
    let s = Scenario::new()
        .battlefield(P0, &[DISCIPLE_OF_THE_RING])
        .battlefield(P1, &[BEAR_CUB])
        .graveyard(P0, &[GIANT_GROWTH])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let disciple = s.find_on_battlefield(P0, &DISCIPLE_OF_THE_RING).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let growth = s.player(P0).graveyard[0];
    let s = apply(
        &s,
        GameAction::activate(P0, disciple, 0)
            .mode(2)
            .targets(vec![Target::Object(cub)])
            .payment(Payment {
                additional: vec![AdditionalCost::Exile(growth)],
                ..Payment::default()
            })
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    assert!(resolve_top(&s).object(cub).unwrap().tapped);
}

/// Aether Storm: "Pay 4 life: Destroy this enchantment. It can't be
/// regenerated. Any player may activate this ability."
#[test]
fn aether_storm_can_be_destroyed_by_its_controllers_opponent() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[AETHER_STORM])
        .build();
    let storm = s.find_on_battlefield(P0, &AETHER_STORM).unwrap();
    let s = resolve_top(&activate(&s, P1, storm, 1, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P1).life, 16);
    assert!(s.find_on_battlefield(P0, &AETHER_STORM).is_none());
}

/// Clash of Wills: "Counter target spell unless its controller pays {X}":
/// X is this spell's X.
#[test]
fn clash_of_wills_asks_for_its_own_x() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[BEAR_CUB])
        .mana(P1, ManaType::Green, 2)
        .hand(P0, &[CLASH_OF_WILLS])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = cast(&s, P1, &BEAR_CUB, vec![], Payment::from_pool());
    let s = act(&s, GameAction::pass(P1));
    let cub = spell_at(&s, 0);
    let clash = s.find_in_hand(P0, &CLASH_OF_WILLS).unwrap();
    let s = apply(
        &s,
        GameAction::cast(P0, clash)
            .targets(vec![Target::Object(cub)])
            .x(3)
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    let s = resolve_top(&s);
    match &s.pending {
        Some(Decision::EffectChoice {
            player,
            choice: EffectChoice::PayCost { mana, .. },
            ..
        }) => {
            assert_eq!(*player, P1);
            assert_eq!(mana, &ManaCost::parse("{3}").unwrap());
        }
        other => panic!("{other:?}"),
    }
}

/// Power Sink: unpaid, the spell is countered, its controller's lands with
/// mana abilities are tapped and their unspent mana is lost.
#[test]
fn power_sink_counters_and_drains_the_unpaid() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[BEAR_CUB])
        .battlefield(P1, &[FOREST, FOREST])
        .mana(P1, ManaType::Green, 3)
        .hand(P0, &[POWER_SINK])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = cast(
        &s,
        P1,
        &BEAR_CUB,
        vec![],
        Payment::from_pool().with_pool(vec![0, 1]),
    );
    let s = act(&s, GameAction::pass(P1));
    let cub = spell_at(&s, 0);
    let sink = s.find_in_hand(P0, &POWER_SINK).unwrap();
    let s = apply(
        &s,
        GameAction::cast(P0, sink)
            .targets(vec![Target::Object(cub)])
            .x(3)
            .payment(Payment::from_pool())
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    let s = pay(&resolve_top(&s), P1, None);
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    let forests = s.find_all_on_battlefield(P1, &FOREST);
    assert!(forests.iter().all(|f| s.object(*f).unwrap().tapped));
    assert_eq!(s.player(P1).mana_pool.total(), 0);
}

/// Arcane Laboratory: "Each player can't cast more than one spell each
/// turn" (rule 601.2i: the second or later spell).
#[test]
fn arcane_laboratory_allows_one_spell_each_turn() {
    let s = Scenario::new()
        .battlefield(P1, &[ARCANE_LABORATORY])
        .hand(P0, &[GIANT_GROWTH, GIANT_GROWTH])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 2)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GIANT_GROWTH,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert!(
        try_cast(
            &s,
            P0,
            &GIANT_GROWTH,
            vec![Target::Object(cub)],
            Payment::from_pool()
        )
        .is_err()
    );
}

// ----- Bone to Ash – Cloud Sprite ----------------------------------------------

/// Answers a pending `OrderCards` with the card `first` on top.
fn order_with_first(s: &GameState, player: PlayerId, first: &OracleId) -> GameState {
    let cards = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::OrderCards { cards, .. },
            ..
        }) => cards.clone(),
        other => panic!("expected an order-cards decision, got {other:?}"),
    };
    let (mut order, rest): (Vec<ObjectId>, Vec<ObjectId>) = cards
        .into_iter()
        .partition(|id| s.object(*id).unwrap().card.oracle_id.as_ref() == Some(first));
    order.extend(rest);
    choose(s, player, order)
}

fn library_card(s: &GameState, p: PlayerId, index: usize) -> Option<OracleId> {
    s.player(p)
        .library
        .get(index)
        .and_then(|id| s.object(*id))
        .and_then(|o| o.card.oracle_id.clone())
}

/// "Counter target creature spell. Draw a card."
#[test]
fn bone_to_ash_counters_a_creature_spell_and_draws() {
    let s = Scenario::new()
        .hand(P0, &[BONE_TO_ASH])
        .hand(P1, &[BEAR_CUB])
        .library(P0, &[ISLAND])
        .mana(P0, ManaType::Blue, 4)
        .mana(P1, ManaType::Green, 2)
        .active_player(P1)
        .build();
    let s = cast(&s, P1, &BEAR_CUB, vec![], Payment::from_pool());
    let bear = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P1));
    let s = cast(
        &s,
        P0,
        &BONE_TO_ASH,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert!(s.stack.is_empty());
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
}

/// "Return target permanent to its owner's hand."
#[test]
fn boomerang_returns_any_permanent() {
    let s = Scenario::new()
        .hand(P0, &[BOOMERANG])
        .battlefield(P1, &[FOREST])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BOOMERANG,
        vec![Target::Object(forest)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P1, &FOREST).is_some());
}

/// "Target player draws X cards."
#[test]
fn braingeyser_makes_the_target_player_draw_x() {
    let s = Scenario::new()
        .hand(P0, &[BRAINGEYSER])
        .library(P1, &[ISLAND; 4])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &BRAINGEYSER,
        vec![Target::Player(P1)],
        3,
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).hand.len(), 3);
    assert_eq!(s.player(P1).library.len(), 1);
}

/// "Draw three cards, then put two cards from your hand on top of your
/// library in any order."
#[test]
fn brainstorm_draws_three_and_puts_two_back() {
    let s = Scenario::new()
        .hand(P0, &[BRAINSTORM, SWAMP])
        .library(P0, &[BEAR_CUB, SERRA_ANGEL, FOREST, MOUNTAIN])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let s = resolve_top(&cast(&s, P0, &BRAINSTORM, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).hand.len(), 4);
    let swamp = s.find_in_hand(P0, &SWAMP).unwrap();
    let bear = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    let s = choose(&s, P0, vec![swamp, bear]);
    let s = order_with_first(&s, P0, &SWAMP);
    assert_eq!(top_of_library(&s, P0), Some(SWAMP));
    assert_eq!(library_card(&s, P0, 1), Some(BEAR_CUB));
    assert_eq!(library_card(&s, P0, 2), Some(MOUNTAIN));
    assert!(s.find_in_hand(P0, &SERRA_ANGEL).is_some());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert_eq!(s.player(P0).hand.len(), 2);
}

/// "Search target opponent's library for a creature card and put that card
/// onto the battlefield under your control. Then that player shuffles."
#[test]
fn bribery_puts_an_opponents_creature_onto_the_battlefield_under_your_control() {
    let s = Scenario::new()
        .hand(P0, &[BRIBERY])
        .library(P1, &[ISLAND, SERRA_ANGEL, FOREST])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BRIBERY,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let island = find_in_library(&s, P1, &ISLAND).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![island]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "not a creature card"
    );
    let angel = find_in_library(&s, P1, &SERRA_ANGEL).unwrap();
    let s = choose(&s, P0, vec![angel]);
    let angel = s
        .find_on_battlefield(P0, &SERRA_ANGEL)
        .expect("under P0's control");
    assert_eq!(s.object(angel).unwrap().owner, P1);
    assert_eq!(s.player(P1).library.len(), 2);
}

/// "{2}{U}{U}: Look at the top five cards of your library, put one of them
/// into your hand, and exile the rest."
#[test]
fn browse_takes_one_of_five_and_exiles_the_rest() {
    let s = Scenario::new()
        .battlefield(P0, &[BROWSE])
        .library(
            P0,
            &[ISLAND, FOREST, SERRA_ANGEL, SWAMP, MOUNTAIN, BEAR_CUB],
        )
        .mana(P0, ManaType::Blue, 4)
        .build();
    let browse = s.find_on_battlefield(P0, &BROWSE).unwrap();
    let index = ability_index(&s, browse, "top five cards");
    let s = resolve_top(&activate(&s, P0, browse, index, vec![], Payment::from_pool()).unwrap());
    let angel = find_in_library(&s, P0, &SERRA_ANGEL).unwrap();
    let s = choose(&s, P0, vec![angel]);
    assert!(s.find_in_hand(P0, &SERRA_ANGEL).is_some());
    assert_eq!(s.exile.len(), 4);
    assert_eq!(s.player(P0).library.len(), 1);
    assert_eq!(top_of_library(&s, P0), Some(BEAR_CUB));
}

/// "Counter target spell unless its controller pays {3}. Spell mastery — If
/// there are two or more instant and/or sorcery cards in your graveyard,
/// scry 2."
#[test]
fn calculated_dismissal_counters_unless_paid_and_scries_with_spell_mastery() {
    for (pays, mastery) in [(false, false), (false, true), (true, false)] {
        let mut sc = Scenario::new()
            .hand(P0, &[CALCULATED_DISMISSAL])
            .hand(P1, &[LIGHTNING_BOLT])
            .library(P0, &[ISLAND, FOREST])
            .mana(P0, ManaType::Blue, 3)
            .mana(P1, ManaType::Red, 4)
            .active_player(P1);
        if mastery {
            sc = sc.graveyard(P0, &[OPT, ANCESTRAL_RECALL]);
        }
        let s = sc.build();
        let s = cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Player(P0)],
            Payment::from_pool(),
        );
        let bolt = spell_at(&s, 0);
        let s = act(&s, GameAction::pass(P1));
        let s = cast(
            &s,
            P0,
            &CALCULATED_DISMISSAL,
            vec![Target::Object(bolt)],
            Payment::from_pool(),
        );
        let s = resolve_top(&s);
        let s = pay(
            &s,
            P1,
            if pays {
                Some(Payment::from_pool())
            } else {
                None
            },
        );
        if mastery {
            assert!(matches!(
                s.pending,
                Some(Decision::EffectChoice {
                    choice: EffectChoice::Scry { .. },
                    ..
                })
            ));
            let forest = find_in_library(&s, P0, &ISLAND).unwrap();
            let s = choose(&s, P0, vec![forest]);
            assert_eq!(bottom_of_library(&s, P0), Some(ISLAND));
            assert!(s.find_in_graveyard(P1, &LIGHTNING_BOLT).is_some());
        } else {
            assert!(s.pending.is_none(), "no scry without spell mastery");
            if pays {
                let s = resolve_top(&s);
                assert_eq!(s.player(P0).life, 17);
            } else {
                assert!(s.stack.is_empty());
                assert!(s.find_in_graveyard(P1, &LIGHTNING_BOLT).is_some());
                assert_eq!(s.player(P0).life, 20);
            }
        }
    }
}

/// "Return target instant or sorcery card from your graveyard to your hand."
#[test]
fn call_to_mind_returns_an_instant_or_sorcery() {
    let s = Scenario::new()
        .hand(P0, &[CALL_TO_MIND])
        .graveyard(P0, &[OPT, BEAR_CUB])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let opt = s.find_in_graveyard(P0, &OPT).unwrap();
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &CALL_TO_MIND,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &CALL_TO_MIND,
        vec![Target::Object(opt)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P0, &OPT).is_some());
}

/// "Return up to three target creatures to their owners' hands."
#[test]
fn captivating_gyre_bounces_up_to_three_creatures() {
    let s = Scenario::new()
        .hand(P0, &[CAPTIVATING_GYRE])
        .battlefield(P0, &[AIR_ELEMENTAL])
        .battlefield(P1, &[BEAR_CUB, SERRA_ANGEL, BEAR_CUB])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let air = s.find_on_battlefield(P0, &AIR_ELEMENTAL).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let bears = s.find_all_on_battlefield(P1, &BEAR_CUB);
    let four = vec![
        Target::Object(air),
        Target::Object(angel),
        Target::Object(bears[0]),
        Target::Object(bears[1]),
    ];
    assert!(try_cast(&s, P0, &CAPTIVATING_GYRE, four, Payment::from_pool()).is_err());
    let s = resolve_top(&cast(
        &s,
        P0,
        &CAPTIVATING_GYRE,
        vec![
            Target::Object(air),
            Target::Object(angel),
            Target::Object(bears[0]),
        ],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P0, &AIR_ELEMENTAL).is_some());
    assert!(s.find_in_hand(P1, &SERRA_ANGEL).is_some());
    assert!(s.find_in_hand(P1, &BEAR_CUB).is_some());
    assert_eq!(s.find_all_on_battlefield(P1, &BEAR_CUB).len(), 1);
}

/// "Flash. Enchant creature. When this Aura enters, tap enchanted creature.
/// Enchanted creature doesn't untap during its controller's untap step."
#[test]
fn capture_sphere_is_cast_at_instant_speed_and_locks_a_creature() {
    let s = Scenario::new()
        .hand(P0, &[CAPTURE_SPHERE])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Blue, 4)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .active_player(P1)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = act(&s, GameAction::pass(P1));
    let s = cast(
        &s,
        P0,
        &CAPTURE_SPHERE,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = resolve_top(&s);
    assert!(is_tapped(&s, bear));
    let s = advance_until(&s, at_step(3, Step::Upkeep));
    assert!(is_tapped(&s, bear), "stays tapped through its untap step");
}

/// "Draw two cards, then discard a card."
#[test]
fn catalog_draws_two_then_discards_one() {
    let s = Scenario::new()
        .hand(P0, &[CATALOG, SWAMP])
        .library(P0, &[ISLAND, FOREST])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &CATALOG, vec![], Payment::from_pool()));
    let swamp = s.find_in_hand(P0, &SWAMP).unwrap();
    let s = choose(&s, P0, vec![swamp]);
    assert!(s.find_in_graveyard(P0, &SWAMP).is_some());
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert_eq!(s.player(P0).hand.len(), 2);
}

/// "When this creature enters, draw three cards, then put two cards from
/// your hand on top of your library in any order."
#[test]
fn cavalier_of_gales_brainstorms_on_entering() {
    let s = Scenario::new()
        .hand(P0, &[CAVALIER_OF_GALES])
        .library(P0, &[BEAR_CUB, SERRA_ANGEL, FOREST, MOUNTAIN])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CAVALIER_OF_GALES,
        vec![],
        Payment::from_pool(),
    ));
    let cavalier = s.find_on_battlefield(P0, &CAVALIER_OF_GALES).unwrap();
    assert!(s.has_keyword(cavalier, Keyword::Flying));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 3);
    let bear = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![bear, forest]);
    let s = order_with_first(&s, P0, &FOREST);
    assert_eq!(top_of_library(&s, P0), Some(FOREST));
    assert_eq!(library_card(&s, P0, 1), Some(BEAR_CUB));
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// "When this creature dies, shuffle it into its owner's library, then
/// scry 2."
#[test]
fn cavalier_of_gales_shuffles_itself_into_the_library_and_scries_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[CAVALIER_OF_GALES])
        .hand(P0, &[HEROS_DOWNFALL])
        .library(P0, &[ISLAND, FOREST, SWAMP])
        .mana(P0, ManaType::Black, 3)
        .build();
    let cavalier = s.find_on_battlefield(P0, &CAVALIER_OF_GALES).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &HEROS_DOWNFALL,
        vec![Target::Object(cavalier)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &CAVALIER_OF_GALES).is_some());
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &CAVALIER_OF_GALES).is_none());
    assert_eq!(s.player(P0).library.len(), 4);
    assert!(find_in_library(&s, P0, &CAVALIER_OF_GALES).is_some());
    let s = keep_all(&s);
    assert!(s.pending.is_none());
}

/// "Flash. Flying. This creature gets +1/+1 as long as you control a Yanling
/// planeswalker."
#[test]
fn celestial_messenger_grows_with_a_yanling_planeswalker() {
    let yanling = || {
        CardDefinition::planeswalker(
            OracleId::new("test-yanling"),
            "Test Yanling",
            "{2}{U}{U}",
            "Yanling",
            3,
        )
    };
    let s = Scenario::new()
        .battlefield(P0, &[CELESTIAL_MESSENGER])
        .build();
    let messenger = s.find_on_battlefield(P0, &CELESTIAL_MESSENGER).unwrap();
    assert!(s.has_keyword(messenger, Keyword::Flash));
    assert!(s.has_keyword(messenger, Keyword::Flying));
    assert_eq!(
        (s.power(messenger), s.toughness(messenger)),
        (Some(3), Some(2))
    );

    let s = Scenario::new()
        .battlefield(P0, &[CELESTIAL_MESSENGER])
        .permanent(P0, yanling())
        .build();
    let messenger = s.find_on_battlefield(P0, &CELESTIAL_MESSENGER).unwrap();
    assert_eq!(
        (s.power(messenger), s.toughness(messenger)),
        (Some(4), Some(3))
    );

    // An opponent's Yanling doesn't count.
    let s = Scenario::new()
        .battlefield(P0, &[CELESTIAL_MESSENGER])
        .permanent(P1, yanling())
        .build();
    let messenger = s.find_on_battlefield(P0, &CELESTIAL_MESSENGER).unwrap();
    assert_eq!(s.power(messenger), Some(3));
}

/// "Whenever this creature deals combat damage to a player, return up to
/// that many target permanents that player controls to their owner's hand."
#[test]
fn cephalid_constable_bounces_as_many_permanents_as_the_damage_it_dealt() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[CEPHALID_CONSTABLE, ISLAND])
        .battlefield(P1, &[FOREST, SWAMP])
        .build();
    let constable = s.find_on_battlefield(P0, &CEPHALID_CONSTABLE).unwrap();
    let island = s.find_on_battlefield(P0, &ISLAND).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let swamp = s.find_on_battlefield(P1, &SWAMP).unwrap();
    let s = attack(&s, P0, &[constable], P1);
    let s = advance_until(&s, |s| {
        s.pending.is_some() && s.turn.step == Step::CombatDamage
    });
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    for targets in [
        vec![Target::Object(forest), Target::Object(swamp)],
        vec![Target::Object(island)],
    ] {
        assert!(
            apply(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets
                },
                &ApplyFlags::NONE
            )
            .is_err(),
            "one damage: at most one permanent, and only the damaged player's"
        );
    }
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(forest)]));
    assert!(s.find_in_hand(P1, &FOREST).is_some());
    assert!(s.find_on_battlefield(P1, &SWAMP).is_some());
}

/// "Flying. Protection from red. Sacrifice this creature: Counter target
/// spell that targets you."
#[test]
fn cerulean_drake_counters_a_spell_that_targets_you() {
    let s = Scenario::new()
        .battlefield(P0, &[CERULEAN_DRAKE, BEAR_CUB])
        .hand(P1, &[LIGHTNING_BOLT, SHOCK])
        .mana(P1, ManaType::Red, 2)
        .active_player(P1)
        .build();
    let drake = s.find_on_battlefield(P0, &CERULEAN_DRAKE).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(s.has_keyword(drake, Keyword::Flying));
    assert!(
        try_cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Object(drake)],
            Payment::from_pool()
        )
        .is_err(),
        "protection from red"
    );
    let index = ability_index(&s, drake, "Counter target spell");

    // A spell that targets a creature isn't a legal target.
    let at_bear = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    );
    let shock = spell_at(&at_bear, 0);
    let at_bear = act(&at_bear, GameAction::pass(P1));
    assert!(
        activate(
            &at_bear,
            P0,
            drake,
            index,
            vec![Target::Object(shock)],
            Payment::default()
        )
        .is_err()
    );

    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let bolt = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P1));
    let s = activate(
        &s,
        P0,
        drake,
        index,
        vec![Target::Object(bolt)],
        Payment::default(),
    )
    .unwrap();
    assert!(s.find_in_graveyard(P0, &CERULEAN_DRAKE).is_some());
    let s = resolve_top(&s);
    assert!(s.stack.is_empty());
    assert!(s.find_in_graveyard(P1, &LIGHTNING_BOLT).is_some());
    assert_eq!(s.player(P0).life, 20);
}

/// "Flying. Whenever this creature attacks, target creature you control
/// gains flying until end of turn."
#[test]
fn chasm_drake_gives_a_creature_flying_as_it_attacks() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[CHASM_DRAKE, BEAR_CUB])
        .battlefield(P1, &[AIR_ELEMENTAL])
        .build();
    let drake = s.find_on_battlefield(P0, &CHASM_DRAKE).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let air = s.find_on_battlefield(P1, &AIR_ELEMENTAL).unwrap();
    assert!(s.has_keyword(drake, Keyword::Flying));
    let s = attack(&s, P0, &[drake], P1);
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(air)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "a creature you control"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    assert!(s.has_keyword(bear, Keyword::Flying));
}

/// "Whenever you draw a card, put a +1/+1 counter on this creature."
#[test]
fn chasm_skulker_grows_with_each_card_drawn() {
    let s = Scenario::new()
        .battlefield(P0, &[CHASM_SKULKER])
        .hand(P0, &[ANCESTRAL_RECALL])
        .library(P0, &[ISLAND; 3])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let skulker = s.find_on_battlefield(P0, &CHASM_SKULKER).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ANCESTRAL_RECALL,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 3, "one trigger per card drawn");
    let s = resolve_top(&resolve_top(&resolve_top(&s)));
    assert_eq!((s.power(skulker), s.toughness(skulker)), (Some(4), Some(4)));
}

/// "When this creature dies, create X 1/1 blue Squid creature tokens with
/// islandwalk, where X is the number of +1/+1 counters on this creature."
#[test]
fn chasm_skulker_leaves_a_squid_per_counter_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[CHASM_SKULKER])
        .counters(P0, &CHASM_SKULKER, CounterKind::PlusOnePlusOne, 2)
        .hand(P0, &[HEROS_DOWNFALL])
        .mana(P0, ManaType::Black, 3)
        .build();
    let skulker = s.find_on_battlefield(P0, &CHASM_SKULKER).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &HEROS_DOWNFALL,
        vec![Target::Object(skulker)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let squids: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Squid Token")
        .map(|o| o.id)
        .collect();
    assert_eq!(squids.len(), 2);
    assert!(s.has_keyword(squids[0], Keyword::Islandwalk));
    assert_eq!(s.power(squids[0]), Some(1));
}

/// "Artifact spells you cast have convoke."
#[test]
fn chief_engineer_gives_artifact_spells_convoke() {
    let s = Scenario::new()
        .battlefield(P0, &[CHIEF_ENGINEER, AIR_ELEMENTAL])
        .hand(P0, &[GILDED_LOTUS, BEAR_CUB])
        .mana(P0, ManaType::Green, 3)
        .build();
    let engineer = s.find_on_battlefield(P0, &CHIEF_ENGINEER).unwrap();
    let air = s.find_on_battlefield(P0, &AIR_ELEMENTAL).unwrap();
    let convoke = Payment {
        additional: vec![AdditionalCost::Convoke(vec![engineer, air])],
        ..Payment::from_pool()
    };
    assert!(
        try_cast(&s, P0, &BEAR_CUB, vec![], convoke.clone()).is_err(),
        "a creature spell has no convoke"
    );
    let s = cast(&s, P0, &GILDED_LOTUS, vec![], convoke);
    assert!(s.object(engineer).unwrap().tapped);
    assert!(s.object(air).unwrap().tapped);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &GILDED_LOTUS).is_some());
}

/// "Red spells cost {2} more to cast."
#[test]
fn chill_taxes_red_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[CHILL])
        .hand(P0, &[LIGHTNING_BOLT, OPT])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Blue, 1)
        .library(P0, &[ISLAND, ISLAND])
        .build();
    assert!(
        try_cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err()
    );
    // A blue spell costs what it costs.
    let opt = try_cast(&s, P0, &OPT, vec![], Payment::from_pool()).unwrap();
    assert_eq!(opt.player(P0).mana_pool.get(ManaType::Blue), 0);

    let s = Scenario::new().mana(P0, ManaType::Red, 2).add_to(&s);
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 17);
}

/// "Put target creature into its owner's library second from the top."
#[test]
fn chronostutter_puts_a_creature_second_from_the_top() {
    let s = Scenario::new()
        .hand(P0, &[CHRONOSTUTTER])
        .battlefield(P1, &[SERRA_ANGEL])
        .library(P1, &[ISLAND, FOREST])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CHRONOSTUTTER,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert_eq!(top_of_library(&s, P1), Some(ISLAND));
    assert_eq!(library_card(&s, P1, 1), Some(SERRA_ANGEL));
    assert_eq!(s.player(P1).library.len(), 3);
}

/// "Enchant creature. When this Aura enters, tap enchanted creature.
/// Enchanted creature doesn't untap during its controller's untap step."
#[test]
fn claustrophobia_taps_and_locks_a_creature() {
    let s = Scenario::new()
        .hand(P0, &[CLAUSTROPHOBIA])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Blue, 3)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CLAUSTROPHOBIA,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(is_tapped(&s, bear));
    let s = advance_until(&s, at_step(2, Step::Upkeep));
    assert!(is_tapped(&s, bear), "stays tapped through its untap step");
}

/// "You may have this creature enter as a copy of any creature on the
/// battlefield."
#[test]
fn clone_enters_as_a_copy_of_any_creature() {
    let s = Scenario::new()
        .hand(P0, &[CLONE])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(&s, P0, &CLONE, vec![], Payment::from_pool()));
    let s = choose(&s, P0, vec![angel]);
    let copy = s
        .find_on_battlefield(P0, &SERRA_ANGEL)
        .expect("Clone entered as a copy");
    assert!(s.has_keyword(copy, Keyword::Flying));
    assert_eq!((s.power(copy), s.toughness(copy)), (Some(4), Some(4)));
}

/// P1 attacks P0 with Bear Cub and Air Elemental; whether `blocker` (P0's)
/// may block each.
fn blocks_bear_and_flyer(card: &OracleId) -> (bool, bool) {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, std::slice::from_ref(card))
        .battlefield(P1, &[BEAR_CUB, AIR_ELEMENTAL])
        .active_player(P1)
        .build();
    let blocker = s.find_on_battlefield(P0, card).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let air = s.find_on_battlefield(P1, &AIR_ELEMENTAL).unwrap();
    let s = attack(&s, P1, &[bear, air], P0);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let blocks = |attacker| {
        apply(
            &s,
            GameAction::declare_blockers(P0, vec![BlockDeclaration { blocker, attacker }]).build(),
            &ApplyFlags::NONE,
        )
        .is_ok()
    };
    (blocks(bear), blocks(air))
}

/// "Flying. This creature can block only creatures with flying."
#[test]
fn cloud_elemental_blocks_only_flyers() {
    let s = Scenario::new().battlefield(P0, &[CLOUD_ELEMENTAL]).build();
    let elemental = s.find_on_battlefield(P0, &CLOUD_ELEMENTAL).unwrap();
    assert!(s.has_keyword(elemental, Keyword::Flying));
    assert_eq!(blocks_bear_and_flyer(&CLOUD_ELEMENTAL), (false, true));
}

/// "Flying. This creature can block only creatures with flying."
#[test]
fn cloud_sprite_blocks_only_flyers() {
    let s = Scenario::new().battlefield(P0, &[CLOUD_SPRITE]).build();
    let sprite = s.find_on_battlefield(P0, &CLOUD_SPRITE).unwrap();
    assert!(s.has_keyword(sprite, Keyword::Flying));
    assert_eq!(blocks_bear_and_flyer(&CLOUD_SPRITE), (false, true));
}

/// "Flying. When this creature enters, draw a card."
#[test]
fn cloudkin_seer_draws_a_card_on_entering() {
    let s = Scenario::new()
        .hand(P0, &[CLOUDKIN_SEER])
        .library(P0, &[ISLAND])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &CLOUDKIN_SEER, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    let seer = s.find_on_battlefield(P0, &CLOUDKIN_SEER).unwrap();
    assert!(s.has_keyword(seer, Keyword::Flying));
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
}

/// "Sacrifice a land: This creature gains flying until end of turn."
#[test]
fn coastal_hornclaw_sacrifices_a_land_to_fly() {
    let s = Scenario::new()
        .battlefield(P0, &[COASTAL_HORNCLAW, ISLAND])
        .build();
    let hornclaw = s.find_on_battlefield(P0, &COASTAL_HORNCLAW).unwrap();
    let island = s.find_on_battlefield(P0, &ISLAND).unwrap();
    assert!(!s.has_keyword(hornclaw, Keyword::Flying));
    let index = ability_index(&s, hornclaw, "Sacrifice a land");
    let s = activate(
        &s,
        P0,
        hornclaw,
        index,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Sacrifice(island)],
            ..Payment::default()
        },
    )
    .unwrap();
    assert!(s.find_in_graveyard(P0, &ISLAND).is_some());
    let s = resolve_top(&s);
    assert!(s.has_keyword(hornclaw, Keyword::Flying));
}

/// Attacks P1 with `attacker` (P0's, unblocked) and stops at the first
/// effect choice after combat damage.
fn hit_until_choice(s: &GameState, attacker: ObjectId) -> GameState {
    let s = hit_unblocked(s, attacker);
    advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::EffectChoice { .. }))
    })
}

/// "Whenever a creature you control deals combat damage to an opponent, you
/// may draw a card."
#[test]
fn coastal_piracy_may_draw_on_combat_damage() {
    for (answer, drawn) in [(1, 1), (0, 0)] {
        let s = Scenario::new()
            .battlefield(P0, &[COASTAL_PIRACY, BEAR_CUB])
            .library(P0, &[ISLAND])
            .build();
        let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
        let s = hit_until_choice(&s, bear);
        assert_eq!(s.player(P1).life, 18);
        let s = option(&s, P0, answer);
        assert_eq!(s.player(P0).hand.len(), drawn);
    }
}

/// "Enchant creature. Whenever enchanted creature deals damage to an
/// opponent, you may draw a card."
#[test]
fn curiosity_may_draw_when_the_enchanted_creature_hits_an_opponent() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &CURIOSITY, P0, &BEAR_CUB)
        .library(P0, &[ISLAND])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = hit_until_choice(&s, bear);
    let s = option(&s, P0, 1);
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
}

/// "Islandwalk. Whenever this creature attacks, you may exile target
/// creature defending player controls until this creature leaves the
/// battlefield."
#[test]
fn colossal_whale_exiles_a_creature_until_it_leaves() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[COLOSSAL_WHALE, ISLAND, ISLAND])
        .hand(P0, &[BOOMERANG])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let whale = s.find_on_battlefield(P0, &COLOSSAL_WHALE).unwrap();
    assert!(s.has_keyword(whale, Keyword::Islandwalk));
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = declare_attack(&s, &[whale]).unwrap();
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    let s = choose_targets(&s, P0, vec![Target::Object(bear)]);
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    exiled(&s, &BEAR_CUB);

    let islands: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.oracle_id.as_ref() == Some(&ISLAND))
        .map(|o| o.id)
        .collect();
    let s = cast(
        &s,
        P0,
        &BOOMERANG,
        vec![Target::Object(whale)],
        Payment::tap(&islands),
    );
    let s = resolve_top(&s);
    let s = resolve_top(&s);
    assert!(
        s.find_on_battlefield(P1, &BEAR_CUB).is_some(),
        "returned under its owner's control"
    );
}

/// "Draw three cards." / "Draw two cards."
#[test]
fn concentrate_and_counsel_of_the_soratami_draw() {
    for (card, n) in [(CONCENTRATE, 3), (COUNSEL_OF_THE_SORATAMI, 2)] {
        let s = Scenario::new()
            .hand(P0, std::slice::from_ref(&card))
            .library(P0, &[ISLAND, ISLAND, ISLAND, ISLAND])
            .mana(P0, ManaType::Blue, 4)
            .build();
        let s = resolve_top(&cast(&s, P0, &card, vec![], Payment::from_pool()));
        assert_eq!(s.player(P0).hand.len(), n);
    }
}

/// "Enchant creature. You control enchanted creature."
#[test]
fn control_magic_steals_a_creature() {
    let s = Scenario::new()
        .hand(P0, &[CONTROL_MAGIC])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CONTROL_MAGIC,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
}

/// P1 casts Lightning Bolt at P0, and P0 answers with `counter` (a spell
/// targeting the Bolt, paid from P0's `blue` pool).
fn bolt_answered_by(counter: &OracleId, blue: u32, p1_red: u32) -> GameState {
    let s = Scenario::new()
        .hand(P0, std::slice::from_ref(counter))
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Blue, blue)
        .mana(P1, ManaType::Red, p1_red)
        .active_player(P1)
        .build();
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let bolt = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P1));
    let s = cast(
        &s,
        P0,
        counter,
        vec![Target::Object(bolt)],
        Payment::from_pool(),
    );
    resolve_top(&s)
}

/// "Counter target spell unless its controller pays {4}."
#[test]
fn convolute_counters_unless_four_is_paid() {
    let s = bolt_answered_by(&CONVOLUTE, 3, 5);
    let s = pay(&s, P1, None);
    assert!(s.stack.is_empty());
    assert!(s.find_in_graveyard(P1, &LIGHTNING_BOLT).is_some());
    assert_eq!(s.player(P0).life, 20);

    let s = bolt_answered_by(&CONVOLUTE, 3, 5);
    let s = pay(&s, P1, Some(Payment::from_pool()));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 17);
}

/// "Counter target spell."
#[test]
fn counterspell_counters_a_spell() {
    let s = bolt_answered_by(&COUNTERSPELL, 2, 1);
    assert!(s.stack.is_empty());
    assert!(s.find_in_graveyard(P1, &LIGHTNING_BOLT).is_some());
    assert_eq!(s.player(P0).life, 20);
}

/// "{T}, Sacrifice this creature: Counter target spell."
#[test]
fn daring_apprentice_sacrifices_itself_to_counter_a_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[DARING_APPRENTICE])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .active_player(P1)
        .build();
    let apprentice = s.find_on_battlefield(P0, &DARING_APPRENTICE).unwrap();
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let bolt = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P1));
    let index = ability_index(&s, apprentice, "Counter target spell");
    let s = activate(
        &s,
        P0,
        apprentice,
        index,
        vec![Target::Object(bolt)],
        Payment::default(),
    )
    .unwrap();
    assert!(s.find_in_graveyard(P0, &DARING_APPRENTICE).is_some());
    let s = resolve_top(&s);
    assert!(s.stack.is_empty());
    assert!(s.find_in_graveyard(P1, &LIGHTNING_BOLT).is_some());
    assert_eq!(s.player(P0).life, 20);
}

/// "You may have this enchantment enter as a copy of any artifact on the
/// battlefield, except it's an enchantment in addition to its other types."
#[test]
fn copy_artifact_copies_an_artifact_and_stays_an_enchantment() {
    let s = Scenario::new()
        .hand(P0, &[COPY_ARTIFACT])
        .battlefield(P1, &[GILDED_LOTUS])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let lotus = s.find_on_battlefield(P1, &GILDED_LOTUS).unwrap();
    let s = resolve_top(&cast(&s, P0, &COPY_ARTIFACT, vec![], Payment::from_pool()));
    let s = choose(&s, P0, vec![lotus]);
    let copy = s
        .find_on_battlefield(P0, &GILDED_LOTUS)
        .expect("entered as a copy");
    let c = s.characteristics(copy).unwrap();
    assert!(c.has_type(CardType::Artifact));
    assert!(c.has_type(CardType::Enchantment));
}

/// "Defender. When this creature enters, create a 1/1 blue Squid creature
/// token with islandwalk."
#[test]
fn coral_barrier_makes_a_squid() {
    let s = Scenario::new()
        .hand(P0, &[CORAL_BARRIER])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &CORAL_BARRIER, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    let barrier = s.find_on_battlefield(P0, &CORAL_BARRIER).unwrap();
    assert!(s.has_keyword(barrier, Keyword::Defender));
    let squids: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.is_token && o.card.name == "Squid Token")
        .map(|o| o.id)
        .collect();
    assert_eq!(squids.len(), 1);
    assert!(s.has_keyword(squids[0], Keyword::Islandwalk));
    assert_eq!(
        (s.power(squids[0]), s.toughness(squids[0])),
        (Some(1), Some(1))
    );
}

/// Coral Eel and Coral Merfolk: vanilla 2/1s.
#[test]
fn coral_eel_and_coral_merfolk_are_vanilla_two_ones() {
    for card in [CORAL_EEL, CORAL_MERFOLK] {
        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(&card))
            .build();
        let id = s.find_on_battlefield(P0, &card).unwrap();
        assert_eq!((s.power(id), s.toughness(id)), (Some(2), Some(1)));
    }
}

/// "{T}: Target creature with power 2 or less can't be blocked this turn."
#[test]
fn crafty_pathmage_makes_a_small_creature_unblockable() {
    let s = Scenario::new()
        .battlefield(P0, &[CRAFTY_PATHMAGE, BEAR_CUB, SERRA_ANGEL])
        .battlefield(P1, &[AIR_ELEMENTAL])
        .build();
    let pathmage = s.find_on_battlefield(P0, &CRAFTY_PATHMAGE).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let blocker = s.find_on_battlefield(P1, &AIR_ELEMENTAL).unwrap();
    let index = ability_index(&s, pathmage, "can't be blocked");
    assert!(
        activate(
            &s,
            P0,
            pathmage,
            index,
            vec![Target::Object(angel)],
            Payment::default()
        )
        .is_err(),
        "power 4 is too big"
    );
    let s = activate(
        &s,
        P0,
        pathmage,
        index,
        vec![Target::Object(bear)],
        Payment::default(),
    )
    .unwrap();
    let s = resolve_top(&s);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bear], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let blocked = apply(
        &s,
        GameAction::declare_blockers(
            P1,
            vec![BlockDeclaration {
                blocker,
                attacker: bear,
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    );
    assert!(blocked.is_err(), "can't be blocked");
}

/// "Enchant creature. When enchanted creature dies, this Aura deals damage
/// equal to that creature's toughness to the creature's controller."
#[test]
fn creature_bond_hurts_the_controller_of_the_dead_creature() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB])
        .attached(P0, &CREATURE_BOND, P1, &BEAR_CUB)
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).life, 20);

    // Its controller, not its owner: P0 stole the creature first.
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[CONTROL_MAGIC, CREATURE_BOND, LIGHTNING_BOLT])
        .mana(P0, ManaType::Blue, 6)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CONTROL_MAGIC,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&cast(
        &s,
        P0,
        &CREATURE_BOND,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 18);
    assert_eq!(s.player(P1).life, 20);
}

/// Every permanent P0 controls that's a token copy of Serra Angel.
fn angel_tokens(s: &GameState) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == P0 && o.card.is_token && o.card.name == "Serra Angel")
        .map(|o| o.id)
        .collect()
}

/// Casts Dance of Many copying P1's Serra Angel; P0 keeps {U}{U} for
/// Boomerang.
fn dance_copying_an_angel() -> GameState {
    let s = Scenario::new()
        .hand(P0, &[DANCE_OF_MANY, BOOMERANG])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(&s, P0, &DANCE_OF_MANY, vec![], Payment::from_pool()));
    let s = choose_targets(&s, P0, vec![Target::Object(angel)]);
    let s = resolve_top(&s);
    assert_eq!(angel_tokens(&s).len(), 1, "a token copy of the Angel");
    s
}

/// "When this enchantment enters, create a token that's a copy of target
/// nontoken creature. When this enchantment leaves the battlefield, exile the
/// token."
#[test]
fn dance_of_many_exiles_the_token_when_it_leaves() {
    let s = dance_copying_an_angel();
    let dance = s.find_on_battlefield(P0, &DANCE_OF_MANY).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BOOMERANG,
        vec![Target::Object(dance)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &DANCE_OF_MANY).is_some());
    assert!(angel_tokens(&s).is_empty());
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
}

/// "When the token leaves the battlefield, sacrifice this enchantment."
#[test]
fn dance_of_many_is_sacrificed_when_the_token_leaves() {
    let s = dance_copying_an_angel();
    let token = angel_tokens(&s)[0];
    let s = resolve_top(&cast(
        &s,
        P0,
        &BOOMERANG,
        vec![Target::Object(token)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &DANCE_OF_MANY).is_none());
    assert!(s.find_in_graveyard(P0, &DANCE_OF_MANY).is_some());
}

/// "At the beginning of your upkeep, sacrifice this enchantment unless you
/// pay {U}{U}."
#[test]
fn dance_of_many_upkeep_costs_two_blue() {
    let start = || {
        Scenario::new()
            .battlefield(P0, &[DANCE_OF_MANY, ISLAND, ISLAND])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .active_player(P1)
            .turn(2)
            .step(Step::End)
            .build()
    };
    let at_upkeep = |s: &GameState| {
        advance_until(s, |s| {
            matches!(
                s.pending,
                Some(Decision::EffectChoice {
                    choice: EffectChoice::PayCost { .. },
                    ..
                })
            )
        })
    };
    let s = at_upkeep(&start());
    let islands: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.oracle_id.as_ref() == Some(&ISLAND))
        .map(|o| o.id)
        .collect();
    let s = pay(&s, P0, Some(Payment::tap(&islands)));
    assert!(s.find_on_battlefield(P0, &DANCE_OF_MANY).is_some());

    let s = at_upkeep(&start());
    let s = pay(&s, P0, None);
    assert!(s.find_in_graveyard(P0, &DANCE_OF_MANY).is_some());
}

/// "This creature can't attack unless defending player controls an Island.
/// When you control no Islands, sacrifice this creature."
#[test]
fn dandan_attacks_only_into_islands_and_needs_its_own() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[DANDAN, ISLAND])
        .build();
    let dandan = s.find_on_battlefield(P0, &DANDAN).unwrap();
    assert!(declare_attack(&s, &[dandan]).is_err());
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[DANDAN, ISLAND])
        .battlefield(P1, &[ISLAND])
        .build();
    let dandan = s.find_on_battlefield(P0, &DANDAN).unwrap();
    assert!(declare_attack(&s, &[dandan]).is_ok());

    // No Island of its controller's: the state trigger sacrifices it.
    let s = Scenario::new()
        .battlefield(P0, &[DANDAN])
        .battlefield(P1, &[ISLAND])
        .build();
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &DANDAN).is_some());
}

/// "Defender. {0}: This creature can attack this turn as though it didn't
/// have defender. Exile it at the beginning of the next end step."
#[test]
fn dark_maze_attacks_once_and_is_exiled() {
    let s = Scenario::new()
        .battlefield(P0, &[DARK_MAZE])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let maze = s.find_on_battlefield(P0, &DARK_MAZE).unwrap();
    let at_attack = |s: &GameState| {
        advance_until(s, |s| {
            matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
        })
    };
    assert!(declare_attack(&at_attack(&s), &[maze]).is_err(), "defender");

    let index = ability_index(&s, maze, "as though it didn't have defender");
    let s = resolve_top(&activate(&s, P0, maze, index, vec![], Payment::default()).unwrap());
    let s = declare_attack(&at_attack(&s), &[maze]).unwrap();
    let s = advance_until(&s, |s| s.find_on_battlefield(P0, &DARK_MAZE).is_none());
    assert_eq!(s.player(P1).life, 16);
    assert_eq!(s.turn.step, Step::End);
    exiled(&s, &DARK_MAZE);
}

/// "Each player shuffles their hand and graveyard into their library, then
/// draws seven cards. If it's your turn, end the turn."
#[test]
fn days_undoing_refills_both_hands_and_ends_the_turn() {
    let s = Scenario::new()
        .hand(P0, &[DAYS_UNDOING, OPT])
        .graveyard(P0, &[BEAR_CUB])
        .library(P0, &[ISLAND; 7])
        .hand(P1, &[LIGHTNING_BOLT])
        .graveyard(P1, &[FOREST])
        .library(P1, &[ISLAND; 7])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &DAYS_UNDOING, vec![], Payment::from_pool()));
    for p in [P0, P1] {
        assert_eq!(s.player(p).hand.len(), 7);
        assert_eq!(s.player(p).library.len(), 2);
        assert!(s.player(p).graveyard.is_empty());
    }
    exiled(&s, &DAYS_UNDOING);
    assert!(
        s.turn.number > 1 || s.turn.step == Step::Cleanup,
        "the turn ended"
    );
}

/// "This creature can't attack unless there are seven or more cards in your
/// graveyard."
#[test]
fn deep_sea_terror_attacks_only_with_seven_cards_in_graveyard() {
    for (cards, can) in [(6, false), (7, true)] {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[DEEP_SEA_TERROR])
            .graveyard(P0, &vec![ISLAND; cards])
            .graveyard(P1, &[ISLAND; 7])
            .build();
        let terror = s.find_on_battlefield(P0, &DEEP_SEA_TERROR).unwrap();
        assert_eq!(declare_attack(&s, &[terror]).is_ok(), can);
    }
}

/// "Change the target of target spell with a single target."
#[test]
fn deflection_redirects_a_spell_with_a_single_target() {
    let s = bolt_answered_by(&DEFLECTION, 4, 1);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            player: P0,
            choice: EffectChoice::NewTargets { .. },
            ..
        })
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!(s.player(P0).life, 20);
    assert_eq!(s.player(P1).life, 17);

    // A spell with no target can't be chosen.
    let s = Scenario::new()
        .hand(P0, &[DEFLECTION])
        .hand(P1, &[DIVINATION])
        .unknown_library(P1, 3)
        .mana(P0, ManaType::Blue, 4)
        .mana(P1, ManaType::Blue, 3)
        .active_player(P1)
        .build();
    let s = cast(&s, P1, &DIVINATION, vec![], Payment::from_pool());
    let divination = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P1));
    assert!(
        try_cast(
            &s,
            P0,
            &DEFLECTION,
            vec![Target::Object(divination)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// "Enchant creature. Enchanted creature doesn't untap during its
/// controller's untap step."
#[test]
fn dehydration_keeps_the_creature_tapped() {
    let s = Scenario::new()
        .hand(P0, &[DEHYDRATION])
        .battlefield_tapped(P1, &[BEAR_CUB, AIR_ELEMENTAL])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .mana(P0, ManaType::Blue, 4)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let air = s.find_on_battlefield(P1, &AIR_ELEMENTAL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DEHYDRATION,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::PrecombatMain
    });
    assert!(s.object(bear).unwrap().tapped, "stayed tapped");
    assert!(!s.object(air).unwrap().tapped, "untapped as usual");
}

/// "Tap all creatures without flying."
#[test]
fn deluge_taps_every_creature_without_flying() {
    let s = Scenario::new()
        .hand(P0, &[DELUGE])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB, AIR_ELEMENTAL])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let mine = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let air = s.find_on_battlefield(P1, &AIR_ELEMENTAL).unwrap();
    let s = resolve_top(&cast(&s, P0, &DELUGE, vec![], Payment::from_pool()));
    assert!(s.object(mine).unwrap().tapped);
    assert!(s.object(theirs).unwrap().tapped);
    assert!(!s.object(air).unwrap().tapped);
}

/// "When this enchantment enters, you gain 10 life. When this enchantment
/// leaves the battlefield, you lose 10 life."
#[test]
fn delusions_of_mediocrity_gains_ten_then_loses_ten() {
    let s = Scenario::new()
        .hand(P0, &[DELUSIONS_OF_MEDIOCRITY, DISPERSE])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DELUSIONS_OF_MEDIOCRITY,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 30);
    let delusions = s.find_on_battlefield(P0, &DELUSIONS_OF_MEDIOCRITY).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DISPERSE,
        vec![Target::Object(delusions)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &DELUSIONS_OF_MEDIOCRITY).is_some());
    assert_eq!(s.player(P0).life, 20);
}

/// "When this creature enters, return each other creature you control to
/// its owner's hand."
#[test]
fn denizen_of_the_deep_bounces_your_other_creatures() {
    let s = Scenario::new()
        .hand(P0, &[DENIZEN_OF_THE_DEEP])
        .battlefield(P0, &[BEAR_CUB, ISLAND])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Blue, 8)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DENIZEN_OF_THE_DEEP,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert!(s.find_on_battlefield(P0, &DENIZEN_OF_THE_DEEP).is_some());
    assert!(s.find_on_battlefield(P0, &ISLAND).is_some());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
}

/// "When this creature becomes the target of a spell, sacrifice it."
#[test]
fn departed_deckhand_is_sacrificed_when_a_spell_targets_it() {
    let s = Scenario::new()
        .battlefield(P0, &[DEPARTED_DECKHAND])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .active_player(P1)
        .build();
    let deckhand = s.find_on_battlefield(P0, &DEPARTED_DECKHAND).unwrap();
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(deckhand)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2, "the trigger is above the bolt");
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &DEPARTED_DECKHAND).is_some());
}

/// "This creature can't be blocked except by Spirits. {3}{U}: Another
/// target creature you control can't be blocked this turn except by
/// Spirits." (An ability targeting it doesn't sacrifice it.)
#[test]
fn departed_deckhand_can_be_blocked_only_by_spirits() {
    let s = Scenario::new()
        .battlefield(P0, &[DEPARTED_DECKHAND, DEPARTED_DECKHAND, BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB, DEPARTED_DECKHAND])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let deckhands = s.find_all_on_battlefield(P0, &DEPARTED_DECKHAND);
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let index = ability_index(&s, deckhands[0], "Another target creature");
    assert!(
        activate(
            &s,
            P0,
            deckhands[0],
            index,
            vec![Target::Object(deckhands[0])],
            Payment::from_pool()
        )
        .is_err(),
        "another creature"
    );
    // Target the other Deckhand: an ability, so it isn't sacrificed.
    let s = activate(
        &s,
        P0,
        deckhands[0],
        index,
        vec![Target::Object(deckhands[1])],
        Payment::from_pool(),
    )
    .unwrap();
    assert_eq!(s.stack.len(), 1, "no sacrifice trigger");
    let s = resolve_top(&s);
    assert!(s.object(deckhands[1]).is_some());
    let s = activate(
        &s,
        P0,
        deckhands[0],
        index,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    );
    assert!(s.is_err(), "the mana is spent");

    let s = Scenario::new()
        .battlefield(P0, &[DEPARTED_DECKHAND, BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB, DEPARTED_DECKHAND])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let deckhand = s.find_on_battlefield(P0, &DEPARTED_DECKHAND).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let their_bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let their_spirit = s.find_on_battlefield(P1, &DEPARTED_DECKHAND).unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            deckhand,
            index,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[deckhand, bear], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let blocks = |blocker, attacker| {
        apply(
            &s,
            GameAction::declare_blockers(P1, vec![BlockDeclaration { blocker, attacker }]).build(),
            &ApplyFlags::NONE,
        )
        .is_ok()
    };
    assert!(!blocks(their_bear, deckhand));
    assert!(blocks(their_spirit, deckhand));
    assert!(!blocks(their_bear, bear), "this turn, except by Spirits");
    assert!(blocks(their_spirit, bear));
}

/// "Whenever a Sliver creature you control becomes the target of a spell or
/// ability an opponent controls, counter that spell or ability unless its
/// controller pays {2}."
#[test]
fn diffusion_sliver_taxes_spells_targeting_your_slivers() {
    let bolt_the_sliver = |red: u32| {
        let s = Scenario::new()
            .battlefield(P0, &[DIFFUSION_SLIVER])
            .hand(P1, &[LIGHTNING_BOLT])
            .mana(P1, ManaType::Red, red)
            .active_player(P1)
            .build();
        let sliver = s.find_on_battlefield(P0, &DIFFUSION_SLIVER).unwrap();
        let s = cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Object(sliver)],
            Payment::from_pool(),
        );
        resolve_top(&s)
    };
    let s = pay(&bolt_the_sliver(1), P1, None);
    assert!(s.stack.is_empty(), "countered");
    assert!(s.find_on_battlefield(P0, &DIFFUSION_SLIVER).is_some());

    let s = pay(&bolt_the_sliver(3), P1, Some(Payment::from_pool()));
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &DIFFUSION_SLIVER).is_some());

    // Its controller's own spell doesn't trigger it.
    let s = Scenario::new()
        .battlefield(P0, &[DIFFUSION_SLIVER])
        .hand(P0, &[DIMINISH])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let sliver = s.find_on_battlefield(P0, &DIFFUSION_SLIVER).unwrap();
    let s = cast(
        &s,
        P0,
        &DIMINISH,
        vec![Target::Object(sliver)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 1);
}

/// "Target creature has base power and toughness 1/1 until end of turn."
#[test]
fn diminish_makes_a_creature_one_one() {
    let s = Scenario::new()
        .hand(P0, &[DIMINISH])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DIMINISH,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(angel), Some(1));
    assert_eq!(s.toughness(angel), Some(1));
}

/// "Counter target spell. Look at the top four cards of your library, then
/// put them back in any order."
#[test]
fn discombobulate_counters_and_reorders_the_top_four() {
    let s = Scenario::new()
        .hand(P0, &[DISCOMBOBULATE])
        .hand(P1, &[LIGHTNING_BOLT])
        .library(P0, &[ISLAND, BEAR_CUB, SERRA_ANGEL, OPT, AIR_ELEMENTAL])
        .mana(P0, ManaType::Blue, 4)
        .mana(P1, ManaType::Red, 1)
        .active_player(P1)
        .build();
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let bolt = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&cast(
        &s,
        P0,
        &DISCOMBOBULATE,
        vec![Target::Object(bolt)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &LIGHTNING_BOLT).is_some());
    let top: Vec<ObjectId> = s.player(P0).library[..4].to_vec();
    let order = vec![top[3], top[2], top[1], top[0]];
    let s = choose(&s, P0, order);
    assert_eq!(top_of_library(&s, P0), Some(OPT));
    assert_eq!(bottom_of_library(&s, P0), Some(AIR_ELEMENTAL));
    assert_eq!(s.player(P0).library.len(), 5);
}

/// "During your turn, this spell costs {2}{U}{U} less to cast. End the
/// turn."
#[test]
fn discontinuity_is_cheap_on_your_turn_and_ends_it() {
    let s = Scenario::new()
        .hand(P0, &[DISCONTINUITY])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &DISCONTINUITY, vec![], Payment::from_pool()));
    assert!(
        s.turn.number > 1 || s.turn.step == Step::Cleanup,
        "the turn ended"
    );
    exiled(&s, &DISCONTINUITY);

    // Not on an opponent's turn.
    let s = Scenario::new()
        .hand(P0, &[DISCONTINUITY])
        .mana(P0, ManaType::Blue, 2)
        .active_player(P1)
        .build();
    let s = act(&s, GameAction::pass(P1));
    assert!(try_cast(&s, P0, &DISCONTINUITY, vec![], Payment::from_pool()).is_err());
}

/// "Each creature your opponents control is an Illusion in addition to its
/// other types and has 'When this creature becomes the target of a spell or
/// ability, sacrifice it.'"
#[test]
fn dismiss_into_dream_makes_opposing_creatures_fragile_illusions() {
    let s = Scenario::new()
        .battlefield(P0, &[DISMISS_INTO_DREAM, BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[DIMINISH])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(s.characteristics(angel).unwrap().has_subtype("Illusion"));
    assert!(!s.characteristics(bear).unwrap().has_subtype("Illusion"));
    let s = cast(
        &s,
        P0,
        &DIMINISH,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
}

/// "Target creature gets -7/-0 until end of turn."
#[test]
fn disorient_shrinks_power_by_seven() {
    let s = Scenario::new()
        .hand(P0, &[DISORIENT])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DISORIENT,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(angel), Some(-3));
    assert_eq!(s.toughness(angel), Some(4));
}

/// "Return target nonland permanent to its owner's hand."
#[test]
fn disperse_bounces_a_nonland_permanent() {
    let s = Scenario::new()
        .hand(P0, &[DISPERSE])
        .battlefield(P1, &[SERRA_ANGEL, ISLAND])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let island = s.find_on_battlefield(P1, &ISLAND).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &DISPERSE,
            vec![Target::Object(island)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &DISPERSE,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P1, &SERRA_ANGEL).is_some());
}

/// "Return all nonland permanents with mana value X or less to their
/// owners' hands."
#[test]
fn displacement_wave_bounces_cheap_nonland_permanents() {
    let s = Scenario::new()
        .hand(P0, &[DISPLACEMENT_WAVE])
        .battlefield(P0, &[BEAR_CUB, ISLAND])
        .battlefield(P1, &[SERRA_ANGEL, OPT])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &DISPLACEMENT_WAVE,
        vec![],
        2,
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert!(s.find_on_battlefield(P0, &ISLAND).is_some());
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
}

/// "Counter target spell. If that spell is countered this way, exile it
/// instead of putting it into its owner's graveyard."
#[test]
fn dissipate_counters_and_exiles() {
    let s = bolt_answered_by(&DISSIPATE, 3, 1);
    assert!(s.stack.is_empty());
    assert_eq!(s.player(P0).life, 20);
    assert!(s.find_in_graveyard(P1, &LIGHTNING_BOLT).is_none());
    exiled(&s, &LIGHTNING_BOLT);
}

/// "Draw two cards."
#[test]
fn divination_draws_two() {
    let s = Scenario::new()
        .hand(P0, &[DIVINATION])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &DIVINATION, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).hand.len(), 2);
}

/// Willbreaker: targeting an opponent's creature steals it for as long as
/// its controller controls Willbreaker (611.2b); once Willbreaker is gone,
/// the creature goes back.
#[test]
fn willbreaker_steals_what_you_target() {
    let spell = |name: &str, effect: Effect| {
        CardDefinition::instant(OracleId::new(format!("test-{name}")), name, "{0}")
            .spell(vec![TargetSpec::creature()], effect)
    };
    let s = Scenario::new()
        .battlefield(P0, &[WILLBREAKER])
        .battlefield(P1, &[BEAR_CUB])
        .card_in_hand(P0, spell("Glance", Effect::seq(vec![])))
        .card_in_hand(P0, spell("Doom", Effect::Destroy(Objects::Target(0))))
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let willbreaker = s.find_on_battlefield(P0, &WILLBREAKER).unwrap();
    let glance = s.find_in_hand_named(P0, "Glance").unwrap();
    let s = cast_from(
        &s,
        P0,
        glance,
        vec![Target::Object(bear)],
        Payment::default(),
    )
    .unwrap();
    assert_eq!(s.stack.len(), 2, "the spell and the trigger");
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.object(bear).unwrap().controller, P0);
    let doom = s.find_in_hand_named(P0, "Doom").unwrap();
    let s = cast_from(
        &s,
        P0,
        doom,
        vec![Target::Object(willbreaker)],
        Payment::default(),
    )
    .unwrap();
    assert_eq!(s.stack.len(), 1, "its own creature: no trigger");
    let s = resolve_top(&s);
    assert_eq!(s.object(bear).unwrap().controller, P1);
}

fn wish(s: &GameState) -> GameState {
    let djinn = s.find_on_battlefield(P0, &DJINN_OF_WISHES).unwrap();
    let index = ability_index(s, djinn, "Reveal the top card");
    resolve_top(&activate(s, P0, djinn, index, vec![], Payment::from_pool()).unwrap())
}

/// "Flying. This creature enters with three wish counters on it."
#[test]
fn djinn_of_wishes_enters_with_three_wishes() {
    let s = Scenario::new()
        .hand(P0, &[DJINN_OF_WISHES])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DJINN_OF_WISHES,
        vec![],
        Payment::from_pool(),
    ));
    let djinn = s.find_on_battlefield(P0, &DJINN_OF_WISHES).unwrap();
    assert!(s.has_keyword(djinn, Keyword::Flying));
    assert_eq!(
        s.object(djinn)
            .unwrap()
            .counter(&CounterKind::Named("wish".into())),
        3
    );
}

/// "{2}{U}{U}, Remove a wish counter from this creature: Reveal the top card
/// of your library. You may play that card without paying its mana cost. If
/// you don't, exile it."
#[test]
fn djinn_of_wishes_plays_or_exiles_the_top_card() {
    let s = Scenario::new()
        .battlefield(P0, &[DJINN_OF_WISHES])
        .counters(P0, &DJINN_OF_WISHES, CounterKind::Named("wish".into()), 3)
        .library(P0, &[ISLAND, DIVINATION, BEAR_CUB, SERRA_ANGEL, OPT, OPT])
        .mana(P0, ManaType::Blue, 12)
        .build();
    // A land: played as the land for the turn.
    let s = option(&wish(&s), P0, 1);
    assert!(s.find_on_battlefield(P0, &ISLAND).is_some());
    // A spell: cast for free.
    let s = wish(&s);
    let divination = s.player(P0).library[0];
    let s = resolve_top(&cast_from(&s, P0, divination, vec![], free()).unwrap());
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_hand(P0, &SERRA_ANGEL).is_some());
    // Declined: exiled.
    let s = option(&wish(&s), P0, 0);
    exiled(&s, &OPT);
    assert_eq!(s.player(P0).library.len(), 1);
    let djinn = s.find_on_battlefield(P0, &DJINN_OF_WISHES).unwrap();
    assert_eq!(
        s.object(djinn)
            .unwrap()
            .counter(&CounterKind::Named("wish".into())),
        0
    );
}

/// A land that isn't played (declined, or the land play is used up) is
/// exiled.
#[test]
fn djinn_of_wishes_exiles_a_land_it_doesnt_play() {
    let s = Scenario::new()
        .battlefield(P0, &[DJINN_OF_WISHES])
        .counters(P0, &DJINN_OF_WISHES, CounterKind::Named("wish".into()), 3)
        .library(P0, &[ISLAND, ISLAND, ISLAND, OPT])
        .mana(P0, ManaType::Blue, 12)
        .build();
    let s = option(&wish(&s), P0, 0);
    exiled(&s, &ISLAND);
    let s = option(&wish(&s), P0, 1);
    assert!(s.find_on_battlefield(P0, &ISLAND).is_some());
    let s = option(&wish(&s), P0, 1);
    assert_eq!(s.find_all_on_battlefield(P0, &ISLAND).len(), 1);
    assert_eq!(
        s.exile
            .iter()
            .filter(|id| s.object(**id).unwrap().card.oracle_id == Some(ISLAND))
            .count(),
        2
    );
    assert_eq!(top_of_library(&s, P0), Some(OPT));
}

/// "Enchant creature. You control enchanted creature. At the beginning of
/// your end step, if enchanted creature's power is 4 or greater, sacrifice
/// this Aura."
#[test]
fn domestication_keeps_only_small_creatures() {
    for (creature, kept) in [(BEAR_CUB, true), (SERRA_ANGEL, false)] {
        let s = Scenario::new()
            .hand(P0, &[DOMESTICATION])
            .battlefield(P1, std::slice::from_ref(&creature))
            .mana(P0, ManaType::Blue, 4)
            .build();
        let target = s.find_on_battlefield(P1, &creature).unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &DOMESTICATION,
            vec![Target::Object(target)],
            Payment::from_pool(),
        ));
        assert!(s.find_on_battlefield(P0, &creature).is_some());
        let s = advance_until(&s, |s| s.turn.step == Step::End);
        let s = if s.stack.is_empty() {
            s
        } else {
            resolve_top(&s)
        };
        assert_eq!(s.find_on_battlefield(P0, &creature).is_some(), kept);
        assert_eq!(s.find_in_graveyard(P0, &DOMESTICATION).is_none(), kept);
    }
}

/// "Tap up to three target creatures."
#[test]
fn downpour_taps_up_to_three_creatures() {
    let s = Scenario::new()
        .hand(P0, &[DOWNPOUR])
        .battlefield(P1, &[BEAR_CUB, SERRA_ANGEL, AIR_ELEMENTAL])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let air = s.find_on_battlefield(P1, &AIR_ELEMENTAL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DOWNPOUR,
        vec![Target::Object(bear), Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(s.object(bear).unwrap().tapped);
    assert!(s.object(angel).unwrap().tapped);
    assert!(!s.object(air).unwrap().tapped);
}

/// "Look at the top seven cards of your library. Put two of them into your
/// hand and the rest on the bottom of your library in a random order."
#[test]
fn drawn_from_dreams_takes_two_of_seven() {
    let s = Scenario::new()
        .hand(P0, &[DRAWN_FROM_DREAMS])
        .library(
            P0,
            &[
                ISLAND,
                ISLAND,
                SERRA_ANGEL,
                ISLAND,
                BEAR_CUB,
                ISLAND,
                ISLAND,
                OPT,
            ],
        )
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DRAWN_FROM_DREAMS,
        vec![],
        Payment::from_pool(),
    ));
    let angel = find_in_library(&s, P0, &SERRA_ANGEL).unwrap();
    let bear = find_in_library(&s, P0, &BEAR_CUB).unwrap();
    let s = choose(&s, P0, vec![angel, bear]);
    assert!(s.find_in_hand(P0, &SERRA_ANGEL).is_some());
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert_eq!(top_of_library(&s, P0), Some(OPT), "the rest went under");
    assert_eq!(s.player(P0).library.len(), 6);
}

/// "Target player mills X cards, where X is the number of lands you
/// control."
#[test]
fn dreadwaters_mills_one_per_land_you_control() {
    let s = Scenario::new()
        .hand(P0, &[DREADWATERS])
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND])
        .battlefield(P1, &[ISLAND])
        .unknown_library(P1, 10)
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DREADWATERS,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).graveyard.len(), 3);
    assert_eq!(s.player(P1).library.len(), 7);
}

/// "Draw three cards, then put two cards from your hand both on top of your
/// library or both on the bottom of your library."
#[test]
fn dream_cache_puts_two_cards_back_together_on_top_or_bottom() {
    for (choice, on_top) in [(0, true), (1, false)] {
        let s = Scenario::new()
            .hand(P0, &[DREAM_CACHE, LIGHTNING_BOLT])
            .library(P0, &[OPT, SHOCK, BEAR_CUB, ISLAND, AIR_ELEMENTAL])
            .mana(P0, ManaType::Blue, 3)
            .build();
        let s = resolve_top(&cast(&s, P0, &DREAM_CACHE, vec![], Payment::from_pool()));
        assert_eq!(s.player(P0).hand.len(), 4, "drew three");
        let bolt = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
        let bear = s.find_in_hand(P0, &BEAR_CUB).unwrap();
        let s = choose(&s, P0, vec![bolt, bear]);
        let mut s = option(&s, P0, choice);
        if s.pending.is_some() {
            // The order of the two cards.
            s = choose(&s, P0, vec![bolt, bear]);
        }
        assert_eq!(s.player(P0).hand.len(), 2);
        assert!(s.find_in_hand(P0, &OPT).is_some());
        assert!(s.find_in_hand(P0, &SHOCK).is_some());
        let ends: Vec<OracleId> = if on_top {
            s.player(P0).library[..2]
                .iter()
                .map(|id| s.object(*id).unwrap().card.oracle_id.clone().unwrap())
                .collect()
        } else {
            s.player(P0).library[2..]
                .iter()
                .map(|id| s.object(*id).unwrap().card.oracle_id.clone().unwrap())
                .collect()
        };
        assert!(ends.contains(&LIGHTNING_BOLT) && ends.contains(&BEAR_CUB));
        assert_eq!(s.player(P0).library.len(), 4);
    }
}

/// "This creature can't be blocked as long as it's attacking alone."
#[test]
fn dream_prowler_is_unblockable_only_when_attacking_alone() {
    for alone in [true, false] {
        let mine: &[OracleId] = if alone {
            &[DREAM_PROWLER]
        } else {
            &[DREAM_PROWLER, BEAR_CUB]
        };
        let s = Scenario::new()
            .battlefield(P0, mine)
            .battlefield(P1, &[AIR_ELEMENTAL])
            .step(Step::DeclareAttackers)
            .build();
        let attackers = s.find_all_on_battlefield(P0, &DREAM_PROWLER);
        let prowler = attackers[0];
        let mut all = attackers.clone();
        if !alone {
            all.push(s.find_on_battlefield(P0, &BEAR_CUB).unwrap());
        }
        let wall = s.find_on_battlefield(P1, &AIR_ELEMENTAL).unwrap();
        let s = attack(&s, P0, &all, P1);
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
        });
        let blocked = apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: wall,
                    attacker: prowler,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        );
        assert_eq!(blocked.is_err(), alone);
    }
}

/// "At the beginning of each player's upkeep, that player mills X cards,
/// where X is the number of cards in their hand."
#[test]
fn dreamborn_muse_mills_the_upkeep_player_by_hand_size() {
    let s = Scenario::new()
        .battlefield(P1, &[DREAMBORN_MUSE])
        .hand(P0, &[ISLAND, ISLAND, OPT])
        .unknown_hand(P1, 1)
        .library(P0, &[ISLAND; 5])
        .unknown_library(P1, 5)
        .active_player(P1)
        .step(Step::End)
        .build();
    let s = advance_until(&s, |s| !s.stack.is_empty());
    assert_eq!(s.turn.active_player, P0);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).graveyard.len(), 3, "three cards in hand");
    assert_eq!(s.player(P0).library.len(), 2);
    assert_eq!(s.player(P1).library.len(), 5, "not the other player");
}

/// "Flying. When this creature enters, tap target creature an opponent
/// controls. That creature doesn't untap during its controller's untap step
/// for as long as you control this creature."
#[test]
fn dungeon_geists_holds_a_creature_down_while_you_control_it() {
    for keep in [true, false] {
        let s = Scenario::new()
            .hand(P0, &[DUNGEON_GEISTS, DISPERSE])
            .battlefield(P1, &[SERRA_ANGEL])
            .unknown_library(P0, 3)
            .unknown_library(P1, 3)
            .mana(P0, ManaType::Blue, 6)
            .build();
        let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
        let s = resolve_top(&cast(&s, P0, &DUNGEON_GEISTS, vec![], Payment::from_pool()));
        let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
            choose_targets(&s, P0, vec![Target::Object(angel)])
        } else {
            s
        };
        let s = resolve_top(&s);
        assert!(s.object(angel).unwrap().tapped);
        let geists = s.find_on_battlefield(P0, &DUNGEON_GEISTS).unwrap();
        assert!(s.has_keyword(geists, Keyword::Flying));
        let s = if keep {
            s
        } else {
            resolve_top(&cast(
                &s,
                P0,
                &DISPERSE,
                vec![Target::Object(geists)],
                Payment::from_pool(),
            ))
        };
        let s = advance_until(&s, |s| {
            s.turn.active_player == P1 && s.turn.step == Step::PrecombatMain
        });
        assert_eq!(s.object(angel).unwrap().tapped, keep);
    }
}

/// "Enchanted creature gets -6/-0. When enchanted creature blocks, destroy
/// it. (The attacking creature remains blocked.)"
#[test]
fn dwindle_shrinks_and_destroys_a_blocker() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .attached(P0, &DWINDLE, P1, &SERRA_ANGEL)
        .step(Step::DeclareAttackers)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    assert_eq!((s.power(angel), s.toughness(angel)), (Some(-2), Some(4)));
    let s = attack(&s, P0, &[bear], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P1, angel, bear);
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert_eq!(s.player(P1).life, 20, "the bear stayed blocked");
}

/// "When this creature enters, you may exile an instant card from your
/// hand. {X}, {T}: Copy the exiled card. You may cast the copy without
/// paying its mana cost. X is the mana value of the exiled card."
#[test]
fn elite_arcanist_casts_copies_of_the_exiled_instant() {
    let s = Scenario::new()
        .hand(P0, &[ELITE_ARCANIST, LIGHTNING_BOLT])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = resolve_top(&cast(&s, P0, &ELITE_ARCANIST, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    let bolt = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    let s = choose(&s, P0, vec![bolt]);
    assert!(s.find_in_hand(P0, &LIGHTNING_BOLT).is_none(), "exiled");
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain
    });
    let arcanist = s.find_on_battlefield(P0, &ELITE_ARCANIST).unwrap();
    let s = Scenario::new().mana(P0, ManaType::Colorless, 3).add_to(&s);
    let index = ability_index(&s, arcanist, "Copy the exiled card");
    // X is 1 whatever the player asks for.
    let s = activate_x(&s, P0, arcanist, index, vec![], Payment::from_pool(), 3).unwrap();
    assert_eq!(s.player(P0).mana_pool.total(), 2, "X was the bolt's 1");
    let s = resolve_top(&s);
    let copy = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::CastCopy { copy, .. },
            ..
        }) => *copy,
        other => panic!("expected a cast-copy decision, got {other:?}"),
    };
    let s = cast_from(&s, P0, copy, vec![Target::Player(P1)], free()).unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(s.exile.len(), 1, "the bolt stays exiled");
}

/// "Enchant artifact or creature. Enchanted permanent doesn't untap during
/// its controller's untap step and its activated abilities can't be
/// activated."
#[test]
fn encrust_locks_down_an_artifact_or_creature() {
    // Mana abilities too.
    let s = Scenario::new()
        .battlefield(P1, &[LLANOWAR_ELVES])
        .attached(P0, &ENCRUST, P1, &LLANOWAR_ELVES)
        .active_player(P1)
        .build();
    let elves = s.find_on_battlefield(P1, &LLANOWAR_ELVES).unwrap();
    let index = s
        .abilities_of(elves)
        .iter()
        .position(|a| matches!(a, Ability::Activated(_)))
        .unwrap();
    assert!(activate(&s, P1, elves, index, vec![], Payment::default()).is_err());
    // An artifact stays tapped.
    let s = Scenario::new()
        .hand(P0, &[ENCRUST])
        .battlefield_tapped(P1, &[GILDED_LOTUS, BEAR_CUB])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let rod = s.find_on_battlefield(P1, &GILDED_LOTUS).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ENCRUST,
        vec![Target::Object(rod)],
        Payment::from_pool(),
    ));
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::PrecombatMain
    });
    assert!(s.object(rod).unwrap().tapped);
    assert!(!s.object(bear).unwrap().tapped);
}

/// "All artifacts have 'At the beginning of your upkeep, sacrifice this
/// artifact unless you pay {2}.'"
#[test]
fn energy_flux_taxes_every_artifact() {
    for paid in [true, false] {
        let s = Scenario::new()
            .battlefield(P0, &[ENERGY_FLUX, BASALT_MONOLITH])
            .battlefield(P1, &[CRYSTAL_ROD, ISLAND, ISLAND])
            .unknown_library(P0, 3)
            .unknown_library(P1, 3)
            .step(Step::End)
            .build();
        let islands = s.find_all_on_battlefield(P1, &ISLAND);
        let s = advance_until(&s, |s| !s.stack.is_empty());
        assert_eq!(s.turn.active_player, P1);
        assert_eq!(s.stack.len(), 1, "only the upkeep player's artifact");
        let s = resolve_top(&s);
        let s = pay(&s, P1, paid.then(|| Payment::tap(&islands)));
        assert_eq!(s.find_on_battlefield(P1, &CRYSTAL_ROD).is_some(), paid);
        assert!(s.find_on_battlefield(P0, &BASALT_MONOLITH).is_some());
    }
}

/// "Tap target untapped creature you control. If you do, add an amount of
/// {C} equal to that creature's mana value."
#[test]
fn energy_tap_turns_a_creature_into_colorless_mana() {
    let s = Scenario::new()
        .hand(P0, &[ENERGY_TAP])
        .battlefield(P0, &[SERRA_ANGEL])
        .battlefield_tapped(P0, &[AIR_ELEMENTAL])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let air = s.find_on_battlefield(P0, &AIR_ELEMENTAL).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &ENERGY_TAP,
            vec![Target::Object(air)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &ENERGY_TAP,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(s.object(angel).unwrap().tapped);
    assert_eq!(s.player(P0).mana_pool.total(), 5);
}

/// "Tap target artifact, creature, or land. Draw a card at the beginning of
/// the next turn's upkeep."
#[test]
fn enervate_taps_and_draws_next_upkeep() {
    let s = Scenario::new()
        .hand(P0, &[ENERVATE])
        .battlefield(P1, &[ISLAND])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let island = s.find_on_battlefield(P1, &ISLAND).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ENERVATE,
        vec![Target::Object(island)],
        Payment::from_pool(),
    ));
    assert!(s.object(island).unwrap().tapped);
    assert!(s.player(P0).hand.is_empty());
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::Draw
    });
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// "Enchant artifact. Enchanted artifact is a creature with base power and
/// toughness 5/5 in addition to its other types."
#[test]
fn ensoul_artifact_makes_a_five_five() {
    let s = Scenario::new()
        .battlefield(P0, &[CRYSTAL_ROD])
        .attached(P0, &ENSOUL_ARTIFACT, P0, &CRYSTAL_ROD)
        .build();
    let rod = s.find_on_battlefield(P0, &CRYSTAL_ROD).unwrap();
    assert!(s.is_creature(rod));
    assert_eq!((s.power(rod), s.toughness(rod)), (Some(5), Some(5)));
}

/// "Whenever you cast a creature spell, you may pay {1}. If you do, return
/// target creature to its owner's hand."
#[test]
fn equilibrium_bounces_when_you_pay() {
    for paid in [true, false] {
        let s = Scenario::new()
            .battlefield(P0, &[EQUILIBRIUM])
            .hand(P0, &[BEAR_CUB])
            .battlefield(P1, &[SERRA_ANGEL])
            .mana(P0, ManaType::Green, 2)
            .mana(P0, ManaType::Colorless, 1)
            .build();
        let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
        let s = cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool());
        let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
            choose_targets(&s, P0, vec![Target::Object(angel)])
        } else {
            s
        };
        let s = resolve_top(&s);
        let s = pay(&s, P0, paid.then(Payment::from_pool));
        assert_eq!(s.find_in_hand(P1, &SERRA_ANGEL).is_some(), paid);
    }
}

/// "Enchant land. At the beginning of the upkeep of enchanted land's
/// controller, destroy that land unless that player pays {1} or 1 life."
#[test]
fn erosion_destroys_the_land_unless_its_controller_pays() {
    let setup = || {
        let s = Scenario::new()
            .battlefield(P1, &[ISLAND, ISLAND])
            .attached(P0, &EROSION, P1, &ISLAND)
            .unknown_library(P0, 3)
            .unknown_library(P1, 3)
            .step(Step::End)
            .build();
        let s = advance_until(&s, |s| !s.stack.is_empty());
        assert_eq!(s.turn.active_player, P1);
        resolve_top(&s)
    };
    // Options: {1}, 1 life, or neither (2).
    let s = option(&setup(), P1, 2);
    assert_eq!(s.find_all_on_battlefield(P1, &ISLAND).len(), 1, "destroyed");
    // Choosing the life is paying it (rule 118.12).
    let s = option(&setup(), P1, 1);
    assert_eq!(s.find_all_on_battlefield(P1, &ISLAND).len(), 2);
    assert_eq!(s.player(P1).life, 19);
    let s = option(&setup(), P1, 0);
    let islands = s.find_all_on_battlefield(P1, &ISLAND);
    let s = pay(&s, P1, Some(Payment::tap(&islands[..1])));
    assert_eq!(s.find_all_on_battlefield(P1, &ISLAND).len(), 2);
    assert_eq!(s.player(P1).life, 20);
}

/// "Return all creatures to their owners' hands."
#[test]
fn evacuation_bounces_every_creature() {
    let s = Scenario::new()
        .hand(P0, &[EVACUATION])
        .battlefield(P0, &[BEAR_CUB, ISLAND])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let s = resolve_top(&cast(&s, P0, &EVACUATION, vec![], Payment::from_pool()));
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_hand(P1, &SERRA_ANGEL).is_some());
    assert!(s.find_on_battlefield(P0, &ISLAND).is_some());
}

/// "Creatures and lands target opponent controls don't untap during their
/// next untap step."
/// "Search your library for an artifact card, reveal it, put it into your
/// hand, then shuffle."
#[test]
fn fabricate_tutors_an_artifact() {
    let s = Scenario::new()
        .hand(P0, &[FABRICATE])
        .library(P0, &[ISLAND, CRYSTAL_ROD, BEAR_CUB])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &FABRICATE, vec![], Payment::from_pool()));
    let rod = find_in_library(&s, P0, &CRYSTAL_ROD).unwrap();
    let bear = find_in_library(&s, P0, &BEAR_CUB).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![bear]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose(&s, P0, vec![rod]);
    assert!(s.find_in_hand(P0, &CRYSTAL_ROD).is_some());
    assert_eq!(s.player(P0).library.len(), 2);
}

/// "Flash. Flying."
#[test]
fn faerie_invaders_has_flash_and_flying() {
    let s = Scenario::new()
        .hand(P0, &[FAERIE_INVADERS])
        .mana(P0, ManaType::Blue, 5)
        .active_player(P1)
        .build();
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&cast(
        &s,
        P0,
        &FAERIE_INVADERS,
        vec![],
        Payment::from_pool(),
    ));
    let faerie = s.find_on_battlefield(P0, &FAERIE_INVADERS).unwrap();
    assert!(s.has_keyword(faerie, Keyword::Flying));
    assert_eq!((s.power(faerie), s.toughness(faerie)), (Some(3), Some(3)));
}

/// "Flying. When this creature enters, if you control another creature
/// named Faerie Miscreant, draw a card."
#[test]
fn faerie_miscreant_draws_with_another_miscreant() {
    for other in [true, false] {
        let mine: &[OracleId] = if other { &[FAERIE_MISCREANT] } else { &[] };
        let s = Scenario::new()
            .hand(P0, &[FAERIE_MISCREANT])
            .battlefield(P0, mine)
            .library(P0, &[ISLAND, ISLAND])
            .mana(P0, ManaType::Blue, 1)
            .build();
        let s = resolve_top(&cast(
            &s,
            P0,
            &FAERIE_MISCREANT,
            vec![],
            Payment::from_pool(),
        ));
        let s = if s.stack.is_empty() {
            s
        } else {
            resolve_top(&s)
        };
        assert_eq!(s.player(P0).hand.len(), usize::from(other));
    }
}

/// "Enchant enchantment. At the beginning of the upkeep of enchanted
/// enchantment's controller, this Aura deals 1 damage to that player."
#[test]
fn feedback_pings_the_enchantments_controller_each_upkeep() {
    let s = Scenario::new()
        .battlefield(P1, &[EQUILIBRIUM])
        .attached(P0, &FEEDBACK, P1, &EQUILIBRIUM)
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .step(Step::End)
        .build();
    let s = advance_until(&s, |s| !s.stack.is_empty());
    assert_eq!(s.turn.active_player, P1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P0).life, 20);
}

/// Flying 2/4.
#[test]
fn fighting_drake_is_a_flying_two_four() {
    let s = Scenario::new().battlefield(P0, &[FIGHTING_DRAKE]).build();
    let drake = s.find_on_battlefield(P0, &FIGHTING_DRAKE).unwrap();
    assert!(s.has_keyword(drake, Keyword::Flying));
    assert_eq!((s.power(drake), s.toughness(drake)), (Some(2), Some(4)));
}

/// "Enchanted creature has islandwalk."
#[test]
fn fishliver_oil_grants_islandwalk() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &FISHLIVER_OIL, P0, &BEAR_CUB)
        .battlefield(P1, &[AIR_ELEMENTAL, ISLAND])
        .step(Step::DeclareAttackers)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let air = s.find_on_battlefield(P1, &AIR_ELEMENTAL).unwrap();
    assert!(s.has_keyword(bear, Keyword::Islandwalk));
    let s = attack(&s, P0, &[bear], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let blocked = apply(
        &s,
        GameAction::declare_blockers(
            P1,
            vec![BlockDeclaration {
                blocker: air,
                attacker: bear,
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    );
    assert!(blocked.is_err(), "the defender controls an Island");
}

/// "You may put a creature card from your hand onto the battlefield. If you
/// do, sacrifice it unless you pay its mana cost reduced by {2}."
#[test]
fn flash_puts_a_creature_in_for_its_reduced_cost() {
    for paid in [true, false] {
        let s = Scenario::new()
            .hand(P0, &[FLASH, SERRA_ANGEL])
            .mana(P0, ManaType::Blue, 2)
            .mana(P0, ManaType::White, 2)
            .mana(P0, ManaType::Colorless, 1)
            .build();
        let s = resolve_top(&cast(&s, P0, &FLASH, vec![], Payment::from_pool()));
        let angel = s.find_in_hand(P0, &SERRA_ANGEL).unwrap();
        let s = choose(&s, P0, vec![angel]);
        match &s.pending {
            Some(Decision::EffectChoice {
                choice: EffectChoice::PayCost { mana, .. },
                ..
            }) => assert_eq!(mana, &ManaCost::parse("{1}{W}{W}").unwrap()),
            other => panic!("expected a cost, got {other:?}"),
        }
        let s = pay(&s, P0, paid.then(Payment::from_pool));
        assert_eq!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some(), paid);
        assert_eq!(s.find_in_graveyard(P0, &SERRA_ANGEL).is_some(), !paid);
    }
    // Declining the put asks for nothing more.
    let s = Scenario::new()
        .hand(P0, &[FLASH, SERRA_ANGEL])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &FLASH, vec![], Payment::from_pool()));
    let s = choose(&s, P0, vec![]);
    assert!(s.pending.is_none());
    assert!(s.find_in_hand(P0, &SERRA_ANGEL).is_some());
}

/// "Counter target instant spell."
#[test]
fn flash_counter_counters_only_instants() {
    let s = Scenario::new()
        .hand(P0, &[FLASH_COUNTER])
        .hand(P1, &[LIGHTNING_BOLT, BEAR_CUB])
        .mana(P0, ManaType::Blue, 2)
        .mana(P1, ManaType::Red, 1)
        .mana(P1, ManaType::Green, 2)
        .active_player(P1)
        .build();
    let s = cast(&s, P1, &BEAR_CUB, vec![], Payment::from_pool());
    let bear = spell_at(&s, 0);
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let bolt = spell_at(&s, 1);
    let s = act(&s, GameAction::pass(P1));
    assert!(
        try_cast(
            &s,
            P0,
            &FLASH_COUNTER,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &FLASH_COUNTER,
        vec![Target::Object(bolt)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &LIGHTNING_BOLT).is_some());
    assert_eq!(s.player(P0).life, 20);
}

/// "Flying. {1}{U}: Return this creature to its owner's hand."
#[test]
fn fleeting_image_returns_to_hand() {
    let s = Scenario::new()
        .battlefield(P0, &[FLEETING_IMAGE])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let image = s.find_on_battlefield(P0, &FLEETING_IMAGE).unwrap();
    assert!(s.has_keyword(image, Keyword::Flying));
    let index = ability_index(&s, image, "Return this creature");
    let s = resolve_top(&activate(&s, P0, image, index, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_hand(P0, &FLEETING_IMAGE).is_some());
}

// ----- Flight – Glimpse the Future -------------------------------------------

/// P0 attacks P1 with `attackers` from the declare attackers step and the
/// game runs to P1's block declaration.
fn to_blocks(s: &GameState, attackers: &[ObjectId]) -> GameState {
    let s = advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, attackers, P1);
    advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    })
}

fn try_block(s: &GameState, blocker: ObjectId, attacker: ObjectId) -> bool {
    apply(
        s,
        GameAction::declare_blockers(P1, vec![BlockDeclaration { blocker, attacker }]).build(),
        &ApplyFlags::NONE,
    )
    .is_ok()
}

/// "Enchant creature. Enchanted creature has flying."
#[test]
fn flight_gives_flying() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &FLIGHT, P0, &BEAR_CUB)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(s.has_keyword(bear, Keyword::Flying));
}

/// "{U}{U}: Tap target creature without flying."
#[test]
fn flood_taps_a_creature_without_flying() {
    let s = Scenario::new()
        .battlefield(P0, &[FLOOD])
        .battlefield(P1, &[BEAR_CUB, AIR_ELEMENTAL])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let flood = s.find_on_battlefield(P0, &FLOOD).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let air = s.find_on_battlefield(P1, &AIR_ELEMENTAL).unwrap();
    let index = ability_index(&s, flood, "Tap target");
    assert!(
        activate(
            &s,
            P0,
            flood,
            index,
            vec![Target::Object(air)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            flood,
            index,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.object(bear).unwrap().tapped);
}

/// "Return all nonland permanents to their owners' hands. If you return
/// four or more nontoken permanents you control this way, you may put a
/// permanent card from your hand onto the battlefield."
#[test]
fn flood_of_tears_returns_everything_and_puts_a_permanent_back_with_four() {
    let run = |mine: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, mine)
            .battlefield(P0, &[ISLAND])
            .battlefield(P1, &[BEAR_CUB])
            .hand(P0, &[FLOOD_OF_TEARS, SERRA_ANGEL])
            .mana(P0, ManaType::Blue, 6)
            .build();
        resolve_top(&cast(&s, P0, &FLOOD_OF_TEARS, vec![], Payment::from_pool()))
    };
    let s = run(&[BEAR_CUB, BEAR_CUB, BEAR_CUB, BEAR_CUB]);
    assert!(s.find_in_hand(P1, &BEAR_CUB).is_some());
    assert!(s.find_on_battlefield(P0, &ISLAND).is_some());
    let angel = s.find_in_hand(P0, &SERRA_ANGEL).unwrap();
    let s = choose(&s, P0, vec![angel]);
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
    // Three of your own permanents (the opponent's don't count): no put.
    let s = run(&[BEAR_CUB, BEAR_CUB, BEAR_CUB]);
    assert!(s.pending.is_none());
    assert_eq!(s.player(P0).hand.len(), 4);
}

/// "Flying. When this creature attacks or blocks, sacrifice it at end of
/// combat."
#[test]
fn fog_elemental_is_sacrificed_at_end_of_combat() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[FOG_ELEMENTAL])
        .build();
    let fog = s.find_on_battlefield(P0, &FOG_ELEMENTAL).unwrap();
    assert!(s.has_keyword(fog, Keyword::Flying));
    let s = attack(&s, P0, &[fog], P1);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(s.player(P1).life, 16);
    assert!(s.find_in_graveyard(P0, &FOG_ELEMENTAL).is_some());
}

/// "Counter target spell unless its controller pays {1}."
#[test]
fn force_spike_counters_unless_one_is_paid() {
    for paid in [true, false] {
        let s = Scenario::new()
            .active_player(P1)
            .hand(P0, &[FORCE_SPIKE])
            .hand(P1, &[BEAR_CUB])
            .mana(P0, ManaType::Blue, 1)
            .mana(P1, ManaType::Green, 3)
            .build();
        let s = cast(&s, P1, &BEAR_CUB, vec![], Payment::from_pool());
        let bear = spell_at(&s, 0);
        let s = act(&s, GameAction::pass(P1));
        let s = resolve_top(&cast(
            &s,
            P0,
            &FORCE_SPIKE,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        ));
        let s = pay(&s, P1, paid.then(Payment::from_pool));
        assert_eq!(s.find_in_graveyard(P1, &BEAR_CUB).is_none(), paid);
    }
}

/// "Scry 4, then draw two cards."
#[test]
fn foresee_scries_four_then_draws_two() {
    let s = Scenario::new()
        .hand(P0, &[FORESEE])
        .library(P0, &[FOREST, ISLAND, BEAR_CUB, SERRA_ANGEL, SHOCK])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = resolve_top(&cast(&s, P0, &FORESEE, vec![], Payment::from_pool()));
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert!(s.pending.is_none());
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert_eq!(bottom_of_library(&s, P0), Some(FOREST));
}

/// "Target player discards two cards, then draws as many cards as they
/// discarded this way."
#[test]
fn forget_replaces_the_discarded_cards() {
    let s = Scenario::new()
        .hand(P0, &[FORGET])
        .hand(P1, &[FOREST, ISLAND, BEAR_CUB])
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FORGET,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let cards = vec![
        s.find_in_hand(P1, &FOREST).unwrap(),
        s.find_in_hand(P1, &ISLAND).unwrap(),
    ];
    let s = choose(&s, P1, cards);
    assert_eq!(s.player(P1).hand.len(), 3);
    assert_eq!(s.player(P1).graveyard.len(), 2);
    // With one card in hand, one discarded and one drawn.
    let s = Scenario::new()
        .hand(P0, &[FORGET])
        .hand(P1, &[FOREST])
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FORGET,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).hand.len(), 1);
    assert_eq!(s.player(P1).library.len(), 4);
}

/// Fortress Crab, Fugitive Wizard, Giant Octopus (vanilla) and Glacial Wall
/// (defender).
#[test]
fn flight_to_glimpse_vanilla_creatures() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[FORTRESS_CRAB, FUGITIVE_WIZARD, GIANT_OCTOPUS, GLACIAL_WALL],
        )
        .build();
    for (card, pt) in [
        (FORTRESS_CRAB, (1, 6)),
        (FUGITIVE_WIZARD, (1, 1)),
        (GIANT_OCTOPUS, (3, 3)),
        (GLACIAL_WALL, (0, 7)),
    ] {
        let id = s.find_on_battlefield(P0, &card).unwrap();
        assert_eq!((s.power(id), s.toughness(id)), (Some(pt.0), Some(pt.1)));
    }
    let wall = s.find_on_battlefield(P0, &GLACIAL_WALL).unwrap();
    assert!(s.has_keyword(wall, Keyword::Defender));
}

/// "Draw a card, then draw cards equal to the number of cards named Frantic
/// Inventory in your graveyard."
#[test]
fn frantic_inventory_draws_more_for_each_in_the_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[FRANTIC_INVENTORY])
        .graveyard(P0, &[FRANTIC_INVENTORY, FRANTIC_INVENTORY])
        .graveyard(P1, &[FRANTIC_INVENTORY])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FRANTIC_INVENTORY,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), 3);
}

/// "{5}{U}{U}: This creature can't be blocked this turn."
#[test]
fn frilled_sea_serpent_becomes_unblockable() {
    let s = Scenario::new()
        .battlefield(P0, &[FRILLED_SEA_SERPENT])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Blue, 7)
        .build();
    let serpent = s.find_on_battlefield(P0, &FRILLED_SEA_SERPENT).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let index = ability_index(&s, serpent, "can't be blocked");
    let s = resolve_top(&activate(&s, P0, serpent, index, vec![], Payment::from_pool()).unwrap());
    let s = to_blocks(&s, &[serpent]);
    assert!(!try_block(&s, bear, serpent));
}

/// "Whenever this creature becomes the target of a spell or ability an
/// opponent controls, counter that spell or ability unless its controller
/// pays {2}."
#[test]
fn frost_titan_taxes_opponents_targeting_it() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[FROST_TITAN])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .build();
    let titan = s.find_on_battlefield(P0, &FROST_TITAN).unwrap();
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(titan)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    let s = pay(&s, P1, None);
    assert!(s.stack.is_empty());
    assert!(s.find_in_graveyard(P1, &LIGHTNING_BOLT).is_some());
    assert_eq!(s.object(titan).unwrap().damage, 0);
}

/// "Whenever this creature enters or attacks, tap target permanent. It
/// doesn't untap during its controller's next untap step."
#[test]
fn frost_titan_freezes_a_permanent_on_entering() {
    let s = Scenario::new()
        .hand(P0, &[FROST_TITAN])
        .battlefield(P1, &[MOUNTAIN])
        .mana(P0, ManaType::Blue, 6)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let mountain = s.find_on_battlefield(P1, &MOUNTAIN).unwrap();
    let s = resolve_top(&cast(&s, P0, &FROST_TITAN, vec![], Payment::from_pool()));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(mountain)]));
    assert!(is_tapped(&s, mountain));
    let s = advance_until(&s, at_step(2, Step::Upkeep));
    assert!(is_tapped(&s, mountain));
    let s = advance_until(&s, at_step(4, Step::Upkeep));
    assert!(!is_tapped(&s, mountain));
}

/// "Sliver creatures you control have flying."
#[test]
fn galerider_sliver_gives_slivers_flying() {
    let s = Scenario::new()
        .battlefield(P0, &[GALERIDER_SLIVER, BEAR_CUB])
        .battlefield(P1, &[GALERIDER_SLIVER])
        .build();
    let sliver = s.find_on_battlefield(P0, &GALERIDER_SLIVER).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(s.has_keyword(sliver, Keyword::Flying));
    assert!(!s.has_keyword(bear, Keyword::Flying));
}

/// "Prevent all combat damage that would be dealt to and dealt by enchanted
/// creature."
#[test]
fn gaseous_form_prevents_combat_damage_both_ways() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &GASEOUS_FORM, P0, &BEAR_CUB)
        .battlefield(P1, &[AIR_ELEMENTAL])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let air = s.find_on_battlefield(P1, &AIR_ELEMENTAL).unwrap();
    let s = attack(&s, P0, &[bear], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P1, air, bear);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert_eq!(s.object(air).unwrap().damage, 0);
}

/// "This creature gets +1/+0 as long as you control an artifact."
#[test]
fn gearsmith_prodigy_grows_with_an_artifact() {
    for (artifact, power) in [(false, 1), (true, 2)] {
        let mut scenario = Scenario::new().battlefield(P0, &[GEARSMITH_PRODIGY]);
        if artifact {
            scenario = scenario.battlefield(P0, &[ALADDINS_RING]);
        }
        let s = scenario.build();
        let prodigy = s.find_on_battlefield(P0, &GEARSMITH_PRODIGY).unwrap();
        assert_eq!(
            (s.power(prodigy), s.toughness(prodigy)),
            (Some(power), Some(2))
        );
    }
}

/// "Flying. {U}{U}{U}: Regenerate this creature."
#[test]
fn ghost_ship_regenerates() {
    let s = Scenario::new()
        .battlefield(P0, &[GHOST_SHIP])
        .hand(P0, &[DOOM_BLADE])
        .mana(P0, ManaType::Blue, 3)
        .mana(P0, ManaType::Black, 2)
        .build();
    let ship = s.find_on_battlefield(P0, &GHOST_SHIP).unwrap();
    assert!(s.has_keyword(ship, Keyword::Flying));
    let index = ability_index(&s, ship, "Regenerate");
    let s = resolve_top(&activate(&s, P0, ship, index, vec![], Payment::from_pool()).unwrap());
    let s = resolve_top(&cast(
        &s,
        P0,
        &DOOM_BLADE,
        vec![Target::Object(ship)],
        Payment::from_pool(),
    ));
    let ship = s.find_on_battlefield(P0, &GHOST_SHIP).unwrap();
    assert!(s.object(ship).unwrap().tapped, "regenerated");
}

/// "Up to two target creatures can't be blocked this turn."
#[test]
fn ghostform_makes_two_creatures_unblockable() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, BEAR_CUB])
        .battlefield(P1, &[AIR_ELEMENTAL])
        .hand(P0, &[GHOSTFORM])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let bears = s.find_all_on_battlefield(P0, &BEAR_CUB);
    let air = s.find_on_battlefield(P1, &AIR_ELEMENTAL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GHOSTFORM,
        bears.iter().map(|b| Target::Object(*b)).collect(),
        Payment::from_pool(),
    ));
    let s = to_blocks(&s, &bears);
    assert!(!try_block(&s, air, bears[0]));
    assert!(!try_block(&s, air, bears[1]));
}

/// "Whenever this creature becomes untapped, you may pay {2}. If you do,
/// draw a card."
#[test]
fn ghostly_pilferer_draws_for_two_as_it_untaps() {
    let s = Scenario::new()
        .step(Step::End)
        .active_player(P1)
        .battlefield_tapped(P0, &[GHOSTLY_PILFERER])
        .battlefield(P0, &[ISLAND, ISLAND])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = advance_until(&s, |s| s.pending.is_some() || !s.stack.is_empty());
    let s = resolve_top(&s);
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let s = pay(&s, P0, Some(Payment::tap(&islands)));
    // Turn 2 is P0's: the untap-step draw of the turn hasn't come yet.
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// "Whenever an opponent casts a spell from anywhere other than their hand,
/// draw a card. Discard a card: This creature can't be blocked this turn."
#[test]
fn ghostly_pilferer_draws_for_spells_cast_from_elsewhere_and_slips_blockers() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[GHOSTLY_PILFERER])
        .hand(P1, &[THINK_TWICE])
        .graveyard(P1, &[THINK_TWICE])
        .mana(P1, ManaType::Blue, 5)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = cast(&s, P1, &THINK_TWICE, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1, "cast from hand: no trigger");
    let card = s.find_in_graveyard(P1, &THINK_TWICE).unwrap();
    let s = cast_from(
        &s,
        P1,
        card,
        vec![],
        Payment {
            alternative: Some(AlternativeCost::Flashback),
            ..Payment::from_pool()
        },
    )
    .unwrap();
    assert_eq!(s.stack.len(), 3);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 1);

    let s = Scenario::new()
        .battlefield(P0, &[GHOSTLY_PILFERER])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[FOREST])
        .build();
    let pilferer = s.find_on_battlefield(P0, &GHOSTLY_PILFERER).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let index = ability_index(&s, pilferer, "Discard a card");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            pilferer,
            index,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Discard(forest)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    let s = to_blocks(&s, &[pilferer]);
    assert!(!try_block(&s, bear, pilferer));
}

/// "This creature gets +0/+3 as long as it's untapped."
#[test]
fn giant_tortoise_is_tougher_untapped() {
    let s = Scenario::new()
        .battlefield(P0, &[GIANT_TORTOISE])
        .battlefield_tapped(P1, &[GIANT_TORTOISE])
        .build();
    let untapped = s.find_on_battlefield(P0, &GIANT_TORTOISE).unwrap();
    let tapped = s.find_on_battlefield(P1, &GIANT_TORTOISE).unwrap();
    assert_eq!(s.toughness(untapped), Some(4));
    assert_eq!(s.toughness(tapped), Some(1));
}

/// "Trample. This creature can't attack unless there is a Mountain on the
/// battlefield."
#[test]
fn glacial_crasher_needs_a_mountain_to_attack() {
    for mountain in [false, true] {
        let mut scenario = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[GLACIAL_CRASHER]);
        if mountain {
            scenario = scenario.battlefield(P1, &[MOUNTAIN]);
        }
        let s = scenario.build();
        let crasher = s.find_on_battlefield(P0, &GLACIAL_CRASHER).unwrap();
        assert!(s.has_keyword(crasher, Keyword::Trample));
        assert_eq!(declare_attack(&s, &[crasher]).is_ok(), mountain);
    }
}

/// "Look at the top three cards of your library. Put one of them into your
/// hand and the rest into your graveyard."
#[test]
fn glimpse_the_future_keeps_one_of_three() {
    let s = Scenario::new()
        .hand(P0, &[GLIMPSE_THE_FUTURE])
        .library(P0, &[FOREST, ISLAND, BEAR_CUB, SHOCK])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GLIMPSE_THE_FUTURE,
        vec![],
        Payment::from_pool(),
    ));
    let bear = find_in_library(&s, P0, &BEAR_CUB).unwrap();
    let s = choose(&s, P0, vec![bear]);
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert!(s.find_in_graveyard(P0, &ISLAND).is_some());
    assert_eq!(top_of_library(&s, P0), Some(SHOCK));
}

// ----- Harbor Serpent – Invisibility ------------------------------------------

/// "Islandwalk. This creature can't attack unless there are five or more
/// Islands on the battlefield."
#[test]
fn harbor_serpent_needs_five_islands_to_attack() {
    for (theirs, ok) in [(1, false), (2, true)] {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[HARBOR_SERPENT, ISLAND, ISLAND, ISLAND])
            .battlefield(P1, &vec![ISLAND; theirs])
            .build();
        let serpent = s.find_on_battlefield(P0, &HARBOR_SERPENT).unwrap();
        assert!(s.has_keyword(serpent, Keyword::Islandwalk));
        assert_eq!(declare_attack(&s, &[serpent]).is_ok(), ok);
    }
}

/// "Enchanted creature gets +0/+2 and has '{T}: Draw a card, then discard a
/// card.'"
#[test]
fn hard_cover_toughens_and_grants_looting() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &HARD_COVER, P0, &BEAR_CUB)
        .hand(P0, &[FOREST])
        .library(P0, &[ISLAND, SHOCK])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!(s.toughness(bear), Some(4));
    let index = ability_index(&s, bear, "Draw a card, then discard");
    let s = resolve_top(&activate(&s, P0, bear, index, vec![], Payment::from_pool()).unwrap());
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert!(s.object(bear).unwrap().tapped);
}

/// "Flying. {1}{U}{U}: Target creature gains flying until end of turn."
#[test]
fn harmattan_efreet_gives_flying() {
    let s = Scenario::new()
        .battlefield(P0, &[HARMATTAN_EFREET, BEAR_CUB])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let efreet = s.find_on_battlefield(P0, &HARMATTAN_EFREET).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(s.has_keyword(efreet, Keyword::Flying));
    let index = ability_index(&s, efreet, "gains flying");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            efreet,
            index,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.has_keyword(bear, Keyword::Flying));
}

/// "Return all green permanents to their owners' hands."
#[test]
fn hibernation_returns_green_permanents() {
    let s = Scenario::new()
        .hand(P0, &[HIBERNATION])
        .battlefield(P0, &[BEAR_CUB, SERRA_ANGEL])
        .battlefield(P1, &[BEAR_CUB, FOREST])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &HIBERNATION, vec![], Payment::from_pool()));
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_hand(P1, &BEAR_CUB).is_some());
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
    assert!(s.find_on_battlefield(P1, &FOREST).is_some());
}

/// "Whenever this creature attacks, if you control a Teferi planeswalker,
/// draw a card."
#[test]
fn historian_of_zhalfir_draws_with_a_teferi() {
    for teferi in [false, true] {
        let mut scenario = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[HISTORIAN_OF_ZHALFIR])
            .unknown_library(P0, 3);
        if teferi {
            scenario = scenario.battlefield(P0, &[TEFERI_TIMELESS_VOYAGER]);
        }
        let s = scenario.build();
        let historian = s.find_on_battlefield(P0, &HISTORIAN_OF_ZHALFIR).unwrap();
        let s = attack(&s, P0, &[historian], P1);
        assert_eq!(s.stack.len(), usize::from(teferi));
        if teferi {
            let s = resolve_top(&s);
            assert_eq!(s.player(P0).hand.len(), 1);
        }
    }
}

/// "Flying. When this creature enters, scry 2."
#[test]
fn horizon_scholar_scries_two_on_entering() {
    let s = Scenario::new()
        .hand(P0, &[HORIZON_SCHOLAR])
        .library(P0, &[FOREST, ISLAND, SHOCK])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &HORIZON_SCHOLAR,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert_eq!(top_of_library(&s, P0), Some(ISLAND));
    assert_eq!(bottom_of_library(&s, P0), Some(FOREST));
    let scholar = s.find_on_battlefield(P0, &HORIZON_SCHOLAR).unwrap();
    assert!(s.has_keyword(scholar, Keyword::Flying));
}

/// Horned Turtle: vanilla 1/4.
#[test]
fn horned_turtle_is_a_vanilla_one_four() {
    let s = Scenario::new().battlefield(P0, &[HORNED_TURTLE]).build();
    let turtle = s.find_on_battlefield(P0, &HORNED_TURTLE).unwrap();
    assert_eq!((s.power(turtle), s.toughness(turtle)), (Some(1), Some(4)));
}

/// "{U}: Untap this creature."
#[test]
fn horseshoe_crab_untaps_itself() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[HORSESHOE_CRAB])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let crab = s.find_on_battlefield(P0, &HORSESHOE_CRAB).unwrap();
    let index = ability_index(&s, crab, "Untap");
    let s = resolve_top(&activate(&s, P0, crab, index, vec![], Payment::from_pool()).unwrap());
    assert!(!s.object(crab).unwrap().tapped);
}

/// "Return all artifacts target player owns to their hand."
#[test]
fn hurkyls_recall_returns_one_players_artifacts() {
    let s = Scenario::new()
        .hand(P0, &[HURKYLS_RECALL])
        .battlefield(P0, &[ALADDINS_RING])
        .battlefield(P1, &[ALADDINS_RING, BEAR_CUB])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &HURKYLS_RECALL,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P1, &ALADDINS_RING).is_some());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
    assert!(s.find_on_battlefield(P0, &ALADDINS_RING).is_some());
}

/// "Choose one — Counter target spell if it's red. / Destroy target
/// permanent if it's red." Any spell or permanent can be the target.
#[test]
fn hydroblast_counters_or_destroys_only_red() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P0, &[HYDROBLAST, HYDROBLAST])
        .hand(P1, &[BEAR_CUB, LIGHTNING_BOLT])
        .mana(P0, ManaType::Blue, 2)
        .mana(P1, ManaType::Green, 2)
        .mana(P1, ManaType::Red, 1)
        .build();
    let s = cast(&s, P1, &BEAR_CUB, vec![], Payment::from_pool());
    let bear = spell_at(&s, 0);
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let bolt = spell_at(&s, 1);
    let s = act(&s, GameAction::pass(P1));
    let s = cast_mode(
        &s,
        P0,
        &HYDROBLAST,
        vec![Target::Object(bolt)],
        Payment::from_pool(),
        Some(0),
    );
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &LIGHTNING_BOLT).is_some());
    let s = act(&s, GameAction::pass(P1));
    let s = cast_mode(
        &s,
        P0,
        &HYDROBLAST,
        vec![Target::Object(bear)],
        Payment::from_pool(),
        Some(0),
    );
    let s = resolve_top(&resolve_top(&s));
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
    assert_eq!(s.player(P0).life, 20);

    let s = Scenario::new()
        .hand(P0, &[HYDROBLAST])
        .battlefield(P1, &[GOBLIN_BOARDERS])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let goblin = s.find_on_battlefield(P1, &GOBLIN_BOARDERS).unwrap();
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &HYDROBLAST,
        vec![Target::Object(goblin)],
        Payment::from_pool(),
        Some(1),
    ));
    assert!(s.find_in_graveyard(P1, &GOBLIN_BOARDERS).is_some());
}

/// "Attacking creatures get -2/-0 until end of turn. Draw a card."
#[test]
fn hydrolash_weakens_attackers_and_draws() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SERRA_ANGEL, BEAR_CUB])
        .hand(P0, &[HYDROLASH])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = attack(&s, P0, &[angel], P1);
    let s = resolve_top(&cast(&s, P0, &HYDROLASH, vec![], Payment::from_pool()));
    assert_eq!(s.power(angel), Some(2));
    assert_eq!(s.power(bear), Some(2));
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// "Target creature gets -5/-0 until end of turn."
#[test]
fn hydrosurge_shrinks_power_by_five() {
    let s = Scenario::new()
        .hand(P0, &[HYDROSURGE])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &HYDROSURGE,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(angel), s.toughness(angel)), (Some(-1), Some(4)));
}

/// "Enchanted creature can't attack or block, and its activated abilities
/// can't be activated. When enchanted creature becomes the target of a
/// spell or ability, destroy this Aura."
#[test]
fn ice_cage_holds_a_creature_until_it_is_targeted() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[LLANOWAR_ELVES])
        .attached(P1, &ICE_CAGE, P0, &LLANOWAR_ELVES)
        .build();
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    assert!(declare_attack(&s, &[elves]).is_err());
    assert!(activate(&s, P0, elves, 0, vec![], Payment::from_pool()).is_err());

    let s = Scenario::new()
        .battlefield(P0, &[LLANOWAR_ELVES])
        .attached(P1, &ICE_CAGE, P0, &LLANOWAR_ELVES)
        .hand(P0, &[HYDROSURGE])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    let s = cast(
        &s,
        P0,
        &HYDROSURGE,
        vec![Target::Object(elves)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &ICE_CAGE).is_some());
    assert!(activate(&s, P0, elves, 0, vec![], Payment::from_pool()).is_ok());
}

/// "Enchanted creature gets +4/+4. When enchanted creature becomes the
/// target of a spell or ability, sacrifice this Aura."
#[test]
fn illusionary_armor_pumps_until_targeted() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &ILLUSIONARY_ARMOR, P0, &BEAR_CUB)
        .hand(P0, &[HYDROSURGE])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(6), Some(6)));
    let s = cast(
        &s,
        P0,
        &HYDROSURGE,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &ILLUSIONARY_ARMOR).is_some());
    assert_eq!(s.toughness(bear), Some(2));
}

/// "Flying. When this creature becomes the target of a spell or ability,
/// sacrifice it."
#[test]
fn illusionary_servant_is_sacrificed_when_targeted() {
    let s = Scenario::new()
        .battlefield(P1, &[ILLUSIONARY_SERVANT])
        .hand(P0, &[HYDROSURGE])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let servant = s.find_on_battlefield(P1, &ILLUSIONARY_SERVANT).unwrap();
    assert!(s.has_keyword(servant, Keyword::Flying));
    let s = cast(
        &s,
        P0,
        &HYDROSURGE,
        vec![Target::Object(servant)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &ILLUSIONARY_SERVANT).is_some());
}

/// "Cast this spell only if you've cast another spell this turn. Flying."
#[test]
fn illusory_angel_needs_another_spell_first() {
    let s = Scenario::new()
        .hand(P0, &[ILLUSORY_ANGEL, HYDROSURGE])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert!(try_cast(&s, P0, &ILLUSORY_ANGEL, vec![], Payment::from_pool()).is_err());
    let s = resolve_top(&cast(
        &s,
        P0,
        &HYDROSURGE,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&cast(&s, P0, &ILLUSORY_ANGEL, vec![], Payment::from_pool()));
    let angel = s.find_on_battlefield(P0, &ILLUSORY_ANGEL).unwrap();
    assert!(s.has_keyword(angel, Keyword::Flying));
}

/// "At the beginning of your upkeep, if you have a card in hand, return
/// this creature to its owner's hand."
#[test]
fn imaginary_pet_returns_to_hand_while_you_hold_a_card() {
    for holding in [false, true] {
        let mut scenario = Scenario::new()
            .step(Step::End)
            .active_player(P1)
            .battlefield(P0, &[IMAGINARY_PET])
            .unknown_library(P0, 3)
            .unknown_library(P1, 3);
        if holding {
            scenario = scenario.hand(P0, &[FOREST]);
        }
        let s = advance_until(&scenario.build(), at_step(2, Step::Upkeep));
        assert_eq!(s.stack.len(), usize::from(holding));
        if holding {
            let s = resolve_top(&s);
            assert!(s.find_in_hand(P0, &IMAGINARY_PET).is_some());
        }
    }
}

/// "Look at the top five cards of your library, then put them back in any
/// order."
#[test]
fn index_reorders_the_top_five() {
    let s = Scenario::new()
        .hand(P0, &[INDEX])
        .library(P0, &[FOREST, ISLAND, BEAR_CUB, SHOCK, SWAMP, SERRA_ANGEL])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let s = resolve_top(&cast(&s, P0, &INDEX, vec![], Payment::from_pool()));
    let s = order_with_first(&s, P0, &SWAMP);
    assert_eq!(top_of_library(&s, P0), Some(SWAMP));
    assert_eq!(library_card(&s, P0, 5), Some(SERRA_ANGEL));
    assert_eq!(s.player(P0).library.len(), 6);
}

/// "Whenever an opponent casts a green spell, you draw a card."
#[test]
fn insight_draws_when_an_opponent_casts_green() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[INSIGHT])
        .hand(P1, &[BEAR_CUB, LIGHTNING_BOLT])
        .mana(P1, ManaType::Green, 2)
        .mana(P1, ManaType::Red, 1)
        .unknown_library(P0, 3)
        .build();
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let s = cast(&s, P1, &BEAR_CUB, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// "Target player draws two cards."
#[test]
fn inspiration_makes_a_player_draw_two() {
    let s = Scenario::new()
        .hand(P0, &[INSPIRATION])
        .unknown_library(P1, 3)
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &INSPIRATION,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).hand.len(), 2);
}

/// "Return up to two target creatures to their owners' hands."
#[test]
fn into_the_void_bounces_two_creatures() {
    let s = Scenario::new()
        .hand(P0, &[INTO_THE_VOID])
        .battlefield(P1, &[BEAR_CUB, SERRA_ANGEL])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &INTO_THE_VOID,
        vec![Target::Object(bear), Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P1, &BEAR_CUB).is_some());
    assert!(s.find_in_hand(P1, &SERRA_ANGEL).is_some());
}

/// "Creatures don't untap during their controllers' untap steps. Whenever a
/// creature enters, untap all creatures."
#[test]
fn intruder_alarm_stops_untapping_until_a_creature_enters() {
    let s = Scenario::new()
        .step(Step::End)
        .active_player(P1)
        .battlefield(P0, &[INTRUDER_ALARM])
        .battlefield_tapped(P0, &[BEAR_CUB, FOREST, FOREST])
        .hand(P0, &[BEAR_CUB])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let tapped = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = advance_until(&s, at_step(2, Step::PrecombatMain));
    assert!(is_tapped(&s, tapped), "creatures don't untap");
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    assert!(forests.iter().all(|f| !is_tapped(&s, *f)), "lands do");
    let s = resolve_top(&cast(&s, P0, &BEAR_CUB, vec![], Payment::tap(&forests)));
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert!(!is_tapped(&s, tapped));
}

/// "Enchanted creature can't be blocked except by Walls."
#[test]
fn invisibility_lets_only_walls_block() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &INVISIBILITY, P0, &BEAR_CUB)
        .battlefield(P1, &[AIR_ELEMENTAL, GLACIAL_WALL])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let air = s.find_on_battlefield(P1, &AIR_ELEMENTAL).unwrap();
    let wall = s.find_on_battlefield(P1, &GLACIAL_WALL).unwrap();
    let s = to_blocks(&s, &[bear]);
    assert!(!try_block(&s, air, bear));
    assert!(try_block(&s, wall, bear));
}

// ----- Island Fish Jasconius – Leyline of Anticipation --------------------------

fn at_upkeep(scenario: Scenario) -> GameState {
    let s = scenario
        .step(Step::End)
        .active_player(P1)
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    advance_until(&s, |s| {
        s.turn.number == 2 && s.turn.step == Step::Upkeep && s.priority.is_some()
    })
}

/// "This creature can't attack unless defending player controls an Island.
/// When you control no Islands, sacrifice this creature."
#[test]
fn island_fish_jasconius_attacks_only_into_islands_and_needs_its_own() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ISLAND_FISH_JASCONIUS, ISLAND])
        .build();
    let fish = s.find_on_battlefield(P0, &ISLAND_FISH_JASCONIUS).unwrap();
    assert!(declare_attack(&s, &[fish]).is_err());
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ISLAND_FISH_JASCONIUS, ISLAND])
        .battlefield(P1, &[ISLAND])
        .build();
    let fish = s.find_on_battlefield(P0, &ISLAND_FISH_JASCONIUS).unwrap();
    assert!(declare_attack(&s, &[fish]).is_ok());

    let s = Scenario::new()
        .battlefield(P0, &[ISLAND_FISH_JASCONIUS])
        .battlefield(P1, &[ISLAND])
        .build();
    let s = resolve_top(&act(&s, GameAction::pass(P0)));
    assert!(s.find_in_graveyard(P0, &ISLAND_FISH_JASCONIUS).is_some());
}

/// "This creature doesn't untap during your untap step. At the beginning of
/// your upkeep, you may pay {U}{U}{U}. If you do, untap this creature."
#[test]
fn island_fish_jasconius_untaps_only_when_paid() {
    let s = at_upkeep(
        Scenario::new()
            .battlefield_tapped(P0, &[ISLAND_FISH_JASCONIUS])
            .battlefield(P0, &[ISLAND, ISLAND, ISLAND]),
    );
    let fish = s.find_on_battlefield(P0, &ISLAND_FISH_JASCONIUS).unwrap();
    assert!(s.object(fish).unwrap().tapped);
    let s = resolve_top(&s);
    let declined = pay(&s, P0, None);
    assert!(declined.object(fish).unwrap().tapped);
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let s = pay(&s, P0, Some(Payment::tap(&islands)));
    assert!(!s.object(fish).unwrap().tapped);
}

/// "Target creature gains flying until end of turn."
#[test]
fn jump_gives_flying() {
    let s = Scenario::new()
        .hand(P0, &[JUMP])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &JUMP,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert!(s.has_keyword(bear, Keyword::Flying));
}

/// "Trample. This creature enters tapped and doesn't untap during your
/// untap step."
#[test]
fn leviathan_enters_tapped_with_trample() {
    let s = Scenario::new()
        .hand(P0, &[LEVIATHAN])
        .mana(P0, ManaType::Blue, 9)
        .build();
    let s = resolve_top(&cast(&s, P0, &LEVIATHAN, vec![], Payment::from_pool()));
    let leviathan = s.find_on_battlefield(P0, &LEVIATHAN).unwrap();
    assert!(s.object(leviathan).unwrap().tapped);
    assert!(s.has_keyword(leviathan, Keyword::Trample));
}

/// "At the beginning of your upkeep, you may sacrifice two Islands. If you
/// do, untap this creature."
#[test]
fn leviathan_untaps_for_two_islands() {
    let s = at_upkeep(
        Scenario::new()
            .battlefield_tapped(P0, &[LEVIATHAN])
            .battlefield(P0, &[ISLAND, ISLAND, ISLAND]),
    );
    let leviathan = s.find_on_battlefield(P0, &LEVIATHAN).unwrap();
    assert!(s.object(leviathan).unwrap().tapped);
    let s = resolve_top(&s);
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let s = choose(&s, P0, islands[..2].to_vec());
    assert!(!s.object(leviathan).unwrap().tapped);
    assert_eq!(s.find_all_on_battlefield(P0, &ISLAND).len(), 1);
}

/// "This creature can't attack unless you sacrifice two Islands."
#[test]
fn leviathan_attacks_only_by_sacrificing_two_islands() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[LEVIATHAN, ISLAND, ISLAND])
        .build();
    let leviathan = s.find_on_battlefield(P0, &LEVIATHAN).unwrap();
    assert!(declare_attack(&s, &[leviathan]).is_err());
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let s = act(
        &s,
        GameAction::declare_attackers(
            P0,
            vec![AttackDeclaration {
                attacker: leviathan,
                target: AttackTarget::Player(P1),
            }],
        )
        .payment(Payment {
            additional: islands
                .iter()
                .map(|i| AdditionalCost::Sacrifice(*i))
                .collect(),
            ..Payment::default()
        })
        .build(),
    );
    assert!(s.object(leviathan).unwrap().is_attacking());
    assert_eq!(s.player(P0).graveyard.len(), 2);
}

/// "You and target player exchange control of the creature you each control
/// with the greatest mana value. Then exchange control of artifacts the
/// same way. If two or more permanents a player controls are tied for
/// greatest, their controller chooses one of them."
#[test]
fn juxtapose_swaps_the_biggest_creatures_and_artifacts() {
    let s = Scenario::new()
        .hand(P0, &[JUXTAPOSE])
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS, BRASS_MAN])
        .battlefield(P1, &[SERRA_ANGEL, AIR_ELEMENTAL, BEAR_CUB, VEDALKEN_ORRERY])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &JUXTAPOSE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    // P1's two five-drops tie: P1 chooses.
    let Some(Decision::EffectChoice { player, .. }) = &s.pending else {
        panic!("expected P1's choice, got {:?}", s.pending);
    };
    assert_eq!(*player, P1);
    let s = choose(&s, P1, vec![angel]);
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
    assert!(s.find_on_battlefield(P1, &AIR_ELEMENTAL).is_some());
    assert_eq!(s.find_all_on_battlefield(P1, &BEAR_CUB).len(), 2);
    assert!(s.find_on_battlefield(P0, &SAVANNAH_LIONS).is_some());
    // The artifacts: Brass Man (an artifact creature) for the Orrery.
    assert!(s.find_on_battlefield(P0, &VEDALKEN_ORRERY).is_some());
    assert!(s.find_on_battlefield(P1, &BRASS_MAN).is_some());
}

/// "{T}, Discard a nonblack card: Draw a card. {T}, Discard a black card:
/// Draw two cards, then discard one of them."
#[test]
fn krovikan_sorcerer_draws_by_discarding() {
    let position = || {
        Scenario::new()
            .battlefield(P0, &[KROVIKAN_SORCERER])
            .hand(P0, &[ISLAND, DURESS])
            .library(P0, &[FOREST, SWAMP, BEAR_CUB])
            .build()
    };
    // Nonblack: one card.
    let s = position();
    let sorcerer = s.find_on_battlefield(P0, &KROVIKAN_SORCERER).unwrap();
    let island = s.find_in_hand(P0, &ISLAND).unwrap();
    let duress = s.find_in_hand(P0, &DURESS).unwrap();
    let nonblack = ability_index(&s, sorcerer, "nonblack");
    let discard = |card| Payment {
        additional: vec![AdditionalCost::Discard(card)],
        ..Payment::default()
    };
    assert!(activate(&s, P0, sorcerer, nonblack, vec![], discard(duress)).is_err());
    let one = resolve_top(&activate(&s, P0, sorcerer, nonblack, vec![], discard(island)).unwrap());
    assert!(one.find_in_hand(P0, &FOREST).is_some());
    assert_eq!(one.player(P0).hand.len(), 2);
    // Black: two, then one of those two is discarded.
    let black = ability_index(&s, sorcerer, "a black card");
    let s = resolve_top(&activate(&s, P0, sorcerer, black, vec![], discard(duress)).unwrap());
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseObjects { candidates, .. },
        ..
    }) = &s.pending
    else {
        panic!("expected the choice, got {:?}", s.pending);
    };
    assert_eq!(candidates.len(), 2, "not the Island");
    let swamp = s.find_in_hand(P0, &SWAMP).unwrap();
    let s = choose(&s, P0, vec![swamp]);
    assert!(s.find_in_graveyard(P0, &SWAMP).is_some());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
}

/// "Creatures you control have flying."
#[test]
fn levitation_gives_your_creatures_flying() {
    let s = Scenario::new()
        .battlefield(P0, &[LEVITATION, BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let mine = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert!(s.has_keyword(mine, Keyword::Flying));
    assert!(!s.has_keyword(theirs, Keyword::Flying));
}

/// "+2: Each player draws a card. −1: Target player draws a card. −10:
/// Target player mills twenty cards."
#[test]
fn jace_beleren_draws_and_mills() {
    let s = Scenario::new()
        .battlefield(P0, &[JACE_BELEREN])
        .counters(P0, &JACE_BELEREN, CounterKind::Loyalty, 7)
        .unknown_library(P0, 3)
        .unknown_library(P1, 25)
        .build();
    let jace = s.find_on_battlefield(P0, &JACE_BELEREN).unwrap();
    let plus = ability_index(&s, jace, "Each player draws");
    let t = resolve_top(&activate(&s, P0, jace, plus, vec![], Payment::default()).unwrap());
    assert_eq!(t.player(P0).hand.len(), 1);
    assert_eq!(t.player(P1).hand.len(), 1);
    let minus = ability_index(&s, jace, "Target player draws");
    let t = resolve_top(
        &activate(
            &s,
            P0,
            jace,
            minus,
            vec![Target::Player(P1)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(t.player(P1).hand.len(), 1);
    assert_eq!(t.player(P0).hand.len(), 0);
    let ult = ability_index(&s, jace, "mills twenty");
    let t = resolve_top(
        &activate(
            &s,
            P0,
            jace,
            ult,
            vec![Target::Player(P1)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(t.player(P1).graveyard.len(), 20);
    assert_eq!(t.player(P1).library.len(), 5);
}

/// "Whenever you draw a card, you may have target player mill a card."
#[test]
fn jaces_erasure_mills_when_you_draw() {
    let s = Scenario::new()
        .battlefield(P0, &[JACES_ERASURE, ARCHIVIST])
        .library(P0, &[ISLAND])
        .library(P1, &[FOREST, SWAMP])
        .build();
    let archivist = s.find_on_battlefield(P0, &ARCHIVIST).unwrap();
    let index = ability_index(&s, archivist, "Draw a card");
    let s = resolve_top(&activate(&s, P0, archivist, index, vec![], Payment::from_pool()).unwrap());
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Player(P1)])
    } else {
        s
    };
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert!(s.find_in_graveyard(P1, &FOREST).is_some());
}

/// "Draw three cards."
#[test]
fn jaces_ingenuity_draws_three() {
    let s = Scenario::new()
        .hand(P0, &[JACES_INGENUITY])
        .unknown_library(P0, 4)
        .mana(P0, ManaType::Blue, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &JACES_INGENUITY,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), 3);
}

/// "If this card is in your opening hand, you may begin the game with it on
/// the battlefield."
#[test]
fn leyline_of_anticipation_begins_the_game_on_the_battlefield() {
    let mut deck0: Vec<OracleId> = vec![LEYLINE_OF_ANTICIPATION];
    deck0.extend(vec![ISLAND; 20]);
    let g = Game::new(&deck0, &[FOREST; 20]);
    let leyline = g.hand(P0, &LEYLINE_OF_ANTICIPATION);
    assert!(matches!(
        g.s.pending,
        Some(Decision::OpeningHand { player: P0, .. })
    ));
    let s = choose(&g.s, P0, vec![leyline]);
    assert!(
        s.find_on_battlefield(P0, &LEYLINE_OF_ANTICIPATION)
            .is_some()
    );
}

/// "You may cast spells as though they had flash."
#[test]
fn leyline_of_anticipation_gives_every_spell_flash() {
    let position = |leyline: bool| {
        let mut scenario = Scenario::new()
            .step(Step::Upkeep)
            .hand(P0, &[BEAR_CUB])
            .mana(P0, ManaType::Green, 2);
        if leyline {
            scenario = scenario.battlefield(P0, &[LEYLINE_OF_ANTICIPATION]);
        }
        scenario.build()
    };
    assert!(
        try_cast(
            &position(false),
            P0,
            &BEAR_CUB,
            vec![],
            Payment::from_pool()
        )
        .is_err()
    );
    assert!(try_cast(&position(true), P0, &BEAR_CUB, vec![], Payment::from_pool()).is_ok());
}

/// "+1: Draw a card. Target player mills a card. 0: Target player mills ten
/// cards. −7: Any number of target players each draw twenty cards."
#[test]
fn jace_memory_adept_draws_and_mills() {
    let s = Scenario::new()
        .battlefield(P0, &[JACE_MEMORY_ADEPT])
        .counters(P0, &JACE_MEMORY_ADEPT, CounterKind::Loyalty, 3)
        .unknown_library(P0, 25)
        .unknown_library(P1, 25)
        .build();
    let jace = s.find_on_battlefield(P0, &JACE_MEMORY_ADEPT).unwrap();
    let plus = ability_index(&s, jace, "Draw a card");
    let t = resolve_top(
        &activate(
            &s,
            P0,
            jace,
            plus,
            vec![Target::Player(P1)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(t.player(P0).hand.len(), 1);
    assert_eq!(t.player(P1).graveyard.len(), 1);
    let zero = ability_index(&s, jace, "mills ten");
    let t = resolve_top(
        &activate(
            &s,
            P0,
            jace,
            zero,
            vec![Target::Player(P1)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(t.player(P1).graveyard.len(), 10);
    let ult = ability_index(&s, jace, "draw twenty");
    let t = resolve_top(
        &activate(
            &s,
            P0,
            jace,
            ult,
            vec![Target::Player(P0), Target::Player(P1)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(t.player(P0).hand.len(), 20);
    assert_eq!(t.player(P1).hand.len(), 20);
}

/// "{U}, {T}: Each player discards their hand, then draws cards equal to
/// the greatest number of cards a player discarded this way."
#[test]
fn jaces_archivist_refills_every_hand_to_the_biggest() {
    let s = Scenario::new()
        .battlefield(P0, &[JACES_ARCHIVIST])
        .hand(P0, &[FOREST])
        .hand(P1, &[FOREST, ISLAND, BEAR_CUB])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let archivist = s.find_on_battlefield(P0, &JACES_ARCHIVIST).unwrap();
    let index = ability_index(&s, archivist, "discards their hand");
    let s = resolve_top(&activate(&s, P0, archivist, index, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).hand.len(), 3);
    assert_eq!(s.player(P1).hand.len(), 3);
    assert_eq!(s.player(P1).graveyard.len(), 3);
}

/// "Flying. This creature gets +4/+4 as long as an opponent has ten or more
/// cards in their graveyard."
#[test]
fn jaces_phantasm_grows_with_a_full_opposing_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[JACES_PHANTASM])
        .graveyard(P0, &[FOREST; 12])
        .graveyard(P1, &[FOREST; 9])
        .build();
    let phantasm = s.find_on_battlefield(P0, &JACES_PHANTASM).unwrap();
    assert!(s.has_keyword(phantasm, Keyword::Flying));
    assert_eq!(
        s.power(phantasm),
        Some(1),
        "only your own graveyard is full"
    );
    let s = Scenario::new()
        .battlefield(P0, &[JACES_PHANTASM])
        .graveyard(P1, &[FOREST; 10])
        .build();
    let phantasm = s.find_on_battlefield(P0, &JACES_PHANTASM).unwrap();
    assert_eq!(
        (s.power(phantasm), s.toughness(phantasm)),
        (Some(5), Some(5))
    );
}

#[test]
fn kraken_hatchling_is_a_vanilla_zero_four() {
    let s = Scenario::new().battlefield(P0, &[KRAKEN_HATCHLING]).build();
    let kraken = s.find_on_battlefield(P0, &KRAKEN_HATCHLING).unwrap();
    assert_eq!((s.power(kraken), s.toughness(kraken)), (Some(0), Some(4)));
}

/// "Flying. When this creature enters, target opponent mills five cards.
/// You may cast an instant or sorcery spell from among them without paying
/// its mana cost."
#[test]
fn jaces_mindseeker_mills_five_and_casts_a_spell_from_them() {
    let s = Scenario::new()
        .hand(P0, &[JACES_MINDSEEKER])
        .library(P1, &[FOREST, DIVINATION, BEAR_CUB, SWAMP, ISLAND, OPT])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Blue, 6)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &JACES_MINDSEEKER,
        vec![],
        Payment::from_pool(),
    ));
    let mindseeker = s.find_on_battlefield(P0, &JACES_MINDSEEKER).unwrap();
    assert!(s.has_keyword(mindseeker, Keyword::Flying));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!(s.player(P1).graveyard.len(), 5);
    assert!(top_of_library(&s, P1) == Some(OPT), "Opt wasn't milled");
    let divination = s.find_in_graveyard(P1, &DIVINATION).unwrap();
    let s = resolve_top(&cast_from(&s, P0, divination, vec![], free()).unwrap());
    assert_eq!(s.player(P0).hand.len(), 2);
    // An opponent's card cast by you goes to its owner's graveyard.
    assert!(s.find_in_graveyard(P1, &DIVINATION).is_some());
}

/// "+1: Look at the top two cards of your library. Put one of them into
/// your graveyard. −3: Return another target nonland permanent to its
/// owner's hand. −8: Each player shuffles their hand and graveyard into
/// their library. You draw seven cards."
#[test]
fn jace_the_living_guildpact_filters_bounces_and_restarts() {
    let s = Scenario::new()
        .battlefield(P0, &[JACE_THE_LIVING_GUILDPACT])
        .counters(P0, &JACE_THE_LIVING_GUILDPACT, CounterKind::Loyalty, 4)
        .battlefield(P1, &[BEAR_CUB])
        .library(P0, &[FOREST, ISLAND, SWAMP, OPT, OPT, OPT, OPT, OPT])
        .hand(P0, &[DIVINATION])
        .graveyard(P0, &[SHOCK])
        .hand(P1, &[SERRA_ANGEL])
        .graveyard(P1, &[AIR_ELEMENTAL])
        .unknown_library(P1, 3)
        .build();
    let jace = s
        .find_on_battlefield(P0, &JACE_THE_LIVING_GUILDPACT)
        .unwrap();
    let plus = ability_index(&s, jace, "top two cards");
    let t = resolve_top(&activate(&s, P0, jace, plus, vec![], Payment::default()).unwrap());
    let island = find_in_library(&t, P0, &ISLAND).unwrap();
    let t = choose(&t, P0, vec![island]);
    assert!(t.find_in_graveyard(P0, &ISLAND).is_some());
    assert_eq!(top_of_library(&t, P0), Some(FOREST));

    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let minus = ability_index(&s, jace, "Return another target");
    assert!(
        activate(
            &s,
            P0,
            jace,
            minus,
            vec![Target::Object(jace)],
            Payment::default()
        )
        .is_err()
    );
    let t = resolve_top(
        &activate(
            &s,
            P0,
            jace,
            minus,
            vec![Target::Object(bear)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(t.find_in_hand(P1, &BEAR_CUB).is_some());

    let ult = ability_index(&s, jace, "You draw seven");
    let t = resolve_top(&activate(&s, P0, jace, ult, vec![], Payment::default()).unwrap());
    assert_eq!(t.player(P0).hand.len(), 7);
    assert_eq!(t.player(P0).graveyard.len(), 0);
    assert_eq!(t.player(P0).library.len(), 3);
    assert!(t.player(P1).hand.is_empty());
    assert!(t.player(P1).graveyard.is_empty());
    assert_eq!(t.player(P1).library.len(), 5);
}

/// "{T}: Draw a card, then discard a card. If there are five or more cards
/// in your graveyard, exile Jace, then return him to the battlefield
/// transformed under his owner's control."
#[test]
fn jace_vryns_prodigy_flips_with_five_cards_in_the_graveyard() {
    for (in_graveyard, flips) in [(3, false), (4, true)] {
        let s = Scenario::new()
            .battlefield(P0, &[JACE_VRYNS_PRODIGY_JACE_TELEPATH_UNBOUND])
            .graveyard(P0, &vec![FOREST; in_graveyard])
            .hand(P0, &[ISLAND])
            .library(P0, &[SWAMP])
            .build();
        let jace = s
            .find_on_battlefield(P0, &JACE_VRYNS_PRODIGY_JACE_TELEPATH_UNBOUND)
            .unwrap();
        let index = ability_index(&s, jace, "Draw a card");
        let s = resolve_top(&activate(&s, P0, jace, index, vec![], Payment::default()).unwrap());
        let island = s.find_in_hand(P0, &ISLAND).unwrap();
        let s = if s.pending.is_some() {
            choose(&s, P0, vec![island])
        } else {
            s
        };
        assert!(s.find_in_graveyard(P0, &ISLAND).is_some());
        let jace = s
            .find_on_battlefield(P0, &JACE_VRYNS_PRODIGY_JACE_TELEPATH_UNBOUND)
            .unwrap();
        assert_eq!(face_name(&s, jace) == "Jace, Telepath Unbound", flips);
    }
}

/// "+1: Up to one target creature gets -2/-0 until your next turn. −3: You
/// may cast target instant or sorcery card from your graveyard this turn.
/// If that spell would be put into your graveyard, exile it instead."
#[test]
fn jace_telepath_unbound_shrinks_and_flashes_back() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[JACE_VRYNS_PRODIGY_JACE_TELEPATH_UNBOUND])
        .battlefield(P1, &[SERRA_ANGEL])
        .graveyard(P0, &[DIVINATION])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let jace = s
        .find_on_battlefield(P0, &JACE_VRYNS_PRODIGY_JACE_TELEPATH_UNBOUND)
        .unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let plus = ability_index(&s, jace, "-2/-0");
    let t = resolve_top(
        &activate(
            &s,
            P0,
            jace,
            plus,
            vec![Target::Object(angel)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(t.power(angel), Some(2));

    let divination = s.find_in_graveyard(P0, &DIVINATION).unwrap();
    let minus = ability_index(&s, jace, "cast target instant or sorcery");
    let t = resolve_top(
        &activate(
            &s,
            P0,
            jace,
            minus,
            vec![Target::Object(divination)],
            Payment::default(),
        )
        .unwrap(),
    );
    let divination = t.find_in_graveyard(P0, &DIVINATION).unwrap();
    let t = resolve_top(&cast_from(&t, P0, divination, vec![], Payment::from_pool()).unwrap());
    assert_eq!(t.player(P0).hand.len(), 2);
    exiled(&t, &DIVINATION);
}

/// "{2}{U}, {T}, Sacrifice another creature: Reveal cards from the top of
/// your library until you reveal a nonlegendary creature card. Put that
/// card onto the battlefield and the rest on the bottom of your library in
/// a random order."
#[test]
fn jalira_turns_a_creature_into_the_next_nonlegendary_one() {
    let s = Scenario::new()
        .battlefield(P0, &[JALIRA_MASTER_POLYMORPHIST, SAVANNAH_LIONS])
        .library(
            P0,
            &[FOREST, JALIRA_MASTER_POLYMORPHIST, SERRA_ANGEL, ISLAND],
        )
        .mana(P0, ManaType::Blue, 3)
        .build();
    let jalira = s
        .find_on_battlefield(P0, &JALIRA_MASTER_POLYMORPHIST)
        .unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let index = ability_index(&s, jalira, "Reveal cards");
    let payment = Payment {
        additional: vec![AdditionalCost::Sacrifice(lions)],
        ..Payment::from_pool()
    };
    let s = resolve_top(&activate(&s, P0, jalira, index, vec![], payment).unwrap());
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
    assert_eq!(top_of_library(&s, P0), Some(ISLAND));
    assert_eq!(s.player(P0).library.len(), 3);
}

/// "This creature gets +1/+1 as long as you control a Swamp. {1}{B}: Target
/// creature gains lifelink until end of turn."
#[test]
fn jorubai_murk_lurker_grows_with_a_swamp_and_grants_lifelink() {
    let s = Scenario::new()
        .battlefield(P0, &[JORUBAI_MURK_LURKER])
        .build();
    let lurker = s.find_on_battlefield(P0, &JORUBAI_MURK_LURKER).unwrap();
    assert_eq!((s.power(lurker), s.toughness(lurker)), (Some(1), Some(3)));
    let s = Scenario::new()
        .battlefield(P0, &[JORUBAI_MURK_LURKER, SWAMP])
        .mana(P0, ManaType::Black, 2)
        .build();
    let lurker = s.find_on_battlefield(P0, &JORUBAI_MURK_LURKER).unwrap();
    assert_eq!((s.power(lurker), s.toughness(lurker)), (Some(2), Some(4)));
    let index = ability_index(&s, lurker, "lifelink");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            lurker,
            index,
            vec![Target::Object(lurker)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.has_keyword(lurker, Keyword::Lifelink));
}

/// "Flying. Whenever this creature or another creature you control enters,
/// tap target creature an opponent controls."
#[test]
fn kapsho_kitefins_taps_when_a_creature_of_yours_enters() {
    let s = Scenario::new()
        .battlefield(P0, &[KAPSHO_KITEFINS])
        .hand(P0, &[BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Green, 2)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let kitefins = s.find_on_battlefield(P0, &KAPSHO_KITEFINS).unwrap();
    assert!(s.has_keyword(kitefins, Keyword::Flying));
    let s = resolve_top(&cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()));
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Object(angel)])
    } else {
        s
    };
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert!(s.object(angel).unwrap().tapped);
}

/// "Prowess. Whenever this creature deals combat damage to a player, you
/// may draw a card. If you do, discard a card."
#[test]
fn jeskai_elder_loots_on_combat_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[JESKAI_ELDER])
        .hand(P0, &[FOREST])
        .library(P0, &[ISLAND])
        .build();
    let elder = s.find_on_battlefield(P0, &JESKAI_ELDER).unwrap();
    let s = hit_until_choice(&s, elder);
    assert_eq!(s.player(P1).life, 19);
    let declined = option(&s, P0, 0);
    assert_eq!(declined.player(P0).hand.len(), 1);
    let s = option(&s, P0, 1);
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
}

/// "Prowess." (Jeskai Elder and Jhessian Thief.)
#[test]
fn jeskai_elder_and_jhessian_thief_have_prowess() {
    for card in [JESKAI_ELDER, JHESSIAN_THIEF] {
        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(&card))
            .hand(P0, &[JUMP])
            .mana(P0, ManaType::Blue, 1)
            .build();
        let creature = s.find_on_battlefield(P0, &card).unwrap();
        let before = s.power(creature).unwrap();
        let s = cast(
            &s,
            P0,
            &JUMP,
            vec![Target::Object(creature)],
            Payment::from_pool(),
        );
        let s = resolve_top(&resolve_top(&s));
        assert_eq!(s.power(creature), Some(before + 1));
    }
}

/// "{2}{U}: Target creature gains flying until end of turn."
#[test]
fn keen_glidemaster_gives_flying() {
    let s = Scenario::new()
        .battlefield(P0, &[KEEN_GLIDEMASTER, BEAR_CUB])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let glidemaster = s.find_on_battlefield(P0, &KEEN_GLIDEMASTER).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let index = ability_index(&s, glidemaster, "gains flying");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            glidemaster,
            index,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.has_keyword(bear, Keyword::Flying));
}

/// "Instant and sorcery spells you cast cost {1} less to cast. Whenever you
/// cast an instant or sorcery spell, scry 1."
#[test]
fn jaces_sanctum_discounts_and_scries() {
    let s = Scenario::new()
        .battlefield(P0, &[JACES_SANCTUM])
        .hand(P0, &[DIVINATION])
        .library(P0, &[FOREST, ISLAND, SWAMP])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = cast(&s, P0, &DIVINATION, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 2, "Divination and the scry trigger");
    let s = resolve_top(&s);
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert_eq!(bottom_of_library(&s, P0), Some(FOREST));
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    assert!(s.find_in_hand(P0, &SWAMP).is_some());
}

/// "Whenever this creature deals combat damage to a player, draw a card."
#[test]
fn jhessian_thief_draws_on_combat_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[JHESSIAN_THIEF])
        .library(P0, &[ISLAND])
        .build();
    let thief = s.find_on_battlefield(P0, &JHESSIAN_THIEF).unwrap();
    let s = hit_unblocked(&s, thief);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 19);
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
}

// ----- Library Larcenist – Mercurial Pretender ----------------------------------

/// "Whenever this creature attacks, draw a card."
#[test]
fn library_larcenist_draws_when_it_attacks() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[LIBRARY_LARCENIST])
        .library(P0, &[ISLAND])
        .build();
    let larcenist = s.find_on_battlefield(P0, &LIBRARY_LARCENIST).unwrap();
    let s = attack(&s, P0, &[larcenist], P1);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
}

/// "Whenever a Forest an opponent controls becomes tapped, you gain 1
/// life."
#[test]
fn lifetap_gains_life_when_an_opposing_forest_taps() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[LIFETAP])
        .battlefield(P1, &[FOREST, ISLAND])
        .build();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let island = s.find_on_battlefield(P1, &ISLAND).unwrap();
    let t = activate(&s, P1, island, 0, vec![], Payment::default()).unwrap();
    assert!(t.stack.is_empty(), "not a Forest");
    let s = activate(&s, P1, forest, 0, vec![], Payment::default()).unwrap();
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 21);
}

/// "Counter target spell unless its controller pays {1}. If you control a
/// creature with flying, counter that spell unless its controller pays {4}
/// instead."
#[test]
fn lofty_denial_asks_for_four_with_a_flyer() {
    // (a flyer, P1's mana left after the Bolt, whether that pays)
    for (flyer, left, pays) in [(false, 1, true), (true, 3, false), (true, 4, true)] {
        let mut scenario = Scenario::new()
            .hand(P0, &[LOFTY_DENIAL])
            .hand(P1, &[LIGHTNING_BOLT])
            .mana(P0, ManaType::Blue, 2)
            .mana(P1, ManaType::Red, 1 + left)
            .active_player(P1);
        if flyer {
            scenario = scenario.battlefield(P0, &[MAHAMOTI_DJINN]);
        }
        let s = scenario.build();
        let s = cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Player(P0)],
            Payment::from_pool(),
        );
        let bolt = spell_at(&s, 0);
        let s = act(&s, GameAction::pass(P1));
        let s = resolve_top(&cast(
            &s,
            P0,
            &LOFTY_DENIAL,
            vec![Target::Object(bolt)],
            Payment::from_pool(),
        ));
        let countered = pay(&s, P1, None);
        assert!(countered.find_in_graveyard(P1, &LIGHTNING_BOLT).is_some());
        let paid = apply(
            &s,
            GameAction::PayCost {
                player: P1,
                payment: Some(Payment::from_pool()),
            },
            &ApplyFlags::NONE,
        );
        assert_eq!(paid.is_ok(), pays, "flyer {flyer}, {left} mana");
        if let Ok(paid) = paid {
            assert_eq!(resolve_top(&paid).player(P0).life, 17);
        }
    }
}

/// "Other Merfolk get +1/+1 and have islandwalk."
#[test]
fn lord_of_atlantis_pumps_every_other_merfolk() {
    let s = Scenario::new()
        .battlefield(P0, &[LORD_OF_ATLANTIS, MARITIME_GUARD, BEAR_CUB])
        .battlefield(P1, &[MARITIME_GUARD])
        .build();
    let lord = s.find_on_battlefield(P0, &LORD_OF_ATLANTIS).unwrap();
    let mine = s.find_on_battlefield(P0, &MARITIME_GUARD).unwrap();
    let theirs = s.find_on_battlefield(P1, &MARITIME_GUARD).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    for guard in [mine, theirs] {
        assert_eq!((s.power(guard), s.toughness(guard)), (Some(2), Some(4)));
        assert!(s.has_keyword(guard, Keyword::Islandwalk));
    }
    assert_eq!(s.power(lord), Some(2));
    assert!(!s.has_keyword(lord, Keyword::Islandwalk));
    assert_eq!(s.power(bear), Some(2));
}

/// "Other Merfolk creatures you control get +1/+1 and have islandwalk."
#[test]
fn master_of_the_pearl_trident_pumps_your_other_merfolk() {
    let s = Scenario::new()
        .battlefield(P0, &[MASTER_OF_THE_PEARL_TRIDENT, MARITIME_GUARD])
        .battlefield(P1, &[MARITIME_GUARD])
        .build();
    let master = s
        .find_on_battlefield(P0, &MASTER_OF_THE_PEARL_TRIDENT)
        .unwrap();
    let mine = s.find_on_battlefield(P0, &MARITIME_GUARD).unwrap();
    let theirs = s.find_on_battlefield(P1, &MARITIME_GUARD).unwrap();
    assert_eq!((s.power(mine), s.toughness(mine)), (Some(2), Some(4)));
    assert!(s.has_keyword(mine, Keyword::Islandwalk));
    assert_eq!(s.power(theirs), Some(1));
    assert!(!s.has_keyword(theirs, Keyword::Islandwalk));
    assert_eq!(s.power(master), Some(2));
}

/// "Illusion creatures you control get +1/+1 and have hexproof."
#[test]
fn lord_of_the_unreal_pumps_and_protects_your_illusions() {
    let s = Scenario::new()
        .battlefield(P0, &[LORD_OF_THE_UNREAL, JACES_PHANTASM])
        .battlefield(P1, &[JACES_PHANTASM])
        .build();
    let mine = s.find_on_battlefield(P0, &JACES_PHANTASM).unwrap();
    let theirs = s.find_on_battlefield(P1, &JACES_PHANTASM).unwrap();
    assert_eq!((s.power(mine), s.toughness(mine)), (Some(2), Some(2)));
    assert!(s.has_keyword(mine, Keyword::Hexproof));
    assert_eq!(s.power(theirs), Some(1));
    assert!(!s.has_keyword(theirs, Keyword::Hexproof));
}

#[test]
fn lumengrid_warden_and_maritime_guard_are_vanilla_one_threes() {
    for card in [LUMENGRID_WARDEN, MARITIME_GUARD] {
        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(&card))
            .build();
        let id = s.find_on_battlefield(P0, &card).unwrap();
        assert_eq!((s.power(id), s.toughness(id)), (Some(1), Some(3)));
    }
}

/// "Flying."
#[test]
fn mahamoti_djinn_is_a_flying_five_six() {
    let s = Scenario::new().battlefield(P0, &[MAHAMOTI_DJINN]).build();
    let djinn = s.find_on_battlefield(P0, &MAHAMOTI_DJINN).unwrap();
    assert!(s.has_keyword(djinn, Keyword::Flying));
    assert_eq!((s.power(djinn), s.toughness(djinn)), (Some(5), Some(6)));
}

/// "{1}{U}, {T}: Untap target artifact an opponent controls and gain
/// control of it until end of turn. It gains haste until end of turn. When
/// you lose control of the artifact, tap it."
#[test]
fn magus_of_the_unseen_borrows_an_artifact_and_returns_it_tapped() {
    let s = Scenario::new()
        .battlefield(P0, &[MAGUS_OF_THE_UNSEEN])
        .battlefield_tapped(P1, &[BRASS_MAN])
        .mana(P0, ManaType::Blue, 2)
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let magus = s.find_on_battlefield(P0, &MAGUS_OF_THE_UNSEEN).unwrap();
    let brass = s.find_on_battlefield(P1, &BRASS_MAN).unwrap();
    let index = ability_index(&s, magus, "Untap target artifact");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            magus,
            index,
            vec![Target::Object(brass)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let o = s.object(brass).unwrap();
    assert_eq!(o.controller, P0);
    assert!(!o.tapped);
    assert!(s.has_keyword(brass, Keyword::Haste));
    // Brass Man doesn't untap in P1's untap step, so the tap shows.
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Upkeep);
    let o = s.object(brass).unwrap();
    assert_eq!(o.controller, P1);
    assert!(o.tapped);
}

/// "Whenever a player casts a spell, that player returns a land they
/// control to its owner's hand."
#[test]
fn mana_breach_bounces_a_land_of_the_caster() {
    let s = Scenario::new()
        .battlefield(P0, &[MANA_BREACH, FOREST, ISLAND])
        .battlefield(P1, &[SWAMP])
        .hand(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    let Some(Decision::EffectChoice {
        player,
        choice: EffectChoice::ChooseObjects { candidates, .. },
        ..
    }) = &s.pending
    else {
        panic!("expected the land choice, got {:?}", s.pending);
    };
    assert_eq!(*player, P0);
    assert_eq!(candidates.len(), 2, "only the caster's lands");
    let island = s.find_on_battlefield(P0, &ISLAND).unwrap();
    let s = choose(&s, P0, vec![island]);
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    assert!(s.find_on_battlefield(P1, &SWAMP).is_some());
}

/// "Counter target spell unless its controller pays {3}."
#[test]
fn mana_leak_counters_unless_three_is_paid() {
    let s = bolt_answered_by(&MANA_LEAK, 2, 4);
    let countered = pay(&s, P1, None);
    assert!(countered.stack.is_empty());
    assert!(countered.find_in_graveyard(P1, &LIGHTNING_BOLT).is_some());
    let s = resolve_top(&pay(&s, P1, Some(Payment::from_pool())));
    assert_eq!(s.player(P0).life, 17);
}

/// "Each noncreature artifact is an artifact creature with power and
/// toughness each equal to its mana value."
#[test]
fn march_of_the_machines_animates_noncreature_artifacts() {
    let s = Scenario::new()
        .battlefield(P0, &[MARCH_OF_THE_MACHINES, VEDALKEN_ORRERY, BRASS_MAN])
        .build();
    let orrery = s.find_on_battlefield(P0, &VEDALKEN_ORRERY).unwrap();
    let brass = s.find_on_battlefield(P0, &BRASS_MAN).unwrap();
    assert!(s.is_creature(orrery));
    assert_eq!((s.power(orrery), s.toughness(orrery)), (Some(4), Some(4)));
    assert_eq!((s.power(brass), s.toughness(brass)), (Some(1), Some(3)));
}

/// "Exile all creatures you control, then reveal cards from the top of your
/// library until you reveal that many creature cards. Put all creature
/// cards revealed this way onto the battlefield, then shuffle the rest of
/// the revealed cards into your library."
#[test]
fn mass_polymorph_swaps_your_creatures_for_the_next_ones() {
    let s = Scenario::new()
        .hand(P0, &[MASS_POLYMORPH])
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS])
        .battlefield(P1, &[BEAR_CUB])
        .library(
            P0,
            &[FOREST, SERRA_ANGEL, ISLAND, AIR_ELEMENTAL, MAHAMOTI_DJINN],
        )
        .mana(P0, ManaType::Blue, 6)
        .build();
    let s = resolve_top(&cast(&s, P0, &MASS_POLYMORPH, vec![], Payment::from_pool()));
    exiled(&s, &BEAR_CUB);
    exiled(&s, &SAVANNAH_LIONS);
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
    assert!(s.find_on_battlefield(P0, &AIR_ELEMENTAL).is_some());
    assert_eq!(s.player(P0).library.len(), 3);
    assert!(find_in_library(&s, P0, &MAHAMOTI_DJINN).is_some());
}

/// "When this creature enters, gain control of target artifact for as long
/// as you control this creature."
#[test]
fn master_thief_holds_an_artifact_while_you_control_it() {
    let s = Scenario::new()
        .hand(P0, &[MASTER_THIEF, BOOMERANG])
        .battlefield(P1, &[VEDALKEN_ORRERY])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let orrery = s.find_on_battlefield(P1, &VEDALKEN_ORRERY).unwrap();
    let s = resolve_top(&cast(&s, P0, &MASTER_THIEF, vec![], Payment::from_pool()));
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Object(orrery)])
    } else {
        s
    };
    let s = resolve_top(&s);
    assert_eq!(s.object(orrery).unwrap().controller, P0);
    let thief = s.find_on_battlefield(P0, &MASTER_THIEF).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BOOMERANG,
        vec![Target::Object(thief)],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(orrery).unwrap().controller, P1);
}

/// "Choose one — • Create two 3/3 colorless Golem artifact creature tokens.
/// • Choose target artifact you control. Each other artifact you control
/// becomes a copy of that artifact until end of turn."
#[test]
fn masterful_replication_makes_golems_or_copies_an_artifact() {
    let s = Scenario::new()
        .hand(P0, &[MASTERFUL_REPLICATION])
        .battlefield(P0, &[VEDALKEN_ORRERY, BRASS_MAN])
        .battlefield(P1, &[BRASS_MAN])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let golems = resolve_top(&cast_mode(
        &s,
        P0,
        &MASTERFUL_REPLICATION,
        vec![],
        Payment::from_pool(),
        Some(0),
    ));
    let tokens: Vec<_> = golems
        .permanents()
        .filter(|o| o.card.name == "Golem Token" && o.controller == P0)
        .map(|o| o.id)
        .collect();
    assert_eq!(tokens.len(), 2);
    assert_eq!(golems.power(tokens[0]), Some(3));

    let orrery = s.find_on_battlefield(P0, &VEDALKEN_ORRERY).unwrap();
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &MASTERFUL_REPLICATION,
        vec![Target::Object(orrery)],
        Payment::from_pool(),
        Some(1),
    ));
    assert_eq!(s.find_all_on_battlefield(P0, &VEDALKEN_ORRERY).len(), 2);
    assert!(s.find_on_battlefield(P1, &BRASS_MAN).is_some());
}

/// "Flying. {T}: This creature deals 1 damage to any target."
#[test]
fn mawcor_pings() {
    let s = Scenario::new().battlefield(P0, &[MAWCOR]).build();
    let mawcor = s.find_on_battlefield(P0, &MAWCOR).unwrap();
    assert!(s.has_keyword(mawcor, Keyword::Flying));
    let index = ability_index(&s, mawcor, "1 damage");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            mawcor,
            index,
            vec![Target::Player(P1)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 19);
}

/// "When this creature enters, draw a card."
#[test]
fn merchant_of_secrets_draws_on_entering() {
    let s = Scenario::new()
        .hand(P0, &[MERCHANT_OF_SECRETS])
        .library(P0, &[ISLAND])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MERCHANT_OF_SECRETS,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
}

/// "Search your library for a blue instant card, reveal that card, put it
/// into your hand, then shuffle."
#[test]
fn merchant_scroll_tutors_a_blue_instant() {
    let s = Scenario::new()
        .hand(P0, &[MERCHANT_SCROLL])
        .library(P0, &[LIGHTNING_BOLT, DIVINATION, JUMP, ISLAND])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MERCHANT_SCROLL,
        vec![],
        Payment::from_pool(),
    ));
    for wrong in [LIGHTNING_BOLT, DIVINATION] {
        let card = find_in_library(&s, P0, &wrong).unwrap();
        assert!(
            apply(
                &s,
                GameAction::ChooseObjects {
                    player: P0,
                    objects: vec![card]
                },
                &ApplyFlags::NONE
            )
            .is_err()
        );
    }
    let jump = find_in_library(&s, P0, &JUMP).unwrap();
    let s = choose(&s, P0, vec![jump]);
    assert!(s.find_in_hand(P0, &JUMP).is_some());
}

/// "You may have this creature enter as a copy of a creature you control,
/// except it has "{2}{U}{U}: Return this creature to its owner's hand.""
#[test]
fn mercurial_pretender_copies_your_creature_and_can_return_to_hand() {
    let s = Scenario::new()
        .hand(P0, &[MERCURIAL_PRETENDER])
        .battlefield(P0, &[SERRA_ANGEL])
        .battlefield(P1, &[AIR_ELEMENTAL])
        .mana(P0, ManaType::Blue, 9)
        .build();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let air = s.find_on_battlefield(P1, &AIR_ELEMENTAL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MERCURIAL_PRETENDER,
        vec![],
        Payment::from_pool(),
    ));
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![air]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "only a creature you control"
    );
    let s = choose(&s, P0, vec![angel]);
    let copies = s.find_all_on_battlefield(P0, &SERRA_ANGEL);
    assert_eq!(copies.len(), 2);
    let copy = *copies.iter().find(|id| **id != angel).unwrap();
    assert_eq!((s.power(copy), s.toughness(copy)), (Some(4), Some(4)));
    let index = ability_index(&s, copy, "Return this creature");
    let s = resolve_top(&activate(&s, P0, copy, index, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_hand(P0, &MERCURIAL_PRETENDER).is_some());
}

// ----- Merfolk Looter – Nephalia Seakite ------------------------------------------

/// "{T}: Draw a card, then discard a card."
#[test]
fn merfolk_looter_draws_then_discards() {
    let s = Scenario::new()
        .battlefield(P0, &[MERFOLK_LOOTER])
        .hand(P0, &[OPT])
        .library(P0, &[ISLAND])
        .build();
    let looter = s.find_on_battlefield(P0, &MERFOLK_LOOTER).unwrap();
    let index = ability_index(&s, looter, "Draw a card, then discard");
    let s = resolve_top(&activate(&s, P0, looter, index, vec![], Payment::default()).unwrap());
    let opt = s.find_in_hand(P0, &OPT).unwrap();
    let s = choose(&s, P0, vec![opt]);
    assert!(s.find_in_graveyard(P0, &OPT).is_some());
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    assert!(s.object(looter).unwrap().tapped);
}

/// "{U}, {T}: Target player mills two cards."
#[test]
fn merfolk_mesmerist_mills_two() {
    let s = Scenario::new()
        .battlefield(P0, &[MERFOLK_MESMERIST])
        .library(P1, &[ISLAND; 5])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let mesmerist = s.find_on_battlefield(P0, &MERFOLK_MESMERIST).unwrap();
    let index = ability_index(&s, mesmerist, "mills two");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            mesmerist,
            index,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).graveyard.len(), 2);
    assert_eq!(s.player(P1).library.len(), 3);
}

/// Merfolk of the Pearl Trident: vanilla 1/1. Moat Piranhas: "Defender".
/// Mist-Cloaked Herald: "This creature can't be blocked."
#[test]
fn merfolk_of_the_pearl_trident_moat_piranhas_and_mist_cloaked_herald() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                MERFOLK_OF_THE_PEARL_TRIDENT,
                MOAT_PIRANHAS,
                MIST_CLOAKED_HERALD,
            ],
        )
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let merfolk = s
        .find_on_battlefield(P0, &MERFOLK_OF_THE_PEARL_TRIDENT)
        .unwrap();
    let piranhas = s.find_on_battlefield(P0, &MOAT_PIRANHAS).unwrap();
    let herald = s.find_on_battlefield(P0, &MIST_CLOAKED_HERALD).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert_eq!((s.power(merfolk), s.toughness(merfolk)), (Some(1), Some(1)));
    assert_eq!(
        (s.power(piranhas), s.toughness(piranhas)),
        (Some(3), Some(3))
    );
    let at_attack = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    assert!(declare_attack(&at_attack, &[piranhas]).is_err(), "defender");
    let s = to_blocks(&s, &[merfolk, herald]);
    assert!(!try_block(&s, bear, herald), "the Herald can't be blocked");
    assert!(try_block(&s, bear, merfolk));
}

/// "Other Merfolk creatures you control get +1/+1. {T}: Target Merfolk
/// creature can't be blocked this turn."
#[test]
fn merfolk_sovereign_pumps_your_other_merfolk_and_makes_one_unblockable() {
    let s = Scenario::new()
        .battlefield(P0, &[MERFOLK_SOVEREIGN, MERFOLK_OF_THE_PEARL_TRIDENT])
        .battlefield(P1, &[MERFOLK_OF_THE_PEARL_TRIDENT, BEAR_CUB])
        .build();
    let sovereign = s.find_on_battlefield(P0, &MERFOLK_SOVEREIGN).unwrap();
    let mine = s
        .find_on_battlefield(P0, &MERFOLK_OF_THE_PEARL_TRIDENT)
        .unwrap();
    let theirs = s
        .find_on_battlefield(P1, &MERFOLK_OF_THE_PEARL_TRIDENT)
        .unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert_eq!((s.power(mine), s.toughness(mine)), (Some(2), Some(2)));
    assert_eq!(s.power(theirs), Some(1), "only yours");
    assert_eq!(s.power(sovereign), Some(2), "only other Merfolk");
    let index = ability_index(&s, sovereign, "can't be blocked");
    assert!(
        activate(
            &s,
            P0,
            sovereign,
            index,
            vec![Target::Object(bear)],
            Payment::default()
        )
        .is_err(),
        "a Merfolk only"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            sovereign,
            index,
            vec![Target::Object(mine)],
            Payment::default(),
        )
        .unwrap(),
    );
    let s = to_blocks(&s, &[mine]);
    assert!(!try_block(&s, bear, mine));
}

/// "Islandwalk. Whenever this creature deals combat damage to a player, that
/// player reveals a card at random from their hand."
#[test]
fn merfolk_spy_reveals_a_random_card_from_the_damaged_players_hand() {
    let s = Scenario::new()
        .battlefield(P0, &[MERFOLK_SPY])
        .hand(P1, &[SERRA_ANGEL])
        .build();
    let spy = s.find_on_battlefield(P0, &MERFOLK_SPY).unwrap();
    assert!(s.has_keyword(spy, Keyword::Islandwalk));
    let s = resolve_top(&hit_unblocked(&s, spy));
    assert_eq!(s.player(P1).life, 19);
    assert!(
        s.log
            .iter()
            .map(|l| l.render())
            .any(|l| l == "Serra Angel is revealed")
    );
    assert!(s.find_in_hand(P1, &SERRA_ANGEL).is_some(), "it stays");
}

/// "Flying. When this creature dies, draw a card."
#[test]
fn messenger_drake_draws_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[MESSENGER_DRAKE])
        .hand(P0, &[LIGHTNING_BOLT])
        .library(P0, &[ISLAND])
        .mana(P0, ManaType::Red, 1)
        .build();
    let drake = s.find_on_battlefield(P0, &MESSENGER_DRAKE).unwrap();
    assert!(s.has_keyword(drake, Keyword::Flying));
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(drake)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &MESSENGER_DRAKE).is_some());
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
}

/// "Flying. {U}: This creature gets +1/-1 until end of turn."
#[test]
fn metropolis_sprite_trades_toughness_for_power() {
    let s = Scenario::new()
        .battlefield(P0, &[METROPOLIS_SPRITE])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let sprite = s.find_on_battlefield(P0, &METROPOLIS_SPRITE).unwrap();
    assert!(s.has_keyword(sprite, Keyword::Flying));
    let index = ability_index(&s, sprite, "+1/-1");
    let s = resolve_top(&activate(&s, P0, sprite, index, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(sprite), s.toughness(sprite)), (Some(2), Some(1)));
}

/// "Whenever you attack with two or more creatures, draw a card."
#[test]
fn military_intelligence_draws_when_attacking_with_two() {
    let setup = || {
        Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[MILITARY_INTELLIGENCE, BEAR_CUB, SERRA_ANGEL])
            .library(P0, &[ISLAND])
            .build()
    };
    let s = setup();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let one = attack(&s, P0, &[bear], P1);
    assert!(one.stack.is_empty(), "one attacker isn't enough");
    let s = resolve_top(&attack(&s, P0, &[bear, angel], P1));
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
}

/// "Each player may discard up to three cards. Mind Bomb deals damage to
/// each player equal to 3 minus the number of cards they discarded this
/// way."
#[test]
fn mind_bomb_hurts_each_player_by_what_they_kept() {
    let s = Scenario::new()
        .hand(P0, &[MIND_BOMB, ISLAND, OPT])
        .hand(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let s = resolve_top(&cast(&s, P0, &MIND_BOMB, vec![], Payment::from_pool()));
    let island = s.find_in_hand(P0, &ISLAND).unwrap();
    let opt = s.find_in_hand(P0, &OPT).unwrap();
    let s = choose(&s, P0, vec![island, opt]);
    let s = choose(&s, P1, vec![]);
    assert!(s.pending.is_none(), "{:?}", s.pending);
    assert_eq!(s.player(P0).life, 19, "discarded two");
    assert_eq!(s.player(P1).life, 17, "discarded none");
    assert!(s.find_in_hand(P1, &SERRA_ANGEL).is_some());
    assert_eq!(s.player(P0).graveyard.len(), 3);
}

/// "Enchant creature. You control enchanted creature."
#[test]
fn mind_control_steals_a_creature() {
    let s = Scenario::new()
        .hand(P0, &[MIND_CONTROL])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MIND_CONTROL,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
}

/// "Target opponent mills seven cards."
#[test]
fn mind_sculpt_mills_seven() {
    let s = Scenario::new()
        .hand(P0, &[MIND_SCULPT])
        .library(P1, &[ISLAND; 10])
        .mana(P0, ManaType::Blue, 2)
        .build();
    assert!(
        try_cast(
            &s,
            P0,
            &MIND_SCULPT,
            vec![Target::Player(P0)],
            Payment::from_pool()
        )
        .is_err(),
        "an opponent only"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &MIND_SCULPT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).graveyard.len(), 7);
    assert_eq!(s.player(P1).library.len(), 3);
}

/// "Draw X cards."
#[test]
fn mind_spring_draws_x() {
    let s = Scenario::new()
        .hand(P0, &[MIND_SPRING])
        .library(P0, &[ISLAND; 5])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &MIND_SPRING,
        vec![],
        3,
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), 3);
}

/// "At the beginning of your upkeep, put a lore counter on this enchantment,
/// then draw a card for each lore counter on this enchantment."
#[test]
fn mind_unbound_draws_one_more_each_upkeep() {
    let s = Scenario::new()
        .battlefield(P0, &[MIND_UNBOUND])
        .counters(P0, &MIND_UNBOUND, CounterKind::Named("lore".into()), 1)
        .library(P0, &[ISLAND; 5])
        .unknown_library(P1, 5)
        .active_player(P1)
        .step(Step::End)
        .build();
    let s = advance_until(&s, |s| !s.stack.is_empty());
    assert_eq!(s.turn.active_player, P0);
    let s = resolve_top(&s);
    let unbound = s.find_on_battlefield(P0, &MIND_UNBOUND).unwrap();
    assert_eq!(
        s.object(unbound)
            .unwrap()
            .counters
            .get(&CounterKind::Named("lore".into()))
            .copied(),
        Some(2)
    );
    assert_eq!(s.player(P0).hand.len(), 2);
}

/// "You may have this creature enter as a copy of a creature you control."
#[test]
fn mirror_image_copies_only_your_creature() {
    let s = Scenario::new()
        .hand(P0, &[MIRROR_IMAGE])
        .battlefield(P0, &[SERRA_ANGEL])
        .battlefield(P1, &[AIR_ELEMENTAL])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let air = s.find_on_battlefield(P1, &AIR_ELEMENTAL).unwrap();
    let s = resolve_top(&cast(&s, P0, &MIRROR_IMAGE, vec![], Payment::from_pool()));
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![air]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "only a creature you control"
    );
    let s = choose(&s, P0, vec![angel]);
    assert_eq!(s.find_all_on_battlefield(P0, &SERRA_ANGEL).len(), 2);
}

/// "Counter target instant or sorcery spell unless its controller pays {3}."
#[test]
fn miscast_counters_an_instant_unless_three_is_paid() {
    let s = bolt_answered_by(&MISCAST, 1, 4);
    let countered = pay(&s, P1, None);
    assert!(countered.stack.is_empty());
    assert!(countered.find_in_graveyard(P1, &LIGHTNING_BOLT).is_some());
    let s = resolve_top(&pay(&s, P1, Some(Payment::from_pool())));
    assert_eq!(s.player(P0).life, 17);

    let s = Scenario::new()
        .hand(P0, &[MISCAST])
        .hand(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Blue, 1)
        .mana(P1, ManaType::Green, 2)
        .active_player(P1)
        .build();
    let s = cast(&s, P1, &BEAR_CUB, vec![], Payment::from_pool());
    let bear = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P1));
    assert!(
        try_cast(
            &s,
            P0,
            &MISCAST,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err(),
        "not a creature spell"
    );
}

/// "Flying. Prowess."
#[test]
fn mistral_singer_flies_with_prowess() {
    let s = Scenario::new()
        .battlefield(P0, &[MISTRAL_SINGER])
        .hand(P0, &[OPT])
        .library(P0, &[ISLAND; 2])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let singer = s.find_on_battlefield(P0, &MISTRAL_SINGER).unwrap();
    assert!(s.has_keyword(singer, Keyword::Flying));
    let s = resolve_top(&cast(&s, P0, &OPT, vec![], Payment::from_pool()));
    assert_eq!((s.power(singer), s.toughness(singer)), (Some(3), Some(3)));
}

/// "+1: Until your next turn, up to one target creature gets -5/-0. −3:
/// Return up to two target creatures to their owners' hands. −7: Creatures
/// you control with flying get +5/+5 until end of turn."
#[test]
fn mu_yanling_celestial_wind_shrinks_bounces_and_pumps_flyers() {
    let s = Scenario::new()
        .battlefield(P0, &[MU_YANLING_CELESTIAL_WIND, SERRA_ANGEL, BEAR_CUB])
        .battlefield(P1, &[AIR_ELEMENTAL, BEAR_CUB])
        .counters(P0, &MU_YANLING_CELESTIAL_WIND, CounterKind::Loyalty, 2)
        .build();
    let mu = s
        .find_on_battlefield(P0, &MU_YANLING_CELESTIAL_WIND)
        .unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let my_bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let air = s.find_on_battlefield(P1, &AIR_ELEMENTAL).unwrap();
    let their_bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();

    let plus = ability_index(&s, mu, "-5/-0");
    let t = resolve_top(
        &activate(
            &s,
            P0,
            mu,
            plus,
            vec![Target::Object(air)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!((t.power(air), t.toughness(air)), (Some(-1), Some(4)));

    let minus = ability_index(&s, mu, "Return up to two");
    let t = resolve_top(
        &activate(
            &s,
            P0,
            mu,
            minus,
            vec![Target::Object(air), Target::Object(their_bear)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(t.find_in_hand(P1, &AIR_ELEMENTAL).is_some());
    assert!(t.find_in_hand(P1, &BEAR_CUB).is_some());

    let ult = ability_index(&s, mu, "+5/+5");
    let t = resolve_top(&activate(&s, P0, mu, ult, vec![], Payment::default()).unwrap());
    assert_eq!((t.power(angel), t.toughness(angel)), (Some(9), Some(9)));
    assert_eq!(t.power(my_bear), Some(2), "no flying");
    assert_eq!(t.power(air), Some(4), "not yours");
}

/// "+2: Until your next turn, up to one target creature gets -2/-0 and loses
/// flying. −3: Create a 4/4 blue Elemental Bird creature token with flying.
/// −8: You get an emblem with "Islands you control have '{T}: Draw a
/// card.'""
#[test]
fn mu_yanling_sky_dancer_grounds_makes_a_bird_and_turns_islands_into_draws() {
    let s = Scenario::new()
        .battlefield(P0, &[MU_YANLING_SKY_DANCER, ISLAND])
        .battlefield(P1, &[AIR_ELEMENTAL])
        .counters(P0, &MU_YANLING_SKY_DANCER, CounterKind::Loyalty, 6)
        .library(P0, &[ISLAND; 3])
        .build();
    let mu = s.find_on_battlefield(P0, &MU_YANLING_SKY_DANCER).unwrap();
    let air = s.find_on_battlefield(P1, &AIR_ELEMENTAL).unwrap();

    let plus = ability_index(&s, mu, "loses flying");
    let t = resolve_top(
        &activate(
            &s,
            P0,
            mu,
            plus,
            vec![Target::Object(air)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!((t.power(air), t.toughness(air)), (Some(2), Some(4)));
    assert!(!t.has_keyword(air, Keyword::Flying));

    let minus = ability_index(&s, mu, "Elemental Bird");
    let t = resolve_top(&activate(&s, P0, mu, minus, vec![], Payment::default()).unwrap());
    let bird = t
        .battlefield
        .iter()
        .copied()
        .find(|id| t.object(*id).unwrap().card.name == "Elemental Bird Token")
        .expect("a bird token");
    assert!(t.has_keyword(bird, Keyword::Flying));
    assert_eq!((t.power(bird), t.toughness(bird)), (Some(4), Some(4)));

    let ult = ability_index(&s, mu, "emblem");
    let t = resolve_top(&activate(&s, P0, mu, ult, vec![], Payment::default()).unwrap());
    let island = t.find_on_battlefield(P0, &ISLAND).unwrap();
    let draw = ability_index(&t, island, "Draw a card");
    let t = resolve_top(&activate(&t, P0, island, draw, vec![], Payment::default()).unwrap());
    assert_eq!(t.player(P0).hand.len(), 1);
}

/// "Whenever you draw your second card each turn, this creature gains flying
/// until end of turn."
#[test]
fn mystic_skyfish_flies_after_the_second_draw() {
    let s = Scenario::new()
        .battlefield(P0, &[MYSTIC_SKYFISH])
        .hand(P0, &[ANCESTRAL_RECALL])
        .library(P0, &[ISLAND; 3])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let fish = s.find_on_battlefield(P0, &MYSTIC_SKYFISH).unwrap();
    assert!(!s.has_keyword(fish, Keyword::Flying));
    let s = resolve_top(&cast(
        &s,
        P0,
        &ANCESTRAL_RECALL,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 1, "only the second draw");
    let s = resolve_top(&s);
    assert!(s.has_keyword(fish, Keyword::Flying));
}

/// "Search your library for an instant or sorcery card, reveal it, then
/// shuffle and put that card on top."
#[test]
fn mystical_tutor_puts_an_instant_on_top() {
    let s = Scenario::new()
        .hand(P0, &[MYSTICAL_TUTOR])
        .library(P0, &[ISLAND, SERRA_ANGEL, OPT, ISLAND])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let s = resolve_top(&cast(&s, P0, &MYSTICAL_TUTOR, vec![], Payment::from_pool()));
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
        .is_err(),
        "an instant or sorcery only"
    );
    let opt = find_in_library(&s, P0, &OPT).unwrap();
    let s = choose(&s, P0, vec![opt]);
    assert_eq!(top_of_library(&s, P0), Some(OPT));
    assert_eq!(s.player(P0).library.len(), 4);
}

/// "Flash. Flying."
#[test]
fn nephalia_seakite_has_flash_and_flying() {
    let s = Scenario::new()
        .hand(P0, &[NEPHALIA_SEAKITE])
        .mana(P0, ManaType::Blue, 4)
        .active_player(P1)
        .build();
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&cast(
        &s,
        P0,
        &NEPHALIA_SEAKITE,
        vec![],
        Payment::from_pool(),
    ));
    let kite = s.find_on_battlefield(P0, &NEPHALIA_SEAKITE).unwrap();
    assert!(s.has_keyword(kite, Keyword::Flying));
    assert_eq!((s.power(kite), s.toughness(kite)), (Some(2), Some(3)));
}

// ----- Nexus of Fate – Polymorphist's Jest ----------------------------------------

/// "Take an extra turn after this one. If Nexus of Fate would be put into a
/// graveyard from anywhere, reveal Nexus of Fate and shuffle it into its
/// owner's library instead."
#[test]
fn nexus_of_fate_takes_an_extra_turn_and_shuffles_itself_back() {
    let s = Scenario::new()
        .hand(P0, &[NEXUS_OF_FATE])
        .library(P0, &[ISLAND; 3])
        .mana(P0, ManaType::Blue, 7)
        .build();
    let s = resolve_top(&cast(&s, P0, &NEXUS_OF_FATE, vec![], Payment::from_pool()));
    assert_eq!(s.turn.extra_turns.len(), 1);
    assert!(s.find_in_graveyard(P0, &NEXUS_OF_FATE).is_none());
    assert!(find_in_library(&s, P0, &NEXUS_OF_FATE).is_some());
    assert_eq!(s.player(P0).library.len(), 4);
}

/// Nimbus of the Isles and Phantom Monster: "Flying".
#[test]
fn nimbus_of_the_isles_and_phantom_monster_are_three_three_flyers() {
    let s = Scenario::new()
        .battlefield(P0, &[NIMBUS_OF_THE_ISLES, PHANTOM_MONSTER])
        .build();
    for card in [NIMBUS_OF_THE_ISLES, PHANTOM_MONSTER] {
        let id = s.find_on_battlefield(P0, &card).unwrap();
        assert!(s.has_keyword(id, Keyword::Flying));
        assert_eq!((s.power(id), s.toughness(id)), (Some(3), Some(3)));
    }
}

/// "Flash. Defender. When this creature enters, target attacking creature
/// gets -4/-0 until end of turn."
#[test]
fn nivix_barrier_flashes_in_and_weakens_an_attacker() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P1, &[SERRA_ANGEL, BEAR_CUB])
        .hand(P0, &[NIVIX_BARRIER])
        .mana(P0, ManaType::Blue, 4)
        .active_player(P1)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = attack(&s, P1, &[angel], P0);
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&cast(&s, P0, &NIVIX_BARRIER, vec![], Payment::from_pool()));
    let barrier = s.find_on_battlefield(P0, &NIVIX_BARRIER).unwrap();
    assert!(s.has_keyword(barrier, Keyword::Defender));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(bear)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "an attacking creature only"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    assert_eq!((s.power(angel), s.toughness(angel)), (Some(0), Some(4)));
}

/// Octoprophet and Omenspeaker: "When this creature enters, scry 2."
#[test]
fn octoprophet_and_omenspeaker_scry_two_on_entering() {
    for card in [OCTOPROPHET, OMENSPEAKER] {
        let s = Scenario::new()
            .hand(P0, std::slice::from_ref(&card))
            .library(P0, &[ISLAND, OPT, SERRA_ANGEL])
            .mana(P0, ManaType::Blue, 4)
            .build();
        let s = resolve_top(&resolve_top(&cast(
            &s,
            P0,
            &card,
            vec![],
            Payment::from_pool(),
        )));
        let island = find_in_library(&s, P0, &ISLAND).unwrap();
        let s = choose(&s, P0, vec![island]);
        assert_eq!(top_of_library(&s, P0), Some(OPT));
        assert_eq!(bottom_of_library(&s, P0), Some(ISLAND));
    }
}

/// "Draw cards equal to the greatest mana value among artifacts you
/// control."
#[test]
fn one_with_the_machine_draws_for_your_biggest_artifact() {
    let s = Scenario::new()
        .hand(P0, &[ONE_WITH_THE_MACHINE])
        .battlefield(P0, &[JUGGERNAUT, MIND_STONE])
        .battlefield(P1, &[GILDED_LOTUS])
        .library(P0, &[ISLAND; 6])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ONE_WITH_THE_MACHINE,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), 4, "Juggernaut's four");
}

/// "Target player draws four cards."
#[test]
fn opportunity_makes_a_player_draw_four() {
    let s = Scenario::new()
        .hand(P0, &[OPPORTUNITY])
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Blue, 6)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &OPPORTUNITY,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).hand.len(), 4);
    assert_eq!(s.player(P0).hand.len(), 0);
}

/// "Tap an untapped creature you control: Tap target artifact, creature, or
/// land."
#[test]
fn opposition_taps_a_permanent_for_each_creature_tapped() {
    let s = Scenario::new()
        .battlefield(P0, &[OPPOSITION, BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL, ISLAND])
        .build();
    let opposition = s.find_on_battlefield(P0, &OPPOSITION).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let island = s.find_on_battlefield(P1, &ISLAND).unwrap();
    let index = ability_index(&s, opposition, "Tap target artifact");
    let paid = Payment {
        additional: vec![AdditionalCost::Tap(vec![bear])],
        ..Default::default()
    };
    let s = resolve_top(
        &activate(
            &s,
            P0,
            opposition,
            index,
            vec![Target::Object(angel)],
            paid.clone(),
        )
        .unwrap(),
    );
    assert!(s.object(angel).unwrap().tapped);
    assert!(s.object(bear).unwrap().tapped);
    assert!(
        activate(
            &s,
            P0,
            opposition,
            index,
            vec![Target::Object(island)],
            paid
        )
        .is_err(),
        "the Cub is already tapped"
    );
}

/// "Other blue creatures you control get +1/+1. {U}, {T}: Another target blue
/// creature you control gains flying until end of turn."
#[test]
fn paragon_of_gathering_mists_pumps_and_lifts_your_other_blue_creatures() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                PARAGON_OF_GATHERING_MISTS,
                MERFOLK_OF_THE_PEARL_TRIDENT,
                BEAR_CUB,
            ],
        )
        .battlefield(P1, &[MERFOLK_OF_THE_PEARL_TRIDENT])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let paragon = s
        .find_on_battlefield(P0, &PARAGON_OF_GATHERING_MISTS)
        .unwrap();
    let merfolk = s
        .find_on_battlefield(P0, &MERFOLK_OF_THE_PEARL_TRIDENT)
        .unwrap();
    let theirs = s
        .find_on_battlefield(P1, &MERFOLK_OF_THE_PEARL_TRIDENT)
        .unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!((s.power(merfolk), s.toughness(merfolk)), (Some(2), Some(2)));
    assert_eq!(s.power(paragon), Some(2));
    assert_eq!(s.power(bear), Some(2), "not blue");
    assert_eq!(s.power(theirs), Some(1), "not yours");
    let index = ability_index(&s, paragon, "gains flying");
    for wrong in [paragon, bear, theirs] {
        assert!(
            activate(
                &s,
                P0,
                paragon,
                index,
                vec![Target::Object(wrong)],
                Payment::from_pool()
            )
            .is_err()
        );
    }
    let s = resolve_top(
        &activate(
            &s,
            P0,
            paragon,
            index,
            vec![Target::Object(merfolk)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.has_keyword(merfolk, Keyword::Flying));
}

/// "At the beginning of your upkeep, target opponent mills three cards, then
/// you draw a card for each land card put into their graveyard this way."
#[test]
fn patient_rebuilding_draws_for_each_land_milled() {
    let s = Scenario::new()
        .battlefield(P0, &[PATIENT_REBUILDING])
        .library(P0, &[OPT; 5])
        .library(P1, &[ISLAND, SERRA_ANGEL, ISLAND, ISLAND])
        .active_player(P1)
        .step(Step::End)
        .build();
    let s = advance_until(&s, |s| !s.stack.is_empty() || s.pending.is_some());
    let s = if s.stack.is_empty() {
        choose_targets(&s, P0, vec![Target::Player(P1)])
    } else {
        s
    };
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).graveyard.len(), 3);
    assert_eq!(s.player(P1).library.len(), 1);
    assert_eq!(s.player(P0).hand.len(), 2, "two Islands milled");
}

/// "Return target creature you control and target creature you don't
/// control to their owners' hands."
#[test]
fn peel_from_reality_bounces_one_of_yours_and_one_of_theirs() {
    let s = Scenario::new()
        .hand(P0, &[PEEL_FROM_REALITY])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &PEEL_FROM_REALITY,
            vec![Target::Object(angel), Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err(),
        "yours first, then theirs"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &PEEL_FROM_REALITY,
        vec![Target::Object(bear), Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_hand(P1, &SERRA_ANGEL).is_some());
}

/// "Enchant creature. You control enchanted creature."
#[test]
fn persuasion_steals_a_creature() {
    let s = Scenario::new()
        .hand(P0, &[PERSUASION])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PERSUASION,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
}

/// Phantasmal Bear, Phantasmal Dragon (flying) and Phantom Beast: "When this
/// creature becomes the target of a spell or ability, sacrifice it."
#[test]
fn phantasmal_bear_dragon_and_phantom_beast_are_sacrificed_when_targeted() {
    for (card, pt) in [
        (PHANTASMAL_BEAR, (2, 2)),
        (PHANTASMAL_DRAGON, (5, 5)),
        (PHANTOM_BEAST, (4, 5)),
    ] {
        let s = Scenario::new()
            .battlefield(P1, std::slice::from_ref(&card))
            .hand(P0, &[LIGHTNING_BOLT])
            .mana(P0, ManaType::Red, 1)
            .build();
        let id = s.find_on_battlefield(P1, &card).unwrap();
        assert_eq!((s.power(id), s.toughness(id)), (Some(pt.0), Some(pt.1)));
        assert_eq!(
            s.has_keyword(id, Keyword::Flying),
            card == PHANTASMAL_DRAGON
        );
        let s = cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Object(id)],
            Payment::from_pool(),
        );
        assert_eq!(s.stack.len(), 2, "the trigger above the Bolt");
        let s = resolve_top(&s);
        assert!(s.find_in_graveyard(P1, &card).is_some());
    }
}

/// "Flying. At the beginning of your upkeep, sacrifice this creature unless
/// you pay {U}."
#[test]
fn phantasmal_forces_upkeep_costs_blue() {
    let start = || {
        Scenario::new()
            .battlefield(P0, &[PHANTASMAL_FORCES, ISLAND])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .active_player(P1)
            .turn(2)
            .step(Step::End)
            .build()
    };
    let at_upkeep = |s: &GameState| {
        advance_until(s, |s| {
            matches!(
                s.pending,
                Some(Decision::EffectChoice {
                    choice: EffectChoice::PayCost { .. },
                    ..
                })
            )
        })
    };
    let s = at_upkeep(&start());
    let forces = s.find_on_battlefield(P0, &PHANTASMAL_FORCES).unwrap();
    assert!(s.has_keyword(forces, Keyword::Flying));
    let island = s.find_on_battlefield(P0, &ISLAND).unwrap();
    let s = pay(&s, P0, Some(Payment::tap(&[island])));
    assert!(s.find_on_battlefield(P0, &PHANTASMAL_FORCES).is_some());

    let s = pay(&at_upkeep(&start()), P0, None);
    assert!(s.find_in_graveyard(P0, &PHANTASMAL_FORCES).is_some());
}

/// "You may have this creature enter as a copy of any creature on the
/// battlefield, except it's an Illusion in addition to its other types and
/// it has "When this creature becomes the target of a spell or ability,
/// sacrifice it.""
#[test]
fn phantasmal_image_copies_as_a_fragile_illusion() {
    let s = Scenario::new()
        .hand(P0, &[PHANTASMAL_IMAGE])
        .hand(P1, &[LIGHTNING_BOLT])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Blue, 2)
        .mana(P1, ManaType::Red, 1)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PHANTASMAL_IMAGE,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose(&s, P0, vec![angel]);
    let copy = s.find_on_battlefield(P0, &SERRA_ANGEL).expect("a copy");
    let c = s.characteristics(copy).unwrap();
    assert!(c.has_subtype("Illusion") && c.has_subtype("Angel"));
    assert_eq!((s.power(copy), s.toughness(copy)), (Some(4), Some(4)));
    let s = act(&s, GameAction::pass(P0));
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(copy)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert!(
        s.find_on_battlefield(P0, &SERRA_ANGEL).is_none(),
        "sacrificed"
    );
    assert!(s.find_in_graveyard(P0, &PHANTASMAL_IMAGE).is_some());
}

/// "This creature can't be blocked."
#[test]
fn phantom_warrior_cant_be_blocked() {
    let s = Scenario::new()
        .battlefield(P0, &[PHANTOM_WARRIOR])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let warrior = s.find_on_battlefield(P0, &PHANTOM_WARRIOR).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = to_blocks(&s, &[warrior]);
    assert!(!try_block(&s, bear, warrior));
}

/// "This creature can't attack unless defending player controls an Island.
/// {T}: This creature deals 1 damage to any target. When you control no
/// Islands, sacrifice this creature."
#[test]
fn pirate_ship_raids_island_players_pings_and_sinks_without_islands() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[PIRATE_SHIP, ISLAND])
        .build();
    let ship = s.find_on_battlefield(P0, &PIRATE_SHIP).unwrap();
    assert!(declare_attack(&s, &[ship]).is_err(), "no Island to raid");
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[PIRATE_SHIP, ISLAND])
        .battlefield(P1, &[ISLAND])
        .build();
    let ship = s.find_on_battlefield(P0, &PIRATE_SHIP).unwrap();
    assert!(declare_attack(&s, &[ship]).is_ok());

    let s = Scenario::new()
        .battlefield(P0, &[PIRATE_SHIP, ISLAND])
        .build();
    let ship = s.find_on_battlefield(P0, &PIRATE_SHIP).unwrap();
    let ping = ability_index(&s, ship, "1 damage to any target");
    let s = activate(
        &s,
        P0,
        ship,
        ping,
        vec![Target::Player(P1)],
        Payment::default(),
    )
    .unwrap();
    assert_eq!(s.stack.len(), 1, "an Island: no sacrifice");
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 19);
    assert!(s.find_on_battlefield(P0, &PIRATE_SHIP).is_some());

    let s = Scenario::new().battlefield(P0, &[PIRATE_SHIP]).build();
    let ship = s.find_on_battlefield(P0, &PIRATE_SHIP).unwrap();
    let s = activate(
        &s,
        P0,
        ship,
        ping,
        vec![Target::Player(P1)],
        Payment::default(),
    )
    .unwrap();
    let s = resolve_top(&resolve_top(&s));
    assert!(s.find_in_graveyard(P0, &PIRATE_SHIP).is_some());
    assert_eq!(s.player(P1).life, 19, "the ping still resolves");
}

/// "Destroy target creature. It can't be regenerated. Its controller reveals
/// cards from the top of their library until they reveal a creature card.
/// The player puts that card onto the battlefield, then shuffles all other
/// cards revealed this way into their library."
#[test]
fn polymorph_replaces_a_creature_with_the_next_from_its_controllers_library() {
    let s = Scenario::new()
        .hand(P0, &[POLYMORPH])
        .battlefield(P1, &[SERRA_ANGEL])
        .library(P1, &[ISLAND, ISLAND, BEAR_CUB, OPT])
        .library(P0, &[AIR_ELEMENTAL])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &POLYMORPH,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    assert!(
        s.find_on_battlefield(P1, &BEAR_CUB).is_some(),
        "under its controller's control"
    );
    assert_eq!(s.player(P1).library.len(), 3, "the Islands shuffled back");
    assert!(find_in_library(&s, P1, &OPT).is_some());
    assert_eq!(s.player(P0).library.len(), 1, "not the caster's library");
}

/// "Until end of turn, each creature target player controls loses all
/// abilities and becomes a blue Frog with base power and toughness 1/1."
#[test]
fn polymorphists_jest_turns_a_players_creatures_into_frogs() {
    let s = Scenario::new()
        .hand(P0, &[POLYMORPHISTS_JEST])
        .battlefield(P0, &[AIR_ELEMENTAL])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let air = s.find_on_battlefield(P0, &AIR_ELEMENTAL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &POLYMORPHISTS_JEST,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(angel), s.toughness(angel)), (Some(1), Some(1)));
    assert!(!s.has_keyword(angel, Keyword::Flying));
    let c = s.characteristics(angel).unwrap();
    assert!(c.has_subtype("Frog") && !c.has_subtype("Angel"));
    assert_eq!(c.colors, vec![Color::Blue]);
    assert_eq!(s.power(air), Some(4), "not the other player's");
    assert!(s.has_keyword(air, Keyword::Flying));
}

/// "Look at the top three cards of your library, then put them back in any
/// order. You may shuffle. Draw a card."
#[test]
fn ponder_reorders_the_top_three_and_draws() {
    let s = Scenario::new()
        .hand(P0, &[PONDER])
        .library(P0, &[FOREST, ISLAND, BEAR_CUB, SERRA_ANGEL])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let s = resolve_top(&cast(&s, P0, &PONDER, vec![], Payment::from_pool()));
    let s = order_with_first(&s, P0, &BEAR_CUB);
    // Don't shuffle.
    let s = option(&s, P0, 0);
    assert!(
        s.find_in_hand(P0, &BEAR_CUB).is_some(),
        "drew the card put on top"
    );
    assert_eq!(bottom_of_library(&s, P0), Some(SERRA_ANGEL));
    assert_eq!(s.player(P0).library.len(), 3);
}

/// "{1}, {T}: Return target creature you control and each Aura attached to
/// it to their owners' hands. Activate only during your turn."
#[test]
fn portal_of_sanctuary_returns_a_creature_with_its_auras() {
    let s = Scenario::new()
        .battlefield(P0, &[PORTAL_OF_SANCTUARY, BEAR_CUB])
        .attached(P1, &PACIFISM, P0, &BEAR_CUB)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let portal = s.find_on_battlefield(P0, &PORTAL_OF_SANCTUARY).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let i = ability_index(&s, portal, "Return target creature");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            portal,
            i,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert!(
        s.find_in_hand(P1, &PACIFISM).is_some(),
        "to its owner's hand"
    );

    // Not during an opponent's turn.
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[PORTAL_OF_SANCTUARY, BEAR_CUB])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let portal = s.find_on_battlefield(P0, &PORTAL_OF_SANCTUARY).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = act(&s, GameAction::pass(P1));
    assert!(
        activate(
            &s,
            P0,
            portal,
            i,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// "Look at the top three cards of target player's library, then put them
/// back in any order. You may have that player shuffle. Draw a card at the
/// beginning of the next turn's upkeep."
#[test]
fn portent_reorders_a_players_top_three_and_draws_next_upkeep() {
    let s = Scenario::new()
        .hand(P0, &[PORTENT])
        .library(P1, &[FOREST, ISLAND, BEAR_CUB, SERRA_ANGEL])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PORTENT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = order_with_first(&s, P0, &BEAR_CUB);
    let s = option(&s, P0, 0);
    assert_eq!(top_of_library(&s, P1), Some(BEAR_CUB));
    assert_eq!(bottom_of_library(&s, P1), Some(SERRA_ANGEL));
    assert_eq!(s.player(P0).hand.len(), 0, "not yet");
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Draw);
    assert_eq!(s.player(P0).hand.len(), 1, "drew at the next upkeep");
}

/// "{T}: This creature deals 1 damage to any target."
#[test]
fn prodigal_sorcerer_pings() {
    let s = Scenario::new()
        .battlefield(P0, &[PRODIGAL_SORCERER])
        .build();
    let sorcerer = s.find_on_battlefield(P0, &PRODIGAL_SORCERER).unwrap();
    let i = ability_index(&s, sorcerer, "1 damage");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            sorcerer,
            i,
            vec![Target::Player(P1)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 19);
}

/// "Each player draws X cards."
#[test]
fn prosperity_makes_each_player_draw_x() {
    let s = Scenario::new()
        .hand(P0, &[PROSPERITY])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &PROSPERITY,
        vec![],
        2,
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.player(P1).hand.len(), 2);
}

/// "Psionic Blast deals 4 damage to any target and 2 damage to you."
#[test]
fn psionic_blast_hurts_the_target_and_you() {
    let s = Scenario::new()
        .hand(P0, &[PSIONIC_BLAST])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PSIONIC_BLAST,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 16);
    assert_eq!(s.player(P0).life, 18);
}

/// "{T}: This creature deals 2 damage to any target and 3 damage to
/// itself."
#[test]
fn psionic_entity_deals_two_and_three_to_itself() {
    let s = Scenario::new().battlefield(P0, &[PSIONIC_ENTITY]).build();
    let entity = s.find_on_battlefield(P0, &PSIONIC_ENTITY).unwrap();
    let i = ability_index(&s, entity, "2 damage");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            entity,
            i,
            vec![Target::Player(P1)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 18);
    assert!(
        s.find_in_graveyard(P0, &PSIONIC_ENTITY).is_some(),
        "3 damage killed it"
    );
}

/// "Whenever you draw a card, each opponent mills two cards."
#[test]
fn psychic_corrosion_mills_two_per_card_drawn() {
    let s = Scenario::new()
        .battlefield(P0, &[PSYCHIC_CORROSION])
        .hand(P0, &[ANCESTRAL_RECALL])
        .unknown_library(P0, 5)
        .unknown_library(P1, 10)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ANCESTRAL_RECALL,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 3, "one trigger per card drawn");
    let s = resolve_top(&resolve_top(&resolve_top(&s)));
    assert_eq!(s.player(P1).graveyard.len(), 6);
    assert_eq!(s.player(P0).graveyard.len(), 1, "only the Recall");
}

/// "If the difference between your life total and target player's life
/// total is 5 or less, exchange life totals with that player."
#[test]
fn psychic_transfer_exchanges_close_life_totals_only() {
    let run = |theirs: i32| {
        let s = Scenario::new()
            .hand(P0, &[PSYCHIC_TRANSFER])
            .life(P0, 10)
            .life(P1, theirs)
            .mana(P0, ManaType::Blue, 5)
            .build();
        resolve_top(&cast(
            &s,
            P0,
            &PSYCHIC_TRANSFER,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        ))
    };
    let s = run(15);
    assert_eq!((s.player(P0).life, s.player(P1).life), (15, 10));
    let s = run(16);
    assert_eq!((s.player(P0).life, s.player(P1).life), (10, 16));
}

/// "Whenever enchanted land becomes tapped, this Aura deals 2 damage to
/// that land's controller."
#[test]
fn psychic_venom_punishes_tapping_the_land() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P1, &[FOREST])
        .attached(P0, &PSYCHIC_VENOM, P1, &FOREST)
        .build();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let s = activate_for_mana(&s, P1, forest, 0, Payment::default(), ManaType::Green).unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).life, 20);
}

/// "{U}, {T}: You may tap or untap target creature."
#[test]
fn puppeteer_untaps_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[PUPPETEER])
        .battlefield_tapped(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let puppeteer = s.find_on_battlefield(P0, &PUPPETEER).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let i = ability_index(&s, puppeteer, "tap or untap");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            puppeteer,
            i,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    // Yes, then untap.
    let s = option(&s, P0, 1);
    let s = option(&s, P0, 1);
    assert!(!s.object(bear).unwrap().tapped);
}

/// "When this creature enters, each opponent creates a 1/1 red Pirate
/// creature token ... Spells your opponents cast that target this creature
/// cost {3} more to cast."
#[test]
fn pursued_whale_gives_the_opponent_a_pirate_and_taxes_targeting() {
    let s = Scenario::new()
        .hand(P0, &[PURSUED_WHALE])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Blue, 7)
        .mana(P1, ManaType::Red, 1)
        .build();
    let s = resolve_top(&cast(&s, P0, &PURSUED_WHALE, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    let pirates: Vec<_> = s
        .permanents()
        .filter(|o| o.controller == P1 && o.card.name == "Pirate Token")
        .collect();
    assert_eq!(pirates.len(), 1);
    let whale = s.find_on_battlefield(P0, &PURSUED_WHALE).unwrap();
    let s = act(&s, GameAction::pass(P0));
    assert!(
        try_cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Object(whale)],
            Payment::from_pool()
        )
        .is_err(),
        "{{R}} isn't enough: it costs {{3}} more"
    );
}

/// "When this creature enters, sacrifice it unless you return another
/// creature you control to its owner's hand."
#[test]
fn quickling_returns_a_creature_or_is_sacrificed() {
    let run = |return_bear: bool| {
        let s = Scenario::new()
            .hand(P0, &[QUICKLING])
            .battlefield(P0, &[BEAR_CUB])
            .mana(P0, ManaType::Blue, 2)
            .build();
        let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
        let s = resolve_top(&cast(&s, P0, &QUICKLING, vec![], Payment::from_pool()));
        let s = resolve_top(&s);
        choose(&s, P0, if return_bear { vec![bear] } else { vec![] })
    };
    let s = run(true);
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert!(s.find_on_battlefield(P0, &QUICKLING).is_some());
    let s = run(false);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_graveyard(P0, &QUICKLING).is_some());
}

/// "Draw three cards, then discard a card."
#[test]
fn rain_of_revelation_draws_three_and_discards_one() {
    let s = Scenario::new()
        .hand(P0, &[RAIN_OF_REVELATION, FOREST])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RAIN_OF_REVELATION,
        vec![],
        Payment::from_pool(),
    ));
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert_eq!(s.player(P0).hand.len(), 3);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
}

/// "Choose one — • Draw three cards. • Return up to two target creatures to
/// their owners' hands."
#[test]
fn read_the_tides_draws_three_or_bounces_two() {
    let s = Scenario::new()
        .hand(P0, &[READ_THE_TIDES])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Blue, 6)
        .build();
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &READ_THE_TIDES,
        vec![],
        Payment::from_pool(),
        Some(0),
    ));
    assert_eq!(s.player(P0).hand.len(), 3);

    let s = Scenario::new()
        .hand(P0, &[READ_THE_TIDES])
        .battlefield(P1, &[BEAR_CUB, SERRA_ANGEL])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &READ_THE_TIDES,
        vec![Target::Object(bear), Target::Object(angel)],
        Payment::from_pool(),
        Some(1),
    ));
    assert_eq!(s.player(P1).hand.len(), 2);
}

/// "Discard X cards, then return a card from your graveyard to your hand for
/// each card discarded this way. Exile Recall."
#[test]
fn recall_trades_discards_for_graveyard_cards_and_exiles_itself() {
    let s = Scenario::new()
        .hand(P0, &[RECALL, FOREST, ISLAND])
        .graveyard(P0, &[SERRA_ANGEL])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = resolve_top(&cast_x(&s, P0, &RECALL, vec![], 1, Payment::from_pool()));
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let s = choose(&s, P0, vec![angel]);
    assert!(s.find_in_hand(P0, &SERRA_ANGEL).is_some());
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    exiled(&s, &RECALL);
    assert!(s.pending.is_none(), "one card back for one discarded");
}

/// "Return target artifact card from your graveyard to your hand."
#[test]
fn reconstruction_returns_an_artifact_card() {
    let s = Scenario::new()
        .hand(P0, &[RECONSTRUCTION])
        .graveyard(P0, &[ORNITHOPTER])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let thopter = s.find_in_graveyard(P0, &ORNITHOPTER).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RECONSTRUCTION,
        vec![Target::Object(thopter)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P0, &ORNITHOPTER).is_some());
}

/// "You may choose new targets for target spell."
#[test]
fn redirect_sends_a_bolt_back() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .hand(P0, &[REDIRECT])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let bolt = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&cast(
        &s,
        P0,
        &REDIRECT,
        vec![Target::Object(bolt)],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(s.player(P0).life, 20);
}

/// "Whenever this creature deals damage to an opponent, that player mills a
/// card."
#[test]
fn reef_pirates_mills_the_damaged_opponent() {
    let s = Scenario::new()
        .battlefield(P0, &[REEF_PIRATES])
        .unknown_library(P1, 5)
        .build();
    let pirates = s.find_on_battlefield(P0, &REEF_PIRATES).unwrap();
    let s = resolve_top(&hit_unblocked(&s, pirates));
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P1).graveyard.len(), 1);
}

/// "Return target instant or sorcery card from your graveyard to your hand."
#[test]
fn relearn_returns_an_instant() {
    let s = Scenario::new()
        .hand(P0, &[RELEARN])
        .graveyard(P0, &[LIGHTNING_BOLT, BEAR_CUB])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &RELEARN,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err(),
        "not a creature card"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &RELEARN,
        vec![Target::Object(bolt)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P0, &LIGHTNING_BOLT).is_some());
}

/// "Whenever enchanted artifact becomes tapped, choose one — • This Aura
/// deals 1 damage to target player or planeswalker. • Target player gains 1
/// life."
#[test]
fn relic_bind_pings_when_the_artifact_taps() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P1, &[SOL_RING])
        .attached(P0, &RELIC_BIND, P1, &SOL_RING)
        .build();
    let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    let s = activate_for_mana(&s, P1, ring, 0, Payment::default(), ManaType::Colorless).unwrap();
    let s = if matches!(s.pending, Some(Decision::TriggerMode { .. })) {
        option(&s, P0, 0)
    } else {
        s
    };
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 19);
}

/// "Target player shuffles their graveyard into their library."
#[test]
fn reminisce_shuffles_a_graveyard_back() {
    let s = Scenario::new()
        .hand(P0, &[REMINISCE])
        .graveyard(P1, &[BEAR_CUB, FOREST])
        .library(P1, &[ISLAND, ISLAND])
        .graveyard(P0, &[SWAMP])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &REMINISCE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert!(s.player(P1).graveyard.is_empty());
    assert_eq!(s.player(P1).library.len(), 4);
    assert!(
        s.find_in_graveyard(P0, &SWAMP).is_some(),
        "not the caster's"
    );
}

/// "Counter target creature spell."
#[test]
fn remove_soul_counters_a_creature_spell() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[BEAR_CUB, LIGHTNING_BOLT])
        .mana(P1, ManaType::Green, 2)
        .mana(P1, ManaType::Red, 1)
        .hand(P0, &[REMOVE_SOUL])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = cast(&s, P1, &BEAR_CUB, vec![], Payment::from_pool());
    let bear = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&cast(
        &s,
        P0,
        &REMOVE_SOUL,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());

    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let bolt = spell_at(&s, 0);
    let s = Scenario::new()
        .hand(P0, &[REMOVE_SOUL])
        .mana(P0, ManaType::Blue, 2)
        .add_to(&act(&s, GameAction::pass(P1)));
    assert!(
        try_cast(
            &s,
            P0,
            &REMOVE_SOUL,
            vec![Target::Object(bolt)],
            Payment::from_pool()
        )
        .is_err(),
        "not a creature spell"
    );
}

/// "{T}: Add {C}{C}. Spend this mana only to cast artifact spells or
/// activate abilities of artifacts. {U}, {T}: Search your library for a card
/// named Heart-Piercer Bow or Vial of Dragonfire, reveal it, put it into
/// your hand, then shuffle."
#[test]
fn renowned_weaponsmith_makes_artifact_mana_and_finds_its_weapons() {
    let s = Scenario::new()
        .battlefield(P0, &[RENOWNED_WEAPONSMITH])
        .hand(P0, &[HEART_PIERCER_BOW, BEAR_CUB, RAUGRIN_CRYSTAL])
        .mana(P0, ManaType::Green, 1)
        .build();
    let smith = s.find_on_battlefield(P0, &RENOWNED_WEAPONSMITH).unwrap();
    let s = activate_for_mana(&s, P0, smith, 0, Payment::default(), ManaType::Colorless).unwrap();
    assert!(
        try_cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()).is_err(),
        "not for a creature spell"
    );
    let crystal = s.find_in_hand(P0, &RAUGRIN_CRYSTAL).unwrap();
    let cycling = ability_index(&s, crystal, "ycling");
    assert!(
        activate(&s, P0, crystal, cycling, vec![], Payment::from_pool()).is_err(),
        "an artifact card in hand isn't an artifact"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &HEART_PIERCER_BOW,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &HEART_PIERCER_BOW).is_some());

    let s = Scenario::new()
        .battlefield(P0, &[RENOWNED_WEAPONSMITH])
        .library(P0, &[FOREST, VIAL_OF_DRAGONFIRE, BEAR_CUB])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let smith = s.find_on_battlefield(P0, &RENOWNED_WEAPONSMITH).unwrap();
    let i = ability_index(&s, smith, "Search your library");
    let s = resolve_top(&activate(&s, P0, smith, i, vec![], Payment::from_pool()).unwrap());
    let vial = find_in_library(&s, P0, &VIAL_OF_DRAGONFIRE).unwrap();
    let s = choose(&s, P0, vec![vial]);
    assert!(s.find_in_hand(P0, &VIAL_OF_DRAGONFIRE).is_some());
    assert_eq!(s.player(P0).library.len(), 2);
}

/// "{3}{U}, {T}: Draw a card, then discard a card."
#[test]
fn research_assistant_loots() {
    let s = Scenario::new()
        .battlefield(P0, &[RESEARCH_ASSISTANT])
        .hand(P0, &[FOREST])
        .library(P0, &[ISLAND])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let assistant = s.find_on_battlefield(P0, &RESEARCH_ASSISTANT).unwrap();
    let i = ability_index(&s, assistant, "Draw a card");
    let s = resolve_top(&activate(&s, P0, assistant, i, vec![], Payment::from_pool()).unwrap());
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
}

/// "Counter target spell. Untap up to four lands."
#[test]
fn rewind_counters_and_untaps_lands() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .hand(P0, &[REWIND])
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND, ISLAND])
        .build();
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let bolt = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&cast(
        &s,
        P0,
        &REWIND,
        vec![Target::Object(bolt)],
        Payment::tap(&islands),
    ));
    let s = choose(&s, P0, islands.clone());
    assert!(s.find_in_graveyard(P1, &LIGHTNING_BOLT).is_some());
    assert_eq!(s.player(P0).life, 20);
    assert!(islands.iter().all(|i| !s.object(*i).unwrap().tapped));
}

/// "Whenever you cast a noncreature spell, you may have this enchantment
/// become a 3/3 Sphinx creature with flying in addition to its other types
/// until end of turn. {2}{U}: Scry 1."
#[test]
fn riddleform_becomes_a_sphinx_and_scries() {
    let s = Scenario::new()
        .battlefield(P0, &[RIDDLEFORM])
        .hand(P0, &[LIGHTNING_BOLT])
        .library(P0, &[FOREST, ISLAND])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let form = s.find_on_battlefield(P0, &RIDDLEFORM).unwrap();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = option(&resolve_top(&s), P0, 1);
    let c = s.characteristics(form).unwrap();
    assert!(c.types.contains(&CardType::Creature) && c.types.contains(&CardType::Enchantment));
    assert!(c.has_subtype("Sphinx"));
    assert_eq!((s.power(form), s.toughness(form)), (Some(3), Some(3)));
    assert!(s.has_keyword(form, Keyword::Flying));

    let i = ability_index(&s, form, "Scry 1");
    let s = resolve_top(&activate(&s, P0, form, i, vec![], Payment::from_pool()).unwrap());
    let top = s.player(P0).library[0];
    let s = choose(&s, P0, vec![top]);
    assert_eq!(bottom_of_library(&s, P0), Some(FOREST));
}

/// "When this creature enters, you may return target creature an opponent
/// controls to its owner's hand."
#[test]
fn riddlemaster_sphinx_may_bounce_an_opposing_creature() {
    let s = Scenario::new()
        .hand(P0, &[RIDDLEMASTER_SPHINX])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RIDDLEMASTER_SPHINX,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    let s = option(&s, P0, 1);
    assert!(s.find_in_hand(P1, &BEAR_CUB).is_some());
    let sphinx = s.find_on_battlefield(P0, &RIDDLEMASTER_SPHINX).unwrap();
    assert!(s.has_keyword(sphinx, Keyword::Flying));
}

/// "Flying. Prowess."
#[test]
fn ringwarden_owl_has_prowess() {
    let s = Scenario::new()
        .battlefield(P0, &[RINGWARDEN_OWL])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let owl = s.find_on_battlefield(P0, &RINGWARDEN_OWL).unwrap();
    assert!(s.has_keyword(owl, Keyword::Flying));
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert_eq!(s.power(owl), Some(4));
}

/// "When this creature enters, return up to one target non-Spirit creature
/// to its owner's hand."
#[test]
fn roaming_ghostlight_bounces_a_non_spirit() {
    let s = Scenario::new()
        .hand(P0, &[ROAMING_GHOSTLIGHT])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ROAMING_GHOSTLIGHT,
        vec![],
        Payment::from_pool(),
    ));
    let ghost = s.find_on_battlefield(P0, &ROAMING_GHOSTLIGHT).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(ghost)],
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "not a Spirit"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    assert!(s.find_in_hand(P1, &BEAR_CUB).is_some());
}

/// "Enchanted creature has shroud."
#[test]
fn robe_of_mirrors_gives_shroud() {
    let s = Scenario::new()
        .hand(P0, &[ROBE_OF_MIRRORS])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ROBE_OF_MIRRORS,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert!(s.has_keyword(bear, Keyword::Shroud));
}

/// "Until end of turn, target creature gets +0/+2 and another target
/// creature gets -2/-0."
#[test]
fn rookie_mistake_toughens_one_and_weakens_another() {
    let s = Scenario::new()
        .hand(P0, &[ROOKIE_MISTAKE])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &ROOKIE_MISTAKE,
            vec![Target::Object(bear), Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err(),
        "another creature"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &ROOKIE_MISTAKE,
        vec![Target::Object(bear), Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(2), Some(4)));
    assert_eq!((s.power(angel), s.toughness(angel)), (Some(2), Some(4)));
}

/// "Islandwalk."
#[test]
fn rootwater_commando_has_islandwalk() {
    let s = Scenario::new()
        .battlefield(P0, &[ROOTWATER_COMMANDO])
        .build();
    let commando = s.find_on_battlefield(P0, &ROOTWATER_COMMANDO).unwrap();
    assert!(s.has_keyword(commando, Keyword::Islandwalk));
}

/// "{T}: Gain control of target creature for as long as that creature is
/// enchanted."
#[test]
fn rootwater_matriarch_steals_an_enchanted_creature_while_it_stays_enchanted() {
    let s = Scenario::new()
        .battlefield(P0, &[ROOTWATER_MATRIARCH])
        .battlefield(P1, &[BEAR_CUB])
        .attached(P1, &HOLY_STRENGTH, P1, &BEAR_CUB)
        .hand(P0, &[DISENCHANT])
        .mana(P0, ManaType::White, 2)
        .build();
    let matriarch = s.find_on_battlefield(P0, &ROOTWATER_MATRIARCH).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let i = ability_index(&s, matriarch, "Gain control");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            matriarch,
            i,
            vec![Target::Object(bear)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(s.object(bear).unwrap().controller, P0);
    let strength = s.find_on_battlefield(P1, &HOLY_STRENGTH).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DISENCHANT,
        vec![Target::Object(strength)],
        Payment::from_pool(),
    ));
    assert_eq!(
        s.object(bear).unwrap().controller,
        P1,
        "no longer enchanted"
    );

    // An unenchanted creature isn't taken at all.
    let s = Scenario::new()
        .battlefield(P0, &[ROOTWATER_MATRIARCH])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let matriarch = s.find_on_battlefield(P0, &ROOTWATER_MATRIARCH).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            matriarch,
            i,
            vec![Target::Object(bear)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(s.object(bear).unwrap().controller, P1);
}

/// "When this Aura enters, draw two cards, then discard a card. Enchanted
/// creature gets +1/+1 and has flying."
#[test]
fn rousing_read_loots_and_gives_flying() {
    let s = Scenario::new()
        .hand(P0, &[ROUSING_READ, FOREST])
        .battlefield(P0, &[BEAR_CUB])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ROUSING_READ,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(3), Some(3)));
    assert!(s.has_keyword(bear, Keyword::Flying));
}

/// "Flying. When this creature enters, look at the top four cards of your
/// library, then put them back in any order."
#[test]
fn sage_aven_reorders_the_top_four() {
    let s = Scenario::new()
        .hand(P0, &[SAGE_AVEN])
        .library(P0, &[FOREST, ISLAND, BEAR_CUB, SHOCK, SERRA_ANGEL])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &SAGE_AVEN,
        vec![],
        Payment::from_pool(),
    )));
    let s = order_with_first(&s, P0, &SHOCK);
    assert_eq!(top_of_library(&s, P0), Some(SHOCK));
    assert_eq!(bottom_of_library(&s, P0), Some(SERRA_ANGEL));
    let aven = s.find_on_battlefield(P0, &SAGE_AVEN).unwrap();
    assert!(s.has_keyword(aven, Keyword::Flying));
}

/// "{T}, Sacrifice an artifact: Draw a card."
#[test]
fn sage_of_lat_nam_sacrifices_an_artifact_to_draw() {
    let s = Scenario::new()
        .battlefield(P0, &[SAGE_OF_LAT_NAM, ORNITHOPTER])
        .library(P0, &[ISLAND])
        .build();
    let sage = s.find_on_battlefield(P0, &SAGE_OF_LAT_NAM).unwrap();
    let thopter = s.find_on_battlefield(P0, &ORNITHOPTER).unwrap();
    let i = ability_index(&s, sage, "Draw a card");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            sage,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(thopter)],
                ..Payment::default()
            },
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P0, &ORNITHOPTER).is_some());
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
}

/// "Flying. When this creature enters, look at the top four cards of your
/// library, then put them back in any order."
#[test]
fn sage_owl_reorders_the_top_four() {
    let s = Scenario::new()
        .hand(P0, &[SAGE_OWL])
        .library(P0, &[FOREST, ISLAND, BEAR_CUB, SHOCK, SERRA_ANGEL])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &SAGE_OWL,
        vec![],
        Payment::from_pool(),
    )));
    let s = order_with_first(&s, P0, &BEAR_CUB);
    assert_eq!(top_of_library(&s, P0), Some(BEAR_CUB));
    assert_eq!(bottom_of_library(&s, P0), Some(SERRA_ANGEL));
}

/// "Whenever another blue creature you control enters, target player mills
/// two cards."
#[test]
fn sages_row_denizen_mills_when_a_blue_creature_enters() {
    let s = Scenario::new()
        .battlefield(P0, &[SAGES_ROW_DENIZEN])
        .hand(P0, &[ROOTWATER_COMMANDO, BEAR_CUB])
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Blue, 3)
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()));
    assert!(s.stack.is_empty() && s.pending.is_none(), "not blue");
    let s = resolve_top(&cast(
        &s,
        P0,
        &ROOTWATER_COMMANDO,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!(s.player(P1).graveyard.len(), 2);
}

/// "Whenever you cast an artifact spell, create a 1/1 colorless Thopter
/// artifact creature token with flying. {1}{U}, Sacrifice two artifacts:
/// Draw a card."
#[test]
fn sai_makes_thopters_and_sacrifices_two_artifacts_to_draw() {
    let s = Scenario::new()
        .battlefield(P0, &[SAI_MASTER_THOPTERIST])
        .hand(P0, &[ORNITHOPTER])
        .library(P0, &[ISLAND])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let sai = s.find_on_battlefield(P0, &SAI_MASTER_THOPTERIST).unwrap();
    let s = cast(&s, P0, &ORNITHOPTER, vec![], Payment::from_pool());
    let s = resolve_top(&resolve_top(&s));
    let token = s
        .permanents()
        .find(|o| o.controller == P0 && o.card.name == "Thopter Token")
        .map(|o| o.id)
        .expect("a Thopter token");
    assert!(s.has_keyword(token, Keyword::Flying));
    let thopter = s.find_on_battlefield(P0, &ORNITHOPTER).unwrap();
    let i = ability_index(&s, sai, "Sacrifice two artifacts");
    let pay = |a: ObjectId, b: ObjectId| Payment {
        additional: vec![AdditionalCost::Sacrifice(a), AdditionalCost::Sacrifice(b)],
        ..Payment::from_pool()
    };
    assert!(
        activate(&s, P0, sai, i, vec![], pay(thopter, thopter)).is_err(),
        "two different artifacts"
    );
    let s = resolve_top(&activate(&s, P0, sai, i, vec![], pay(thopter, token)).unwrap());
    assert!(s.find_in_graveyard(P0, &ORNITHOPTER).is_some());
    assert!(s.object(token).is_none_or(|o| !o.is_on_battlefield()));
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
}

/// "When this creature enters, return target instant or sorcery card from
/// your graveyard to your hand."
#[test]
fn salvager_of_secrets_returns_an_instant() {
    let s = Scenario::new()
        .hand(P0, &[SALVAGER_OF_SECRETS])
        .graveyard(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SALVAGER_OF_SECRETS,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bolt)]));
    assert!(s.find_in_hand(P0, &LIGHTNING_BOLT).is_some());
}

/// "At the beginning of your first main phase, you may draw X cards, where
/// X is the number of Shrines you control. If you do, discard a card."
#[test]
fn sanctum_of_calm_waters_draws_per_shrine_then_discards() {
    let s = Scenario::new()
        .turn(2)
        .step(Step::Draw)
        .battlefield(P0, &[SANCTUM_OF_CALM_WATERS])
        .hand(P0, &[FOREST])
        .library(P0, &[ISLAND, SWAMP])
        .build();
    let s = advance_until(&s, |s| s.pending.is_some());
    assert_eq!(s.turn.step, Step::PrecombatMain);
    let s = option(&s, P0, 1);
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert!(
        s.find_in_hand(P0, &ISLAND).is_some(),
        "one Shrine: one card"
    );
    assert_eq!(s.player(P0).hand.len(), 1);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
}

/// "Whenever this creature deals combat damage to a player, that player
/// exiles the top four cards of their library. If two or more of those
/// cards have the same name, repeat this process."
#[test]
fn scalpelexis_exiles_fours_while_names_repeat() {
    let s = Scenario::new()
        .battlefield(P0, &[SCALPELEXIS])
        .library(
            P1,
            &[
                FOREST,
                ISLAND,
                FOREST,
                BEAR_CUB,
                SWAMP,
                SERRA_ANGEL,
                SHOCK,
                ISLAND,
                MOUNTAIN,
            ],
        )
        .build();
    let scalpelexis = s.find_on_battlefield(P0, &SCALPELEXIS).unwrap();
    let s = resolve_top(&hit_unblocked(&s, scalpelexis));
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.exile.len(), 8, "a pair of Forests, then four different");
    assert_eq!(top_of_library(&s, P1), Some(MOUNTAIN));
}

/// "When this creature enters, if you control an artifact, draw a card."
#[test]
fn scholar_of_stars_draws_only_with_an_artifact() {
    let run = |artifact: bool| {
        let mut sc = Scenario::new()
            .hand(P0, &[SCHOLAR_OF_STARS])
            .unknown_library(P0, 2)
            .mana(P0, ManaType::Blue, 4);
        if artifact {
            sc = sc.battlefield(P0, &[ORNITHOPTER]);
        }
        let s = sc.build();
        let s = resolve_top(&cast(
            &s,
            P0,
            &SCHOLAR_OF_STARS,
            vec![],
            Payment::from_pool(),
        ));
        if s.stack.is_empty() {
            s
        } else {
            resolve_top(&s)
        }
    };
    assert_eq!(run(true).player(P0).hand.len(), 1);
    assert_eq!(run(false).player(P0).hand.len(), 0);
}

/// "When this creature enters, return up to two target instant and/or
/// sorcery cards from your graveyard to your hand."
#[test]
fn scholar_of_the_ages_returns_two_spells() {
    let s = Scenario::new()
        .hand(P0, &[SCHOLAR_OF_THE_AGES])
        .graveyard(P0, &[LIGHTNING_BOLT, PONDER, BEAR_CUB])
        .mana(P0, ManaType::Blue, 7)
        .build();
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let ponder = s.find_in_graveyard(P0, &PONDER).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SCHOLAR_OF_THE_AGES,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(
        &s,
        P0,
        vec![Target::Object(bolt), Target::Object(ponder)],
    ));
    assert!(s.find_in_hand(P0, &LIGHTNING_BOLT).is_some());
    assert!(s.find_in_hand(P0, &PONDER).is_some());
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
}

/// "Flying. This creature can block only creatures with flying."
#[test]
fn scrapskin_drake_blocks_only_flyers() {
    let s = Scenario::new().battlefield(P0, &[SCRAPSKIN_DRAKE]).build();
    let drake = s.find_on_battlefield(P0, &SCRAPSKIN_DRAKE).unwrap();
    assert!(s.has_keyword(drake, Keyword::Flying));
    assert_eq!(blocks_bear_and_flyer(&SCRAPSKIN_DRAKE), (false, true));
}

/// "When this creature enters, mill two cards."
#[test]
fn screeching_skaab_mills_two_on_entering() {
    let s = Scenario::new()
        .hand(P0, &[SCREECHING_SKAAB])
        .library(P0, &[ISLAND, FOREST, SWAMP])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SCREECHING_SKAAB,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &ISLAND).is_some());
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert_eq!(top_of_library(&s, P0), Some(SWAMP));
}

/// "Whenever this creature deals combat damage to a player, draw a card."
#[test]
fn scroll_thief_draws_on_combat_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[SCROLL_THIEF])
        .library(P0, &[ISLAND])
        .build();
    let thief = s.find_on_battlefield(P0, &SCROLL_THIEF).unwrap();
    let s = resolve_top(&hit_unblocked(&s, thief));
    assert_eq!(s.player(P1).life, 19);
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
}

/// Sea Eagle and Seacoast Drake: "Flying"; Segovian Leviathan: "Islandwalk".
#[test]
fn sea_eagle_seacoast_drake_and_segovian_leviathan_have_their_keywords() {
    let s = Scenario::new()
        .battlefield(P0, &[SEA_EAGLE, SEACOAST_DRAKE, SEGOVIAN_LEVIATHAN])
        .build();
    let eagle = s.find_on_battlefield(P0, &SEA_EAGLE).unwrap();
    let drake = s.find_on_battlefield(P0, &SEACOAST_DRAKE).unwrap();
    let leviathan = s.find_on_battlefield(P0, &SEGOVIAN_LEVIATHAN).unwrap();
    assert!(s.has_keyword(eagle, Keyword::Flying));
    assert!(s.has_keyword(drake, Keyword::Flying));
    assert_eq!((s.power(drake), s.toughness(drake)), (Some(1), Some(3)));
    assert!(s.has_keyword(leviathan, Keyword::Islandwalk));
}

/// "This creature can't attack unless defending player controls an Island.
/// When you control no Islands, sacrifice this creature."
#[test]
fn sea_serpent_needs_islands_on_both_sides() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SEA_SERPENT, ISLAND])
        .build();
    let serpent = s.find_on_battlefield(P0, &SEA_SERPENT).unwrap();
    assert!(declare_attack(&s, &[serpent]).is_err());
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SEA_SERPENT, ISLAND])
        .battlefield(P1, &[ISLAND])
        .build();
    let serpent = s.find_on_battlefield(P0, &SEA_SERPENT).unwrap();
    assert!(declare_attack(&s, &[serpent]).is_ok());

    // No Islands: it's sacrificed.
    let s = Scenario::new()
        .battlefield(P0, &[SEA_SERPENT])
        .battlefield(P1, &[ISLAND])
        .build();
    let s = advance_until(&s, |s| s.find_in_graveyard(P0, &SEA_SERPENT).is_some());
    assert_eq!(s.turn.number, 1);
}

/// "{T}: Gain control of target creature whose controller controls an
/// Island for as long as you control this creature and this creature
/// remains tapped." "You may choose not to untap this creature during your
/// untap step."
#[test]
fn seasinger_steals_from_an_island_player_while_it_stays_tapped() {
    let s = Scenario::new()
        .battlefield(P0, &[SEASINGER, ISLAND])
        .battlefield(P1, &[BEAR_CUB, ISLAND])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let seasinger = s.find_on_battlefield(P0, &SEASINGER).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            seasinger,
            2,
            vec![Target::Object(bear)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(s.object(bear).unwrap().controller, P0);
    // Its next untap step: kept tapped, the creature stays.
    let untap =
        |s: &GameState| advance_until(s, |s| matches!(s.pending, Some(Decision::UntapStep { .. })));
    let s = choose(&untap(&s), P0, vec![]);
    assert!(s.object(seasinger).unwrap().tapped);
    assert_eq!(s.object(bear).unwrap().controller, P0);
    // Untapped: it goes back.
    let s = choose(&untap(&s), P0, vec![seasinger]);
    assert!(!s.object(seasinger).unwrap().tapped);
    assert_eq!(s.object(bear).unwrap().controller, P1);
}

/// Only a creature whose controller controls an Island; and with no Island
/// of its own, Seasinger is sacrificed.
#[test]
fn seasinger_needs_islands() {
    let s = Scenario::new()
        .battlefield(P0, &[SEASINGER, ISLAND])
        .battlefield(P1, &[BEAR_CUB, FOREST])
        .build();
    let seasinger = s.find_on_battlefield(P0, &SEASINGER).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert!(
        activate(
            &s,
            P0,
            seasinger,
            2,
            vec![Target::Object(bear)],
            Payment::default()
        )
        .is_err()
    );
    let s = Scenario::new()
        .battlefield(P0, &[SEASINGER])
        .battlefield(P1, &[ISLAND])
        .build();
    let s = advance_until(&s, |s| s.find_in_graveyard(P0, &SEASINGER).is_some());
    assert_eq!(s.turn.number, 1);
}

/// "{U}: This creature gets +1/+0 until end of turn."
#[test]
fn sea_spirit_pumps_its_power() {
    let s = Scenario::new()
        .battlefield(P0, &[SEA_SPIRIT])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let spirit = s.find_on_battlefield(P0, &SEA_SPIRIT).unwrap();
    let index = ability_index(&s, spirit, "+1/+0");
    let s = resolve_top(&activate(&s, P0, spirit, index, vec![], Payment::from_pool()).unwrap());
    let s = resolve_top(&activate(&s, P0, spirit, index, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(spirit), s.toughness(spirit)), (Some(4), Some(3)));
}

/// "Flying, protection from red"
#[test]
fn sea_sprite_has_protection_from_red() {
    let s = Scenario::new()
        .battlefield(P0, &[SEA_SPRITE])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let sprite = s.find_on_battlefield(P0, &SEA_SPRITE).unwrap();
    assert!(s.has_keyword(sprite, Keyword::Flying));
    assert!(
        try_cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Object(sprite)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// "Enchant land. Enchanted land is an Island."
#[test]
fn seas_claim_turns_a_land_into_an_island() {
    let s = Scenario::new()
        .hand(P0, &[SEAS_CLAIM])
        .battlefield(P1, &[FOREST])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SEAS_CLAIM,
        vec![Target::Object(forest)],
        Payment::from_pool(),
    ));
    let c = s.characteristics(forest).unwrap();
    assert!(c.has_subtype("Island") && !c.has_subtype("Forest"));
}

/// "Look at the top three cards of your library. Put one of those cards
/// into your hand and the rest on the bottom of your library in any order.
/// If this spell was cast from anywhere other than your hand, put each of
/// those cards into your hand instead."
#[test]
fn see_the_truth_takes_one_from_hand_and_all_three_from_elsewhere() {
    let s = Scenario::new()
        .hand(P0, &[SEE_THE_TRUTH])
        .library(P0, &[BEAR_CUB, SERRA_ANGEL, SWAMP, FOREST])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &SEE_THE_TRUTH, vec![], Payment::from_pool()));
    let angel = s.player(P0).library[1];
    let s = choose(&s, P0, vec![angel]);
    assert!(s.find_in_hand(P0, &SERRA_ANGEL).is_some());
    let rest = order_to_bottom(&s);
    assert_eq!(rest.len(), 2);
    let s = choose(&s, P0, vec![rest[1], rest[0]]);
    assert_eq!(top_of_library(&s, P0), Some(FOREST));
    assert_eq!(s.player(P0).hand.len(), 1);

    // Cast from the graveyard (with flashback): all three to the hand.
    let s = Scenario::new()
        .hand(P0, &[FLASHBACK])
        .graveyard(P0, &[SEE_THE_TRUTH])
        .library(P0, &[BEAR_CUB, SERRA_ANGEL, SWAMP, FOREST])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let truth = s.find_in_graveyard(P0, &SEE_THE_TRUTH).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FLASHBACK,
        vec![Target::Object(truth)],
        Payment::from_pool(),
    ));
    let truth = s.find_in_graveyard(P0, &SEE_THE_TRUTH).unwrap();
    let s = cast_from(
        &s,
        P0,
        truth,
        vec![],
        Payment {
            alternative: Some(AlternativeCost::Flashback),
            ..Payment::from_pool()
        },
    )
    .unwrap();
    let s = resolve_top(&s);
    let s = if s.pending.is_some() {
        let top: Vec<ObjectId> = s.player(P0).library[..3].to_vec();
        choose(&s, P0, top)
    } else {
        s
    };
    for card in [BEAR_CUB, SERRA_ANGEL, SWAMP] {
        assert!(s.find_in_hand(P0, &card).is_some());
    }
    assert_eq!(top_of_library(&s, P0), Some(FOREST));
}

/// "Enchant creature. Enchanted creature gets -3/-0."
#[test]
fn sensory_deprivation_takes_three_power() {
    let s = Scenario::new()
        .hand(P0, &[SENSORY_DEPRIVATION])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SENSORY_DEPRIVATION,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(angel), s.toughness(angel)), (Some(1), Some(4)));
}

/// "When this creature enters, you may return target creature to its
/// owner's hand."
#[test]
fn separatist_voidmage_may_bounce_a_creature() {
    for (answer, bounced) in [(1, true), (0, false)] {
        let s = Scenario::new()
            .hand(P0, &[SEPARATIST_VOIDMAGE])
            .battlefield(P1, &[SERRA_ANGEL])
            .mana(P0, ManaType::Blue, 4)
            .build();
        let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &SEPARATIST_VOIDMAGE,
            vec![],
            Payment::from_pool(),
        ));
        let s = choose_targets(&s, P0, vec![Target::Object(angel)]);
        let s = option(&resolve_top(&s), P0, answer);
        assert_eq!(s.find_in_hand(P1, &SERRA_ANGEL).is_some(), bounced);
        assert_eq!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_some(), !bounced);
    }
}

/// "Flying. At the beginning of your upkeep, this creature deals 1 damage
/// to you."
#[test]
fn serendib_efreet_pings_its_controller_each_upkeep() {
    let s = Scenario::new()
        .battlefield(P0, &[SERENDIB_EFREET])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .active_player(P1)
        .turn(2)
        .step(Step::End)
        .build();
    let efreet = s.find_on_battlefield(P0, &SERENDIB_EFREET).unwrap();
    assert!(s.has_keyword(efreet, Keyword::Flying));
    let s = advance_until(&s, |s| s.player(P0).life < 20);
    assert_eq!(s.player(P0).life, 19);
    assert_eq!(s.turn.step, Step::Upkeep);
    assert_eq!(s.turn.active_player, P0);
    assert_eq!(s.player(P1).life, 20);
}

/// "Serpent of the Endless Sea's power and toughness are each equal to the
/// number of Islands you control. This creature can't attack unless
/// defending player controls an Island."
#[test]
fn serpent_of_the_endless_sea_counts_your_islands() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SERPENT_OF_THE_ENDLESS_SEA, ISLAND, ISLAND])
        .battlefield(P1, &[FOREST])
        .build();
    let serpent = s
        .find_on_battlefield(P0, &SERPENT_OF_THE_ENDLESS_SEA)
        .unwrap();
    assert_eq!((s.power(serpent), s.toughness(serpent)), (Some(2), Some(2)));
    assert!(declare_attack(&s, &[serpent]).is_err());
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SERPENT_OF_THE_ENDLESS_SEA, ISLAND, ISLAND])
        .battlefield(P1, &[ISLAND])
        .build();
    let serpent = s
        .find_on_battlefield(P0, &SERPENT_OF_THE_ENDLESS_SEA)
        .unwrap();
    assert_eq!(s.power(serpent), Some(2), "not the opponent's Island");
    assert!(declare_attack(&s, &[serpent]).is_ok());
}

/// "Flying. This creature can block only creatures with flying. Tap two
/// untapped Spirits you control: Tap target creature you don't control."
#[test]
fn shacklegeist_taps_with_two_spirits_and_blocks_only_flyers() {
    let s = Scenario::new()
        .battlefield(P0, &[SHACKLEGEIST, SEA_SPIRIT, BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let geist = s.find_on_battlefield(P0, &SHACKLEGEIST).unwrap();
    let spirit = s.find_on_battlefield(P0, &SEA_SPIRIT).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let index = ability_index(&s, geist, "Tap two untapped Spirits");
    let tap = |ids: Vec<ObjectId>| Payment {
        additional: vec![AdditionalCost::Tap(ids)],
        ..Payment::default()
    };
    // A Bear Cub isn't a Spirit; your own creature isn't a legal target.
    assert!(
        activate(
            &s,
            P0,
            geist,
            index,
            vec![Target::Object(angel)],
            tap(vec![geist, bear])
        )
        .is_err()
    );
    assert!(
        activate(
            &s,
            P0,
            geist,
            index,
            vec![Target::Object(bear)],
            tap(vec![geist, spirit])
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            geist,
            index,
            vec![Target::Object(angel)],
            tap(vec![geist, spirit]),
        )
        .unwrap(),
    );
    assert!(s.object(angel).unwrap().tapped);
    assert!(s.object(geist).unwrap().tapped && s.object(spirit).unwrap().tapped);

    // It blocks a flyer, not a Bear Cub.
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SHACKLEGEIST])
        .battlefield(P1, &[BEAR_CUB, SERRA_ANGEL])
        .build();
    let geist = s.find_on_battlefield(P0, &SHACKLEGEIST).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = attack(&s, P1, &[bear, angel], P0);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let blocks = |attacker| {
        apply(
            &s,
            GameAction::declare_blockers(
                P0,
                vec![BlockDeclaration {
                    blocker: geist,
                    attacker,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(blocks(bear).is_err());
    assert!(blocks(angel).is_ok());
}

/// "As this enchantment enters, choose a color. All nonland permanents are
/// the chosen color."
#[test]
fn shifting_sky_recolors_nonland_permanents() {
    let s = Scenario::new()
        .hand(P0, &[SHIFTING_SKY])
        .battlefield(P0, &[FOREST])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let s = resolve_top(&cast(&s, P0, &SHIFTING_SKY, vec![], Payment::from_pool()));
    let s = option(&s, P0, 3); // Red, in `Color::ALL` order
    let sky = s.find_on_battlefield(P0, &SHIFTING_SKY).unwrap();
    assert_eq!(s.characteristics(angel).unwrap().colors, vec![Color::Red]);
    assert_eq!(s.characteristics(sky).unwrap().colors, vec![Color::Red]);
    assert!(s.characteristics(forest).unwrap().colors.is_empty());
}

/// "Enchant creature. Enchanted creature has flying. {U}: Return this Aura
/// to its owner's hand."
#[test]
fn shimmering_wings_grants_flying_and_returns_to_hand() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &SHIMMERING_WINGS, P0, &BEAR_CUB)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let wings = s.find_on_battlefield(P0, &SHIMMERING_WINGS).unwrap();
    assert!(s.has_keyword(bear, Keyword::Flying));
    let index = ability_index(&s, wings, "Return this Aura");
    let s = resolve_top(&activate(&s, P0, wings, index, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_hand(P0, &SHIMMERING_WINGS).is_some());
    assert!(!s.has_keyword(bear, Keyword::Flying));
}

/// "Flying. Whenever this creature attacks, defending player may draw a
/// card."
#[test]
fn sibilant_spirit_lets_the_defending_player_draw() {
    for (answer, drawn) in [(1, 1), (0, 0)] {
        let s = Scenario::new()
            .battlefield(P0, &[SIBILANT_SPIRIT])
            .library(P1, &[ISLAND])
            .build();
        let spirit = s.find_on_battlefield(P0, &SIBILANT_SPIRIT).unwrap();
        assert!(s.has_keyword(spirit, Keyword::Flying));
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
        });
        let s = resolve_top(&attack(&s, P0, &[spirit], P1));
        assert!(matches!(
            s.pending,
            Some(Decision::EffectChoice { player: P1, .. })
        ));
        let s = option(&s, P1, answer);
        assert_eq!(s.player(P1).hand.len(), drawn);
        assert_eq!(s.player(P0).hand.len(), 0);
    }
}

/// "Draw three cards, then discard a card."
#[test]
fn sift_draws_three_and_discards_one() {
    let s = Scenario::new()
        .hand(P0, &[SIFT])
        .library(P0, &[ISLAND, FOREST, SWAMP, MOUNTAIN])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = resolve_top(&cast(&s, P0, &SIFT, vec![], Payment::from_pool()));
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert_eq!(s.player(P0).hand.len(), 2);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert_eq!(top_of_library(&s, P0), Some(MOUNTAIN));
}

/// "{T}: Scry 1."
#[test]
fn sigiled_starfish_scries_one() {
    let s = Scenario::new()
        .battlefield(P0, &[SIGILED_STARFISH])
        .library(P0, &[ISLAND, FOREST])
        .build();
    let starfish = s.find_on_battlefield(P0, &SIGILED_STARFISH).unwrap();
    let index = ability_index(&s, starfish, "Scry 1");
    let s = resolve_top(&activate(&s, P0, starfish, index, vec![], Payment::from_pool()).unwrap());
    let island = s.player(P0).library[0];
    let s = choose(&s, P0, vec![island]);
    assert_eq!(top_of_library(&s, P0), Some(FOREST));
    assert_eq!(bottom_of_library(&s, P0), Some(ISLAND));
}

/// "Cast this spell only during an opponent's turn, before attackers are
/// declared. Creatures the active player controls attack this turn if
/// able. At the beginning of the next end step, destroy all non-Wall
/// creatures that player controls that didn't attack this turn. Ignore
/// this effect for each creature the player didn't control continuously
/// since the beginning of the turn."
#[test]
fn sirens_call_forces_attacks_and_destroys_the_creatures_that_stayed_home() {
    // Not on your own turn.
    let s = Scenario::new()
        .hand(P0, &[SIRENS_CALL])
        .mana(P0, ManaType::Blue, 1)
        .build();
    assert!(try_cast(&s, P0, &SIRENS_CALL, vec![], Payment::from_pool()).is_err());

    let s = Scenario::new()
        .active_player(P1)
        .turn(2)
        .hand(P0, &[SIRENS_CALL])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS, WALL_OF_FROST])
        .battlefield_tapped(P1, &[SERRA_ANGEL])
        .hand(P1, &[SEA_EAGLE])
        .mana(P0, ManaType::Blue, 1)
        .mana(P1, ManaType::Blue, 2)
        .build();
    // A creature P1 casts after the spell: it arrives this turn.
    let s = cast(&s, P1, &SEA_EAGLE, vec![], Payment::from_pool());
    let s = act(&s, GameAction::pass(P1));
    let s = cast(&s, P0, &SIRENS_CALL, vec![], Payment::from_pool());
    let s = resolve_top(&resolve_top(&s));
    assert!(s.find_on_battlefield(P1, &SEA_EAGLE).is_some());
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let attack_with = |attackers: &[ObjectId]| {
        apply(
            &s,
            GameAction::declare_attackers(
                P1,
                attackers
                    .iter()
                    .map(|a| AttackDeclaration {
                        attacker: *a,
                        target: AttackTarget::Player(P0),
                    })
                    .collect(),
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(attack_with(&[]).is_err(), "the Grizzly Bears must attack");
    let s = attack_with(&[bears]).unwrap();
    let s = advance_until(&s, |s| {
        s.turn.step == Step::End && s.stack.is_empty() && {
            s.find_in_graveyard(P1, &SERRA_ANGEL).is_some()
        }
    });
    assert!(
        s.find_in_graveyard(P1, &SERRA_ANGEL).is_some(),
        "didn't attack"
    );
    assert!(
        s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some(),
        "attacked"
    );
    assert!(
        s.find_on_battlefield(P1, &WALL_OF_FROST).is_some(),
        "a Wall"
    );
    assert!(
        s.find_on_battlefield(P1, &SEA_EAGLE).is_some(),
        "not controlled since the turn began"
    );
    assert!(
        s.find_on_battlefield(P0, &BEAR_CUB).is_some(),
        "not that player's"
    );
}

/// "That player" is the player whose turn it was as it resolved, remembered
/// by the delayed trigger (rule 603.7c), not "an opponent" of its
/// controller.
#[test]
fn sirens_call_remembers_the_active_player() {
    let s = Scenario::new()
        .active_player(P1)
        .turn(2)
        .hand(P0, &[SIRENS_CALL])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield_tapped(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&cast(&s, P0, &SIRENS_CALL, vec![], Payment::from_pool()));
    assert_eq!(s.delayed_triggers.len(), 1);
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
}

/// "As an additional cost to cast this spell, exile two creature cards from
/// your graveyard. Trample"
#[test]
fn skaab_goliath_exiles_two_creature_cards_to_cast() {
    let s = Scenario::new()
        .hand(P0, &[SKAAB_GOLIATH])
        .graveyard(P0, &[BEAR_CUB, SERRA_ANGEL, ISLAND])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let goliath = s.find_in_hand(P0, &SKAAB_GOLIATH).unwrap();
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let island = s.find_in_graveyard(P0, &ISLAND).unwrap();
    let pay = |ids: &[ObjectId]| Payment {
        additional: ids.iter().map(|id| AdditionalCost::Exile(*id)).collect(),
        ..Payment::from_pool()
    };
    assert!(cast_from(&s, P0, goliath, vec![], pay(&[bear])).is_err());
    assert!(cast_from(&s, P0, goliath, vec![], pay(&[bear, bear])).is_err());
    assert!(cast_from(&s, P0, goliath, vec![], pay(&[bear, island])).is_err());
    let s = resolve_top(&cast_from(&s, P0, goliath, vec![], pay(&[bear, angel])).unwrap());
    let goliath = s.find_on_battlefield(P0, &SKAAB_GOLIATH).unwrap();
    assert!(s.has_keyword(goliath, Keyword::Trample));
    assert_eq!(s.player(P0).graveyard.len(), 1);
    exiled(&s, &BEAR_CUB);
    exiled(&s, &SERRA_ANGEL);
}

/// "When this creature enters, target artifact you control becomes an
/// artifact creature with base power and toughness 5/5 for as long as this
/// creature remains on the battlefield."
#[test]
fn skilled_animator_animates_an_artifact_while_it_stays() {
    let s = Scenario::new()
        .hand(P0, &[SKILLED_ANIMATOR, UNSUMMON])
        .battlefield(P0, &[SOL_RING])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SKILLED_ANIMATOR,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Object(ring)]);
    let s = resolve_top(&s);
    let c = s.characteristics(ring).unwrap();
    assert!(c.types.contains(&CardType::Creature) && c.types.contains(&CardType::Artifact));
    assert_eq!((s.power(ring), s.toughness(ring)), (Some(5), Some(5)));

    // The Animator leaves: the Sol Ring is no longer a creature.
    let animator = s.find_on_battlefield(P0, &SKILLED_ANIMATOR).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &UNSUMMON,
        vec![Target::Object(animator)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P0, &SKILLED_ANIMATOR).is_some());
    let c = s.characteristics(ring).unwrap();
    assert!(!c.types.contains(&CardType::Creature));
}

/// "{2}: Target white or black creature gains flying until end of turn."
#[test]
fn sky_weaver_gives_a_white_or_black_creature_flying() {
    let s = Scenario::new()
        .battlefield(P0, &[SKY_WEAVER, SAVANNAH_LIONS, BEAR_CUB])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let weaver = s.find_on_battlefield(P0, &SKY_WEAVER).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let index = ability_index(&s, weaver, "gains flying");
    assert!(
        activate(
            &s,
            P0,
            weaver,
            index,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err(),
        "a green creature"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            weaver,
            index,
            vec![Target::Object(lions)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.has_keyword(lions, Keyword::Flying));
}

/// Snapping Drake and Storm Crow: "Flying"; Skywinder Drake: "Flying. This
/// creature can block only creatures with flying."
#[test]
fn skywinder_drake_blocks_only_flyers_and_the_vanilla_flyers_fly() {
    let s = Scenario::new()
        .battlefield(P0, &[SNAPPING_DRAKE, STORM_CROW])
        .build();
    for card in [SNAPPING_DRAKE, STORM_CROW] {
        let id = s.find_on_battlefield(P0, &card).unwrap();
        assert!(s.has_keyword(id, Keyword::Flying));
    }

    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SKYWINDER_DRAKE])
        .battlefield(P1, &[BEAR_CUB, SEA_EAGLE])
        .build();
    let drake = s.find_on_battlefield(P0, &SKYWINDER_DRAKE).unwrap();
    assert!(s.has_keyword(drake, Keyword::Flying));
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let eagle = s.find_on_battlefield(P1, &SEA_EAGLE).unwrap();
    let s = attack(&s, P1, &[bear, eagle], P0);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let blocks = |attacker| {
        apply(
            &s,
            GameAction::declare_blockers(
                P0,
                vec![BlockDeclaration {
                    blocker: drake,
                    attacker,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(blocks(bear).is_err());
    assert!(blocks(eagle).is_ok());
}

/// "Enchant creature. When this Aura enters, tap enchanted creature.
/// Enchanted creature doesn't untap during its controller's untap step."
#[test]
fn sleep_paralysis_taps_and_keeps_a_creature_tapped() {
    let s = Scenario::new()
        .hand(P0, &[SLEEP_PARALYSIS])
        .battlefield(P1, &[SERRA_ANGEL])
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Blue, 4)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SLEEP_PARALYSIS,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(s.object(angel).unwrap().tapped);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::Upkeep
    });
    assert!(s.object(angel).unwrap().tapped);
}

/// "Look at the top two cards of your library. Put one of them into your
/// hand and the other on the bottom of your library."
#[test]
fn sleight_of_hand_takes_one_of_two_and_bottoms_the_other() {
    let s = Scenario::new()
        .hand(P0, &[SLEIGHT_OF_HAND])
        .library(P0, &[BEAR_CUB, SERRA_ANGEL, SWAMP, FOREST])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SLEIGHT_OF_HAND,
        vec![],
        Payment::from_pool(),
    ));
    let angel = s.player(P0).library[1];
    let s = choose(&s, P0, vec![angel]);
    assert!(s.find_in_hand(P0, &SERRA_ANGEL).is_some());
    assert_eq!(top_of_library(&s, P0), Some(SWAMP));
    assert_eq!(bottom_of_library(&s, P0), Some(BEAR_CUB));
    assert_eq!(s.player(P0).library.len(), 3);
}

/// "This creature can't block or be blocked by creatures with power 2 or
/// greater."
#[test]
fn sneaky_homunculus_fights_only_small_creatures() {
    // Attacking: a 2/2 can't block it, a 1/1 can.
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SNEAKY_HOMUNCULUS])
        .battlefield(P1, &[BEAR_CUB, LLANOWAR_ELVES])
        .build();
    let homunculus_2_2_blue = s.find_on_battlefield(P0, &SNEAKY_HOMUNCULUS).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let elves = s.find_on_battlefield(P1, &LLANOWAR_ELVES).unwrap();
    let s = attack(&s, P0, &[homunculus_2_2_blue], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let blocks = |s: &GameState, blocker| {
        apply(
            s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker,
                    attacker: homunculus_2_2_blue,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(blocks(&s, bear).is_err());
    assert!(blocks(&s, elves).is_ok());

    // Blocking: it can't block a 2/2, it can block a 1/1.
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SNEAKY_HOMUNCULUS])
        .battlefield(P1, &[BEAR_CUB, LLANOWAR_ELVES])
        .build();
    let homunculus_2_2_blue = s.find_on_battlefield(P0, &SNEAKY_HOMUNCULUS).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let elves = s.find_on_battlefield(P1, &LLANOWAR_ELVES).unwrap();
    let s = attack(&s, P1, &[bear, elves], P0);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let blocks = |attacker| {
        apply(
            &s,
            GameAction::declare_blockers(
                P0,
                vec![BlockDeclaration {
                    blocker: homunculus_2_2_blue,
                    attacker,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(blocks(bear).is_err());
    assert!(blocks(elves).is_ok());
}

/// "{T}, Sacrifice two lands: Draw three cards, then discard one of them."
#[test]
fn soldevi_sage_draws_three_and_discards_one_of_them() {
    let s = Scenario::new()
        .battlefield(P0, &[SOLDEVI_SAGE, ISLAND, FOREST])
        .hand(P0, &[BEAR_CUB])
        .library(P0, &[SWAMP, MOUNTAIN, PLAINS, ISLAND])
        .build();
    let sage = s.find_on_battlefield(P0, &SOLDEVI_SAGE).unwrap();
    let island = s.find_on_battlefield(P0, &ISLAND).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let index = ability_index(&s, sage, "Sacrifice two lands");
    let pay = |ids: Vec<ObjectId>| Payment {
        additional: ids.into_iter().map(AdditionalCost::Sacrifice).collect(),
        ..Payment::default()
    };
    assert!(activate(&s, P0, sage, index, vec![], pay(vec![island, island])).is_err());
    let s = resolve_top(&activate(&s, P0, sage, index, vec![], pay(vec![island, forest])).unwrap());
    assert!(s.find_in_graveyard(P0, &ISLAND).is_some());
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseObjects { candidates, .. },
        ..
    }) = &s.pending
    else {
        panic!("expected the discard choice, got {:?}", s.pending);
    };
    assert_eq!(candidates.len(), 3, "not the Bear Cub");
    let mountain = s.find_in_hand(P0, &MOUNTAIN).unwrap();
    let s = choose(&s, P0, vec![mountain]);
    assert!(s.find_in_graveyard(P0, &MOUNTAIN).is_some());
    assert_eq!(s.player(P0).hand.len(), 3);
}

/// "Whenever an opponent casts a creature spell, this enchantment deals 2
/// damage to that player unless they pay {2}."
#[test]
fn soul_barrier_taxes_opposing_creature_spells() {
    let start = || {
        Scenario::new()
            .battlefield(P0, &[SOUL_BARRIER])
            .battlefield(P1, &[FOREST, FOREST])
            .hand(P1, &[LLANOWAR_ELVES, GIANT_GROWTH])
            .battlefield(P1, &[BEAR_CUB])
            .mana(P1, ManaType::Green, 2)
            .active_player(P1)
            .build()
    };
    let s = cast(&start(), P1, &LLANOWAR_ELVES, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let s = pay(&s, P1, None);
    assert_eq!(s.player(P1).life, 18);

    let s = cast(&start(), P1, &LLANOWAR_ELVES, vec![], Payment::from_pool());
    let forests = s.find_all_on_battlefield(P1, &FOREST);
    let s = resolve_top(&s);
    let s = pay(&s, P1, Some(Payment::tap(&forests)));
    assert_eq!(s.player(P1).life, 20);

    // Not for a noncreature spell.
    let s = start();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = cast(
        &s,
        P1,
        &GIANT_GROWTH,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 1);
}

/// "Flying. {5}{U}{U}: Draw a card for each color among permanents you
/// control. {5}{U}{U}, Exile this card from your graveyard: Draw a card for
/// each color among permanents you control."
#[test]
fn soul_of_ravnica_draws_for_each_color_from_battlefield_and_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[SOUL_OF_RAVNICA, SAVANNAH_LIONS, SEA_EAGLE, FOREST])
        .battlefield(P1, &[LLANOWAR_ELVES])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Blue, 7)
        .build();
    let soul = s.find_on_battlefield(P0, &SOUL_OF_RAVNICA).unwrap();
    assert!(s.has_keyword(soul, Keyword::Flying));
    let index = ability_index(&s, soul, "{5}{U}{U}: Draw");
    let s = resolve_top(&activate(&s, P0, soul, index, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).hand.len(), 2, "blue and white");

    let s = Scenario::new()
        .graveyard(P0, &[SOUL_OF_RAVNICA])
        .battlefield(P0, &[SAVANNAH_LIONS, BEAR_CUB])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Blue, 7)
        .build();
    let soul = s.find_in_graveyard(P0, &SOUL_OF_RAVNICA).unwrap();
    let index = ability_index(&s, soul, "Exile this card");
    let s = resolve_top(&activate(&s, P0, soul, index, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).hand.len(), 2, "white and green");
    exiled(&s, &SOUL_OF_RAVNICA);
}

/// "Flying. Whenever you cast a noncreature spell, creatures you control
/// get +1/+1 until end of turn."
#[test]
fn soulblade_djinn_pumps_the_team_on_noncreature_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[SOULBLADE_DJINN, BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[LIGHTNING_BOLT, LLANOWAR_ELVES])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .build();
    let djinn = s.find_on_battlefield(P0, &SOULBLADE_DJINN).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    assert!(s.has_keyword(djinn, Keyword::Flying));
    let s = cast(&s, P0, &LLANOWAR_ELVES, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1, "no trigger for a creature spell");
    let s = resolve_top(&s);
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert_eq!((s.power(djinn), s.toughness(djinn)), (Some(5), Some(4)));
    assert_eq!(s.power(bear), Some(3));
    assert_eq!(s.power(angel), Some(4), "not the opponent's");
}

/// "Counter target spell with mana value X."
#[test]
fn spell_blast_counters_a_spell_with_mana_value_x() {
    let s = Scenario::new()
        .hand(P0, &[SPELL_BLAST])
        .hand(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Blue, 6)
        .mana(P1, ManaType::White, 5)
        .active_player(P1)
        .build();
    let s = cast(&s, P1, &SERRA_ANGEL, vec![], Payment::from_pool());
    let s = act(&s, GameAction::pass(P1));
    let angel = spell_at(&s, 0);
    let blast = s.find_in_hand(P0, &SPELL_BLAST).unwrap();
    let with_x = |x| {
        apply(
            &s,
            GameAction::cast(P0, blast)
                .targets(vec![Target::Object(angel)])
                .payment(Payment::from_pool())
                .x(x)
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(with_x(4).is_err());
    let s = resolve_top(&with_x(5).unwrap());
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
}

/// "Exile target instant or sorcery card from your graveyard and target
/// instant or sorcery card from an opponent's graveyard. Copy those cards.
/// Cast the copies if able without paying their mana costs. Exile
/// Spelltwine."
#[test]
fn spelltwine_casts_copies_of_a_card_from_each_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[SPELLTWINE])
        .graveyard(P0, &[LIGHTNING_BOLT])
        .graveyard(P1, &[LAVA_SPIKE])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let mine = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let theirs = s.find_in_graveyard(P1, &LAVA_SPIKE).unwrap();
    // Both targets must be in the right graveyards.
    assert!(
        try_cast(
            &s,
            P0,
            &SPELLTWINE,
            vec![Target::Object(theirs), Target::Object(mine)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &SPELLTWINE,
        vec![Target::Object(mine), Target::Object(theirs)],
        Payment::from_pool(),
    ));
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseObjects { candidates, .. },
        ..
    }) = &s.pending
    else {
        panic!("expected the choice of copy, got {:?}", s.pending);
    };
    assert_eq!(candidates.len(), 2);
    let first = candidates[0];
    let s = choose(&s, P0, vec![first]);
    let s = cast_from(&s, P0, first, vec![Target::Player(P1)], free()).unwrap();
    let second = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::CastIfAble { card, .. },
            ..
        }) => *card,
        other => panic!("expected the second copy, got {other:?}"),
    };
    let s = cast_from(&s, P0, second, vec![Target::Player(P1)], free()).unwrap();
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.player(P1).life, 14);
    exiled(&s, &SPELLTWINE);
    exiled(&s, &LIGHTNING_BOLT);
    exiled(&s, &LAVA_SPIKE);
}

/// "Whenever you draw a card, target opponent mills two cards. If two
/// nonland cards that share a color were milled this way, repeat this
/// process. {5}{U}: Draw a card, then discard a card."
#[test]
fn sphinxs_tutelage_mills_again_after_two_cards_sharing_a_color() {
    let s = Scenario::new()
        .battlefield(P0, &[SPHINXS_TUTELAGE, ARCHIVIST])
        .library(P0, &[ISLAND])
        .library(
            P1,
            &[BEAR_CUB, LLANOWAR_ELVES, FOREST, FOREST, ISLAND, ISLAND],
        )
        .build();
    let archivist = s.find_on_battlefield(P0, &ARCHIVIST).unwrap();
    let index = ability_index(&s, archivist, "Draw a card");
    let s = resolve_top(&activate(&s, P0, archivist, index, vec![], Payment::from_pool()).unwrap());
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Player(P1)])
    } else {
        s
    };
    let s = resolve_top(&s);
    assert_eq!(
        s.player(P1).graveyard.len(),
        4,
        "two green, then two Forests"
    );
    assert_eq!(s.player(P1).library.len(), 2);

    // The loot ability draws too.
    let s = Scenario::new()
        .battlefield(P0, &[SPHINXS_TUTELAGE])
        .hand(P0, &[BEAR_CUB])
        .library(P0, &[ISLAND])
        .library(P1, &[BEAR_CUB, FOREST, FOREST])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let tutelage = s.find_on_battlefield(P0, &SPHINXS_TUTELAGE).unwrap();
    let index = ability_index(&s, tutelage, "Draw a card, then discard");
    let s = resolve_top(&activate(&s, P0, tutelage, index, vec![], Payment::from_pool()).unwrap());
    let bear = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    let s = choose(&s, P0, vec![bear]);
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Player(P1)])
    } else {
        s
    };
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).graveyard.len(), 2, "a Bear Cub and a Forest");
    assert_eq!(s.player(P1).library.len(), 1);
}

/// "Flying. Sacrifice this creature: Counter target spell unless its
/// controller pays {1}."
#[test]
fn spiketail_hatchling_counters_unless_paid() {
    for (paid, countered) in [(false, true), (true, false)] {
        let s = Scenario::new()
            .battlefield(P0, &[SPIKETAIL_HATCHLING])
            .hand(P1, &[SERRA_ANGEL])
            .battlefield(P1, &[FOREST])
            .mana(P1, ManaType::White, 5)
            .active_player(P1)
            .build();
        let hatchling = s.find_on_battlefield(P0, &SPIKETAIL_HATCHLING).unwrap();
        assert!(s.has_keyword(hatchling, Keyword::Flying));
        let s = cast(&s, P1, &SERRA_ANGEL, vec![], Payment::from_pool());
        let s = act(&s, GameAction::pass(P1));
        let angel = spell_at(&s, 0);
        let index = ability_index(&s, hatchling, "Counter target spell");
        let s = activate(
            &s,
            P0,
            hatchling,
            index,
            vec![Target::Object(angel)],
            Payment::default(),
        )
        .unwrap();
        assert!(s.find_in_graveyard(P0, &SPIKETAIL_HATCHLING).is_some());
        let s = resolve_top(&s);
        let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
        let s = pay(&s, P1, paid.then(|| Payment::tap(&[forest])));
        assert_eq!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some(), countered);
    }
}

/// "Hexproof. Whenever this creature attacks, scry 1."
#[test]
fn spined_megalodon_has_hexproof_and_scries_on_attack() {
    let s = Scenario::new()
        .battlefield(P0, &[SPINED_MEGALODON])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .active_player(P1)
        .build();
    let shark = s.find_on_battlefield(P0, &SPINED_MEGALODON).unwrap();
    assert!(
        try_cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Object(shark)],
            Payment::from_pool()
        )
        .is_err()
    );

    let s = Scenario::new()
        .battlefield(P0, &[SPINED_MEGALODON])
        .library(P0, &[ISLAND, FOREST])
        .build();
    let shark = s.find_on_battlefield(P0, &SPINED_MEGALODON).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = resolve_top(&attack(&s, P0, &[shark], P1));
    let island = s.player(P0).library[0];
    let s = choose(&s, P0, vec![island]);
    assert_eq!(top_of_library(&s, P0), Some(FOREST));
}

/// "Players skip their untap steps. At the beginning of your upkeep,
/// sacrifice this enchantment unless you pay {U}."
#[test]
fn stasis_skips_untap_steps_and_asks_for_upkeep() {
    let start = || {
        Scenario::new()
            .battlefield(P0, &[STASIS, ISLAND])
            .battlefield_tapped(P0, &[FOREST])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .active_player(P1)
            .turn(2)
            .step(Step::End)
            .build()
    };
    let at_upkeep = |s: &GameState| {
        advance_until(s, |s| {
            matches!(
                s.pending,
                Some(Decision::EffectChoice {
                    choice: EffectChoice::PayCost { .. },
                    ..
                })
            )
        })
    };
    let s = at_upkeep(&start());
    assert_eq!(s.turn.active_player, P0);
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    assert!(s.object(forest).unwrap().tapped, "no untap step");
    let island = s.find_on_battlefield(P0, &ISLAND).unwrap();
    let s = pay(&s, P0, Some(Payment::tap(&[island])));
    assert!(s.find_on_battlefield(P0, &STASIS).is_some());

    let s = pay(&at_upkeep(&start()), P0, None);
    assert!(s.find_in_graveyard(P0, &STASIS).is_some());
}

/// "Counter target spell. If you control a blue creature, draw a card, then
/// discard a card."
#[test]
fn statute_of_denial_counters_and_loots_with_a_blue_creature() {
    for (blue, drawn) in [(true, true), (false, false)] {
        let mine: &[OracleId] = if blue { &[SEA_EAGLE] } else { &[BEAR_CUB] };
        let s = Scenario::new()
            .hand(P0, &[STATUTE_OF_DENIAL])
            .battlefield(P0, mine)
            .library(P0, &[ISLAND])
            .hand(P1, &[SERRA_ANGEL])
            .mana(P0, ManaType::Blue, 4)
            .mana(P1, ManaType::White, 5)
            .active_player(P1)
            .build();
        let s = cast(&s, P1, &SERRA_ANGEL, vec![], Payment::from_pool());
        let s = act(&s, GameAction::pass(P1));
        let angel = spell_at(&s, 0);
        let s = resolve_top(&cast(
            &s,
            P0,
            &STATUTE_OF_DENIAL,
            vec![Target::Object(angel)],
            Payment::from_pool(),
        ));
        assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
        // Drew the Island and discarded it (the only card in hand).
        assert_eq!(s.find_in_graveyard(P0, &ISLAND).is_some(), drawn);
        assert_eq!(s.player(P0).library.is_empty(), drawn);
    }
}

/// "Enchant artifact. You control enchanted artifact."
#[test]
fn steal_artifact_takes_control_of_an_artifact() {
    let s = Scenario::new()
        .hand(P0, &[STEAL_ARTIFACT])
        .battlefield(P1, &[SOL_RING])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &STEAL_ARTIFACT,
        vec![Target::Object(ring)],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(ring).unwrap().controller, P0);
}

/// "Islandwalk. All lands are Islands in addition to their other types.
/// Creatures without flying or islandwalk can't attack."
#[test]
fn stormtide_leviathan_floods_the_lands_and_grounds_non_flyers() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[STORMTIDE_LEVIATHAN, BEAR_CUB, SEA_EAGLE, FOREST])
        .build();
    let leviathan = s.find_on_battlefield(P0, &STORMTIDE_LEVIATHAN).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let eagle = s.find_on_battlefield(P0, &SEA_EAGLE).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    assert!(s.has_keyword(leviathan, Keyword::Islandwalk));
    let c = s.characteristics(forest).unwrap();
    assert!(c.has_subtype("Island") && c.has_subtype("Forest"));
    assert!(declare_attack(&s, &[bear]).is_err());
    assert!(declare_attack(&s, &[eagle, leviathan]).is_ok());
}

/// "Until end of turn, target creature loses all abilities and becomes a
/// blue Frog with base power and toughness 1/1."
#[test]
fn turn_to_frog_makes_a_vanilla_blue_frog() {
    let s = Scenario::new()
        .hand(P0, &[TURN_TO_FROG])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TURN_TO_FROG,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(angel), s.toughness(angel)), (Some(1), Some(1)));
    assert!(!s.has_keyword(angel, Keyword::Flying));
    let c = s.characteristics(angel).unwrap();
    assert!(c.has_subtype("Frog") && !c.has_subtype("Angel"));
    assert!(c.types.contains(&CardType::Creature));
    assert_eq!(c.colors, vec![Color::Blue]);
}

/// "You may tap or untap target artifact, creature, or land."
#[test]
fn twiddle_taps_a_creature() {
    let s = Scenario::new()
        .hand(P0, &[TWIDDLE])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TWIDDLE,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    let s = option(&s, P0, 1);
    // Tap (0) rather than untap (1).
    let s = option(&s, P0, 0);
    assert!(s.object(bear).unwrap().tapped);
}

/// "Copy target instant or sorcery spell. You may choose new targets for
/// the copy."
#[test]
fn twincast_copies_a_bolt() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT, TWINCAST])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let bolt = spell_at(&s, 0);
    let mut s = cast(
        &s,
        P0,
        &TWINCAST,
        vec![Target::Object(bolt)],
        Payment::from_pool(),
    );
    while !s.stack.is_empty() || s.pending.is_some() {
        s = if matches!(s.pending, Some(Decision::EffectChoice { .. })) {
            choose_targets(&s, P0, vec![Target::Player(P1)])
        } else {
            resolve_top(&s)
        };
    }
    assert_eq!(s.player(P1).life, 14);
}

/// "You may tap or untap target artifact, creature, or land. Draw a card."
#[test]
fn twitch_untaps_a_land_and_draws() {
    let s = Scenario::new()
        .hand(P0, &[TWITCH])
        .battlefield_tapped(P0, &[ISLAND])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let island = s.find_on_battlefield(P0, &ISLAND).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TWITCH,
        vec![Target::Object(island)],
        Payment::from_pool(),
    ));
    let s = option(&s, P0, 1);
    let s = option(&s, P0, 1);
    assert!(!s.object(island).unwrap().tapped);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// "Creatures your opponents control get -2/-0 until end of turn. Draw a
/// card."
#[test]
fn uncomfortable_chill_weakens_opposing_creatures_and_draws() {
    let s = Scenario::new()
        .hand(P0, &[UNCOMFORTABLE_CHILL])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &UNCOMFORTABLE_CHILL,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(angel), s.toughness(angel)), (Some(2), Some(4)));
    assert_eq!(s.power(bear), Some(2));
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// "Enchanted creature gets +3/+3. At the beginning of the upkeep of
/// enchanted creature's controller, put a -1/-1 counter on that creature."
#[test]
fn unstable_mutation_pumps_then_shrinks_in_its_controllers_upkeep() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &UNSTABLE_MUTATION, P0, &BEAR_CUB)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(5), Some(5)));
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    assert_eq!(
        s.object(bear)
            .unwrap()
            .counter(&CounterKind::MinusOneMinusOne),
        1
    );
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(4), Some(4)));
}

/// "Return target spell or creature to its owner's hand."
#[test]
fn unsubstantiate_returns_a_spell_or_a_creature() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .hand(P0, &[UNSUBSTANTIATE])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let bolt = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&cast(
        &s,
        P0,
        &UNSUBSTANTIATE,
        vec![Target::Object(bolt)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P1, &LIGHTNING_BOLT).is_some());
    assert!(s.stack.is_empty());

    let s = Scenario::new()
        .hand(P0, &[UNSUBSTANTIATE])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &UNSUBSTANTIATE,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P1, &BEAR_CUB).is_some());
}

/// "Target creature gains flying until end of turn. Draw a card at the
/// beginning of the next turn's upkeep."
#[test]
fn updraft_gives_flying_and_draws_next_upkeep() {
    let s = Scenario::new()
        .hand(P0, &[UPDRAFT])
        .battlefield(P0, &[BEAR_CUB])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &UPDRAFT,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert!(s.has_keyword(bear, Keyword::Flying));
    assert_eq!(s.player(P0).hand.len(), 0);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert!(!s.has_keyword(bear, Keyword::Flying));
}

/// "{U}, {T}: Target player mills two cards."
#[test]
fn vedalken_entrancer_mills_two() {
    let s = Scenario::new()
        .battlefield(P0, &[VEDALKEN_ENTRANCER])
        .library(P1, &[FOREST, ISLAND, MOUNTAIN])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let entrancer = s.find_on_battlefield(P0, &VEDALKEN_ENTRANCER).unwrap();
    let i = ability_index(&s, entrancer, "mills two");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            entrancer,
            i,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).graveyard.len(), 2);
    assert_eq!(s.player(P1).library.len(), 1);
}

/// "{U}, {T}: Return target permanent you control to its owner's hand."
#[test]
fn vedalken_mastermind_returns_your_own_permanent() {
    let s = Scenario::new()
        .battlefield(P0, &[VEDALKEN_MASTERMIND, BEAR_CUB])
        .battlefield(P1, &[FOREST])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let mastermind = s.find_on_battlefield(P0, &VEDALKEN_MASTERMIND).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let i = ability_index(&s, mastermind, "Return target permanent");
    assert!(
        activate(
            &s,
            P0,
            mastermind,
            i,
            vec![Target::Object(forest)],
            Payment::from_pool()
        )
        .is_err(),
        "not an opponent's permanent"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            mastermind,
            i,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
}

/// "Flying. {2}{U}: Untap this creature."
#[test]
fn vigilant_drake_untaps_itself() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[VIGILANT_DRAKE])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let drake = s.find_on_battlefield(P0, &VIGILANT_DRAKE).unwrap();
    assert!(s.has_keyword(drake, Keyword::Flying));
    let i = ability_index(&s, drake, "Untap this creature");
    let s = resolve_top(&activate(&s, P0, drake, i, vec![], Payment::from_pool()).unwrap());
    assert!(!s.object(drake).unwrap().tapped);
}

/// "Draw a card. If a graveyard has twenty or more cards in it, draw three
/// cards instead."
#[test]
fn visions_of_beyond_draws_three_with_a_full_graveyard() {
    for (graveyard, drawn) in [(19, 1), (20, 3)] {
        let s = Scenario::new()
            .hand(P0, &[VISIONS_OF_BEYOND])
            .graveyard(P1, &vec![ISLAND; graveyard])
            .unknown_library(P0, 5)
            .mana(P0, ManaType::Blue, 1)
            .build();
        let s = resolve_top(&cast(
            &s,
            P0,
            &VISIONS_OF_BEYOND,
            vec![],
            Payment::from_pool(),
        ));
        assert_eq!(s.player(P0).hand.len(), drawn, "{graveyard} in a graveyard");
    }
}

/// Vizzerdrix and Vodalian Soldiers have no rules text.
#[test]
fn vizzerdrix_and_vodalian_soldiers_are_vanilla() {
    let s = Scenario::new()
        .battlefield(P0, &[VIZZERDRIX, VODALIAN_SOLDIERS])
        .build();
    let v = s.find_on_battlefield(P0, &VIZZERDRIX).unwrap();
    let soldiers = s.find_on_battlefield(P0, &VODALIAN_SOLDIERS).unwrap();
    assert_eq!((s.power(v), s.toughness(v)), (Some(6), Some(6)));
    assert_eq!(
        (s.power(soldiers), s.toughness(soldiers)),
        (Some(1), Some(2))
    );
}

/// "{T}: Add {C}. Spend this mana only to cast an instant or sorcery spell."
#[test]
fn vodalian_arcanist_makes_mana_for_instants_and_sorceries() {
    let s = Scenario::new()
        .battlefield(P0, &[VODALIAN_ARCANIST])
        .hand(P0, &[BEAR_CUB, TWITCH])
        .battlefield(P1, &[FOREST])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Green, 1)
        .build();
    let arcanist = s.find_on_battlefield(P0, &VODALIAN_ARCANIST).unwrap();
    let s =
        activate_for_mana(&s, P0, arcanist, 0, Payment::default(), ManaType::Colorless).unwrap();
    assert!(
        try_cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()).is_err(),
        "not for a creature spell"
    );
    let s = Scenario::new()
        .battlefield(P0, &[VODALIAN_ARCANIST])
        .hand(P0, &[TWITCH])
        .battlefield(P1, &[FOREST])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let arcanist = s.find_on_battlefield(P0, &VODALIAN_ARCANIST).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let s =
        activate_for_mana(&s, P0, arcanist, 0, Payment::default(), ManaType::Colorless).unwrap();
    let s = cast(
        &s,
        P0,
        &TWITCH,
        vec![Target::Object(forest)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 1);
}

/// "Return target nonland permanent to its owner's hand."
#[test]
fn void_snare_returns_a_nonland_permanent() {
    let s = Scenario::new()
        .hand(P0, &[VOID_SNARE])
        .battlefield(P1, &[BEAR_CUB, FOREST])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &VOID_SNARE,
            vec![Target::Object(forest)],
            Payment::from_pool()
        )
        .is_err(),
        "not a land"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &VOID_SNARE,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P1, &BEAR_CUB).is_some());
}

/// "{2}{U}, {T}: Put this creature and target creature on top of their
/// owners' libraries, then those players shuffle their libraries."
#[test]
fn void_stalker_shuffles_itself_and_a_creature_away() {
    let s = Scenario::new()
        .battlefield(P0, &[VOID_STALKER, GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB])
        .library(P0, &[ISLAND, ISLAND])
        .library(P1, &[FOREST, FOREST])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let stalker = s.find_on_battlefield(P0, &VOID_STALKER).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let i = ability_index(&s, stalker, "Put this creature");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            stalker,
            i,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(find_in_library(&s, P0, &VOID_STALKER).is_some());
    assert!(find_in_library(&s, P1, &BEAR_CUB).is_some());
    assert_eq!(s.player(P0).library.len(), 3);
    assert_eq!(s.player(P1).library.len(), 3);
    assert!(
        s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some(),
        "only the target and itself"
    );
}

/// "Destroy X target Mountains. Volcanic Eruption deals damage to each
/// creature and each player equal to the number of Mountains put into a
/// graveyard this way."
#[test]
fn volcanic_eruption_destroys_mountains_and_deals_that_much_damage() {
    let s = Scenario::new()
        .hand(P0, &[VOLCANIC_ERUPTION])
        .battlefield(P0, &[SERRA_ANGEL])
        .battlefield(P1, &[MOUNTAIN, MOUNTAIN, MOUNTAIN, BEAR_CUB])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let mountains = s.find_all_on_battlefield(P1, &MOUNTAIN);
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &VOLCANIC_ERUPTION,
        vec![Target::Object(mountains[0]), Target::Object(mountains[1])],
        2,
        Payment::from_pool(),
    ));
    assert_eq!(s.find_all_on_battlefield(P1, &MOUNTAIN).len(), 1);
    assert_eq!(s.player(P0).life, 18);
    assert_eq!(s.player(P1).life, 18);
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    assert_eq!(s.object(angel).unwrap().damage, 2);
}

/// "Creatures your opponents control get -1/-0. {1}{U}, Discard this card:
/// Look at the top two cards of your library. Put one of them into your
/// hand and the other into your graveyard."
#[test]
fn waker_of_waves_weakens_opponents_and_digs_from_hand() {
    let s = Scenario::new()
        .battlefield(P0, &[WAKER_OF_WAVES, GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(1), Some(2)));
    assert_eq!(s.power(mine), Some(2));

    let s = Scenario::new()
        .hand(P0, &[WAKER_OF_WAVES])
        .library(P0, &[OPT, ISLAND])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let waker = s.find_in_hand(P0, &WAKER_OF_WAVES).unwrap();
    let i = ability_index(&s, waker, "Discard this card");
    let s = resolve_top(&activate(&s, P0, waker, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_graveyard(P0, &WAKER_OF_WAVES).is_some());
    let opt = s.player(P0).library[0];
    let s = choose(&s, P0, vec![opt]);
    assert!(s.find_in_hand(P0, &OPT).is_some());
    assert!(s.find_in_graveyard(P0, &ISLAND).is_some());
}

/// Wall of Air: "Defender, flying"; Wall of Mist: "Defender".
#[test]
fn wall_of_air_and_wall_of_mist_are_defenders() {
    let s = Scenario::new()
        .battlefield(P0, &[WALL_OF_AIR, WALL_OF_MIST])
        .build();
    let air = s.find_on_battlefield(P0, &WALL_OF_AIR).unwrap();
    let mist = s.find_on_battlefield(P0, &WALL_OF_MIST).unwrap();
    assert!(s.has_keyword(air, Keyword::Defender) && s.has_keyword(air, Keyword::Flying));
    assert!(s.has_keyword(mist, Keyword::Defender) && !s.has_keyword(mist, Keyword::Flying));
}

/// "Defender. When this creature enters, scry 1."
#[test]
fn wall_of_runes_scries_on_entering() {
    let s = Scenario::new()
        .hand(P0, &[WALL_OF_RUNES])
        .library(P0, &[FOREST, ISLAND])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let s = resolve_top(&cast(&s, P0, &WALL_OF_RUNES, vec![], Payment::from_pool()));
    let wall = s.find_on_battlefield(P0, &WALL_OF_RUNES).unwrap();
    assert!(s.has_keyword(wall, Keyword::Defender));
    let s = resolve_top(&s);
    let top = s.player(P0).library[0];
    let s = choose(&s, P0, vec![top]);
    assert_eq!(bottom_of_library(&s, P0), Some(FOREST));
}

/// "Defender. {U}: This creature gets +1/+0 until end of turn."
#[test]
fn wall_of_water_pumps_its_power() {
    let s = Scenario::new()
        .battlefield(P0, &[WALL_OF_WATER])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let wall = s.find_on_battlefield(P0, &WALL_OF_WATER).unwrap();
    assert!(s.has_keyword(wall, Keyword::Defender));
    let i = ability_index(&s, wall, "+1/+0");
    let s = resolve_top(&activate(&s, P0, wall, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(wall), s.toughness(wall)), (Some(1), Some(5)));
}

/// "Defender. {2}{U}{U}: This creature gets +4/-4 until end of turn and can
/// attack this turn as though it didn't have defender."
#[test]
fn wall_of_wonder_attacks_as_a_five_one() {
    let s = Scenario::new()
        .battlefield(P0, &[WALL_OF_WONDER])
        .mana(P0, ManaType::Blue, 4)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let wall = s.find_on_battlefield(P0, &WALL_OF_WONDER).unwrap();
    let at_attack = |s: &GameState| {
        advance_until(s, |s| {
            matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
        })
    };
    assert!(declare_attack(&at_attack(&s), &[wall]).is_err(), "defender");
    let i = ability_index(&s, wall, "+4/-4");
    let s = resolve_top(&activate(&s, P0, wall, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(wall), s.toughness(wall)), (Some(5), Some(1)));
    let s = declare_attack(&at_attack(&s), &[wall]).unwrap();
    let s = advance_until(&s, |s| s.player(P1).life < 20);
    assert_eq!(s.player(P1).life, 15);
}

/// "Flying. Creature spells with flying you cast cost {1} less to cast."
#[test]
fn warden_of_evos_isle_discounts_flyers() {
    let s = Scenario::new()
        .battlefield(P0, &[WARDEN_OF_EVOS_ISLE])
        .hand(P0, &[WIND_DRAKE, WISHCOIN_CRAB])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let warden = s.find_on_battlefield(P0, &WARDEN_OF_EVOS_ISLE).unwrap();
    assert!(s.has_keyword(warden, Keyword::Flying));
    assert!(
        try_cast(&s, P0, &WISHCOIN_CRAB, vec![], Payment::from_pool()).is_err(),
        "no discount without flying"
    );
    let s = cast(&s, P0, &WIND_DRAKE, vec![], Payment::from_pool());
    assert_eq!(s.player(P0).mana_pool.units.len(), 1, "paid {{1}}{{U}}");
}

/// Water Elemental and Wishcoin Crab have no rules text.
#[test]
fn water_elemental_and_wishcoin_crab_are_vanilla() {
    let s = Scenario::new()
        .battlefield(P0, &[WATER_ELEMENTAL, WISHCOIN_CRAB])
        .build();
    let elemental = s.find_on_battlefield(P0, &WATER_ELEMENTAL).unwrap();
    let crab = s.find_on_battlefield(P0, &WISHCOIN_CRAB).unwrap();
    assert_eq!(
        (s.power(elemental), s.toughness(elemental)),
        (Some(5), Some(4))
    );
    assert_eq!((s.power(crab), s.toughness(crab)), (Some(2), Some(5)));
}

/// "{U}: This creature gets +1/-1 until end of turn. {U}: This creature
/// gets -1/+1 until end of turn."
#[test]
fn water_servant_shifts_power_and_toughness_both_ways() {
    let s = Scenario::new()
        .battlefield(P0, &[WATER_SERVANT])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let servant = s.find_on_battlefield(P0, &WATER_SERVANT).unwrap();
    let up = ability_index(&s, servant, "+1/-1");
    let down = ability_index(&s, servant, "-1/+1");
    let s = resolve_top(&activate(&s, P0, servant, up, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(servant), s.toughness(servant)), (Some(4), Some(3)));
    let s = resolve_top(&activate(&s, P0, servant, down, vec![], Payment::from_pool()).unwrap());
    let s = resolve_top(&s);
    assert_eq!((s.power(servant), s.toughness(servant)), (Some(3), Some(4)));
}

/// "{U}: This creature gets +1/-1 until end of turn."
#[test]
fn watercourser_trades_toughness_for_power() {
    let s = Scenario::new()
        .battlefield(P0, &[WATERCOURSER])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let courser = s.find_on_battlefield(P0, &WATERCOURSER).unwrap();
    let i = ability_index(&s, courser, "+1/-1");
    let s = resolve_top(&activate(&s, P0, courser, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(courser), s.toughness(courser)), (Some(3), Some(2)));
}

/// "Whenever a creature you control with flying enters, this creature gets
/// +1/+1 until end of turn."
#[test]
fn waterkin_shaman_grows_when_a_flyer_enters() {
    let s = Scenario::new()
        .battlefield(P0, &[WATERKIN_SHAMAN])
        .hand(P0, &[WIND_DRAKE, WISHCOIN_CRAB])
        .mana(P0, ManaType::Blue, 7)
        .build();
    let shaman = s.find_on_battlefield(P0, &WATERKIN_SHAMAN).unwrap();
    let s = resolve_top(&cast(&s, P0, &WISHCOIN_CRAB, vec![], Payment::from_pool()));
    assert!(
        s.stack.is_empty(),
        "no trigger for a creature without flying"
    );
    let s = resolve_top(&cast(&s, P0, &WIND_DRAKE, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    assert_eq!((s.power(shaman), s.toughness(shaman)), (Some(3), Some(2)));
}

/// "Enchant creature. When this Aura enters, tap enchanted creature.
/// Enchanted creature doesn't untap during its controller's untap step."
#[test]
fn waterknot_taps_and_locks_a_creature() {
    let s = Scenario::new()
        .hand(P0, &[WATERKNOT])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Blue, 3)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &WATERKNOT,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(is_tapped(&s, bear));
    let s = advance_until(&s, at_step(2, Step::Upkeep));
    assert!(is_tapped(&s, bear), "stays tapped through its untap step");
}

/// "Draw two cards."
#[test]
fn weave_fate_draws_two() {
    let s = Scenario::new()
        .hand(P0, &[WEAVE_FATE])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = resolve_top(&cast(&s, P0, &WEAVE_FATE, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).hand.len(), 2);
}

/// "Flying. This creature can block only creatures with flying."
#[test]
fn welkin_tern_blocks_only_flyers() {
    let s = Scenario::new().battlefield(P0, &[WELKIN_TERN]).build();
    let tern = s.find_on_battlefield(P0, &WELKIN_TERN).unwrap();
    assert!(s.has_keyword(tern, Keyword::Flying));
    assert_eq!(blocks_bear_and_flyer(&WELKIN_TERN), (false, true));
}

/// "When this creature enters, create two 1/1 colorless Thopter artifact
/// creature tokens with flying. Tap two untapped artifacts you control:
/// Target creature can't be blocked this turn."
#[test]
fn whirler_rogue_makes_thopters_and_tapping_them_makes_a_creature_unblockable() {
    let s = Scenario::new()
        .hand(P0, &[WHIRLER_ROGUE])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = resolve_top(&cast(&s, P0, &WHIRLER_ROGUE, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    let thopters: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.is_token && o.card.name == "Thopter Token")
        .map(|o| o.id)
        .collect();
    assert_eq!(thopters.len(), 2);
    assert!(s.has_keyword(thopters[0], Keyword::Flying));
    let rogue = s.find_on_battlefield(P0, &WHIRLER_ROGUE).unwrap();
    let i = ability_index(&s, rogue, "can't be blocked");
    // Tapping artifacts for a cost isn't a {T} cost: the new Thopters can
    // pay it (rule 302.6).
    let s = resolve_top(
        &activate(
            &s,
            P0,
            rogue,
            i,
            vec![Target::Object(rogue)],
            Payment {
                additional: vec![AdditionalCost::Tap(thopters.clone())],
                ..Payment::default()
            },
        )
        .unwrap(),
    );
    assert!(thopters.iter().all(|t| s.object(*t).unwrap().tapped));
    assert!(s.cant_be_blocked(rogue));
}

/// "Flying. {T}: Target creature gains flying until end of turn."
#[test]
fn wind_dancer_gives_flying() {
    let s = Scenario::new()
        .battlefield(P0, &[WIND_DANCER, BEAR_CUB])
        .build();
    let dancer = s.find_on_battlefield(P0, &WIND_DANCER).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(s.has_keyword(dancer, Keyword::Flying));
    let i = ability_index(&s, dancer, "gains flying");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            dancer,
            i,
            vec![Target::Object(bear)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(s.has_keyword(bear, Keyword::Flying));
}

/// Wind Drake, Zephyr Sprite: "Flying"; Wind Spirit: "Flying, menace";
/// Zephyr Falcon: "Flying, vigilance".
#[test]
fn wind_and_zephyr_flyers_have_their_keywords() {
    let s = Scenario::new()
        .battlefield(P0, &[WIND_DRAKE, ZEPHYR_SPRITE, WIND_SPIRIT, ZEPHYR_FALCON])
        .build();
    let id = |card: &OracleId| s.find_on_battlefield(P0, card).unwrap();
    for card in [WIND_DRAKE, ZEPHYR_SPRITE, WIND_SPIRIT, ZEPHYR_FALCON] {
        assert!(s.has_keyword(id(&card), Keyword::Flying));
    }
    assert!(s.has_keyword(id(&WIND_SPIRIT), Keyword::Menace));
    assert!(s.has_keyword(id(&ZEPHYR_FALCON), Keyword::Vigilance));
    assert!(!s.has_keyword(id(&WIND_DRAKE), Keyword::Vigilance));
}

/// "Flying. Whenever a creature with flying attacks, you may draw a card."
#[test]
fn windreader_sphinx_may_draw_for_each_attacking_flyer() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[WINDREADER_SPHINX, ZEPHYR_SPRITE, BEAR_CUB])
        .unknown_library(P0, 5)
        .build();
    let sphinx = s.find_on_battlefield(P0, &WINDREADER_SPHINX).unwrap();
    let sprite = s.find_on_battlefield(P0, &ZEPHYR_SPRITE).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = attack(&s, P0, &[sphinx, sprite, bear], P1);
    assert_eq!(s.stack.len(), 2, "one trigger per attacking flyer");
    let s = option(&resolve_top(&s), P0, 1);
    let s = option(&resolve_top(&s), P0, 0);
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// "This spell costs {1} less to cast if you control a creature with
/// flying. Draw two cards."
#[test]
fn winged_words_costs_less_with_a_flyer() {
    let s = Scenario::new()
        .hand(P0, &[WINGED_WORDS])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Blue, 2)
        .build();
    assert!(
        try_cast(&s, P0, &WINGED_WORDS, vec![], Payment::from_pool()).is_err(),
        "full price without a flyer"
    );
    let s = Scenario::new()
        .hand(P0, &[WINGED_WORDS])
        .battlefield(P0, &[ZEPHYR_SPRITE])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &WINGED_WORDS, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).hand.len(), 2);
}

/// "Target opponent reveals their hand. You draw a card for each Forest and
/// green card in it."
#[test]
fn withering_gaze_draws_for_forests_and_green_cards() {
    let s = Scenario::new()
        .hand(P0, &[WITHERING_GAZE])
        .hand(P1, &[FOREST, BEAR_CUB, ISLAND, LIGHTNING_BOLT])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &WITHERING_GAZE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), 2);
}

/// "When this enchantment enters, tap all red creatures. Red creatures
/// don't untap during their controllers' untap steps."
#[test]
fn wrath_of_marit_lage_taps_and_locks_red_creatures() {
    let s = Scenario::new()
        .hand(P0, &[WRATH_OF_MARIT_LAGE])
        .battlefield(P1, &[GOBLIN_PIKER, BEAR_CUB])
        .mana(P0, ManaType::Blue, 5)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let piker = s.find_on_battlefield(P1, &GOBLIN_PIKER).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &WRATH_OF_MARIT_LAGE,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(is_tapped(&s, piker));
    assert!(!is_tapped(&s, bear), "not red");
    let s = advance_until(&s, at_step(2, Step::Upkeep));
    assert!(is_tapped(&s, piker), "stays tapped through its untap step");
}

/// "Flying. When this creature enters, you may search your library and/or
/// graveyard for a card named Mu Yanling, Celestial Wind, reveal it, and
/// put it into your hand. If you search your library this way, shuffle."
#[test]
fn yanlings_harbinger_may_fetch_mu_yanling() {
    let s = Scenario::new()
        .hand(P0, &[YANLINGS_HARBINGER])
        .library(P0, &[ISLAND, MU_YANLING_CELESTIAL_WIND, ISLAND])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &YANLINGS_HARBINGER,
        vec![],
        Payment::from_pool(),
    ));
    let harbinger = s.find_on_battlefield(P0, &YANLINGS_HARBINGER).unwrap();
    assert!(s.has_keyword(harbinger, Keyword::Flying));
    let s = resolve_top(&s);
    let s = option(&option(&s, P0, 1), P0, 0); // yes; the library
    let mu = find_in_library(&s, P0, &MU_YANLING_CELESTIAL_WIND).unwrap();
    let s = choose(&s, P0, vec![mu]);
    assert!(s.find_in_hand(P0, &MU_YANLING_CELESTIAL_WIND).is_some());
    assert_eq!(s.player(P0).library.len(), 2);
}

/// "When this creature enters, return another creature you control to its
/// owner's hand."
#[test]
fn yaroks_wavecrasher_returns_another_creature_you_control() {
    let s = Scenario::new()
        .hand(P0, &[YAROKS_WAVECRASHER])
        .battlefield(P0, &[BEAR_CUB, ZEPHYR_SPRITE])
        .battlefield(P1, &[GOBLIN_PIKER])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &YAROKS_WAVECRASHER,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let wavecrasher = s.find_on_battlefield(P0, &YAROKS_WAVECRASHER).unwrap();
    let piker = s.find_on_battlefield(P1, &GOBLIN_PIKER).unwrap();
    for not_allowed in [wavecrasher, piker] {
        assert!(
            apply(
                &s,
                GameAction::ChooseObjects {
                    player: P0,
                    objects: vec![not_allowed],
                },
                &ApplyFlags::NONE,
            )
            .is_err(),
            "another creature you control"
        );
    }
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = choose(&s, P0, vec![bear]);
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert!(s.find_on_battlefield(P0, &ZEPHYR_SPRITE).is_some());
}

/// "{1}{U}: Target creature gains flying until end of turn."
#[test]
fn zephyr_charge_gives_flying() {
    let s = Scenario::new()
        .battlefield(P0, &[ZEPHYR_CHARGE, BEAR_CUB])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let charge = s.find_on_battlefield(P0, &ZEPHYR_CHARGE).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let i = ability_index(&s, charge, "gains flying");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            charge,
            i,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.has_keyword(bear, Keyword::Flying));
}

/// "This spell costs {2}{U} less to cast if you've cast an instant or
/// sorcery spell this turn. Flying. Prowess. When this creature enters,
/// scry 2."
#[test]
fn stormwing_entity_costs_less_after_an_instant_and_scries_two() {
    let s = Scenario::new()
        .hand(P0, &[STORMWING_ENTITY, LIGHTNING_BOLT])
        .library(P0, &[ISLAND, FOREST, SWAMP])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    assert!(
        try_cast(&s, P0, &STORMWING_ENTITY, vec![], Payment::from_pool()).is_err(),
        "full price without an instant cast"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&cast(
        &s,
        P0,
        &STORMWING_ENTITY,
        vec![],
        Payment::from_pool(),
    ));
    let entity = s.find_on_battlefield(P0, &STORMWING_ENTITY).unwrap();
    assert!(s.has_keyword(entity, Keyword::Flying));
    let s = resolve_top(&s);
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { looked },
            ..
        }) => assert_eq!(looked.len(), 2),
        other => panic!("expected a scry, got {other:?}"),
    }
}

/// "Enchant creature. When this Aura enters, draw a card. Enchanted
/// creature has flying. Enchanted creature can block only creatures with
/// flying."
#[test]
fn stratus_walk_draws_and_makes_a_flyer_that_blocks_only_flyers() {
    let s = Scenario::new()
        .hand(P0, &[STRATUS_WALK])
        .battlefield(P0, &[SAVANNAH_LIONS])
        .library(P0, &[ISLAND])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &STRATUS_WALK,
        vec![Target::Object(lions)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    assert!(s.has_keyword(lions, Keyword::Flying));

    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SAVANNAH_LIONS])
        .attached(P0, &STRATUS_WALK, P0, &SAVANNAH_LIONS)
        .battlefield(P1, &[BEAR_CUB, AIR_ELEMENTAL])
        .active_player(P1)
        .build();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let air = s.find_on_battlefield(P1, &AIR_ELEMENTAL).unwrap();
    let s = attack(&s, P1, &[bear, air], P0);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let blocks = |attacker| {
        apply(
            &s,
            GameAction::declare_blockers(
                P0,
                vec![BlockDeclaration {
                    blocker: lions,
                    attacker,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
        .is_ok()
    };
    assert!(!blocks(bear));
    assert!(blocks(air));
}

/// "Choose one or more — • Counter target spell. • Counter target activated
/// or triggered ability. • Return target nonland permanent to its owner's
/// hand. • Create a token that's a copy of target creature you control. •
/// Target player draws a card."
#[test]
fn sublime_epiphany_counters_bounces_copies_and_draws() {
    let s = Scenario::new()
        .hand(P0, &[SUBLIME_EPIPHANY])
        .hand(P1, &[LIGHTNING_BOLT])
        .battlefield(P0, &[SERRA_ANGEL])
        .battlefield(P1, &[BEAR_CUB])
        .library(P0, &[ISLAND])
        .mana(P0, ManaType::Blue, 6)
        .mana(P1, ManaType::Red, 1)
        .active_player(P1)
        .build();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let s = act(&s, GameAction::pass(P1));
    let bolt = spell_at(&s, 0);
    let card = s.find_in_hand(P0, &SUBLIME_EPIPHANY).unwrap();
    let s = act(
        &s,
        GameAction::cast(P0, card)
            .targets(vec![
                Target::Object(bolt),
                Target::Object(bear),
                Target::Object(angel),
                Target::Player(P0),
            ])
            .modes(vec![0, 2, 3, 4])
            .payment(Payment::from_pool())
            .build(),
    );
    let s = resolve_top(&s);
    assert!(s.stack.is_empty(), "Bolt countered");
    assert_eq!(s.player(P0).life, 20);
    assert!(s.find_in_hand(P1, &BEAR_CUB).is_some());
    assert_eq!(angel_tokens(&s).len(), 1);
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
}

/// "Counter target activated or triggered ability" (with Tale's End's
/// "... or legendary spell" covered below).
#[test]
fn sublime_epiphany_counters_a_triggered_ability() {
    let s = Scenario::new()
        .hand(P0, &[SUBLIME_EPIPHANY])
        .hand(P1, &[ASPIRING_AERONAUT])
        .mana(P0, ManaType::Blue, 6)
        .mana(P1, ManaType::Blue, 4)
        .active_player(P1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P1,
        &ASPIRING_AERONAUT,
        vec![],
        Payment::from_pool(),
    ));
    let s = act(&s, GameAction::pass(P1));
    let trigger = s.stack[0].ability_id.unwrap();
    let card = s.find_in_hand(P0, &SUBLIME_EPIPHANY).unwrap();
    let s = act(
        &s,
        GameAction::cast(P0, card)
            .targets(vec![Target::Object(trigger)])
            .modes(vec![1])
            .payment(Payment::from_pool())
            .build(),
    );
    let s = resolve_top(&s);
    assert!(s.stack.is_empty());
    assert_eq!(thopters(&s, P1), 0);
}

/// "At the beginning of your upkeep, sacrifice this enchantment unless you
/// pay {U}{U}. Blue creatures get +1/+1."
#[test]
fn sunken_city_pumps_blue_creatures_and_costs_upkeep() {
    let start = || {
        Scenario::new()
            .battlefield(P0, &[SUNKEN_CITY, AIR_ELEMENTAL, ISLAND, ISLAND])
            .battlefield(P1, &[BEAR_CUB, AIR_ELEMENTAL])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .active_player(P1)
            .turn(2)
            .step(Step::End)
            .build()
    };
    let s = start();
    let air = s.find_on_battlefield(P0, &AIR_ELEMENTAL).unwrap();
    let theirs = s.find_on_battlefield(P1, &AIR_ELEMENTAL).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert_eq!(s.power(air), Some(5));
    assert_eq!(s.power(theirs), Some(5), "every player's blue creatures");
    assert_eq!(s.power(bear), Some(2));
    let at_upkeep = |s: &GameState| {
        advance_until(s, |s| {
            matches!(
                s.pending,
                Some(Decision::EffectChoice {
                    choice: EffectChoice::PayCost { .. },
                    ..
                })
            )
        })
    };
    let s = at_upkeep(&start());
    let islands: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Island")
        .map(|o| o.id)
        .collect();
    let paid = pay(&s, P0, Some(Payment::tap(&islands)));
    assert!(paid.find_on_battlefield(P0, &SUNKEN_CITY).is_some());
    let declined = pay(&s, P0, None);
    assert!(declined.find_in_graveyard(P0, &SUNKEN_CITY).is_some());
}

/// "At the beginning of each player's upkeep, that player returns a
/// creature they control to its owner's hand."
#[test]
fn sunken_hope_makes_the_active_player_return_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[SUNKEN_HOPE, AIR_ELEMENTAL])
        .battlefield(P1, &[BEAR_CUB, SAVANNAH_LIONS])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .step(Step::End)
        .build();
    let s = advance_until(&s, |s| {
        matches!(
            s.pending,
            Some(Decision::EffectChoice {
                choice: EffectChoice::ChooseObjects { .. },
                ..
            })
        )
    });
    assert_eq!(s.turn.active_player, P1);
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = choose(&s, P1, vec![bear]);
    assert!(s.find_in_hand(P1, &BEAR_CUB).is_some());
    assert!(s.find_on_battlefield(P1, &SAVANNAH_LIONS).is_some());
    assert!(s.find_on_battlefield(P0, &AIR_ELEMENTAL).is_some());
}

/// "Flying. Other Spirits you control get +1/+1."
#[test]
fn supreme_phantom_pumps_other_spirits() {
    let s = Scenario::new()
        .battlefield(P0, &[SUPREME_PHANTOM, SUPREME_PHANTOM, BEAR_CUB])
        .battlefield(P1, &[SUPREME_PHANTOM])
        .build();
    let mine = s.find_all_on_battlefield(P0, &SUPREME_PHANTOM);
    let theirs = s.find_on_battlefield(P1, &SUPREME_PHANTOM).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(s.has_keyword(mine[0], Keyword::Flying));
    assert_eq!((s.power(mine[0]), s.toughness(mine[0])), (Some(2), Some(4)));
    assert_eq!((s.power(theirs), s.toughness(theirs)), (Some(1), Some(3)));
    assert_eq!(s.power(bear), Some(2));
}

/// "This creature can't be blocked by green creatures. Whenever this
/// creature deals damage to an opponent, you may draw a card. If you do,
/// discard a card. {1}{U}: This creature gets +2/-2 until end of turn."
#[test]
fn surge_mare_evades_green_pumps_and_loots_on_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[SURGE_MARE, ISLAND, ISLAND])
        .battlefield(P1, &[BEAR_CUB, SAVANNAH_LIONS])
        .library(P0, &[FOREST])
        .hand(P0, &[SWAMP])
        .build();
    let mare = s.find_on_battlefield(P0, &SURGE_MARE).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let index = ability_index(&s, mare, "+2/-2");
    let islands: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.name == "Island")
        .map(|o| o.id)
        .collect();
    let s = resolve_top(&activate(&s, P0, mare, index, vec![], Payment::tap(&islands)).unwrap());
    assert_eq!((s.power(mare), s.toughness(mare)), (Some(2), Some(3)));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[mare], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let try_block = |blocker| {
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker,
                    attacker: mare,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(try_block(bear).is_err(), "green can't block it");
    assert!(try_block(lions).is_ok());
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    });
    assert_eq!(s.player(P1).life, 18);
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    let swamp = s.find_in_hand(P0, &SWAMP).unwrap();
    let s = choose(&s, P0, vec![swamp]);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert!(s.find_in_graveyard(P0, &SWAMP).is_some());
}

/// "Counter target activated ability, triggered ability, or legendary
/// spell."
#[test]
fn tales_end_counters_a_legendary_spell_but_not_a_nonlegendary_one() {
    let s = Scenario::new()
        .hand(P0, &[TALES_END])
        .hand(P1, &[TALRAND_SKY_SUMMONER, LIGHTNING_BOLT])
        .mana(P0, ManaType::Blue, 2)
        .mana(P1, ManaType::Blue, 4)
        .mana(P1, ManaType::Red, 1)
        .active_player(P1)
        .build();
    let talrand = cast(&s, P1, &TALRAND_SKY_SUMMONER, vec![], Payment::from_pool());
    let talrand = act(&talrand, GameAction::pass(P1));
    let spell = spell_at(&talrand, 0);
    let t = resolve_top(&cast(
        &talrand,
        P0,
        &TALES_END,
        vec![Target::Object(spell)],
        Payment::from_pool(),
    ));
    assert!(t.stack.is_empty());
    assert!(t.find_in_graveyard(P1, &TALRAND_SKY_SUMMONER).is_some());

    let bolt = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let bolt = act(&bolt, GameAction::pass(P1));
    let spell = spell_at(&bolt, 0);
    assert!(
        try_cast(
            &bolt,
            P0,
            &TALES_END,
            vec![Target::Object(spell)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// "Target opponent reveals the top seven cards of their library. You may
/// cast an instant or sorcery spell from among them without paying its mana
/// cost. Then that player puts the rest into their graveyard."
#[test]
fn talent_of_the_telepath_casts_one_revealed_spell_and_mills_the_rest() {
    let s = Scenario::new()
        .hand(P0, &[TALENT_OF_THE_TELEPATH])
        .library(
            P1,
            &[
                FOREST, DIVINATION, BEAR_CUB, OPT, SWAMP, ISLAND, FOREST, SHOCK,
            ],
        )
        .library(P0, &[ISLAND, ISLAND])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TALENT_OF_THE_TELEPATH,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::CastAnyOf { cards, .. },
            ..
        }) => assert_eq!(cards.len(), 2, "Divination and Opt, not Shock"),
        other => panic!("expected CastAnyOf, got {other:?}"),
    }
    let divination = find_in_library(&s, P1, &DIVINATION).unwrap();
    let s = cast_from(&s, P0, divination, vec![], free()).unwrap();
    // Only one without spell mastery: the rest go to the graveyard.
    assert!(find_in_library(&s, P1, &OPT).is_none());
    assert!(s.find_in_graveyard(P1, &OPT).is_some());
    assert_eq!(s.player(P1).graveyard.len(), 6);
    assert_eq!(top_of_library(&s, P1), Some(SHOCK));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 2, "Divination resolved");
}

/// Spell mastery: "you may cast up to two instant and/or sorcery spells
/// from among the revealed cards instead of one."
#[test]
fn talent_of_the_telepath_casts_two_with_spell_mastery() {
    let s = Scenario::new()
        .hand(P0, &[TALENT_OF_THE_TELEPATH])
        .graveyard(P0, &[OPT, SHOCK])
        .library(
            P1,
            &[FOREST, DIVINATION, BEAR_CUB, OPT, SWAMP, ISLAND, FOREST],
        )
        .library(P0, &[ISLAND, ISLAND, ISLAND])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TALENT_OF_THE_TELEPATH,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let divination = find_in_library(&s, P1, &DIVINATION).unwrap();
    let s = cast_from(&s, P0, divination, vec![], free()).unwrap();
    let opt = find_in_library(&s, P1, &OPT).expect("a second spell may be cast");
    let s = cast_from(&s, P0, opt, vec![], free()).unwrap();
    assert_eq!(s.stack.len(), 2);
    assert_eq!(s.player(P1).graveyard.len(), 5);
    assert!(s.player(P1).library.is_empty());
}

/// "Create two 2/2 blue Drake creature tokens with flying."
#[test]
fn talrands_invocation_makes_two_drakes() {
    let s = Scenario::new()
        .hand(P0, &[TALRANDS_INVOCATION])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TALRANDS_INVOCATION,
        vec![],
        Payment::from_pool(),
    ));
    let drakes = drakes(&s, P0);
    assert_eq!(drakes.len(), 2);
    assert!(s.has_keyword(drakes[0], Keyword::Flying));
    assert_eq!(
        (s.power(drakes[0]), s.toughness(drakes[0])),
        (Some(2), Some(2))
    );
}

fn drakes(s: &GameState, p: PlayerId) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == p && o.card.is_token && o.card.name == "Drake Token")
        .map(|o| o.id)
        .collect()
}

/// "Whenever you cast an instant or sorcery spell, create a 2/2 blue Drake
/// creature token with flying."
#[test]
fn talrand_makes_a_drake_for_each_instant_or_sorcery() {
    let s = Scenario::new()
        .battlefield(P0, &[TALRAND_SKY_SUMMONER])
        .hand(P0, &[LIGHTNING_BOLT, BEAR_CUB])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 2)
        .build();
    // The trigger resolves first, then the Bolt.
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    )));
    assert_eq!(drakes(&s, P0).len(), 1);
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &BEAR_CUB,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(drakes(&s, P0).len(), 1, "not for a creature spell");
}

/// "If you would draw a card except the first one you draw in each of your
/// draw steps, draw two cards instead."
#[test]
fn teferis_ageless_insight_doubles_draws_but_the_first_in_the_draw_step() {
    let s = Scenario::new()
        .battlefield(P0, &[TEFERIS_AGELESS_INSIGHT])
        .hand(P0, &[OPT])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .active_player(P1)
        .turn(2)
        .step(Step::End)
        .build();
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Draw && s.priority.is_some()
    });
    assert_eq!(s.player(P0).hand.len(), 2, "the draw step's draw is single");
    let s = Scenario::new()
        .battlefield(P0, &[TEFERIS_AGELESS_INSIGHT])
        .hand(P0, &[OPT])
        .unknown_library(P0, 10)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let s = resolve_top(&cast(&s, P0, &OPT, vec![], Payment::from_pool()));
    let s = keep_all(&s);
    assert_eq!(s.player(P0).hand.len(), 2, "Opt's draw is doubled");
}

/// "{1}{U}, {T}: Draw a card, then discard a card."
#[test]
fn teferis_protege_loots() {
    let s = Scenario::new()
        .battlefield(P0, &[TEFERIS_PROTEGE])
        .hand(P0, &[SWAMP])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let protege = s.find_on_battlefield(P0, &TEFERIS_PROTEGE).unwrap();
    let index = ability_index(&s, protege, "Draw a card");
    let s = resolve_top(&activate(&s, P0, protege, index, vec![], Payment::from_pool()).unwrap());
    let swamp = s.find_in_hand(P0, &SWAMP).unwrap();
    let s = choose(&s, P0, vec![swamp]);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert!(s.find_in_graveyard(P0, &SWAMP).is_some());
    assert!(s.object(protege).unwrap().tapped);
}

/// "When this enchantment enters, draw a card, then discard a card.
/// Whenever you draw a card, target opponent mills two cards."
#[test]
fn teferis_tutelage_loots_and_mills_two_per_draw() {
    let s = Scenario::new()
        .hand(P0, &[TEFERIS_TUTELAGE, SWAMP])
        .library(P0, &[FOREST, ISLAND])
        .unknown_library(P1, 10)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TEFERIS_TUTELAGE,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    // The draw triggers the mill; the discard comes first.
    let swamp = s.find_in_hand(P0, &SWAMP).unwrap();
    let s = choose(&s, P0, vec![swamp]);
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).graveyard.len(), 2);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// "Flash. When this creature enters, you may search your library and/or
/// graveyard for a card named Teferi, Timeless Voyager, reveal it, and put
/// it into your hand."
#[test]
fn teferis_wavecaster_fetches_teferi_timeless_voyager() {
    let s = Scenario::new()
        .hand(P0, &[TEFERIS_WAVECASTER])
        .library(P0, &[TEFERI_TIMELESS_VOYAGER, ISLAND])
        .mana(P0, ManaType::Blue, 5)
        .active_player(P1)
        .build();
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&cast(
        &s,
        P0,
        &TEFERIS_WAVECASTER,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let s = option(&option(&s, P0, 1), P0, 0); // yes; the library
    let teferi = find_in_library(&s, P0, &TEFERI_TIMELESS_VOYAGER).unwrap();
    let s = choose(&s, P0, vec![teferi]);
    assert!(s.find_in_hand(P0, &TEFERI_TIMELESS_VOYAGER).is_some());
}

/// "Look at the top three cards of your library. Put one of those cards
/// into your hand, one on top of your library, and one on the bottom of
/// your library."
#[test]
fn telling_time_puts_one_in_hand_one_on_top_and_one_on_the_bottom() {
    let s = Scenario::new()
        .hand(P0, &[TELLING_TIME])
        .library(P0, &[FOREST, ISLAND, SWAMP, MOUNTAIN, PLAINS])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &TELLING_TIME, vec![], Payment::from_pool()));
    let island = find_in_library(&s, P0, &ISLAND).unwrap();
    let s = choose(&s, P0, vec![island]);
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    let swamp = find_in_library(&s, P0, &SWAMP).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![find_in_library(&s, P0, &MOUNTAIN).unwrap()],
            },
            &ApplyFlags::NONE,
        )
        .is_err(),
        "only the looked-at cards"
    );
    let s = choose(&s, P0, vec![swamp]);
    assert_eq!(top_of_library(&s, P0), Some(SWAMP));
    assert_eq!(bottom_of_library(&s, P0), Some(FOREST));
    assert_eq!(s.player(P0).library.len(), 4);
}

/// "{U}{U}{U}, {T}: Return target permanent to its owner's hand."
#[test]
fn temporal_adept_bounces_a_permanent() {
    let s = Scenario::new()
        .battlefield(P0, &[TEMPORAL_ADEPT])
        .battlefield(P1, &[FOREST])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let adept = s.find_on_battlefield(P0, &TEMPORAL_ADEPT).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let index = ability_index(&s, adept, "Return target permanent");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            adept,
            index,
            vec![Target::Object(forest)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_in_hand(P1, &FOREST).is_some());
}

/// "+1: Create a 1/1 colorless Thopter artifact creature token with flying.
/// 0: Draw a card. If you control three or more artifacts, draw two cards
/// instead."
#[test]
fn tezzeret_artifice_master_makes_thopters_and_draws() {
    let s = Scenario::new()
        .battlefield(P0, &[TEZZERET_ARTIFICE_MASTER])
        .unknown_library(P0, 5)
        .build();
    let tezzeret = s
        .find_on_battlefield(P0, &TEZZERET_ARTIFICE_MASTER)
        .unwrap();
    let plus = ability_index(&s, tezzeret, "+1:");
    let t = resolve_top(&activate(&s, P0, tezzeret, plus, vec![], Payment::default()).unwrap());
    assert_eq!(thopters(&t, P0), 1);
    let zero = ability_index(&s, tezzeret, "0: Draw");
    let t = resolve_top(&activate(&s, P0, tezzeret, zero, vec![], Payment::default()).unwrap());
    assert_eq!(t.player(P0).hand.len(), 1);

    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                TEZZERET_ARTIFICE_MASTER,
                REQUIEM_MONOLITH,
                REQUIEM_MONOLITH,
                REQUIEM_MONOLITH,
            ],
        )
        .unknown_library(P0, 5)
        .build();
    let tezzeret = s
        .find_on_battlefield(P0, &TEZZERET_ARTIFICE_MASTER)
        .unwrap();
    let s = resolve_top(&activate(&s, P0, tezzeret, zero, vec![], Payment::default()).unwrap());
    assert_eq!(s.player(P0).hand.len(), 2);
}

/// "−9: You get an emblem with "At the beginning of your end step, search
/// your library for a permanent card, put it onto the battlefield, then
/// shuffle.""
#[test]
fn tezzeret_artifice_masters_emblem_fetches_a_permanent_each_end_step() {
    let s = Scenario::new()
        .battlefield(P0, &[TEZZERET_ARTIFICE_MASTER])
        .counters(P0, &TEZZERET_ARTIFICE_MASTER, CounterKind::Loyalty, 4)
        .library(P0, &[OPT, SERRA_ANGEL])
        .build();
    let tezzeret = s
        .find_on_battlefield(P0, &TEZZERET_ARTIFICE_MASTER)
        .unwrap();
    let minus = ability_index(&s, tezzeret, "emblem");
    let s = resolve_top(&activate(&s, P0, tezzeret, minus, vec![], Payment::default()).unwrap());
    assert!(s.find_in_graveyard(P0, &TEZZERET_ARTIFICE_MASTER).is_some());
    let s = advance_until(&s, |s| s.pending.is_some() && s.turn.step == Step::End);
    let opt = find_in_library(&s, P0, &OPT).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![opt],
            },
            &ApplyFlags::NONE,
        )
        .is_err(),
        "only a permanent card"
    );
    let angel = find_in_library(&s, P0, &SERRA_ANGEL).unwrap();
    let s = choose(&s, P0, vec![angel]);
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
}

/// "Flying. Whenever this creature deals damage to an opponent, draw a
/// card."
#[test]
fn thieving_magpie_draws_when_it_hits_an_opponent() {
    let s = Scenario::new()
        .battlefield(P0, &[THIEVING_MAGPIE])
        .library(P0, &[ISLAND])
        .build();
    let magpie = s.find_on_battlefield(P0, &THIEVING_MAGPIE).unwrap();
    assert!(s.has_keyword(magpie, Keyword::Flying));
    let s = resolve_top(&hit_unblocked(&s, magpie));
    assert_eq!(s.player(P1).life, 19);
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
}

/// "At the beginning of your upkeep, if you control an artifact, create a
/// 1/1 colorless Thopter artifact creature token with flying. Whenever one
/// or more artifact creatures you control deal combat damage to a player,
/// draw a card."
#[test]
fn thopter_spy_network_makes_thopters_with_an_artifact() {
    let start = |artifact: bool| {
        let mut b = Scenario::new()
            .battlefield(P0, &[THOPTER_SPY_NETWORK])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .active_player(P1)
            .turn(2)
            .step(Step::End);
        if artifact {
            b = b.battlefield(P0, &[REQUIEM_MONOLITH]);
        }
        let s = b.build();
        advance_until(&s, |s| {
            s.turn.active_player == P0 && s.turn.step == Step::Draw
        })
    };
    assert_eq!(thopters(&start(true), P0), 1);
    assert_eq!(thopters(&start(false), P0), 0);
}

#[test]
fn thopter_spy_network_draws_once_when_artifact_creatures_connect() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[THOPTER_SPY_NETWORK, BRONZE_SABLE, BRONZE_SABLE, BEAR_CUB],
        )
        .library(P0, &[ISLAND, FOREST])
        .build();
    let attackers: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.is_creature())
        .map(|o| o.id)
        .collect();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &attackers, P1);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    });
    assert_eq!(s.stack.len(), 1, "one trigger for both Sables");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// "{T}: Draw a card, then discard a card."
#[test]
fn thought_courier_loots() {
    let s = Scenario::new()
        .battlefield(P0, &[THOUGHT_COURIER])
        .hand(P0, &[SWAMP])
        .library(P0, &[FOREST])
        .build();
    let courier = s.find_on_battlefield(P0, &THOUGHT_COURIER).unwrap();
    let index = ability_index(&s, courier, "Draw a card");
    let s = resolve_top(&activate(&s, P0, courier, index, vec![], Payment::default()).unwrap());
    let swamp = s.find_in_hand(P0, &SWAMP).unwrap();
    let s = choose(&s, P0, vec![swamp]);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert!(s.find_in_graveyard(P0, &SWAMP).is_some());
}

/// "Target spell or permanent becomes blue."
#[test]
fn thoughtlace_turns_a_creature_spell_blue_for_good() {
    let s = Scenario::new()
        .hand(P0, &[THOUGHTLACE])
        .hand(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Blue, 1)
        .mana(P1, ManaType::Green, 2)
        .active_player(P1)
        .build();
    let s = cast(&s, P1, &BEAR_CUB, vec![], Payment::from_pool());
    let s = act(&s, GameAction::pass(P1));
    let spell = spell_at(&s, 0);
    let s = resolve_top(&cast(
        &s,
        P0,
        &THOUGHTLACE,
        vec![Target::Object(spell)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    // Rule 400.7a: the spell's new color carries to the permanent.
    assert_eq!(s.characteristics(bear).unwrap().colors, vec![Color::Blue]);
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert_eq!(s.characteristics(bear).unwrap().colors, vec![Color::Blue]);
}

/// "This creature can't be blocked."
#[test]
fn tidal_kraken_cant_be_blocked() {
    let s = Scenario::new()
        .battlefield(P0, &[TIDAL_KRAKEN])
        .battlefield(P1, &[AIR_ELEMENTAL])
        .build();
    let kraken = s.find_on_battlefield(P0, &TIDAL_KRAKEN).unwrap();
    let air = s.find_on_battlefield(P1, &AIR_ELEMENTAL).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[kraken], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: air,
                    attacker: kraken,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
        .is_err()
    );
}

/// "Tap up to three target creatures without flying."
#[test]
fn tidal_surge_taps_creatures_without_flying() {
    let s = Scenario::new()
        .hand(P0, &[TIDAL_SURGE])
        .battlefield(P1, &[BEAR_CUB, SAVANNAH_LIONS, AIR_ELEMENTAL])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let air = s.find_on_battlefield(P1, &AIR_ELEMENTAL).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &TIDAL_SURGE,
            vec![Target::Object(air)],
            Payment::from_pool()
        )
        .is_err(),
        "not a flyer"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &TIDAL_SURGE,
        vec![Target::Object(bear), Target::Object(lions)],
        Payment::from_pool(),
    ));
    assert!(s.object(bear).unwrap().tapped);
    assert!(s.object(lions).unwrap().tapped);
    assert!(!s.object(air).unwrap().tapped);
}

/// "When this creature enters, tap target red or green creature an opponent
/// controls. That creature doesn't untap during its controller's untap
/// step for as long as you control this creature."
#[test]
fn tidebinder_mage_locks_down_a_red_or_green_creature() {
    let s = Scenario::new()
        .hand(P0, &[TIDEBINDER_MAGE])
        .battlefield(P1, &[BEAR_CUB, SAVANNAH_LIONS])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TIDEBINDER_MAGE,
        vec![],
        Payment::from_pool(),
    ));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(lions)],
            },
            &ApplyFlags::NONE,
        )
        .is_err(),
        "not a white creature"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    assert!(s.object(bear).unwrap().tapped);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::Draw
    });
    assert!(s.object(bear).unwrap().tapped, "it doesn't untap");
}

/// "Draw four cards."
#[test]
fn tidings_draws_four() {
    let s = Scenario::new()
        .hand(P0, &[TIDINGS])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Blue, 5)
        .build();
    let s = resolve_top(&cast(&s, P0, &TIDINGS, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).hand.len(), 4);
}

/// "Put target creature on top of its owner's library."
#[test]
fn time_ebb_puts_a_creature_on_top() {
    let s = Scenario::new()
        .hand(P0, &[TIME_EBB])
        .battlefield(P1, &[BEAR_CUB])
        .library(P1, &[FOREST])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TIME_EBB,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert_eq!(top_of_library(&s, P1), Some(BEAR_CUB));
}

/// "When this creature attacks or blocks, at end of combat, sacrifice it
/// and it deals 5 damage to you."
#[test]
fn time_elemental_is_sacrificed_and_hurts_you_after_attacking() {
    let s = Scenario::new().battlefield(P0, &[TIME_ELEMENTAL]).build();
    let elemental = s.find_on_battlefield(P0, &TIME_ELEMENTAL).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[elemental], P1);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::EndOfCombat && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &TIME_ELEMENTAL).is_some());
    assert_eq!(s.player(P0).life, 15);
}

/// "{2}{U}{U}, {T}: Return target permanent that isn't enchanted to its
/// owner's hand."
#[test]
fn time_elemental_bounces_only_unenchanted_permanents() {
    let s = Scenario::new()
        .battlefield(P0, &[TIME_ELEMENTAL])
        .battlefield(P1, &[BEAR_CUB, SAVANNAH_LIONS])
        .attached(P1, &TRICKS_OF_THE_TRADE, P1, &SAVANNAH_LIONS)
        .mana(P0, ManaType::Blue, 4)
        .build();
    let elemental = s.find_on_battlefield(P0, &TIME_ELEMENTAL).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let index = ability_index(&s, elemental, "Return target permanent");
    assert!(
        activate(
            &s,
            P0,
            elemental,
            index,
            vec![Target::Object(lions)],
            Payment::from_pool()
        )
        .is_err(),
        "enchanted"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            elemental,
            index,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_in_hand(P1, &BEAR_CUB).is_some());
}

/// "Each player shuffles their hand and graveyard into their library, then
/// draws seven cards. Exile Time Reversal."
#[test]
fn time_reversal_refills_every_hand_and_exiles_itself() {
    let s = Scenario::new()
        .hand(P0, &[TIME_REVERSAL, FOREST])
        .graveyard(P0, &[SWAMP])
        .hand(P1, &[BEAR_CUB])
        .graveyard(P1, &[SAVANNAH_LIONS])
        .unknown_library(P0, 6)
        .unknown_library(P1, 6)
        .mana(P0, ManaType::Blue, 5)
        .build();
    let s = resolve_top(&cast(&s, P0, &TIME_REVERSAL, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).hand.len(), 7);
    assert_eq!(s.player(P1).hand.len(), 7);
    assert_eq!(s.player(P0).library.len(), 1);
    assert_eq!(s.player(P1).library.len(), 1);
    assert!(s.player(P0).graveyard.is_empty());
    assert!(s.player(P1).graveyard.is_empty());
    assert!(
        s.exile
            .iter()
            .any(|id| s.object(*id).unwrap().card.oracle_id == Some(TIME_REVERSAL))
    );
}

/// "Each player shuffles their hand and graveyard into their library, then
/// draws seven cards."
#[test]
fn timetwister_refills_every_hand() {
    let s = Scenario::new()
        .hand(P0, &[TIMETWISTER, FOREST])
        .graveyard(P0, &[SWAMP])
        .hand(P1, &[BEAR_CUB])
        .graveyard(P1, &[SAVANNAH_LIONS])
        .unknown_library(P0, 6)
        .unknown_library(P1, 6)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &TIMETWISTER, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).hand.len(), 7);
    assert_eq!(s.player(P1).hand.len(), 7);
    assert_eq!(s.player(P1).library.len(), 1);
    assert_eq!(s.player(P0).graveyard.len(), 1, "only Timetwister");
    assert!(s.find_in_graveyard(P0, &TIMETWISTER).is_some());
}

/// "Target player takes two extra turns after this one."
#[test]
fn time_stretch_gives_the_target_two_extra_turns() {
    let s = Scenario::new()
        .hand(P0, &[TIME_STRETCH])
        .mana(P0, ManaType::Blue, 10)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TIME_STRETCH,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.turn.extra_turns.len(), 2);
    assert!(s.turn.extra_turns.iter().all(|t| t.player == P1));
}

/// "Take an extra turn after this one."
#[test]
fn time_walk_takes_an_extra_turn() {
    let s = Scenario::new()
        .hand(P0, &[TIME_WALK])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &TIME_WALK, vec![], Payment::from_pool()));
    assert_eq!(s.turn.extra_turns.len(), 1);
    let s = advance_until(&s, |s| s.turn.number == 2 && s.priority.is_some());
    assert_eq!(s.turn.active_player, P0);
}

/// "Whenever you draw a card, you may pay {1}. When you do, you may tap or
/// untap target creature."
#[test]
fn tolarian_kraken_pays_to_tap_a_creature_on_each_draw() {
    let s = Scenario::new()
        .battlefield(P0, &[TOLARIAN_KRAKEN, ISLAND])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[OPT])
        .library(P0, &[FOREST, SWAMP])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let island = s.find_on_battlefield(P0, &ISLAND).unwrap();
    let s = resolve_top(&cast(&s, P0, &OPT, vec![], Payment::from_pool()));
    let s = keep_all(&s);
    let s = resolve_top(&s);
    let s = pay(&s, P0, Some(Payment::tap(&[island])));
    let s = choose_targets(&s, P0, vec![Target::Object(bear)]);
    let s = resolve_top(&s);
    let s = option(&s, P0, 1); // yes
    let s = option(&s, P0, 0); // tap
    assert!(s.object(bear).unwrap().tapped);
}

/// A vanilla 2/3.
#[test]
fn tolarian_scholar_is_a_vanilla_two_three() {
    let s = Scenario::new().battlefield(P0, &[TOLARIAN_SCHOLAR]).build();
    let scholar = s.find_on_battlefield(P0, &TOLARIAN_SCHOLAR).unwrap();
    assert_eq!((s.power(scholar), s.toughness(scholar)), (Some(2), Some(3)));
}

/// "Discard all the cards in your hand, then draw that many cards."
#[test]
fn tolarian_winds_redraws_the_hand() {
    let s = Scenario::new()
        .hand(P0, &[TOLARIAN_WINDS, FOREST, SWAMP, BEAR_CUB])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &TOLARIAN_WINDS, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).hand.len(), 3);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert_eq!(s.player(P0).library.len(), 2);
}

/// "This creature can't be blocked as long as you've drawn two or more
/// cards this turn."
#[test]
fn tome_anima_is_unblockable_after_two_draws() {
    let blockable = |draws: bool| {
        let mut b = Scenario::new()
            .battlefield(P0, &[TOME_ANIMA])
            .battlefield(P1, &[BEAR_CUB])
            .unknown_library(P0, 5);
        if draws {
            b = b.hand(P0, &[DIVINATION]).mana(P0, ManaType::Blue, 3);
        }
        let mut s = b.build();
        if draws {
            s = resolve_top(&cast(&s, P0, &DIVINATION, vec![], Payment::from_pool()));
        }
        let anima = s.find_on_battlefield(P0, &TOME_ANIMA).unwrap();
        let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
        });
        let s = attack(&s, P0, &[anima], P1);
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
        });
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: bear,
                    attacker: anima,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
        .is_ok()
    };
    assert!(blockable(false));
    assert!(!blockable(true));
}

/// "Target player mills five cards."
#[test]
fn tome_scour_mills_five() {
    let s = Scenario::new()
        .hand(P0, &[TOME_SCOUR])
        .unknown_library(P1, 7)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TOME_SCOUR,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).graveyard.len(), 5);
    assert_eq!(s.player(P1).library.len(), 2);
}

/// "Put target nonland permanent on top of its owner's library."
#[test]
fn totally_lost_tucks_a_nonland_permanent() {
    let s = Scenario::new()
        .hand(P0, &[TOTALLY_LOST])
        .battlefield(P1, &[REQUIEM_MONOLITH, FOREST])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let monolith = s.find_on_battlefield(P1, &REQUIEM_MONOLITH).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &TOTALLY_LOST,
            vec![Target::Object(forest)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &TOTALLY_LOST,
        vec![Target::Object(monolith)],
        Payment::from_pool(),
    ));
    assert_eq!(top_of_library(&s, P1), Some(REQUIEM_MONOLITH));
}

/// "Flying. When this creature enters, look at the top two cards of your
/// library. Put one of them into your hand and the other into your
/// graveyard."
#[test]
fn tower_geist_keeps_one_of_two() {
    let s = Scenario::new()
        .hand(P0, &[TOWER_GEIST])
        .library(P0, &[FOREST, SWAMP, ISLAND])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &TOWER_GEIST,
        vec![],
        Payment::from_pool(),
    )));
    let geist = s.find_on_battlefield(P0, &TOWER_GEIST).unwrap();
    assert!(s.has_keyword(geist, Keyword::Flying));
    let swamp = find_in_library(&s, P0, &SWAMP).unwrap();
    let s = choose(&s, P0, vec![swamp]);
    assert!(s.find_in_hand(P0, &SWAMP).is_some());
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert_eq!(top_of_library(&s, P0), Some(ISLAND));
}

/// "{1}: Return target land you control to its owner's hand. {1}, Discard
/// a land card: Draw a card."
#[test]
fn trade_routes_bounces_lands_and_cycles_land_cards() {
    let s = Scenario::new()
        .battlefield(P0, &[TRADE_ROUTES, FOREST])
        .battlefield(P1, &[SWAMP])
        .hand(P0, &[ISLAND, BEAR_CUB])
        .library(P0, &[PLAINS])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let routes = s.find_on_battlefield(P0, &TRADE_ROUTES).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let swamp = s.find_on_battlefield(P1, &SWAMP).unwrap();
    let bounce = ability_index(&s, routes, "Return target land");
    assert!(
        activate(
            &s,
            P0,
            routes,
            bounce,
            vec![Target::Object(swamp)],
            Payment::from_pool()
        )
        .is_err(),
        "only a land you control"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            routes,
            bounce,
            vec![Target::Object(forest)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_in_hand(P0, &FOREST).is_some());

    let draw = ability_index(&s, routes, "Discard a land card");
    let bear = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    let with_discard = |card| Payment {
        additional: vec![AdditionalCost::Discard(card)],
        ..Payment::from_pool()
    };
    assert!(activate(&s, P0, routes, draw, vec![], with_discard(bear)).is_err());
    let island = s.find_in_hand(P0, &ISLAND).unwrap();
    let s = resolve_top(&activate(&s, P0, routes, draw, vec![], with_discard(island)).unwrap());
    assert!(s.find_in_hand(P0, &PLAINS).is_some());
    assert!(s.find_in_graveyard(P0, &ISLAND).is_some());
}

/// "Flying. Whenever this creature attacks, another target creature you
/// control gains flying until end of turn."
#[test]
fn trained_condor_gives_another_creature_flying() {
    let s = Scenario::new()
        .battlefield(P0, &[TRAINED_CONDOR, BEAR_CUB])
        .build();
    let condor = s.find_on_battlefield(P0, &TRAINED_CONDOR).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(s.has_keyword(condor, Keyword::Flying));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[condor, bear], P1);
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(condor)],
            },
            &ApplyFlags::NONE,
        )
        .is_err(),
        "another creature"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    assert!(s.has_keyword(bear, Keyword::Flying));
}

/// "Target player mills half their library, rounded down."
#[test]
fn traumatize_mills_half_rounded_down() {
    let s = Scenario::new()
        .hand(P0, &[TRAUMATIZE])
        .unknown_library(P1, 9)
        .mana(P0, ManaType::Blue, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TRAUMATIZE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).graveyard.len(), 4);
    assert_eq!(s.player(P1).library.len(), 5);
}

/// "{2}{U}{U}: Draw a card."
#[test]
fn treasure_trove_draws_a_card() {
    let s = Scenario::new()
        .battlefield(P0, &[TREASURE_TROVE])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let trove = s.find_on_battlefield(P0, &TREASURE_TROVE).unwrap();
    let index = ability_index(&s, trove, "Draw a card");
    let s = resolve_top(&activate(&s, P0, trove, index, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// "Enchant creature. Enchanted creature gets +2/+0 and can't be blocked."
#[test]
fn tricks_of_the_trade_pumps_and_makes_unblockable() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &TRICKS_OF_THE_TRADE, P0, &BEAR_CUB)
        .battlefield(P1, &[SAVANNAH_LIONS])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(4), Some(2)));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bear], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: lions,
                    attacker: bear,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
        .is_err()
    );
}

// ----- Rulings ----------------------------------------------------------------

fn hand_size(s: &GameState, p: PlayerId) -> usize {
    s.player(p).hand.len()
}

/// Passes priority until the stack is empty.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

#[test]
fn academy_researchers_cannot_take_an_aura_that_cannot_enchant_it() {
    // Ruling: an Aura that can't legally enchant the Researchers stays put.
    let s = Scenario::new()
        .hand(P0, &[ACADEMY_RESEARCHERS, ANIMATE_WALL])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ACADEMY_RESEARCHERS,
        vec![],
        Payment::from_pool(),
    ));
    let s = settle(&s);
    let s = if s.pending.is_some() {
        choose(&s, P0, vec![])
    } else {
        s
    };
    assert!(s.find_in_hand(P0, &ANIMATE_WALL).is_some());
    assert!(s.find_on_battlefield(P0, &ANIMATE_WALL).is_none());
}

#[test]
fn aura_graft_keeps_control_when_there_is_no_legal_place_to_move_the_aura() {
    // Ruling: if the Aura can't move, it doesn't, but you still control it.
    let s = Scenario::new()
        .battlefield(P1, &[ANGELIC_WALL])
        .attached(P1, &ANIMATE_WALL, P1, &ANGELIC_WALL)
        .hand(P0, &[AURA_GRAFT])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let wall = s.find_on_battlefield(P1, &ANGELIC_WALL).unwrap();
    let aura = s.find_on_battlefield(P1, &ANIMATE_WALL).unwrap();
    let s = cast(
        &s,
        P0,
        &AURA_GRAFT,
        vec![Target::Object(aura)],
        Payment::from_pool(),
    );
    let s = settle(&s);
    let aura = s.find_on_battlefield(P0, &ANIMATE_WALL).expect("now P0's");
    assert_eq!(s.object(aura).unwrap().attached_to, Some(wall));
}

#[test]
fn aura_graft_can_move_an_aura_you_already_control() {
    let s = Scenario::new()
        .battlefield(P0, &[ANGELIC_WALL])
        .battlefield(P1, &[BEAR_CUB, SAVANNAH_LIONS])
        .attached(P0, &PACIFISM, P1, &BEAR_CUB)
        .hand(P0, &[AURA_GRAFT])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let aura = s.find_on_battlefield(P0, &PACIFISM).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = cast(
        &s,
        P0,
        &AURA_GRAFT,
        vec![Target::Object(aura)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![lions]);
    let aura = s.find_on_battlefield(P0, &PACIFISM).unwrap();
    assert_eq!(s.object(aura).unwrap().attached_to, Some(lions));
}

#[test]
fn clone_may_decline_to_copy_and_dies_as_a_zero_zero() {
    let s = Scenario::new()
        .hand(P0, &[CLONE])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = resolve_top(&cast(&s, P0, &CLONE, vec![], Payment::from_pool()));
    let s = choose(&s, P0, vec![]);
    assert!(s.find_on_battlefield(P0, &CLONE).is_none());
    assert!(s.find_in_graveyard(P0, &CLONE).is_some());
}

#[test]
fn flashfreeze_counters_red_and_green_spells_but_not_others() {
    for (card, countered) in [
        (LIGHTNING_BOLT, true),
        (GIANT_GROWTH, true),
        (DIVINATION, false),
    ] {
        let s = Scenario::new()
            .active_player(P1)
            .battlefield(P1, &[BEAR_CUB])
            .hand(P1, std::slice::from_ref(&card))
            .hand(P0, &[FLASHFREEZE])
            .mana(P1, ManaType::Red, 1)
            .mana(P1, ManaType::Green, 1)
            .mana(P1, ManaType::Blue, 3)
            .mana(P0, ManaType::Blue, 2)
            .build();
        let targets = if card == LIGHTNING_BOLT {
            vec![Target::Player(P0)]
        } else if card == GIANT_GROWTH {
            vec![Target::Object(
                s.find_on_battlefield(P1, &BEAR_CUB).unwrap(),
            )]
        } else {
            vec![]
        };
        let s = cast(&s, P1, &card, targets, Payment::from_pool());
        let spell = s.stack.last().unwrap().source_object();
        let s = act(&s, GameAction::pass(P1));
        let result = try_cast(
            &s,
            P0,
            &FLASHFREEZE,
            vec![Target::Object(spell)],
            Payment::from_pool(),
        );
        assert_eq!(result.is_ok(), countered, "{card}");
        if let Ok(s) = result {
            let s = settle(&s);
            assert_eq!(s.player(P0).life, 20);
        }
    }
}

#[test]
fn fog_elemental_is_sacrificed_after_blocking() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .active_player(P1)
        .battlefield(P0, &[FOG_ELEMENTAL])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let fog = s.find_on_battlefield(P0, &FOG_ELEMENTAL).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = attack(&s, P1, &[bear], P0);
    let s = act(&s, GameAction::pass(P1));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P0, fog, bear);
    let s = settle(&s);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::EndOfCombat && !s.stack.is_empty()
    });
    let s = settle(&s);
    assert!(s.find_on_battlefield(P0, &FOG_ELEMENTAL).is_none());
    assert!(s.find_in_graveyard(P0, &FOG_ELEMENTAL).is_some());
}

#[test]
fn hurkyls_recall_returns_the_artifacts_the_player_owns_not_controls() {
    let s = Scenario::new()
        .battlefield(P0, &[MIND_STONE])
        .battlefield(P1, &[ALADDINS_RING])
        .hand(P0, &[HURKYLS_RECALL, STEAL_ARTIFACT])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let ring = s.find_on_battlefield(P1, &ALADDINS_RING).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &STEAL_ARTIFACT,
        vec![Target::Object(ring)],
        Payment::from_pool().with_pool(vec![0, 1, 2, 3]),
    ));
    assert!(
        s.find_on_battlefield(P0, &ALADDINS_RING).is_some(),
        "stolen"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &HURKYLS_RECALL,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P1, &ALADDINS_RING).is_some(), "by owner");
    assert!(s.find_on_battlefield(P0, &MIND_STONE).is_some());
}

#[test]
fn march_of_the_machines_kills_artifact_lands_and_unattaches_animated_equipment() {
    let s = Scenario::new()
        .battlefield(P0, &[MARCH_OF_THE_MACHINES, SCENE_OF_THE_CRIME, BEAR_CUB])
        .attached(P0, &LEONIN_SCIMITAR, P0, &BEAR_CUB)
        .build();
    let s = act(&s, GameAction::pass(P0));
    // Rule 704.5f: an artifact land has mana value 0, so it's a 0/0.
    assert!(s.find_on_battlefield(P0, &SCENE_OF_THE_CRIME).is_none());
    // Rule 704.5n / 301.5c: an Equipment that's a creature isn't attached.
    let scimitar = s.find_on_battlefield(P0, &LEONIN_SCIMITAR).unwrap();
    assert!(s.is_creature(scimitar));
    assert_eq!(s.object(scimitar).unwrap().attached_to, None);
}

#[test]
fn plagiarize_redirects_the_targets_draws_to_you_for_the_turn_only() {
    let s = Scenario::new()
        .turn(2)
        .active_player(P1)
        .step(Step::Untap)
        .hand(P0, &[PLAGIARIZE])
        .mana(P0, ManaType::Blue, 4)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::Upkeep);
    let s = Scenario::new().mana(P0, ManaType::Blue, 4).add_to(&s);
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&cast(
        &s,
        P0,
        &PLAGIARIZE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = advance_until(&s, |s| s.turn.step == Step::PrecombatMain);
    assert_eq!(hand_size(&s, P1), 0, "P1's draw was skipped");
    assert_eq!(hand_size(&s, P0), 1, "P0 drew instead");
    // Next turn cycle: P1's draw is normal again.
    let s = advance_until(&s, |s| {
        s.turn.number == 4 && s.turn.step == Step::PrecombatMain
    });
    assert_eq!(hand_size(&s, P1), 1);
}

#[test]
fn plagiarize_on_yourself_does_nothing_useful() {
    // Ruling: a replacement effect can't modify the same draw twice, so you
    // draw as normal.
    let s = Scenario::new()
        .hand(P0, &[PLAGIARIZE, DIVINATION])
        .battlefield(P0, &[ISLAND; 7])
        .unknown_library(P0, 10)
        .build();
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let s = resolve_top(&cast(
        &s,
        P0,
        &PLAGIARIZE,
        vec![Target::Player(P0)],
        Payment::tap(&islands[..4]),
    ));
    let s = resolve_top(&cast(
        &s,
        P0,
        &DIVINATION,
        vec![],
        Payment::tap(&islands[4..]),
    ));
    assert_eq!(hand_size(&s, P0), 2);
}

#[test]
fn puppeteer_may_tap_an_untapped_creature_or_decline() {
    let build = || {
        Scenario::new()
            .battlefield(P0, &[PUPPETEER, BEAR_CUB])
            .mana(P0, ManaType::Blue, 1)
            .build()
    };
    let s = build();
    let puppeteer = s.find_on_battlefield(P0, &PUPPETEER).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let i = ability_index(&s, puppeteer, "tap or untap");
    let activate_it = |s: &GameState| {
        resolve_top(
            &activate(
                s,
                P0,
                puppeteer,
                i,
                vec![Target::Object(bear)],
                Payment::from_pool(),
            )
            .unwrap(),
        )
    };
    let tapped = option(&option(&activate_it(&s), P0, 1), P0, 0);
    assert!(tapped.object(bear).unwrap().tapped);
    let declined = option(&activate_it(&s), P0, 0);
    assert!(!declined.object(bear).unwrap().tapped);
}

#[test]
fn twitch_may_tap_a_permanent_or_decline_and_still_draws() {
    let build = || {
        Scenario::new()
            .hand(P0, &[TWITCH])
            .battlefield(P0, &[BEAR_CUB])
            .library(P0, &[FOREST, FOREST])
            .mana(P0, ManaType::Blue, 3)
            .build()
    };
    let s = build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let cast_it = |s: &GameState| {
        resolve_top(&cast(
            s,
            P0,
            &TWITCH,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        ))
    };
    let tapped = option(&option(&cast_it(&s), P0, 1), P0, 0);
    assert!(tapped.object(bear).unwrap().tapped);
    assert_eq!(hand_size(&tapped, P0), 1);
    let declined = option(&cast_it(&s), P0, 0);
    assert!(!declined.object(bear).unwrap().tapped);
    assert_eq!(hand_size(&declined, P0), 1);
}

#[test]
fn telling_time_with_fewer_than_three_cards_still_resolves() {
    let s = Scenario::new()
        .hand(P0, &[TELLING_TIME])
        .library(P0, &[FOREST, ISLAND])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &TELLING_TIME, vec![], Payment::from_pool()));
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    let s = if s.pending.is_some() {
        let island = find_in_library(&s, P0, &ISLAND).unwrap();
        choose(&s, P0, vec![island])
    } else {
        s
    };
    assert!(s.pending.is_none());
    assert_eq!(hand_size(&s, P0), 1);
    assert_eq!(s.player(P0).library.len(), 1);
}

#[test]
fn twincast_keeps_x_when_copying_a_spell_with_x() {
    let s = Scenario::new()
        .hand(P0, &[CONSUME_SPIRIT, TWINCAST])
        .mana(P0, ManaType::Black, 4)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let consume = s.find_in_hand(P0, &CONSUME_SPIRIT).unwrap();
    let s = apply(
        &s,
        GameAction::cast(P0, consume)
            .targets(vec![Target::Player(P1)])
            .x(2)
            .payment(Payment::from_pool().with_pool(vec![0, 1, 2, 3]))
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    let spell = s.stack.last().unwrap().source_object();
    let mut s = cast(
        &s,
        P0,
        &TWINCAST,
        vec![Target::Object(spell)],
        Payment::from_pool(),
    );
    let mut guard = 0;
    while (!s.stack.is_empty() || s.pending.is_some()) && guard < 20 {
        guard += 1;
        s = if matches!(s.pending, Some(Decision::EffectChoice { .. })) {
            choose_targets(&s, P0, vec![Target::Player(P1)])
        } else {
            resolve_top(&s)
        };
    }
    assert_eq!(s.player(P1).life, 16, "2 damage twice");
    assert_eq!(s.player(P0).life, 24, "2 life twice");
}

#[test]
fn time_stop_ends_the_turn_and_exiles_the_spells_on_the_stack() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT, TIME_STOP])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Blue, 6)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool().with_pool(vec![0]),
    );
    let s = resolve_top(&cast(&s, P0, &TIME_STOP, vec![], Payment::from_pool()));
    assert_eq!(s.player(P1).life, 20, "the Bolt never resolved");
    assert!(s.stack.is_empty());
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Upkeep);
    assert_eq!(s.turn.active_player, P1);
}

#[test]
fn twincast_copy_keeps_the_chosen_mode() {
    // Rule 707.10: a copy has the same modes; only its targets may change.
    let s = Scenario::new()
        .hand(P0, &[RETURN_TO_NATURE, TWINCAST])
        .graveyard(P1, &[BEAR_CUB, SAVANNAH_LIONS])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let bear = s.find_in_graveyard(P1, &BEAR_CUB).unwrap();
    let lions = s.find_in_graveyard(P1, &SAVANNAH_LIONS).unwrap();
    let card = s.find_in_hand(P0, &RETURN_TO_NATURE).unwrap();
    let s = apply(
        &s,
        GameAction::cast(P0, card)
            .targets(vec![Target::Object(bear)])
            .payment(Payment::from_pool().with_pool(vec![0, 1]))
            .mode(Some(2))
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    let spell = s.stack.last().unwrap().source_object();
    let mut s = cast(
        &s,
        P0,
        &TWINCAST,
        vec![Target::Object(spell)],
        Payment::from_pool(),
    );
    let mut guard = 0;
    while (!s.stack.is_empty() || s.pending.is_some()) && guard < 20 {
        guard += 1;
        s = if matches!(s.pending, Some(Decision::EffectChoice { .. })) {
            choose_targets(&s, P0, vec![Target::Object(lions)])
        } else {
            resolve_top(&s)
        };
    }
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_none());
    assert!(s.find_in_graveyard(P1, &SAVANNAH_LIONS).is_none());
}

/// Psychic Rebuttal: "Counter target instant or sorcery spell that targets
/// you. Spell mastery -- If there are two or more instant and/or sorcery
/// cards in your graveyard, you may copy the spell countered this way."
fn rebuttal_position(opponent_spells_cant_be_countered: bool, mastery: bool) -> GameState {
    let mut sc = Scenario::new()
        .active_player(P1)
        .hand(P1, &[LIGHTNING_BOLT])
        .hand(P0, &[PSYCHIC_REBUTTAL])
        .mana(P1, ManaType::Red, 1)
        .mana(P0, ManaType::Blue, 2);
    if opponent_spells_cant_be_countered {
        sc = sc.battlefield(P1, &[LIER_DISCIPLE_OF_THE_DROWNED]);
    }
    if mastery {
        sc = sc.graveyard(P0, &[SHOCK, LIGHTNING_BOLT]);
    }
    let s = sc.build();
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let bolt = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P1));
    cast(
        &s,
        P0,
        &PSYCHIC_REBUTTAL,
        vec![Target::Object(bolt)],
        Payment::from_pool(),
    )
}

#[test]
fn psychic_rebuttal_counters_and_copies_with_spell_mastery() {
    let s = rebuttal_position(false, true);
    let mut s = s;
    let mut asked = false;
    while !s.stack.is_empty() || s.pending.is_some() {
        s = match s.pending {
            Some(Decision::EffectChoice { .. }) if !asked => {
                asked = true;
                option(&s, P0, 1)
            }
            Some(Decision::EffectChoice { .. }) => choose_targets(&s, P0, vec![Target::Player(P1)]),
            Some(_) => panic!("unexpected {:?}", s.pending),
            None => resolve_top(&s),
        };
    }
    assert!(asked);
    assert_eq!(s.player(P0).life, 20, "the Bolt was countered");
    assert_eq!(s.player(P1).life, 17, "the copy hit its caster");
}

#[test]
fn psychic_rebuttal_without_spell_mastery_just_counters() {
    let s = resolve_top(&rebuttal_position(false, false));
    assert!(s.pending.is_none());
    assert_eq!(s.player(P0).life, 20);
    assert_eq!(s.player(P1).life, 20);
}

#[test]
fn psychic_rebuttal_copies_nothing_if_the_spell_cant_be_countered() {
    // Ruling: you'll create a copy only if Psychic Rebuttal counters that
    // spell.
    let s = resolve_top(&rebuttal_position(true, true));
    assert!(s.pending.is_none(), "no copy to offer: {:?}", s.pending);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 17, "the Bolt wasn't countered");
    assert_eq!(s.player(P1).life, 20, "and nothing was copied");
}
