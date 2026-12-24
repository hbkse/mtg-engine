//! Edge of Eternities (EOE) blue cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::mechanics::station::charge;
use mtg_engine::*;

/// Cerebral Download surveils X, X being the number of artifacts you
/// control (rule 701.25a, X computed as it resolves), then draws three.
#[test]
fn cerebral_download_surveils_once_per_artifact_then_draws_three() {
    let s = Scenario::new()
        .battlefield(P0, &[CHROMATIC_SPHERE, CHROMATIC_SPHERE, FOREST])
        .hand(P0, &[CEREBRAL_DOWNLOAD])
        .library(P0, &[SWAMP, ISLAND, MOUNTAIN, PLAINS, FOREST])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CEREBRAL_DOWNLOAD,
        vec![],
        Payment::from_pool(),
    ));
    let Some(Decision::EffectChoice {
        choice: EffectChoice::Surveil { looked },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected a surveil, got {:?}", s.pending);
    };
    assert_eq!(looked.len(), 2, "two artifacts: surveil 2");
    let s = choose(&s, P0, looked.clone());
    assert!(s.find_in_graveyard(P0, &SWAMP).is_some());
    assert!(s.find_in_graveyard(P0, &ISLAND).is_some());
    for card in [MOUNTAIN, PLAINS, FOREST] {
        assert!(s.find_in_hand(P0, &card).is_some(), "drew three");
    }
}

/// Moves an EOE blue test position to P0's declare-attackers decision.
fn blue_to_attacks(s: &GameState) -> GameState {
    advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    })
}

/// Moves an EOE blue test position to P1's declare-blockers decision.
fn blue_to_blocks(s: &GameState) -> GameState {
    advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    })
}

/// Answers a trigger's target choice if the engine asks for it.
fn blue_trigger_targets(s: &GameState, targets: Vec<Target>) -> GameState {
    match s.pending {
        Some(Decision::TriggerTargets { .. }) => choose_targets(s, P0, targets),
        _ => s.clone(),
    }
}

fn blue_stun(s: &GameState, id: ObjectId) -> u32 {
    s.object(id)
        .unwrap()
        .counter(&CounterKind::Named("stun".into()))
}

/// Annul: "Counter target artifact or enchantment spell." — not a creature
/// spell.
#[test]
fn annul_counters_an_artifact_spell_only() {
    let s = Scenario::new()
        .hand(P0, &[CHROMATIC_SPHERE, LLANOWAR_ELVES, ANNUL])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Green, 1)
        .build();
    let elves = cast(&s, P0, &LLANOWAR_ELVES, vec![], Payment::from_pool());
    let spell = spell_at(&elves, 0);
    assert!(
        try_cast(
            &elves,
            P0,
            &ANNUL,
            vec![Target::Object(spell)],
            Payment::from_pool()
        )
        .is_err(),
        "a creature spell isn't a legal target"
    );

    let s = cast(&s, P0, &CHROMATIC_SPHERE, vec![], Payment::from_pool());
    let sphere = spell_at(&s, 0);
    let s = cast(
        &s,
        P0,
        &ANNUL,
        vec![Target::Object(sphere)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);

    assert!(s.stack.is_empty());
    assert!(s.find_in_graveyard(P0, &CHROMATIC_SPHERE).is_some());
    assert!(s.find_on_battlefield(P0, &CHROMATIC_SPHERE).is_none());
}

/// Atomic Microsizer: "Equipped creature gets +1/+0. Whenever equipped
/// creature attacks, choose up to one target creature. That creature can't
/// be blocked this turn and has base power and toughness 1/1 until end of
/// turn."
#[test]
fn atomic_microsizer_shrinks_its_target_and_makes_it_unblockable() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &ATOMIC_MICROSIZER, P0, &BEAR_CUB)
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    assert_eq!(s.power(cub), Some(3), "equipped: +1/+0");

    let s = attack(&blue_to_attacks(&s), P0, &[cub], P1);
    let s = blue_trigger_targets(&s, vec![Target::Object(cub)]);
    let s = resolve_top(&s);

    assert_eq!(s.power(cub), Some(2), "base 1/1, still +1/+0");
    assert_eq!(s.toughness(cub), Some(1));
    let s = blue_to_blocks(&s);
    assert!(
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: angel,
                    attacker: cub
                }]
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_err(),
        "can't be blocked this turn"
    );
}

/// Cloudsculpt Technician: flying; "As long as you control an artifact,
/// this creature gets +1/+0."
#[test]
fn cloudsculpt_technician_gets_bigger_with_an_artifact() {
    let s = Scenario::new()
        .battlefield(P0, &[CLOUDSCULPT_TECHNICIAN])
        .build();
    let tech = s.find_on_battlefield(P0, &CLOUDSCULPT_TECHNICIAN).unwrap();
    assert_eq!(s.power(tech), Some(1));
    assert!(s.has_keyword(tech, Keyword::Flying));

    let s = Scenario::new()
        .battlefield(P0, &[CLOUDSCULPT_TECHNICIAN, CHROMATIC_SPHERE])
        .build();
    let tech = s.find_on_battlefield(P0, &CLOUDSCULPT_TECHNICIAN).unwrap();
    assert_eq!(s.power(tech), Some(2));
    assert_eq!(s.toughness(tech), Some(4));
}

/// Codecracker Hound, cast for its warp cost: "look at the top two cards
/// of your library. Put one into your hand and the other into your
/// graveyard."
#[test]
fn codecracker_hound_keeps_one_of_the_top_two() {
    let s = Scenario::new()
        .hand(P0, &[CODECRACKER_HOUND])
        .library(P0, &[SWAMP, ISLAND, FOREST])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CODECRACKER_HOUND,
        vec![],
        Payment {
            alternative: Some(AlternativeCost::Warp),
            ..Payment::from_pool()
        },
    ));
    let s = resolve_top(&s);
    let island = s.player(P0).library[1];

    let s = choose(&s, P0, vec![island]);

    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    assert!(s.find_in_graveyard(P0, &SWAMP).is_some());
    assert_eq!(s.player(P0).library.len(), 1);
}

/// Consult the Star Charts: look at the top X cards (X = lands you
/// control), one to hand, two if kicked, the rest on the bottom.
#[test]
fn consult_the_star_charts_takes_one_or_two_if_kicked() {
    let charts = |blue: u32, payment: Payment| {
        let s = Scenario::new()
            .battlefield(P0, &[ISLAND, ISLAND, ISLAND])
            .hand(P0, &[CONSULT_THE_STAR_CHARTS])
            .library(P0, &[SWAMP, MOUNTAIN, FOREST, PLAINS])
            .mana(P0, ManaType::Blue, blue)
            .build();
        resolve_top(&cast(&s, P0, &CONSULT_THE_STAR_CHARTS, vec![], payment))
    };

    let s = charts(2, Payment::from_pool());
    let mountain = s.player(P0).library[1];
    let s = choose(&s, P0, vec![mountain]);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert!(s.find_in_hand(P0, &MOUNTAIN).is_some());
    assert_eq!(
        s.object(s.player(P0).library[0]).unwrap().card.oracle_id,
        Some(PLAINS),
        "the other two looked at went to the bottom"
    );

    let s = charts(
        4,
        Payment {
            additional: vec![AdditionalCost::Kicker { times: 1 }],
            ..Payment::from_pool()
        },
    );
    let top: Vec<ObjectId> = s.player(P0).library[..2].to_vec();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![top[0]]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "kicked: two cards"
    );
    let s = choose(&s, P0, top);
    assert!(s.find_in_hand(P0, &SWAMP).is_some());
    assert!(s.find_in_hand(P0, &MOUNTAIN).is_some());
}

