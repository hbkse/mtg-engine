//! Fallout, white cards.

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

fn quest() -> CounterKind {
    CounterKind::Named("quest".into())
}

fn counters(s: &GameState, id: ObjectId, kind: &CounterKind) -> u32 {
    s.object(id).unwrap().counter(kind)
}

fn plus(s: &GameState, id: ObjectId) -> u32 {
    counters(s, id, &CounterKind::PlusOnePlusOne)
}

/// The permanents with this name `player` controls.
fn named(s: &GameState, player: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == player && o.card.name.starts_with(name))
        .map(|o| o.id)
        .collect()
}

fn hits(s: &GameState, attackers: &[ObjectId]) -> GameState {
    let s = attack(&to_declare_attackers(s), P0, attackers, P1);
    advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    })
}

/// P0's combat begins, its triggers on the stack or asking.
fn to_combat(s: &GameState) -> GameState {
    advance_until(s, |s| s.turn.step == Step::BeginningOfCombat)
}

fn squad_paid(times: u32) -> Payment {
    Payment {
        additional: vec![AdditionalCost::Repeatable { instance: 0, times }],
        ..Payment::default()
    }
}

/// Aradesh, the Founder: only the attacker that enlisted triggers it; it
/// gains double strike, and a card is drawn with power 4 or greater then.
#[test]
fn aradesh_rewards_the_creature_that_enlisted() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(
            P0,
            &[ARADESH_THE_FOUNDER, HILL_GIANT, GRIZZLY_BEARS, SERRA_ANGEL],
        )
        .unknown_library(P0, 3)
        .build();
    let aradesh = bf(&s, P0, &ARADESH_THE_FOUNDER);
    let giant = bf(&s, P0, &HILL_GIANT);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let angel = bf(&s, P0, &SERRA_ANGEL);
    // Enlisting the Giant: 1 + 3 power. The Angel, which didn't, has nothing.
    let g = attack_enlisting(&s, P0, &[aradesh, angel], &[(aradesh, giant)], P1);
    assert_eq!(
        g.stack.len(),
        2,
        "enlist's own trigger, and one of Aradesh's"
    );
    let g = resolve_stack(&g);
    assert_eq!(g.power(aradesh), Some(4));
    assert!(g.has_keyword(aradesh, Keyword::DoubleStrike));
    assert!(!g.has_keyword(angel, Keyword::DoubleStrike));
    assert_eq!(g.player(P0).hand.len(), 1);
    // The Bears: 3 power, no card.
    let g = attack_enlisting(&s, P0, &[aradesh], &[(aradesh, bears)], P1);
    let g = resolve_stack(&g);
    assert!(g.has_keyword(aradesh, Keyword::DoubleStrike));
    assert_eq!(g.player(P0).hand.len(), 0);
    // Without enlisting, nothing.
    let g = attack(&s, P0, &[aradesh, angel], P1);
    assert!(g.stack.is_empty());
}

/// Its rulings: what happens to the enlisted creature doesn't matter.
/// Rule 608.2h: nor whether the attacker is still there for the card, with
/// the power it last had.
#[test]
fn aradesh_doesnt_mind_what_leaves_after_it_triggered() {
    let kill = free_instant(
        "test-kill",
        vec![TargetSpec::creature()],
        Effect::Destroy(Objects::Target(0)),
    );
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ARADESH_THE_FOUNDER, HILL_GIANT])
        .card_in_hand(P0, kill)
        .unknown_library(P0, 3)
        .build();
    let aradesh = bf(&s, P0, &ARADESH_THE_FOUNDER);
    let giant = bf(&s, P0, &HILL_GIANT);
    let s = attack_enlisting(&s, P0, &[aradesh], &[(aradesh, giant)], P1);
    let s = resolve_top(&s);
    assert_eq!(s.power(aradesh), Some(4));
    let g = resolve_stack(&does(&s, P0, "test-kill", vec![obj(giant)]));
    assert!(g.has_keyword(aradesh, Keyword::DoubleStrike));
    assert_eq!(g.player(P0).hand.len(), 1);
    let g = resolve_stack(&does(&s, P0, "test-kill", vec![obj(aradesh)]));
    assert_eq!(g.player(P0).hand.len(), 1);
}

/// Automated Assembly Line: one {E} for however many artifact creatures, none
/// for others; {E}{E}{E} for a tapped 3/3 Robot.
#[test]
fn automated_assembly_line_gets_energy_and_makes_robots() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                AUTOMATED_ASSEMBLY_LINE,
                ORNITHOPTER,
                MEMNITE,
                MEMNITE,
                GRIZZLY_BEARS,
            ],
        )
        .build();
    let memnites = s.find_all_on_battlefield(P0, &MEMNITE);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let g = hits(&s, &[memnites[0], memnites[1], bears]);
    assert_eq!(g.stack.len(), 1);
    assert_eq!(resolve_stack(&g).player(P0).energy(), 1);
    assert!(hits(&s, &[bears]).stack.is_empty());

    let mut s = s;
    s.player_mut(P0).set_energy(2);
    let robot = |s: &GameState| use_ability(s, P0, &AUTOMATED_ASSEMBLY_LINE, "Robot", vec![]);
    assert!(robot(&s).is_err());
    s.player_mut(P0).set_energy(4);
    let s = resolve_top(&robot(&s).unwrap());
    assert_eq!(s.player(P0).energy(), 1);
    let robots = named(&s, P0, "Robot");
    assert_eq!(robots.len(), 1);
    assert_eq!(pt(&s, robots[0]), (3, 3));
    assert!(s.object(robots[0]).unwrap().tapped);
}

fn hoover_dam(choice: usize) -> GameState {
    let s = Scenario::new()
        .hand(P0, &[BATTLE_OF_HOOVER_DAM])
        .card_in_hand(
            P0,
            free_instant(
                "test-kill",
                vec![TargetSpec::creature()],
                Effect::Destroy(Objects::Target(0)),
            ),
        )
        .mana(P0, ManaType::White, 4)
        .battlefield(P0, &[HILL_GIANT, ORNITHOPTER])
        .graveyard(P0, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BATTLE_OF_HOOVER_DAM,
        vec![],
        Payment::from_pool(),
    ));
    option(&s, P0, choice)
}

/// Battle of Hoover Dam, NCR: returns a creature card of mana value 3 or
/// less with a finality counter; it has no other ability.
#[test]
fn battle_of_hoover_dam_ncr_returns_a_creature_with_a_finality_counter() {
    let s = hoover_dam(0);
    let ornithopter = bf(&s, P0, &ORNITHOPTER);
    let g = does(&s, P0, "test-kill", vec![obj(ornithopter)]);
    assert!(g.stack.is_empty() && g.pending.is_none(), "not Legion");
    let s = advance_until(&s, |s| {
        s.turn.step == Step::End && matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let aimed = |id| GameAction::ChooseTargets {
        player: P0,
        targets: vec![obj(id)],
    };
    assert!(apply(&s, aimed(angel), &ApplyFlags::NONE).is_err());
    let s = resolve_top(&act(&s, aimed(bears)));
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert_eq!(counters(&s, bears, &CounterKind::finality()), 1);
    let s = does(&s, P0, "test-kill", vec![obj(bears)]);
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_none(), "exiled");
}

/// Battle of Hoover Dam, Legion: two +1/+1 counters when a creature you
/// control dies, and nothing at the end step. Its ruling: with no choice made,
/// neither ability.
#[test]
fn battle_of_hoover_dam_legion_puts_counters() {
    let s = hoover_dam(1);
    let ornithopter = bf(&s, P0, &ORNITHOPTER);
    let giant = bf(&s, P0, &HILL_GIANT);
    let g = does(&s, P0, "test-kill", vec![obj(ornithopter)]);
    let g = resolve_top(&choose_targets(&g, P0, vec![obj(giant)]));
    assert_eq!(plus(&g, giant), 2);
    let g = advance_until(&s, |s| s.turn.step == Step::End);
    assert!(g.stack.is_empty() && g.pending.is_none());

    let s = Scenario::new()
        .battlefield(P0, &[BATTLE_OF_HOOVER_DAM, HILL_GIANT, ORNITHOPTER])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert!(s.stack.is_empty() && s.pending.is_none());
}

fn outcast(mode: usize) -> GameState {
    let s = Scenario::new()
        .hand(P0, &[BROTHERHOOD_OUTCAST])
        .mana(P0, ManaType::White, 3)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .graveyard(P0, &[BONESPLITTER, PACIFISM, GRIZZLY_BEARS])
        .graveyard(P1, &[HOLY_STRENGTH])
        .card_in_hand(
            P0,
            free_instant(
                "test-burn",
                vec![TargetSpec::creature()],
                Effect::damage(5, 0),
            ),
        )
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BROTHERHOOD_OUTCAST,
        vec![],
        Payment::from_pool(),
    ));
    option(&s, P0, mode)
}

