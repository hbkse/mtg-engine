//! Behaviour tests for the red The Lord of the Rings (LTR) cards: each test
//! casts, activates, triggers or attacks with the card and checks the
//! result against its oracle text and rulings.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

const ARMY: &str = "Orc Army Token";
const SOLDIER: &str = "Human Soldier Token";
const TREASURE: &str = "Treasure Token";

fn bf(s: &GameState, player: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(player, card)
        .unwrap_or_else(|| panic!("{card} not on {player}'s battlefield"))
}

fn on_bf(s: &GameState, player: PlayerId, card: &OracleId) -> bool {
    s.find_on_battlefield(player, card).is_some()
}

fn pt(s: &GameState, id: ObjectId) -> (i32, i32) {
    (s.power(id).unwrap(), s.toughness(id).unwrap())
}

fn army(s: &GameState) -> ObjectId {
    s.find_on_battlefield_named(P0, ARMY).expect("an Orc Army")
}

fn named_count(s: &GameState, player: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == player && o.card.name == name)
        .count()
}

/// P0's Ring-bearer.
fn bearer(s: &GameState) -> Option<ObjectId> {
    s.objects_matching(&ObjectFilter::permanent().ring_bearer(true), P0, None)
        .first()
        .copied()
}

/// P0 casts `card` from the pool and the stack resolves, up to a decision.
fn play(s: &GameState, card: &OracleId, targets: Vec<Target>) -> GameState {
    resolve_stack(&cast(s, P0, card, targets, Payment::from_pool()))
}

/// The top of the stack resolves, its targets chosen first when they're
/// asked for.
fn aim(s: &GameState, target: ObjectId) -> GameState {
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(s, P0, vec![Target::Object(target)])
    } else {
        s.clone()
    };
    resolve_top(&s)
}

fn refuses_target(s: &GameState, target: ObjectId) -> bool {
    assert!(
        matches!(s.pending, Some(Decision::TriggerTargets { .. })),
        "{:?}",
        s.pending
    );
    apply(
        s,
        GameAction::ChooseTargets {
            player: P0,
            targets: vec![Target::Object(target)],
        },
        &ApplyFlags::NONE,
    )
    .is_err()
}

/// P0 attacks with `attackers`; P1's blocks are to be declared.
fn attack_with(s: &GameState, attackers: &[ObjectId]) -> GameState {
    to_declare_blockers(&attack(&to_declare_attackers(s), P0, attackers, P1))
}

fn sacrificing(id: ObjectId) -> Payment {
    Payment {
        additional: vec![AdditionalCost::Sacrifice(id)],
        ..Payment::from_pool()
    }
}

/// "Whenever this creature becomes blocked, it deals 1 damage to each
/// creature blocking it": once, before combat damage, not to others.
#[test]
fn battle_scarred_goblin_damages_each_blocker() {
    let s = Scenario::new()
        .battlefield(P0, &[BATTLE_SCARRED_GOBLIN])
        .battlefield(P1, &[ELITE_VANGUARD, SAVANNAH_LIONS, GOBLIN_PIKER])
        .build();
    let goblin = bf(&s, P0, &BATTLE_SCARRED_GOBLIN);
    let vanguard = bf(&s, P1, &ELITE_VANGUARD);
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let s = attack_with(&s, &[goblin]);
    let s = try_declare_blocks(&s, P1, &[(vanguard, goblin), (lions, goblin)]).unwrap();
    assert_eq!(s.stack.len(), 1, "once, however many block it");
    let s = resolve_top(&s);
    assert!(!on_bf(&s, P1, &ELITE_VANGUARD) && !on_bf(&s, P1, &SAVANNAH_LIONS));
    assert!(on_bf(&s, P1, &GOBLIN_PIKER), "it isn't blocking");
    // Ruling: it stays blocked with its blockers gone.
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P1).life, 20);
    assert!(on_bf(&s, P0, &BATTLE_SCARRED_GOBLIN));
}

/// Chapters I and II amass Orcs 1, then 2, on the same Army.
#[test]
fn book_of_mazarbul_amasses_one_then_two() {
    let s = plenty(Scenario::new().hand(P0, &[BOOK_OF_MAZARBUL]), P0)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = play(&s, &BOOK_OF_MAZARBUL, vec![]);
    assert_eq!(pt(&s, army(&s)), (1, 1));
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain && !s.stack.is_empty()
    });
    let s = resolve_stack(&s);
    assert_eq!(pt(&s, army(&s)), (3, 3));
    assert_eq!(named_count(&s, P0, ARMY), 1);
}

/// Chapter III: creatures you control as it resolves get +1/+0 and menace;
/// a later one doesn't (ruling), nor does an opponent's.
#[test]
fn book_of_mazarbul_third_chapter_pumps_the_creatures_there() {
    let s = plenty(
        Scenario::new()
            .step(Step::Draw)
            .battlefield(P0, &[BOOK_OF_MAZARBUL, GRIZZLY_BEARS])
            .counters(P0, &BOOK_OF_MAZARBUL, CounterKind::lore(), 1)
            .battlefield(P0, &[MOUNTAIN])
            .battlefield(P1, &[HILL_GIANT])
            .hand(P0, &[RAGING_GOBLIN]),
        P0,
    )
    .build();
    let s = advance_until(&s, |s| {
        s.turn.step == Step::PrecombatMain && !s.stack.is_empty()
    });
    let s = resolve_stack(&s);
    assert!(!on_bf(&s, P0, &BOOK_OF_MAZARBUL), "sacrificed after III");
    let mountain = bf(&s, P0, &MOUNTAIN);
    let s = resolve_stack(&cast(
        &s,
        P0,
        &RAGING_GOBLIN,
        vec![],
        Payment::tap(&[mountain]),
    ));
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let goblin = bf(&s, P0, &RAGING_GOBLIN);
    let giant = bf(&s, P1, &HILL_GIANT);
    assert_eq!(pt(&s, bears), (3, 2));
    assert!(s.has_keyword(bears, Keyword::Menace));
    for other in [goblin, giant] {
        assert!(!s.has_keyword(other, Keyword::Menace));
    }
    assert_eq!(pt(&s, goblin), (1, 1));
}

/// One of the opponent's creatures deals damage equal to its power to
/// another of theirs, then the Ring tempts you.
#[test]
fn breaking_of_the_fellowship_turns_one_on_another_and_tempts() {
    let s = plenty(
        Scenario::new()
            .hand(P0, &[BREAKING_OF_THE_FELLOWSHIP])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[HILL_GIANT, SERRA_ANGEL]),
        P0,
    )
    .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let refused = |a, b| {
        try_cast(
            &s,
            P0,
            &BREAKING_OF_THE_FELLOWSHIP,
            vec![Target::Object(a), Target::Object(b)],
            Payment::from_pool(),
        )
        .is_err()
    };
    assert!(refused(bears, giant), "a creature an opponent controls");
    assert!(refused(giant, bears), "that player controls");
    assert!(refused(giant, giant), "another creature");
    let s = play(
        &s,
        &BREAKING_OF_THE_FELLOWSHIP,
        vec![Target::Object(angel), Target::Object(giant)],
    );
    assert!(!on_bf(&s, P1, &HILL_GIANT));
    assert_eq!(s.object(angel).unwrap().damage, 0, "it isn't a fight");
    assert_eq!(bearer(&s), Some(bears));
}

