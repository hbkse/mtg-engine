//! The Lord of the Rings (LTR) multicolored cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// A test artifact with "{0}: The Ring tempts you."
fn test_ring() -> CardDefinition {
    CardDefinition::artifact(OracleId::new("test-ring"), "Test Ring", "{0}").with_ability(
        Ability::activated(vec![], vec![], Effect::ring_tempts_you())
            .with_text("{0}: The Ring tempts you."),
    )
}

/// A test artifact with "{0}: Scry N."
fn test_scryer(n: i32) -> CardDefinition {
    CardDefinition::artifact(OracleId::new("test-scryer"), "Test Scryer", "{0}")
        .with_ability(Ability::activated(vec![], vec![], Effect::scry(n)).with_text("{0}: Scry."))
}

/// A test artifact with "{0}: Destroy target creature." and "Sacrifice a
/// permanent: You gain 1 life."
fn test_killer() -> CardDefinition {
    CardDefinition::artifact(OracleId::new("test-killer"), "Test Killer", "{0}")
        .with_ability(
            Ability::activated(
                vec![],
                vec![TargetSpec::creature()],
                Effect::Destroy(Objects::Target(0)),
            )
            .with_text("{0}: Destroy target creature."),
        )
        .with_ability(
            Ability::activated(
                vec![Cost::SacrificeMatching(ObjectFilter::permanent())],
                vec![],
                Effect::gain_life(1),
            )
            .with_text("Sacrifice a permanent: You gain 1 life."),
        )
}

/// A vanilla test creature.
fn test_creature(name: &str, subtypes: &[&str], power: i32, toughness: i32) -> CardDefinition {
    CardDefinition::creature(
        OracleId::new(format!("test-{name}")),
        name,
        "{0}",
        subtypes,
        power,
        toughness,
    )
}

fn by_name(s: &GameState, player: PlayerId, name: &str) -> ObjectId {
    s.find_on_battlefield_named(player, name)
        .unwrap_or_else(|| panic!("no {name}"))
}

/// Player 0 uses the test artifact of that name; the ability resolves (its
/// triggers are on the stack, or it's waiting for a choice).
fn use_test(s: &GameState, name: &str, targets: Vec<Target>) -> GameState {
    let id = by_name(s, P0, name);
    resolve_top(&activate(s, P0, id, 0, targets, Payment::default()).unwrap())
}

/// Player 0's test ring tempts them; they choose `bearer` if asked.
fn tempt(s: &GameState, bearer: ObjectId) -> GameState {
    let s = use_test(s, "Test Ring", vec![]);
    match &s.pending {
        Some(Decision::EffectChoice { .. }) => choose(&s, P0, vec![bearer]),
        _ => s,
    }
}

/// Player 0's test killer destroys the creature.
fn kill(s: &GameState, creature: ObjectId) -> GameState {
    use_test(s, "Test Killer", vec![Target::Object(creature)])
}

fn sacrifice(s: &GameState, permanent: ObjectId) -> GameState {
    let id = by_name(s, P0, "Test Killer");
    resolve_top(&activate(s, P0, id, 1, vec![], sacrificing(permanent)).unwrap())
}

fn plus_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn count_named(s: &GameState, player: PlayerId, name: &str) -> usize {
    s.permanents_controlled_by(player)
        .into_iter()
        .filter(|id| s.object(*id).unwrap().card.name == name)
        .count()
}

fn bearer(s: &GameState) -> Option<ObjectId> {
    s.objects_matching(&ObjectFilter::permanent().ring_bearer(true), P0, None)
        .first()
        .copied()
}

fn on_stack(s: &GameState) -> usize {
    s.stack.len()
}

/// To the active player's end step, with whatever triggered there waiting.
fn to_end_step(s: &GameState) -> GameState {
    advance_until(s, |s| s.turn.step == Step::End && s.priority.is_some())
}

/// Aragorn, the Uniter: each of the spell's colors triggers its own ability,
/// and only yours.
#[test]
fn aragorn_the_uniter_triggers_for_each_color() {
    let gold = CardDefinition::instant(OracleId::new("test-gold"), "Gold", "{W}{U}{R}{G}")
        .spell(vec![], Effect::gain_life(1));
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[ARAGORN_THE_UNITER])
            .card_in_hand(P0, gold)
            .library(P0, &[FOREST, ISLAND, PLAINS]),
        P0,
        "{W}{U}{R}{G}",
    )
    .build();
    let aragorn = bf(&s, P0, &ARAGORN_THE_UNITER);
    let spell = s.player(P0).hand[0];
    let mut s = cast_from(&s, P0, spell, vec![], Payment::from_pool()).unwrap();
    // The green one's creature is chosen (the red one's opponent too, if asked).
    while let Some(Decision::TriggerTargets { .. }) = &s.pending {
        s = apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(aragorn)],
            },
            &ApplyFlags::NONE,
        )
        .unwrap_or_else(|_| choose_targets(&s, P0, vec![Target::Player(P1)]));
    }
    assert_eq!(on_stack(&s), 5);
    for _ in 0..4 {
        s = resolve_top(&s);
        if let Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        }) = &s.pending
        {
            s = keep_all(&s);
        }
    }
    assert_eq!(count_named(&s, P0, "Human Soldier Token"), 1);
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(pt(&s, aragorn), (9, 9));

    // One color, one trigger; a colorless spell, none.
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[ARAGORN_THE_UNITER])
            .hand(P0, &[SHOCK, SOL_RING]),
        P0,
        "{1}{R}",
    )
    .build();
    let one = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let one = match &one.pending {
        Some(_) => choose_targets(&one, P0, vec![Target::Player(P1)]),
        None => one,
    };
    assert_eq!(on_stack(&one), 2);
    let none = cast(&s, P0, &SOL_RING, vec![], Payment::from_pool());
    assert_eq!(on_stack(&none), 1);
}

/// Arwen, Mortal Queen enters with an indestructible counter; removing it as
/// a cost, another creature gains indestructible until end of turn and both
/// get a +1/+1 and a lifelink counter.
#[test]
fn arwen_mortal_queen_trades_her_counter() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS])
            .hand(P0, &[ARWEN_MORTAL_QUEEN]),
        P0,
        "{1}{G}{W}{2}",
    )
    .unknown_library(P0, 5)
    .unknown_library(P1, 5)
    .build();
    let s = play(&s, P0, &ARWEN_MORTAL_QUEEN, vec![]);
    let arwen = bf(&s, P0, &ARWEN_MORTAL_QUEEN);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert!(s.has_keyword(arwen, Keyword::Indestructible));
    let on = |t| {
        use_ability(
            &s,
            P0,
            &ARWEN_MORTAL_QUEEN,
            "Remove an indestructible",
            vec![Target::Object(t)],
        )
    };
    assert!(on(arwen).is_err(), "another target creature");
    let s = on(bears).unwrap();
    assert!(!s.has_keyword(arwen, Keyword::Indestructible), "a cost");
    let s = resolve_top(&s);
    assert!(s.has_keyword(bears, Keyword::Indestructible));
    for id in [arwen, bears] {
        assert_eq!(pt(&s, id), (3, 3));
        assert!(s.has_keyword(id, Keyword::Lifelink));
    }
    assert!(!s.has_keyword(arwen, Keyword::Indestructible));
    let refused = use_ability(
        &s,
        P0,
        &ARWEN_MORTAL_QUEEN,
        "Remove an indestructible",
        vec![Target::Object(bears)],
    );
    assert!(refused.is_err(), "no counter left");
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    assert!(!s.has_keyword(bears, Keyword::Indestructible));
    assert!(s.has_keyword(bears, Keyword::Lifelink));
}

/// Arwen, Mortal Queen: with the target gone, nobody gets counters.
#[test]
fn arwen_mortal_queen_does_nothing_without_its_target() {
    let s = Scenario::new()
        .battlefield(P0, &[ARWEN_MORTAL_QUEEN, GRIZZLY_BEARS])
        .counters(
            P0,
            &ARWEN_MORTAL_QUEEN,
            CounterKind::Named("indestructible".into()),
            1,
        )
        .permanent(P0, test_killer())
        .mana(P0, ManaType::Green, 1)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = use_ability(
        &s,
        P0,
        &ARWEN_MORTAL_QUEEN,
        "Remove an indestructible",
        vec![Target::Object(bears)],
    )
    .unwrap();
    let s = resolve_stack(&kill(&s, bears));
    let arwen = bf(&s, P0, &ARWEN_MORTAL_QUEEN);
    assert_eq!(pt(&s, arwen), (2, 2));
}

/// Arwen Undómiel: the target is chosen once the scry is finished.
#[test]
fn arwen_undomiel_puts_a_counter_when_you_scry() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[ARWEN_UNDOMIEL])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .library(P0, &[FOREST, ISLAND]),
        P0,
        "{4}{G}{U}",
    )
    .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = resolve_top(&use_ability(&s, P0, &ARWEN_UNDOMIEL, "Scry 2", vec![]).unwrap());
    let s = keep_all(&s);
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert_eq!(pt(&s, bears), (3, 3));
}

/// The Balrog, Durin's Bane costs {1} less for each permanent any player
/// sacrificed this turn, never less than {B}{R}.
#[test]
fn the_balrog_durins_bane_costs_less_for_each_sacrifice() {
    let build = |n: usize| {
        let mut s = pool_for(
            Scenario::new()
                .hand(P0, &[THE_BALROG_DURINS_BANE])
                .permanent(P0, test_killer())
                .battlefield(P0, &[FOREST; 7]),
            P0,
            "{B}{R}{2}",
        )
        .build();
        for _ in 0..n {
            s = sacrifice(&s, bf(&s, P0, &FOREST));
        }
        s
    };
    let play_it =
        |s: &GameState| try_cast(s, P0, &THE_BALROG_DURINS_BANE, vec![], Payment::from_pool());
    assert!(play_it(&build(2)).is_err());
    assert!(play_it(&build(3)).is_ok());
    let s = play_it(&build(7)).unwrap();
    assert_eq!(
        s.player(P0).mana_pool.total(),
        2,
        "it still costs {{B}}{{R}}"
    );
}

/// The Balrog can't be blocked except by legendary creatures, and destroys
/// an artifact or creature an opponent controls as it dies.
#[test]
fn the_balrog_durins_bane_fights_legends_and_takes_something_with_it() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[THE_BALROG_DURINS_BANE, SOL_RING])
        .permanent(P0, test_killer())
        .battlefield(P1, &[GRIZZLY_BEARS, ISAMARU_HOUND_OF_KONDA, BONESPLITTER])
        .build();
    let balrog = bf(&s, P0, &THE_BALROG_DURINS_BANE);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let isamaru = bf(&s, P1, &ISAMARU_HOUND_OF_KONDA);
    let splitter = bf(&s, P1, &BONESPLITTER);
    let ring = bf(&s, P0, &SOL_RING);
    let a = to_declare_blockers(&attack(&s, P0, &[balrog], P1));
    assert!(try_declare_blocks(&a, P1, &[(bears, balrog)]).is_err());
    assert!(try_declare_blocks(&a, P1, &[(isamaru, balrog)]).is_ok());

    let s = kill(&attack(&s, P0, &[balrog], P1), balrog);
    let own = GameAction::ChooseTargets {
        player: P0,
        targets: vec![Target::Object(ring)],
    };
    assert!(apply(&s, own, &ApplyFlags::NONE).is_err());
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(splitter)]));
    assert!(s.find_on_battlefield(P1, &BONESPLITTER).is_none());
}

