//! Behaviour tests for the multicolor Amonkhet (AKH) cards: each test
//! casts, activates, triggers or attacks with the card and checks the result
//! against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

// ----- Aftermath (rule 702.127) -----

/// Start makes two 1/1 white Warriors with vigilance; Finish (aftermath)
/// sacrifices a creature as an additional cost and destroys a creature.
#[test]
fn start_finish_makes_warriors_then_trades_one_for_a_creature() {
    let s = Scenario::new()
        .hand(P0, &[START_FINISH])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::White, 3)
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = resolve_top(&cast_first_half(&s, P0, &START_FINISH, vec![]));
    let warriors_of = |s: &GameState| -> Vec<ObjectId> {
        s.permanents()
            .filter(|o| o.controller == P0 && o.card.name == "Warrior Token")
            .map(|o| o.id)
            .collect()
    };
    let warriors = warriors_of(&s);
    assert_eq!(warriors.len(), 2);
    assert!(s.has_keyword(warriors[0], Keyword::Vigilance));
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let card = s.find_in_graveyard(P0, &START_FINISH).unwrap();
    // Without the sacrifice it can't be cast.
    assert!(
        try_cast_half(
            &s,
            P0,
            card,
            SplitHalf::Right,
            vec![Target::Object(giant)],
            0
        )
        .is_err()
    );
    let s = act(
        &s,
        GameAction::cast(P0, card)
            .half(SplitHalf::Right)
            .targets(vec![Target::Object(giant)])
            .payment(Payment {
                additional: vec![AdditionalCost::Sacrifice(warriors[0])],
                ..Payment::from_pool()
            })
            .build(),
    );
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert_eq!(warriors_of(&s), vec![warriors[1]]);
    exiled(&s, &START_FINISH);
}

/// Reduce counters a spell unless its controller pays {3}; Rubble
/// (aftermath) keeps up to three lands from untapping during their
/// controller's next untap step.
#[test]
fn reduce_rubble_counters_then_holds_lands_down() {
    let s = Scenario::new()
        .hand(P0, &[REDUCE_RUBBLE, SHOCK])
        .battlefield_tapped(P1, &[FOREST])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Blue, 3)
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let shock = spell_at(&s, 0);
    let s = resolve_top(&cast_first_half(
        &s,
        P0,
        &REDUCE_RUBBLE,
        vec![Target::Object(shock)],
    ));
    let s = pay(&s, P0, None);
    assert!(s.stack.is_empty());
    assert_eq!(s.player(P1).life, 20);
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let s = resolve_top(&cast_aftermath(
        &s,
        P0,
        &REDUCE_RUBBLE,
        vec![Target::Object(forest)],
        0,
    ));
    exiled(&s, &REDUCE_RUBBLE);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::Upkeep
    });
    assert!(s.object(forest).unwrap().tapped);
}

/// Destined gives +1/+0 and indestructible; Lead (aftermath) makes every
/// creature able to block the target creature this turn do so.
#[test]
fn destined_lead_pumps_then_lures() {
    let s = Scenario::new()
        .hand(P0, &[DESTINED_LEAD])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Green, 4)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast_first_half(
        &s,
        P0,
        &DESTINED_LEAD,
        vec![Target::Object(bears)],
    ));
    assert_eq!(s.power(bears), Some(3));
    assert!(s.has_keyword(bears, Keyword::Indestructible));
    let s = resolve_top(&cast_aftermath(
        &s,
        P0,
        &DESTINED_LEAD,
        vec![Target::Object(bears)],
        0,
    ));
    exiled(&s, &DESTINED_LEAD);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bears], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(
        apply(
            &s,
            GameAction::declare_blockers(P1, vec![]).build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    block(&s, P1, giant, bears);
}

/// Onward gives +X/+0 where X is the creature's power; Victory (aftermath)
/// gives double strike.
#[test]
fn onward_victory_doubles_power_then_strikes_twice() {
    let s = Scenario::new()
        .hand(P0, &[ONWARD_VICTORY])
        .battlefield(P0, &[HILL_GIANT])
        .mana(P0, ManaType::Red, 3)
        .mana(P0, ManaType::White, 3)
        .build();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast_first_half(
        &s,
        P0,
        &ONWARD_VICTORY,
        vec![Target::Object(giant)],
    ));
    assert_eq!(s.power(giant), Some(6));
    assert_eq!(s.toughness(giant), Some(3));
    let s = resolve_top(&cast_aftermath(
        &s,
        P0,
        &ONWARD_VICTORY,
        vec![Target::Object(giant)],
        0,
    ));
    assert!(s.has_keyword(giant, Keyword::DoubleStrike));
    exiled(&s, &ONWARD_VICTORY);
}

