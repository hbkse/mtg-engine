//! Fallout, blue cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

/// A `{0}` instant with this effect, for what a test needs to happen.
fn free_instant(id: &'static str, targets: Vec<TargetSpec>, effect: Effect) -> CardDefinition {
    CardDefinition::instant(OracleId::new(id), id, "{0}").spell(targets, effect)
}

/// "Destroy target creature", for `{0}`.
fn kill() -> CardDefinition {
    free_instant(
        "test-kill",
        vec![TargetSpec::creature()],
        Effect::Destroy(Objects::Target(0)),
    )
}

/// Casts it and resolves it alone.
fn does(s: &GameState, player: PlayerId, id: &'static str, targets: Vec<Target>) -> GameState {
    resolve_top(&cast(
        s,
        player,
        &OracleId::new(id),
        targets,
        Payment::default(),
    ))
}

fn plus(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn rad(s: &GameState, player: PlayerId) -> u32 {
    s.player(player).counter(&CounterKind::rad())
}

fn hand(s: &GameState, player: PlayerId) -> usize {
    s.player(player).hand.len()
}

/// The permanents with this name `player` controls.
fn named(s: &GameState, player: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == player && o.card.name.starts_with(name))
        .map(|o| o.id)
        .collect()
}

/// James, Wandering Dad: {C}{C} for abilities, not spells.
#[test]
fn james_pays_for_abilities() {
    let s = Scenario::new()
        .battlefield(P0, &[JAMES_WANDERING_DAD_FOLLOW_HIM])
        .permanent(
            P0,
            CardDefinition::creature_token("Reader", &[], &["Human"], 1, 1).with_ability(
                Ability::activated(
                    vec![Cost::Mana(ManaCost::parse("{2}").unwrap())],
                    vec![],
                    Effect::draw(1),
                ),
            ),
        )
        .hand(P0, &[SOL_RING])
        .build();
    let james = bf(&s, P0, &JAMES_WANDERING_DAD_FOLLOW_HIM);
    let mana = s
        .abilities_of(james)
        .iter()
        .position(|a| matches!(a, Ability::Activated(a) if a.mana_ability))
        .unwrap();
    let s = activate(&s, P0, james, mana, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).mana_pool.total(), 2);
    let ring = s.find_in_hand(P0, &SOL_RING).unwrap();
    assert!(cast_from(&s, P0, ring, vec![], Payment::from_pool()).is_err());
    let reader = named(&s, P0, "Reader")[0];
    let s = activate(&s, P0, reader, 0, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.player(P0).mana_pool.total(), 0);
}

/// Follow Him: investigates X times, then James can be cast from exile.
#[test]
fn follow_him_investigates_x_times() {
    let s = Scenario::new()
        .hand(P0, &[JAMES_WANDERING_DAD_FOLLOW_HIM])
        .mana(P0, ManaType::Blue, 7)
        .build();
    let card = s.find_in_hand(P0, &JAMES_WANDERING_DAD_FOLLOW_HIM).unwrap();
    let s = act(
        &s,
        GameAction::cast(P0, card)
            .adventure(true)
            .x(2)
            .payment(Payment::from_pool())
            .build(),
    );
    let s = resolve_top(&s);
    assert_eq!(named(&s, P0, "Clue").len(), 2);
    let card = exiled(&s, &JAMES_WANDERING_DAD_FOLLOW_HIM);
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    assert!(
        s.find_on_battlefield(P0, &JAMES_WANDERING_DAD_FOLLOW_HIM)
            .is_some()
    );
}