/// Brotherhood Outcast: an Equipment or Aura card from your graveyard, the
/// Aura's host chosen as it enters, without targeting it (its ruling).
#[test]
fn brotherhood_outcast_returns_an_aura_or_equipment() {
    let s = outcast(0);
    let card = |id: &OracleId| obj(s.find_in_graveyard(P0, id).unwrap());
    let aimed = |t| GameAction::ChooseTargets {
        player: P0,
        targets: vec![t],
    };
    assert!(apply(&s, aimed(card(&GRIZZLY_BEARS)), &ApplyFlags::NONE).is_err());
    let theirs = obj(s.find_in_graveyard(P1, &HOLY_STRENGTH).unwrap());
    assert!(apply(&s, aimed(theirs), &ApplyFlags::NONE).is_err());
    let g = resolve_top(&act(&s, aimed(card(&BONESPLITTER))));
    let splitter = bf(&g, P0, &BONESPLITTER);
    assert_eq!(g.object(splitter).unwrap().attached_to, None);
    let g = resolve_top(&act(&s, aimed(card(&PACIFISM))));
    let giant = bf(&g, P1, &HILL_GIANT);
    let g = choose(&g, P0, vec![giant]);
    let pacifism = bf(&g, P0, &PACIFISM);
    assert_eq!(g.object(pacifism).unwrap().attached_to, Some(giant));
}

/// Brotherhood Outcast's other mode: a shield counter stops damage once.
#[test]
fn brotherhood_outcast_shields_a_creature() {
    let s = outcast(1);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(bears)]));
    assert_eq!(counters(&s, bears, &CounterKind::shield()), 1);
    let s = does(&s, P0, "test-burn", vec![obj(bears)]);
    assert_eq!(counters(&s, bears, &CounterKind::shield()), 0);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// Brotherhood Scribe: metalcraft; {E} got during your turn, however many at
/// once, pumps the team once.
#[test]
fn brotherhood_scribe_pumps_when_you_get_energy_on_your_turn() {
    let start = |artifacts: &[OracleId]| {
        Scenario::new()
            .battlefield(P0, &[BROTHERHOOD_SCRIBE, GRIZZLY_BEARS])
            .battlefield(P0, artifacts)
            .build()
    };
    let energize = |s: &GameState| use_ability(s, P0, &BROTHERHOOD_SCRIBE, "Metalcraft", vec![]);
    assert!(energize(&start(&[SOL_RING, ORNITHOPTER])).is_err());
    let s = start(&[SOL_RING, ORNITHOPTER, MEMNITE]);
    let s = resolve_top(&energize(&s).unwrap());
    assert_eq!(s.player(P0).energy(), 1);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(pt(&s, bf(&s, P0, &GRIZZLY_BEARS)), (3, 3));
    assert_eq!(pt(&s, bf(&s, P0, &BROTHERHOOD_SCRIBE)), (2, 4));

    for (active, triggers) in [(P0, 1), (P1, 0)] {
        let s = Scenario::new()
            .active_player(active)
            .battlefield(P0, &[BROTHERHOOD_SCRIBE])
            .card_in_hand(
                P1,
                free_instant(
                    "test-energy",
                    vec![TargetSpec::player()],
                    Effect::energy(PlayerRef::Target(0), 3),
                ),
            )
            .build();
        let s = if active == P0 {
            act(&s, GameAction::pass(P0))
        } else {
            s
        };
        let s = does(&s, P1, "test-energy", vec![Target::Player(P0)]);
        assert_eq!(s.player(P0).energy(), 3);
        assert_eq!(s.stack.len(), triggers);
    }
}

/// Codsworth, Handy Helper: its mana casts Auras and Equipment, not
/// creatures, and doesn't pay equip costs (its ruling).
#[test]
fn codsworths_mana_is_for_auras_and_equipment() {
    let s = Scenario::new()
        .battlefield(P0, &[CODSWORTH_HANDY_HELPER, BONESPLITTER, GRIZZLY_BEARS])
        .hand(P0, &[PACIFISM, MEMNITE, SERRA_ANGEL, SAVANNAH_LIONS])
        .build();
    let codsworth = bf(&s, P0, &CODSWORTH_HANDY_HELPER);
    let mana = s
        .abilities_of(codsworth)
        .iter()
        .position(|a| matches!(a, Ability::Activated(a) if a.mana_ability))
        .unwrap();
    let s = activate(&s, P0, codsworth, mana, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).mana_pool.total(), 2);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let lions = s.find_in_hand(P0, &SAVANNAH_LIONS).unwrap();
    assert!(cast_from(&s, P0, lions, vec![], Payment::from_pool()).is_err());
    let splitter = bf(&s, P0, &BONESPLITTER);
    let equip = ability_index(&s, splitter, "Equip");
    assert!(
        activate(
            &s,
            P0,
            splitter,
            equip,
            vec![obj(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let pacifism = s.find_in_hand(P0, &PACIFISM).unwrap();
    assert!(cast_from(&s, P0, pacifism, vec![obj(bears)], Payment::from_pool()).is_ok());
}

/// Codsworth, Handy Helper: moves an Aura or Equipment you control, wherever
/// it is, onto a creature you control, as a sorcery.
#[test]
fn codsworth_attaches_an_aura_or_equipment() {
    let start = |active| {
        Scenario::new()
            .active_player(active)
            .battlefield(P0, &[CODSWORTH_HANDY_HELPER, GRIZZLY_BEARS])
            .battlefield(P1, &[HILL_GIANT, BONESPLITTER])
            .attached(P0, &HOLY_STRENGTH, P1, &HILL_GIANT)
            .build()
    };
    let s = start(P0);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let strength = bf(&s, P0, &HOLY_STRENGTH);
    let on = |s: &GameState, a, b| {
        use_ability(
            s,
            P0,
            &CODSWORTH_HANDY_HELPER,
            "Attach",
            vec![obj(a), obj(b)],
        )
    };
    assert!(on(&s, bf(&s, P1, &BONESPLITTER), bears).is_err(), "theirs");
    assert!(on(&s, strength, bf(&s, P1, &HILL_GIANT)).is_err());
    let g = resolve_top(&on(&s, strength, bears).unwrap());
    assert_eq!(pt(&g, bears), (3, 4));
    let s = act(&start(P1), GameAction::pass(P1));
    assert!(on(&s, bf(&s, P0, &HOLY_STRENGTH), bf(&s, P0, &GRIZZLY_BEARS)).is_err());
}

/// Commander Sofia Daguerre: destroys a legendary permanent, whose controller
/// gets the Junk; without a target nobody does.
#[test]
fn commander_sofia_daguerre_destroys_a_legend_for_junk() {
    let s = Scenario::new()
        .hand(P0, &[COMMANDER_SOFIA_DAGUERRE])
        .mana(P0, ManaType::White, 4)
        .battlefield(P1, &[ARADESH_THE_FOUNDER, HILL_GIANT])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &COMMANDER_SOFIA_DAGUERRE,
        vec![],
        Payment::from_pool(),
    ));
    let giant = GameAction::ChooseTargets {
        player: P0,
        targets: vec![obj(bf(&s, P1, &HILL_GIANT))],
    };
    assert!(apply(&s, giant, &ApplyFlags::NONE).is_err());
    let aradesh = bf(&s, P1, &ARADESH_THE_FOUNDER);
    let g = resolve_top(&choose_targets(&s, P0, vec![obj(aradesh)]));
    assert!(g.find_in_graveyard(P1, &ARADESH_THE_FOUNDER).is_some());
    assert_eq!(
        (named(&g, P1, "Junk").len(), named(&g, P0, "Junk").len()),
        (1, 0)
    );
    let g = resolve_stack(&choose_targets(&s, P0, vec![]));
    assert!(named(&g, P0, "Junk").is_empty() && named(&g, P1, "Junk").is_empty());
}

/// Gary Clone: squad {2}; an attack pumps every Gary Clone you control.
#[test]
fn gary_clone_comes_as_a_squad_and_pumps_its_namesakes() {
    let s = Scenario::new()
        .hand(P0, &[GARY_CLONE])
        .mana(P0, ManaType::White, 6)
        .build();
    let card = s.find_in_hand(P0, &GARY_CLONE).unwrap();
    let s = resolve_stack(&cast_from(&s, P0, card, vec![], squad_paid(2)).unwrap());
    assert_eq!(named(&s, P0, "Gary Clone").len(), 3);

    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GARY_CLONE, GARY_CLONE, GRIZZLY_BEARS])
        .battlefield(P1, &[GARY_CLONE])
        .build();
    let garys = s.find_all_on_battlefield(P0, &GARY_CLONE);
    let s = resolve_stack(&attack(&s, P0, &garys[..1], P1));
    assert_eq!((pt(&s, garys[0]), pt(&s, garys[1])), ((2, 3), (2, 3)));
    assert_eq!(pt(&s, bf(&s, P0, &GRIZZLY_BEARS)), (2, 2));
    assert_eq!(pt(&s, bf(&s, P1, &GARY_CLONE)), (1, 3));
}

