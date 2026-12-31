//! Behaviour tests for the blue Marvel Super Heroes Commander (MSC)
//! cards, each checked against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn blue_id(name: &str) -> OracleId {
    OracleId::new(format!("test-msc-blue-{name}"))
}

/// A noncreature spell for {0} that draws `n` cards.
fn blue_draws(name: &str, n: i32) -> CardDefinition {
    CardDefinition::instant(blue_id(name), name, "{0}")
        .spell(vec![], mtg_engine::effect::Effect::draw(n))
}

/// A noncreature spell for {0} that does nothing.
fn blue_trick() -> CardDefinition {
    CardDefinition::instant(blue_id("trick"), "Test Trick", "{0}")
        .spell(vec![], mtg_engine::effect::Effect::Sequence(vec![]))
}

fn blue_creature(name: &str, cost: &str, types: &[&str], p: i32, t: i32) -> CardDefinition {
    CardDefinition::creature(blue_id(name), name, cost, types, p, t)
}

/// Casts the runtime card from P0's hand, without targets, and resolves
/// everything until the stack is empty or a choice is asked.
fn blue_run(s: &GameState, name: &str) -> GameState {
    resolve_stack(&cast(s, P0, &blue_id(name), vec![], Payment::from_pool()))
}

fn blue_t(ids: &[ObjectId]) -> Vec<Target> {
    ids.iter().map(|id| Target::Object(*id)).collect()
}

fn blue_plus(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// The topmost ability on the stack, as a target.
fn blue_ability(s: &GameState) -> ObjectId {
    s.stack.last().unwrap().ability_id.expect("an ability")
}

/// An instant for {0} with one target.
fn blue_at(name: &str, target: TargetSpec, effect: mtg_engine::effect::Effect) -> CardDefinition {
    CardDefinition::instant(blue_id(name), name, "{0}").spell(vec![target], effect)
}

/// "Destroy target permanent", for {0}.
fn blue_kill() -> CardDefinition {
    let effect = mtg_engine::effect::Effect::Destroy(mtg_engine::effect::Objects::Target(0));
    blue_at("kill", TargetSpec::permanent(), effect)
}

/// "Counter target spell", for {0}.
fn blue_counterspell() -> CardDefinition {
    let effect = mtg_engine::effect::Effect::counter(0);
    blue_at("counter", TargetSpec::spell(), effect)
}

/// P0 casts the runtime instant at `target`, and it resolves.
fn blue_cast_at(s: &GameState, name: &str, target: ObjectId) -> GameState {
    let targets = vec![Target::Object(target)];
    resolve_top(&cast(s, P0, &blue_id(name), targets, Payment::from_pool()))
}

fn blue_stun() -> CounterKind {
    CounterKind::Named("stun".into())
}

fn blue_tapped(s: &GameState, id: ObjectId) -> bool {
    s.object(id).unwrap().tapped
}

fn blue_named(s: &GameState, player: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == player)
        .map(|o| o.id)
        .filter(|id| s.characteristics(*id).unwrap().name == name)
        .collect()
}

/// Whether these targets are refused for the trigger being put on the stack.
fn blue_refused(s: &GameState, targets: Vec<Target>) -> bool {
    apply(
        s,
        GameAction::ChooseTargets {
            player: P0,
            targets,
        },
        &ApplyFlags::NONE,
    )
    .is_err()
}

fn blue_asks_targets(s: &GameState) -> bool {
    matches!(s.pending, Some(Decision::TriggerTargets { .. }))
}

/// On to the beginning of combat, with whatever triggered there resolved up
/// to a choice.
fn blue_to_combat(s: &GameState) -> GameState {
    let s = advance_until(s, |s| s.turn.step == Step::BeginningOfCombat);
    resolve_stack(&s)
}

fn blue_teamwork(ids: &[ObjectId]) -> Payment {
    Payment {
        additional: vec![AdditionalCost::Teamwork(ids.to_vec())],
        ..Payment::from_pool()
    }
}

fn blue_turn(n: u32, step: Step) -> impl Fn(&GameState) -> bool {
    move |s| s.turn.number == n && s.turn.step == step && s.priority.is_some()
}

// ----- Ant-Man's Air Force --------------------------------------------------

#[test]
fn ant_mans_air_force_shrinks_up_to_one_creature() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ANT_MANS_AIR_FORCE])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let ants = bf(&s, P0, &ANT_MANS_AIR_FORCE);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = attack(&s, P0, &[ants], P1);
    let hit = resolve_top(&choose_targets(&s, P0, blue_t(&[angel])));
    assert_eq!(pt(&hit, angel), (3, 4));
    let none = resolve_top(&choose_targets(&s, P0, vec![]));
    assert_eq!(pt(&none, angel), (4, 4));
    // Until end of turn.
    let s = Scenario::new().unknown_library(P1, 3).add_to(&hit);
    let s = advance_until(&s, |s| s.turn.number == 2);
    assert_eq!(pt(&s, angel), (4, 4));
}

// ----- Atlantean Skirmisher -------------------------------------------------

#[test]
fn atlantean_skirmisher_connives_when_it_attacks() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ATLANTEAN_SKIRMISHER])
        .hand(P0, &[FOREST])
        .library(P0, &[LIGHTNING_BOLT, ISLAND])
        .build();
    let fish = bf(&s, P0, &ATLANTEAN_SKIRMISHER);
    let s = resolve_top(&attack(&s, P0, &[fish], P1));
    let bolt = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    // Rule 701.50a: a counter only for a nonland card.
    assert_eq!(pt(&choose(&s, P0, vec![bolt]), fish), (2, 3));
    assert_eq!(pt(&choose(&s, P0, vec![forest]), fish), (1, 2));
}

// ----- Blue Marvel, Adam Brashear -------------------------------------------

#[test]
fn blue_marvel_grows_on_the_second_draw_only() {
    let s = Scenario::new()
        .battlefield(P0, &[BLUE_MARVEL_ADAM_BRASHEAR])
        .card_in_hand(P0, blue_draws("one", 1))
        .card_in_hand(P0, blue_draws("another", 1))
        .card_in_hand(P0, blue_draws("three", 3))
        .unknown_library(P0, 10)
        .build();
    let marvel = bf(&s, P0, &BLUE_MARVEL_ADAM_BRASHEAR);
    let s = blue_run(&s, "one");
    assert_eq!(blue_plus(&s, marvel), 0);
    let s = blue_run(&s, "another");
    assert_eq!(blue_plus(&s, marvel), 1);
    let s = blue_run(&s, "three");
    assert_eq!(blue_plus(&s, marvel), 1, "once a turn");
}

#[test]
fn blue_marvel_has_ward_two() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[BLUE_MARVEL_ADAM_BRASHEAR])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 3)
        .build();
    let marvel = bf(&s, P0, &BLUE_MARVEL_ADAM_BRASHEAR);
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        blue_t(&[marvel]),
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let unpaid = resolve_stack(&pay(&s, P1, None));
    assert_eq!(unpaid.object(marvel).unwrap().damage, 0);
    let paid = resolve_stack(&pay(&s, P1, Some(Payment::from_pool())));
    assert_eq!(paid.object(marvel).unwrap().damage, 3);
}

// ----- Collector's Case -----------------------------------------------------

#[test]
fn collectors_case_stuns_and_taps() {
    let s = Scenario::new()
        .hand(P0, &[COLLECTORS_CASE])
        .battlefield(P1, &[SERRA_ANGEL, BEAR_CUB])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = play(&s, P0, &COLLECTORS_CASE, vec![]);
    let none = resolve_top(&choose_targets(&s, P0, vec![]));
    assert!(!blue_tapped(&none, angel), "up to one");
    let s = resolve_top(&choose_targets(&s, P0, blue_t(&[angel])));
    assert!(blue_tapped(&s, angel));
    assert_eq!(s.object(angel).unwrap().counter(&blue_stun()), 2);
    let s =
        resolve_top(&use_ability(&s, P0, &COLLECTORS_CASE, "Tap target", blue_t(&[bear])).unwrap());
    assert!(blue_tapped(&s, bear));
    assert_eq!(s.object(bear).unwrap().counter(&blue_stun()), 0);
}

// ----- Council of Reeds -----------------------------------------------------

#[test]
fn council_of_reeds_copies_itself_and_ignores_the_legend_rule() {
    let s = Scenario::new()
        .battlefield(P0, &[COUNCIL_OF_REEDS])
        .card_in_hand(P0, blue_trick())
        .build();
    let s = blue_to_combat(&blue_run(&s, "trick"));
    let reeds = blue_named(&s, P0, "Council of Reeds");
    assert_eq!(reeds.len(), 2, "both stay");
    assert!(s.pending.is_none());
    assert!(
        reeds
            .iter()
            .all(|id| s.characteristics(*id).unwrap().is_legendary())
    );
}

#[test]
fn council_of_reeds_needs_a_noncreature_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[COUNCIL_OF_REEDS])
        .card_in_hand(P0, blue_creature("bear", "{0}", &["Bear"], 2, 2))
        .build();
    let s = blue_run(&s, "bear");
    let s = advance_until(&s, |s| s.turn.step == Step::BeginningOfCombat);
    assert!(s.stack.is_empty());
}

#[test]
fn council_of_reeds_spares_creatures_only() {
    // Two legendary artifacts with one name: the legend rule asks.
    let relic = || CardDefinition::artifact(blue_id("relic"), "Test Relic", "{0}").legendary();
    let s = Scenario::new()
        .battlefield(P0, &[COUNCIL_OF_REEDS])
        .permanent(P0, relic())
        .card_in_hand(P0, relic())
        .build();
    let s = blue_run(&s, "relic");
    assert!(matches!(s.pending, Some(Decision::LegendRule { .. })));
}

// ----- Daughter of the Deep -------------------------------------------------

#[test]
fn daughter_of_the_deep_makes_a_merfolk_on_the_second_draw() {
    let s = Scenario::new()
        .battlefield(P0, &[DAUGHTER_OF_THE_DEEP])
        .card_in_hand(P0, blue_draws("one", 1))
        .card_in_hand(P0, blue_draws("three", 3))
        .unknown_library(P0, 10)
        .build();
    let merfolk = |s: &GameState| s.find_on_battlefield(P0, &cards::token_ids::MERFOLK_1_1_BLUE);
    let s = blue_run(&s, "one");
    assert!(merfolk(&s).is_none());
    let s = blue_run(&s, "three");
    let token = merfolk(&s).unwrap();
    assert_eq!(pt(&s, token), (1, 1));
    assert_eq!(s.battlefield.len(), 2, "one token");
}

