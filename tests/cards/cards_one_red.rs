//! Behaviour tests for the red Phyrexia: All Will Be One (ONE) cards: each
//! test casts, activates, triggers or attacks with the card and checks the
//! result against its oracle text.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn oil_counter() -> CounterKind {
    CounterKind::Named("oil".into())
}

fn oil_on(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&oil_counter())
}

/// Whether the action is refused.
fn refused(s: &GameState, action: GameAction) -> bool {
    apply(s, action, &ApplyFlags::NONE).is_err()
}

/// Whether a "you may" is waiting for an answer.
fn is_optional(s: &GameState) -> bool {
    matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Optional { .. },
            ..
        })
    )
}

/// Answers a pending proliferate choosing `targets`; with none to choose
/// the engine may not ask at all.
fn proliferate_choosing(s: &GameState, targets: Vec<Target>) -> GameState {
    match s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::Proliferate { .. },
            ..
        }) => choose_targets(s, P0, targets),
        _ => s.clone(),
    }
}

/// The upkeep of `turn` (P0's on odd turns), with its triggers on the stack;
/// the position starts in the end step before it.
fn to_upkeep_triggers(s: &GameState, turn: u32) -> GameState {
    advance_until(s, |s| {
        s.turn.number == turn && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    })
}

/// A position in the end step of turn 2 (P1's), so that P0's upkeep of turn
/// 3 is the next upkeep but one.
fn before_upkeeps() -> Scenario {
    Scenario::new()
        .turn(2)
        .active_player(P1)
        .step(Step::End)
        .unknown_library(P0, 8)
        .unknown_library(P1, 8)
}

/// Awaken the Sleeper: gain control until end of turn, untap, haste; "if
/// it's equipped, you may destroy all Equipment attached to that creature".
#[test]
fn awaken_the_sleeper_steals_untaps_and_may_destroy_equipment() {
    let plain = Scenario::new()
        .battlefield_tapped(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[AWAKEN_THE_SLEEPER])
        .mana(P0, ManaType::Red, 4)
        .build();
    let bears = plain.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &plain,
        P0,
        &AWAKEN_THE_SLEEPER,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.pending.is_none(), "not equipped: nothing to ask");
    assert_eq!(s.object(bears).unwrap().controller, P0);
    assert!(!s.object(bears).unwrap().tapped);
    assert!(s.has_keyword(bears, Keyword::Haste));

    let equipped = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .attached(P1, &ANCESTRAL_BLADE, P1, &GRIZZLY_BEARS)
        .hand(P0, &[AWAKEN_THE_SLEEPER])
        .mana(P0, ManaType::Red, 4)
        .build();
    let bears = equipped.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let asked = resolve_top(&cast(
        &equipped,
        P0,
        &AWAKEN_THE_SLEEPER,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(is_optional(&asked));
    let kept = option(&asked, P0, 0);
    assert!(kept.find_on_battlefield(P1, &ANCESTRAL_BLADE).is_some());
    let destroyed = option(&asked, P0, 1);
    assert!(
        destroyed
            .find_on_battlefield(P1, &ANCESTRAL_BLADE)
            .is_none()
    );
    assert!(destroyed.find_in_graveyard(P1, &ANCESTRAL_BLADE).is_some());
}

/// Axiom Engraver: enters with two oil counters; "{T}, Remove an oil
/// counter from this creature, Discard a card: Draw a card."
#[test]
fn axiom_engraver_discards_to_draw() {
    let s = Scenario::new()
        .hand(P0, &[AXIOM_ENGRAVER])
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &AXIOM_ENGRAVER, vec![], Payment::from_pool()));
    let engraver = s.find_on_battlefield(P0, &AXIOM_ENGRAVER).unwrap();
    assert_eq!(oil_on(&s, engraver), 2);

    let s = Scenario::new()
        .battlefield(P0, &[AXIOM_ENGRAVER])
        .counters(P0, &AXIOM_ENGRAVER, oil_counter(), 2)
        .hand(P0, &[ISLAND])
        .library(P0, &[FOREST])
        .build();
    let engraver = s.find_on_battlefield(P0, &AXIOM_ENGRAVER).unwrap();
    let island = s.find_in_hand(P0, &ISLAND).unwrap();
    let index = ability_index(&s, engraver, "Discard a card: Draw a card");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            engraver,
            index,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Discard(island)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert_eq!(oil_on(&s, engraver), 1);
    assert!(s.find_in_graveyard(P0, &ISLAND).is_some());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Cacophony Scamp: combat damage to a player lets you sacrifice it to
/// proliferate; when it dies it deals damage equal to its power.
#[test]
fn cacophony_scamp_sacrifices_to_proliferate_and_pings_when_it_dies() {
    let mut s = Scenario::new().battlefield(P0, &[CACOPHONY_SCAMP]).build();
    s.player_mut(P1).set_poison(1);
    let scamp = s.find_on_battlefield(P0, &CACOPHONY_SCAMP).unwrap();
    let asked = resolve_top(&hit_unblocked(&s, scamp));
    // Decline.
    let declined = choose(&asked, P0, vec![]);
    assert!(declined.find_on_battlefield(P0, &CACOPHONY_SCAMP).is_some());
    assert_eq!(declined.player(P1).poison(), 1);
    // Sacrifice it.
    let s = choose(&asked, P0, vec![scamp]);
    let s = proliferate_choosing(&s, vec![Target::Player(P1)]);
    assert_eq!(s.player(P1).poison(), 2);
    assert!(s.find_in_graveyard(P0, &CACOPHONY_SCAMP).is_some());
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 20 - 1 - 1, "combat damage and its death");
}

/// Capricious Hellraiser: costs {3} less with nine or more cards in your
/// graveyard; when it enters, exile three cards at random from your
/// graveyard and you may cast a free copy of a noncreature, nonland one.
#[test]
fn capricious_hellraiser_costs_less_and_copies_an_exiled_spell() {
    let ten = [GRIZZLY_BEARS; 9];
    let s = Scenario::new()
        .graveyard(P0, &ten)
        .hand(P0, &[CAPRICIOUS_HELLRAISER])
        .mana(P0, ManaType::Red, 3)
        .build();
    assert!(try_cast(&s, P0, &CAPRICIOUS_HELLRAISER, vec![], Payment::from_pool()).is_ok());
    let few = Scenario::new()
        .graveyard(P0, &[GRIZZLY_BEARS; 8])
        .hand(P0, &[CAPRICIOUS_HELLRAISER])
        .mana(P0, ManaType::Red, 3)
        .build();
    assert!(
        try_cast(
            &few,
            P0,
            &CAPRICIOUS_HELLRAISER,
            vec![],
            Payment::from_pool()
        )
        .is_err()
    );

    let s = Scenario::new()
        .graveyard(P0, &[GRIZZLY_BEARS, ISLAND, LIGHTNING_BOLT])
        .hand(P0, &[CAPRICIOUS_HELLRAISER])
        .mana(P0, ManaType::Red, 6)
        .build();
    let mut s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &CAPRICIOUS_HELLRAISER,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(s.exile.len(), 3, "all three exiled");
    if matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseObjects { .. },
            ..
        })
    ) {
        let bolt = exiled(&s, &LIGHTNING_BOLT);
        s = choose(&s, P0, vec![bolt]);
    }
    let Some(Decision::EffectChoice {
        choice: EffectChoice::CastCopy { copy, .. },
        ..
    }) = &s.pending
    else {
        panic!("expected to be offered the copy, got {:?}", s.pending);
    };
    let s = cast_from(&s, P0, *copy, vec![Target::Player(P1)], free()).unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 17, "the copied Lightning Bolt");
}

/// Chimney Rabble: haste; when it enters, create a 1/1 red Phyrexian Goblin.
#[test]
fn chimney_rabble_makes_a_phyrexian_goblin() {
    let s = Scenario::new()
        .hand(P0, &[CHIMNEY_RABBLE])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &CHIMNEY_RABBLE,
        vec![],
        Payment::from_pool(),
    )));
    let goblin = s
        .find_on_battlefield_named(P0, "Phyrexian Goblin Token")
        .unwrap();
    assert_eq!(s.power(goblin), Some(1));
    let rabble = s.find_on_battlefield(P0, &CHIMNEY_RABBLE).unwrap();
    assert!(s.has_keyword(rabble, Keyword::Haste));
}

