//! Behaviour tests for the red Warhammer 40,000 (40K) cards: each test puts
//! the card in a position and checks it does what its oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn on(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on the battlefield"))
}

/// Resolves the stack, answering each trigger's targets with `targets` and
/// each cascade offer by casting the card free at `cascade` (or declining).
fn settle(s: &GameState, targets: &[Target], cascade: Option<&[Target]>) -> GameState {
    let mut s = s.clone();
    for _ in 0..60 {
        s = match s.pending.clone() {
            Some(Decision::TriggerTargets { player, .. }) => {
                choose_targets(&s, player, targets.to_vec())
            }
            Some(Decision::EffectChoice {
                player,
                choice: EffectChoice::CastIfAble { card, .. },
                ..
            }) => match cascade {
                Some(t) => cast_from(&s, player, card, t.to_vec(), free()).unwrap(),
                None => option(&s, player, 0),
            },
            Some(_) => return s,
            None if !s.stack.is_empty() => resolve_top(&s),
            None => return s,
        };
    }
    s
}

fn counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// A red creature with the Demon subtype, for the cards that care.
fn demon(cost: &str, power: i32, toughness: i32) -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-demon"),
        "Test Demon",
        cost,
        &["Demon"],
        power,
        toughness,
    )
}

fn test_demon() -> OracleId {
    OracleId::new("test-demon")
}

/// Acolyte Hybrid: the artifact's controller draws, only if it was destroyed
/// (an indestructible one isn't), and the target is optional.
#[test]
fn acolyte_hybrid_destroys_an_artifact_and_its_controller_draws() {
    let run = |artifact: CardDefinition, target: bool| {
        let id = artifact.oracle_id.clone().unwrap();
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[ACOLYTE_HYBRID])
            .permanent(P1, artifact)
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build();
        let rock = on(&s, P1, &id);
        let s = attack(&s, P0, &[on(&s, P0, &ACOLYTE_HYBRID)], P1);
        let targets = if target {
            vec![Target::Object(rock)]
        } else {
            vec![]
        };
        let s = settle(&choose_targets(&s, P0, targets), &[], None);
        (
            s.find_on_battlefield(P1, &id).is_some(),
            s.player(P0).hand.len(),
            s.player(P1).hand.len(),
        )
    };
    let relic = || CardDefinition::artifact(OracleId::new("test-relic"), "Test Relic", "{2}");
    assert_eq!(run(relic(), true), (false, 0, 1));
    assert_eq!(run(relic(), false), (true, 0, 0));
    let indestructible = relic().with_keywords(&[Keyword::Indestructible]);
    assert_eq!(run(indestructible, true), (true, 0, 0));
}

/// Aspiring Champion: its sacrifice puts the first creature card onto the
/// battlefield, and only a Demon deals damage equal to its power.
#[test]
fn aspiring_champion_becomes_a_creature_and_a_demon_deals_damage() {
    let run = |creature: CardDefinition| {
        let id = creature.oracle_id.clone().unwrap();
        let s = Scenario::new()
            .battlefield(P0, &[ASPIRING_CHAMPION])
            .library(P0, &[MOUNTAIN, LIGHTNING_BOLT])
            .card_in_library(P0, creature)
            .library(P0, &[MOUNTAIN])
            .build();
        let s = hit_unblocked(&s, on(&s, P0, &ASPIRING_CHAMPION));
        let s = settle(&s, &[], None);
        assert!(s.find_in_graveyard(P0, &ASPIRING_CHAMPION).is_some());
        on(&s, P0, &id);
        assert_eq!(s.player(P0).library.len(), 3);
        s.player(P1).life
    };
    assert_eq!(run(demon("{7}", 6, 6)), 20 - 3 - 6);
    let ogre = CardDefinition::creature(
        OracleId::new("test-ogre"),
        "Test Ogre",
        "{7}",
        &["Ogre"],
        6,
        6,
    );
    assert_eq!(run(ogre), 20 - 3);
}

/// Aspiring Champion: with the Champion gone before its ability resolves,
/// nothing is sacrificed and nothing is revealed.
#[test]
fn aspiring_champion_gone_reveals_nothing() {
    let s = Scenario::new()
        .battlefield(P0, &[ASPIRING_CHAMPION])
        .battlefield(P0, &[MOUNTAIN])
        .hand(P0, &[LIGHTNING_BOLT])
        .library(P0, &[GRIZZLY_BEARS])
        .build();
    let champion = on(&s, P0, &ASPIRING_CHAMPION);
    let mountain = on(&s, P0, &MOUNTAIN);
    let s = hit_unblocked(&s, champion);
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(champion)],
        Payment::tap(&[mountain]),
    );
    let s = settle(&s, &[], None);
    assert_eq!(s.player(P0).library.len(), 1);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
}

