//! Behaviour tests for the white Teenage Mutant Ninja Turtles (TMT) cards:
//! each test casts, activates, triggers or attacks with the card and checks
//! the result against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn plus_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// Leader's Talent: "Whenever you attack, put a +1/+1 counter on target
/// attacking creature."
#[test]
fn leaders_talent_puts_a_counter_on_an_attacker() {
    let s = Scenario::new()
        .battlefield(P0, &[LEADERS_TALENT, BEAR_CUB])
        .step(Step::DeclareAttackers)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = attack(&s, P0, &[bear], P1);
    let s = if s.pending.is_some() {
        choose_targets(&s, P0, vec![Target::Object(bear)])
    } else {
        s
    };
    let s = resolve_top(&s);
    assert_eq!(plus_counters(&s, bear), 1);
}

/// Level 2 ({2}{W}, as a sorcery): "Whenever a creature you control leaves
/// the battlefield, if it had a counter on it, you gain 2 life" — only
/// from level 2 on, and not for one without counters.
#[test]
fn leaders_talent_level_two_gains_life_for_creatures_with_counters_leaving() {
    let wrath = CardDefinition::sorcery(OracleId::new("test-wrath"), "Test Wrath", "{0}").spell(
        vec![],
        Effect::Destroy(Objects::Matching(ObjectFilter::creature())),
    );
    let life_after_wrath = |level: Option<u32>| {
        let mut sc = Scenario::new()
            .battlefield(P0, &[LEADERS_TALENT, BEAR_CUB, BEAR_CUB])
            .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
            .card_in_hand(P0, wrath.clone());
        if let Some(level) = level {
            sc = sc.class_level(P0, &LEADERS_TALENT, level);
        }
        let s = sc.build();
        let card = s.find_in_hand_named(P0, "Test Wrath").unwrap();
        let mut s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
        while !s.stack.is_empty() {
            s = resolve_top(&s);
        }
        s.player(P0).life
    };
    assert_eq!(life_after_wrath(None), 20, "level 1: no life");
    assert_eq!(life_after_wrath(Some(2)), 22, "one bear had a counter");

    // The level 2 bar itself.
    let s = Scenario::new()
        .battlefield(P0, &[LEADERS_TALENT])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let talent = s.find_on_battlefield(P0, &LEADERS_TALENT).unwrap();
    let s = resolve_top(&activate(&s, P0, talent, 1, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.object(talent).unwrap().class_level, Some(2));
}

/// Level 3: "Whenever you cast a spell, put a +1/+1 counter on each
/// creature you control."
#[test]
fn leaders_talent_level_three_grows_the_team_on_each_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[LEADERS_TALENT, BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .class_level(P0, &LEADERS_TALENT, 3)
        .card_in_hand(
            P0,
            CardDefinition::sorcery(OracleId::new("test-nothing"), "Test Nothing", "{0}")
                .spell(vec![], Effect::Sequence(vec![])),
        )
        .build();
    let mine = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let card = s.find_in_hand_named(P0, "Test Nothing").unwrap();
    let s = cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.stack.len(), 2, "the spell and the trigger");
    let s = resolve_top(&s);
    assert_eq!(plus_counters(&s, mine), 1);
    assert_eq!(plus_counters(&s, theirs), 0);
}

/// Leonardo, Leader in Blue: cast for its sneak cost {3}{W}{W} during the
/// declare blockers step (returning an unblocked attacker), he enters
/// tapped and attacking, and "if his sneak cost was paid, creatures you
/// control get +2/+0 until end of turn"; cast normally, no bonus.
#[test]
fn leonardo_leader_in_blue_sneaks_in_and_pumps_the_team() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                SAVANNAH_LIONS,
                BEAR_CUB,
                PLAINS,
                PLAINS,
                PLAINS,
                PLAINS,
                PLAINS,
            ],
        )
        .hand(P0, &[LEONARDO_LEADER_IN_BLUE])
        .step(Step::DeclareAttackers)
        .build();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = attack(&s, P0, &[lions, cub], P1);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::DeclareBlockers && s.pending.is_none()
    });
    let payment = Payment {
        additional: vec![AdditionalCost::Return(lions)],
        alternative: Some(AlternativeCost::Sneak),
        ..Payment::tap(&s.find_all_on_battlefield(P0, &PLAINS))
    };
    let s = cast(&s, P0, &LEONARDO_LEADER_IN_BLUE, vec![], payment);
    let s = resolve_top(&s);
    let leo = s.find_on_battlefield(P0, &LEONARDO_LEADER_IN_BLUE).unwrap();
    assert!(s.object(leo).unwrap().tapped);
    assert_eq!(
        s.object(leo).unwrap().attacking,
        Some(AttackTarget::Player(P1))
    );
    assert_eq!(s.stack.len(), 1, "the sneak trigger");
    let s = resolve_top(&s);
    assert_eq!(s.power(cub), Some(4));
    assert_eq!(s.power(leo), Some(4));

    let main = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, PLAINS])
        .hand(P0, &[LEONARDO_LEADER_IN_BLUE])
        .build();
    let plains = main.find_all_on_battlefield(P0, &PLAINS);
    let s = resolve_top(&cast(
        &main,
        P0,
        &LEONARDO_LEADER_IN_BLUE,
        vec![],
        Payment::tap(&plains),
    ));
    assert!(s.stack.is_empty(), "no trigger without sneak");
    let leo = s.find_on_battlefield(P0, &LEONARDO_LEADER_IN_BLUE).unwrap();
    assert!(!s.object(leo).unwrap().tapped);
}