/// With one of the two targets gone nothing is dealt damage, but the Ring
/// still tempts you (608.2b); with both gone the spell doesn't resolve.
#[test]
fn breaking_of_the_fellowship_with_targets_gone() {
    for both in [false, true] {
        let s = plenty(
            Scenario::new()
                .hand(P0, &[BREAKING_OF_THE_FELLOWSHIP, SHOCK, SHOCK])
                .battlefield(P0, &[GRIZZLY_BEARS])
                .battlefield(P1, &[ELITE_VANGUARD, SAVANNAH_LIONS]),
            P0,
        )
        .build();
        let vanguard = bf(&s, P1, &ELITE_VANGUARD);
        let lions = bf(&s, P1, &SAVANNAH_LIONS);
        let mut s = cast(
            &s,
            P0,
            &BREAKING_OF_THE_FELLOWSHIP,
            vec![Target::Object(vanguard), Target::Object(lions)],
            Payment::from_pool(),
        );
        for target in [vanguard, lions].into_iter().take(1 + both as usize) {
            s = resolve_top(&cast(
                &s,
                P0,
                &SHOCK,
                vec![Target::Object(target)],
                Payment::from_pool(),
            ));
        }
        let s = resolve_stack(&s);
        assert_eq!(on_bf(&s, P1, &SAVANNAH_LIONS), !both);
        assert_eq!(s.player(P0).ring_tempted, !both as u32);
    }
}

/// "1 damage to each of up to two target creatures", or "exile target
/// artifact".
#[test]
fn cast_into_the_fire_burns_two_or_exiles_an_artifact() {
    let s = plenty(
        Scenario::new()
            .hand(P0, &[CAST_INTO_THE_FIRE])
            .battlefield(P1, &[ELITE_VANGUARD, GRIZZLY_BEARS, SOL_RING]),
        P0,
    )
    .build();
    let vanguard = bf(&s, P1, &ELITE_VANGUARD);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let ring = bf(&s, P1, &SOL_RING);
    let go = |targets: &[ObjectId], mode| {
        resolve_top(&cast_mode(
            &s,
            P0,
            &CAST_INTO_THE_FIRE,
            targets.iter().map(|t| Target::Object(*t)).collect(),
            Payment::from_pool(),
            Some(mode),
        ))
    };
    let burned = go(&[vanguard, bears], 0);
    assert!(!on_bf(&burned, P1, &ELITE_VANGUARD));
    assert_eq!(burned.object(bears).unwrap().damage, 1);
    let one = go(&[bears], 0);
    assert_eq!(one.object(bears).unwrap().damage, 1);
    let exiled = go(&[ring], 1);
    assert!(!on_bf(&exiled, P1, &SOL_RING));
    assert_eq!(exiled.exile.len(), 1);
}

/// "Copy any number of target instant and/or sorcery spells": each once,
/// in the order you choose, with new targets if you like.
#[test]
fn display_of_power_copies_each_target_in_any_order() {
    let s = plenty(
        Scenario::new()
            .hand(P0, &[LIGHTNING_BOLT, SHOCK, DISPLAY_OF_POWER])
            .battlefield(P1, &[HILL_GIANT]),
        P0,
    )
    .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let at_p1 = || vec![Target::Player(P1)];
    let s = cast(&s, P0, &LIGHTNING_BOLT, at_p1(), Payment::from_pool());
    let s = cast(&s, P0, &SHOCK, at_p1(), Payment::from_pool());
    let (bolt, shock) = (spell_at(&s, 0), spell_at(&s, 1));
    // The same spell can't be a target twice.
    assert!(
        try_cast(
            &s,
            P0,
            &DISPLAY_OF_POWER,
            vec![Target::Object(bolt), Target::Object(bolt)],
            Payment::from_pool(),
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &DISPLAY_OF_POWER,
        vec![Target::Object(bolt), Target::Object(shock)],
        Payment::from_pool(),
    ));
    // The Shock's copy first, so the Bolt's copy is above it.
    let s = choose(&s, P0, vec![shock]);
    let s = choose_targets(&s, P0, at_p1());
    let s = choose_targets(&s, P0, vec![Target::Object(giant)]);
    assert_eq!(s.pending, None);
    assert_eq!(s.stack.len(), 4);
    let s = resolve_top(&s);
    assert!(!on_bf(&s, P1, &HILL_GIANT), "the Bolt's copy, redirected");
    assert_eq!(s.player(P1).life, 20);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 18, "the Shock's copy");
    assert_eq!(resolve_stack(&s).player(P1).life, 13);
}

/// It targets instant and sorcery spells only, any number (none too), and
/// can't itself be copied.
#[test]
fn display_of_power_targets_and_cant_be_copied() {
    let s = plenty(
        Scenario::new().hand(
            P0,
            &[
                GRIZZLY_BEARS,
                DISPLAY_OF_POWER,
                DISPLAY_OF_POWER,
                DIVINATION,
            ],
        ),
        P0,
    )
    .unknown_library(P0, 9)
    .build();
    let on_stack = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let bears = spell_at(&on_stack, 0);
    let display = |s: &GameState, targets: Vec<Target>| {
        try_cast(s, P0, &DISPLAY_OF_POWER, targets, Payment::from_pool())
    };
    assert!(display(&on_stack, vec![Target::Object(bears)]).is_err());
    assert!(display(&on_stack, vec![]).is_ok());
    let s = cast(&s, P0, &DIVINATION, vec![], Payment::from_pool());
    let divination = spell_at(&s, 0);
    let s = display(&s, vec![Target::Object(divination)]).unwrap();
    let first = spell_at(&s, 1);
    // It may be a target, but no copy is made of it.
    let s = resolve_top(&display(&s, vec![Target::Object(first)]).unwrap());
    assert_eq!(s.pending, None);
    assert_eq!(s.stack.len(), 2);
    let s = resolve_stack(&s);
    assert_eq!(s.player(P0).library.len(), 5, "Divination and its copy");
}

