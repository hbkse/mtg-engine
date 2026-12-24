//! Behaviour tests for the blue Prophecy (PCY) cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// Ten mana of each colour in `player`'s pool.
fn rich(scenario: Scenario, player: PlayerId) -> Scenario {
    [
        ManaType::White,
        ManaType::Blue,
        ManaType::Black,
        ManaType::Red,
        ManaType::Green,
    ]
    .into_iter()
    .fold(scenario, |sc, m| sc.mana(player, m, 10))
}

/// P0 casts `card` from the pool and it resolves.
fn play(s: &GameState, card: &OracleId, targets: Vec<Target>) -> GameState {
    resolve_top(&cast(s, P0, card, targets, Payment::from_pool()))
}

/// Overburden: whoever puts a nontoken creature onto the battlefield returns
/// a land they control; not a token, and with no land nothing.
#[test]
fn overburden_costs_a_land_per_creature() {
    let s = rich(rich(Scenario::new(), P0), P1)
        .battlefield(P0, &[OVERBURDEN, FOREST])
        .battlefield(P1, &[ISLAND, MOUNTAIN])
        .hand(P0, &[GRIZZLY_BEARS, RAISE_THE_ALARM])
        .build();
    let s = resolve_stack(&play(&s, &RAISE_THE_ALARM, vec![]));
    assert!(s.find_on_battlefield(P0, &FOREST).is_some(), "tokens");
    let s = resolve_stack(&play(&s, &GRIZZLY_BEARS, vec![]));
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert_eq!(s.player(P1).hand.len(), 0);
    // The opponent's creature costs them one of their lands, their choice.
    let s = rich(Scenario::new(), P1)
        .active_player(P1)
        .battlefield(P0, &[OVERBURDEN, FOREST])
        .battlefield(P1, &[ISLAND, MOUNTAIN])
        .hand(P1, &[GRIZZLY_BEARS])
        .build();
    let s = resolve_top(&cast(&s, P1, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    let mountain = s.find_on_battlefield(P1, &MOUNTAIN).unwrap();
    let s = choose(&s, P1, vec![mountain]);
    assert!(s.find_in_hand(P1, &MOUNTAIN).is_some());
    assert!(s.find_on_battlefield(P1, &ISLAND).is_some());
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
}

/// Overburden: returning an opponent's creature to the battlefield under its
/// owner's control, you put it there.
#[test]
fn overburden_charges_the_player_who_put_it_there() {
    let s = rich(Scenario::new(), P0)
        .battlefield(P0, &[OVERBURDEN, FOREST])
        .battlefield(P1, &[ISLAND, GRIZZLY_BEARS])
        .hand(P0, &[FLICKER_OF_FATE])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = play(&s, &FLICKER_OF_FATE, vec![Target::Object(bears)]);
    let s = resolve_stack(&s);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P1, &ISLAND).is_some());
}

fn theft(theirs: &[OracleId]) -> GameState {
    rich(Scenario::new(), P0)
        .hand(P0, &[PSYCHIC_THEFT])
        .hand(P1, theirs)
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build()
}

/// Psychic Theft: the chosen instant or sorcery is exiled face up, and
/// returns to its owner at the next end step if it wasn't cast.
#[test]
fn psychic_theft_returns_an_uncast_card() {
    let s = play(
        &theft(&[LIGHTNING_BOLT, GRIZZLY_BEARS, WRATH_OF_GOD]),
        &PSYCHIC_THEFT,
        vec![Target::Player(P1)],
    );
    let bolt = s.find_in_hand(P1, &LIGHTNING_BOLT).unwrap();
    let bears = s.find_in_hand(P1, &GRIZZLY_BEARS).unwrap();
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
    let s = choose(&s, P0, vec![bolt]);
    let exiled = exiled(&s, &LIGHTNING_BOLT);
    assert!(!s.object(exiled).unwrap().face_down);
    let s = resolve_stack(&advance_until(&s, |s| {
        s.turn.step == Step::End && !s.stack.is_empty()
    }));
    assert!(s.find_in_hand(P1, &LIGHTNING_BOLT).is_some());
    // No instant or sorcery: nothing is exiled.
    let s = play(
        &theft(&[GRIZZLY_BEARS]),
        &PSYCHIC_THEFT,
        vec![Target::Player(P1)],
    );
    let s = if s.pending.is_some() {
        choose(&s, P0, vec![])
    } else {
        s
    };
    assert!(s.exile.is_empty());
    assert_eq!(s.player(P1).hand.len(), 1);
}

