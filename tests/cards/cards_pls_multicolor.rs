//! Behaviour tests for the multicolor Planeshift (PLS) cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn colours_on(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

#[test]
fn dralnus_crusade_makes_goblins_black_zombies() {
    let s = Scenario::new()
        .battlefield(P0, &[DRALNUS_CRUSADE, LORD_OF_THE_UNDEAD])
        .battlefield(P1, &[GOBLIN_PIKER, GRIZZLY_BEARS])
        .build();
    let piker = colours_on(&s, P1, &GOBLIN_PIKER);
    let chars = s.characteristics(piker).unwrap();
    assert_eq!(chars.colors, vec![Color::Black]);
    assert!(chars.has_subtype("Zombie") && chars.has_subtype("Goblin"));
    // +1/+1 here and as a Zombie from Lord of the Undead.
    assert_eq!((s.power(piker), s.toughness(piker)), (Some(4), Some(3)));
    let bears = colours_on(&s, P1, &GRIZZLY_BEARS);
    assert_eq!(s.power(bears), Some(2));
}

use mtg_engine::turn::Step;

/// The permanent of `player` with this oracle id.
fn choices_on(s: &GameState, player: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(player, card).unwrap()
}

/// Runs the game until an effect asks for a choice.
fn choices_asked(s: &GameState) -> GameState {
    advance_until(s, |s| {
        matches!(s.pending, Some(Decision::EffectChoice { .. }))
    })
}

// ----- Keldon Twilight -----

/// In each player's end step with no attack that turn, that player
/// sacrifices a creature they've controlled since the turn began, of their
/// choice.
#[test]
fn keldon_twilight_after_a_turn_without_attacks() {
    let s = Scenario::new()
        .battlefield(P0, &[KELDON_TWILIGHT, GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[ORNITHOPTER])
        .build();
    let s = resolve_top(&cast(&s, P0, &ORNITHOPTER, vec![], Payment::default()));
    let bears = choices_on(&s, P0, &GRIZZLY_BEARS);
    let giant = choices_on(&s, P0, &HILL_GIANT);
    let s = choices_asked(&s);
    let Some(Decision::EffectChoice {
        player: P0,
        choice: EffectChoice::Sacrifice { candidates, .. },
        ..
    }) = &s.pending
    else {
        panic!("P0 sacrifices, got {:?}", s.pending);
    };
    assert_eq!(candidates.len(), 2, "not the Ornithopter cast this turn");
    assert!(candidates.contains(&bears) && candidates.contains(&giant));
    let s = choose(&s, P0, vec![giant]);
    assert!(s.find_in_graveyard(P0, &HILL_GIANT).is_some());
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
}

#[test]
fn keldon_twilight_after_an_attack_does_nothing() {
    let s = Scenario::new()
        .battlefield(P0, &[KELDON_TWILIGHT, GRIZZLY_BEARS])
        .build();
    let bears = choices_on(&s, P0, &GRIZZLY_BEARS);
    let s = attack(&to_declare_attackers(&s), P0, &[bears], P1);
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert!(s.stack.is_empty());
}

fn on_battlefield(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn after_combat(s: &GameState) -> GameState {
    advance_until(s, |s| s.turn.step == Step::EndOfCombat)
}

fn lands_of(s: &GameState, p: PlayerId) -> Vec<ObjectId> {
    s.battlefield
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().controller == p)
        .filter(|id| s.characteristics(*id).unwrap().is_land())
        .collect()
}

#[test]
fn radiant_kavu_stops_blue_and_black_creatures() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[RADIANT_KAVU, MOUNTAIN, FOREST, PLAINS])
        .battlefield(P1, &[AIR_ELEMENTAL, SCATHE_ZOMBIES, HILL_GIANT])
        .build();
    let kavu = on_battlefield(&s, P0, &RADIANT_KAVU);
    let attackers = [AIR_ELEMENTAL, SCATHE_ZOMBIES, HILL_GIANT].map(|c| on_battlefield(&s, P1, &c));
    let s = act(&attack(&s, P1, &attackers, P0), GameAction::pass(P1));
    let i = ability_index(&s, kavu, "Prevent");
    let mana = Payment::tap(&lands_of(&s, P0));
    let s = resolve_top(&activate(&s, P0, kavu, i, vec![], mana).unwrap());
    let s = after_combat(&s);
    assert_eq!(s.player(P0).life, 17);
}

fn cards_13_cast(
    s: &GameState,
    card: &OracleId,
    targets: Vec<Target>,
    mode: Option<usize>,
) -> GameState {
    resolve_top(&cast_mode(s, P0, card, targets, Payment::from_pool(), mode))
}

fn cards_13_pool(scenario: Scenario) -> Scenario {
    scenario
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Green, 2)
}

#[test]
fn ancient_spider_has_reach_and_first_strike() {
    let s = Scenario::new().battlefield(P0, &[ANCIENT_SPIDER]).build();
    let spider = colours_on(&s, P0, &ANCIENT_SPIDER);
    assert!(s.has_keyword(spider, Keyword::Reach));
    assert!(s.has_keyword(spider, Keyword::FirstStrike));
}