/// Bilbo, Retired Burglar: the Ring tempts you as he enters and as he
/// leaves; his combat damage to a player makes a Treasure.
#[test]
fn bilbo_retired_burglar_tempts_twice_and_steals() {
    let s = pool_for(
        Scenario::new()
            .hand(P0, &[BILBO_RETIRED_BURGLAR])
            .permanent(P0, test_killer()),
        P0,
        "{1}{U}{R}",
    )
    .build();
    let s = resolve_stack(&play(&s, P0, &BILBO_RETIRED_BURGLAR, vec![]));
    let bilbo = bf(&s, P0, &BILBO_RETIRED_BURGLAR);
    assert_eq!(bearer(&s), Some(bilbo));
    assert_eq!(s.player(P0).ring_tempted, 1);
    // He leaves: nobody can be chosen, but the Ring still tempts you.
    let s = resolve_stack(&kill(&s, bilbo));
    assert_eq!(bearer(&s), None);
    assert_eq!(s.player(P0).ring_tempted, 2);

    let s = Scenario::new()
        .battlefield(P0, &[BILBO_RETIRED_BURGLAR])
        .build();
    let bilbo = bf(&s, P0, &BILBO_RETIRED_BURGLAR);
    let s = resolve_stack(&hit_unblocked(&s, bilbo));
    assert_eq!(count_named(&s, P0, "Treasure Token"), 1);
}

/// Butterbur, Bree Innkeeper: a Food at your end step only if you control
/// none, checked again as it resolves.
#[test]
fn butterbur_bree_innkeeper_makes_a_food_if_you_have_none() {
    let base = || {
        Scenario::new()
            .battlefield(P0, &[BUTTERBUR_BREE_INNKEEPER])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
    };
    let s = to_end_step(&base().build());
    assert_eq!(on_stack(&s), 1);
    let s = resolve_top(&s);
    assert_eq!(count_named(&s, P0, "Food Token"), 1);
    // Not on the opponent's end step, nor with a Food.
    let s = to_end_step(&advance_until(&s, |s| s.turn.active_player == P1));
    assert_eq!(on_stack(&s), 0);
    let s = advance_until(&s, |s| s.turn.active_player == P0);
    assert_eq!(on_stack(&to_end_step(&s)), 0);
}

/// Denethor, Ruling Steward: one Soldier at your end step if a creature died
/// under your control this turn, even before he was there.
#[test]
fn denethor_ruling_steward_replaces_the_fallen() {
    let base = || {
        pool_for(
            Scenario::new()
                .hand(P0, &[DENETHOR_RULING_STEWARD])
                .permanent(P0, test_killer())
                .battlefield(P0, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
                .battlefield(P1, &[HILL_GIANT]),
            P0,
            "{1}{W}{B}",
        )
        .build()
    };
    let s = base();
    let s = kill(&s, bf(&s, P0, &GRIZZLY_BEARS));
    let s = kill(&s, bf(&s, P0, &SAVANNAH_LIONS));
    let s = to_end_step(&play(&s, P0, &DENETHOR_RULING_STEWARD, vec![]));
    assert_eq!(on_stack(&s), 1);
    assert_eq!(count_named(&resolve_top(&s), P0, "Human Soldier Token"), 1);
    // An opponent's creature doesn't count.
    let s = base();
    let s = kill(&s, bf(&s, P1, &HILL_GIANT));
    let s = to_end_step(&play(&s, P0, &DENETHOR_RULING_STEWARD, vec![]));
    assert_eq!(on_stack(&s), 0);
}

/// Denethor, Ruling Steward: sacrifices another creature to drain 1.
#[test]
fn denethor_ruling_steward_sacrifices_another_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[DENETHOR_RULING_STEWARD, GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 4)
        .build();
    let denethor = bf(&s, P0, &DENETHOR_RULING_STEWARD);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, denethor, "Sacrifice another");
    assert!(activate(&s, P0, denethor, i, vec![], sacrificing(denethor)).is_err());
    let s = resolve_top(&activate(&s, P0, denethor, i, vec![], sacrificing(bears)).unwrap());
    assert_eq!((s.player(P0).life, s.player(P1).life), (21, 19));
}

/// Player 0 attacks with a Bears beside Doors of Durin and scries, keeping
/// the order; the reveal is asked for.
fn doors_attack(top: CardDefinition, others: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[DOORS_OF_DURIN, GRIZZLY_BEARS])
        .battlefield(P0, others)
        .card_in_library(P0, top)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = resolve_top(&attack(&s, P0, &[bf(&s, P0, &GRIZZLY_BEARS)], P1));
    keep_all(&s)
}

/// Doors of Durin: a creature card revealed enters tapped and attacking, with
/// trample for a Dwarf and hexproof for an Elf until your next turn, itself
/// seen.
#[test]
fn doors_of_durin_brings_in_an_attacker() {
    let dwarf = || test_creature("Dwarf", &["Dwarf"], 3, 3);
    let s = option(&doors_attack(dwarf(), &[]), P0, 1);
    let id = by_name(&s, P0, "Dwarf");
    assert!(s.object(id).unwrap().tapped);
    assert!(s.has_keyword(id, Keyword::Trample), "it is itself a Dwarf");
    assert!(!s.has_keyword(id, Keyword::Hexproof));
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P1).life, 15);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::End
    });
    assert!(s.has_keyword(id, Keyword::Trample), "until your next turn");
    let s = advance_until(&s, |s| s.turn.active_player == P0);
    assert!(!s.has_keyword(id, Keyword::Trample));

    let s = option(
        &doors_attack(test_creature("Ogre", &["Ogre"], 3, 3), &[LLANOWAR_ELVES]),
        P0,
        1,
    );
    let id = by_name(&s, P0, "Ogre");
    assert!(s.has_keyword(id, Keyword::Hexproof));
    assert!(!s.has_keyword(id, Keyword::Trample));
}

/// Doors of Durin: declining, or revealing a noncreature card, moves nothing.
#[test]
fn doors_of_durin_leaves_other_cards_on_top() {
    let ring = || CardDefinition::artifact(OracleId::new("test-rock"), "Rock", "{0}");
    let s = option(&doors_attack(ring(), &[]), P0, 1);
    assert_eq!(s.player(P0).library.len(), 6);
    let s = option(
        &doors_attack(test_creature("Dwarf", &["Dwarf"], 3, 3), &[]),
        P0,
        0,
    );
    assert_eq!(s.player(P0).library.len(), 6);
}

/// Elrond, Master of Healing: up to as many targets as cards looked at.
#[test]
fn elrond_master_of_healing_counts_the_cards_looked_at() {
    let build = |n: usize| {
        let s = Scenario::new()
            .battlefield(
                P0,
                &[ELROND_MASTER_OF_HEALING, GRIZZLY_BEARS, SAVANNAH_LIONS],
            )
            .battlefield(P1, &[HILL_GIANT])
            .permanent(P0, test_scryer(3))
            .library(P0, &vec![FOREST; n])
            .build();
        keep_all(&use_test(&s, "Test Scryer", vec![]))
    };
    // Scry 3 with two cards: two targets.
    let s = build(2);
    let [elrond, bears, lions] =
        [ELROND_MASTER_OF_HEALING, GRIZZLY_BEARS, SAVANNAH_LIONS].map(|c| bf(&s, P0, &c));
    let three = GameAction::ChooseTargets {
        player: P0,
        targets: [elrond, bears, lions].map(Target::Object).to_vec(),
    };
    assert!(apply(&s, three.clone(), &ApplyFlags::NONE).is_err());
    let two = resolve_top(&choose_targets(
        &s,
        P0,
        vec![Target::Object(elrond), Target::Object(bears)],
    ));
    assert_eq!(
        [elrond, bears, lions].map(|c| plus_counters(&two, c)),
        [1, 1, 0]
    );
    let none = resolve_top(&choose_targets(&s, P0, vec![]));
    assert_eq!(plus_counters(&none, elrond), 0);
    assert!(apply(&build(5), three, &ApplyFlags::NONE).is_ok());
}

/// Elrond, Master of Healing: you may draw when an opponent targets your
/// creature with a +1/+1 counter, not one without, not your own spell.
#[test]
fn elrond_master_of_healing_draws_when_a_healed_creature_is_targeted() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(
            P0,
            &[ELROND_MASTER_OF_HEALING, GRIZZLY_BEARS, SAVANNAH_LIONS],
        )
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
        .hand(P1, &[SHOCK])
        .mana(P1, ManaType::Red, 1)
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .unknown_library(P0, 5)
        .build();
    let at = |s: &GameState, p, c| {
        let target = Target::Object(bf(s, P0, &c));
        cast(s, p, &SHOCK, vec![target], Payment::from_pool())
    };
    let hit = at(&s, P1, GRIZZLY_BEARS);
    assert_eq!(on_stack(&hit), 2);
    let hit = resolve_top(&hit);
    assert_eq!(option(&hit, P0, 1).player(P0).hand.len(), 2);
    assert_eq!(option(&hit, P0, 0).player(P0).hand.len(), 1);
    assert_eq!(on_stack(&at(&s, P1, SAVANNAH_LIONS)), 1);
    let mine = act(&s, GameAction::pass(P1));
    assert_eq!(on_stack(&at(&mine, P0, GRIZZLY_BEARS)), 1);
}

/// Éowyn, Fearless Knight: exiles a creature with greater power; your
/// legendary creatures gain protection from each of its colors.
#[test]
fn eowyn_fearless_knight_exiles_and_protects() {
    let mut nazgul = test_creature("Nazgul", &["Wraith"], 4, 4);
    nazgul = nazgul.with_color_indicator(&[Color::Black, Color::Blue]);
    let s = pool_for(
        Scenario::new()
            .hand(P0, &[EOWYN_FEARLESS_KNIGHT])
            .battlefield(P0, &[ISAMARU_HOUND_OF_KONDA, GRIZZLY_BEARS])
            .permanent(P1, nazgul)
            .permanent(P1, test_creature("Even", &["Orc"], 3, 9))
            .hand(P1, &[MURDER, SHOCK, OPT])
            .mana(P1, ManaType::Black, 3)
            .mana(P1, ManaType::Red, 1),
        P0,
        "{2}{R}{W}",
    )
    .build();
    let isamaru = bf(&s, P0, &ISAMARU_HOUND_OF_KONDA);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let (nazgul, even) = (by_name(&s, P1, "Nazgul"), by_name(&s, P1, "Even"));
    let s = play(&s, P0, &EOWYN_FEARLESS_KNIGHT, vec![]);
    let s = if s.pending.is_some() {
        let equal = GameAction::ChooseTargets {
            player: P0,
            targets: vec![Target::Object(even)],
        };
        assert!(apply(&s, equal, &ApplyFlags::NONE).is_err());
        choose_targets(&s, P0, vec![Target::Object(nazgul)])
    } else {
        s
    };
    let s = resolve_top(&s);
    assert_eq!(s.exile.len(), 1);
    let eowyn = bf(&s, P0, &EOWYN_FEARLESS_KNIGHT);
    let s = act(&s, GameAction::pass(P0));
    let murder = |t| {
        try_cast(
            &s,
            P1,
            &MURDER,
            vec![Target::Object(t)],
            Payment::from_pool(),
        )
    };
    assert!(murder(isamaru).is_err());
    assert!(murder(eowyn).is_err());
    assert!(murder(bears).is_ok(), "not legendary");
    let shock = try_cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Object(isamaru)],
        Payment::from_pool(),
    );
    assert!(shock.is_ok(), "red wasn't one of its colors");
}

