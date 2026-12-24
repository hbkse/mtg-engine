//! Behaviour tests for the blue Reality Fracture cards, each checked against
//! its oracle text (quoted in its file in the card store, `crates/cards/sets/`).

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::stack::StackSource;
use mtg_engine::*;

fn stun() -> CounterKind {
    CounterKind::Named("stun".into())
}

fn stuns(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&stun())
}

fn loyalty(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::Loyalty)
}

fn hand(s: &GameState, p: PlayerId) -> usize {
    s.player(p).hand.len()
}

fn jace_tokens(s: &GameState, p: PlayerId) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == p && o.card.is_token && o.card.name == "Jace Token")
        .map(|o| o.id)
        .collect()
}

fn tokens_named(s: &GameState, p: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == p && o.card.is_token && o.card.name == name)
        .map(|o| o.id)
        .collect()
}

fn pt(s: &GameState, id: ObjectId) -> (Option<i32>, Option<i32>) {
    (s.power(id), s.toughness(id))
}

fn gy(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    *s.player(p)
        .graveyard
        .iter()
        .find(|id| s.object(**id).unwrap().card.oracle_id.as_ref() == Some(card))
        .unwrap_or_else(|| panic!("{card} not in {p}'s graveyard"))
}

/// The spell on the stack with this name.
fn on_stack(s: &GameState, name: &str) -> Option<ObjectId> {
    s.stack.iter().find_map(|e| match e.source {
        StackSource::Spell(id) if s.object(id).is_some_and(|o| o.card.name == name) => Some(id),
        _ => None,
    })
}

// ----- Empower Jace (rule 701.71a) -----------------------------------------

#[test]
fn mindseeker_oculus_creates_a_jace_token_with_four_loyalty() {
    let s = Scenario::new()
        .hand(P0, &[MINDSEEKER_OCULUS])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MINDSEEKER_OCULUS,
        vec![],
        Payment::from_pool(),
    ));
    let oculus = s.find_on_battlefield(P0, &MINDSEEKER_OCULUS).unwrap();
    assert_eq!(pt(&s, oculus), (Some(2), Some(1)));
    let s = resolve_top(&s);
    let jaces = jace_tokens(&s, P0);
    assert_eq!(jaces.len(), 1, "a Jace token was created");
    let jace = s.object(jaces[0]).unwrap();
    assert_eq!(jace.card.colors, vec![Color::Blue]);
    assert!(jace.card.subtypes.contains(&"Jace".to_string()));
    assert_eq!(loyalty(&s, jaces[0]), 4);
}

#[test]
fn empower_jace_adds_to_an_existing_jace_token() {
    let s = Scenario::new()
        .hand(P0, &[PROTEGES_AWAKENING, MINDSEEKER_OCULUS])
        .mana(P0, ManaType::Blue, 7)
        .library(P0, &[ISLAND; 3])
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &MINDSEEKER_OCULUS,
        vec![],
        Payment::from_pool(),
    )));
    let before = hand(&s, P0);
    let s = resolve_top(&cast(
        &s,
        P0,
        &PROTEGES_AWAKENING,
        vec![],
        Payment::from_pool(),
    ));
    let jaces = jace_tokens(&s, P0);
    assert_eq!(jaces.len(), 1, "no second token");
    assert_eq!(loyalty(&s, jaces[0]), 10, "4 + 6");
    assert_eq!(
        hand(&s, P0),
        before - 1 + 1,
        "Protege's Awakening draws a card"
    );
}

#[test]
fn jace_token_loyalty_abilities_surveil_and_draw() {
    let s = Scenario::new()
        .hand(P0, &[PROTEGES_AWAKENING])
        .mana(P0, ManaType::Blue, 4)
        .library(P0, &[ISLAND; 5])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PROTEGES_AWAKENING,
        vec![],
        Payment::from_pool(),
    ));
    let jace = jace_tokens(&s, P0)[0];
    assert_eq!(loyalty(&s, jace), 6);
    // [−3]: Draw a card.
    let before = hand(&s, P0);
    let drawn = resolve_top(&activate(&s, P0, jace, 1, vec![], Payment::from_pool()).unwrap());
    assert_eq!(hand(&drawn, P0), before + 1);
    assert_eq!(loyalty(&drawn, jace), 3);
    // [−1]: Surveil 1.
    let surveil = resolve_top(&activate(&s, P0, jace, 0, vec![], Payment::from_pool()).unwrap());
    assert!(matches!(
        surveil.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Surveil { .. },
            ..
        })
    ));
    assert_eq!(loyalty(&surveil, jace), 5);
}

// ----- Countersculpt --------------------------------------------------------

#[test]
fn countersculpt_counters_and_empowers_jace_paying_one_or_beholding() {
    let s = Scenario::new()
        .hand(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 2)
        .hand(P1, &[COUNTERSCULPT, COUNTERSCULPT])
        .mana(P1, ManaType::Blue, 5)
        .build();
    let s = cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool());
    let bear = spell_at(&s, 0);
    let s = apply(&s, GameAction::pass(P0), &ApplyFlags::NONE).unwrap();
    // Nothing to behold: the {1} is paid instead.
    let s = cast(
        &s,
        P1,
        &COUNTERSCULPT,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    );
    assert_eq!(
        s.player(P1).mana_pool.total(),
        2,
        "paid {{U}}{{U}} and {{1}}"
    );
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some(), "countered");
    // Rule 701.71a: a blue Jace planeswalker token with 1 loyalty.
    let jace = jace_tokens(&s, P1);
    assert_eq!(jace.len(), 1);
    let token = s.object(jace[0]).unwrap();
    assert_eq!(token.controller, P1);
    assert_eq!(token.counter(&CounterKind::Loyalty), 1);
    let chars = s.characteristics(jace[0]).unwrap();
    assert!(chars.has_type(CardType::Planeswalker));
    assert_eq!(chars.colors, vec![Color::Blue]);

    // Beholding the Jace token: only {U}{U}; empower adds to that token.
    let s = Scenario::new()
        .hand(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 2)
        .add_to(&s);
    let mut g = Game { s };
    let card = g.hand(P0, &BEAR_CUB);
    g.act(GameAction::cast(P0, card).build());
    let bear = spell_at(&g.s, 0);
    g.pass();
    let payment = Payment {
        additional: vec![AdditionalCost::Behold(jace[0])],
        ..Payment::from_pool()
    };
    let g2 = cast(
        &g.s,
        P1,
        &COUNTERSCULPT,
        vec![Target::Object(bear)],
        payment,
    );
    assert_eq!(g2.player(P1).mana_pool.total(), 0, "paid only {{U}}{{U}}");
    let g2 = resolve_top(&g2);
    assert_eq!(jace_tokens(&g2, P1).len(), 1);
    assert_eq!(
        g2.object(jace[0]).unwrap().counter(&CounterKind::Loyalty),
        2
    );
}

// ----- Cruel Calculations ---------------------------------------------------

