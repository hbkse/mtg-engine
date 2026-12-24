//! Battles (rule 310): defense counters, the protector chosen as a battle
//! enters, attacking a battle (a Siege by its own controller), only the
//! protector blocking, damage removing defense counters, the state-based
//! actions (704.5v-x), and a Siege's defeat: exiled, then cast transformed
//! (310.12b, 712.8a).

use crate::common::*;

use mtg_engine::*;

const SIEGE: OracleId = OracleId::from_static("test-siege");

const RALLY_SIEGE: OracleId = OracleId::from_static("test-rally-siege");

const EMPTY_SIEGE: OracleId = OracleId::from_static("test-empty-siege");

const BEAR: OracleId = OracleId::from_static("test-bear");

const OGRE: OracleId = OracleId::from_static("test-ogre");

const TRAMPLER: OracleId = OracleId::from_static("test-trampler");

const ZAP: OracleId = OracleId::from_static("test-zap");

const RAZE: OracleId = OracleId::from_static("test-raze");

/// "Test Siege" {2}{W}, Battle — Siege, defense 3; back face "Test
/// Defender", a white (color indicator) 4/4 Soldier with vigilance.
fn siege() -> CardDefinition {
    CardDefinition::battle(SIEGE, "Test Siege", "{2}{W}", &["Siege"], 3).with_back_face(
        CardDefinition::creature(SIEGE, "Test Defender", "", &["Soldier"], 4, 4)
            .with_color_indicator(&[Color::White])
            .with_keywords(&[Keyword::Vigilance]),
    )
}

/// "Test Rally Siege" {1}{W}, Battle — Siege, defense 2; back face "Test
/// Rally", a white sorcery: "You gain 5 life."
fn rally_siege() -> CardDefinition {
    CardDefinition::battle(RALLY_SIEGE, "Test Rally Siege", "{1}{W}", &["Siege"], 2).with_back_face(
        CardDefinition::sorcery(RALLY_SIEGE, "Test Rally", "")
            .with_color_indicator(&[Color::White])
            .spell(
                vec![],
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::Fixed(5),
                },
            ),
    )
}

/// A Siege printed with defense 0: it never has a defense counter.
fn empty_siege() -> CardDefinition {
    CardDefinition::battle(EMPTY_SIEGE, "Test Empty Siege", "{1}", &["Siege"], 0).with_back_face(
        CardDefinition::creature(EMPTY_SIEGE, "Test Nobody", "", &["Soldier"], 1, 1)
            .with_color_indicator(&[Color::White]),
    )
}

fn test_bear() -> CardDefinition {
    CardDefinition::creature(BEAR, "Test Bear", "{1}{G}", &["Bear"], 2, 2)
}

fn ogre() -> CardDefinition {
    CardDefinition::creature(OGRE, "Test Ogre", "{2}{R}", &["Ogre"], 3, 3)
}

fn trampler() -> CardDefinition {
    CardDefinition::creature(TRAMPLER, "Test Trampler", "{4}{G}", &["Beast"], 5, 5)
        .with_keywords(&[Keyword::Trample])
}

/// "Test Zap" {R}: deals 4 damage to any target. Look at the top X cards
/// stand-in: X (the excess damage) is how much life you gain.
fn zap() -> CardDefinition {
    CardDefinition::instant(ZAP, "Test Zap", "{R}").spell(
        vec![TargetSpec::any_target()],
        Effect::seq(vec![
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::Fixed(4),
            }
            .named("damaged"),
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::excess_named("damaged"),
            },
        ]),
    )
}

/// "Test Raze" {0}: remove all defense counters from target battle (a
/// way to defense 0 other than damage).
fn raze() -> CardDefinition {
    CardDefinition::instant(RAZE, "Test Raze", "{0}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().with_type(CardType::Battle),
        )],
        Effect::RemoveCounters {
            from: Objects::Target(0),
            counter: CounterKind::defense(),
            count: Amount::Fixed(20),
        },
    )
}

fn battle_id(s: &GameState, card: &OracleId) -> ObjectId {
    s.permanents()
        .find(|o| o.card.oracle_id.as_ref() == Some(card))
        .map(|o| o.id)
        .unwrap_or_else(|| panic!("{card} not on the battlefield"))
}

fn attack_battle(
    s: &GameState,
    player: PlayerId,
    attackers: &[ObjectId],
    b: ObjectId,
) -> GameState {
    let attackers = attackers
        .iter()
        .map(|a| AttackDeclaration {
            attacker: *a,
            target: AttackTarget::Battle(b),
        })
        .collect();
    act(s, GameAction::declare_attackers(player, attackers).build())
}