/// Faramir, Prince of Ithilien: at the opponent's next end step you draw if
/// they didn't attack you that turn; otherwise, three Soldiers.
#[test]
fn faramir_prince_of_ithilien_rewards_peace_or_war() {
    let s = Scenario::new()
        .battlefield(P0, &[FARAMIR_PRINCE_OF_ITHILIEN])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .build();
    let s = resolve_top(&to_end_step(&s));
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    assert_eq!(on_stack(&s), 0);
    let hand = s.player(P0).hand.len();

    let peace = to_end_step(&s);
    assert_eq!(on_stack(&peace), 1);
    let peace = resolve_top(&peace);
    assert_eq!(peace.player(P0).hand.len(), hand + 1);
    assert_eq!(count_named(&peace, P0, "Human Soldier Token"), 0);
    // Only that player's next end step.
    let later = advance_until(&peace, |s| s.turn.active_player == P0);
    assert_eq!(on_stack(&to_end_step(&later)), 1, "his own trigger alone");

    let war = attack(&s, P1, &[bf(&s, P1, &GRIZZLY_BEARS)], P0);
    let war = resolve_top(&to_end_step(&war));
    assert_eq!(war.player(P0).hand.len(), hand);
    assert_eq!(count_named(&war, P0, "Human Soldier Token"), 3);
}

/// Faramir, Prince of Ithilien: attacking your planeswalker isn't attacking
/// you.
#[test]
fn faramir_prince_of_ithilien_ignores_attacks_on_planeswalkers() {
    let s = Scenario::new()
        .battlefield(P0, &[FARAMIR_PRINCE_OF_ITHILIEN])
        .permanent(P0, test_jace())
        .battlefield(P1, &[GRIZZLY_BEARS])
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .build();
    let jace = by_name(&s, P0, &test_jace().name);
    let s = resolve_top(&to_end_step(&s));
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let hand = s.player(P0).hand.len();
    let declared = vec![AttackDeclaration {
        attacker: bf(&s, P1, &GRIZZLY_BEARS),
        target: AttackTarget::Planeswalker(jace),
    }];
    let s = act(&s, GameAction::declare_attackers(P1, declared).build());
    let s = resolve_top(&to_end_step(&s));
    assert_eq!(s.player(P0).hand.len(), hand + 1);
    assert_eq!(count_named(&s, P0, "Human Soldier Token"), 0);
}

/// Flame of Anor: one mode, or two with a Wizard as it's cast, whatever
/// becomes of the Wizard.
#[test]
fn flame_of_anor_chooses_two_with_a_wizard() {
    let build = |mine: &[OracleId]| {
        Scenario::new()
            .battlefield(P0, mine)
            .battlefield(P1, &[HILL_GIANT, SOL_RING])
            .permanent(P0, test_killer())
            .hand(P0, &[FLAME_OF_ANOR])
            .mana(P0, ManaType::Blue, 2)
            .mana(P0, ManaType::Red, 1)
            .unknown_library(P0, 5)
            .build()
    };
    let cast_both = |s: &GameState| {
        let card = s.find_in_hand(P0, &FLAME_OF_ANOR).unwrap();
        let targets = vec![Target::Player(P0), Target::Object(bf(s, P1, &HILL_GIANT))];
        apply(
            s,
            GameAction::cast(P0, card)
                .modes(vec![0, 2])
                .targets(targets)
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
    };
    let s = build(&[GRIZZLY_BEARS]);
    assert!(cast_both(&s).is_err());
    let card = s.find_in_hand(P0, &FLAME_OF_ANOR).unwrap();
    let ring = bf(&s, P1, &SOL_RING);
    let one = apply(
        &s,
        GameAction::cast(P0, card)
            .mode(Some(1))
            .targets(vec![Target::Object(ring)])
            .payment(Payment::from_pool())
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    assert!(
        resolve_top(&one)
            .find_on_battlefield(P1, &SOL_RING)
            .is_none()
    );

    let s = cast_both(&build(&[PRODIGAL_SORCERER])).unwrap();
    let s = kill(&s, bf(&s, P0, &PRODIGAL_SORCERER));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 2);
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
}

/// Friendly Rivalry: one or two of yours deal damage equal to their power;
/// the second must be another legendary creature.
#[test]
fn friendly_rivalry_adds_a_legend() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, ISAMARU_HOUND_OF_KONDA, SAVANNAH_LIONS])
        .permanent(P1, test_creature("Wall", &["Wall"], 0, 9))
        .hand(P0, &[FRIENDLY_RIVALRY])
        .permanent(P0, test_killer())
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .build();
    let [bears, isamaru, lions] =
        [GRIZZLY_BEARS, ISAMARU_HOUND_OF_KONDA, SAVANNAH_LIONS].map(|c| bf(&s, P0, &c));
    let wurm = by_name(&s, P1, "Wall");
    let with = |a, b: Target| {
        try_cast(
            &s,
            P0,
            &FRIENDLY_RIVALRY,
            vec![Target::Object(a), b, Target::Object(wurm)],
            Payment::from_pool(),
        )
    };
    let damage = |s: &GameState| s.object(wurm).unwrap().damage;
    assert!(with(bears, Target::Object(lions)).is_err(), "not legendary");
    assert!(with(isamaru, Target::Object(isamaru)).is_err(), "another");
    let one = resolve_top(&with(bears, Target::Unchosen).unwrap());
    assert_eq!(damage(&one), 2);
    let both = with(bears, Target::Object(isamaru)).unwrap();
    assert_eq!(damage(&resolve_top(&both)), 4);
    // One of the two is gone: the other still deals its damage.
    assert_eq!(damage(&resolve_top(&kill(&both, bears))), 2);
    assert_eq!(damage(&resolve_top(&kill(&both, isamaru))), 2);
    // Without the last target, nobody deals damage.
    let s = resolve_top(&kill(&both, wurm));
    assert!(s.stack.is_empty());
}

/// Frodo Baggins: the Ring tempts you when he or another legendary creature
/// of yours enters.
#[test]
fn frodo_baggins_tempts_for_each_legend() {
    let s = Scenario::new()
        .hand(P0, &[FRODO_BAGGINS, ISAMARU_HOUND_OF_KONDA, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 9)
        .mana(P0, ManaType::White, 9)
        .build();
    let s = resolve_stack(&play(&s, P0, &FRODO_BAGGINS, vec![]));
    assert_eq!(s.player(P0).ring_tempted, 1);
    let s = resolve_stack(&play(&s, P0, &GRIZZLY_BEARS, vec![]));
    assert_eq!(s.player(P0).ring_tempted, 1);
    let s = resolve_top(&play(&s, P0, &ISAMARU_HOUND_OF_KONDA, vec![]));
    let s = choose(&s, P0, vec![bf(&s, P0, &ISAMARU_HOUND_OF_KONDA)]);
    assert_eq!(s.player(P0).ring_tempted, 2);
}

/// Frodo Baggins must be blocked if able only as your Ring-bearer.
#[test]
fn frodo_baggins_must_be_blocked_as_ring_bearer() {
    let s = Scenario::new()
        .battlefield(P0, &[FRODO_BAGGINS])
        .permanent(P0, test_ring())
        // Power 1: the Ring's first ability lets it block.
        .permanent(P1, test_creature("Small", &["Rat"], 1, 1))
        .build();
    let frodo = bf(&s, P0, &FRODO_BAGGINS);
    let small = by_name(&s, P1, "Small");
    let attacked = |s: &GameState| {
        let s = advance_until(s, |s| {
            matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
        });
        to_declare_blockers(&attack(&s, P0, &[frodo], P1))
    };
    assert!(try_declare_blocks(&attacked(&s), P1, &[]).is_ok());
    let s = attacked(&tempt(&s, frodo));
    assert!(try_declare_blocks(&s, P1, &[]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(small, frodo)]).is_ok());
}

/// Galadriel of Lothlórien: scries 3 when you choose another creature as
/// your Ring-bearer, not herself.
#[test]
fn galadriel_of_lothlorien_scries_for_another_ring_bearer() {
    let s = Scenario::new()
        .battlefield(P0, &[GALADRIEL_OF_LOTHLORIEN, GRIZZLY_BEARS])
        .permanent(P0, test_ring())
        .library(P0, &[FOREST, ISLAND, PLAINS, SWAMP])
        .build();
    let galadriel = bf(&s, P0, &GALADRIEL_OF_LOTHLORIEN);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert_eq!(on_stack(&tempt(&s, galadriel)), 0);
    let s = resolve_top(&tempt(&s, bears));
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { looked, .. },
            ..
        }) => assert_eq!(looked.len(), 3),
        other => panic!("{other:?}"),
    }
}

/// Galadriel of Lothlórien: a land revealed after a scry enters tapped;
/// another card, or an unrevealed one, stays.
#[test]
fn galadriel_of_lothlorien_puts_the_top_land_onto_the_battlefield() {
    let build = |top: OracleId| {
        let s = Scenario::new()
            .battlefield(P0, &[GALADRIEL_OF_LOTHLORIEN])
            .permanent(P0, test_scryer(1))
            .library(P0, &[top, OPT])
            .build();
        resolve_top(&keep_all(&use_test(&s, "Test Scryer", vec![])))
    };
    let s = option(&build(FOREST), P0, 1);
    assert!(s.object(bf(&s, P0, &FOREST)).unwrap().tapped);
    let s = option(&build(FOREST), P0, 0);
    assert_eq!(s.player(P0).library.len(), 2);
    let s = option(&build(SHOCK), P0, 1);
    assert_eq!(s.player(P0).library.len(), 2);
}

/// Player 0 casts Shock at player 1 with Gandalf the Grey and chooses the
/// mode; the trigger is on the stack above it, or needs targets.
fn gandalf_mode(s: &GameState, mode: usize) -> Result<GameState, InvalidAction> {
    let s = cast(
        s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    apply(
        &s,
        GameAction::ChooseOption {
            player: P0,
            option: mode,
        },
        &ApplyFlags::NONE,
    )
}

/// Gandalf the Grey: each mode once while he's there.
#[test]
fn gandalf_the_grey_uses_each_mode_once() {
    let s = Scenario::new()
        .battlefield(P0, &[GANDALF_THE_GREY])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[SHOCK; 5])
        .mana(P0, ManaType::Red, 5)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    // 3 damage to each opponent.
    let s = resolve_stack(&gandalf_mode(&s, 1).unwrap());
    assert_eq!(s.player(P1).life, 15);
    assert!(gandalf_mode(&s, 1).is_err(), "it has been chosen");
    // Tap or untap: yes, then tap.
    let s = gandalf_mode(&s, 0).unwrap();
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(giant)]));
    let s = option(&option(&s, P0, 1), P0, 0);
    assert!(s.object(giant).unwrap().tapped);
    let s = resolve_stack(&s);
    assert_eq!(s.player(P1).life, 13);
    // Copy the Shock, keeping its target.
    let s = gandalf_mode(&s, 2).unwrap();
    let s = match &s.pending {
        Some(Decision::TriggerTargets { .. }) => {
            let shock = Target::Object(spell_at(&s, 0));
            choose_targets(&s, P0, vec![shock])
        }
        _ => s,
    };
    let mut s = resolve_top(&s);
    if let Some(Decision::EffectChoice { .. }) = &s.pending {
        s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    }
    let s = resolve_stack(&s);
    assert_eq!(s.player(P1).life, 9);
    // On top of his owner's library.
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = match &s.pending {
        Some(Decision::TriggerMode { .. }) => option(&s, P0, 3),
        _ => s,
    };
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &GANDALF_THE_GREY).is_none());
    assert_eq!(
        find_in_library(&s, P0, &GANDALF_THE_GREY),
        s.player(P0).library.first().copied()
    );
}

/// Gandalf the Grey: gone by the time his last mode resolves, his card stays
/// where it went (rule 400.7).
#[test]
fn gandalf_the_grey_stays_dead() {
    let s = Scenario::new()
        .battlefield(P0, &[GANDALF_THE_GREY])
        .permanent(P0, test_killer())
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = gandalf_mode(&s, 3).unwrap();
    let s = resolve_stack(&kill(&s, bf(&s, P0, &GANDALF_THE_GREY)));
    assert!(s.find_in_graveyard(P0, &GANDALF_THE_GREY).is_some());
}