#[test]
fn cruel_calculations_counts_cards_put_into_that_graveyard_from_the_library() {
    let s = Scenario::new()
        .hand(P0, &[CROW_OF_DARK_TIDINGS, CRUEL_CALCULATIONS])
        .mana(P0, ManaType::Black, 3)
        .mana(P0, ManaType::Blue, 3)
        .library(P0, &[ISLAND; 6])
        .graveyard(P1, &[ISLAND])
        .build();
    // The Crow mills two of P0's cards this turn.
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &CROW_OF_DARK_TIDINGS,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(s.player(P0).graveyard.len(), 2);
    let before = hand(&s, P0);
    let mine = resolve_top(&cast(
        &s,
        P0,
        &CRUEL_CALCULATIONS,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    assert_eq!(hand(&mine, P0), before - 1 + 2, "two cards milled");
    let theirs = resolve_top(&cast(
        &s,
        P0,
        &CRUEL_CALCULATIONS,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(
        hand(&theirs, P0),
        before - 1,
        "a card already in their graveyard doesn't count"
    );
}

// ----- Cryotheory Adept -----------------------------------------------------

#[test]
fn cryotheory_adept_has_prowess() {
    let s = Scenario::new()
        .battlefield(P0, &[CRYOTHEORY_ADEPT])
        .hand(P0, &[OPT])
        .mana(P0, ManaType::Blue, 1)
        .library(P0, &[ISLAND; 2])
        .build();
    let adept = s.find_on_battlefield(P0, &CRYOTHEORY_ADEPT).unwrap();
    assert_eq!(pt(&s, adept), (Some(2), Some(1)));
    let s = resolve_top(&cast(&s, P0, &OPT, vec![], Payment::from_pool()));
    assert_eq!(pt(&s, adept), (Some(3), Some(2)));
}

#[test]
fn cryotheory_adept_exiles_itself_from_the_graveyard_to_stun_a_creature() {
    let s = Scenario::new()
        .graveyard(P0, &[CRYOTHEORY_ADEPT])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let adept = gy(&s, P0, &CRYOTHEORY_ADEPT);
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = activate(
        &s,
        P0,
        adept,
        1,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    )
    .unwrap();
    assert!(s.player(P0).graveyard.is_empty(), "exiled as a cost");
    assert_eq!(s.exile.len(), 1);
    let s = resolve_top(&s);
    assert!(s.object(bear).unwrap().tapped);
    assert_eq!(stuns(&s, bear), 1);
}

#[test]
fn cryotheory_adept_graveyard_ability_is_sorcery_speed() {
    let s = Scenario::new()
        .step(Step::Upkeep)
        .graveyard(P0, &[CRYOTHEORY_ADEPT])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let adept = gy(&s, P0, &CRYOTHEORY_ADEPT);
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert!(
        activate(
            &s,
            P0,
            adept,
            1,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err()
    );
}

// ----- Diviner of Victory ---------------------------------------------------

#[test]
fn diviner_of_victory_grows_on_surveil_and_unwind_history_bounces_a_small_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[DIVINER_OF_VICTORY_UNWIND_HISTORY])
        .prepared(P0, &DIVINER_OF_VICTORY_UNWIND_HISTORY)
        .battlefield(P1, &[BEAR_CUB])
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let diviner = s
        .find_on_battlefield(P0, &DIVINER_OF_VICTORY_UNWIND_HISTORY)
        .unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    // "You" don't control this one: only an opponent's creature.
    assert!(
        cast_prepared(
            &s,
            P0,
            diviner,
            vec![Target::Object(diviner)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = cast_prepared(
        &s,
        P0,
        diviner,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = keep_all(&resolve_top(&s));
    assert!(
        s.find_in_hand(P1, &BEAR_CUB).is_some(),
        "returned to its owner's hand"
    );
    // Rule 701.25d: surveilling triggers the Diviner.
    let s = resolve_top(&s);
    assert_eq!((s.power(diviner), s.toughness(diviner)), (Some(2), Some(2)));
}

#[test]
fn diviner_of_victory_enters_prepared_when_cast() {
    let s = Scenario::new()
        .hand(P0, &[DIVINER_OF_VICTORY_UNWIND_HISTORY])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DIVINER_OF_VICTORY_UNWIND_HISTORY,
        vec![],
        Payment::from_pool(),
    ));
    let diviner = s
        .find_on_battlefield(P0, &DIVINER_OF_VICTORY_UNWIND_HISTORY)
        .unwrap();
    let copy = prepared_copy(&s, diviner);
    assert_eq!(s.object(copy).unwrap().card.name, "Unwind History");
    // Rule 723.4: in its owner's hand or anywhere else, the card itself has
    // only its normal characteristics.
    assert_eq!(s.object(diviner).unwrap().card.name, "Diviner of Victory");
}

// ----- Divining Duelist -----------------------------------------------------

#[test]
fn divining_duelist_has_flash_and_three_modes() {
    let s = Scenario::new()
        .step(Step::Upkeep)
        .hand(P0, &[DIVINING_DUELIST, FOREST])
        .battlefield_tapped(P0, &[BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::Blue, 3)
        .library(P0, &[ISLAND; 2])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    // Flash: cast in the upkeep.
    let s = resolve_top(&cast(
        &s,
        P0,
        &DIVINING_DUELIST,
        vec![],
        Payment::from_pool(),
    ));
    let duelist = s.find_on_battlefield(P0, &DIVINING_DUELIST).unwrap();
    assert_eq!(pt(&s, duelist), (Some(3), Some(2)));
    assert!(matches!(s.pending, Some(Decision::TriggerMode { .. })));
    // Tap target creature.
    let tap = resolve_top(&choose_targets(
        &option(&s, P0, 0),
        P0,
        vec![Target::Object(lions)],
    ));
    assert!(tap.object(lions).unwrap().tapped);
    // Untap target creature.
    let untap = resolve_top(&choose_targets(
        &option(&s, P0, 1),
        P0,
        vec![Target::Object(bear)],
    ));
    assert!(!untap.object(bear).unwrap().tapped);
    // Draw a card, then discard a card.
    let before = hand(&s, P0);
    let loot = resolve_top(&option(&s, P0, 2));
    assert_eq!(hand(&loot, P0), before + 1, "drew");
    let forest = loot.find_in_hand(P0, &FOREST).unwrap();
    let looted = choose(&loot, P0, vec![forest]);
    assert_eq!(hand(&looted, P0), before);
    assert_eq!(looted.player(P0).graveyard.len(), 1);
}

// ----- Icy Reception --------------------------------------------------------

#[test]
fn icy_reception_counters_a_creature_spell_unless_its_controller_pays_three() {
    let s = Scenario::new()
        .hand(P1, &[ICY_RECEPTION])
        .hand(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 2)
        .mana(P1, ManaType::Blue, 2)
        .build();
    let s = cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool());
    let spell = on_stack(&s, "Bear Cub").unwrap();
    let s = apply(&s, GameAction::pass(P0), &ApplyFlags::NONE).unwrap();
    let s = cast_mode(
        &s,
        P1,
        &ICY_RECEPTION,
        vec![Target::Object(spell)],
        Payment::from_pool(),
        Some(0),
    );
    let s = resolve_top(&s);
    // P0 has no mana left: declines.
    let s = pay(&s, P0, None);
    assert!(on_stack(&s, "Bear Cub").is_none());
    assert_eq!(s.player(P0).graveyard.len(), 1, "countered");
}

#[test]
fn icy_reception_can_target_a_legendary_spell_but_not_other_noncreature_spells() {
    let s = Scenario::new()
        .hand(P1, &[ICY_RECEPTION])
        .hand(P0, &[OPT])
        .mana(P0, ManaType::Blue, 1)
        .mana(P1, ManaType::Blue, 2)
        .library(P0, &[ISLAND; 2])
        .build();
    let s = cast(&s, P0, &OPT, vec![], Payment::from_pool());
    let opt = on_stack(&s, "Opt").unwrap();
    let s = apply(&s, GameAction::pass(P0), &ApplyFlags::NONE).unwrap();
    let card = s.find_in_hand(P1, &ICY_RECEPTION).unwrap();
    assert!(
        apply(
            &s,
            GameAction::cast(P1, card)
                .targets(vec![Target::Object(opt)])
                .mode(0)
                .build(),
            &ApplyFlags::NONE,
        )
        .is_err(),
        "Opt is neither a creature nor legendary"
    );
    // Yargle, a legendary creature spell, can be.
    let s = Scenario::new()
        .hand(P1, &[ICY_RECEPTION])
        .hand(P0, &[YARGLE_GOLIATH_OF_OTARIA])
        .mana(P0, ManaType::Blue, 8)
        .mana(P1, ManaType::Blue, 2)
        .build();
    let s = cast(
        &s,
        P0,
        &YARGLE_GOLIATH_OF_OTARIA,
        vec![],
        Payment::from_pool(),
    );
    let yargle = on_stack(&s, "Yargle, Goliath of Otaria").unwrap();
    let s = apply(&s, GameAction::pass(P0), &ApplyFlags::NONE).unwrap();
    let s = resolve_top(&cast_mode(
        &s,
        P1,
        &ICY_RECEPTION,
        vec![Target::Object(yargle)],
        Payment::from_pool(),
        Some(0),
    ));
    // P0 pays {3} from the three mana left.
    let s = pay(&s, P0, Some(Payment::from_pool()));
    assert!(
        on_stack(&s, "Yargle, Goliath of Otaria").is_some(),
        "paid, not countered"
    );
}

#[test]
fn icy_reception_second_mode_gives_minus_five_power() {
    let s = Scenario::new()
        .hand(P0, &[ICY_RECEPTION])
        .battlefield(P1, &[YARGLE_GOLIATH_OF_OTARIA])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let yargle = s
        .find_on_battlefield(P1, &YARGLE_GOLIATH_OF_OTARIA)
        .unwrap();
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &ICY_RECEPTION,
        vec![Target::Object(yargle)],
        Payment::from_pool(),
        Some(1),
    ));
    assert_eq!(pt(&s, yargle), (Some(-2), Some(9)));
}

// ----- Infinite Coursework --------------------------------------------------

#[test]
fn infinite_coursework_taps_and_unprepares_and_shuts_the_creature_down() {
    let s = Scenario::new()
        .battlefield(P1, &[BLOSSOM_BLESSED_ANGEL_SEED_SUTURE])
        .prepared(P1, &BLOSSOM_BLESSED_ANGEL_SEED_SUTURE)
        .hand(P0, &[INFINITE_COURSEWORK])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let angel = s
        .find_on_battlefield(P1, &BLOSSOM_BLESSED_ANGEL_SEED_SUTURE)
        .unwrap();
    let copy = prepared_copy(&s, angel);
    let s = resolve_top(&cast(
        &s,
        P0,
        &INFINITE_COURSEWORK,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s); // the "enters" trigger
    assert!(s.object(angel).unwrap().tapped);
    assert!(!is_prepared(&s, angel));
    assert!(
        s.object(copy).is_none(),
        "the copy ceased to exist (723.3c)"
    );
    assert!(
        !s.has_keyword(angel, Keyword::Flying),
        "loses all abilities"
    );
    assert!(s.doesnt_untap(angel));
}

// ----- Jace's Machinations --------------------------------------------------

#[test]
fn jaces_machinations_empowers_and_lets_jace_act_at_instant_speed() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::Upkeep)
        .hand(P0, &[JACES_MACHINATIONS])
        .mana(P0, ManaType::Blue, 3)
        .library(P0, &[ISLAND; 3])
        .build();
    // Cast on the opponent's turn.
    let s = apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap();
    let s = cast(&s, P0, &JACES_MACHINATIONS, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let jace = jace_tokens(&s, P0)[0];
    assert_eq!(loyalty(&s, jace), 8);
    // P1 (active) passes; the Jace token's [−3] works on P1's upkeep.
    assert_eq!(s.priority, Some(P1));
    let s = apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap();
    assert_eq!((s.priority, s.turn.step), (Some(P0), Step::Upkeep));
    let before = hand(&s, P0);
    let s = resolve_top(&activate(&s, P0, jace, 1, vec![], Payment::from_pool()).unwrap());
    assert_eq!(hand(&s, P0), before + 1);
    assert_eq!(loyalty(&s, jace), 5);
}

#[test]
fn jaces_machinations_permission_ends_with_the_turn() {
    let s = Scenario::new()
        .hand(P0, &[JACES_MACHINATIONS])
        .mana(P0, ManaType::Blue, 3)
        .library(P0, &[ISLAND; 5])
        .library(P1, &[ISLAND; 5])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &JACES_MACHINATIONS,
        vec![],
        Payment::from_pool(),
    ));
    let jace = jace_tokens(&s, P0)[0];
    let s = advance_until(&s, |s| {
        s.turn.number == 2 && s.turn.step == Step::Upkeep && s.priority == Some(P0)
    });
    assert!(
        activate(&s, P0, jace, 1, vec![], Payment::from_pool()).is_err(),
        "back to sorcery timing"
    );
    assert!(s.command.is_empty(), "the effect is gone");
}

// ----- Perfected Theory -----------------------------------------------------

#[test]
fn perfected_theory_sets_base_power_and_toughness() {
    let s = Scenario::new()
        .hand(P0, &[PERFECTED_THEORY])
        .battlefield(P1, &[YARGLE_GOLIATH_OF_OTARIA])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let yargle = s
        .find_on_battlefield(P1, &YARGLE_GOLIATH_OF_OTARIA)
        .unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let small = resolve_top(&cast_mode(
        &s,
        P0,
        &PERFECTED_THEORY,
        vec![Target::Object(yargle)],
        Payment::from_pool(),
        Some(0),
    ));
    assert_eq!(pt(&small, yargle), (Some(1), Some(1)));
    let big = resolve_top(&cast_mode(
        &s,
        P0,
        &PERFECTED_THEORY,
        vec![Target::Object(bear)],
        Payment::from_pool(),
        Some(1),
    ));
    assert_eq!(pt(&big, bear), (Some(4), Some(5)));
    let later = advance_until(&big, |s| s.turn.number == 2);
    assert_eq!(pt(&later, bear), (Some(2), Some(2)), "until end of turn");
}

// ----- Plan for All Outcomes ------------------------------------------------

#[test]
fn plan_for_all_outcomes_puts_a_nonland_permanent_on_top_or_bottom() {
    let s = Scenario::new()
        .hand(P0, &[PLAN_FOR_ALL_OUTCOMES])
        .battlefield(P1, &[YARGLE_GOLIATH_OF_OTARIA])
        .library(P1, &[ISLAND; 3])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let yargle = s
        .find_on_battlefield(P1, &YARGLE_GOLIATH_OF_OTARIA)
        .unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PLAN_FOR_ALL_OUTCOMES,
        vec![],
        Payment::from_pool(),
    ));
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(yargle)]));
    // The owner chooses: the bottom.
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            player: P1,
            choice: EffectChoice::TopOrBottom { .. },
            ..
        })
    ));
    let s = option(&s, P1, 1);
    let lib = &s.player(P1).library;
    assert_eq!(lib.len(), 4);
    assert_eq!(
        s.object(*lib.last().unwrap())
            .unwrap()
            .card
            .oracle_id
            .as_ref(),
        Some(&YARGLE_GOLIATH_OF_OTARIA)
    );
}