#[test]
fn daughter_of_the_deep_makes_a_merfolk_unblockable() {
    let s = Scenario::new()
        .battlefield(P0, &[DAUGHTER_OF_THE_DEEP, NAMORA_THE_SEA_QUEEN, BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let namora = bf(&s, P0, &NAMORA_THE_SEA_QUEEN);
    let bear = bf(&s, P0, &BEAR_CUB);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let ability = "can't be blocked";
    assert!(use_ability(&s, P0, &DAUGHTER_OF_THE_DEEP, ability, blue_t(&[bear])).is_err());
    let s = use_ability(&s, P0, &DAUGHTER_OF_THE_DEEP, ability, blue_t(&[namora])).unwrap();
    let s = to_declare_attackers(&resolve_top(&s));
    let s = to_declare_blockers(&attack(&s, P0, &[namora, bear], P1));
    assert!(try_declare_blocks(&s, P1, &[(angel, namora)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(angel, bear)]).is_ok());
}

// ----- Dismissive Denial ----------------------------------------------------

#[test]
fn dismissive_denial_counters_a_spell() {
    let s = Scenario::new()
        .hand(P0, &[DISMISSIVE_DENIAL])
        .card_in_hand(P0, blue_creature("bear", "{0}", &["Bear"], 2, 2))
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = cast(&s, P0, &blue_id("bear"), vec![], Payment::from_pool());
    let bear = spell_at(&s, 0);
    let s = play(&s, P0, &DISMISSIVE_DENIAL, blue_t(&[bear]));
    assert!(s.stack.is_empty());
    assert!(s.find_in_graveyard(P0, &blue_id("bear")).is_some());
}

#[test]
fn dismissive_denial_landcycles_for_a_basic() {
    let s = Scenario::new()
        .hand(P0, &[DISMISSIVE_DENIAL])
        .library(P0, &[SERRA_ANGEL, ISLAND, FOREST])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let card = s.find_in_hand(P0, &DISMISSIVE_DENIAL).unwrap();
    let i = ability_index(&s, card, "cycling");
    let s = resolve_top(&activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap());
    let island = find_in_library(&s, P0, &ISLAND).unwrap();
    let s = choose(&s, P0, vec![island]);
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    assert!(s.find_in_graveyard(P0, &DISMISSIVE_DENIAL).is_some());
}

// ----- Extract Power --------------------------------------------------------

#[test]
fn extract_power_plays_both_top_cards_free() {
    let s = Scenario::new()
        .hand(P0, &[EXTRACT_POWER])
        .library(P0, &[FOREST, ISLAND])
        .library(P1, &[SERRA_ANGEL, ISLAND])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let s = play(&s, P0, &EXTRACT_POWER, vec![]);
    let s = resolve_stack(&s);
    let forest = exiled(&s, &FOREST);
    let angel = exiled(&s, &SERRA_ANGEL);
    assert_eq!(s.exile.len(), 2);
    // Rule 406.3: face down; only the player told to look sees them.
    for card in [forest, angel] {
        assert!(s.object(card).unwrap().face_down);
        assert!(s.visible_to(card, P0) && !s.visible_to(card, P1));
    }
    let s = act(&s, GameAction::play_land(P0, forest).build());
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
    let s = resolve_top(&cast_from(&s, P0, angel, vec![], free()).unwrap());
    let angel = bf(&s, P0, &SERRA_ANGEL);
    assert_eq!(s.object(angel).unwrap().owner, P1);
}

#[test]
fn extract_power_lasts_while_they_remain_exiled() {
    let s = Scenario::new()
        .hand(P0, &[EXTRACT_POWER])
        .library(P0, &[LIGHTNING_BOLT, ISLAND, ISLAND, ISLAND])
        .library(P1, &[ISLAND; 5])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let s = resolve_stack(&play(&s, P0, &EXTRACT_POWER, vec![]));
    let s = advance_until(&s, blue_turn(3, Step::PrecombatMain));
    let bolt = exiled(&s, &LIGHTNING_BOLT);
    let s = resolve_top(&cast_from(&s, P0, bolt, vec![Target::Player(P1)], free()).unwrap());
    assert_eq!(s.player(P1).life, 17);
}

// ----- Fantastic Bounce -----------------------------------------------------

#[test]
fn fantastic_bounce_is_cheaper_against_a_tapped_creature() {
    let s = Scenario::new()
        .hand(P0, &[FANTASTIC_BOUNCE])
        .battlefield(P1, &[SERRA_ANGEL])
        .battlefield_tapped(P1, &[BEAR_CUB, CHROMATIC_SPHERE])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let try_it = |id| {
        try_cast(
            &s,
            P0,
            &FANTASTIC_BOUNCE,
            blue_t(&[id]),
            Payment::from_pool(),
        )
    };
    assert!(try_it(bf(&s, P1, &SERRA_ANGEL)).is_err(), "untapped");
    assert!(
        try_it(bf(&s, P1, &CHROMATIC_SPHERE)).is_err(),
        "not a creature"
    );
    let s = resolve_top(&try_it(bf(&s, P1, &BEAR_CUB)).unwrap());
    assert!(s.find_in_hand(P1, &BEAR_CUB).is_some());
    assert_eq!(s.player(P0).hand.len(), 1);
}

#[test]
fn fantastic_bounce_returns_any_nonland_permanent_at_full_price() {
    let s = Scenario::new()
        .hand(P0, &[FANTASTIC_BOUNCE])
        .battlefield(P1, &[CHROMATIC_SPHERE, FOREST])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Blue, 4)
        .build();
    let forest = bf(&s, P1, &FOREST);
    let sphere = bf(&s, P1, &CHROMATIC_SPHERE);
    let bounce = &FANTASTIC_BOUNCE;
    assert!(try_cast(&s, P0, bounce, blue_t(&[forest]), Payment::from_pool()).is_err());
    let s = play(&s, P0, bounce, blue_t(&[sphere]));
    assert!(s.find_in_hand(P1, &CHROMATIC_SPHERE).is_some());
}

// ----- Fantastic Elasticity -------------------------------------------------

#[test]
fn fantastic_elasticity_bounces_then_rebounds() {
    let s = Scenario::new()
        .hand(P0, &[FANTASTIC_ELASTICITY])
        .graveyard(P0, &[LIGHTNING_BOLT, BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &FANTASTIC_ELASTICITY,
        blue_t(&[angel]),
        Payment::from_pool(),
        Some(0),
    ));
    assert!(s.find_in_hand(P1, &SERRA_ANGEL).is_some());
    let card = exiled(&s, &FANTASTIC_ELASTICITY);
    // Rule 702.88a: at the beginning of your next upkeep.
    let s = advance_until(&s, |s| s.turn.number == 3 && s.pending.is_some());
    assert_eq!(s.turn.step, Step::Upkeep);
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let s = act(
        &s,
        GameAction::cast(P0, card)
            .targets(blue_t(&[bolt]))
            .payment(free())
            .mode(Some(1))
            .build(),
    );
    let s = resolve_stack(&s);
    assert!(s.find_in_hand(P0, &LIGHTNING_BOLT).is_some());
    assert!(
        s.find_in_graveyard(P0, &FANTASTIC_ELASTICITY).is_some(),
        "not cast from hand"
    );
}

#[test]
fn fantastic_elasticity_returns_only_an_instant_or_sorcery() {
    let s = Scenario::new()
        .hand(P0, &[FANTASTIC_ELASTICITY])
        .graveyard(P0, &[BEAR_CUB])
        .graveyard(P1, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let card = s.find_in_hand(P0, &FANTASTIC_ELASTICITY).unwrap();
    for id in [
        s.find_in_graveyard(P0, &BEAR_CUB).unwrap(),
        s.find_in_graveyard(P1, &LIGHTNING_BOLT).unwrap(),
    ] {
        let cast = GameAction::cast(P0, card)
            .targets(blue_t(&[id]))
            .mode(Some(1))
            .build();
        assert!(apply(&s, cast, &ApplyFlags::NONE).is_err());
    }
}

// ----- Glorious Purpose -----------------------------------------------------

fn blue_purpose(plans: u32) -> GameState {
    Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GLORIOUS_PURPOSE, ATLANTEAN_SKIRMISHER])
        .counters(
            P0,
            &GLORIOUS_PURPOSE,
            CounterKind::Named("plan".into()),
            plans,
        )
        .hand(P0, &[FOREST, DISENCHANT])
        .library(
            P0,
            &[
                ISLAND,
                LIGHTNING_BOLT,
                LAVA_SPIKE,
                PLAINS,
                BEAR_CUB,
                SERRA_ANGEL,
            ],
        )
        .mana(P0, ManaType::White, 2)
        .build()
}

/// The Skirmisher attacks and connives, discarding a land; stops with the
/// Purpose's trigger on the stack.
fn blue_purpose_connive(s: &GameState) -> GameState {
    let fish = bf(s, P0, &ATLANTEAN_SKIRMISHER);
    let s = resolve_top(&attack(s, P0, &[fish], P1));
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    choose(&s, P0, vec![forest])
}

#[test]
fn glorious_purpose_counts_connives() {
    let s = resolve_stack(&blue_purpose_connive(&blue_purpose(1)));
    let fish = bf(&s, P0, &ATLANTEAN_SKIRMISHER);
    assert_eq!(
        blue_plus(&s, fish),
        1,
        "the Purpose's, for a land discarded"
    );
    let purpose = s.object(bf(&s, P0, &GLORIOUS_PURPOSE)).unwrap();
    assert_eq!(purpose.counter(&CounterKind::Named("plan".into())), 2);
}

#[test]
fn glorious_purpose_sixth_plan_casts_from_the_top_four() {
    let s = resolve_stack(&blue_purpose_connive(&blue_purpose(5)));
    assert!(s.find_on_battlefield(P0, &GLORIOUS_PURPOSE).is_none());
    assert!(s.find_in_graveyard(P0, &GLORIOUS_PURPOSE).is_some());
    assert_eq!(s.exile.len(), 4);
    let bolt = exiled(&s, &LIGHTNING_BOLT);
    let s = cast_from(&s, P0, bolt, vec![Target::Player(P1)], free()).unwrap();
    // No more: the rest into hand.
    let s = option(&s, P0, 0);
    assert!(s.exile.is_empty());
    for card in [&LAVA_SPIKE, &PLAINS, &BEAR_CUB] {
        assert!(s.find_in_hand(P0, card).is_some());
    }
    let s = resolve_stack(&s);
    assert_eq!(s.player(P1).life, 17);
    assert!(s.find_in_graveyard(P0, &LIGHTNING_BOLT).is_some());
    assert!(s.find_in_hand(P0, &SERRA_ANGEL).is_none(), "the fifth card");
}

#[test]
fn glorious_purpose_gone_in_response_exiles_nothing() {
    let s = resolve_top(&blue_purpose_connive(&blue_purpose(5)));
    assert_eq!(s.stack.len(), 1, "the sixth counter's trigger");
    let purpose = bf(&s, P0, &GLORIOUS_PURPOSE);
    let s = resolve_stack(&cast(
        &s,
        P0,
        &DISENCHANT,
        blue_t(&[purpose]),
        Payment::from_pool(),
    ));
    assert!(s.exile.is_empty() && s.pending.is_none());
}

// ----- Graviton, Fundamental Force ------------------------------------------

#[test]
fn graviton_gives_flying_or_taps() {
    let s = Scenario::new()
        .battlefield(P0, &[GRAVITON_FUNDAMENTAL_FORCE])
        .battlefield(P1, &[BEAR_CUB])
        .card_in_hand(P0, blue_draws("two", 2))
        .unknown_library(P0, 5)
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = blue_run(&s, "two");
    assert!(matches!(s.pending, Some(Decision::TriggerMode { .. })));
    let fly = resolve_top(&choose_targets(&option(&s, P0, 0), P0, blue_t(&[bear])));
    assert!(fly.has_keyword(bear, Keyword::Flying) && !blue_tapped(&fly, bear));
    let tap = resolve_top(&choose_targets(&option(&s, P0, 1), P0, blue_t(&[bear])));
    assert!(!tap.has_keyword(bear, Keyword::Flying) && blue_tapped(&tap, bear));
}

// ----- Happy Hogan, Bodyguard -----------------------------------------------

#[test]
fn happy_hogan_tucks_an_opponents_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[HAPPY_HOGAN_BODYGUARD])
        .library(P1, &[ISLAND, FOREST])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = play(&s, P0, &HAPPY_HOGAN_BODYGUARD, vec![]);
    assert!(blue_refused(&s, blue_t(&[bear])));
    let s = resolve_top(&choose_targets(&s, P0, blue_t(&[angel])));
    // The owner chooses: second from the top, or the bottom.
    for (answer, place) in [(0, 1), (1, 2)] {
        let s = option(&s, P1, answer);
        let card = s.player(P1).library[place];
        assert_eq!(s.object(card).unwrap().card.oracle_id, Some(SERRA_ANGEL));
    }
}

// ----- Helmut Zemo, Mastermind ----------------------------------------------

fn blue_zemo() -> GameState {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[HELMUT_ZEMO_MASTERMIND])
        .graveyard(P0, &[LIGHTNING_BOLT, MULTIVERSAL_RECRUITMENT, BEAR_CUB])
        .mana(P0, ManaType::Red, 1)
        .build();
    let zemo = bf(&s, P0, &HELMUT_ZEMO_MASTERMIND);
    let s = attack(&s, P0, &[zemo], P1);
    for card in [&MULTIVERSAL_RECRUITMENT, &BEAR_CUB] {
        let id = s.find_in_graveyard(P0, card).unwrap();
        assert!(blue_refused(&s, blue_t(&[id])));
    }
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    resolve_top(&choose_targets(&s, P0, blue_t(&[bolt])))
}

#[test]
fn helmut_zemo_casts_from_the_graveyard_for_its_cost() {
    let s = blue_zemo();
    let zemo = bf(&s, P0, &HELMUT_ZEMO_MASTERMIND);
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let target = vec![Target::Player(P1)];
    assert!(
        cast_from(&s, P0, bolt, target.clone(), free()).is_err(),
        "not free"
    );
    let s = cast_from(&s, P0, bolt, target, Payment::from_pool()).unwrap();
    assert_eq!(pt(&s, zemo), (3, 3));
    let s = resolve_stack(&s);
    assert_eq!(s.player(P1).life, 17);
    exiled(&s, &LIGHTNING_BOLT);
}

#[test]
fn helmut_zemo_declining_gets_no_counter() {
    let s = resolve_stack(&option(&blue_zemo(), P0, 0));
    assert_eq!(pt(&s, bf(&s, P0, &HELMUT_ZEMO_MASTERMIND)), (2, 2));
    assert!(s.find_in_graveyard(P0, &LIGHTNING_BOLT).is_some());
}

// ----- Immortus, Master of Eternity -----------------------------------------

#[test]
fn immortus_adds_blue_for_each_card_drawn() {
    let spell = CardDefinition::sorcery(blue_id("costly"), "Test Costly", "{U}{U}{U}")
        .spell(vec![], mtg_engine::effect::Effect::Sequence(vec![]));
    let s = Scenario::new()
        .battlefield(P0, &[IMMORTUS_MASTER_OF_ETERNITY])
        .card_in_hand(P0, blue_draws("three", 3))
        .card_in_hand(P0, spell)
        .card_in_hand(P0, blue_creature("fish", "{U}", &["Fish"], 1, 1))
        .unknown_library(P0, 10)
        .build();
    let immortus = bf(&s, P0, &IMMORTUS_MASTER_OF_ETERNITY);
    let tap = |s: &GameState| activate(s, P0, immortus, 0, vec![], Payment::default()).unwrap();
    let cast_it =
        |s: &GameState, name| try_cast(s, P0, &blue_id(name), vec![], Payment::from_pool());
    assert!(
        cast_it(&tap(&s), "costly").is_err(),
        "no card drawn this turn"
    );
    let s = tap(&blue_run(&s, "three"));
    assert!(cast_it(&s, "fish").is_err(), "a creature spell");
    assert!(cast_it(&s, "costly").is_ok());
}

/// Its mana kept by Upwelling into the next main phase still pays for a
/// noncreature spell and not for a creature spell.
#[test]
fn immortus_mana_kept_by_upwelling_keeps_its_restriction() {
    let s = Scenario::new()
        .battlefield(P0, &[IMMORTUS_MASTER_OF_ETERNITY, UPWELLING])
        .card_in_hand(P0, blue_draws("three", 3))
        .hand(P0, &[REACH_THROUGH_MISTS, FUGITIVE_WIZARD])
        .unknown_library(P0, 10)
        .build();
    let immortus = bf(&s, P0, &IMMORTUS_MASTER_OF_ETERNITY);
    let s = blue_run(&s, "three");
    let s = activate(&s, P0, immortus, 0, vec![], Payment::default()).unwrap();
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    let castable = |id: &OracleId| {
        let card = s.find_in_hand(P0, id).unwrap();
        mtg_engine::queries::can_cast(&s, card, false, None)
    };
    assert!(castable(&REACH_THROUGH_MISTS));
    assert!(!castable(&FUGITIVE_WIZARD));
}