/// Psychic Theft: the card is cast once, paying for it; it then stays in its
/// owner's graveyard. It can still be cast with the end step trigger on the
/// stack (rulings).
#[test]
fn psychic_theft_casts_the_card_once() {
    let s = play(
        &theft(&[LIGHTNING_BOLT]),
        &PSYCHIC_THEFT,
        vec![Target::Player(P1)],
    );
    let s = match s.find_in_hand(P1, &LIGHTNING_BOLT) {
        Some(bolt) => choose(&s, P0, vec![bolt]),
        None => s,
    };
    let bolt = exiled(&s, &LIGHTNING_BOLT);
    let now = resolve_top(
        &cast_from(&s, P0, bolt, vec![Target::Player(P1)], Payment::from_pool()).unwrap(),
    );
    let mut at_end = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let bolt_them = vec![Target::Player(P1)];
    assert!(
        cast_from(&at_end, P0, bolt, bolt_them, Payment::from_pool()).is_err(),
        "it isn't free"
    );
    at_end.player_mut(P0).mana_pool.add(ManaType::Red, 1);
    let late = resolve_stack(
        &cast_from(
            &at_end,
            P0,
            bolt,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    for s in [now, late] {
        assert_eq!(s.player(P1).life, 17);
        assert!(s.find_in_graveyard(P1, &LIGHTNING_BOLT).is_some());
        let s = advance_until(&s, |s| s.turn.number == 2);
        assert!(s.find_in_graveyard(P1, &LIGHTNING_BOLT).is_some());
    }
}

fn on_board(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn with_hand(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_in_hand(p, card).unwrap()
}

fn paying(additional: Vec<AdditionalCost>) -> Payment {
    Payment {
        additional,
        ..Payment::from_pool()
    }
}

fn cast_on(s: &GameState, p: PlayerId, card: &OracleId, t: Vec<Target>) -> GameState {
    resolve_stack(&cast(s, p, card, t, Payment::from_pool()))
}

#[test]
fn alexi_returns_x_creatures_for_x_blue_and_two_cards() {
    let s = Scenario::new()
        .battlefield(P0, &[ALEXI_ZEPHYR_MAGE])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .hand(P0, &[PLAINS, ISLAND])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let alexi = on_board(&s, P0, &ALEXI_ZEPHYR_MAGE);
    let two = vec![
        Target::Object(on_board(&s, P1, &GRIZZLY_BEARS)),
        Target::Object(on_board(&s, P1, &HILL_GIANT)),
    ];
    let payment = paying(vec![
        AdditionalCost::Discard(with_hand(&s, P0, &PLAINS)),
        AdditionalCost::Discard(with_hand(&s, P0, &ISLAND)),
    ]);
    let i = ability_index(&s, alexi, "Return X target creatures");
    assert!(activate_x(&s, P0, alexi, i, two[..1].to_vec(), payment.clone(), 2).is_err());
    let s = activate_x(&s, P0, alexi, i, two, payment, 2).unwrap();
    let s = resolve_stack(&s);
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_hand(P1, &HILL_GIANT).is_some());
}

#[test]
fn alexis_cloak_gives_shroud_at_instant_speed() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[ALEXIS_CLOAK, MAGETAS_BOON])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::White, 2)
        .build();
    let bears = on_board(&s, P0, &GRIZZLY_BEARS);
    let s = act(&s, GameAction::pass(P1));
    // Ruling: Auras already there stay.
    let s = cast_on(&s, P0, &MAGETAS_BOON, vec![Target::Object(bears)]);
    let s = act(&s, GameAction::pass(P1));
    let s = cast_on(&s, P0, &ALEXIS_CLOAK, vec![Target::Object(bears)]);
    assert!(s.find_on_battlefield(P0, &MAGETAS_BOON).is_some());
    assert_eq!(s.toughness(bears), Some(4));
    assert!(s.has_keyword(bears, Keyword::Shroud));
}

