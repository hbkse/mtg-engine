//! Behaviour tests for the white Outlaws of Thunder Junction Commander (OTC)
//! cards, each checked against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn white(n: u32) -> Scenario {
    Scenario::new().mana(P0, ManaType::White, n)
}

fn count_named(s: &GameState, player: PlayerId, name: &str) -> usize {
    s.battlefield
        .iter()
        .filter(|id| {
            s.object(**id).unwrap().controller == player
                && s.characteristics(**id).unwrap().name == name
        })
        .count()
}

/// Angelic Sell-Sword: "Whenever this creature or another nontoken creature
/// you control enters, create a 1/1 red Mercenary creature token ..."
#[test]
fn angelic_sell_sword_makes_mercenaries() {
    let s = white(8)
        .hand(P0, &[ANGELIC_SELL_SWORD, SILVERCOAT_LION, SOL_RING])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ANGELIC_SELL_SWORD,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_stack(&s);
    // Itself; its Mercenary, a token, makes no more.
    assert_eq!(count_named(&s, P0, "Mercenary Token"), 1);
    let s = resolve_stack(&cast(&s, P0, &SOL_RING, vec![], Payment::from_pool()));
    assert_eq!(count_named(&s, P0, "Mercenary Token"), 1, "not a creature");
    let s = resolve_stack(&cast(
        &s,
        P0,
        &SILVERCOAT_LION,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(count_named(&s, P0, "Mercenary Token"), 2);
}

/// Angelic Sell-Sword doesn't trigger for an opponent's creature.
#[test]
fn angelic_sell_sword_ignores_their_creatures() {
    let s = Scenario::new()
        .turn(2)
        .active_player(P1)
        .battlefield(P0, &[ANGELIC_SELL_SWORD])
        .hand(P1, &[MEMNITE])
        .build();
    let s = play(&s, P1, &MEMNITE, vec![]);
    assert!(s.stack.is_empty());
}

/// Angelic Sell-Sword: "Whenever this creature attacks, if its power is 6 or
/// greater, draw a card."
#[test]
fn angelic_sell_sword_draws_at_six_power() {
    for (counters, draws) in [(1, 0), (2, 1)] {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[ANGELIC_SELL_SWORD])
            .counters(
                P0,
                &ANGELIC_SELL_SWORD,
                CounterKind::PlusOnePlusOne,
                counters,
            )
            .unknown_library(P0, 3)
            .build();
        let angel = bf(&s, P0, &ANGELIC_SELL_SWORD);
        let s = attack(&s, P0, &[angel], P1);
        assert_eq!(s.stack.len(), draws);
        assert!(!s.object(angel).unwrap().tapped, "vigilance");
        let s = resolve_stack(&s);
        assert_eq!(s.player(P0).hand.len(), draws);
    }
}

/// Angelic Sell-Sword's power is checked again as the ability resolves
/// (603.4).
#[test]
fn angelic_sell_sword_shrunk_in_response() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ANGELIC_SELL_SWORD])
        .counters(P0, &ANGELIC_SELL_SWORD, CounterKind::PlusOnePlusOne, 2)
        .battlefield(P1, &[SWAMP])
        .hand(P1, &[DISFIGURE])
        .unknown_library(P0, 3)
        .build();
    let angel = bf(&s, P0, &ANGELIC_SELL_SWORD);
    let s = attack(&s, P0, &[angel], P1);
    let s = act(&s, GameAction::pass(P0));
    let swamp = bf(&s, P1, &SWAMP);
    let s = cast(
        &s,
        P1,
        &DISFIGURE,
        vec![Target::Object(angel)],
        Payment::tap(&[swamp]),
    );
    let s = resolve_stack(&s);
    assert_eq!(pt(&s, angel), (4, 4));
    assert!(s.player(P0).hand.is_empty());
}

/// Sand Scout: "When this creature enters, if an opponent controls more lands
/// than you, search your library for a Desert card, put it onto the
/// battlefield tapped, then shuffle."
#[test]
fn sand_scout_finds_a_desert_when_behind() {
    let position = |theirs: &[OracleId]| {
        white(2)
            .hand(P0, &[SAND_SCOUT])
            .battlefield(P0, &[PLAINS])
            .battlefield(P1, theirs)
            .library(P0, &[FOREST, DESERT, PLAINS])
            .build()
    };
    let even = play(&position(&[PLAINS]), P0, &SAND_SCOUT, vec![]);
    assert!(even.stack.is_empty(), "as many lands");
    let s = play(&position(&[PLAINS, PLAINS]), P0, &SAND_SCOUT, vec![]);
    let s = resolve_top(&s);
    let desert = find_in_library(&s, P0, &DESERT).unwrap();
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![forest],
            },
            &ApplyFlags::NONE,
        )
        .is_err()
    );
    let s = choose(&s, P0, vec![desert]);
    let desert = bf(&s, P0, &DESERT);
    assert!(s.object(desert).unwrap().tapped);
    assert_eq!(s.player(P0).library.len(), 2);
}

