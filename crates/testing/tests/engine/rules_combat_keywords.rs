//! Keyword abilities about attacking and blocking (rule 702): exalted,
//! renown, bloodthirst, rampage, mobilize, decayed, skulk.

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

fn attack_with(s: &GameState, attackers: &[ObjectId]) -> GameState {
    let s = advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    attack(&s, P0, attackers, P1)
}

/// Resolves every ability on the stack.
fn resolve_all(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    s
}

// ----- Battle cry (rule 702.91) -----------------------------------------------

/// A 1/1 with `n` instances of battle cry.
fn battle_crier(n: usize) -> CardDefinition {
    let mut card = CardDefinition::creature(
        OracleId::new("test-battle-crier"),
        "Test Battle Crier",
        "{1}{R}",
        &["Goblin"],
        1,
        1,
    );
    for _ in 0..n {
        card = card.with_ability(Ability::battle_cry());
    }
    card
}

/// Rules 702.91 / 702.91a: each other attacking creature gets +1/+0, not the one with
/// battle cry, and not a creature that isn't attacking. Rule 702.91b: each
/// instance triggers separately.
#[test]
fn battle_cry_pumps_each_other_attacker_per_instance() {
    let s = Scenario::new()
        .permanent(P0, battle_crier(2))
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS])
        .build();
    let crier = s
        .find_on_battlefield_named(P0, "Test Battle Crier")
        .unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = attack_with(&s, &[crier, bear]);
    assert_eq!(s.stack.len(), 2, "one trigger per instance");
    let s = resolve_all(&s);
    assert_eq!(s.power(bear), Some(4));
    assert_eq!(s.toughness(bear), Some(2));
    assert_eq!(s.power(crier), Some(1), "not itself");
    assert_eq!(
        s.power(lions),
        Some(2),
        "not a creature that isn't attacking"
    );
}

// ----- Annihilator (rule 702.86) ----------------------------------------------

/// Rules 702.86a-b: "whenever this creature attacks, defending player
/// sacrifices N permanents of their choice"; each instance triggers
/// separately.
#[test]
fn rule_702_86_annihilator_makes_the_defending_player_sacrifice() {
    let annihilator = CardDefinition::creature(
        OracleId::new("test-annihilator"),
        "Test Annihilator",
        "{5}",
        &["Eldrazi"],
        5,
        5,
    )
    .with_ability(Ability::annihilator(2))
    .with_ability(Ability::annihilator(1));
    let s = Scenario::new()
        .permanent(P0, annihilator)
        .battlefield(P1, &[BEAR_CUB, SAVANNAH_LIONS, FOREST, PLAINS])
        .build();
    let attacker = s.find_on_battlefield_named(P0, "Test Annihilator").unwrap();
    let s = attack_with(&s, &[attacker]);
    assert_eq!(s.stack.len(), 2, "one trigger per instance");
    // The instance put on the stack last (annihilator 1) resolves first.
    let s = resolve_top(&s);
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let s = choose(&s, P1, vec![forest]);
    let s = resolve_top(&s);
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let plains = s.find_on_battlefield(P1, &PLAINS).unwrap();
    let s = choose(&s, P1, vec![bear, plains]);
    assert_eq!(s.permanents_controlled_by(P1).len(), 1);
    assert!(s.find_on_battlefield(P1, &SAVANNAH_LIONS).is_some());
}

// ----- Exalted (rule 702.83) --------------------------------------------------

/// Rules 702.83 / 702.83a-b, 603.2: a creature attacking alone gets +1/+1 for each instance
/// of exalted among permanents its controller controls, each triggering
/// separately.
#[test]
fn exalted_instances_each_pump_a_lone_attacker() {
    let s = Scenario::new()
        .battlefield(P0, &[AVEN_SQUIRE, CATHEDRAL_OF_WAR, BEAR_CUB])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = attack_with(&s, &[bear]);
    assert_eq!(s.stack.len(), 2, "one trigger per instance");
    let s = resolve_all(&s);
    assert_eq!(s.power(bear), Some(4));
    assert_eq!(s.toughness(bear), Some(4));
}