/// Bloodcrusher of Khorne gives your other creatures trample, and Herald of
/// Slaanesh gives your other Demons haste (near-identical statics).
#[test]
fn bloodcrusher_and_herald_grant_their_keywords() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[BLOODCRUSHER_OF_KHORNE, HERALD_OF_SLAANESH, GRIZZLY_BEARS],
        )
        .battlefield(P1, &[HILL_GIANT])
        .permanent(P1, demon("{2}", 2, 2))
        .build();
    let has = |p, card: &OracleId, k| s.has_keyword(on(&s, p, card), k);
    assert!(has(P0, &GRIZZLY_BEARS, Keyword::Trample));
    assert!(!has(P1, &HILL_GIANT, Keyword::Trample));
    assert!(has(P0, &BLOODCRUSHER_OF_KHORNE, Keyword::Haste));
    assert!(!has(P0, &HERALD_OF_SLAANESH, Keyword::Haste));
    assert!(!has(P0, &GRIZZLY_BEARS, Keyword::Haste));
    assert!(!has(P1, &test_demon(), Keyword::Haste));
}

/// Herald of Slaanesh: Demon spells cost {2} less, generic mana only.
#[test]
fn herald_of_slaanesh_reduces_only_generic_mana() {
    let castable = |cost: &str, red: u32| {
        let s = Scenario::new()
            .battlefield(P0, &[HERALD_OF_SLAANESH])
            .card_in_hand(P0, demon(cost, 3, 3))
            .mana(P0, ManaType::Red, red)
            .build();
        try_cast(&s, P0, &test_demon(), vec![], Payment::from_pool()).is_ok()
    };
    assert!(castable("{2}{R}{R}", 2));
    assert!(!castable("{3}{R}{R}", 2));
    assert!(castable("{R}{R}{R}", 3));
    assert!(!castable("{R}{R}{R}", 2), "colored mana isn't reduced");
    let bears = Scenario::new()
        .battlefield(P0, &[HERALD_OF_SLAANESH])
        .hand(P0, &[HILL_GIANT])
        .mana(P0, ManaType::Red, 3)
        .build();
    assert!(try_cast(&bears, P0, &HILL_GIANT, vec![], Payment::from_pool()).is_err());
}

/// Bloodthirster untaps and adds a combat phase, in which it can't attack
/// the player it already attacked, though another creature can.
#[test]
fn bloodthirster_attacks_a_player_once_a_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[BLOODTHIRSTER, GRIZZLY_BEARS])
        .permanent(P1, test_jace())
        .build();
    let (thirster, bears) = (on(&s, P0, &BLOODTHIRSTER), on(&s, P0, &GRIZZLY_BEARS));
    let jace = on(&s, P1, &test_jace().oracle_id.unwrap());
    let s = settle(&hit_unblocked(&s, thirster), &[], None);
    assert_eq!(s.player(P1).life, 14);
    assert!(!s.object(thirster).unwrap().tapped);
    let s = to_declare_attackers(&s);
    assert_eq!(s.turn.number, 1, "an additional combat phase this turn");
    assert!(try_declare_attack(&s, P0, &[thirster], P1).is_err());
    assert!(try_declare_attack(&s, P0, &[bears], P1).is_ok());
    // The restriction is on attacking the player, not their planeswalkers.
    let at_jace = GameAction::declare_attackers(
        P0,
        vec![AttackDeclaration {
            attacker: thirster,
            target: AttackTarget::Planeswalker(jace),
        }],
    )
    .build();
    assert!(apply(&s, at_jace, &ApplyFlags::NONE).is_ok());
}

/// Bloodthirster: a planeswalker attacked first leaves the player free to be
/// attacked in a later combat.
#[test]
fn bloodthirster_attacking_a_planeswalker_doesnt_count() {
    let s = Scenario::new()
        .battlefield(P0, &[BLOODTHIRSTER, GRIZZLY_BEARS])
        .permanent(P1, test_jace())
        .permanent(P0, {
            CardDefinition::enchantment(OracleId::new("test-again"), "Test Again", "{1}")
                .with_ability(
                    Ability::activated(
                        vec![],
                        vec![],
                        Effect::seq(vec![
                            Effect::Untap(Objects::Matching(ObjectFilter::creature())),
                            Effect::additional_combat_phase(),
                        ]),
                    )
                    .with_text("{0}: Untap all creatures and fight on."),
                )
        })
        .build();
    let thirster = on(&s, P0, &BLOODTHIRSTER);
    let again = on(&s, P0, &OracleId::new("test-again"));
    let jace = on(&s, P1, &test_jace().oracle_id.unwrap());
    let s = act(
        &to_declare_attackers(&s),
        GameAction::declare_attackers(
            P0,
            vec![AttackDeclaration {
                attacker: thirster,
                target: AttackTarget::Planeswalker(jace),
            }],
        )
        .build(),
    );
    let s = advance_until(&s, |s| {
        s.turn.step == Step::EndOfCombat && s.priority == Some(P0)
    });
    let s = resolve_top(&activate(&s, P0, again, 0, vec![], Payment::default()).unwrap());
    let s = to_declare_attackers(&s);
    assert_eq!(s.turn.number, 1);
    assert!(try_declare_attack(&s, P0, &[thirster], P1).is_ok());
}