/// "Whenever one or more other attacking legendary creatures you control
/// die, untap all creatures you control. After this phase, there is an
/// additional combat phase", only once each turn.
#[test]
fn eomer_marshal_of_rohan_gives_another_combat_once() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[EOMER_MARSHAL_OF_ROHAN, ISAMARU_HOUND_OF_KONDA, JEDIT_OJANEN],
        )
        .battlefield(P1, &[HILL_GIANT, COLOSSAL_DREADMAW])
        .unknown_library(P1, 3)
        .build();
    let eomer = bf(&s, P0, &EOMER_MARSHAL_OF_ROHAN);
    let dog = bf(&s, P0, &ISAMARU_HOUND_OF_KONDA);
    let jedit = bf(&s, P0, &JEDIT_OJANEN);
    let giant = bf(&s, P1, &HILL_GIANT);
    let dreadmaw = bf(&s, P1, &COLOSSAL_DREADMAW);
    let s = block(&attack_with(&s, &[eomer, dog]), P1, giant, dog);
    let s = advance_until(&s, |s| !s.stack.is_empty());
    assert!(!on_bf(&s, P0, &ISAMARU_HOUND_OF_KONDA));
    assert!(s.object(eomer).unwrap().tapped);
    let s = resolve_top(&s);
    assert!(!s.object(eomer).unwrap().tapped);
    assert_eq!(s.player(P1).life, 16);
    // The next combat comes with no main phase between (ruling).
    let s = advance_until(&s, |s| {
        assert_ne!(s.turn.step, Step::PostcombatMain);
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    assert_eq!(s.turn.number, 1);
    // Jedit dies in the second: the ability doesn't trigger again.
    let s = block(
        &to_declare_blockers(&attack(&s, P0, &[jedit], P1)),
        P1,
        dreadmaw,
        jedit,
    );
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert!(!on_bf(&s, P0, &JEDIT_OJANEN));
    assert!(s.stack.is_empty());
    let s = advance_until(&s, |s| {
        assert!(!matches!(
            s.pending,
            Some(Decision::DeclareAttackers { .. })
        ));
        s.turn.step == Step::PostcombatMain
    });
    assert_eq!(s.turn.number, 1);
}

/// It looks for other legendary attackers only: a nonlegendary attacker, a
/// legendary creature at home, or Éomer alone doesn't do. Dying at the same
/// time as one that counts does (ruling).
#[test]
fn eomer_marshal_of_rohan_which_deaths_count() {
    let triggers = |attackers: &[&OracleId], shocked: &[&OracleId]| {
        let mut cards = vec![EOMER_MARSHAL_OF_ROHAN];
        cards.extend([ISAMARU_HOUND_OF_KONDA, GRIZZLY_BEARS]);
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &cards)
            .permanent(
                P0,
                CardDefinition::artifact(OracleId::new("test-killer"), "Killer", "{0}")
                    .with_ability(
                        Ability::activated(
                            vec![],
                            vec![TargetSpec::creature().any_number()],
                            Effect::Destroy(Objects::EachTarget),
                        )
                        .with_text("{0}: Destroy any number of target creatures."),
                    ),
            )
            .build();
        let killer = s.find_on_battlefield_named(P0, "Killer").unwrap();
        let attackers: Vec<_> = attackers.iter().map(|c| bf(&s, P0, c)).collect();
        let doomed = shocked
            .iter()
            .map(|c| Target::Object(bf(&s, P0, c)))
            .collect();
        let s = attack(&s, P0, &attackers, P1);
        let s = activate(&s, P0, killer, 0, doomed, Payment::default()).unwrap();
        !resolve_top(&s).stack.is_empty()
    };
    let eomer = &EOMER_MARSHAL_OF_ROHAN;
    let dog = &ISAMARU_HOUND_OF_KONDA;
    let bears = &GRIZZLY_BEARS;
    assert!(triggers(&[dog, bears], &[dog]), "Éomer needn't attack");
    assert!(!triggers(&[dog, bears], &[bears]), "not legendary");
    assert!(!triggers(&[bears], &[dog]), "not attacking");
    assert!(!triggers(&[eomer, dog], &[eomer]), "other");
    assert!(triggers(&[eomer, dog], &[eomer, dog]), "at the same time");
}

/// "If you control a creature with the greatest power among creatures on
/// the battlefield": ties count, any creature of yours counts, and it's
/// checked again as the ability resolves.
#[test]
fn eomer_of_the_riddermark_needs_the_greatest_power() {
    let at_attack = |mine: &[OracleId], theirs: &[OracleId]| {
        let s = plenty(
            Scenario::new()
                .step(Step::DeclareAttackers)
                .battlefield(P0, &[EOMER_OF_THE_RIDDERMARK])
                .battlefield(P0, mine)
                .battlefield(P1, theirs)
                .hand(P0, &[GIANT_GROWTH]),
            P0,
        )
        .build();
        let eomer = bf(&s, P0, &EOMER_OF_THE_RIDDERMARK);
        attack(&s, P0, &[eomer], P1)
    };
    let soldiers = |mine: &[OracleId], theirs: &[OracleId]| {
        named_count(&resolve_stack(&at_attack(mine, theirs)), P0, SOLDIER)
    };
    assert_eq!(soldiers(&[], &[]), 1);
    assert_eq!(soldiers(&[], &[JEDIT_OJANEN]), 1, "tied at 5");
    assert_eq!(soldiers(&[], &[COLOSSAL_DREADMAW]), 0);
    let dreadmaws = [COLOSSAL_DREADMAW];
    assert_eq!(soldiers(&dreadmaws, &dreadmaws), 1, "another of yours");
    let s = at_attack(&[], &[JEDIT_OJANEN]);
    assert_eq!(s.stack.len(), 1);
    let jedit = bf(&s, P1, &JEDIT_OJANEN);
    let s = play(&s, &GIANT_GROWTH, vec![Target::Object(jedit)]);
    assert_eq!(named_count(&s, P0, SOLDIER), 0);
}

/// "Whenever you cast an instant or sorcery spell, this creature deals 1
/// damage to each opponent", before the spell resolves.
#[test]
fn erebor_flamesmith_pings_for_each_instant_or_sorcery() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[EREBOR_FLAMESMITH])
            .hand(P0, &[SHOCK, GRIZZLY_BEARS]),
        P0,
    )
    .build();
    let bears = play(&s, &GRIZZLY_BEARS, vec![]);
    assert_eq!(bears.player(P1).life, 20);
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.stack.len(), 1, "the Shock is still there");
}

/// "Whenever Erkenbrand or another Human you control enters, creatures you
/// control get +1/+0 until end of turn."
#[test]
fn erkenbrand_lord_of_westfold_rallies_for_humans() {
    let s = plenty(
        Scenario::new()
            .hand(
                P0,
                &[ERKENBRAND_LORD_OF_WESTFOLD, ELITE_VANGUARD, RAGING_GOBLIN],
            )
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[HILL_GIANT]),
        P0,
    )
    .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = play(&s, &ERKENBRAND_LORD_OF_WESTFOLD, vec![]);
    let lord = bf(&s, P0, &ERKENBRAND_LORD_OF_WESTFOLD);
    assert_eq!((pt(&s, bears), pt(&s, lord)), ((3, 2), (4, 3)));
    let s = play(&s, &ELITE_VANGUARD, vec![]);
    assert_eq!(pt(&s, bears), (4, 2));
    let s = play(&s, &RAGING_GOBLIN, vec![]);
    assert_eq!(pt(&s, bears), (4, 2), "not a Human");
    assert_eq!(pt(&s, bf(&s, P0, &RAGING_GOBLIN)), (1, 1), "came later");
    assert_eq!(pt(&s, bf(&s, P1, &HILL_GIANT)), (3, 3));
}

/// "Whenever a creature an opponent controls is dealt excess noncombat
/// damage, amass Orcs X, where X is that excess damage"; damage already
/// marked counts.
#[test]
fn fall_of_cair_andros_amasses_the_excess() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[FALL_OF_CAIR_ANDROS, SAVANNAH_LIONS])
            .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS, ELITE_VANGUARD])
            .hand(P0, &[SHOCK, SHOCK]),
        P0,
    )
    .build();
    let shock = |s: &GameState, player, card: &OracleId| {
        play(s, &SHOCK, vec![Target::Object(bf(s, player, card))])
    };
    assert_eq!(
        named_count(&shock(&s, P1, &GRIZZLY_BEARS), P0, ARMY),
        0,
        "exactly lethal"
    );
    assert_eq!(
        named_count(&shock(&s, P0, &SAVANNAH_LIONS), P0, ARMY),
        0,
        "your own"
    );
    let first = shock(&s, P1, &HILL_GIANT);
    assert_eq!(named_count(&first, P0, ARMY), 0);
    let s = shock(&first, P1, &HILL_GIANT);
    assert_eq!(pt(&s, army(&s)), (1, 1), "4 damage in all to a 3/3");
}