#[test]
fn avatar_of_will_costs_six_less_against_an_empty_hand() {
    let position = |theirs: &[OracleId]| {
        Scenario::new()
            .hand(P0, &[AVATAR_OF_WILL])
            .hand(P1, theirs)
            .mana(P0, ManaType::Blue, 2)
            .build()
    };
    let go = |s: &GameState| try_cast(s, P0, &AVATAR_OF_WILL, vec![], Payment::from_pool());
    assert!(go(&position(&[ISLAND])).is_err());
    let s = resolve_stack(&go(&position(&[])).unwrap());
    assert!(s.find_on_battlefield(P0, &AVATAR_OF_WILL).is_some());
}

#[test]
fn denying_wind_exiles_up_to_seven_cards() {
    let s = Scenario::new()
        .hand(P0, &[DENYING_WIND])
        .library(P1, &[GRIZZLY_BEARS; 9])
        .mana(P0, ManaType::Blue, 9)
        .build();
    let s = cast_on(&s, P0, &DENYING_WIND, vec![Target::Player(P1)]);
    let cards: Vec<ObjectId> = s.players[1].library.to_vec();
    let pick = |n: usize| {
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: cards[..n].to_vec(),
            },
            &ApplyFlags::NONE,
        )
    };
    assert!(pick(8).is_err());
    assert_eq!(pick(0).unwrap().players[1].library.len(), 9);
    let s = choose(&s, P0, cards[..7].to_vec());
    assert_eq!(s.players[1].library.len(), 2);
    assert_eq!(exiled_owned_by(&s, P1).len(), 7);
}

#[test]
fn excavation_lets_any_player_trade_a_land_for_a_card() {
    let s = Scenario::new()
        .battlefield(P0, &[EXCAVATION])
        .battlefield(P1, &[ISLAND])
        .unknown_library(P1, 2)
        .mana(P1, ManaType::Colorless, 1)
        .build();
    let excavation = on_board(&s, P0, &EXCAVATION);
    let island = on_board(&s, P1, &ISLAND);
    let s = act(&s, GameAction::pass(P0));
    let i = ability_index(&s, excavation, "Draw a card");
    let payment = paying(vec![AdditionalCost::Sacrifice(island)]);
    let s = activate(&s, P1, excavation, i, vec![], payment).unwrap();
    let s = resolve_stack(&s);
    assert_eq!(s.players[1].hand.len(), 1);
    assert!(s.find_in_graveyard(P1, &ISLAND).is_some());
}

#[test]
fn foil_can_discard_an_island_and_another_card() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[LIGHTNING_BOLT])
        .hand(P0, &[FOIL, ISLAND, PLAINS, FOREST])
        .mana(P1, ManaType::Red, 1)
        .build();
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let s = act(&s, GameAction::pass(P1));
    let [island, plains, forest] = [ISLAND, PLAINS, FOREST].map(|c| with_hand(&s, P0, &c));
    let bolt = vec![Target::Object(spell_at(&s, 0))];
    let go = |ids: &[ObjectId]| {
        let payment = Payment {
            alternative: Some(AlternativeCost::Printed),
            ..paying(ids.iter().map(|i| AdditionalCost::Discard(*i)).collect())
        };
        try_cast(&s, P0, &FOIL, bolt.clone(), payment)
    };
    assert!(go(&[plains, forest]).is_err());
    assert!(go(&[island]).is_err());
    assert!(go(&[island, island]).is_err());
    let s = resolve_stack(&go(&[island, plains]).unwrap());
    assert_eq!(s.players[0].life, 20);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