/// Churning Reservoir: an oil counter at your upkeep on another nontoken
/// artifact or creature you control.
#[test]
fn churning_reservoir_puts_oil_on_another_permanent_each_upkeep() {
    let s = before_upkeeps()
        .battlefield(P0, &[CHURNING_RESERVOIR, GRIZZLY_BEARS])
        .build();
    let reservoir = s.find_on_battlefield(P0, &CHURNING_RESERVOIR).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    // Not itself.
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    assert!(refused(
        &s,
        GameAction::ChooseTargets {
            player: P0,
            targets: vec![Target::Object(reservoir)],
        }
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert_eq!(oil_on(&s, bears), 1);
}

/// Churning Reservoir: "{2}, {T}: Create a 1/1 red Phyrexian Goblin.
/// Activate only if an oil counter was removed from a permanent you
/// controlled this turn or a permanent with an oil counter on it was put
/// into a graveyard this turn."
#[test]
fn churning_reservoir_needs_oil_to_have_been_removed_or_lost() {
    let start = Scenario::new()
        .battlefield(P0, &[CHURNING_RESERVOIR, GRIZZLY_BEARS, ATMOSPHERE_SURGEON])
        .counters(P0, &GRIZZLY_BEARS, oil_counter(), 1)
        .counters(P0, &ATMOSPHERE_SURGEON, oil_counter(), 1)
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Colorless, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let reservoir = start.find_on_battlefield(P0, &CHURNING_RESERVOIR).unwrap();
    let bears = start.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let surgeon = start.find_on_battlefield(P0, &ATMOSPHERE_SURGEON).unwrap();
    let index = ability_index(&start, reservoir, "Create a 1/1 red Phyrexian Goblin");
    assert!(
        activate(&start, P0, reservoir, index, vec![], Payment::from_pool()).is_err(),
        "nothing has happened to oil yet"
    );
    // A permanent with an oil counter dies.
    // (Atmosphere Surgeon's cast trigger resolves first.)
    let died = resolve_top(&resolve_top(&cast(
        &start,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    )));
    let s =
        resolve_top(&activate(&died, P0, reservoir, index, vec![], Payment::from_pool()).unwrap());
    assert!(
        s.find_on_battlefield_named(P0, "Phyrexian Goblin Token")
            .is_some()
    );
    // An oil counter is removed from a permanent you control.
    let removed_index = ability_index(&start, surgeon, "Remove an oil counter");
    let removed = resolve_top(
        &activate(
            &start,
            P0,
            surgeon,
            removed_index,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(
        activate(&removed, P0, reservoir, index, vec![], Payment::from_pool()).is_ok(),
        "removed oil counts"
    );
}

/// Exuberant Fuseling: +1/+0 for each oil counter; gets one when it enters
/// and whenever another creature or artifact you control dies.
#[test]
fn exuberant_fuseling_grows_when_your_permanents_die() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[EXUBERANT_FUSELING, LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &EXUBERANT_FUSELING,
        vec![],
        Payment::from_pool(),
    )));
    let fuseling = s.find_on_battlefield(P0, &EXUBERANT_FUSELING).unwrap();
    assert_eq!(oil_on(&s, fuseling), 1, "when it enters");
    assert_eq!(s.power(fuseling), Some(1));
    // Their creature dies: no counter.
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    assert_eq!(oil_on(&s, fuseling), 1);
    // Yours: counter.
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(oil_on(&s, fuseling), 2);
    assert_eq!(s.power(fuseling), Some(2));
}

/// Forgehammer Centurion: an oil counter when another creature or artifact
/// you control dies; when it attacks you may remove two to stop a creature
/// from blocking.
#[test]
fn forgehammer_centurion_removes_oil_to_stop_a_blocker() {
    let s = Scenario::new()
        .battlefield(P0, &[FORGEHAMMER_CENTURION, GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let centurion = s.find_on_battlefield(P0, &FORGEHAMMER_CENTURION).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    )));
    assert_eq!(oil_on(&s, centurion), 1);

    let s = Scenario::new()
        .battlefield(P0, &[FORGEHAMMER_CENTURION])
        .battlefield(P1, &[BEAR_CUB])
        .counters(P0, &FORGEHAMMER_CENTURION, oil_counter(), 2)
        .build();
    let centurion = s.find_on_battlefield(P0, &FORGEHAMMER_CENTURION).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let attacked = attack(&s, P0, &[centurion], P1);
    let asked = resolve_top(&attacked);
    assert!(is_optional(&asked));
    // Decline.
    let declined = option(&asked, P0, 0);
    assert_eq!(oil_on(&declined, centurion), 2);
    // Accept: both removed, the Cub can't block.
    let s = option(&asked, P0, 1);
    assert_eq!(oil_on(&s, centurion), 0);
    let s = choose_targets(&s, P0, vec![Target::Object(cub)]);
    let s = resolve_top(&s);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(refused(
        &s,
        GameAction::declare_blockers(
            P1,
            vec![BlockDeclaration {
                blocker: cub,
                attacker: centurion,
            }]
        )
        .build()
    ));
}

/// Free from Flesh: +2/+2 until end of turn and two oil counters.
#[test]
fn free_from_flesh_pumps_and_adds_oil() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[FREE_FROM_FLESH])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FREE_FROM_FLESH,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(bears), Some(4));
    assert_eq!(s.toughness(bears), Some(4));
    assert_eq!(oil_on(&s, bears), 2);
}

/// Furnace Punisher: at each player's upkeep, 2 damage to them unless they
/// control two or more basic lands.
#[test]
fn furnace_punisher_punishes_players_without_two_basic_lands() {
    let s = before_upkeeps()
        .step(Step::End)
        .battlefield(P0, &[FURNACE_PUNISHER, FOREST])
        .battlefield(P1, &[FOREST, FOREST])
        .build();
    // P1's upkeep (turn 2 is over; turn 4 is theirs): skip to the next ones.
    let s = to_upkeep_triggers(&s, 3);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 18, "one basic land: 2 damage");
    let s = advance_until(&s, |s| {
        s.turn.number == 4 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 20, "two basic lands: none");
}

/// Furnace Strider: enters with two oil counters; "Remove an oil counter:
/// Target creature you control gains haste until end of turn."
#[test]
fn furnace_strider_grants_haste_by_removing_oil() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[FURNACE_STRIDER])
        .mana(P0, ManaType::Red, 5)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FURNACE_STRIDER,
        vec![],
        Payment::from_pool(),
    ));
    let strider = s.find_on_battlefield(P0, &FURNACE_STRIDER).unwrap();
    assert_eq!(oil_on(&s, strider), 2);
    let index = ability_index(&s, strider, "gains haste");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            strider,
            index,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.has_keyword(bears, Keyword::Haste));
    assert_eq!(oil_on(&s, strider), 1);
}

/// Gleeful Demolition: destroy target artifact; three Goblins only if you
/// controlled it.
#[test]
fn gleeful_demolition_makes_goblins_for_your_own_artifact() {
    let s = Scenario::new()
        .battlefield(P0, &[DROSS_SKULLBOMB])
        .battlefield(P1, &[SURGICAL_SKULLBOMB, GRIZZLY_BEARS])
        .hand(P0, &[GLEEFUL_DEMOLITION, GLEEFUL_DEMOLITION])
        .mana(P0, ManaType::Red, 2)
        .build();
    let mine = s.find_on_battlefield(P0, &DROSS_SKULLBOMB).unwrap();
    let theirs = s.find_on_battlefield(P1, &SURGICAL_SKULLBOMB).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &GLEEFUL_DEMOLITION,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err(),
        "artifacts only"
    );
    let after = resolve_top(&cast(
        &s,
        P0,
        &GLEEFUL_DEMOLITION,
        vec![Target::Object(theirs)],
        Payment::from_pool(),
    ));
    assert!(after.find_in_graveyard(P1, &SURGICAL_SKULLBOMB).is_some());
    assert!(
        after
            .find_on_battlefield_named(P0, "Phyrexian Goblin Token")
            .is_none()
    );
    let after = resolve_top(&cast(
        &s,
        P0,
        &GLEEFUL_DEMOLITION,
        vec![Target::Object(mine)],
        Payment::from_pool(),
    ));
    let goblins = after
        .objects_matching(&ObjectFilter::creature().you_control(), P0, None)
        .len();
    assert_eq!(goblins, 3);
}