/// Chaos Terminator Lord: another creature of yours gains double strike at
/// the beginning of combat.
#[test]
fn chaos_terminator_lord_gives_another_creature_double_strike() {
    let s = Scenario::new()
        .battlefield(P0, &[CHAOS_TERMINATOR_LORD, GRIZZLY_BEARS, HILL_GIANT])
        .build();
    let (lord, bears) = (
        on(&s, P0, &CHAOS_TERMINATOR_LORD),
        on(&s, P0, &GRIZZLY_BEARS),
    );
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let itself = GameAction::ChooseTargets {
        player: P0,
        targets: vec![Target::Object(lord)],
    };
    assert!(apply(&s, itself, &ApplyFlags::NONE).is_err());
    let s = settle(&s, &[Target::Object(bears)], None);
    assert!(s.has_keyword(bears, Keyword::DoubleStrike));
}

/// Dark Apostle: two activations give the next noncreature spell two
/// instances of cascade; a creature spell cast first doesn't use them up, and
/// the noncreature spell after has none.
#[test]
fn dark_apostle_gives_the_next_noncreature_spell_cascade() {
    let s = Scenario::new()
        .battlefield(P0, &[DARK_APOSTLE, DARK_APOSTLE])
        .hand(P0, &[GRIZZLY_BEARS, MURDER, LIGHTNING_BOLT])
        .battlefield(P1, &[SERRA_ANGEL])
        .library(P0, &[SHOCK, FOREST, SHOCK, FOREST, FOREST]);
    let mut s = plenty(s, P0).build();
    let angel = on(&s, P1, &SERRA_ANGEL);
    let apostles: Vec<ObjectId> = s
        .battlefield
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().controller == P0)
        .collect();
    for a in apostles {
        s = resolve_top(&activate(&s, P0, a, 0, vec![], Payment::from_pool()).unwrap());
    }
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1, "a creature spell has no cascade");
    let s = resolve_top(&s);
    let s = cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 3, "two cascade triggers");
    let s = settle(&s, &[], Some(&[Target::Player(P1)]));
    assert_eq!(s.player(P1).life, 16);
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 1, "only the next one");
}

/// Exocrine: X damage to each player and each other creature, and with X at
/// 5 a card as well.
#[test]
fn exocrine_deals_x_to_everything_else() {
    let run = |x: u32| {
        let s = Scenario::new()
            .hand(P0, &[EXOCRINE])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[SERRA_ANGEL])
            .library(P0, &[FOREST, FOREST])
            .mana(P0, ManaType::Red, x + 3)
            .build();
        let s = cast_x(&s, P0, &EXOCRINE, vec![], x, Payment::from_pool());
        settle(&s, &[], None)
    };
    let s = run(3);
    assert_eq!((s.player(P0).life, s.player(P1).life), (17, 17));
    assert_eq!(pt(&s, on(&s, P0, &EXOCRINE)), (5, 5));
    assert_eq!(s.object(on(&s, P0, &EXOCRINE)).unwrap().damage, 0);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
    assert!(s.player(P0).hand.is_empty());
    let s = run(5);
    assert_eq!((s.player(P0).life, s.player(P1).life), (15, 15));
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Keeper of Secrets: a spell cast from exile (here by cascade) deals its
/// mana value; one from hand deals nothing.
#[test]
fn keeper_of_secrets_punishes_spells_from_elsewhere() {
    let s = Scenario::new()
        .battlefield(P0, &[KEEPER_OF_SECRETS])
        .hand(P0, &[NOISE_MARINE])
        .library(P0, &[HILL_GIANT, FOREST])
        .mana(P0, ManaType::Red, 5)
        .build();
    let s = cast(&s, P0, &NOISE_MARINE, vec![], Payment::from_pool());
    let s = settle(&s, &[Target::Player(P1)], Some(&[]));
    on(&s, P0, &HILL_GIANT);
    // Hill Giant's mana value, then Noise Marine's two spells.
    assert_eq!(s.player(P1).life, 20 - 4 - 2);
}

