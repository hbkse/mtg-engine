//! Behaviour tests for the colorless Modern Horizons 3 Commander (M3C)
//! cards: each test casts, activates, triggers or attacks with the card and
//! checks the result against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn experience(s: &GameState, p: PlayerId) -> u32 {
    s.player(p)
        .counter(&CounterKind::Named("experience".into()))
}

/// The tokens with this name but for "Token" (rule 111.4).
fn tokens_named(s: &GameState, p: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents_controlled_by(p)
        .into_iter()
        .filter(|id| s.characteristics(*id).unwrap().name == format!("{name} Token"))
        .collect()
}

fn declaring_attackers(s: &GameState) -> bool {
    matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
}

fn kill(s: &GameState, what: ObjectId) -> GameState {
    resolve_stack(&cast(
        s,
        P0,
        &MURDER,
        vec![Target::Object(what)],
        Payment::from_pool(),
    ))
}

// ----- Azlask, the Swelling Scourge -----------------------------------------------

#[test]
fn azlask_counts_colorless_creatures_you_control_dying() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(
            P0,
            &[AZLASK_THE_SWELLING_SCOURGE, ORNITHOPTER, GRIZZLY_BEARS],
        )
        .battlefield(P1, &[ORNITHOPTER])
        .hand(P0, &[MURDER, MURDER, MURDER, MURDER])
        .build();
    let s = kill(&s, bf(&s, P0, &ORNITHOPTER));
    assert_eq!(experience(&s, P0), 1, "another colorless creature");
    let s = kill(&s, bf(&s, P0, &GRIZZLY_BEARS));
    assert_eq!(experience(&s, P0), 1, "a green creature");
    let s = kill(&s, bf(&s, P1, &ORNITHOPTER));
    assert_eq!(experience(&s, P0), 1, "the opponent's creature");
    let s = kill(&s, bf(&s, P0, &AZLASK_THE_SWELLING_SCOURGE));
    assert_eq!(experience(&s, P0), 2, "Azlask itself");
    assert_eq!(experience(&s, P1), 0);
}

#[test]
fn azlask_pumps_the_team_and_arms_scions_and_spawns() {
    let mut s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[AZLASK_THE_SWELLING_SCOURGE, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, FOREST])
        .permanent(
            P0,
            cards::tokens::made_in("m3c", &cards::token_ids::ELDRAZI_SCION),
        )
        .build();
    s.player_mut(P0)
        .set_counter(CounterKind::Named("experience".into()), 3);
    let scion = tokens_named(&s, P0, "Eldrazi Scion")[0];
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = use_ability(
        &s,
        P0,
        &AZLASK_THE_SWELLING_SCOURGE,
        "Creatures you control get",
        vec![],
    )
    .unwrap();
    let mut s = resolve_stack(&s);
    assert_eq!(pt(&s, scion), (4, 4));
    assert_eq!(pt(&s, bears), (5, 5));
    assert_eq!(pt(&s, bf(&s, P1, &HILL_GIANT)), (3, 3));
    assert!(s.has_keyword(scion, Keyword::Indestructible));
    assert!(!s.has_keyword(bears, Keyword::Indestructible));
    // X was determined once.
    s.player_mut(P0)
        .set_counter(CounterKind::Named("experience".into()), 9);
    assert_eq!(pt(&s, bears), (5, 5));
    // Annihilator 1: the defending player sacrifices a permanent of their choice.
    let s = advance_until(&s, declaring_attackers);
    let s = resolve_stack(&attack(&s, P0, &[scion, bears], P1));
    let forest = bf(&s, P1, &FOREST);
    let s = resolve_stack(&choose(&s, P1, vec![forest]));
    assert!(
        s.pending.is_none() && s.stack.is_empty(),
        "only one annihilates"
    );
    assert!(s.find_on_battlefield(P1, &FOREST).is_none());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
}

// ----- Conversion Apparatus -------------------------------------------------------