/// A vanilla creature for tests, free to cast.
fn test_creature(id: &str, subtypes: &[&str], power: i32, toughness: i32) -> CardDefinition {
    CardDefinition::creature(OracleId::new(id), id, "{0}", subtypes, power, toughness)
}

/// A free sorcery for tests.
fn test_sorcery(id: &str, effect: Effect) -> CardDefinition {
    CardDefinition::sorcery(OracleId::new(id), id, "{0}").spell(vec![], effect)
}

/// "Destroy all creatures", free.
fn test_wrath() -> CardDefinition {
    test_sorcery(
        "test-wrath",
        Effect::Destroy(Objects::Matching(ObjectFilter::creature())),
    )
}

/// Casts the free test card `name` from P0's hand and resolves it.
fn cast_free(s: &GameState, name: &str) -> GameState {
    let card = s.find_in_hand_named(P0, name).unwrap();
    resolve_top(&cast_from(s, P0, card, vec![], Payment::from_pool()).unwrap())
}

/// Answers a trigger's target choice if the engine asked for one.
fn target_if_asked(s: &GameState, targets: Vec<Target>) -> GameState {
    if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(s, P0, targets)
    } else {
        s.clone()
    }
}

/// Casts `card` from P0's hand for its sneak cost during the declare
/// blockers step, returning the unblocked `attacker`; `lands` pay.
fn sneak(s: &GameState, card: &OracleId, attacker: ObjectId, lands: &[ObjectId]) -> GameState {
    let payment = Payment {
        additional: vec![AdditionalCost::Return(attacker)],
        alternative: Some(AlternativeCost::Sneak),
        ..Payment::tap(lands)
    };
    cast(s, P0, card, vec![], payment)
}

/// Attacks with P0's `attacker` and moves on to the declare blockers step,
/// with no blocks declared.
fn attack_unblocked(s: &GameState, attacker: ObjectId) -> GameState {
    let s = attack(s, P0, &[attacker], P1);
    advance_until(&s, |s| {
        s.turn.step == Step::DeclareBlockers && s.pending.is_none()
    })
}

/// Action News Crew: "Channel — {6}, Discard this card: Put a +1/+1
/// counter on each creature you control. Draw a card."
#[test]
fn action_news_crew_channels_counters_and_a_card() {
    let s = Scenario::new()
        .hand(P0, &[ACTION_NEWS_CREW])
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS])
        .battlefield(P1, &[BEAR_CUB])
        .library(P0, &[PLAINS])
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let crew = s.find_in_hand(P0, &ACTION_NEWS_CREW).unwrap();
    let index = ability_index(&s, crew, "Channel");
    let s = resolve_top(&activate(&s, P0, crew, index, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_graveyard(P0, &ACTION_NEWS_CREW).is_some());
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert_eq!(plus_counters(&s, bear), 1);
    assert_eq!(plus_counters(&s, lions), 1);
    assert_eq!(plus_counters(&s, theirs), 0);
    assert!(s.find_in_hand(P0, &PLAINS).is_some(), "drew a card");
}