/// Spring puts a basic land from the library onto the battlefield tapped;
/// Mind (aftermath, an instant) draws two.
#[test]
fn spring_mind_ramps_then_draws_two() {
    let s = Scenario::new()
        .hand(P0, &[SPRING_MIND])
        .library(P0, &[FOREST, GRIZZLY_BEARS, HILL_GIANT, SIEGE_WURM])
        .mana(P0, ManaType::Green, 3)
        .mana(P0, ManaType::Blue, 6)
        .build();
    let s = resolve_top(&cast_first_half(&s, P0, &SPRING_MIND, vec![]));
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    let land = s.find_on_battlefield(P0, &FOREST).unwrap();
    assert!(s.object(land).unwrap().tapped);
    let s = resolve_top(&cast_aftermath(&s, P0, &SPRING_MIND, vec![], 0));
    assert_eq!(s.player(P0).hand.len(), 2);
    exiled(&s, &SPRING_MIND);
}

/// Prepare untaps a creature and gives it +2/+2 and lifelink; Fight
/// (aftermath) has a creature you control fight an opponent's creature.
#[test]
fn prepare_fight_readies_then_fights() {
    let s = Scenario::new()
        .hand(P0, &[PREPARE_FIGHT])
        .battlefield_tapped(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Green, 4)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast_first_half(
        &s,
        P0,
        &PREPARE_FIGHT,
        vec![Target::Object(bears)],
    ));
    assert!(!s.object(bears).unwrap().tapped);
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(4), Some(4)));
    assert!(s.has_keyword(bears, Keyword::Lifelink));
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast_aftermath(
        &s,
        P0,
        &PREPARE_FIGHT,
        vec![Target::Object(bears), Target::Object(giant)],
        0,
    ));
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    // Rule 702.15b: lifelink works for any damage, a fight's included.
    assert_eq!(s.player(P0).life, 24);
    exiled(&s, &PREPARE_FIGHT);
}