#[test]
fn conversion_apparatus_turns_energy_into_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[CONVERSION_APPARATUS])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let mut s =
        resolve_stack(&use_ability(&s, P0, &CONVERSION_APPARATUS, "You get", vec![]).unwrap());
    assert_eq!(s.player(P0).energy(), 3);
    let apparatus = bf(&s, P0, &CONVERSION_APPARATUS);
    s.object_mut(apparatus).unwrap().tapped = false;
    let mana = vec![ManaType::Blue, ManaType::Red, ManaType::Red];
    let combination = |mana: Vec<ManaType>| Payment {
        additional: vec![AdditionalCost::ManaCombination {
            source: apparatus,
            ability: 2,
            mana,
        }],
        ..Payment::from_pool()
    };
    let after = activate(&s, P0, apparatus, 2, vec![], combination(mana.clone())).unwrap();
    assert_eq!(after.player(P0).energy(), 0);
    assert_eq!(after.player(P0).mana_pool.get(ManaType::Blue), 1);
    assert_eq!(after.player(P0).mana_pool.get(ManaType::Red), 2);
    // Two energy can't pay for it.
    s.player_mut(P0).set_energy(2);
    assert!(activate(&s, P0, apparatus, 2, vec![], combination(mana)).is_err());
    // {T}: Add {C}.
    let c = activate(&s, P0, apparatus, 0, vec![], Payment::from_pool()).unwrap();
    assert_eq!(c.player(P0).mana_pool.get(ManaType::Colorless), 1);
}

// ----- Eldrazi Confluence ---------------------------------------------------------

fn confluence(s: &GameState, modes: Vec<usize>, targets: Vec<Target>) -> GameState {
    let card = s.find_in_hand(P0, &ELDRAZI_CONFLUENCE).unwrap();
    act(
        s,
        GameAction::cast(P0, card)
            .modes(modes)
            .targets(targets)
            .payment(Payment::from_pool())
            .build(),
    )
}

#[test]
fn eldrazi_confluence_does_each_mode() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[ELDRAZI_CONFLUENCE])
        .battlefield(P0, &[ORNITHOPTER])
        .battlefield(P1, &[SERRA_ANGEL, GRIZZLY_BEARS, FOREST])
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = resolve_stack(&confluence(
        &s,
        vec![0, 1, 2],
        vec![Target::Object(angel), Target::Object(bears)],
    ));
    assert_eq!(pt(&s, angel), (7, 1));
    let back = bf(&s, P1, &GRIZZLY_BEARS);
    assert_ne!(back, bears, "a new object (rule 400.7)");
    assert!(s.object(back).unwrap().tapped);
    let scion = tokens_named(&s, P0, "Eldrazi Scion")[0];
    assert_eq!(pt(&s, scion), (1, 1));
}

/// The same mode more than once, with the same target or different ones.
#[test]
fn eldrazi_confluence_repeats_modes() {
    let board = plenty(Scenario::new(), P0)
        .hand(P0, &[ELDRAZI_CONFLUENCE])
        .battlefield(P1, &[SERRA_ANGEL, FOREST])
        .build();
    let angel = Target::Object(bf(&board, P1, &SERRA_ANGEL));
    // 4/4 with +9/-9: it dies.
    let s = resolve_stack(&confluence(&board, vec![0, 0, 0], vec![angel; 3]));
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    let s = resolve_stack(&confluence(&board, vec![2, 2, 2], vec![]));
    assert_eq!(tokens_named(&s, P0, "Eldrazi Scion").len(), 3);
    // A land isn't a nonland permanent.
    let forest = Target::Object(bf(&board, P1, &FOREST));
    let card = board.find_in_hand(P0, &ELDRAZI_CONFLUENCE).unwrap();
    let action = GameAction::cast(P0, card)
        .modes(vec![1, 2, 2])
        .targets(vec![forest])
        .payment(Payment::from_pool())
        .build();
    assert!(apply(&board, action, &ApplyFlags::NONE).is_err());
}

// ----- Eldritch Immunity ----------------------------------------------------------