/// Mirelurk Queen: two rad counters; the cards they mill, two nonland at
/// once, trigger her once, and once each turn.
#[test]
fn mirelurk_queen_feeds_on_radiation() {
    let mill = || {
        free_instant(
            "test-mill",
            vec![TargetSpec::player()],
            Effect::Mill {
                player: PlayerRef::Target(0),
                count: Amount::Fixed(1),
            },
        )
    };
    let s = Scenario::new()
        .hand(P0, &[MIRELURK_QUEEN])
        .mana(P0, ManaType::Blue, 5)
        .card_in_hand(P0, mill())
        .card_in_hand(P0, mill())
        .library(P0, &[ISLAND, SHOCK, SHOCK, SHOCK])
        .library(P1, &[FOREST, SHOCK, SHOCK, SHOCK])
        .build();
    let s = resolve_top(&cast(&s, P0, &MIRELURK_QUEEN, vec![], Payment::from_pool()));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!((rad(&s, P0), rad(&s, P1)), (0, 2));
    let queen = bf(&s, P0, &MIRELURK_QUEEN);
    // A land milled doesn't trigger her; a nonland card, by anyone, does.
    let land = does(&s, P0, "test-mill", vec![Target::Player(P0)]);
    assert!(land.stack.is_empty());
    let once = resolve_stack(&does(&land, P0, "test-mill", vec![Target::Player(P0)]));
    assert_eq!(plus(&once, queen), 1);
    // P1 draws the Forest, then two Shocks are milled together.
    let s = advance_until(&s, |s| {
        s.turn.number == 2 && s.turn.step == Step::PrecombatMain && s.stack.len() == 1
    });
    let before = hand(&s, P0);
    let s = resolve_top(&s);
    assert_eq!((rad(&s, P1), s.stack.len()), (0, 1), "one trigger");
    let s = resolve_top(&s);
    assert_eq!((plus(&s, queen), hand(&s, P0)), (1, before + 1));
    let s = act(&s, GameAction::pass(P1));
    let s = does(&s, P0, "test-mill", vec![Target::Player(P1)]);
    assert!(s.stack.is_empty(), "only once each turn");
}

/// Nerd Rage: two cards; the enchanted creature's controller keeps any
/// number of cards, and it's enormous attacking with ten.
#[test]
fn nerd_rage_rewards_a_full_hand() {
    let s = Scenario::new()
        .hand(P0, &[NERD_RAGE])
        .mana(P0, ManaType::Blue, 3)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .unknown_library(P0, 3)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_stack(&cast(
        &s,
        P0,
        &NERD_RAGE,
        vec![obj(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(hand(&s, P0), 2);

    for (cards, power) in [(9, 2), (10, 12)] {
        let s = Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS])
            .attached(P1, &NERD_RAGE, P0, &GRIZZLY_BEARS)
            .unknown_hand(P0, cards)
            .unknown_library(P0, 2)
            .unknown_library(P1, 2)
            .build();
        let bears = bf(&s, P0, &GRIZZLY_BEARS);
        let g = resolve_stack(&attack(&to_declare_attackers(&s), P0, &[bears], P1));
        assert_eq!(g.power(bears), Some(power));
        let g = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Upkeep);
        assert_eq!(hand(&g, P0), cards, "no discard");
    }
}

/// Nick Valentine, Private Eye: only artifact creatures block him; he and
/// each other artifact creature you control may leave a Clue behind.
#[test]
fn nick_valentine_investigates_deaths() {
    let s = Scenario::new()
        .battlefield(P0, &[NICK_VALENTINE_PRIVATE_EYE, MEMNITE, GRIZZLY_BEARS])
        .battlefield(P1, &[MEMNITE, HILL_GIANT])
        .card_in_hand(P0, kill())
        .build();
    let nick = bf(&s, P0, &NICK_VALENTINE_PRIVATE_EYE);
    let b = to_declare_blockers(&attack(&to_declare_attackers(&s), P0, &[nick], P1));
    assert!(try_declare_blocks(&b, P1, &[(bf(&s, P1, &HILL_GIANT), nick)]).is_err());
    assert!(try_declare_blocks(&b, P1, &[(bf(&s, P1, &MEMNITE), nick)]).is_ok());

    for id in [nick, bf(&s, P0, &MEMNITE)] {
        let g = resolve_top(&does(&s, P0, "test-kill", vec![obj(id)]));
        assert_eq!(named(&option(&g, P0, 1), P0, "Clue").len(), 1);
        assert_eq!(named(&option(&g, P0, 0), P0, "Clue").len(), 0);
    }
    for id in [bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P1, &MEMNITE)] {
        let g = does(&s, P0, "test-kill", vec![obj(id)]);
        assert!(g.stack.is_empty());
    }
}