fn try_attack_battle(
    s: &GameState,
    player: PlayerId,
    attacker: ObjectId,
    b: ObjectId,
) -> Result<GameState, InvalidAction> {
    apply(
        s,
        GameAction::declare_attackers(
            player,
            vec![AttackDeclaration {
                attacker,
                target: AttackTarget::Battle(b),
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    )
}

/// Passes until the combat damage has been dealt and nothing is pending.
fn through_damage(s: &GameState) -> GameState {
    advance_until(s, |s| {
        s.turn.step == Step::CombatDamage && s.pending.is_none()
    })
}

fn defense(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::defense())
}

// ----- 310.4b / 310.9a / 310.12a: entering ----------------------------------

#[test]
fn a_battle_enters_with_its_defense_in_counters_and_an_opponent_protects_a_siege() {
    // Rules 310.4b / 310.4c: defense counters equal to its printed
    // defense; 310.12a: a Siege's protector is an opponent of its
    // controller (in a two-player game, the only one: no choice).
    let s = Scenario::new()
        .card_in_hand(P0, siege())
        .mana(P0, ManaType::White, 3)
        .build();
    let s = try_cast(&s, P0, &SIEGE, vec![], Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    let b = battle_id(&s, &SIEGE);
    assert_eq!(defense(&s, b), 3);
    assert_eq!(s.object(b).unwrap().protector, Some(P1));
    assert_eq!(s.object(b).unwrap().controller, P0);
    assert!(s.pending.is_none());
}

#[test]
fn a_siege_entering_in_a_multiplayer_game_asks_which_opponent_protects_it() {
    // Rules 310.9a / 310.12a: the controller chooses among their opponents.
    let s = Scenario::new()
        .players(3)
        .card_in_hand(P0, siege())
        .mana(P0, ManaType::White, 3)
        .build();
    let s = try_cast(&s, P0, &SIEGE, vec![], Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    let Some(Decision::ChoosePlayer {
        candidates,
        protector: true,
        object,
        ..
    }) = s.pending.clone()
    else {
        panic!("expected the protector choice, got {:?}", s.pending);
    };
    assert_eq!(candidates, vec![P1, PlayerId(2)]);
    let s = option(&s, P0, 1);
    assert_eq!(s.object(object).unwrap().protector, Some(PlayerId(2)));
    assert_eq!(defense(&s, object), 3);
}

// ----- 310.5 / 310.9b-d: attacking a battle ---------------------------------

#[test]
fn a_sieges_controller_attacks_it_and_its_protector_cant() {
    // Rule 310.9b: a battle can be attacked by a player for whom its
    // protector is a defending player — its own controller, for a Siege —
    // and never by its protector.
    let s = Scenario::new()
        .permanent(P0, siege())
        .permanent(P0, test_bear())
        .step(Step::DeclareAttackers)
        .build();
    let b = battle_id(&s, &SIEGE);
    let bear = s.find_on_battlefield(P0, &BEAR).unwrap();
    let s2 = attack_battle(&s, P0, &[bear], b);
    assert_eq!(
        s2.object(bear).unwrap().attacking,
        Some(AttackTarget::Battle(b))
    );
    // The attack options the client offers list it.
    let options = queries::attack_options(&s, P0);
    let bear_options = &options.iter().find(|o| o.attacker == bear).unwrap().targets;
    assert!(bear_options.contains(&AttackTarget::Battle(b)));
    assert!(bear_options.contains(&AttackTarget::Player(P1)));

    // P1, the protector, can't attack the battle it protects.
    let s = Scenario::new()
        .permanent(P0, siege())
        .permanent(P1, test_bear())
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .build();
    let b = battle_id(&s, &SIEGE);
    let bear = s.find_on_battlefield(P1, &BEAR).unwrap();
    assert!(try_attack_battle(&s, P1, bear, b).is_err());
    let options = queries::attack_options(&s, P1);
    assert!(
        !options
            .iter()
            .any(|o| o.targets.contains(&AttackTarget::Battle(b)))
    );
}

#[test]
fn only_the_protector_blocks_creatures_attacking_a_battle() {
    // Rules 310.9c / 509.1a: the protector's creatures may block creatures
    // attacking the battle it protects.
    let s = Scenario::new()
        .permanent(P0, siege())
        .permanent(P0, test_bear())
        .permanent(P1, ogre())
        .step(Step::DeclareAttackers)
        .build();
    let b = battle_id(&s, &SIEGE);
    let bear = s.find_on_battlefield(P0, &BEAR).unwrap();
    let ogre = s.find_on_battlefield(P1, &OGRE).unwrap();
    let s = attack_battle(&s, P0, &[bear], b);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(matches!(
        s.pending,
        Some(Decision::DeclareBlockers { player: P1, .. })
    ));
    let s = block(&s, P1, ogre, bear);
    let s = through_damage(&s);
    // The bear died blocked; the battle kept its defense.
    assert!(s.find_on_battlefield(P0, &BEAR).is_none());
    assert_eq!(defense(&s, b), 3);
}

#[test]
fn the_defending_player_of_a_creature_attacking_a_battle_is_its_protector() {
    // Rules 310.9d / 508.5: "defending player" for a creature attacking a
    // battle is the battle's protector, not its controller.
    const SCOUT: OracleId = OracleId::from_static("test-scout");
    let scout = CardDefinition::creature(SCOUT, "Test Scout", "{1}", &["Scout"], 1, 1)
        .with_ability(
            Ability::triggered(
                Trigger::attacks(ObjectFilter::attached_self()),
                vec![],
                Effect::LoseLife {
                    player: PlayerRef::DefendingPlayer,
                    amount: Amount::Fixed(1),
                },
            )
            .with_text("Whenever this creature attacks, defending player loses 1 life."),
        );
    let s = Scenario::new()
        .permanent(P0, siege())
        .permanent(P0, scout)
        .step(Step::DeclareAttackers)
        .build();
    let b = battle_id(&s, &SIEGE);
    let scout = s.find_on_battlefield(P0, &SCOUT).unwrap();
    let s = attack_battle(&s, P0, &[scout], b);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P0).life, 20);
}

// ----- 120.3h / 310.6: damage -----------------------------------------------

#[test]
fn combat_damage_to_a_battle_removes_defense_counters() {
    // Rules 120.3h / 310.6 / 510.1b.
    let s = Scenario::new()
        .permanent(P0, siege())
        .permanent(P0, test_bear())
        .step(Step::DeclareAttackers)
        .build();
    let b = battle_id(&s, &SIEGE);
    let bear = s.find_on_battlefield(P0, &BEAR).unwrap();
    let s = attack_battle(&s, P0, &[bear], b);
    let s = through_damage(&s);
    assert_eq!(defense(&s, b), 1);
    assert_eq!(s.player(P1).life, 20);
    assert_eq!(s.object(b).unwrap().damage, 0, "no damage is marked on it");
}

#[test]
fn a_trampler_blocked_while_attacking_a_battle_assigns_the_excess_to_it() {
    // Rules 702.19b-c: the excess goes to the battle it attacks.
    let s = Scenario::new()
        .permanent(P0, siege())
        .permanent(P0, trampler())
        .permanent(P1, test_bear())
        .step(Step::DeclareAttackers)
        .build();
    let b = battle_id(&s, &SIEGE);
    let t = s.find_on_battlefield(P0, &TRAMPLER).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR).unwrap();
    let s = attack_battle(&s, P0, &[t], b);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P1, bear, t);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::AssignCombatDamage { .. }))
    });
    let Some(Decision::AssignCombatDamage { trample_to, .. }) = s.pending.clone() else {
        unreachable!()
    };
    assert_eq!(trample_to, Some(Target::Object(b)));
    let s = act(
        &s,
        GameAction::AssignCombatDamage {
            player: P0,
            assignment: vec![
                DamageAssignment {
                    target: Target::Object(bear),
                    amount: 2,
                },
                DamageAssignment {
                    target: Target::Object(b),
                    amount: 3,
                },
            ],
        },
    );
    // The last defense counter came off: the Siege's ability triggered.
    assert!(s.find_on_battlefield(P1, &BEAR).is_none());
    assert_eq!(s.stack.len(), 1);
    assert_eq!(
        s.stack[0].text.as_deref(),
        Some(mechanics::battle::SIEGE_TRIGGER_TEXT)
    );
}