/// Hazardous Blast: 1 damage to each creature your opponents control, and
/// they can't block this turn, even creatures that arrive later.
#[test]
fn hazardous_blast_damages_opponents_creatures_and_stops_blocking() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .battlefield(P1, &[BEAR_CUB, ISLAND, ISLAND, ISLAND])
        .hand(P0, &[HAZARDOUS_BLAST])
        .hand(P1, &[CHROME_PROWLER])
        .unknown_library(P1, 3)
        .mana(P0, ManaType::Red, 4)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &HAZARDOUS_BLAST,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(cub).unwrap().damage, 1);
    assert_eq!(s.object(bears).unwrap().damage, 0, "yours aren't hurt");
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bears], P1);
    // P1 flashes in a creature after the Blast resolved.
    let s = act(&s, GameAction::pass(P0));
    let islands: Vec<ObjectId> = s
        .objects_matching(
            &ObjectFilter::permanent().with_type(CardType::Land),
            P1,
            None,
        )
        .into_iter()
        .collect();
    let s = resolve_top(&cast(
        &s,
        P1,
        &CHROME_PROWLER,
        vec![],
        Payment::tap(&islands),
    ));
    let s = choose_targets(&s, P1, vec![Target::Object(angel)]);
    let s = resolve_top(&s);
    let prowler = s.find_on_battlefield(P1, &CHROME_PROWLER).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    for blocker in [cub, prowler] {
        assert!(refused(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker,
                    attacker: bears,
                }]
            )
            .build()
        ));
    }
}

/// Koth, Fire of Resistance: +2 searches for a basic Mountain; −3 deals
/// damage equal to your Mountains; −7 gives an emblem dealing 4 damage
/// when a Mountain enters.
#[test]
fn koth_fire_of_resistance_searches_for_a_mountain() {
    let s = Scenario::new()
        .battlefield(P0, &[KOTH_FIRE_OF_RESISTANCE])
        .library(P0, &[FOREST, MOUNTAIN, ISLAND])
        .build();
    let koth = s.find_on_battlefield(P0, &KOTH_FIRE_OF_RESISTANCE).unwrap();
    let index = ability_index(&s, koth, "+2:");
    let s = resolve_top(&activate(&s, P0, koth, index, vec![], Payment::from_pool()).unwrap());
    let mountain = find_in_library(&s, P0, &MOUNTAIN).unwrap();
    let s = choose(&s, P0, vec![mountain]);
    assert!(s.find_in_hand(P0, &MOUNTAIN).is_some());
    assert!(s.find_in_hand(P0, &FOREST).is_none());
    assert_eq!(s.object(koth).unwrap().counter(&CounterKind::Loyalty), 6);
}

#[test]
fn koth_fire_of_resistance_damages_by_mountains() {
    let s = Scenario::new()
        .battlefield(P0, &[KOTH_FIRE_OF_RESISTANCE, MOUNTAIN, MOUNTAIN, FOREST])
        .battlefield(P1, &[SERRA_ANGEL, GRIZZLY_BEARS])
        .build();
    let koth = s.find_on_battlefield(P0, &KOTH_FIRE_OF_RESISTANCE).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let index = ability_index(&s, koth, "−3:");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            koth,
            index,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(
        s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some(),
        "2 damage"
    );
}

#[test]
fn koth_fire_of_resistance_emblem_burns_when_a_mountain_enters() {
    let with_emblem = |land: OracleId| {
        let s = Scenario::new()
            .battlefield(P0, &[KOTH_FIRE_OF_RESISTANCE])
            .counters(P0, &KOTH_FIRE_OF_RESISTANCE, CounterKind::Loyalty, 4)
            .hand(P0, &[land])
            .build();
        let koth = s.find_on_battlefield(P0, &KOTH_FIRE_OF_RESISTANCE).unwrap();
        let index = ability_index(&s, koth, "−7:");
        resolve_top(&activate(&s, P0, koth, index, vec![], Payment::from_pool()).unwrap())
    };
    // A Forest doesn't trigger it.
    let s = play_land(&with_emblem(FOREST), P0, &FOREST);
    assert!(s.stack.is_empty());
    let s = play_land(&with_emblem(MOUNTAIN), P0, &MOUNTAIN);
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 16);
}

/// Kuldotha Cackler: trample; when it attacks it gets +X/+0, X the number
/// of permanents you control with oil counters.
#[test]
fn kuldotha_cackler_grows_by_oil_permanents() {
    let s = Scenario::new()
        .battlefield(P0, &[KULDOTHA_CACKLER, GRIZZLY_BEARS, DROSS_SKULLBOMB])
        .battlefield(P1, &[BEAR_CUB])
        .counters(P0, &GRIZZLY_BEARS, oil_counter(), 1)
        .counters(P0, &DROSS_SKULLBOMB, oil_counter(), 3)
        .counters(P1, &BEAR_CUB, oil_counter(), 1)
        .build();
    let cackler = s.find_on_battlefield(P0, &KULDOTHA_CACKLER).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = resolve_top(&attack(&s, P0, &[cackler], P1));
    assert_eq!(s.power(cackler), Some(4), "two of yours have oil: 2 + 2");
}

/// Magmatic Sprinter: haste; when it enters, put two oil counters on target
/// artifact or creature you control; at your end step return it unless you
/// remove two oil counters from it.
#[test]
fn magmatic_sprinter_returns_unless_you_remove_oil() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[MAGMATIC_SPRINTER])
        .mana(P0, ManaType::Red, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MAGMATIC_SPRINTER,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert_eq!(oil_on(&s, bears), 2);

    let with_oil = Scenario::new()
        .battlefield(P0, &[MAGMATIC_SPRINTER])
        .counters(P0, &MAGMATIC_SPRINTER, oil_counter(), 2)
        .unknown_library(P1, 3)
        .build();
    let sprinter = with_oil
        .find_on_battlefield(P0, &MAGMATIC_SPRINTER)
        .unwrap();
    let end = advance_until(&with_oil, |s| {
        s.turn.step == Step::End && !s.stack.is_empty()
    });
    let asked = resolve_top(&end);
    assert!(matches!(
        asked.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChoiceOf { .. },
            ..
        })
    ));
    let paid = option(&asked, P0, 0);
    assert_eq!(oil_on(&paid, sprinter), 0);
    assert!(paid.find_on_battlefield(P0, &MAGMATIC_SPRINTER).is_some());
    let returned = option(&asked, P0, 1);
    assert!(returned.find_in_hand(P0, &MAGMATIC_SPRINTER).is_some());

    let none = Scenario::new()
        .battlefield(P0, &[MAGMATIC_SPRINTER])
        .unknown_library(P1, 3)
        .build();
    let end = advance_until(&none, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&end);
    assert!(
        s.find_in_hand(P0, &MAGMATIC_SPRINTER).is_some(),
        "no choice"
    );
}

