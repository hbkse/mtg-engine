//! Behaviour tests for The Lost Caverns of Ixalan (LCI) multicolored cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Nicanzil, Current Conductor: exploring a land card lets its controller
/// put a land from hand onto the battlefield tapped; exploring a nonland
/// card puts a +1/+1 counter on Nicanzil.
#[test]
fn nicanzil_rewards_land_and_nonland_explores() {
    let base = || {
        Scenario::new()
            .battlefield(P0, &[NICANZIL_CURRENT_CONDUCTOR])
            .hand(P0, &[RIVER_HERALD_SCOUT, SWAMP])
            .mana(P0, ManaType::Blue, 2)
    };
    let explore = |s: &GameState| {
        resolve_top(&resolve_top(&cast(
            s,
            P0,
            &RIVER_HERALD_SCOUT,
            vec![],
            Payment::from_pool(),
        )))
    };
    // A land card: the Forest goes to hand; then a land from hand, tapped.
    let s = explore(&base().library(P0, &[FOREST]).build());
    assert_eq!(s.stack.len(), 1, "the land trigger");
    let s = resolve_top(&s);
    let swamp = s.find_in_hand(P0, &SWAMP).unwrap();
    let s = choose(&s, P0, vec![swamp]);
    let swamp = s.find_on_battlefield(P0, &SWAMP).expect("the Swamp");
    assert!(s.object(swamp).unwrap().tapped);

    // A nonland card: a counter on Nicanzil.
    let s = explore(&base().library(P0, &[GRIZZLY_BEARS]).build());
    let s = choose(&s, P0, vec![]);
    let nicanzil = s
        .find_on_battlefield(P0, &NICANZIL_CURRENT_CONDUCTOR)
        .unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.power(nicanzil), Some(3));
    assert!(s.stack.is_empty(), "only the nonland trigger");
}

/// Caparocti Sunborn: as it attacks, tapping two untapped artifacts and/or
/// creatures discovers 3.
#[test]
fn caparocti_sunborn_taps_two_to_discover() {
    let mut g = Game::from(
        Scenario::new()
            .battlefield(P0, &[CAPAROCTI_SUNBORN, BEAR_CUB, MIND_STONE])
            .library(P0, &[FOREST, SHOCK, PLAINS])
            .unknown_library(P1, 3),
    );
    let sunborn = g.bf(P0, &CAPAROCTI_SUNBORN);
    let cub = g.bf(P0, &BEAR_CUB);
    let stone = g.bf(P0, &MIND_STONE);
    g.advance_to(1, Step::DeclareAttackers);
    g.attack(P0, &[sunborn], P1);
    g.resolve_top();
    g.s = option(&g.s, P0, 1);
    if g.s.pending.is_some()
        && !matches!(
            g.s.pending,
            Some(Decision::EffectChoice {
                choice: EffectChoice::CastIfAble { .. },
                ..
            })
        )
    {
        g.s = choose(&g.s, P0, vec![cub, stone]);
    }
    assert!(g.s.object(cub).unwrap().tapped && g.s.object(stone).unwrap().tapped);
    // Discover 3 found Shock (the Forest went to the bottom).
    let shock =
        g.s.exile
            .iter()
            .copied()
            .find(|id| g.s.object(*id).unwrap().card.oracle_id == Some(SHOCK))
            .expect("Shock discovered");
    let s = cast_from(
        &g.s,
        P0,
        shock,
        vec![Target::Player(P1)],
        Payment {
            alternative: Some(AlternativeCost::WithoutPayingManaCost),
            ..Payment::default()
        },
    )
    .unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 18);
}

/// Master's Guide-Mural makes a 4/4 Golem; Master's Manufactory makes one
/// only if an artifact entered under your control this turn.
#[test]
fn masters_guide_mural_and_masters_manufactory() {
    let s = Scenario::new()
        .hand(P0, &[MASTERS_GUIDE_MURAL_MASTERS_MANUFACTORY])
        .mana(P0, ManaType::White, 3)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &MASTERS_GUIDE_MURAL_MASTERS_MANUFACTORY,
        vec![],
        Payment::from_pool(),
    )));
    let golem = s.find_on_battlefield_named(P0, "Golem Token").unwrap();
    assert_eq!((s.power(golem), s.toughness(golem)), (Some(4), Some(4)));

    let s = Scenario::new()
        .battlefield(P0, &[MASTERS_GUIDE_MURAL_MASTERS_MANUFACTORY, MIND_STONE])
        .mana(P0, ManaType::White, 6)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let mural = s
        .find_on_battlefield(P0, &MASTERS_GUIDE_MURAL_MASTERS_MANUFACTORY)
        .unwrap();
    let stone = s.find_on_battlefield(P0, &MIND_STONE).unwrap();
    let s = craft(&s, P0, mural, &[stone]);
    // The Manufactory itself just entered: it may make a Golem.
    let manufactory = s
        .find_on_battlefield_named(P0, "Master's Manufactory")
        .unwrap();
    let index = ability_index(&s, manufactory, "Create a 4/4");
    let s = resolve_top(&activate(&s, P0, manufactory, index, vec![], Payment::default()).unwrap());
    assert!(s.find_on_battlefield_named(P0, "Golem Token").is_some());

    // On a turn no artifact entered under your control, it can't.
    let quiet = Scenario::new()
        .battlefield_transformed(P0, &[MASTERS_GUIDE_MURAL_MASTERS_MANUFACTORY])
        .build();
    let manufactory = quiet
        .find_on_battlefield_named(P0, "Master's Manufactory")
        .unwrap();
    assert!(activate(&quiet, P0, manufactory, index, vec![], Payment::default()).is_err());
}