#[test]
fn excess_damage_to_a_battle_is_beyond_its_defense() {
    // Rules 120.4a / 120.10: 4 damage to a battle with defense 3 is 1
    // excess.
    let s = Scenario::new()
        .permanent(P1, siege())
        .card_in_hand(P0, zap())
        .mana(P0, ManaType::Red, 1)
        .build();
    let b = battle_id(&s, &SIEGE);
    let s = try_cast(&s, P0, &ZAP, vec![Target::Object(b)], Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 21);
}

// ----- 310.12b / 712.8a: a Siege's defeat ----------------------------------

/// P0 attacks their Test Siege with a 3/3 Ogre and deals the combat damage.
fn defeat_siege() -> GameState {
    let s = Scenario::new()
        .permanent(P0, siege())
        .permanent(P0, ogre())
        .step(Step::DeclareAttackers)
        .build();
    let b = battle_id(&s, &SIEGE);
    let ogre = s.find_on_battlefield(P0, &OGRE).unwrap();
    let s = attack_battle(&s, P0, &[ogre], b);
    through_damage(&s)
}

#[test]
fn a_siege_waits_on_the_battlefield_while_its_defeat_trigger_does() {
    // Rules 704.5v / 310.7 / 122.1g: at 0 defense, but the source of a triggered
    // ability that hasn't left the stack: it stays.
    let s = defeat_siege();
    let b = battle_id(&s, &SIEGE);
    assert_eq!(defense(&s, b), 0);
    assert_eq!(s.stack.len(), 1);
    assert_eq!(s.stack[0].source_object(), b);
}

#[test]
fn a_defeated_siege_is_exiled_then_cast_transformed_without_paying_its_mana_cost() {
    // Rules 310.12b / 712.8a / 712.6b / 712.10: exiled, then cast with
    // its back face up; it resolves and enters transformed.
    let s = defeat_siege();
    let s = resolve_top(&s);
    let card = exiled(&s, &SIEGE);
    let Some(Decision::EffectChoice {
        choice:
            EffectChoice::CastIfAble {
                card: offered,
                free: true,
                optional: true,
                transformed: true,
                face_down: false,
                ..
            },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected the cast-transformed offer, got {:?}", s.pending);
    };
    assert_eq!(offered, card);
    // The request says it's shown by its back face.
    let queries::Asked::Play {
        cards, transformed, ..
    } = queries::request(&s).unwrap().asked
    else {
        panic!("a card to cast, or not");
    };
    assert_eq!((cards, transformed), (vec![card], true));
    let s = cast_from(&s, P0, card, vec![], free()).unwrap();
    // On the stack with its back face up (712.6b), and the front face's
    // mana value (712.6d).
    let spell = spell_at(&s, 0);
    assert_eq!(face_name(&s, spell), "Test Defender");
    assert_eq!(s.characteristics(spell).unwrap().mana_value(), 3);
    let s = resolve_top(&s);
    let defender = battle_or_creature(&s, &SIEGE);
    assert_eq!(face_name(&s, defender), "Test Defender");
    assert!(s.object(defender).unwrap().card.is_back_face());
    assert!(s.is_creature(defender));
}

fn battle_or_creature(s: &GameState, card: &OracleId) -> ObjectId {
    battle_id(s, card)
}

#[test]
fn a_defeated_siege_not_cast_stays_in_exile() {
    let s = defeat_siege();
    let s = resolve_top(&s);
    let s = option(&s, P0, 0);
    assert!(s.pending.is_none());
    let card = exiled(&s, &SIEGE);
    assert_eq!(face_name(&s, card), "Test Siege");
}

#[test]
fn a_sieges_sorcery_back_face_resolves_and_goes_to_the_graveyard() {
    // Rules 712.8a / 701.27j / 712.6a: a sorcery back face resolves, then
    // goes to its owner's graveyard, front face up there.
    let s = Scenario::new()
        .permanent(P0, rally_siege())
        .permanent(P0, ogre())
        .step(Step::DeclareAttackers)
        .build();
    let b = battle_id(&s, &RALLY_SIEGE);
    let ogre = s.find_on_battlefield(P0, &OGRE).unwrap();
    let s = attack_battle(&s, P0, &[ogre], b);
    let s = through_damage(&s);
    let s = resolve_top(&s);
    let card = exiled(&s, &RALLY_SIEGE);
    let s = cast_from(&s, P0, card, vec![], free()).unwrap();
    assert_eq!(face_name(&s, spell_at(&s, 0)), "Test Rally");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 25);
    let in_graveyard = s.player(P0).graveyard.last().copied().unwrap();
    assert_eq!(face_name(&s, in_graveyard), "Test Rally Siege");
}