/// Cryogen Relic: "When this artifact enters or leaves the battlefield,
/// draw a card."
#[test]
fn cryogen_relic_draws_as_it_enters() {
    let s = Scenario::new()
        .hand(P0, &[CRYOGEN_RELIC])
        .library(P0, &[ISLAND, ISLAND])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &CRYOGEN_RELIC, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Cryogen Relic: "{1}{U}, Sacrifice this artifact: Put a stun counter on
/// up to one target tapped creature." Leaving draws a card too.
#[test]
fn cryogen_relic_stuns_a_tapped_creature_and_draws_as_it_leaves() {
    let s = Scenario::new()
        .battlefield(P0, &[CRYOGEN_RELIC, ISLAND, ISLAND])
        .battlefield_tapped(P1, &[SERRA_ANGEL])
        .battlefield(P1, &[BEAR_CUB])
        .library(P0, &[ISLAND])
        .build();
    let relic = s.find_on_battlefield(P0, &CRYOGEN_RELIC).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let index = ability_index(&s, relic, "Put a stun counter");
    assert!(
        activate(
            &s,
            P0,
            relic,
            index,
            vec![Target::Object(cub)],
            Payment::tap(&islands)
        )
        .is_err(),
        "only a tapped creature"
    );

    let s = activate(
        &s,
        P0,
        relic,
        index,
        vec![Target::Object(angel)],
        Payment::tap(&islands),
    )
    .unwrap();
    let s = resolve_top(&resolve_top(&s));

    assert_eq!(blue_stun(&s, angel), 1);
    assert_eq!(s.player(P0).hand.len(), 1, "drew as it left");
}

/// Cryoshatter: "Enchanted creature gets -5/-0. When enchanted creature
/// becomes tapped or is dealt damage, destroy it." — dealt damage.
#[test]
fn cryoshatter_destroys_the_creature_when_it_is_dealt_damage() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL])
        .attached(P0, &CRYOSHATTER, P1, &SERRA_ANGEL)
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    assert_eq!(s.power(angel), Some(-1));
    assert_eq!(s.toughness(angel), Some(4));

    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_some(), "3 < 4");
    let s = resolve_top(&s);

    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
}

/// Cryoshatter: the creature that was dealt damage is destroyed even if
/// Cryoshatter is enchanting a different creature by then.
#[test]
fn cryoshatter_destroys_the_creature_it_triggered_for_after_moving() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL])
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &CRYOSHATTER, P1, &SERRA_ANGEL)
        .hand(P0, &[LIGHTNING_BOLT, AURA_GRAFT])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let aura = s.find_on_battlefield(P0, &CRYOSHATTER).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 1, "Cryoshatter's trigger");
    let s = resolve_top(&cast(
        &s,
        P0,
        &AURA_GRAFT,
        vec![Target::Object(aura)],
        Payment::from_pool(),
    ));
    assert_eq!(
        s.object(s.find_on_battlefield(P0, &CRYOSHATTER).unwrap())
            .unwrap()
            .attached_to,
        Some(bear)
    );
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
}

/// Cryoshatter: the enchanted creature becoming tapped (attacking) is
/// destroyed.
#[test]
fn cryoshatter_destroys_the_creature_when_it_becomes_tapped() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &CRYOSHATTER, P0, &BEAR_CUB)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();

    let s = attack(&blue_to_attacks(&s), P0, &[cub], P1);
    let s = resolve_top(&s);

    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_graveyard(P0, &CRYOSHATTER).is_some());
}

fn blue_drones(s: &GameState) -> usize {
    s.permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Drone Token")
        .count()
}

/// Desculpting Blast: "Return target nonland permanent to its owner's
/// hand. If it was attacking, create a 1/1 ... Drone" — not attacking: no
/// Drone.
#[test]
fn desculpting_blast_bounces_without_a_drone_when_not_attacking() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[DESCULPTING_BLAST])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();

    let s = resolve_top(&cast(
        &s,
        P0,
        &DESCULPTING_BLAST,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));

    assert!(s.find_in_hand(P1, &BEAR_CUB).is_some());
    assert_eq!(blue_drones(&s), 0);
}

#[test]
fn desculpting_blast_makes_a_drone_when_it_bounces_an_attacker() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, ISLAND, ISLAND])
        .hand(P0, &[DESCULPTING_BLAST])
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let s = attack(&blue_to_attacks(&s), P0, &[cub], P1);

    let s = resolve_top(&cast(
        &s,
        P0,
        &DESCULPTING_BLAST,
        vec![Target::Object(cub)],
        Payment::tap(&islands),
    ));

    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert_eq!(blue_drones(&s), 1);
}

/// Divert Disaster: "Counter target spell unless its controller pays {2}.
/// If they do, you create a Lander token." — both answers; the Lander is
/// the caster's, not the payer's.
#[test]
fn divert_disaster_counters_or_gives_its_caster_a_lander() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[LIGHTNING_BOLT])
        .battlefield(P1, &[MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[DIVERT_DISASTER])
        .battlefield(P0, &[ISLAND, ISLAND])
        .build();
    let mountains = s.find_all_on_battlefield(P1, &MOUNTAIN);
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::tap(&mountains[..1]),
    );
    let bolt = spell_at(&s, 0);
    let s = apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap();
    let s = cast(
        &s,
        P0,
        &DIVERT_DISASTER,
        vec![Target::Object(bolt)],
        Payment::tap(&s.find_all_on_battlefield(P0, &ISLAND)),
    );
    let s = resolve_top(&s);
    let landers = |s: &GameState, p| {
        s.permanents()
            .filter(|o| o.controller == p && o.card.name == "Lander Token")
            .count()
    };

    let declined = pay(&s, P1, None);
    assert_eq!(declined.stack.len(), 0, "countered");
    assert!(declined.find_in_graveyard(P1, &LIGHTNING_BOLT).is_some());
    assert_eq!(landers(&declined, P0), 0);

    let paid = pay(&s, P1, Some(Payment::tap(&mountains[1..])));
    assert_eq!(paid.stack.len(), 1, "the Bolt is still there");
    assert_eq!(landers(&paid, P0), 1);
    assert_eq!(landers(&paid, P1), 0);
}