/// Piper Wright, Publick Reporter: a Clue for each damage; a counter for each
/// Clue sacrificed.
#[test]
fn piper_wright_follows_the_clues() {
    let s = Scenario::new()
        .battlefield(P0, &[PIPER_WRIGHT_PUBLICK_REPORTER, GRIZZLY_BEARS])
        .battlefield(P0, &[ISLAND, ISLAND])
        .attached(P0, &BONESPLITTER, P0, &PIPER_WRIGHT_PUBLICK_REPORTER)
        .unknown_library(P0, 2)
        .build();
    let piper = bf(&s, P0, &PIPER_WRIGHT_PUBLICK_REPORTER);
    let s = resolve_top(&hit_unblocked(&s, piper));
    let clues = named(&s, P0, "Clue");
    assert_eq!(clues.len(), 3);
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let i = ability_index(&s, clues[0], "Draw a card");
    let s = activate(&s, P0, clues[0], i, vec![], Payment::tap(&islands)).unwrap();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(bears)]));
    assert_eq!(plus(&s, bears), 1);
}

/// Radstorm: proliferate, once more for each spell cast before it.
#[test]
fn radstorm_proliferates_for_each_spell() {
    let mut s = Scenario::new()
        .hand(P0, &[SOL_RING, MEMNITE, RADSTORM])
        .mana(P0, ManaType::Blue, 5)
        .build();
    s.player_mut(P1).set_counter(CounterKind::rad(), 1);
    let s = resolve_top(&cast(&s, P0, &SOL_RING, vec![], Payment::from_pool()));
    let s = resolve_top(&cast(&s, P0, &MEMNITE, vec![], Payment::default()));
    let mut s = cast(&s, P0, &RADSTORM, vec![], Payment::from_pool());
    let mut asked = 0;
    while !s.stack.is_empty() || s.pending.is_some() {
        s = if s.pending.is_some() {
            asked += 1;
            choose_targets(&s, P0, vec![Target::Player(P1)])
        } else {
            resolve_top(&s)
        };
    }
    assert_eq!((asked, rad(&s, P1)), (3, 4));
}

/// Robobrain War Mind: its power is your hand, everywhere; {E} for each
/// artifact creature, itself included; {E}{E}{E} for a card as it attacks.
#[test]
fn robobrain_war_mind_thinks_with_your_hand() {
    let s = Scenario::new()
        .hand(P0, &[ROBOBRAIN_WAR_MIND, SHOCK, SHOCK])
        .battlefield(P0, &[MEMNITE, SOL_RING, GRIZZLY_BEARS])
        .battlefield(P1, &[MEMNITE])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let card = s.find_in_hand(P0, &ROBOBRAIN_WAR_MIND).unwrap();
    assert_eq!(s.characteristics(card).unwrap().power, Some(3));
    let s = resolve_stack(&cast(
        &s,
        P0,
        &ROBOBRAIN_WAR_MIND,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(pt(&s, bf(&s, P0, &ROBOBRAIN_WAR_MIND)), (2, 5));
    assert_eq!(s.player(P0).energy(), 2);

    let mut s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ROBOBRAIN_WAR_MIND])
        .unknown_library(P0, 2)
        .build();
    s.player_mut(P0).set_energy(3);
    let robobrain = bf(&s, P0, &ROBOBRAIN_WAR_MIND);
    let s = resolve_top(&attack(&s, P0, &[robobrain], P1));
    let yes = option(&s, P0, 0);
    assert_eq!((yes.player(P0).energy(), hand(&yes, P0)), (0, 1));
    let no = option(&s, P0, 1);
    assert_eq!((no.player(P0).energy(), hand(&no, P0)), (3, 0));
}

fn project_purity(choice: usize) -> GameState {
    let s = Scenario::new()
        .hand(P0, &[STRUGGLE_FOR_PROJECT_PURITY])
        .card_in_hand(P0, kill())
        .mana(P0, ManaType::Blue, 4)
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT, ORNITHOPTER])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &STRUGGLE_FOR_PROJECT_PURITY,
        vec![],
        Payment::from_pool(),
    ));
    option(&s, P0, choice)
}

/// Struggle for Project Purity, Brotherhood: at your upkeep the opponent
/// draws, and you for each card they drew.
#[test]
fn struggle_for_project_purity_brotherhood_shares_the_water() {
    let s = to_upkeep_trigger(&project_purity(0));
    assert_eq!(s.turn.number, 3, "your upkeep, not theirs");
    let (mine, theirs) = (hand(&s, P0), hand(&s, P1));
    let g = resolve_top(&s);
    assert_eq!((hand(&g, P0), hand(&g, P1)), (mine + 1, theirs + 1));
    // An opponent who can't draw gives you nothing.
    let silence = CardDefinition::enchantment(OracleId::new("test-silence"), "Silence", "{0}")
        .with_ability(Ability::Static(StaticAbility::Cant(vec![
            ProposedEvent::Draw {
                who: Who::Opponent,
                condition: None,
                already_drawn: 0,
            },
        ])));
    let s = Scenario::new().permanent(P0, silence).add_to(&s);
    let g = resolve_top(&s);
    assert_eq!((hand(&g, P0), hand(&g, P1)), (mine, theirs));
}