/// Idolized: counts the nonland permanents of the creature's controller, and
/// only for an attack alone.
#[test]
fn idolized_pumps_a_lone_attacker() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT, PLAINS, SOL_RING])
        .battlefield(P1, &[ORNITHOPTER])
        .attached(P1, &IDOLIZED, P0, &GRIZZLY_BEARS)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P0, &HILL_GIANT);
    let g = resolve_stack(&attack(&s, P0, &[bears], P1));
    assert_eq!(
        pt(&g, bears),
        (5, 5),
        "Bears, Giant and Ring; P1's Aura isn't theirs"
    );
    assert!(attack(&s, P0, &[bears, giant], P1).stack.is_empty());
    assert!(attack(&s, P0, &[giant], P1).stack.is_empty());
}

fn overencumbered() -> GameState {
    let s = Scenario::new()
        .hand(P0, &[OVERENCUMBERED])
        .mana(P0, ManaType::White, 2)
        .battlefield(P0, &[SOL_RING])
        .battlefield(P1, &[GRIZZLY_BEARS, FOREST, FOREST, FOREST])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    assert!(
        try_cast(
            &s,
            P0,
            &OVERENCUMBERED,
            vec![Target::Player(P0)],
            Payment::from_pool()
        )
        .is_err(),
        "enchant opponent"
    );
    let s = cast(
        &s,
        P0,
        &OVERENCUMBERED,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&resolve_top(&s));
    for token in ["Clue", "Food", "Junk"] {
        assert_eq!(named(&s, P1, token).len(), 1);
        assert!(named(&s, P0, token).is_empty());
    }
    advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::BeginningOfCombat && s.stack.len() == 1
    })
}

/// Overencumbered: the tokens go to the enchanted opponent, who pays {1} for
/// each artifact they control or has no attack this combat.
#[test]
fn overencumbered_taxes_the_attack() {
    let s = resolve_top(&overencumbered());
    let forests = s.find_all_on_battlefield(P1, &FOREST);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let paid = pay(&s, P1, Some(Payment::tap(&forests)));
    let paid = to_declare_attackers(&paid);
    assert!(try_declare_attack(&paid, P1, &[bears], P0).is_ok());

    let two = GameAction::PayCost {
        player: P1,
        payment: Some(Payment::tap(&forests[..2])),
    };
    assert!(apply(&s, two, &ApplyFlags::NONE).is_err());
    let unpaid = pay(&s, P1, None);
    assert!(
        !queries::attack_options(&unpaid, P1)
            .iter()
            .any(|a| a.attacker == bears)
    );
    let unpaid = advance_until(&unpaid, |s| {
        s.turn.step != Step::BeginningOfCombat || s.pending.is_some()
    });
    if matches!(unpaid.pending, Some(Decision::DeclareAttackers { .. })) {
        assert!(try_declare_attack(&unpaid, P1, &[bears], P0).is_err());
    }
}

/// Overseer of Vault 76: a counter for itself and for each other small
/// creature that enters.
#[test]
fn overseer_of_vault_76_counts_small_creatures() {
    let s = plenty(
        Scenario::new().hand(P0, &[OVERSEER_OF_VAULT_76, GRIZZLY_BEARS, SERRA_ANGEL]),
        P0,
    )
    .build();
    let s = resolve_stack(&cast(
        &s,
        P0,
        &OVERSEER_OF_VAULT_76,
        vec![],
        Payment::from_pool(),
    ));
    let overseer = bf(&s, P0, &OVERSEER_OF_VAULT_76);
    assert_eq!(counters(&s, overseer, &quest()), 1);
    let s = resolve_stack(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert_eq!(counters(&s, overseer, &quest()), 2);
    let s = resolve_stack(&cast(&s, P0, &SERRA_ANGEL, vec![], Payment::from_pool()));
    assert_eq!(counters(&s, overseer, &quest()), 2, "power 4");
}

/// Overseer of Vault 76: exactly three quest counters from among your
/// permanents, or none; then the team grows and gains vigilance.
#[test]
fn overseer_of_vault_76_spends_three_quest_counters() {
    let start = |on_overseer| {
        let s = Scenario::new()
            .battlefield(P0, &[OVERSEER_OF_VAULT_76, SOL_RING, GRIZZLY_BEARS])
            .battlefield(P1, &[HILL_GIANT])
            .counters(P0, &OVERSEER_OF_VAULT_76, quest(), on_overseer)
            .counters(P0, &SOL_RING, quest(), 2)
            .counters(P1, &HILL_GIANT, quest(), 5)
            .build();
        resolve_top(&advance_until(&s, |s| {
            s.turn.step == Step::BeginningOfCombat && s.stack.len() == 1
        }))
    };
    let s = start(2);
    let overseer = bf(&s, P0, &OVERSEER_OF_VAULT_76);
    let ring = bf(&s, P0, &SOL_RING);
    let left = |s: &GameState| (counters(s, overseer, &quest()), counters(s, ring, &quest()));
    let no = option(&s, P0, 0);
    assert!(no.stack.is_empty());
    assert_eq!(left(&no), (2, 2));

    // The Ring has two of the three: one or two come from the Overseer (the
    // second choice), the rest from the Ring.
    let yes = option(&option(&s, P0, 1), P0, 0);
    assert!(yes.pending.is_none());
    assert_eq!(left(&yes), (1, 0));
    assert_eq!(yes.stack.len(), 1, "when you do");
    let yes = resolve_top(&yes);
    for creature in [overseer, bf(&yes, P0, &GRIZZLY_BEARS)] {
        assert_eq!(plus(&yes, creature), 1);
        assert!(yes.has_keyword(creature, Keyword::Vigilance));
    }
    assert_eq!(plus(&yes, bf(&yes, P1, &HILL_GIANT)), 0);
    assert!(
        start(0).pending.is_none(),
        "with only two, nothing to choose"
    );
}

/// Paladin Danse, Steel Maverick: artifacts and Humans among your creatures
/// then, not later ones (its ruling), nor others.
#[test]
fn paladin_danse_protects_artifacts_and_humans() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                PALADIN_DANSE_STEEL_MAVERICK,
                MEMNITE,
                ARADESH_THE_FOUNDER,
                GRIZZLY_BEARS,
                SOL_RING,
            ],
        )
        .battlefield(P1, &[MEMNITE])
        .hand(P0, &[ORNITHOPTER])
        .build();
    let s = use_ability(&s, P0, &PALADIN_DANSE_STEEL_MAVERICK, "Exile", vec![]).unwrap();
    assert!(
        s.find_on_battlefield(P0, &PALADIN_DANSE_STEEL_MAVERICK)
            .is_none(),
        "the cost"
    );
    let s = resolve_top(&s);
    let has =
        |s: &GameState, p, id: &OracleId| s.has_keyword(bf(s, p, id), Keyword::Indestructible);
    assert!(has(&s, P0, &MEMNITE) && has(&s, P0, &ARADESH_THE_FOUNDER));
    assert!(!has(&s, P0, &GRIZZLY_BEARS) && !has(&s, P0, &SOL_RING) && !has(&s, P1, &MEMNITE));
    let s = resolve_top(&cast(&s, P0, &ORNITHOPTER, vec![], Payment::default()));
    assert!(!has(&s, P0, &ORNITHOPTER));
}

