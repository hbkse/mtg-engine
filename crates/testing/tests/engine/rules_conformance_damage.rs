//! Conformance suite for damage, prevention and replacement (rules 120,
//! 614-616), written from the Comprehensive Rules text: one test per rule
//! or subrule with observable behaviour, the edge cases the rules spell
//! out (simultaneous damage, damage results by recipient, the processing
//! order, shields across simultaneous damage, effects applying once, the
//! order of several effects). Positions are built with `Scenario`, mostly
//! from ad-hoc cards that isolate the rule.

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::action::ReplacementOrder;
use mtg_engine::state::ContinuousEffectKind;
use mtg_engine::*;

// ----- Ad-hoc cards -----------------------------------------------------------

fn id(name: &str) -> OracleId {
    OracleId::new(format!("test-{}", name.to_lowercase().replace(' ', "-")))
}

/// A vanilla creature.
fn creature(name: &str, power: i32, toughness: i32) -> CardDefinition {
    CardDefinition::creature(id(name), name, "{0}", &["Beast"], power, toughness)
}

/// A creature with keywords.
fn creature_with(name: &str, power: i32, toughness: i32, keywords: &[Keyword]) -> CardDefinition {
    creature(name, power, toughness).with_keywords(keywords)
}

/// "[Name] deals N damage to any target", an instant with keywords (a
/// spell's own keywords make its damage wither, infect or lifelink damage).
fn burn(name: &str, n: i32, keywords: &[Keyword]) -> CardDefinition {
    CardDefinition::instant(id(name), name, "{0}")
        .with_keywords(keywords)
        .spell(vec![TargetSpec::any_target()], Effect::damage(n, 0))
}

/// "{T}: This deals 1 damage to any target", on a creature or an artifact.
fn pinger(def: CardDefinition) -> CardDefinition {
    def.with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::any_target()],
            Effect::damage(1, 0),
        )
        .with_text("{T}: This deals 1 damage to any target."),
    )
}

/// "Prevent the next N damage that would be dealt to any target this turn."
fn shield(n: i32) -> CardDefinition {
    shield_named("Test Shield", n)
}

fn shield_named(name: &str, n: i32) -> CardDefinition {
    CardDefinition::instant(id(&format!("{name} {n}")), name, "{0}").spell(
        vec![TargetSpec::any_target()],
        Effect::prevent_next_damage_to_target(0, Amount::Fixed(n)),
    )
}

/// "Prevent all damage target creature would deal this turn. You gain life
/// equal to the damage prevented this way" (a Hallow for creatures).
fn awe() -> CardDefinition {
    CardDefinition::instant(id("awe"), "Test Awe", "{0}").spell(
        vec![TargetSpec::creature()],
        DamageShield::dealt_by(Objects::Target(0))
            .then(Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::EventAmount,
            })
            .effect(),
    )
}

/// An enchantment with one static ability.
fn enchantment(name: &str, st: StaticAbility) -> CardDefinition {
    CardDefinition::enchantment(id(name), name, "{0}").with_ability(Ability::Static(st))
}

/// "If you would gain life, you gain twice that much life instead."
fn boon_reflection() -> CardDefinition {
    enchantment(
        "Boon",
        StaticAbility::Replace {
            event: ProposedEvent::life_gained(Who::You),
            instead: Instead::Double,
        },
    )
}

/// "If a source would deal damage to a permanent or player, it deals double
/// that damage instead."
fn doubler(name: &str) -> CardDefinition {
    enchantment(
        name,
        StaticAbility::Replace {
            event: ProposedEvent::DamageDealt {
                to: None,
                source: ObjectFilter::in_zone(FilterZone::Any),
                opponents_only: false,
                to_player: None,
                combat: None,
            },
            instead: Instead::Double,
        },
    )
}

/// "If a source would deal damage to a permanent or player, it deals half
/// that damage, rounded down, to that permanent or player instead."
fn halver(name: &str) -> CardDefinition {
    enchantment(
        name,
        StaticAbility::Replace {
            event: ProposedEvent::damage_dealt(ObjectFilter::in_zone(FilterZone::Any), None, None),
            instead: Instead::Half { round_up: false },
        },
    )
}

/// Rules 614.1a / 107.1a: "it deals half that damage, rounded down,
/// instead"; several such effects each halve (14 becomes 7, then 3, then
/// 1, Ghosts of the Innocent ruling).
#[test]
fn rule_614_1a_half_that_damage_rounded_down() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(P0, creature("Fourteen", 14, 14))
        .permanent(P0, halver("Ghosts A"))
        .permanent(P0, halver("Ghosts B"))
        .permanent(P0, halver("Ghosts C"))
        .build();
    let big = named(&s, P0, "Fourteen");
    let s = combat(&s, &[big], &[], |s| s.clone());
    assert_eq!(s.player(P1).life, 19);
}

/// Ghosts of the Innocent ruling: half of 1 rounded down is 0, so no damage
/// is dealt; and it isn't prevention: unpreventable damage is halved too.
#[test]
fn rule_614_1a_halving_isnt_prevention() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(P0, creature("One", 1, 1))
        .permanent(P0, creature("Seven", 7, 7))
        .permanent(P0, halver("Ghosts"))
        .permanent(P0, fury())
        .build();
    let one = named(&s, P0, "One");
    let seven = named(&s, P0, "Seven");
    let s = combat(&s, &[one, seven], &[], |s| s.clone());
    assert_eq!(s.player(P1).life, 17);
    let from_one = damage_events(&s).iter().filter(|e| e.0 == one).count();
    assert_eq!(from_one, 0, "0 damage isn't dealt");
}

/// "Damage can't be prevented."
fn fury() -> CardDefinition {
    enchantment("Fury", StaticAbility::damage_cant_be_prevented())
}

// ----- Flow helpers -------------------------------------------------------------

/// Passes until the stack is empty or a decision is pending.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// `player` casts the card named `name` from hand (free) and it resolves.
fn cast_named(s: &GameState, player: PlayerId, name: &str, targets: Vec<Target>) -> GameState {
    let card = s
        .find_in_hand_named(player, name)
        .unwrap_or_else(|| panic!("{name} not in hand"));
    settle(&cast_from(s, player, card, targets, Payment::from_pool()).unwrap())
}

fn named(s: &GameState, player: PlayerId, name: &str) -> ObjectId {
    s.find_on_battlefield_named(player, name)
        .unwrap_or_else(|| panic!("{name} not on the battlefield"))
}

/// P0 (active, in the declare attackers step) attacks P1 with `attackers`;
/// P1 declares `blocks` (blocker, attacker); then, with priority in the
/// declare blockers step, `before_damage` runs (P0 holds priority); then
/// both pass until the combat damage step has its first priority.
fn combat(
    s: &GameState,
    attackers: &[ObjectId],
    blocks: &[(ObjectId, ObjectId)],
    before_damage: impl FnOnce(&GameState) -> GameState,
) -> GameState {
    let s = attack(s, P0, attackers, P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let blocks = blocks
        .iter()
        .map(|&(blocker, attacker)| BlockDeclaration { blocker, attacker })
        .collect();
    let s = act(&s, GameAction::declare_blockers(P1, blocks).build());
    let s = before_damage(&s);
    advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    })
}

/// In the declare blockers step with P0 holding priority, P0 passes and
/// P1 casts `name` with `targets`; it resolves.
fn p1_casts_in_combat(s: &GameState, name: &str, targets: Vec<Target>) -> GameState {
    let s = act(s, GameAction::pass(P0));
    let card = s.find_in_hand_named(P1, name).unwrap();
    resolve_top(&cast_from(&s, P1, card, targets, Payment::from_pool()).unwrap())
}

fn damage(s: &GameState, id: ObjectId) -> i32 {
    s.object(id).unwrap().damage
}

fn counters(s: &GameState, id: ObjectId, kind: CounterKind) -> u32 {
    s.object(id).unwrap().counter(&kind)
}

/// The `DamageDealt` events this turn: (source, player, object, amount).
fn damage_events(s: &GameState) -> Vec<(ObjectId, Option<PlayerId>, Option<ObjectId>, i32)> {
    s.history
        .this_turn
        .iter()
        .filter_map(|e| match e {
            GameEvent::DamageDealt {
                source,
                player,
                object,
                amount,
                ..
            } => Some((*source, *player, *object, *amount)),
            _ => None,
        })
        .collect()
}

// ----- 120: Damage --------------------------------------------------------------

/// Rules 120.2 / 120.7: any object can deal damage, and the source of the
/// damage is the object that dealt it: a noncreature artifact's ability
/// deals the damage with the artifact as its source, not the ability.
#[test]
fn rule_120_2_an_artifact_is_the_source_of_its_abilitys_damage() {
    let rod = pinger(CardDefinition::artifact(id("Rod"), "Test Rod", "{0}"));
    let s = Scenario::new().permanent(P0, rod).build();
    let rod = named(&s, P0, "Test Rod");
    let s = settle(&activate_ping(&s, rod));
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(damage_events(&s), vec![(rod, Some(P1), None, 1)]);
}