/// "{7}{R}: This enchantment deals 7 damage to target creature", which its
/// own first ability sees. Combat damage doesn't count.
#[test]
fn fall_of_cair_andros_own_damage_and_combat_damage() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[FALL_OF_CAIR_ANDROS, COLOSSAL_DREADMAW])
            .battlefield(P1, &[GRIZZLY_BEARS]),
        P0,
    )
    .build();
    let fall = bf(&s, P0, &FALL_OF_CAIR_ANDROS);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let i = ability_index(&s, fall, "deals 7 damage");
    let burned = activate(
        &s,
        P0,
        fall,
        i,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    )
    .unwrap();
    let burned = resolve_stack(&burned);
    assert_eq!(pt(&burned, army(&burned)), (5, 5));
    let dreadmaw = bf(&s, P0, &COLOSSAL_DREADMAW);
    let s = block(&attack_with(&s, &[dreadmaw]), P1, bears, dreadmaw);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert!(!on_bf(&s, P1, &GRIZZLY_BEARS));
    assert_eq!(named_count(&s, P0, ARMY), 0);
}

/// "Deals X damage to target creature and 1 damage to each other creature
/// with the same controller", none of it preventable.
#[test]
fn fear_fire_foes_burns_a_players_creatures() {
    let s = plenty(
        Scenario::new()
            .hand(P0, &[FEAR_FIRE_FOES, HEALING_SALVE])
            .battlefield(P0, &[SAVANNAH_LIONS])
            .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS, ELITE_VANGUARD]),
        P0,
    )
    .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    // "Prevent the next 3 damage" to the Giant: it can't be prevented.
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &HEALING_SALVE,
        vec![Target::Object(giant)],
        Payment::from_pool(),
        Some(1),
    ));
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &FEAR_FIRE_FOES,
        vec![Target::Object(giant)],
        3,
        Payment::from_pool(),
    ));
    assert!(!on_bf(&s, P1, &HILL_GIANT));
    assert!(!on_bf(&s, P1, &ELITE_VANGUARD));
    assert_eq!(s.object(bears).unwrap().damage, 1);
    assert!(on_bf(&s, P0, &SAVANNAH_LIONS), "another player's");
}

/// The Ring tempts you as it enters, and each instant or sorcery you cast
/// deals 2 damage to each opponent.
#[test]
fn fiery_inscription_tempts_and_burns() {
    let s = plenty(
        Scenario::new()
            .hand(P0, &[FIERY_INSCRIPTION, DIVINATION])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .unknown_library(P0, 3),
        P0,
    )
    .build();
    let s = play(&s, &FIERY_INSCRIPTION, vec![]);
    assert_eq!(bearer(&s), Some(bf(&s, P0, &GRIZZLY_BEARS)));
    assert_eq!(s.player(P1).life, 20, "an enchantment spell");
    let s = play(&s, &DIVINATION, vec![]);
    assert_eq!(s.player(P1).life, 18);
}

/// "Destroy target artifact or land. Creatures without flying can't block
/// this turn."
#[test]
fn fire_of_orthanc_destroys_and_grounds_blockers() {
    let s = plenty(
        Scenario::new()
            .hand(P0, &[FIRE_OF_ORTHANC])
            .battlefield(P0, &[HILL_GIANT])
            .battlefield(P1, &[SOL_RING, FOREST, GRIZZLY_BEARS, SERRA_ANGEL]),
        P0,
    )
    .build();
    let giant = bf(&s, P0, &HILL_GIANT);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    assert!(
        try_cast(
            &s,
            P0,
            &FIRE_OF_ORTHANC,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let forest = play(
        &s,
        &FIRE_OF_ORTHANC,
        vec![Target::Object(bf(&s, P1, &FOREST))],
    );
    assert!(!on_bf(&forest, P1, &FOREST));
    let s = play(
        &s,
        &FIRE_OF_ORTHANC,
        vec![Target::Object(bf(&s, P1, &SOL_RING))],
    );
    assert!(!on_bf(&s, P1, &SOL_RING));
    let s = attack_with(&s, &[giant]);
    assert!(try_declare_blocks(&s, P1, &[(bears, giant)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(angel, giant)]).is_ok());
}

/// "Amass Orcs 2. When you do, ... X damage to target creature an opponent
/// controls, where X is the amassed Army's power" as that resolves.
#[test]
fn foray_of_orcs_hits_for_the_armys_power() {
    let s = plenty(
        Scenario::new()
            .hand(P0, &[FORAY_OF_ORCS, GIANT_GROWTH, SHOCK, SWARMING_OF_MORIA])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[JEDIT_OJANEN, LADY_ORCA]),
        P0,
    )
    .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let jedit = bf(&s, P1, &JEDIT_OJANEN);
    // No target as it's cast.
    let amassed = |s: &GameState| play(s, &FORAY_OF_ORCS, vec![]);
    let hit = |s: &GameState, respond: Option<&OracleId>| {
        assert!(refuses_target(s, bears), "a creature an opponent controls");
        let mut s = choose_targets(s, P0, vec![Target::Object(jedit)]);
        if let Some(card) = respond {
            let at_army = vec![Target::Object(army(&s))];
            s = resolve_top(&cast(&s, P0, card, at_army, Payment::from_pool()));
        }
        resolve_top(&s).object(jedit).map(|o| o.damage)
    };
    let new = amassed(&s);
    assert_eq!(hit(&new, None), Some(2));
    // Giant Growth in response: 5 damage kills Jedit.
    let grown = hit(&new, Some(&GIANT_GROWTH));
    assert!(grown.is_none(), "{grown:?}");
    // The Army dead in response: its power as it last existed.
    assert_eq!(hit(&new, Some(&SHOCK)), Some(2));
    // An Army already there grows.
    let grown = amassed(&play(&s, &SWARMING_OF_MORIA, vec![]));
    assert_eq!(hit(&grown, None), Some(4));
}

/// With no creature to hit, it still amasses.
#[test]
fn foray_of_orcs_amasses_with_nothing_to_hit() {
    let s = plenty(Scenario::new().hand(P0, &[FORAY_OF_ORCS]), P0).build();
    let s = play(&s, &FORAY_OF_ORCS, vec![]);
    assert_eq!(s.pending, None);
    assert_eq!(pt(&s, army(&s)), (2, 2));
}

/// "Whenever a creature an opponent controls dies, Gimli deals 1 damage to
/// that creature's controller", for each, even as Gimli dies with them.
#[test]
fn gimli_counter_of_kills_counts_opponents_creatures() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[GIMLI_COUNTER_OF_KILLS, SAVANNAH_LIONS])
            .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
            .hand(P0, &[SHOCK, DAY_OF_JUDGMENT]),
        P0,
    )
    .build();
    let shock =
        |card: &OracleId, player| play(&s, &SHOCK, vec![Target::Object(bf(&s, player, card))]);
    assert_eq!(shock(&GRIZZLY_BEARS, P1).player(P1).life, 19);
    let own = shock(&SAVANNAH_LIONS, P0);
    assert_eq!((own.player(P0).life, own.player(P1).life), (20, 20));
    let s = play(&s, &DAY_OF_JUDGMENT, vec![]);
    assert!(!on_bf(&s, P0, &GIMLI_COUNTER_OF_KILLS));
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 18));
}

/// "Equipped creature gets +3/+0. As long as equipped creature is
/// legendary, it has menace." Equip {2}.
#[test]
fn gimlis_axe_gives_a_legend_menace() {
    let s = plenty(
        Scenario::new().battlefield(P0, &[GIMLIS_AXE, GRIZZLY_BEARS, ISAMARU_HOUND_OF_KONDA]),
        P0,
    )
    .build();
    let axe = bf(&s, P0, &GIMLIS_AXE);
    let i = ability_index(&s, axe, "Equip");
    let equip = |card: &OracleId| {
        let on = bf(&s, P0, card);
        let s = activate(
            &s,
            P0,
            axe,
            i,
            vec![Target::Object(on)],
            Payment::from_pool(),
        )
        .unwrap();
        let s = resolve_top(&s);
        (pt(&s, on), s.has_keyword(on, Keyword::Menace))
    };
    assert_eq!(equip(&GRIZZLY_BEARS), ((5, 2), false));
    assert_eq!(equip(&ISAMARU_HOUND_OF_KONDA), ((5, 2), true));
}

