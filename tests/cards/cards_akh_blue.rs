//! Behaviour tests for the blue Amonkhet (AKH) cards, each checked against
//! its oracle text and rulings.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Resolves everything on the stack, stopping at a pending decision.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn count_named(s: &GameState, player: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == player && o.card.name == name)
        .count()
}

fn cycle(s: &GameState, player: PlayerId, card: ObjectId) -> GameState {
    let i = ability_index(s, card, "Cycling");
    settle(&activate(s, player, card, i, vec![], Payment::from_pool()).unwrap())
}

fn embalm(s: &GameState, player: PlayerId, card: &OracleId) -> GameState {
    let id = s.find_in_graveyard(player, card).unwrap();
    let i = ability_index(s, id, "Embalm");
    settle(&activate(s, player, id, i, vec![], Payment::from_pool()).unwrap())
}

fn token_named(s: &GameState, player: PlayerId, name: &str) -> ObjectId {
    s.permanents()
        .find(|o| o.controller == player && o.card.name == name && o.card.is_token)
        .map(|o| o.id)
        .unwrap_or_else(|| panic!("no {name} token"))
}

fn stats(s: &GameState, id: ObjectId) -> (Option<i32>, Option<i32>) {
    (s.power(id), s.toughness(id))
}

// ----- Ancient Crab ------------------------------------------------------------------------

#[test]
fn ancient_crab_is_a_one_five() {
    let s = Scenario::new().battlefield(P0, &[ANCIENT_CRAB]).build();
    let id = s.find_on_battlefield(P0, &ANCIENT_CRAB).unwrap();
    assert_eq!(stats(&s, id), (Some(1), Some(5)));
}

// ----- Angler Drake ------------------------------------------------------------------------

/// Angler Drake: "When this creature enters, you may return target creature
/// to its owner's hand."
#[test]
fn angler_drake_may_bounce_a_creature() {
    for (answer, bounced) in [(1, true), (0, false)] {
        let s = Scenario::new()
            .hand(P0, &[ANGLER_DRAKE])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .mana(P0, ManaType::Blue, 6)
            .build();
        let s = resolve_top(&cast(&s, P0, &ANGLER_DRAKE, vec![], Payment::from_pool()));
        let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
        let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
        let s = option(&s, P0, answer);
        assert_eq!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some(), bounced);
        let drake = s.find_on_battlefield(P0, &ANGLER_DRAKE).unwrap();
        assert!(s.has_keyword(drake, Keyword::Flying));
    }
}

// ----- As Foretold -------------------------------------------------------------------------

fn time(n: u32) -> (CounterKind, u32) {
    (CounterKind::Named("time".into()), n)
}

/// As Foretold: a time counter each of your upkeeps.
#[test]
fn as_foretold_adds_a_time_counter_each_upkeep() {
    let s = Scenario::new()
        .battlefield(P0, &[AS_FORETOLD])
        .turn(3)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let id = s.find_on_battlefield(P0, &AS_FORETOLD).unwrap();
    let s = advance_until(&s, |s| s.turn.number == 5 && s.turn.step == Step::Draw);
    assert_eq!(s.object(id).unwrap().counter(&time(0).0), 1);
}

/// "Once each turn, you may pay {0} rather than pay the mana cost for a
/// spell you cast with mana value X or less", X = time counters.
#[test]
fn as_foretold_casts_cheap_spells_free_once_each_turn() {
    let (kind, n) = time(1);
    let s = Scenario::new()
        .battlefield(P0, &[AS_FORETOLD])
        .counters(P0, &AS_FORETOLD, kind, n)
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT, GRIZZLY_BEARS])
        .build();
    let free = || Payment {
        alternative: Some(AlternativeCost::Allowed),
        ..Payment::default()
    };
    // Mana value 2 is too much for one counter.
    assert!(try_cast(&s, P0, &GRIZZLY_BEARS, vec![], free()).is_err());
    let s = settle(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        free(),
    ));
    assert_eq!(s.player(P1).life, 17);
    // Once each turn.
    assert!(try_cast(&s, P0, &LIGHTNING_BOLT, vec![Target::Player(P1)], free()).is_err());
}

// ----- Aven Initiate -----------------------------------------------------------------------

#[test]
fn aven_initiate_flies_and_embalms() {
    let s = Scenario::new()
        .graveyard(P0, &[AVEN_INITIATE])
        .mana(P0, ManaType::Blue, 7)
        .build();
    let s = embalm(&s, P0, &AVEN_INITIATE);
    let token = token_named(&s, P0, "Aven Initiate");
    assert!(s.has_keyword(token, Keyword::Flying));
    assert_eq!(stats(&s, token), (Some(3), Some(2)));
    let c = s.characteristics(token).unwrap();
    assert!(c.has_subtype("Zombie") && c.has_subtype("Bird") && c.has_subtype("Warrior"));
    assert_eq!(c.colors, vec![Color::White]);
}