/// Gandalf's Sanction: X is your instant and sorcery cards, not itself; what
/// isn't lethal to the creature goes to its controller.
#[test]
fn gandalfs_sanction_spills_over() {
    let s = Scenario::new()
        .graveyard(P0, &[SHOCK, DIVINATION, OPT, MURDER, GRIZZLY_BEARS])
        .graveyard(P1, &[SHOCK])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .permanent(P1, test_creature("Wall", &["Wall"], 0, 9))
        .hand(P0, &[GANDALFS_SANCTION])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let at = |id| play(&s, P0, &GANDALFS_SANCTION, vec![Target::Object(id)]);
    let bears = at(bf(&s, P1, &GRIZZLY_BEARS));
    assert_eq!(bears.player(P1).life, 18);
    assert!(bears.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    let wall = by_name(&s, P1, "Wall");
    let after = at(wall);
    assert_eq!(after.player(P1).life, 20);
    assert_eq!(after.object(wall).unwrap().damage, 4);
}

/// Gimli, Mournful Avenger: indestructible once two of your creatures have
/// died; the third death this turn makes him fight.
#[test]
fn gimli_mournful_avenger_avenges_the_third_death() {
    let s = Scenario::new()
        .battlefield(P0, &[GIMLI_MOURNFUL_AVENGER, GRIZZLY_BEARS, SAVANNAH_LIONS])
        .battlefield(P0, &[GOBLIN_PIKER, LLANOWAR_ELVES])
        .battlefield(P1, &[HILL_GIANT, STORM_CROW])
        .permanent(P0, test_killer())
        .build();
    let gimli = bf(&s, P0, &GIMLI_MOURNFUL_AVENGER);
    let giant = bf(&s, P1, &HILL_GIANT);
    let die = |s: &GameState, c| resolve_stack(&kill(s, bf(s, P0, &c)));
    let s = resolve_stack(&kill(&s, bf(&s, P1, &STORM_CROW)));
    let s = die(&s, GRIZZLY_BEARS);
    assert_eq!(pt(&s, gimli), (4, 3));
    assert!(!s.has_keyword(gimli, Keyword::Indestructible));
    let s = die(&s, SAVANNAH_LIONS);
    assert!(s.has_keyword(gimli, Keyword::Indestructible));
    assert!(s.pending.is_none());
    let s = die(&s, GOBLIN_PIKER);
    assert_eq!(pt(&s, gimli), (6, 5));
    let own = GameAction::ChooseTargets {
        player: P0,
        targets: vec![Target::Object(gimli)],
    };
    assert!(apply(&s, own, &ApplyFlags::NONE).is_err());
    // Up to one.
    let nobody = resolve_stack(&choose_targets(&s, P0, vec![]));
    assert_eq!(nobody.object(gimli).unwrap().damage, 0);
    let s = resolve_stack(&choose_targets(&s, P0, vec![Target::Object(giant)]));
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert_eq!(s.object(gimli).unwrap().damage, 3);
    // Not the fourth.
    let s = die(&s, LLANOWAR_ELVES);
    assert!(s.pending.is_none() && s.stack.is_empty());
}

/// Gwaihir the Windlord costs {2} less once you've drawn two cards; other
/// Birds of yours have vigilance.
#[test]
fn gwaihir_the_windlord_is_cheaper_after_two_draws() {
    let s = Scenario::new()
        .hand(P0, &[GWAIHIR_THE_WINDLORD, DIVINATION])
        .battlefield(P0, &[STORM_CROW, GRIZZLY_BEARS])
        .battlefield(P1, &[STORM_CROW])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 6)
        .unknown_library(P0, 5)
        .build();
    let six = play(&s, P0, &GWAIHIR_THE_WINDLORD, vec![]);
    assert_eq!(six.player(P0).mana_pool.total(), 1);
    assert!(six.has_keyword(bf(&six, P0, &STORM_CROW), Keyword::Vigilance));
    assert!(!six.has_keyword(bf(&six, P0, &GRIZZLY_BEARS), Keyword::Vigilance));
    assert!(!six.has_keyword(bf(&six, P1, &STORM_CROW), Keyword::Vigilance));
    let s = play(&s, P0, &DIVINATION, vec![]);
    let s = play(&s, P0, &GWAIHIR_THE_WINDLORD, vec![]);
    assert_eq!(s.player(P0).mana_pool.total(), 0);
}

/// King of the Oathbreakers: a Spirit of yours a spell targets phases out,
/// and each that phases in makes a tapped Spirit.
#[test]
fn king_of_the_oathbreakers_phases_spirits_out_and_in() {
    let s = Scenario::new()
        .active_player(P1)
        .turn(2)
        .battlefield(P0, &[KING_OF_THE_OATHBREAKERS, GRIZZLY_BEARS])
        .permanent(P0, test_creature("Ghost", &["Spirit"], 1, 1))
        .battlefield(P1, &[PRODIGAL_SORCERER])
        .hand(P1, &[SHOCK, SHOCK, SHOCK])
        .mana(P1, ManaType::Red, 3)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let king = bf(&s, P0, &KING_OF_THE_OATHBREAKERS);
    let ghost = by_name(&s, P0, "Ghost");
    let shock =
        |s: &GameState, t| cast(s, P1, &SHOCK, vec![Target::Object(t)], Payment::from_pool());
    assert_eq!(on_stack(&shock(&s, bf(&s, P0, &GRIZZLY_BEARS))), 1);
    // An ability doesn't do it.
    let tim = activate(
        &s,
        P1,
        bf(&s, P1, &PRODIGAL_SORCERER),
        0,
        vec![Target::Object(king)],
        Payment::default(),
    )
    .unwrap();
    assert_eq!(on_stack(&tim), 1);
    let s = resolve_top(&shock(&s, ghost));
    assert!(s.object(ghost).unwrap().phased_out.is_some());
    assert!(s.object(king).unwrap().phased_out.is_none());
    let s = resolve_top(&s);
    let s = resolve_stack(&shock(&s, king));
    assert!(s.object(king).unwrap().phased_out.is_some());
    // Both phase in together: one trigger for each.
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Upkeep
    });
    assert_eq!(on_stack(&s), 2);
    let s = resolve_stack(&s);
    assert_eq!(count_named(&s, P0, "Spirit Token"), 2);
    assert!(s.object(by_name(&s, P0, "Spirit Token")).unwrap().tapped);
}

/// King of the Oathbreakers: a spell with several targets phases out each
/// Spirit among them.
#[test]
fn king_of_the_oathbreakers_sees_each_spirit_targeted() {
    let two = CardDefinition::instant(OracleId::new("test-two"), "Two", "{0}").spell(
        vec![
            TargetSpec::creature(),
            TargetSpec::creature(),
            TargetSpec::creature(),
        ],
        Effect::gain_life(1),
    );
    let s = Scenario::new()
        .battlefield(P0, &[KING_OF_THE_OATHBREAKERS, GRIZZLY_BEARS])
        .permanent(P0, test_creature("Ghost", &["Spirit"], 1, 1))
        .card_in_hand(P0, two)
        .build();
    let king = bf(&s, P0, &KING_OF_THE_OATHBREAKERS);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let ghost = by_name(&s, P0, "Ghost");
    let targets = [king, bears, ghost].map(Target::Object).to_vec();
    let s = cast_from(&s, P0, s.player(P0).hand[0], targets, Payment::default()).unwrap();
    assert_eq!(on_stack(&s), 3);
    let s = resolve_top(&resolve_top(&s));
    for (id, out) in [(king, true), (ghost, true), (bears, false)] {
        assert_eq!(s.object(id).unwrap().phased_out.is_some(), out);
    }
}

/// Legolas, Counter of Kills: untaps himself once each turn as you scry; a
/// declined untap can be offered again.
#[test]
fn legolas_counter_of_kills_untaps_once_each_turn() {
    let build = |tapped: bool| {
        let s = Scenario::new()
            .permanent(P0, test_scryer(1))
            .library(P0, &[FOREST, FOREST]);
        if tapped {
            s.battlefield_tapped(P0, &[LEGOLAS_COUNTER_OF_KILLS])
                .build()
        } else {
            s.battlefield(P0, &[LEGOLAS_COUNTER_OF_KILLS]).build()
        }
    };
    let scry = |s: &GameState| keep_all(&use_test(s, "Test Scryer", vec![]));
    assert_eq!(on_stack(&scry(&build(false))), 0, "he isn't tapped");
    let s = build(true);
    let legolas = bf(&s, P0, &LEGOLAS_COUNTER_OF_KILLS);
    let no = option(&resolve_top(&scry(&s)), P0, 0);
    assert!(no.object(legolas).unwrap().tapped);
    let yes = option(&resolve_top(&scry(&no)), P0, 1);
    assert!(!yes.object(legolas).unwrap().tapped);
    let mut again = yes.clone();
    again.object_mut(legolas).unwrap().tapped = true;
    assert_eq!(on_stack(&scry(&again)), 0);
}

/// Legolas, Counter of Kills counts opponents' creatures that die.
#[test]
fn legolas_counter_of_kills_counts() {
    let s = Scenario::new()
        .battlefield(P0, &[LEGOLAS_COUNTER_OF_KILLS, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .permanent(P0, test_killer())
        .build();
    let legolas = bf(&s, P0, &LEGOLAS_COUNTER_OF_KILLS);
    let s = resolve_stack(&kill(&s, bf(&s, P0, &GRIZZLY_BEARS)));
    assert_eq!(plus_counters(&s, legolas), 0);
    let s = resolve_stack(&kill(&s, bf(&s, P1, &HILL_GIANT)));
    assert_eq!(plus_counters(&s, legolas), 1);
}

/// Lotho, Corrupt Shirriff: any player's second spell each turn, those cast
/// before him included.
#[test]
fn lotho_corrupt_shirriff_profits_from_second_spells() {
    let s = Scenario::new()
        .hand(P0, &[LOTHO_CORRUPT_SHIRRIFF, SHOCK, SHOCK, SHOCK])
        .hand(P1, &[SHOCK, SHOCK])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 3)
        .mana(P1, ManaType::Red, 2)
        .build();
    let shock =
        |s: &GameState, p| cast(s, p, &SHOCK, vec![Target::Player(P1)], Payment::from_pool());
    // Lotho himself was the first spell.
    let s = shock(&play(&s, P0, &LOTHO_CORRUPT_SHIRRIFF, vec![]), P0);
    assert_eq!(on_stack(&s), 2);
    let s = resolve_stack(&s);
    assert_eq!(
        (s.player(P0).life, count_named(&s, P0, "Treasure Token")),
        (19, 1)
    );
    let s = shock(&s, P0);
    assert_eq!(on_stack(&s), 1, "the third");
    let s = shock(&act(&s, GameAction::pass(P0)), P1);
    assert_eq!(on_stack(&s), 2, "the opponent's first");
    let s = resolve_stack(&shock(&act(&s, GameAction::pass(P1)), P0));
    assert_eq!(count_named(&s, P0, "Treasure Token"), 1);
}

/// Lotho, Corrupt Shirriff: an opponent's second spell counts, too.
#[test]
fn lotho_corrupt_shirriff_sees_opponents_spells() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[LOTHO_CORRUPT_SHIRRIFF])
        .hand(P1, &[SHOCK, SHOCK])
        .mana(P1, ManaType::Red, 2)
        .build();
    let shock = |s: &GameState| play(s, P1, &SHOCK, vec![Target::Player(P1)]);
    let s = shock(&s);
    assert_eq!(count_named(&s, P0, "Treasure Token"), 0);
    let s = resolve_stack(&shock(&s));
    assert_eq!(
        (s.player(P0).life, count_named(&s, P0, "Treasure Token")),
        (19, 1)
    );
}