/// Rules 120.7 / 120.3f: a lifelink creature's activated ability deals the
/// damage with the creature as its source, so lifelink applies; a spell its
/// controller casts is the source of its own damage, without lifelink.
#[test]
fn rule_120_7_the_source_of_an_abilitys_damage_is_its_object() {
    let healer = pinger(creature_with("Linker", 1, 1, &[Keyword::Lifelink]));
    let s = Scenario::new()
        .permanent(P0, healer)
        .card_in_hand(P0, burn("Zap", 2, &[]))
        .build();
    let healer = named(&s, P0, "Linker");
    let s = settle(&activate_ping(&s, healer));
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P0).life, 21, "the creature dealt it: lifelink");
    let s = cast_named(&s, P0, "Zap", vec![Target::Player(P1)]);
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(s.player(P0).life, 21, "the spell dealt it: no lifelink");
}

/// Rules 120.3a / 120.3e: damage to a player without infect is life loss;
/// damage to a creature without wither or infect is marked on it.
#[test]
fn rule_120_3a_3e_life_loss_and_marked_damage() {
    let s = Scenario::new()
        .permanent(P1, creature("Wall", 0, 4))
        .card_in_hand(P0, burn("Zap", 3, &[]))
        .card_in_hand(P0, burn("Zip", 3, &[]))
        .build();
    let wall = named(&s, P1, "Wall");
    let s = cast_named(&s, P0, "Zap", vec![Target::Player(P1)]);
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(s.player(P1).poison(), 0);
    let s = cast_named(&s, P0, "Zip", vec![Target::Object(wall)]);
    assert_eq!(damage(&s, wall), 3);
    assert_eq!(counters(&s, wall, CounterKind::MinusOneMinusOne), 0);
}

/// Rules 120.3b / 120.3d: damage from a source with infect gives a player
/// poison counters (no life loss) and puts -1/-1 counters on a creature (no
/// damage marked).
#[test]
fn rule_120_3b_3d_infect_damage() {
    let s = Scenario::new()
        .permanent(P1, creature("Wall", 0, 4))
        .card_in_hand(P0, burn("Blight", 2, &[Keyword::Infect]))
        .card_in_hand(P0, burn("Blot", 2, &[Keyword::Infect]))
        .build();
    let wall = named(&s, P1, "Wall");
    let s = cast_named(&s, P0, "Blight", vec![Target::Player(P1)]);
    assert_eq!(s.player(P1).life, 20);
    assert_eq!(s.player(P1).poison(), 2);
    let s = cast_named(&s, P0, "Blot", vec![Target::Object(wall)]);
    assert_eq!(damage(&s, wall), 0);
    assert_eq!(counters(&s, wall, CounterKind::MinusOneMinusOne), 2);
}

/// Rule 120.3d: damage from a source with wither puts -1/-1 counters on a
/// creature instead of marking damage; to a player it is still life loss
/// (120.3a).
#[test]
fn rule_120_3d_wither_damage() {
    let s = Scenario::new()
        .permanent(P1, creature("Wall", 0, 4))
        .card_in_hand(P0, burn("Wilt", 2, &[Keyword::Wither]))
        .card_in_hand(P0, burn("Welt", 2, &[Keyword::Wither]))
        .build();
    let wall = named(&s, P1, "Wall");
    let s = cast_named(&s, P0, "Wilt", vec![Target::Object(wall)]);
    assert_eq!(damage(&s, wall), 0);
    assert_eq!(counters(&s, wall, CounterKind::MinusOneMinusOne), 2);
    let s = cast_named(&s, P0, "Welt", vec![Target::Player(P1)]);
    assert_eq!(s.player(P1).life, 18);
}

/// Rules 614.16 / 120.3d / 510.2: combat damage is a turn-based action, so
/// the -1/-1 counters it puts with wither aren't put by an effect ("if an
/// effect would put one or more counters", Doubling Season); those of a
/// resolving spell's damage are.
#[test]
fn rule_614_16_wither_counters_of_combat_damage_are_not_an_effects() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P1, &[DOUBLING_SEASON])
        .permanent(P1, creature("Wall", 0, 9))
        .permanent(P0, creature_with("Ripper", 2, 2, &[Keyword::Wither]))
        .card_in_hand(P0, burn("Wilt", 2, &[Keyword::Wither]))
        .build();
    let (ripper, wall) = (named(&s, P0, "Ripper"), named(&s, P1, "Wall"));
    let s = combat(&s, &[ripper], &[(wall, ripper)], Clone::clone);
    assert_eq!(counters(&s, wall, CounterKind::MinusOneMinusOne), 2);
    let s = cast_named(&s, P0, "Wilt", vec![Target::Object(wall)]);
    assert_eq!(counters(&s, wall, CounterKind::MinusOneMinusOne), 2 + 4);
}

/// Rule 120.3c: damage to a planeswalker removes that many loyalty
/// counters, whatever the source's keywords: from an infect or wither
/// source too (120.3d is about creatures).
#[test]
fn rule_120_3c_damage_to_a_planeswalker_removes_loyalty() {
    let s = Scenario::new()
        .battlefield(P1, &[CHANDRA_NALAAR])
        .card_in_hand(P0, burn("Zap", 2, &[]))
        .card_in_hand(P0, burn("Blight", 1, &[Keyword::Infect]))
        .card_in_hand(P0, burn("Wilt", 1, &[Keyword::Wither]))
        .build();
    let chandra = s.find_on_battlefield(P1, &CHANDRA_NALAAR).unwrap();
    assert_eq!(counters(&s, chandra, CounterKind::Loyalty), 6);
    let s = cast_named(&s, P0, "Zap", vec![Target::Object(chandra)]);
    assert_eq!(counters(&s, chandra, CounterKind::Loyalty), 4);
    let s = cast_named(&s, P0, "Blight", vec![Target::Object(chandra)]);
    assert_eq!(counters(&s, chandra, CounterKind::Loyalty), 3);
    assert_eq!(counters(&s, chandra, CounterKind::MinusOneMinusOne), 0);
    let s = cast_named(&s, P0, "Wilt", vec![Target::Object(chandra)]);
    assert_eq!(counters(&s, chandra, CounterKind::Loyalty), 2);
    assert_eq!(s.player(P1).life, 20);
    assert_eq!(s.player(P1).poison(), 0);
}

/// Rule 120.3f: lifelink damage makes its controller gain that much life in
/// addition to the damage's other results, whatever the recipient: a
/// planeswalker, or a player given poison counters by infect.
#[test]
fn rule_120_3f_lifelink_with_any_recipient() {
    let s = Scenario::new()
        .battlefield(P1, &[CHANDRA_NALAAR])
        .card_in_hand(P0, burn("Mend", 2, &[Keyword::Lifelink]))
        .card_in_hand(P0, burn("Blight", 3, &[Keyword::Lifelink, Keyword::Infect]))
        .build();
    let chandra = s.find_on_battlefield(P1, &CHANDRA_NALAAR).unwrap();
    let s = cast_named(&s, P0, "Mend", vec![Target::Object(chandra)]);
    assert_eq!(counters(&s, chandra, CounterKind::Loyalty), 4);
    assert_eq!(s.player(P0).life, 22);
    let s = cast_named(&s, P0, "Blight", vec![Target::Player(P1)]);
    assert_eq!(s.player(P1).poison(), 3);
    assert_eq!(s.player(P1).life, 20);
    assert_eq!(s.player(P0).life, 25);
}

/// Rules 120.3f / 615.1 / 615.1a / 615.6: prevented lifelink damage is never dealt, so no
/// life is gained.
#[test]
fn rule_120_3f_prevented_lifelink_damage_gains_nothing() {
    let shelter = enchantment(
        "Shelter",
        StaticAbility::Prevent {
            combat: None,
            to: Some(ObjectFilter::creature()),
            to_player: None,
            from: None,
            amount: Default::default(),
            then: None,
        },
    );
    let s = Scenario::new()
        .permanent(P1, shelter)
        .permanent(P1, creature("Wall", 0, 4))
        .card_in_hand(P0, burn("Mend", 2, &[Keyword::Lifelink]))
        .build();
    let wall = named(&s, P1, "Wall");
    let s = cast_named(&s, P0, "Mend", vec![Target::Object(wall)]);
    assert_eq!(damage(&s, wall), 0);
    assert_eq!(s.player(P0).life, 20);
}

/// Rules 120.4 / 120.4b / 120.4c, the first example: a 3/3 with wither and lifelink blocked by
/// a 2/2 that a spell shields from the next 2 damage, its controller with
/// "if you would gain life, you gain twice that much life instead": the 2/2
/// gets one -1/-1 counter, the active player gains 2 life (1 doubled), and
/// 2 damage is marked on the 3/3.
#[test]
fn rule_120_4_damage_is_prevented_then_processed_then_its_results_replaced() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(P0, boon_reflection())
        .permanent(
            P0,
            creature_with(
                "Withering Linker",
                3,
                3,
                &[Keyword::Wither, Keyword::Lifelink],
            ),
        )
        .permanent(P1, creature("Bear", 2, 2))
        .card_in_hand(P1, shield(2))
        .build();
    let attacker = named(&s, P0, "Withering Linker");
    let bear = named(&s, P1, "Bear");
    let s = combat(&s, &[attacker], &[(bear, attacker)], |s| {
        p1_casts_in_combat(s, "Test Shield", vec![Target::Object(bear)])
    });
    assert_eq!(counters(&s, bear, CounterKind::MinusOneMinusOne), 1);
    assert_eq!(damage(&s, bear), 0);
    assert!(s.object(bear).is_some(), "a 1/1 now");
    assert_eq!(s.player(P0).life, 22);
    assert_eq!(damage(&s, attacker), 2);
}

