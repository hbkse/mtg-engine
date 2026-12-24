//! Behaviour tests for the blue Tarkir: Dragonstorm (TDM) cards: each test
//! casts, activates, triggers or attacks with the card and checks the
//! result against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Agent of Kotis: "Renew — {3}{U}, Exile this card from your graveyard:
/// Put two +1/+1 counters on target creature. Activate only as a sorcery."
#[test]
fn agent_of_kotis_renews_from_the_graveyard_at_sorcery_speed() {
    let s = Scenario::new()
        .graveyard(P0, &[AGENT_OF_KOTIS])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let agent = s.find_in_graveyard(P0, &AGENT_OF_KOTIS).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let index = ability_index(&s, agent, "Renew");
    let after = activate(
        &s,
        P0,
        agent,
        index,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    )
    .unwrap();
    assert!(
        after.find_in_graveyard(P0, &AGENT_OF_KOTIS).is_none(),
        "exiled as a cost"
    );
    let after = resolve_top(&after);
    assert_eq!(
        after
            .object(bear)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        2
    );

    // Sorcery speed: not while a spell is on the stack... and not in combat.
    let combat = Scenario::new()
        .graveyard(P0, &[AGENT_OF_KOTIS])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Blue, 4)
        .step(Step::BeginningOfCombat)
        .build();
    let agent = combat.find_in_graveyard(P0, &AGENT_OF_KOTIS).unwrap();
    let bear = combat.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let index = ability_index(&combat, agent, "Renew");
    assert!(
        activate(
            &combat,
            P0,
            agent,
            index,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Temur Devotee: "{1}: Add {G}, {U}, or {R}. Activate only once each
/// turn."
#[test]
fn temur_devotee_adds_one_of_its_colors_once_each_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[TEMUR_DEVOTEE])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let devotee = s.find_on_battlefield(P0, &TEMUR_DEVOTEE).unwrap();
    // Its abilities: Defender, then the mana ability.
    let index = s
        .abilities_of(devotee)
        .iter()
        .position(|a| matches!(a, Ability::Activated(a) if a.mana_ability))
        .unwrap();
    let after = activate_for_mana(
        &s,
        P0,
        devotee,
        index,
        Payment::from_pool(),
        ManaType::Green,
    )
    .unwrap();
    assert_eq!(
        after.player(P0).mana_pool.total(),
        2,
        "{{1}} spent, one added"
    );
    assert_eq!(after.player(P0).mana_pool.get(ManaType::Green), 1);
    assert!(
        activate_for_mana(
            &after,
            P0,
            devotee,
            index,
            Payment::from_pool(),
            ManaType::Blue
        )
        .is_err(),
        "only once each turn"
    );
    // Only G, U or R.
    assert!(
        activate_for_mana(
            &s,
            P0,
            devotee,
            index,
            Payment::from_pool(),
            ManaType::White
        )
        .is_err(),
        "white isn't one of its colors"
    );
    assert!(s.has_keyword(devotee, Keyword::Defender));
}

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

fn plus_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn stun_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id)
        .unwrap()
        .counter(&CounterKind::Named("stun".into()))
}

/// A creature with the given stats, for positions that need a size no
/// printed card gives.
fn test_creature(name: &str, power: i32, toughness: i32) -> CardDefinition {
    CardDefinition::creature(
        OracleId::new(format!("test-tdm-{name}")),
        name,
        "{0}",
        &["Test"],
        power,
        toughness,
    )
}

/// A test Dragon that costs {R}.
fn test_dragon() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-tdm-dragon"),
        "Test Dragon",
        "{R}",
        &["Dragon"],
        1,
        1,
    )
}

/// P0's upkeep (turn 2), with the trigger(s) on the stack: the scenario
/// starts in the previous end step (P1's turn).
fn my_upkeep(scenario: Scenario) -> Game {
    let mut g = Game::from(scenario.active_player(P1).step(Step::End));
    g.advance_to(2, Step::Upkeep);
    g
}

/// Aegis Sculptor: "At the beginning of your upkeep, you may exile two cards
/// from your graveyard. If you do, put a +1/+1 counter on this creature."
#[test]
fn aegis_sculptor_exiles_two_cards_for_a_counter() {
    let make = |graveyard: &[OracleId]| {
        my_upkeep(
            Scenario::new()
                .battlefield(P0, &[AEGIS_SCULPTOR])
                .graveyard(P0, graveyard)
                .library(P0, &[FOREST; 3])
                .library(P1, &[FOREST; 3]),
        )
    };
    let mut g = make(&[BEAR_CUB, GRIZZLY_BEARS, OPT]);
    let sculptor = g.bf(P0, &AEGIS_SCULPTOR);
    assert!(g.s.has_keyword(sculptor, Keyword::Flying));
    g.resolve_top();
    let a = g.s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let b = g.s.find_in_graveyard(P0, &OPT).unwrap();
    let paid = pay(
        &g.s,
        P0,
        Some(Payment {
            additional: vec![AdditionalCost::Exile(a), AdditionalCost::Exile(b)],
            ..Payment::from_pool()
        }),
    );
    assert_eq!(plus_counters(&paid, sculptor), 1);
    assert_eq!(paid.player(P0).graveyard.len(), 1);
    assert_eq!(paid.exile.len(), 2);
    // Declined: no counter, nothing exiled.
    let declined = pay(&g.s, P0, None);
    assert_eq!(plus_counters(&declined, sculptor), 0);
    assert_eq!(declined.player(P0).graveyard.len(), 3);
    // Only one card: it can't be done, and nothing is asked.
    let mut g = make(&[BEAR_CUB]);
    g.resolve_top();
    assert!(g.s.pending.is_none());
    assert_eq!(plus_counters(&g.s, g.bf(P0, &AEGIS_SCULPTOR)), 0);
}

const TRICK: OracleId = OracleId::from_static("test-tdm-trick");

/// A test instant that costs {1}{G}.
fn test_trick() -> CardDefinition {
    CardDefinition::instant(TRICK, "Test Trick", "{1}{G}")
}

/// A test Turtle that costs {0}.
fn test_turtle() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-tdm-turtle"),
        "Test Turtle",
        "{0}",
        &["Turtle"],
        1,
        1,
    )
}

/// Ambling Stormshell: "Whenever this creature attacks, put three stun
/// counters on it and draw three cards."
#[test]
fn ambling_stormshell_stuns_itself_and_draws_three_when_it_attacks() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[AMBLING_STORMSHELL])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let shell = s.find_on_battlefield(P0, &AMBLING_STORMSHELL).unwrap();
    let s = attack(&s, P0, &[shell], P1);
    let s = resolve_top(&s);
    assert_eq!(stun_counters(&s, shell), 3);
    assert_eq!(s.player(P0).hand.len(), 3);
    assert!(s.object(shell).unwrap().tapped);
}

/// Ambling Stormshell: "Whenever you cast a Turtle spell, untap this
/// creature."
#[test]
fn ambling_stormshell_untaps_when_you_cast_a_turtle() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[AMBLING_STORMSHELL])
        .card_in_hand(P0, test_turtle())
        .hand(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 2)
        .build();
    let shell = s.find_on_battlefield(P0, &AMBLING_STORMSHELL).unwrap();
    // A non-Turtle spell doesn't untap it.
    let after = cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool());
    assert!(after.object(shell).unwrap().tapped);
    assert_eq!(after.stack.len(), 1, "only the spell");
    // A Turtle spell does (the trigger goes above the spell).
    let after = cast(
        &s,
        P0,
        &OracleId::new("test-tdm-turtle"),
        vec![],
        Payment::from_pool(),
    );
    let after = resolve_top(&after);
    assert!(!after.object(shell).unwrap().tapped);
}

/// Bewildering Blizzard: "Draw three cards. Creatures your opponents control
/// get -3/-0 until end of turn."
#[test]
fn bewildering_blizzard_draws_three_and_shrinks_opposing_creatures() {
    let s = Scenario::new()
        .hand(P0, &[BEWILDERING_BLIZZARD])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Colorless, 4)
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .build();
    let mine = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let theirs = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BEWILDERING_BLIZZARD,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), 3);
    assert_eq!(s.power(theirs), Some(0));
    assert_eq!(s.power(bears), Some(-1));
    assert_eq!(s.toughness(bears), Some(2));
    assert_eq!(s.power(mine), Some(3), "your own creatures are unaffected");
}

/// Constrictor Sage: "When this creature enters, tap target creature an
/// opponent controls and put a stun counter on it."
#[test]
fn constrictor_sage_taps_and_stuns_an_opponents_creature_when_it_enters() {
    let s = Scenario::new()
        .hand(P0, &[CONSTRICTOR_SAGE])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 4)
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CONSTRICTOR_SAGE,
        vec![],
        Payment::from_pool(),
    ));
    // Only an opponent's creature is a legal target.
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![obj(cub)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(giant)]));
    assert!(s.object(giant).unwrap().tapped);
    assert_eq!(stun_counters(&s, giant), 1);
    assert_eq!(stun_counters(&s, cub), 0);
}