#[test]
fn immortus_powers_up_once() {
    let s = Scenario::new()
        .battlefield(P0, &[IMMORTUS_MASTER_OF_ETERNITY])
        .hand(P0, &[BEAR_CUB, SERRA_ANGEL])
        .graveyard(P0, &[LIGHTNING_BOLT])
        .graveyard(P1, &[FOREST])
        .library(P0, &[ISLAND; 9])
        .library(P1, &[ISLAND; 9])
        .mana(P0, ManaType::Blue, 14)
        .build();
    let up = |s: &GameState| {
        use_ability(
            s,
            P0,
            &IMMORTUS_MASTER_OF_ETERNITY,
            "Each player shuffles",
            vec![],
        )
    };
    let s = resolve_stack(&up(&s).unwrap());
    let (a, b) = (s.player(P0), s.player(P1));
    assert_eq!((a.hand.len(), a.library.len()), (7, 5));
    assert_eq!((b.hand.len(), b.library.len()), (7, 3));
    assert!(a.graveyard.is_empty() && b.graveyard.is_empty());
    assert_eq!(pt(&s, bf(&s, P0, &IMMORTUS_MASTER_OF_ETERNITY)), (3, 3));
    assert!(up(&s).is_err(), "only once");
}

#[test]
fn immortus_power_up_is_cheaper_the_turn_he_enters() {
    let s = Scenario::new()
        .hand(P0, &[IMMORTUS_MASTER_OF_ETERNITY])
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .mana(P0, ManaType::Blue, 7)
        .build();
    // {2}{U}{U}, then {5}{U}{U} less {2}{U}{U}.
    let s = play(&s, P0, &IMMORTUS_MASTER_OF_ETERNITY, vec![]);
    let s = use_ability(
        &s,
        P0,
        &IMMORTUS_MASTER_OF_ETERNITY,
        "Each player shuffles",
        vec![],
    )
    .unwrap();
    assert_eq!(resolve_stack(&s).player(P1).hand.len(), 7);
}

// ----- Imperial Cosmographer ------------------------------------------------

#[test]
fn imperial_cosmographer_counts_leaving_without_dying() {
    let s = Scenario::new()
        .battlefield(P0, &[IMPERIAL_COSMOGRAPHER, BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[UNSUMMON, LIGHTNING_BOLT])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let kree = bf(&s, P0, &IMPERIAL_COSMOGRAPHER);
    let mine = blue_t(&[bf(&s, P0, &BEAR_CUB)]);
    let theirs = blue_t(&[bf(&s, P1, &BEAR_CUB)]);
    let after = |card, target: &Vec<Target>| {
        let s = cast(&s, P0, card, target.clone(), Payment::from_pool());
        blue_plus(&resolve_stack(&s), kree)
    };
    let (unsummon, bolt) = (UNSUMMON, LIGHTNING_BOLT);
    assert_eq!(after(&unsummon, &mine), 2);
    assert_eq!(after(&bolt, &mine), 0, "it died");
    assert_eq!(after(&unsummon, &theirs), 0, "not yours");
}

// ----- Impossible Man -------------------------------------------------------

#[test]
fn impossible_man_becomes_any_permanent_but_keeps_his_name() {
    let s = Scenario::new()
        .battlefield(P0, &[IMPOSSIBLE_MAN])
        .battlefield(P1, &[SERRA_ANGEL, FOREST])
        .unknown_library(P1, 3)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let man = bf(&s, P0, &IMPOSSIBLE_MAN);
    let copy = |id| {
        use_ability(&s, P0, &IMPOSSIBLE_MAN, "becomes a copy", blue_t(&[id]))
            .map(|s| resolve_top(&s))
    };
    assert!(copy(man).is_err(), "another permanent");
    let t = copy(bf(&s, P1, &SERRA_ANGEL)).unwrap();
    let c = t.characteristics(man).unwrap();
    assert_eq!(c.name, "Impossible Man");
    assert!(c.has_subtype("Angel") && !c.has_subtype("Alien"));
    assert!(!c.is_legendary());
    assert_eq!(pt(&t, man), (4, 4));
    assert!(t.has_keyword(man, Keyword::Vigilance));
    let t = advance_until(&t, |s| s.turn.number == 2);
    assert_eq!(pt(&t, man), (1, 4));
    let t = copy(bf(&s, P1, &FOREST)).unwrap();
    let c = t.characteristics(man).unwrap();
    assert!(c.has_type(CardType::Land) && !c.has_type(CardType::Creature));
    assert_eq!(c.name, "Impossible Man");
}

// ----- Iron Man, Armored Avenger --------------------------------------------

#[test]
fn iron_man_armored_avenger_puts_a_counter_for_each_draw() {
    let s = Scenario::new()
        .battlefield(P0, &[IRON_MAN_ARMORED_AVENGER])
        .battlefield(P1, &[BEAR_CUB])
        .card_in_hand(P0, blue_draws("two", 2))
        .unknown_library(P0, 5)
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    let iron = bf(&s, P0, &IRON_MAN_ARMORED_AVENGER);
    let s = blue_run(&s, "two");
    let s = choose_targets(&s, P0, blue_t(&[bear]));
    let s = resolve_stack(&choose_targets(&s, P0, blue_t(&[iron])));
    assert_eq!((blue_plus(&s, bear), blue_plus(&s, iron)), (1, 1));
}

#[test]
fn iron_man_armored_avenger_lifts_other_modified_attackers() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(
            P0,
            &[
                IRON_MAN_ARMORED_AVENGER,
                BEAR_CUB,
                SAVANNAH_LIONS,
                BRAVE_BRAWLER,
            ],
        )
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
        .counters(P0, &BRAVE_BRAWLER, CounterKind::PlusOnePlusOne, 1)
        .build();
    let [iron, bear, lions, home] = [
        &IRON_MAN_ARMORED_AVENGER,
        &BEAR_CUB,
        &SAVANNAH_LIONS,
        &BRAVE_BRAWLER,
    ]
    .map(|c| bf(&s, P0, c));
    let s = resolve_stack(&attack(&s, P0, &[iron, bear, lions], P1));
    assert!(s.has_keyword(bear, Keyword::Flying));
    assert!(!s.has_keyword(lions, Keyword::Flying), "not modified");
    assert!(!s.has_keyword(home, Keyword::Flying), "not attacking");
}

// ----- Iron Man, Bleeding Edge ----------------------------------------------

fn blue_relic(name: &str) -> CardDefinition {
    CardDefinition::artifact(blue_id(name), name, "{0}").legendary()
}

#[test]
fn iron_man_bleeding_edge_copies_one_artifact_spell_a_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[IRON_MAN_BLEEDING_EDGE])
        .card_in_hand(P0, blue_relic("Relic A"))
        .card_in_hand(P0, blue_relic("Relic B"))
        .card_in_hand(P0, blue_relic("Relic C"))
        .card_in_hand(P0, blue_trick())
        .build();
    let s = blue_run(&s, "trick");
    assert!(s.pending.is_none(), "not an artifact spell");
    // Declined: it may still be done for a later spell this turn.
    let s = resolve_stack(&option(&blue_run(&s, "Relic A"), P0, 0));
    assert_eq!(blue_named(&s, P0, "Relic A").len(), 1);
    let s = resolve_stack(&option(&blue_run(&s, "Relic B"), P0, 1));
    let relics = blue_named(&s, P0, "Relic B");
    assert_eq!(relics.len(), 2, "no legend rule");
    let legendary = |id: &&ObjectId| s.characteristics(**id).unwrap().is_legendary();
    assert_eq!(relics.iter().filter(legendary).count(), 1);
    // Once each turn.
    let s = blue_run(&s, "Relic C");
    assert!(s.pending.is_none());
    assert_eq!(blue_named(&s, P0, "Relic C").len(), 1);
}

// ----- Iron Man, Futurist Paragon -------------------------------------------

#[test]
fn iron_man_futurist_paragon_animates_for_good() {
    let s = Scenario::new()
        .battlefield(P0, &[IRON_MAN_FUTURIST_PARAGON, FOREST])
        .battlefield(P1, &[CHROMATIC_SPHERE])
        .unknown_library(P1, 3)
        .build();
    let sphere = bf(&s, P1, &CHROMATIC_SPHERE);
    let s = advance_until(&s, blue_asks_targets);
    assert_eq!(s.turn.step, Step::BeginningOfCombat);
    assert!(blue_refused(&s, blue_t(&[bf(&s, P0, &FOREST)])));
    let s = resolve_top(&choose_targets(&s, P0, blue_t(&[sphere])));
    let s = advance_until(&s, |s| s.turn.number == 2);
    let c = s.characteristics(sphere).unwrap();
    assert!(c.has_type(CardType::Artifact) && c.has_type(CardType::Creature));
    assert_eq!(pt(&s, sphere), (5, 5));
    assert!(s.has_keyword(sphere, Keyword::Flying));
}

#[test]
fn iron_man_futurist_paragon_keeps_a_creatures_types_and_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[IRON_MAN_FUTURIST_PARAGON, BEAR_CUB])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = advance_until(&s, blue_asks_targets);
    let s = resolve_top(&choose_targets(&s, P0, blue_t(&[bear])));
    let c = s.characteristics(bear).unwrap();
    assert!(c.has_type(CardType::Artifact) && c.has_subtype("Bear"));
    assert_eq!(pt(&s, bear), (6, 6));
}

// ----- Iron Man, Modern Marvel ----------------------------------------------

#[test]
fn iron_man_modern_marvel_leads_artifact_creatures() {
    for other in [A_I_M_BOT, CHROMATIC_SPHERE] {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[IRON_MAN_MODERN_MARVEL, BEAR_CUB])
            .battlefield(P0, std::slice::from_ref(&other))
            .battlefield(P1, &[A_I_M_BOT])
            .unknown_library(P0, 3)
            .build();
        let iron = bf(&s, P0, &IRON_MAN_MODERN_MARVEL);
        assert_eq!(pt(&s, iron), (3, 3));
        assert_eq!(pt(&s, bf(&s, P0, &BEAR_CUB)), (2, 2));
        assert_eq!(pt(&s, bf(&s, P1, &A_I_M_BOT)), (2, 3));
        let is_bot = other == A_I_M_BOT;
        if is_bot {
            assert_eq!(pt(&s, bf(&s, P0, &A_I_M_BOT)), (3, 4));
        }
        let s = resolve_stack(&attack(&s, P0, &[iron], P1));
        assert_eq!(s.player(P0).hand.len(), usize::from(is_bot));
    }
}

// ----- Jarvis, Earth's Mightiest Butler -------------------------------------

#[test]
fn jarvis_draws_for_hero_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[JARVIS_EARTHS_MIGHTIEST_BUTLER])
        .card_in_hand(P0, blue_creature("hero", "{0}", &["Human", "Hero"], 1, 1))
        .card_in_hand(P0, blue_creature("bear", "{0}", &["Bear"], 2, 2))
        .unknown_library(P0, 3)
        .build();
    assert_eq!(blue_run(&s, "hero").player(P0).hand.len(), 2);
    assert_eq!(blue_run(&s, "bear").player(P0).hand.len(), 1);
}

// ----- Living Lies of Loki --------------------------------------------------

#[test]
fn living_lies_of_loki_counts_other_illusions_and_draws() {
    let s = Scenario::new()
        .battlefield(P0, &[LIVING_LIES_OF_LOKI, LIVING_LIES_OF_LOKI, BEAR_CUB])
        .permanent(P0, blue_creature("mirage", "{0}", &["Illusion"], 1, 1))
        .battlefield(P1, &[LIVING_LIES_OF_LOKI])
        .hand(P0, &[LIGHTNING_BOLT])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Red, 1)
        .build();
    let lies = bf(&s, P0, &LIVING_LIES_OF_LOKI);
    assert_eq!(pt(&s, lies), (3, 3));
    assert_eq!(pt(&s, bf(&s, P1, &LIVING_LIES_OF_LOKI)), (1, 3));
    let s = resolve_stack(&play(&s, P0, &LIGHTNING_BOLT, blue_t(&[lies])));
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(pt(&s, bf(&s, P0, &LIVING_LIES_OF_LOKI)), (2, 3));
}

// ----- Lockjaw, Slobbering Teleporter ---------------------------------------

#[test]
fn lockjaw_teleports_past_blockers() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[LOCKJAW_SLOBBERING_TELEPORTER, BEAR_CUB, SAVANNAH_LIONS],
        )
        .battlefield(P1, &[SERRA_ANGEL])
        .card_in_hand(P0, blue_trick())
        .build();
    let [dog, bear, lions] =
        [&LOCKJAW_SLOBBERING_TELEPORTER, &BEAR_CUB, &SAVANNAH_LIONS].map(|c| bf(&s, P0, c));
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = blue_to_combat(&blue_run(&s, "trick"));
    assert_eq!(pt(&s, dog), (2, 2));
    assert!(blue_asks_targets(&s), "when you do");
    assert!(blue_refused(&s, blue_t(&[dog])));
    assert!(blue_refused(&s, blue_t(&[angel])));
    let blocks = |targets: Vec<Target>| {
        let s = resolve_stack(&choose_targets(&s, P0, targets));
        let s = attack(&to_declare_attackers(&s), P0, &[dog, bear, lions], P1);
        let s = to_declare_blockers(&s);
        [dog, bear, lions].map(|a| try_declare_blocks(&s, P1, &[(angel, a)]).is_ok())
    };
    assert_eq!(blocks(blue_t(&[bear])), [false, false, true]);
    assert_eq!(blocks(vec![]), [false, true, true]);
}