#[test]
fn eldritch_immunity_protects_one_or_overloaded_each() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[ELDRITCH_IMMUNITY, MURDER])
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P0, &HILL_GIANT);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let card = s.find_in_hand(P0, &ELDRITCH_IMMUNITY).unwrap();
    let c = s.characteristics(card).unwrap();
    assert!(c.has_type(CardType::Kindred) && c.has_subtype("Eldrazi"));
    let murder = |s: &GameState, id: ObjectId| {
        try_cast(
            s,
            P0,
            &MURDER,
            vec![Target::Object(id)],
            Payment::from_pool(),
        )
    };
    let theirs = vec![Target::Object(angel)];
    assert!(try_cast(&s, P0, &ELDRITCH_IMMUNITY, theirs, Payment::from_pool()).is_err());
    let one = play(&s, P0, &ELDRITCH_IMMUNITY, vec![Target::Object(bears)]);
    assert!(murder(&one, bears).is_err());
    assert!(murder(&one, giant).is_ok());
    for color in Color::ALL {
        let protected = ObjectFilter::creature().with_protection_from(color);
        assert!(one.objects_matching(&protected, P0, None).contains(&bears));
    }
    let overloaded = Payment {
        alternative: Some(AlternativeCost::Overload),
        ..Payment::from_pool()
    };
    let each = resolve_top(&cast(&s, P0, &ELDRITCH_IMMUNITY, vec![], overloaded));
    assert!(murder(&each, bears).is_err());
    assert!(murder(&each, giant).is_err());
    assert!(murder(&each, angel).is_ok());
}

// ----- Inversion Behemoth ---------------------------------------------------------

#[test]
fn inversion_behemoth_switches_any_number_of_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[INVERSION_BEHEMOTH, GRIZZLY_BEARS])
        .battlefield(P1, &[ORNITHOPTER, FOREST])
        .build();
    let behemoth = bf(&s, P0, &INVERSION_BEHEMOTH);
    let thopter = bf(&s, P1, &ORNITHOPTER);
    let s = advance_until(&s, |s| s.pending.is_some());
    assert_eq!(s.turn.step, Step::BeginningOfCombat);
    let targets = vec![Target::Object(behemoth), Target::Object(thopter)];
    let both = resolve_top(&choose_targets(&s, P0, targets));
    assert_eq!(pt(&both, behemoth), (9, 2));
    // The 0/2 is now a 2/0, and dies.
    assert!(both.find_on_battlefield(P1, &ORNITHOPTER).is_none());
    let none = resolve_stack(&choose_targets(&s, P0, vec![]));
    assert_eq!(pt(&none, behemoth), (2, 9));
}

// ----- Selective Obliteration -----------------------------------------------------

#[test]
fn selective_obliteration_keeps_each_players_own_color() {
    let board = Scenario::new()
        .hand(P0, &[SELECTIVE_OBLITERATION])
        .mana(P0, ManaType::Colorless, 5)
        .battlefield(P0, &[ORNITHOPTER, GRIZZLY_BEARS, HILL_GIANT, FOREST])
        .battlefield(P1, &[GRIZZLY_BEARS, SERRA_ANGEL, WATCHWOLF, ORNITHOPTER])
        .build();
    let s = resolve_top(&cast(
        &board,
        P0,
        &SELECTIVE_OBLITERATION,
        vec![],
        Payment::from_pool(),
    ));
    // The active player chooses first: green (WUBRG); then the opponent: white.
    let s = option(&s, P0, 4);
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some(), "not yet");
    let s = option(&s, P1, 0);
    let left = |p, card| s.find_on_battlefield(p, &card).is_some();
    assert!(left(P0, GRIZZLY_BEARS) && left(P0, ORNITHOPTER) && left(P0, FOREST));
    assert!(!left(P0, HILL_GIANT));
    assert!(left(P1, SERRA_ANGEL) && left(P1, ORNITHOPTER));
    assert!(!left(P1, GRIZZLY_BEARS), "only P0 chose green");
    assert!(!left(P1, WATCHWOLF), "green and white isn't only white");
    assert_eq!(s.exile.len(), 3);
}

// ----- Spawnbed Protector ---------------------------------------------------------

#[test]
fn spawnbed_protector_returns_an_eldrazi_and_makes_scions() {
    let s = Scenario::new()
        .step(Step::PostcombatMain)
        .battlefield(P0, &[SPAWNBED_PROTECTOR])
        .graveyard(P0, &[TWINS_OF_DISCORD, GRIZZLY_BEARS])
        .build();
    let s = advance_until(&s, |s| s.pending.is_some());
    assert_eq!(s.turn.step, Step::End);
    let twins = s.find_in_graveyard(P0, &TWINS_OF_DISCORD).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let not_eldrazi = GameAction::ChooseTargets {
        player: P0,
        targets: vec![Target::Object(bears)],
    };
    assert!(apply(&s, not_eldrazi, &ApplyFlags::NONE).is_err());
    let back = resolve_top(&choose_targets(&s, P0, vec![Target::Object(twins)]));
    assert!(back.find_in_hand(P0, &TWINS_OF_DISCORD).is_some());
    assert_eq!(tokens_named(&back, P0, "Eldrazi Scion").len(), 2);
    // With no target the Scions still come.
    let none = resolve_top(&choose_targets(&s, P0, vec![Target::Unchosen]));
    assert!(none.find_in_graveyard(P0, &TWINS_OF_DISCORD).is_some());
    assert_eq!(tokens_named(&none, P0, "Eldrazi Scion").len(), 2);
}