/// Emissary Escort: "+X/+0, where X is the greatest mana value among other
/// artifacts you control."
#[test]
fn emissary_escort_gets_the_greatest_mana_value_of_other_artifacts() {
    let s = Scenario::new()
        .battlefield(P0, &[EMISSARY_ESCORT])
        .battlefield(P1, &[MECHAN_ASSEMBLER])
        .build();
    let escort = s.find_on_battlefield(P0, &EMISSARY_ESCORT).unwrap();
    assert_eq!(s.power(escort), Some(0), "not itself, not the opponent's");

    let s = Scenario::new()
        .battlefield(P0, &[EMISSARY_ESCORT, CHROMATIC_SPHERE, MECHAN_ASSEMBLER])
        .build();
    let escort = s.find_on_battlefield(P0, &EMISSARY_ESCORT).unwrap();
    assert_eq!(s.power(escort), Some(5));
    assert_eq!(s.toughness(escort), Some(4));
}

/// Gigastorm Titan: "This spell costs {3} less to cast if you've cast
/// another spell this turn."
#[test]
fn gigastorm_titan_costs_less_after_another_spell() {
    let s = Scenario::new()
        .hand(P0, &[GIGASTORM_TITAN, OPT])
        .library(P0, &[ISLAND, ISLAND])
        .mana(P0, ManaType::Blue, 3)
        .build();
    assert!(
        try_cast(&s, P0, &GIGASTORM_TITAN, vec![], Payment::from_pool()).is_err(),
        "full price with no other spell"
    );

    let s = keep_all(&resolve_top(&cast(
        &s,
        P0,
        &OPT,
        vec![],
        Payment::from_pool(),
    )));
    let s = cast(&s, P0, &GIGASTORM_TITAN, vec![], Payment::from_pool());

    assert_eq!(s.stack.len(), 1);
}

/// Illvoi Galeblade: flash, flying, "{2}, Sacrifice this creature: Draw a
/// card."
#[test]
fn illvoi_galeblade_sacrifices_to_draw() {
    let s = Scenario::new()
        .battlefield(P0, &[ILLVOI_GALEBLADE])
        .library(P0, &[ISLAND])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let blade = s.find_on_battlefield(P0, &ILLVOI_GALEBLADE).unwrap();
    assert!(s.has_keyword(blade, Keyword::Flying));
    assert!(s.has_keyword(blade, Keyword::Flash));
    let index = ability_index(&s, blade, "Draw a card");

    let s = resolve_top(&activate(&s, P0, blade, index, vec![], Payment::from_pool()).unwrap());

    assert!(s.find_in_graveyard(P0, &ILLVOI_GALEBLADE).is_some());
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
}

/// Illvoi Infiltrator: "can't be blocked if you've cast two or more spells
/// this turn. Whenever this creature deals combat damage to a player, draw
/// a card."
#[test]
fn illvoi_infiltrator_is_unblockable_after_two_spells_and_draws() {
    let setup = |opts: usize| {
        let s = Scenario::new()
            .battlefield(P0, &[ILLVOI_INFILTRATOR])
            .battlefield(P1, &[BEAR_CUB])
            .hand(P0, &[OPT, OPT])
            .library(P0, &[ISLAND; 6])
            .mana(P0, ManaType::Blue, 2)
            .build();
        let mut s = s;
        for _ in 0..opts {
            s = keep_all(&resolve_top(&cast(
                &s,
                P0,
                &OPT,
                vec![],
                Payment::from_pool(),
            )));
        }
        let infiltrator = s.find_on_battlefield(P0, &ILLVOI_INFILTRATOR).unwrap();
        let s = blue_to_blocks(&attack(&blue_to_attacks(&s), P0, &[infiltrator], P1));
        (s, infiltrator)
    };
    let blocks = |s: &GameState, attacker| {
        let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
        apply(
            s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: cub,
                    attacker,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };

    let (s, infiltrator) = setup(1);
    assert!(blocks(&s, infiltrator).is_ok(), "one spell: blockable");

    let (s, infiltrator) = setup(2);
    assert!(blocks(&s, infiltrator).is_err(), "two spells: unblockable");
    let hand = s.player(P0).hand.len();
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P0).hand.len(), hand + 1, "drew a card");
}

/// Illvoi Light Jammer: flash; "When this Equipment enters, attach it to
/// target creature you control. That creature gains hexproof until end of
/// turn." "Equipped creature gets +1/+2."
#[test]
fn illvoi_light_jammer_attaches_and_grants_hexproof() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[OPT, ILLVOI_LIGHT_JAMMER])
        .library(P0, &[ISLAND; 2])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = cast(&s, P0, &OPT, vec![], Payment::from_pool());
    // Flash: cast while Opt is on the stack.
    let s = resolve_top(&cast(
        &s,
        P0,
        &ILLVOI_LIGHT_JAMMER,
        vec![],
        Payment::from_pool(),
    ));
    let s = blue_trigger_targets(&s, vec![Target::Object(cub)]);
    let s = resolve_top(&s);

    assert_eq!(s.power(cub), Some(3));
    assert_eq!(s.toughness(cub), Some(4));
    assert!(s.has_keyword(cub, Keyword::Hexproof));
    assert_eq!(s.stack.len(), 1, "Opt is still waiting");
}

/// Illvoi Operative: "Whenever you cast your second spell each turn, put a
/// +1/+1 counter on this creature." — not the first.
#[test]
fn illvoi_operative_grows_on_the_second_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[ILLVOI_OPERATIVE])
        .hand(P0, &[OPT, OPT])
        .library(P0, &[ISLAND; 4])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let operative = s.find_on_battlefield(P0, &ILLVOI_OPERATIVE).unwrap();
    let s = cast(&s, P0, &OPT, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1, "no trigger on the first spell");
    let s = keep_all(&resolve_top(&s));

    let s = cast(&s, P0, &OPT, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);

    assert_eq!(s.power(operative), Some(3));
    assert_eq!(s.toughness(operative), Some(2));
}

/// Lost in Space: "Target artifact or creature's owner puts it on their
/// choice of the top or bottom of their library. Surveil 1."
#[test]
fn lost_in_space_tucks_a_creature_then_surveils() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL])
        .library(P1, &[FOREST, FOREST])
        .library(P0, &[SWAMP])
        .hand(P0, &[LOST_IN_SPACE])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LOST_IN_SPACE,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            player: P1,
            choice: EffectChoice::TopOrBottom { .. },
            ..
        })
    ));

    let s = option(&s, P1, 1);
    let library = &s.player(P1).library;
    assert_eq!(
        s.object(*library.last().unwrap()).unwrap().card.oracle_id,
        Some(SERRA_ANGEL),
        "on the bottom"
    );
    let swamp = s.player(P0).library[0];
    let s = choose(&s, P0, vec![swamp]);
    assert!(s.find_in_graveyard(P0, &SWAMP).is_some(), "surveil 1");
}

/// Mechan Assembler: "Whenever another artifact you control enters, create
/// a 2/2 ... Robot. This ability triggers only once each turn."
#[test]
fn mechan_assembler_makes_one_robot_a_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[MECHAN_ASSEMBLER])
        .hand(P0, &[CHROMATIC_SPHERE, CHROMATIC_SPHERE])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CHROMATIC_SPHERE,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 1, "the trigger");
    let s = resolve_top(&s);
    let s = resolve_top(&cast(
        &s,
        P0,
        &CHROMATIC_SPHERE,
        vec![],
        Payment::from_pool(),
    ));

    assert!(s.stack.is_empty(), "only once each turn");
    assert_eq!(
        s.permanents()
            .filter(|o| o.controller == P0 && o.card.name == "Robot Token")
            .count(),
        1
    );
}