/// Rule 702.83a: two attackers aren't attacking alone.
#[test]
fn exalted_ignores_a_group_attack() {
    let s = Scenario::new()
        .battlefield(P0, &[AVEN_SQUIRE, BEAR_CUB, SAVANNAH_LIONS])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = attack_with(&s, &[bear, lions]);
    assert!(s.stack.is_empty());
}

/// Rule 702.83a: an opponent's exalted doesn't see your attack.
#[test]
fn exalted_sees_only_its_controllers_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[AVEN_SQUIRE])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = attack_with(&s, &[bear]);
    assert!(s.stack.is_empty());
}

/// Rule 603.2: granted instances trigger too, each separately.
#[test]
fn granted_exalted_triggers_separately() {
    let s = Scenario::new()
        .battlefield(P0, &[SUBLIME_ARCHANGEL, BEAR_CUB, SAVANNAH_LIONS])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    // The Archangel's own exalted, and the one it gives each other creature.
    let s = attack_with(&s, &[bear]);
    assert_eq!(s.stack.len(), 3);
    let s = resolve_all(&s);
    assert_eq!(s.power(bear), Some(5));
}

// ----- Bloodthirst (rule 702.54) ----------------------------------------------

/// Bolts `target` with P0's Lightning Bolt and resolves it.
fn bolt(s: &GameState, target: Target) -> GameState {
    resolve_top(&cast(
        s,
        P0,
        &LIGHTNING_BOLT,
        vec![target],
        Payment::from_pool(),
    ))
}

/// Casts `card` from P0's hand with the pool and resolves it; returns the
/// permanent's +1/+1 counters.
fn cast_counters(s: &GameState, card: &OracleId) -> u32 {
    let s = resolve_top(&cast(s, P0, card, vec![], Payment::from_pool()));
    let id = s.find_on_battlefield(P0, card).unwrap();
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn bloodthirst_position(extra: &[OracleId]) -> GameState {
    let mut hand = vec![LIGHTNING_BOLT];
    hand.extend_from_slice(extra);
    Scenario::new()
        .hand(P0, &hand)
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Black, 5)
        .build()
}

/// Rule 702.54a: with an opponent dealt damage this turn, the permanent
/// enters with N +1/+1 counters; without, it enters with none.
#[test]
fn bloodthirst_needs_an_opponent_dealt_damage() {
    let s = bloodthirst_position(&[DUSKHUNTER_BAT]);
    assert_eq!(cast_counters(&s, &DUSKHUNTER_BAT), 0);
    let s = bolt(&s, Target::Player(P1));
    assert_eq!(cast_counters(&s, &DUSKHUNTER_BAT), 1);
}

/// Rule 702.54a: damage to you or to a creature isn't damage to an
/// opponent.
#[test]
fn bloodthirst_ignores_other_damage() {
    let s = bloodthirst_position(&[DUSKHUNTER_BAT]);
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s1 = bolt(&s, Target::Player(P0));
    assert_eq!(cast_counters(&s1, &DUSKHUNTER_BAT), 0);
    let s2 = bolt(&s, Target::Object(bear));
    assert_eq!(cast_counters(&s2, &DUSKHUNTER_BAT), 0);
}

/// Rule 702.54c: a spell that gains bloodthirst ("it gains bloodthirst 3")
/// becomes a permanent with both instances, each applying separately.
#[test]
fn bloodthirst_instances_apply_separately() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT, BLOODRAGE_VAMPIRE])
        .battlefield(P0, &[BLOODLORD_OF_VAASGOTH])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = bolt(&s, Target::Player(P1));
    let s = cast(&s, P0, &BLOODRAGE_VAMPIRE, vec![], Payment::from_pool());
    // The Bloodlord's cast trigger resolves first, then the spell.
    let s = resolve_top(&resolve_top(&s));
    let vampire = s.find_on_battlefield(P0, &BLOODRAGE_VAMPIRE).unwrap();
    let counters = s
        .object(vampire)
        .unwrap()
        .counter(&CounterKind::PlusOnePlusOne);
    assert_eq!(counters, 4, "bloodthirst 1 and the gained bloodthirst 3");
}

// ----- Rampage (rule 702.23) --------------------------------------------------