/// Sand Scout: "Whenever one or more land cards are put into your graveyard
/// from anywhere, create a 1/1 red, green, and white Sand Warrior creature
/// token. This ability triggers only once each turn."
#[test]
fn sand_scout_makes_one_sand_warrior_each_turn() {
    let s = red_and_white()
        .battlefield(P0, &[SAND_SCOUT, PLAINS, PLAINS, EVOLVING_WILDS])
        .battlefield(P1, &[PLAINS])
        .hand(P0, &[ARMAGEDDON, FAITHLESS_LOOTING, FOREST, FOREST])
        .unknown_library(P0, 4)
        .build();
    // From the hand.
    let s = play(&s, P0, &FAITHLESS_LOOTING, vec![]);
    let forests: Vec<ObjectId> = s
        .player(P0)
        .hand
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().card.oracle_id == Some(FOREST))
        .collect();
    let s = choose(&s, P0, forests);
    assert_eq!(s.stack.len(), 1, "once for both cards");
    let s = resolve_top(&s);
    let warrior = s
        .find_on_battlefield_named(P0, "Sand Warrior Token")
        .unwrap();
    assert_eq!(pt(&s, warrior), (1, 1));
    let colors = &s.characteristics(warrior).unwrap().colors;
    assert_eq!(colors.len(), 3);
    // Again this turn, from the battlefield: nothing.
    let s = play(&s, P0, &ARMAGEDDON, vec![]);
    assert!(s.stack.is_empty());
    assert_eq!(count_named(&s, P0, "Sand Warrior Token"), 1);
}

fn red_and_white() -> Scenario {
    Scenario::new()
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::White, 4)
}

/// Sand Scout doesn't see an opponent's lands or your other cards.
#[test]
fn sand_scout_only_sees_your_land_cards() {
    let s = Scenario::new()
        .battlefield(P0, &[SAND_SCOUT, STRIP_MINE, SOL_RING])
        .battlefield(P1, &[PLAINS])
        .mana(P0, ManaType::Red, 1)
        .hand(P0, &[LIGHTNING_BOLT])
        .build();
    let after_bolt = play(&s, P0, &LIGHTNING_BOLT, vec![Target::Player(P1)]);
    assert!(after_bolt.stack.is_empty());
    // Strip Mine itself is a land card put into your graveyard.
    let mine = bf(&s, P0, &STRIP_MINE);
    let i = ability_index(&s, mine, "Destroy target land");
    let plains = bf(&s, P1, &PLAINS);
    let s = activate(
        &s,
        P0,
        mine,
        i,
        vec![Target::Object(plains)],
        Payment::from_pool(),
    )
    .unwrap();
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    assert_eq!(count_named(&s, P0, "Sand Warrior Token"), 1);
    let s = resolve_top(&s);
    assert!(s.stack.is_empty(), "their Plains");
}

/// We Ride at Dawn: "Legendary creature spells you cast have convoke."
#[test]
fn we_ride_at_dawn_convokes_legendary_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[WE_RIDE_AT_DAWN, SILVERCOAT_LION, MEMNITE])
        .hand(P0, &[ISAMARU_HOUND_OF_KONDA, TUNDRA_WOLVES])
        .build();
    let convoking = |what: ObjectId| Payment {
        additional: vec![AdditionalCost::Convoke(vec![what])],
        ..Payment::from_pool()
    };
    let lion = bf(&s, P0, &SILVERCOAT_LION);
    let memnite = bf(&s, P0, &MEMNITE);
    assert!(
        try_cast(&s, P0, &TUNDRA_WOLVES, vec![], convoking(lion)).is_err(),
        "not legendary"
    );
    assert!(
        try_cast(&s, P0, &ISAMARU_HOUND_OF_KONDA, vec![], convoking(memnite)).is_err(),
        "a colorless creature doesn't pay {{W}}"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &ISAMARU_HOUND_OF_KONDA,
        vec![],
        convoking(lion),
    ));
    assert!(s.object(lion).unwrap().tapped);
    bf(&s, P0, &ISAMARU_HOUND_OF_KONDA);
}

/// We Ride at Dawn: "Whenever your commander attacks": outside a Commander
/// game nobody has one (903.3).
#[test]
fn we_ride_at_dawn_without_a_commander() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[WE_RIDE_AT_DAWN, ISAMARU_HOUND_OF_KONDA])
        .build();
    let isamaru = bf(&s, P0, &ISAMARU_HOUND_OF_KONDA);
    assert!(attack(&s, P0, &[isamaru], P1).stack.is_empty());
}