/// Pre-War Formalwear: comes with a small creature from your graveyard,
/// dressed in it.
#[test]
fn pre_war_formalwear_dresses_the_creature_it_returns() {
    let s = Scenario::new()
        .hand(P0, &[PRE_WAR_FORMALWEAR])
        .mana(P0, ManaType::White, 3)
        .graveyard(P0, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PRE_WAR_FORMALWEAR,
        vec![],
        Payment::from_pool(),
    ));
    let angel = GameAction::ChooseTargets {
        player: P0,
        targets: vec![obj(s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap())],
    };
    assert!(apply(&s, angel, &ApplyFlags::NONE).is_err());
    let card = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(card)]));
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert_eq!(pt(&s, bears), (4, 4));
    assert!(s.has_keyword(bears, Keyword::Vigilance));
}

/// Securitron Squadron, its ruling's example: squad paid three times, each of
/// the three tokens ends with four +1/+1 counters, the first one with none.
#[test]
fn securitron_squadron_grows_its_squad() {
    let s = Scenario::new()
        .hand(P0, &[SECURITRON_SQUADRON])
        .mana(P0, ManaType::White, 11)
        .build();
    let card = s.find_in_hand(P0, &SECURITRON_SQUADRON).unwrap();
    let s = resolve_stack(&cast_from(&s, P0, card, vec![], squad_paid(3)).unwrap());
    let mut counts: Vec<u32> = named(&s, P0, "Securitron Squadron")
        .iter()
        .map(|id| plus(&s, *id))
        .collect();
    counts.sort();
    assert_eq!(counts, vec![0, 4, 4, 4]);
}

/// Sentry Bot: {1} less and {E} for each creature attacking you.
#[test]
fn sentry_bot_answers_an_attack() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT, ORNITHOPTER])
        .hand(P0, &[SENTRY_BOT])
        .battlefield(P0, &[PLAINS, PLAINS, PLAINS])
        .build();
    let attackers = [bf(&s, P1, &GRIZZLY_BEARS), bf(&s, P1, &HILL_GIANT)];
    let s = act(&attack(&s, P1, &attackers, P0), GameAction::pass(P1));
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    assert!(try_cast(&s, P0, &SENTRY_BOT, vec![], Payment::tap(&plains[..2])).is_err());
    let s = cast(&s, P0, &SENTRY_BOT, vec![], Payment::tap(&plains));
    let s = resolve_stack(&s);
    assert_eq!(s.player(P0).energy(), 2);

    // On your own turn nothing attacks you.
    let s = Scenario::new()
        .hand(P0, &[SENTRY_BOT])
        .mana(P0, ManaType::White, 5)
        .build();
    let s = resolve_stack(&cast(&s, P0, &SENTRY_BOT, vec![], Payment::from_pool()));
    assert_eq!(
        (s.player(P0).energy(), s.player(P0).mana_pool.total()),
        (0, 0)
    );
}

/// Sentry Bot: {E}{E}{E} at your combat for a counter on each creature.
#[test]
fn sentry_bot_spends_energy_for_the_team() {
    let mut s = Scenario::new()
        .battlefield(P0, &[SENTRY_BOT, GRIZZLY_BEARS])
        .build();
    s.player_mut(P0).set_energy(4);
    let s = resolve_top(&to_combat(&s));
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let bot = bf(&s, P0, &SENTRY_BOT);
    let yes = option(&s, P0, 0);
    assert_eq!(
        (yes.player(P0).energy(), plus(&yes, bears), plus(&yes, bot)),
        (1, 1, 1)
    );
    let no = option(&s, P0, 1);
    assert_eq!((no.player(P0).energy(), plus(&no, bears)), (4, 0));
}

/// Sierra, Nuka's Biggest Fan: one quest counter and Food for the team's
/// hits; each Food sacrificed pumps by the counters.
#[test]
fn sierra_collects_quests_and_food() {
    let s = Scenario::new()
        .battlefield(P0, &[SIERRA_NUKAS_BIGGEST_FAN, GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P0, &[PLAINS, PLAINS])
        .counters(P0, &SIERRA_NUKAS_BIGGEST_FAN, quest(), 1)
        .build();
    let sierra = bf(&s, P0, &SIERRA_NUKAS_BIGGEST_FAN);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = hits(&s, &[bears, bf(&s, P0, &HILL_GIANT)]);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(counters(&s, sierra, &quest()), 2);
    let food = named(&s, P0, "Food");
    assert_eq!(food.len(), 1);
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let i = ability_index(&s, food[0], "gain 3 life");
    let s = activate(&s, P0, food[0], i, vec![], Payment::tap(&plains)).unwrap();
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(bears)]));
    assert_eq!(pt(&s, bears), (4, 4));
    assert_eq!(s.stack.len(), 1, "the Food's own ability is below");
}

/// The Prydwen, Steel Flagship: a Knight for each other nontoken artifact,
/// 4/4 in a turn an artifact entered, 2/2 after.
#[test]
fn the_prydwen_recruits_knights() {
    let token = free_instant(
        "test-token",
        vec![],
        Effect::create_tokens(CardDefinition::artifact_token("Gadget", &[]), 1),
    );
    let s = Scenario::new()
        .hand(P0, &[THE_PRYDWEN_STEEL_FLAGSHIP, SOL_RING])
        .card_in_hand(P0, token)
        .mana(P0, ManaType::White, 7)
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let s = resolve_stack(&cast(
        &s,
        P0,
        &THE_PRYDWEN_STEEL_FLAGSHIP,
        vec![],
        Payment::from_pool(),
    ));
    assert!(named(&s, P0, "Human Knight").is_empty(), "another");
    let s = resolve_stack(&does(&s, P0, "test-token", vec![]));
    assert!(named(&s, P0, "Human Knight").is_empty(), "nontoken");
    let s = resolve_stack(&cast(&s, P0, &SOL_RING, vec![], Payment::from_pool()));
    let knights = named(&s, P0, "Human Knight");
    assert_eq!(knights.len(), 1);
    assert_eq!(pt(&s, knights[0]), (4, 4));
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Upkeep);
    assert_eq!(pt(&s, knights[0]), (2, 2));
}

/// Puts a lore counter on a Saga, for its next chapter.
fn lore() -> CardDefinition {
    free_instant(
        "test-lore",
        vec![TargetSpec::object(ObjectFilter::permanent())],
        Effect::PutCounters {
            on: Objects::Target(0),
            counter: CounterKind::lore(),
            count: Amount::Fixed(1),
        },
    )
}