/// Sovereign Okinec Ahau: as it attacks, each creature you control with
/// power above its base power gets that many +1/+1 counters.
#[test]
fn sovereign_okinec_ahau_doubles_down_on_bonuses() {
    let mut g = Game::from(
        Scenario::new()
            .battlefield(P0, &[SOVEREIGN_OKINEC_AHAU, BEAR_CUB, HILL_GIANT])
            .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 2)
            .unknown_library(P0, 3)
            .unknown_library(P1, 3),
    );
    let ahau = g.bf(P0, &SOVEREIGN_OKINEC_AHAU);
    let cub = g.bf(P0, &BEAR_CUB);
    let giant = g.bf(P0, &HILL_GIANT);
    g.advance_to(1, Step::DeclareAttackers);
    g.attack(P0, &[ahau], P1);
    g.resolve_top();
    assert_eq!(g.s.power(cub), Some(6), "2 above its base: 2 more counters");
    assert_eq!(g.s.power(giant), Some(3));
    assert_eq!(g.s.power(ahau), Some(3));
}

/// Molten Collapse: one mode, or both if you descended this turn.
#[test]
fn molten_collapse_chooses_both_only_if_you_descended() {
    let position = |descended: bool| {
        let s = Scenario::new()
            .hand(P0, &[MOLTEN_COLLAPSE])
            .battlefield(P1, &[GRIZZLY_BEARS, SOL_RING])
            .mana(P0, ManaType::Black, 1)
            .mana(P0, ManaType::Red, 1);
        if descended {
            s.graveyard_this_turn(P0, &[SWAMP]).build()
        } else {
            s.build()
        }
    };
    let both = |s: &GameState| {
        let card = s.find_in_hand(P0, &MOLTEN_COLLAPSE).unwrap();
        let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
        let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
        apply(
            s,
            GameAction::cast(P0, card)
                .modes(vec![0, 1])
                .targets(vec![Target::Object(bears), Target::Object(ring)])
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(both(&position(false)).is_err(), "no descent: one mode");
    let s = resolve_top(&both(&position(true)).unwrap());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P1, &SOL_RING).is_none());

    // Descended, one mode is still allowed.
    let s = position(true);
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &MOLTEN_COLLAPSE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
        Some(0),
    ));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P1, &SOL_RING).is_some());
}

/// The Mycotyrant: */* for your Fungi and Saprolings; at your end step, a
/// Fungus that can't block for each time you descended this turn.
#[test]
fn the_mycotyrant_counts_fungi_and_makes_one_per_descent() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_MYCOTYRANT, BROODRAGE_MYCOID, GRIZZLY_BEARS])
        .graveyard_this_turn(P0, &[SWAMP, FOREST, LIGHTNING_BOLT])
        .build();
    let tyrant = s.find_on_battlefield(P0, &THE_MYCOTYRANT).unwrap();
    // Itself and the Mycoid are Fungi.
    assert_eq!((s.power(tyrant), s.toughness(tyrant)), (Some(2), Some(2)));
    assert!(s.has_keyword(tyrant, Keyword::Trample));
    let s = through_end_step(&s);
    // Two lands put into the graveyard: two descents (the Mycoid's own
    // trigger makes a third Fungus).
    let fungi: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Fungus Token")
        .map(|o| o.id)
        .collect();
    assert_eq!(fungi.len(), 3);
    assert_eq!(s.power(tyrant), Some(5));
}

/// Zoyowa Lava-Tongue: if you descended, each opponent may discard a card
/// or sacrifice a permanent; one who didn't is dealt 3 damage.
#[test]
fn zoyowa_lava_tongue_punishes_an_opponent_who_doesnt_pay() {
    let position = || {
        Scenario::new()
            .battlefield(P0, &[ZOYOWA_LAVA_TONGUE])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .hand(P1, &[MOUNTAIN])
            .graveyard_this_turn(P0, &[SWAMP])
            .build()
    };
    let s = position();
    let zoyowa = s.find_on_battlefield(P0, &ZOYOWA_LAVA_TONGUE).unwrap();
    assert!(s.has_keyword(zoyowa, Keyword::Deathtouch));
    let s = through_end_step(&s);
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    // The opponent sacrifices their Bears: no damage.
    let paid = choose(&s, P1, vec![bears]);
    assert!(paid.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(paid.player(P1).life, 20);
    // They decline: 3 damage.
    let declined = choose(&s, P1, vec![]);
    assert_eq!(declined.player(P1).life, 17);
    assert!(declined.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());

    let quiet = Scenario::new()
        .battlefield(P0, &[ZOYOWA_LAVA_TONGUE])
        .build();
    let quiet = through_end_step(&quiet);
    assert_eq!(quiet.player(P1).life, 20);
}

fn named_count(s: &GameState, player: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == player && o.card.name == name)
        .count()
}

/// The card a discover offers and who's asked.
fn discover_offer(s: &GameState) -> (PlayerId, ObjectId) {
    match &s.pending {
        Some(Decision::EffectChoice {
            player,
            choice: EffectChoice::CastIfAble { card, .. },
            ..
        }) => (*player, *card),
        other => panic!("expected a discover cast, got {other:?}"),
    }
}