/// Mauhúr, Uruk-hai Captain: one more +1/+1 counter on your Armies, Goblins
/// and Orcs (amassing included), not on others.
#[test]
fn mauhur_uruk_hai_captain_adds_a_counter() {
    let counters = CardDefinition::artifact(OracleId::new("test-drill"), "Drill", "{0}")
        .with_ability(
            Ability::activated(
                vec![],
                vec![TargetSpec::creature()],
                Effect::PutCounters {
                    on: Objects::Target(0),
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::Fixed(2),
                },
            )
            .with_text("{0}: Two +1/+1 counters."),
        )
        .with_ability(
            Ability::activated(vec![], vec![], Effect::amass_you("Orc", 2))
                .with_text("{0}: Amass Orcs 2."),
        );
    let s = Scenario::new()
        .battlefield(P0, &[MAUHUR_URUK_HAI_CAPTAIN, GOBLIN_PIKER, GRIZZLY_BEARS])
        .battlefield(P1, &[GOBLIN_PIKER])
        .permanent(P0, counters)
        .build();
    for (id, n) in [
        (bf(&s, P0, &MAUHUR_URUK_HAI_CAPTAIN), 3),
        (bf(&s, P0, &GOBLIN_PIKER), 3),
        (bf(&s, P0, &GRIZZLY_BEARS), 2),
        (bf(&s, P1, &GOBLIN_PIKER), 2),
    ] {
        let s = use_test(&s, "Drill", vec![Target::Object(id)]);
        assert_eq!(plus_counters(&s, id), n);
    }
    let drill = by_name(&s, P0, "Drill");
    let s = resolve_top(&activate(&s, P0, drill, 1, vec![], Payment::default()).unwrap());
    assert_eq!(plus_counters(&s, by_name(&s, P0, "Orc Army Token")), 3);
}

/// Merry, Esquire of Rohan has first strike while equipped and draws when
/// attacking with another legendary creature.
#[test]
fn merry_esquire_of_rohan_rides_with_legends() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[MERRY_ESQUIRE_OF_ROHAN, ISAMARU_HOUND_OF_KONDA])
        .battlefield(P0, &[GRIZZLY_BEARS, BONESPLITTER])
        .unknown_library(P0, 3)
        .build();
    let [merry, isamaru, bears] = [
        MERRY_ESQUIRE_OF_ROHAN,
        ISAMARU_HOUND_OF_KONDA,
        GRIZZLY_BEARS,
    ]
    .map(|c| bf(&s, P0, &c));
    assert!(!s.has_keyword(merry, Keyword::FirstStrike));
    let with = |a: &[ObjectId]| on_stack(&attack(&s, P0, a, P1));
    assert_eq!(with(&[merry]), 0);
    assert_eq!(with(&[merry, bears]), 0);
    assert_eq!(with(&[isamaru, bears]), 0);
    let both = attack(&s, P0, &[merry, isamaru, bears], P1);
    assert_eq!(on_stack(&both), 1);
    assert_eq!(resolve_top(&both).player(P0).hand.len(), 1);

    let s = Scenario::new()
        .battlefield(P0, &[MERRY_ESQUIRE_OF_ROHAN])
        .attached(P0, &BONESPLITTER, P0, &MERRY_ESQUIRE_OF_ROHAN)
        .build();
    let merry = bf(&s, P0, &MERRY_ESQUIRE_OF_ROHAN);
    assert!(s.has_keyword(merry, Keyword::FirstStrike));
}

/// The Mouth of Sauron: the target player mills three, then you amass Orcs
/// for the instants and sorceries in their graveyard.
#[test]
fn the_mouth_of_sauron_mills_then_amasses() {
    let s = pool_for(
        Scenario::new()
            .hand(P0, &[THE_MOUTH_OF_SAURON])
            .graveyard(P0, &[SHOCK, SHOCK, SHOCK])
            .graveyard(P1, &[OPT])
            .library(P1, &[SHOCK, DIVINATION, GRIZZLY_BEARS, SHOCK]),
        P0,
        "{3}{U}{B}",
    )
    .build();
    let s = play(&s, P0, &THE_MOUTH_OF_SAURON, vec![]);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!(s.player(P1).library.len(), 1);
    let army = by_name(&s, P0, "Orc Army Token");
    assert_eq!(plus_counters(&s, army), 3);
}

/// Old Man Willow is as big as your lands are many.
#[test]
fn old_man_willow_counts_your_lands() {
    let s = Scenario::new()
        .battlefield(P0, &[OLD_MAN_WILLOW, FOREST, SWAMP, ISLAND])
        .battlefield(P1, &[FOREST])
        .build();
    assert_eq!(pt(&s, bf(&s, P0, &OLD_MAN_WILLOW)), (3, 3));
}

/// Old Man Willow: another creature or any token may be sacrificed as it
/// attacks, and only then is a creature chosen.
#[test]
fn old_man_willow_feeds_on_creatures_and_tokens() {
    let mut food = CardDefinition::artifact(OracleId::new("test-food"), "Snack", "{0}");
    food.is_token = true;
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[OLD_MAN_WILLOW, FOREST, SWAMP, GRIZZLY_BEARS])
        .permanent(P0, food)
        .battlefield(P1, &[HILL_GIANT, STORM_CROW])
        .build();
    let willow = bf(&s, P0, &OLD_MAN_WILLOW);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = resolve_top(&attack(&s, P0, &[willow], P1));
    let refuse = |id| {
        let pick = GameAction::ChooseObjects {
            player: P0,
            objects: vec![id],
        };
        assert!(apply(&s, pick, &ApplyFlags::NONE).is_err());
    };
    refuse(willow);
    refuse(bf(&s, P0, &FOREST));
    let no = choose(&s, P0, vec![]);
    assert!(no.pending.is_none() && no.stack.is_empty());
    for paid in [bf(&s, P0, &GRIZZLY_BEARS), by_name(&s, P0, "Snack")] {
        let s = choose(&s, P0, vec![paid]);
        assert!(!s.battlefield.contains(&paid));
        let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(giant)]));
        assert_eq!(pt(&s, giant), (1, 1));
    }
}

/// Pippin, Guard of the Citadel: protection from the chosen card type until
/// end of turn, chosen as it resolves.
#[test]
fn pippin_guard_of_the_citadel_protects_from_a_type() {
    let s = Scenario::new()
        .battlefield(P0, &[PIPPIN_GUARD_OF_THE_CITADEL, GRIZZLY_BEARS])
        .hand(P0, &[SHOCK, DIVINATION])
        .mana(P0, ManaType::Red, 1)
        .battlefield(P1, &[HILL_GIANT])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let pippin = bf(&s, P0, &PIPPIN_GUARD_OF_THE_CITADEL);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let on = |t| {
        use_ability(
            &s,
            P0,
            &PIPPIN_GUARD_OF_THE_CITADEL,
            "Another target",
            vec![Target::Object(t)],
        )
    };
    assert!(on(pippin).is_err());
    assert!(on(bf(&s, P1, &HILL_GIANT)).is_err());
    let asked = resolve_top(&on(bears).unwrap());
    assert!(matches!(
        asked.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::CardType,
            ..
        })
    ));
    let types = CardType::ALL;
    let pick = |t| option(&asked, P0, types.iter().position(|x| *x == t).unwrap());
    let shock = |s: &GameState| {
        try_cast(
            s,
            P0,
            &SHOCK,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
    };
    let safe = pick(CardType::Instant);
    assert!(shock(&safe).is_err());
    assert!(shock(&pick(CardType::Sorcery)).is_ok());
    let later = advance_until(&safe, |s| s.turn.active_player == P1);
    assert_eq!(later.abilities_of(bears).len(), s.abilities_of(bears).len());
}

/// Pippin, Guard of the Citadel: each protection keeps the type chosen for
/// it, chosen even if he has died.
#[test]
fn pippin_guard_of_the_citadel_keeps_each_choice() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[PIPPIN_GUARD_OF_THE_CITADEL, GRIZZLY_BEARS, GOBLIN_PIKER],
        )
        .permanent(P0, test_killer())
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let pippin = bf(&s, P0, &PIPPIN_GUARD_OF_THE_CITADEL);
    let [bears, piker] = [GRIZZLY_BEARS, GOBLIN_PIKER].map(|c| bf(&s, P0, &c));
    let on = |s: &GameState, t| {
        use_ability(
            s,
            P0,
            &PIPPIN_GUARD_OF_THE_CITADEL,
            "Another target",
            vec![Target::Object(t)],
        )
        .unwrap()
    };
    let pick = |s: &GameState, t| {
        let i = CardType::ALL.iter().position(|x| *x == t).unwrap();
        option(s, P0, i)
    };
    let shock =
        |s: &GameState, t| try_cast(s, P0, &SHOCK, vec![Target::Object(t)], Payment::from_pool());
    let mut both = pick(&resolve_top(&on(&s, bears)), CardType::Instant);
    both.object_mut(pippin).unwrap().tapped = false;
    let both = pick(&resolve_top(&on(&both, piker)), CardType::Land);
    assert!(shock(&both, bears).is_err());
    assert!(shock(&both, piker).is_ok());
    // He dies in response.
    let died = resolve_top(&kill(&on(&s, bears), pippin));
    assert!(shock(&pick(&died, CardType::Instant), bears).is_err());
}

/// Prince Imrahil the Fair: a Soldier for the second card drawn each turn.
#[test]
fn prince_imrahil_the_fair_likes_a_second_card() {
    let s = Scenario::new()
        .battlefield(P0, &[PRINCE_IMRAHIL_THE_FAIR])
        .hand(P0, &[ANCESTRAL_RECALL, ANCESTRAL_RECALL])
        .mana(P0, ManaType::Blue, 2)
        .unknown_library(P0, 9)
        .build();
    let recall =
        |s: &GameState| resolve_stack(&play(s, P0, &ANCESTRAL_RECALL, vec![Target::Player(P0)]));
    let s = recall(&s);
    assert_eq!(count_named(&s, P0, "Human Soldier Token"), 1);
    assert_eq!(count_named(&recall(&s), P0, "Human Soldier Token"), 1);
}

/// Ringsight: the Ring-bearer just chosen is legendary, so a card of one of
/// its colors can be found; never a colorless one.
#[test]
fn ringsight_finds_a_card_of_a_legends_color() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, GOBLIN_PIKER])
        .hand(P0, &[RINGSIGHT])
        .library(P0, &[SHOCK, GIANT_GROWTH, SOL_RING, FOREST])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Black, 1)
        .build();
    let s = play(&s, P0, &RINGSIGHT, vec![]);
    let s = choose(&s, P0, vec![bf(&s, P0, &GRIZZLY_BEARS)]);
    let refuse = |c: OracleId| {
        let pick = GameAction::ChooseObjects {
            player: P0,
            objects: vec![find_in_library(&s, P0, &c).unwrap()],
        };
        assert!(apply(&s, pick, &ApplyFlags::NONE).is_err());
    };
    refuse(SHOCK);
    refuse(SOL_RING);
    refuse(FOREST);
    let s = choose(
        &s,
        P0,
        vec![find_in_library(&s, P0, &GIANT_GROWTH).unwrap()],
    );
    assert!(s.find_in_hand(P0, &GIANT_GROWTH).is_some());
}