/// "+3/+2 until end of turn. If it's legendary, it also gains trample",
/// checked as it resolves (ruling).
#[test]
fn gimlis_fury_gives_a_legend_trample() {
    let s = plenty(
        Scenario::new()
            .hand(P0, &[GIMLIS_FURY, RANGERS_FIREBRAND])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[ISAMARU_HOUND_OF_KONDA]),
        P0,
    )
    .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let dog = bf(&s, P1, &ISAMARU_HOUND_OF_KONDA);
    let pumped = |s: &GameState, on| {
        let s = play(s, &GIMLIS_FURY, vec![Target::Object(on)]);
        (pt(&s, on), s.has_keyword(on, Keyword::Trample))
    };
    assert_eq!(pumped(&s, bears), ((5, 4), false));
    assert_eq!(pumped(&s, dog), ((5, 4), true));
    // A Ring-bearer is legendary.
    let tempted = play(&s, &RANGERS_FIREBRAND, vec![Target::Player(P1)]);
    assert_eq!(pumped(&tempted, bears), ((5, 4), true));
}

/// "{1}{R}: +1/+0", and as it dies it deals damage equal to its power as it
/// last existed to target creature an opponent controls.
#[test]
fn goblin_fireleaper_deals_its_last_power() {
    let s = plenty(
        Scenario::new()
            .hand(P0, &[SHOCK])
            .battlefield(P0, &[GOBLIN_FIRELEAPER, GRIZZLY_BEARS])
            .battlefield(P1, &[JEDIT_OJANEN, HILL_GIANT]),
        P0,
    )
    .build();
    let goblin = bf(&s, P0, &GOBLIN_FIRELEAPER);
    let jedit = bf(&s, P1, &JEDIT_OJANEN);
    let i = ability_index(&s, goblin, "gets +1/+0");
    let mut s = s;
    for _ in 0..3 {
        s = resolve_top(&activate(&s, P0, goblin, i, vec![], Payment::from_pool()).unwrap());
    }
    assert_eq!(pt(&s, goblin), (4, 1));
    let s = play(&s, &SHOCK, vec![Target::Object(goblin)]);
    assert!(refuses_target(&s, bf(&s, P0, &GRIZZLY_BEARS)));
    let s = aim(&s, jedit);
    assert_eq!(s.object(jedit).unwrap().damage, 4);
}

/// "When you do, until end of turn, gain control of target nonlegendary
/// creature an opponent controls with power less than or equal to the
/// amassed Army's power. Untap that creature. It gains haste."
#[test]
fn grishnakh_brash_instigator_steals_a_small_creature() {
    let s = plenty(
        Scenario::new()
            .hand(P0, &[GRISHNAKH_BRASH_INSTIGATOR])
            .battlefield(P0, &[SAVANNAH_LIONS])
            .battlefield_tapped(P1, &[GRIZZLY_BEARS])
            .battlefield(P1, &[HILL_GIANT, ISAMARU_HOUND_OF_KONDA, ELITE_VANGUARD]),
        P0,
    )
    .unknown_library(P1, 3)
    .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = play(&s, &GRISHNAKH_BRASH_INSTIGATOR, vec![]);
    assert_eq!(pt(&s, army(&s)), (2, 2));
    assert!(refuses_target(&s, bf(&s, P1, &HILL_GIANT)), "power 3");
    assert!(
        refuses_target(&s, bf(&s, P1, &ISAMARU_HOUND_OF_KONDA)),
        "legendary"
    );
    assert!(refuses_target(&s, bf(&s, P0, &SAVANNAH_LIONS)), "yours");
    let s = aim(&s, bears);
    let stolen = s.object(bears).unwrap();
    assert_eq!(stolen.controller, P0);
    assert!(!stolen.tapped && s.has_keyword(bears, Keyword::Haste));
    let s = advance_until(&s, |s| s.turn.number == 2);
    assert_eq!(s.object(bears).unwrap().controller, P1);
}

/// With an Army already there, the limit is its power after the counters;
/// with that Army dead in response, its power as it last existed.
#[test]
fn grishnakh_brash_instigator_uses_the_armys_power() {
    let s = plenty(
        Scenario::new()
            .hand(P0, &[GRISHNAKH_BRASH_INSTIGATOR, SWARMING_OF_MORIA, MURDER])
            .battlefield(P1, &[HILL_GIANT, COLOSSAL_DREADMAW, GOBLIN_PIKER]),
        P0,
    )
    .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = play(&s, &SWARMING_OF_MORIA, vec![]);
    let s = play(&s, &GRISHNAKH_BRASH_INSTIGATOR, vec![]);
    assert_eq!(pt(&s, army(&s)), (4, 4));
    assert!(refuses_target(&s, bf(&s, P1, &COLOSSAL_DREADMAW)));
    let s = choose_targets(&s, P0, vec![Target::Object(giant)]);
    let at_army = vec![Target::Object(army(&s))];
    let murdered = resolve_top(&cast(&s, P0, &MURDER, at_army, Payment::from_pool()));
    assert_eq!(named_count(&murdered, P0, ARMY), 0);
    for s in [s, murdered] {
        let s = resolve_top(&s);
        assert_eq!(s.object(giant).unwrap().controller, P0);
    }
}

/// "Reach" and "At the beginning of combat on your turn, another target
/// creature you control gets +1/+0 until end of turn."
#[test]
fn haradrim_spearmaster_pumps_another_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[HARADRIM_SPEARMASTER, GRIZZLY_BEARS, SAVANNAH_LIONS])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let spearmaster = bf(&s, P0, &HARADRIM_SPEARMASTER);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert!(s.has_keyword(spearmaster, Keyword::Reach));
    let s = advance_until(&s, |s| s.pending.is_some());
    assert_eq!(s.turn.step, Step::BeginningOfCombat);
    assert!(refuses_target(&s, spearmaster), "another");
    assert!(refuses_target(&s, bf(&s, P1, &HILL_GIANT)));
    assert_eq!(pt(&aim(&s, bears), bears), (3, 2));
}