/// Constrictor Sage: "Renew — {2}{U}, Exile this card from your graveyard:
/// Tap target creature an opponent controls and put a stun counter on it.
/// Activate only as a sorcery."
#[test]
fn constrictor_sage_renews_from_the_graveyard() {
    let s = Scenario::new()
        .graveyard(P0, &[CONSTRICTOR_SAGE])
        .mana(P0, ManaType::Blue, 3)
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let sage = s.find_in_graveyard(P0, &CONSTRICTOR_SAGE).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let index = ability_index(&s, sage, "Renew");
    assert!(
        activate(&s, P0, sage, index, vec![obj(cub)], Payment::from_pool()).is_err(),
        "your own creature isn't a legal target"
    );
    let after = resolve_top(
        &activate(&s, P0, sage, index, vec![obj(giant)], Payment::from_pool()).unwrap(),
    );
    assert!(after.object(giant).unwrap().tapped);
    assert_eq!(stun_counters(&after, giant), 1);
    assert!(after.find_in_graveyard(P0, &CONSTRICTOR_SAGE).is_none());
}

/// P1 casts Grizzly Bears, P0 responds with Dispelling Exhale on it: P1 has
/// `spare` extra mana to pay with.
fn exhale_on_bears(scenario: Scenario, spare: u32, behold: bool) -> GameState {
    let s = scenario
        .active_player(P1)
        .hand(P1, &[GRIZZLY_BEARS])
        .mana(P1, ManaType::Green, 2)
        .mana(P1, ManaType::Colorless, spare)
        .hand(P0, &[DISPELLING_EXHALE])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = cast(&s, P1, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let bears = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P1));
    let exhale = s.find_in_hand(P0, &DISPELLING_EXHALE).unwrap();
    let payment = Payment {
        additional: if behold {
            vec![
                AdditionalCost::OptionalCost,
                AdditionalCost::Behold(s.find_on_battlefield_named(P0, "Test Dragon").unwrap()),
            ]
        } else {
            vec![]
        },
        ..Payment::from_pool()
    };
    let s = cast_from(&s, P0, exhale, vec![obj(bears)], payment).unwrap();
    resolve_top(&s)
}

/// Dispelling Exhale: "Counter target spell unless its controller pays {2}."
#[test]
fn dispelling_exhale_counters_unless_its_controller_pays_two() {
    let s = exhale_on_bears(Scenario::new(), 2, false);
    let paid = pay(&s, P1, Some(Payment::from_pool()));
    assert_eq!(paid.stack.len(), 1, "the Bears are still on the stack");
    let declined = pay(&s, P1, None);
    assert!(declined.stack.is_empty());
    assert!(declined.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
}

/// Dispelling Exhale: "If a Dragon was beheld, counter that spell unless its
/// controller pays {4} instead."
#[test]
fn dispelling_exhale_asks_for_four_if_a_dragon_was_beheld() {
    let scenario = || Scenario::new().permanent(P0, test_dragon());
    // Two spare mana can't pay {4}.
    let s = exhale_on_bears(scenario(), 2, true);
    assert!(
        apply(
            &s,
            GameAction::PayCost {
                player: P1,
                payment: Some(Payment::from_pool())
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let declined = pay(&s, P1, None);
    assert!(declined.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    // Four spare mana can.
    let s = exhale_on_bears(scenario(), 4, true);
    let paid = pay(&s, P1, Some(Payment::from_pool()));
    assert_eq!(paid.stack.len(), 1);
}

/// Dragonologist cast with this library (top first), stopped at the choice
/// among the top six.
fn dragonologist_choice(library: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .hand(P0, &[DRAGONOLOGIST])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 2)
        .library(P0, library)
        .build();
    let s = resolve_top(&cast(&s, P0, &DRAGONOLOGIST, vec![], Payment::from_pool()));
    resolve_top(&s)
}

/// Dragonologist: "When this creature enters, look at the top six cards of
/// your library. You may reveal an instant, sorcery, or Dragon card from
/// among them and put it into your hand. Put the rest on the bottom of your
/// library in a random order."
#[test]
fn dragonologist_takes_an_instant_sorcery_or_dragon_from_the_top_six() {
    let library = [
        FOREST,
        SHOCK,
        SHIVAN_DRAGON,
        BEAR_CUB,
        SERRA_ANGEL,
        FOREST,
        GRIZZLY_BEARS,
    ];
    let s = dragonologist_choice(&library);
    let top = s.player(P0).library.clone();
    // A land, a creature that isn't a Dragon, and a card below the top six
    // aren't legal.
    for illegal in [top[0], top[3], top[6]] {
        assert!(
            apply(
                &s,
                GameAction::ChooseObjects {
                    player: P0,
                    objects: vec![illegal]
                },
                &ApplyFlags::NONE
            )
            .is_err()
        );
    }
    // An instant.
    let after = choose(&s, P0, vec![top[1]]);
    assert!(after.find_in_hand(P0, &SHOCK).is_some());
    assert_eq!(after.player(P0).library.len(), 6);
    assert_eq!(
        after.object(after.player(P0).library[0]).unwrap().card.name,
        "Grizzly Bears",
        "the card below the top six is now on top; the rest went to the bottom"
    );
    // A Dragon.
    let after = choose(&s, P0, vec![top[2]]);
    assert!(after.find_in_hand(P0, &SHIVAN_DRAGON).is_some());
    // "You may": none at all.
    let after = choose(&s, P0, vec![]);
    assert!(after.player(P0).hand.is_empty());
    assert_eq!(after.player(P0).library.len(), 7);
}

/// Dragonologist: "Untapped Dragons you control have hexproof."
#[test]
fn dragonologist_gives_untapped_dragons_you_control_hexproof() {
    let s = Scenario::new()
        .battlefield(P0, &[DRAGONOLOGIST, SHIVAN_DRAGON])
        .permanent(P0, test_dragon())
        .permanent_tapped(
            P0,
            test_creature("Tapped Dragon", 1, 1).with_subtypes(&["Dragon"]),
        )
        .battlefield(P1, &[SHIVAN_DRAGON])
        .build();
    let mine = s.find_on_battlefield(P0, &SHIVAN_DRAGON).unwrap();
    let theirs = s.find_on_battlefield(P1, &SHIVAN_DRAGON).unwrap();
    let tapped = s.find_on_battlefield_named(P0, "Tapped Dragon").unwrap();
    let human = s.find_on_battlefield(P0, &DRAGONOLOGIST).unwrap();
    assert!(s.has_keyword(mine, Keyword::Hexproof));
    assert!(!s.has_keyword(tapped, Keyword::Hexproof), "tapped");
    assert!(!s.has_keyword(theirs, Keyword::Hexproof), "an opponent's");
    assert!(!s.has_keyword(human, Keyword::Hexproof), "not a Dragon");
}

/// Dragonologist: "Dragons" are Dragon permanents, a noncreature Kindred
/// Dragon included.
#[test]
fn dragonologist_gives_a_noncreature_dragon_hexproof() {
    let mut kindred = CardDefinition::artifact(
        OracleId::new("test-tdm-kindred-dragon"),
        "Test Kindred Dragon",
        "{0}",
    )
    .with_subtypes(&["Dragon"]);
    kindred.types.insert(0, CardType::Kindred);
    let s = Scenario::new()
        .battlefield(P0, &[DRAGONOLOGIST])
        .permanent(P0, kindred)
        .build();
    let dragon = s
        .find_on_battlefield_named(P0, "Test Kindred Dragon")
        .unwrap();
    assert!(s.has_keyword(dragon, Keyword::Hexproof));
}

/// Essence Anchor: "At the beginning of your upkeep, surveil 1."
#[test]
fn essence_anchor_surveils_at_your_upkeep() {
    let mut g = my_upkeep(
        Scenario::new()
            .battlefield(P0, &[ESSENCE_ANCHOR])
            .library(P0, &[FOREST, SHOCK])
            .library(P1, &[FOREST; 3]),
    );
    g.resolve_top();
    let Some(Decision::EffectChoice {
        choice: EffectChoice::Surveil { .. },
        ..
    }) = &g.s.pending
    else {
        panic!("expected a surveil, got {:?}", g.s.pending);
    };
    let forest = g.s.player(P0).library[0];
    let s = choose(&g.s, P0, vec![forest]);
    assert_eq!(s.player(P0).graveyard.len(), 1);
}

/// Essence Anchor: "{T}: Create a 2/2 black Zombie Druid creature token.
/// Activate only during your turn and only if a card left your graveyard
/// this turn."
#[test]
fn essence_anchor_makes_a_zombie_druid_after_a_card_left_your_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[ESSENCE_ANCHOR, BEAR_CUB])
        .graveyard(P0, &[AGENT_OF_KOTIS])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let anchor = s.find_on_battlefield(P0, &ESSENCE_ANCHOR).unwrap();
    let agent = s.find_in_graveyard(P0, &AGENT_OF_KOTIS).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let make = ability_index(&s, anchor, "Zombie Druid");
    // No card has left the graveyard yet.
    assert!(activate(&s, P0, anchor, make, vec![], Payment::default()).is_err());
    // Renew exiles Agent of Kotis from the graveyard as a cost.
    let renew = ability_index(&s, agent, "Renew");
    let s = activate(&s, P0, agent, renew, vec![obj(cub)], Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    let s = resolve_top(&activate(&s, P0, anchor, make, vec![], Payment::default()).unwrap());
    let zombie = s
        .find_on_battlefield_named(P0, "Zombie Druid Token")
        .unwrap();
    assert_eq!((s.power(zombie), s.toughness(zombie)), (Some(2), Some(2)));
    assert!(s.object(anchor).unwrap().tapped);
}

/// Essence Anchor: "Activate only during your turn".
#[test]
fn essence_anchor_cant_make_a_token_on_an_opponents_turn() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[ESSENCE_ANCHOR])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let anchor = s.find_on_battlefield(P0, &ESSENCE_ANCHOR).unwrap();
    let make = ability_index(&s, anchor, "Zombie Druid");
    let s = act(&s, GameAction::pass(P1));
    assert!(activate(&s, P0, anchor, make, vec![], Payment::default()).is_err());
}

/// Focus the Mind: "Draw three cards, then discard a card." and "This spell
/// costs {2} less to cast if you've cast another spell this turn."
#[test]
fn focus_the_mind_draws_three_discards_one_and_is_cheaper_after_another_spell() {
    let s = Scenario::new()
        .hand(P0, &[FOCUS_THE_MIND])
        .card_in_hand(P0, test_turtle())
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 2)
        .unknown_library(P0, 6)
        .build();
    assert!(
        try_cast(&s, P0, &FOCUS_THE_MIND, vec![], Payment::from_pool()).is_err(),
        "{{4}}{{U}} with three mana"
    );
    let s = cast(
        &s,
        P0,
        &OracleId::new("test-tdm-turtle"),
        vec![],
        Payment::default(),
    );
    let s = cast(&s, P0, &FOCUS_THE_MIND, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 3);
    let card = s.player(P0).hand[0];
    let s = choose(&s, P0, vec![card]);
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.player(P0).graveyard.len(), 2, "the discard and the spell");
}