#[test]
fn gulf_squid_taps_the_target_players_lands() {
    let s = Scenario::new()
        .battlefield(P0, &[ISLAND])
        .battlefield(P1, &[FOREST, PLAINS, GRIZZLY_BEARS])
        .hand(P0, &[GULF_SQUID])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = cast(&s, P0, &GULF_SQUID, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let s = resolve_stack(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    let tapped = |p, c: &OracleId| s.objects[&on_board(&s, p, c)].tapped;
    assert!(tapped(P1, &FOREST) && tapped(P1, &PLAINS));
    assert!(!tapped(P1, &GRIZZLY_BEARS) && !tapped(P0, &ISLAND));
}

#[test]
fn hazy_homunculus_cant_be_blocked_past_an_untapped_land() {
    for tapped in [false, true] {
        let mut scenario = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[HAZY_HOMUNCULUS])
            .battlefield(P1, &[GRIZZLY_BEARS]);
        scenario = if tapped {
            scenario.battlefield_tapped(P1, &[FOREST])
        } else {
            scenario.battlefield(P1, &[FOREST])
        };
        let s = scenario.build();
        let homunculus = on_board(&s, P0, &HAZY_HOMUNCULUS);
        let bears = on_board(&s, P1, &GRIZZLY_BEARS);
        let s = to_declare_blockers(&attack(&s, P0, &[homunculus], P1));
        assert_eq!(
            try_declare_blocks(&s, P1, &[(bears, homunculus)]).is_ok(),
            tapped
        );
    }
}

#[test]
fn heightened_awareness_discards_the_hand_and_draws_an_extra_card() {
    let s = Scenario::new()
        .hand(P0, &[HEIGHTENED_AWARENESS, ISLAND, PLAINS])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Blue, 5)
        .build();
    let s = cast_on(&s, P0, &HEIGHTENED_AWARENESS, vec![]);
    assert!(s.players[0].hand.is_empty());
    // P1's turn, then P0's: the draw and the additional card.
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain
    });
    assert_eq!(s.players[0].hand.len(), 2);
}

#[test]
fn mana_vapors_stops_the_players_lands_untapping_once() {
    let s = Scenario::new()
        .battlefield(P0, &[ISLAND])
        .battlefield_tapped(P1, &[FOREST, GRIZZLY_BEARS])
        .hand(P0, &[MANA_VAPORS])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = cast_on(&s, P0, &MANA_VAPORS, vec![Target::Player(P1)]);
    let forest = on_board(&s, P1, &FOREST);
    let bears = on_board(&s, P1, &GRIZZLY_BEARS);
    let s = advance_until(&s, |s| {
        s.turn.number == 2 && s.turn.step == Step::PrecombatMain
    });
    assert!(s.objects[&forest].tapped);
    assert!(!s.objects[&bears].tapped);
    let s = advance_until(&s, |s| {
        s.turn.number == 4 && s.turn.step == Step::PrecombatMain
    });
    assert!(!s.objects[&forest].tapped);
}

/// Ruling: lands that arrive after it resolved don't untap either.
#[test]
fn mana_vapors_covers_lands_that_arrive_later() {
    let s = Scenario::new()
        .hand(P0, &[MANA_VAPORS, FOREST])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = cast_on(&s, P0, &MANA_VAPORS, vec![Target::Player(P0)]);
    let s = play_land(&s, P0, &FOREST);
    let forest = on_board(&s, P0, &FOREST);
    let s = activate(&s, P0, forest, 0, vec![], Payment::from_pool()).unwrap();
    assert!(s.objects[&forest].tapped);
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain
    });
    assert!(s.objects[&forest].tapped);
}