/// Struggle for Project Purity, Enclave: twice as many rad counters as
/// creatures declared attacking you, whatever becomes of them (its ruling).
#[test]
fn struggle_for_project_purity_enclave_irradiates_attackers() {
    let s = advance_until(&project_purity(1), |s| {
        s.turn.active_player == P1 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = attack(&s, P1, &[bears, giant], P0);
    assert_eq!(s.stack.len(), 1);
    assert_eq!(rad(&resolve_top(&s), P1), 4);
    let s = act(&s, GameAction::pass(P1));
    let s = does(&s, P0, "test-kill", vec![obj(bears)]);
    let s = resolve_top(&s);
    assert_eq!((rad(&s, P0), rad(&s, P1)), (0, 4));
}

/// Synth Infiltrator: improvise; a copy that's also a Synth artifact, or a
/// 0/0 that dies.
#[test]
fn synth_infiltrator_replaces_a_creature() {
    let s = Scenario::new()
        .hand(P0, &[SYNTH_INFILTRATOR])
        .battlefield(P0, &[MEMNITE, SOL_RING, ORNITHOPTER])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let artifacts = vec![
        bf(&s, P0, &MEMNITE),
        bf(&s, P0, &SOL_RING),
        bf(&s, P0, &ORNITHOPTER),
    ];
    let paid = Payment {
        additional: vec![AdditionalCost::Improvise(artifacts)],
        ..Payment::from_pool()
    };
    let s = resolve_top(&cast(&s, P0, &SYNTH_INFILTRATOR, vec![], paid));
    let g = choose(&s, P0, vec![bf(&s, P1, &SERRA_ANGEL)]);
    let copy = named(&g, P0, "Serra Angel")[0];
    assert_eq!(pt(&g, copy), (4, 4));
    let card = g.characteristics(copy).unwrap();
    assert!(card.has_subtype("Synth") && card.has_subtype("Angel"));
    assert!(card.has_type(CardType::Artifact) && card.has_type(CardType::Creature));
    assert!(g.has_keyword(copy, Keyword::Flying));
    let g = choose(&s, P0, vec![]);
    assert!(g.find_in_graveyard(P0, &SYNTH_INFILTRATOR).is_some());
}

/// Vexing Radgull: two rad counters for a player without any, else
/// proliferate.
#[test]
fn vexing_radgull_irradiates_then_proliferates() {
    let mut s = Scenario::new()
        .battlefield(P0, &[VEXING_RADGULL, MEMNITE])
        .counters(P0, &MEMNITE, CounterKind::PlusOnePlusOne, 1)
        .build();
    let gull = bf(&s, P0, &VEXING_RADGULL);
    let memnite = bf(&s, P0, &MEMNITE);
    let g = resolve_top(&hit_unblocked(&s, gull));
    assert!(g.pending.is_none());
    assert_eq!((rad(&g, P1), plus(&g, memnite)), (2, 1));
    s.player_mut(P1).set_counter(CounterKind::rad(), 1);
    let g = resolve_top(&hit_unblocked(&s, gull));
    let g = choose_targets(&g, P0, vec![Target::Player(P1), obj(memnite)]);
    assert_eq!((rad(&g, P1), plus(&g, memnite)), (2, 2));
}

fn exiling(id: ObjectId) -> Payment {
    Payment {
        additional: vec![AdditionalCost::Exile(id)],
        ..Payment::from_pool()
    }
}

/// Curie, Emergent Intelligence: draws her base power, whatever modifies it;
/// as she last existed if she's gone (her ruling).
#[test]
fn curie_draws_her_base_power() {
    let s = Scenario::new()
        .battlefield(P0, &[CURIE_EMERGENT_INTELLIGENCE])
        .attached(P0, &HOLY_STRENGTH, P0, &CURIE_EMERGENT_INTELLIGENCE)
        .card_in_hand(P0, kill())
        .unknown_library(P0, 5)
        .build();
    let curie = bf(&s, P0, &CURIE_EMERGENT_INTELLIGENCE);
    let s = hit_unblocked(&s, curie);
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(hand(&resolve_top(&s), P0), 1 + 1);
    let s = resolve_top(&does(&s, P0, "test-kill", vec![obj(curie)]));
    assert_eq!(hand(&s, P0), 1);
}

/// Curie: becomes a copy of the artifact creature exiled, with the drawing
/// ability; only another nontoken artifact creature you control pays.
#[test]
fn curie_becomes_what_she_exiles() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                CURIE_EMERGENT_INTELLIGENCE,
                MYR_ENFORCER,
                GRIZZLY_BEARS,
                SOL_RING,
            ],
        )
        .battlefield(P1, &[MEMNITE])
        .permanent(
            P0,
            CardDefinition::creature_token("Gadget", &[], &["Gadget"], 1, 1)
                .also_type(CardType::Artifact),
        )
        .counters(P0, &MYR_ENFORCER, CounterKind::PlusOnePlusOne, 2)
        .mana(P0, ManaType::Blue, 2)
        .unknown_library(P0, 6)
        .build();
    let curie = bf(&s, P0, &CURIE_EMERGENT_INTELLIGENCE);
    let i = ability_index(&s, curie, "becomes a copy");
    let become_copy = |id| activate(&s, P0, curie, i, vec![], exiling(id));
    for id in [
        curie,
        bf(&s, P0, &GRIZZLY_BEARS),
        bf(&s, P0, &SOL_RING),
        bf(&s, P1, &MEMNITE),
        named(&s, P0, "Gadget")[0],
    ] {
        assert!(become_copy(id).is_err());
    }
    let s = resolve_top(&become_copy(bf(&s, P0, &MYR_ENFORCER)).unwrap());
    let card = s.characteristics(curie).unwrap();
    assert_eq!(card.name, "Myr Enforcer");
    assert!(!card.is_legendary());
    assert_eq!(pt(&s, curie), (4, 4), "not its counters");
    assert_eq!(s.abilities_of(curie).len(), 2, "affinity and the draw");
    let s = resolve_top(&hit_unblocked(&s, curie));
    assert_eq!(hand(&s, P0), 4);
}