// ----- Stone Idol Generator -------------------------------------------------------

#[test]
fn stone_idol_generator_collects_energy_for_an_idol() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[STONE_IDOL_GENERATOR, GRIZZLY_BEARS, HILL_GIANT])
        .build();
    let attackers = [bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P0, &HILL_GIANT)];
    let s = resolve_stack(&attack(&s, P0, &attackers, P1));
    assert_eq!(s.player(P0).energy(), 2, "one for each attacker");
    let make = |s: &GameState| use_ability(s, P0, &STONE_IDOL_GENERATOR, "Create a 6/12", vec![]);
    let mut s = s;
    s.player_mut(P0).set_energy(6);
    assert!(make(&s).is_err(), "only as a sorcery");
    let mut s = advance_until(&s, |s| {
        s.turn.step == Step::PostcombatMain && s.priority == Some(P0)
    });
    let made = resolve_top(&make(&s).unwrap());
    assert_eq!(made.player(P0).energy(), 0);
    let idol = tokens_named(&made, P0, "Construct")[0];
    assert_eq!(pt(&made, idol), (6, 12));
    assert!(made.has_keyword(idol, Keyword::Trample));
    assert!(
        made.characteristics(idol)
            .unwrap()
            .has_type(CardType::Artifact)
    );
    s.player_mut(P0).set_energy(5);
    assert!(make(&s).is_err());
}

// ----- Twins of Discord -----------------------------------------------------------

#[test]
fn twins_of_discord_keeps_one_parity_from_blocking() {
    for (pick, blocks, held_back) in [
        (0usize, vec![GRIZZLY_BEARS, ORNITHOPTER], vec![GRAY_OGRE]),
        (1, vec![GRAY_OGRE], vec![GRIZZLY_BEARS, ORNITHOPTER]),
    ] {
        // Mana values 2, 0 and 3.
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[TWINS_OF_DISCORD])
            .battlefield(P1, &[GRIZZLY_BEARS, ORNITHOPTER, GRAY_OGRE])
            .build();
        let twins = bf(&s, P0, &TWINS_OF_DISCORD);
        let s = resolve_top(&attack(&s, P0, &[twins], P1));
        let s = option(&s, P0, pick);
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
        });
        let can = |card: &OracleId| {
            let blocker = bf(&s, P1, card);
            let declared = vec![BlockDeclaration {
                blocker,
                attacker: twins,
            }];
            let action = GameAction::declare_blockers(P1, declared).build();
            apply(&s, action, &ApplyFlags::NONE).is_ok()
        };
        assert!(blocks.iter().all(can), "pick {pick}");
        assert!(!held_back.iter().any(can), "pick {pick}");
    }
}