/// Abuelo, Ancestral Echo: flying and ward {2}; {1}{W}{U} exiles another
/// creature or artifact you control and returns it at the next end step.
#[test]
fn abuelo_blinks_another_creature_or_artifact_at_end_step() {
    let s = Scenario::new()
        .battlefield(P0, &[ABUELO_ANCESTRAL_ECHO, GRIZZLY_BEARS, MIND_STONE])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let abuelo = s.find_on_battlefield(P0, &ABUELO_ANCESTRAL_ECHO).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    assert!(s.has_keyword(abuelo, Keyword::Flying));
    let index = ability_index(&s, abuelo, "Exile another target");
    let go = |target| {
        activate(
            &s,
            P0,
            abuelo,
            index,
            vec![Target::Object(target)],
            Payment::from_pool(),
        )
    };
    assert!(go(abuelo).is_err(), "another");
    assert!(go(giant).is_err(), "you control");
    let s = resolve_top(&go(bears).unwrap());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    let s = through_end_step(&s);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// Akawalli: +2/+2 and trample with four permanent cards in your graveyard,
/// an additional +2/+2 and "can't be blocked by more than one creature" with
/// eight.
#[test]
fn akawalli_grows_with_descend() {
    for (cards, power, trample) in [(3, 3, false), (4, 5, true), (7, 5, true), (8, 7, true)] {
        let s = Scenario::new()
            .battlefield(P0, &[AKAWALLI_THE_SEETHING_TOWER])
            .graveyard(P0, &vec![GRIZZLY_BEARS; cards])
            .build();
        let akawalli = s
            .find_on_battlefield(P0, &AKAWALLI_THE_SEETHING_TOWER)
            .unwrap();
        assert_eq!(s.power(akawalli), Some(power), "{cards} cards");
        assert_eq!(s.has_keyword(akawalli, Keyword::Trample), trample);
    }
    let block = |cards: usize| {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[AKAWALLI_THE_SEETHING_TOWER])
            .battlefield(P1, &[GRIZZLY_BEARS, BEAR_CUB])
            .graveyard(P0, &vec![GRIZZLY_BEARS; cards])
            .build();
        let akawalli = s
            .find_on_battlefield(P0, &AKAWALLI_THE_SEETHING_TOWER)
            .unwrap();
        let s = attack(&s, P0, &[akawalli], P1);
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
        });
        let blockers = s.permanents_controlled_by(P1);
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                blockers
                    .iter()
                    .map(|b| BlockDeclaration {
                        blocker: *b,
                        attacker: akawalli,
                    })
                    .collect(),
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(block(7).is_ok(), "two blockers with seven cards");
    assert!(block(8).is_err(), "one blocker at most with eight");
}

fn heal() -> CardDefinition {
    CardDefinition::instant(OracleId::new("test-heal"), "Test Heal", "{0}")
        .spell(vec![], Effect::gain_life(1))
}

/// Amalia Benavides Aguirre: gaining life makes her explore; when her power
/// is exactly 20 afterwards, all other creatures are destroyed.
#[test]
fn amalia_explores_and_destroys_at_exactly_twenty_power() {
    let go = |counters: u32, top: OracleId| {
        let s = Scenario::new()
            .battlefield(P0, &[AMALIA_BENAVIDES_AGUIRRE, GRIZZLY_BEARS])
            .battlefield(P1, &[HILL_GIANT])
            .counters(
                P0,
                &AMALIA_BENAVIDES_AGUIRRE,
                CounterKind::PlusOnePlusOne,
                counters,
            )
            .card_in_hand(P0, heal())
            .library(P0, &[top])
            .build();
        let heal = s.find_in_hand_named(P0, "Test Heal").unwrap();
        let s = resolve_top(&cast_from(&s, P0, heal, vec![], Payment::default()).unwrap());
        let s = resolve_top(&s);
        if matches!(s.pending, Some(Decision::EffectChoice { .. })) {
            choose(&s, P0, vec![])
        } else {
            s
        }
    };
    // 2 + 17 = 19; a nonland card makes it 20.
    let s = go(17, GRIZZLY_BEARS);
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    let amalia = s
        .find_on_battlefield(P0, &AMALIA_BENAVIDES_AGUIRRE)
        .unwrap();
    assert_eq!(s.power(amalia), Some(20));
    // A land: 19, no destruction.
    let s = go(17, FOREST);
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    // 21 isn't exactly 20.
    let s = go(19, GRIZZLY_BEARS);
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
}