/// Fresh Start: "Flash. Enchant creature. Enchanted creature gets -5/-0 and
/// loses all abilities."
#[test]
fn fresh_start_shrinks_and_strips_abilities_and_has_flash() {
    let s = Scenario::new()
        .step(Step::BeginningOfCombat)
        .hand(P0, &[FRESH_START])
        .mana(P0, ManaType::Blue, 2)
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    assert!(s.has_keyword(angel, Keyword::Flying));
    // Cast during combat: flash.
    let s = resolve_top(&cast(
        &s,
        P0,
        &FRESH_START,
        vec![obj(angel)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(angel), Some(-1));
    assert_eq!(s.toughness(angel), Some(4));
    assert!(!s.has_keyword(angel, Keyword::Flying));
    assert!(!s.has_keyword(angel, Keyword::Vigilance));
}

/// Highspire Bell-Ringer: "The second spell you cast each turn costs {1} less
/// to cast."
#[test]
fn highspire_bell_ringer_discounts_only_the_second_spell_each_turn() {
    let ringer = || {
        Scenario::new()
            .battlefield(P0, &[HIGHSPIRE_BELL_RINGER])
            .hand(P0, &[OPT, OPT])
            .card_in_hand(P0, test_trick())
    };
    // The first spell isn't cheaper: a {1}{G} instant with one green mana.
    let s = ringer().mana(P0, ManaType::Green, 1).build();
    assert!(try_cast(&s, P0, &TRICK, vec![], Payment::from_pool()).is_err());
    // The second costs {1} less: {1}{G} is just {G}.
    let s = ringer()
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Green, 1)
        .build();
    let s = cast(&s, P0, &OPT, vec![], Payment::from_pool());
    let s = cast(&s, P0, &TRICK, vec![], Payment::from_pool());
    assert_eq!(s.player(P0).mana_pool.total(), 0);
    assert_eq!(s.stack.len(), 2);
    // The third is full price again.
    let s = ringer()
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Green, 1)
        .build();
    let s = cast(&s, P0, &OPT, vec![], Payment::from_pool());
    let s = cast(&s, P0, &OPT, vec![], Payment::from_pool());
    assert!(try_cast(&s, P0, &TRICK, vec![], Payment::from_pool()).is_err());
}

/// Humbling Elder: "Flash. When this creature enters, target creature an
/// opponent controls gets -2/-0 until end of turn."
#[test]
fn humbling_elder_shrinks_an_opponents_creature() {
    let s = Scenario::new()
        .step(Step::BeginningOfCombat)
        .hand(P0, &[HUMBLING_ELDER])
        .mana(P0, ManaType::Blue, 1)
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(&s, P0, &HUMBLING_ELDER, vec![], Payment::from_pool()));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![obj(cub)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(giant)]));
    assert_eq!(s.power(giant), Some(1));
    assert_eq!(s.toughness(giant), Some(3));
}

/// Iceridge Serpent: "When this creature enters, return target creature an
/// opponent controls to its owner's hand."
#[test]
fn iceridge_serpent_bounces_an_opponents_creature() {
    let s = Scenario::new()
        .hand(P0, &[ICERIDGE_SERPENT])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 4)
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ICERIDGE_SERPENT,
        vec![],
        Payment::from_pool(),
    ));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![obj(cub)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(giant)]));
    assert!(s.find_in_hand(P1, &HILL_GIANT).is_some());
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
}

/// Kishla Trawlers cast with a graveyard of a creature and an instant (plus
/// the given extra cards), stopped at its enters trigger's choice.
fn kishla_trawlers_entered(graveyard: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .hand(P0, &[KISHLA_TRAWLERS])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 2)
        .graveyard(P0, graveyard)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &KISHLA_TRAWLERS,
        vec![],
        Payment::from_pool(),
    ));
    resolve_top(&s)
}

/// Kishla Trawlers: "When this creature enters, you may exile a creature
/// card from your graveyard. When you do, return target instant or sorcery
/// card from your graveyard to your hand."
#[test]
fn kishla_trawlers_exiles_a_creature_card_to_return_an_instant_or_sorcery() {
    let s = kishla_trawlers_entered(&[BEAR_CUB, SHOCK, OPT]);
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let shock = s.find_in_graveyard(P0, &SHOCK).unwrap();
    // Only a creature card can be exiled.
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![shock]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose(&s, P0, vec![bear]);
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_none());
    // The reflexive trigger's target must be an instant or sorcery.
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![obj(bear)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(shock)]));
    assert!(s.find_in_hand(P0, &SHOCK).is_some());
    assert!(s.find_in_graveyard(P0, &OPT).is_some());
    assert_eq!(s.exile.len(), 1);
}

#[test]
fn kishla_trawlers_does_nothing_if_you_dont_exile_a_creature_card() {
    let s = kishla_trawlers_entered(&[BEAR_CUB, SHOCK]);
    let s = choose(&s, P0, vec![]);
    assert!(s.pending.is_none());
    assert!(s.stack.is_empty());
    assert!(s.find_in_graveyard(P0, &SHOCK).is_some());
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
}

/// Naga Fleshcrafter: "You may have this creature enter as a copy of any
/// creature on the battlefield."
#[test]
fn naga_fleshcrafter_may_enter_as_a_copy_of_a_creature() {
    let s = Scenario::new()
        .hand(P0, &[NAGA_FLESHCRAFTER])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 3)
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &NAGA_FLESHCRAFTER,
        vec![],
        Payment::from_pool(),
    ));
    let copied = choose(&s, P0, vec![giant]);
    let copy = copied
        .permanents()
        .find(|o| o.controller == P0 && o.card.name == "Hill Giant")
        .map(|o| o.id)
        .expect("it entered as a copy");
    assert_eq!(
        (copied.power(copy), copied.toughness(copy)),
        (Some(3), Some(3))
    );
    // Declined: a 0/0 that dies.
    let declined = choose(&s, P0, vec![]);
    let declined = advance_until(&declined, |s| {
        s.find_in_graveyard(P0, &NAGA_FLESHCRAFTER).is_some()
    });
    assert!(
        declined
            .find_on_battlefield(P0, &NAGA_FLESHCRAFTER)
            .is_none()
    );
}

/// Naga Fleshcrafter: "Renew — {2}{U}, Exile this card from your graveyard:
/// Put a +1/+1 counter on target nonlegendary creature you control. Each
/// other creature you control becomes a copy of that creature until end of
/// turn. Activate only as a sorcery."
#[test]
fn naga_fleshcrafter_renew_copies_a_nonlegendary_creature_onto_the_others() {
    let s = Scenario::new()
        .graveyard(P0, &[NAGA_FLESHCRAFTER])
        .battlefield(P0, &[BEAR_CUB, HILL_GIANT])
        .permanent(P0, test_creature("Hero", 1, 1).legendary())
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let naga = s.find_in_graveyard(P0, &NAGA_FLESHCRAFTER).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let hero = s.find_on_battlefield_named(P0, "Hero").unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let index = ability_index(&s, naga, "Renew");
    for illegal in [hero, angel] {
        assert!(
            activate(
                &s,
                P0,
                naga,
                index,
                vec![obj(illegal)],
                Payment::from_pool()
            )
            .is_err(),
            "a legendary creature or one you don't control"
        );
    }
    let after =
        resolve_top(&activate(&s, P0, naga, index, vec![obj(cub)], Payment::from_pool()).unwrap());
    assert_eq!(plus_counters(&after, cub), 1);
    assert_eq!(face_name(&after, giant), "Bear Cub");
    assert_eq!(face_name(&after, hero), "Bear Cub");
    assert_eq!(
        (after.power(giant), after.toughness(giant)),
        (Some(2), Some(2)),
        "a copy of the Bear Cub, without its counter"
    );
    assert_eq!((after.power(cub), after.toughness(cub)), (Some(3), Some(3)));
    assert_eq!(face_name(&after, angel), "Serra Angel", "not yours");
}