#[test]
fn plan_for_all_outcomes_can_target_nothing_and_not_itself_or_lands() {
    let s = Scenario::new()
        .hand(P0, &[PLAN_FOR_ALL_OUTCOMES])
        .battlefield(P1, &[ISLAND, BEAR_CUB])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let island = s.find_on_battlefield(P1, &ISLAND).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PLAN_FOR_ALL_OUTCOMES,
        vec![],
        Payment::from_pool(),
    ));
    let plan = s.find_on_battlefield(P0, &PLAN_FOR_ALL_OUTCOMES).unwrap();
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    for bad in [island, plan] {
        assert!(
            apply(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![Target::Object(bad)]
                },
                &ApplyFlags::NONE
            )
            .is_err()
        );
    }
    // "Up to one": none.
    let s = resolve_top(&choose_targets(&s, P0, vec![]));
    assert!(s.find_on_battlefield(P1, &BEAR_CUB) == Some(bear));
}

#[test]
fn plan_for_all_outcomes_empowers_on_the_first_noncreature_spell_only() {
    let s = Scenario::new()
        .battlefield(P0, &[PLAN_FOR_ALL_OUTCOMES])
        .hand(P0, &[OPT, OPT, BEAR_CUB])
        .mana(P0, ManaType::Blue, 4)
        .mana(P0, ManaType::Green, 2)
        .library(P0, &[ISLAND; 5])
        .build();
    // A creature spell first: no trigger.
    let s = cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let s = cast(&s, P0, &OPT, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 2, "first noncreature spell");
    let s = resolve_top(&s);
    assert_eq!(loyalty(&s, jace_tokens(&s, P0)[0]), 1);
    let s = choose(&resolve_top(&s), P0, vec![]);
    let s = cast(&s, P0, &OPT, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1, "the second doesn't trigger");
}

// ----- Precise Redaction ----------------------------------------------------

#[test]
fn precise_redaction_counters_only_white_or_black_spells() {
    let s = Scenario::new()
        .hand(P0, &[SAVANNAH_LIONS, BEAR_CUB])
        .hand(P1, &[PRECISE_REDACTION])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Green, 2)
        .mana(P1, ManaType::Blue, 2)
        .build();
    let lions = cast(&s, P0, &SAVANNAH_LIONS, vec![], Payment::from_pool());
    let spell = on_stack(&lions, "Savannah Lions").unwrap();
    let lions = apply(&lions, GameAction::pass(P0), &ApplyFlags::NONE).unwrap();
    let lions = resolve_top(&cast(
        &lions,
        P1,
        &PRECISE_REDACTION,
        vec![Target::Object(spell)],
        Payment::from_pool(),
    ));
    assert!(on_stack(&lions, "Savannah Lions").is_none());
    assert_eq!(lions.player(P0).graveyard.len(), 1);

    let bear = cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool());
    let spell = on_stack(&bear, "Bear Cub").unwrap();
    let bear = apply(&bear, GameAction::pass(P0), &ApplyFlags::NONE).unwrap();
    assert!(
        try_cast(
            &bear,
            P1,
            &PRECISE_REDACTION,
            vec![Target::Object(spell)],
            Payment::from_pool()
        )
        .is_err()
    );
}

// ----- Seasoned Cryomancer --------------------------------------------------

#[test]
fn seasoned_cryomancer_stuns_up_to_one_creature_per_nonland_card_discarded() {
    let s = Scenario::new()
        .hand(P0, &[SEASONED_CRYOMANCER])
        .library(P0, &[OPT, ISLAND])
        .battlefield(P1, &[BEAR_CUB, SAVANNAH_LIONS])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SEASONED_CRYOMANCER,
        vec![],
        Payment::from_pool(),
    ));
    let cryo = s.find_on_battlefield(P0, &SEASONED_CRYOMANCER).unwrap();
    assert_eq!(pt(&s, cryo), (Some(2), Some(2)));
    // Drew Opt and Island, the whole hand, so both are discarded.
    let s = resolve_top(&s);
    assert_eq!(hand(&s, P0), 0);
    assert_eq!(s.player(P0).graveyard.len(), 2);
    // One nonland card: up to one target.
    assert!(
        matches!(s.pending, Some(Decision::TriggerTargets { ref specs, .. }) if specs.len() == 1)
    );
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(bear), Target::Object(lions)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    assert!(s.object(bear).unwrap().tapped);
    assert_eq!(stuns(&s, bear), 1);
    assert!(!s.object(lions).unwrap().tapped);
}

#[test]
fn seasoned_cryomancer_no_reflexive_trigger_for_lands() {
    let s = Scenario::new()
        .hand(P0, &[SEASONED_CRYOMANCER])
        .library(P0, &[ISLAND, ISLAND])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &SEASONED_CRYOMANCER,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(s.player(P0).graveyard.len(), 2);
    assert!(s.pending.is_none());
    assert!(s.stack.is_empty());
}

#[test]
fn seasoned_cryomancer_two_nonland_discards_allow_two_targets() {
    let s = Scenario::new()
        .hand(P0, &[SEASONED_CRYOMANCER])
        .library(P0, &[OPT, OPT])
        .battlefield(P1, &[BEAR_CUB, SAVANNAH_LIONS])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &SEASONED_CRYOMANCER,
        vec![],
        Payment::from_pool(),
    )));
    let s = resolve_top(&choose_targets(
        &s,
        P0,
        vec![Target::Object(bear), Target::Object(lions)],
    ));
    assert_eq!((stuns(&s, bear), stuns(&s, lions)), (1, 1));
}

#[test]
fn seasoned_cryomancer_graveyard_ability_draws_two() {
    let s = Scenario::new()
        .graveyard(P0, &[SEASONED_CRYOMANCER])
        .library(P0, &[ISLAND; 3])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let cryo = gy(&s, P0, &SEASONED_CRYOMANCER);
    let s = resolve_top(&activate(&s, P0, cryo, 1, vec![], Payment::from_pool()).unwrap());
    assert_eq!(hand(&s, P0), 2);
    assert_eq!(s.exile.len(), 1);
}

// ----- Semester Foreseer ----------------------------------------------------

#[test]
fn semester_foreseer_surveils_on_entering_and_peer_review_makes_a_cadet() {
    let s = Scenario::new()
        .hand(P0, &[SEMESTER_FORESEER_PEER_REVIEW])
        .library(P0, &[FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SEMESTER_FORESEER_PEER_REVIEW,
        vec![],
        Payment::from_pool(),
    ));
    let foreseer = s
        .find_on_battlefield(P0, &SEMESTER_FORESEER_PEER_REVIEW)
        .unwrap();
    assert!(
        is_prepared(&s, foreseer),
        "prepared before its trigger resolves"
    );
    let s = resolve_top(&s);
    let top = s.player(P0).library[0];
    let s = choose(&s, P0, vec![top]);
    assert_eq!(s.player(P0).graveyard.len(), 1, "surveil 1");

    let s = Scenario::new().mana(P0, ManaType::Blue, 3).add_to(&s);
    let s = cast_prepared(&s, P0, foreseer, vec![], Payment::from_pool()).unwrap();
    let s = keep_all(&resolve_top(&s));
    let cadets = tokens_named(&s, P0, "Cadet");
    assert_eq!(cadets.len(), 1);
    let cadet = s.characteristics(cadets[0]).unwrap();
    assert!(cadet.colors.is_empty(), "colorless");
    assert_eq!(
        cadet.subtypes,
        vec!["Wizard".to_string(), "Soldier".to_string()]
    );
    assert_eq!((cadet.power, cadet.toughness), (Some(2), Some(2)));
}