/// Rules 120.4 / 120.4b / 120.4c / 615.5, the second example: the defending player at 2 life with a
/// creature and Worship, attacked by two unblocked 5/5s, one of them under
/// "prevent all damage it would deal; you gain life equal to the damage
/// prevented this way". The event is [lose 5 life, gain 5 life], which
/// wouldn't reduce the life total below 1, so Worship doesn't apply: the
/// player ends at 2, whichever attacker was shielded.
#[test]
fn rule_120_4_results_of_simultaneous_damage_are_processed_together() {
    for shielded in [0, 1] {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .life(P1, 2)
            .battlefield(P1, &[WORSHIP])
            .permanent(P1, creature("Wall", 0, 4))
            .permanent(P0, creature("First Giant", 5, 5))
            .permanent(P0, creature("Second Giant", 5, 5))
            .card_in_hand(P1, awe())
            .build();
        let giants = [named(&s, P0, "First Giant"), named(&s, P0, "Second Giant")];
        let s = combat(&s, &giants, &[], |s| {
            p1_casts_in_combat(s, "Test Awe", vec![Target::Object(giants[shielded])])
        });
        assert_eq!(s.player(P1).life, 2, "shielding giant {shielded}");
    }
}

/// Rule 120.5: damage doesn't destroy a creature; the state-based action
/// does, for lethal damage. An indestructible creature dealt lethal damage
/// stays with the damage marked.
#[test]
fn rule_120_5_damage_doesnt_destroy() {
    let s = Scenario::new()
        .permanent(
            P1,
            creature_with("Statue", 2, 2, &[Keyword::Indestructible]),
        )
        .permanent(P1, creature("Bear", 2, 2))
        .card_in_hand(P0, burn("Zap", 3, &[]))
        .card_in_hand(P0, burn("Zip", 3, &[]))
        .build();
    let statue = named(&s, P1, "Statue");
    let bear = named(&s, P1, "Bear");
    let s = cast_named(&s, P0, "Zap", vec![Target::Object(statue)]);
    assert_eq!(damage(&s, statue), 3);
    let s = cast_named(&s, P0, "Zip", vec![Target::Object(bear)]);
    assert!(s.object(bear).is_none());
    assert!(s.find_in_graveyard_named(P1, "Bear").is_some());
}

/// Rules 120.8 / 614.7 / 614.7a: a source that would deal 0 damage deals none: a
/// 0-power attacker triggers no "deals combat damage to a player"
/// ability, a damage doubler has nothing to double, and a "prevent the
/// next 1 damage" shield isn't used up.
#[test]
fn rule_120_8_zero_damage_isnt_dealt() {
    let zero = creature("Zero", 0, 3).with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::attached_self(),
                Some(true),
                DamageRecipient::Player(Who::Opponent),
            ),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever this creature deals combat damage to a player, draw a card."),
    );
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(P0, zero)
        .permanent(P0, doubler("Furnace"))
        .unknown_library(P0, 3)
        .card_in_hand(P1, shield(1))
        .build();
    let zero = named(&s, P0, "Zero");
    let hand = s.player(P0).hand.len();
    let s = combat(&s, &[zero], &[], |s| {
        p1_casts_in_combat(s, "Test Shield", vec![Target::Player(P1)])
    });
    assert!(s.stack.is_empty(), "nothing triggered");
    assert_eq!(s.player(P0).hand.len(), hand);
    assert_eq!(s.player(P1).life, 20);
    assert!(damage_events(&s).is_empty());
    let shield_left = s.continuous_effects.iter().any(
        |e| matches!(&e.kind, ContinuousEffectKind::PreventionShield(sh) if sh.amount == Some(1)),
    );
    assert!(shield_left, "the shield is still whole");
}

/// Rule 120.9: "whenever [this] deals damage, you gain that much life"
/// counts only the damage its source dealt, not damage other sources dealt
/// at the same time.
#[test]
fn rule_120_9_the_damage_dealt_is_only_the_sources() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(P0, creature("Linked", 2, 2))
        .permanent(P0, creature("Other", 3, 3))
        .attached(P0, &SPIRIT_LINK, P0, &id("Linked"))
        .build();
    let linked = named(&s, P0, "Linked");
    let other = named(&s, P0, "Other");
    let s = combat(&s, &[linked, other], &[], |s| s.clone());
    assert_eq!(s.player(P1).life, 15);
    let s = settle(&s);
    assert_eq!(s.player(P0).life, 22);
}

// ----- 614: Replacement effects ------------------------------------------------

/// Rule 614.1d: "[this permanent] enters tapped" and "[objects] enter
/// tapped" are replacement effects: the permanent is tapped as it enters.
#[test]
fn rule_614_1d_enters_tapped() {
    let s = Scenario::new()
        .battlefield(P0, &[AUTHORITY_OF_THE_CONSULS])
        .hand(P0, &[RUSTED_SENTINEL])
        .card_in_hand(P1, creature("Bear", 2, 2))
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &RUSTED_SENTINEL,
        vec![],
        Payment::from_pool(),
    ));
    let sentinel = s.find_on_battlefield(P0, &RUSTED_SENTINEL).unwrap();
    assert!(s.object(sentinel).unwrap().tapped);
    // P1's creature enters tapped under Authority of the Consuls.
    let s = Scenario::new()
        .battlefield(P0, &[AUTHORITY_OF_THE_CONSULS])
        .active_player(P1)
        .card_in_hand(P1, creature("Bear", 2, 2))
        .build();
    let s = cast_named(&s, P1, "Bear", vec![]);
    assert!(s.object(named(&s, P1, "Bear")).unwrap().tapped);
}

/// Rule 614.12, its third example: "permanents enter tapped" doesn't apply
/// to the permanent that has it as it enters (it isn't on the battlefield
/// yet), but applies to a permanent entering afterward.
#[test]
fn rule_614_12_a_general_enters_effect_doesnt_affect_itself() {
    let orb = CardDefinition::artifact(id("Orb"), "Test Orb", "{0}").with_ability(Ability::Static(
        StaticAbility::EntersTapped {
            filter: ObjectFilter::permanent(),
        },
    ));
    let s = Scenario::new()
        .card_in_hand(P0, orb)
        .card_in_hand(P0, creature("Bear", 2, 2))
        .build();
    let s = cast_named(&s, P0, "Test Orb", vec![]);
    assert!(!s.object(named(&s, P0, "Test Orb")).unwrap().tapped);
    let s = cast_named(&s, P0, "Bear", vec![]);
    assert!(s.object(named(&s, P0, "Bear")).unwrap().tapped);
}

/// Rule 614.12 (Fatehold Annex's ruling): "this land enters tapped unless
/// you control a planeswalker" is judged before the event, so a
/// planeswalker entering at the same time isn't counted, in whichever
/// order the two are put onto the battlefield; one already there is.
#[test]
fn rule_614_12_permanents_entering_together_dont_count_for_entering_tapped() {
    let annex = || {
        CardDefinition::land(id("Annex"), "Test Annex").with_ability(Ability::as_long_as(
            Condition::Not(Box::new(Condition::AmountAtLeast {
                amount: Amount::Aggregate {
                    over: Objects::Matching(
                        ObjectFilter::permanent()
                            .with_type(CardType::Planeswalker)
                            .you_control(),
                    ),
                    what: Aggregate::Count,
                },
                n: 1,
            })),
            StaticAbility::EntersTapped {
                filter: ObjectFilter::attached_self(),
            },
        ))
    };
    let walker = || CardDefinition::planeswalker(id("Walker"), "Test Walker", "{0}", "Test", 3);
    let reanimate = || {
        CardDefinition::sorcery(id("Return"), "Test Return", "{0}").spell(
            vec![],
            Effect::put_onto_battlefield(Objects::Matching(
                ObjectFilter::card_in_graveyard().you_control(),
            )),
        )
    };
    let together = |first: CardDefinition, second: CardDefinition| {
        let s = Scenario::new()
            .card_in_graveyard(P0, first)
            .card_in_graveyard(P0, second)
            .card_in_hand(P0, reanimate())
            .build();
        let s = cast_named(&s, P0, "Test Return", vec![]);
        named(&s, P0, "Test Walker");
        s.object(named(&s, P0, "Test Annex")).unwrap().tapped
    };
    assert!(together(walker(), annex()), "walker first");
    assert!(together(annex(), walker()), "annex first");
    let s = Scenario::new()
        .permanent(P0, walker())
        .card_in_graveyard(P0, annex())
        .card_in_hand(P0, reanimate())
        .build();
    let s = cast_named(&s, P0, "Test Return", vec![]);
    assert!(!s.object(named(&s, P0, "Test Annex")).unwrap().tapped);
}

