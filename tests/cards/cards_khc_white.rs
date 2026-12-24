//! Behaviour tests for the white Kaldheim Commander (KHC) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text and rulings.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Player `p` casts `card` from hand and the stack resolves.
fn play_out(s: &GameState, p: PlayerId, card: &OracleId, targets: Vec<Target>) -> GameState {
    resolve_stack(&cast(s, p, card, targets, Payment::from_pool()))
}

/// P0 foretells `card` from hand, paying {2} from the pool.
fn foretell(s: &GameState, card: &OracleId) -> GameState {
    act(
        s,
        GameAction::Foretell {
            player: P0,
            card: s.find_in_hand(P0, card).unwrap(),
            payment: Payment::from_pool(),
        },
    )
}

/// Cosmic Intervention: "If a permanent you control would be put into a
/// graveyard from the battlefield this turn, exile it instead. Return it to
/// the battlefield under its owner's control at the beginning of the next
/// end step."
#[test]
fn cosmic_intervention_brings_your_permanents_back() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[COSMIC_INTERVENTION, RAISE_THE_ALARM, WRATH_OF_GOD])
        .battlefield(P0, &[GRIZZLY_BEARS, SERRA_ANGEL, BLOOD_ARTIST])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let s = play_out(&s, P0, &COSMIC_INTERVENTION, vec![]);
    // Also permanents that weren't there yet.
    let s = play_out(&s, P0, &RAISE_THE_ALARM, vec![]);
    let s = resolve_top(&cast(&s, P0, &WRATH_OF_GOD, vec![], Payment::from_pool()));
    for card in [&GRIZZLY_BEARS, &SERRA_ANGEL, &BLOOD_ARTIST] {
        exiled(&s, card);
    }
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    let s = if s.pending.is_some() {
        choose_targets(&s, P0, vec![Target::Player(P1)])
    } else {
        s
    };
    assert_eq!(s.stack.len(), 1, "only the Giant died, for Blood Artist");
    let s = advance_until(&resolve_stack(&s), |s| !s.stack.is_empty());
    assert_eq!(s.turn.step, Step::End);
    assert_eq!(s.stack.len(), 5, "one for each permanent exiled");
    let s = resolve_stack(&s);
    for card in [&GRIZZLY_BEARS, &SERRA_ANGEL, &BLOOD_ARTIST] {
        assert!(s.find_on_battlefield(P0, card).is_some());
    }
    assert_eq!(s.permanents().count(), 3, "tokens don't return");
}

/// Cosmic Intervention: a permanent you control but don't own returns under
/// its owner's control; the effect ends with the turn; and it can be
/// foretold.
#[test]
fn cosmic_intervention_returns_to_owners_and_lasts_a_turn() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[COSMIC_INTERVENTION, ACT_OF_TREASON, MURDER])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, SWAMP, SWAMP, SWAMP])
        .hand(P1, &[MURDER])
        .unknown_library(P1, 3)
        .build();
    let giant = Target::Object(bf(&s, P1, &HILL_GIANT));
    let s = play_out(&s, P0, &COSMIC_INTERVENTION, vec![]);
    let s = play_out(&s, P0, &ACT_OF_TREASON, vec![giant]);
    let s = play_out(&s, P0, &MURDER, vec![giant]);
    let s = resolve_stack(&advance_until(&s, |s| !s.stack.is_empty()));
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
    let mut g = Game { s };
    g.advance_to(2, Step::PrecombatMain);
    let s = g.s;
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let swamps = s.find_all_on_battlefield(P1, &SWAMP);
    let s = resolve_top(&cast(
        &s,
        P1,
        &MURDER,
        vec![Target::Object(bears)],
        Payment::tap(&swamps),
    ));
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());

    let s = Scenario::new()
        .hand(P0, &[COSMIC_INTERVENTION])
        .battlefield(P0, &[PLAINS, PLAINS])
        .mana(P0, ManaType::Colorless, 2)
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let lands = s.find_all_on_battlefield(P0, &PLAINS);
    let mut g = Game {
        s: foretell(&s, &COSMIC_INTERVENTION),
    };
    g.advance_to(2, Step::Upkeep);
    let s = act(&g.s, GameAction::pass(P1));
    let paid = Payment {
        alternative: Some(AlternativeCost::Foretell),
        ..Payment::tap(&lands)
    };
    let card = exiled(&s, &COSMIC_INTERVENTION);
    cast_from(&s, P0, card, vec![], paid).expect("an instant, on the next player's turn");
}

/// Cosmic Intervention: you choose what a returning Aura enchants, just
/// before it enters (its ruling; rule 303.4f).
#[test]
fn cosmic_intervention_returns_an_aura_where_you_choose() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[COSMIC_INTERVENTION, HOLY_STRENGTH, MURDER])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, SERRA_ANGEL])
        .unknown_library(P1, 3)
        .build();
    let giant = Target::Object(bf(&s, P1, &HILL_GIANT));
    let s = play_out(&s, P0, &HOLY_STRENGTH, vec![giant]);
    let s = play_out(&s, P0, &COSMIC_INTERVENTION, vec![]);
    let s = play_out(&s, P0, &MURDER, vec![giant]);
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    exiled(&s, &HOLY_STRENGTH);
    let s = resolve_top(&advance_until(&s, |s| !s.stack.is_empty()));
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = choose(&s, P0, vec![angel]);
    let aura = bf(&s, P0, &HOLY_STRENGTH);
    assert_eq!(s.object(aura).unwrap().attached_to, Some(angel));
}