// ----- Sphinx of False Conclusions ------------------------------------------

#[test]
fn sphinx_of_false_conclusions_loots_on_attack() {
    let mut g = Game::from(
        Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[SPHINX_OF_FALSE_CONCLUSIONS])
            .library(P0, &[ISLAND; 2]),
    );
    let sphinx = g.bf(P0, &SPHINX_OF_FALSE_CONCLUSIONS);
    assert!(g.s.has_keyword(sphinx, Keyword::Flash));
    assert!(g.s.has_keyword(sphinx, Keyword::Flying));
    assert_eq!(pt(&g.s, sphinx), (Some(4), Some(2)));
    g.attack(P0, &[sphinx], P1);
    g.resolve_top();
    // The only card in hand is the one drawn, so it's the one discarded.
    assert_eq!(g.s.player(P0).library.len(), 1, "drew");
    assert_eq!(g.s.player(P0).graveyard.len(), 1, "then discarded");
    assert_eq!(hand(&g.s, P0), 0);
}

#[test]
fn sphinx_of_false_conclusions_returns_as_a_token_copy() {
    let s = Scenario::new()
        .battlefield(P0, &[SPHINX_OF_FALSE_CONCLUSIONS])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 2)
        .active_player(P1)
        .build();
    let sphinx = s
        .find_on_battlefield(P0, &SPHINX_OF_FALSE_CONCLUSIONS)
        .unwrap();
    let s = resolve_top(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(sphinx)],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 1, "the dies trigger");
    let s = resolve_top(&s);
    let token = s
        .find_on_battlefield(P0, &SPHINX_OF_FALSE_CONCLUSIONS)
        .unwrap();
    assert!(s.object(token).unwrap().card.is_token);
    assert_eq!(pt(&s, token), (Some(4), Some(2)));
}

#[test]
fn sphinx_of_false_conclusions_token_copy_makes_no_further_copy() {
    let s = Scenario::new()
        .battlefield(P0, &[SPHINX_OF_FALSE_CONCLUSIONS])
        .hand(P1, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 2)
        .active_player(P1)
        .build();
    let sphinx = s
        .find_on_battlefield(P0, &SPHINX_OF_FALSE_CONCLUSIONS)
        .unwrap();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(sphinx)],
        Payment::from_pool(),
    )));
    let token = s
        .find_on_battlefield(P0, &SPHINX_OF_FALSE_CONCLUSIONS)
        .unwrap();
    let s = resolve_top(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(token)],
        Payment::from_pool(),
    ));
    assert!(s.stack.is_empty(), "a token: no trigger");
    assert!(
        s.find_on_battlefield(P0, &SPHINX_OF_FALSE_CONCLUSIONS)
            .is_none()
    );
}

// ----- Sphinx's Approach ----------------------------------------------------

#[test]
fn sphinxs_approach_draws_two_and_may_fetch_a_sphinx_with_four_others() {
    let s = Scenario::new()
        .hand(P0, &[SPHINXS_APPROACH])
        .graveyard(P0, &[SPHINXS_APPROACH; 4])
        .library(P0, &[ISLAND, ISLAND, SPHINX_OF_FALSE_CONCLUSIONS, ISLAND])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SPHINXS_APPROACH,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(hand(&s, P0), 2, "draws two");
    // "You may": yes.
    let s = option(&s, P0, 1);
    // Choose the four in the graveyard, if asked.
    let s = if let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = &s.pending
    {
        let c = candidates.clone();
        if c.len() == 4 && s.object(c[0]).unwrap().card.name == "Sphinx's Approach" {
            choose(&s, P0, c)
        } else {
            s.clone()
        }
    } else {
        s
    };
    assert_eq!(s.exile.len(), 5, "this spell and four more");
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = &s.pending
    else {
        panic!("expected the search, got {:?}", s.pending);
    };
    let s = choose(&s, P0, candidates.clone());
    assert!(
        s.find_on_battlefield(P0, &SPHINX_OF_FALSE_CONCLUSIONS)
            .is_some()
    );
    assert!(s.player(P0).graveyard.is_empty());
}

#[test]
fn sphinxs_approach_without_four_others_just_draws() {
    let s = Scenario::new()
        .hand(P0, &[SPHINXS_APPROACH])
        .graveyard(P0, &[SPHINXS_APPROACH; 3])
        .library(P0, &[ISLAND, ISLAND, SPHINX_OF_FALSE_CONCLUSIONS])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SPHINXS_APPROACH,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.pending.is_none(), "nothing to decide");
    assert_eq!(hand(&s, P0), 2);
    assert_eq!(
        s.player(P0).graveyard.len(),
        4,
        "into the graveyard as usual"
    );
}

#[test]
fn sphinxs_approach_may_decline() {
    let s = Scenario::new()
        .hand(P0, &[SPHINXS_APPROACH])
        .graveyard(P0, &[SPHINXS_APPROACH; 4])
        .library(P0, &[ISLAND, ISLAND])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SPHINXS_APPROACH,
        vec![],
        Payment::from_pool(),
    ));
    let s = option(&s, P0, 0);
    assert!(s.exile.is_empty());
    assert_eq!(s.player(P0).graveyard.len(), 5);
}

// ----- Surveillance Phantasm ------------------------------------------------

#[test]
fn surveillance_phantasm_attacks_only_after_a_scry_or_surveil() {
    let s = Scenario::new()
        .step(Step::BeginningOfCombat)
        .battlefield(P0, &[SURVEILLANCE_PHANTASM])
        .library(P0, &[ISLAND; 3])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let phantasm = s.find_on_battlefield(P0, &SURVEILLANCE_PHANTASM).unwrap();
    assert!(s.has_keyword(phantasm, Keyword::Defender));
    assert!(s.has_keyword(phantasm, Keyword::Flying));
    assert_eq!(pt(&s, phantasm), (Some(2), Some(3)));
    let declare = |s: &GameState| {
        let s = advance_until(s, |s| {
            matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
        });
        apply(
            &s,
            GameAction::declare_attackers(
                P0,
                vec![AttackDeclaration {
                    attacker: phantasm,
                    target: AttackTarget::Player(P1),
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(declare(&s).is_err(), "defender");
    // {3}{U}: Surveil 1 (keep it on top).
    let s = resolve_top(&activate(&s, P0, phantasm, 4, vec![], Payment::from_pool()).unwrap());
    let s = choose(&s, P0, vec![]);
    let s = declare(&s).unwrap();
    assert!(!s.object(phantasm).unwrap().tapped, "vigilance");
    assert!(s.object(phantasm).unwrap().attacking.is_some());
}

#[test]
fn surveillance_phantasm_counts_a_scry_too() {
    let s = Scenario::new()
        .battlefield(P0, &[SURVEILLANCE_PHANTASM])
        .hand(P0, &[OPT])
        .library(P0, &[ISLAND; 3])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let phantasm = s.find_on_battlefield(P0, &SURVEILLANCE_PHANTASM).unwrap();
    let s = resolve_top(&cast(&s, P0, &OPT, vec![], Payment::from_pool()));
    let s = choose(&s, P0, vec![]);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    assert!(
        apply(
            &s,
            GameAction::declare_attackers(
                P0,
                vec![AttackDeclaration {
                    attacker: phantasm,
                    target: AttackTarget::Player(P1),
                }]
            )
            .build(),
            &ApplyFlags::NONE,
        )
        .is_ok()
    );
}

// ----- The Theorist, Jace Beleren -------------------------------------------

#[test]
fn the_theorist_draws_on_each_opponents_draw_step() {
    let s = Scenario::new()
        .step(Step::End)
        .battlefield(P0, &[THE_THEORIST_JACE_BELEREN])
        .library(P0, &[ISLAND; 3])
        .library(P1, &[ISLAND; 3])
        .build();
    let s = advance_until(&s, |s| {
        s.turn.number == 2 && s.turn.step == Step::Draw && !s.stack.is_empty()
    });
    let before = hand(&s, P0);
    let s = resolve_top(&s);
    assert_eq!(hand(&s, P0), before + 1);
}

#[test]
fn the_theorist_plus_one_makes_an_illusion() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_THEORIST_JACE_BELEREN])
        .build();
    let jace = s
        .find_on_battlefield(P0, &THE_THEORIST_JACE_BELEREN)
        .unwrap();
    assert_eq!(loyalty(&s, jace), 3);
    let s = resolve_top(&activate(&s, P0, jace, 1, vec![], Payment::from_pool()).unwrap());
    assert_eq!(loyalty(&s, jace), 4);
    let illusion = s.find_on_battlefield_named(P0, "Illusion Token").unwrap();
    assert_eq!(pt(&s, illusion), (Some(1), Some(1)));
    assert_eq!(s.object(illusion).unwrap().card.colors, vec![Color::Blue]);
}

#[test]
fn the_theorist_minus_two_bounces_an_opponents_artifact_or_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_THEORIST_JACE_BELEREN, BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .build();
    let jace = s
        .find_on_battlefield(P0, &THE_THEORIST_JACE_BELEREN)
        .unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(
        activate(
            &s,
            P0,
            jace,
            2,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            jace,
            2,
            vec![Target::Object(lions)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(loyalty(&s, jace), 1);
    assert!(s.find_in_hand(P1, &SAVANNAH_LIONS).is_some());
}

#[test]
fn the_theorist_minus_six_draws_three_then_counters_per_card_in_hand() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_THEORIST_JACE_BELEREN, BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[ISLAND])
        .library(P0, &[ISLAND; 3])
        .counters(P0, &THE_THEORIST_JACE_BELEREN, CounterKind::Loyalty, 3)
        .build();
    let jace = s
        .find_on_battlefield(P0, &THE_THEORIST_JACE_BELEREN)
        .unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&activate(&s, P0, jace, 3, vec![], Payment::from_pool()).unwrap());
    assert_eq!(hand(&s, P0), 4);
    assert_eq!(pt(&s, bear), (Some(6), Some(6)));
    assert_eq!(pt(&s, lions), (Some(2), Some(1)), "only yours");
}

// ----- Theorist's Proxy -----------------------------------------------------

#[test]
fn theorists_proxy_empowers_three_and_protects_the_next_spell() {
    let s = Scenario::new()
        .step(Step::Upkeep)
        .hand(P0, &[THEORISTS_PROXY, OPT])
        .hand(P1, &[CANCEL])
        .mana(P0, ManaType::Blue, 4)
        .mana(P1, ManaType::Blue, 3)
        .library(P0, &[ISLAND; 3])
        .build();
    // Flash.
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &THEORISTS_PROXY,
        vec![],
        Payment::from_pool(),
    )));
    let proxy = s.find_on_battlefield(P0, &THEORISTS_PROXY).unwrap();
    assert_eq!(pt(&s, proxy), (Some(0), Some(3)));
    assert_eq!(loyalty(&s, jace_tokens(&s, P0)[0]), 3);
    let s = resolve_top(&activate(&s, P0, proxy, 2, vec![], Payment::from_pool()).unwrap());
    assert!(
        s.find_on_battlefield(P0, &THEORISTS_PROXY).is_none(),
        "sacrificed"
    );
    let s = cast(&s, P0, &OPT, vec![], Payment::from_pool());
    let opt = on_stack(&s, "Opt").unwrap();
    let s = apply(&s, GameAction::pass(P0), &ApplyFlags::NONE).unwrap();
    let s = resolve_top(&cast(
        &s,
        P1,
        &CANCEL,
        vec![Target::Object(opt)],
        Payment::from_pool(),
    ));
    assert!(on_stack(&s, "Opt").is_some(), "can't be countered");
}