#[test]
fn cavern_harpy_returns_a_blue_or_black_creature_and_can_leave_for_life() {
    let s = cards_13_pool(
        Scenario::new()
            .battlefield(P0, &[SCATHE_ZOMBIES, GRIZZLY_BEARS])
            .hand(P0, &[CAVERN_HARPY]),
    )
    .build();
    let zombies = colours_on(&s, P0, &SCATHE_ZOMBIES);
    let bears = colours_on(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(&s, P0, &CAVERN_HARPY, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    let green = GameAction::ChooseObjects {
        player: P0,
        objects: vec![bears],
    };
    assert!(apply(&s, green, &ApplyFlags::NONE).is_err());
    let s = choose(&s, P0, vec![zombies]);
    assert!(s.find_in_hand(P0, &SCATHE_ZOMBIES).is_some());
    let harpy = colours_on(&s, P0, &CAVERN_HARPY);
    let pay = ability_index(&s, harpy, "Pay 1 life");
    let s = resolve_top(&activate(&s, P0, harpy, pay, vec![], Payment::default()).unwrap());
    assert!(s.find_in_hand(P0, &CAVERN_HARPY).is_some());
    assert_eq!(s.player(P0).life, 19);
}

#[test]
fn cavern_harpy_alone_returns_itself() {
    let s = cards_13_pool(Scenario::new().hand(P0, &[CAVERN_HARPY])).build();
    let s = resolve_top(&cast(&s, P0, &CAVERN_HARPY, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &CAVERN_HARPY).is_some());
}

#[test]
fn cloud_cover_may_return_a_permanent_an_opponent_targets() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[CLOUD_COVER, GRIZZLY_BEARS])
        .hand(P1, &[LIGHTNING_BOLT, DISENCHANT])
        .mana(P1, ManaType::Red, 1)
        .mana(P1, ManaType::White, 2)
        .build();
    let bears = colours_on(&s, P0, &GRIZZLY_BEARS);
    let cover = colours_on(&s, P0, &CLOUD_COVER);
    // Cloud Cover itself isn't "another permanent".
    let at_cover = cast(
        &s,
        P1,
        &DISENCHANT,
        vec![Target::Object(cover)],
        Payment::from_pool(),
    );
    assert_eq!(at_cover.stack.len(), 1);
    let bolted = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    assert_eq!(bolted.stack.len(), 2);
    let asked = resolve_top(&bolted);
    let yes = option(&asked, P0, 1);
    assert!(yes.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    let no = resolve_stack(&option(&asked, P0, 0));
    assert!(no.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

#[test]
fn cloud_cover_ignores_your_own_targeting() {
    let s = Scenario::new()
        .battlefield(P0, &[CLOUD_COVER, GRIZZLY_BEARS])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = colours_on(&s, P0, &GRIZZLY_BEARS);
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 1);
}

#[test]
fn crosiss_charm_has_three_modes() {
    let s = cards_13_pool(
        Scenario::new()
            .battlefield(P1, &[GRIZZLY_BEARS, SCATHE_ZOMBIES, SOL_RING, FOREST])
            .hand(P0, &[CROSISS_CHARM]),
    )
    .build();
    let bears = colours_on(&s, P1, &GRIZZLY_BEARS);
    let zombies = colours_on(&s, P1, &SCATHE_ZOMBIES);
    let ring = colours_on(&s, P1, &SOL_RING);
    let forest = colours_on(&s, P1, &FOREST);
    let bounced = cards_13_cast(&s, &CROSISS_CHARM, vec![Target::Object(forest)], Some(0));
    assert!(bounced.find_in_hand(P1, &FOREST).is_some());
    let killed = cards_13_cast(&s, &CROSISS_CHARM, vec![Target::Object(bears)], Some(1));
    assert!(killed.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    let card = s.find_in_hand(P0, &CROSISS_CHARM).unwrap();
    let black = GameAction::cast(P0, card)
        .targets(vec![Target::Object(zombies)])
        .payment(Payment::from_pool())
        .mode(Some(1))
        .build();
    assert!(apply(&s, black, &ApplyFlags::NONE).is_err());
    let smashed = cards_13_cast(&s, &CROSISS_CHARM, vec![Target::Object(ring)], Some(2));
    assert!(smashed.find_in_graveyard(P1, &SOL_RING).is_some());
}

#[test]
fn darigaazs_charm_has_three_modes() {
    let s = cards_13_pool(
        Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS])
            .graveyard(P0, &[HILL_GIANT])
            .hand(P0, &[DARIGAAZS_CHARM]),
    )
    .build();
    let bears = colours_on(&s, P0, &GRIZZLY_BEARS);
    let giant = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    let back = cards_13_cast(&s, &DARIGAAZS_CHARM, vec![Target::Object(giant)], Some(0));
    assert!(back.find_in_hand(P0, &HILL_GIANT).is_some());
    let burn = cards_13_cast(&s, &DARIGAAZS_CHARM, vec![Target::Player(P1)], Some(1));
    assert_eq!(burn.player(P1).life, 17);
    let big = cards_13_cast(&s, &DARIGAAZS_CHARM, vec![Target::Object(bears)], Some(2));
    assert_eq!(big.power(bears), Some(5));
}

#[test]
fn daring_leap_pumps_and_grants_flying_and_first_strike() {
    let s = cards_13_pool(
        Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS])
            .hand(P0, &[DARING_LEAP]),
    )
    .build();
    let bears = colours_on(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &DARING_LEAP,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(3), Some(3)));
    assert!(s.has_keyword(bears, Keyword::Flying));
    assert!(s.has_keyword(bears, Keyword::FirstStrike));
}