#[test]
fn a_siege_bounced_before_its_trigger_resolves_isnt_exiled_or_cast() {
    // Rule 400.7: "exile it" is the Siege as it was; a new object isn't.
    let s = defeat_siege();
    let b = battle_id(&s, &SIEGE);
    // Return it to its owner's hand with a runtime {0} instant.
    const BOUNCE: OracleId = OracleId::from_static("test-bounce");
    let bounce = CardDefinition::instant(BOUNCE, "Test Bounce", "{0}").spell(
        vec![TargetSpec::object(ObjectFilter::permanent())],
        Effect::ReturnToHand(Objects::Target(0)),
    );
    let s = Scenario::new().card_in_hand(P0, bounce).add_to(&s);
    let card = s.find_in_hand(P0, &BOUNCE).unwrap();
    let s = cast_from(&s, P0, card, vec![Target::Object(b)], Payment::default()).unwrap();
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &SIEGE).is_some());
    let s = resolve_top(&s);
    assert!(s.pending.is_none());
    assert!(s.find_in_hand(P0, &SIEGE).is_some());
}

// ----- 704.5v / 704.5w: 0 defense ------------------------------------------

#[test]
fn a_battle_at_zero_defense_without_its_trigger_goes_to_the_graveyard() {
    // Rules 704.5v / 122.1g: a Siege that never had defense counters (nothing
    // triggers) is put into its owner's graveyard.
    let s = Scenario::new()
        .card_in_hand(P0, empty_siege())
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = try_cast(&s, P0, &EMPTY_SIEGE, vec![], Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    assert!(
        s.permanents()
            .all(|o| o.card.oracle_id.as_ref() != Some(&EMPTY_SIEGE))
    );
    assert_eq!(s.player(P0).graveyard.len(), 1);
}

#[test]
fn removing_a_sieges_last_defense_counter_by_an_effect_defeats_it_too() {
    // Rule 310.12b: "when the last defense counter is removed", by damage
    // or not.
    let s = Scenario::new()
        .permanent(P0, siege())
        .card_in_hand(P0, raze())
        .build();
    let b = battle_id(&s, &SIEGE);
    let s = try_cast(&s, P0, &RAZE, vec![Target::Object(b)], Payment::default()).unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.stack.len(), 1, "the Siege's ability triggered");
    let s = resolve_top(&s);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::CastIfAble {
                transformed: true,
                face_down: false,
                ..
            },
            ..
        })
    ));
}

// ----- 310.11 / 704.5x / 310.12a: the protector -----------------------------

#[test]
fn a_siege_whose_protector_gains_control_of_it_gets_a_new_protector() {
    // Rules 310.12a / 704.5x: its protector can't control it; the new
    // controller's opponent becomes its protector.
    const THIEF: OracleId = OracleId::from_static("test-thief");
    let thief = CardDefinition::sorcery(THIEF, "Test Thief", "{0}").spell(
        vec![TargetSpec::object(ObjectFilter::permanent())],
        Effect::GainControl {
            what: Objects::Target(0),
            player: PlayerRef::Controller,
            until_end_of_turn: false,
        },
    );
    let s = Scenario::new()
        .permanent(P0, siege())
        .card_in_hand(P1, thief)
        .active_player(P1)
        .build();
    let b = battle_id(&s, &SIEGE);
    let s = try_cast(&s, P1, &THIEF, vec![Target::Object(b)], Payment::default()).unwrap();
    let s = resolve_top(&s);
    let o = s.object(b).unwrap();
    assert_eq!(o.controller, P1);
    assert_eq!(o.protector, Some(P0));
}