/// Molten Rebuke: choose one or both: 5 damage to a creature or planeswalker
/// and/or destroy target Equipment.
#[test]
fn molten_rebuke_modes() {
    let build = || {
        Scenario::new()
            .battlefield(P1, &[SERRA_ANGEL])
            .attached(P1, &ANCESTRAL_BLADE, P1, &SERRA_ANGEL)
            .hand(P0, &[MOLTEN_REBUKE])
            .mana(P0, ManaType::Red, 5)
            .build()
    };
    let s = build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let sword = s.find_on_battlefield(P1, &ANCESTRAL_BLADE).unwrap();
    let card = s.find_in_hand(P0, &MOLTEN_REBUKE).unwrap();
    let cast_modes = |modes: Vec<usize>, targets: Vec<Target>| {
        resolve_top(&act(
            &s,
            GameAction::cast(P0, card)
                .targets(targets)
                .modes(modes)
                .payment(Payment::from_pool())
                .build(),
        ))
    };
    let both = cast_modes(
        vec![0, 1],
        vec![Target::Object(angel), Target::Object(sword)],
    );
    assert!(both.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    assert!(both.find_in_graveyard(P1, &ANCESTRAL_BLADE).is_some());
    // Only the first mode: the Equipment is untouched (the Angel is a 5/5
    // with the Blade, so 5 damage kills it).
    let first = cast_modes(vec![0], vec![Target::Object(angel)]);
    assert!(first.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    assert!(first.find_on_battlefield(P1, &ANCESTRAL_BLADE).is_some());
    // Only the second mode.
    let second = cast_modes(vec![1], vec![Target::Object(sword)]);
    assert!(second.find_in_graveyard(P1, &ANCESTRAL_BLADE).is_some());
    assert!(second.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
    // The Equipment mode takes an Equipment only.
    assert!(
        apply(
            &s,
            GameAction::cast(P0, card)
                .targets(vec![Target::Object(angel)])
                .modes(vec![1])
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

/// Oxidda Finisher: affinity for Equipment; trample.
#[test]
fn oxidda_finisher_costs_less_for_each_equipment() {
    let two = Scenario::new()
        .battlefield(
            P0,
            &[SWORD_OF_FORGE_AND_FRONTIER, SWORD_OF_FORGE_AND_FRONTIER],
        )
        .hand(P0, &[OXIDDA_FINISHER])
        .mana(P0, ManaType::Red, 5)
        .build();
    assert!(try_cast(&two, P0, &OXIDDA_FINISHER, vec![], Payment::from_pool()).is_ok());
    let one = Scenario::new()
        .battlefield(P0, &[SWORD_OF_FORGE_AND_FRONTIER])
        .battlefield(P1, &[SWORD_OF_FORGE_AND_FRONTIER])
        .hand(P0, &[OXIDDA_FINISHER])
        .mana(P0, ManaType::Red, 5)
        .build();
    assert!(
        try_cast(&one, P0, &OXIDDA_FINISHER, vec![], Payment::from_pool()).is_err(),
        "only yours count"
    );
}

/// Rebel Salvo: affinity for Equipment; 5 damage to a creature or
/// planeswalker, which loses indestructible until end of turn.
#[test]
fn rebel_salvo_kills_an_indestructible_creature() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .counters(
            P1,
            &GRIZZLY_BEARS,
            CounterKind::Named("indestructible".into()),
            1,
        )
        .hand(P0, &[REBEL_SALVO])
        .mana(P0, ManaType::Red, 3)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &REBEL_SALVO,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err(),
        "a creature or planeswalker"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &REBEL_SALVO,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());

    let cheap = Scenario::new()
        .battlefield(
            P0,
            &[SWORD_OF_FORGE_AND_FRONTIER, SWORD_OF_FORGE_AND_FRONTIER],
        )
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[REBEL_SALVO])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = cheap.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &cheap,
            P0,
            &REBEL_SALVO,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_ok(),
        "two Equipment: {{R}}"
    );
}

/// Red Sun's Twilight: destroy up to X artifacts; with X of 5 or more, a
/// hasty token copy of each one destroyed, exiled at the next end step.
#[test]
fn red_suns_twilight_copies_destroyed_artifacts_with_x_five() {
    let build = || {
        Scenario::new()
            .battlefield(P1, &[DROSS_SKULLBOMB, SURGICAL_SKULLBOMB, CHROME_PROWLER])
            .counters(
                P1,
                &CHROME_PROWLER,
                CounterKind::Named("indestructible".into()),
                1,
            )
            .hand(P0, &[RED_SUNS_TWILIGHT])
            .mana(P0, ManaType::Red, 7)
            .unknown_library(P0, 3)
            .unknown_library(P1, 3)
            .build()
    };
    let s = build();
    let dross = s.find_on_battlefield(P1, &DROSS_SKULLBOMB).unwrap();
    let surgical = s.find_on_battlefield(P1, &SURGICAL_SKULLBOMB).unwrap();
    let prowler = s.find_on_battlefield(P1, &CHROME_PROWLER).unwrap();
    // X = 5: three targets, but the indestructible one isn't destroyed and
    // isn't copied.
    let targets = vec![
        Target::Object(dross),
        Target::Object(surgical),
        Target::Object(prowler),
    ];
    let after = resolve_top(&cast_x(
        &s,
        P0,
        &RED_SUNS_TWILIGHT,
        targets.clone(),
        5,
        Payment::from_pool(),
    ));
    assert!(after.find_in_graveyard(P1, &DROSS_SKULLBOMB).is_some());
    assert!(after.find_in_graveyard(P1, &SURGICAL_SKULLBOMB).is_some());
    assert!(after.find_on_battlefield(P1, &CHROME_PROWLER).is_some());
    let copies = after
        .objects_matching(
            &ObjectFilter::permanent().you_control().token(true),
            P0,
            None,
        )
        .len();
    assert_eq!(copies, 2, "a token copy of each artifact destroyed");
    let copy = after
        .find_on_battlefield_named(P0, "Dross Skullbomb")
        .unwrap();
    assert!(after.has_keyword(copy, Keyword::Haste));
    // At the beginning of the next end step they're exiled.
    let end = advance_until(&after, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let end = resolve_top(&end);
    assert!(
        end.find_on_battlefield_named(P0, "Dross Skullbomb")
            .is_none()
    );
    assert!(
        end.find_on_battlefield_named(P0, "Surgical Skullbomb")
            .is_none()
    );
    // X = 4: no copies.
    let s = Scenario::new().mana(P0, ManaType::Red, 6).add_to(&s);
    let four = resolve_top(&cast_x(
        &s,
        P0,
        &RED_SUNS_TWILIGHT,
        vec![Target::Object(dross)],
        4,
        Payment::from_pool(),
    ));
    assert!(four.find_in_graveyard(P1, &DROSS_SKULLBOMB).is_some());
    assert!(
        four.objects_matching(&ObjectFilter::permanent().you_control(), P0, None)
            .is_empty()
    );
}

/// Red Sun's Twilight rulings: a destroyed artifact that was copying
/// something makes a token of what it copied (608.2h), and the tokens
/// gain haste after they're created, so a copy of one has no haste
/// (707.2).
#[test]
fn red_suns_twilight_copies_as_last_existed_and_haste_isnt_copiable() {
    let s = Scenario::new()
        .battlefield(P1, &[ORNITHOPTER])
        .hand(P0, &[CLONE, RED_SUNS_TWILIGHT, CLONE])
        .mana(P0, ManaType::Blue, 8)
        .mana(P0, ManaType::Red, 7)
        .build();
    let thopter = s.find_on_battlefield(P1, &ORNITHOPTER).unwrap();
    let clone = s.find_in_hand(P0, &CLONE).unwrap();
    let s = resolve_top(&cast_from(&s, P0, clone, vec![], Payment::from_pool()).unwrap());
    let s = choose(&s, P0, vec![thopter]);
    let cloned = s.find_on_battlefield(P0, &ORNITHOPTER).unwrap();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &RED_SUNS_TWILIGHT,
        vec![Target::Object(cloned)],
        5,
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &CLONE).is_some());
    let token = s
        .find_on_battlefield(P0, &ORNITHOPTER)
        .expect("a token of the Ornithopter the Clone was");
    assert!(s.object(token).unwrap().card.is_token);
    assert!(s.has_keyword(token, Keyword::Haste));
    // A Clone copying the token: no haste.
    let s = resolve_top(&cast(&s, P0, &CLONE, vec![], Payment::from_pool()));
    let s = choose(&s, P0, vec![token]);
    let second = s
        .find_all_on_battlefield(P0, &ORNITHOPTER)
        .into_iter()
        .find(|id| !s.object(*id).unwrap().card.is_token)
        .expect("the second Clone, as an Ornithopter");
    assert!(!s.has_keyword(second, Keyword::Haste));
}

/// Resistance Skywarden: reach and menace.
#[test]
fn resistance_skywarden_has_reach_and_menace() {
    let s = Scenario::new()
        .battlefield(P0, &[RESISTANCE_SKYWARDEN])
        .build();
    let warden = s.find_on_battlefield(P0, &RESISTANCE_SKYWARDEN).unwrap();
    assert!(s.has_keyword(warden, Keyword::Reach));
    assert!(s.has_keyword(warden, Keyword::Menace));
    assert_eq!(s.power(warden), Some(5));
}

/// Sawblade Scamp: haste; noncreature spells add oil; "{T}, Remove an oil
/// counter from this creature: It deals 1 damage to each opponent."
#[test]
fn sawblade_scamp_pings_by_removing_oil() {
    let s = Scenario::new()
        .battlefield(P0, &[SAWBLADE_SCAMP])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let scamp = s.find_on_battlefield(P0, &SAWBLADE_SCAMP).unwrap();
    let index = ability_index(&s, scamp, "1 damage to each opponent");
    assert!(
        activate(&s, P0, scamp, index, vec![], Payment::from_pool()).is_err(),
        "no counter"
    );
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    )));
    assert_eq!(oil_on(&s, scamp), 1);
    let s = resolve_top(&activate(&s, P0, scamp, index, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P1).life, 20 - 3 - 1);
    assert_eq!(oil_on(&s, scamp), 0);
}