/// Rules 614.2 / 609.7: a replacement effect that applies to damage from a
/// source checks that source: Torbran adds 2 to a red source its
/// controller controls dealing damage to an opponent, not to a colorless
/// source or an opponent's red source.
#[test]
fn rule_614_2_a_replacement_of_damage_from_a_source_checks_the_source() {
    let rod = pinger(CardDefinition::artifact(id("Rod"), "Test Rod", "{0}"));
    let s = Scenario::new()
        .battlefield(P0, &[TORBRAN_THANE_OF_RED_FELL])
        .permanent(P0, rod)
        .hand(P0, &[LIGHTNING_BOLT])
        .hand(P1, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .mana(P1, ManaType::Red, 1)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 15, "3 plus 2");
    let rod = named(&s, P0, "Test Rod");
    let s = settle(&activate_ping(&s, rod));
    assert_eq!(s.player(P1).life, 14, "a colorless source: 1");
    // P1's Shock at P0 in response to nothing: P1 casts it on P0's turn.
    let s = act(&s, GameAction::pass(P0));
    let s = settle(&cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 18, "an opponent's red source: 2");
}

/// Rules 614.4 / 615.4 / 615.3: a prevention effect created after the
/// damage was dealt doesn't go back in time; it lasts until used up and
/// prevents the next damage.
#[test]
fn rule_614_4_effects_dont_go_back_in_time() {
    let s = Scenario::new()
        .card_in_hand(P0, burn("Zap", 3, &[]))
        .card_in_hand(P0, burn("Zip", 3, &[]))
        .card_in_hand(P0, shield(3))
        .build();
    let s = cast_named(&s, P0, "Zap", vec![Target::Player(P1)]);
    assert_eq!(s.player(P1).life, 17);
    let s = cast_named(&s, P0, "Test Shield", vec![Target::Player(P1)]);
    assert_eq!(s.player(P1).life, 17, "the damage stays dealt");
    let s = cast_named(&s, P0, "Zip", vec![Target::Player(P1)]);
    assert_eq!(s.player(P1).life, 17, "the shield prevents the next damage");
}

/// Rule 614.5, its example: two "deals double that damage instead" effects
/// make 2 damage 8: each applies once to the event, including the event it
/// modified.
#[test]
fn rule_614_5_each_replacement_applies_once() {
    let s = Scenario::new()
        .permanent(P0, doubler("Furnace"))
        .permanent(P0, doubler("Kiln"))
        .card_in_hand(P0, burn("Zap", 2, &[]))
        .build();
    let s = cast_named(&s, P0, "Zap", vec![Target::Player(P1)]);
    assert_eq!(s.player(P1).life, 12);
}

/// Rules 614.6 / 615.6: the modified event is what happens and what
/// triggers: lifelink damage doubled gains the doubled amount; damage that
/// is fully prevented never happens, so "whenever this is dealt damage"
/// doesn't trigger.
#[test]
fn rule_614_6_the_modified_event_happens_instead() {
    let sore = creature("Sore", 0, 6).with_ability(
        Ability::triggered(
            Trigger::dealt_damage(ObjectFilter::attached_self()),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever this creature is dealt damage, draw a card."),
    );
    let s = Scenario::new()
        .permanent(P0, doubler("Furnace"))
        .permanent(P1, sore)
        .unknown_library(P1, 3)
        .card_in_hand(P0, burn("Mend", 2, &[Keyword::Lifelink]))
        .card_in_hand(P0, burn("Zap", 2, &[]))
        .card_in_hand(P0, shield(10))
        .build();
    let sore = named(&s, P1, "Sore");
    let s = cast_named(&s, P0, "Mend", vec![Target::Object(sore)]);
    assert_eq!(damage(&s, sore), 4);
    assert_eq!(s.player(P0).life, 24, "lifelink gains the doubled damage");
    let hand = s.player(P1).hand.len();
    assert_eq!(hand, 1, "the trigger drew a card");
    let s = cast_named(&s, P0, "Test Shield", vec![Target::Object(sore)]);
    let s = cast_named(&s, P0, "Zap", vec![Target::Object(sore)]);
    assert_eq!(damage(&s, sore), 4);
    assert_eq!(s.player(P1).hand.len(), hand, "no damage, no trigger");
}

/// Rules 614.15 / 616.1a: a self-replacement effect ("deals 2 damage; if
/// [condition], it deals 4 damage instead") is applied before other
/// replacement effects: with Torbran's "plus 2", 4 + 2 = 6, not the 4 that
/// replacing a modified 2 + 2 would give.
#[test]
fn rule_614_15_a_self_replacement_applies_first() {
    let blast = CardDefinition::instant(id("Blast"), "Test Blast", "{R}").spell(
        vec![TargetSpec::player()],
        Effect::If {
            condition: Condition::YourTurn,
            then: Box::new(Effect::damage(4, 0)),
            otherwise: Some(Box::new(Effect::damage(2, 0))),
        },
    );
    let s = Scenario::new()
        .battlefield(P0, &[TORBRAN_THANE_OF_RED_FELL])
        .card_in_hand(P0, blast)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = cast_named(&s, P0, "Test Blast", vec![Target::Player(P1)]);
    assert_eq!(s.player(P1).life, 14);
}

/// Rule 614.16: "if one or more counters would be put on a permanent"
/// applies when another replacement or prevention effect puts them, not
/// only a resolving spell: a prevention effect that puts +1/+1 counters
/// instead of damage puts one more under such an effect.
#[test]
fn rule_614_16_counters_put_by_another_replacement_are_modified() {
    let absorber =
        creature("Absorber", 5, 5).with_ability(Ability::Static(StaticAbility::Prevent {
            combat: None,
            to: Some(ObjectFilter::attached_self()),
            from: None,
            to_player: None,
            amount: Default::default(),
            then: Some(Box::new(Effect::PutCounters {
                on: Objects::This,
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::EventAmount,
            })),
        }));
    let scales = enchantment(
        "Scales",
        StaticAbility::Replace {
            event: ProposedEvent::counters_put(
                ObjectFilter::creature().you_control(),
                Some(CounterKind::PlusOnePlusOne),
                Who::Any,
            ),
            instead: Instead::plus(1),
        },
    );
    let s = Scenario::new()
        .permanent(P1, absorber)
        .permanent(P1, scales)
        .card_in_hand(P0, burn("Zap", 3, &[]))
        .build();
    let absorber = named(&s, P1, "Absorber");
    let s = cast_named(&s, P0, "Zap", vec![Target::Object(absorber)]);
    assert_eq!(damage(&s, absorber), 0);
    assert_eq!(counters(&s, absorber, CounterKind::PlusOnePlusOne), 4);
}

/// Rules 614.17 / 614.17a / 614.17c: "players can't gain life" isn't a
/// replacement effect, but an event that can't happen can't be replaced by
/// one either: "if you would gain life, draw that many cards instead" has
/// nothing to replace. Created after a life gain, it doesn't undo it.
#[test]
fn rule_614_17_an_event_that_cant_happen_isnt_replaced() {
    let study = enchantment(
        "Study",
        StaticAbility::Replace {
            event: ProposedEvent::life_gained(Who::You),
            instead: Instead::Effect(Box::new(Effect::DrawCards {
                player: PlayerRef::Controller,
                count: Amount::EventAmount,
            })),
        },
    );
    let s = Scenario::new()
        .permanent(
            P0,
            pinger(creature_with("Linker", 1, 1, &[Keyword::Lifelink])),
        )
        .unknown_library(P0, 5)
        .hand(P1, &[SKULLCRACK])
        .mana(P1, ManaType::Red, 2)
        .card_in_hand(P0, burn("Mend", 2, &[Keyword::Lifelink]))
        .build();
    let s = cast_named(&s, P0, "Mend", vec![Target::Player(P1)]);
    assert_eq!(s.player(P0).life, 22);
    // Skullcrack (P1, at P0) afterward: the life already gained stays.
    let s = act(&s, GameAction::pass(P0));
    let s = settle(&cast(
        &s,
        P1,
        &SKULLCRACK,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 19);
    // Now with the replacement out: lifelink can't gain life, and nothing
    // is drawn instead.
    let s = Scenario::new().permanent(P0, study).add_to(&s);
    let hand = s.player(P0).hand.len();
    let linker = named(&s, P0, "Linker");
    let s = settle(&activate_ping(&s, linker));
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(s.player(P0).life, 19);
    assert_eq!(s.player(P0).hand.len(), hand);
}

fn activate_ping(s: &GameState, source: ObjectId) -> GameState {
    let player = s.object(source).unwrap().controller;
    let s = if s.priority == Some(player) {
        s.clone()
    } else {
        act(s, GameAction::pass(s.priority.unwrap()))
    };
    let index = ability_index(&s, source, "{T}: This deals");
    let to = Target::Player(if player == P0 { P1 } else { P0 });
    activate(&s, player, source, index, vec![to], Payment::default()).unwrap()
}

// ----- 615: Prevention effects -------------------------------------------------

/// Rule 615.7: a shield for the next 3 damage counts damage, not events:
/// two unblocked 2/2s deal 4 at once and 1 gets through; the shield is
/// used up.
#[test]
fn rule_615_7_a_shield_counts_damage_across_simultaneous_events() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(P0, creature("First Bear", 2, 2))
        .permanent(P0, creature("Second Bear", 2, 2))
        .card_in_hand(P1, shield(3))
        .build();
    let bears = [named(&s, P0, "First Bear"), named(&s, P0, "Second Bear")];
    let s = combat(&s, &bears, &[], |s| {
        p1_casts_in_combat(s, "Test Shield", vec![Target::Player(P1)])
    });
    assert_eq!(s.player(P1).life, 19);
    assert!(
        !s.continuous_effects
            .iter()
            .any(|e| matches!(e.kind, ContinuousEffectKind::PreventionShield(_))),
        "used up"
    );
}

/// In the declare blockers step: P0 attacks P1 with a vanilla Bear and a
/// lifelink Linker (2/2 each); P1 shields themself from the next 2 damage;
/// both pass until the combat damage step asks or gives priority.
fn bear_and_linker_into_a_shield() -> (GameState, ObjectId, ObjectId) {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(P0, creature("Bear", 2, 2))
        .permanent(P0, creature_with("Linker", 2, 2, &[Keyword::Lifelink]))
        .card_in_hand(P1, shield(2))
        .build();
    let bear = named(&s, P0, "Bear");
    let linker = named(&s, P0, "Linker");
    let s = attack(&s, P0, &[bear, linker], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = act(&s, GameAction::declare_blockers(P1, vec![]).build());
    let s = p1_casts_in_combat(&s, "Test Shield", vec![Target::Player(P1)]);
    let s = advance_until(&s, |s| {
        s.pending.is_some() || (s.turn.step == Step::CombatDamage && s.priority.is_some())
    });
    (s, bear, linker)
}

/// Rule 615.7: when two applicable sources would deal damage to the
/// shielded player at the same time, that player chooses which damage the
/// shield prevents: here the lifelink attacker's, so its controller gains
/// nothing; or the vanilla attacker's, so they gain 2; or 1 of each.
#[test]
fn rule_615_7_the_shielded_player_chooses_which_damage_is_prevented() {
    let (s, bear, linker) = bear_and_linker_into_a_shield();
    let Some(Decision::PreventionShieldChoice {
        player,
        recipient,
        sources,
        amount,
        ..
    }) = s.pending.clone()
    else {
        panic!("P1 chooses which damage is prevented: {:?}", s.pending);
    };
    assert_eq!(player, P1);
    assert_eq!(recipient, Target::Player(P1));
    assert_eq!(amount, 2);
    assert_eq!(sources.len(), 2);
    assert!(sources.contains(&(bear, 2)) && sources.contains(&(linker, 2)));
    // Less or more than the shield prevents, or more of a source than it
    // deals.
    for wrong in [
        vec![linker],
        vec![linker, linker, bear],
        vec![bear, bear, bear],
    ] {
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P1,
                objects: wrong,
            },
            &ApplyFlags::NONE,
        )
        .expect_err("the shield prevents exactly 2 of the damage");
    }
    let prevent = |objects: Vec<ObjectId>| {
        let s = act(
            &s,
            GameAction::ChooseObjects {
                player: P1,
                objects,
            },
        );
        advance_until(&s, |s| {
            s.turn.step == Step::CombatDamage && s.priority.is_some()
        })
    };
    let linker_prevented = prevent(vec![linker, linker]);
    assert_eq!(linker_prevented.player(P1).life, 18);
    assert_eq!(linker_prevented.player(P0).life, 20);
    let bear_prevented = prevent(vec![bear, bear]);
    assert_eq!(bear_prevented.player(P1).life, 18);
    assert_eq!(bear_prevented.player(P0).life, 22);
    let split = prevent(vec![bear, linker]);
    assert_eq!(split.player(P1).life, 18);
    assert_eq!(split.player(P0).life, 21);
    assert!(
        !split
            .continuous_effects
            .iter()
            .any(|e| matches!(e.kind, ContinuousEffectKind::PreventionShield(_))),
        "used up"
    );
}