/// The Ancient One can't attack or block without eight permanent cards in
/// your graveyard; {2}{U}{B} loots, and the discarded card's mana value is
/// the number of cards a target player mills.
#[test]
fn the_ancient_one_loots_and_mills() {
    let blocked = |cards: usize| {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[THE_ANCIENT_ONE])
            .graveyard(P0, &vec![GRIZZLY_BEARS; cards])
            .build();
        let one = s.find_on_battlefield(P0, &THE_ANCIENT_ONE).unwrap();
        apply(
            &s,
            GameAction::declare_attackers(
                P0,
                vec![AttackDeclaration {
                    attacker: one,
                    target: AttackTarget::Player(P1),
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
        .is_err()
    };
    assert!(blocked(7));
    assert!(!blocked(8));

    let s = Scenario::new()
        .battlefield(P0, &[THE_ANCIENT_ONE])
        .hand(P0, &[HILL_GIANT])
        .library(P0, &[SAVANNAH_LIONS])
        .unknown_library(P1, 6)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let one = s.find_on_battlefield(P0, &THE_ANCIENT_ONE).unwrap();
    let index = ability_index(&s, one, "Draw a card, then discard");
    let s = resolve_top(&activate(&s, P0, one, index, vec![], Payment::from_pool()).unwrap());
    let giant = s.find_in_hand(P0, &HILL_GIANT).unwrap();
    let s = choose(&s, P0, vec![giant]);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!(s.player(P1).graveyard.len(), 4, "Hill Giant's mana value");
}

/// Anim Pakal: attacking with a non-Gnome creature puts a counter on it and
/// creates that many tapped and attacking Gnomes; Gnomes alone don't.
#[test]
fn anim_pakal_makes_attacking_gnomes() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(
            P0,
            &[ANIM_PAKAL_THOUSANDTH_MOON, GRIZZLY_BEARS, HOTFOOT_GNOME],
        )
        .build();
    let pakal = s
        .find_on_battlefield(P0, &ANIM_PAKAL_THOUSANDTH_MOON)
        .unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let gnome = s.find_on_battlefield(P0, &HOTFOOT_GNOME).unwrap();
    let alone = attack(&s, P0, &[gnome], P1);
    assert!(alone.stack.is_empty(), "only a Gnome attacked");
    let s = resolve_top(&attack(&s, P0, &[bears], P1));
    assert_eq!(s.power(pakal), Some(2));
    assert_eq!(named_count(&s, P0, "Gnome Token"), 1);
    let token = s.find_on_battlefield_named(P0, "Gnome Token").unwrap();
    assert!(s.object(token).unwrap().tapped);
    assert!(
        s.objects_matching(&ObjectFilter::creature().attacking(), P0, None)
            .contains(&token)
    );
}

/// Bartolomé del Presidio: sacrifice another creature or artifact for a
/// +1/+1 counter.
#[test]
fn bartolome_sacrifices_for_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[BARTOLOME_DEL_PRESIDIO, GRIZZLY_BEARS, MIND_STONE])
        .build();
    let bartolome = s.find_on_battlefield(P0, &BARTOLOME_DEL_PRESIDIO).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let stone = s.find_on_battlefield(P0, &MIND_STONE).unwrap();
    let index = ability_index(&s, bartolome, "Sacrifice another");
    let go = |s: &GameState, victim| {
        activate(
            s,
            P0,
            bartolome,
            index,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(victim)],
                ..Payment::default()
            },
        )
    };
    assert!(go(&s, bartolome).is_err(), "another");
    let s = resolve_top(&go(&s, bears).unwrap());
    let s = resolve_top(&go(&s, stone).unwrap());
    assert_eq!(
        (s.power(bartolome), s.toughness(bartolome)),
        (Some(4), Some(3))
    );
}

/// The Belligerent: crew 3; attacking makes a Treasure and lets you cast
/// spells from the top of your library until end of turn.
#[test]
fn the_belligerent_plays_from_the_top_of_your_library() {
    let s = Scenario::new()
        .step(Step::BeginningOfCombat)
        .battlefield(P0, &[THE_BELLIGERENT, HILL_GIANT, MOUNTAIN])
        .library(P0, &[LIGHTNING_BOLT, FOREST])
        .build();
    let ship = s.find_on_battlefield(P0, &THE_BELLIGERENT).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let crew = ability_index(&s, ship, "Crew");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            ship,
            crew,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Tap(vec![giant])],
                ..Payment::default()
            },
        )
        .unwrap(),
    );
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = resolve_top(&attack(&s, P0, &[ship], P1));
    let treasures = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Treasure Token")
        .count();
    assert_eq!(treasures, 1);
    let s = activate(&s, P0, mountain, 0, vec![], Payment::default()).unwrap();
    let top = s.player(P0).library[0];
    let s = resolve_top(
        &cast_from(&s, P0, top, vec![Target::Player(P1)], Payment::from_pool()).unwrap(),
    );
    assert_eq!(
        s.player(P1).life,
        17,
        "Lightning Bolt from the top of the library"
    );
}

/// Captain Storm: an artifact you control entering puts a +1/+1 counter on a
/// Pirate you control; a non-artifact doesn't.
#[test]
fn captain_storm_grows_pirates_for_artifacts() {
    let s = Scenario::new()
        .battlefield(P0, &[CAPTAIN_STORM_COSMIUM_RAIDER])
        .hand(P0, &[MIND_STONE, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 2)
        .mana(P0, ManaType::Green, 2)
        .build();
    let storm = s
        .find_on_battlefield(P0, &CAPTAIN_STORM_COSMIUM_RAIDER)
        .unwrap();
    let s = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert!(s.stack.is_empty(), "not an artifact");
    let s = resolve_top(&cast(&s, P0, &MIND_STONE, vec![], Payment::from_pool()));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(storm)]));
    assert_eq!(s.power(storm), Some(3));
}

/// Deepfathom Echo: at the beginning of combat it explores, then you may have
/// it become a copy of another creature you control until end of turn.
#[test]
fn deepfathom_echo_explores_and_may_copy_another_creature() {
    let setup = || {
        Scenario::new()
            .battlefield(P0, &[DEEPFATHOM_ECHO, HILL_GIANT, BEAR_CUB])
            .library(P0, &[FOREST, SWAMP])
            .unknown_library(P1, 3)
            .build()
    };
    let at_combat = |s: &GameState| {
        resolve_top(&advance_until(s, |s| {
            s.turn.step == Step::BeginningOfCombat && !s.stack.is_empty()
        }))
    };
    let s = at_combat(&setup());
    assert!(s.find_in_hand(P0, &FOREST).is_some(), "a land goes to hand");
    let echo = s.find_on_battlefield(P0, &DEEPFATHOM_ECHO).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let s = option(&s, P0, 1);
    let s = choose(&s, P0, vec![giant]);
    assert_eq!(face_name(&s, echo), "Hill Giant");
    let s = through_end_step(&s);
    assert_eq!(face_name(&s, echo), "Hill Giant", "through the end step");
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::Upkeep
    });
    assert_eq!(face_name(&s, echo), "Deepfathom Echo", "until end of turn");

    let s = at_combat(&setup());
    let s = option(&s, P0, 0);
    let echo = s.find_on_battlefield(P0, &DEEPFATHOM_ECHO).unwrap();
    assert_eq!(face_name(&s, echo), "Deepfathom Echo");
}