/// Shrapnel Slinger: when it enters, you may sacrifice a creature; when you
/// do, destroy target artifact an opponent controls.
#[test]
fn shrapnel_slinger_sacrifices_a_creature_to_destroy_an_artifact() {
    let start = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, DROSS_SKULLBOMB])
        .battlefield(P1, &[SURGICAL_SKULLBOMB])
        .hand(P0, &[SHRAPNEL_SLINGER])
        .mana(P0, ManaType::Red, 2)
        .build();
    let bears = start.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let mine = start.find_on_battlefield(P0, &DROSS_SKULLBOMB).unwrap();
    let theirs = start.find_on_battlefield(P1, &SURGICAL_SKULLBOMB).unwrap();
    let asked = resolve_top(&resolve_top(&cast(
        &start,
        P0,
        &SHRAPNEL_SLINGER,
        vec![],
        Payment::from_pool(),
    )));
    // Decline.
    let declined = choose(&asked, P0, vec![]);
    assert!(declined.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(
        declined
            .find_on_battlefield(P1, &SURGICAL_SKULLBOMB)
            .is_some()
    );
    // Sacrifice the Bears.
    let s = choose(&asked, P0, vec![bears]);
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert!(
        refused(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(mine)],
            }
        ),
        "an artifact an opponent controls"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(theirs)]));
    assert!(s.find_in_graveyard(P1, &SURGICAL_SKULLBOMB).is_some());
}

/// Solphim, Mayhem Dominus: noncombat damage from your sources to an
/// opponent or their permanents is doubled; "{1}{R/P}{R/P}, Discard two
/// cards: Put an indestructible counter on Solphim."
#[test]
fn solphim_doubles_noncombat_damage_to_opponents_things() {
    let s = Scenario::new()
        .battlefield(P0, &[SOLPHIM_MAYHEM_DOMINUS, GRIZZLY_BEARS])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 3)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let to_player = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(to_player.player(P1).life, 14, "6 damage");
    let to_creature = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(
        to_creature.find_in_graveyard(P1, &SERRA_ANGEL).is_some(),
        "6 damage kills a 4/4 that 3 wouldn't"
    );
    let to_yours = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(
        to_yours.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some(),
        "your own permanent takes 3, undoubled"
    );
    assert_eq!(to_yours.object(bears).map(|o| o.damage), None);
    // Combat damage isn't doubled.
    let solphim = s.find_on_battlefield(P0, &SOLPHIM_MAYHEM_DOMINUS).unwrap();
    let hit = hit_unblocked(&s, solphim);
    assert_eq!(hit.player(P1).life, 15);
}

#[test]
fn solphim_gets_an_indestructible_counter_for_two_discards() {
    let s = Scenario::new()
        .battlefield(P0, &[SOLPHIM_MAYHEM_DOMINUS])
        .hand(P0, &[ISLAND, FOREST])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let solphim = s.find_on_battlefield(P0, &SOLPHIM_MAYHEM_DOMINUS).unwrap();
    let island = s.find_in_hand(P0, &ISLAND).unwrap();
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let index = ability_index(&s, solphim, "indestructible counter");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            solphim,
            index,
            vec![],
            Payment {
                additional: vec![
                    AdditionalCost::Discard(island),
                    AdditionalCost::Discard(forest),
                ],
                phyrexian_life: 1,
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert_eq!(s.player(P0).life, 18, "one {{R/P}} paid with life");
    assert!(s.has_keyword(solphim, Keyword::Indestructible));
    assert!(s.player(P0).hand.is_empty());
}

/// Urabrask's Anointer: when it enters, X damage to any target, X the number
/// of permanents you control with oil counters.
#[test]
fn urabrasks_anointer_deals_damage_for_oil_permanents() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, DROSS_SKULLBOMB])
        .counters(P0, &GRIZZLY_BEARS, oil_counter(), 1)
        .counters(P0, &DROSS_SKULLBOMB, oil_counter(), 2)
        .hand(P0, &[URABRASKS_ANOINTER])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &URABRASKS_ANOINTER,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 18, "two permanents with oil");
}

/// Urabrask's Forge: each combat on your turn, an oil counter and an X/1
/// Horror with trample and haste, sacrificed at the next end step.
#[test]
fn urabrasks_forge_makes_a_horror_each_combat() {
    let s = Scenario::new()
        .battlefield(P0, &[URABRASKS_FORGE])
        .counters(P0, &URABRASKS_FORGE, oil_counter(), 2)
        .build();
    let forge = s.find_on_battlefield(P0, &URABRASKS_FORGE).unwrap();
    let s = advance_until(&s, |s| {
        s.turn.step == Step::BeginningOfCombat && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    assert_eq!(oil_on(&s, forge), 3);
    let horror = s
        .find_on_battlefield_named(P0, "Phyrexian Horror Token")
        .unwrap();
    assert_eq!(s.power(horror), Some(3));
    assert_eq!(s.toughness(horror), Some(1));
    assert!(s.has_keyword(horror, Keyword::Trample));
    assert!(s.has_keyword(horror, Keyword::Haste));
    let end = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let end = resolve_top(&end);
    assert!(
        end.find_on_battlefield_named(P0, "Phyrexian Horror Token")
            .is_none()
    );
}

/// Vindictive Flamestoker: "{6}{R}, Sacrifice this creature: Discard your
/// hand, then draw four cards." costs {1} less for each oil counter.
#[test]
fn vindictive_flamestoker_wheels_your_hand() {
    let build = |oil: u32, mana: u32| {
        Scenario::new()
            .battlefield(P0, &[VINDICTIVE_FLAMESTOKER])
            .counters(P0, &VINDICTIVE_FLAMESTOKER, oil_counter(), oil)
            .hand(P0, &[ISLAND, FOREST])
            .library(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, ISLAND])
            .mana(P0, ManaType::Red, mana)
            .build()
    };
    let s = build(3, 4);
    let stoker = s.find_on_battlefield(P0, &VINDICTIVE_FLAMESTOKER).unwrap();
    let index = ability_index(&s, stoker, "Discard your hand");
    let s = resolve_top(&activate(&s, P0, stoker, index, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_graveyard(P0, &ISLAND).is_some());
    assert_eq!(s.player(P0).hand.len(), 4);
    assert!(s.find_in_graveyard(P0, &VINDICTIVE_FLAMESTOKER).is_some());
    let s = build(2, 4);
    let stoker = s.find_on_battlefield(P0, &VINDICTIVE_FLAMESTOKER).unwrap();
    assert!(
        activate(&s, P0, stoker, index, vec![], Payment::from_pool()).is_err(),
        "two counters: {{4}}{{R}}"
    );
}

/// Volt Charge: 3 damage to any target, then proliferate.
#[test]
fn volt_charge_deals_damage_and_proliferates() {
    let mut s = Scenario::new()
        .hand(P0, &[VOLT_CHARGE])
        .mana(P0, ManaType::Red, 3)
        .build();
    s.player_mut(P1).set_poison(1);
    let s = resolve_top(&cast(
        &s,
        P0,
        &VOLT_CHARGE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = proliferate_choosing(&s, vec![Target::Player(P1)]);
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(s.player(P1).poison(), 2);
}

/// Ribskiff: a Vehicle with toxic 2; when it enters, draw a card.
#[test]
fn ribskiff_draws_and_poisons_when_crewed() {
    let s = Scenario::new()
        .battlefield(P0, &[SERRA_ANGEL])
        .hand(P0, &[RIBSKIFF])
        .library(P0, &[ISLAND])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &RIBSKIFF,
        vec![],
        Payment::from_pool(),
    )));
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    let ribskiff = s.find_on_battlefield(P0, &RIBSKIFF).unwrap();
    assert_eq!(s.power(ribskiff), None, "not a creature yet");
    // Summoning sick, so crew it on a later turn: a Scenario Ribskiff.
    let s = Scenario::new()
        .battlefield(P0, &[SERRA_ANGEL, RIBSKIFF])
        .build();
    let ribskiff = s.find_on_battlefield(P0, &RIBSKIFF).unwrap();
    let angel2 = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let _ = angel;
    let i = ability_index(&s, ribskiff, "Crew");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            ribskiff,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Tap(vec![angel2])],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    let s = hit_unblocked(&s, ribskiff);
    assert_eq!(s.player(P1).life, 16);
    assert_eq!(s.player(P1).poison(), 2);
}