/// Mechan Navigator: "Whenever this creature becomes tapped, draw a card,
/// then discard a card."
#[test]
fn mechan_navigator_loots_when_it_becomes_tapped() {
    let s = Scenario::new()
        .battlefield(P0, &[MECHAN_NAVIGATOR])
        .hand(P0, &[SWAMP])
        .library(P0, &[ISLAND])
        .build();
    let navigator = s.find_on_battlefield(P0, &MECHAN_NAVIGATOR).unwrap();
    let s = attack(&blue_to_attacks(&s), P0, &[navigator], P1);
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &ISLAND).is_some(), "drew");
    let swamp = s.find_in_hand(P0, &SWAMP).unwrap();

    let s = choose(&s, P0, vec![swamp]);

    assert!(s.find_in_graveyard(P0, &SWAMP).is_some());
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Mechan Shieldmate: defender; "As long as an artifact entered the
/// battlefield under your control this turn, this creature can attack as
/// though it didn't have defender."
#[test]
fn mechan_shieldmate_attacks_only_after_an_artifact_entered() {
    let s = Scenario::new()
        .battlefield(P0, &[MECHAN_SHIELDMATE])
        .hand(P0, &[CHROMATIC_SPHERE])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let shieldmate = s.find_on_battlefield(P0, &MECHAN_SHIELDMATE).unwrap();
    let declare = |s: &GameState| {
        apply(
            s,
            GameAction::declare_attackers(
                P0,
                vec![AttackDeclaration {
                    attacker: shieldmate,
                    target: AttackTarget::Player(P1),
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(declare(&blue_to_attacks(&s)).is_err(), "defender");

    let s = resolve_top(&cast(
        &s,
        P0,
        &CHROMATIC_SPHERE,
        vec![],
        Payment::from_pool(),
    ));
    assert!(declare(&blue_to_attacks(&s)).is_ok());
}

/// Mechan Shieldmate: an artifact "entered the battlefield under your
/// control" by who controlled it as it entered (rule 110.2): one given away
/// afterwards still counts.
#[test]
fn mechan_shieldmate_counts_an_artifact_that_entered_under_your_control() {
    let s = Scenario::new()
        .battlefield(P0, &[MECHAN_SHIELDMATE])
        .hand(P0, &[CHROMATIC_SPHERE, HARMLESS_OFFERING])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 3)
        .build();
    let shieldmate = s.find_on_battlefield(P0, &MECHAN_SHIELDMATE).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CHROMATIC_SPHERE,
        vec![],
        Payment::from_pool(),
    ));
    let sphere = s.find_on_battlefield(P0, &CHROMATIC_SPHERE).unwrap();
    let s = give_away(&s, P0, sphere);
    let declared = apply(
        &blue_to_attacks(&s),
        GameAction::declare_attackers(
            P0,
            vec![AttackDeclaration {
                attacker: shieldmate,
                target: AttackTarget::Player(P1),
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    );
    assert!(declared.is_ok());
}

/// Mechanozoa, cast for its warp cost: "When this creature enters, tap
/// target artifact or creature an opponent controls and put a stun counter
/// on it."
#[test]
fn mechanozoa_taps_and_stuns_an_opponents_creature() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL])
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[MECHANOZOA])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MECHANOZOA,
        vec![],
        Payment {
            alternative: Some(AlternativeCost::Warp),
            ..Payment::from_pool()
        },
    ));
    if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        assert!(
            apply(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![Target::Object(cub)]
                },
                &ApplyFlags::NONE
            )
            .is_err(),
            "an opponent's"
        );
    }
    let s = blue_trigger_targets(&s, vec![Target::Object(angel)]);
    let s = resolve_top(&s);

    assert!(s.object(angel).unwrap().tapped);
    assert_eq!(blue_stun(&s, angel), 1);
}

/// Mental Modulation: "This spell costs {1} less to cast during your turn.
/// Tap target artifact or creature. Draw a card."
#[test]
fn mental_modulation_taps_and_draws_for_less_on_your_turn() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[MENTAL_MODULATION])
        .library(P0, &[ISLAND])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();

    let s = resolve_top(&cast(
        &s,
        P0,
        &MENTAL_MODULATION,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));

    assert!(s.object(bear).unwrap().tapped);
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
}

#[test]
fn mental_modulation_costs_full_price_on_an_opponents_turn() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P1, &[CHROMATIC_SPHERE])
        .hand(P0, &[MENTAL_MODULATION])
        .library(P0, &[ISLAND])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let sphere = s.find_on_battlefield(P1, &CHROMATIC_SPHERE).unwrap();
    let s = apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap();

    assert!(
        try_cast(
            &s,
            P0,
            &MENTAL_MODULATION,
            vec![Target::Object(sphere)],
            Payment::from_pool(),
        )
        .is_err()
    );
    let s = Scenario::new().mana(P0, ManaType::Blue, 1).add_to(&s);
    let s = resolve_top(&cast(
        &s,
        P0,
        &MENTAL_MODULATION,
        vec![Target::Object(sphere)],
        Payment::from_pool(),
    ));
    assert!(
        s.object(sphere).unwrap().tapped,
        "an artifact can be tapped"
    );
}

fn two_soldiers() -> CardDefinition {
    CardDefinition::instant(OracleId::new("test-muster"), "Test Muster", "{0}").spell(
        vec![],
        Effect::CreateTokens {
            player: PlayerRef::Controller,
            token: Box::new(CardDefinition::creature_token(
                "Soldier",
                &[],
                &["Soldier"],
                1,
                1,
            )),
            count: Amount::Fixed(2),
            tapped: false,
            counters: vec![],
            attached_to: None,
        },
    )
}

/// Moonlit Meditation: the first time you would create tokens each turn,
/// you may create that many copies of the enchanted permanent instead;
/// the next tokens that turn are created as usual.
#[test]
fn moonlit_meditation_turns_the_first_tokens_each_turn_into_copies() {
    let s = Scenario::new()
        .battlefield(P0, &[SERRA_ANGEL])
        .hand(P0, &[MOONLIT_MEDITATION])
        .mana(P0, ManaType::Blue, 3)
        .card_in_hand(P0, two_soldiers())
        .card_in_hand(P0, two_soldiers())
        .build();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MOONLIT_MEDITATION,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    let muster = |s: &GameState| {
        let card = s.find_in_hand_named(P0, "Test Muster").unwrap();
        resolve_top(&cast_from(s, P0, card, vec![], Payment::default()).unwrap())
    };
    let s = muster(&s);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::ApplyReplacement { .. },
            ..
        })
    ));
    let s = option(&s, P0, 1);
    let angels: Vec<_> = s
        .permanents()
        .filter(|o| o.card.is_token && o.card.name == "Serra Angel")
        .collect();
    assert_eq!(angels.len(), 2);
    let s = muster(&s);
    assert_eq!(s.pending, None, "only the first time each turn");
    assert_eq!(
        s.permanents()
            .filter(|o| o.card.is_token && o.card.name == "Soldier Token")
            .count(),
        2
    );
}