/// Gishath, Sun's Avatar: combat damage reveals that many cards; any number
/// of Dinosaur creature cards go onto the battlefield, the rest to the bottom.
#[test]
fn gishath_puts_revealed_dinosaurs_onto_the_battlefield() {
    let s = Scenario::new()
        .battlefield(P0, &[GISHATH_SUNS_AVATAR])
        .library(
            P0,
            &[
                COLOSSADACTYL,
                FOREST,
                PANICKED_ALTISAUR,
                GRIZZLY_BEARS,
                FOREST,
                FOREST,
                FOREST,
                COLOSSADACTYL,
            ],
        )
        .build();
    let gishath = s.find_on_battlefield(P0, &GISHATH_SUNS_AVATAR).unwrap();
    assert!(s.has_keyword(gishath, Keyword::Haste) && s.has_keyword(gishath, Keyword::Trample));
    let s = hit_unblocked(&s, gishath);
    let s = resolve_top(&s);
    let first = find_in_library(&s, P0, &COLOSSADACTYL).unwrap();
    let altisaur = find_in_library(&s, P0, &PANICKED_ALTISAUR).unwrap();
    let s = choose(&s, P0, vec![first, altisaur]);
    let s = if matches!(s.pending, Some(Decision::EffectChoice { .. })) {
        let cards = match &s.pending {
            Some(Decision::EffectChoice {
                choice: EffectChoice::OrderCards { cards, .. },
                ..
            }) => cards.clone(),
            _ => vec![],
        };
        choose(&s, P0, cards)
    } else {
        s
    };
    assert!(s.find_on_battlefield(P0, &COLOSSADACTYL).is_some());
    assert!(s.find_on_battlefield(P0, &PANICKED_ALTISAUR).is_some());
    assert_eq!(
        s.player(P0).library.len(),
        6,
        "the other six stay in the library"
    );
    assert_eq!(s.player(P1).life, 13);
}

/// Itzquinth, Firstborn of Gishath: pay {2} as it enters for a Dinosaur you
/// control to deal its power to another target creature.
#[test]
fn itzquinth_pays_two_for_a_dinosaur_bite() {
    let setup = || {
        Scenario::new()
            .battlefield(P0, &[COLOSSADACTYL])
            .battlefield(P1, &[HILL_GIANT])
            .hand(P0, &[ITZQUINTH_FIRSTBORN_OF_GISHATH])
            .mana(P0, ManaType::Red, 1)
            .mana(P0, ManaType::Green, 1)
            .mana(P0, ManaType::Colorless, 2)
            .build()
    };
    let s = setup();
    let dino = s.find_on_battlefield(P0, &COLOSSADACTYL).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ITZQUINTH_FIRSTBORN_OF_GISHATH,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let s = pay(&s, P0, Some(Payment::from_pool()));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(dino), Target::Object(dino)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "another creature"
    );
    let s = resolve_top(&choose_targets(
        &s,
        P0,
        vec![Target::Object(dino), Target::Object(giant)],
    ));
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some(), "4 damage");

    let s = resolve_top(&cast(
        &setup(),
        P0,
        &ITZQUINTH_FIRSTBORN_OF_GISHATH,
        vec![],
        Payment::from_pool(),
    ));
    let s = pay(&resolve_top(&s), P0, None);
    assert!(s.stack.is_empty());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
}

/// Kellan, Daring Traveler: attacking reveals the top card; a creature card
/// with mana value 3 or less goes to your hand, otherwise you may mill it.
/// Journey On makes one Map plus one per opponent controlling an artifact.
#[test]
fn kellan_reveals_on_attack_and_journeys_on() {
    let attack_with_top = |top: OracleId| {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[KELLAN_DARING_TRAVELER_JOURNEY_ON])
            .library(P0, &[top, FOREST])
            .build();
        let kellan = s
            .find_on_battlefield(P0, &KELLAN_DARING_TRAVELER_JOURNEY_ON)
            .unwrap();
        resolve_top(&attack(&s, P0, &[kellan], P1))
    };
    let s = attack_with_top(GRIZZLY_BEARS);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.pending.is_none(), "no choice");
    let s = attack_with_top(HILL_GIANT);
    assert!(s.find_in_hand(P0, &HILL_GIANT).is_none(), "mana value 4");
    let s = option(&s, P0, 1);
    assert!(s.find_in_graveyard(P0, &HILL_GIANT).is_some());
    let s = attack_with_top(FOREST);
    let s = option(&s, P0, 0);
    assert!(
        find_in_library(&s, P0, &FOREST).is_some(),
        "declined: stays on top"
    );
    let s = attack_with_top(SHOCK);
    assert!(s.find_in_hand(P0, &SHOCK).is_none(), "not a creature card");
    // Putting it into the graveyard isn't milling (701.17a): an opponent's
    // Bruvac doesn't double it.
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[KELLAN_DARING_TRAVELER_JOURNEY_ON])
        .battlefield(P1, &[BRUVAC_THE_GRANDILOQUENT])
        .library(P0, &[HILL_GIANT, FOREST, ISLAND])
        .build();
    let kellan = s
        .find_on_battlefield(P0, &KELLAN_DARING_TRAVELER_JOURNEY_ON)
        .unwrap();
    let s = option(&resolve_top(&attack(&s, P0, &[kellan], P1)), P0, 1);
    assert!(s.find_in_graveyard(P0, &HILL_GIANT).is_some());
    assert!(find_in_library(&s, P0, &FOREST).is_some(), "only that card");

    let journey = |theirs: &[OracleId]| {
        let s = Scenario::new()
            .hand(P0, &[KELLAN_DARING_TRAVELER_JOURNEY_ON])
            .battlefield(P1, theirs)
            .mana(P0, ManaType::Green, 1)
            .build();
        let card = s
            .find_in_hand(P0, &KELLAN_DARING_TRAVELER_JOURNEY_ON)
            .unwrap();
        let s = resolve_top(&cast_adventure(&s, P0, card, vec![], Payment::from_pool()).unwrap());
        named_count(&s, P0, "Map Token")
    };
    assert_eq!(journey(&[GRIZZLY_BEARS]), 1);
    assert_eq!(journey(&[MIND_STONE]), 2);
}