// ----- Cartouche of Knowledge --------------------------------------------------------------

#[test]
fn cartouche_of_knowledge_draws_buffs_and_gives_flying() {
    let s = Scenario::new()
        .hand(P0, &[CARTOUCHE_OF_KNOWLEDGE])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &CARTOUCHE_OF_KNOWLEDGE,
            vec![Target::Object(lions)],
            Payment::from_pool()
        )
        .is_err()
    );
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &CARTOUCHE_OF_KNOWLEDGE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert_eq!(stats(&s, bears), (Some(3), Some(3)));
    assert!(s.has_keyword(bears, Keyword::Flying));
    let aura = s.find_on_battlefield(P0, &CARTOUCHE_OF_KNOWLEDGE).unwrap();
    assert!(s.characteristics(aura).unwrap().has_subtype("Cartouche"));
}

// ----- Censor ------------------------------------------------------------------------------

/// Censor: "Counter target spell unless its controller pays {1}."
#[test]
fn censor_counters_unless_the_controller_pays() {
    for pays in [false, true] {
        let s = Scenario::new()
            .active_player(P1)
            .hand(P0, &[CENSOR])
            .hand(P1, &[LIGHTNING_BOLT])
            .mana(P0, ManaType::Blue, 2)
            .mana(P1, ManaType::Red, 2)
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
            &CENSOR,
            vec![Target::Object(bolt)],
            Payment::from_pool(),
        );
        let s = resolve_top(&s);
        let s = pay(&s, P1, pays.then(Payment::from_pool));
        let s = settle(&s);
        assert_eq!(s.player(P0).life, if pays { 17 } else { 20 });
    }
}

#[test]
fn censor_cycles() {
    let s = Scenario::new()
        .hand(P0, &[CENSOR])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let card = s.find_in_hand(P0, &CENSOR).unwrap();
    let s = cycle(&s, P0, card);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

// ----- Compelling Argument -----------------------------------------------------------------

#[test]
fn compelling_argument_mills_five() {
    let s = Scenario::new()
        .hand(P0, &[COMPELLING_ARGUMENT])
        .unknown_library(P1, 8)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &COMPELLING_ARGUMENT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).graveyard.len(), 5);
    assert_eq!(s.player(P1).library.len(), 3);
}

#[test]
fn compelling_argument_cycles() {
    let s = Scenario::new()
        .hand(P0, &[COMPELLING_ARGUMENT])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let card = s.find_in_hand(P0, &COMPELLING_ARGUMENT).unwrap();
    let s = cycle(&s, P0, card);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

// ----- Cryptic Serpent ---------------------------------------------------------------------

/// Cryptic Serpent: costs {1} less for each instant and sorcery card in
/// your graveyard, but never less than {U}{U}.
#[test]
fn cryptic_serpent_costs_less_for_spells_in_the_graveyard() {
    let build = |yard: &[OracleId], blue: u32| {
        Scenario::new()
            .hand(P0, &[CRYPTIC_SERPENT])
            .graveyard(P0, yard)
            .graveyard(P0, &[GRIZZLY_BEARS])
            .mana(P0, ManaType::Blue, blue)
            .build()
    };
    let two = [LIGHTNING_BOLT, MURDER];
    assert!(
        try_cast(
            &build(&two, 4),
            P0,
            &CRYPTIC_SERPENT,
            vec![],
            Payment::from_pool()
        )
        .is_err()
    );
    assert!(
        try_cast(
            &build(&two, 5),
            P0,
            &CRYPTIC_SERPENT,
            vec![],
            Payment::from_pool()
        )
        .is_ok()
    );
    let many = [
        LIGHTNING_BOLT,
        MURDER,
        LIGHTNING_BOLT,
        MURDER,
        LIGHTNING_BOLT,
        MURDER,
        LIGHTNING_BOLT,
    ];
    assert!(
        try_cast(
            &build(&many, 1),
            P0,
            &CRYPTIC_SERPENT,
            vec![],
            Payment::from_pool()
        )
        .is_err()
    );
    assert!(
        try_cast(
            &build(&many, 2),
            P0,
            &CRYPTIC_SERPENT,
            vec![],
            Payment::from_pool()
        )
        .is_ok()
    );
}

// ----- Curator of Mysteries ----------------------------------------------------------------

/// Curator of Mysteries: "Whenever you cycle or discard another card, scry 1."
#[test]
fn curator_of_mysteries_scries_when_you_cycle() {
    let s = Scenario::new()
        .battlefield(P0, &[CURATOR_OF_MYSTERIES])
        .hand(P0, &[WINGED_SHEPHERD])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::White, 1)
        .build();
    let curator = s.find_on_battlefield(P0, &CURATOR_OF_MYSTERIES).unwrap();
    assert!(s.has_keyword(curator, Keyword::Flying));
    let card = s.find_in_hand(P0, &WINGED_SHEPHERD).unwrap();
    let i = ability_index(&s, card, "Cycling");
    let s = activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.stack.len(), 2, "the cycling ability and the trigger");
    let s = resolve_top(&s);
    assert!(
        matches!(
            s.pending,
            Some(Decision::EffectChoice {
                choice: EffectChoice::Scry { .. },
                ..
            })
        ),
        "{:?}",
        s.pending
    );
}