/// Moonlit Meditation: "the first time you would create tokens" counts the
/// tokens you created (rule 111.2: you own them) even once they are given
/// away.
#[test]
fn moonlit_meditation_counts_tokens_you_created_and_gave_away() {
    let s = Scenario::new()
        .battlefield(P0, &[SERRA_ANGEL])
        .hand(
            P0,
            &[MOONLIT_MEDITATION, HARMLESS_OFFERING, HARMLESS_OFFERING],
        )
        .mana(P0, ManaType::Blue, 3)
        .mana(P0, ManaType::Red, 6)
        .card_in_hand(P0, two_soldiers())
        .card_in_hand(P0, two_soldiers())
        .build();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MOONLIT_MEDITATION,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    let muster = |s: &GameState| {
        let card = s.find_in_hand_named(P0, "Test Muster").unwrap();
        resolve_top(&cast_from(s, P0, card, vec![], Payment::default()).unwrap())
    };
    let s = option(&muster(&s), P0, 0);
    let soldiers: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.is_token && o.card.name == "Soldier Token")
        .map(|o| o.id)
        .collect();
    assert_eq!(soldiers.len(), 2);
    let s = give_away(&s, P0, soldiers[0]);
    let s = give_away(&s, P0, soldiers[1]);
    let s = muster(&s);
    assert_eq!(s.pending, None, "only the first time each turn");
}

/// Mm'menon's position: an artifact with the granted "{T}: Add {U}", Opt
/// in hand and a Goblin Firebomb on top of the library.
fn mmmenon() -> (GameState, Payment) {
    let s = Scenario::new()
        .battlefield(P0, &[MMMENON_THE_RIGHT_HAND, GOBLIN_FIREBOMB])
        .hand(P0, &[OPT])
        .library(P0, &[GOBLIN_FIREBOMB, ISLAND])
        .build();
    let cage = s.find_on_battlefield(P0, &GOBLIN_FIREBOMB).unwrap();
    let ability = s
        .abilities_of(cage)
        .iter()
        .position(|a| matches!(a, Ability::Activated(x) if x.mana_ability))
        .expect("the granted mana ability");
    let payment = Payment {
        mana_sources: vec![ManaSource::new(cage, ability, None)],
        ..Payment::default()
    };
    (s, payment)
}

/// Rules 106.6 / 601.2a: "spend this mana only to cast a spell from
/// anywhere other than your hand" is judged by the zone the spell is cast
/// from, while the card is still there.
#[test]
fn mmmenon_mana_casts_an_artifact_from_the_top_of_the_library() {
    let (s, payment) = mmmenon();
    let top = s.player(P0).library[0];

    let s = cast_from(&s, P0, top, vec![], payment).unwrap();

    assert_eq!(s.stack.len(), 1, "the Firebomb was cast from the library");
}

#[test]
fn mmmenon_mana_cant_cast_a_spell_from_hand() {
    let (s, payment) = mmmenon();

    assert!(try_cast(&s, P0, &OPT, vec![], payment).is_err());
}

/// "Cast it for its warp cost", paid from the pool (rule 702.185a).
fn blue_warp_payment() -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Warp),
        ..Payment::from_pool()
    }
}

/// Station: taps `crew` to put charge counters on `ship` (rule 702.184a).
fn blue_station(s: &GameState, ship: ObjectId, crew: ObjectId) -> GameState {
    let i = s
        .abilities_of(ship)
        .iter()
        .position(|a| *a == Ability::station())
        .unwrap();
    let payment = Payment {
        additional: vec![AdditionalCost::Tap(vec![crew])],
        ..Payment::from_pool()
    };
    resolve_top(&activate(s, P0, ship, i, vec![], payment).unwrap())
}

/// Mouth of the Storm: "When this creature enters, creatures your
/// opponents control get -3/-0 until your next turn."
#[test]
fn mouth_of_the_storm_weakens_opposing_creatures_until_your_next_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[SERRA_ANGEL])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[MOUTH_OF_THE_STORM])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Blue, 7)
        .build();
    let mine = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let theirs = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MOUTH_OF_THE_STORM,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(s.power(theirs), Some(1));
    assert_eq!(s.toughness(theirs), Some(4));
    assert_eq!(s.power(mine), Some(4));

    let s = advance_until(&s, |s| {
        s.turn.number == 2 && s.turn.step == Step::PrecombatMain
    });
    assert_eq!(s.power(theirs), Some(1), "still during the opponent's turn");
    let s = advance_until(&s, |s| s.turn.number == 3);
    assert_eq!(s.power(theirs), Some(4), "ends as your next turn begins");
}

/// Nanoform Sentinel: "Whenever this creature becomes tapped, untap
/// another target permanent. This ability triggers only once each turn."
#[test]
fn nanoform_sentinel_untaps_another_permanent_once_each_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[NANOFORM_SENTINEL])
        .battlefield_tapped(P0, &[NANOFORM_SENTINEL])
        .hand(P0, &[MENTAL_MODULATION; 3])
        .library(P0, &[ISLAND; 3])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let tapped = |s: &GameState, t: bool| {
        s.permanents()
            .find(|o| o.card.oracle_id == Some(NANOFORM_SENTINEL) && o.tapped == t)
            .map(|o| o.id)
            .unwrap()
    };
    let a = tapped(&s, false);
    let b = tapped(&s, true);
    let modulate = |s: &GameState, what: ObjectId| {
        cast(
            s,
            P0,
            &MENTAL_MODULATION,
            vec![Target::Object(what)],
            Payment::from_pool(),
        )
    };

    // A becomes tapped: its trigger untaps B.
    let s = resolve_top(&modulate(&s, a));
    let s = choose_targets(&s, P0, vec![Target::Object(b)]);
    let s = resolve_top(&s);
    assert!(s.object(a).unwrap().tapped && !s.object(b).unwrap().tapped);
    // B becomes tapped: its own trigger untaps A.
    let s = resolve_top(&modulate(&s, b));
    let s = choose_targets(&s, P0, vec![Target::Object(a)]);
    let s = resolve_top(&s);
    assert!(!s.object(a).unwrap().tapped);
    // A again: it already triggered this turn.
    let s = resolve_top(&modulate(&s, a));
    assert!(s.stack.is_empty() && s.pending.is_none());
    assert!(s.object(b).unwrap().tapped);
}

/// Quantum Riddler: "When this creature enters, draw a card. As long as
/// you have one or fewer cards in hand, if you would draw one or more
/// cards, you draw that many cards plus one instead."
#[test]
fn quantum_riddler_draws_an_extra_card_with_one_or_fewer_in_hand() {
    let s = Scenario::new()
        .hand(P0, &[QUANTUM_RIDDLER])
        .library(P0, &[ISLAND; 4])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &QUANTUM_RIDDLER,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 2, "empty hand: one plus one");

    let s = Scenario::new()
        .battlefield(P0, &[QUANTUM_RIDDLER])
        .hand(P0, &[MENTAL_MODULATION, ISLAND, ISLAND])
        .battlefield(P1, &[BEAR_CUB])
        .library(P0, &[ISLAND; 4])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MENTAL_MODULATION,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).library.len(), 3, "two cards in hand: no extra");
}