/// Rule 615.7: the shielded player chooses as well when a resolving
/// instruction has several sources deal damage at once ("each creature you
/// control deals 1 damage to target player"); the resolution then goes on.
#[test]
fn rule_615_7_the_choice_pauses_a_resolving_instruction() {
    let volley = CardDefinition::sorcery(id("Volley"), "Test Volley", "{0}").spell(
        vec![TargetSpec::player()],
        Effect::DealDamage {
            from: Objects::Matching(ObjectFilter::creature().you_control()),
            to: DamageTo::Target(0),
            amount: Amount::Fixed(1),
        },
    );
    let s = Scenario::new()
        .permanent(P0, creature("Bear", 2, 2))
        .permanent(P0, creature_with("Linker", 2, 2, &[Keyword::Lifelink]))
        .permanent(P0, creature("Cub", 1, 1))
        .card_in_hand(P0, volley)
        .card_in_hand(P1, shield(1))
        .build();
    let linker = named(&s, P0, "Linker");
    let card = s.find_in_hand_named(P0, "Test Volley").unwrap();
    let s = cast_from(&s, P0, card, vec![Target::Player(P1)], Payment::from_pool()).unwrap();
    let s = act(&s, GameAction::pass(P0));
    // P1 responds with the shield, which resolves first.
    let shield = s.find_in_hand_named(P1, "Test Shield").unwrap();
    let s = cast_from(
        &s,
        P1,
        shield,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&s);
    let s = resolve_top(&s);
    let Some(Decision::PreventionShieldChoice {
        player,
        sources,
        amount,
        ..
    }) = s.pending.clone()
    else {
        panic!("P1 chooses which damage is prevented: {:?}", s.pending);
    };
    assert_eq!((player, amount, sources.len()), (P1, 1, 3));
    let s = act(
        &s,
        GameAction::ChooseObjects {
            player: P1,
            objects: vec![linker],
        },
    );
    assert!(s.pending.is_none());
    assert!(s.stack.is_empty());
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).life, 20, "the lifelink damage was prevented");
    assert_eq!(s.priority, Some(P0));
}

/// Rule 615.7: when the sources' damage is interchangeable (two vanilla
/// creatures of one player), which of it the shield prevents changes
/// nothing, so nobody is asked.
#[test]
fn rule_615_7_interchangeable_damage_asks_nothing() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(P0, creature("First Bear", 2, 2))
        .permanent(P0, creature("Second Bear", 2, 2))
        .card_in_hand(P1, shield(2))
        .build();
    let bears = [named(&s, P0, "First Bear"), named(&s, P0, "Second Bear")];
    // `combat` drives with `advance_until`, which panics on any decision.
    let s = combat(&s, &bears, &[], |s| {
        p1_casts_in_combat(s, "Test Shield", vec![Target::Player(P1)])
    });
    assert_eq!(s.player(P1).life, 18);
}

/// Rule 615.10, its example: "if a source would deal damage to a Cleric
/// creature you control, prevent 1 of that damage" applies to each damage
/// event separately: Pyroclasm deals 1 to each such Cleric and 2 to every
/// other creature.
#[test]
fn rule_615_10_prevent_n_of_each_damage_event() {
    let defender = CardDefinition::creature(
        id("Defender"),
        "Test Defender",
        "{0}",
        &["Human", "Cleric"],
        1,
        3,
    )
    .with_ability(Ability::Static(StaticAbility::Prevent {
        combat: None,
        to: Some(ObjectFilter::creature().you_control().subtype("Cleric")),
        to_player: None,
        from: Some(ObjectFilter::in_zone(FilterZone::Any)),
        amount: PreventionAmount::N(Amount::Fixed(1)),
        then: None,
    }));
    let cleric =
        |name: &str| CardDefinition::creature(id(name), name, "{0}", &["Human", "Cleric"], 1, 2);
    let s = Scenario::new()
        .permanent(P0, defender)
        .permanent(P0, cleric("My Cleric"))
        .permanent(P0, creature("My Bear", 2, 2))
        .permanent(P1, cleric("Their Cleric"))
        .hand(P0, &[PYROCLASM])
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = settle(&cast(&s, P0, &PYROCLASM, vec![], Payment::from_pool()));
    assert_eq!(damage(&s, named(&s, P0, "Test Defender")), 1);
    assert_eq!(damage(&s, named(&s, P0, "My Cleric")), 1);
    assert!(s.find_on_battlefield_named(P0, "My Bear").is_none());
    assert!(s.find_on_battlefield_named(P1, "Their Cleric").is_none());
}