/// Kutzil: opponents can't cast spells during your turn; a creature with
/// power greater than its base power dealing combat damage draws a card.
#[test]
fn kutzil_stops_opponents_casting_and_draws_for_pumped_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[KUTZIL_MALAMET_EXEMPLAR])
        .hand(P1, &[SHOCK])
        .mana(P1, ManaType::Red, 1)
        .build();
    let s = act(&s, GameAction::pass(P0));
    assert!(
        try_cast(
            &s,
            P1,
            &SHOCK,
            vec![Target::Player(P0)],
            Payment::from_pool()
        )
        .is_err(),
        "during your turn"
    );
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[KUTZIL_MALAMET_EXEMPLAR])
        .hand(P1, &[SHOCK])
        .mana(P1, ManaType::Red, 1)
        .build();
    assert!(
        try_cast(
            &s,
            P1,
            &SHOCK,
            vec![Target::Player(P0)],
            Payment::from_pool()
        )
        .is_ok(),
        "during their own turn"
    );

    let hit = |counters: u32| {
        let s = Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS])
            .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, counters)
            .battlefield(P0, &[KUTZIL_MALAMET_EXEMPLAR])
            .library(P0, &[FOREST, FOREST])
            .build();
        let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
        let s = hit_unblocked(&s, bears);
        let s = if s.stack.is_empty() {
            s
        } else {
            resolve_top(&s)
        };
        s.player(P0).hand.len()
    };
    assert_eq!(hit(1), 1, "power 3 over its base power 2");
    assert_eq!(hit(0), 0);
}

/// Palani's Hatcher: other Dinosaurs have haste; two Eggs enter; at the
/// beginning of combat an Egg is sacrificed and a 3/3 Dinosaur created.
#[test]
fn palanis_hatcher_hatches_eggs() {
    let s = Scenario::new()
        .battlefield(P0, &[COLOSSADACTYL])
        .hand(P0, &[PALANIS_HATCHER])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let dino = s.find_on_battlefield(P0, &COLOSSADACTYL).unwrap();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &PALANIS_HATCHER,
        vec![],
        Payment::from_pool(),
    )));
    assert!(s.has_keyword(dino, Keyword::Haste));
    let hatcher = s.find_on_battlefield(P0, &PALANIS_HATCHER).unwrap();
    assert!(!s.has_keyword(hatcher, Keyword::Haste), "other Dinosaurs");
    assert_eq!(named_count(&s, P0, "Dinosaur Egg Token"), 2);
    let egg = s
        .find_on_battlefield_named(P0, "Dinosaur Egg Token")
        .unwrap();
    assert_eq!((s.power(egg), s.toughness(egg)), (Some(0), Some(1)));

    let s = advance_until(&s, |s| {
        s.turn.step == Step::BeginningOfCombat && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    let victim = s
        .find_on_battlefield_named(P0, "Dinosaur Egg Token")
        .unwrap();
    let s = choose(&s, P0, vec![victim]);
    assert_eq!(named_count(&s, P0, "Dinosaur Egg Token"), 1);
    assert_eq!(
        named_count(&s, P0, "Dinosaur Token"),
        1,
        "the 3/3 from the Hatcher"
    );
}

/// Quintorius Kand: +1 makes a 3/2 Spirit; -3 discovers 4, and casting a
/// spell from exile deals 2 damage to each opponent and gains 2 life.
#[test]
fn quintorius_kand_makes_spirits_and_punishes_exile_casts() {
    let s = Scenario::new().battlefield(P0, &[QUINTORIUS_KAND]).build();
    let kand = s.find_on_battlefield(P0, &QUINTORIUS_KAND).unwrap();
    let index = ability_index(&s, kand, "Create a 3/2");
    let s = resolve_top(&activate(&s, P0, kand, index, vec![], Payment::default()).unwrap());
    let spirit = s.find_on_battlefield_named(P0, "Spirit Token").unwrap();
    assert_eq!((s.power(spirit), s.toughness(spirit)), (Some(3), Some(2)));

    let s = Scenario::new()
        .battlefield(P0, &[QUINTORIUS_KAND])
        .library(P0, &[GRIZZLY_BEARS])
        .build();
    let kand = s.find_on_battlefield(P0, &QUINTORIUS_KAND).unwrap();
    let index = ability_index(&s, kand, "Discover 4");
    let s = resolve_top(&activate(&s, P0, kand, index, vec![], Payment::default()).unwrap());
    let (_, bears) = discover_offer(&s);
    let s = cast_from(
        &s,
        P0,
        bears,
        vec![],
        Payment {
            alternative: Some(AlternativeCost::WithoutPayingManaCost),
            ..Payment::default()
        },
    )
    .unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).life, 22);
}