/// Agent Bishop: "At the beginning of combat on your turn, put a +1/+1
/// counter on each of up to two target creatures" — two, or just one.
#[test]
fn agent_bishop_counters_up_to_two_creatures_at_combat() {
    let start = Scenario::new()
        .battlefield(P0, &[AGENT_BISHOP_MAN_IN_BLACK, BEAR_CUB])
        .build();
    let bishop = start
        .find_on_battlefield(P0, &AGENT_BISHOP_MAN_IN_BLACK)
        .unwrap();
    let bear = start.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let at_combat = advance_until(&start, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    assert_eq!(at_combat.turn.step, Step::BeginningOfCombat);

    let s = choose_targets(
        &at_combat,
        P0,
        vec![Target::Object(bishop), Target::Object(bear)],
    );
    let s = resolve_top(&s);
    assert_eq!(plus_counters(&s, bishop), 1);
    assert_eq!(plus_counters(&s, bear), 1);

    let s = resolve_top(&choose_targets(&at_combat, P0, vec![Target::Object(bear)]));
    assert_eq!(plus_counters(&s, bishop), 0);
    assert_eq!(plus_counters(&s, bear), 1);
}

/// April O'Neil, Kunoichi Trainee: "When April O'Neil enters, scry 2";
/// "can't be blocked by creatures with power 3 or greater".
#[test]
fn april_oneil_kunoichi_trainee_scries_and_slips_past_big_blockers() {
    let s = Scenario::new()
        .hand(P0, &[APRIL_ONEIL_KUNOICHI_TRAINEE])
        .library(P0, &[PLAINS, FOREST])
        .battlefield(P1, &[SERRA_ANGEL, BEAR_CUB])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &APRIL_ONEIL_KUNOICHI_TRAINEE,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let top = s.player(P0).library[0];
    let s = choose(&s, P0, vec![top]);
    let names: Vec<String> = s
        .player(P0)
        .library
        .iter()
        .map(|id| s.object(*id).unwrap().card.name.clone())
        .collect();
    assert_eq!(
        names,
        vec!["Forest", "Plains"],
        "the Plains went to the bottom"
    );

    let april = s
        .find_on_battlefield(P0, &APRIL_ONEIL_KUNOICHI_TRAINEE)
        .unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert!(s.cant_be_blocked_by(april, angel));
    assert!(!s.cant_be_blocked_by(april, bear));
}

/// Dimensional Exile: "Enchant basic land you control. When this Aura
/// enters, exile target creature an opponent controls until this Aura
/// leaves the battlefield."
#[test]
fn dimensional_exile_holds_a_creature_while_it_stays() {
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS])
        .battlefield(P1, &[PLAINS, BEAR_CUB])
        .hand(P0, &[DIMENSIONAL_EXILE])
        .card_in_hand(
            P0,
            test_sorcery(
                "test-shatter",
                Effect::Destroy(Objects::Matching(
                    ObjectFilter::permanent().with_type(CardType::Enchantment),
                )),
            ),
        )
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let mine = s.find_on_battlefield(P0, &PLAINS).unwrap();
    let theirs = s.find_on_battlefield(P1, &PLAINS).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &DIMENSIONAL_EXILE,
            vec![Target::Object(theirs)],
            Payment::from_pool()
        )
        .is_err(),
        "only a basic land you control"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &DIMENSIONAL_EXILE,
        vec![Target::Object(mine)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&target_if_asked(&s, vec![Target::Object(bear)]));
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    exiled(&s, &BEAR_CUB);

    let s = cast_free(&s, "test-shatter");
    assert!(
        s.find_on_battlefield(P1, &BEAR_CUB).is_some(),
        "back when the Aura left"
    );
}

/// East Wind Avatar: "Alliance — Whenever another creature you control
/// enters, this creature gets +1/+0 until end of turn."
#[test]
fn east_wind_avatar_grows_as_allies_arrive() {
    let s = Scenario::new()
        .battlefield(P0, &[EAST_WIND_AVATAR])
        .card_in_hand(P0, test_creature("test-ally", &[], 1, 1))
        .build();
    let avatar = s.find_on_battlefield(P0, &EAST_WIND_AVATAR).unwrap();
    assert!(s.has_keyword(avatar, Keyword::Flying));
    assert!(s.has_keyword(avatar, Keyword::Vigilance));
    let s = cast_free(&s, "test-ally");
    assert_eq!(s.stack.len(), 1, "the alliance trigger");
    let s = resolve_top(&s);
    assert_eq!(s.power(avatar), Some(3));
    assert_eq!(s.toughness(avatar), Some(4));
}

/// Featherbrained Filcher: "When this creature leaves the battlefield,
/// create a Food token."
#[test]
fn featherbrained_filcher_leaves_a_food_behind() {
    let s = Scenario::new()
        .battlefield(P0, &[FEATHERBRAINED_FILCHER])
        .card_in_hand(P0, test_wrath())
        .build();
    let s = cast_free(&s, "test-wrath");
    assert_eq!(s.stack.len(), 1, "the leaves trigger");
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield_named(P0, "Food Token").is_some());
}

/// Grounded for Life: "This spell costs {3} less to cast if it targets a
/// tapped creature. Destroy target creature."
#[test]
fn grounded_for_life_is_cheap_against_a_tapped_creature() {
    let s = Scenario::new()
        .battlefield_tapped(P1, &[BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[GROUNDED_FOR_LIFE])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &GROUNDED_FOR_LIFE,
            vec![Target::Object(angel)],
            Payment::from_pool()
        )
        .is_err(),
        "full price against an untapped creature"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &GROUNDED_FOR_LIFE,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
}

/// Hamato Guardian Stance: "Target creature gets +1/+3 and gains flying
/// until end of turn. Scry 1."
#[test]
fn hamato_guardian_stance_lifts_a_creature_and_scries() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[HAMATO_GUARDIAN_STANCE])
        .library(P0, &[PLAINS, FOREST])
        .mana(P0, ManaType::White, 1)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &HAMATO_GUARDIAN_STANCE,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    let top = s.player(P0).library[0];
    let s = choose(&s, P0, vec![top]);
    assert_eq!(
        s.object(s.player(P0).library[0]).unwrap().card.name,
        "Forest"
    );
    assert_eq!(s.power(bear), Some(3));
    assert_eq!(s.toughness(bear), Some(5));
    assert!(s.has_keyword(bear, Keyword::Flying));
}