/// Rise of the Witch-king: each player sacrifices; if you did, you may
/// return another permanent card.
#[test]
fn rise_of_the_witch_king_returns_another_card() {
    let build = |mine: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, mine)
            .battlefield(P1, &[HILL_GIANT])
            .graveyard(P0, &[FOREST, SHOCK])
            .hand(P0, &[RISE_OF_THE_WITCH_KING])
            .mana(P0, ManaType::Black, 3)
            .mana(P0, ManaType::Green, 1)
            .build();
        play(&s, P0, &RISE_OF_THE_WITCH_KING, vec![])
    };
    let s = build(&[GRIZZLY_BEARS]);
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    for card in [GRIZZLY_BEARS, SHOCK] {
        let pick = GameAction::ChooseObjects {
            player: P0,
            objects: vec![s.find_in_graveyard(P0, &card).unwrap()],
        };
        assert!(apply(&s, pick, &ApplyFlags::NONE).is_err());
    }
    let back = choose(&s, P0, vec![s.find_in_graveyard(P0, &FOREST).unwrap()]);
    assert!(back.find_on_battlefield(P0, &FOREST).is_some());
    let none = choose(&s, P0, vec![]);
    assert!(none.find_on_battlefield(P0, &FOREST).is_none());
    // Nothing sacrificed, nothing back.
    let s = build(&[]);
    assert!(s.pending.is_none());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
}

/// Samwise Gamgee: a Food for each other nontoken creature of yours; three
/// Foods return a historic card.
#[test]
fn samwise_gamgee_cooks_and_remembers() {
    let s = Scenario::new()
        .battlefield(P0, &[SAMWISE_GAMGEE])
        .hand(
            P0,
            &[
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
                SHADOW_SUMMONING,
            ],
        )
        .graveyard(P0, &[SOL_RING, SHOCK])
        .mana(P0, ManaType::Green, 6)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Black, 1)
        .build();
    let mut s = resolve_stack(&play(&s, P0, &SHADOW_SUMMONING, vec![]));
    assert_eq!(count_named(&s, P0, "Food Token"), 0, "tokens don't count");
    for n in 1..=3 {
        s = resolve_stack(&play(&s, P0, &GRIZZLY_BEARS, vec![]));
        assert_eq!(count_named(&s, P0, "Food Token"), n);
    }
    let sam = bf(&s, P0, &SAMWISE_GAMGEE);
    let i = ability_index(&s, sam, "Sacrifice three Foods");
    let foods: Vec<ObjectId> = s
        .permanents_controlled_by(P0)
        .into_iter()
        .filter(|id| s.object(*id).unwrap().card.name == "Food Token")
        .collect();
    let paying = |foods: &[ObjectId]| Payment {
        additional: foods
            .iter()
            .map(|f| AdditionalCost::Sacrifice(*f))
            .collect(),
        ..Payment::default()
    };
    let of = |c: &OracleId| vec![Target::Object(s.find_in_graveyard(P0, c).unwrap())];
    assert!(activate(&s, P0, sam, i, of(&SHOCK), paying(&foods)).is_err());
    assert!(activate(&s, P0, sam, i, of(&SOL_RING), paying(&foods[..2])).is_err());
    let s = resolve_top(&activate(&s, P0, sam, i, of(&SOL_RING), paying(&foods)).unwrap());
    assert_eq!(count_named(&s, P0, "Food Token"), 0);
    assert!(s.find_in_hand(P0, &SOL_RING).is_some());
}

/// Saruman of Many Colors with two spells in player 0's hand; the opponent's
/// library's top two cards are `library`, their graveyard `graveyard`.
fn saruman(library: &[OracleId], graveyard: &[OracleId], second: OracleId) -> GameState {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[SARUMAN_OF_MANY_COLORS])
            .hand(P0, &[OPT, second.clone()])
            .library(P0, &[FOREST; 5])
            .library(P1, library)
            .graveyard(P1, graveyard),
        P0,
    )
    .build();
    let s = resolve_stack(&keep_all(&play(&s, P0, &OPT, vec![])));
    let targets = if second == SHOCK {
        vec![Target::Player(P1)]
    } else {
        vec![]
    };
    // The trigger resolves above the second spell.
    resolve_top(&cast(&s, P0, &second, targets, Payment::from_pool()))
}

/// Saruman of Many Colors: your second spell mills two, and then a card no
/// more expensive than it can be exiled, copied and cast free.
#[test]
fn saruman_of_many_colors_casts_what_was_milled() {
    let s = saruman(
        &[LIGHTNING_BOLT, GRIZZLY_BEARS, FOREST],
        &[DIVINATION],
        SHOCK,
    );
    assert_eq!(s.player(P1).library.len(), 1);
    let card = |c| s.find_in_graveyard(P1, &c).unwrap();
    for c in [DIVINATION, GRIZZLY_BEARS] {
        let pick = GameAction::ChooseTargets {
            player: P0,
            targets: vec![Target::Object(card(c))],
        };
        assert!(apply(&s, pick, &ApplyFlags::NONE).is_err());
    }
    let bolt = Target::Object(card(LIGHTNING_BOLT));
    let mut s = resolve_top(&choose_targets(&s, P0, vec![bolt]));
    if !matches!(
        &s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::CastCopy { .. },
            ..
        })
    ) {
        s = option(&s, P0, 1);
    }
    let copy = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::CastCopy { copy, .. },
            ..
        }) => *copy,
        other => panic!("{other:?}"),
    };
    let s = resolve_stack(&cast_from(&s, P0, copy, vec![Target::Player(P1)], free()).unwrap());
    assert_eq!(s.player(P1).life, 15, "the Bolt and the Shock");
    assert_eq!(exiled_owned_by(&s, P1).len(), 1);
}

/// Saruman of Many Colors: nothing milled, no second ability.
#[test]
fn saruman_of_many_colors_needs_a_milled_card() {
    let s = saruman(&[], &[LIGHTNING_BOLT], SHOCK);
    assert!(s.pending.is_none());
    assert_eq!(on_stack(&s), 1);
}

/// Saruman of Many Colors: an enchantment's copy becomes a token.
#[test]
fn saruman_of_many_colors_copies_an_enchantment() {
    let s = saruman(&[FOREST; 3], &[GLORIOUS_ANTHEM], DIVINATION);
    let anthem = s.find_in_graveyard(P1, &GLORIOUS_ANTHEM).unwrap();
    let s = match &s.pending {
        Some(Decision::TriggerTargets { .. }) => {
            choose_targets(&s, P0, vec![Target::Object(anthem)])
        }
        _ => s,
    };
    let mut s = resolve_top(&s);
    if !matches!(
        &s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::CastCopy { .. },
            ..
        })
    ) {
        s = option(&s, P0, 1);
    }
    let copy = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::CastCopy { copy, .. },
            ..
        }) => *copy,
        other => panic!("{other:?}"),
    };
    let s = resolve_top(&cast_from(&s, P0, copy, vec![], free()).unwrap());
    assert_eq!(count_named(&s, P0, "Glorious Anthem"), 1);
}

/// Saruman of Many Colors: ward takes an enchantment, instant or sorcery
/// card.
#[test]
fn saruman_of_many_colors_wards_with_a_discard() {
    let target_it = |hand: &[OracleId]| {
        let s = Scenario::new()
            .active_player(P1)
            .battlefield(P0, &[SARUMAN_OF_MANY_COLORS])
            .hand(P1, hand)
            .mana(P1, ManaType::Red, 1)
            .build();
        let saruman = bf(&s, P0, &SARUMAN_OF_MANY_COLORS);
        play(&s, P1, &SHOCK, vec![Target::Object(saruman)])
    };
    let damage = |s: &GameState| s.object(bf(s, P0, &SARUMAN_OF_MANY_COLORS)).unwrap().damage;
    let s = resolve_stack(&target_it(&[SHOCK, GRIZZLY_BEARS]));
    assert!(s.pending.is_none(), "it can't be paid");
    assert_eq!(damage(&s), 0);
    let s = target_it(&[SHOCK, GRIZZLY_BEARS, OPT]);
    let opt = s.find_in_hand(P1, &OPT).unwrap();
    let paid = resolve_stack(&choose(&s, P1, vec![opt]));
    assert_eq!(damage(&paid), 2);
    assert_eq!(damage(&resolve_stack(&choose(&s, P1, vec![]))), 0);
}

/// Sauron, the Dark Lord: amasses for each opponent's spell; an Army's
/// combat damage tempts you, and you may trade your hand for four cards.
#[test]
fn sauron_the_dark_lord_gathers_his_armies() {
    let s = Scenario::new()
        .battlefield(P0, &[SAURON_THE_DARK_LORD])
        .hand(P0, &[FOREST, SHOCK])
        .mana(P0, ManaType::Red, 1)
        .hand(P1, &[SHOCK])
        .mana(P1, ManaType::Red, 1)
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .build();
    let mine = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(on_stack(&mine), 1);
    let s = act(&s, GameAction::pass(P0));
    let theirs = vec![Target::Player(P0)];
    let s = resolve_stack(&cast(&s, P1, &SHOCK, theirs, Payment::from_pool()));
    let army = by_name(&s, P0, "Orc Army Token");
    assert_eq!(pt(&s, army), (1, 1));

    // Next turn the Army connects.
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0
            && s.turn.number > 1
            && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[army], P1);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && on_stack(s) == 1
    });
    let s = choose(&resolve_top(&s), P0, vec![army]);
    assert_eq!(s.player(P0).ring_tempted, 1);
    let s = resolve_top(&s);
    let keep = option(&s, P0, 0);
    assert_eq!(keep.player(P0).hand.len(), 3);
    let trade = option(&s, P0, 1);
    assert_eq!(trade.player(P0).hand.len(), 4);
    assert_eq!(trade.player(P0).graveyard.len(), 3);
}

/// Sauron, the Dark Lord: ward takes a legendary artifact or creature.
#[test]
fn sauron_the_dark_lord_wards_with_a_legend() {
    let target_it = |theirs: &[OracleId]| {
        let s = Scenario::new()
            .active_player(P1)
            .battlefield(P0, &[SAURON_THE_DARK_LORD])
            .battlefield(P1, theirs)
            .hand(P1, &[MURDER])
            .mana(P1, ManaType::Black, 3)
            .build();
        let sauron = bf(&s, P0, &SAURON_THE_DARK_LORD);
        resolve_stack(&cast(
            &s,
            P1,
            &MURDER,
            vec![Target::Object(sauron)],
            Payment::from_pool(),
        ))
    };
    let s = target_it(&[GRIZZLY_BEARS, SOL_RING]);
    assert!(s.pending.is_none());
    assert!(s.find_on_battlefield(P0, &SAURON_THE_DARK_LORD).is_some());
    let s = target_it(&[GRIZZLY_BEARS, ISAMARU_HOUND_OF_KONDA]);
    let s = resolve_stack(&choose(&s, P1, vec![bf(&s, P1, &ISAMARU_HOUND_OF_KONDA)]));
    assert!(s.find_on_battlefield(P0, &SAURON_THE_DARK_LORD).is_none());
}

/// Sauron's Ransom: the opponent makes the piles, you choose one, and the
/// Ring tempts you.
#[test]
fn saurons_ransom_offers_two_piles() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[SAURONS_RANSOM])
        .library(P0, &[FOREST, ISLAND, SHOCK, OPT, SWAMP])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Black, 1)
        .build();
    let s = play(&s, P0, &SAURONS_RANSOM, vec![]);
    let looked = match &s.pending {
        Some(Decision::EffectChoice {
            player,
            choice: EffectChoice::SeparatePiles { cards, .. },
            ..
        }) => {
            assert_eq!(*player, P1);
            cards.clone()
        }
        other => panic!("{other:?}"),
    };
    assert_eq!(looked.len(), 4);
    let piles = choose(&s, P1, looked[..1].to_vec());
    for (pile, hand) in [(0, 1), (1, 3)] {
        let s = option(&piles, P0, pile);
        assert_eq!(s.player(P0).hand.len(), hand);
        // The spell itself is there once it has resolved.
        assert_eq!(s.player(P0).graveyard.len(), 4 - hand + 1);
        assert_eq!(bearer(&s), Some(bf(&s, P0, &GRIZZLY_BEARS)));
    }
    // A pile may be empty.
    let s = option(&choose(&s, P1, vec![]), P0, 1);
    assert_eq!(s.player(P0).hand.len(), 4);
}