/// Ringing Strike Mastery: "When this Aura enters, tap enchanted creature."
#[test]
fn ringing_strike_mastery_taps_the_enchanted_creature() {
    let s = Scenario::new()
        .hand(P0, &[RINGING_STRIKE_MASTERY])
        .mana(P0, ManaType::Blue, 1)
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = cast(
        &s,
        P0,
        &RINGING_STRIKE_MASTERY,
        vec![obj(giant)],
        Payment::from_pool(),
    );
    let s = resolve_top(&resolve_top(&s));
    assert!(s.object(giant).unwrap().tapped);
}

/// Ringing Strike Mastery: "Enchanted creature doesn't untap during its
/// controller's untap step. Enchanted creature has '{5}: Untap this
/// creature.'"
#[test]
fn ringing_strike_mastery_keeps_it_tapped_but_lets_it_pay_five_to_untap() {
    let g = my_upkeep(
        Scenario::new()
            .battlefield_tapped(P0, &[HILL_GIANT, BEAR_CUB])
            .attached(P0, &RINGING_STRIKE_MASTERY, P0, &HILL_GIANT)
            .library(P0, &[FOREST; 3])
            .library(P1, &[FOREST; 3]),
    );
    let giant = g.bf(P0, &HILL_GIANT);
    let cub = g.bf(P0, &BEAR_CUB);
    assert!(g.s.object(giant).unwrap().tapped, "doesn't untap");
    assert!(!g.s.object(cub).unwrap().tapped, "others untapped");
    let s = Scenario::new()
        .mana(P0, ManaType::Colorless, 5)
        .add_to(&g.s);
    let index = ability_index(&s, giant, "Untap this creature");
    let s = resolve_top(&activate(&s, P0, giant, index, vec![], Payment::from_pool()).unwrap());
    assert!(!s.object(giant).unwrap().tapped);
}

/// Riverwalk Technique: "The owner of target nonland permanent puts it on
/// their choice of the top or bottom of their library."
#[test]
fn riverwalk_technique_lets_the_owner_choose_top_or_bottom() {
    let s = Scenario::new()
        .hand(P0, &[RIVERWALK_TECHNIQUE])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 3)
        .battlefield(P1, &[HILL_GIANT, FOREST])
        .library(P1, &[GRIZZLY_BEARS, SHOCK])
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &RIVERWALK_TECHNIQUE,
            vec![obj(forest)],
            Payment::from_pool()
        )
        .is_err(),
        "a land isn't a nonland permanent"
    );
    let cast_it = cast_mode(
        &s,
        P0,
        &RIVERWALK_TECHNIQUE,
        vec![obj(giant)],
        Payment::from_pool(),
        Some(0),
    );
    let asked = resolve_top(&cast_it);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::TopOrBottom { .. },
        ..
    }) = &asked.pending
    else {
        panic!("expected the owner's choice, got {:?}", asked.pending);
    };
    let top = option(&asked, P1, 0);
    assert_eq!(
        top.object(top.player(P1).library[0]).unwrap().card.name,
        "Hill Giant"
    );
    let bottom = option(&asked, P1, 1);
    assert_eq!(
        bottom
            .object(*bottom.player(P1).library.last().unwrap())
            .unwrap()
            .card
            .name,
        "Hill Giant"
    );
}

/// Riverwalk Technique: "Counter target noncreature spell."
#[test]
fn riverwalk_technique_counters_a_noncreature_spell_only() {
    let setup = |card: OracleId, mana: u32| {
        let s = Scenario::new()
            .active_player(P1)
            .hand(P1, std::slice::from_ref(&card))
            .mana(P1, ManaType::Green, mana)
            .mana(P1, ManaType::Blue, 1)
            .hand(P0, &[RIVERWALK_TECHNIQUE])
            .mana(P0, ManaType::Blue, 1)
            .mana(P0, ManaType::Colorless, 3)
            .build();
        let s = cast(&s, P1, &card, vec![], Payment::from_pool());
        let spell = spell_at(&s, 0);
        (act(&s, GameAction::pass(P1)), spell)
    };
    let (s, opt) = setup(OPT, 0);
    let after = resolve_top(&cast_mode(
        &s,
        P0,
        &RIVERWALK_TECHNIQUE,
        vec![obj(opt)],
        Payment::from_pool(),
        Some(1),
    ));
    assert!(after.find_in_graveyard(P1, &OPT).is_some());
    assert!(after.stack.is_empty());
    let (s, bear) = setup(BEAR_CUB, 2);
    assert!(
        try_cast_mode(&s, P0, vec![obj(bear)]).is_err(),
        "a creature spell isn't a legal target"
    );
}

fn try_cast_mode(
    s: &GameState,
    p: PlayerId,
    targets: Vec<Target>,
) -> Result<GameState, InvalidAction> {
    let card = s.find_in_hand(p, &RIVERWALK_TECHNIQUE).unwrap();
    apply(
        s,
        GameAction::cast(p, card)
            .targets(targets)
            .payment(Payment::from_pool())
            .mode(Some(1))
            .build(),
        &ApplyFlags::NONE,
    )
}

/// Roiling Dragonstorm: "When this enchantment enters, draw two cards, then
/// discard a card. When a Dragon you control enters, return this enchantment
/// to its owner's hand."
#[test]
fn roiling_dragonstorm_loots_and_returns_when_a_dragon_enters() {
    let s = Scenario::new()
        .hand(P0, &[ROILING_DRAGONSTORM])
        .card_in_hand(P0, test_dragon())
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Red, 1)
        .unknown_library(P0, 5)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &ROILING_DRAGONSTORM,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(s.player(P0).hand.len(), 3, "the Dragon and two drawn cards");
    let card = s.player(P0).hand[1];
    let s = choose(&s, P0, vec![card]);
    assert_eq!(s.player(P0).hand.len(), 2);
    assert!(s.find_on_battlefield(P0, &ROILING_DRAGONSTORM).is_some());
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &OracleId::new("test-tdm-dragon"),
        vec![],
        Payment::from_pool(),
    )));
    assert!(s.find_on_battlefield(P0, &ROILING_DRAGONSTORM).is_none());
    assert!(s.find_in_hand(P0, &ROILING_DRAGONSTORM).is_some());
}

/// Sibsig Appraiser: "When this creature enters, look at the top two cards of
/// your library. Put one of them into your hand and the other into your
/// graveyard."
#[test]
fn sibsig_appraiser_puts_one_of_the_top_two_in_hand_and_the_other_in_the_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[SIBSIG_APPRAISER])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 2)
        .library(P0, &[FOREST, SHOCK, OPT])
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &SIBSIG_APPRAISER,
        vec![],
        Payment::from_pool(),
    )));
    let top = s.player(P0).library.clone();
    // The third card isn't among the two looked at.
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![top[2]]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let after = choose(&s, P0, vec![top[1]]);
    assert!(after.find_in_hand(P0, &SHOCK).is_some());
    assert!(after.find_in_graveyard(P0, &FOREST).is_some());
    assert_eq!(after.player(P0).library.len(), 1);
}

/// Snowmelt Stag: "During your turn, this creature has base power and
/// toughness 5/2."
#[test]
fn snowmelt_stag_is_five_two_only_during_your_turn() {
    let mine = Scenario::new().battlefield(P0, &[SNOWMELT_STAG]).build();
    let stag = mine.find_on_battlefield(P0, &SNOWMELT_STAG).unwrap();
    assert_eq!((mine.power(stag), mine.toughness(stag)), (Some(5), Some(2)));
    assert!(mine.has_keyword(stag, Keyword::Vigilance));
    let theirs = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[SNOWMELT_STAG])
        .build();
    let stag = theirs.find_on_battlefield(P0, &SNOWMELT_STAG).unwrap();
    assert_eq!(
        (theirs.power(stag), theirs.toughness(stag)),
        (Some(2), Some(5))
    );
}

/// Snowmelt Stag: "{5}{U}{U}: This creature can't be blocked this turn."
#[test]
fn snowmelt_stag_can_become_unblockable_for_seven_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[SNOWMELT_STAG])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let stag = s.find_on_battlefield(P0, &SNOWMELT_STAG).unwrap();
    assert!(!s.cant_be_blocked(stag));
    let index = ability_index(&s, stag, "can't be blocked");
    let s = resolve_top(&activate(&s, P0, stag, index, vec![], Payment::from_pool()).unwrap());
    assert!(s.cant_be_blocked(stag));
}