/// Vault 101: Birthday Party: a Human Soldier and a Food; then an Equipment
/// from your graveyard, attached to a creature you control if you like.
#[test]
fn vault_101_brings_a_soldier_food_and_equipment() {
    let s = Scenario::new()
        .hand(P0, &[VAULT_101_BIRTHDAY_PARTY, HOLY_STRENGTH])
        .card_in_hand(P0, lore())
        .mana(P0, ManaType::White, 4)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .graveyard(P0, &[BONESPLITTER, HILL_GIANT])
        .build();
    let s = resolve_stack(&cast(
        &s,
        P0,
        &VAULT_101_BIRTHDAY_PARTY,
        vec![],
        Payment::from_pool(),
    ));
    let soldier = named(&s, P0, "Human Soldier");
    assert_eq!((soldier.len(), named(&s, P0, "Food").len()), (1, 1));
    let saga = bf(&s, P0, &VAULT_101_BIRTHDAY_PARTY);
    let s = resolve_top(&does(&s, P0, "test-lore", vec![obj(saga)]));
    let splitter = s.find_in_graveyard(P0, &BONESPLITTER).unwrap();
    let giant = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    let pick = |id| GameAction::ChooseObjects {
        player: P0,
        objects: vec![id],
    };
    assert!(apply(&s, pick(giant), &ApplyFlags::NONE).is_err());
    let none = choose(&s, P0, vec![]);
    assert!(none.pending.is_none() && none.stack.is_empty());
    let g = act(&s, pick(splitter));
    let no = option(&g, P0, 0);
    let splitter = bf(&no, P0, &BONESPLITTER);
    assert_eq!(no.object(splitter).unwrap().attached_to, None);
    let yes = choose(&option(&g, P0, 1), P0, soldier.clone());
    assert_eq!(pt(&yes, soldier[0]), (3, 1));
    // An Aura's host is chosen as it enters; there's nothing more to attach.
    let strength = s.find_in_hand(P0, &HOLY_STRENGTH).unwrap();
    let g = choose(&act(&s, pick(strength)), P0, soldier.clone());
    assert!(g.pending.is_none());
    assert_eq!(pt(&g, soldier[0]), (2, 3));
}

/// Vault 101, its ruling: an Aura with nothing to enchant can't be chosen.
#[test]
fn vault_101_doesnt_offer_an_aura_without_a_host() {
    let s = Scenario::new()
        .hand(P0, &[HOLY_STRENGTH])
        .card_in_hand(P0, lore())
        .battlefield(P0, &[VAULT_101_BIRTHDAY_PARTY])
        .build();
    let saga = bf(&s, P0, &VAULT_101_BIRTHDAY_PARTY);
    let s = resolve_top(&does(&s, P0, "test-lore", vec![obj(saga)]));
    let s = if s.pending.is_some() {
        let strength = s.find_in_hand(P0, &HOLY_STRENGTH).unwrap();
        let pick = GameAction::ChooseObjects {
            player: P0,
            objects: vec![strength],
        };
        assert!(apply(&s, pick, &ApplyFlags::NONE).is_err());
        choose(&s, P0, vec![])
    } else {
        s
    };
    assert!(s.find_in_hand(P0, &HOLY_STRENGTH).is_some());
}

/// Vault 13: Dweller's Journey: one permanent of each player's at most, back
/// if the Saga leaves; chapter III returns two of the cards and puts the rest
/// on the bottom of their owners' libraries.
#[test]
fn vault_13_exiles_and_returns_two() {
    let rewind = free_instant(
        "test-rewind",
        vec![TargetSpec::object(ObjectFilter::permanent())],
        Effect::RemoveCounters {
            from: Objects::Target(0),
            counter: CounterKind::lore(),
            count: Amount::Fixed(1),
        },
    );
    let kill = free_instant(
        "test-kill",
        vec![TargetSpec::object(ObjectFilter::permanent())],
        Effect::Destroy(Objects::Target(0)),
    );
    let s = Scenario::new()
        .hand(P0, &[VAULT_13_DWELLERS_JOURNEY])
        .card_in_hand(P0, rewind)
        .card_in_hand(P0, kill)
        .card_in_hand(P0, lore())
        .card_in_hand(P0, lore())
        .card_in_hand(P0, lore())
        .mana(P0, ManaType::White, 4)
        .battlefield(P0, &[GRIZZLY_BEARS, SOL_RING])
        .battlefield(P1, &[HILL_GIANT, SERRA_ANGEL])
        .library(P0, &[PLAINS, PLAINS, PLAINS])
        .library(P1, &[FOREST, FOREST])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &VAULT_13_DWELLERS_JOURNEY,
        vec![],
        Payment::from_pool(),
    ));
    let saga = bf(&s, P0, &VAULT_13_DWELLERS_JOURNEY);
    let bears = obj(bf(&s, P0, &GRIZZLY_BEARS));
    let giant = obj(bf(&s, P1, &HILL_GIANT));
    let angel = obj(bf(&s, P1, &SERRA_ANGEL));
    let aim = |s: &GameState, targets| {
        apply(
            s,
            GameAction::ChooseTargets {
                player: P0,
                targets,
            },
            &ApplyFlags::NONE,
        )
    };
    assert!(aim(&s, vec![giant, angel]).is_err());
    assert!(aim(&s, vec![obj(saga)]).is_err(), "other");
    assert!(aim(&s, vec![]).is_ok());
    let s = resolve_top(&aim(&s, vec![bears, giant]).unwrap());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    let back = does(&s, P0, "test-kill", vec![obj(saga)]);
    assert!(back.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(back.find_on_battlefield(P1, &HILL_GIANT).is_some());

    // Chapter I again, for a third card.
    let s = does(&s, P0, "test-rewind", vec![obj(saga)]);
    let s = does(&s, P0, "test-lore", vec![obj(saga)]);
    let s = resolve_top(&aim(&s, vec![angel]).unwrap());
    let two = resolve_top(&does(&s, P0, "test-lore", vec![obj(saga)]));
    assert_eq!(two.player(P0).life, 22);
    let two = keep_all(&two);
    let three = resolve_top(&does(&two, P0, "test-lore", vec![obj(saga)]));
    let picks = vec![exiled(&three, &GRIZZLY_BEARS), exiled(&three, &SERRA_ANGEL)];
    let s = choose(&three, P0, picks);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(
        s.find_on_battlefield(P1, &SERRA_ANGEL).is_some(),
        "its owner's"
    );
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    let bottom = *s.player(P1).library.last().unwrap();
    assert_eq!(s.object(bottom).unwrap().card.name, "Hill Giant");
    assert!(
        s.find_on_battlefield(P0, &VAULT_13_DWELLERS_JOURNEY)
            .is_none()
    );
}