/// Wolverine Pack (rampage 2) attacks P1, whose `blockers` all block it;
/// returns the state with the rampage trigger on the stack.
fn rampage_blocked(blockers: &[OracleId]) -> (GameState, ObjectId) {
    let s = Scenario::new()
        .battlefield(P0, &[WOLVERINE_PACK])
        .battlefield(P1, blockers)
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let pack = s.find_on_battlefield(P0, &WOLVERINE_PACK).unwrap();
    let s = attack_with(&s, &[pack]);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let blocks = blockers
        .iter()
        .map(|b| BlockDeclaration {
            blocker: s.find_on_battlefield(P1, b).unwrap(),
            attacker: pack,
        })
        .collect();
    let s = act(&s, GameAction::declare_blockers(P1, blocks).build());
    (s, pack)
}

/// Rule 702.23a: +N/+N for each blocker beyond the first.
#[test]
fn rampage_counts_blockers_beyond_the_first() {
    let (s, pack) = rampage_blocked(&[BEAR_CUB, SAVANNAH_LIONS, SERRA_ANGEL]);
    assert_eq!(s.stack.len(), 1, "one trigger, however many block");
    let s = resolve_top(&s);
    assert_eq!(s.power(pack), Some(6));
    assert_eq!(s.toughness(pack), Some(8));
}

/// Rule 702.23a: a single blocker gives no bonus.
#[test]
fn rampage_with_one_blocker_gives_nothing() {
    let (s, pack) = rampage_blocked(&[BEAR_CUB]);
    let s = resolve_top(&s);
    assert_eq!(s.power(pack), Some(2));
    assert_eq!(s.toughness(pack), Some(4));
}

/// Rule 702.23b: the bonus is counted as the ability resolves: a blocker
/// removed first isn't counted, and fewer than one blocker beyond the first
/// never shrinks the creature.
#[test]
fn rampage_counts_blockers_as_it_resolves() {
    let (s, pack) = rampage_blocked(&[BEAR_CUB, SAVANNAH_LIONS]);
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    // Mana empties between steps.
    let s = Scenario::new().mana(P0, ManaType::Red, 1).add_to(&s);
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(lions)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(s.stack.is_empty());
    assert_eq!(s.power(pack), Some(2));
    assert_eq!(s.toughness(pack), Some(4));
}

// ----- Renown (rule 702.112) --------------------------------------------------

fn hit(s: &GameState, attacker: ObjectId) -> GameState {
    hit_unblocked(s, attacker)
}

/// Rules 702.112 / 702.112a-b: combat damage to a player puts N +1/+1 counters on it
/// and it becomes renowned; renowned, it doesn't trigger again (603.4).
#[test]
fn renown_makes_a_creature_renowned_once() {
    let s = Scenario::new()
        .battlefield(P0, &[KNIGHT_OF_THE_PILGRIMS_ROAD])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let knight = s
        .find_on_battlefield(P0, &KNIGHT_OF_THE_PILGRIMS_ROAD)
        .unwrap();
    assert!(!is_renowned(&s, knight));
    let s = hit(&s, knight);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert!(is_renowned(&s, knight));
    assert_eq!(
        s.object(knight)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
    assert_eq!(s.player(P1).life, 17);
    // P0's next turn: the renowned Knight hits again, and nothing triggers.
    let turn = s.turn.number;
    let s = advance_until(&s, |s| {
        s.turn.number == turn + 2 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = hit(&s, knight);
    assert!(s.stack.is_empty());
    assert_eq!(s.player(P1).life, 13);
    assert!(is_renowned(&s, knight));
}

/// Rule 702.112c: of several renown instances, the first to resolve makes
/// the creature renowned and the rest do nothing (their "if it isn't
/// renowned" is checked again as they resolve, 603.4).
#[test]
fn renown_instances_after_the_first_do_nothing() {
    let twice = CardDefinition::creature(
        OracleId::new("test-renown-twice"),
        "Test Twice Renowned",
        "{2}",
        &["Soldier"],
        2,
        2,
    )
    .with_ability(Ability::renown(1))
    .with_ability(Ability::renown(2));
    let s = Scenario::new().permanent(P0, twice).build();
    let id = s
        .find_on_battlefield_named(P0, "Test Twice Renowned")
        .unwrap();
    let s = hit(&s, id);
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&resolve_top(&s));
    assert!(is_renowned(&s, id));
    let counters = s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne);
    assert!(
        counters == 1 || counters == 2,
        "only one instance: {counters}"
    );
}

/// Rule 702.112a: "whenever a creature you control becomes renowned"
/// triggers on it; "as long as it's renowned" applies from then on.
#[test]
fn becoming_renowned_triggers_and_turns_on_statics() {
    let s = Scenario::new()
        .battlefield(P0, &[VALERON_WARDENS, GOBLIN_GLORY_CHASER])
        .unknown_library(P0, 3)
        .build();
    let goblin = s.find_on_battlefield(P0, &GOBLIN_GLORY_CHASER).unwrap();
    assert!(!s.has_keyword(goblin, Keyword::Menace));
    let s = resolve_top(&hit(&s, goblin));
    assert!(s.has_keyword(goblin, Keyword::Menace));
    // Valeron Wardens' draw trigger.
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 1);
}