/// Rule 615.11, its example: "prevent the next 1 damage that would be dealt
/// to each creature you control this turn" gives each creature there as it
/// resolves its own shield; a creature entering later gets none.
#[test]
fn rule_615_11_each_untargeted_creature_gets_a_shield_as_it_resolves() {
    let ward = CardDefinition::instant(id("Ward"), "Test Ward", "{0}").spell(
        vec![],
        DamageShield::to(DamageTo::Each(ObjectFilter::creature().you_control()))
            .next(Amount::Fixed(1))
            .effect(),
    );
    let s = Scenario::new()
        .permanent(P0, creature("First Wall", 0, 3))
        .permanent(P0, creature("Second Wall", 0, 3))
        .card_in_hand(P0, ward)
        .card_in_hand(P0, creature("Late Wall", 0, 3))
        .hand(P0, &[PYROCLASM])
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = cast_named(&s, P0, "Test Ward", vec![]);
    let s = cast_named(&s, P0, "Late Wall", vec![]);
    let s = settle(&cast(&s, P0, &PYROCLASM, vec![], Payment::from_pool()));
    assert_eq!(damage(&s, named(&s, P0, "First Wall")), 1);
    assert_eq!(damage(&s, named(&s, P0, "Second Wall")), 1);
    assert_eq!(damage(&s, named(&s, P0, "Late Wall")), 2);
}

/// Rules 615.12 / 615.12a: unpreventable damage isn't reduced by a shield
/// and doesn't use it up; a static prevention with an additional effect
/// applies to it once, its additional effect happening once.
#[test]
fn rule_615_12_unpreventable_damage_and_shields() {
    let absorber =
        creature("Absorber", 5, 5).with_ability(Ability::Static(StaticAbility::Prevent {
            combat: None,
            to: Some(ObjectFilter::attached_self()),
            from: None,
            to_player: None,
            amount: Default::default(),
            then: Some(Box::new(Effect::PutCounters {
                on: Objects::This,
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::EventAmount,
            })),
        }));
    let s = Scenario::new()
        .permanent(P1, absorber)
        .permanent(P0, fury())
        .card_in_hand(P0, burn("Zap", 3, &[]))
        .card_in_hand(P0, burn("Zip", 2, &[]))
        .card_in_hand(P1, shield(5))
        .build();
    let absorber = named(&s, P1, "Absorber");
    let s = act(&s, GameAction::pass(P0));
    let s = cast_named(&s, P1, "Test Shield", vec![Target::Player(P1)]);
    let s = if s.priority == Some(P0) {
        s
    } else {
        act(&s, GameAction::pass(P1))
    };
    let s = cast_named(&s, P0, "Zap", vec![Target::Object(absorber)]);
    assert_eq!(damage(&s, absorber), 3);
    assert_eq!(
        counters(&s, absorber, CounterKind::PlusOnePlusOne),
        3,
        "once"
    );
    let s = cast_named(&s, P0, "Zip", vec![Target::Player(P1)]);
    assert_eq!(s.player(P1).life, 18);
    let left = s.continuous_effects.iter().find_map(|e| match &e.kind {
        ContinuousEffectKind::PreventionShield(sh) => sh.amount,
        _ => None,
    });
    assert_eq!(left, Some(5), "the shield isn't reduced");
}

// ----- 616: Interaction of replacement and prevention effects -------------------

/// Rule 616.1: a doubler and "prevent 1 of that damage" both apply to
/// Lightning Bolt's damage to P1; P1 (the affected player) would choose.
/// The engine applies the older first and lists the choice, since the
/// other order gives a different result: Armor first (3 - 1) * 2 = 4,
/// doubler first 6 - 1 = 5.
#[test]
fn rule_616_1_the_affected_player_orders_prevention_and_replacement() {
    let s = Scenario::new()
        .battlefield(P1, &[URZAS_ARMOR])
        .permanent(P0, doubler("Furnace"))
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let before = act(&s, GameAction::pass(P0));
    let pass = GameAction::pass(P1);
    let s = apply(&before, pass.clone(), &ApplyFlags::NONE).unwrap();
    assert_eq!(s.player(P1).life, 16, "Armor (older) first: 4");
    let [choice] = s.replacement_choices.as_slice() else {
        panic!("one choice expected: {:?}", s.replacement_choices);
    };
    assert_eq!(choice.player, P1, "the affected player chooses");
    assert_eq!(choice.affected, Target::Player(P1));
    let redo = apply(
        &before,
        pass.replacement_order(vec![ReplacementOrder {
            choice: 0,
            order: vec![1, 0],
        }]),
        &ApplyFlags::NONE,
    )
    .unwrap();
    assert_eq!(redo.player(P1).life, 15, "doubler first: 5");
}

/// Rule 616.1f, its first example: "if a card would be put into a graveyard
/// from anywhere, exile it instead" and "if this creature would die,
/// shuffle it into its owner's library instead": once one is applied the
/// other no longer applies. The engine applies the older (the enchantment)
/// and lists the choice; the other order shuffles it into the library.
#[test]
fn rule_616_1f_after_one_replacement_the_other_may_no_longer_apply() {
    let phoenix = creature("Phoenix", 2, 2).with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::PutIntoGraveyard {
            what: ObjectFilter::attached_self(),
        },
        instead: Instead::ShuffleIntoLibrary,
    }));
    let s = Scenario::new()
        .battlefield(P0, &[REST_IN_PEACE])
        .permanent(P1, phoenix)
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let target = named(&s, P1, "Phoenix");
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(target)],
        Payment::from_pool(),
    );
    let before = act(&s, GameAction::pass(P0));
    let pass = GameAction::pass(P1);
    let s = apply(&before, pass.clone(), &ApplyFlags::NONE).unwrap();
    let in_exile = |s: &GameState| {
        s.exile
            .iter()
            .any(|&o| s.object(o).unwrap().card.name == "Phoenix")
    };
    let in_library = |s: &GameState| {
        s.player(P1)
            .library
            .iter()
            .any(|&o| s.object(o).unwrap().card.name == "Phoenix")
    };
    assert!(in_exile(&s) && !in_library(&s));
    assert_eq!(s.replacement_choices.len(), 1);
    let redo = apply(
        &before,
        pass.replacement_order(vec![ReplacementOrder {
            choice: 0,
            order: vec![1, 0],
        }]),
        &ApplyFlags::NONE,
    )
    .unwrap();
    assert!(in_library(&redo) && !in_exile(&redo));
}

/// Rule 616.2, its example: "if you would gain life, draw that many cards
/// instead" and "if you would draw a card, return a card from your
/// graveyard to your hand instead" combine: gaining 1 life returns a card
/// from the graveyard, whichever came first.
#[test]
fn rule_616_2_a_replacement_can_become_applicable_because_of_another() {
    let study = enchantment(
        "Study",
        StaticAbility::Replace {
            event: ProposedEvent::life_gained(Who::You),
            instead: Instead::Effect(Box::new(Effect::DrawCards {
                player: PlayerRef::Controller,
                count: Amount::EventAmount,
            })),
        },
    );
    let recall = enchantment(
        "Recall",
        StaticAbility::Replace {
            event: ProposedEvent::Draw {
                who: Who::You,
                condition: None,
                already_drawn: 0,
            },
            instead: Instead::Effect(Box::new(Effect::ReturnToHand(Objects::Matching(
                ObjectFilter::card_in_graveyard().you_own(),
            )))),
        },
    );
    for (first, second) in [(study.clone(), recall.clone()), (recall, study)] {
        let s = Scenario::new()
            .permanent(P0, first.clone())
            .permanent(P0, second.clone())
            .graveyard(P0, &[GRIZZLY_BEARS])
            .unknown_library(P0, 3)
            .permanent(
                P0,
                pinger(creature_with("Mender", 1, 1, &[Keyword::Lifelink])),
            )
            .build();
        let mender = named(&s, P0, "Mender");
        let library = s.player(P0).library.len();
        let s = settle(&activate_ping(&s, mender));
        assert_eq!(s.player(P0).life, 20, "no life gained");
        assert_eq!(s.player(P0).library.len(), library, "nothing drawn");
        assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_none());
        assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    }
}

/// Rule 615.13: "whenever damage that would be dealt to you is prevented"
/// triggers once each time a prevention effect is applied to one or more
/// simultaneous damage events: two unblocked attackers' combat damage
/// prevented by one effect triggers it once, for all 4.
#[test]
fn rule_615_13_a_prevention_trigger_fires_once_for_simultaneous_damage() {
    let sanctuary = enchantment(
        "Sanctuary",
        StaticAbility::Prevent {
            combat: Some(true),
            to: None,
            to_player: Some(Who::You),
            from: None,
            amount: Default::default(),
            then: None,
        },
    )
    .with_ability(
        Ability::triggered(
            Trigger::damage_prevented(Who::You),
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::EventAmount,
            },
        )
        .with_text(
            "Whenever damage that would be dealt to you is prevented, you gain that much life.",
        ),
    );
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(P1, sanctuary)
        .permanent(P0, creature("First Bear", 2, 2))
        .permanent(P0, creature("Second Bear", 2, 2))
        .build();
    let bears = [named(&s, P0, "First Bear"), named(&s, P0, "Second Bear")];
    let s = combat(&s, &bears, &[], |s| s.clone());
    assert_eq!(s.player(P1).life, 20);
    assert_eq!(s.stack.len(), 1, "one trigger");
    let s = settle(&s);
    assert_eq!(s.player(P1).life, 24);
}