/// Vault 75: Middle School: everyone's creatures with power 4 or greater go,
/// then a counter on each of yours, twice.
#[test]
fn vault_75_expels_the_big_and_grows_the_small() {
    let s = Scenario::new()
        .hand(P0, &[VAULT_75_MIDDLE_SCHOOL])
        .card_in_hand(P0, lore())
        .card_in_hand(P0, lore())
        .mana(P0, ManaType::White, 4)
        .battlefield(P0, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .battlefield(P1, &[HILL_GIANT, SERRA_ANGEL])
        .build();
    let s = resolve_stack(&cast(
        &s,
        P0,
        &VAULT_75_MIDDLE_SCHOOL,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_none());
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    let saga = bf(&s, P0, &VAULT_75_MIDDLE_SCHOOL);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_stack(&does(&s, P0, "test-lore", vec![obj(saga)]));
    assert_eq!(plus(&s, bears), 1);
    let s = resolve_stack(&does(&s, P0, "test-lore", vec![obj(saga)]));
    assert_eq!(plus(&s, bears), 2);
    assert_eq!(plus(&s, bf(&s, P1, &HILL_GIANT)), 0);
}

/// Yes Man, Personal Securitron: whoever gives it away draws two; as it
/// leaves, its owner gets a tapped Soldier for each quest counter.
#[test]
fn yes_man_is_given_away_and_pays_his_owner() {
    let kill = || {
        free_instant(
            "test-kill",
            vec![TargetSpec::creature()],
            Effect::Destroy(Objects::Target(0)),
        )
    };
    let s = Scenario::new()
        .battlefield(P0, &[YES_MAN_PERSONAL_SECURITRON])
        .counters(P0, &YES_MAN_PERSONAL_SECURITRON, quest(), 1)
        .card_in_hand(P0, kill())
        .unknown_library(P0, 4)
        .unknown_library(P1, 4)
        .build();
    let yes_man = bf(&s, P0, &YES_MAN_PERSONAL_SECURITRON);
    let give = |s: &GameState, by: PlayerId, to: PlayerId| {
        use_ability(
            s,
            by,
            &YES_MAN_PERSONAL_SECURITRON,
            "gains control",
            vec![Target::Player(to)],
        )
    };
    assert!(give(&s, P0, P0).is_err());
    let given = give(&s, P0, P1).unwrap();
    // Its ruling: gone before the ability resolves, no cards.
    let gone = resolve_stack(&does(&given, P0, "test-kill", vec![obj(yes_man)]));
    assert_eq!(gone.player(P0).hand.len(), 0);
    assert_eq!(named(&gone, P0, "Soldier").len(), 1);

    let s = resolve_top(&given);
    assert_eq!(s.object(yes_man).unwrap().controller, P1);
    assert_eq!(
        (s.stack.len(), s.player(P0).hand.len()),
        (1, 1),
        "when they do"
    );
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 3);
    assert_eq!(counters(&s, yes_man, &quest()), 2);
    assert!(
        give(&act(&s, GameAction::pass(P0)), P1, P0).is_err(),
        "not P1's turn"
    );
    let s = resolve_stack(&does(&s, P0, "test-kill", vec![obj(yes_man)]));
    let soldiers = named(&s, P0, "Soldier");
    assert_eq!((soldiers.len(), named(&s, P1, "Soldier").len()), (2, 0));
    assert!(s.object(soldiers[0]).unwrap().tapped);
}

/// All these attack this planeswalker.
fn attack_planeswalker(
    s: &GameState,
    player: PlayerId,
    attackers: &[ObjectId],
    at: ObjectId,
) -> GameState {
    let attackers = attackers
        .iter()
        .map(|a| AttackDeclaration {
            attacker: *a,
            target: AttackTarget::Planeswalker(at),
        })
        .collect();
    act(s, GameAction::declare_attackers(player, attackers).build())
}

/// Aradesh, the Founder: the creature that enlisted needn't be Aradesh, and
/// it alone gains double strike.
#[test]
fn aradesh_rewards_another_creature_that_enlisted() {
    let recruiter = CardDefinition::creature_token("Recruiter", &[], &["Human"], 1, 1)
        .with_ability(Ability::enlist());
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ARADESH_THE_FOUNDER, HILL_GIANT])
        .permanent(P0, recruiter)
        .unknown_library(P0, 3)
        .build();
    let recruiter = named(&s, P0, "Recruiter")[0];
    let giant = bf(&s, P0, &HILL_GIANT);
    let s = attack_enlisting(&s, P0, &[recruiter], &[(recruiter, giant)], P1);
    let s = resolve_stack(&s);
    assert_eq!(s.power(recruiter), Some(4));
    assert!(s.has_keyword(recruiter, Keyword::DoubleStrike));
    let aradesh = bf(&s, P0, &ARADESH_THE_FOUNDER);
    assert!(!s.has_keyword(aradesh, Keyword::DoubleStrike));
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Automated Assembly Line and Sierra: damage to a planeswalker isn't damage
/// to a player.
#[test]
fn damage_to_a_planeswalker_isnt_damage_to_a_player() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[AUTOMATED_ASSEMBLY_LINE, SIERRA_NUKAS_BIGGEST_FAN, MEMNITE],
        )
        .permanent(P1, test_jace())
        .build();
    let jace = named(&s, P1, "Test Jace")[0];
    let memnite = bf(&s, P0, &MEMNITE);
    let s = attack_planeswalker(&to_declare_attackers(&s), P0, &[memnite], jace);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    let loyalty = CounterKind::Loyalty;
    assert_eq!(counters(&s, jace, &loyalty), 2);
    assert_eq!(s.player(P0).energy(), 0);
    let sierra = bf(&s, P0, &SIERRA_NUKAS_BIGGEST_FAN);
    assert_eq!(counters(&s, sierra, &quest()), 0);
}

/// Battle of Hoover Dam: NCR is for your own end step, Legion for your own
/// creatures.
#[test]
fn battle_of_hoover_dam_is_about_you() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .add_to_hoover_dam(1);
    let theirs = bf(&s, P1, &GRIZZLY_BEARS);
    let s = does(&s, P0, "test-kill", vec![obj(theirs)]);
    assert!(s.stack.is_empty() && s.pending.is_none());

    let s = Scenario::new()
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .add_to_hoover_dam(0);
    let mine = |s: &GameState| matches!(s.pending, Some(Decision::TriggerTargets { .. }));
    let s = advance_until(&s, mine);
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(bears)]));
    let ornithopter = bf(&s, P0, &ORNITHOPTER);
    let s = does(&s, P0, "test-kill", vec![obj(ornithopter)]);
    let s = advance_until(&s, |s| mine(s) || s.turn.number == 3);
    assert_eq!(s.turn.number, 3, "not at the opponent's end step");
}

trait HooverDam {
    fn add_to_hoover_dam(self, choice: usize) -> GameState;
}

impl HooverDam for Scenario {
    fn add_to_hoover_dam(self, choice: usize) -> GameState {
        self.add_to(&hoover_dam(choice))
    }
}

/// Brotherhood Outcast: mana value 3 or less; its ruling, an Aura with
/// nothing to enchant stays where it is.
#[test]
fn brotherhood_outcast_leaves_what_it_cant_return() {
    let aura = CardDefinition::aura(
        OracleId::new("test-aura"),
        "Artifact Aura",
        "{1}",
        ObjectFilter::permanent().with_type(CardType::Artifact),
    );
    let heavy =
        CardDefinition::equipment(OracleId::new("test-heavy"), "Heavy Equipment", "{4}", "{1}");
    let s = Scenario::new()
        .hand(P0, &[BROTHERHOOD_OUTCAST])
        .mana(P0, ManaType::White, 3)
        .card_in_graveyard(P0, aura)
        .card_in_graveyard(P0, heavy)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BROTHERHOOD_OUTCAST,
        vec![],
        Payment::from_pool(),
    ));
    let s = option(&s, P0, 0);
    let card = |id| s.find_in_graveyard(P0, &OracleId::new(id)).unwrap();
    let heavy = GameAction::ChooseTargets {
        player: P0,
        targets: vec![obj(card("test-heavy"))],
    };
    assert!(apply(&s, heavy, &ApplyFlags::NONE).is_err());
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(card("test-aura"))]));
    assert!(s.pending.is_none());
    assert!(
        s.find_in_graveyard(P0, &OracleId::new("test-aura"))
            .is_some()
    );
}

/// Codsworth, Handy Helper: with a commander, ward {2}: its opponent's spell
/// is countered unless they pay.
#[test]
fn codsworth_wards_commanders() {
    let start = |codsworth: CardDefinition| {
        Scenario::new()
            .permanent(P0, codsworth)
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[HILL_GIANT])
            .active_player(P1)
            .card_in_hand(
                P1,
                free_instant(
                    "test-kill",
                    vec![TargetSpec::creature()],
                    Effect::Destroy(Objects::Target(0)),
                ),
            )
            .build()
    };
    let aim = |s: &GameState, id| {
        cast(
            s,
            P1,
            &OracleId::new("test-kill"),
            vec![obj(id)],
            Payment::default(),
        )
    };
    let s = start(with_commanders(&CODSWORTH_HANDY_HELPER));
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let warded = aim(&s, bears);
    assert_eq!(warded.stack.len(), 2);
    let warded = pay(&resolve_top(&warded), P1, None);
    assert!(warded.stack.is_empty());
    assert!(warded.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(aim(&s, bf(&s, P1, &HILL_GIANT)).stack.len(), 1, "yours");
    // Without a commander, nothing has ward.
    let s = start(registry::card(&CODSWORTH_HANDY_HELPER).unwrap());
    assert_eq!(aim(&s, bf(&s, P0, &GRIZZLY_BEARS)).stack.len(), 1);
}