/// Khârn the Betrayer: damage is prevented and the opponent gains control of
/// it; the player who lost control draws two cards.
#[test]
fn kharn_the_betrayer_changes_sides_when_damaged() {
    let s = Scenario::new()
        .battlefield(P0, &[KHARN_THE_BETRAYER])
        .hand(P0, &[LIGHTNING_BOLT, SHOCK])
        .mana(P0, ManaType::Red, 2)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let kharn = on(&s, P0, &KHARN_THE_BETRAYER);
    let bolt = |s: &GameState, card: &OracleId| {
        let t = vec![Target::Object(kharn)];
        resolve_top(&cast(s, P0, card, t, Payment::from_pool()))
    };
    let s = bolt(&s, &LIGHTNING_BOLT);
    let o = s.object(kharn).unwrap();
    assert_eq!((o.controller, o.damage), (P1, 0));
    assert_eq!(s.stack.len(), 1, "the draw is a triggered ability");
    let s = settle(&s, &[], None);
    assert_eq!((s.player(P0).hand.len(), s.player(P1).hand.len()), (3, 0));
    // Back again: this time the opponent lost control of it.
    let s = settle(&bolt(&s, &SHOCK), &[], None);
    assert_eq!(s.object(kharn).unwrap().controller, P0);
    assert_eq!((s.player(P0).hand.len(), s.player(P1).hand.len()), (2, 2));
}

/// Khârn the Betrayer: leaving the battlefield is losing control of it, and
/// it must attack.
#[test]
fn kharn_the_betrayer_dying_draws_two_and_it_must_attack() {
    let s = Scenario::new()
        .battlefield(P0, &[KHARN_THE_BETRAYER])
        .hand(P0, &[MURDER])
        .mana(P0, ManaType::Black, 3)
        .unknown_library(P0, 5)
        .build();
    let kharn = on(&s, P0, &KHARN_THE_BETRAYER);
    let declare = to_declare_attackers(&s);
    assert!(try_declare_attack(&declare, P0, &[], P1).is_err());
    let s = play(&s, P0, &MURDER, vec![Target::Object(kharn)]);
    let s = settle(&s, &[], None);
    assert_eq!((s.player(P0).hand.len(), s.player(P1).hand.len()), (2, 0));
}

/// Khârn the Betrayer blocked by two creatures: all the combat damage dealt
/// to it at once is prevented, and it changes sides once (615.5).
#[test]
fn kharn_the_betrayer_double_blocked_changes_sides_once() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[KHARN_THE_BETRAYER])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let kharn = on(&s, P0, &KHARN_THE_BETRAYER);
    let s = attack(&s, P0, &[kharn], P1);
    let s = to_declare_blockers(&s);
    let blocks = [
        (on(&s, P1, &GRIZZLY_BEARS), kharn),
        (on(&s, P1, &HILL_GIANT), kharn),
    ];
    let s = try_declare_blocks(&s, P1, &blocks).unwrap();
    let s = advance_until(&s, |s| {
        s.pending.is_some() || s.turn.step == Step::EndOfCombat
    });
    let s = match s.pending.clone() {
        Some(d @ Decision::AssignCombatDamage { .. }) => act(
            &s,
            GameAction::AssignCombatDamage {
                player: P0,
                assignment: default_damage_assignment(&d),
            },
        ),
        _ => s,
    };
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.object(kharn).unwrap().controller, P1);
    assert_eq!((s.player(P0).hand.len(), s.player(P1).hand.len()), (2, 0));
}

/// Knight Rampager must attack the opponent themself, not their
/// planeswalker, and its death deals 4 damage to them.
#[test]
fn knight_rampager_attacks_the_player_and_dies_for_four() {
    let s = Scenario::new()
        .battlefield(P0, &[KNIGHT_RAMPAGER])
        .permanent(P1, test_jace())
        .hand(P0, &[MURDER])
        .mana(P0, ManaType::Black, 3)
        .build();
    let knight = on(&s, P0, &KNIGHT_RAMPAGER);
    let jace = on(&s, P1, &test_jace().oracle_id.unwrap());
    let d = to_declare_attackers(&s);
    assert!(try_declare_attack(&d, P0, &[], P1).is_err());
    let at_jace = GameAction::declare_attackers(
        P0,
        vec![AttackDeclaration {
            attacker: knight,
            target: AttackTarget::Planeswalker(jace),
        }],
    )
    .build();
    assert!(apply(&d, at_jace, &ApplyFlags::NONE).is_err());
    assert!(try_declare_attack(&d, P0, &[knight], P1).is_ok());
    let s = play(&s, P0, &MURDER, vec![Target::Object(knight)]);
    assert!(s.pending.is_none(), "nobody chooses the target");
    let s = settle(&s, &[], None);
    assert_eq!(s.player(P1).life, 16);
}