/// Curie, her ruling: a creature that was copying something else gives what
/// it was copying, not what's printed on it.
#[test]
fn curie_copies_a_copy_as_it_was() {
    let s = Scenario::new()
        .hand(P0, &[SYNTH_INFILTRATOR])
        .battlefield(P0, &[CURIE_EMERGENT_INTELLIGENCE])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Blue, 7)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SYNTH_INFILTRATOR,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose(&s, P0, vec![bf(&s, P1, &SERRA_ANGEL)]);
    let copy = named(&s, P0, "Serra Angel")[0];
    let curie = bf(&s, P0, &CURIE_EMERGENT_INTELLIGENCE);
    let i = ability_index(&s, curie, "becomes a copy");
    let s = resolve_top(&activate(&s, P0, curie, i, vec![], exiling(copy)).unwrap());
    assert_eq!(pt(&s, curie), (4, 4));
    assert!(s.has_keyword(curie, Keyword::Flying));
    let card = s.characteristics(curie).unwrap();
    assert_eq!(card.name, "Serra Angel");
    assert!(card.has_subtype("Synth") && card.has_subtype("Angel"));
}

/// Jason Bright, Glowing Prophet: a Zombie or Mutant of yours that dies with
/// power other than its base power, higher or lower, draws a card.
#[test]
fn jason_bright_draws_for_changed_mutants_and_zombies() {
    let start = |change: i32| {
        let s = Scenario::new()
            .battlefield(
                P0,
                &[JASON_BRIGHT_GLOWING_PROPHET, WALKING_CORPSE, GRIZZLY_BEARS],
            )
            .battlefield(P1, &[WALKING_CORPSE])
            .card_in_hand(P0, kill())
            .card_in_hand(
                P0,
                free_instant(
                    "test-change",
                    vec![],
                    Effect::Pump {
                        what: Objects::Matching(ObjectFilter::creature()),
                        power: Amount::Fixed(change),
                        toughness: Amount::Fixed(0),
                    },
                ),
            )
            .unknown_library(P0, 3)
            .build();
        does(&s, P0, "test-change", vec![])
    };
    let dies = |s: &GameState, id| does(s, P0, "test-kill", vec![obj(id)]);
    for (change, draws) in [(1, 1), (-1, 1), (0, 0)] {
        let s = start(change);
        let g = dies(&s, bf(&s, P0, &WALKING_CORPSE));
        assert_eq!(g.stack.len(), draws);
        assert_eq!(hand(&resolve_stack(&g), P0), draws);
        // Itself: a Zombie Mutant.
        let g = dies(&s, bf(&s, P0, &JASON_BRIGHT_GLOWING_PROPHET));
        assert_eq!(g.stack.len(), draws);
        assert!(dies(&s, bf(&s, P0, &GRIZZLY_BEARS)).stack.is_empty());
        assert!(dies(&s, bf(&s, P1, &WALKING_CORPSE)).stack.is_empty());
    }
}