/// Quantum Riddler's warp {1}{U} (rule 702.185a).
#[test]
fn quantum_riddler_can_be_warped() {
    let s = Scenario::new()
        .hand(P0, &[QUANTUM_RIDDLER, ISLAND, ISLAND])
        .library(P0, &[ISLAND; 4])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &QUANTUM_RIDDLER, vec![], blue_warp_payment()));
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &QUANTUM_RIDDLER).is_some());
    assert_eq!(s.player(P0).hand.len(), 3, "two in hand: drew one");
}

/// Scour for Scrap: "Choose one or both — • Search your library for an
/// artifact card, reveal it, put it into your hand, then shuffle. • Return
/// target artifact card from your graveyard to your hand."
#[test]
fn scour_for_scrap_tutors_and_or_regrows_an_artifact() {
    let s = Scenario::new()
        .hand(P0, &[SCOUR_FOR_SCRAP])
        .library(P0, &[ISLAND, GOBLIN_FIREBOMB, ISLAND])
        .graveyard(P0, &[CHROMATIC_SPHERE, BEAR_CUB])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let card = s.find_in_hand(P0, &SCOUR_FOR_SCRAP).unwrap();
    let sphere = s.find_in_graveyard(P0, &CHROMATIC_SPHERE).unwrap();
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let scour = |modes: Vec<usize>, targets: Vec<Target>| {
        apply(
            &s,
            GameAction::cast(P0, card)
                .targets(targets)
                .modes(modes)
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(
        scour(vec![1], vec![Target::Object(bear)]).is_err(),
        "an artifact card"
    );

    let s1 = resolve_top(&scour(vec![1], vec![Target::Object(sphere)]).unwrap());
    assert!(s1.find_in_hand(P0, &CHROMATIC_SPHERE).is_some());
    assert!(s1.find_in_hand(P0, &GOBLIN_FIREBOMB).is_none());

    let both = resolve_top(&scour(vec![0, 1], vec![Target::Object(sphere)]).unwrap());
    let bomb = both
        .player(P0)
        .library
        .iter()
        .copied()
        .find(|&c| both.object(c).unwrap().card.oracle_id == Some(GOBLIN_FIREBOMB))
        .unwrap();
    let both = choose(&both, P0, vec![bomb]);
    assert!(both.find_in_hand(P0, &GOBLIN_FIREBOMB).is_some());
    assert!(both.find_in_hand(P0, &CHROMATIC_SPHERE).is_some());
    assert_eq!(both.player(P0).library.len(), 2);
}

/// Selfcraft Mechan: "When this creature enters, you may sacrifice an
/// artifact. When you do, put a +1/+1 counter on target creature and draw a
/// card."
#[test]
fn selfcraft_mechan_sacrifices_an_artifact_for_a_counter_and_a_card() {
    let s = Scenario::new()
        .battlefield(P0, &[CHROMATIC_SPHERE, BEAR_CUB])
        .hand(P0, &[SELFCRAFT_MECHAN])
        .library(P0, &[ISLAND])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let sphere = s.find_on_battlefield(P0, &CHROMATIC_SPHERE).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SELFCRAFT_MECHAN,
        vec![],
        Payment::from_pool(),
    ));
    let entered = resolve_top(&s);

    let declined = choose(&entered, P0, vec![]);
    assert!(declined.stack.is_empty());
    assert!(
        declined
            .find_on_battlefield(P0, &CHROMATIC_SPHERE)
            .is_some()
    );

    let mechan = entered.find_on_battlefield(P0, &SELFCRAFT_MECHAN).unwrap();
    let s = choose(&entered, P0, vec![sphere]);
    assert!(s.find_in_graveyard(P0, &CHROMATIC_SPHERE).is_some());
    let s = choose_targets(&s, P0, vec![Target::Object(bear)]);
    let s = resolve_top(&s);
    assert_eq!(
        s.object(bear)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
    assert_eq!(
        s.object(mechan)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        0
    );
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
}

/// Sinister Cryologist: "When this creature enters, target creature an
/// opponent controls gets -3/-0 until end of turn." Unravel: "Counter
/// target spell. If the amount of mana spent to cast that spell was less
/// than its mana value, you draw a card." A warped Cryologist (warp {U},
/// mana value 3) is countered for a card.
#[test]
fn unravel_draws_when_the_spell_was_warped() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[SINISTER_CRYOLOGIST])
        .mana(P1, ManaType::Blue, 1)
        .hand(P0, &[UNRAVEL])
        .library(P0, &[ISLAND])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = cast(&s, P1, &SINISTER_CRYOLOGIST, vec![], blue_warp_payment());
    let s = apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap();
    let spell = spell_at(&s, 0);
    let s = resolve_top(&cast(
        &s,
        P0,
        &UNRAVEL,
        vec![Target::Object(spell)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &SINISTER_CRYOLOGIST).is_some());
    assert!(
        s.find_in_hand(P0, &ISLAND).is_some(),
        "one mana spent of three"
    );
}

#[test]
fn unravel_doesnt_draw_when_full_mana_was_spent() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[SINISTER_CRYOLOGIST])
        .mana(P1, ManaType::Blue, 3)
        .hand(P0, &[UNRAVEL])
        .library(P0, &[ISLAND])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = cast(&s, P1, &SINISTER_CRYOLOGIST, vec![], Payment::from_pool());
    let s = apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap();
    let spell = spell_at(&s, 0);
    let s = resolve_top(&cast(
        &s,
        P0,
        &UNRAVEL,
        vec![Target::Object(spell)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &SINISTER_CRYOLOGIST).is_some());
    assert!(s.find_in_hand(P0, &ISLAND).is_none());
}

#[test]
fn sinister_cryologist_shrinks_an_opposing_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[SINISTER_CRYOLOGIST])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SINISTER_CRYOLOGIST,
        vec![],
        blue_warp_payment(),
    ));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(bear)],
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "a creature an opponent controls"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    assert_eq!(s.power(angel), Some(1));
    assert_eq!(s.toughness(angel), Some(4));
}

/// Specimen Freighter: "When this Spacecraft enters, return up to two
/// target non-Spacecraft creatures to their owners' hands."
#[test]
fn specimen_freighter_bounces_up_to_two_non_spacecraft_creatures() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL, BEAR_CUB, LUMEN_CLASS_FRIGATE])
        .counters(P1, &LUMEN_CLASS_FRIGATE, charge(), 12)
        .hand(P0, &[SPECIMEN_FREIGHTER])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let frigate = s.find_on_battlefield(P1, &LUMEN_CLASS_FRIGATE).unwrap();
    assert!(s.is_creature(frigate));
    let s = resolve_top(&cast(
        &s,
        P0,
        &SPECIMEN_FREIGHTER,
        vec![],
        Payment::from_pool(),
    ));
    let freighter = s.find_on_battlefield(P0, &SPECIMEN_FREIGHTER).unwrap();
    assert!(!s.is_creature(freighter));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(frigate)],
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "non-Spacecraft"
    );
    let s = choose_targets(&s, P0, vec![Target::Object(angel), Target::Object(bear)]);
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P1, &SERRA_ANGEL).is_some());
    assert!(s.find_in_hand(P1, &BEAR_CUB).is_some());
}