/// Let the Galaxy Burn: X plus 2 damage, sparing a creature that entered this
/// turn, the cascaded one included.
#[test]
fn let_the_galaxy_burn_spares_this_turns_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[SERRA_ANGEL])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[LET_THE_GALAXY_BURN])
        .library(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 7)
        .build();
    let s = cast_x(
        &s,
        P0,
        &LET_THE_GALAXY_BURN,
        vec![],
        1,
        Payment::from_pool(),
    );
    let s = settle(&s, &[], Some(&[]));
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert_eq!(s.object(on(&s, P0, &SERRA_ANGEL)).unwrap().damage, 3);
    assert_eq!(s.object(on(&s, P0, &GRIZZLY_BEARS)).unwrap().damage, 0);
}

/// Noise Marine alone counts itself; a declined cascade casts nothing.
#[test]
fn noise_marine_counts_the_spells_cast_this_turn() {
    let s = Scenario::new()
        .hand(P0, &[NOISE_MARINE])
        .library(P0, &[HILL_GIANT])
        .mana(P0, ManaType::Red, 5)
        .build();
    let s = cast(&s, P0, &NOISE_MARINE, vec![], Payment::from_pool());
    let s = settle(&s, &[Target::Player(P1)], None);
    assert_eq!(s.player(P1).life, 19);
    let s = Scenario::new()
        .hand(P0, &[NOISE_MARINE])
        .library(P0, &[HILL_GIANT])
        .mana(P0, ManaType::Red, 5)
        .build();
    let s = cast(&s, P0, &NOISE_MARINE, vec![], Payment::from_pool());
    let s = settle(&s, &[Target::Player(P1)], Some(&[]));
    assert_eq!(s.player(P1).life, 18);
}

/// Screamer-Killer: a creature spell of mana value 5 or more, not a cheaper
/// one or a noncreature spell.
#[test]
fn screamer_killer_answers_big_creature_spells() {
    let run = |card: OracleId, targets: Vec<Target>| {
        let s = Scenario::new()
            .battlefield(P0, &[SCREAMER_KILLER])
            .hand(P0, std::slice::from_ref(&card));
        let s = plenty(s, P0).build();
        let s = cast(&s, P0, &card, targets, Payment::from_pool());
        settle(&s, &[Target::Player(P1)], None).player(P1).life
    };
    assert_eq!(run(SERRA_ANGEL, vec![]), 15);
    assert_eq!(run(HILL_GIANT, vec![]), 20);
    assert_eq!(run(LIGHTNING_BOLT, vec![Target::Player(P0)]), 20);
}

/// The Red Terror: one counter for each red source and each time it deals
/// damage, however many it's dealt to; not for others' or other colors'.
#[test]
fn the_red_terror_grows_with_red_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_RED_TERROR])
        .battlefield(P1, &[SERRA_ANGEL, HILL_GIANT])
        .hand(P0, &[LIGHTNING_BOLT, LET_THE_GALAXY_BURN])
        .hand(P1, &[SHOCK])
        .mana(P0, ManaType::Red, 8)
        .mana(P1, ManaType::Red, 1)
        .build();
    let terror = on(&s, P0, &THE_RED_TERROR);
    let s = play(&s, P0, &LIGHTNING_BOLT, vec![Target::Player(P1)]);
    let s = settle(&s, &[], None);
    assert_eq!(counters(&s, terror), 1);
    let s = act(&s, GameAction::pass(P0));
    let s = play(&s, P1, &SHOCK, vec![Target::Player(P0)]);
    let s = settle(&s, &[], None);
    assert_eq!(counters(&s, terror), 1, "the opponent's source");
    let s = cast_x(
        &s,
        P0,
        &LET_THE_GALAXY_BURN,
        vec![],
        0,
        Payment::from_pool(),
    );
    let s = settle(&s, &[], None);
    assert_eq!(counters(&s, terror), 2, "once for three creatures");
}

/// The Red Terror's own combat damage counts, a white creature's doesn't.
#[test]
fn the_red_terror_counts_its_own_combat_damage() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[THE_RED_TERROR, SERRA_ANGEL, HILL_GIANT])
        .build();
    let terror = on(&s, P0, &THE_RED_TERROR);
    let team = [terror, on(&s, P0, &SERRA_ANGEL), on(&s, P0, &HILL_GIANT)];
    let s = attack(&s, P0, &team, P1);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P1).life, 20 - 4 - 4 - 3);
    assert_eq!(counters(&s, terror), 2);
}