/// Rules 208.4b, 603.10a: the base power it last had, whatever set it: a
/// creature that became a 5/5 has power 5 and base power 5; a token too.
#[test]
fn jason_bright_looks_back_at_the_base_power_it_had() {
    let token = CardDefinition::creature_token("Ghoul", &[Color::Black], &["Zombie"], 3, 3);
    let becomes_big = free_instant(
        "test-big",
        vec![TargetSpec::creature()],
        Effect::set_base_power_toughness(
            Objects::Target(0),
            Amount::Fixed(5),
            Amount::Fixed(5),
            true,
        ),
    );
    let s = Scenario::new()
        .battlefield(P0, &[JASON_BRIGHT_GLOWING_PROPHET, WALKING_CORPSE])
        .permanent(P0, token)
        .card_in_hand(P0, becomes_big)
        .card_in_hand(P0, kill())
        .unknown_library(P0, 3)
        .build();
    let corpse = bf(&s, P0, &WALKING_CORPSE);
    let ghoul = named(&s, P0, "Ghoul")[0];
    let g = does(&s, P0, "test-kill", vec![obj(ghoul)]);
    assert!(g.stack.is_empty(), "the token");
    let g = does(&s, P0, "test-big", vec![obj(corpse)]);
    let g = does(&g, P0, "test-kill", vec![obj(corpse)]);
    assert!(g.stack.is_empty(), "the 5/5");
}

/// Come Fly With Me: {2} and a creature for a +1/+1 counter and flying.
#[test]
fn jason_bright_teaches_a_creature_to_fly() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[JASON_BRIGHT_GLOWING_PROPHET, ORNITHOPTER, GRIZZLY_BEARS],
        )
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let jason = bf(&s, P0, &JASON_BRIGHT_GLOWING_PROPHET);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, jason, "Come Fly");
    let fly = |target| {
        let paid = sacrificing(bf(&s, P0, &ORNITHOPTER));
        activate(&s, P0, jason, i, vec![obj(target)], paid)
    };
    assert!(fly(bf(&s, P1, &HILL_GIANT)).is_err());
    let s = resolve_top(&fly(bears).unwrap());
    assert_eq!(plus(&s, bears), 1);
    assert!(s.has_keyword(bears, Keyword::Flying));
}

/// Curie: a power-defining ability of what she copies is taken into account
/// (208.4b, her ruling); gone, she becomes nothing.
#[test]
fn curie_has_the_base_power_an_ability_defines() {
    let s = Scenario::new()
        .battlefield(P0, &[CURIE_EMERGENT_INTELLIGENCE, ROBOBRAIN_WAR_MIND])
        .hand(P0, &[SHOCK, SHOCK])
        .card_in_hand(P0, kill())
        .mana(P0, ManaType::Blue, 2)
        .unknown_library(P0, 9)
        .build();
    let curie = bf(&s, P0, &CURIE_EMERGENT_INTELLIGENCE);
    let robobrain = bf(&s, P0, &ROBOBRAIN_WAR_MIND);
    let i = ability_index(&s, curie, "becomes a copy");
    let s = activate(&s, P0, curie, i, vec![], exiling(robobrain)).unwrap();
    let gone = resolve_top(&does(&s, P0, "test-kill", vec![obj(curie)]));
    assert!(gone.stack.is_empty());
    assert!(named(&gone, P0, "Robobrain").is_empty());
    let s = resolve_top(&s);
    assert_eq!(pt(&s, curie), (3, 5));
    // Her own attack trigger, an optional payment she can't make, is first.
    let s = hit_unblocked(&s, curie);
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(hand(&resolve_top(&s), P0), 6);
}