/// Rhystic Scrying: draw three, then discard three if a player pays {2}.
#[test]
fn rhystic_scrying_discards_if_someone_pays() {
    let s = Scenario::new()
        .hand(P0, &[RHYSTIC_SCRYING, FOREST])
        .library(P0, &[SHOCK, SHOCK, SHOCK, SHOCK])
        .mana(P0, ManaType::Blue, 4)
        .mana(P1, ManaType::Red, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RHYSTIC_SCRYING,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), 4);
    let s = pay(&s, P0, None);
    assert_eq!(pay(&s, P1, None).player(P0).hand.len(), 4);
    let s = pay(&s, P1, Some(Payment::from_pool()));
    let shocks = s.player(P0).hand[1..].to_vec();
    assert_eq!(choose(&s, P0, shocks).player(P0).hand.len(), 1);
}

const P1: PlayerId = PlayerId(1);

fn on(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn start(
    s: &GameState,
    p: PlayerId,
    source: ObjectId,
    fragment: &str,
    targets: Vec<Target>,
) -> Result<GameState, InvalidAction> {
    let i = ability_index(s, source, fragment);
    activate(s, p, source, i, targets, Payment::from_pool())
}

fn pool() -> Payment {
    Payment::from_pool()
}

fn saccing(card: ObjectId) -> Payment {
    Payment {
        additional: vec![AdditionalCost::Sacrifice(card)],
        ..Payment::from_pool()
    }
}

fn in_hand(s: &GameState, p: PlayerId, card: &OracleId) -> bool {
    s.find_in_hand(p, card).is_some()
}

#[test]
fn quicksilver_wall_may_be_returned_by_either_player() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[QUICKSILVER_WALL])
        .mana(P1, ManaType::Blue, 4)
        .build();
    let wall = on(&s, P0, &QUICKSILVER_WALL);
    let s = resolve_stack(&start(&s, P1, wall, "owner's hand", vec![]).unwrap());
    assert!(in_hand(&s, P0, &QUICKSILVER_WALL));
}

/// Rethink targeting P1's Grizzly Bears, with P1 holding `extra` mana.
fn rethink_on_bears(extra: u32) -> GameState {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[RETHINK])
        .mana(P1, ManaType::Green, 2 + extra)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = cast(&s, P1, &GRIZZLY_BEARS, vec![], pool());
    let spell = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P1));
    let s = cast(&s, P0, &RETHINK, vec![Target::Object(spell)], pool());
    resolve_top(&s)
}

#[test]
fn rethink_asks_for_the_spells_mana_value() {
    let s = rethink_on_bears(2);
    let paid = pay(&s, P1, Some(pool()));
    assert_eq!(paid.stack.len(), 1);
    let declined = pay(&s, P1, None);
    assert!(declined.stack.is_empty());
    assert!(declined.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
}

#[test]
fn rethink_cant_be_paid_short_of_the_mana_value() {
    let s = rethink_on_bears(1);
    let short = apply(
        &s,
        GameAction::PayCost {
            player: P1,
            payment: Some(pool()),
        },
        &ApplyFlags::NONE,
    );
    match s.pending {
        Some(_) => assert!(short.is_err()),
        // With no way to pay, it isn't asked.
        None => assert!(s.stack.is_empty()),
    }
}

fn deluge(mana: u32) -> (GameState, ObjectId) {
    let s = Scenario::new()
        .battlefield(P0, &[RHYSTIC_DELUGE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 1)
        .mana(P1, ManaType::Green, mana)
        .build();
    let deluge = on(&s, P0, &RHYSTIC_DELUGE);
    let bears = on(&s, P1, &GRIZZLY_BEARS);
    let s = start(&s, P0, deluge, "Tap target", vec![Target::Object(bears)]).unwrap();
    (resolve_top(&s), bears)
}

#[test]
fn rhystic_deluge_taps_unless_the_controller_pays() {
    let (s, bears) = deluge(1);
    assert!(!pay(&s, P1, Some(pool())).object(bears).unwrap().tapped);
    assert!(pay(&s, P1, None).object(bears).unwrap().tapped);
}

fn study() -> GameState {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[RHYSTIC_STUDY])
        .library(P0, &[ISLAND])
        .hand(P1, &[GRIZZLY_BEARS])
        .mana(P1, ManaType::Green, 3)
        .build();
    let s = cast(&s, P1, &GRIZZLY_BEARS, vec![], pool());
    resolve_top(&s)
}

#[test]
fn rhystic_study_draws_only_if_the_caster_doesnt_pay() {
    let s = study();
    let paid = pay(&s, P1, Some(pool()));
    assert!(paid.pending.is_none());
    assert!(!in_hand(&paid, P0, &ISLAND));
    let declined = pay(&s, P1, None);
    let yes = option(&declined, P0, 1);
    assert!(in_hand(&yes, P0, &ISLAND));
    let no = option(&declined, P0, 0);
    assert!(!in_hand(&no, P0, &ISLAND));
    // The trigger resolved above the spell.
    assert_eq!(no.stack.len(), 1);
}

#[test]
fn ribbon_snake_loses_flying_when_an_opponent_pays() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[RIBBON_SNAKE])
        .mana(P1, ManaType::Blue, 2)
        .build();
    let snake = on(&s, P0, &RIBBON_SNAKE);
    assert!(s.has_keyword(snake, Keyword::Flying));
    let s = resolve_stack(&start(&s, P1, snake, "loses flying", vec![]).unwrap());
    assert!(!s.has_keyword(snake, Keyword::Flying));
}