#[test]
fn twins_of_discord_gives_other_colorless_creatures_bloodthirst() {
    let counters = |s: &GameState, card: &OracleId| {
        s.object(bf(s, P0, card))
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne)
    };
    let own = CardDefinition::creature(
        OracleId::new("test-thirsty-thopter"),
        "Thirsty Thopter",
        "{0}",
        &["Thopter"],
        1,
        1,
    )
    .with_ability(Ability::bloodthirst(1));
    let own_id = own.oracle_id.clone().unwrap();
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[TWINS_OF_DISCORD])
        .hand(
            P0,
            &[LIGHTNING_BOLT, ORNITHOPTER, GRIZZLY_BEARS, TWINS_OF_DISCORD],
        )
        .card_in_hand(P0, own)
        .build();
    let dry = play(&s, P0, &ORNITHOPTER, vec![]);
    assert_eq!(counters(&dry, &ORNITHOPTER), 0, "no opponent dealt damage");
    let s = play(&s, P0, &LIGHTNING_BOLT, vec![Target::Player(P1)]);
    let s = play(&s, P0, &ORNITHOPTER, vec![]);
    assert_eq!(counters(&s, &ORNITHOPTER), 2);
    let s = play(&s, P0, &GRIZZLY_BEARS, vec![]);
    assert_eq!(counters(&s, &GRIZZLY_BEARS), 0, "green");
    // Instances are cumulative.
    let s = play(&s, P0, &own_id, vec![]);
    assert_eq!(counters(&s, &own_id), 3);
    // The second Twins is another colorless creature to the first; and the
    // first is unchanged.
    let first = bf(&s, P0, &TWINS_OF_DISCORD);
    let s = play(&s, P0, &TWINS_OF_DISCORD, vec![]);
    let second = s
        .permanents_controlled_by(P0)
        .into_iter()
        .find(|id| *id != first && s.characteristics(*id).unwrap().name == "Twins of Discord")
        .unwrap();
    assert_eq!(pt(&s, first), (8, 6));
    assert_eq!(pt(&s, second), (10, 8));
}

// ----- Ulamog's Dreadsire ---------------------------------------------------------

#[test]
fn ulamogs_dreadsire_makes_ten_tens() {
    let s = Scenario::new()
        .battlefield(P0, &[ULAMOGS_DREADSIRE])
        .build();
    let s =
        resolve_top(&use_ability(&s, P0, &ULAMOGS_DREADSIRE, "Create a 10/10", vec![]).unwrap());
    let token = tokens_named(&s, P0, "Eldrazi")[0];
    assert_eq!(pt(&s, token), (10, 10));
    assert!(s.characteristics(token).unwrap().colors.is_empty());
    assert!(s.has_keyword(bf(&s, P0, &ULAMOGS_DREADSIRE), Keyword::Vigilance));
}

#[test]
fn ulamogs_dreadsire_ward_wants_a_permanent_with_a_mana_value() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P1, &[ULAMOGS_DREADSIRE])
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT, ORNITHOPTER, FOREST])
        .hand(P0, &[MURDER])
        .build();
    let dreadsire = bf(&s, P1, &ULAMOGS_DREADSIRE);
    let target = vec![Target::Object(dreadsire)];
    let s = resolve_top(&cast(&s, P0, &MURDER, target, Payment::from_pool()));
    // The Ornithopter and the Forest have mana value 0.
    for card in [ORNITHOPTER, FOREST] {
        let objects = vec![bf(&s, P0, &card)];
        let action = GameAction::ChooseObjects {
            player: P0,
            objects,
        };
        assert!(apply(&s, action, &ApplyFlags::NONE).is_err());
    }
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let paid = resolve_stack(&choose(&s, P0, vec![bears]));
    assert!(paid.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(paid.find_on_battlefield(P1, &ULAMOGS_DREADSIRE).is_none());
    let declined = resolve_stack(&choose(&s, P0, vec![]));
    assert!(
        declined
            .find_on_battlefield(P1, &ULAMOGS_DREADSIRE)
            .is_some()
    );
}

/// Rule 611.2c: "creatures with mana value of that quality can't block" is a
/// rule about creatures, so it covers one that arrives after the choice.
#[test]
fn twins_of_discord_covers_a_creature_that_arrives_later() {
    for (pick, can_block) in [(0usize, true), (1, false)] {
        let s = plenty(Scenario::new(), P1)
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[TWINS_OF_DISCORD])
            .hand(P1, &[AMBUSH_VIPER])
            .build();
        let twins = bf(&s, P0, &TWINS_OF_DISCORD);
        let s = option(&resolve_top(&attack(&s, P0, &[twins], P1)), P0, pick);
        let s = act(&s, GameAction::pass(P0));
        let s = play(&s, P1, &AMBUSH_VIPER, vec![]);
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
                || s.turn.step == Step::PostcombatMain
        });
        let declared = vec![BlockDeclaration {
            blocker: bf(&s, P1, &AMBUSH_VIPER),
            attacker: twins,
        }];
        let block = GameAction::declare_blockers(P1, declared).build();
        let blocked = apply(&s, block, &ApplyFlags::NONE).is_ok();
        assert_eq!(blocked, can_block, "pick {pick}");
    }
}