/// High-Flying Ace: "{3}{W}: Target creature without flying gains flying
/// until end of turn. Activate only as a sorcery."
#[test]
fn high_flying_ace_gives_flying_to_a_grounded_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[HIGH_FLYING_ACE, BEAR_CUB])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let ace = s.find_on_battlefield(P0, &HIGH_FLYING_ACE).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let index = ability_index(&s, ace, "{3}{W}");
    assert!(
        activate(
            &s,
            P0,
            ace,
            index,
            vec![Target::Object(ace)],
            Payment::from_pool()
        )
        .is_err(),
        "the Ace already flies"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            ace,
            index,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.has_keyword(bear, Keyword::Flying));
}

/// Jennika: "When Jennika enters, create a 2/2 red Mutant creature
/// token"; "Plainscycling {2}".
#[test]
fn jennika_brings_a_mutant_and_plainscycles() {
    let s = Scenario::new()
        .hand(P0, &[JENNIKA_BAD_APPLE_BIG_SISTER])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &JENNIKA_BAD_APPLE_BIG_SISTER,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let mutant = s.find_on_battlefield_named(P0, "Mutant Token").unwrap();
    assert_eq!(s.power(mutant), Some(2));

    let s = Scenario::new()
        .hand(P0, &[JENNIKA_BAD_APPLE_BIG_SISTER])
        .library(P0, &[FOREST, PLAINS])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let jennika = s.find_in_hand(P0, &JENNIKA_BAD_APPLE_BIG_SISTER).unwrap();
    let index = s
        .abilities_of(jennika)
        .iter()
        .position(|a| matches!(a, Ability::Cycling { .. }))
        .unwrap();
    let s = resolve_top(&activate(&s, P0, jennika, index, vec![], Payment::from_pool()).unwrap());
    let s = if s.pending.is_some() {
        let plains = s
            .player(P0)
            .library
            .iter()
            .copied()
            .find(|id| s.object(*id).unwrap().card.name == "Plains")
            .unwrap();
        choose(&s, P0, vec![plains])
    } else {
        s
    };
    assert!(s.find_in_hand(P0, &PLAINS).is_some());
    assert!(
        s.find_in_graveyard(P0, &JENNIKA_BAD_APPLE_BIG_SISTER)
            .is_some()
    );
}

/// Koya: "When Koya enters, exile up to one other target creature. At the
/// beginning of the next end step, you may pay {3}{B}. If you don't,
/// return that card to the battlefield under its owner's control."
#[test]
fn koya_exiles_until_the_end_step_unless_paid() {
    let s = Scenario::new()
        .hand(P0, &[KOYA_DEATH_FROM_ABOVE])
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP, SWAMP])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &KOYA_DEATH_FROM_ABOVE,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    exiled(&s, &BEAR_CUB);
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);

    let declined = pay(&s, P0, None);
    assert!(
        declined.find_on_battlefield(P1, &BEAR_CUB).is_some(),
        "returned to its owner"
    );

    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let paid = pay(&s, P0, Some(Payment::tap(&swamps)));
    assert!(paid.find_on_battlefield(P1, &BEAR_CUB).is_none());
    exiled(&paid, &BEAR_CUB);
}

/// The Last Ronin's Technique: "Create three 1/1 white Ninja Turtle Spirit
/// creature tokens. If this spell's sneak cost was paid, they enter tapped
/// and attacking."
#[test]
fn the_last_ronins_technique_makes_spirits_attacking_when_sneaked() {
    let spirits = |s: &GameState| -> Vec<ObjectId> {
        s.permanents()
            .filter(|o| o.card.name == "Ninja Turtle Spirit Token")
            .map(|o| o.id)
            .collect()
    };
    let s = Scenario::new()
        .hand(P0, &[THE_LAST_RONINS_TECHNIQUE])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &THE_LAST_RONINS_TECHNIQUE,
        vec![],
        Payment::from_pool(),
    ));
    let made = spirits(&s);
    assert_eq!(made.len(), 3);
    assert!(made.iter().all(|id| !s.object(*id).unwrap().tapped));

    let s = Scenario::new()
        .battlefield(P0, &[SAVANNAH_LIONS, PLAINS, PLAINS])
        .hand(P0, &[THE_LAST_RONINS_TECHNIQUE])
        .step(Step::DeclareAttackers)
        .build();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = attack_unblocked(&s, lions);
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let s = resolve_top(&sneak(&s, &THE_LAST_RONINS_TECHNIQUE, lions, &plains));
    let made = spirits(&s);
    assert_eq!(made.len(), 3);
    for id in made {
        let o = s.object(id).unwrap();
        assert!(o.tapped);
        assert_eq!(o.attacking, Some(AttackTarget::Player(P1)));
    }
}

/// Leonardo, Big Brother: "Leonardo gets +1/+0 for each other creature
/// you control."
#[test]
fn leonardo_big_brother_counts_his_siblings() {
    let s = Scenario::new()
        .battlefield(P0, &[LEONARDO_BIG_BROTHER, BEAR_CUB, SAVANNAH_LIONS])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let leo = s.find_on_battlefield(P0, &LEONARDO_BIG_BROTHER).unwrap();
    assert_eq!(s.power(leo), Some(3));
    assert_eq!(s.toughness(leo), Some(3));
}