// ----- Mobilize (rule 702.181) ------------------------------------------------

fn warriors(s: &GameState) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.card.name == "Warrior Token" && o.card.is_token)
        .map(|o| o.id)
        .collect()
}

/// A 2/2 with mobilize 2 and, beside it, "whenever a creature you control
/// attacks, you gain 1 life".
fn mobilize_position() -> GameState {
    let mobilizer = CardDefinition::creature(
        OracleId::new("test-mobilizer"),
        "Test Mobilizer",
        "{2}",
        &["Soldier"],
        2,
        2,
    )
    .with_ability(Ability::mobilize(2));
    let watcher = CardDefinition::creature(
        OracleId::new("test-attack-watcher"),
        "Test Attack Watcher",
        "{2}",
        &["Soldier"],
        0,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::attacks(ObjectFilter::creature().you_control()),
            vec![],
            Effect::gain_life(1),
        )
        .with_text("Whenever a creature you control attacks, you gain 1 life."),
    );
    Scenario::new()
        .permanent(P0, mobilizer)
        .permanent(P0, watcher)
        .unknown_library(P1, 3)
        .build()
}

/// Rules 702.181 / 702.181a: the tokens are created tapped and attacking (508.4: they
/// never "attacked", so no attack trigger sees them) and deal combat
/// damage like any attacker.
#[test]
fn mobilize_creates_tapped_attacking_warriors() {
    let s = mobilize_position();
    let mobilizer = s.find_on_battlefield_named(P0, "Test Mobilizer").unwrap();
    let s = attack_with(&s, &[mobilizer]);
    // Mobilize and the watcher's trigger for the mobilizer.
    assert_eq!(s.stack.len(), 2);
    let s = resolve_all(&s);
    let tokens = warriors(&s);
    assert_eq!(tokens.len(), 2);
    for t in &tokens {
        let o = s.object(*t).unwrap();
        assert!(o.tapped, "created tapped");
        assert_eq!(o.attacking, Some(AttackTarget::Player(P1)));
        assert_eq!(o.controller, P0);
        assert_eq!(s.power(*t), Some(1));
        assert!(o.card.colors.contains(&Color::Red));
    }
    assert!(s.stack.is_empty(), "the tokens never attacked");
    assert_eq!(s.player(P0).life, 21, "one attack trigger");
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P1).life, 16, "2 + 1 + 1 combat damage");
}

/// Rules 702.181a, 603.7c: at the beginning of the next end step, the
/// tokens it created are sacrificed, and only those.
#[test]
fn mobilize_sacrifices_its_tokens_at_the_next_end_step() {
    let s = mobilize_position();
    let mobilizer = s.find_on_battlefield_named(P0, "Test Mobilizer").unwrap();
    let s = resolve_all(&attack_with(&s, &[mobilizer]));
    assert_eq!(warriors(&s).len(), 2);
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_all(&s);
    assert!(warriors(&s).is_empty(), "both sacrificed");
    assert!(s.object(mobilizer).is_some(), "the mobilizer stays");
    assert!(
        s.find_on_battlefield_named(P0, "Test Attack Watcher")
            .is_some()
    );
}