/// Spectral Denial: "This spell costs {1} less to cast for each creature
/// you control with power 4 or greater. Counter target spell unless its
/// controller pays {X}." The reduction reaches X (601.2f, 118.7a); the
/// counter still asks for the X chosen.
#[test]
fn spectral_denial_costs_less_for_big_creatures_even_with_x() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[BEAR_CUB])
        .mana(P1, ManaType::Green, 2)
        .permanent(P0, test_creature("Big", 4, 4))
        .permanent(P0, test_creature("Bigger", 5, 5))
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[SPECTRAL_DENIAL])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = cast(&s, P1, &BEAR_CUB, vec![], Payment::from_pool());
    let s = act(&s, GameAction::pass(P1));
    let cub = spell_at(&s, 0);
    let denial = s.find_in_hand(P0, &SPECTRAL_DENIAL).unwrap();
    let cast_x = |x: u32| {
        apply(
            &s,
            GameAction::cast(P0, denial)
                .targets(vec![obj(cub)])
                .x(x)
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
    };
    // The Bear Cub (power 2) doesn't count: X = 4 would cost {2}{U}.
    assert!(cast_x(4).is_err());
    // X = 3 costs {1}{U}; P1 has nothing left to pay {3} with.
    let s = resolve_top(&cast_x(3).unwrap());
    assert_eq!(s.player(P0).mana_pool.total(), 0);
    let s = pay(&s, P1, None);
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some(), "countered");
}

/// Stillness in Motion: "At the beginning of your upkeep, mill three cards.
/// Then if your library has no cards in it, exile this enchantment and put
/// five cards from your graveyard on top of your library in any order."
#[test]
fn stillness_in_motion_mills_three_and_recycles_when_the_library_is_empty() {
    let mut g = my_upkeep(
        Scenario::new()
            .battlefield(P0, &[STILLNESS_IN_MOTION])
            .graveyard(
                P0,
                &[BEAR_CUB, GRIZZLY_BEARS, HILL_GIANT, SHOCK, OPT, SERRA_ANGEL],
            )
            .library(P0, &[FOREST, FOREST, FOREST])
            .library(P1, &[FOREST; 3]),
    );
    g.resolve_top();
    let Some(Decision::EffectChoice { .. }) = &g.s.pending else {
        panic!("expected a choice of five cards, got {:?}", g.s.pending);
    };
    assert_eq!(g.s.player(P0).graveyard.len(), 9);
    // Rule 401.4: "in any order": the first one chosen ends up on top.
    let five: Vec<ObjectId> = [OPT, SHOCK, HILL_GIANT, GRIZZLY_BEARS, BEAR_CUB]
        .iter()
        .map(|c| g.s.find_in_graveyard(P0, c).unwrap())
        .collect();
    let s = choose(&g.s, P0, five);
    let top: Vec<String> = s.player(P0).library[..5]
        .iter()
        .map(|id| s.object(*id).unwrap().card.name.clone())
        .collect();
    assert_eq!(
        top,
        ["Opt", "Shock", "Hill Giant", "Grizzly Bears", "Bear Cub"]
    );
    // It's exiled, and five cards went back on top of the library.
    assert!(s.find_on_battlefield(P0, &STILLNESS_IN_MOTION).is_none());
    assert_eq!(exiled_count(&s, "Stillness in Motion"), 1);
    assert_eq!(s.player(P0).graveyard.len(), 4);
    assert_eq!(s.player(P0).library.len(), 5);
    assert!(s.pending.is_none());
}

/// Stillness in Motion with fewer than five cards in the graveyard: all of
/// them go on top, in the order the player chooses (rule 609.3: do as much
/// as possible).
#[test]
fn stillness_in_motion_puts_back_all_of_a_short_graveyard_in_order() {
    let mut g = my_upkeep(
        Scenario::new()
            .battlefield(P0, &[STILLNESS_IN_MOTION])
            .graveyard(P0, &[BEAR_CUB])
            .library(P0, &[FOREST, ISLAND, SHOCK])
            .library(P1, &[FOREST; 3]),
    );
    g.resolve_top();
    let Some(Decision::EffectChoice { .. }) = &g.s.pending else {
        panic!(
            "expected the player to order the cards, got {:?}",
            g.s.pending
        );
    };
    assert_eq!(g.s.player(P0).graveyard.len(), 4);
    let order: Vec<ObjectId> = [ISLAND, SHOCK, FOREST, BEAR_CUB]
        .iter()
        .map(|c| g.s.find_in_graveyard(P0, c).unwrap())
        .collect();
    // Fewer than all four is refused.
    assert!(
        apply(
            &g.s,
            GameAction::ChooseObjects {
                player: P0,
                objects: order[..3].to_vec()
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose(&g.s, P0, order);
    let library: Vec<String> = s
        .player(P0)
        .library
        .iter()
        .map(|id| s.object(*id).unwrap().card.name.clone())
        .collect();
    assert_eq!(library, ["Island", "Shock", "Forest", "Bear Cub"]);
    assert!(s.player(P0).graveyard.is_empty());
    assert!(s.pending.is_none());
}

fn exiled_count(s: &GameState, name: &str) -> usize {
    s.exile
        .iter()
        .filter(|id| s.object(**id).unwrap().card.name == name)
        .count()
}

#[test]
fn stillness_in_motion_does_nothing_more_if_the_library_still_has_cards() {
    let mut g = my_upkeep(
        Scenario::new()
            .battlefield(P0, &[STILLNESS_IN_MOTION])
            .graveyard(P0, &[BEAR_CUB, GRIZZLY_BEARS, HILL_GIANT, SHOCK, OPT])
            .library(P0, &[FOREST; 4])
            .library(P1, &[FOREST; 3]),
    );
    g.resolve_top();
    assert!(g.s.pending.is_none());
    assert_eq!(g.s.player(P0).library.len(), 1);
    assert_eq!(g.s.player(P0).graveyard.len(), 8);
    assert!(g.s.find_on_battlefield(P0, &STILLNESS_IN_MOTION).is_some());
}

/// Veteran Ice Climber: "Vigilance. This creature can't be blocked."
#[test]
fn veteran_ice_climber_has_vigilance_and_cant_be_blocked() {
    let s = Scenario::new()
        .battlefield(P0, &[VETERAN_ICE_CLIMBER])
        .build();
    let climber = s.find_on_battlefield(P0, &VETERAN_ICE_CLIMBER).unwrap();
    assert!(s.has_keyword(climber, Keyword::Vigilance));
    assert!(s.cant_be_blocked(climber));
}

/// Veteran Ice Climber: "Whenever this creature attacks, up to one target
/// player mills cards equal to this creature's power."
#[test]
fn veteran_ice_climber_mills_a_target_player_when_it_attacks() {
    let setup = || {
        Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[VETERAN_ICE_CLIMBER])
            .counters(P0, &VETERAN_ICE_CLIMBER, CounterKind::PlusOnePlusOne, 2)
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build()
    };
    let s = setup();
    let climber = s.find_on_battlefield(P0, &VETERAN_ICE_CLIMBER).unwrap();
    let s = attack(&s, P0, &[climber], P1);
    let after = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!(after.player(P1).library.len(), 2, "power 3: three milled");
    assert_eq!(after.player(P1).graveyard.len(), 3);
    // Any player may be chosen, and "up to one" allows none.
    let own = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P0)]));
    assert_eq!(own.player(P0).library.len(), 2);
    let none = resolve_top(&choose_targets(&s, P0, vec![Target::Unchosen]));
    assert_eq!(none.player(P1).library.len(), 5);
    assert_eq!(none.player(P0).library.len(), 5);
}

/// Wingblade Disciple: "Flurry — Whenever you cast your second spell each
/// turn, create a 1/1 white Bird creature token with flying."
#[test]
fn wingblade_disciple_makes_a_bird_on_the_second_spell_only() {
    let s = Scenario::new()
        .battlefield(P0, &[WINGBLADE_DISCIPLE])
        .card_in_hand(P0, test_turtle())
        .card_in_hand(P0, test_turtle())
        .card_in_hand(P0, test_turtle())
        .build();
    let turtle = OracleId::new("test-tdm-turtle");
    let s = cast(&s, P0, &turtle, vec![], Payment::default());
    assert_eq!(s.stack.len(), 1, "no trigger for the first spell");
    let s = resolve_top(&s);
    let s = cast(&s, P0, &turtle, vec![], Payment::default());
    assert_eq!(s.stack.len(), 2, "the second spell and its flurry trigger");
    let s = resolve_top(&s);
    let bird = s.find_on_battlefield_named(P0, "Bird Token").unwrap();
    assert_eq!((s.power(bird), s.toughness(bird)), (Some(1), Some(1)));
    assert!(s.has_keyword(bird, Keyword::Flying));
    let s = resolve_top(&s);
    let s = cast(&s, P0, &turtle, vec![], Payment::default());
    assert_eq!(s.stack.len(), 1, "no trigger for the third spell");
}

/// Wingspan Stride: "Enchanted creature gets +1/+1 and has flying."
#[test]
fn wingspan_stride_gives_plus_one_and_flying() {
    let s = Scenario::new()
        .hand(P0, &[WINGSPAN_STRIDE])
        .mana(P0, ManaType::Blue, 1)
        .battlefield(P0, &[BEAR_CUB])
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &WINGSPAN_STRIDE,
        vec![obj(cub)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(cub), s.toughness(cub)), (Some(3), Some(3)));
    assert!(s.has_keyword(cub, Keyword::Flying));
}