#[test]
fn an_attacked_battle_whose_protector_cant_be_it_gets_a_new_one_at_once() {
    // Rules 310.9a / 704.5y / 506.4: a battle with no battle type is
    // protected by its controller, even while it's attacked, and is removed
    // from combat as its protector changes.
    const UNTYPE: OracleId = OracleId::from_static("test-untype");
    let untype = CardDefinition::instant(UNTYPE, "Test Untype", "{0}").spell(
        vec![TargetSpec::object(ObjectFilter::permanent())],
        Effect::until_end_of_turn(
            Objects::Target(0),
            ContinuousEffectKind::Characteristics(CharacteristicChanges {
                lose_subtypes: vec!["Siege".into()],
                ..Default::default()
            }),
        ),
    );
    let s = Scenario::new()
        .permanent(P0, siege())
        .permanent(P0, test_bear())
        .card_in_hand(P0, untype)
        .step(Step::DeclareAttackers)
        .build();
    let b = battle_id(&s, &SIEGE);
    let bear = s.find_on_battlefield(P0, &BEAR).unwrap();
    let s = attack_battle(&s, P0, &[bear], b);
    let s = try_cast(&s, P0, &UNTYPE, vec![Target::Object(b)], Payment::default()).unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.object(b).unwrap().protector, Some(P0));
    let s = through_damage(&s);
    assert_eq!(defense(&s, b), 3);
}

#[test]
fn a_battle_never_attacks_or_blocks_even_as_a_creature() {
    // Rules 506.3 / 508.1a / 509.1a.
    const ANIMATE: OracleId = OracleId::from_static("test-animate");
    let animate = CardDefinition::instant(ANIMATE, "Test Animate", "{0}").spell(
        vec![TargetSpec::object(ObjectFilter::permanent())],
        Effect::until_end_of_turn(
            Objects::Target(0),
            ContinuousEffectKind::Characteristics(CharacteristicChanges {
                add_types: vec![CardType::Creature],
                set_base_pt: Some((3, 3)),
                ..Default::default()
            }),
        ),
    );
    let s = Scenario::new()
        .permanent(P0, siege())
        .permanent(P1, siege())
        .card_in_hand(P0, animate)
        .step(Step::BeginningOfCombat)
        .build();
    let mine = s.find_on_battlefield(P0, &SIEGE).unwrap();
    let theirs = s.find_on_battlefield(P1, &SIEGE).unwrap();
    let s = try_cast(
        &s,
        P0,
        &ANIMATE,
        vec![Target::Object(mine)],
        Payment::default(),
    )
    .unwrap();
    let s = resolve_top(&s);
    assert!(s.is_creature(mine));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    // Rule 508.1a: it can't attack.
    let options = queries::attack_options(&s, P0);
    assert!(!options.iter().any(|o| o.attacker == mine));
    assert!(try_attack_battle(&s, P0, mine, theirs).is_err());
}

// ----- What refers to battles ------------------------------------------------

const RAIDER: OracleId = OracleId::from_static("test-raider");

/// A 5/5 trampler with "Whenever this creature deals combat damage to a
/// player or battle, you gain 1 life."
fn raider() -> CardDefinition {
    CardDefinition::creature(RAIDER, "Test Raider", "{4}{G}", &["Beast"], 5, 5)
        .with_keywords(&[Keyword::Trample])
        .with_ability(
            Ability::triggered(
                Trigger::deals_combat_damage_to_player_or_battle(ObjectFilter::attached_self()),
                vec![],
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::Fixed(1),
                },
            )
            .with_text(
                "Whenever this creature deals combat damage to a player or battle, you gain 1 life.",
            ),
        )
}

#[test]
fn a_player_or_battle_combat_damage_trigger_ignores_blockers() {
    // Rules 510.2 / 603.2c: blocked, it tramples over to the battle: one
    // trigger, for the battle, none for the blocker.
    let s = Scenario::new()
        .permanent(P0, siege())
        .permanent(P0, raider())
        .permanent(P1, test_bear())
        .step(Step::DeclareAttackers)
        .build();
    let b = battle_id(&s, &SIEGE);
    let r = s.find_on_battlefield(P0, &RAIDER).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR).unwrap();
    let s = attack_battle(&s, P0, &[r], b);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P1, bear, r);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::AssignCombatDamage { .. }))
    });
    let s = act(
        &s,
        GameAction::AssignCombatDamage {
            player: P0,
            assignment: vec![
                DamageAssignment {
                    target: Target::Object(bear),
                    amount: 2,
                },
                DamageAssignment {
                    target: Target::Object(b),
                    amount: 3,
                },
            ],
        },
    );
    // The raider's trigger and the Siege's (its last counter came off).
    let raider_triggers = s.stack.iter().filter(|e| e.source_object() == r).count();
    assert_eq!(raider_triggers, 1);

    // Unblocked at a player: one trigger.
    let s = Scenario::new()
        .permanent(P0, raider())
        .step(Step::DeclareAttackers)
        .build();
    let r = s.find_on_battlefield(P0, &RAIDER).unwrap();
    let s = attack(&s, P0, &[r], P1);
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 21);
}