/// Seeker of Slaanesh: each opponent attacks with at least one creature if
/// able, a summoning-sick or tapped one not being able; its controller needn't.
#[test]
fn seeker_of_slaanesh_makes_the_opponent_attack() {
    let theirs = |creatures: Scenario| {
        creatures
            .active_player(P1)
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[SEEKER_OF_SLAANESH])
            .build()
    };
    let s = theirs(Scenario::new().battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT]));
    let bears = on(&s, P1, &GRIZZLY_BEARS);
    assert!(try_declare_attack(&s, P1, &[], P0).is_err());
    assert!(try_declare_attack(&s, P1, &[bears], P0).is_ok());
    let mut s = theirs(
        Scenario::new()
            .battlefield(P1, &[GRIZZLY_BEARS])
            .battlefield_tapped(P1, &[HILL_GIANT]),
    );
    let bears = on(&s, P1, &GRIZZLY_BEARS);
    s.object_mut(bears).unwrap().summoning_sick = true;
    assert!(try_declare_attack(&s, P1, &[], P0).is_ok());
    let yours = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SEEKER_OF_SLAANESH])
        .build();
    assert!(try_declare_attack(&yours, P0, &[], P1).is_ok());
}

/// A {0} instant with these targets, for setting something up mid-game.
fn trick(name: &str, targets: Vec<TargetSpec>, effect: Effect) -> CardDefinition {
    CardDefinition::instant(OracleId::new(name), "Test Trick", "{0}").spell(targets, effect)
}

/// {0}: gain control of target permanent.
fn steal() -> CardDefinition {
    trick(
        "test-steal",
        vec![TargetSpec::permanent()],
        Effect::GainControl {
            what: Objects::Target(0),
            player: PlayerRef::Controller,
            until_end_of_turn: false,
        },
    )
}

/// Acolyte Hybrid: what was an artifact only by another effect was still an
/// artifact destroyed this way, and its controller, not its owner, draws.
#[test]
fn acolyte_hybrid_judges_the_artifact_as_it_was() {
    let everything_metal = CardDefinition::enchantment(OracleId::new("test-metal"), "Metal", "{2}")
        .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
            filter: ObjectFilter::creature(),
            changes: CharacteristicChanges {
                add_types: vec![CardType::Artifact],
                ..Default::default()
            },
        }));
    let s = Scenario::new()
        .battlefield(P0, &[ACOLYTE_HYBRID])
        .permanent(P0, everything_metal)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .card_in_hand(P0, steal())
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bears = on(&s, P1, &GRIZZLY_BEARS);
    let hybrid = on(&s, P0, &ACOLYTE_HYBRID);
    let run = |s: &GameState| {
        let s = attack(&to_declare_attackers(s), P0, &[hybrid], P1);
        let s = settle(&s, &[Target::Object(bears)], None);
        assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
        (s.player(P0).hand.len(), s.player(P1).hand.len())
    };
    assert_eq!(run(&s), (1, 1), "the unused trick, and the opponent's card");
    let s = play(
        &s,
        P0,
        &OracleId::new("test-steal"),
        vec![Target::Object(bears)],
    );
    assert_eq!(run(&s), (1, 0));
}

/// Aspiring Champion: with no creature card in the library, everything is
/// revealed and shuffled back.
#[test]
fn aspiring_champion_finds_no_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[ASPIRING_CHAMPION])
        .library(P0, &[MOUNTAIN, LIGHTNING_BOLT, MOUNTAIN])
        .build();
    let s = settle(
        &hit_unblocked(&s, on(&s, P0, &ASPIRING_CHAMPION)),
        &[],
        None,
    );
    assert!(s.find_in_graveyard(P0, &ASPIRING_CHAMPION).is_some());
    assert_eq!(s.player(P0).library.len(), 3);
    assert_eq!(s.player(P1).life, 17);
}

/// Aspiring Champion stolen before its ability resolves: you can't sacrifice
/// what you don't control (701.21a), so nothing is revealed.
#[test]
fn aspiring_champion_stolen_isnt_sacrificed() {
    let s = Scenario::new()
        .battlefield(P0, &[ASPIRING_CHAMPION])
        .card_in_hand(P1, steal())
        .library(P0, &[GRIZZLY_BEARS])
        .build();
    let champion = on(&s, P0, &ASPIRING_CHAMPION);
    let s = act(&hit_unblocked(&s, champion), GameAction::pass(P0));
    let s = play(
        &s,
        P1,
        &OracleId::new("test-steal"),
        vec![Target::Object(champion)],
    );
    let s = settle(&s, &[], None);
    assert_eq!(s.object(champion).unwrap().controller, P1);
    assert_eq!(s.player(P0).library.len(), 1);
}