/// Soulless Jailer: permanent cards in graveyards can't enter the
/// battlefield; noncreature spells can't be cast from graveyards or exile.
#[test]
fn soulless_jailer_keeps_graveyards_shut() {
    let s = Scenario::new()
        .battlefield(P0, &[SOULLESS_JAILER])
        .graveyard(P1, &[GRIZZLY_BEARS])
        .graveyard(P0, &[DAYDREAM])
        .hand(P0, &[REANIMATE])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::White, 3)
        .build();
    let bears = s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap();
    let reanimated = resolve_top(&cast(
        &s,
        P0,
        &REANIMATE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(
        reanimated.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none(),
        "can't enter"
    );
    assert!(reanimated.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    let id = s.find_in_graveyard(P0, &DAYDREAM).unwrap();
    let flashback = Payment {
        alternative: Some(AlternativeCost::Flashback),
        ..Payment::from_pool()
    };
    let target = Target::Object(s.find_on_battlefield(P0, &SOULLESS_JAILER).unwrap());
    assert!(
        cast_from(&s, P0, id, vec![target], flashback.clone()).is_err(),
        "a noncreature spell from a graveyard"
    );
    // Without it, the flashback works.
    let free = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .graveyard(P0, &[DAYDREAM])
        .mana(P0, ManaType::White, 3)
        .build();
    let id = free.find_in_graveyard(P0, &DAYDREAM).unwrap();
    let target = Target::Object(free.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap());
    assert!(cast_from(&free, P0, id, vec![target], flashback).is_ok());
}

/// Staff of Compleation: five abilities.
#[test]
fn staff_of_compleation_abilities() {
    let s = Scenario::new()
        .battlefield(P0, &[STAFF_OF_COMPLEATION, GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB])
        .library(P0, &[ISLAND])
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let staff = s.find_on_battlefield(P0, &STAFF_OF_COMPLEATION).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    // Destroy target permanent you own (1 life).
    let index = ability_index(&s, staff, "Destroy target permanent you own");
    assert!(
        activate(
            &s,
            P0,
            staff,
            index,
            vec![Target::Object(cub)],
            Payment::from_pool()
        )
        .is_err(),
        "one you own"
    );
    let destroyed = resolve_top(
        &activate(
            &s,
            P0,
            staff,
            index,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(destroyed.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(destroyed.player(P0).life, 19);
    // Mana for 2 life.
    let mana = activate_for_mana(&s, P0, staff, 1, Payment::from_pool(), ManaType::Green).unwrap();
    assert_eq!(mana.player(P0).life, 18);
    assert_eq!(mana.player(P0).mana_pool.get(ManaType::Green), 1);
    // Proliferate for 3 life.
    let mut with_poison = s.clone();
    with_poison.player_mut(P1).set_poison(1);
    let index = ability_index(&s, staff, "Proliferate");
    let prolif = resolve_top(
        &activate(&with_poison, P0, staff, index, vec![], Payment::from_pool()).unwrap(),
    );
    let prolif = proliferate_choosing(&prolif, vec![Target::Player(P1)]);
    assert_eq!(prolif.player(P0).life, 17);
    assert_eq!(prolif.player(P1).poison(), 2);
    // Draw for 4 life.
    let index = ability_index(&s, staff, "Draw a card");
    let drawn = resolve_top(&activate(&s, P0, staff, index, vec![], Payment::from_pool()).unwrap());
    assert_eq!(drawn.player(P0).life, 16);
    assert!(drawn.find_in_hand(P0, &ISLAND).is_some());
    // {5}: untap it.
    let tapped =
        resolve_top(&activate(&s, P0, staff, index, vec![], Payment::from_pool()).unwrap());
    let index = ability_index(&s, staff, "Untap this artifact");
    let untapped =
        resolve_top(&activate(&tapped, P0, staff, index, vec![], Payment::from_pool()).unwrap());
    assert!(!untapped.object(staff).unwrap().tapped);
}

/// Sword of Forge and Frontier: +2/+2, protection from red and from green;
/// combat damage to a player exiles two cards you may play, with an extra
/// land drop.
#[test]
fn sword_of_forge_and_frontier_lets_you_play_the_exiled_cards() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &SWORD_OF_FORGE_AND_FRONTIER, P0, &GRIZZLY_BEARS)
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[LIGHTNING_BOLT, GIANT_GROWTH])
        .library(P0, &[MOUNTAIN, FOREST, ISLAND])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(s.power(bears), Some(4));
    for spell in [LIGHTNING_BOLT, GIANT_GROWTH] {
        assert!(
            try_cast(
                &s,
                P0,
                &spell,
                vec![Target::Object(bears)],
                Payment::from_pool()
            )
            .is_err(),
            "protection from red and from green"
        );
    }
    let s = resolve_top(&hit_unblocked(&s, bears));
    assert_eq!(s.exile.len(), 2);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    let mountain = exiled(&s, &MOUNTAIN);
    let forest = exiled(&s, &FOREST);
    let s = act(&s, GameAction::play_land(P0, mountain).build());
    let s = act(&s, GameAction::play_land(P0, forest).build());
    assert!(s.find_on_battlefield(P0, &MOUNTAIN).is_some());
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
}

/// Tablet of Compleation: "{T}: Put an oil counter"; with two oil counters
/// it taps for {C}; with five, "{1}, {T}: Draw a card."
#[test]
fn tablet_of_compleation_unlocks_with_oil() {
    let s = Scenario::new()
        .battlefield(P0, &[TABLET_OF_COMPLEATION])
        .build();
    let tablet = s.find_on_battlefield(P0, &TABLET_OF_COMPLEATION).unwrap();
    let index = ability_index(&s, tablet, "Put an oil counter");
    assert!(
        activate(&s, P0, tablet, 1, vec![], Payment::from_pool()).is_err(),
        "no mana without two oil counters"
    );
    let s = resolve_top(&activate(&s, P0, tablet, index, vec![], Payment::from_pool()).unwrap());
    assert_eq!(oil_on(&s, tablet), 1);

    let two = Scenario::new()
        .battlefield(P0, &[TABLET_OF_COMPLEATION])
        .counters(P0, &TABLET_OF_COMPLEATION, oil_counter(), 2)
        .build();
    let mana = activate(&two, P0, tablet_id(&two), 1, vec![], Payment::from_pool()).unwrap();
    assert_eq!(mana.player(P0).mana_pool.get(ManaType::Colorless), 1);

    let four = Scenario::new()
        .battlefield(P0, &[TABLET_OF_COMPLEATION])
        .counters(P0, &TABLET_OF_COMPLEATION, oil_counter(), 4)
        .library(P0, &[ISLAND])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let draw = ability_index(&four, tablet_id(&four), "Draw a card");
    assert!(
        activate(
            &four,
            P0,
            tablet_id(&four),
            draw,
            vec![],
            Payment::from_pool()
        )
        .is_err(),
        "four counters: not yet"
    );
    let five = Scenario::new()
        .battlefield(P0, &[TABLET_OF_COMPLEATION])
        .counters(P0, &TABLET_OF_COMPLEATION, oil_counter(), 5)
        .library(P0, &[ISLAND])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = resolve_top(
        &activate(
            &five,
            P0,
            tablet_id(&five),
            draw,
            vec![],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
}

fn tablet_id(s: &GameState) -> ObjectId {
    s.find_on_battlefield(P0, &TABLET_OF_COMPLEATION).unwrap()
}

/// A multicolored instant for Zenith Chronicler.
fn multicolored_instant() -> CardDefinition {
    CardDefinition::instant(OracleId::new("test-multicolored"), "Test Gold", "{R}{W}")
        .spell(vec![], Effect::draw(0))
}

/// Zenith Chronicler: when a player casts their first multicolored spell
/// each turn, each other player draws a card.
#[test]
fn zenith_chronicler_draws_for_others_on_the_first_multicolored_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[ZENITH_CHRONICLER])
        .card_in_hand(P0, multicolored_instant())
        .card_in_hand(P0, multicolored_instant())
        .library(P1, &[ISLAND, FOREST])
        .library(P0, &[MOUNTAIN, MOUNTAIN])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::White, 2)
        .build();
    let id = OracleId::new("test-multicolored");
    let s = cast(&s, P0, &id, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 2, "the trigger");
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).hand.len(), 1, "each other player draws");
    assert_eq!(
        s.player(P0).hand.len(),
        1,
        "not the caster (the other card)"
    );
    let s = resolve_top(&s);
    // The second this turn: nothing.
    let s = cast(&s, P0, &id, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1);

    // An opponent's first one lets you draw.
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[ZENITH_CHRONICLER])
        .card_in_hand(P1, multicolored_instant())
        .library(P0, &[MOUNTAIN])
        .mana(P1, ManaType::Red, 1)
        .mana(P1, ManaType::White, 1)
        .build();
    let s = resolve_top(&cast(&s, P1, &id, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P1).hand.len(), 0);
}