/// Specimen Freighter at 9+: a 4/7 flying artifact creature with "Whenever
/// this Spacecraft attacks, defending player mills four cards."
#[test]
fn specimen_freighter_at_nine_flies_and_mills_on_attack() {
    let s = Scenario::new()
        .battlefield(P0, &[SPECIMEN_FREIGHTER, SERRA_ANGEL])
        .counters(P0, &SPECIMEN_FREIGHTER, charge(), 5)
        .library(P1, &[ISLAND; 5])
        .build();
    let freighter = s.find_on_battlefield(P0, &SPECIMEN_FREIGHTER).unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    assert!(!s.is_creature(freighter));
    let s = blue_station(&s, freighter, angel);
    assert_eq!(s.object(freighter).unwrap().counter(&charge()), 9);
    assert!(s.is_creature(freighter));
    assert_eq!(
        (s.power(freighter), s.toughness(freighter)),
        (Some(4), Some(7))
    );
    assert!(s.has_keyword(freighter, Keyword::Flying));

    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = resolve_top(&attack(&s, P0, &[freighter], P1));
    assert_eq!(s.player(P1).graveyard.len(), 4);
    assert_eq!(s.player(P1).library.len(), 1);
}

/// Starbreach Whale: "When this creature enters, surveil 2." Starfield
/// Vocalist: "If a permanent entering the battlefield causes a triggered
/// ability of a permanent you control to trigger, that ability triggers an
/// additional time."
#[test]
fn starbreach_whale_surveils_twice_with_starfield_vocalist() {
    let s = Scenario::new()
        .hand(P0, &[STARBREACH_WHALE])
        .library(P0, &[ISLAND, SWAMP, MOUNTAIN, FOREST])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let alone = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &STARBREACH_WHALE,
        vec![],
        Payment::from_pool(),
    )));
    let Some(Decision::EffectChoice {
        choice: EffectChoice::Surveil { looked },
        ..
    }) = alone.pending.clone()
    else {
        panic!("expected a surveil, got {:?}", alone.pending);
    };
    assert_eq!(looked.len(), 2);
    let alone = choose(&alone, P0, looked);
    assert_eq!(alone.player(P0).graveyard.len(), 2);
    assert!(alone.stack.is_empty(), "one trigger");

    let s = Scenario::new()
        .battlefield(P0, &[STARFIELD_VOCALIST])
        .add_to(&s);
    let s = resolve_top(&cast(
        &s,
        P0,
        &STARBREACH_WHALE,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 2, "the enter trigger triggers twice");
}

/// Starbreach Whale's warp {1}{U}: exiled at the next end step
/// (rule 702.185a).
#[test]
fn starbreach_whale_warped_is_exiled_at_end_step() {
    let s = Scenario::new()
        .hand(P0, &[STARBREACH_WHALE])
        .library(P0, &[ISLAND, SWAMP])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &STARBREACH_WHALE,
        vec![],
        blue_warp_payment(),
    ));
    let s = keep_all(&resolve_top(&s));
    assert!(s.find_on_battlefield(P0, &STARBREACH_WHALE).is_some());
    let s = advance_until(&s, |s| {
        s.find_on_battlefield(P0, &STARBREACH_WHALE).is_none()
    });
    exiled(&s, &STARBREACH_WHALE);
}

/// Starwinder: "Whenever a creature you control deals combat damage to a
/// player, you may draw that many cards."
#[test]
fn starwinder_may_draw_for_combat_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[STARWINDER, SERRA_ANGEL])
        .library(P0, &[ISLAND; 5])
        .build();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[angel], P1);
    let s = advance_until(&s, |s| !s.stack.is_empty());
    assert_eq!(s.player(P1).life, 16);
    let s = resolve_top(&s);
    let declined = option(&s, P0, 0);
    assert_eq!(declined.player(P0).hand.len(), 0);
    let s = option(&s, P0, 1);
    assert_eq!(s.player(P0).hand.len(), 4, "that many: four");
}

/// Steelswarm Operator: "{T}: Add {U}. Spend this mana only to cast an
/// artifact spell." / "{T}: Add {U}{U}. Spend this mana only to activate
/// abilities of artifact sources."
#[test]
fn steelswarm_operator_mana_is_for_artifacts() {
    let s = Scenario::new()
        .battlefield(P0, &[STEELSWARM_OPERATOR, GOBLIN_FIREBOMB])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[CHROMATIC_SPHERE, OPT])
        .library(P0, &[ISLAND])
        .build();
    let operator = s.find_on_battlefield(P0, &STEELSWARM_OPERATOR).unwrap();
    let mana: Vec<usize> = s
        .abilities_of(operator)
        .iter()
        .enumerate()
        .filter(|(_, a)| matches!(a, Ability::Activated(x) if x.mana_ability))
        .map(|(i, _)| i)
        .collect();
    let tap = |ability: usize| Payment {
        mana_sources: vec![ManaSource::new(operator, ability, None)],
        ..Payment::from_pool()
    };
    assert!(try_cast(&s, P0, &CHROMATIC_SPHERE, vec![], tap(mana[0])).is_ok());
    assert!(try_cast(&s, P0, &OPT, vec![], tap(mana[0])).is_err());
    assert!(try_cast(&s, P0, &OPT, vec![], tap(mana[1])).is_err());

    let bomb = s.find_on_battlefield(P0, &GOBLIN_FIREBOMB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = Scenario::new().mana(P0, ManaType::Colorless, 5).add_to(&s);
    let index = ability_index(&s, bomb, "Destroy target permanent");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            bomb,
            index,
            vec![Target::Object(angel)],
            tap(mana[1]),
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
}

/// Synthesizer Labship at 2+: "At the beginning of combat on your turn, up
/// to one other target artifact you control becomes an artifact creature
/// with base power and toughness 2/2 and gains flying until end of turn."
#[test]
fn synthesizer_labship_animates_an_artifact_at_combat() {
    let s = Scenario::new()
        .battlefield(P0, &[SYNTHESIZER_LABSHIP, CHROMATIC_SPHERE])
        .counters(P0, &SYNTHESIZER_LABSHIP, charge(), 2)
        .build();
    let sphere = s.find_on_battlefield(P0, &CHROMATIC_SPHERE).unwrap();
    let ship = s.find_on_battlefield(P0, &SYNTHESIZER_LABSHIP).unwrap();
    assert!(!s.is_creature(ship));
    let s = advance_until(&s, |s| s.pending.is_some());
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(sphere)]));
    assert!(s.is_creature(sphere));
    assert!(
        s.characteristics(sphere)
            .unwrap()
            .types
            .contains(&CardType::Artifact)
    );
    assert_eq!((s.power(sphere), s.toughness(sphere)), (Some(2), Some(2)));
    assert!(s.has_keyword(sphere, Keyword::Flying));
    let s = advance_until(&s, |s| s.turn.number == 2);
    assert!(!s.is_creature(sphere), "until end of turn");
}