/// Dark Apostle: "this turn" only.
#[test]
fn dark_apostle_ends_with_the_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[DARK_APOSTLE, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[LIGHTNING_BOLT])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let lands: Vec<ObjectId> = s
        .battlefield
        .iter()
        .copied()
        .filter(|id| s.characteristics(*id).unwrap().name == "Mountain")
        .collect();
    let apostle = on(&s, P0, &DARK_APOSTLE);
    let s = activate(&s, P0, apostle, 0, vec![], Payment::tap(&lands[..3])).unwrap();
    let s = resolve_top(&s);
    let bolt = |s: &GameState| {
        let t = vec![Target::Player(P1)];
        cast(s, P0, &LIGHTNING_BOLT, t, Payment::tap(&lands[3..]))
    };
    assert_eq!(bolt(&s).stack.len(), 2);
    let s = advance_until(&s, |s| s.turn.number == 2 && s.priority == Some(P0));
    assert_eq!(bolt(&s).stack.len(), 1);
}

/// Khârn the Betrayer (the ruling): a spell dealing damage to it twice hands
/// it over and back, each player having lost control of it once.
#[test]
fn kharn_the_betrayer_damaged_twice_by_one_spell() {
    let twice = trick(
        "test-twice",
        vec![TargetSpec::permanent()],
        Effect::seq(vec![Effect::damage(1, 0), Effect::damage(1, 0)]),
    );
    let s = Scenario::new()
        .battlefield(P0, &[KHARN_THE_BETRAYER])
        .card_in_hand(P0, twice)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let kharn = on(&s, P0, &KHARN_THE_BETRAYER);
    let s = play(
        &s,
        P0,
        &OracleId::new("test-twice"),
        vec![Target::Object(kharn)],
    );
    assert_eq!(s.object(kharn).unwrap().controller, P0);
    assert_eq!(s.stack.len(), 2);
    let s = settle(&s, &[], None);
    assert_eq!((s.player(P0).hand.len(), s.player(P1).hand.len()), (2, 2));
}

/// Khârn the Betrayer: damage that can't be prevented is dealt, and the rest
/// of the effect still happens (615.12): the opponent has it as it dies.
#[test]
fn kharn_the_betrayer_changes_sides_though_the_damage_is_dealt() {
    let s = Scenario::new()
        .battlefield(P0, &[KHARN_THE_BETRAYER, LEYLINE_OF_PUNISHMENT])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let kharn = on(&s, P0, &KHARN_THE_BETRAYER);
    let s = play(&s, P0, &LIGHTNING_BOLT, vec![Target::Object(kharn)]);
    let s = settle(&s, &[], None);
    assert!(s.find_in_graveyard(P0, &KHARN_THE_BETRAYER).is_some());
    assert_eq!((s.player(P0).hand.len(), s.player(P1).hand.len()), (2, 2));
}

/// Khârn the Betrayer blocks if able, too.
#[test]
fn kharn_the_betrayer_must_block() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SERRA_ANGEL, HILL_GIANT])
        .battlefield(P1, &[KHARN_THE_BETRAYER])
        .build();
    let kharn = on(&s, P1, &KHARN_THE_BETRAYER);
    let giant = on(&s, P0, &HILL_GIANT);
    let s = to_declare_blockers(&attack(&s, P0, &[giant], P1));
    assert!(try_declare_blocks(&s, P1, &[]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(kharn, giant)]).is_ok());
}

/// Keeper of Secrets: a spell cast from an opponent's hand wasn't cast from
/// yours.
#[test]
fn keeper_of_secrets_counts_a_spell_from_an_opponents_hand() {
    let s = Scenario::new()
        .battlefield(P0, &[KEEPER_OF_SECRETS])
        .hand(P0, &[MINDCLAW_SHAMAN])
        .hand(P1, &[MURDER])
        .battlefield(P1, &[GRIZZLY_BEARS]);
    let s = plenty(s, P0).build();
    let bears = on(&s, P1, &GRIZZLY_BEARS);
    let murder = s.find_in_hand(P1, &MURDER).unwrap();
    let s = play(&s, P0, &MINDCLAW_SHAMAN, vec![]);
    let s = settle(&s, &[Target::Player(P1)], None);
    let s = cast_from(&s, P0, murder, vec![Target::Object(bears)], free()).unwrap();
    let s = settle(&s, &[Target::Player(P1)], None);
    assert_eq!(s.player(P1).life, 17);
}

/// The Red Terror: a red creature you control that deals damage as it dies
/// is judged as it last was, whoever owns it.
#[test]
fn the_red_terror_counts_a_source_that_left() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_RED_TERROR])
        .battlefield(P1, &[KNIGHT_RAMPAGER])
        .card_in_hand(P0, steal())
        .hand(P0, &[MURDER])
        .mana(P0, ManaType::Black, 3)
        .build();
    let terror = on(&s, P0, &THE_RED_TERROR);
    let knight = vec![Target::Object(on(&s, P1, &KNIGHT_RAMPAGER))];
    let theirs = settle(&play(&s, P0, &MURDER, knight.clone()), &[], None);
    assert_eq!(theirs.player(P0).life, 16);
    assert_eq!(counters(&theirs, terror), 0);
    let s = play(&s, P0, &OracleId::new("test-steal"), knight.clone());
    let s = settle(&play(&s, P0, &MURDER, knight), &[], None);
    assert_eq!(s.player(P1).life, 16);
    assert_eq!(counters(&s, terror), 1);
}