/// Nahiri's Sacrifice: X is announced, the sacrificed artifact's mana value
/// must be X, and X damage is divided among the targets.
#[test]
fn nahiris_sacrifice_divides_the_sacrificed_mana_value() {
    let s = Scenario::new()
        .battlefield(P0, &[SOL_RING, BEAR_CUB])
        .battlefield(P1, &[LLANOWAR_ELVES, SAVANNAH_LIONS, GIANT_SPIDER])
        .hand(P0, &[NAHIRIS_SACRIFICE])
        .mana(P0, ManaType::Red, 2)
        .build();
    let card = s.find_in_hand(P0, &NAHIRIS_SACRIFICE).unwrap();
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let elves = s.find_on_battlefield(P1, &LLANOWAR_ELVES).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let info = queries::cast_info(&s, card, false).unwrap();
    assert!(info.has_x);
    let cast_with = |sacrificed: ObjectId, targets: Vec<ObjectId>, x: u32| {
        apply(
            &s,
            GameAction::cast(P0, card)
                .targets(targets.into_iter().map(Target::Object).collect())
                .x(x)
                .payment(Payment {
                    additional: vec![AdditionalCost::Sacrifice(sacrificed)],
                    ..Payment::from_pool()
                })
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(
        cast_with(ring, vec![elves, lions], 2).is_err(),
        "Sol Ring's mana value is 1"
    );
    // The Bear Cub (a creature, mana value 2): 1 damage each.
    let s = resolve_top(&cast_with(bear, vec![elves, lions], 2).unwrap());
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert!(s.find_on_battlefield(P0, &SOL_RING).is_some());
    assert!(s.find_on_battlefield(P1, &LLANOWAR_ELVES).is_none());
    assert!(s.find_on_battlefield(P1, &SAVANNAH_LIONS).is_none());
    assert!(s.find_on_battlefield(P1, &GIANT_SPIDER).is_some());
}

/// Slobad, Iron Goblin: {R} equal to the sacrificed artifact's mana value,
/// spent only on artifact spells.
#[test]
fn slobad_adds_red_by_the_sacrificed_artifacts_mana_value() {
    let s = Scenario::new()
        .battlefield(P0, &[SLOBAD_IRON_GOBLIN, HEART_PIERCER_BOW])
        .hand(P0, &[HEART_PIERCER_BOW, LIGHTNING_BOLT, RAUGRIN_CRYSTAL])
        .build();
    let slobad = s.find_on_battlefield(P0, &SLOBAD_IRON_GOBLIN).unwrap();
    let bow = s.find_on_battlefield(P0, &HEART_PIERCER_BOW).unwrap();
    let s = activate_for_mana(
        &s,
        P0,
        slobad,
        0,
        Payment {
            additional: vec![AdditionalCost::Sacrifice(bow)],
            ..Payment::default()
        },
        ManaType::Red,
    )
    .unwrap();
    assert!(s.find_in_graveyard(P0, &HEART_PIERCER_BOW).is_some());
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 2);
    assert!(
        try_cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err(),
        "not for a nonartifact spell"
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
}

// @@NEXT@@

/// Hexgold Slash: 2 damage to a creature, 4 if it has toxic.
#[test]
fn hexgold_slash_deals_four_to_a_creature_with_toxic() {
    let s = Scenario::new()
        .battlefield(P1, &[PLAGUE_NURSE, GIANT_SPIDER])
        .hand(P0, &[HEXGOLD_SLASH, HEXGOLD_SLASH])
        .mana(P0, ManaType::Red, 2)
        .build();
    let nurse = s.find_on_battlefield(P1, &PLAGUE_NURSE).unwrap();
    let spider = s.find_on_battlefield(P1, &GIANT_SPIDER).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &HEXGOLD_SLASH,
        vec![Target::Object(spider)],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(spider).unwrap().damage, 2, "no toxic: 2");
    let s = resolve_top(&cast(
        &s,
        P0,
        &HEXGOLD_SLASH,
        vec![Target::Object(nurse)],
        Payment::from_pool(),
    ));
    assert!(
        s.find_in_graveyard(P1, &PLAGUE_NURSE).is_some(),
        "4 damage to the 3/4 with toxic"
    );
}

/// Puts each waiting trigger on the stack, targeting P1.
fn target_p1(s: &GameState) -> GameState {
    let mut s = s.clone();
    while matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    }
    s
}

/// All Will Be One: a proliferate onto a permanent with two kinds of
/// counters and onto a poisoned opponent triggers it twice: two damage for
/// the permanent, one for the player (rule 603.2c).
#[test]
fn all_will_be_one_triggers_once_for_each_permanent_or_player() {
    let mut s = Scenario::new()
        .battlefield(P0, &[ALL_WILL_BE_ONE, BEAR_CUB])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
        .counters(P0, &BEAR_CUB, CounterKind::Named("oil".into()), 1)
        .hand(P0, &[STEADY_PROGRESS])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Blue, 3)
        .build();
    s.player_mut(P1).set_poison(1);
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &STEADY_PROGRESS,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Object(cub), Target::Player(P1)]);
    let s = target_p1(&s);
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.player(P1).life, 17, "2 + 1 damage");
    assert_eq!(s.player(P1).poison(), 2);
}