fn serpent_attacks() -> (GameState, ObjectId) {
    let s = Scenario::new()
        .battlefield(P0, &[SHROUDED_SERPENT])
        .battlefield(P1, &[GIANT_SPIDER, ISLAND, ISLAND, ISLAND, ISLAND])
        .build();
    let serpent = on(&s, P0, &SHROUDED_SERPENT);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[serpent], P1);
    (resolve_top(&s), serpent)
}

#[test]
fn shrouded_serpent_is_unblockable_unless_the_defender_pays() {
    let (s, serpent) = serpent_attacks();
    let spider = on(&s, P1, &GIANT_SPIDER);
    let lands: Vec<ObjectId> = s
        .battlefield
        .iter()
        .copied()
        .filter(|id| {
            s.object(*id)
                .is_some_and(|o| o.card.oracle_id.as_ref() == Some(&ISLAND))
        })
        .collect();
    let paid = pay(&s, P1, Some(Payment::tap(&lands)));
    let paid = to_declare_blockers(&paid);
    assert!(try_declare_blocks(&paid, P1, &[(spider, serpent)]).is_ok());
    let declined = to_declare_blockers(&pay(&s, P1, None));
    assert!(try_declare_blocks(&declined, P1, &[(spider, serpent)]).is_err());
}

#[test]
fn spiketail_drake_counters_unless_three_is_paid() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[SPIKETAIL_DRAKE])
        .hand(P1, &[GRIZZLY_BEARS])
        .mana(P1, ManaType::Green, 5)
        .build();
    let drake = on(&s, P0, &SPIKETAIL_DRAKE);
    let s = cast(&s, P1, &GRIZZLY_BEARS, vec![], pool());
    let spell = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P1));
    let s = start(&s, P0, drake, "Counter target", vec![Target::Object(spell)]).unwrap();
    assert!(s.find_in_graveyard(P0, &SPIKETAIL_DRAKE).is_some());
    let s = resolve_top(&s);
    assert_eq!(pay(&s, P1, Some(pool())).stack.len(), 1);
    assert!(pay(&s, P1, None).stack.is_empty());
}

#[test]
fn stormwatch_eagle_returns_for_a_land() {
    let s = Scenario::new()
        .battlefield(P0, &[STORMWATCH_EAGLE, ISLAND, GRIZZLY_BEARS])
        .build();
    let eagle = on(&s, P0, &STORMWATCH_EAGLE);
    let i = ability_index(&s, eagle, "owner's hand");
    let bears = on(&s, P0, &GRIZZLY_BEARS);
    assert!(activate(&s, P0, eagle, i, vec![], saccing(bears)).is_err());
    let land = on(&s, P0, &ISLAND);
    let s = resolve_stack(&activate(&s, P0, eagle, i, vec![], saccing(land)).unwrap());
    assert!(in_hand(&s, P0, &STORMWATCH_EAGLE));
    assert!(s.find_in_graveyard(P0, &ISLAND).is_some());
}