/// Rule 603.7c: the delayed trigger is about the tokens, so it sacrifices
/// them even when the creature with mobilize is gone.
#[test]
fn mobilize_tokens_go_even_if_the_mobilizer_left() {
    let s = mobilize_position();
    let mobilizer = s.find_on_battlefield_named(P0, "Test Mobilizer").unwrap();
    let s = resolve_all(&attack_with(&s, &[mobilizer]));
    let destroy = CardDefinition::instant(
        OracleId::new("test-mobilize-destroy"),
        "Test Destroy",
        "{0}",
    )
    .spell(
        vec![TargetSpec::creature()],
        Effect::Destroy(Objects::Target(0)),
    );
    let s = Scenario::new().card_in_hand(P0, destroy).add_to(&s);
    let card = s.player(P0).hand[0];
    let s = act(
        &s,
        GameAction::cast(P0, card)
            .targets(vec![Target::Object(mobilizer)])
            .build(),
    );
    let s = resolve_top(&s);
    assert!(s.object(mobilizer).is_none());
    assert_eq!(warriors(&s).len(), 2);
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_all(&s);
    assert!(warriors(&s).is_empty());
}

/// Rules 702.181a, 608.2h: "Mobilize X" counts X as the ability resolves.
#[test]
fn mobilize_x_counts_as_it_resolves() {
    let s = Scenario::new()
        .battlefield(P0, &[AVENGER_OF_THE_FALLEN])
        .graveyard(P0, &[BEAR_CUB, BEAR_CUB, LLANOWAR_ELVES, FOREST])
        .build();
    let avenger = s.find_on_battlefield(P0, &AVENGER_OF_THE_FALLEN).unwrap();
    let s = resolve_all(&attack_with(&s, &[avenger]));
    assert_eq!(warriors(&s).len(), 3, "three creature cards");
}

// ----- Decayed (rule 702.147) -------------------------------------------------

/// P1 attacks with Bear Cub into P0, who controls `blocker`; returns the
/// position at P0's declare-blockers decision and the attacker.
fn attacked_by_bear(blocker: &OracleId, counters: Option<CounterKind>) -> (GameState, ObjectId) {
    let mut scenario = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, std::slice::from_ref(blocker))
        .battlefield(P1, &[BEAR_CUB]);
    if let Some(kind) = counters {
        scenario = scenario.counters(P0, blocker, kind, 1);
    }
    let s = scenario.build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = attack(&s, P1, &[bear], P0);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    (s, bear)
}

fn try_block(
    s: &GameState,
    blocker: ObjectId,
    attacker: ObjectId,
) -> Result<GameState, InvalidAction> {
    apply(
        s,
        GameAction::declare_blockers(P0, vec![BlockDeclaration { blocker, attacker }]).build(),
        &ApplyFlags::NONE,
    )
}

/// Rules 702.147 / 702.147a: "This creature can't block."
#[test]
fn a_decayed_creature_cant_block() {
    let (s, bear) = attacked_by_bear(&ROT_CURSE_RAKSHASA, None);
    let rakshasa = s.find_on_battlefield(P0, &ROT_CURSE_RAKSHASA).unwrap();
    assert!(try_block(&s, rakshasa, bear).is_err());
}

/// Rule 702.147a: "When this creature attacks, sacrifice it at end of
/// combat": it deals its combat damage first.
#[test]
fn a_decayed_creature_is_sacrificed_at_end_of_combat() {
    let s = Scenario::new()
        .battlefield(P0, &[ROT_CURSE_RAKSHASA])
        .unknown_library(P1, 3)
        .build();
    let rakshasa = s.find_on_battlefield(P0, &ROT_CURSE_RAKSHASA).unwrap();
    let s = attack_with(&s, &[rakshasa]);
    assert_eq!(s.stack.len(), 1, "decayed's trigger");
    let s = resolve_all(&s);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::EndOfCombat && !s.stack.is_empty()
    });
    assert_eq!(s.player(P1).life, 15);
    assert!(s.object(rakshasa).is_some());
    let s = resolve_all(&s);
    assert!(s.find_on_battlefield(P0, &ROT_CURSE_RAKSHASA).is_none());
    assert!(
        s.player(P0)
            .graveyard
            .iter()
            .any(|id| s.object(*id).unwrap().card.name == "Rot-Curse Rakshasa")
    );
}