/// Shadow Summoning: two tapped 1/1 fliers.
#[test]
fn shadow_summoning_makes_two_tapped_spirits() {
    let s = Scenario::new()
        .hand(P0, &[SHADOW_SUMMONING])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Black, 1)
        .build();
    let s = play(&s, P0, &SHADOW_SUMMONING, vec![]);
    assert_eq!(count_named(&s, P0, "Spirit Token"), 2);
    for id in s.permanents_controlled_by(P0) {
        assert!(s.object(id).unwrap().tapped);
        assert!(s.has_keyword(id, Keyword::Flying));
        assert_eq!(pt(&s, id), (1, 1));
    }
}

/// Shadowfax, Lord of Horses: Horses have haste, himself included; a
/// creature card with lesser power may join the attack.
#[test]
fn shadowfax_lord_of_horses_carries_a_rider() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SHADOWFAX_LORD_OF_HORSES, GRIZZLY_BEARS])
        .permanent(P0, test_creature("Pony", &["Horse"], 1, 1))
        .hand(P0, &[HILL_GIANT, SERRA_ANGEL])
        .build();
    let shadowfax = bf(&s, P0, &SHADOWFAX_LORD_OF_HORSES);
    assert!(s.has_keyword(shadowfax, Keyword::Haste));
    assert!(s.has_keyword(by_name(&s, P0, "Pony"), Keyword::Haste));
    assert!(!s.has_keyword(bf(&s, P0, &GRIZZLY_BEARS), Keyword::Haste));
    let s = resolve_top(&attack(&s, P0, &[shadowfax], P1));
    let angel = GameAction::ChooseObjects {
        player: P0,
        objects: vec![s.find_in_hand(P0, &SERRA_ANGEL).unwrap()],
    };
    assert!(apply(&s, angel, &ApplyFlags::NONE).is_err(), "equal power");
    assert_eq!(choose(&s, P0, vec![]).player(P0).hand.len(), 2);
    let s = choose(&s, P0, vec![s.find_in_hand(P0, &HILL_GIANT).unwrap()]);
    assert!(s.object(bf(&s, P0, &HILL_GIANT)).unwrap().tapped);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P1).life, 13);
}

/// Shadowfax, Lord of Horses: once he has left the battlefield, his power
/// there is what counts (ruling).
#[test]
fn shadowfax_lord_of_horses_leaves_before_the_rider_comes() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SHADOWFAX_LORD_OF_HORSES])
        .hand(P0, &[HILL_GIANT, SERRA_ANGEL])
        .build();
    let shadowfax = bf(&s, P0, &SHADOWFAX_LORD_OF_HORSES);
    let s = sacrifice_theirs(&attack(&s, P0, &[shadowfax], P1), shadowfax);
    assert!(s.find_in_graveyard(P0, &SHADOWFAX_LORD_OF_HORSES).is_some());
    let s = resolve_top(&s);
    let angel = GameAction::ChooseObjects {
        player: P0,
        objects: vec![s.find_in_hand(P0, &SERRA_ANGEL).unwrap()],
    };
    assert!(apply(&s, angel, &ApplyFlags::NONE).is_err(), "equal power");
    let s = choose(&s, P0, vec![s.find_in_hand(P0, &HILL_GIANT).unwrap()]);
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some());
}

/// Shagrat, Loot Bearer: takes any Equipment, then amasses for each attached
/// to him.
#[test]
fn shagrat_loot_bearer_loots_equipment() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SHAGRAT_LOOT_BEARER])
        .attached(P0, &SHORT_SWORD, P0, &SHAGRAT_LOOT_BEARER)
        .permanent(P0, test_killer())
        .battlefield(P1, &[BONESPLITTER])
        .build();
    let shagrat = bf(&s, P0, &SHAGRAT_LOOT_BEARER);
    let splitter = bf(&s, P1, &BONESPLITTER);
    let attacked = attack(&s, P0, &[shagrat], P1);
    let army = |s: &GameState| plus_counters(s, by_name(s, P0, "Orc Army Token"));
    let took = choose_targets(&attacked, P0, vec![Target::Object(splitter)]);
    let s = resolve_top(&took);
    assert_eq!(s.object(splitter).unwrap().attached_to, Some(shagrat));
    assert_eq!(s.object(splitter).unwrap().controller, P1);
    assert_eq!(army(&s), 2);
    // No target: he still amasses.
    let none = resolve_top(&choose_targets(&attacked, P0, vec![]));
    assert_eq!(army(&none), 1);
    // An illegal target: nothing at all.
    let gone = resolve_stack(&sacrifice_theirs(&took, splitter));
    assert!(
        gone.find_on_battlefield_named(P0, "Orc Army Token")
            .is_none()
    );
    // Shagrat gone: the Equipment that was on him counts (rule 608.2h).
    let left = sacrifice_theirs(&choose_targets(&attacked, P0, vec![]), shagrat);
    assert_eq!(army(&resolve_top(&left)), 1);
}

/// The state with that permanent destroyed in response (by a test ability).
fn sacrifice_theirs(s: &GameState, artifact: ObjectId) -> GameState {
    let smasher = CardDefinition::instant(OracleId::new("test-smash"), "Smash", "{0}").spell(
        vec![TargetSpec::permanent()],
        Effect::Destroy(Objects::Target(0)),
    );
    let s = Scenario::new().card_in_hand(P0, smasher).add_to(s);
    let smash = *s.player(P0).hand.last().unwrap();
    let paid = Payment::default();
    resolve_top(&cast_from(&s, P0, smash, vec![Target::Object(artifact)], paid).unwrap())
}

/// Shelob, Child of Ungoliant gives other Spiders deathtouch and ward {2}.
#[test]
fn shelob_child_of_ungoliant_leads_the_spiders() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(
            P0,
            &[SHELOB_CHILD_OF_UNGOLIANT, GIANT_SPIDER, GRIZZLY_BEARS],
        )
        .battlefield(P1, &[GIANT_SPIDER])
        .hand(P1, &[SHOCK])
        .mana(P1, ManaType::Red, 1)
        .build();
    let spider = bf(&s, P0, &GIANT_SPIDER);
    assert!(s.has_keyword(spider, Keyword::Deathtouch));
    assert!(!s.has_keyword(bf(&s, P0, &GRIZZLY_BEARS), Keyword::Deathtouch));
    assert!(!s.has_keyword(bf(&s, P1, &GIANT_SPIDER), Keyword::Deathtouch));
    let warded = |id| {
        on_stack(&cast(
            &s,
            P1,
            &SHOCK,
            vec![Target::Object(id)],
            Payment::from_pool(),
        ))
    };
    assert_eq!(warded(spider), 2);
    assert_eq!(warded(bf(&s, P0, &SHELOB_CHILD_OF_UNGOLIANT)), 2);
    assert_eq!(warded(bf(&s, P0, &GRIZZLY_BEARS)), 1);
}

/// Shelob, Child of Ungoliant: a creature one of your Spiders damaged this
/// turn dies, and comes back as a Food that is no creature.
#[test]
fn shelob_child_of_ungoliant_wraps_up_her_prey() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[SHELOB_CHILD_OF_UNGOLIANT, GIANT_SPIDER, GRIZZLY_BEARS],
        )
        .battlefield(P1, &[SERRA_ANGEL, CRAW_WURM, HILL_GIANT, GIANT_SPIDER])
        .permanent(P0, test_killer())
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let spider = bf(&s, P0, &GIANT_SPIDER);
    let fight = CardDefinition::instant(OracleId::new("test-fight"), "Bite", "{0}").spell(
        vec![
            TargetSpec::creature(),
            TargetSpec::creature().separate_word(),
        ],
        Effect::Fight {
            a: Objects::Target(0),
            b: Objects::Target(1),
        },
    );
    let bite = |s: &GameState, a: ObjectId, b: ObjectId| {
        let s = Scenario::new().card_in_hand(P0, fight.clone()).add_to(s);
        let card = *s.player(P0).hand.last().unwrap();
        let targets = vec![Target::Object(a), Target::Object(b)];
        resolve_top(&cast_from(&s, P0, card, targets, Payment::default()).unwrap())
    };
    // The Angel and the Spider kill each other; no Spider damaged that one.
    let s1 = bite(&s, spider, bf(&s, P1, &SERRA_ANGEL));
    assert!(s1.find_on_battlefield(P0, &GIANT_SPIDER).is_none());
    assert_eq!(on_stack(&s1), 1);
    let s1 = resolve_top(&s1);
    let food = by_name(&s1, P0, "Serra Angel");
    let chars = s1.characteristics(food).unwrap();
    assert_eq!(chars.types, vec![CardType::Artifact]);
    assert_eq!(chars.subtypes, vec!["Food".to_string()]);
    assert!(s1.object(food).unwrap().card.is_token);
    let i = ability_index(&s1, food, "gain 3 life");
    let eaten = activate(&s1, P0, food, i, vec![], Payment::from_pool()).unwrap();
    assert_eq!(resolve_top(&eaten).player(P0).life, 23);
    // Bitten by a Bear: nothing.
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s2 = bite(&s, bears, bf(&s, P1, &CRAW_WURM));
    let s2 = kill(&s2, bf(&s2, P1, &CRAW_WURM));
    assert_eq!(on_stack(&s2), 0);
    // The opponent's Spider doesn't count, nor an unbitten creature.
    let s3 = kill(&s, bf(&s, P1, &HILL_GIANT));
    assert_eq!(on_stack(&s3), 0);
    let s4 = bite(&s, bf(&s, P1, &GIANT_SPIDER), bears);
    assert!(s4.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert_eq!(on_stack(&s4), 0);
}

/// Sméagol, Helpful Guide: the Ring tempts you at your end step if a creature
/// died under your control, once.
#[test]
fn smeagol_helpful_guide_guides_after_a_death() {
    let s = Scenario::new()
        .battlefield(P0, &[SMEAGOL_HELPFUL_GUIDE, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .permanent(P0, test_killer())
        .library(P1, &[SHOCK, FOREST, ISLAND])
        .build();
    let theirs = kill(&s, bf(&s, P1, &HILL_GIANT));
    assert_eq!(on_stack(&to_end_step(&theirs)), 0);
    let s = to_end_step(&kill(&s, bf(&s, P0, &GRIZZLY_BEARS)));
    assert_eq!(on_stack(&s), 1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).ring_tempted, 1);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    // The first land there, tapped, is yours; what was above it is in their
    // graveyard.
    let forest = bf(&s, P0, &FOREST);
    assert!(s.object(forest).unwrap().tapped);
    assert_eq!(s.object(forest).unwrap().owner, P1);
    assert!(s.find_in_graveyard(P1, &SHOCK).is_some());
    assert_eq!(s.player(P1).library.len(), 1);
}

/// Sméagol, Helpful Guide: with no land, the whole library goes to the
/// graveyard.
#[test]
fn smeagol_helpful_guide_finds_no_land() {
    let s = Scenario::new()
        .battlefield(P0, &[SMEAGOL_HELPFUL_GUIDE])
        .permanent(P0, test_ring())
        .library(P1, &[SHOCK, OPT])
        .build();
    let s = tempt(&s, bf(&s, P0, &SMEAGOL_HELPFUL_GUIDE));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert!(s.player(P1).library.is_empty());
    assert_eq!(s.player(P1).graveyard.len(), 2);
}

/// Strider, Ranger of the North: +1/+1, then first strike with power 4 or
/// greater.
#[test]
fn strider_ranger_of_the_north_trains_with_each_land() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[STRIDER_RANGER_OF_THE_NORTH, GRIZZLY_BEARS, HILL_GIANT],
        )
        .hand(P0, &[FOREST])
        .build();
    let s = play_land(&s, P0, &FOREST);
    let on = |c| {
        let id = bf(&s, P0, &c);
        let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(id)]));
        (pt(&s, id), s.has_keyword(id, Keyword::FirstStrike))
    };
    assert_eq!(on(GRIZZLY_BEARS), ((3, 3), false));
    assert_eq!(on(HILL_GIANT), ((4, 4), true));
}