#[test]
fn sunken_field_grants_the_enchanted_land_a_counter_ability() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[GRIZZLY_BEARS])
        .battlefield(P0, &[ISLAND])
        .mana(P1, ManaType::Green, 3)
        .attached(P0, &SUNKEN_FIELD, P0, &ISLAND)
        .build();
    let island = on(&s, P0, &ISLAND);
    let s = cast(&s, P1, &GRIZZLY_BEARS, vec![], pool());
    let spell = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P1));
    let s = start(
        &s,
        P0,
        island,
        "Counter target",
        vec![Target::Object(spell)],
    )
    .unwrap();
    assert!(s.object(island).unwrap().tapped);
    let s = resolve_top(&s);
    assert_eq!(pay(&s, P1, Some(pool())).stack.len(), 1);
    assert!(pay(&s, P1, None).stack.is_empty());
}

#[test]
fn troublesome_spirit_taps_your_lands_at_your_end_step() {
    let s = Scenario::new()
        .battlefield(P0, &[TROUBLESOME_SPIRIT, ISLAND])
        .battlefield(P1, &[FOREST])
        .build();
    let s = advance_until(&s, |s| !s.stack.is_empty());
    assert_eq!(s.turn.step, Step::End);
    let s = resolve_top(&s);
    assert!(s.object(on(&s, P0, &ISLAND)).unwrap().tapped);
    assert!(!s.object(on(&s, P1, &FOREST)).unwrap().tapped);
}

#[test]
fn windscouter_returns_at_end_of_combat_after_attacking() {
    let s = Scenario::new().battlefield(P0, &[WINDSCOUTER]).build();
    let scout = on(&s, P0, &WINDSCOUTER);
    let s = to_declare_attackers(&s);
    let s = resolve_stack(&attack(&s, P0, &[scout], P1));
    assert!(s.find_on_battlefield(P0, &WINDSCOUTER).is_some());
    let s = advance_until(&s, |s| {
        s.turn.step == Step::EndOfCombat && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    assert!(in_hand(&s, P0, &WINDSCOUTER));
}

#[test]
fn windscouter_returns_at_end_of_combat_after_blocking() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[WINDSCOUTER])
        .build();
    let bears = on(&s, P0, &GRIZZLY_BEARS);
    let scout = on(&s, P1, &WINDSCOUTER);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[bears], P1);
    let s = to_declare_blockers(&s);
    let s = try_declare_blocks(&s, P1, &[(scout, bears)]).unwrap();
    let s = resolve_stack(&s);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::EndOfCombat && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    assert!(in_hand(&s, P1, &WINDSCOUTER));
}