/// Sacrifice lands, reveal that many, and put any number of the artifact
/// and land cards onto the battlefield: lands (an artifact land too)
/// tapped, the rest on the bottom.
#[test]
fn hew_the_entwood_trades_lands_for_artifacts_and_lands() {
    let s = plenty(
        Scenario::new()
            .hand(P0, &[HEW_THE_ENTWOOD])
            .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
            .battlefield(P1, &[FOREST])
            .library(P0, &[SOL_RING, DARKSTEEL_CITADEL, BEAR_CUB, FOREST, ISLAND]),
        P0,
    )
    .build();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let cast = resolve_top(&cast(
        &s,
        P0,
        &HEW_THE_ENTWOOD,
        vec![],
        Payment::from_pool(),
    ));
    // None: nothing is revealed.
    let none = choose(&cast, P0, vec![]);
    assert_eq!(none.pending, None);
    assert_eq!(none.player(P0).library.len(), 5);
    let s = choose(&cast, P0, mountains[..4].to_vec());
    assert_eq!(s.find_all_on_battlefield(P0, &MOUNTAIN).len(), 1);
    let in_library = |card: &OracleId| find_in_library(&s, P0, card).unwrap();
    let ring = in_library(&SOL_RING);
    let citadel = in_library(&DARKSTEEL_CITADEL);
    for card in [&BEAR_CUB, &ISLAND] {
        let pick = GameAction::ChooseObjects {
            player: P0,
            objects: vec![in_library(card)],
        };
        assert!(apply(&s, pick, &ApplyFlags::NONE).is_err(), "{card}");
    }
    let s = choose(&s, P0, vec![ring, citadel]);
    assert_eq!(s.pending, None);
    assert!(!s.object(bf(&s, P0, &SOL_RING)).unwrap().tapped);
    assert!(s.object(bf(&s, P0, &DARKSTEEL_CITADEL)).unwrap().tapped);
    let library: Vec<String> = s
        .player(P0)
        .library
        .iter()
        .map(|id| s.object(*id).unwrap().card.name.clone())
        .collect();
    assert_eq!(library[0], "Island", "the rest are below it");
    assert_eq!(library.len(), 3);
    assert!(library.contains(&"Forest".to_string()));
}

/// "As an additional cost to cast this spell, sacrifice an artifact or
/// creature", then 4 damage to any target.
#[test]
fn improvised_club_costs_an_artifact_or_creature() {
    let s = plenty(
        Scenario::new()
            .hand(P0, &[IMPROVISED_CLUB])
            .battlefield(P0, &[SOL_RING, GRIZZLY_BEARS, MOUNTAIN]),
        P0,
    )
    .build();
    let at_p1 = |payment| try_cast(&s, P0, &IMPROVISED_CLUB, vec![Target::Player(P1)], payment);
    assert!(at_p1(Payment::from_pool()).is_err(), "the cost isn't paid");
    assert!(at_p1(sacrificing(bf(&s, P0, &MOUNTAIN))).is_err());
    for card in [&SOL_RING, &GRIZZLY_BEARS] {
        let s = at_p1(sacrificing(bf(&s, P0, card))).unwrap();
        assert!(!on_bf(&s, P0, card));
        assert_eq!(resolve_top(&s).player(P1).life, 16);
    }
}

/// Each time a Goblin or Orc you control deals combat damage to a player,
/// you exile a card you may play this turn: twice for a double striker.
#[test]
fn moria_marauder_exiles_a_card_for_each_goblin_or_orc() {
    let s = Scenario::new()
        .battlefield(P0, &[MORIA_MARAUDER, ORCISH_MECHANICS, GRIZZLY_BEARS])
        .library(P0, &[FOREST, SHOCK, ISLAND, SWAMP])
        .build();
    let hits = |cards: &[&OracleId]| {
        let attackers: Vec<_> = cards.iter().map(|c| bf(&s, P0, c)).collect();
        let s = attack_with(&s, &attackers);
        advance_until(&s, |s| s.turn.step == Step::PostcombatMain)
    };
    assert_eq!(hits(&[&GRIZZLY_BEARS]).exile.len(), 0);
    assert_eq!(hits(&[&ORCISH_MECHANICS, &GRIZZLY_BEARS]).exile.len(), 1);
    let s = hits(&[&MORIA_MARAUDER]);
    assert_eq!(s.exile.len(), 2);
    // Played from exile this turn.
    let forest = exiled(&s, &FOREST);
    let s = act(&s, GameAction::play_land(P0, forest).build());
    assert!(on_bf(&s, P0, &FOREST));
}

/// "Whenever this creature attacks, another target creature you control
/// gets +2/+0 and gains trample until end of turn."
#[test]
fn oliphaunt_pumps_another_creature_as_it_attacks() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[OLIPHAUNT, GRIZZLY_BEARS, SAVANNAH_LIONS])
        .build();
    let oliphaunt = bf(&s, P0, &OLIPHAUNT);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert!(s.has_keyword(oliphaunt, Keyword::Trample));
    let s = attack(&s, P0, &[oliphaunt], P1);
    assert!(refuses_target(&s, oliphaunt), "another");
    let s = aim(&s, bears);
    assert_eq!(pt(&s, bears), (4, 2));
    assert!(s.has_keyword(bears, Keyword::Trample));
}

/// "Mountaincycling {1}": any card with the land type Mountain.
#[test]
fn oliphaunt_mountaincycles_for_any_mountain() {
    let s = plenty(
        Scenario::new()
            .hand(P0, &[OLIPHAUNT])
            .library(P0, &[FOREST, MOUNTAIN, TAIGA]),
        P0,
    )
    .build();
    let card = s.find_in_hand(P0, &OLIPHAUNT).unwrap();
    let i = ability_index(&s, card, "cycling");
    let s = activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap();
    assert!(s.find_in_graveyard(P0, &OLIPHAUNT).is_some());
    let s = resolve_top(&s);
    let taiga = find_in_library(&s, P0, &TAIGA).unwrap();
    let s = choose(&s, P0, vec![taiga]);
    assert!(s.find_in_hand(P0, &TAIGA).is_some());
    assert_eq!(s.player(P0).hand.len(), 1, "no draw");
}

/// "This creature can't block unless you control a Goblin or Orc" (the
/// attacking player's don't count).
#[test]
fn olog_hai_crusher_needs_a_goblin_or_orc_to_block() {
    for (friend, can) in [
        (GRIZZLY_BEARS, false),
        (RAGING_GOBLIN, true),
        (ORCISH_MECHANICS, true),
    ] {
        let s = Scenario::new()
            .battlefield(P0, &[GOBLIN_PIKER])
            .battlefield(P1, &[OLOG_HAI_CRUSHER, friend])
            .build();
        let piker = bf(&s, P0, &GOBLIN_PIKER);
        let crusher = bf(&s, P1, &OLOG_HAI_CRUSHER);
        assert!(s.has_keyword(crusher, Keyword::Trample));
        let s = attack_with(&s, &[piker]);
        let blocks = try_declare_blocks(&s, P1, &[(crusher, piker)]);
        assert_eq!(blocks.is_ok(), can);
    }
}

/// "As an additional cost to cast this spell, discard a card. Draw two
/// cards and create a 1/1 white Human Soldier creature token."
#[test]
fn quarrels_end_discards_draws_two_and_makes_a_soldier() {
    let s = plenty(
        Scenario::new()
            .hand(P0, &[QUARRELS_END, FOREST])
            .library(P0, &[ISLAND, SWAMP]),
        P0,
    )
    .build();
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    assert!(try_cast(&s, P0, &QUARRELS_END, vec![], Payment::from_pool()).is_err());
    let s = resolve_top(&cast(
        &s,
        P0,
        &QUARRELS_END,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Discard(forest)],
            ..Payment::from_pool()
        },
    ));
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert_eq!(s.player(P0).hand.len(), 2);
    let soldier = s.find_on_battlefield_named(P0, SOLDIER).unwrap();
    assert_eq!(pt(&s, soldier), (1, 1));
}

/// "Create two 1/1 white Human Soldier creature tokens. Humans you control
/// gain haste until end of turn", the tokens among them.
#[test]
fn rally_at_the_hornburg_makes_hasty_soldiers() {
    let s = plenty(
        Scenario::new()
            .hand(P0, &[RALLY_AT_THE_HORNBURG])
            .battlefield(P0, &[ELITE_VANGUARD, GRIZZLY_BEARS])
            .battlefield(P1, &[ELITE_VANGUARD]),
        P0,
    )
    .build();
    let s = play(&s, &RALLY_AT_THE_HORNBURG, vec![]);
    assert_eq!(named_count(&s, P0, SOLDIER), 2);
    let hasty = |id| s.has_keyword(id, Keyword::Haste);
    assert!(
        s.permanents()
            .filter(|o| o.card.name == SOLDIER)
            .all(|o| hasty(o.id))
    );
    assert!(hasty(bf(&s, P0, &ELITE_VANGUARD)));
    assert!(!hasty(bf(&s, P0, &GRIZZLY_BEARS)));
    assert!(!hasty(bf(&s, P1, &ELITE_VANGUARD)));
}