/// Codsworth, its rulings: what can't legally be attached doesn't move, and
/// with an illegal target nothing happens.
#[test]
fn codsworth_leaves_what_cant_be_attached() {
    let s = Scenario::new()
        .battlefield(P0, &[CODSWORTH_HANDY_HELPER, GRIZZLY_BEARS, FOREST])
        .attached(P0, &WILD_GROWTH, P0, &FOREST)
        .card_in_hand(
            P0,
            free_instant(
                "test-kill",
                vec![TargetSpec::creature()],
                Effect::Destroy(Objects::Target(0)),
            ),
        )
        .build();
    let growth = bf(&s, P0, &WILD_GROWTH);
    let forest = bf(&s, P0, &FOREST);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let attach = use_ability(
        &s,
        P0,
        &CODSWORTH_HANDY_HELPER,
        "Attach",
        vec![obj(growth), obj(bears)],
    )
    .unwrap();
    let on = |s: &GameState| s.object(growth).unwrap().attached_to;
    assert_eq!(on(&resolve_top(&attach)), Some(forest), "enchant land");
    let gone = does(&attach, P0, "test-kill", vec![obj(bears)]);
    assert_eq!(on(&resolve_top(&gone)), Some(forest));
}

/// Commander Sofia Daguerre: "that permanent's controller creates a Junk"
/// whether or not the permanent was destroyed.
#[test]
fn commander_sofia_daguerre_gives_junk_for_an_indestructible_legend() {
    let legend = CardDefinition::creature_token("Colossus", &[], &["Golem"], 9, 9)
        .legendary()
        .with_keywords(&[Keyword::Indestructible]);
    let s = Scenario::new()
        .hand(P0, &[COMMANDER_SOFIA_DAGUERRE])
        .mana(P0, ManaType::White, 4)
        .permanent(P1, legend)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &COMMANDER_SOFIA_DAGUERRE,
        vec![],
        Payment::from_pool(),
    ));
    let colossus = named(&s, P1, "Colossus")[0];
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(colossus)]));
    assert_eq!(named(&s, P1, "Colossus").len(), 1);
    assert_eq!(named(&s, P1, "Junk").len(), 1);
}

/// Overencumbered: "enchanted opponent" as it last was, if the Aura left
/// before its first ability resolves (608.2h).
#[test]
fn overencumbered_burdens_the_opponent_even_once_gone() {
    let s = Scenario::new()
        .hand(P0, &[OVERENCUMBERED])
        .card_in_hand(
            P0,
            free_instant(
                "test-kill",
                vec![TargetSpec::object(ObjectFilter::permanent())],
                Effect::Destroy(Objects::Target(0)),
            ),
        )
        .mana(P0, ManaType::White, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &OVERENCUMBERED,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let aura = bf(&s, P0, &OVERENCUMBERED);
    let s = resolve_top(&does(&s, P0, "test-kill", vec![obj(aura)]));
    for token in ["Clue", "Food", "Junk"] {
        assert_eq!(named(&s, P1, token).len(), 1);
    }
}

/// Rule 611.2c: no creature attacks, one that came after the choice neither;
/// rule 118.5: without artifacts, the payment is {0}, still theirs to make.
#[test]
fn overencumbered_stops_later_creatures_and_asks_for_nothing() {
    let arrives = free_instant(
        "test-token",
        vec![],
        Effect::create_tokens(
            CardDefinition::creature_token("Runner", &[], &[], 1, 1)
                .with_keywords(&[Keyword::Haste]),
            1,
        ),
    );
    let sweep = free_instant(
        "test-sweep",
        vec![],
        Effect::Destroy(Objects::Matching(
            ObjectFilter::permanent().with_type(CardType::Artifact),
        )),
    );
    let s = Scenario::new()
        .card_in_hand(P1, arrives)
        .card_in_hand(P1, sweep)
        .add_to(&overencumbered());
    let declined = pay(&resolve_top(&s), P1, None);
    let s2 = does(&declined, P1, "test-token", vec![]);
    let runner = named(&s2, P1, "Runner")[0];
    assert!(
        !queries::attack_options(&s2, P1)
            .iter()
            .any(|a| a.attacker == runner)
    );
    let s2 = advance_until(&s2, |s| {
        s.pending.is_some() || s.turn.step == Step::PostcombatMain
    });
    assert!(
        !matches!(s2.pending, Some(Decision::DeclareAttackers { .. }))
            || try_declare_attack(&s2, P1, &[runner], P0).is_err()
    );

    let s = resolve_top(&does(&s, P1, "test-sweep", vec![]));
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let paid = to_declare_attackers(&pay(&s, P1, Some(Payment::default())));
    assert!(try_declare_attack(&paid, P1, &[bears], P0).is_ok());
}

/// Pre-War Formalwear: gone before its ability resolves, the creature still
/// comes back.
#[test]
fn pre_war_formalwear_gone_still_returns_the_creature() {
    let s = Scenario::new()
        .hand(P0, &[PRE_WAR_FORMALWEAR])
        .card_in_hand(
            P0,
            free_instant(
                "test-kill",
                vec![TargetSpec::object(ObjectFilter::permanent())],
                Effect::Destroy(Objects::Target(0)),
            ),
        )
        .mana(P0, ManaType::White, 3)
        .graveyard(P0, &[GRIZZLY_BEARS])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PRE_WAR_FORMALWEAR,
        vec![],
        Payment::from_pool(),
    ));
    let s = if s.pending.is_some() {
        let card = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
        choose_targets(&s, P0, vec![obj(card)])
    } else {
        s
    };
    let wear = bf(&s, P0, &PRE_WAR_FORMALWEAR);
    let s = resolve_top(&does(&s, P0, "test-kill", vec![obj(wear)]));
    assert_eq!(pt(&s, bf(&s, P0, &GRIZZLY_BEARS)), (2, 2));
}

/// Sentry Bot: a creature attacking your planeswalker isn't attacking you.
#[test]
fn sentry_bot_ignores_attacks_on_a_planeswalker() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .permanent(P0, test_jace())
        .hand(P0, &[SENTRY_BOT])
        .battlefield(P0, &[PLAINS, PLAINS, PLAINS, PLAINS, PLAINS])
        .build();
    let jace = named(&s, P0, "Test Jace")[0];
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = attack_planeswalker(&s, P1, &[bears], jace);
    let s = act(&s, GameAction::pass(P1));
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    assert!(try_cast(&s, P0, &SENTRY_BOT, vec![], Payment::tap(&plains[..4])).is_err());
    let s = resolve_stack(&cast(&s, P0, &SENTRY_BOT, vec![], Payment::tap(&plains)));
    assert_eq!(s.player(P0).energy(), 0);
}

/// Sierra: the quest counters she last had, if she's gone (608.2h); a Food
/// sacrificed by anyone else doesn't count.
#[test]
fn sierra_is_remembered_by_her_quests() {
    let kill = free_instant(
        "test-kill",
        vec![TargetSpec::creature()],
        Effect::Destroy(Objects::Target(0)),
    );
    let feast = free_instant(
        "test-feast",
        vec![TargetSpec::player()],
        Effect::PlayerSacrifices {
            player: PlayerRef::Target(0),
            filter: ObjectFilter::permanent().subtype("Food"),
            count: Amount::Fixed(1),
        },
    );
    let food = || CardDefinition::artifact_token("Food", &["Food"]);
    let s = Scenario::new()
        .battlefield(P0, &[SIERRA_NUKAS_BIGGEST_FAN, GRIZZLY_BEARS])
        .counters(P0, &SIERRA_NUKAS_BIGGEST_FAN, quest(), 3)
        .permanent(P0, food())
        .permanent(P1, food())
        .card_in_hand(P0, kill)
        .card_in_hand(P0, feast)
        .build();
    let theirs = does(&s, P0, "test-feast", vec![Target::Player(P1)]);
    assert!(named(&theirs, P1, "Food").is_empty());
    assert!(theirs.stack.is_empty() && theirs.pending.is_none());
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let sierra = bf(&s, P0, &SIERRA_NUKAS_BIGGEST_FAN);
    let s = does(&s, P0, "test-feast", vec![Target::Player(P0)]);
    let s = choose_targets(&s, P0, vec![obj(bears)]);
    let s = resolve_top(&does(&s, P0, "test-kill", vec![obj(sierra)]));
    assert_eq!(pt(&s, bears), (5, 5));
}