#[test]
fn curator_of_mysteries_cycles_itself_without_triggering() {
    let s = Scenario::new()
        .hand(P0, &[CURATOR_OF_MYSTERIES])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let card = s.find_in_hand(P0, &CURATOR_OF_MYSTERIES).unwrap();
    let s = cycle(&s, P0, card);
    assert!(s.pending.is_none());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

// ----- Decision Paralysis ------------------------------------------------------------------

/// Decision Paralysis: tap up to two target creatures; they don't untap
/// during their controller's next untap step.
#[test]
fn decision_paralysis_taps_and_freezes_up_to_two() {
    let s = Scenario::new()
        .hand(P0, &[DECISION_PARALYSIS])
        .battlefield(P1, &[GRIZZLY_BEARS, SAVANNAH_LIONS, BEAR_CUB])
        .mana(P0, ManaType::Blue, 4)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &DECISION_PARALYSIS,
            vec![
                Target::Object(bears),
                Target::Object(lions),
                Target::Object(cub)
            ],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = settle(&cast(
        &s,
        P0,
        &DECISION_PARALYSIS,
        vec![Target::Object(bears), Target::Object(lions)],
        Payment::from_pool(),
    ));
    assert!(s.object(bears).unwrap().tapped && s.object(lions).unwrap().tapped);
    assert!(!s.object(cub).unwrap().tapped);
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Draw);
    assert!(s.object(bears).unwrap().tapped, "doesn't untap");
    let s = advance_until(&s, |s| s.turn.number == 4 && s.turn.step == Step::Draw);
    assert!(!s.object(bears).unwrap().tapped, "untaps the turn after");
}

// ----- Drake Haven -------------------------------------------------------------------------

/// Drake Haven: "Whenever you cycle or discard a card, you may pay {1}. If
/// you do, create a 2/2 blue Drake creature token with flying."
#[test]
fn drake_haven_makes_a_drake_when_you_pay() {
    for pays in [true, false] {
        let s = Scenario::new()
            .battlefield(P0, &[DRAKE_HAVEN])
            .hand(P0, &[WINGED_SHEPHERD])
            .unknown_library(P0, 5)
            .mana(P0, ManaType::White, 1)
            .mana(P0, ManaType::Blue, 1)
            .build();
        let card = s.find_in_hand(P0, &WINGED_SHEPHERD).unwrap();
        let i = ability_index(&s, card, "Cycling");
        let s = activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap();
        let s = resolve_top(&s);
        let s = pay(&s, P0, pays.then(Payment::from_pool));
        let s = settle(&s);
        assert_eq!(count_named(&s, P0, "Drake Token"), usize::from(pays));
        if pays {
            let drake = token_named(&s, P0, "Drake Token");
            assert_eq!(stats(&s, drake), (Some(2), Some(2)));
            assert!(s.has_keyword(drake, Keyword::Flying));
        }
    }
}

// ----- Floodwaters -------------------------------------------------------------------------

#[test]
fn floodwaters_returns_up_to_two_creatures() {
    let s = Scenario::new()
        .hand(P0, &[FLOODWATERS])
        .battlefield(P1, &[GRIZZLY_BEARS, SAVANNAH_LIONS, BEAR_CUB])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &FLOODWATERS,
        vec![Target::Object(bears), Target::Object(lions)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_hand(P1, &SAVANNAH_LIONS).is_some());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
}

#[test]
fn floodwaters_cycles() {
    let s = Scenario::new()
        .hand(P0, &[FLOODWATERS])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let card = s.find_in_hand(P0, &FLOODWATERS).unwrap();
    let s = cycle(&s, P0, card);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

// ----- Galestrike --------------------------------------------------------------------------

/// Galestrike: "Return target tapped creature to its owner's hand. Draw a card."
#[test]
fn galestrike_bounces_a_tapped_creature_and_draws() {
    let s = Scenario::new()
        .hand(P0, &[GALESTRIKE])
        .battlefield_tapped(P1, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &GALESTRIKE,
            vec![Target::Object(lions)],
            Payment::from_pool()
        )
        .is_err()
    );
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &GALESTRIKE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

// ----- Glyph Keeper ------------------------------------------------------------------------

/// Glyph Keeper: the first spell or ability each turn that targets it is
/// countered; later ones aren't.
#[test]
fn glyph_keeper_counters_only_the_first_targeting_each_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[GLYPH_KEEPER])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let keeper = s.find_on_battlefield(P0, &GLYPH_KEEPER).unwrap();
    assert!(s.has_keyword(keeper, Keyword::Flying));
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(keeper)],
        Payment::from_pool(),
    );
    let s = settle(&s);
    assert!(
        s.find_on_battlefield(P0, &GLYPH_KEEPER).is_some(),
        "countered"
    );
    assert_eq!(s.object(keeper).unwrap().damage, 0);
    let s = settle(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(keeper)],
        Payment::from_pool(),
    ));
    assert!(
        s.find_on_battlefield(P0, &GLYPH_KEEPER).is_none(),
        "not first"
    );
}