/// Failure returns a spell to its owner's hand; Comply (aftermath) names a
/// card, and until your next turn opponents can't cast spells with that
/// name.
#[test]
fn failure_comply_bounces_a_spell_then_forbids_a_name() {
    let s = Scenario::new()
        .hand(P0, &[FAILURE_COMPLY, SHOCK])
        .hand(P1, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::White, 2)
        .mana(P1, ManaType::Red, 1)
        .build();
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let shock = spell_at(&s, 0);
    let s = resolve_top(&cast_first_half(
        &s,
        P0,
        &FAILURE_COMPLY,
        vec![Target::Object(shock)],
    ));
    assert!(s.stack.is_empty());
    assert!(s.find_in_hand(P0, &SHOCK).is_some());
    let s = resolve_top(&cast_aftermath(&s, P0, &FAILURE_COMPLY, vec![], 0));
    let s = name(&s, P0, "Shock");
    exiled(&s, &FAILURE_COMPLY);
    let s = act(&s, GameAction::pass(P0));
    assert!(
        try_cast(
            &s,
            P1,
            &SHOCK,
            vec![Target::Player(P0)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Rags gives all creatures -2/-2; Riches (aftermath) has each opponent
/// choose a creature they control, and you gain control of it.
#[test]
fn rags_riches_shrinks_then_steals() {
    let s = Scenario::new()
        .hand(P0, &[RAGS_RICHES])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Black, 4)
        .mana(P0, ManaType::Blue, 7)
        .build();
    let s = resolve_top(&cast_first_half(&s, P0, &RAGS_RICHES, vec![]));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    assert_eq!(s.power(giant), Some(1));
    let s = resolve_top(&cast_aftermath(&s, P0, &RAGS_RICHES, vec![], 0));
    let s = if s.pending.is_some() {
        choose(&s, P1, vec![giant])
    } else {
        s
    };
    assert_eq!(s.object(giant).unwrap().controller, P0);
    exiled(&s, &RAGS_RICHES);
}

/// Cut deals 4 damage to a creature; Ribbons (aftermath, X chosen as it's
/// cast from the graveyard) makes each opponent lose X life.
#[test]
fn cut_ribbons_kills_then_drains_x() {
    let s = Scenario::new()
        .hand(P0, &[CUT_RIBBONS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Black, 5)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast_first_half(
        &s,
        P0,
        &CUT_RIBBONS,
        vec![Target::Object(giant)],
    ));
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    let s = resolve_top(&cast_aftermath(&s, P0, &CUT_RIBBONS, vec![], 3));
    assert_eq!(s.player(P1).life, 17);
    exiled(&s, &CUT_RIBBONS);
}

/// Heaven (an instant) deals X damage to each creature with flying; Earth
/// (aftermath) deals X damage to each creature without flying.
#[test]
fn heaven_earth_sweeps_the_air_then_the_ground() {
    let s = Scenario::new()
        .hand(P0, &[HEAVEN_EARTH])
        .battlefield(P1, &[WIND_DRAKE, SERRA_ANGEL, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 3)
        .mana(P0, ManaType::Red, 4)
        .build();
    let card = s.find_in_hand(P0, &HEAVEN_EARTH).unwrap();
    let s = resolve_top(&try_cast_half(&s, P0, card, SplitHalf::Left, vec![], 2).unwrap());
    assert!(s.find_on_battlefield(P1, &WIND_DRAKE).is_none());
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
    let s = resolve_top(&cast_aftermath(&s, P0, &HEAVEN_EARTH, vec![], 2));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
    exiled(&s, &HEAVEN_EARTH);
}

// ----- Exert as it attacks (rule 701.43d) -----

/// Ahn-Crop Champion: exerted, untap all other creatures you control.
#[test]
fn ahn_crop_champion_exerts_to_untap_the_team() {
    let s = at_declare_attackers(
        &Scenario::new()
            .battlefield(P0, &[AHN_CROP_CHAMPION, GRIZZLY_BEARS])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build(),
    );
    let id = s.find_on_battlefield(P0, &AHN_CROP_CHAMPION).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&attack_exerting(&s, P0, &[id, bears], &[id], P1));
    assert!(!s.object(bears).unwrap().tapped);
    assert!(s.object(id).unwrap().tapped);
}

/// Nissa, Steward of Elements: loyalty X; her 0 puts the top card onto the
/// battlefield if it's a creature card with mana value at most her loyalty
/// (Grizzly Bears with 2, not Hill Giant); −6 animates two lands.
#[test]
fn nissa_steward_of_elements_enters_with_x_and_puts_a_creature_into_play() {
    let s = Scenario::new()
        .hand(P0, &[NISSA_STEWARD_OF_ELEMENTS])
        .library(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .mana(P0, ManaType::Green, 3)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &NISSA_STEWARD_OF_ELEMENTS,
        vec![],
        2,
        Payment::from_pool(),
    ));
    let nissa = s
        .find_on_battlefield(P0, &NISSA_STEWARD_OF_ELEMENTS)
        .unwrap();
    assert_eq!(s.object(nissa).unwrap().counter(&CounterKind::Loyalty), 2);
    let i = ability_index(&s, nissa, "0: Look");
    let s = resolve_top(&activate(&s, P0, nissa, i, vec![], Payment::default()).unwrap());
    let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
    let s = choose(&s, P0, vec![bears]);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());

    let s = Scenario::new()
        .battlefield(P0, &[NISSA_STEWARD_OF_ELEMENTS])
        .counters(P0, &NISSA_STEWARD_OF_ELEMENTS, CounterKind::Loyalty, 2)
        .library(P0, &[HILL_GIANT])
        .build();
    let nissa = s
        .find_on_battlefield(P0, &NISSA_STEWARD_OF_ELEMENTS)
        .unwrap();
    let s = resolve_top(&activate(&s, P0, nissa, i, vec![], Payment::default()).unwrap());
    let giant = find_in_library(&s, P0, &HILL_GIANT).unwrap();
    let put = apply(
        &s,
        GameAction::ChooseObjects {
            player: P0,
            objects: vec![giant],
        },
        &ApplyFlags::NONE,
    );
    assert!(
        put.is_err() || put.unwrap().find_on_battlefield(P0, &HILL_GIANT).is_none(),
        "mana value 4 is more than 2"
    );
}

/// Nissa, Steward of Elements −6: untap two lands; they're 5/5 flying,
/// hasty Elemental creatures until end of turn.
#[test]
fn nissa_steward_of_elements_animates_two_lands() {
    let s = Scenario::new()
        .battlefield(P0, &[NISSA_STEWARD_OF_ELEMENTS])
        .counters(P0, &NISSA_STEWARD_OF_ELEMENTS, CounterKind::Loyalty, 6)
        .battlefield(P0, &[FOREST, ISLAND])
        .build();
    let nissa = s
        .find_on_battlefield(P0, &NISSA_STEWARD_OF_ELEMENTS)
        .unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let island = s.find_on_battlefield(P0, &ISLAND).unwrap();
    let i = ability_index(&s, nissa, "−6");
    let targets = vec![Target::Object(forest), Target::Object(island)];
    let s = resolve_top(&activate(&s, P0, nissa, i, targets, Payment::default()).unwrap());
    for land in [forest, island] {
        assert!(s.is_creature(land));
        assert_eq!((s.power(land), s.toughness(land)), (Some(5), Some(5)));
        assert!(s.has_keyword(land, Keyword::Flying) && s.has_keyword(land, Keyword::Haste));
    }
}

/// Resolves everything on the stack, stopping at a pending decision.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn stats(s: &GameState, id: ObjectId) -> (Option<i32>, Option<i32>) {
    (s.power(id), s.toughness(id))
}