#[test]
fn lockjaw_needs_a_noncreature_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[LOCKJAW_SLOBBERING_TELEPORTER])
        .build();
    let s = blue_to_combat(&s);
    assert_eq!(pt(&s, bf(&s, P0, &LOCKJAW_SLOBBERING_TELEPORTER)), (1, 1));
}

// ----- Loki, Lord of Misrule ------------------------------------------------

#[test]
fn loki_lord_of_misrule_makes_every_other_creature_the_chosen_one() {
    let s = Scenario::new()
        .battlefield(P0, &[LOKI_LORD_OF_MISRULE, NAMORA_THE_SEA_QUEEN, BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .unknown_library(P1, 3)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let [loki, namora, bear] =
        [&LOKI_LORD_OF_MISRULE, &NAMORA_THE_SEA_QUEEN, &BEAR_CUB].map(|c| bf(&s, P0, c));
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let copy = "Choose target creature";
    assert!(use_ability(&s, P0, &LOKI_LORD_OF_MISRULE, copy, blue_t(&[angel])).is_err());
    let combat = advance_until(&s, |s| s.turn.step == Step::BeginningOfCombat);
    let combat = Scenario::new().mana(P0, ManaType::Blue, 1).add_to(&combat);
    assert!(
        use_ability(&combat, P0, &LOKI_LORD_OF_MISRULE, copy, blue_t(&[namora])).is_err(),
        "only as a sorcery"
    );
    let s = resolve_stack(
        &use_ability(&s, P0, &LOKI_LORD_OF_MISRULE, copy, blue_t(&[namora])).unwrap(),
    );
    assert!(s.pending.is_none(), "no legend rule");
    for id in [loki, bear] {
        let c = s.characteristics(id).unwrap();
        assert_eq!(c.name, "Namora, the Sea Queen");
        assert!(!c.is_legendary());
    }
    assert!(s.characteristics(namora).unwrap().is_legendary());
    assert_eq!(s.characteristics(angel).unwrap().name, "Serra Angel");
    let s = advance_until(&s, |s| s.turn.number == 2);
    assert_eq!(s.characteristics(bear).unwrap().name, "Bear Cub");
}

// ----- Mister Fantastic -----------------------------------------------------

#[test]
fn mister_fantastic_draws_and_copies_the_trigger_twice() {
    let s = Scenario::new()
        .battlefield(P0, &[MISTER_FANTASTIC, MOUNTAIN, FOREST, PLAINS, ISLAND])
        .card_in_hand(P0, blue_trick())
        .unknown_library(P0, 9)
        .build();
    let lands = [&MOUNTAIN, &FOREST, &PLAINS, &ISLAND].map(|c| bf(&s, P0, c));
    let reed = bf(&s, P0, &MISTER_FANTASTIC);
    let s = blue_run(&s, "trick");
    let s = advance_until(&s, |s| s.turn.step == Step::BeginningOfCombat);
    assert_eq!(s.stack.len(), 1);
    let trigger = blue_ability(&s);
    let i = ability_index(&s, reed, "Copy target triggered");
    let s = activate(&s, P0, reed, i, blue_t(&[trigger]), Payment::tap(&lands)).unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.stack.len(), 3, "the trigger and two copies");
    assert_eq!(resolve_stack(&s).player(P0).hand.len(), 3);
}

#[test]
fn mister_fantastic_needs_a_noncreature_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[MISTER_FANTASTIC])
        .unknown_library(P0, 9)
        .build();
    assert!(blue_to_combat(&s).player(P0).hand.is_empty());
}

// ----- Multiversal Recruitment ----------------------------------------------

#[test]
fn multiversal_recruitment_copies_nonlegendary_and_flashes_back() {
    let s = Scenario::new()
        .battlefield(P0, &[NAMORA_THE_SEA_QUEEN])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[MULTIVERSAL_RECRUITMENT])
        .mana(P0, ManaType::Blue, 11)
        .build();
    let namora = bf(&s, P0, &NAMORA_THE_SEA_QUEEN);
    let bear = bf(&s, P1, &BEAR_CUB);
    let card = &MULTIVERSAL_RECRUITMENT;
    assert!(try_cast(&s, P0, card, blue_t(&[bear]), Payment::from_pool()).is_err());
    let s = play(&s, P0, card, blue_t(&[namora]));
    assert!(s.pending.is_none(), "no legend rule");
    assert_eq!(blue_named(&s, P0, "Namora, the Sea Queen").len(), 2);
    let spell = s.find_in_graveyard(P0, card).unwrap();
    let flashback = Payment {
        alternative: Some(AlternativeCost::Flashback),
        ..Payment::from_pool()
    };
    let s = resolve_top(&cast_from(&s, P0, spell, blue_t(&[namora]), flashback).unwrap());
    assert_eq!(blue_named(&s, P0, "Namora, the Sea Queen").len(), 3);
    exiled(&s, card);
}

// ----- Mysterio's Mirage ----------------------------------------------------

#[test]
fn mysterios_mirage_makes_an_illusion_after_a_discard() {
    let s = Scenario::new()
        .battlefield(P0, &[MYSTERIOS_MIRAGE])
        .hand(P0, &[TIMELINE_INQUIRY])
        .library(P0, &[ISLAND; 5])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let villain = |s: &GameState| s.find_on_battlefield(P0, &cards::token_ids::ILLUSION_VILLAIN);
    let idle = through_end_step(&s);
    assert!(villain(&idle).is_none());
    let s = play(&s, P0, &TIMELINE_INQUIRY, vec![]);
    let island = s.find_in_hand(P0, &ISLAND).unwrap();
    let s = through_end_step(&choose(&s, P0, vec![island]));
    let token = villain(&s).unwrap();
    assert_eq!(pt(&s, token), (3, 3));
    let c = s.characteristics(token).unwrap();
    assert!(c.has_subtype("Illusion") && c.has_subtype("Villain"));
}

// ----- Namor, Scourge of the Seas -------------------------------------------

#[test]
fn namor_gives_grown_merfolk_flying_and_connives() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[NAMOR_SCOURGE_OF_THE_SEAS, ATLANTEAN_SKIRMISHER, BEAR_CUB],
        )
        .battlefield(P1, &[SHIPWRECK_PATROL])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
        .counters(P1, &SHIPWRECK_PATROL, CounterKind::PlusOnePlusOne, 1)
        .library(P0, &[LIGHTNING_BOLT, ISLAND])
        .build();
    let fish = bf(&s, P0, &ATLANTEAN_SKIRMISHER);
    let bear = bf(&s, P0, &BEAR_CUB);
    let theirs = bf(&s, P1, &SHIPWRECK_PATROL);
    assert!(!s.has_keyword(fish, Keyword::Flying), "no counter");
    assert!(!s.has_keyword(bear, Keyword::Flying), "no Merfolk");
    assert!(!s.has_keyword(theirs, Keyword::Flying), "not yours");
    let s = advance_until(&s, blue_asks_targets);
    assert_eq!(s.turn.step, Step::BeginningOfCombat);
    assert!(blue_refused(&s, blue_t(&[theirs])));
    // The one card in hand, the Bolt drawn, is discarded.
    let s = resolve_stack(&choose_targets(&s, P0, blue_t(&[fish])));
    assert!(s.find_in_graveyard(P0, &LIGHTNING_BOLT).is_some());
    assert_eq!(pt(&s, fish), (2, 3));
    assert!(s.has_keyword(fish, Keyword::Flying));
}

// ----- Namora, the Sea Queen ------------------------------------------------

#[test]
fn namora_powers_up_with_two_merfolk() {
    let s = Scenario::new()
        .battlefield(P0, &[NAMORA_THE_SEA_QUEEN])
        .mana(P0, ManaType::Blue, 12)
        .build();
    let up = |s: &GameState| use_ability(s, P0, &NAMORA_THE_SEA_QUEEN, "Power-up", vec![]);
    let s = resolve_stack(&up(&s).unwrap());
    assert_eq!(pt(&s, bf(&s, P0, &NAMORA_THE_SEA_QUEEN)), (3, 4));
    assert_eq!(s.battlefield.len(), 3);
    assert!(up(&s).is_err(), "only once");
}

// ----- Origin of Iron Man ---------------------------------------------------

#[test]
fn origin_of_iron_man_freezes_a_creature_while_it_remains() {
    let s = Scenario::new()
        .hand(P0, &[ORIGIN_OF_IRON_MAN])
        .battlefield(P1, &[SERRA_ANGEL])
        .library(P0, &[ISLAND; 9])
        .library(P1, &[ISLAND; 9])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = play(&s, P0, &ORIGIN_OF_IRON_MAN, vec![]);
    let s = resolve_top(&choose_targets(&s, P0, blue_t(&[angel])));
    assert!(blue_tapped(&s, angel));
    let s = advance_until(&s, blue_turn(2, Step::PrecombatMain));
    assert!(blue_tapped(&s, angel));
    let hand = s.player(P0).hand.len();
    // Turn 3: the draw step's card and chapter II's two.
    let s = advance_until(&s, blue_turn(3, Step::PrecombatMain));
    let s = resolve_stack(&s);
    assert_eq!(s.player(P0).hand.len(), hand + 3);
    let s = advance_until(&s, blue_turn(4, Step::PrecombatMain));
    assert!(blue_tapped(&s, angel));
    let s = advance_until(&s, blue_turn(5, Step::PrecombatMain));
    let mut s = resolve_stack(&s);
    if s.pending.is_some() {
        s = choose(&s, P0, vec![]);
    }
    let s = advance_until(&s, |s| s.turn.number == 6 && s.priority.is_some());
    assert!(s.find_on_battlefield(P0, &ORIGIN_OF_IRON_MAN).is_none());
    assert!(!blue_tapped(&s, angel), "the Saga left");
}

#[test]
fn origin_of_iron_man_chapter_three_puts_an_artifact_in() {
    let big = CardDefinition::artifact(blue_id("big"), "Test Colossus", "{6}");
    let s = Scenario::new()
        .battlefield(P0, &[ORIGIN_OF_IRON_MAN])
        .counters(P0, &ORIGIN_OF_IRON_MAN, CounterKind::lore(), 1)
        .hand(P0, &[IRON_MAN_BLEEDING_EDGE, BEAR_CUB])
        .card_in_hand(P0, big)
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .build();
    let s = advance_until(&s, blue_turn(3, Step::PrecombatMain));
    let s = resolve_top(&s);
    let iron = s.find_in_hand(P0, &IRON_MAN_BLEEDING_EDGE).unwrap();
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards {
            min, candidates, ..
        },
        ..
    }) = &s.pending
    else {
        panic!("expected the choice, got {:?}", s.pending);
    };
    assert_eq!((*min, candidates.as_slice()), (0, &[iron][..]));
    let s = choose(&s, P0, vec![iron]);
    assert!(s.find_on_battlefield(P0, &IRON_MAN_BLEEDING_EDGE).is_some());
    assert!(s.find_on_battlefield(P0, &ORIGIN_OF_IRON_MAN).is_none());
}

// ----- Pharaoh Rama-Tut -----------------------------------------------------

#[test]
fn pharaoh_rama_tut_connives_for_noncreature_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[PHARAOH_RAMA_TUT])
        .card_in_hand(P0, blue_trick())
        .card_in_hand(P0, blue_creature("bear", "{0}", &["Bear"], 2, 2))
        .library(P0, &[LIGHTNING_BOLT, ISLAND])
        .build();
    let rama = bf(&s, P0, &PHARAOH_RAMA_TUT);
    let t = blue_run(&s, "bear");
    assert!(t.pending.is_none() && t.player(P0).graveyard.is_empty());
    let s = blue_run(&s, "trick");
    let bolt = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    let s = choose(&s, P0, vec![bolt]);
    assert_eq!(pt(&s, rama), (5, 5));
}

// ----- Professor Hulk -------------------------------------------------------

#[test]
fn professor_hulk_draws_that_many() {
    let s = Scenario::new()
        .battlefield(P0, &[PROFESSOR_HULK])
        .battlefield(P1, &[BEAR_CUB])
        .unknown_library(P0, 9)
        .build();
    let hulk = bf(&s, P0, &PROFESSOR_HULK);
    let bear = bf(&s, P1, &BEAR_CUB);
    let hit = resolve_stack(&hit_unblocked(&s, hulk));
    assert_eq!(hit.player(P0).hand.len(), 6);
    // Blocked, only what tramples over.
    let s = attack(&to_declare_attackers(&s), P0, &[hulk], P1);
    let s = block(&to_declare_blockers(&s), P1, bear, hulk);
    let s = advance_until(&s, blue_turn(1, Step::CombatDamage));
    assert_eq!(resolve_stack(&s).player(P0).hand.len(), 4);
}

// ----- Quantum Reduction ----------------------------------------------------

#[test]
fn quantum_reduction_shrinks_and_silences() {
    let s = Scenario::new()
        .hand(P0, &[QUANTUM_REDUCTION])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = play(&s, P0, &QUANTUM_REDUCTION, blue_t(&[angel]));
    assert_eq!(pt(&s, angel), (-1, 4));
    assert!(!s.has_keyword(angel, Keyword::Flying));
    assert!(!s.has_keyword(angel, Keyword::Vigilance));
}

#[test]
fn quantum_reduction_has_flash_with_teamwork_only() {
    let s = Scenario::new()
        .step(Step::BeginningOfCombat)
        .hand(P0, &[QUANTUM_REDUCTION])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let try_it = |payment| try_cast(&s, P0, &QUANTUM_REDUCTION, blue_t(&[angel]), payment);
    assert!(try_it(Payment::from_pool()).is_err());
    let s = resolve_top(&try_it(blue_teamwork(&[bear])).unwrap());
    assert!(blue_tapped(&s, bear));
    assert_eq!(pt(&s, angel), (-1, 4));
}