/// Quintorius Kand's -6 exiles graveyard cards for {R} each and lets you play
/// them this turn.
#[test]
fn quintorius_kand_exiles_the_graveyard_for_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[QUINTORIUS_KAND])
        .counters(P0, &QUINTORIUS_KAND, CounterKind::Loyalty, 2)
        .graveyard(P0, &[GRIZZLY_BEARS, SHOCK, FOREST])
        .build();
    let kand = s.find_on_battlefield(P0, &QUINTORIUS_KAND).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let shock = s.find_in_graveyard(P0, &SHOCK).unwrap();
    let index = ability_index(&s, kand, "Exile any number");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            kand,
            index,
            vec![Target::Object(bears), Target::Object(shock)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 2);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some(), "not targeted");
    let shock = exiled(&s, &SHOCK);
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            shock,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 18, "played from exile this turn");
}

/// Saheeli, the Sun's Brilliance: a hasty artifact copy of another creature
/// or artifact you control, sacrificed at the next end step.
#[test]
fn saheeli_copies_a_creature_for_a_turn() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[SAHEELI_THE_SUNS_BRILLIANCE, GRIZZLY_BEARS, MIND_STONE],
        )
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let saheeli = s
        .find_on_battlefield(P0, &SAHEELI_THE_SUNS_BRILLIANCE)
        .unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let index = ability_index(&s, saheeli, "Create a token");
    let go = |target| {
        activate(
            &s,
            P0,
            saheeli,
            index,
            vec![Target::Object(target)],
            Payment::from_pool(),
        )
    };
    assert!(go(saheeli).is_err(), "another");
    assert!(go(giant).is_err(), "you control");
    let s = resolve_top(&go(bears).unwrap());
    let copy = s
        .find_all_on_battlefield(P0, &GRIZZLY_BEARS)
        .into_iter()
        .find(|id| s.object(*id).unwrap().card.is_token)
        .expect("a token copy");
    let chars = s.characteristics(copy).unwrap();
    assert!(chars.has_type(CardType::Artifact) && chars.has_type(CardType::Creature));
    assert!(s.has_keyword(copy, Keyword::Haste));
    let s = through_end_step(&s);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(
        s.find_all_on_battlefield(P0, &GRIZZLY_BEARS).len(),
        1,
        "the copy is gone"
    );
}

/// Squirming Emergence: a nonland permanent card in your graveyard with mana
/// value at most the number of permanent cards there returns to the battlefield.
#[test]
fn squirming_emergence_returns_a_card_by_graveyard_size() {
    let s = Scenario::new()
        .hand(P0, &[SQUIRMING_EMERGENCE])
        .graveyard(P0, &[HILL_GIANT, GRIZZLY_BEARS, BEAR_CUB])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let giant = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &SQUIRMING_EMERGENCE,
            vec![Target::Object(giant)],
            Payment::from_pool()
        )
        .is_err(),
        "mana value 4 with three permanent cards"
    );
    let s2 = Scenario::new()
        .hand(P0, &[SQUIRMING_EMERGENCE])
        .graveyard(P0, &[HILL_GIANT, GRIZZLY_BEARS, BEAR_CUB, FOREST])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let giant = s2.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    let forest = s2.find_in_graveyard(P0, &FOREST).unwrap();
    assert!(
        try_cast(
            &s2,
            P0,
            &SQUIRMING_EMERGENCE,
            vec![Target::Object(forest)],
            Payment::from_pool()
        )
        .is_err(),
        "nonland only"
    );
    let s2 = resolve_top(&cast(
        &s2,
        P0,
        &SQUIRMING_EMERGENCE,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert!(s2.find_on_battlefield(P0, &HILL_GIANT).is_some());
}

/// Uchbenbak, the Great Mistake: from your graveyard for {4}{U}{B} with eight
/// or more permanent cards there, at sorcery speed, with a finality counter.
#[test]
fn uchbenbak_returns_from_the_graveyard_with_descend() {
    let setup = |others: usize| {
        Scenario::new()
            .graveyard(P0, &[UCHBENBAK_THE_GREAT_MISTAKE])
            .graveyard(P0, &vec![GRIZZLY_BEARS; others])
            .mana(P0, ManaType::Blue, 1)
            .mana(P0, ManaType::Black, 1)
            .mana(P0, ManaType::Colorless, 4)
            .build()
    };
    let s = setup(6);
    let card = s
        .find_in_graveyard(P0, &UCHBENBAK_THE_GREAT_MISTAKE)
        .unwrap();
    let index = ability_index(&s, card, "Return this card");
    assert!(
        activate(&s, P0, card, index, vec![], Payment::from_pool()).is_err(),
        "seven permanent cards"
    );
    let s = setup(7);
    let card = s
        .find_in_graveyard(P0, &UCHBENBAK_THE_GREAT_MISTAKE)
        .unwrap();
    let s = resolve_top(&activate(&s, P0, card, index, vec![], Payment::from_pool()).unwrap());
    let uchbenbak = s
        .find_on_battlefield(P0, &UCHBENBAK_THE_GREAT_MISTAKE)
        .unwrap();
    assert_eq!(
        s.object(uchbenbak)
            .unwrap()
            .counter(&CounterKind::finality()),
        1
    );
    assert!(
        s.has_keyword(uchbenbak, Keyword::Vigilance) && s.has_keyword(uchbenbak, Keyword::Menace)
    );
}

/// Vito, Fanatic of Aclazotz: the first sacrifice each turn gains 2 life,
/// the second drains each opponent for 2, the third makes a 4/3 flying
/// Vampire Demon.
#[test]
fn vito_rewards_the_first_three_sacrifices_each_turn() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                VITO_FANATIC_OF_ACLAZOTZ,
                BARTOLOME_DEL_PRESIDIO,
                GRIZZLY_BEARS,
                BEAR_CUB,
                SAVANNAH_LIONS,
            ],
        )
        .build();
    let bartolome = s.find_on_battlefield(P0, &BARTOLOME_DEL_PRESIDIO).unwrap();
    let index = ability_index(&s, bartolome, "Sacrifice another");
    let victims = [
        s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap(),
        s.find_on_battlefield(P0, &BEAR_CUB).unwrap(),
        s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap(),
    ];
    let mut s = s;
    let mut snapshots = vec![];
    for victim in victims {
        s = activate(
            &s,
            P0,
            bartolome,
            index,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(victim)],
                ..Payment::default()
            },
        )
        .unwrap();
        while !s.stack.is_empty() {
            s = resolve_top(&s);
        }
        snapshots.push((s.player(P0).life, s.player(P1).life));
    }
    assert_eq!(snapshots[0], (22, 20), "first: gain 2");
    assert_eq!(snapshots[1], (22, 18), "second: each opponent loses 2");
    assert_eq!(snapshots[2], (22, 18), "third: a token");
    let demon = s
        .find_on_battlefield_named(P0, "Vampire Demon Token")
        .unwrap();
    assert_eq!((s.power(demon), s.toughness(demon)), (Some(4), Some(3)));
    assert!(s.has_keyword(demon, Keyword::Flying));
}