#[test]
fn synthesizer_labship_does_nothing_below_two_and_is_a_creature_at_nine() {
    let s = Scenario::new()
        .battlefield(P0, &[SYNTHESIZER_LABSHIP, CHROMATIC_SPHERE])
        .counters(P0, &SYNTHESIZER_LABSHIP, charge(), 1)
        .build();
    let s = advance_until(&s, |s| {
        s.turn.step == Step::DeclareAttackers || s.pending.is_some()
    });
    assert!(!matches!(s.pending, Some(Decision::TriggerTargets { .. })) && s.stack.is_empty());

    let s = Scenario::new()
        .battlefield(P0, &[SYNTHESIZER_LABSHIP])
        .counters(P0, &SYNTHESIZER_LABSHIP, charge(), 9)
        .build();
    let ship = s.find_on_battlefield(P0, &SYNTHESIZER_LABSHIP).unwrap();
    assert!(s.is_creature(ship));
    assert_eq!((s.power(ship), s.toughness(ship)), (Some(4), Some(4)));
    assert!(s.has_keyword(ship, Keyword::Flying) && s.has_keyword(ship, Keyword::Vigilance));
}

/// Tractor Beam: "Enchant creature or Spacecraft. When this Aura enters,
/// tap enchanted permanent. You control enchanted permanent. Enchanted
/// permanent doesn't untap during its controller's untap step."
#[test]
fn tractor_beam_steals_and_locks_a_creature() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL, CHROMATIC_SPHERE, SPECIMEN_FREIGHTER])
        .hand(P0, &[TRACTOR_BEAM])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Blue, 4)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let sphere = s.find_on_battlefield(P1, &CHROMATIC_SPHERE).unwrap();
    let freighter = s.find_on_battlefield(P1, &SPECIMEN_FREIGHTER).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &TRACTOR_BEAM,
            vec![Target::Object(sphere)],
            Payment::from_pool()
        )
        .is_err()
    );
    assert!(
        try_cast(
            &s,
            P0,
            &TRACTOR_BEAM,
            vec![Target::Object(freighter)],
            Payment::from_pool()
        )
        .is_ok(),
        "a Spacecraft"
    );

    let s = resolve_top(&cast(
        &s,
        P0,
        &TRACTOR_BEAM,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(s.object(angel).unwrap().controller, P0);
    assert!(s.object(angel).unwrap().tapped);
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain
    });
    assert!(s.object(angel).unwrap().tapped, "doesn't untap");
}

/// Uthros Psionicist: "The second spell you cast each turn costs {2} less
/// to cast."
#[test]
fn uthros_psionicist_discounts_the_second_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[UTHROS_PSIONICIST])
        .hand(P0, &[OPT, SERRA_ANGEL])
        .library(P0, &[ISLAND, ISLAND])
        .mana(P0, ManaType::White, 3)
        .mana(P0, ManaType::Blue, 1)
        .build();
    assert!(
        try_cast(&s, P0, &SERRA_ANGEL, vec![], Payment::from_pool()).is_err(),
        "the first spell pays in full"
    );
    let s = resolve_top(&cast(&s, P0, &OPT, vec![], Payment::from_pool()));
    let s = keep_all(&s);
    let s = cast(&s, P0, &SERRA_ANGEL, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1);
}

/// Uthros Scanship: "When this Spacecraft enters, draw two cards, then
/// discard a card." 8+: a 4/4 flying artifact creature.
#[test]
fn uthros_scanship_loots_on_entering_and_flies_at_eight() {
    let s = Scenario::new()
        .hand(P0, &[UTHROS_SCANSHIP])
        .library(P0, &[ISLAND, SWAMP])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &UTHROS_SCANSHIP,
        vec![],
        Payment::from_pool(),
    )));
    let swamp = s.find_in_hand(P0, &SWAMP).unwrap();
    let s = choose(&s, P0, vec![swamp]);
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    assert!(s.find_in_graveyard(P0, &SWAMP).is_some());
    let ship = s.find_on_battlefield(P0, &UTHROS_SCANSHIP).unwrap();
    assert!(!s.is_creature(ship));

    let s = Scenario::new()
        .battlefield(P0, &[UTHROS_SCANSHIP])
        .counters(P0, &UTHROS_SCANSHIP, charge(), 8)
        .build();
    let ship = s.find_on_battlefield(P0, &UTHROS_SCANSHIP).unwrap();
    assert!(s.is_creature(ship));
    assert_eq!((s.power(ship), s.toughness(ship)), (Some(4), Some(4)));
    assert!(s.has_keyword(ship, Keyword::Flying));
}

/// Weftwalking: "When this enchantment enters, if you cast it, shuffle your
/// hand and graveyard into your library, then draw seven cards."
#[test]
fn weftwalking_shuffles_hand_and_graveyard_away_and_draws_seven() {
    let s = Scenario::new()
        .hand(P0, &[WEFTWALKING, OPT])
        .graveyard(P0, &[LIGHTNING_BOLT])
        .library(P0, &[ISLAND; 6])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let s = resolve_top(&cast(&s, P0, &WEFTWALKING, vec![], Payment::from_pool()));

    let s = resolve_top(&s);

    assert!(s.player(P0).graveyard.is_empty());
    assert_eq!(s.player(P0).hand.len(), 7);
    assert_eq!(s.player(P0).library.len(), 1);
}

/// Weftwalking: "The first spell each player casts during each of their
/// turns may be cast without paying its mana cost" — from hand, not from a
/// zone nothing else lets it be cast from, and not on another player's
/// turn.
#[test]
fn weftwalking_makes_each_players_first_spell_on_their_turn_free() {
    let s = Scenario::new()
        .battlefield(P0, &[WEFTWALKING])
        .hand(P0, &[BEAR_CUB, LLANOWAR_ELVES])
        .graveyard(P0, &[LIGHTNING_BOLT])
        .hand(P1, &[LIGHTNING_BOLT])
        .build();
    let bolt = s.player(P0).graveyard[0];
    assert!(cast_from(&s, P0, bolt, vec![Target::Player(P1)], free()).is_err());

    let s = cast(&s, P0, &BEAR_CUB, vec![], free());

    assert!(
        try_cast(&s, P0, &LLANOWAR_ELVES, vec![], free()).is_err(),
        "only the first spell"
    );
    let theirs = apply(&s, GameAction::pass(P0), &ApplyFlags::NONE).unwrap();
    let bolt = theirs.find_in_hand(P1, &LIGHTNING_BOLT).unwrap();
    assert!(
        cast_from(&theirs, P1, bolt, vec![Target::Player(P0)], free()).is_err(),
        "not during P1's turn"
    );
}