// ----- Undulating Witness ---------------------------------------------------

#[test]
fn undulating_witness_pumps_and_landcycles() {
    let s = Scenario::new()
        .battlefield(P0, &[UNDULATING_WITNESS])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let witness = s.find_on_battlefield(P0, &UNDULATING_WITNESS).unwrap();
    assert!(s.has_keyword(witness, Keyword::Flying));
    assert_eq!(pt(&s, witness), (Some(3), Some(5)));
    let s = resolve_top(&activate(&s, P0, witness, 1, vec![], Payment::from_pool()).unwrap());
    assert_eq!(pt(&s, witness), (Some(4), Some(4)));

    let s = Scenario::new()
        .hand(P0, &[UNDULATING_WITNESS])
        .library(P0, &[BEAR_CUB, ISLAND, OPT])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let card = s.find_in_hand(P0, &UNDULATING_WITNESS).unwrap();
    let s = resolve_top(&activate(&s, P0, card, 2, vec![], Payment::from_pool()).unwrap());
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = &s.pending
    else {
        panic!("expected a search, got {:?}", s.pending);
    };
    assert_eq!(candidates.len(), 1, "only the basic land");
    let s = choose(&s, P0, candidates.clone());
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
}

// ----- Variable Chaser ------------------------------------------------------

#[test]
fn variable_chaser_arc_of_fortune_lets_each_player_wheel_and_triggers_prowess() {
    let s = Scenario::new()
        .battlefield(P0, &[VARIABLE_CHASER_ARC_OF_FORTUNE])
        .prepared(P0, &VARIABLE_CHASER_ARC_OF_FORTUNE)
        .hand(P0, &[FOREST])
        .hand(P1, &[FOREST, FOREST])
        .library(P0, &[ISLAND; 8])
        .library(P1, &[ISLAND; 8])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let chaser = s
        .find_on_battlefield(P0, &VARIABLE_CHASER_ARC_OF_FORTUNE)
        .unwrap();
    assert!(s.has_keyword(chaser, Keyword::Flying));
    let s = cast_prepared(&s, P0, chaser, vec![], Payment::from_pool()).unwrap();
    // Prowess (702.108a): a noncreature spell was cast.
    let s = resolve_top(&s);
    assert_eq!(s.power(chaser), Some(3));
    let s = resolve_top(&s);
    let s = option(&s, P0, 1); // P0 wheels
    let s = option(&s, P1, 0); // P1 doesn't
    assert_eq!(s.player(P0).hand.len(), 7);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert_eq!(s.player(P1).hand.len(), 2);
}

// ----- Arni, Humble Scribe --------------------------------------------------

#[test]
fn arni_loots_and_untaps_when_another_nontoken_creature_enters() {
    let s = Scenario::new()
        .battlefield(P0, &[ARNI_HUMBLE_SCRIBE])
        .hand(P0, &[BEAR_CUB])
        .library(P0, &[ISLAND; 3])
        .mana(P0, ManaType::Green, 2)
        .build();
    let arni = s.find_on_battlefield(P0, &ARNI_HUMBLE_SCRIBE).unwrap();
    assert_eq!(pt(&s, arni), (Some(3), Some(2)));
    let s = resolve_top(&activate(&s, P0, arni, 1, vec![], Payment::from_pool()).unwrap());
    let card = s
        .player(P0)
        .hand
        .iter()
        .copied()
        .find(|c| s.object(*c).unwrap().card.name == "Island")
        .unwrap();
    let s = choose(&s, P0, vec![card]);
    assert!(s.object(arni).unwrap().tapped);
    assert_eq!(s.player(P0).graveyard.len(), 1);
    let s = resolve_top(&cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()));
    assert_eq!(s.stack.len(), 1, "Arni's trigger");
    let s = resolve_top(&s);
    assert!(!s.object(arni).unwrap().tapped);
}

#[test]
fn arni_ignores_tokens() {
    let s = Scenario::new()
        .battlefield(P0, &[ARNI_HUMBLE_SCRIBE, THE_THEORIST_JACE_BELEREN])
        .build();
    let jace = s
        .find_on_battlefield(P0, &THE_THEORIST_JACE_BELEREN)
        .unwrap();
    let s = resolve_top(&activate(&s, P0, jace, 1, vec![], Payment::from_pool()).unwrap());
    assert!(
        s.stack.is_empty(),
        "an Illusion token entering doesn't untap Arni"
    );
}

// ----- Chandra, Chill of Compliance -----------------------------------------

#[test]
fn chandra_surveil_returns_a_noncreature_nonland_card() {
    let s = Scenario::new()
        .battlefield(P0, &[CHANDRA_CHILL_OF_COMPLIANCE])
        .library(P0, &[OPT, ISLAND])
        .build();
    let chandra = s
        .find_on_battlefield(P0, &CHANDRA_CHILL_OF_COMPLIANCE)
        .unwrap();
    assert_eq!(loyalty(&s, chandra), 3);
    let s = resolve_top(&activate(&s, P0, chandra, 0, vec![], Payment::from_pool()).unwrap());
    let top = s.player(P0).library[0];
    let s = choose(&s, P0, vec![top]);
    assert!(s.find_in_hand(P0, &OPT).is_some(), "Opt to hand");
    assert!(s.player(P0).graveyard.is_empty());
    assert_eq!(loyalty(&s, chandra), 4);
}

#[test]
fn chandra_surveil_leaves_a_land_or_creature_in_the_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[CHANDRA_CHILL_OF_COMPLIANCE])
        .library(P0, &[BEAR_CUB, ISLAND])
        .build();
    let chandra = s
        .find_on_battlefield(P0, &CHANDRA_CHILL_OF_COMPLIANCE)
        .unwrap();
    let s = resolve_top(&activate(&s, P0, chandra, 0, vec![], Payment::from_pool()).unwrap());
    let top = s.player(P0).library[0];
    let s = choose(&s, P0, vec![top]);
    assert_eq!(s.player(P0).graveyard.len(), 1);
    assert_eq!(hand(&s, P0), 0);
}

#[test]
fn chandra_adds_blue_for_noncreature_spells_only() {
    let s = Scenario::new()
        .battlefield(P0, &[CHANDRA_CHILL_OF_COMPLIANCE])
        .hand(P0, &[OPT, SAVANNAH_LIONS])
        .library(P0, &[ISLAND; 2])
        .build();
    let chandra = s
        .find_on_battlefield(P0, &CHANDRA_CHILL_OF_COMPLIANCE)
        .unwrap();
    let s = activate(&s, P0, chandra, 1, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.stack.len(), 1, "a loyalty ability uses the stack");
    let s = resolve_top(&s);
    assert!(try_cast(&s, P0, &SAVANNAH_LIONS, vec![], Payment::from_pool()).is_err());
    assert!(try_cast(&s, P0, &OPT, vec![], Payment::from_pool()).is_ok());
}

#[test]
fn chandra_minus_x_taps_and_stuns() {
    let s = Scenario::new()
        .battlefield(P0, &[CHANDRA_CHILL_OF_COMPLIANCE])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let chandra = s
        .find_on_battlefield(P0, &CHANDRA_CHILL_OF_COMPLIANCE)
        .unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert!(
        activate_x(
            &s,
            P0,
            chandra,
            2,
            vec![Target::Object(bear)],
            Payment::from_pool(),
            4
        )
        .is_err(),
        "not enough loyalty"
    );
    let s = resolve_top(
        &activate_x(
            &s,
            P0,
            chandra,
            2,
            vec![Target::Object(bear)],
            Payment::from_pool(),
            2,
        )
        .unwrap(),
    );
    assert_eq!(loyalty(&s, chandra), 1);
    assert!(s.object(bear).unwrap().tapped);
    assert_eq!(stuns(&s, bear), 2);
}