/// Rule 122.1b: a decayed counter gives the creature decayed, with both of
/// its abilities.
#[test]
fn a_decayed_counter_gives_decayed() {
    let (s, bear) = attacked_by_bear(&GRIZZLY_BEARS, Some(CounterKind::Named("decayed".into())));
    let grizzly = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(s.has_keyword(grizzly, Keyword::Decayed));
    assert!(try_block(&s, grizzly, bear).is_err());

    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::Named("decayed".into()), 1)
        .unknown_library(P1, 3)
        .build();
    let grizzly = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = attack_with(&s, &[grizzly]);
    assert_eq!(s.stack.len(), 1, "decayed's trigger");
    let s = resolve_all(&s);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::EndOfCombat && !s.stack.is_empty()
    });
    let s = resolve_all(&s);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert_eq!(s.player(P1).life, 18);
}

/// Rule 122.1b: a shadow counter gives the creature shadow, so a creature
/// without it can't block it, nor it a creature without shadow (702.28b).
#[test]
fn a_shadow_counter_gives_shadow() {
    let (s, bear) = attacked_by_bear(&GRIZZLY_BEARS, Some(CounterKind::Named("shadow".into())));
    let grizzly = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(s.has_keyword(grizzly, Keyword::Shadow));
    assert!(try_block(&s, grizzly, bear).is_err());
}

/// Rule 122.1b: an exalted counter gives the permanent exalted (702.83a):
/// a creature attacking alone gets +1/+1. Each is an instance, triggering on
/// its own (Emissary of Soulfire's ruling).
#[test]
fn an_exalted_counter_gives_exalted() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::Named("exalted".into()), 2)
        .unknown_library(P1, 3)
        .build();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let s = attack_with(&s, &[giant]);
    assert_eq!(s.stack.len(), 2, "each counter's trigger");
    let s = resolve_all(&s);
    assert_eq!((s.power(giant), s.toughness(giant)), (Some(5), Some(5)));
}

/// Rule 702.147a: a creature without decayed blocks as usual, and attacking
/// without it sacrifices nothing.
#[test]
fn without_decayed_nothing_happens() {
    let (s, bear) = attacked_by_bear(&GRIZZLY_BEARS, None);
    let grizzly = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(try_block(&s, grizzly, bear).is_ok());
}

// ----- Skulk (rule 702.118) ---------------------------------------------------

/// P1's 2/2 with skulk (twice: 702.118c, redundant) attacks P0, who has
/// Hill Giant (3/3), Grizzly Bears (2/2) and Savannah Lions (2/1).
fn attacked_by_skulker(pump: i32) -> (GameState, ObjectId) {
    let skulker = CardDefinition::creature(
        OracleId::new("test-skulker"),
        "Skulker",
        "{0}",
        &["Rogue"],
        2 + pump,
        2,
    )
    .with_ability(Ability::skulk())
    .with_ability(Ability::skulk());
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[HILL_GIANT, GRIZZLY_BEARS, SAVANNAH_LIONS])
        .permanent(P1, skulker)
        .build();
    let skulker = s.find_on_battlefield_named(P1, "Skulker").unwrap();
    let s = attack(&s, P1, &[skulker], P0);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    (s, skulker)
}

/// Rules 702.118a-b: a creature with skulk can't be blocked by creatures
/// with greater power; equal or less power may block.
#[test]
fn skulk_cant_be_blocked_by_creatures_with_greater_power() {
    let (s, skulker) = attacked_by_skulker(0);
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    assert!(try_block(&s, giant, skulker).is_err());
    assert!(try_block(&s, bears, skulker).is_ok());
    assert!(try_block(&s, lions, skulker).is_ok());
    // Its power as blockers are declared: a 3/2 skulker may be blocked by
    // the 3/3.
    let (s, skulker) = attacked_by_skulker(1);
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    assert!(try_block(&s, giant, skulker).is_ok());
}