/// Jason Bright, his rulings: a power-defining ability makes the base power,
/// a bonus doesn't.
#[test]
fn jason_bright_tells_a_defined_power_from_a_bonus() {
    let zombie =
        |name: &str| CardDefinition::creature_token(name, &[Color::Black], &["Zombie"], 0, 1);
    let two = || Amount::Fixed(2);
    let defined = zombie("Defined").with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: two(),
            toughness: two(),
        },
    ));
    let bonus =
        zombie("Bonus").with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: two(),
            toughness: two(),
        }));
    let s = Scenario::new()
        .battlefield(P0, &[JASON_BRIGHT_GLOWING_PROPHET])
        .permanent(P0, defined)
        .permanent(P0, bonus)
        .card_in_hand(P0, kill())
        .unknown_library(P0, 3)
        .build();
    for (name, draws) in [("Defined", 0), ("Bonus", 1)] {
        let id = named(&s, P0, name)[0];
        assert_eq!(s.power(id), Some(2));
        let g = resolve_stack(&does(&s, P0, "test-kill", vec![obj(id)]));
        assert_eq!(hand(&g, P0), draws, "{name}");
    }
}

/// Piper Wright, her rulings: any Clue artifact, sacrificed for any reason,
/// but by you.
#[test]
fn piper_wright_counts_any_clue_you_sacrifice() {
    let drop_a_clue = free_instant(
        "test-drop",
        vec![TargetSpec::player()],
        Effect::PlayerSacrifices {
            player: PlayerRef::Target(0),
            filter: ObjectFilter::permanent().subtype("Clue"),
            count: Amount::Fixed(1),
        },
    );
    let s = Scenario::new()
        .battlefield(P0, &[PIPER_WRIGHT_PUBLICK_REPORTER, CANDY_TRAIL])
        .battlefield(P1, &[CANDY_TRAIL])
        .card_in_hand(P0, drop_a_clue)
        .build();
    let g = does(&s, P0, "test-drop", vec![Target::Player(P1)]);
    assert!(g.find_on_battlefield(P1, &CANDY_TRAIL).is_none());
    assert!(g.stack.is_empty() && g.pending.is_none());
    let g = does(&s, P0, "test-drop", vec![Target::Player(P0)]);
    let piper = bf(&s, P0, &PIPER_WRIGHT_PUBLICK_REPORTER);
    let g = if g.pending.is_some() {
        choose_targets(&g, P0, vec![obj(piper)])
    } else {
        g
    };
    assert_eq!(plus(&resolve_stack(&g), piper), 1);
}

/// Struggle for Project Purity, Enclave: creatures attacking a planeswalker
/// don't attack you.
#[test]
fn struggle_for_project_purity_counts_attacks_on_you_alone() {
    let s = Scenario::new()
        .permanent(P0, test_jace())
        .add_to(&project_purity(1));
    let jace = named(&s, P0, "Test Jace")[0];
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let at = |id: &OracleId, target| AttackDeclaration {
        attacker: bf(&s, P1, id),
        target,
    };
    let bears = at(&GRIZZLY_BEARS, AttackTarget::Planeswalker(jace));
    let giant = at(&HILL_GIANT, AttackTarget::Player(P0));
    let declared = |attackers| act(&s, GameAction::declare_attackers(P1, attackers).build());
    assert!(declared(vec![bears.clone()]).stack.is_empty());
    assert_eq!(rad(&resolve_top(&declared(vec![bears, giant])), P1), 2);
}

/// Synth Infiltrator, its rulings: the copy has the copied creature's enters
/// abilities, not its counters.
#[test]
fn synth_infiltrator_copies_enters_abilities_not_counters() {
    let s = Scenario::new()
        .hand(P0, &[SYNTH_INFILTRATOR])
        .battlefield(P1, &[ROBOBRAIN_WAR_MIND])
        .counters(P1, &ROBOBRAIN_WAR_MIND, CounterKind::PlusOnePlusOne, 2)
        .mana(P0, ManaType::Blue, 5)
        .build();
    let robobrain = bf(&s, P1, &ROBOBRAIN_WAR_MIND);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SYNTH_INFILTRATOR,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_stack(&choose(&s, P0, vec![robobrain]));
    let copy = named(&s, P0, "Robobrain")[0];
    assert_eq!((pt(&s, copy), plus(&s, copy)), ((0, 5), 0));
    let card = s.characteristics(copy).unwrap();
    assert!(card.has_subtype("Synth") && card.has_subtype("Robot"));
    assert_eq!(s.player(P0).energy(), 1);
}