#[test]
fn glyph_keeper_embalm_token_is_a_white_zombie_sphinx() {
    let s = Scenario::new()
        .graveyard(P0, &[GLYPH_KEEPER])
        .mana(P0, ManaType::Blue, 7)
        .build();
    let s = embalm(&s, P0, &GLYPH_KEEPER);
    let token = token_named(&s, P0, "Glyph Keeper");
    let c = s.characteristics(token).unwrap();
    assert!(c.has_subtype("Zombie") && c.has_subtype("Sphinx"));
    assert_eq!(c.colors, vec![Color::White]);
    assert!(s.has_keyword(token, Keyword::Flying));
}

// ----- Hekma Sentinels ---------------------------------------------------------------------

#[test]
fn hekma_sentinels_grows_when_you_cycle_or_discard() {
    let s = Scenario::new()
        .battlefield(P0, &[HEKMA_SENTINELS])
        .hand(P0, &[WINGED_SHEPHERD])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::White, 1)
        .build();
    let sentinels = s.find_on_battlefield(P0, &HEKMA_SENTINELS).unwrap();
    let card = s.find_in_hand(P0, &WINGED_SHEPHERD).unwrap();
    let s = cycle(&s, P0, card);
    assert_eq!(stats(&s, sentinels), (Some(3), Some(4)));
}

// ----- Hieroglyphic Illumination -----------------------------------------------------------

#[test]
fn hieroglyphic_illumination_draws_two_and_cycles() {
    let s = Scenario::new()
        .hand(P0, &[HIEROGLYPHIC_ILLUMINATION])
        .library(P0, &[FOREST, MOUNTAIN])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &HIEROGLYPHIC_ILLUMINATION,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), 2);
    let s = Scenario::new()
        .hand(P0, &[HIEROGLYPHIC_ILLUMINATION])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let card = s.find_in_hand(P0, &HIEROGLYPHIC_ILLUMINATION).unwrap();
    let s = cycle(&s, P0, card);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

// ----- Illusory Wrappings ------------------------------------------------------------------

/// Illusory Wrappings: base power and toughness 0/2; counters and pumps
/// still apply.
#[test]
fn illusory_wrappings_sets_base_power_and_toughness() {
    let s = Scenario::new()
        .attached(P0, &ILLUSORY_WRAPPINGS, P1, &SERRA_ANGEL)
        .battlefield(P1, &[SERRA_ANGEL])
        .counters(P1, &SERRA_ANGEL, CounterKind::PlusOnePlusOne, 1)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    assert_eq!(stats(&s, angel), (Some(1), Some(3)));
    assert!(s.has_keyword(angel, Keyword::Flying), "abilities stay");
}

// ----- Kefnet the Mindful ------------------------------------------------------------------