// ----- Repulsor Bots --------------------------------------------------------

#[test]
fn repulsor_bots_return_up_to_two_others() {
    let s = Scenario::new()
        .hand(P0, &[REPULSOR_BOTS])
        .battlefield(P0, &[CHROMATIC_SPHERE, MYSTERIOS_MIRAGE])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let sphere = bf(&s, P0, &CHROMATIC_SPHERE);
    let mirage = bf(&s, P0, &MYSTERIOS_MIRAGE);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = play(&s, P0, &REPULSOR_BOTS, vec![]);
    let bots = bf(&s, P0, &REPULSOR_BOTS);
    assert!(blue_refused(&s, blue_t(&[bots])));
    assert!(blue_refused(&s, blue_t(&[mirage])));
    let none = resolve_top(&choose_targets(&s, P0, vec![]));
    assert_eq!(none.battlefield.len(), 4);
    let s = resolve_top(&choose_targets(&s, P0, blue_t(&[sphere, angel])));
    assert!(s.find_in_hand(P0, &CHROMATIC_SPHERE).is_some());
    assert!(s.find_in_hand(P1, &SERRA_ANGEL).is_some());
}

// ----- Rescue, Pepper Potts -------------------------------------------------

#[test]
fn rescue_grows_if_it_was_an_artifact() {
    let s = Scenario::new()
        .hand(P0, &[RESCUE_PEPPER_POTTS])
        .battlefield(P0, &[CHROMATIC_SPHERE, BEAR_CUB, A_I_M_BOT])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = play(&s, P0, &RESCUE_PEPPER_POTTS, vec![]);
    let rescue = bf(&s, P0, &RESCUE_PEPPER_POTTS);
    assert!(blue_refused(&s, blue_t(&[angel])));
    assert!(blue_refused(&s, blue_t(&[rescue])));
    for (card, counters) in [(&CHROMATIC_SPHERE, 1), (&A_I_M_BOT, 1), (&BEAR_CUB, 0)] {
        let t = choose_targets(&s, P0, blue_t(&[bf(&s, P0, card)]));
        let t = resolve_stack(&t);
        assert!(t.find_in_hand(P0, card).is_some());
        assert_eq!(blue_plus(&t, rescue), counters);
    }
    let t = resolve_stack(&choose_targets(&s, P0, vec![]));
    assert_eq!(blue_plus(&t, rescue), 0);
}

#[test]
fn rescue_counts_an_artifact_token() {
    let bot = CardDefinition::creature_token("Robot", &[], &["Robot"], 1, 1)
        .also_type(CardType::Artifact);
    let s = Scenario::new()
        .hand(P0, &[RESCUE_PEPPER_POTTS])
        .permanent(P0, bot)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let token = s.battlefield[0];
    let s = play(&s, P0, &RESCUE_PEPPER_POTTS, vec![]);
    let s = resolve_stack(&choose_targets(&s, P0, blue_t(&[token])));
    assert_eq!(s.battlefield.len(), 1);
    assert_eq!(blue_plus(&s, bf(&s, P0, &RESCUE_PEPPER_POTTS)), 1);
}

// ----- Shi'ar Soldier -------------------------------------------------------

#[test]
fn shiar_soldier_returns_another_permanent_on_your_turn() {
    for (turn, legal) in [(P0, true), (P1, false)] {
        let s = Scenario::new()
            .active_player(turn)
            .battlefield(P0, &[SHIAR_SOLDIER, FOREST])
            .battlefield(P1, &[BEAR_CUB])
            .mana(P0, ManaType::Blue, 1)
            .build();
        let s = if turn == P1 {
            act(&s, GameAction::pass(P1))
        } else {
            s
        };
        let use_it = |id| use_ability(&s, P0, &SHIAR_SOLDIER, "Return another", blue_t(&[id]));
        assert!(use_it(bf(&s, P0, &SHIAR_SOLDIER)).is_err());
        assert!(use_it(bf(&s, P1, &BEAR_CUB)).is_err());
        let used = use_it(bf(&s, P0, &FOREST));
        assert_eq!(used.is_ok(), legal);
        if let Ok(s) = used {
            assert!(resolve_top(&s).find_in_hand(P0, &FOREST).is_some());
        }
    }
}

// ----- Shipwreck Patrol -----------------------------------------------------

#[test]
fn shipwreck_patrol_stuns_an_opponents_creature() {
    let s = Scenario::new()
        .hand(P0, &[SHIPWRECK_PATROL])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = play(&s, P0, &SHIPWRECK_PATROL, vec![]);
    assert!(blue_refused(&s, blue_t(&[bf(&s, P0, &BEAR_CUB)])));
    let s = resolve_top(&choose_targets(&s, P0, blue_t(&[angel])));
    assert!(blue_tapped(&s, angel));
    assert_eq!(s.object(angel).unwrap().counter(&blue_stun()), 1);
}

// ----- Silver Surfer, Cosmic Voyager ----------------------------------------

#[test]
fn silver_surfer_returns_them_at_the_end_step_lands_tapped() {
    let s = Scenario::new()
        .hand(P0, &[SILVER_SURFER_COSMIC_VOYAGER])
        .battlefield(P0, &[FOREST, BEAR_CUB, CHROMATIC_SPHERE])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let [forest, bear, sphere] = [&FOREST, &BEAR_CUB, &CHROMATIC_SPHERE].map(|c| bf(&s, P0, c));
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = play(&s, P0, &SILVER_SURFER_COSMIC_VOYAGER, vec![]);
    let surfer = bf(&s, P0, &SILVER_SURFER_COSMIC_VOYAGER);
    assert!(blue_refused(&s, blue_t(&[surfer])));
    assert!(blue_refused(&s, blue_t(&[angel])));
    let s = resolve_top(&choose_targets(&s, P0, blue_t(&[forest, bear, sphere])));
    assert_eq!(s.exile.len(), 3);
    let s = through_end_step(&s);
    assert!(s.exile.is_empty());
    assert!(blue_tapped(&s, bf(&s, P0, &FOREST)));
    assert!(!blue_tapped(&s, bf(&s, P0, &BEAR_CUB)));
    assert!(!blue_tapped(&s, bf(&s, P0, &CHROMATIC_SPHERE)));
}

#[test]
fn silver_surfer_may_exile_nothing() {
    let s = Scenario::new()
        .hand(P0, &[SILVER_SURFER_COSMIC_VOYAGER])
        .battlefield(P0, &[FOREST])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let s = play(&s, P0, &SILVER_SURFER_COSMIC_VOYAGER, vec![]);
    let s = resolve_top(&choose_targets(&s, P0, vec![]));
    assert_eq!(through_end_step(&s).battlefield.len(), 2);
}

// ----- Spaceshift -----------------------------------------------------------

#[test]
fn spaceshift_returns_it_with_a_counter() {
    let s = Scenario::new()
        .hand(P0, &[SPACESHIFT])
        .battlefield(P0, &[FOREST, CHROMATIC_SPHERE])
        .battlefield_tapped(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let forest = bf(&s, P0, &FOREST);
    assert!(try_cast(&s, P0, &SPACESHIFT, blue_t(&[forest]), Payment::from_pool()).is_err());
    let old = bf(&s, P1, &SERRA_ANGEL);
    let t = play(&s, P0, &SPACESHIFT, blue_t(&[old]));
    let angel = bf(&t, P1, &SERRA_ANGEL);
    assert_ne!(angel, old, "a new object");
    assert!(!blue_tapped(&t, angel));
    assert_eq!(pt(&t, angel), (5, 5));
    let t = play(
        &s,
        P0,
        &SPACESHIFT,
        blue_t(&[bf(&s, P0, &CHROMATIC_SPHERE)]),
    );
    assert_eq!(blue_plus(&t, bf(&t, P0, &CHROMATIC_SPHERE)), 1);
}

// ----- Stark's Ingenuity ----------------------------------------------------

fn blue_ingenuity() -> GameState {
    let s = Scenario::new()
        .hand(P0, &[STARKS_INGENUITY])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .unknown_library(P0, 9)
        .mana(P0, ManaType::Blue, 5)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let card = &STARKS_INGENUITY;
    assert!(try_cast(&s, P0, card, blue_t(&[angel]), Payment::from_pool()).is_err());
    let s = play(&s, P0, card, blue_t(&[bf(&s, P0, &BEAR_CUB)]));
    let s = resolve_top(&s);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Number { .. },
            ..
        })
    ));
    s
}

#[test]
fn starks_ingenuity_draws_x_and_grows_the_creature() {
    let s = option(&blue_ingenuity(), P0, 2);
    let paid = resolve_stack(&pay(&s, P0, Some(Payment::from_pool())));
    assert_eq!(paid.player(P0).hand.len(), 2);
    assert_eq!(pt(&paid, bf(&paid, P0, &BEAR_CUB)), (4, 4));
    let declined = resolve_stack(&pay(&s, P0, None));
    assert_eq!(declined.player(P0).hand.len(), 0);
    assert_eq!(pt(&declined, bf(&declined, P0, &BEAR_CUB)), (2, 2));
}

// ----- TVA Bureaucrat -------------------------------------------------------

#[test]
fn tva_bureaucrat_slips_past_after_a_noncreature_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[TVA_BUREAUCRAT])
        .battlefield(P1, &[BEAR_CUB])
        .card_in_hand(P0, blue_trick())
        .card_in_hand(P0, blue_creature("bear", "{0}", &["Bear"], 2, 2))
        .build();
    let clerk = bf(&s, P0, &TVA_BUREAUCRAT);
    let blocker = bf(&s, P1, &BEAR_CUB);
    for (spell, power, blockable) in [("trick", 2, false), ("bear", 1, true)] {
        let s = blue_run(&s, spell);
        assert_eq!(pt(&s, clerk), (power, 3));
        let s = attack(&to_declare_attackers(&s), P0, &[clerk], P1);
        let s = to_declare_blockers(&s);
        let blocked = try_declare_blocks(&s, P1, &[(blocker, clerk)]);
        assert_eq!(blocked.is_ok(), blockable);
    }
}

// ----- The Wasp, Winsome Avenger --------------------------------------------

#[test]
fn the_wasp_protects_a_hero() {
    let s = Scenario::new()
        .hand(P0, &[THE_WASP_WINSOME_AVENGER])
        .battlefield(P0, &[BEAR_CUB, BRAVE_BRAWLER])
        .unknown_library(P1, 3)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let hero = bf(&s, P0, &BRAVE_BRAWLER);
    let s = play(&s, P0, &THE_WASP_WINSOME_AVENGER, vec![]);
    assert!(blue_refused(&s, blue_t(&[bf(&s, P0, &BEAR_CUB)])));
    let wasp = bf(&s, P0, &THE_WASP_WINSOME_AVENGER);
    let own = resolve_top(&choose_targets(&s, P0, blue_t(&[wasp])));
    assert!(own.has_keyword(wasp, Keyword::Hexproof));
    let s = resolve_top(&choose_targets(&s, P0, blue_t(&[hero])));
    assert!(s.has_keyword(hero, Keyword::Hexproof));
    let s = advance_until(&s, |s| s.turn.number == 2);
    assert!(!s.has_keyword(hero, Keyword::Hexproof));
}

#[test]
fn the_wasp_taps_a_defenders_creature() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[THE_WASP_WINSOME_AVENGER, BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = attack(&s, P0, &[bf(&s, P0, &THE_WASP_WINSOME_AVENGER)], P1);
    assert!(blue_refused(&s, blue_t(&[bear])));
    let s = resolve_top(&choose_targets(&s, P0, blue_t(&[angel])));
    assert!(blue_tapped(&s, angel));
}

// ----- Timeline Inquiry -----------------------------------------------------

#[test]
fn timeline_inquiry_discards_unless_teamwork() {
    let s = Scenario::new()
        .hand(P0, &[TIMELINE_INQUIRY])
        .battlefield(P0, &[BEAR_CUB, LIVING_LIES_OF_LOKI])
        .library(P0, &[ISLAND, FOREST, PLAINS, ISLAND])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let lies = bf(&s, P0, &LIVING_LIES_OF_LOKI);
    let t = play(&s, P0, &TIMELINE_INQUIRY, vec![]);
    let forest = t.find_in_hand(P0, &FOREST).unwrap();
    let t = choose(&t, P0, vec![forest]);
    assert_eq!(t.player(P0).hand.len(), 2);

    let inquiry = &TIMELINE_INQUIRY;
    assert!(
        try_cast(&s, P0, inquiry, vec![], blue_teamwork(&[lies])).is_err(),
        "total power 1"
    );
    let t = resolve_top(&cast(&s, P0, inquiry, vec![], blue_teamwork(&[bear])));
    assert!(t.pending.is_none());
    assert_eq!(t.player(P0).hand.len(), 3);
}

// ----- Valeria Richards, Precocious -----------------------------------------

#[test]
fn valeria_richards_discounts_and_draws_for_the_first() {
    let spell = |name: &str| {
        CardDefinition::instant(blue_id(name), name, "{1}")
            .spell(vec![], mtg_engine::effect::Effect::Sequence(vec![]))
    };
    let s = Scenario::new()
        .battlefield(P0, &[VALERIA_RICHARDS_PRECOCIOUS])
        .card_in_hand(P0, spell("first"))
        .card_in_hand(P0, spell("second"))
        .card_in_hand(P0, blue_creature("golem", "{1}", &["Golem"], 1, 1))
        .card_in_hand(P0, blue_creature("bear", "{0}", &["Bear"], 2, 2))
        .unknown_library(P0, 5)
        .build();
    let golem = blue_id("golem");
    assert!(try_cast(&s, P0, &golem, vec![], Payment::from_pool()).is_err());
    let s = blue_run(&s, "bear");
    assert_eq!(s.player(P0).hand.len(), 3);
    let s = blue_run(&s, "first");
    assert_eq!(s.player(P0).hand.len(), 3, "one drawn");
    let s = blue_run(&s, "second");
    assert_eq!(s.player(P0).hand.len(), 2);
}