/// Vault 101: the Equipment goes to a creature you control only; with none,
/// there's no choice.
#[test]
fn vault_101_equips_only_your_creatures() {
    let start = |mine: &[OracleId]| {
        let s = Scenario::new()
            .hand(P0, &[BONESPLITTER])
            .card_in_hand(P0, lore())
            .battlefield(P0, &[VAULT_101_BIRTHDAY_PARTY])
            .battlefield(P0, mine)
            .battlefield(P1, &[HILL_GIANT])
            .build();
        let saga = bf(&s, P0, &VAULT_101_BIRTHDAY_PARTY);
        let s = resolve_top(&does(&s, P0, "test-lore", vec![obj(saga)]));
        let splitter = s.find_in_hand(P0, &BONESPLITTER).unwrap();
        choose(&s, P0, vec![splitter])
    };
    let s = start(&[]);
    assert!(s.pending.is_none());
    assert!(s.find_on_battlefield(P0, &BONESPLITTER).is_some());
    let s = option(&start(&[GRIZZLY_BEARS, ORNITHOPTER]), P0, 1);
    let theirs = GameAction::ChooseObjects {
        player: P0,
        objects: vec![bf(&s, P1, &HILL_GIANT)],
    };
    assert!(apply(&s, theirs, &ApplyFlags::NONE).is_err());
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert_eq!(pt(&choose(&s, P0, vec![bears]), bears), (4, 2));
}

/// Vault 13, its ruling: gone before chapter I resolves, it exiles nothing.
/// With only two cards exiled, both come back, each to its owner.
#[test]
fn vault_13_gone_early_or_with_only_two_cards() {
    let kill = free_instant(
        "test-kill",
        vec![TargetSpec::object(ObjectFilter::permanent())],
        Effect::Destroy(Objects::Target(0)),
    );
    let s = Scenario::new()
        .hand(P0, &[VAULT_13_DWELLERS_JOURNEY])
        .card_in_hand(P0, kill)
        .card_in_hand(P0, lore())
        .card_in_hand(P0, lore())
        .mana(P0, ManaType::White, 4)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P1, &PACIFISM, P0, &GRIZZLY_BEARS)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &VAULT_13_DWELLERS_JOURNEY,
        vec![],
        Payment::from_pool(),
    ));
    let saga = bf(&s, P0, &VAULT_13_DWELLERS_JOURNEY);
    let targets = vec![obj(bf(&s, P0, &GRIZZLY_BEARS)), obj(bf(&s, P1, &PACIFISM))];
    let s = choose_targets(&s, P0, targets);
    let gone = resolve_top(&does(&s, P0, "test-kill", vec![obj(saga)]));
    assert!(gone.exile.is_empty());
    assert!(gone.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());

    let s = resolve_top(&s);
    assert_eq!(s.exile.len(), 2);
    let s = resolve_stack(&does(&s, P0, "test-lore", vec![obj(saga)]));
    let s = if s.pending.is_some() { keep_all(&s) } else { s };
    let s = resolve_top(&does(&s, P0, "test-lore", vec![obj(saga)]));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.player(P0).library.is_empty() && s.player(P1).library.is_empty());
    // Rule 303.4g: entering with the Bears, the Aura has nothing to enchant
    // and stays in exile; it comes back as the Saga leaves, sacrificed.
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let pacifism = bf(&s, P1, &PACIFISM);
    assert_eq!(s.object(pacifism).unwrap().attached_to, Some(bears));
}

/// Yes Man, its ruling: if he isn't there as the ability resolves (he left
/// and came back as another object, 400.7), no control and no cards.
#[test]
fn yes_man_gone_and_back_gives_nothing() {
    let s = Scenario::new()
        .battlefield(P0, &[YES_MAN_PERSONAL_SECURITRON])
        .hand(P0, &[CLOUDSHIFT])
        .mana(P0, ManaType::White, 1)
        .unknown_library(P0, 4)
        .build();
    let s = use_ability(
        &s,
        P0,
        &YES_MAN_PERSONAL_SECURITRON,
        "gains control",
        vec![Target::Player(P1)],
    )
    .unwrap();
    let yes_man = bf(&s, P0, &YES_MAN_PERSONAL_SECURITRON);
    let s = cast(
        &s,
        P0,
        &CLOUDSHIFT,
        vec![obj(yes_man)],
        Payment::from_pool(),
    );
    let s = resolve_stack(&s);
    assert!(
        s.find_on_battlefield(P0, &YES_MAN_PERSONAL_SECURITRON)
            .is_some()
    );
    assert_eq!(s.player(P0).hand.len(), 0);
}

/// Yes Man, Personal Securitron: an opponent who took control of him in
/// response doesn't gain it as the ability resolves (603.12): no cards.
#[test]
fn yes_man_already_theirs_gives_nothing() {
    let steal = free_instant(
        "test-steal",
        vec![TargetSpec::creature()],
        Effect::GainControl {
            what: Objects::Target(0),
            player: PlayerRef::Controller,
            until_end_of_turn: false,
        },
    );
    let s = Scenario::new()
        .battlefield(P0, &[YES_MAN_PERSONAL_SECURITRON])
        .card_in_hand(P1, steal)
        .unknown_library(P0, 4)
        .build();
    let yes_man = bf(&s, P0, &YES_MAN_PERSONAL_SECURITRON);
    let s = use_ability(
        &s,
        P0,
        &YES_MAN_PERSONAL_SECURITRON,
        "gains control",
        vec![Target::Player(P1)],
    )
    .unwrap();
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_top(&does(&s, P1, "test-steal", vec![obj(yes_man)]));
    assert_eq!(s.object(yes_man).unwrap().controller, P1);
    let s = resolve_stack(&s);
    assert_eq!(s.object(yes_man).unwrap().controller, P1);
    assert_eq!(s.player(P0).hand.len(), 0);
    assert_eq!(counters(&s, yes_man, &quest()), 0);
}

/// Rules 701.3a-b, 702.16c: an Aura isn't moved onto a creature with protection
/// from it (Codsworth's ruling).
#[test]
fn attach_respects_protection() {
    let s = Scenario::new()
        .battlefield(P0, &[CODSWORTH_HANDY_HELPER, WHITE_KNIGHT, HILL_GIANT])
        .attached(P0, &UNHOLY_STRENGTH, P0, &HILL_GIANT)
        .card_in_hand(
            P0,
            free_instant(
                "test-kill",
                vec![TargetSpec::creature()],
                Effect::Destroy(Objects::Target(0)),
            ),
        )
        .build();
    let strength = bf(&s, P0, &UNHOLY_STRENGTH);
    let giant = bf(&s, P0, &HILL_GIANT);
    let knight = bf(&s, P0, &WHITE_KNIGHT);
    let attach = use_ability(
        &s,
        P0,
        &CODSWORTH_HANDY_HELPER,
        "Attach",
        vec![obj(strength), obj(knight)],
    )
    .unwrap();
    let on = |s: &GameState| s.object(strength).unwrap().attached_to;
    assert_eq!(on(&resolve_top(&attach)), Some(giant), "protection");
    let gone = does(&attach, P0, "test-kill", vec![obj(knight)]);
    assert_eq!(on(&resolve_top(&gone)), Some(giant));
}

/// Rule 111.1: tokens one instruction creates enter at the same time.
#[test]
fn tokens_of_one_instruction_enter_together() {
    let watcher = || {
        CardDefinition::enchantment(OracleId::new("test-watcher"), "Watcher", "{0}").with_ability(
            Ability::triggered(
                Trigger::OneOrMore(EventFilter::enters(
                    ObjectFilter::permanent().with_type(CardType::Artifact),
                )),
                vec![],
                Effect::gain_life(1),
            ),
        )
    };
    let s = Scenario::new()
        .hand(P0, &[OVERENCUMBERED])
        .permanent(P1, watcher())
        .mana(P0, ManaType::White, 2)
        .build();
    let s = cast(
        &s,
        P0,
        &OVERENCUMBERED,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.stack.len(), 1);
}