/// Angelic Sell-Sword killed in response: its power as it last existed on
/// the battlefield (608.2h) is still 6, so the card is drawn.
#[test]
fn angelic_sell_sword_gone_in_response() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ANGELIC_SELL_SWORD])
        .counters(P0, &ANGELIC_SELL_SWORD, CounterKind::PlusOnePlusOne, 2)
        .battlefield(P1, &[PLAINS])
        .hand(P1, &[SWORDS_TO_PLOWSHARES])
        .unknown_library(P0, 3)
        .build();
    let angel = bf(&s, P0, &ANGELIC_SELL_SWORD);
    let s = act(&attack(&s, P0, &[angel], P1), GameAction::pass(P0));
    let plains = bf(&s, P1, &PLAINS);
    let s = cast(
        &s,
        P1,
        &SWORDS_TO_PLOWSHARES,
        vec![Target::Object(angel)],
        Payment::tap(&[plains]),
    );
    let s = resolve_stack(&s);
    assert!(s.find_on_battlefield(P0, &ANGELIC_SELL_SWORD).is_none());
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Angel of Indemnity: "return target permanent card with mana value 4 or
/// less from your graveyard to the battlefield".
#[test]
fn angel_of_indemnity_returns_a_permanent_card() {
    let s = white(6)
        .hand(P0, &[ANGEL_OF_INDEMNITY])
        .graveyard(P0, &[HILL_GIANT, SERRA_ANGEL, SHOCK, FOREST])
        .graveyard(P1, &[GRIZZLY_BEARS])
        .build();
    let s = play(&s, P0, &ANGEL_OF_INDEMNITY, vec![]);
    let angel = bf(&s, P0, &ANGEL_OF_INDEMNITY);
    for keyword in [Keyword::Flying, Keyword::Lifelink] {
        assert!(s.has_keyword(angel, keyword));
    }
    let aim = |id: ObjectId| {
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(id)],
            },
            &ApplyFlags::NONE,
        )
    };
    let mine = |c: &OracleId| s.find_in_graveyard(P0, c).unwrap();
    assert!(aim(mine(&SERRA_ANGEL)).is_err(), "mana value 5");
    assert!(aim(mine(&SHOCK)).is_err(), "not a permanent card");
    assert!(aim(s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap()).is_err());
    for card in [HILL_GIANT, FOREST] {
        let after = resolve_top(&aim(mine(&card)).unwrap());
        assert!(!after.object(bf(&after, P0, &card)).unwrap().tapped);
    }
}

/// Its encore: the token's own enters ability returns a card too, it must
/// attack, and it's sacrificed at the next end step.
#[test]
fn angel_of_indemnity_encore() {
    let with = |mana: u32| {
        let s = white(mana)
            .graveyard(P0, &[ANGEL_OF_INDEMNITY, GRIZZLY_BEARS])
            .build();
        let card = s.find_in_graveyard(P0, &ANGEL_OF_INDEMNITY).unwrap();
        let i = ability_index(&s, card, "Encore");
        activate(&s, P0, card, i, vec![], Payment::from_pool())
    };
    assert!(with(7).is_err());
    let s = with(8).unwrap();
    exiled(&s, &ANGEL_OF_INDEMNITY);
    let s = resolve_top(&s);
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    bf(&s, P0, &GRIZZLY_BEARS);
    let token = s
        .find_on_battlefield_named(P0, "Angel of Indemnity")
        .unwrap();
    assert!(s.object(token).unwrap().card.is_token);
    let s = to_declare_attackers(&s);
    assert!(try_declare_attack(&s, P0, &[], P1).is_err());
    let s = attack(&s, P0, &[token], P1);
    let s = advance_until(&s, |s| s.turn.step == Step::End && s.priority.is_some());
    assert_eq!((s.player(P0).life, s.player(P1).life), (25, 15));
    let s = resolve_top(&s);
    assert!(
        s.find_on_battlefield_named(P0, "Angel of Indemnity")
            .is_none()
    );
}

/// Sand Scout: "from anywhere" looks at the card in the graveyard (603.6c,
/// 603.10): a creature that was only a land on the battlefield (Imprisoned
/// in the Moon) isn't a land card.
#[test]
fn sand_scout_ignores_a_creature_card_that_was_a_land() {
    let s = Scenario::new()
        .battlefield(P0, &[SAND_SCOUT, GRIZZLY_BEARS])
        .attached(P1, &IMPRISONED_IN_THE_MOON, P0, &GRIZZLY_BEARS)
        .hand(P0, &[STONE_RAIN])
        .mana(P0, ManaType::Red, 3)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = play(&s, P0, &STONE_RAIN, vec![Target::Object(bears)]);
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.stack.is_empty());
}