/// Leonardo, Big Brother: "Sneak {W}": cast for {W} in the declare
/// blockers step, he enters tapped and attacking.
#[test]
fn leonardo_big_brother_sneaks_in() {
    let s = Scenario::new()
        .battlefield(P0, &[SAVANNAH_LIONS, PLAINS])
        .hand(P0, &[LEONARDO_BIG_BROTHER])
        .step(Step::DeclareAttackers)
        .build();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = attack_unblocked(&s, lions);
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let s = resolve_top(&sneak(&s, &LEONARDO_BIG_BROTHER, lions, &plains));
    let leo = s.find_on_battlefield(P0, &LEONARDO_BIG_BROTHER).unwrap();
    assert_eq!(
        s.object(leo).unwrap().attacking,
        Some(AttackTarget::Player(P1))
    );
    assert!(s.find_in_hand(P0, &SAVANNAH_LIONS).is_some());
}

/// Leonardo, Cutting Edge: "Lifelink. Whenever you gain life, put a +1/+1
/// counter on Leonardo."
#[test]
fn leonardo_cutting_edge_grows_on_life_gain() {
    let s = Scenario::new()
        .battlefield(P0, &[LEONARDO_CUTTING_EDGE])
        .card_in_hand(P0, test_sorcery("test-salve", Effect::gain_life(3)))
        .build();
    let leo = s.find_on_battlefield(P0, &LEONARDO_CUTTING_EDGE).unwrap();
    assert!(s.has_keyword(leo, Keyword::Lifelink));
    let s = cast_free(&s, "test-salve");
    assert_eq!(s.stack.len(), 1, "the life-gain trigger");
    let s = resolve_top(&s);
    assert_eq!(plus_counters(&s, leo), 1);
    assert_eq!(s.player(P0).life, 23);
}

/// Leonardo, Sewer Samurai: "During your turn, you may cast creature
/// spells with power or toughness 1 or less from your graveyard. If you
/// cast a spell this way, that creature enters with a finality counter on
/// it."
#[test]
fn leonardo_sewer_samurai_recasts_small_creatures_with_finality() {
    let s = Scenario::new()
        .battlefield(P0, &[LEONARDO_SEWER_SAMURAI])
        .graveyard(P0, &[SAVANNAH_LIONS, BEAR_CUB])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let samurai = s.find_on_battlefield(P0, &LEONARDO_SEWER_SAMURAI).unwrap();
    assert!(s.has_keyword(samurai, Keyword::DoubleStrike));
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    assert!(
        cast_from(&s, P0, bear, vec![], Payment::from_pool()).is_err(),
        "a 2/2 can't be cast from the graveyard"
    );
    let lions = s.find_in_graveyard(P0, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast_from(&s, P0, lions, vec![], Payment::from_pool()).unwrap());
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    assert_eq!(
        s.object(lions).unwrap().counter(&CounterKind::finality()),
        1
    );
}

/// Leonardo, Sewer Samurai: not on an opponent's turn.
#[test]
fn leonardo_sewer_samurai_only_during_your_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[LEONARDO_SEWER_SAMURAI])
        .graveyard(P0, &[SAVANNAH_LIONS])
        .card_in_hand(
            P0,
            CardDefinition::instant(OracleId::new("test-flash"), "test-flash", "{0}")
                .spell(vec![], Effect::Sequence(vec![])),
        )
        .active_player(P1)
        .mana(P0, ManaType::White, 1)
        .build();
    let s = apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap();
    assert_eq!(s.priority, Some(P0));
    let lions = s.find_in_graveyard(P0, &SAVANNAH_LIONS).unwrap();
    assert!(cast_from(&s, P0, lions, vec![], Payment::from_pool()).is_err());
}

/// Leonardo's Technique: "Return one or two target creature cards each
/// with mana value 3 or less from your graveyard to the battlefield."
#[test]
fn leonardos_technique_returns_two_small_creatures() {
    let s = Scenario::new()
        .graveyard(P0, &[SAVANNAH_LIONS, BEAR_CUB, SERRA_ANGEL])
        .hand(P0, &[LEONARDOS_TECHNIQUE])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let lions = s.find_in_graveyard(P0, &SAVANNAH_LIONS).unwrap();
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &LEONARDOS_TECHNIQUE,
            vec![Target::Object(angel)],
            Payment::from_pool()
        )
        .is_err(),
        "mana value 5"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &LEONARDOS_TECHNIQUE,
        vec![Target::Object(lions), Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &SAVANNAH_LIONS).is_some());
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_graveyard(P0, &SERRA_ANGEL).is_some());
}