/// "2 damage to any target. The Ring tempts you", unless its target is
/// gone (ruling). You choose the Ring-bearer.
#[test]
fn rangers_firebrand_burns_and_tempts() {
    let s = plenty(
        Scenario::new()
            .hand(P0, &[RANGERS_FIREBRAND, SHOCK])
            .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
            .battlefield(P1, &[ELITE_VANGUARD]),
        P0,
    )
    .build();
    let giant = bf(&s, P0, &HILL_GIANT);
    let hit = play(&s, &RANGERS_FIREBRAND, vec![Target::Player(P1)]);
    assert_eq!(hit.player(P1).life, 18);
    assert_eq!(bearer(&choose(&hit, P0, vec![giant])), Some(giant));
    let vanguard = || vec![Target::Object(bf(&s, P1, &ELITE_VANGUARD))];
    let s = cast(&s, P0, &RANGERS_FIREBRAND, vanguard(), Payment::from_pool());
    let s = play(&s, &SHOCK, vanguard());
    assert!(s.stack.is_empty() && s.pending.is_none());
    assert_eq!(s.player(P0).ring_tempted, 0);
}

/// The Ring tempts you as Relentless Rohirrim enters, and as Rohirrim
/// Lancer (menace) dies, with a creature to choose or not.
#[test]
fn relentless_rohirrim_and_rohirrim_lancer_tempt() {
    let s = plenty(
        Scenario::new()
            .hand(P0, &[RELENTLESS_ROHIRRIM, SHOCK])
            .battlefield(P0, &[ROHIRRIM_LANCER]),
        P0,
    )
    .build();
    let lancer = bf(&s, P0, &ROHIRRIM_LANCER);
    assert!(s.has_keyword(lancer, Keyword::Menace));
    let entered = play(&s, &RELENTLESS_ROHIRRIM, vec![]);
    let rohirrim = bf(&entered, P0, &RELENTLESS_ROHIRRIM);
    assert_eq!(pt(&entered, rohirrim), (4, 3));
    assert_eq!(
        bearer(&choose(&entered, P0, vec![rohirrim])),
        Some(rohirrim)
    );
    let s = play(&s, &SHOCK, vec![Target::Object(lancer)]);
    assert_eq!(s.player(P0).ring_tempted, 1);
    assert_eq!(bearer(&s), None);
}

/// "Creatures you control have haste. Legendary creatures you control get
/// +1/+0."
#[test]
fn rising_of_the_day_hastens_and_honours_legends() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[RISING_OF_THE_DAY, GRIZZLY_BEARS, ISAMARU_HOUND_OF_KONDA],
        )
        .battlefield(P1, &[JEDIT_OJANEN])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let dog = bf(&s, P0, &ISAMARU_HOUND_OF_KONDA);
    let jedit = bf(&s, P1, &JEDIT_OJANEN);
    assert!(s.has_keyword(bears, Keyword::Haste) && s.has_keyword(dog, Keyword::Haste));
    assert!(!s.has_keyword(jedit, Keyword::Haste));
    assert_eq!(
        (pt(&s, bears), pt(&s, dog), pt(&s, jedit)),
        ((2, 2), (3, 2), (5, 5))
    );
}

/// "+1/+0 and gains first strike until end of turn. If it's a Goblin or
/// Orc, it also gains haste."
#[test]
fn rush_the_room_hastens_goblins_and_orcs() {
    let s = plenty(
        Scenario::new()
            .hand(P0, &[RUSH_THE_ROOM])
            .battlefield(P0, &[GRIZZLY_BEARS, GOBLIN_PIKER, ORCISH_MECHANICS]),
        P0,
    )
    .build();
    for (card, power, haste) in [
        (&GRIZZLY_BEARS, 3, false),
        (&GOBLIN_PIKER, 3, true),
        (&ORCISH_MECHANICS, 2, true),
    ] {
        let on = bf(&s, P0, card);
        let s = play(&s, &RUSH_THE_ROOM, vec![Target::Object(on)]);
        assert_eq!(s.power(on), Some(power));
        assert!(s.has_keyword(on, Keyword::FirstStrike));
        assert_eq!(s.has_keyword(on, Keyword::Haste), haste);
    }
}

/// "3 damage to target creature. That creature loses indestructible until
/// end of turn. If that creature would die this turn, exile it instead":
/// from anything, and even if the damage was prevented (rulings).
#[test]
fn smite_the_deathless_exiles_what_would_die() {
    let s = plenty(
        Scenario::new()
            .hand(P0, &[SMITE_THE_DEATHLESS, HEALING_SALVE, MURDER])
            .battlefield(P1, &[DARKSTEEL_MYR, HILL_GIANT]),
        P0,
    )
    .build();
    let myr = bf(&s, P1, &DARKSTEEL_MYR);
    let giant = bf(&s, P1, &HILL_GIANT);
    let smitten = play(&s, &SMITE_THE_DEATHLESS, vec![Target::Object(myr)]);
    assert!(!on_bf(&smitten, P1, &DARKSTEEL_MYR));
    exiled(&smitten, &DARKSTEEL_MYR);
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &HEALING_SALVE,
        vec![Target::Object(giant)],
        Payment::from_pool(),
        Some(1),
    ));
    let s = play(&s, &SMITE_THE_DEATHLESS, vec![Target::Object(giant)]);
    assert!(on_bf(&s, P1, &HILL_GIANT), "the damage was prevented");
    let s = play(&s, &MURDER, vec![Target::Object(giant)]);
    exiled(&s, &HILL_GIANT);
}

/// "When this enchantment enters, it deals X damage to each creature.
/// Whenever one or more creatures your opponents control die, you create a
/// Treasure token", only once each turn.
#[test]
fn spiteful_banditry_sweeps_and_pays_once_a_turn() {
    let s = plenty(
        Scenario::new()
            .hand(P0, &[SPITEFUL_BANDITRY, LIGHTNING_BOLT])
            .battlefield(P0, &[SAVANNAH_LIONS])
            .battlefield(P1, &[GRIZZLY_BEARS, ELITE_VANGUARD, HILL_GIANT]),
        P0,
    )
    .build();
    let at = |x| {
        let s = cast_x(&s, P0, &SPITEFUL_BANDITRY, vec![], x, Payment::from_pool());
        resolve_stack(&s)
    };
    let swept = at(2);
    assert!(!on_bf(&swept, P0, &SAVANNAH_LIONS), "each creature");
    assert!(!on_bf(&swept, P1, &GRIZZLY_BEARS));
    assert_eq!(named_count(&swept, P0, TREASURE), 1, "for both of them");
    let bolt = |s: &GameState| {
        let giant = bf(s, P1, &HILL_GIANT);
        play(s, &LIGHTNING_BOLT, vec![Target::Object(giant)])
    };
    assert_eq!(named_count(&bolt(&swept), P0, TREASURE), 1);
    let none = at(0);
    assert_eq!(named_count(&none, P0, TREASURE), 0);
    assert_eq!(named_count(&bolt(&none), P0, TREASURE), 1);
}