fn minus(s: &GameState, id: ObjectId) -> u32 {
    s.object(id)
        .unwrap()
        .counter(&CounterKind::MinusOneMinusOne)
}

fn count_named(s: &GameState, player: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == player && o.card.name == name)
        .count()
}

fn token_named(s: &GameState, player: PlayerId, name: &str) -> ObjectId {
    s.permanents()
        .find(|o| o.controller == player && o.card.name == name && o.card.is_token)
        .map(|o| o.id)
        .unwrap_or_else(|| panic!("no {name} token"))
}

fn embalm(s: &GameState, card: &OracleId) -> GameState {
    let id = s.find_in_graveyard(P0, card).unwrap();
    let i = ability_index(s, id, "Embalm");
    settle(&activate(s, P0, id, i, vec![], Payment::from_pool()).unwrap())
}

fn to_attackers(s: &GameState) -> GameState {
    advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    })
}

fn wither(n: i32) -> CardDefinition {
    CardDefinition::instant(OracleId::new("akh-m-wither"), "Test Wither", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::PutCounters {
            on: Objects::Target(0),
            counter: CounterKind::MinusOneMinusOne,
            count: Amount::Fixed(n),
        },
    )
}

// ----- Aven Wind Guide ---------------------------------------------------------------------

#[test]
fn aven_wind_guide_gives_your_creature_tokens_flying_and_vigilance() {
    let s = Scenario::new()
        .battlefield(P0, &[AVEN_WIND_GUIDE, GRIZZLY_BEARS])
        .hand(P0, &[CARTOUCHE_OF_SOLIDARITY])
        .mana(P0, ManaType::White, 1)
        .build();
    let guide = s.find_on_battlefield(P0, &AVEN_WIND_GUIDE).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(s.has_keyword(guide, Keyword::Flying) && s.has_keyword(guide, Keyword::Vigilance));
    let s = settle(&cast(
        &s,
        P0,
        &CARTOUCHE_OF_SOLIDARITY,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let warrior = token_named(&s, P0, "Warrior Token");
    assert!(s.has_keyword(warrior, Keyword::Flying));
    assert!(s.has_keyword(warrior, Keyword::Vigilance));
    assert!(!s.has_keyword(bears, Keyword::Flying), "not a token");
}

#[test]
fn aven_wind_guide_embalms() {
    let s = Scenario::new()
        .graveyard(P0, &[AVEN_WIND_GUIDE])
        .mana(P0, ManaType::White, 6)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let s = embalm(&s, &AVEN_WIND_GUIDE);
    let token = token_named(&s, P0, "Aven Wind Guide");
    let c = s.characteristics(token).unwrap();
    assert!(c.has_subtype("Zombie") && c.has_subtype("Bird"));
    assert!(s.has_keyword(token, Keyword::Flying), "also its own token");
}

// ----- Bounty of the Luxa ------------------------------------------------------------------

/// Bounty of the Luxa: at your first main phase, if it has no flood counter
/// it gets one and you draw; otherwise remove them and add {C}{G}{U}.
#[test]
fn bounty_of_the_luxa_alternates_between_a_card_and_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[BOUNTY_OF_THE_LUXA])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let bounty = s.find_on_battlefield(P0, &BOUNTY_OF_THE_LUXA).unwrap();
    let flood = CounterKind::Named("flood".into());
    let hand_before = s.player(P0).hand.len();
    let to_trigger = |s: &GameState, turn: u32| {
        advance_until(s, |s| {
            s.turn.number == turn && s.turn.step == Step::PrecombatMain && !s.stack.is_empty()
        })
    };
    let s = to_trigger(&s, 3);
    let s = settle(&s);
    assert_eq!(s.object(bounty).unwrap().counter(&flood), 1);
    // The turn's draw step plus the Bounty's card.
    assert_eq!(s.player(P0).hand.len(), hand_before + 2);
    let s = to_trigger(&s, 5);
    let s = settle(&s);
    assert_eq!(s.object(bounty).unwrap().counter(&flood), 0);
    assert_eq!(s.player(P0).mana_pool.total(), 3);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 1);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Blue), 1);
}