/// Rules 615.2 / 609.7: a prevention effect that applies to damage from a
/// source checks that source: "prevent all damage red sources would deal"
/// prevents a red spell's damage, not a colorless artifact's.
#[test]
fn rule_615_2_a_prevention_of_damage_from_a_source_checks_the_source() {
    let veil = enchantment(
        "Veil",
        StaticAbility::Prevent {
            combat: None,
            to: None,
            to_player: None,
            from: Some(ObjectFilter::in_zone(FilterZone::Any).color(Color::Red)),
            amount: Default::default(),
            then: None,
        },
    );
    let rod = pinger(CardDefinition::artifact(id("Rod"), "Test Rod", "{0}"));
    let s = Scenario::new()
        .permanent(P1, veil)
        .permanent(P0, rod)
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 20);
    let rod = named(&s, P0, "Test Rod");
    let s = settle(&activate_ping(&s, rod));
    assert_eq!(s.player(P1).life, 19);
}

/// Rule 615.8: "the next time [a source] would deal damage" prevents one
/// instance of damage from it, however much: a double strike creature's
/// first-strike damage is prevented and its regular damage is dealt.
#[test]
fn rule_615_8_the_next_time_prevents_one_instance() {
    let striker = CardDefinition::creature(id("Striker"), "Test Striker", "{R}", &["Human"], 3, 3)
        .with_keywords(&[Keyword::DoubleStrike]);
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(P0, striker)
        .battlefield(P1, &[CIRCLE_OF_PROTECTION_RED])
        .battlefield(P1, &[PLAINS])
        .build();
    let striker = named(&s, P0, "Test Striker");
    let s = combat(&s, &[striker], &[], |s| {
        let s = act(s, GameAction::pass(P0));
        let cop = s
            .find_on_battlefield(P1, &CIRCLE_OF_PROTECTION_RED)
            .unwrap();
        let plains = s.find_on_battlefield(P1, &PLAINS).unwrap();
        let s = activate(&s, P1, cop, 0, vec![], Payment::tap(&[plains])).unwrap();
        settle(&s)
    });
    // Both combat damage steps are over: the first-strike damage was
    // prevented, the regular damage dealt.
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P1).life, 17);
}

/// Rules 614.9 / 616.2: damage redirected to a creature is a modified event
/// to which the creature's prevention effects then apply: Bolt at a player
/// whose damage goes to the creature enchanted with Pariah, under "prevent
/// all damage that would be dealt to creatures", is prevented.
#[test]
fn rule_614_9_redirected_damage_can_be_prevented_where_it_goes() {
    let shelter = enchantment(
        "Shelter",
        StaticAbility::Prevent {
            combat: None,
            to: Some(ObjectFilter::creature()),
            to_player: None,
            from: None,
            amount: Default::default(),
            then: None,
        },
    );
    let s = Scenario::new()
        .permanent(P1, creature("Wall", 0, 4))
        .attached(P1, &PARIAH, P1, &id("Wall"))
        .permanent(P1, shelter)
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let wall = named(&s, P1, "Wall");
    let s = settle(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 20);
    assert_eq!(damage(&s, wall), 0);
}

/// Rule 614.9: "the next time an instant or sorcery spell would deal damage
/// to you this turn, that spell deals that damage to its controller
/// instead": once, and not damage an ability deals.
#[test]
fn rule_614_9_a_shield_sends_a_spells_damage_to_its_controller() {
    let aegis = CardDefinition::artifact(id("Aegis"), "Aegis", "{0}").with_ability(
        Ability::activated(
            vec![],
            vec![],
            DamageShield::to(DamageTo::Players(PlayerRef::Controller))
                .next_time()
                .from_spells(ObjectFilter::spell().with_type(CardType::Instant))
                .redirect_to(DamageTo::ItsController)
                .effect(),
        )
        .with_text("{0}: Aegis."),
    );
    let s = Scenario::new()
        .active_player(P1)
        .permanent(P0, aegis)
        .permanent(P1, pinger(creature("Pinger", 1, 1)))
        .hand(P1, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 2)
        .build();
    let aegis = named(&s, P0, "Aegis");
    let ping = named(&s, P1, "Pinger");
    let you = vec![Target::Player(P0)];
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&activate(&s, P0, aegis, 0, vec![], Payment::default()).unwrap());
    let s = settle(&activate(&s, P1, ping, 0, you.clone(), Payment::default()).unwrap());
    assert_eq!((s.player(P0).life, s.player(P1).life), (19, 20));
    let bolt = |s: &GameState| {
        settle(&cast(
            s,
            P1,
            &LIGHTNING_BOLT,
            you.clone(),
            Payment::from_pool(),
        ))
    };
    let s = bolt(&s);
    assert_eq!((s.player(P0).life, s.player(P1).life), (19, 17));
    let s = bolt(&s);
    assert_eq!((s.player(P0).life, s.player(P1).life), (16, 17));
}

/// Rules 118.3 / 118.12: "any player may exile a card from their graveyard":
/// whether a player can is judged by their own graveyard.
#[test]
fn rule_118_3_each_player_pays_an_action_with_their_own_cards() {
    let theirs = ObjectFilter::card_in_graveyard().owned_by(ControllerFilter::ThatPlayer);
    let offer = CardDefinition::sorcery(id("Offer"), "Offer", "{0}").spell(
        vec![],
        Effect::AnyPlayerMayPay {
            cost: ResolutionCost::Perform {
                effect: Box::new(Effect::exile(Objects::Matching(theirs.clone()))),
                payable: Some(Condition::AmountAtLeast {
                    amount: Amount::Aggregate {
                        over: Objects::Matching(theirs),
                        what: Aggregate::Count,
                    },
                    n: 1,
                }),
            },
            then: Some(Box::new(Effect::gain_life(1))),
            otherwise: None,
        },
    );
    let s = Scenario::new()
        .card_in_hand(P0, offer)
        .graveyard(P1, &[LIGHTNING_BOLT])
        .build();
    let card = s.player(P0).hand[0];
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice { player: P1, .. })
    ));
    let s = option(&s, P1, 0);
    assert_eq!((s.exile.len(), s.player(P0).life), (1, 21));
}

/// Rule 616.1g, its example: creating tokens contains their entering the
/// battlefield, so a token doubler is applied first, and then each token's
/// own "as this enters, choose a color": two copies of Voice of All, each
/// with its own color.
#[test]
fn rule_616_1g_an_event_contained_in_another_is_modified_after_it() {
    let s = Scenario::new()
        .battlefield(P0, &[DOUBLING_SEASON])
        .battlefield(P1, &[VOICE_OF_ALL])
        .hand(P0, &[RITE_OF_REPLICATION])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let voice = s.find_on_battlefield(P1, &VOICE_OF_ALL).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &RITE_OF_REPLICATION,
        vec![Target::Object(voice)],
        Payment::from_pool(),
    ));
    let red = Color::ALL.iter().position(|c| *c == Color::Red).unwrap();
    let first = enter_choice_for(&s, &VOICE_OF_ALL);
    let s = option(&s, P0, red);
    let second = enter_choice_for(&s, &VOICE_OF_ALL);
    assert_ne!(first, second);
    let s = option(&s, P0, GREEN);
    let tokens = s.find_all_on_battlefield(P0, &VOICE_OF_ALL);
    assert_eq!(tokens.len(), 2);
    let mut colors: Vec<_> = tokens
        .iter()
        .map(|t| s.object(*t).unwrap().chosen_color)
        .collect();
    colors.sort();
    let mut want = vec![Some(Color::Red), Some(Color::Green)];
    want.sort();
    assert_eq!(colors, want);
}

/// Rules 120.3f / 702.2b / 615.7: the results of damage are those of the
/// damage actually dealt after prevention: a shield preventing 2 of 3
/// lifelink deathtouch damage leaves 1, which gains 1 life and is lethal;
/// all of it prevented, the creature survives and no life is gained.
#[test]
fn rule_120_3_results_follow_the_damage_left_after_prevention() {
    let s = Scenario::new()
        .permanent(P1, creature("First Wall", 0, 5))
        .permanent(P1, creature("Second Wall", 0, 5))
        .card_in_hand(
            P0,
            burn("Kiss", 3, &[Keyword::Lifelink, Keyword::Deathtouch]),
        )
        .card_in_hand(
            P0,
            burn("Hug", 3, &[Keyword::Lifelink, Keyword::Deathtouch]),
        )
        .card_in_hand(P0, shield_named("Small Shield", 2))
        .card_in_hand(P0, shield_named("Big Shield", 3))
        .build();
    let first = named(&s, P1, "First Wall");
    let second = named(&s, P1, "Second Wall");
    let s = cast_named(&s, P0, "Small Shield", vec![Target::Object(first)]);
    let s = cast_named(&s, P0, "Big Shield", vec![Target::Object(second)]);
    let s = cast_named(&s, P0, "Kiss", vec![Target::Object(first)]);
    assert!(s.object(first).is_none(), "1 deathtouch damage is lethal");
    assert_eq!(s.player(P0).life, 21);
    let s = cast_named(&s, P0, "Hug", vec![Target::Object(second)]);
    assert_eq!(damage(&s, second), 0);
    assert_eq!(s.player(P0).life, 21);
}