/// Lita: "Alliance — Whenever another creature you control enters, choose
/// one that hasn't been chosen this turn": a +1/+1 counter on Lita, a
/// Food, or scry 1.
#[test]
fn lita_chooses_a_new_mode_each_time() {
    let available = |s: &GameState| match &s.pending {
        Some(Decision::TriggerMode { available, .. }) => available.clone(),
        other => panic!("expected a mode choice, got {other:?}"),
    };
    let s = Scenario::new()
        .battlefield(P0, &[LITA_LITTLE_ORPHAN_AMPHIBIAN])
        .card_in_hand(P0, test_creature("test-a", &[], 1, 1))
        .card_in_hand(P0, test_creature("test-b", &[], 1, 1))
        .card_in_hand(P0, test_creature("test-c", &[], 1, 1))
        .library(P0, &[PLAINS, FOREST])
        .build();
    let lita = s
        .find_on_battlefield(P0, &LITA_LITTLE_ORPHAN_AMPHIBIAN)
        .unwrap();
    let s = cast_free(&s, "test-a");
    assert_eq!(available(&s), vec![0, 1, 2]);
    let s = resolve_top(&option(&s, P0, 0));
    assert_eq!(plus_counters(&s, lita), 1);

    let s = cast_free(&s, "test-b");
    assert_eq!(available(&s), vec![1, 2], "the counter was chosen");
    let s = resolve_top(&option(&s, P0, 1));
    assert!(s.find_on_battlefield_named(P0, "Food Token").is_some());

    let s = cast_free(&s, "test-c");
    assert_eq!(available(&s), vec![2]);
    let s = resolve_top(&option(&s, P0, 2));
    let s = keep_all(&s);
    assert!(s.pending.is_none());
}

/// Mighty Mutanimals: "When this creature enters, create a 2/2 red Mutant
/// creature token. Alliance — Whenever another creature you control
/// enters, put a +1/+1 counter on target creature you control."
#[test]
fn mighty_mutanimals_brings_a_mutant_and_rallies() {
    let s = Scenario::new()
        .hand(P0, &[MIGHTY_MUTANIMALS])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MIGHTY_MUTANIMALS,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let mutant = s.find_on_battlefield_named(P0, "Mutant Token").unwrap();
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(theirs)],
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "a creature you control"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(mutant)]));
    assert_eq!(plus_counters(&s, mutant), 1);
}

/// Prehistoric Pet: "can't be blocked by creatures with greater power".
#[test]
fn prehistoric_pet_evades_bigger_blockers() {
    let s = Scenario::new()
        .battlefield(P0, &[PREHISTORIC_PET])
        .battlefield(P1, &[BEAR_CUB])
        .permanent(P1, test_creature("test-small", &[], 1, 1))
        .build();
    let pet = s.find_on_battlefield(P0, &PREHISTORIC_PET).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let small = s.find_on_battlefield_named(P1, "test-small").unwrap();
    assert!(s.cant_be_blocked_by(pet, bear));
    assert!(!s.cant_be_blocked_by(pet, small));
}