#[test]
fn chandra_emblem_draws_on_each_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[CHANDRA_CHILL_OF_COMPLIANCE])
        .counters(P0, &CHANDRA_CHILL_OF_COMPLIANCE, CounterKind::Loyalty, 3)
        .hand(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 2)
        .library(P0, &[ISLAND; 3])
        .build();
    let chandra = s
        .find_on_battlefield(P0, &CHANDRA_CHILL_OF_COMPLIANCE)
        .unwrap();
    let s = resolve_top(&activate(&s, P0, chandra, 3, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.command.len(), 1);
    let s = cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    assert_eq!(hand(&s, P0), 1);
}

// ----- Fblthp, Impossibly Lost ----------------------------------------------

#[test]
fn fblthp_draws_two_and_shuffles_itself_away_when_an_opponent_is_hit() {
    let mut g = Game::from(
        Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[FBLTHP_IMPOSSIBLY_LOST, BEAR_CUB])
            .library(P0, &[ISLAND; 4]),
    );
    let fblthp = g.bf(P0, &FBLTHP_IMPOSSIBLY_LOST);
    assert_eq!(pt(&g.s, fblthp), (Some(1), Some(1)));
    let bear = g.bf(P0, &BEAR_CUB);
    g.attack(P0, &[fblthp, bear], P1);
    g.advance_to(1, Step::CombatDamage);
    assert_eq!(g.life(P1), 17);
    assert_eq!(g.s.stack.len(), 1, "once for the whole combat damage step");
    g.resolve_top();
    assert_eq!(hand(&g.s, P0), 2);
    assert!(
        g.s.find_on_battlefield(P0, &FBLTHP_IMPOSSIBLY_LOST)
            .is_none()
    );
    assert_eq!(g.s.player(P0).library.len(), 3, "shuffled into the library");
    assert!(!g.s.is_finished());
}

#[test]
fn fblthp_wins_the_game_with_an_empty_library() {
    let mut g = Game::from(
        Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[FBLTHP_IMPOSSIBLY_LOST])
            .library(P0, &[ISLAND]),
    );
    let fblthp = g.bf(P0, &FBLTHP_IMPOSSIBLY_LOST);
    g.attack(P0, &[fblthp], P1);
    g.advance_to(1, Step::CombatDamage);
    g.resolve_top();
    assert!(g.s.is_finished());
    assert_eq!(g.s.player(P0).status, PlayerStatus::Won);
}

#[test]
fn fblthp_doesnt_trigger_on_the_opponents_turn() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[FBLTHP_IMPOSSIBLY_LOST])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = attack(&s, P1, &[bear], P0);
    let s = advance_until(&s, |s| s.turn.step == Step::CombatDamage);
    assert_eq!(s.player(P0).life, 18);
    assert!(s.stack.is_empty());
}

// ----- Geist of Saint Thalia ------------------------------------------------

#[test]
fn geist_of_saint_thalia_discounts_noncreature_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[GEIST_OF_SAINT_THALIA])
        .hand(P0, &[PROTEGES_AWAKENING, SAVANNAH_LIONS])
        .mana(P0, ManaType::Blue, 3)
        .library(P0, &[ISLAND])
        .build();
    let geist = s.find_on_battlefield(P0, &GEIST_OF_SAINT_THALIA).unwrap();
    assert!(s.has_keyword(geist, Keyword::Flying));
    assert_eq!(pt(&s, geist), (Some(1), Some(2)));
    assert!(try_cast(&s, P0, &PROTEGES_AWAKENING, vec![], Payment::from_pool()).is_ok());
    let s = Scenario::new()
        .battlefield(P0, &[GEIST_OF_SAINT_THALIA])
        .hand(P0, &[YARGLE_GOLIATH_OF_OTARIA])
        .mana(P0, ManaType::Blue, 4)
        .build();
    assert!(
        try_cast(
            &s,
            P0,
            &YARGLE_GOLIATH_OF_OTARIA,
            vec![],
            Payment::from_pool()
        )
        .is_err(),
        "creature spells aren't discounted"
    );
}

// ----- Hapatra, the Desert Frost --------------------------------------------

#[test]
fn hapatra_stuns_an_opponents_creature_and_untaps() {
    let s = Scenario::new()
        .hand(P0, &[HAPATRA_THE_DESERT_FROST])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Blue, 7)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &HAPATRA_THE_DESERT_FROST,
        vec![],
        Payment::from_pool(),
    ));
    let hapatra = s
        .find_on_battlefield(P0, &HAPATRA_THE_DESERT_FROST)
        .unwrap();
    assert_eq!(pt(&s, hapatra), (Some(4), Some(3)));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(hapatra)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "an opponent's creature"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    assert!(s.object(bear).unwrap().tapped);
    assert_eq!(stuns(&s, bear), 1);
    // {2}{U}: Untap target creature (a stun counter is removed instead).
    let s = resolve_top(
        &activate(
            &s,
            P0,
            hapatra,
            1,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.object(bear).unwrap().tapped);
    assert_eq!(stuns(&s, bear), 0);
}

// ----- Jace, Reality Sculptor -----------------------------------------------

#[test]
fn jace_reality_sculptor_empowers_by_islands() {
    let s = Scenario::new()
        .battlefield(P0, &[JACE_REALITY_SCULPTOR, ISLAND, ISLAND, FOREST])
        .build();
    let jace = s.find_on_battlefield(P0, &JACE_REALITY_SCULPTOR).unwrap();
    assert_eq!(loyalty(&s, jace), 5);
    let s = resolve_top(&activate(&s, P0, jace, 0, vec![], Payment::from_pool()).unwrap());
    assert_eq!(loyalty(&s, jace), 6);
    assert_eq!(loyalty(&s, jace_tokens(&s, P0)[0]), 2);
}

#[test]
fn jace_reality_sculptor_minus_three_shrinks_attackers_until_your_next_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[JACE_REALITY_SCULPTOR])
        .battlefield(P1, &[YARGLE_GOLIATH_OF_OTARIA])
        .library(P0, &[ISLAND; 3])
        .library(P1, &[ISLAND; 3])
        .build();
    let jace = s.find_on_battlefield(P0, &JACE_REALITY_SCULPTOR).unwrap();
    let yargle = s
        .find_on_battlefield(P1, &YARGLE_GOLIATH_OF_OTARIA)
        .unwrap();
    let s = resolve_top(&activate(&s, P0, jace, 1, vec![], Payment::from_pool()).unwrap());
    assert_eq!(loyalty(&s, jace), 2);
    let s = advance_until(&s, |s| {
        s.turn.number == 2 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P1, &[yargle], P0);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(pt(&s, yargle), (Some(-2), Some(9)));
    let s = advance_until(&s, |s| s.turn.number == 3);
    assert!(s.command.is_empty(), "ended as P0's next turn began");
}

#[test]
fn jace_reality_sculptor_zero_needs_twenty_five_loyalty_among_jaces() {
    let base = Scenario::new()
        .battlefield(P0, &[JACE_REALITY_SCULPTOR])
        .library(P1, &[ISLAND, FOREST, PLAINS, ISLAND]);
    let s = base
        .clone()
        .counters(P0, &JACE_REALITY_SCULPTOR, CounterKind::Loyalty, 19)
        .build();
    let jace = s.find_on_battlefield(P0, &JACE_REALITY_SCULPTOR).unwrap();
    assert!(
        activate(&s, P0, jace, 2, vec![], Payment::from_pool()).is_err(),
        "24 loyalty"
    );
    let s = base
        .counters(P0, &JACE_REALITY_SCULPTOR, CounterKind::Loyalty, 20)
        .build();
    let jace = s.find_on_battlefield(P0, &JACE_REALITY_SCULPTOR).unwrap();
    let s = resolve_top(&activate(&s, P0, jace, 2, vec![], Payment::from_pool()).unwrap());
    let lib = &s.player(P1).library;
    assert_eq!(lib.len(), 1);
    assert_eq!(
        s.object(lib[0]).unwrap().card.name,
        "Island",
        "the bottom card stays"
    );
    assert_eq!(s.exile.len(), 3);
}

#[test]
fn jace_reality_sculptor_counts_jace_tokens_toward_twenty_five() {
    let s = Scenario::new()
        .battlefield(P0, &[JACE_REALITY_SCULPTOR])
        .hand(P0, &[JACES_MACHINATIONS])
        .mana(P0, ManaType::Blue, 3)
        .counters(P0, &JACE_REALITY_SCULPTOR, CounterKind::Loyalty, 12)
        .library(P1, &[ISLAND, FOREST])
        .build();
    let jace = s.find_on_battlefield(P0, &JACE_REALITY_SCULPTOR).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &JACES_MACHINATIONS,
        vec![],
        Payment::from_pool(),
    ));
    // 17 + 8 = 25.
    let s = resolve_top(&activate(&s, P0, jace, 2, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P1).library.len(), 1);
}

// ----- Lyra, Tolarian Archangel ---------------------------------------------