#[test]
fn a_recipient_dealt_damage_event_knows_its_sources() {
    // Rules 510.2 / 603.2c: "whenever one or more creatures you control
    // deal combat damage to a player": once for the player, "those
    // creatures" being the ones that dealt it.
    const CAPTAIN: OracleId = OracleId::from_static("test-captain");
    let captain = CardDefinition::enchantment(CAPTAIN, "Test Captain", "{1}").with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::RecipientDealtDamage)
                    .source(ObjectFilter::creature().you_control())
                    .with(EventPredicate::Combat(true))
                    .by(Who::Any),
            ),
            vec![],
            Effect::Pump {
                what: Objects::named("them"),
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(0),
            },
        )
        .with_text("Whenever one or more creatures you control deal combat damage to a player, those creatures get +1/+0 until end of turn."),
    );
    let s = Scenario::new()
        .permanent(P0, captain)
        .permanent(P0, test_bear())
        .permanent(P0, ogre())
        .permanent(P0, siege())
        .step(Step::DeclareAttackers)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR).unwrap();
    let ogre = s.find_on_battlefield(P0, &OGRE).unwrap();
    let b = battle_id(&s, &SIEGE);
    let s = act(
        &s,
        GameAction::declare_attackers(
            P0,
            vec![
                AttackDeclaration {
                    attacker: bear,
                    target: AttackTarget::Player(P1),
                },
                AttackDeclaration {
                    attacker: ogre,
                    target: AttackTarget::Player(P1),
                },
            ],
        )
        .build(),
    );
    let s = advance_until(&s, |s| !s.stack.is_empty());
    assert_eq!(s.stack.len(), 1, "once, for the player");
    let s = resolve_top(&s);
    assert_eq!(s.power(bear), Some(3), "it dealt the damage");
    assert_eq!(s.power(ogre), Some(4), "so did it");
    assert_eq!(s.object(b).unwrap().counter(&CounterKind::defense()), 3);
}

#[test]
fn battles_a_player_protects_and_creatures_attacking_battles_are_filters() {
    // Rule 310.9e: "a battle you protect"; 508.1b: "attacking a battle";
    // "attacked a battle this turn" (judged later in the turn too).
    let s = Scenario::new()
        .permanent(P0, siege())
        .permanent(P1, rally_siege())
        .permanent(P0, test_bear())
        .permanent(P0, ogre())
        .step(Step::DeclareAttackers)
        .build();
    let mine = battle_id(&s, &SIEGE);
    let theirs = battle_id(&s, &RALLY_SIEGE);
    let bear = s.find_on_battlefield(P0, &BEAR).unwrap();
    let ogre = s.find_on_battlefield(P0, &OGRE).unwrap();
    let you_protect = ObjectFilter::permanent().protected_by(ControllerFilter::You);
    assert!(s.objects_matching(&you_protect, P0, None).contains(&theirs));
    assert!(!s.objects_matching(&you_protect, P0, None).contains(&mine));
    let s = act(
        &s,
        GameAction::declare_attackers(
            P0,
            vec![
                AttackDeclaration {
                    attacker: bear,
                    target: AttackTarget::Battle(mine),
                },
                AttackDeclaration {
                    attacker: ogre,
                    target: AttackTarget::Player(P1),
                },
            ],
        )
        .build(),
    );
    let attacking = ObjectFilter::creature().attacking_battle();
    assert!(s.objects_matching(&attacking, P0, None).contains(&bear));
    assert!(!s.objects_matching(&attacking, P0, None).contains(&ogre));
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    let attacked = ObjectFilter::creature().attacked_battle_this_turn();
    assert!(s.objects_matching(&attacked, P0, None).contains(&bear));
    assert!(!s.objects_matching(&attacked, P0, None).contains(&ogre));
}

const BOMBARDMENT: OracleId = OracleId::from_static("test-bombardment");

/// "Whenever a creature you control attacks, this enchantment deals 1
/// damage to the player or planeswalker that creature is attacking."
fn bombardment() -> CardDefinition {
    CardDefinition::enchantment(BOMBARDMENT, "Test Bombardment", "{2}{R}").with_ability(
        Ability::triggered(
            Trigger::attacks(ObjectFilter::creature().you_control()),
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::WhatItAttacks(Objects::Triggering),
                amount: Amount::Fixed(1),
            },
        )
        .with_text("Whenever a creature you control attacks, this enchantment deals 1 damage to the player or planeswalker that creature is attacking."),
    )
}

#[test]
fn the_player_or_planeswalker_a_creature_attacks_is_never_a_battle() {
    // Rule 508.1b: "the player or planeswalker it's attacking"
    // names no battle; a creature attacking a battle gives the words
    // nothing to damage (Raid Bombardment's ruling).
    let s = Scenario::new()
        .permanent(P0, siege())
        .permanent(P0, test_bear())
        .permanent(P0, bombardment())
        .step(Step::DeclareAttackers)
        .build();
    let b = battle_id(&s, &SIEGE);
    let bear = s.find_on_battlefield(P0, &BEAR).unwrap();
    let s = attack_battle(&s, P0, &[bear], b);
    assert_eq!(s.stack.len(), 1, "the trigger is on the stack");
    let s = advance_until(&s, |s| s.stack.is_empty() && s.pending.is_none());
    assert_eq!(defense(&s, b), 3, "the battle isn't dealt the damage");
    assert_eq!(s.player(P1).life, 20);
}