/// Théoden, King of Rohan: he or another Human of yours entering gives a
/// creature double strike.
#[test]
fn theoden_king_of_rohan_rallies_humans() {
    let s = Scenario::new()
        .hand(
            P0,
            &[THEODEN_KING_OF_ROHAN, PRODIGAL_SORCERER, GRIZZLY_BEARS],
        )
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Red, 3)
        .mana(P0, ManaType::White, 3)
        .mana(P0, ManaType::Blue, 3)
        .mana(P0, ManaType::Green, 3)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = play(&s, P0, &THEODEN_KING_OF_ROHAN, vec![]);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(giant)]));
    assert!(s.has_keyword(giant, Keyword::DoubleStrike));
    let human = play(&s, P0, &PRODIGAL_SORCERER, vec![]);
    assert!(matches!(
        human.pending,
        Some(Decision::TriggerTargets { .. })
    ));
    let bears = play(&s, P0, &GRIZZLY_BEARS, vec![]);
    assert!(bears.pending.is_none() && bears.stack.is_empty());
}

/// Uglúk of the White Hand: one counter for a creature of yours that dies,
/// two for a Goblin or Orc.
#[test]
fn ugluk_of_the_white_hand_prefers_his_own() {
    let s = Scenario::new()
        .battlefield(P0, &[UGLUK_OF_THE_WHITE_HAND, GRIZZLY_BEARS, GOBLIN_PIKER])
        .permanent(P0, test_creature("Orc", &["Orc"], 1, 1))
        .battlefield(P1, &[GOBLIN_PIKER])
        .permanent(P0, test_killer())
        .build();
    let ugluk = bf(&s, P0, &UGLUK_OF_THE_WHITE_HAND);
    let after = |id| plus_counters(&resolve_stack(&kill(&s, id)), ugluk);
    assert_eq!(after(bf(&s, P0, &GRIZZLY_BEARS)), 1);
    assert_eq!(after(bf(&s, P0, &GOBLIN_PIKER)), 2);
    assert_eq!(after(by_name(&s, P0, "Orc")), 2);
    // A token is judged as it last existed.
    let mut token = test_creature("Snaga", &["Orc"], 1, 1);
    token.is_token = true;
    let s = Scenario::new().permanent(P0, token).add_to(&s);
    let s = resolve_stack(&kill(&s, by_name(&s, P0, "Snaga")));
    assert_eq!(plus_counters(&s, ugluk), 2);
    assert_eq!(after(bf(&s, P1, &GOBLIN_PIKER)), 0);
}

/// A test artifact with "{0}: Put a flying counter and two +1/+1 counters
/// on target creature."
fn test_trainer() -> CardDefinition {
    let put = |counter, n| Effect::PutCounters {
        on: Objects::Target(0),
        counter,
        count: Amount::Fixed(n),
    };
    CardDefinition::artifact(OracleId::new("test-trainer"), "Test Trainer", "{0}").with_ability(
        Ability::activated(
            vec![],
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                put(CounterKind::Named("flying".to_string()), 1),
                put(CounterKind::PlusOnePlusOne, 2),
            ]),
        )
        .with_text("{0}: Put counters."),
    )
}

/// Aragorn, Company Leader: a counter when another creature bears the Ring,
/// not when he does, and the same kinds for another creature.
#[test]
fn aragorn_company_leader_trains_his_company() {
    let s = Scenario::new()
        .battlefield(P0, &[ARAGORN_COMPANY_LEADER, GRIZZLY_BEARS])
        .permanent(P0, test_ring())
        .build();
    let aragorn = bf(&s, P0, &ARAGORN_COMPANY_LEADER);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert_eq!(on_stack(&tempt(&s, aragorn)), 0);
    let s = tempt(&s, bears);
    assert_eq!(on_stack(&s), 1);
    let s = option(&resolve_top(&s), P0, 2);
    assert!(s.has_keyword(aragorn, Keyword::Deathtouch));
    // Up to one other target creature.
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert!(s.has_keyword(bears, Keyword::Deathtouch));
    assert_eq!(on_stack(&s), 0);
}

/// Counters of several kinds at once are one trigger, putting one of each
/// kind; an opponent's counters are none.
#[test]
fn aragorn_company_leader_shares_each_kind_you_put() {
    let start = |player: PlayerId| {
        let s = Scenario::new()
            .active_player(player)
            .battlefield(P0, &[ARAGORN_COMPANY_LEADER, GRIZZLY_BEARS])
            .permanent(player, test_trainer())
            .build();
        let aragorn = bf(&s, P0, &ARAGORN_COMPANY_LEADER);
        let trainer = by_name(&s, player, "Test Trainer");
        let target = vec![Target::Object(aragorn)];
        resolve_top(&activate(&s, player, trainer, 0, target, Payment::default()).unwrap())
    };
    let s = start(P1);
    assert!(s.stack.is_empty() && s.pending.is_none());
    let s = start(P0);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert_eq!(on_stack(&s), 0);
    assert_eq!(plus_counters(&s, bears), 1);
    assert!(s.has_keyword(bears, Keyword::Flying));
}

/// Sharkey, Tyrant of the Shire: opponents' lands keep only their mana
/// abilities, and he has the others, paid with any type of mana.
#[test]
fn sharkey_tyrant_of_the_shire_takes_their_lands_abilities() {
    let s = Scenario::new()
        .battlefield(P0, &[SHARKEY_TYRANT_OF_THE_SHIRE, MOUNTAIN, MUTAVAULT])
        .battlefield(P1, &[RISHADAN_PORT, TREETOP_VILLAGE])
        .mana(P0, ManaType::Red, 2)
        .mana(P1, ManaType::Green, 3)
        .build();
    let sharkey = bf(&s, P0, &SHARKEY_TYRANT_OF_THE_SHIRE);
    let port = bf(&s, P1, &RISHADAN_PORT);
    let mountain = bf(&s, P0, &MOUNTAIN);
    // Their lands: mana only, and their own abilities stay shut.
    let s1 = act(&s, GameAction::pass(P0));
    let tap = ability_index(&s1, port, "Tap target land");
    let target = vec![Target::Object(mountain)];
    assert!(activate(&s1, P1, port, tap, target.clone(), Payment::from_pool()).is_err());
    assert!(activate_for_mana(&s1, P1, port, 0, Payment::default(), ManaType::Colorless).is_ok());
    // His: Rishadan Port's and Treetop Village's, but no mana ability, and
    // nothing of your own lands.
    let texts: Vec<String> = queries::abilities(&s, sharkey, None)
        .into_iter()
        .filter(|a| a.kind == queries::AbilityKind::Activated)
        .map(|a| a.description)
        .collect();
    assert_eq!(texts.len(), 2, "{texts:?}");
    // {1}{G} with red mana.
    let becomes = ability_index(&s, sharkey, "becomes a 3/3");
    let grown =
        resolve_top(&activate(&s, P0, sharkey, becomes, vec![], Payment::from_pool()).unwrap());
    assert_eq!(pt(&grown, sharkey), (3, 3));
    // {1}, {T}: Tap target land.
    let i = ability_index(&s, sharkey, "Tap target land");
    let s = activate(
        &s,
        P0,
        sharkey,
        i,
        vec![Target::Object(port)],
        Payment::from_pool(),
    )
    .unwrap();
    assert!(s.object(sharkey).unwrap().tapped);
    assert!(resolve_top(&s).object(port).unwrap().tapped);
}

/// Tom Bombadil on P0's turn 3 as its main phase begins, with History of
/// Benalia at its last chapter and a Saga whose only chapter is `last`, with
/// `lore` lore counters.
fn tom_with_sagas(last: u32, lore: u32) -> GameState {
    let calm = CardDefinition::saga(OracleId::new("test-calm"), "Calm Saga", "{0}")
        .with_ability(Ability::chapter(&[last], vec![], Effect::gain_life(1)));
    let s = Scenario::new()
        .turn(3)
        .step(Step::Draw)
        .battlefield(P0, &[TOM_BOMBADIL, HISTORY_OF_BENALIA])
        .counters(P0, &HISTORY_OF_BENALIA, CounterKind::lore(), 1)
        .permanent(P0, calm)
        .counters(
            P0,
            &OracleId::new("test-calm"),
            CounterKind::lore(),
            lore - 2,
        )
        .library(P0, &[FOREST, ISLAND, THE_ELDEST_REBORN, TIME_OF_ICE])
        .build();
    advance_until(&s, |s| s.turn.step == Step::PrecombatMain)
}

/// Tom Bombadil: with four lore counters among your Sagas he has hexproof
/// and indestructible; the first final chapter ability to resolve in a turn
/// finds the next Saga.
#[test]
fn tom_bombadil_goes_from_one_saga_to_the_next() {
    let s = tom_with_sagas(3, 3);
    let tom = bf(&s, P0, &TOM_BOMBADIL);
    let safe = |s: &GameState| {
        assert_eq!(
            s.has_keyword(tom, Keyword::Hexproof),
            s.has_keyword(tom, Keyword::Indestructible)
        );
        s.has_keyword(tom, Keyword::Hexproof)
    };
    assert!(safe(&s), "six lore counters");
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    assert!(!safe(&s), "three left");
    assert_eq!(s.stack.len(), 2, "his ability over the other chapter");
    let s = resolve_stack(&s);
    assert!(s.find_on_battlefield(P0, &THE_ELDEST_REBORN).is_some());
    assert!(
        s.find_on_battlefield(P0, &TIME_OF_ICE).is_none(),
        "once each turn"
    );
    assert!(s.find_on_battlefield(P0, &HISTORY_OF_BENALIA).is_none());
    let left = &s.player(P0).library;
    assert_eq!(left.len(), 3);
    assert_eq!(s.object(left[0]).unwrap().card.name, "Time of Ice");
}

/// Tom Bombadil with 4 damage dies as the finished Saga leaves, before his
/// ability finds another (ruling); it still does.
#[test]
fn tom_bombadil_dies_before_his_ability_resolves() {
    let burn = CardDefinition::instant(OracleId::new("test-burn"), "Test Burn", "{0}")
        .spell(vec![TargetSpec::creature()], Effect::damage(4, 0));
    let s = Scenario::new()
        .card_in_hand(P0, burn)
        .add_to(&tom_with_sagas(9, 2));
    let tom = bf(&s, P0, &TOM_BOMBADIL);
    let card = s.find_in_hand_named(P0, "Test Burn").unwrap();
    let burnt = cast_from(&s, P0, card, vec![Target::Object(tom)], Payment::default());
    let s = resolve_top(&burnt.unwrap());
    assert!(s.find_on_battlefield(P0, &TOM_BOMBADIL).is_some());
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &TOM_BOMBADIL).is_some());
    assert!(s.find_on_battlefield(P0, &THE_ELDEST_REBORN).is_none());
    let s = resolve_stack(&s);
    assert!(s.find_on_battlefield(P0, &THE_ELDEST_REBORN).is_some());
}