/// Wingspan Stride: "{2}{U}: Return this Aura to its owner's hand."
#[test]
fn wingspan_stride_returns_to_hand_for_three_mana() {
    let s = Scenario::new()
        .attached(P0, &WINGSPAN_STRIDE, P0, &BEAR_CUB)
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let aura = s.find_on_battlefield(P0, &WINGSPAN_STRIDE).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!(s.power(cub), Some(3));
    let index = ability_index(&s, aura, "Return this Aura");
    let s = resolve_top(&activate(&s, P0, aura, index, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_hand(P0, &WINGSPAN_STRIDE).is_some());
    assert_eq!(s.power(cub), Some(2));
}

/// A {0} sorcery that puts target card from your graveyard on top of its
/// owner's library: the way a position gets runtime cards into a library.
fn test_tuck() -> CardDefinition {
    CardDefinition::sorcery(OracleId::new("test-tdm-tuck"), "Test Tuck", "{0}").spell(
        vec![TargetSpec::object(ObjectFilter::card_in_graveyard())],
        Effect::PutIntoLibrary {
            what: Objects::Target(0),
            position: LibraryPosition::Top,
        },
    )
}

/// Dragonstorm Forecaster: "{2}, {T}: Search your library for a card named
/// Dragonstorm Globe or Boulderborn Dragon, reveal it, put it into your
/// hand, then shuffle."
#[test]
fn dragonstorm_forecaster_searches_for_a_globe_or_a_boulderborn_dragon() {
    let globe =
        CardDefinition::artifact(OracleId::new("test-tdm-globe"), "Dragonstorm Globe", "{3}");
    let dragon = CardDefinition::creature(
        OracleId::new("test-tdm-boulderborn"),
        "Boulderborn Dragon",
        "{5}",
        &["Dragon"],
        5,
        5,
    );
    let mut s = Scenario::new()
        .battlefield(P0, &[DRAGONSTORM_FORECASTER])
        .card_in_graveyard(P0, globe)
        .card_in_graveyard(P0, dragon)
        .graveyard(P0, &[BEAR_CUB])
        .card_in_hand(P0, test_tuck())
        .card_in_hand(P0, test_tuck())
        .card_in_hand(P0, test_tuck())
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    // Put the three cards into the library.
    for name in ["Dragonstorm Globe", "Boulderborn Dragon", "Bear Cub"] {
        let target = s.find_in_graveyard_named(P0, name).unwrap();
        s = resolve_top(&cast(
            &s,
            P0,
            &OracleId::new("test-tdm-tuck"),
            vec![obj(target)],
            Payment::default(),
        ));
    }
    let forecaster = s.find_on_battlefield(P0, &DRAGONSTORM_FORECASTER).unwrap();
    let index = ability_index(&s, forecaster, "Search your library");
    let s =
        resolve_top(&activate(&s, P0, forecaster, index, vec![], Payment::from_pool()).unwrap());
    let in_library = |s: &GameState, name: &str| {
        s.player(P0)
            .library
            .iter()
            .copied()
            .find(|id| s.object(*id).unwrap().card.name == name)
            .unwrap()
    };
    // Only the two named cards are legal.
    let bear = in_library(&s, "Bear Cub");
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
    let globe = in_library(&s, "Dragonstorm Globe");
    let dragon = in_library(&s, "Boulderborn Dragon");
    let found = choose(&s, P0, vec![globe]);
    assert!(found.find_in_hand_named(P0, "Dragonstorm Globe").is_some());
    assert!(found.object(forecaster).unwrap().tapped);
    let found = choose(&s, P0, vec![dragon]);
    assert!(found.find_in_hand_named(P0, "Boulderborn Dragon").is_some());
}

/// Whether the land enters tapped when played from hand with `others` on
/// the battlefield.
fn land_enters_tapped(land: &OracleId, others: &[OracleId]) -> bool {
    let s = Scenario::new()
        .battlefield(P0, others)
        .hand(P0, std::slice::from_ref(land))
        .build();
    let s = play_land(&s, P0, land);
    s.object(s.find_on_battlefield(P0, land).unwrap())
        .unwrap()
        .tapped
}

/// A tapped tri-land: "This land enters tapped. {T}: Add [one of three
/// colors]."
fn check_tri_land(land: OracleId, colors: [ManaType; 3]) {
    assert!(land_enters_tapped(&land, &[]), "enters tapped");
    let s = Scenario::new()
        .battlefield(P0, std::slice::from_ref(&land))
        .build();
    let id = s.find_on_battlefield(P0, &land).unwrap();
    let index = s
        .abilities_of(id)
        .iter()
        .position(|a| matches!(a, Ability::Activated(a) if a.mana_ability))
        .unwrap();
    for color in colors {
        let after = activate_for_mana(&s, P0, id, index, Payment::default(), color).unwrap();
        assert_eq!(after.player(P0).mana_pool.get(color), 1);
    }
    let other = [
        ManaType::White,
        ManaType::Blue,
        ManaType::Black,
        ManaType::Red,
        ManaType::Green,
    ]
    .into_iter()
    .find(|c| !colors.contains(c))
    .unwrap();
    assert!(activate_for_mana(&s, P0, id, index, Payment::default(), other).is_err());
}

/// Frontier Bivouac: "This land enters tapped. {T}: Add {G}, {U}, or {R}."
#[test]
fn frontier_bivouac_enters_tapped_and_adds_green_blue_or_red() {
    check_tri_land(
        FRONTIER_BIVOUAC,
        [ManaType::Green, ManaType::Blue, ManaType::Red],
    );
}

/// Mystic Monastery: "This land enters tapped. {T}: Add {U}, {R}, or {W}."
#[test]
fn mystic_monastery_enters_tapped_and_adds_blue_red_or_white() {
    check_tri_land(
        MYSTIC_MONASTERY,
        [ManaType::Blue, ManaType::Red, ManaType::White],
    );
}

/// Nomad Outpost: "This land enters tapped. {T}: Add {R}, {W}, or {B}."
#[test]
fn nomad_outpost_enters_tapped_and_adds_red_white_or_black() {
    check_tri_land(
        NOMAD_OUTPOST,
        [ManaType::Red, ManaType::White, ManaType::Black],
    );
}

/// Opulent Palace: "This land enters tapped. {T}: Add {B}, {G}, or {U}."
#[test]
fn opulent_palace_enters_tapped_and_adds_black_green_or_blue() {
    check_tri_land(
        OPULENT_PALACE,
        [ManaType::Black, ManaType::Green, ManaType::Blue],
    );
}

/// Sandsteppe Citadel: "This land enters tapped. {T}: Add {W}, {B}, or {G}."
#[test]
fn sandsteppe_citadel_enters_tapped_and_adds_white_black_or_green() {
    check_tri_land(
        SANDSTEPPE_CITADEL,
        [ManaType::White, ManaType::Black, ManaType::Green],
    );
}

/// Cori Mountain Monastery: "This land enters tapped unless you control a
/// Plains or an Island."
#[test]
fn cori_mountain_monastery_enters_tapped_unless_you_control_a_plains_or_island() {
    let land = CORI_MOUNTAIN_MONASTERY;
    assert!(!land_enters_tapped(&land, &[PLAINS]));
    assert!(!land_enters_tapped(&land, &[ISLAND]));
    assert!(land_enters_tapped(&land, &[]));
    assert!(land_enters_tapped(&land, &[MOUNTAIN, FOREST]));
}

/// Cori Mountain Monastery: "{T}: Add {R}." and "{3}{R}, {T}: Exile the top
/// card of your library. Until the end of your next turn, you may play that
/// card."
#[test]
fn cori_mountain_monastery_exiles_the_top_card_and_lets_you_play_it() {
    let s = Scenario::new()
        .battlefield(P0, &[CORI_MOUNTAIN_MONASTERY])
        .library(P0, &[FOREST, SHOCK])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let land = s.find_on_battlefield(P0, &CORI_MOUNTAIN_MONASTERY).unwrap();
    let mana = s
        .abilities_of(land)
        .iter()
        .position(|a| matches!(a, Ability::Activated(a) if a.mana_ability))
        .unwrap();
    let produced = activate(&s, P0, land, mana, vec![], Payment::default()).unwrap();
    assert_eq!(produced.player(P0).mana_pool.get(ManaType::Red), 2);
    let index = ability_index(&s, land, "Exile the top card");
    let s = resolve_top(&activate(&s, P0, land, index, vec![], Payment::from_pool()).unwrap());
    let forest = exiled(&s, &FOREST);
    assert_eq!(s.player(P0).library.len(), 1);
    let played = act(&s, GameAction::play_land(P0, forest).build());
    assert!(played.find_on_battlefield(P0, &FOREST).is_some());
}

/// Great Arashin City: "This land enters tapped unless you control a Forest
/// or a Plains."
#[test]
fn great_arashin_city_enters_tapped_unless_you_control_a_forest_or_plains() {
    let land = GREAT_ARASHIN_CITY;
    assert!(!land_enters_tapped(&land, &[FOREST]));
    assert!(!land_enters_tapped(&land, &[PLAINS]));
    assert!(land_enters_tapped(&land, &[SWAMP, ISLAND]));
}

/// Great Arashin City: "{1}{B}, {T}, Exile a creature card from your
/// graveyard: Create a 1/1 white Spirit creature token."
#[test]
fn great_arashin_city_exiles_a_creature_card_for_a_spirit() {
    let s = Scenario::new()
        .battlefield(P0, &[GREAT_ARASHIN_CITY])
        .graveyard(P0, &[BEAR_CUB, SHOCK])
        .mana(P0, ManaType::Black, 2)
        .build();
    let land = s.find_on_battlefield(P0, &GREAT_ARASHIN_CITY).unwrap();
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let shock = s.find_in_graveyard(P0, &SHOCK).unwrap();
    let index = ability_index(&s, land, "Spirit");
    let with = |card: ObjectId| Payment {
        additional: vec![AdditionalCost::Exile(card)],
        ..Payment::from_pool()
    };
    assert!(
        activate(&s, P0, land, index, vec![], with(shock)).is_err(),
        "an instant isn't a creature card"
    );
    let after = resolve_top(&activate(&s, P0, land, index, vec![], with(bear)).unwrap());
    let spirit = after.find_on_battlefield_named(P0, "Spirit Token").unwrap();
    assert_eq!(
        (after.power(spirit), after.toughness(spirit)),
        (Some(1), Some(1))
    );
    assert!(after.find_in_graveyard(P0, &BEAR_CUB).is_none());
    assert!(after.object(land).unwrap().tapped);
    // No creature card in the graveyard: it can't be activated.
    let empty = Scenario::new()
        .battlefield(P0, &[GREAT_ARASHIN_CITY])
        .graveyard(P0, &[SHOCK])
        .mana(P0, ManaType::Black, 2)
        .build();
    let land = empty.find_on_battlefield(P0, &GREAT_ARASHIN_CITY).unwrap();
    assert!(activate(&empty, P0, land, index, vec![], Payment::from_pool()).is_err());
}

/// Kishla Village: "This land enters tapped unless you control an Island or a
/// Swamp."
#[test]
fn kishla_village_enters_tapped_unless_you_control_an_island_or_swamp() {
    let land = KISHLA_VILLAGE;
    assert!(!land_enters_tapped(&land, &[ISLAND]));
    assert!(!land_enters_tapped(&land, &[SWAMP]));
    assert!(land_enters_tapped(&land, &[FOREST, PLAINS]));
}

/// Kishla Village: "{3}{G}, {T}: Surveil 2."
#[test]
fn kishla_village_surveils_two() {
    let s = Scenario::new()
        .battlefield(P0, &[KISHLA_VILLAGE])
        .library(P0, &[FOREST, SHOCK, OPT])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let land = s.find_on_battlefield(P0, &KISHLA_VILLAGE).unwrap();
    let index = ability_index(&s, land, "Surveil 2");
    let s = resolve_top(&activate(&s, P0, land, index, vec![], Payment::from_pool()).unwrap());
    let Some(Decision::EffectChoice {
        choice: EffectChoice::Surveil { .. },
        ..
    }) = &s.pending
    else {
        panic!("expected a surveil, got {:?}", s.pending);
    };
    let top = s.player(P0).library[0];
    let s = choose(&s, P0, vec![top]);
    assert_eq!(s.player(P0).graveyard.len(), 1);
    assert_eq!(s.player(P0).library.len(), 2);
}

/// Mistrise Village: "This land enters tapped unless you control a Mountain
/// or a Forest."
#[test]
fn mistrise_village_enters_tapped_unless_you_control_a_mountain_or_forest() {
    let land = MISTRISE_VILLAGE;
    assert!(!land_enters_tapped(&land, &[MOUNTAIN]));
    assert!(!land_enters_tapped(&land, &[FOREST]));
    assert!(land_enters_tapped(&land, &[PLAINS, SWAMP]));
}

/// Mistrise Village: "{U}, {T}: The next spell you cast this turn can't be
/// countered."
#[test]
fn mistrise_village_protects_only_the_next_spell() {
    let setup = || {
        Scenario::new()
            .battlefield(P0, &[MISTRISE_VILLAGE])
            .hand(P0, &[BEAR_CUB, BEAR_CUB])
            .mana(P0, ManaType::Blue, 1)
            .mana(P0, ManaType::Green, 4)
            .hand(P1, &[COUNTERSPELL, COUNTERSPELL])
            .mana(P1, ManaType::Blue, 4)
    };
    // Counter the next Bear Cub P0 casts with a Counterspell.
    let counter_top = |s: &GameState| {
        let bear = spell_at(s, 0);
        let s = act(s, GameAction::pass(P0));
        let s = cast(&s, P1, &COUNTERSPELL, vec![obj(bear)], Payment::from_pool());
        resolve_top(&s)
    };
    let s = setup().build();
    let land = s.find_on_battlefield(P0, &MISTRISE_VILLAGE).unwrap();
    let index = ability_index(&s, land, "can't be countered");
    // Without it, the Bear Cub is countered.
    let plain = cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool());
    let plain = counter_top(&plain);
    assert!(plain.find_in_graveyard(P0, &BEAR_CUB).is_some());
    // With it, the next spell isn't.
    let s = resolve_top(&activate(&s, P0, land, index, vec![], Payment::from_pool()).unwrap());
    let s = cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool());
    let s = counter_top(&s);
    assert_eq!(s.stack.len(), 1, "the Bear Cub is still on the stack");
    let s = resolve_top(&s);
    assert_eq!(s.find_all_on_battlefield(P0, &BEAR_CUB).len(), 1);
    // The spell after that can be countered.
    let s = cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool());
    let s = counter_top(&s);
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
}