/// Your own creatures dying don't trigger it.
#[test]
fn spiteful_banditry_ignores_your_creatures() {
    let s = plenty(
        Scenario::new()
            .hand(P0, &[SHOCK])
            .battlefield(P0, &[SPITEFUL_BANDITRY, GRIZZLY_BEARS]),
        P0,
    )
    .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = play(&s, &SHOCK, vec![Target::Object(bears)]);
    assert_eq!(named_count(&s, P0, TREASURE), 0);
}

/// "Create a Treasure token. Amass Orcs 2": a 0/0 black Orc Army with two
/// +1/+1 counters.
#[test]
fn swarming_of_moria_makes_a_treasure_and_an_army() {
    let s = plenty(Scenario::new().hand(P0, &[SWARMING_OF_MORIA]), P0).build();
    let s = play(&s, &SWARMING_OF_MORIA, vec![]);
    assert_eq!(named_count(&s, P0, TREASURE), 1);
    let army = army(&s);
    let c = s.characteristics(army).unwrap();
    assert!(c.has_subtype("Orc") && c.has_subtype("Army"));
    assert_eq!(pt(&s, army), (2, 2));
}

/// Chapter I: up to one target creature can't block for as long as you
/// control the Saga, and the Ring tempts you either way.
#[test]
fn there_and_back_again_first_chapter() {
    let s = plenty(
        Scenario::new()
            .hand(P0, &[THERE_AND_BACK_AGAIN, DISENCHANT])
            .battlefield(P0, &[GOBLIN_PIKER])
            .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT]),
        P0,
    )
    .build();
    let piker = bf(&s, P0, &GOBLIN_PIKER);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = play(&s, &THERE_AND_BACK_AGAIN, vec![]);
    let nobody = resolve_top(&choose_targets(&s, P0, vec![]));
    assert_eq!(bearer(&nobody), Some(piker));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert_eq!(bearer(&s), Some(piker));
    let blocks = |s: &GameState| {
        try_declare_blocks(&attack_with(s, &[piker]), P1, &[(bears, piker)]).is_ok()
    };
    assert!(blocks(&nobody));
    assert!(!blocks(&s));
    let saga = bf(&s, P0, &THERE_AND_BACK_AGAIN);
    let s = play(&s, &DISENCHANT, vec![Target::Object(saga)]);
    assert!(blocks(&s), "the Saga is gone");
}

/// Chapter II finds a Mountain card (untapped), chapter III makes Smaug,
/// whose death makes fourteen Treasures.
#[test]
fn there_and_back_again_finds_a_mountain_then_smaug() {
    let s = plenty(
        Scenario::new()
            .step(Step::Draw)
            .battlefield(P0, &[THERE_AND_BACK_AGAIN])
            .library(P0, &[FOREST, FOREST, TAIGA, SWAMP]),
        P0,
    )
    .build();
    let chapter = |s: &GameState| {
        let s = advance_until(s, |s| {
            s.turn.step == Step::PrecombatMain && !s.stack.is_empty()
        });
        resolve_stack(&s)
    };
    let s = chapter(&s);
    let taiga = find_in_library(&s, P0, &TAIGA).unwrap();
    let s = choose(&s, P0, vec![taiga]);
    assert!(!s.object(bf(&s, P0, &TAIGA)).unwrap().tapped);

    let s = Scenario::new()
        .step(Step::Draw)
        .battlefield(P0, &[THERE_AND_BACK_AGAIN, SWAMP, SWAMP, SWAMP])
        .counters(P0, &THERE_AND_BACK_AGAIN, CounterKind::lore(), 1)
        .hand(P0, &[MURDER])
        .build();
    let s = chapter(&s);
    assert!(!on_bf(&s, P0, &THERE_AND_BACK_AGAIN));
    let smaug = s
        .permanents()
        .find(|o| o.card.name.starts_with("Smaug"))
        .unwrap()
        .id;
    assert_eq!(pt(&s, smaug), (6, 6));
    assert!(s.has_keyword(smaug, Keyword::Flying) && s.has_keyword(smaug, Keyword::Haste));
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let s = cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(smaug)],
        Payment::tap(&swamps),
    );
    assert_eq!(named_count(&resolve_stack(&s), P0, TREASURE), 14);
}

/// "Whenever this creature or another creature you control with power 4 or
/// greater dies, amass Orcs 2."
#[test]
fn warbeast_of_gorgoroth_avenges_the_big_ones() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[WARBEAST_OF_GORGOROTH, LADY_ORCA, GRIZZLY_BEARS])
            .battlefield(P1, &[JEDIT_OJANEN])
            .hand(P0, &[MURDER, DAY_OF_JUDGMENT]),
        P0,
    )
    .build();
    let murder = |player, card: &OracleId| {
        let s = play(&s, &MURDER, vec![Target::Object(bf(&s, player, card))]);
        named_count(&s, P0, ARMY)
    };
    assert_eq!(murder(P0, &LADY_ORCA), 1);
    assert_eq!(murder(P0, &WARBEAST_OF_GORGOROTH), 1);
    assert_eq!(murder(P0, &GRIZZLY_BEARS), 0, "power 2");
    assert_eq!(murder(P1, &JEDIT_OJANEN), 0, "an opponent's");
    // Ruling: once for each that dies at the same time.
    let s = play(&s, &DAY_OF_JUDGMENT, vec![]);
    assert_eq!(pt(&s, army(&s)), (4, 4));
}

/// Two creatures dealing a third damage at the same time deal it excess
/// damage once: the difference between their total and lethal (120.10).
#[test]
fn fall_of_cair_andros_triggers_once_for_simultaneous_damage() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[FALL_OF_CAIR_ANDROS, GRIZZLY_BEARS, HILL_GIANT])
            .battlefield(P1, &[ELITE_VANGUARD])
            .hand(P0, &[BAND_TOGETHER]),
        P0,
    )
    .build();
    let targets = [
        bf(&s, P0, &GRIZZLY_BEARS),
        bf(&s, P0, &HILL_GIANT),
        bf(&s, P1, &ELITE_VANGUARD),
    ];
    let s = resolve_top(&cast(
        &s,
        P0,
        &BAND_TOGETHER,
        targets.map(Target::Object).to_vec(),
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 1);
    let s = resolve_stack(&s);
    assert_eq!(pt(&s, army(&s)), (4, 4));
}

/// Glóin, Dwarf Emissary: a Treasure for the turn's first historic spell,
/// and a Treasure to goad a creature.
#[test]
fn gloin_dwarf_emissary_stirs_up_trouble() {
    let s = Scenario::new()
        .battlefield(P0, &[GLOIN_DWARF_EMISSARY])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[ORNITHOPTER, SOL_RING])
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_stack(&play(&s, &ORNITHOPTER, vec![]));
    assert_eq!(named_count(&s, P0, "Treasure Token"), 1);
    let s = resolve_stack(&play(&s, &SOL_RING, vec![]));
    assert_eq!(named_count(&s, P0, "Treasure Token"), 1);
    let gloin = bf(&s, P0, &GLOIN_DWARF_EMISSARY);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let treasure = s.find_on_battlefield_named(P0, "Treasure Token").unwrap();
    let i = ability_index(&s, gloin, "Goad target creature");
    let target = vec![Target::Object(bears)];
    let s = resolve_top(&activate(&s, P0, gloin, i, target, sacrificing(treasure)).unwrap());
    assert_eq!(s.goaders(bears), [P0]);
    assert!(s.object(gloin).unwrap().tapped);
}