#[test]
fn kefnet_needs_seven_cards_in_hand_to_attack_or_block() {
    let declare = |hand: usize| {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[KEFNET_THE_MINDFUL])
            .unknown_hand(P0, hand)
            .build();
        let kefnet = s.find_on_battlefield(P0, &KEFNET_THE_MINDFUL).unwrap();
        assert!(s.has_keyword(kefnet, Keyword::Flying));
        assert!(s.has_keyword(kefnet, Keyword::Indestructible));
        apply(
            &s,
            GameAction::declare_attackers(
                P0,
                vec![AttackDeclaration {
                    attacker: kefnet,
                    target: AttackTarget::Player(P1),
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
        .is_ok()
    };
    assert!(!declare(6));
    assert!(declare(7));
}

/// "{3}{U}: Draw a card, then you may return a land you control to its
/// owner's hand."
#[test]
fn kefnet_draws_and_may_return_a_land() {
    let s = Scenario::new()
        .battlefield(P0, &[KEFNET_THE_MINDFUL, FOREST])
        .library(P0, &[MOUNTAIN])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let kefnet = s.find_on_battlefield(P0, &KEFNET_THE_MINDFUL).unwrap();
    let i = ability_index(&s, kefnet, "Draw a card");
    let s = settle(&activate(&s, P0, kefnet, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_hand(P0, &MOUNTAIN).is_some());
    let s = option(&s, P0, 1);
    // The only land is chosen without asking.
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

// ----- Labyrinth Guardian ------------------------------------------------------------------

/// Labyrinth Guardian: "When this creature becomes the target of a spell,
/// sacrifice it." A targeting ability doesn't.
#[test]
fn labyrinth_guardian_is_sacrificed_when_a_spell_targets_it() {
    let s = Scenario::new()
        .battlefield(P0, &[LABYRINTH_GUARDIAN])
        .hand(P0, &[GIANT_GROWTH])
        .mana(P0, ManaType::Green, 1)
        .build();
    let guardian = s.find_on_battlefield(P0, &LABYRINTH_GUARDIAN).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &GIANT_GROWTH,
        vec![Target::Object(guardian)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &LABYRINTH_GUARDIAN).is_some());

    let s = Scenario::new()
        .battlefield(P0, &[LABYRINTH_GUARDIAN])
        .battlefield(P1, &[FAN_BEARER])
        .mana(P1, ManaType::Colorless, 2)
        .active_player(P1)
        .build();
    let guardian = s.find_on_battlefield(P0, &LABYRINTH_GUARDIAN).unwrap();
    let fan = s.find_on_battlefield(P1, &FAN_BEARER).unwrap();
    let i = ability_index(&s, fan, "Tap target creature");
    let s = settle(
        &activate(
            &s,
            P1,
            fan,
            i,
            vec![Target::Object(guardian)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P0, &LABYRINTH_GUARDIAN).is_some());
}

#[test]
fn labyrinth_guardian_embalm_token() {
    let s = Scenario::new()
        .graveyard(P0, &[LABYRINTH_GUARDIAN])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = embalm(&s, P0, &LABYRINTH_GUARDIAN);
    let token = token_named(&s, P0, "Labyrinth Guardian");
    let c = s.characteristics(token).unwrap();
    assert!(c.has_subtype("Zombie") && c.has_subtype("Illusion") && c.has_subtype("Warrior"));
}

// ----- Lay Claim ---------------------------------------------------------------------------

#[test]
fn lay_claim_steals_any_permanent_and_cycles() {
    let s = Scenario::new()
        .hand(P0, &[LAY_CLAIM])
        .battlefield(P1, &[GRIZZLY_BEARS, FOREST])
        .mana(P0, ManaType::Blue, 7)
        .build();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &LAY_CLAIM,
        vec![Target::Object(forest)],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(forest).unwrap().controller, P0);
    let s = Scenario::new()
        .hand(P0, &[LAY_CLAIM])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let card = s.find_in_hand(P0, &LAY_CLAIM).unwrap();
    let s = cycle(&s, P0, card);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

// ----- Naga Oracle -------------------------------------------------------------------------

#[test]
fn naga_oracle_surveils_three() {
    let s = Scenario::new()
        .hand(P0, &[NAGA_ORACLE])
        .unknown_library(P0, 6)
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = resolve_top(&cast(&s, P0, &NAGA_ORACLE, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    assert!(
        matches!(
            s.pending,
            Some(Decision::EffectChoice {
                choice: EffectChoice::Surveil { .. },
                ..
            })
        ),
        "{:?}",
        s.pending
    );
}

// ----- Open into Wonder --------------------------------------------------------------------

/// Open into Wonder: X target creatures can't be blocked this turn and
/// "whenever this creature deals combat damage to a player, draw a card".
#[test]
fn open_into_wonder_makes_x_creatures_unblockable_and_draws() {
    let s = Scenario::new()
        .hand(P0, &[OPEN_INTO_WONDER])
        .battlefield(P0, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
        .battlefield(P1, &[BEAR_CUB])
        .unknown_library(P0, 10)
        .mana(P0, ManaType::Blue, 4)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    // X is 2: one target isn't enough.
    assert!(
        apply(
            &s,
            GameAction::cast(P0, s.find_in_hand(P0, &OPEN_INTO_WONDER).unwrap())
                .targets(vec![Target::Object(bears)])
                .x(2)
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = settle(&cast_x(
        &s,
        P0,
        &OPEN_INTO_WONDER,
        vec![Target::Object(bears), Target::Object(lions)],
        2,
        Payment::from_pool(),
    ));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bears, lions], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: cub,
                    attacker: bears
                }]
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_err(),
        "can't be blocked"
    );
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    let s = settle(&s);
    assert_eq!(s.player(P0).hand.len(), 2, "one card per creature");
    assert_eq!(s.player(P1).life, 16);
}

// ----- Pull from Tomorrow ------------------------------------------------------------------

#[test]
fn pull_from_tomorrow_draws_x_then_discards_one() {
    let s = Scenario::new()
        .hand(P0, &[PULL_FROM_TOMORROW])
        .library(P0, &[FOREST, MOUNTAIN, FOREST])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let s = cast_x(&s, P0, &PULL_FROM_TOMORROW, vec![], 3, Payment::from_pool());
    let s = settle(&s);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Discard { .. },
            ..
        })
    ));
    let card = s.player(P0).hand[0];
    let s = choose(&s, P0, vec![card]);
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.player(P0).graveyard.len(), 2, "the spell and one discard");
}

// ----- River Serpent -----------------------------------------------------------------------

#[test]
fn river_serpent_attacks_only_with_five_cards_in_the_graveyard() {
    let declare = |yard: usize| {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[RIVER_SERPENT])
            .graveyard(P0, &vec![FOREST; yard])
            .build();
        let serpent = s.find_on_battlefield(P0, &RIVER_SERPENT).unwrap();
        apply(
            &s,
            GameAction::declare_attackers(
                P0,
                vec![AttackDeclaration {
                    attacker: serpent,
                    target: AttackTarget::Player(P1),
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
        .is_ok()
    };
    assert!(!declare(4));
    assert!(declare(5));
}

#[test]
fn river_serpent_cycles() {
    let s = Scenario::new()
        .hand(P0, &[RIVER_SERPENT])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let card = s.find_in_hand(P0, &RIVER_SERPENT).unwrap();
    let s = cycle(&s, P0, card);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

// ----- Sacred Excavation -------------------------------------------------------------------

#[test]
fn sacred_excavation_returns_up_to_two_cards_with_cycling() {
    let s = Scenario::new()
        .hand(P0, &[SACRED_EXCAVATION])
        .graveyard(P0, &[WINGED_SHEPHERD, CENSOR, GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &SACRED_EXCAVATION,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let a = s.find_in_graveyard(P0, &WINGED_SHEPHERD).unwrap();
    let b = s.find_in_graveyard(P0, &CENSOR).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &SACRED_EXCAVATION,
        vec![Target::Object(a), Target::Object(b)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P0, &WINGED_SHEPHERD).is_some());
    assert!(s.find_in_hand(P0, &CENSOR).is_some());
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

// ----- Scribe of the Mindful ---------------------------------------------------------------

#[test]
fn scribe_of_the_mindful_returns_an_instant_or_sorcery() {
    let s = Scenario::new()
        .battlefield(P0, &[SCRIBE_OF_THE_MINDFUL])
        .graveyard(P0, &[LIGHTNING_BOLT, GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let scribe = s.find_on_battlefield(P0, &SCRIBE_OF_THE_MINDFUL).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let i = ability_index(&s, scribe, "Sacrifice this creature");
    assert!(
        activate(
            &s,
            P0,
            scribe,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = settle(
        &activate(
            &s,
            P0,
            scribe,
            i,
            vec![Target::Object(bolt)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_in_hand(P0, &LIGHTNING_BOLT).is_some());
    assert!(s.find_in_graveyard(P0, &SCRIBE_OF_THE_MINDFUL).is_some());
}

// ----- Seeker of Insight -------------------------------------------------------------------

/// Seeker of Insight: "{T}: Draw a card, then discard a card. Activate only
/// if you've cast a noncreature spell this turn."
#[test]
fn seeker_of_insight_loots_after_a_noncreature_spell() {
    let build = |spell: OracleId| {
        Scenario::new()
            .battlefield(P0, &[SEEKER_OF_INSIGHT])
            .hand(P0, &[spell])
            .library(P0, &[FOREST])
            .mana(P0, ManaType::Red, 1)
            .mana(P0, ManaType::Green, 2)
            .build()
    };
    let s = build(GRIZZLY_BEARS);
    let seeker = s.find_on_battlefield(P0, &SEEKER_OF_INSIGHT).unwrap();
    let i = ability_index(&s, seeker, "Draw a card");
    assert!(activate(&s, P0, seeker, i, vec![], Payment::default()).is_err());
    let s = settle(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert!(
        activate(&s, P0, seeker, i, vec![], Payment::default()).is_err(),
        "a creature spell doesn't count"
    );

    let s = build(LIGHTNING_BOLT);
    let seeker = s.find_on_battlefield(P0, &SEEKER_OF_INSIGHT).unwrap();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    // The spell may still be on the stack (ruling).
    let s = settle(&activate(&s, P0, seeker, i, vec![], Payment::default()).unwrap());
    let s = if s.pending.is_some() {
        let card = s.player(P0).hand[0];
        choose(&s, P0, vec![card])
    } else {
        s
    };
    assert_eq!(s.player(P0).graveyard.len(), 2, "the Bolt and one discard");
}

// ----- Shimmerscale Drake ------------------------------------------------------------------

#[test]
fn shimmerscale_drake_flies_and_cycles() {
    let s = Scenario::new()
        .battlefield(P0, &[SHIMMERSCALE_DRAKE])
        .build();
    let id = s.find_on_battlefield(P0, &SHIMMERSCALE_DRAKE).unwrap();
    assert!(s.has_keyword(id, Keyword::Flying));
    let s = Scenario::new()
        .hand(P0, &[SHIMMERSCALE_DRAKE])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let card = s.find_in_hand(P0, &SHIMMERSCALE_DRAKE).unwrap();
    let s = cycle(&s, P0, card);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

// ----- Slither Blade -----------------------------------------------------------------------

#[test]
fn slither_blade_cant_be_blocked() {
    let s = Scenario::new()
        .battlefield(P0, &[SLITHER_BLADE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let blade = s.find_on_battlefield(P0, &SLITHER_BLADE).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[blade], P1);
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
                    attacker: blade
                }]
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

// ----- Tah-Crop Skirmisher -----------------------------------------------------------------

#[test]
fn tah_crop_skirmisher_embalms() {
    let s = Scenario::new()
        .graveyard(P0, &[TAH_CROP_SKIRMISHER])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = embalm(&s, P0, &TAH_CROP_SKIRMISHER);
    let token = token_named(&s, P0, "Tah-Crop Skirmisher");
    assert_eq!(stats(&s, token), (Some(2), Some(1)));
    let c = s.characteristics(token).unwrap();
    assert!(c.has_subtype("Zombie") && c.has_subtype("Snake") && c.has_subtype("Warrior"));
}

// ----- Trial of Knowledge ------------------------------------------------------------------

#[test]
fn trial_of_knowledge_draws_three_discards_one() {
    let s = Scenario::new()
        .hand(P0, &[TRIAL_OF_KNOWLEDGE])
        .library(P0, &[FOREST, MOUNTAIN, FOREST])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TRIAL_OF_KNOWLEDGE,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Discard { .. },
            ..
        })
    ));
    let card = s.player(P0).hand[0];
    let s = choose(&s, P0, vec![card]);
    assert_eq!(s.player(P0).hand.len(), 2);
}

#[test]
fn trial_of_knowledge_returns_when_your_cartouche_enters() {
    let s = Scenario::new()
        .battlefield(P0, &[TRIAL_OF_KNOWLEDGE, BEAR_CUB])
        .hand(P0, &[CARTOUCHE_OF_SOLIDARITY])
        .mana(P0, ManaType::White, 1)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &CARTOUCHE_OF_SOLIDARITY,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P0, &TRIAL_OF_KNOWLEDGE).is_some());
}

// ----- Vizier of Tumbling Sands ------------------------------------------------------------

#[test]
fn vizier_of_tumbling_sands_untaps_another_permanent() {
    let s = Scenario::new()
        .battlefield(P0, &[VIZIER_OF_TUMBLING_SANDS])
        .battlefield_tapped(P0, &[FOREST])
        .build();
    let vizier = s
        .find_on_battlefield(P0, &VIZIER_OF_TUMBLING_SANDS)
        .unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let i = ability_index(&s, vizier, "Untap another");
    assert!(
        activate(
            &s,
            P0,
            vizier,
            i,
            vec![Target::Object(vizier)],
            Payment::default()
        )
        .is_err()
    );
    let s = settle(
        &activate(
            &s,
            P0,
            vizier,
            i,
            vec![Target::Object(forest)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(!s.object(forest).unwrap().tapped);
}

/// "When you cycle this card, untap target permanent."
#[test]
fn vizier_of_tumbling_sands_cycling_untaps_a_permanent() {
    let s = Scenario::new()
        .hand(P0, &[VIZIER_OF_TUMBLING_SANDS])
        .battlefield_tapped(P0, &[FOREST])
        .library(P0, &[MOUNTAIN])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let card = s.find_in_hand(P0, &VIZIER_OF_TUMBLING_SANDS).unwrap();
    let i = ability_index(&s, card, "Cycling");
    let s = activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap();
    let s = choose_targets(&s, P0, vec![Target::Object(forest)]);
    let s = settle(&s);
    assert!(!s.object(forest).unwrap().tapped);
    assert!(s.find_in_hand(P0, &MOUNTAIN).is_some());
}

// ----- Winds of Rebuke ---------------------------------------------------------------------

#[test]
fn winds_of_rebuke_bounces_a_nonland_and_mills_each_player() {
    let s = Scenario::new()
        .hand(P0, &[WINDS_OF_REBUKE])
        .battlefield(P1, &[GRIZZLY_BEARS, FOREST])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &WINDS_OF_REBUKE,
            vec![Target::Object(forest)],
            Payment::from_pool()
        )
        .is_err()
    );
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &WINDS_OF_REBUKE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.player(P0).library.len(), 3);
    assert_eq!(s.player(P1).library.len(), 3);
}

// ----- Zenith Seeker -----------------------------------------------------------------------

#[test]
fn zenith_seeker_gives_flying_when_you_cycle_or_discard() {
    let s = Scenario::new()
        .battlefield(P0, &[ZENITH_SEEKER, GRIZZLY_BEARS])
        .hand(P0, &[WINGED_SHEPHERD])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::White, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let card = s.find_in_hand(P0, &WINGED_SHEPHERD).unwrap();
    let i = ability_index(&s, card, "Cycling");
    let s = activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap();
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    let s = settle(&s);
    assert!(s.has_keyword(bears, Keyword::Flying));
}

/// Commit puts a nonland permanent second from the top of its owner's
/// library; Memory (aftermath) has each player shuffle their hand and
/// graveyard into their library and draw seven.
#[test]
fn commit_memory_tucks_then_wheels() {
    let s = Scenario::new()
        .hand(P0, &[COMMIT_MEMORY])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .unknown_library(P0, 10)
        .unknown_library(P1, 8)
        .mana(P0, ManaType::Blue, 10)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast_first_half(
        &s,
        P0,
        &COMMIT_MEMORY,
        vec![Target::Object(bears)],
    ));
    assert_eq!(
        find_in_library(&s, P1, &GRIZZLY_BEARS),
        Some(s.player(P1).library[1])
    );
    let s = resolve_top(&cast_aftermath(&s, P0, &COMMIT_MEMORY, vec![], 0));
    assert_eq!(s.player(P0).hand.len(), 7);
    assert_eq!(s.player(P1).hand.len(), 7);
    assert!(s.player(P0).graveyard.is_empty());
    exiled(&s, &COMMIT_MEMORY);
}

/// Vizier of Many Faces: cast, it enters as a copy of a creature; embalmed,
/// the copy is also white, has no mana cost and is a Zombie (702.128b).
#[test]
fn vizier_of_many_faces_copies_and_embalmed_copies_as_a_white_zombie() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[VIZIER_OF_MANY_FACES])
        .graveyard(P0, &[VIZIER_OF_MANY_FACES])
        .mana(P0, ManaType::Blue, 9)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &VIZIER_OF_MANY_FACES,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose(&s, P0, vec![bears]);
    let copy = *s.battlefield.last().unwrap();
    let c = s.characteristics(copy).unwrap();
    assert_eq!(c.name, "Grizzly Bears");
    assert_eq!(c.colors, vec![Color::Green]);
    let s = activate_from_graveyard(
        &s,
        P0,
        &VIZIER_OF_MANY_FACES,
        "Embalm",
        Payment::from_pool(),
    );
    let s = choose(&s, P0, vec![bears]);
    let token = *s.battlefield.last().unwrap();
    let c = s.characteristics(token).unwrap();
    assert!(c.is_token);
    assert_eq!(c.name, "Grizzly Bears");
    assert_eq!(c.colors, vec![Color::White]);
    assert_eq!(c.mana_cost, None);
    assert!(c.has_subtype("Zombie") && c.has_subtype("Bear"));
}

/// New Perspectives: entering, it draws three; with seven or more cards in
/// hand, cycling costs {0} instead (the card is still discarded).
#[test]
fn new_perspectives_draws_three_then_cycles_for_free() {
    let s = Scenario::new()
        .hand(
            P0,
            &[NEW_PERSPECTIVES, LONELY_SANDBAR, FOREST, FOREST, FOREST],
        )
        .unknown_library(P0, 10)
        .mana(P0, ManaType::Blue, 6)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &NEW_PERSPECTIVES,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(s.player(P0).hand.len(), 7);
    let card = s.find_in_hand(P0, &LONELY_SANDBAR).unwrap();
    let i = ability_index(&s, card, "cycling");
    let free = Payment {
        alternative: Some(AlternativeCost::Allowed),
        ..Payment::default()
    };
    let s = resolve_top(&activate(&s, P0, card, i, vec![], free.clone()).unwrap());
    assert!(s.find_in_graveyard(P0, &LONELY_SANDBAR).is_some());
    assert_eq!(s.player(P0).hand.len(), 7);
}

/// New Perspectives: with fewer than seven cards in hand, no free cycling.
#[test]
fn new_perspectives_needs_seven_cards() {
    let s = Scenario::new()
        .battlefield(P0, &[NEW_PERSPECTIVES])
        .hand(P0, &[LONELY_SANDBAR])
        .unknown_library(P0, 5)
        .build();
    let card = s.find_in_hand(P0, &LONELY_SANDBAR).unwrap();
    let i = ability_index(&s, card, "cycling");
    let free = Payment {
        alternative: Some(AlternativeCost::Allowed),
        ..Payment::default()
    };
    assert!(activate(&s, P0, card, i, vec![], free).is_err());
}