fn plus(s: &GameState) -> u32 {
    let hero = bf(s, P0, &HERO_OF_BRETAGARD);
    s.object(hero)
        .unwrap()
        .counter(&CounterKind::PlusOnePlusOne)
}

/// Hero of Bretagard: "Whenever one or more cards are put into exile from
/// your hand or a spell or ability you control exiles one or more permanents
/// from the battlefield, put that many +1/+1 counters on this creature."
#[test]
fn hero_of_bretagard_grows_as_things_are_exiled() {
    let purge = CardDefinition::sorcery(OracleId::new("test-purge"), "Purge", "{0}").spell(
        vec![],
        Effect::exile(Objects::Matching(
            ObjectFilter::in_zone(FilterZone::Any).any_of(vec![
                ObjectFilter::permanent().with_type(CardType::Artifact),
                ObjectFilter::card_in_hand().you_own(),
            ]),
        )),
    );
    let position = |caster: PlayerId| {
        plenty(Scenario::new().active_player(caster), caster)
            .hand(P0, &[COSMIC_INTERVENTION])
            .hand(caster, &[SWORDS_TO_PLOWSHARES])
            .card_in_hand(caster, purge.clone())
            .battlefield(P0, &[HERO_OF_BRETAGARD])
            .battlefield(P1, &[HILL_GIANT, MEMNITE, ORNITHOPTER])
            .build()
    };
    let s = position(P0);
    // Foretelling a card exiles it from your hand.
    assert_eq!(plus(&resolve_stack(&foretell(&s, &COSMIC_INTERVENTION))), 1);
    let giant = Target::Object(bf(&s, P1, &HILL_GIANT));
    assert_eq!(
        plus(&play_out(&s, P0, &SWORDS_TO_PLOWSHARES, vec![giant])),
        1
    );
    // Cards from your hand and permanents exiled at once: one ability.
    let purged = |s: &GameState, player: PlayerId| {
        let card = s.find_in_hand_named(player, "Purge").unwrap();
        resolve_top(&cast_from(s, player, card, vec![], Payment::from_pool()).unwrap())
    };
    let both = purged(&s, P0);
    assert_eq!(both.stack.len(), 1);
    assert_eq!(plus(&resolve_stack(&both)), 4, "two cards, two artifacts");
    // An opponent's: only the cards from your hand count.
    let s = position(P1);
    let giant = Target::Object(bf(&s, P1, &HILL_GIANT));
    let swords = play_out(&s, P1, &SWORDS_TO_PLOWSHARES, vec![giant]);
    assert_eq!(plus(&swords), 0);
}

/// Hero of Bretagard: "As long as this creature has five or more counters on
/// it, it has flying and is an Angel [...]. As long as this creature has ten
/// or more counters on it, it has indestructible and is a God [...]."
#[test]
fn hero_of_bretagard_becomes_an_angel_then_a_god() {
    for (lore, angel, god) in [(1, false, false), (2, true, false), (7, true, true)] {
        let s = Scenario::new()
            .battlefield(P0, &[HERO_OF_BRETAGARD])
            .counters(P0, &HERO_OF_BRETAGARD, CounterKind::PlusOnePlusOne, 3)
            .counters(P0, &HERO_OF_BRETAGARD, CounterKind::lore(), lore)
            .build();
        let hero = bf(&s, P0, &HERO_OF_BRETAGARD);
        let chars = s.characteristics(hero).unwrap();
        assert_eq!(pt(&s, hero), (4, 4));
        assert!(chars.has_subtype("Human") && chars.has_subtype("Warrior"));
        assert_eq!(chars.has_subtype("Angel"), angel);
        assert_eq!(s.has_keyword(hero, Keyword::Flying), angel);
        assert_eq!(chars.has_subtype("God"), god);
        assert_eq!(s.has_keyword(hero, Keyword::Indestructible), god);
    }
}

/// Stoic Farmer: "Search your library for a basic Plains card and reveal it.
/// If an opponent controls more lands than you, put it onto the battlefield
/// tapped. Otherwise, put it into your hand. Then shuffle."
#[test]
fn stoic_farmer_catches_up_on_lands() {
    let farm = |theirs: usize| {
        let s = plenty(Scenario::new(), P0)
            .hand(P0, &[STOIC_FARMER])
            .battlefield(P0, &[FOREST, FOREST])
            .battlefield(P1, &vec![ISLAND; theirs])
            .library(P0, &[FOREST, PLAINS, PLAINS])
            .build();
        let s = play_out(&s, P0, &STOIC_FARMER, vec![]);
        let forest = find_in_library(&s, P0, &FOREST).unwrap();
        let refused = apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![forest],
            },
            &ApplyFlags::NONE,
        );
        assert!(refused.is_err());
        let plains = find_in_library(&s, P0, &PLAINS).unwrap();
        choose(&s, P0, vec![plains])
    };
    let behind = farm(3);
    assert!(behind.object(bf(&behind, P0, &PLAINS)).unwrap().tapped);
    let even = farm(2);
    assert!(even.find_in_hand(P0, &PLAINS).is_some());
    assert!(even.find_on_battlefield(P0, &PLAINS).is_none());
}