/// Rules 508.1h / 310.9: "creatures can't attack you or planeswalkers you
/// control unless their controller pays {2}": a battle you protect is
/// neither, so attacking it costs nothing. "Can't attack unless ..." says
/// nothing of what's attacked, so it covers battles.
#[test]
fn rule_508_1h_a_cost_to_attack_players_or_planeswalkers_spares_battles() {
    let taxed = |defending: Who| {
        CardDefinition::enchantment(OracleId::new("test-toll"), "Test Toll", "{0}").with_ability(
            Ability::Static(
                StaticAbility::cost_to_attack(
                    ObjectFilter::creature(),
                    defending,
                    ManaCost::parse("{2}").unwrap(),
                )
                .or_planeswalkers(),
            ),
        )
    };
    let attacks = |toll: CardDefinition| {
        let s = Scenario::new()
            .permanent(P0, siege())
            .permanent(P0, test_bear())
            .permanent(P1, toll)
            .step(Step::DeclareAttackers)
            .build();
        let b = battle_id(&s, &SIEGE);
        let bear = s.find_on_battlefield(P0, &BEAR).unwrap();
        try_attack_battle(&s, P0, bear, b).is_ok()
    };
    assert!(attacks(taxed(Who::You)));
    assert!(!attacks(taxed(Who::Any)));
}

/// Rules 508.1c / 611.2c: "until your next turn, each player may attack only
/// [their opponent] and planeswalkers controlled by that opponent": no
/// creature, whoever controls it and whenever it arrives, can be declared
/// attacking a battle until that turn; the player can still be attacked.
#[test]
fn rule_508_1c_only_players_and_planeswalkers_may_be_attacked() {
    let decree = CardDefinition::sorcery(OracleId::new("test-decree"), "Decree", "{0}").spell(
        vec![],
        Effect::UntilYourNextTurn(Box::new(Effect::restrict(
            Objects::Matching(ObjectFilter::creature()),
            Restriction::CantAttackBattles,
        ))),
    );
    let s = Scenario::new()
        .permanent(P0, siege())
        .permanent(P0, test_bear())
        .card_in_hand(P0, decree)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let at_attack = |s: &GameState| {
        advance_until(s, |s| {
            s.turn.active_player == P0
                && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
        })
    };
    let b = battle_id(&s, &SIEGE);
    let bear = s.find_on_battlefield(P0, &BEAR).unwrap();
    assert!(try_attack_battle(&at_attack(&s), P0, bear, b).is_ok());
    let card = s.find_in_hand_named(P0, "Decree").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    let s = at_attack(&s);
    assert!(try_attack_battle(&s, P0, bear, b).is_err());
    let options = queries::attack_options(&s, P0);
    assert_eq!(options[0].targets, [AttackTarget::Player(P1)]);
    // It ends as P0's next turn begins.
    let s = act(&s, GameAction::declare_attackers(P0, vec![]).build());
    let s = at_attack(&advance_until(&s, |s| s.turn.active_player == P1));
    assert!(try_attack_battle(&s, P0, bear, b).is_ok());
}

/// "As this enters, choose left or right. Each player may attack only the
/// nearest opponent in the chosen direction and planeswalkers controlled by
/// that opponent."
fn rampart() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-rampart"),
        "Test Rampart",
        "{0}",
        &[],
        1,
        5,
    )
    .with_ability(Ability::as_enters_choose(EnterChoiceKind::Direction))
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::creature(),
        restriction: Restriction::AttacksOnlyInChosenDirection,
    }))
}

/// Rules 508.1c, 614.12a: with a direction chosen, only the nearest opponent
/// that way (of two players, the other one either way) and their
/// planeswalkers can be attacked: a battle can't. One that entered with no
/// choice made restricts nothing.
#[test]
fn rule_508_1c_attacking_only_the_nearest_opponent_leaves_battles_alone() {
    let s = Scenario::new()
        .permanent(P0, siege())
        .permanent(P0, test_bear())
        .permanent(P0, rampart())
        .step(Step::DeclareAttackers)
        .build();
    let b = battle_id(&s, &SIEGE);
    let bear = s.find_on_battlefield(P0, &BEAR).unwrap();
    attack_battle(&s, P0, &[bear], b);
    for direction in 0..2 {
        let s = Scenario::new()
            .turn(3)
            .permanent(P0, siege())
            .permanent(P0, test_bear())
            .card_in_hand(P0, rampart())
            .unknown_library(P0, 3)
            .unknown_library(P1, 3)
            .build();
        let card = s.find_in_hand_named(P0, "Test Rampart").unwrap();
        let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
        assert!(matches!(
            s.pending,
            Some(Decision::EnterChoice {
                kind: EnterChoiceKind::Direction,
                ..
            })
        ));
        assert!(
            apply(
                &s,
                GameAction::ChooseOption {
                    player: P0,
                    option: 2
                },
                &ApplyFlags::NONE
            )
            .is_err()
        );
        let s = option(&s, P0, direction);
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
        });
        let b = battle_id(&s, &SIEGE);
        let bear = s.find_on_battlefield(P0, &BEAR).unwrap();
        let options = queries::attack_options(&s, P0);
        let options = &options.iter().find(|o| o.attacker == bear).unwrap().targets;
        assert_eq!(options, &vec![AttackTarget::Player(P1)]);
        assert!(try_attack_battle(&s, P0, bear, b).is_err());
        attack(&s, P0, &[bear], P1);
    }
}