/// Vito sacrificed together with other permanents still triggers for them
/// (603.10a), and its ability keeps counting its resolutions after Vito is
/// gone (113.7a): after a first resolution on the battlefield, the two
/// sacrificed with it are the second and the third.
#[test]
fn vito_counts_resolutions_after_it_is_sacrificed() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                VITO_FANATIC_OF_ACLAZOTZ,
                BARTOLOME_DEL_PRESIDIO,
                SAVANNAH_LIONS,
                GRIZZLY_BEARS,
                BEAR_CUB,
            ],
        )
        .hand(P0, &[BRINGER_OF_THE_LAST_GIFT])
        .mana(P0, ManaType::Black, 8)
        .build();
    let bartolome = s.find_on_battlefield(P0, &BARTOLOME_DEL_PRESIDIO).unwrap();
    let index = ability_index(&s, bartolome, "Sacrifice another");
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let mut s = activate(
        &s,
        P0,
        bartolome,
        index,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Sacrifice(lions)],
            ..Payment::default()
        },
    )
    .unwrap();
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    assert_eq!(s.player(P0).life, 22, "first: gain 2");
    let mut s = resolve_top(&cast(
        &s,
        P0,
        &BRINGER_OF_THE_LAST_GIFT,
        vec![],
        Payment::from_pool(),
    ));
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    assert!(
        s.find_on_battlefield(P0, &VITO_FANATIC_OF_ACLAZOTZ)
            .is_none()
    );
    // Bartolome, the Bears and the Cub: the second, third and fourth times.
    assert_eq!((s.player(P0).life, s.player(P1).life), (22, 18));
    assert!(
        s.find_on_battlefield_named(P0, "Vampire Demon Token")
            .is_some()
    );
}

/// Wail of the Forgotten: choose one; with eight or more permanent cards in
/// your graveyard as you cast it, one or more.
#[test]
fn wail_of_the_forgotten_chooses_more_with_descend() {
    let cast_modes = |s: &GameState, targets: Vec<Target>, modes: Vec<usize>| {
        let card = s.find_in_hand(P0, &WAIL_OF_THE_FORGOTTEN).unwrap();
        let action = GameAction::cast(P0, card)
            .targets(targets)
            .payment(Payment::from_pool());
        let action = if modes.len() == 1 {
            action.mode(modes[0])
        } else {
            action.modes(modes)
        };
        apply(s, action.build(), &ApplyFlags::NONE)
    };
    let setup = |graveyard: usize| {
        Scenario::new()
            .hand(P0, &[WAIL_OF_THE_FORGOTTEN])
            .hand(P1, &[FOREST])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .graveyard(P0, &vec![GRIZZLY_BEARS; graveyard])
            .library(P0, &[SWAMP, SHOCK, MOUNTAIN, FOREST])
            .mana(P0, ManaType::Blue, 1)
            .mana(P0, ManaType::Black, 1)
            .build()
    };
    let s = setup(7);
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        cast_modes(
            &s,
            vec![Target::Object(bears), Target::Player(P1)],
            vec![0, 1]
        )
        .is_err(),
        "seven cards: one mode"
    );
    let one = resolve_top(&cast_modes(&s, vec![Target::Object(bears)], vec![0]).unwrap());
    assert!(one.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
    let one = resolve_top(&cast_modes(&s, vec![Target::Player(P1)], vec![1]).unwrap());
    assert!(one.find_in_graveyard(P1, &FOREST).is_some());
    let looked = resolve_top(&cast_modes(&s, vec![], vec![2]).unwrap());
    let swamp = find_in_library(&looked, P0, &SWAMP).unwrap();
    let looked = choose(&looked, P0, vec![swamp]);
    assert!(looked.find_in_hand(P0, &SWAMP).is_some());
    assert!(looked.find_in_graveyard(P0, &SHOCK).is_some());
    assert!(looked.find_in_graveyard(P0, &MOUNTAIN).is_some());

    let s = setup(8);
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let both = resolve_top(
        &cast_modes(
            &s,
            vec![Target::Object(bears), Target::Player(P1)],
            vec![0, 1],
        )
        .unwrap(),
    );
    let forest = both.find_in_hand(P1, &FOREST).unwrap();
    let both = choose(&both, P1, vec![forest]);
    assert!(both.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
    assert!(both.find_in_graveyard(P1, &FOREST).is_some());
}