/// Prehistoric Pet: "{1}{W}, {T}: Return another target creature you
/// control to its owner's hand. Activate only during your turn."
#[test]
fn prehistoric_pet_bounces_a_friend_on_your_turn() {
    let mine = Scenario::new()
        .battlefield(P0, &[PREHISTORIC_PET, BEAR_CUB])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let pet = mine.find_on_battlefield(P0, &PREHISTORIC_PET).unwrap();
    let bear = mine.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let index = ability_index(&mine, pet, "{1}{W}, {T}");
    assert!(
        activate(
            &mine,
            P0,
            pet,
            index,
            vec![Target::Object(pet)],
            Payment::from_pool()
        )
        .is_err(),
        "another creature"
    );
    let s = resolve_top(
        &activate(
            &mine,
            P0,
            pet,
            index,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());

    let theirs = Scenario::new()
        .battlefield(P0, &[PREHISTORIC_PET, BEAR_CUB])
        .active_player(P1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = apply(&theirs, GameAction::pass(P1), &ApplyFlags::NONE).unwrap();
    assert_eq!(s.priority, Some(P0));
    let pet = s.find_on_battlefield(P0, &PREHISTORIC_PET).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(
        activate(
            &s,
            P0,
            pet,
            index,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Quintessential Katana: "Equipped creature gets +1/+1 and has 'Whenever
/// this creature deals combat damage, untap it and you gain 2 life.'"
#[test]
fn quintessential_katana_untaps_and_heals_after_combat_damage() {
    let s = Scenario::new()
        .attached(P0, &QUINTESSENTIAL_KATANA, P0, &BEAR_CUB)
        .battlefield(P0, &[BEAR_CUB])
        .step(Step::DeclareAttackers)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!(s.power(bear), Some(3));
    assert_eq!(s.toughness(bear), Some(3));
    let s = attack(&s, P0, &[bear], P1);
    let s = advance_until(&s, |s| !s.stack.is_empty());
    assert_eq!(s.player(P1).life, 17);
    assert!(s.object(bear).unwrap().tapped);
    let s = resolve_top(&s);
    assert!(!s.object(bear).unwrap().tapped);
    assert_eq!(s.player(P0).life, 22);
}

/// Quintessential Katana on a trampler that's blocked: damage to the
/// blocker and the player at once triggers the granted ability once.
#[test]
fn quintessential_katana_triggers_once_for_trample_damage() {
    let s = Scenario::new()
        .attached(P0, &QUINTESSENTIAL_KATANA, P0, &RAMPAGING_BALOTHS)
        .battlefield(P0, &[RAMPAGING_BALOTHS])
        .battlefield(P1, &[BEAR_CUB])
        .step(Step::DeclareAttackers)
        .build();
    let baloths = s.find_on_battlefield(P0, &RAMPAGING_BALOTHS).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = attack(&s, P0, &[baloths], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P1, bear, baloths);
    let s = advance_until(&s, |s| !s.stack.is_empty());
    assert_eq!(s.player(P1).life, 15, "7 power, 2 to the Bear");
    assert_eq!(s.stack.len(), 1, "one trigger");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 22);
}

/// Quintessential Katana: "Whenever a Ninja you control enters, you may
/// attach this Equipment to it" — yes, no, and not for a non-Ninja.
#[test]
fn quintessential_katana_jumps_to_an_entering_ninja() {
    let s = Scenario::new()
        .battlefield(P0, &[QUINTESSENTIAL_KATANA])
        .card_in_hand(P0, test_creature("test-ninja", &["Ninja"], 1, 1))
        .card_in_hand(P0, test_creature("test-bear", &["Bear"], 2, 2))
        .build();
    let katana = s.find_on_battlefield(P0, &QUINTESSENTIAL_KATANA).unwrap();
    let not_ninja = cast_free(&s, "test-bear");
    assert!(not_ninja.stack.is_empty(), "no trigger for a Bear");

    let s = resolve_top(&cast_free(&s, "test-ninja"));
    let ninja = s.find_on_battlefield_named(P0, "test-ninja").unwrap();
    let yes = option(&s, P0, 1);
    assert_eq!(yes.object(katana).unwrap().attached_to, Some(ninja));
    assert_eq!(yes.power(ninja), Some(2));
    let no = option(&s, P0, 0);
    assert_eq!(no.object(katana).unwrap().attached_to, None);
}

/// Sally Pride: "When Sally Pride enters, create X 2/2 red Mutant creature
/// tokens, where X is the number of nontoken creatures you control."
#[test]
fn sally_pride_makes_a_mutant_per_nontoken_creature() {
    let s = Scenario::new()
        .hand(P0, &[SALLY_PRIDE_LIONESS_LEADER])
        .battlefield(P0, &[BEAR_CUB])
        .permanent(P0, cards::token(&cards::token_ids::MUTANT_2_2_RED).unwrap())
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SALLY_PRIDE_LIONESS_LEADER,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let mutants = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Mutant Token")
        .count();
    assert_eq!(mutants, 3, "one before, two for Sally and the Bear");
}

/// Sally Pride: "Whenever Sally Pride attacks, put a +1/+1 counter on each
/// creature you control."
#[test]
fn sally_pride_attacks_and_counters_the_team() {
    let s = Scenario::new()
        .battlefield(P0, &[SALLY_PRIDE_LIONESS_LEADER, BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .step(Step::DeclareAttackers)
        .build();
    let sally = s
        .find_on_battlefield(P0, &SALLY_PRIDE_LIONESS_LEADER)
        .unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&attack(&s, P0, &[sally], P1));
    assert_eq!(plus_counters(&s, sally), 1);
    assert_eq!(plus_counters(&s, bear), 1);
    assert_eq!(plus_counters(&s, theirs), 0);
}

/// Triceraton Commander: "When this creature enters, create X 2/2 white
/// Dinosaur Soldier creature tokens"; "Whenever this creature attacks,
/// Dinosaurs you control other than this creature get +1/+1 and gain
/// flying until end of turn."
#[test]
fn triceraton_commander_raises_and_lifts_its_herd() {
    let s = Scenario::new()
        .hand(P0, &[TRICERATON_COMMANDER])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &TRICERATON_COMMANDER,
        vec![],
        2,
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let soldiers = s
        .permanents()
        .filter(|o| o.card.name == "Dinosaur Soldier Token")
        .count();
    assert_eq!(soldiers, 2);

    let s = Scenario::new()
        .battlefield(P0, &[TRICERATON_COMMANDER, PREHISTORIC_PET, BEAR_CUB])
        .permanent(
            P0,
            cards::token(&cards::token_ids::DINOSAUR_SOLDIER).unwrap(),
        )
        .step(Step::DeclareAttackers)
        .build();
    let commander = s.find_on_battlefield(P0, &TRICERATON_COMMANDER).unwrap();
    let pet = s.find_on_battlefield(P0, &PREHISTORIC_PET).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let soldier = s
        .find_on_battlefield_named(P0, "Dinosaur Soldier Token")
        .unwrap();
    let s = resolve_top(&attack(&s, P0, &[commander], P1));
    assert_eq!(s.power(soldier), Some(3));
    assert!(s.has_keyword(soldier, Keyword::Flying));
    assert_eq!(s.power(pet), Some(2));
    assert!(s.has_keyword(pet, Keyword::Flying));
    assert_eq!(s.power(commander), Some(2), "not itself");
    assert_eq!(s.power(bear), Some(2), "not a Dinosaur");
    assert!(!s.has_keyword(bear, Keyword::Flying));
}

/// Turncoat Kunoichi: "When this creature enters, choose target creature
/// an opponent controls. Exile that creature until this creature leaves
/// the battlefield."
#[test]
fn turncoat_kunoichi_exiles_until_it_leaves() {
    let s = Scenario::new()
        .hand(P0, &[TURNCOAT_KUNOICHI])
        .battlefield(P1, &[BEAR_CUB])
        .card_in_hand(P0, test_wrath())
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TURNCOAT_KUNOICHI,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&target_if_asked(&s, vec![Target::Object(bear)]));
    exiled(&s, &BEAR_CUB);
    let s = cast_free(&s, "test-wrath");
    assert!(
        s.find_on_battlefield(P1, &BEAR_CUB).is_some(),
        "back when the Kunoichi left"
    );
}

/// Turncoat Kunoichi: "If this creature's sneak cost was paid, instead
/// exile the chosen creature" — for good.
#[test]
fn turncoat_kunoichi_sneaked_exiles_for_good() {
    let s = Scenario::new()
        .battlefield(P0, &[SAVANNAH_LIONS, PLAINS, PLAINS, PLAINS, SWAMP])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[TURNCOAT_KUNOICHI])
        .card_in_hand(
            P0,
            CardDefinition::instant(
                OracleId::new("test-instant-wrath"),
                "test-instant-wrath",
                "{0}",
            )
            .spell(
                vec![],
                Effect::Destroy(Objects::Matching(ObjectFilter::creature())),
            ),
        )
        .step(Step::DeclareAttackers)
        .build();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = attack_unblocked(&s, lions);
    let mut lands = s.find_all_on_battlefield(P0, &PLAINS);
    lands.extend(s.find_all_on_battlefield(P0, &SWAMP));
    let s = resolve_top(&sneak(&s, &TURNCOAT_KUNOICHI, lions, &lands));
    let s = resolve_top(&target_if_asked(&s, vec![Target::Object(angel)]));
    exiled(&s, &SERRA_ANGEL);
    let s = cast_free(&s, "test-instant-wrath");
    assert!(s.find_on_battlefield(P0, &TURNCOAT_KUNOICHI).is_none());
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    exiled(&s, &SERRA_ANGEL);
}

/// Turtles Forever: "Search your library and/or outside the game for
/// exactly four legendary creature cards you own with different names, then
/// reveal those cards. An opponent chooses two of them. Put the chosen
/// cards into your hand and shuffle the rest into your library."
#[test]
fn turtles_forever_finds_four_legends_and_the_opponent_picks_two() {
    let s = Scenario::new()
        .mana(P0, ManaType::White, 4)
        .hand(P0, &[TURTLES_FOREVER])
        .library(P0, &[KRANG_SHREDDER, SERRA_ANGEL, SOKKA_BOLD_BOOMERANGER])
        .sideboard(P0, &[RAPH_MIKEY_TROUBLEMAKERS, STORM_WINDRIDER])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TURTLES_FOREVER,
        vec![],
        Payment::from_pool(),
    ));
    // Library first (Krang, Sokka: not the Angel), then outside the game.
    let pick = |s: &GameState| option(s, P0, 0);
    let s = pick(&pick(&pick(&pick(&s))));
    let found = match &s.pending {
        Some(Decision::EffectChoice {
            player: P1,
            choice: EffectChoice::ChooseFoundCards { found, .. },
            ..
        }) => found.clone(),
        other => panic!("the opponent chooses two: {other:?}"),
    };
    assert_eq!(found.len(), 4);
    let s = option(&option(&s, P1, 3), P1, 0); // Storm, then Krang
    assert!(s.find_in_hand(P0, &STORM_WINDRIDER).is_some());
    assert!(s.find_in_hand(P0, &KRANG_SHREDDER).is_some());
    assert_eq!(
        s.player(P0).library.len(),
        3,
        "the Angel, Sokka and Raph & Mikey"
    );
    assert!(s.player(P0).sideboard.is_empty());
}

/// Uneasy Alliance:"Enchanted creature can't attack or block"; "{5},
/// Sacrifice this Aura: Exile enchanted creature. You create a 1/1 black
/// Ninja creature token. Activate only as a sorcery."
#[test]
fn uneasy_alliance_exiles_the_creature_and_makes_a_ninja() {
    let s = Scenario::new()
        .mana(P0, ManaType::Colorless, 5)
        .battlefield(P1, &[BEAR_CUB])
        .attached(P0, &UNEASY_ALLIANCE, P1, &BEAR_CUB)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert!(s.cant_attack(bear) && s.cant_block(bear));
    let aura = s.find_on_battlefield(P0, &UNEASY_ALLIANCE).unwrap();
    let index = ability_index(&s, aura, "Sacrifice this Aura");
    let mut opponents_turn = s.clone();
    opponents_turn.turn.active_player = P1;
    assert!(
        activate(
            &opponents_turn,
            P0,
            aura,
            index,
            vec![],
            Payment::from_pool()
        )
        .is_err(),
        "only as a sorcery"
    );
    let s = resolve_top(&activate(&s, P0, aura, index, vec![], Payment::from_pool()).unwrap());
    exiled(&s, &BEAR_CUB);
    let ninja = s.find_on_battlefield_named(P0, "Ninja Token").unwrap();
    assert_eq!(s.power(ninja), Some(1));
}