/// All Will Be One: poison counters a creature's toxic gives are put by its
/// controller (rule 702.164c), so they count.
#[test]
fn all_will_be_one_counts_poison_from_toxic() {
    let s = Scenario::new()
        .battlefield(P0, &[ALL_WILL_BE_ONE, JAWBONE_DUELIST])
        .build();
    let duelist = s.find_on_battlefield(P0, &JAWBONE_DUELIST).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[duelist], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let s = target_p1(&s);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).poison(), 1);
    assert_eq!(
        s.player(P1).life,
        18,
        "1 combat damage + 1 from the trigger"
    );
}

/// Rhuk, Hexgold Nabber: "Trample, haste. Whenever an equipped creature you
/// control other than Rhuk attacks or dies, you may attach all Equipment
/// attached to that creature to Rhuk."
#[test]
fn rhuk_takes_the_equipment_of_an_attacker_if_you_choose() {
    let s = Scenario::new()
        .battlefield(P0, &[RHUK_HEXGOLD_NABBER, BEAR_CUB, SAVANNAH_LIONS])
        .attached(P0, &SHORT_SWORD, P0, &BEAR_CUB)
        .build();
    let rhuk = s.find_on_battlefield(P0, &RHUK_HEXGOLD_NABBER).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let sword = s.find_on_battlefield(P0, &SHORT_SWORD).unwrap();
    assert!(s.has_keyword(rhuk, Keyword::Trample) && s.has_keyword(rhuk, Keyword::Haste));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    // Only the equipped attacker triggers it, not the unequipped one or Rhuk.
    let attacked = attack(&s, P0, &[rhuk, bear, lions], P1);
    assert_eq!(attacked.stack.len(), 1);
    let declined = option(&resolve_top(&attacked), P0, 0);
    assert_eq!(declined.object(sword).unwrap().attached_to, Some(bear));
    let taken = option(&resolve_top(&attacked), P0, 1);
    assert_eq!(taken.object(sword).unwrap().attached_to, Some(rhuk));
    assert_eq!(taken.power(rhuk), Some(3));
}

/// Vulshok Splitter: "For Mirrodin! Equipped creature gets +2/+0. Equip
/// {2}{R}."
#[test]
fn vulshok_splitter_comes_with_a_rebel_and_gives_power() {
    let s = Scenario::new()
        .hand(P0, &[VULSHOK_SPLITTER])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &VULSHOK_SPLITTER,
        vec![],
        Payment::from_pool(),
    )));
    let splitter = s.find_on_battlefield(P0, &VULSHOK_SPLITTER).unwrap();
    let rebel = s.object(splitter).unwrap().attached_to.expect("attached");
    assert_eq!((s.power(rebel), s.toughness(rebel)), (Some(4), Some(2)));
}

/// Bladegraft Aspirant: "Equipment spells you cast cost {1} less to cast."
/// and "Activated abilities of Equipment you control that target this
/// creature cost {1} less to activate."
#[test]
fn bladegraft_aspirant_makes_equipment_and_their_abilities_on_it_cheaper() {
    let s = Scenario::new()
        .battlefield(P0, &[BLADEGRAFT_ASPIRANT, GRIZZLY_BEARS])
        .hand(P0, &[GOLDVEIN_PICK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let aspirant = s.find_on_battlefield(P0, &BLADEGRAFT_ASPIRANT).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    // {2} less {1}: the one red mana pays it.
    let s = resolve_top(&try_cast(&s, P0, &GOLDVEIN_PICK, vec![], Payment::from_pool()).unwrap());
    let pick = s.find_on_battlefield(P0, &GOLDVEIN_PICK).unwrap();
    assert!(s.player(P0).mana_pool.is_empty());
    let equip = ability_index(&s, pick, "Equip");
    // Equip {1} targeting another creature: no mana left to pay it.
    assert!(
        activate(
            &s,
            P0,
            pick,
            equip,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    // Targeting the Aspirant, it's free.
    let s = resolve_top(
        &activate(
            &s,
            P0,
            pick,
            equip,
            vec![Target::Object(aspirant)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.object(pick).unwrap().attached_to, Some(aspirant));
    assert_eq!(s.power(aspirant), Some(3));
}

/// Casts an Equipment with For Mirrodin! from hand and resolves the spell
/// and the trigger: the Equipment and its Rebel.
fn equipment_with_rebel(s: &GameState, card: &OracleId) -> (GameState, ObjectId, ObjectId) {
    let s = resolve_top(&resolve_top(&cast(
        s,
        P0,
        card,
        vec![],
        Payment::from_pool(),
    )));
    let equipment = s.find_on_battlefield(P0, card).unwrap();
    let rebel = s.object(equipment).unwrap().attached_to.expect("attached");
    assert_eq!(s.characteristics(rebel).unwrap().name, "Rebel Token");
    (s, equipment, rebel)
}

/// Barbed Batterfist: For Mirrodin! and "Equipped creature gets +1/-1."
#[test]
fn barbed_batterfist_comes_with_a_rebel_and_gives_plus_one_minus_one() {
    let s = Scenario::new()
        .hand(P0, &[BARBED_BATTERFIST])
        .mana(P0, ManaType::Red, 2)
        .build();
    let (s, _, rebel) = equipment_with_rebel(&s, &BARBED_BATTERFIST);
    assert_eq!((s.power(rebel), s.toughness(rebel)), (Some(3), Some(1)));
}

/// Dragonwing Glider: For Mirrodin! and "Equipped creature gets +2/+2 and
/// has flying and haste."
#[test]
fn dragonwing_glider_comes_with_a_rebel_and_gives_plus_two_flying_and_haste() {
    let s = Scenario::new()
        .hand(P0, &[DRAGONWING_GLIDER])
        .mana(P0, ManaType::Red, 5)
        .build();
    let (s, _, rebel) = equipment_with_rebel(&s, &DRAGONWING_GLIDER);
    assert_eq!((s.power(rebel), s.toughness(rebel)), (Some(4), Some(4)));
    assert!(s.has_keyword(rebel, Keyword::Flying));
    assert!(s.has_keyword(rebel, Keyword::Haste));
}

/// Hexgold Halberd: For Mirrodin! and "During your turn, equipped creature
/// has first strike and trample."
#[test]
fn hexgold_halberd_gives_first_strike_and_trample_only_during_your_turn() {
    let s = Scenario::new()
        .hand(P0, &[HEXGOLD_HALBERD])
        .mana(P0, ManaType::Red, 2)
        .build();
    let (s, _, rebel) = equipment_with_rebel(&s, &HEXGOLD_HALBERD);
    assert!(s.has_keyword(rebel, Keyword::FirstStrike));
    assert!(s.has_keyword(rebel, Keyword::Trample));
    let theirs = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &HEXGOLD_HALBERD, P0, &BEAR_CUB)
        .build();
    let cub = theirs.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(!theirs.has_keyword(cub, Keyword::FirstStrike));
    assert!(!theirs.has_keyword(cub, Keyword::Trample));
}

/// Nahiri's Sacrifice: "X damage divided as you choose among any number of
/// target creatures". Rules 107.1c / 115.6 / 601.2d: "any number" includes zero, whatever the total: with X 2 it may be cast with no targets.
#[test]
fn nahiris_sacrifice_may_have_no_targets() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[LLANOWAR_ELVES])
        .hand(P0, &[NAHIRIS_SACRIFICE])
        .mana(P0, ManaType::Red, 2)
        .build();
    let card = s.find_in_hand(P0, &NAHIRIS_SACRIFICE).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let elves = s.find_on_battlefield(P1, &LLANOWAR_ELVES).unwrap();
    let s = resolve_top(
        &apply(
            &s,
            GameAction::cast(P0, card)
                .x(2)
                .payment(Payment {
                    additional: vec![AdditionalCost::Sacrifice(bear)],
                    ..Payment::from_pool()
                })
                .build(),
            &ApplyFlags::NONE,
        )
        .unwrap(),
    );
    assert!(
        s.find_in_graveyard(P0, &NAHIRIS_SACRIFICE).is_some(),
        "it resolved"
    );
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert_eq!(s.object(elves).unwrap().damage, 0);
}