// ----- Decimator Beetle --------------------------------------------------------------------

#[test]
fn decimator_beetle_moves_a_counter_when_it_attacks() {
    let s = Scenario::new()
        .battlefield(P0, &[DECIMATOR_BEETLE, GRIZZLY_BEARS])
        .battlefield(P1, &[SERRA_ANGEL])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::MinusOneMinusOne, 1)
        .build();
    let beetle = s.find_on_battlefield(P0, &DECIMATOR_BEETLE).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = to_attackers(&s);
    let s = attack(&s, P0, &[beetle], P1);
    let s = settle(&choose_targets(
        &s,
        P0,
        vec![Target::Object(bears), Target::Object(angel)],
    ));
    assert_eq!(minus(&s, bears), 0);
    assert_eq!(minus(&s, angel), 1);
}

/// Ruling: a creature with no counters can be the first target, and the
/// opposing creature still gets one.
#[test]
fn decimator_beetle_second_target_is_up_to_one() {
    let s = Scenario::new()
        .battlefield(P0, &[DECIMATOR_BEETLE, GRIZZLY_BEARS])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let beetle = s.find_on_battlefield(P0, &DECIMATOR_BEETLE).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = to_attackers(&s);
    let s = attack(&s, P0, &[beetle], P1);
    let s = settle(&choose_targets(
        &s,
        P0,
        vec![Target::Object(bears), Target::Object(angel)],
    ));
    assert_eq!(minus(&s, angel), 1);
    // Only the first target.
    let s2 = Scenario::new()
        .battlefield(P0, &[DECIMATOR_BEETLE, GRIZZLY_BEARS])
        .battlefield(P1, &[SERRA_ANGEL])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::MinusOneMinusOne, 1)
        .build();
    let beetle = s2.find_on_battlefield(P0, &DECIMATOR_BEETLE).unwrap();
    let bears = s2.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s2 = to_attackers(&s2);
    let s2 = attack(&s2, P0, &[beetle], P1);
    let s2 = settle(&choose_targets(&s2, P0, vec![Target::Object(bears)]));
    assert_eq!(minus(&s2, bears), 0);
}