#[test]
fn destructive_flow_makes_each_player_sacrifice_a_nonbasic_land() {
    let s = Scenario::new()
        .step(Step::End)
        .battlefield(P0, &[DESTRUCTIVE_FLOW, TUNDRA])
        .battlefield(P1, &[FOREST, MUTAVAULT])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = resolve_top(&s);
    // P1's upkeep: only their nonbasic land goes.
    assert!(s.find_in_graveyard(P1, &MUTAVAULT).is_some());
    assert!(s.find_on_battlefield(P1, &FOREST).is_some());
    assert!(s.find_on_battlefield(P0, &TUNDRA).is_some());
}

#[test]
fn doomsday_specter_discards_a_card_you_choose() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[DOOMSDAY_SPECTER])
        .hand(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .build();
    let specter = colours_on(&s, P0, &DOOMSDAY_SPECTER);
    let giant = s.find_in_hand(P1, &HILL_GIANT).unwrap();
    let s = hit_unblocked(&s, specter);
    let s = choose(&resolve_top(&s), P0, vec![giant]);
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
}

#[test]
fn doomsday_specter_returns_a_blue_or_black_creature() {
    let s = cards_13_pool(
        Scenario::new()
            .battlefield(P0, &[SCATHE_ZOMBIES, GRIZZLY_BEARS])
            .hand(P0, &[DOOMSDAY_SPECTER]),
    )
    .build();
    let zombies = colours_on(&s, P0, &SCATHE_ZOMBIES);
    let s = resolve_top(&cast(
        &s,
        P0,
        &DOOMSDAY_SPECTER,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose(&resolve_top(&s), P0, vec![zombies]);
    assert!(s.find_in_hand(P0, &SCATHE_ZOMBIES).is_some());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

#[test]
fn dromars_charm_has_three_modes() {
    let s = cards_13_pool(
        Scenario::new()
            .battlefield(P1, &[GRIZZLY_BEARS])
            .hand(P0, &[DROMARS_CHARM, LIGHTNING_BOLT]),
    )
    .build();
    let bears = colours_on(&s, P1, &GRIZZLY_BEARS);
    let life = cards_13_cast(&s, &DROMARS_CHARM, vec![], Some(0));
    assert_eq!(life.player(P0).life, 25);
    let small = cards_13_cast(&s, &DROMARS_CHARM, vec![Target::Object(bears)], Some(2));
    assert!(small.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    let bolted = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let bolt = spell_at(&bolted, 0);
    let countered = cards_13_cast(&bolted, &DROMARS_CHARM, vec![Target::Object(bolt)], Some(1));
    assert!(countered.stack.is_empty());
    assert_eq!(countered.player(P1).life, 20);
}

#[test]
fn eladamris_call_finds_a_creature_card() {
    let s = cards_13_pool(
        Scenario::new()
            .library(P0, &[GRIZZLY_BEARS, FOREST])
            .hand(P0, &[ELADAMRIS_CALL]),
    )
    .build();
    let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = resolve_top(&cast(&s, P0, &ELADAMRIS_CALL, vec![], Payment::from_pool()));
    let land = GameAction::ChooseObjects {
        player: P0,
        objects: vec![forest],
    };
    assert!(apply(&s, land, &ApplyFlags::NONE).is_err());
    assert!(
        choose(&s, P0, vec![])
            .find_in_hand(P0, &GRIZZLY_BEARS)
            .is_none()
    );
    let found = choose(&s, P0, vec![bears]);
    assert!(found.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
}

#[test]
fn ertai_sacrifices_a_creature_or_enchantment_to_counter() {
    let s = Scenario::new()
        .battlefield(P0, &[ERTAI_THE_CORRUPTED, CLOUD_COVER, SOL_RING])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let ertai = colours_on(&s, P0, &ERTAI_THE_CORRUPTED);
    let cover = colours_on(&s, P0, &CLOUD_COVER);
    let ring = colours_on(&s, P0, &SOL_RING);
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let bolt = spell_at(&s, 0);
    let sacrificing = |id| Payment {
        additional: vec![AdditionalCost::Sacrifice(id)],
        ..Payment::from_pool()
    };
    let target = || vec![Target::Object(bolt)];
    assert!(activate(&s, P0, ertai, 0, target(), sacrificing(ring)).is_err());
    let s = resolve_top(&activate(&s, P0, ertai, 0, target(), sacrificing(cover)).unwrap());
    assert!(s.find_in_graveyard(P0, &CLOUD_COVER).is_some());
    assert!(s.stack.is_empty());
    assert_eq!(s.player(P1).life, 20);
}

#[test]
fn fleetfoot_panther_flashes_in_and_returns_a_green_or_white_creature() {
    let s = cards_13_pool(
        Scenario::new()
            .active_player(P1)
            .battlefield(P0, &[GRIZZLY_BEARS, SCATHE_ZOMBIES])
            .hand(P0, &[FLEETFOOT_PANTHER]),
    )
    .build();
    let bears = colours_on(&s, P0, &GRIZZLY_BEARS);
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&cast(
        &s,
        P0,
        &FLEETFOOT_PANTHER,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose(&resolve_top(&s), P0, vec![bears]);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P0, &FLEETFOOT_PANTHER).is_some());
}

#[test]
fn gerrards_command_untaps_and_pumps() {
    let s = cards_13_pool(
        Scenario::new()
            .battlefield_tapped(P0, &[GRIZZLY_BEARS])
            .hand(P0, &[GERRARDS_COMMAND]),
    )
    .build();
    let bears = colours_on(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &GERRARDS_COMMAND,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(!s.object(bears).unwrap().tapped);
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(5), Some(5)));
}

/// Casts `card` (paying `cost` from the pool), resolves it and then its
/// triggers until a decision or an empty stack.
fn cards_14_enter(scenario: Scenario, card: &OracleId, cost: &str) -> GameState {
    let s = pool_for(scenario.hand(P0, std::slice::from_ref(card)), P0, cost).build();
    let s = resolve_top(&cast(&s, P0, card, vec![], Payment::from_pool()));
    resolve_stack(&s)
}

/// "Return a [A] or [B] creature you control": `mine` are two eligible
/// creatures (one per colour), `other` is one that isn't, and the card may
/// return itself.
fn cards_14_returns(card: OracleId, cost: &str, mine: [OracleId; 2], other: OracleId) {
    let board = || {
        Scenario::new()
            .battlefield(P0, &[mine[0].clone(), mine[1].clone(), other.clone()])
            .battlefield(P1, &[mine[0].clone()])
    };
    let s = cards_14_enter(board(), &card, cost);
    let itself = colours_on(&s, P0, &card);
    let ineligible = colours_on(&s, P0, &other);
    let theirs = colours_on(&s, P1, &mine[0]);
    for wrong in [ineligible, theirs] {
        assert!(
            apply(
                &s,
                GameAction::ChooseObjects {
                    player: P0,
                    objects: vec![wrong]
                },
                &ApplyFlags::NONE
            )
            .is_err()
        );
    }
    // It isn't optional.
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    for partner in &mine {
        let done = choose(&s, P0, vec![colours_on(&s, P0, partner)]);
        assert!(done.find_in_hand(P0, partner).is_some());
        assert!(done.find_on_battlefield(P0, &card).is_some());
    }
    let done = choose(&s, P0, vec![itself]);
    assert!(done.find_in_hand(P0, &card).is_some());

    // Alone, it has to return itself.
    let s = cards_14_enter(Scenario::new(), &card, cost);
    assert!(s.pending.is_none());
    assert!(s.find_in_hand(P0, &card).is_some());
}

#[test]
fn horned_kavu_returns_a_red_or_green_creature() {
    cards_14_returns(
        HORNED_KAVU,
        "{R}{G}",
        [GOBLIN_PIKER, GRIZZLY_BEARS],
        SAVANNAH_LIONS,
    );
}

#[test]
fn shivan_wurm_returns_a_red_or_green_creature() {
    cards_14_returns(
        SHIVAN_WURM,
        "{3}{R}{G}",
        [GOBLIN_PIKER, GRIZZLY_BEARS],
        SAVANNAH_LIONS,
    );
    let s = Scenario::new().battlefield(P0, &[SHIVAN_WURM]).build();
    let wurm = colours_on(&s, P0, &SHIVAN_WURM);
    assert!(s.has_keyword(wurm, Keyword::Trample));
}

#[test]
fn silver_drake_returns_a_white_or_blue_creature() {
    cards_14_returns(
        SILVER_DRAKE,
        "{1}{W}{U}",
        [SAVANNAH_LIONS, WIND_DRAKE],
        GRIZZLY_BEARS,
    );
}

#[test]
fn steel_leaf_paladin_returns_a_green_or_white_creature() {
    cards_14_returns(
        STEEL_LEAF_PALADIN,
        "{4}{G}{W}",
        [GRIZZLY_BEARS, SAVANNAH_LIONS],
        GOBLIN_PIKER,
    );
}

#[test]
fn lava_zombie_returns_a_black_or_red_creature_and_pumps() {
    cards_14_returns(
        LAVA_ZOMBIE,
        "{1}{B}{R}",
        [DRUDGE_SKELETONS, GOBLIN_PIKER],
        GRIZZLY_BEARS,
    );
    let s = pool_for(Scenario::new().battlefield(P0, &[LAVA_ZOMBIE]), P0, "{2}").build();
    let zombie = colours_on(&s, P0, &LAVA_ZOMBIE);
    let i = ability_index(&s, zombie, "gets +1/+0");
    let s = resolve_stack(&activate(&s, P0, zombie, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(zombie), s.toughness(zombie)), (Some(5), Some(3)));
}

#[test]
fn marsh_crocodile_returns_and_makes_each_player_discard() {
    let s = cards_14_enter(
        Scenario::new()
            .battlefield(P0, &[DRUDGE_SKELETONS, GRIZZLY_BEARS])
            .hand(P1, &[SHOCK]),
        &MARSH_CROCODILE,
        "{2}{U}{B}",
    );
    // P1's only card goes at once; then the return choice.
    let skeletons = colours_on(&s, P0, &DRUDGE_SKELETONS);
    let s = resolve_stack(&choose(&s, P0, vec![skeletons]));
    assert!(s.find_in_hand(P1, &SHOCK).is_none());
    // The discard resolved first, so the returned creature stays in hand.
    assert!(s.find_in_hand(P0, &DRUDGE_SKELETONS).is_some());
    assert!(s.find_on_battlefield(P0, &MARSH_CROCODILE).is_some());
}

#[test]
fn marsh_crocodile_may_return_itself() {
    let s = cards_14_enter(Scenario::new(), &MARSH_CROCODILE, "{2}{U}{B}");
    assert!(s.find_on_battlefield(P0, &MARSH_CROCODILE).is_none());
}

#[test]
fn razing_snidd_returns_and_each_player_sacrifices_a_land() {
    let s = cards_14_enter(
        Scenario::new()
            .battlefield(P0, &[GOBLIN_PIKER, FOREST])
            .battlefield(P1, &[ISLAND, GRIZZLY_BEARS]),
        &RAZING_SNIDD,
        "{4}{B}{R}",
    );
    let piker = colours_on(&s, P0, &GOBLIN_PIKER);
    let s = resolve_stack(&choose(&s, P0, vec![piker]));
    assert!(s.find_in_hand(P0, &GOBLIN_PIKER).is_some());
    assert!(s.find_on_battlefield(P0, &FOREST).is_none());
    assert!(s.find_on_battlefield(P1, &ISLAND).is_none());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

#[test]
fn sparkcaster_returns_and_pings_a_player() {
    let s = pool_for(
        Scenario::new()
            .hand(P0, &[SPARKCASTER])
            .battlefield(P0, &[GOBLIN_PIKER])
            .battlefield(P1, &[GRIZZLY_BEARS]),
        P0,
        "{2}{R}{G}",
    )
    .build();
    let s = resolve_top(&cast(&s, P0, &SPARKCASTER, vec![], Payment::from_pool()));
    // A creature can't be the damage's target.
    let bears = colours_on(&s, P1, &GRIZZLY_BEARS);
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(bears)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = resolve_stack(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    let piker = colours_on(&s, P0, &GOBLIN_PIKER);
    let s = resolve_stack(&choose(&s, P0, vec![piker]));
    assert_eq!(s.player(P1).life, 19);
    assert!(s.find_in_hand(P0, &GOBLIN_PIKER).is_some());
}

#[test]
fn sawtooth_loon_draws_two_then_puts_two_on_the_bottom() {
    let s = pool_for(
        Scenario::new()
            .hand(P0, &[SAWTOOTH_LOON, GRIZZLY_BEARS])
            .battlefield(P0, &[SAVANNAH_LIONS])
            .library(P0, &[GOBLIN_PIKER, SHOCK, FOREST]),
        P0,
        "{2}{W}{U}",
    )
    .build();
    let mut s = resolve_top(&cast(&s, P0, &SAWTOOTH_LOON, vec![], Payment::from_pool()));
    let mut ordered = false;
    while !s.stack.is_empty() || s.pending.is_some() {
        let Some(Decision::EffectChoice { choice, .. }) = s.pending.clone() else {
            s = resolve_top(&s);
            continue;
        };
        // The two cards to bottom, in the order named: Bears above the Piker.
        let bottom = || {
            [GRIZZLY_BEARS, GOBLIN_PIKER]
                .map(|c| s.find_in_hand(P0, &c).unwrap())
                .to_vec()
        };
        s = match choice {
            EffectChoice::OrderCards { bottom: true, .. } => {
                ordered = true;
                choose(&s, P0, bottom())
            }
            EffectChoice::ChooseObjects { count: 2, .. } => choose(&s, P0, bottom()),
            // The return: the Lions.
            _ => {
                let lions = colours_on(&s, P0, &SAVANNAH_LIONS);
                choose(&s, P0, vec![lions])
            }
        };
    }
    assert!(ordered);
    assert!(s.find_in_hand(P0, &SHOCK).is_some());
    assert!(s.find_in_hand(P0, &SAVANNAH_LIONS).is_some());
    let library: Vec<OracleId> = s
        .player(P0)
        .library
        .iter()
        .map(|c| s.object(*c).unwrap().card.oracle_id.clone().unwrap())
        .collect();
    assert_eq!(library, vec![FOREST, GRIZZLY_BEARS, GOBLIN_PIKER]);
}

#[test]
fn natural_emergence_animates_your_lands_and_returns_an_enchantment() {
    let s = cards_14_enter(
        Scenario::new()
            .battlefield(P0, &[GLORIOUS_ANTHEM, FOREST])
            .battlefield(P1, &[ISLAND]),
        &NATURAL_EMERGENCE,
        "{2}{R}{G}",
    );
    // Glorious Anthem is white, so only Emergence itself qualifies.
    assert!(s.pending.is_none());
    assert!(s.find_in_hand(P0, &NATURAL_EMERGENCE).is_some());

    let s = Scenario::new()
        .battlefield(P0, &[NATURAL_EMERGENCE, FOREST])
        .battlefield(P1, &[ISLAND])
        .build();
    let forest = colours_on(&s, P0, &FOREST);
    let chars = s.characteristics(forest).unwrap();
    assert!(s.has_keyword(forest, Keyword::FirstStrike));
    assert!(chars.types.contains(&CardType::Creature));
    assert!(chars.types.contains(&CardType::Land));
    assert_eq!((s.power(forest), s.toughness(forest)), (Some(2), Some(2)));
    let island = colours_on(&s, P1, &ISLAND);
    assert!(
        !s.characteristics(island)
            .unwrap()
            .types
            .contains(&CardType::Creature)
    );
}

#[test]
fn natural_emergence_returns_a_red_or_green_enchantment() {
    let s = cards_14_enter(
        Scenario::new().battlefield(P0, &[FERVOR]),
        &NATURAL_EMERGENCE,
        "{2}{R}{G}",
    );
    let fervor = colours_on(&s, P0, &FERVOR);
    let s = choose(&s, P0, vec![fervor]);
    assert!(s.find_in_hand(P0, &FERVOR).is_some());
    assert!(s.find_on_battlefield(P0, &NATURAL_EMERGENCE).is_some());
}

#[test]
fn hull_breach_modes() {
    let s = pool_for(
        Scenario::new()
            .hand(P0, &[HULL_BREACH])
            .battlefield(P1, &[SOL_RING, GLORIOUS_ANTHEM, GRIZZLY_BEARS]),
        P0,
        "{R}{G}",
    )
    .build();
    let ring = Target::Object(colours_on(&s, P1, &SOL_RING));
    let anthem = Target::Object(colours_on(&s, P1, &GLORIOUS_ANTHEM));
    let hull = s.find_in_hand(P0, &HULL_BREACH).unwrap();
    let try_mode = |mode, targets: Vec<Target>| {
        apply(
            &s,
            GameAction::cast(P0, hull)
                .mode(Some(mode))
                .targets(targets)
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(try_mode(0, vec![anthem]).is_err());
    assert!(try_mode(1, vec![ring]).is_err());
    assert!(try_mode(2, vec![ring]).is_err());
    for (mode, targets, gone) in [
        (0, vec![ring], (true, false)),
        (1, vec![anthem], (false, true)),
        (2, vec![ring, anthem], (true, true)),
    ] {
        let done = resolve_stack(&try_mode(mode, targets).unwrap());
        assert_eq!(done.find_on_battlefield(P1, &SOL_RING).is_none(), gone.0);
        assert_eq!(
            done.find_on_battlefield(P1, &GLORIOUS_ANTHEM).is_none(),
            gone.1
        );
    }
}

#[test]
fn hull_breach_can_name_an_artifact_enchantment_twice() {
    let relic = CardDefinition::artifact(OracleId::new("test-relic"), "Relic", "{2}")
        .also_type(CardType::Enchantment);
    let s = pool_for(
        Scenario::new()
            .hand(P0, &[HULL_BREACH])
            .permanent(P1, relic),
        P0,
        "{R}{G}",
    )
    .build();
    let relic = Target::Object(colours_on(&s, P1, &OracleId::new("test-relic")));
    let s = resolve_stack(&cast_mode(
        &s,
        P0,
        &HULL_BREACH,
        vec![relic, relic],
        Payment::from_pool(),
        Some(2),
    ));
    assert!(
        s.find_in_graveyard(P1, &OracleId::new("test-relic"))
            .is_some()
    );
}

#[test]
fn malicious_advice_taps_x_and_costs_x_life() {
    let s = pool_for(
        Scenario::new()
            .hand(P0, &[MALICIOUS_ADVICE])
            .battlefield(P1, &[SOL_RING, GRIZZLY_BEARS, FOREST, GLORIOUS_ANTHEM]),
        P0,
        "{3}{U}{B}",
    )
    .build();
    let [ring, bears, forest, anthem] = [SOL_RING, GRIZZLY_BEARS, FOREST, GLORIOUS_ANTHEM]
        .map(|c| Target::Object(colours_on(&s, P1, &c)));
    let advice = s.find_in_hand(P0, &MALICIOUS_ADVICE).unwrap();
    let try_cast_with = |x, targets: Vec<Target>| {
        apply(
            &s,
            GameAction::cast(P0, advice)
                .x(x)
                .targets(targets)
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(try_cast_with(3, vec![ring, bears]).is_err());
    assert!(try_cast_with(3, vec![ring, bears, anthem]).is_err());
    let done = resolve_stack(&try_cast_with(3, vec![ring, bears, forest]).unwrap());
    for t in [SOL_RING, GRIZZLY_BEARS, FOREST] {
        let id = colours_on(&done, P1, &t);
        assert!(done.object(id).unwrap().tapped);
    }
    assert_eq!(done.player(P0).life, 17);
    assert_eq!(done.player(P1).life, 20);
    let none = resolve_stack(&try_cast_with(0, vec![]).unwrap());
    assert_eq!(none.player(P0).life, 20);
}

#[test]
fn phyrexian_tyranny_charges_every_draw() {
    let s = Scenario::new()
        .battlefield(P0, &[PHYREXIAN_TYRANNY])
        .hand(P0, &[DIVINATION])
        .library(P0, &[FOREST, ISLAND, SHOCK])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = resolve_top(&cast(&s, P0, &DIVINATION, vec![], Payment::from_pool()));
    // Two cards, two triggers: {2} left pays for one of them.
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    let paid = pay(&s, P0, Some(Payment::from_pool()));
    assert_eq!(paid.player(P0).life, 20);
    // Nothing is left for the second: declining is what remains.
    let second = resolve_top(&paid);
    let done = pay(&second, P0, None);
    assert_eq!(done.player(P0).life, 18);
}

#[test]
fn phyrexian_tyranny_asks_the_player_who_drew() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[PHYREXIAN_TYRANNY])
        .hand(P1, &[DIVINATION])
        .library(P1, &[FOREST, ISLAND, SHOCK])
        .mana(P1, ManaType::Blue, 1)
        .mana(P1, ManaType::Colorless, 4)
        .build();
    let s = resolve_top(&cast(&s, P1, &DIVINATION, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    // Declining costs P1 the life, not the enchantment's controller.
    let s = pay(&s, P1, None);
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).life, 20);
    let s = resolve_top(&s);
    let s = pay(&s, P1, Some(Payment::from_pool()));
    assert_eq!(s.player(P1).life, 18);
}

#[test]
fn questing_phelddagrif_gifts() {
    let s = Scenario::new()
        .battlefield(P0, &[QUESTING_PHELDDAGRIF])
        .library(P1, &[FOREST, ISLAND])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let bird = colours_on(&s, P0, &QUESTING_PHELDDAGRIF);
    let pump = ability_index(&s, bird, "+1/+1");
    let guard = ability_index(&s, bird, "protection");
    let fly = ability_index(&s, bird, "flying");
    // "Target opponent", not yourself.
    assert!(
        activate(
            &s,
            P0,
            bird,
            pump,
            vec![Target::Player(P0)],
            Payment::from_pool()
        )
        .is_err()
    );
    let to = |s: &GameState, i| {
        resolve_stack(
            &activate(
                s,
                P0,
                bird,
                i,
                vec![Target::Player(P1)],
                Payment::from_pool(),
            )
            .unwrap(),
        )
    };
    let s = to(&s, pump);
    assert_eq!((s.power(bird), s.toughness(bird)), (Some(5), Some(5)));
    let hippo = s
        .battlefield
        .iter()
        .find(|id| s.object(**id).unwrap().controller == P1)
        .copied()
        .expect("a Hippo");
    assert_eq!((s.power(hippo), s.toughness(hippo)), (Some(1), Some(1)));
    assert!(s.characteristics(hippo).unwrap().has_subtype("Hippo"));
    let s = to(&s, guard);
    assert_eq!(s.player(P1).life, 22);
    let protections = s
        .characteristics(bird)
        .unwrap()
        .abilities
        .iter()
        .filter(|a| matches!(a, Ability::ProtectionFrom(_)))
        .count();
    assert_eq!(protections, 2);
    // The opponent decides whether to draw.
    let asked = to(&s, fly);
    assert!(asked.has_keyword(bird, Keyword::Flying));
    let drew = option(&asked, P1, 1);
    assert_eq!(drew.player(P1).hand.len(), 1);
    let declined = option(&asked, P1, 0);
    assert_eq!(declined.player(P1).hand.len(), 0);
}

#[test]
fn riths_charm_modes() {
    let s = pool_for(
        Scenario::new()
            .hand(P0, &[RITHS_CHARM])
            .battlefield(P1, &[BLOOD_CRYPT, FOREST, GOBLIN_PIKER]),
        P0,
        "{R}{G}{W}",
    )
    .build();
    let crypt = Target::Object(colours_on(&s, P1, &BLOOD_CRYPT));
    let forest = Target::Object(colours_on(&s, P1, &FOREST));
    let charm = s.find_in_hand(P0, &RITHS_CHARM).unwrap();
    assert!(
        apply(
            &s,
            GameAction::cast(P0, charm)
                .mode(Some(0))
                .targets(vec![forest])
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let mode = |m, t| {
        resolve_stack(&cast_mode(
            &s,
            P0,
            &RITHS_CHARM,
            t,
            Payment::from_pool(),
            Some(m),
        ))
    };
    assert!(
        mode(0, vec![crypt])
            .find_on_battlefield(P1, &BLOOD_CRYPT)
            .is_none()
    );
    let s2 = mode(1, vec![]);
    let saps = s2
        .battlefield
        .iter()
        .filter(|id| s2.characteristics(**id).unwrap().has_subtype("Saproling"))
        .count();
    assert_eq!(saps, 3);
}

#[test]
fn riths_charm_prevents_a_sources_damage() {
    let s = pool_for(
        Scenario::new()
            .active_player(P1)
            .step(Step::DeclareAttackers)
            .hand(P0, &[RITHS_CHARM])
            .battlefield(P1, &[GOBLIN_PIKER]),
        P0,
        "{R}{G}{W}",
    )
    .build();
    let piker = colours_on(&s, P1, &GOBLIN_PIKER);
    let s = attack(&s, P1, &[piker], P0);
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_stack(&cast_mode(
        &s,
        P0,
        &RITHS_CHARM,
        vec![],
        Payment::from_pool(),
        Some(2),
    ));
    let s = choose(&s, P0, vec![piker]);
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert_eq!(s.player(P0).life, 20);
}

#[test]
fn trevas_charm_modes() {
    let s = pool_for(
        Scenario::new()
            .hand(P0, &[TREVAS_CHARM, SHOCK])
            .library(P0, &[FOREST])
            .battlefield(P1, &[GLORIOUS_ANTHEM, GRIZZLY_BEARS]),
        P0,
        "{G}{W}{U}",
    )
    .build();
    let anthem = Target::Object(colours_on(&s, P1, &GLORIOUS_ANTHEM));
    let bears = Target::Object(colours_on(&s, P1, &GRIZZLY_BEARS));
    let charm = s.find_in_hand(P0, &TREVAS_CHARM).unwrap();
    // The Bears aren't attacking.
    assert!(
        apply(
            &s,
            GameAction::cast(P0, charm)
                .mode(Some(1))
                .targets(vec![bears])
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let done = resolve_stack(&cast_mode(
        &s,
        P0,
        &TREVAS_CHARM,
        vec![anthem],
        Payment::from_pool(),
        Some(0),
    ));
    assert!(done.find_on_battlefield(P1, &GLORIOUS_ANTHEM).is_none());
    let looted = resolve_stack(&cast_mode(
        &s,
        P0,
        &TREVAS_CHARM,
        vec![],
        Payment::from_pool(),
        Some(2),
    ));
    let shock = looted.find_in_hand(P0, &SHOCK).unwrap();
    let looted = choose(&looted, P0, vec![shock]);
    assert!(looted.find_in_hand(P0, &FOREST).is_some());
    assert!(looted.find_in_graveyard(P0, &SHOCK).is_some());
}

#[test]
fn trevas_charm_exiles_an_attacker() {
    let s = pool_for(
        Scenario::new()
            .active_player(P1)
            .step(Step::DeclareAttackers)
            .hand(P0, &[TREVAS_CHARM])
            .battlefield(P1, &[GRIZZLY_BEARS]),
        P0,
        "{G}{W}{U}",
    )
    .build();
    let bears = colours_on(&s, P1, &GRIZZLY_BEARS);
    let s = attack(&s, P1, &[bears], P0);
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_stack(&cast_mode(
        &s,
        P0,
        &TREVAS_CHARM,
        vec![Target::Object(bears)],
        Payment::from_pool(),
        Some(1),
    ));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(exiled_owned_by(&s, P1).len(), 1);
}

#[test]
fn urzas_guilt_draws_discards_then_drains_each_player() {
    let s = pool_for(
        Scenario::new()
            .hand(P0, &[URZAS_GUILT, SHOCK])
            .hand(P1, &[SHOCK])
            .library(P0, &[FOREST, ISLAND])
            .library(P1, &[FOREST, ISLAND]),
        P0,
        "{2}{U}{B}",
    )
    .build();
    // Three cards each, so each discards them all.
    let s = resolve_stack(&cast(&s, P0, &URZAS_GUILT, vec![], Payment::from_pool()));
    assert!(s.pending.is_none());
    for p in [P0, P1] {
        assert_eq!(s.player(p).hand.len(), 0);
        assert_eq!(s.player(p).life, 16);
    }
}

/// Rule 609.7a: the source may be an object that only an ability on the
/// stack still refers to.
#[test]
fn riths_charm_stops_a_sacrificed_creatures_ability() {
    let s = pool_for(
        Scenario::new()
            .hand(P0, &[RITHS_CHARM])
            .battlefield(P0, &[MOGG_FANATIC]),
        P0,
        "{R}{G}{W}",
    )
    .build();
    let fanatic = colours_on(&s, P0, &MOGG_FANATIC);
    let s = activate(
        &s,
        P0,
        fanatic,
        0,
        vec![Target::Player(P1)],
        Payment::default(),
    )
    .unwrap();
    let card = s.find_in_graveyard(P0, &MOGG_FANATIC).unwrap();
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &RITHS_CHARM,
        vec![],
        Payment::from_pool(),
        Some(2),
    ));
    let s = resolve_stack(&choose(&s, P0, vec![card]));
    assert_eq!(s.player(P1).life, 20);
}