// ----- Victor Timely, Wily Tycoon -------------------------------------------

fn blue_victor() -> GameState {
    let s = Scenario::new()
        .hand(P0, &[VICTOR_TIMELY_WILY_TYCOON])
        .graveyard(
            P0,
            &[CHROMATIC_SPHERE, LIGHTNING_BOLT, BEAR_CUB, EXTRACT_POWER],
        )
        .graveyard(P1, &[LAVA_SPIKE])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let s = play(&s, P0, &VICTOR_TIMELY_WILY_TYCOON, vec![]);
    for (player, card) in [(P0, &BEAR_CUB), (P0, &EXTRACT_POWER), (P1, &LAVA_SPIKE)] {
        let id = s.find_in_graveyard(player, card).unwrap();
        assert!(blue_refused(&s, blue_t(&[id])));
    }
    s
}

#[test]
fn victor_timely_casts_a_spell_and_exiles_it() {
    let s = blue_victor();
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let s = resolve_top(&choose_targets(&s, P0, blue_t(&[bolt])));
    let declined = resolve_stack(&option(&s, P0, 0));
    assert!(declined.find_in_graveyard(P0, &LIGHTNING_BOLT).is_some());
    let s = cast_from(&s, P0, bolt, vec![Target::Player(P1)], free()).unwrap();
    let s = resolve_stack(&s);
    assert_eq!(s.player(P1).life, 17);
    exiled(&s, &LIGHTNING_BOLT);
}

#[test]
fn victor_timely_casts_an_artifact() {
    let s = blue_victor();
    let sphere = s.find_in_graveyard(P0, &CHROMATIC_SPHERE).unwrap();
    let s = resolve_top(&choose_targets(&s, P0, blue_t(&[sphere])));
    let s = resolve_stack(&cast_from(&s, P0, sphere, vec![], free()).unwrap());
    assert!(s.find_on_battlefield(P0, &CHROMATIC_SPHERE).is_some());
}

// ----- Vision, Spectral Synthezoid ------------------------------------------

#[test]
fn vision_casts_one_noncreature_or_robot_spell_free_each_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[VISION_SPECTRAL_SYNTHEZOID])
        .hand(P0, &[LIGHTNING_BOLT, REPULSOR_BOTS, SERRA_ANGEL])
        .build();
    let bolt = || vec![Target::Player(P1)];
    assert!(try_cast(&s, P0, &SERRA_ANGEL, vec![], free()).is_err());
    assert!(try_cast(&s, P0, &REPULSOR_BOTS, vec![], free()).is_ok());
    let s = resolve_top(&cast(&s, P0, &LIGHTNING_BOLT, bolt(), free()));
    assert_eq!(s.player(P1).life, 17);
    assert!(
        try_cast(&s, P0, &REPULSOR_BOTS, vec![], free()).is_err(),
        "once"
    );
}

#[test]
fn vision_casts_nothing_free_on_the_opponents_turn() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[VISION_SPECTRAL_SYNTHEZOID])
        .hand(P0, &[LIGHTNING_BOLT])
        .build();
    let s = act(&s, GameAction::pass(P1));
    let bolt = vec![Target::Player(P1)];
    assert!(try_cast(&s, P0, &LIGHTNING_BOLT, bolt, free()).is_err());
}

// ----- Vulture, Feathered Fiend ---------------------------------------------

#[test]
fn vulture_grows_each_flyer_that_connected_and_draws_once() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(
            P0,
            &[VULTURE_FEATHERED_FIEND, SERRA_ANGEL, BEAR_CUB, A_I_M_BOT],
        )
        .battlefield(P1, &[REPULSOR_BOTS])
        .unknown_library(P0, 5)
        .build();
    let [vulture, angel, bear, bot] = [
        &VULTURE_FEATHERED_FIEND,
        &SERRA_ANGEL,
        &BEAR_CUB,
        &A_I_M_BOT,
    ]
    .map(|c| bf(&s, P0, c));
    let blocker = bf(&s, P1, &REPULSOR_BOTS);
    let s = attack(&s, P0, &[vulture, angel, bear, bot], P1);
    let s = block(&to_declare_blockers(&s), P1, blocker, angel);
    let s = advance_until(&s, blue_turn(1, Step::CombatDamage));
    assert_eq!(s.stack.len(), 1, "one or more: once");
    let s = resolve_stack(&s);
    assert_eq!(blue_plus(&s, vulture), 1);
    assert_eq!(blue_plus(&s, bot), 1);
    assert_eq!(blue_plus(&s, bear), 0, "no flying");
    assert_eq!(blue_plus(&s, vulture) + blue_plus(&s, bot), 2);
    assert!(
        s.find_on_battlefield(P0, &SERRA_ANGEL)
            .is_none_or(|angel| blue_plus(&s, angel) == 0),
        "blocked"
    );
    assert_eq!(s.player(P0).hand.len(), 1);
}

// ----- Wasp, Shrinking Savior -----------------------------------------------

#[test]
fn wasp_shrinking_savior_draws_for_negative_power() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[WASP_SHRINKING_SAVIOR])
        .battlefield(P1, &[BEAR_CUB, SERRA_ANGEL])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let wasp = bf(&s, P0, &WASP_SHRINKING_SAVIOR);
    let bear = bf(&s, P1, &BEAR_CUB);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = attack(&s, P0, &[wasp], P1);
    assert!(blue_refused(&s, blue_t(&[wasp])));
    let none = resolve_top(&choose_targets(&s, P0, vec![]));
    assert_eq!(none.player(P0).hand.len(), 0);
    let big = resolve_top(&choose_targets(&s, P0, blue_t(&[angel])));
    assert_eq!(pt(&big, angel), (1, 4));
    assert_eq!(big.player(P0).hand.len(), 0);
    let s = resolve_top(&choose_targets(&s, P0, blue_t(&[bear])));
    assert_eq!(pt(&s, bear), (-1, 2));
    assert_eq!(s.player(P0).hand.len(), 1);
    // Until your next turn.
    let s = advance_until(&s, blue_turn(2, Step::End));
    assert_eq!(pt(&s, bear), (-1, 2));
    let s = advance_until(&s, |s| s.turn.number == 3);
    assert_eq!(pt(&s, bear), (2, 2));
}

// ----- West Coast Expansion -------------------------------------------------

#[test]
fn west_coast_expansion_casts_a_hero_at_five() {
    let setup = |mana| {
        Scenario::new()
            .hand(
                P0,
                &[WEST_COAST_EXPANSION, REPULSOR_BOTS, BRAVE_BRAWLER, BEAR_CUB],
            )
            .unknown_library(P0, 9)
            .mana(P0, ManaType::Blue, mana)
            .build()
    };
    let run = |x| {
        let s = setup(x + 2);
        let payment = Payment::from_pool();
        resolve_top(&cast_x(&s, P0, &WEST_COAST_EXPANSION, vec![], x, payment))
    };
    let four = run(4);
    assert_eq!(four.player(P0).hand.len(), 7);
    assert!(four.pending.is_none());
    let five = run(5);
    let bots = five.find_in_hand(P0, &REPULSOR_BOTS).unwrap();
    let hero = five.find_in_hand(P0, &BRAVE_BRAWLER).unwrap();
    let bear = five.find_in_hand(P0, &BEAR_CUB).unwrap();
    assert!(cast_from(&five, P0, bear, vec![], free()).is_err());
    assert!(cast_from(&five, P0, hero, vec![], free()).is_ok());
    let s = cast_from(&five, P0, bots, vec![], free()).unwrap();
    assert!(!matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::CastAnyOf { .. },
            ..
        })
    ));
    assert_eq!(s.player(P0).hand.len(), 7, "a single spell");
    let s = resolve_stack(&option(&five, P0, 0));
    assert_eq!(s.player(P0).hand.len(), 8);
}

// ----- Flying Drone ---------------------------------------------------------

fn blue_drone(s: &GameState) -> Result<GameState, InvalidAction> {
    use_ability(s, P0, &FLYING_DRONE, "Draw a card", vec![])
}

#[test]
fn flying_drone_loots() {
    let s = Scenario::new()
        .battlefield(P0, &[FLYING_DRONE])
        .hand(P0, &[FOREST])
        .library(P0, &[ISLAND, ISLAND])
        .mana(P0, ManaType::Blue, 1)
        .build();
    assert!(blue_drone(&s).is_err(), "{{1}}{{U}}");
    let s = Scenario::new().mana(P0, ManaType::Colorless, 1).add_to(&s);
    let s = blue_drone(&s).unwrap();
    assert_eq!(s.player(P0).mana_pool.total(), 0);
    let s = resolve_top(&s);
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
}

#[test]
fn flying_drone_is_free_once_another_flyer_entered() {
    let bird = || blue_creature("bird", "{0}", &["Bird"], 1, 1).with_keywords(&[Keyword::Flying]);
    let s = Scenario::new()
        // One that was there before doesn't count.
        .battlefield(P0, &[FLYING_DRONE, SERRA_ANGEL])
        .card_in_hand(P0, bird())
        .card_in_hand(P0, blue_creature("bear", "{0}", &["Bear"], 2, 2))
        .card_in_hand(P0, blue_kill())
        .library(P0, &[ISLAND, ISLAND])
        .unknown_library(P1, 3)
        .build();
    assert!(blue_drone(&s).is_err());
    let s = blue_run(&s, "bear");
    assert!(blue_drone(&s).is_err(), "no flying");
    let s = blue_run(&s, "bird");
    assert!(blue_drone(&s).is_ok(), "{{1}}{{U}} less");
    // It entered, whatever became of it.
    let dead = blue_cast_at(&s, "kill", bf(&s, P0, &blue_id("bird")));
    assert!(blue_drone(&dead).is_ok());
    // This turn only.
    let s = advance_until(&s, |s| s.turn.number == 2 && s.priority.is_some());
    assert!(blue_drone(&s).is_err());
}

#[test]
fn flying_drone_counts_another_flyer_of_yours_only() {
    // The Drone itself isn't "another"; a second Drone is, for the first.
    let s = Scenario::new()
        .battlefield(P0, &[FLYING_DRONE])
        .hand(P0, &[FLYING_DRONE])
        .library(P0, &[ISLAND, ISLAND])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let old = bf(&s, P0, &FLYING_DRONE);
    let s = play(&s, P0, &FLYING_DRONE, vec![]);
    let new = blue_named(&s, P0, "Flying Drone")
        .into_iter()
        .find(|id| *id != old)
        .unwrap();
    let i = ability_index(&s, old, "Draw a card");
    assert!(activate(&s, P0, old, i, vec![], Payment::default()).is_ok());
    assert!(activate(&s, P0, new, i, vec![], Payment::default()).is_err());
    // An opponent's doesn't count.
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[FLYING_DRONE])
        .card_in_hand(
            P1,
            blue_creature("bird", "{0}", &["Bird"], 1, 1).with_keywords(&[Keyword::Flying]),
        )
        .library(P0, &[ISLAND])
        .build();
    let s = cast(&s, P1, &blue_id("bird"), vec![], Payment::from_pool());
    let s = act(&resolve_top(&s), GameAction::pass(P1));
    assert!(blue_drone(&s).is_err());
}

// ----- Reed Richards, Smartest Man ------------------------------------------

/// Turn 3's upkeep (P0's), with Reed and some instants drawing cards.
fn blue_reed() -> GameState {
    Scenario::new()
        .turn(3)
        .step(Step::Upkeep)
        .battlefield(P0, &[REED_RICHARDS_SMARTEST_MAN])
        .card_in_hand(P0, blue_draws("one", 1))
        .card_in_hand(P0, blue_draws("two", 2))
        .unknown_library(P0, 30)
        .unknown_library(P1, 9)
        .build()
}

fn blue_drawn(s: &GameState, before: &GameState) -> usize {
    before.player(P0).library.len() - s.player(P0).library.len()
}

#[test]
fn reed_richards_smartest_man_draws_four_the_first_time() {
    let s = blue_reed();
    let main = advance_until(&s, blue_turn(3, Step::PrecombatMain));
    assert_eq!(blue_drawn(&main, &s), 1, "the draw step's");
    let one = blue_run(&main, "one");
    assert_eq!(blue_drawn(&one, &main), 4);
    assert_eq!(blue_drawn(&blue_run(&one, "two"), &one), 2, "once a turn");
    // Rule 121.2: two draws, the first of them replaced.
    assert_eq!(blue_drawn(&blue_run(&main, "two"), &main), 5);
}

#[test]
fn reed_richards_smartest_man_spares_the_draw_steps_first_card() {
    // Before the draw step: that was the first time.
    let s = blue_reed();
    let upkeep = blue_run(&s, "one");
    assert_eq!(blue_drawn(&upkeep, &s), 4);
    let main = advance_until(&upkeep, blue_turn(3, Step::PrecombatMain));
    assert_eq!(blue_drawn(&main, &upkeep), 1);
    assert_eq!(blue_drawn(&blue_run(&main, "two"), &main), 2);
    // During the draw step, after its draw.
    let draw = advance_until(&s, blue_turn(3, Step::Draw));
    assert_eq!(blue_drawn(&draw, &s), 1);
    assert_eq!(blue_drawn(&blue_run(&draw, "one"), &draw), 4);
}