/// The Red Terror: a trampler's damage to its blocker and to the player at
/// the same time is one counter.
#[test]
fn the_red_terror_counts_a_trampler_once() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[THE_RED_TERROR, SCREAMER_KILLER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let terror = on(&s, P0, &THE_RED_TERROR);
    let killer = on(&s, P0, &SCREAMER_KILLER);
    let bears = on(&s, P1, &GRIZZLY_BEARS);
    let s = to_declare_blockers(&attack(&s, P0, &[killer], P1));
    let s = try_declare_blocks(&s, P1, &[(bears, killer)]).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::AssignCombatDamage { .. }))
    });
    let part = |target, amount| DamageAssignment { target, amount };
    let assignment = vec![part(Target::Object(bears), 2), part(Target::Player(P1), 3)];
    let s = act(
        &s,
        GameAction::AssignCombatDamage {
            player: P0,
            assignment,
        },
    );
    let s = settle(&s, &[], None);
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(counters(&s, terror), 1);
}

/// Seeker of Slaanesh: attacking a planeswalker is attacking too.
#[test]
fn seeker_of_slaanesh_is_content_with_any_attack() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SEEKER_OF_SLAANESH])
        .permanent(P0, test_jace())
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let at_jace = GameAction::declare_attackers(
        P1,
        vec![AttackDeclaration {
            attacker: on(&s, P1, &GRIZZLY_BEARS),
            target: AttackTarget::Planeswalker(on(&s, P0, &test_jace().oracle_id.unwrap())),
        }],
    )
    .build();
    assert!(apply(&s, at_jace, &ApplyFlags::NONE).is_ok());
}

/// Noise Marine counts your earlier spells, resolved or not, and not the
/// opponent's.
#[test]
fn noise_marine_counts_only_your_spells() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT, NOISE_MARINE])
        .hand(P1, &[SHOCK])
        .library(P0, &[HILL_GIANT])
        .mana(P0, ManaType::Red, 6)
        .mana(P1, ManaType::Red, 1)
        .build();
    let s = play(&s, P0, &LIGHTNING_BOLT, vec![Target::Player(P1)]);
    let s = act(&s, GameAction::pass(P0));
    let s = play(&s, P1, &SHOCK, vec![Target::Player(P0)]);
    let s = cast(&s, P0, &NOISE_MARINE, vec![], Payment::from_pool());
    let s = settle(&s, &[Target::Player(P1)], None);
    assert_eq!(s.player(P1).life, 20 - 3 - 2);
}

/// Khârn: two sources at once, by one instruction; and one spell
/// dealing damage twice.
#[test]
fn kharn_the_betrayer_two_sources_at_once_or_one_twice() {
    let hit = |n: i32| Effect::damage(n, DamageTo::Target(0));
    let twice = CardDefinition::instant(OracleId::new("test-twice"), "Twice", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![hit(1), hit(1)]),
    );
    let band = CardDefinition::instant(OracleId::new("test-band"), "Band", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::DealDamage {
            from: Objects::Matching(ObjectFilter::creature().subtype("Bear")),
            to: DamageTo::Target(0),
            amount: Amount::Fixed(2),
        },
    );
    let s = Scenario::new()
        .unknown_library(P0, 12)
        .unknown_library(P1, 12)
        .battlefield(P0, &[KHARN_THE_BETRAYER, GRIZZLY_BEARS, GRIZZLY_BEARS])
        .card_in_hand(P0, twice)
        .card_in_hand(P0, band)
        .build();
    let kharn = bf(&s, P0, &KHARN_THE_BETRAYER);
    let go = |name: &str| {
        let card = s.find_in_hand_named(P0, name).unwrap();
        resolve_top(
            &cast_from(
                &s,
                P0,
                card,
                vec![Target::Object(kharn)],
                Payment::from_pool(),
            )
            .unwrap(),
        )
    };
    let s1 = go("Band");
    assert_eq!(s1.object(kharn).unwrap().controller, P1, "once");
    assert_eq!(s1.stack.len(), 1);
    assert_eq!(resolve_stack(&s1).player(P0).hand.len(), 3);
    let s2 = go("Twice");
    assert_eq!(s2.object(kharn).unwrap().controller, P0, "there and back");
    assert_eq!(s2.stack.len(), 2);
    let s2 = resolve_stack(&s2);
    assert_eq!((s2.player(P0).hand.len(), s2.player(P1).hand.len()), (3, 2));
}