#[test]
fn lyra_makes_an_angel_after_three_draws() {
    let s = Scenario::new()
        .step(Step::PostcombatMain)
        .battlefield(P0, &[LYRA_TOLARIAN_ARCHANGEL, THE_THEORIST_JACE_BELEREN])
        .counters(P0, &THE_THEORIST_JACE_BELEREN, CounterKind::Loyalty, 3)
        .library(P0, &[ISLAND; 4])
        .build();
    let lyra = s.find_on_battlefield(P0, &LYRA_TOLARIAN_ARCHANGEL).unwrap();
    assert!(s.has_keyword(lyra, Keyword::Flying));
    assert_eq!(pt(&s, lyra), (Some(3), Some(3)));
    let jace = s
        .find_on_battlefield(P0, &THE_THEORIST_JACE_BELEREN)
        .unwrap();
    let drew = resolve_top(&activate(&s, P0, jace, 3, vec![], Payment::from_pool()).unwrap());
    let drew = advance_until(&drew, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let drew = resolve_top(&drew);
    let angel = drew.find_on_battlefield_named(P0, "Angel Token").unwrap();
    assert_eq!(pt(&drew, angel), (Some(3), Some(3)));
    assert!(drew.has_keyword(angel, Keyword::Flying));
    // Without the draws, nothing.
    let quiet = advance_until(&s, |s| s.turn.step == Step::End);
    assert!(quiet.stack.is_empty());
}

#[test]
fn lyra_grants_itself_a_combat_damage_draw() {
    let mut g = Game::from(
        Scenario::new()
            .battlefield(P0, &[LYRA_TOLARIAN_ARCHANGEL])
            .mana(P0, ManaType::Blue, 5)
            .library(P0, &[ISLAND; 3]),
    );
    let lyra = g.bf(P0, &LYRA_TOLARIAN_ARCHANGEL);
    g.act(GameAction::activate(P0, lyra, 2).build());
    g.resolve_top();
    g.advance_to(1, Step::DeclareAttackers);
    g.attack(P0, &[lyra], P1);
    g.advance_to(1, Step::CombatDamage);
    assert_eq!(g.life(P1), 17);
    g.resolve_top();
    assert_eq!(hand(&g.s, P0), 2);
}

// ----- Proft, Consulting Detective ------------------------------------------

#[test]
fn proft_may_pay_two_after_a_scry_to_grow_and_draw() {
    let s = Scenario::new()
        .battlefield(P0, &[PROFT_CONSULTING_DETECTIVE])
        .hand(P0, &[OPT])
        .mana(P0, ManaType::Blue, 3)
        .library(P0, &[ISLAND; 4])
        .build();
    let proft = s
        .find_on_battlefield(P0, &PROFT_CONSULTING_DETECTIVE)
        .unwrap();
    assert_eq!(pt(&s, proft), (Some(2), Some(2)));
    let s = resolve_top(&cast(&s, P0, &OPT, vec![], Payment::from_pool()));
    let s = choose(&s, P0, vec![]);
    // Opt finishes (draws), then Proft's trigger resolves.
    assert_eq!(hand(&s, P0), 1);
    let s = resolve_top(&s);
    let paid = pay(&s, P0, Some(Payment::from_pool()));
    assert_eq!(pt(&paid, proft), (Some(3), Some(3)));
    assert_eq!(hand(&paid, P0), 2);
    let declined = pay(&s, P0, None);
    assert_eq!(pt(&declined, proft), (Some(2), Some(2)));
    assert_eq!(hand(&declined, P0), 1);
}

#[test]
fn proft_triggers_on_surveil() {
    let s = Scenario::new()
        .battlefield(P0, &[PROFT_CONSULTING_DETECTIVE, SURVEILLANCE_PHANTASM])
        .mana(P0, ManaType::Blue, 6)
        .library(P0, &[ISLAND; 4])
        .build();
    let phantasm = s.find_on_battlefield(P0, &SURVEILLANCE_PHANTASM).unwrap();
    let proft = s
        .find_on_battlefield(P0, &PROFT_CONSULTING_DETECTIVE)
        .unwrap();
    let s = resolve_top(&activate(&s, P0, phantasm, 4, vec![], Payment::from_pool()).unwrap());
    let s = choose(&s, P0, vec![]);
    assert_eq!(s.stack.len(), 1);
    let s = pay(&resolve_top(&s), P0, Some(Payment::from_pool()));
    assert_eq!(pt(&s, proft), (Some(3), Some(3)));
}

// ----- Ruric Thar, Biomagus -------------------------------------------------

#[test]
fn ruric_thar_has_double_prowess_and_flying() {
    let s = Scenario::new()
        .battlefield(P0, &[RURIC_THAR_BIOMAGUS])
        .hand(P0, &[OPT])
        .mana(P0, ManaType::Blue, 1)
        .library(P0, &[ISLAND; 2])
        .build();
    let ruric = s.find_on_battlefield(P0, &RURIC_THAR_BIOMAGUS).unwrap();
    assert!(s.has_keyword(ruric, Keyword::Flying));
    assert_eq!(pt(&s, ruric), (Some(4), Some(6)));
    let s = cast(&s, P0, &OPT, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 3, "two prowess triggers");
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(pt(&s, ruric), (Some(6), Some(8)));
}

#[test]
fn ruric_thar_draws_when_an_opponents_spell_or_ability_targets_it() {
    let s = Scenario::new()
        .battlefield(P0, &[RURIC_THAR_BIOMAGUS])
        .hand(P1, &[LIGHTNING_BOLT])
        .battlefield(P1, &[HAPATRA_THE_DESERT_FROST])
        .mana(P1, ManaType::Red, 1)
        .mana(P1, ManaType::Blue, 3)
        .library(P0, &[ISLAND; 3])
        .active_player(P1)
        .build();
    let ruric = s.find_on_battlefield(P0, &RURIC_THAR_BIOMAGUS).unwrap();
    let hapatra = s
        .find_on_battlefield(P1, &HAPATRA_THE_DESERT_FROST)
        .unwrap();
    let spell = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(ruric)],
        Payment::from_pool(),
    );
    assert_eq!(spell.stack.len(), 2, "a spell");
    let ability = activate(
        &s,
        P1,
        hapatra,
        1,
        vec![Target::Object(ruric)],
        Payment::from_pool(),
    )
    .unwrap();
    assert_eq!(ability.stack.len(), 2, "an ability");
    let ability = resolve_top(&ability);
    assert_eq!(hand(&ability, P0), 1);
}

#[test]
fn ruric_thar_ignores_its_controllers_own_targeting() {
    let s = Scenario::new()
        .battlefield(P0, &[RURIC_THAR_BIOMAGUS])
        .hand(P0, &[GIANT_GROWTH])
        .mana(P0, ManaType::Green, 1)
        .build();
    let ruric = s.find_on_battlefield(P0, &RURIC_THAR_BIOMAGUS).unwrap();
    let s = cast(
        &s,
        P0,
        &GIANT_GROWTH,
        vec![Target::Object(ruric)],
        Payment::from_pool(),
    );
    assert_eq!(
        s.stack.len(),
        3,
        "the spell and two prowess triggers, no draw"
    );
}

// ----- Samut, Tyrant of Naktamun --------------------------------------------

#[test]
fn samut_gives_instants_split_second() {
    let s = Scenario::new()
        .battlefield(P0, &[SAMUT_TYRANT_OF_NAKTAMUN, ARNI_HUMBLE_SCRIBE])
        .hand(P0, &[OPT])
        .hand(P1, &[CANCEL])
        .mana(P0, ManaType::Blue, 1)
        .mana(P1, ManaType::Blue, 3)
        .library(P0, &[ISLAND; 3])
        .build();
    let samut = s
        .find_on_battlefield(P0, &SAMUT_TYRANT_OF_NAKTAMUN)
        .unwrap();
    assert_eq!(pt(&s, samut), (Some(2), Some(1)));
    let s = cast(&s, P0, &OPT, vec![], Payment::from_pool());
    let opt = on_stack(&s, "Opt").unwrap();
    assert!(s.has_keyword(opt, Keyword::SplitSecond));
    // No abilities either (Arni's loot).
    let arni = s.find_on_battlefield(P0, &ARNI_HUMBLE_SCRIBE).unwrap();
    assert!(activate(&s, P0, arni, 1, vec![], Payment::from_pool()).is_err());
    let s = apply(&s, GameAction::pass(P0), &ApplyFlags::NONE).unwrap();
    assert!(
        try_cast(
            &s,
            P1,
            &CANCEL,
            vec![Target::Object(opt)],
            Payment::from_pool()
        )
        .is_err()
    );
}

#[test]
fn samut_leaves_creature_spells_and_opponents_spells_alone() {
    let s = Scenario::new()
        .battlefield(P0, &[SAMUT_TYRANT_OF_NAKTAMUN])
        .hand(P0, &[BEAR_CUB])
        .hand(P1, &[CANCEL])
        .mana(P0, ManaType::Green, 2)
        .mana(P1, ManaType::Blue, 3)
        .build();
    let s = cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool());
    let bear = on_stack(&s, "Bear Cub").unwrap();
    let s = apply(&s, GameAction::pass(P0), &ApplyFlags::NONE).unwrap();
    let s = cast(
        &s,
        P1,
        &CANCEL,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    );
    let cancel = on_stack(&s, "Cancel").unwrap();
    assert!(
        !s.has_keyword(cancel, Keyword::SplitSecond),
        "an opponent's instant"
    );
}

// ----- Tetsuko Umezawa, Fugitive --------------------------------------------