/// Dirgur Island Dragon: cast normally it's a 4/4 flier with ward {2}.
#[test]
fn dirgur_island_dragon_is_a_flier_with_ward() {
    let s = Scenario::new()
        .hand(P0, &[DIRGUR_ISLAND_DRAGON_SKIMMING_STRIKE])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let card = s
        .find_in_hand(P0, &DIRGUR_ISLAND_DRAGON_SKIMMING_STRIKE)
        .unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    let dragon = s
        .find_on_battlefield(P0, &DIRGUR_ISLAND_DRAGON_SKIMMING_STRIKE)
        .unwrap();
    assert_eq!((s.power(dragon), s.toughness(dragon)), (Some(4), Some(4)));
    assert!(s.has_keyword(dragon, Keyword::Flying));
    assert!(
        s.abilities_of(dragon)
            .iter()
            .any(|a| matches!(a, Ability::Triggered(t) if t.text.as_deref().is_some_and(|t| t.starts_with("Ward")))),
        "ward {{2}}"
    );
}

/// Skimming Strike (the Omen): with no target it still draws a card, then
/// goes back into the library (rule 721.3d).
#[test]
fn skimming_strike_without_a_target_draws_and_is_shuffled_away() {
    let s = Scenario::new()
        .hand(P0, &[DIRGUR_ISLAND_DRAGON_SKIMMING_STRIKE])
        .library(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Blue, 2)
        .step(Step::Upkeep)
        .build();
    let card = s
        .find_in_hand(P0, &DIRGUR_ISLAND_DRAGON_SKIMMING_STRIKE)
        .unwrap();
    let s = resolve_top(&cast_omen(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).hand.len(), 1);
    assert!(s.player(P0).graveyard.is_empty());
    assert_eq!(
        s.player(P0).library.len(),
        1,
        "drew one, the omen card back in"
    );
    assert!(find_in_library(&s, P0, &DIRGUR_ISLAND_DRAGON_SKIMMING_STRIKE).is_some());
}