#[test]
fn reed_richards_smartest_man_works_each_turn_for_you() {
    let s = blue_run(&blue_reed(), "one");
    let s = Scenario::new()
        .card_in_hand(P1, blue_draws("theirs", 1))
        .add_to(&s);
    // The opponent's draw step isn't yours, and their draws aren't replaced.
    let s = advance_until(&s, blue_turn(4, Step::PrecombatMain));
    assert_eq!(s.player(P1).library.len(), 8);
    let theirs = cast(&s, P1, &blue_id("theirs"), vec![], Payment::from_pool());
    let theirs = resolve_stack(&theirs);
    assert_eq!(theirs.player(P1).library.len(), 7);
    let s = act(&s, GameAction::pass(P1));
    assert_eq!(blue_drawn(&blue_run(&s, "two"), &s), 5);
}

#[test]
fn reed_richards_smartest_man_after_the_first_draw_of_the_turn() {
    let s = Scenario::new()
        .hand(P0, &[REED_RICHARDS_SMARTEST_MAN])
        .card_in_hand(P0, blue_draws("one", 1))
        .card_in_hand(P0, blue_draws("two", 2))
        .unknown_library(P0, 30)
        .mana(P0, ManaType::Blue, 6)
        .build();
    let s = blue_run(&s, "one");
    let s = play(&s, P0, &REED_RICHARDS_SMARTEST_MAN, vec![]);
    assert_eq!(blue_drawn(&blue_run(&s, "two"), &s), 2);
}

#[test]
fn reed_richards_smartest_man_lifts_the_hand_limit() {
    let s = Scenario::new()
        .battlefield(P0, &[REED_RICHARDS_SMARTEST_MAN])
        .unknown_hand(P0, 9)
        .unknown_library(P1, 3)
        .build();
    let s = advance_until(&s, |s| s.turn.number == 2 && s.priority.is_some());
    assert_eq!(s.player(P0).hand.len(), 9);
}

// ----- Virtual Assistant ----------------------------------------------------

#[test]
fn virtual_assistant_makes_a_robot_hero_for_teamwork() {
    let s = Scenario::new()
        .battlefield(P0, &[VIRTUAL_ASSISTANT])
        .hand(P0, &[TIMELINE_INQUIRY])
        .library(P0, &[ISLAND; 5])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let assistant = bf(&s, P0, &VIRTUAL_ASSISTANT);
    let inquiry = &TIMELINE_INQUIRY;
    let without = cast(&s, P0, inquiry, vec![], Payment::from_pool());
    assert_eq!(without.stack.len(), 1);
    let s = cast(&s, P0, inquiry, vec![], blue_teamwork(&[assistant]));
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    assert_eq!(s.stack.len(), 1, "before the spell resolves");
    let robots: Vec<_> = s
        .permanents()
        .filter(|o| o.card.is_token)
        .map(|o| o.id)
        .collect();
    assert_eq!(robots.len(), 1);
    let c = s.characteristics(robots[0]).unwrap();
    assert!(c.has_type(CardType::Artifact) && c.has_type(CardType::Creature));
    assert!(c.has_subtype("Robot") && c.has_subtype("Hero"));
    assert_eq!(pt(&s, robots[0]), (1, 1));
    assert!(s.has_keyword(robots[0], Keyword::Flying));
}

// ----- What happens in response, and other rulings --------------------------

#[test]
fn council_of_reeds_dead_in_response_is_still_copied() {
    // Rule 608.2h: as it last existed.
    let s = Scenario::new()
        .battlefield(P0, &[COUNCIL_OF_REEDS])
        .card_in_hand(P0, blue_trick())
        .card_in_hand(P0, blue_kill())
        .build();
    let s = blue_run(&s, "trick");
    let s = advance_until(&s, |s| s.turn.step == Step::BeginningOfCombat);
    let s = blue_cast_at(&s, "kill", bf(&s, P0, &COUNCIL_OF_REEDS));
    assert!(blue_named(&s, P0, "Council of Reeds").is_empty());
    let s = resolve_stack(&s);
    let reeds = blue_named(&s, P0, "Council of Reeds");
    assert_eq!(reeds.len(), 1);
    assert!(s.object(reeds[0]).unwrap().card.is_token);
}

#[test]
fn glorious_purpose_sees_a_creature_that_connives_after_dying() {
    // Rules 701.50b, 701.50f.
    let s = Scenario::new()
        .card_in_hand(P0, blue_kill())
        .add_to(&blue_purpose(1));
    let fish = bf(&s, P0, &ATLANTEAN_SKIRMISHER);
    let s = attack(&s, P0, &[fish], P1);
    let s = resolve_top(&blue_cast_at(&s, "kill", fish));
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = resolve_stack(&choose(&s, P0, vec![forest]));
    let purpose = s.object(bf(&s, P0, &GLORIOUS_PURPOSE)).unwrap();
    assert_eq!(purpose.counter(&CounterKind::Named("plan".into())), 2);
}

#[test]
fn glorious_purpose_casts_any_number() {
    let s = resolve_stack(&blue_purpose_connive(&blue_purpose(5)));
    let target = || vec![Target::Player(P1)];
    let s = cast_from(&s, P0, exiled(&s, &LIGHTNING_BOLT), target(), free()).unwrap();
    let s = cast_from(&s, P0, exiled(&s, &LAVA_SPIKE), target(), free()).unwrap();
    let s = cast_from(&s, P0, exiled(&s, &BEAR_CUB), vec![], free()).unwrap();
    let mut s = s;
    while s.pending.is_some() {
        s = option(&s, P0, 0);
    }
    assert!(s.find_in_hand(P0, &PLAINS).is_some(), "a land isn't cast");
    assert!(s.exile.is_empty());
    let s = resolve_stack(&s);
    assert_eq!(s.player(P1).life, 14);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
}

#[test]
fn helmut_zemo_dead_in_response_gets_no_counter_but_still_casts() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[HELMUT_ZEMO_MASTERMIND])
        .graveyard(P0, &[LIGHTNING_BOLT])
        .card_in_hand(P0, blue_kill())
        .mana(P0, ManaType::Red, 1)
        .build();
    let zemo = bf(&s, P0, &HELMUT_ZEMO_MASTERMIND);
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let s = choose_targets(&attack(&s, P0, &[zemo], P1), P0, blue_t(&[bolt]));
    // Rule 608.2h: his power as he last was on the battlefield.
    let s = resolve_top(&blue_cast_at(&s, "kill", zemo));
    let target = vec![Target::Player(P1)];
    let s = resolve_stack(&cast_from(&s, P0, bolt, target, Payment::from_pool()).unwrap());
    assert_eq!(s.player(P1).life, 17);
    assert!(s.find_in_graveyard(P0, &HELMUT_ZEMO_MASTERMIND).is_some());
}

#[test]
fn immortus_mana_is_exact_and_pays_for_no_ability() {
    let cost = |name: &str, cost: &str| {
        CardDefinition::sorcery(blue_id(name), name, cost)
            .spell(vec![], mtg_engine::effect::Effect::Sequence(vec![]))
    };
    let s = Scenario::new()
        .battlefield(P0, &[IMMORTUS_MASTER_OF_ETERNITY, COLLECTORS_CASE])
        .battlefield(P1, &[BEAR_CUB])
        .card_in_hand(P0, blue_draws("four", 4))
        .card_in_hand(P0, cost("just", "{U}{U}{U}{U}"))
        .card_in_hand(P0, cost("too much", "{5}"))
        .unknown_library(P0, 9)
        .build();
    let immortus = bf(&s, P0, &IMMORTUS_MASTER_OF_ETERNITY);
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = blue_run(&s, "four");
    let s = activate(&s, P0, immortus, 0, vec![], Payment::default()).unwrap();
    let cast_it = |name| try_cast(&s, P0, &blue_id(name), vec![], Payment::from_pool());
    assert!(cast_it("just").is_ok());
    assert!(cast_it("too much").is_err());
    let tapping = use_ability(&s, P0, &COLLECTORS_CASE, "Tap target", blue_t(&[bear]));
    assert!(tapping.is_err(), "only to cast");
}

#[test]
fn impossible_man_copies_a_legend_under_his_own_name() {
    let s = Scenario::new()
        .battlefield(P0, &[IMPOSSIBLE_MAN, NAMORA_THE_SEA_QUEEN])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let man = bf(&s, P0, &IMPOSSIBLE_MAN);
    let namora = bf(&s, P0, &NAMORA_THE_SEA_QUEEN);
    let s = use_ability(&s, P0, &IMPOSSIBLE_MAN, "becomes a copy", blue_t(&[namora]));
    let s = resolve_top(&s.unwrap());
    // Rule 704.5j: different names.
    assert!(s.pending.is_none());
    let c = s.characteristics(man).unwrap();
    assert!(c.is_legendary() && c.has_subtype("Merfolk"));
    assert_eq!(c.name, "Impossible Man");
}

#[test]
fn iron_man_bleeding_edge_copies_a_spell_countered_in_response() {
    let s = Scenario::new()
        .battlefield(P0, &[IRON_MAN_BLEEDING_EDGE])
        .card_in_hand(P0, blue_relic("Relic A"))
        .card_in_hand(P0, blue_counterspell())
        .build();
    let relic = blue_id("Relic A");
    let s = cast(&s, P0, &relic, vec![], Payment::from_pool());
    let spell = spell_at(&s, 0);
    let s = blue_cast_at(&s, "counter", spell);
    assert!(s.find_in_graveyard(P0, &relic).is_some());
    let s = resolve_stack(&option(&resolve_top(&s), P0, 1));
    let relics = blue_named(&s, P0, "Relic A");
    assert_eq!(relics.len(), 1);
    assert!(s.object(relics[0]).unwrap().card.is_token);
}

#[test]
fn lockjaw_gone_in_response_teleports_nobody() {
    let s = Scenario::new()
        .battlefield(P0, &[LOCKJAW_SLOBBERING_TELEPORTER, BEAR_CUB])
        .card_in_hand(P0, blue_kill())
        .card_in_hand(P0, blue_trick())
        .build();
    let s = blue_run(&s, "trick");
    let s = advance_until(&s, |s| s.turn.step == Step::BeginningOfCombat);
    let s = blue_cast_at(&s, "kill", bf(&s, P0, &LOCKJAW_SLOBBERING_TELEPORTER));
    // Rule 603.12: no counter was put on him.
    let s = resolve_top(&s);
    assert!(s.stack.is_empty() && s.pending.is_none());
}

#[test]
fn loki_lord_of_misrule_can_choose_himself() {
    let s = Scenario::new()
        .battlefield(P0, &[LOKI_LORD_OF_MISRULE, BEAR_CUB])
        .card_in_hand(P0, blue_creature("late", "{0}", &["Bear"], 2, 2))
        .mana(P0, ManaType::Blue, 1)
        .build();
    let loki = bf(&s, P0, &LOKI_LORD_OF_MISRULE);
    let bear = bf(&s, P0, &BEAR_CUB);
    let copy = "Choose target creature";
    let s = use_ability(&s, P0, &LOKI_LORD_OF_MISRULE, copy, blue_t(&[loki])).unwrap();
    let s = resolve_stack(&s);
    assert!(s.characteristics(loki).unwrap().is_legendary());
    let c = s.characteristics(bear).unwrap();
    assert_eq!(c.name, "Loki, Lord of Misrule");
    assert!(!c.is_legendary());
    // Rule 611.2c: the creatures there as it resolved.
    let s = blue_run(&s, "late");
    assert_eq!(pt(&s, bf(&s, P0, &blue_id("late"))), (2, 2));
}

#[test]
fn mister_fantastic_copies_choose_new_targets() {
    let s = Scenario::new()
        .battlefield(P0, &[MISTER_FANTASTIC, IRON_MAN_ARMORED_AVENGER, BEAR_CUB])
        .battlefield(P0, &[MOUNTAIN, FOREST, PLAINS, ISLAND])
        .battlefield(P1, &[SERRA_ANGEL])
        .card_in_hand(P0, blue_draws("one", 1))
        .unknown_library(P0, 9)
        .build();
    let lands = [&MOUNTAIN, &FOREST, &PLAINS, &ISLAND].map(|c| bf(&s, P0, c));
    let [reed, iron, bear] =
        [&MISTER_FANTASTIC, &IRON_MAN_ARMORED_AVENGER, &BEAR_CUB].map(|c| bf(&s, P0, c));
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = choose_targets(&blue_run(&s, "one"), P0, blue_t(&[bear]));
    let trigger = blue_ability(&s);
    let i = ability_index(&s, reed, "Copy target triggered");
    let s = activate(&s, P0, reed, i, blue_t(&[trigger]), Payment::tap(&lands)).unwrap();
    let s = resolve_top(&s);
    let s = choose_targets(&s, P0, blue_t(&[iron]));
    let s = resolve_stack(&choose_targets(&s, P0, blue_t(&[angel])));
    assert_eq!([bear, iron, angel].map(|id| blue_plus(&s, id)), [1, 1, 1]);
}