/// Rule 508.4: "tapped and attacking that player or a planeswalker they
/// control" leaves its controller only those to choose from, not a battle
/// that player protects, for each creature.
#[test]
fn attacking_that_player_or_a_planeswalker_isnt_attacking_a_battle() {
    let walker = CardDefinition::planeswalker(
        OracleId::new("test-walker"),
        "Test Walker",
        "{0}",
        "Test",
        3,
    );
    let muster = |player: PlayerRef| {
        CardDefinition::instant(OracleId::new("test-muster"), "Muster", "{0}").spell(
            vec![],
            Effect::seq(vec![
                Effect::create_tokens(
                    CardDefinition::creature_token("Recruit", &[Color::White], &["Soldier"], 1, 1),
                    2,
                )
                .named("created"),
                Effect::PutIntoCombatAttackingPlayerOrPlaneswalker {
                    what: Objects::named("created"),
                    player,
                },
            ]),
        )
    };
    let cast_with = |base: Scenario, player: PlayerRef| {
        let s = base
            .permanent(P0, siege())
            .permanent(P0, test_bear())
            .card_in_hand(P0, muster(player))
            .step(Step::DeclareAttackers)
            .build();
        let bear = s.find_on_battlefield(P0, &BEAR).unwrap();
        let s = attack(&s, P0, &[bear], P1);
        let card = s.find_in_hand_named(P0, "Muster").unwrap();
        resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap())
    };
    let attacked = |s: &GameState| -> Vec<Option<AttackTarget>> {
        s.permanents()
            .filter(|o| o.card.is_token)
            .map(|o| o.attacking)
            .collect()
    };
    // Only the player: nothing to choose, battle or not.
    let s = cast_with(Scenario::new(), PlayerRef::EachOpponent);
    assert!(s.pending.is_none(), "{:?}", s.pending);
    assert_eq!(attacked(&s), [Some(AttackTarget::Player(P1)); 2]);
    // With a planeswalker, each creature's choice is between the two.
    let mut s = cast_with(
        Scenario::new().permanent(P1, walker),
        PlayerRef::EachOpponent,
    );
    let walker = s.find_on_battlefield_named(P1, "Test Walker").unwrap();
    for pick in [1, 0] {
        let Some(Decision::EffectChoice {
            choice: EffectChoice::AttackTarget { options, .. },
            ..
        }) = &s.pending
        else {
            panic!("expected a choice, got {:?}", s.pending);
        };
        let both = [AttackTarget::Player(P1), AttackTarget::Planeswalker(walker)];
        assert_eq!(options[..], both);
        s = option(&s, P0, pick);
    }
    let theirs = [AttackTarget::Planeswalker(walker), AttackTarget::Player(P1)];
    assert_eq!(attacked(&s), theirs.map(Some));
}

// ----- 508.1c: attacking only in a chosen direction --------------------------

/// "{0}: Choose left or right." and "Each player may attack only the nearest
/// opponent in the last chosen direction and planeswalkers controlled by
/// that opponent."
fn barrier() -> CardDefinition {
    CardDefinition::enchantment(OracleId::new("test-barrier"), "Barrier", "{4}{W}")
        .with_ability(
            Ability::activated(vec![], vec![], Effect::ChooseDirection)
                .with_text("{0}: Choose left or right."),
        )
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::creature(),
            restriction: Restriction::AttacksOnlyInChosenDirection,
        }))
}

#[test]
fn a_chosen_direction_leaves_only_the_opponent_and_their_planeswalkers_to_attack() {
    // Rules 508.1c / 607.2d: with two players the nearest opponent is the
    // same in either direction, but a battle is neither that opponent nor a
    // planeswalker they control. Rule 607.5a: with no direction chosen, it
    // restricts nothing.
    let s = Scenario::new()
        .permanent(P0, barrier())
        .permanent(P0, siege())
        .permanent(P0, test_bear())
        .permanent(P1, test_jace())
        .step(Step::DeclareAttackers)
        .build();
    let b = battle_id(&s, &SIEGE);
    let bear = s.find_on_battlefield(P0, &BEAR).unwrap();
    assert!(try_attack_battle(&s, P0, bear, b).is_ok());

    for (pick, word) in [(0, "left"), (1, "right")] {
        let s = Scenario::new()
            .permanent(P0, barrier())
            .permanent(P0, siege())
            .permanent(P0, test_bear())
            .permanent(P1, test_jace())
            .unknown_library(P0, 3)
            .unknown_library(P1, 3)
            .build();
        let source = s.find_on_battlefield_named(P0, "Barrier").unwrap();
        let s = resolve_top(&activate(&s, P0, source, 0, vec![], Payment::default()).unwrap());
        assert_eq!(queries::choice_labels(&s), ["Left", "Right"]);
        let s = option(&s, P0, pick);
        let view = &queries::board_view(&s)[&source.0];
        assert_eq!(view.chosen, [format!("chosen direction: {word}")]);
        // The last one chosen counts.
        let s = resolve_top(&activate(&s, P0, source, 0, vec![], Payment::default()).unwrap());
        let s = option(&s, P0, 1 - pick);
        let direction = s.object(source).unwrap().chosen_direction;
        let other = [Direction::Left, Direction::Right][1 - pick];
        assert_eq!(direction, Some(other));

        let s = to_declare_attackers(&s);
        let b = battle_id(&s, &SIEGE);
        let bear = s.find_on_battlefield(P0, &BEAR).unwrap();
        let jace = s.find_on_battlefield_named(P1, "Test Jace").unwrap();
        assert!(try_attack_battle(&s, P0, bear, b).is_err());
        let options = queries::attack_options(&s, P0);
        assert_eq!(
            options.iter().find(|o| o.attacker == bear).unwrap().targets,
            [AttackTarget::Player(P1), AttackTarget::Planeswalker(jace)]
        );
        attack(&s, P0, &[bear], P1);
    }
}