fn withdraw() -> (GameState, ObjectId, ObjectId) {
    let s = Scenario::new()
        .battlefield(P0, &[GIANT_SPIDER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[WITHDRAW])
        .mana(P0, ManaType::Blue, 2)
        .mana(P1, ManaType::Green, 1)
        .build();
    let spider = on(&s, P0, &GIANT_SPIDER);
    let bears = on(&s, P1, &GRIZZLY_BEARS);
    (s, spider, bears)
}

#[test]
fn withdraw_needs_two_different_creatures() {
    let (s, spider, _) = withdraw();
    let both = vec![Target::Object(spider), Target::Object(spider)];
    assert!(try_cast(&s, P0, &WITHDRAW, both, pool()).is_err());
}

#[test]
fn withdraw_returns_the_second_unless_its_controller_pays() {
    let (s, spider, bears) = withdraw();
    let targets = vec![Target::Object(spider), Target::Object(bears)];
    let s = resolve_top(&cast(&s, P0, &WITHDRAW, targets, pool()));
    assert!(in_hand(&s, P0, &GIANT_SPIDER));
    let paid = pay(&s, P1, Some(pool()));
    assert!(paid.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
    let declined = pay(&s, P1, None);
    assert!(in_hand(&declined, P1, &GRIZZLY_BEARS));
}

/// Windscouter: blinked during combat it is a new object, which stays
/// (603.7c); exiled, it stays in exile.
#[test]
fn windscouter_that_left_and_came_back_stays() {
    for removal in [CLOUDSHIFT, SWORDS_TO_PLOWSHARES] {
        let s = Scenario::new()
            .battlefield(P0, &[WINDSCOUTER, PLAINS])
            .hand(P0, std::slice::from_ref(&removal))
            .build();
        let scout = on(&s, P0, &WINDSCOUTER);
        let plains = on(&s, P0, &PLAINS);
        let s = attack(&to_declare_attackers(&s), P0, &[scout], P1);
        for s in [s.clone(), resolve_top(&s)] {
            let s = cast(
                &s,
                P0,
                &removal,
                vec![Target::Object(scout)],
                Payment::tap(&[plains]),
            );
            let s = advance_until(&resolve_stack(&s), |s| s.turn.step == Step::PostcombatMain);
            assert!(!in_hand(&s, P0, &WINDSCOUTER));
        }
    }
}

/// Withdraw: with the second target gone, the first is still returned and
/// nobody is asked to pay (608.2b).
#[test]
fn withdraw_with_an_illegal_second_target() {
    let s = rich(Scenario::new(), P1)
        .battlefield(P0, &[GIANT_SPIDER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[WITHDRAW])
        .hand(P1, &[ALEXIS_CLOAK])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let spider = on(&s, P0, &GIANT_SPIDER);
    let bears = on(&s, P1, &GRIZZLY_BEARS);
    let targets = vec![Target::Object(spider), Target::Object(bears)];
    let s = cast(&s, P0, &WITHDRAW, targets, pool());
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_top(&cast(
        &s,
        P1,
        &ALEXIS_CLOAK,
        vec![Target::Object(bears)],
        pool(),
    ));
    let s = resolve_top(&s);
    assert!(in_hand(&s, P0, &GIANT_SPIDER));
    assert!(s.pending.is_none(), "{:?}", s.pending);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

/// Rethink: the mana value of a spell on the stack counts its X (202.3e).
#[test]
fn rethink_counts_the_x_of_a_spell() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[BLAZE])
        .hand(P0, &[RETHINK])
        .mana(P1, ManaType::Red, 7)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = cast_x(&s, P1, &BLAZE, vec![Target::Player(P0)], 3, pool());
    let spell = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&cast(&s, P0, &RETHINK, vec![Target::Object(spell)], pool()));
    let refused = apply(
        &s,
        GameAction::PayCost {
            player: P1,
            payment: Some(pool()),
        },
        &ApplyFlags::NONE,
    );
    assert!(refused.is_err(), "3 mana can't pay 4");
    assert!(pay(&s, P1, None).stack.is_empty());
}

/// Heightened Awareness put onto the battlefield from the hand (Charmed
/// Griffin): the entering card isn't part of the hand it discards (614.13a).
#[test]
fn heightened_awareness_does_not_discard_itself_as_it_enters_from_the_hand() {
    let s = Scenario::new()
        .hand(P0, &[CHARMED_GRIFFIN])
        .hand(P1, &[HEIGHTENED_AWARENESS, ISLAND, PLAINS])
        .mana(P0, ManaType::White, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CHARMED_GRIFFIN,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let awareness = s.find_in_hand(P1, &HEIGHTENED_AWARENESS).unwrap();
    let s = choose(&s, P1, vec![awareness]);
    assert!(s.find_on_battlefield(P1, &HEIGHTENED_AWARENESS).is_some());
    assert!(s.players[1].hand.is_empty());
    assert_eq!(s.players[1].graveyard.len(), 2);
}