#[test]
fn decimator_beetle_marks_a_creature_you_control_when_it_enters() {
    let s = Scenario::new()
        .hand(P0, &[DECIMATOR_BEETLE])
        .battlefield(P0, &[SERRA_ANGEL])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 4)
        .build();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DECIMATOR_BEETLE,
        vec![],
        Payment::from_pool(),
    ));
    let s = settle(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    assert_eq!(minus(&s, angel), 1);
}

// ----- Hapatra, Vizier of Poisons ----------------------------------------------------------

#[test]
fn hapatra_makes_deathtouch_snakes_when_you_put_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[HAPATRA_VIZIER_OF_POISONS])
        .battlefield(P1, &[SERRA_ANGEL])
        .card_in_hand(P0, wither(1))
        .card_in_hand(P1, wither(1))
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let id = OracleId::new("akh-m-wither");
    let s = settle(&cast(
        &s,
        P0,
        &id,
        vec![Target::Object(angel)],
        Payment::default(),
    ));
    let snake = token_named(&s, P0, "Snake Token");
    assert!(s.has_keyword(snake, Keyword::Deathtouch));
    assert_eq!(stats(&s, snake), (Some(1), Some(1)));
    // An opponent putting counters doesn't count.
    let s = act(&s, GameAction::pass(P0));
    let s = settle(&cast(
        &s,
        P1,
        &id,
        vec![Target::Object(angel)],
        Payment::default(),
    ));
    assert_eq!(count_named(&s, P0, "Snake Token"), 1);
}

#[test]
fn hapatra_may_put_a_counter_when_it_hits_a_player() {
    let s = Scenario::new()
        .battlefield(P0, &[HAPATRA_VIZIER_OF_POISONS])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let hapatra = s
        .find_on_battlefield(P0, &HAPATRA_VIZIER_OF_POISONS)
        .unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = to_attackers(&s);
    let s = attack(&s, P0, &[hapatra], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
            || matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    // The Angel doesn't block.
    let s = if matches!(s.pending, Some(Decision::DeclareBlockers { .. })) {
        let s = act(&s, GameAction::declare_blockers(P1, vec![]).build());
        advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::TriggerTargets { .. }))
        })
    } else {
        s
    };
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    let s = option(&s, P0, 1);
    assert_eq!(minus(&s, angel), 1);
}

// ----- Honored Crop-Captain ----------------------------------------------------------------

#[test]
fn honored_crop_captain_pumps_the_other_attackers() {
    let s = Scenario::new()
        .battlefield(P0, &[HONORED_CROP_CAPTAIN, GRIZZLY_BEARS, SAVANNAH_LIONS])
        .build();
    let captain = s.find_on_battlefield(P0, &HONORED_CROP_CAPTAIN).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = to_attackers(&s);
    let s = settle(&attack(&s, P0, &[captain, bears], P1));
    assert_eq!(stats(&s, bears), (Some(3), Some(2)));
    assert_eq!(stats(&s, captain), (Some(3), Some(2)));
    assert_eq!(stats(&s, lions), (Some(2), Some(1)), "not attacking");
}

// ----- Khenra Charioteer -------------------------------------------------------------------