#[test]
fn mister_fantastic_copies_only_your_triggered_abilities() {
    let payment =
        |s: &GameState| Payment::tap(&[&MOUNTAIN, &FOREST, &PLAINS, &ISLAND].map(|c| bf(s, P0, c)));
    let copy = |s: &GameState| {
        let reed = bf(s, P0, &MISTER_FANTASTIC);
        let i = ability_index(s, reed, "Copy target triggered");
        activate(s, P0, reed, i, blue_t(&[blue_ability(s)]), payment(s))
    };
    // An activated ability of yours.
    let s = Scenario::new()
        .battlefield(P0, &[MISTER_FANTASTIC, COLLECTORS_CASE])
        .battlefield(P0, &[MOUNTAIN, FOREST, PLAINS, ISLAND])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = use_ability(&s, P0, &COLLECTORS_CASE, "Tap target", blue_t(&[angel])).unwrap();
    assert!(copy(&s).is_err());
    // An opponent's triggered ability.
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[MISTER_FANTASTIC])
        .battlefield(P0, &[MOUNTAIN, FOREST, PLAINS, ISLAND])
        .battlefield(P1, &[ATLANTEAN_SKIRMISHER])
        .unknown_library(P1, 3)
        .build();
    let s = attack(&s, P1, &[bf(&s, P1, &ATLANTEAN_SKIRMISHER)], P0);
    let s = act(&s, GameAction::pass(P1));
    assert_eq!(s.stack.len(), 1);
    assert!(copy(&s).is_err());
}

#[test]
fn origin_of_iron_man_may_tap_nothing() {
    let s = Scenario::new()
        .hand(P0, &[ORIGIN_OF_IRON_MAN])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let s = play(&s, P0, &ORIGIN_OF_IRON_MAN, vec![]);
    let s = resolve_top(&choose_targets(&s, P0, vec![]));
    assert!(!blue_tapped(&s, bf(&s, P1, &SERRA_ANGEL)));
    assert!(s.find_on_battlefield(P0, &ORIGIN_OF_IRON_MAN).is_some());
}

#[test]
fn rescue_counts_what_was_an_artifact_on_the_battlefield() {
    // Rule 608.2h: Futurist Paragon made the Bear one.
    let s = Scenario::new()
        .hand(P0, &[RESCUE_PEPPER_POTTS])
        .battlefield(P0, &[IRON_MAN_FUTURIST_PARAGON, BEAR_CUB, ISLAND, ISLAND])
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = advance_until(&s, blue_asks_targets);
    let s = resolve_top(&choose_targets(&s, P0, blue_t(&[bear])));
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let s = resolve_top(&cast(
        &s,
        P0,
        &RESCUE_PEPPER_POTTS,
        vec![],
        Payment::tap(&islands),
    ));
    let s = resolve_top(&choose_targets(&s, P0, blue_t(&[bear])));
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert_eq!(blue_plus(&s, bf(&s, P0, &RESCUE_PEPPER_POTTS)), 1);
}

#[test]
fn silver_surfer_in_an_end_step_waits_for_the_next_one() {
    let s = Scenario::new()
        .step(Step::End)
        .hand(P0, &[SILVER_SURFER_COSMIC_VOYAGER])
        .battlefield(P0, &[FOREST, BEAR_CUB])
        .unknown_library(P1, 3)
        .mana(P0, ManaType::Blue, 6)
        .build();
    let both = blue_t(&[bf(&s, P0, &FOREST), bf(&s, P0, &BEAR_CUB)]);
    let s = play(&s, P0, &SILVER_SURFER_COSMIC_VOYAGER, vec![]);
    let s = resolve_top(&choose_targets(&s, P0, both));
    let s = advance_until(&s, blue_turn(2, Step::PostcombatMain));
    assert_eq!(s.exile.len(), 2);
    let s = resolve_stack(&advance_until(&s, blue_turn(2, Step::End)));
    assert!(s.exile.is_empty());
    assert!(blue_tapped(&s, bf(&s, P0, &FOREST)));
    assert!(!blue_tapped(&s, bf(&s, P0, &BEAR_CUB)));
}

#[test]
fn starks_ingenuity_may_pay_zero() {
    let s = option(&blue_ingenuity(), P0, 0);
    let s = if s.pending.is_some() {
        pay(&s, P0, Some(Payment::default()))
    } else {
        s
    };
    let s = resolve_stack(&s);
    assert!(s.pending.is_none());
    assert_eq!(s.player(P0).hand.len(), 0);
    assert!(s.find_on_battlefield(P0, &STARKS_INGENUITY).is_some());
}

#[test]
fn valeria_richards_counts_spells_cast_before_her() {
    let s = Scenario::new()
        .hand(P0, &[VALERIA_RICHARDS_PRECOCIOUS])
        .card_in_hand(P0, blue_trick())
        .card_in_hand(P0, blue_draws("second", 0))
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = blue_run(&s, "trick");
    let s = play(&s, P0, &VALERIA_RICHARDS_PRECOCIOUS, vec![]);
    let s = blue_run(&s, "second");
    assert!(s.player(P0).hand.is_empty(), "her first was before her");
}

#[test]
fn valeria_richards_helps_only_you() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[VALERIA_RICHARDS_PRECOCIOUS])
        .card_in_hand(
            P1,
            CardDefinition::instant(blue_id("theirs"), "theirs", "{1}")
                .spell(vec![], mtg_engine::effect::Effect::Sequence(vec![])),
        )
        .build();
    let theirs = blue_id("theirs");
    assert!(try_cast(&s, P1, &theirs, vec![], Payment::from_pool()).is_err());
}

#[test]
fn victor_timely_exiles_a_countered_artifact_spell_not_a_dead_artifact() {
    let s = Scenario::new()
        .card_in_hand(P0, blue_counterspell())
        .card_in_hand(P0, blue_kill())
        .add_to(&blue_victor());
    let sphere = s.find_in_graveyard(P0, &CHROMATIC_SPHERE).unwrap();
    let s = resolve_top(&choose_targets(&s, P0, blue_t(&[sphere])));
    let s = cast_from(&s, P0, sphere, vec![], free()).unwrap();
    let countered = blue_cast_at(&s, "counter", spell_at(&s, 0));
    exiled(&countered, &CHROMATIC_SPHERE);
    // Once resolved, it isn't that spell any more.
    let s = resolve_stack(&s);
    let s = blue_cast_at(&s, "kill", bf(&s, P0, &CHROMATIC_SPHERE));
    assert!(s.exile.is_empty(), "{:?}", s.exile);
    assert!(s.find_in_graveyard(P0, &CHROMATIC_SPHERE).is_some());
}

#[test]
fn vision_judges_the_spell_not_the_card() {
    // Rule 716.3: Petty Theft is an instant spell.
    let s = Scenario::new()
        .battlefield(P0, &[VISION_SPECTRAL_SYNTHEZOID])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[BRAZEN_BORROWER_PETTY_THEFT])
        .build();
    let card = s.find_in_hand(P0, &BRAZEN_BORROWER_PETTY_THEFT).unwrap();
    let bear = bf(&s, P1, &BEAR_CUB);
    assert!(try_cast(&s, P0, &BRAZEN_BORROWER_PETTY_THEFT, vec![], free()).is_err());
    let s = cast_adventure(&s, P0, card, blue_t(&[bear]), free()).unwrap();
    assert!(resolve_top(&s).find_in_hand(P1, &BEAR_CUB).is_some());
}

#[test]
fn vision_works_again_on_your_next_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[VISION_SPECTRAL_SYNTHEZOID])
        .hand(P0, &[LIGHTNING_BOLT, LAVA_SPIKE])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let face = || vec![Target::Player(P1)];
    let s = resolve_top(&cast(&s, P0, &LIGHTNING_BOLT, face(), free()));
    assert!(try_cast(&s, P0, &LAVA_SPIKE, face(), free()).is_err());
    let s = advance_until(&s, blue_turn(3, Step::PrecombatMain));
    assert!(try_cast(&s, P0, &LAVA_SPIKE, face(), free()).is_ok());
}

#[test]
fn vulture_needs_damage_to_a_player() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[VULTURE_FEATHERED_FIEND, SERRA_ANGEL])
        .permanent(P1, test_jace())
        .unknown_library(P0, 5)
        .build();
    let jace = bf(&s, P1, &OracleId::new("test-jace"));
    let vulture = bf(&s, P0, &VULTURE_FEATHERED_FIEND);
    let angel = bf(&s, P0, &SERRA_ANGEL);
    let attackers = |second: AttackTarget| {
        let declared = [(vulture, AttackTarget::Planeswalker(jace)), (angel, second)]
            .map(|(attacker, target)| AttackDeclaration { attacker, target });
        let action = GameAction::declare_attackers(P0, declared.to_vec()).build();
        let s = advance_until(&act(&s, action), blue_turn(1, Step::EndOfCombat));
        [vulture, angel].map(|id| blue_plus(&s, id))
    };
    assert_eq!(attackers(AttackTarget::Planeswalker(jace)), [0, 0]);
    assert_eq!(attackers(AttackTarget::Player(P1)), [0, 1]);
}

#[test]
fn wasp_shrinking_savior_counts_every_creature_below_zero() {
    let weak = |name: &str| blue_creature(name, "{0}", &["Fish"], -1, 3);
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[WASP_SHRINKING_SAVIOR])
        .permanent(P0, weak("mine"))
        .permanent(P1, weak("theirs"))
        .permanent(P1, blue_creature("zero", "{0}", &["Fish"], 0, 3))
        .battlefield(P1, &[BEAR_CUB])
        .unknown_library(P0, 9)
        .build();
    let s = attack(&s, P0, &[bf(&s, P0, &WASP_SHRINKING_SAVIOR)], P1);
    let none = resolve_top(&choose_targets(&s, P0, vec![]));
    assert_eq!(none.player(P0).hand.len(), 2, "no target needed");
    let bear = blue_t(&[bf(&s, P1, &BEAR_CUB)]);
    let s = resolve_top(&choose_targets(&s, P0, bear));
    assert_eq!(s.player(P0).hand.len(), 3);
}

fn blue_goad_game() -> Scenario {
    Scenario::new()
        .unknown_library(P0, 20)
        .unknown_library(P1, 20)
}

fn blue_goad_attack_of(s: &GameState, player: PlayerId) -> GameState {
    advance_until(s, |s| {
        s.turn.active_player == player
            && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    })
}

/// Kang Dynasty's first chapter: taps and goads the creature; until your
/// next turn, each time it deals combat damage to a player you draw a card.
#[test]
fn kang_dynasty_taps_goads_and_draws() {
    let s = plenty(blue_goad_game(), P0)
        .hand(P0, &[KANG_DYNASTY])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL, GRIZZLY_BEARS])
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let grizzly = bf(&s, P1, &GRIZZLY_BEARS);
    let cast = resolve_top(&cast(&s, P0, &KANG_DYNASTY, vec![], Payment::from_pool()));
    let mine = Target::Object(bf(&cast, P0, &BEAR_CUB));
    let action = GameAction::ChooseTargets {
        player: P0,
        targets: vec![mine],
    };
    assert!(
        apply(&cast, action, &ApplyFlags::NONE).is_err(),
        "not yours"
    );
    // "Up to one": none is fine.
    let none = resolve_top(&choose_targets(&cast, P0, vec![]));
    assert!(!none.object(angel).unwrap().tapped);
    assert!(none.goaders(angel).is_empty());

    let s = resolve_top(&choose_targets(&cast, P0, vec![Target::Object(angel)]));
    assert!(s.object(angel).unwrap().tapped);
    assert_eq!(s.goaders(angel), vec![P0]);
    assert!(s.goaders(grizzly).is_empty());
    let s = blue_goad_attack_of(&s, P1);
    assert!(
        try_declare_attack(&s, P1, &[grizzly], P0).is_err(),
        "the Angel attacks if able"
    );
    let hand = s.player(P0).hand.len();
    let s = try_declare_attack(&s, P1, &[angel, grizzly], P0).unwrap();
    let s = advance_until(&s, |s| {
        s.turn.step == Step::PostcombatMain && s.priority.is_some()
    });
    assert_eq!(s.player(P0).life, 14);
    assert_eq!(s.player(P0).hand.len(), hand + 1, "the Angel's damage only");
}

/// Kang Dynasty's third chapter: the bonus is the number of cards in hand
/// as it resolves (rule 611.2c), and the creature can't be blocked this
/// turn.
#[test]
fn kang_dynasty_third_chapter() {
    let s = blue_goad_game()
        .step(Step::Upkeep)
        .turn(3)
        .battlefield(P0, &[KANG_DYNASTY, BEAR_CUB, SERRA_ANGEL])
        .counters(P0, &KANG_DYNASTY, CounterKind::lore(), 1)
        .hand(P0, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let cub = bf(&s, P0, &BEAR_CUB);
    let theirs = bf(&s, P1, &GRIZZLY_BEARS);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::PrecombatMain && s.pending.is_some()
    });
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(cub)]));
    assert_eq!(s.player(P0).hand.len(), 3, "with the turn's draw");
    assert_eq!(pt(&s, cub), (5, 5));
    assert!(
        s.find_on_battlefield(P0, &KANG_DYNASTY).is_none(),
        "sacrificed"
    );
    let s = blue_goad_draw_two_more(&s, cub);
    let s = attack(&blue_goad_attack_of(&s, P0), P0, &[cub], P1);
    let blocks = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
            || s.turn.step == Step::PostcombatMain
    });
    if matches!(blocks.pending, Some(Decision::DeclareBlockers { .. })) {
        assert!(try_declare_blocks(&blocks, P1, &[(theirs, cub)]).is_err());
    }
    let after = advance_until(&blocks, |s| s.turn.number == 4 && s.priority.is_some());
    assert_eq!(after.player(P1).life, 15);
    assert_eq!(pt(&after, cub), (2, 2), "until end of turn");
}

/// The bonus stays as the hand changes afterwards.
fn blue_goad_draw_two_more(s: &GameState, cub: ObjectId) -> GameState {
    let study = CardDefinition::instant(OracleId::new("test-study"), "Test Study", "{0}")
        .spell(vec![], Effect::draw(2));
    let s = Scenario::new().card_in_hand(P0, study).add_to(s);
    let card = s.find_in_hand_named(P0, "Test Study").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    assert_eq!(pt(&s, cub), (5, 5));
    s
}