#[test]
fn tetsuko_makes_small_creatures_unblockable() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[TETSUKO_UMEZAWA_FUGITIVE, SAVANNAH_LIONS, BEAR_CUB])
        .battlefield(P1, &[YARGLE_GOLIATH_OF_OTARIA])
        .build();
    let tetsuko = s
        .find_on_battlefield(P0, &TETSUKO_UMEZAWA_FUGITIVE)
        .unwrap();
    assert_eq!(pt(&s, tetsuko), (Some(1), Some(3)));
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let yargle = s
        .find_on_battlefield(P1, &YARGLE_GOLIATH_OF_OTARIA)
        .unwrap();
    let s = attack(&s, P0, &[tetsuko, lions, bear], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let block = |attacker| {
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: yargle,
                    attacker,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(block(tetsuko).is_err(), "power 1");
    assert!(block(lions).is_err(), "toughness 1");
    assert!(block(bear).is_ok(), "a 2/2");
}

// ----- Traxos, Academy Guardian ---------------------------------------------

#[test]
fn traxos_costs_two_less_after_a_noncreature_spell() {
    let s = Scenario::new()
        .hand(P0, &[TRAXOS_ACADEMY_GUARDIAN, OPT])
        .mana(P0, ManaType::Blue, 3)
        .library(P0, &[ISLAND; 2])
        .build();
    let without = Scenario::new()
        .hand(P0, &[TRAXOS_ACADEMY_GUARDIAN])
        .mana(P0, ManaType::Blue, 2)
        .build();
    assert!(
        try_cast(
            &without,
            P0,
            &TRAXOS_ACADEMY_GUARDIAN,
            vec![],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(&s, P0, &OPT, vec![], Payment::from_pool()));
    let s = choose(&s, P0, vec![]);
    let s = resolve_top(&cast(
        &s,
        P0,
        &TRAXOS_ACADEMY_GUARDIAN,
        vec![],
        Payment::from_pool(),
    ));
    let traxos = s.find_on_battlefield(P0, &TRAXOS_ACADEMY_GUARDIAN).unwrap();
    assert_eq!(pt(&s, traxos), (Some(1), Some(5)));
    assert!(s.has_keyword(traxos, Keyword::Flying));
    assert!(s.has_keyword(traxos, Keyword::Vigilance));
    assert!(
        s.characteristics(traxos)
            .unwrap()
            .has_type(CardType::Artifact)
    );
}

#[test]
fn traxos_has_prowess() {
    let s = Scenario::new()
        .battlefield(P0, &[TRAXOS_ACADEMY_GUARDIAN])
        .hand(P0, &[OPT])
        .mana(P0, ManaType::Blue, 1)
        .library(P0, &[ISLAND; 2])
        .build();
    let traxos = s.find_on_battlefield(P0, &TRAXOS_ACADEMY_GUARDIAN).unwrap();
    let s = resolve_top(&cast(&s, P0, &OPT, vec![], Payment::from_pool()));
    assert_eq!(pt(&s, traxos), (Some(2), Some(6)));
}

// ----- Way of the Cryomancer ------------------------------------------------

#[test]
fn way_of_the_cryomancer_empowers_and_lets_planeswalkers_copy_the_next_spell() {
    let s = Scenario::new()
        .hand(P0, &[WAY_OF_THE_CRYOMANCER, LIGHTNING_BOLT])
        .mana(P0, ManaType::Blue, 3)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &WAY_OF_THE_CRYOMANCER,
        vec![],
        Payment::from_pool(),
    )));
    let jace = jace_tokens(&s, P0)[0];
    assert_eq!(loyalty(&s, jace), 5);
    // The granted [−3] is the Jace token's third ability.
    let s = resolve_top(&activate(&s, P0, jace, 2, vec![], Payment::from_pool()).unwrap());
    assert_eq!(loyalty(&s, jace), 2);
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2, "the delayed trigger");
    let s = resolve_top(&s);
    // Keep the copy's target.
    let s = if matches!(s.pending, Some(Decision::EffectChoice { .. })) {
        choose_targets(&s, P0, vec![Target::Player(P1)])
    } else {
        s
    };
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.player(P1).life, 14);
}

#[test]
fn way_of_the_cryomancer_delayed_trigger_expires_at_end_of_turn() {
    // "When you next cast an instant or sorcery spell this turn": a spell cast
    // on a later turn isn't copied (603.7b).
    let s = Scenario::new()
        .hand(P0, &[WAY_OF_THE_CRYOMANCER, LIGHTNING_BOLT])
        .battlefield(P0, &[MOUNTAIN])
        .mana(P0, ManaType::Blue, 3)
        .library(P0, &[ISLAND; 5])
        .library(P1, &[ISLAND; 5])
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &WAY_OF_THE_CRYOMANCER,
        vec![],
        Payment::from_pool(),
    )));
    let jace = jace_tokens(&s, P0)[0];
    let s = resolve_top(&activate(&s, P0, jace, 2, vec![], Payment::from_pool()).unwrap());
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain && s.priority.is_some()
    });
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::tap(&[mountain]),
    );
    assert_eq!(s.stack.len(), 1, "no delayed trigger carried over");
}

// ----- Way of the Mind Sculptor ---------------------------------------------

#[test]
fn way_of_the_mind_sculptor_draws_when_two_or_more_loyalty_is_removed() {
    let s = Scenario::new()
        .hand(P0, &[WAY_OF_THE_MIND_SCULPTOR])
        .battlefield(P0, &[THE_THEORIST_JACE_BELEREN])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Blue, 5)
        .library(P0, &[ISLAND; 5])
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &WAY_OF_THE_MIND_SCULPTOR,
        vec![],
        Payment::from_pool(),
    )));
    let token = jace_tokens(&s, P0)[0];
    assert_eq!(loyalty(&s, token), 5);
    let theorist = s
        .find_on_battlefield(P0, &THE_THEORIST_JACE_BELEREN)
        .unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    // [+1]: no trigger.
    let plus = activate(&s, P0, theorist, 1, vec![], Payment::from_pool()).unwrap();
    assert_eq!(plus.stack.len(), 1);
    // [−1] on the token: one counter, no trigger.
    let minus_one = activate(&s, P0, token, 0, vec![], Payment::from_pool()).unwrap();
    assert_eq!(minus_one.stack.len(), 1);
    // [−2]: a draw trigger above it.
    let minus_two = activate(
        &s,
        P0,
        theorist,
        2,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    )
    .unwrap();
    assert_eq!(minus_two.stack.len(), 2);
    let before = hand(&minus_two, P0);
    let drew = resolve_top(&minus_two);
    assert_eq!(hand(&drew, P0), before + 1);
}

// ----- Yargle, Goliath of Otaria --------------------------------------------

#[test]
fn yargle_is_a_legendary_three_nine() {
    let s = Scenario::new()
        .hand(P0, &[YARGLE_GOLIATH_OF_OTARIA])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &YARGLE_GOLIATH_OF_OTARIA,
        vec![],
        Payment::from_pool(),
    ));
    let yargle = s
        .find_on_battlefield(P0, &YARGLE_GOLIATH_OF_OTARIA)
        .unwrap();
    assert_eq!(pt(&s, yargle), (Some(3), Some(9)));
    assert!(s.characteristics(yargle).unwrap().is_legendary());
}

// ----- Yuriko, Hope from the Shadows ----------------------------------------

#[test]
fn yuriko_shrinks_by_graveyard_size_or_surveils_two() {
    let s = Scenario::new()
        .step(Step::Upkeep)
        .hand(P0, &[YURIKO_HOPE_FROM_THE_SHADOWS])
        .graveyard(P0, &[ISLAND; 3])
        .battlefield(P1, &[YARGLE_GOLIATH_OF_OTARIA])
        .library(P0, &[ISLAND; 3])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let yargle = s
        .find_on_battlefield(P1, &YARGLE_GOLIATH_OF_OTARIA)
        .unwrap();
    // Flash.
    let s = resolve_top(&cast(
        &s,
        P0,
        &YURIKO_HOPE_FROM_THE_SHADOWS,
        vec![],
        Payment::from_pool(),
    ));
    let yuriko = s
        .find_on_battlefield(P0, &YURIKO_HOPE_FROM_THE_SHADOWS)
        .unwrap();
    assert_eq!(pt(&s, yuriko), (Some(1), Some(1)));
    let shrink = resolve_top(&choose_targets(
        &option(&s, P0, 0),
        P0,
        vec![Target::Object(yargle)],
    ));
    assert_eq!(pt(&shrink, yargle), (Some(0), Some(9)), "-3/-0");
    let surveil = resolve_top(&option(&s, P0, 1));
    assert!(matches!(
        surveil.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Surveil { ref looked },
            ..
        }) if looked.len() == 2
    ));
}

// ----- Split second (rule 702.61) and ward on abilities (702.21a) ----------

#[test]
fn split_second_still_allows_mana_abilities() {
    let s = Scenario::new()
        .battlefield(P0, &[SAMUT_TYRANT_OF_NAKTAMUN, ISLAND])
        .hand(P0, &[OPT])
        .mana(P0, ManaType::Blue, 1)
        .library(P0, &[ISLAND; 2])
        .build();
    let island = s.find_on_battlefield(P0, &ISLAND).unwrap();
    let s = cast(&s, P0, &OPT, vec![], Payment::from_pool());
    assert!(activate(&s, P0, island, 0, vec![], Payment::from_pool()).is_ok());
}

#[test]
fn ruric_thar_draws_when_an_opponents_triggered_ability_targets_it() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[RURIC_THAR_BIOMAGUS])
        .hand(P1, &[HAPATRA_THE_DESERT_FROST])
        .mana(P1, ManaType::Blue, 4)
        .library(P0, &[ISLAND; 3])
        .build();
    let ruric = s.find_on_battlefield(P0, &RURIC_THAR_BIOMAGUS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P1,
        &HAPATRA_THE_DESERT_FROST,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P1, vec![Target::Object(ruric)]);
    assert_eq!(s.stack.len(), 2, "Hapatra's trigger and Ruric Thar's");
    let s = resolve_top(&s);
    assert_eq!(hand(&s, P0), 1);
}

/// Rule 101.4: Arc of Fortune's players decide, the active player first,
/// before anyone discards.
#[test]
fn arc_of_fortune_is_decided_before_any_discard() {
    let s = Scenario::new()
        .battlefield(P0, &[VARIABLE_CHASER_ARC_OF_FORTUNE])
        .prepared(P0, &VARIABLE_CHASER_ARC_OF_FORTUNE)
        .hand(P0, &[FOREST])
        .hand(P1, &[FOREST, FOREST])
        .library(P0, &[ISLAND; 8])
        .library(P1, &[ISLAND; 8])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let chaser = bf(&s, P0, &VARIABLE_CHASER_ARC_OF_FORTUNE);
    let s = cast_prepared(&s, P0, chaser, vec![], Payment::from_pool()).unwrap();
    let s = option(&resolve_top(&resolve_top(&s)), P0, 1);
    assert_eq!(s.player(P0).hand.len(), 1);
    let s = option(&s, P1, 1);
    assert_eq!(s.player(P0).hand.len(), 7);
    assert_eq!(s.player(P1).hand.len(), 7);
}