#[test]
fn khenra_charioteer_gives_other_creatures_trample() {
    let s = Scenario::new()
        .battlefield(P0, &[KHENRA_CHARIOTEER, GRIZZLY_BEARS])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .build();
    let charioteer = s.find_on_battlefield(P0, &KHENRA_CHARIOTEER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    assert!(s.has_keyword(charioteer, Keyword::Trample));
    assert!(s.has_keyword(bears, Keyword::Trample));
    assert!(!s.has_keyword(lions, Keyword::Trample));
}

// ----- Merciless Javelineer ----------------------------------------------------------------

#[test]
fn merciless_javelineer_discards_to_shrink_and_stop_a_blocker() {
    let s = Scenario::new()
        .battlefield(P0, &[MERCILESS_JAVELINEER, SAVANNAH_LIONS])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let javelineer = s.find_on_battlefield(P0, &MERCILESS_JAVELINEER).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let i = ability_index(&s, javelineer, "Discard a card");
    let s = settle(
        &activate(
            &s,
            P0,
            javelineer,
            i,
            vec![Target::Object(angel)],
            Payment {
                additional: vec![AdditionalCost::Discard(forest)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert_eq!(minus(&s, angel), 1);
    let s = to_attackers(&s);
    let s = attack(&s, P0, &[lions], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: angel,
                    attacker: lions
                }]
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

// ----- Neheb, the Worthy -------------------------------------------------------------------

#[test]
fn neheb_the_worthy_buffs_minotaurs_with_few_cards_in_hand() {
    let build = |hand: &[OracleId]| {
        Scenario::new()
            .battlefield(P0, &[NEHEB_THE_WORTHY, BLOODRAGE_BRAWLER, GRIZZLY_BEARS])
            .hand(P0, hand)
            .build()
    };
    let s = build(&[FOREST, MOUNTAIN]);
    let neheb = s.find_on_battlefield(P0, &NEHEB_THE_WORTHY).unwrap();
    let brawler = s.find_on_battlefield(P0, &BLOODRAGE_BRAWLER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(s.has_keyword(neheb, Keyword::FirstStrike));
    assert!(
        s.has_keyword(brawler, Keyword::FirstStrike),
        "other Minotaurs"
    );
    assert!(!s.has_keyword(bears, Keyword::FirstStrike));
    assert_eq!(stats(&s, neheb), (Some(2), Some(2)));
    assert_eq!(stats(&s, brawler), (Some(4), Some(3)));
    let s = build(&[FOREST]);
    let neheb = s.find_on_battlefield(P0, &NEHEB_THE_WORTHY).unwrap();
    let brawler = s.find_on_battlefield(P0, &BLOODRAGE_BRAWLER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(stats(&s, neheb), (Some(4), Some(2)), "Neheb counts too");
    assert_eq!(stats(&s, brawler), (Some(6), Some(3)));
    assert_eq!(stats(&s, bears), (Some(2), Some(2)));
}

#[test]
fn neheb_the_worthy_makes_each_player_discard_on_combat_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[NEHEB_THE_WORTHY])
        .hand(P0, &[FOREST, MOUNTAIN])
        .hand(P1, &[PLAINS])
        .build();
    let neheb = s.find_on_battlefield(P0, &NEHEB_THE_WORTHY).unwrap();
    let s = to_attackers(&s);
    let s = attack(&s, P0, &[neheb], P1);
    let mut s = advance_until(&s, |s| {
        !s.stack.is_empty() || matches!(s.pending, Some(Decision::EffectChoice { .. }))
    });
    for _ in 0..4 {
        match s.pending.clone() {
            Some(Decision::EffectChoice { player, .. }) => {
                let hand = s.player(player).hand.clone();
                s = choose(&s, player, vec![hand[0]]);
            }
            _ => {
                if s.stack.is_empty() {
                    break;
                }
                s = resolve_top(&s);
            }
        }
    }
    assert_eq!(s.player(P0).hand.len(), 1);
    assert!(s.player(P1).hand.is_empty());
}

// ----- Samut, Voice of Dissent -------------------------------------------------------------

#[test]
fn samut_voice_of_dissent_has_flash_double_strike_and_gives_haste() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P0, &[SAMUT_VOICE_OF_DISSENT])
        .battlefield_tapped(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 3)
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = act(&s, GameAction::pass(P1));
    let s = settle(&cast(
        &s,
        P0,
        &SAMUT_VOICE_OF_DISSENT,
        vec![],
        Payment::from_pool(),
    ));
    let samut = s.find_on_battlefield(P0, &SAMUT_VOICE_OF_DISSENT).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(s.has_keyword(samut, Keyword::DoubleStrike));
    assert!(s.has_keyword(samut, Keyword::Vigilance));
    assert!(s.has_keyword(samut, Keyword::Haste));
    assert!(s.has_keyword(bears, Keyword::Haste), "other creatures");
}

#[test]
fn samut_voice_of_dissent_untaps_another_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[SAMUT_VOICE_OF_DISSENT])
        .battlefield_tapped(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 1)
        .build();
    let samut = s.find_on_battlefield(P0, &SAMUT_VOICE_OF_DISSENT).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, samut, "Untap another");
    assert!(
        activate(
            &s,
            P0,
            samut,
            i,
            vec![Target::Object(samut)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = settle(
        &activate(
            &s,
            P0,
            samut,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(!s.object(bears).unwrap().tapped);
}

// ----- Shadowstorm Vizier ------------------------------------------------------------------

#[test]
fn shadowstorm_vizier_grows_when_you_cycle() {
    let s = Scenario::new()
        .battlefield(P0, &[SHADOWSTORM_VIZIER])
        .hand(P0, &[WINGED_SHEPHERD])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::White, 1)
        .build();
    let vizier = s.find_on_battlefield(P0, &SHADOWSTORM_VIZIER).unwrap();
    assert!(s.has_keyword(vizier, Keyword::Flying));
    let card = s.find_in_hand(P0, &WINGED_SHEPHERD).unwrap();
    let i = ability_index(&s, card, "Cycling");
    let s = settle(&activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(stats(&s, vizier), (Some(2), Some(4)));
}

// ----- Temmet, Vizier of Naktamun ----------------------------------------------------------

#[test]
fn temmet_pumps_a_token_and_makes_it_unblockable_at_combat() {
    let s = Scenario::new()
        .battlefield(P0, &[TEMMET_VIZIER_OF_NAKTAMUN, BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[CARTOUCHE_OF_SOLIDARITY])
        .mana(P0, ManaType::White, 1)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &CARTOUCHE_OF_SOLIDARITY,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    let warrior = token_named(&s, P0, "Warrior Token");
    // This turn's combat trigger, then your next turn's: the token can
    // attack then.
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let s = settle(&choose_targets(&s, P0, vec![Target::Object(warrior)]));
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    // Only a token.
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
        "a creature token"
    );
    let s = settle(&choose_targets(&s, P0, vec![Target::Object(warrior)]));
    assert_eq!(stats(&s, warrior), (Some(2), Some(2)));
    let s = to_attackers(&s);
    let s = attack(&s, P0, &[warrior], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: bears,
                    attacker: warrior
                }]
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

#[test]
fn temmet_embalms() {
    let s = Scenario::new()
        .graveyard(P0, &[TEMMET_VIZIER_OF_NAKTAMUN])
        .mana(P0, ManaType::White, 4)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let s = embalm(&s, &TEMMET_VIZIER_OF_NAKTAMUN);
    let token = token_named(&s, P0, "Temmet, Vizier of Naktamun");
    assert!(s.characteristics(token).unwrap().has_subtype("Zombie"));
}

// ----- Wayward Servant ---------------------------------------------------------------------

#[test]
fn wayward_servant_drains_for_each_other_zombie() {
    let s = Scenario::new()
        .battlefield(P0, &[WAYWARD_SERVANT])
        .hand(P0, &[DUTIFUL_SERVANTS, GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 4)
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = settle(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert_eq!(s.player(P1).life, 20, "not a Zombie");
    let s = settle(&cast(
        &s,
        P0,
        &DUTIFUL_SERVANTS,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P0).life, 21);
    // Entering itself doesn't trigger.
    let s = Scenario::new()
        .hand(P0, &[WAYWARD_SERVANT])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Black, 1)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &WAYWARD_SERVANT,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 20);
}

// ----- Weaver of Currents ------------------------------------------------------------------

#[test]
fn weaver_of_currents_adds_two_colorless() {
    let s = Scenario::new()
        .battlefield(P0, &[WEAVER_OF_CURRENTS])
        .build();
    let weaver = s.find_on_battlefield(P0, &WEAVER_OF_CURRENTS).unwrap();
    let s = activate(&s, P0, weaver, 0, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Colorless), 2);
}