/// Rule 616.1: for damage to a permanent, its controller (the affected
/// object's controller) is the player who orders the effects.
#[test]
fn rule_616_1_the_affected_objects_controller_orders_the_effects() {
    let guard = enchantment(
        "Guard",
        StaticAbility::Prevent {
            combat: None,
            to: Some(ObjectFilter::creature().you_control()),
            to_player: None,
            from: None,
            amount: PreventionAmount::N(Amount::Fixed(1)),
            then: None,
        },
    );
    let s = Scenario::new()
        .permanent(P1, guard)
        .permanent(P1, creature("Wall", 0, 8))
        .permanent(P0, doubler("Furnace"))
        .card_in_hand(P0, burn("Zap", 3, &[]))
        .build();
    let wall = named(&s, P1, "Wall");
    let s = cast_named(&s, P0, "Zap", vec![Target::Object(wall)]);
    assert_eq!(damage(&s, wall), 4, "Guard (older) first: (3 - 1) * 2");
    let [choice] = s.replacement_choices.as_slice() else {
        panic!("one choice expected: {:?}", s.replacement_choices);
    };
    assert_eq!(choice.player, P1);
    assert_eq!(choice.affected, Target::Object(wall));
}

/// Rule 614.14: a replacement effect that exiles cards and an ability that
/// refers to the cards "exiled with this" are linked: the second counts
/// only the cards the first exiled, not other cards in exile.
#[test]
fn rule_614_14_cards_exiled_by_a_replacement_are_linked_to_it() {
    let keeper = creature("Keeper", 1, 1)
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::PutIntoGraveyard {
                what: ObjectFilter::in_zone(FilterZone::Any).owned_by(ControllerFilter::Opponent),
            },
            instead: Instead::ExileWithSource(None),
        }))
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![],
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::Aggregate {
                        over: Objects::Matching(ObjectFilter::card_in_exile().exiled_with_source()),
                        what: Aggregate::Count,
                    },
                },
            )
            .with_text("{T}: You gain 1 life for each card exiled with this creature."),
        );
    let s = Scenario::new()
        .permanent(P0, keeper)
        .permanent(P1, creature("Bear", 2, 2))
        .exile(P1, &[GRIZZLY_BEARS])
        .card_in_hand(P0, burn("Zap", 3, &[]))
        .build();
    let bear = named(&s, P1, "Bear");
    let s = cast_named(&s, P0, "Zap", vec![Target::Object(bear)]);
    assert!(s.find_in_graveyard_named(P1, "Bear").is_none(), "exiled");
    let keeper = named(&s, P0, "Keeper");
    let index = ability_index(&s, keeper, "{T}: You gain");
    let s = settle(&activate(&s, P0, keeper, index, vec![], Payment::default()).unwrap());
    assert_eq!(s.player(P0).life, 21, "only the card it exiled");
}

/// Rule 120.4c: the results of damage are modified by replacement effects
/// that interact with them, such as counters: wither damage of 2 under
/// "if one or more -1/-1 counters would be put on a creature, twice that
/// many are put on it instead" puts 4.
#[test]
fn rule_120_4c_results_of_damage_are_replaced() {
    let blight = enchantment(
        "Blight",
        StaticAbility::Replace {
            event: ProposedEvent::counters_put(
                ObjectFilter::creature(),
                Some(CounterKind::MinusOneMinusOne),
                Who::Any,
            ),
            instead: Instead::Double,
        },
    );
    let s = Scenario::new()
        .permanent(P1, blight)
        .permanent(P1, creature("Wall", 0, 6))
        .card_in_hand(P0, burn("Wilt", 2, &[Keyword::Wither]))
        .build();
    let wall = named(&s, P1, "Wall");
    let s = cast_named(&s, P0, "Wilt", vec![Target::Object(wall)]);
    assert_eq!(counters(&s, wall, CounterKind::MinusOneMinusOne), 4);
}

/// Rules 120.3a / 120.3f / 120.4d: damage to a player whose life total
/// can't change is still dealt: no life is lost, but the damage event
/// occurs, so lifelink gains its controller life and "deals combat damage
/// to a player" triggers.
#[test]
fn rule_120_3a_damage_is_dealt_even_if_no_life_can_be_lost() {
    let linker = creature_with("Linker", 2, 2, &[Keyword::Lifelink]).with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::attached_self(),
                Some(true),
                DamageRecipient::Player(Who::Opponent),
            ),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever this creature deals combat damage to a player, draw a card."),
    );
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(P0, linker)
        .battlefield(P1, &[PLATINUM_EMPERION])
        .unknown_library(P0, 3)
        .build();
    let linker = named(&s, P0, "Linker");
    let s = combat(&s, &[linker], &[], |s| s.clone());
    assert_eq!(s.player(P1).life, 20);
    assert_eq!(s.player(P0).life, 22);
    assert_eq!(s.stack.len(), 1, "the trigger");
}

/// Rule 614.12: which effects modify how a permanent enters is judged by
/// the permanent as it would exist on the battlefield, with the continuous
/// effects that already exist and would apply to it: a 2/2 entering under
/// "creatures you control get +1/+1" is a 3/3 for "creatures with power 3
/// or greater enter tapped"; a 1/1 isn't.
#[test]
fn rule_614_12_an_entering_permanent_is_judged_as_it_would_exist() {
    let gate = CardDefinition::artifact(id("Gate"), "Test Gate", "{0}").with_ability(
        Ability::Static(StaticAbility::EntersTapped {
            filter: ObjectFilter::creature().min_power(3),
        }),
    );
    let s = Scenario::new()
        .battlefield(P0, &[GLORIOUS_ANTHEM])
        .permanent(P1, gate)
        .card_in_hand(P0, creature("Bear", 2, 2))
        .card_in_hand(P0, creature("Squirrel", 1, 1))
        .build();
    let s = cast_named(&s, P0, "Bear", vec![]);
    assert!(s.object(named(&s, P0, "Bear")).unwrap().tapped);
    let s = cast_named(&s, P0, "Squirrel", vec![]);
    assert!(!s.object(named(&s, P0, "Squirrel")).unwrap().tapped);
}

/// Rule 615.7: "the player or the controller of the permanent chooses which
/// damage the shield prevents", also when the other player made the shield.
#[test]
fn rule_615_7_the_shielded_player_chooses_whoever_made_the_shield() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(P0, creature("Bear", 2, 2))
        .permanent(P0, creature_with("Linker", 2, 2, &[Keyword::Lifelink]))
        .card_in_hand(P0, shield(2))
        .build();
    let attackers = [named(&s, P0, "Bear"), named(&s, P0, "Linker")];
    let s = attack(&s, P0, &attackers, P1);
    let card = s.find_in_hand_named(P0, "Test Shield").unwrap();
    let s = cast_from(&s, P0, card, vec![Target::Player(P1)], Payment::from_pool()).unwrap();
    let s = advance_until(&resolve_top(&s), |s| {
        matches!(s.pending, Some(Decision::PreventionShieldChoice { .. }))
            || s.turn.step == Step::EndOfCombat
    });
    assert!(
        matches!(s.pending, Some(Decision::PreventionShieldChoice { player, .. }) if player == P1),
        "{:?}",
        s.pending
    );
}

/// Rules 614.9 / 109.4: "The next time a source of your choice would deal
/// damage this turn, that damage is dealt to that source's controller
/// instead": all it would deal at once, to whoever controls it then, only
/// that time.
#[test]
fn rule_614_9_damage_redirected_to_its_sources_controller() {
    let reflect = CardDefinition::instant(OracleId::new("test-reflect"), "Reflect", "{0}").spell(
        vec![],
        DamageShield {
            any_recipient: true,
            ..DamageShield::to(DamageTo::Several(vec![]))
        }
        .next_time()
        .redirect_to(DamageTo::ItsController)
        .from_chosen_source(ObjectFilter::in_zone(FilterZone::Any)),
    );
    let quake = CardDefinition::creature(OracleId::new("test-quake"), "Quaker", "{0}", &[], 1, 9)
        .with_ability(Ability::activated(
            vec![],
            vec![],
            Effect::damage_at_once(
                Objects::This,
                vec![
                    (DamageTo::Players(PlayerRef::EachPlayer), Amount::Fixed(2)),
                    (DamageTo::Each(ObjectFilter::creature()), Amount::Fixed(1)),
                ],
            ),
        ));
    let s = Scenario::new()
        .card_in_hand(P0, reflect)
        .permanent(P1, quake)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .build();
    let quaker = s.find_on_battlefield_named(P1, "Quaker").unwrap();
    let card = s.find_in_hand_named(P0, "Reflect").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    let s = choose(&s, P0, vec![quaker]);
    let quake = |s: &GameState| {
        let s = &act(s, GameAction::pass(P0));
        resolve_top(&activate(s, P1, quaker, 0, vec![], Payment::default()).unwrap())
    };
    let s = quake(&s);
    // 2 to each player and 1 to each of the two creatures.
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 14));
    assert_eq!(quake(&s).player(P0).life, 18, "only the next time");
}