/// Unending Whisper: draws a card from hand for {U}; from the graveyard for
/// its harmonize cost {5}{U}, reduced by the power of a tapped creature
/// (a 5/5 takes it to {U}), and then exiled.
#[test]
fn unending_whisper_draws_and_harmonizes_from_the_graveyard() {
    let five = CardDefinition::creature(OracleId::new("test-five"), "Five Power", "{5}", &[], 5, 5);
    let s = Scenario::new()
        .hand(P0, &[UNENDING_WHISPER])
        .graveyard(P0, &[UNENDING_WHISPER])
        .permanent(P0, five)
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &UNENDING_WHISPER,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), 1, "drew a card");
    let in_graveyard = s.player(P0).graveyard.clone();
    assert_eq!(in_graveyard.len(), 2, "both copies of Unending Whisper");
    let five = s.find_on_battlefield_named(P0, "Five Power").unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            in_graveyard[0],
            vec![],
            Payment {
                alternative: Some(AlternativeCost::Harmonize),
                additional: vec![AdditionalCost::Harmonize(five)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert_eq!(s.player(P0).hand.len(), 2);
    assert!(s.object(five).unwrap().tapped);
    assert_eq!(s.player(P0).graveyard.len(), 1);
    assert_eq!(s.exile.len(), 1, "exiled as it resolved");
}

/// Answers a pending target choice, returning the error for an illegal one.
fn try_targets(s: &GameState, targets: Vec<Target>) -> Result<GameState, InvalidAction> {
    apply(
        s,
        GameAction::ChooseTargets {
            player: P0,
            targets,
        },
        &ApplyFlags::NONE,
    )
}

// ----- Marang River Regent // Coil and Catch ----------------------------------

/// Marang River Regent: a 6/7 flying Dragon; "When this creature enters,
/// return up to two other target nonland permanents to their owners'
/// hands" (not itself, not lands).
#[test]
fn marang_river_regent_returns_up_to_two_other_nonland_permanents() {
    let s = Scenario::new()
        .hand(P0, &[MARANG_RIVER_REGENT_COIL_AND_CATCH])
        .battlefield(P0, &[BEAR_CUB, FOREST])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MARANG_RIVER_REGENT_COIL_AND_CATCH,
        vec![],
        Payment::from_pool(),
    ));
    let regent = s
        .find_on_battlefield(P0, &MARANG_RIVER_REGENT_COIL_AND_CATCH)
        .unwrap();
    assert_eq!((s.power(regent), s.toughness(regent)), (Some(6), Some(7)));
    assert!(s.has_keyword(regent, Keyword::Flying));
    // A land and the Regent itself aren't legal targets.
    let bad = try_targets(&s, vec![Target::Object(forest)]);
    assert!(bad.is_err(), "a land");
    let bad = try_targets(&s, vec![Target::Object(regent)]);
    assert!(bad.is_err(), "itself");
    let s = choose_targets(&s, P0, vec![Target::Object(bear), Target::Object(lions)]);
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_hand(P1, &SAVANNAH_LIONS).is_some());
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
    assert!(
        s.find_on_battlefield(P0, &MARANG_RIVER_REGENT_COIL_AND_CATCH)
            .is_some()
    );
}

/// "Up to": no targets is fine.
#[test]
fn marang_river_regent_may_return_nothing() {
    let s = Scenario::new()
        .hand(P0, &[MARANG_RIVER_REGENT_COIL_AND_CATCH])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MARANG_RIVER_REGENT_COIL_AND_CATCH,
        vec![],
        Payment::from_pool(),
    ));
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![])
    } else {
        s
    };
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
}

/// Coil and Catch (the Omen, an instant): draw three cards, then discard a
/// card; then the card is shuffled into the library.
#[test]
fn coil_and_catch_draws_three_discards_one_and_is_shuffled_away() {
    let s = Scenario::new()
        .hand(P0, &[MARANG_RIVER_REGENT_COIL_AND_CATCH])
        .library(P0, &[FOREST, FOREST, FOREST, ISLAND])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let card = s
        .find_in_hand(P0, &MARANG_RIVER_REGENT_COIL_AND_CATCH)
        .unwrap();
    let s = resolve_top(&cast_omen(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).hand.len(), 3, "drew three");
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.player(P0).graveyard.len(), 1);
    assert!(find_in_library(&s, P0, &MARANG_RIVER_REGENT_COIL_AND_CATCH).is_some());
}

// ----- Ureni's Rebuff -----------------------------------------------------------

/// "Return target creature to its owner's hand."
#[test]
fn urenis_rebuff_returns_a_creature_and_harmonizes() {
    let five = CardDefinition::creature(OracleId::new("test-five"), "Five Power", "{5}", &[], 5, 5);
    let s = Scenario::new()
        .hand(P0, &[URENIS_REBUFF])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &URENIS_REBUFF,
        vec![Target::Object(lions)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P1, &SAVANNAH_LIONS).is_some());
    assert_eq!(s.player(P0).graveyard.len(), 1);

    // Harmonize {5}{U}: tapping a 5/5 reduces it to {U}; exiled afterwards.
    let s = Scenario::new()
        .graveyard(P0, &[URENIS_REBUFF])
        .permanent(P0, five)
        .battlefield(P1, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let card = s.player(P0).graveyard[0];
    let five = s.find_on_battlefield_named(P0, "Five Power").unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            card,
            vec![Target::Object(lions)],
            Payment {
                alternative: Some(AlternativeCost::Harmonize),
                additional: vec![AdditionalCost::Harmonize(five)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert!(s.find_in_hand(P1, &SAVANNAH_LIONS).is_some());
    assert!(s.object(five).unwrap().tapped);
    assert!(s.player(P0).graveyard.is_empty());
    assert_eq!(s.exile.len(), 1, "exiled as it resolved");
}

// ----- Winternight Stories -------------------------------------------------------

fn winternight_position(hand: &[OracleId]) -> GameState {
    Scenario::new()
        .hand(P0, &[WINTERNIGHT_STORIES])
        .hand(P0, hand)
        .library(P0, &[FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Blue, 3)
        .build()
}

/// "Draw three cards. Then discard two cards unless you discard a creature
/// card": with no creature card in hand, two cards are discarded ...
#[test]
fn winternight_stories_discards_two_without_a_creature_card() {
    let s = winternight_position(&[]);
    let s = cast(&s, P0, &WINTERNIGHT_STORIES, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    // The three drawn cards are Forests: no creature card to discard.
    let forests: Vec<_> = s.player(P0).hand.clone();
    let s = choose(&s, P0, forests[..2].to_vec());
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P0).graveyard.len(), 3, "the spell and two Forests");
}

/// ... with a creature card in hand, you may discard just it ...
#[test]
fn winternight_stories_may_discard_a_creature_card_instead_of_two() {
    let s = winternight_position(&[BEAR_CUB]);
    let s = cast(&s, P0, &WINTERNIGHT_STORIES, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let bear = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    let s = choose(&s, P0, vec![bear]);
    assert!(s.pending.is_none());
    assert_eq!(s.player(P0).hand.len(), 3, "only the creature card went");
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
}

/// ... or decline and discard two cards.
#[test]
fn winternight_stories_declining_the_creature_discards_two() {
    let s = winternight_position(&[BEAR_CUB]);
    let s = cast(&s, P0, &WINTERNIGHT_STORIES, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    // Declining to discard the creature card: an empty choice.
    let s = choose(&s, P0, vec![]);
    let hand = s.player(P0).hand.clone();
    let s = choose(&s, P0, hand[..2].to_vec());
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.player(P0).graveyard.len(), 3);
}

/// Harmonize {4}{U} from the graveyard (no creature tapped), then exiled.
#[test]
fn winternight_stories_harmonizes_from_the_graveyard() {
    let s = Scenario::new()
        .graveyard(P0, &[WINTERNIGHT_STORIES])
        .library(P0, &[FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let card = s.player(P0).graveyard[0];
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            card,
            vec![],
            Payment {
                alternative: Some(AlternativeCost::Harmonize),
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert_eq!(s.player(P0).hand.len(), 3, "drew three, pending a discard");
    let hand = s.player(P0).hand.clone();
    let s = choose(&s, P0, hand[..2].to_vec());
    assert_eq!(s.exile.len(), 1, "exiled as it left the stack");
    assert!(s.player(P0).graveyard.len() == 2);
}

/// Taigam, Master Opportunist: "Flurry — Whenever you cast your second
/// spell each turn, copy it, then exile the spell you cast with four time
/// counters on it. If it doesn't have suspend, it gains suspend." Rulings:
/// the copy keeps the original's targets, the ability exiles the original
/// before it can resolve, and the exiled card gains suspend's triggered
/// abilities: a counter comes off at each of its owner's upkeeps, and when
/// the last is removed it may be cast without paying its mana cost.
#[test]
fn taigam_copies_the_second_spell_and_suspends_the_original() {
    let s = Scenario::new()
        .battlefield(P0, &[TAIGAM_MASTER_OPPORTUNIST])
        .hand(P0, &[OPT, LIGHTNING_BOLT])
        .library(P0, &[FOREST; 10])
        .library(P1, &[FOREST; 10])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_top(&cast(&s, P0, &OPT, vec![], Payment::from_pool()));
    let s = choose(&s, P0, vec![]);
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2, "the bolt and the flurry trigger");
    let s = resolve_stack(&s);
    assert_eq!(s.player(P1).life, 17, "only the copy dealt damage");
    let bolt = exiled(&s, &LIGHTNING_BOLT);
    assert_eq!(s.object(bolt).unwrap().counter(&CounterKind::time()), 4);
    assert!(
        s.objects_matching(&ObjectFilter::suspended(), P0, None)
            .contains(&bolt)
    );
    // Four upkeeps of P0's later; the last counter offers the free cast.
    let mut s = s;
    for left in (0..4).rev() {
        let turn = s.turn.number;
        s = advance_until(&s, |s| {
            s.turn.active_player == P0 && s.turn.number > turn && !s.stack.is_empty()
        });
        s = resolve_top(&s);
        let bolt = exiled(&s, &LIGHTNING_BOLT);
        assert_eq!(s.object(bolt).unwrap().counter(&CounterKind::time()), left);
    }
    let s = resolve_top(&s);
    let bolt = exiled(&s, &LIGHTNING_BOLT);
    let s = resolve_top(&cast_from(&s, P0, bolt, vec![Target::Player(P1)], free()).unwrap());
    assert_eq!(s.player(P1).life, 14);
}
