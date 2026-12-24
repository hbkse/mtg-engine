//! Commander 2017 (C17) multicolour cards. No card is a commander here, so
//! eminence is tested with the card put in the command zone by the scenario.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::turn::Step;

use mtg_engine::*;

fn tokens(s: &GameState, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.card.is_token && o.card.name.starts_with(name))
        .map(|o| o.id)
        .collect()
}

fn hand_card(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_in_hand(p, card).unwrap()
}

/// Answers the attack trigger's targets if they're asked for, then resolves
/// the stack until a decision or nothing is left.
fn to_beginning_of_combat(s: &GameState) -> GameState {
    advance_until(s, |s| {
        s.pending.is_some()
            || (s.turn.step == Step::BeginningOfCombat && !s.stack.is_empty())
            || s.turn.step == Step::DeclareAttackers
    })
}

// ----- Arahbo, Roar of the World -----------------------------------------

/// Eminence from the command zone and from the battlefield; "another target
/// Cat you control"; the bonus ends with the turn.
#[test]
fn arahbo_eminence_from_either_zone() {
    for on_battlefield in [false, true] {
        let sc = Scenario::new().battlefield(P0, &[SAVANNAH_LIONS, GRIZZLY_BEARS]);
        let sc = if on_battlefield {
            sc.battlefield(P0, &[ARAHBO_ROAR_OF_THE_WORLD])
        } else {
            sc.command_zone(P0, &[ARAHBO_ROAR_OF_THE_WORLD])
        };
        let s = to_beginning_of_combat(&sc.build());
        let lions = bf(&s, P0, &SAVANNAH_LIONS);
        let s = if s.pending.is_some() {
            let bears = bf(&s, P0, &GRIZZLY_BEARS);
            let refused = GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(bears)],
            };
            assert!(apply(&s, refused, &ApplyFlags::NONE).is_err());
            choose_targets(&s, P0, vec![Target::Object(lions)])
        } else {
            s
        };
        assert_eq!(s.stack.len(), 1);
        let s = resolve_top(&s);
        assert_eq!(pt(&s, lions), (5, 4));
    }
}

/// No eminence on the opponent's turn, for the opponent, or from a
/// graveyard.
#[test]
fn arahbo_eminence_is_yours_on_your_turn() {
    for sc in [
        Scenario::new().graveyard(P0, &[ARAHBO_ROAR_OF_THE_WORLD]),
        Scenario::new().command_zone(P1, &[ARAHBO_ROAR_OF_THE_WORLD]),
    ] {
        let s = sc
            .battlefield(P0, &[SAVANNAH_LIONS])
            .battlefield(P1, &[SAVANNAH_LIONS])
            .build();
        let s = to_beginning_of_combat(&s);
        assert!(s.stack.is_empty());
    }
}

/// Another Cat attacking: {1}{G}{W} for trample and +X/+X; Arahbo itself
/// attacking doesn't trigger it, and it may be declined.
#[test]
fn arahbo_doubles_an_attacking_cat() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ARAHBO_ROAR_OF_THE_WORLD, SAVANNAH_LIONS])
        .battlefield(P0, &[FOREST, PLAINS, MOUNTAIN])
        .build();
    let (arahbo, lions) = (
        bf(&s, P0, &ARAHBO_ROAR_OF_THE_WORLD),
        bf(&s, P0, &SAVANNAH_LIONS),
    );
    let lands: Vec<ObjectId> = [FOREST, PLAINS, MOUNTAIN]
        .iter()
        .map(|l| bf(&s, P0, l))
        .collect();
    let s = attack(&s, P0, &[arahbo, lions], P1);
    assert_eq!(s.stack.len(), 1);
    let asked = resolve_top(&s);
    let paid = pay(&asked, P0, Some(Payment::tap(&lands)));
    assert_eq!(pt(&paid, lions), (4, 3));
    assert!(paid.has_keyword(lions, Keyword::Trample));
    let declined = pay(&asked, P0, None);
    assert_eq!(pt(&declined, lions), (2, 1));
    assert!(!declined.has_keyword(lions, Keyword::Trample));
}

// ----- Edgar Markov --------------------------------------------------------

/// Casting another Vampire spell makes a Vampire from either zone; Edgar
/// himself and other spells don't.
#[test]
fn edgar_markov_eminence() {
    let s = pool_for(Scenario::new(), P0, "{3}{B}{B}{1}{G}")
        .command_zone(P0, &[EDGAR_MARKOV])
        .hand(P0, &[SENGIR_VAMPIRE, GRIZZLY_BEARS])
        .build();
    let s = cast(&s, P0, &SENGIR_VAMPIRE, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    let made = tokens(&s, "Vampire");
    assert_eq!(made.len(), 1);
    assert_eq!(pt(&s, made[0]), (1, 1));
    let s = pool_for(Scenario::new(), P0, "{1}{G}").add_to(&resolve_top(&s));
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1);

    let s = pool_for(Scenario::new(), P0, "{3}{R}{W}{B}")
        .hand(P0, &[EDGAR_MARKOV])
        .build();
    let s = cast(&s, P0, &EDGAR_MARKOV, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1, "itself, on the stack");
    let s = pool_for(Scenario::new(), P0, "{3}{B}{B}")
        .hand(P0, &[SENGIR_VAMPIRE])
        .add_to(&resolve_top(&s));
    let s = cast(&s, P0, &SENGIR_VAMPIRE, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 2, "from the battlefield");
}

/// Edgar gone from the battlefield before eminence resolves: nothing.
#[test]
fn edgar_markov_eminence_checks_again_as_it_resolves() {
    let s = pool_for(Scenario::new(), P0, "{3}{B}{B}{W}")
        .battlefield(P0, &[EDGAR_MARKOV])
        .hand(P0, &[SENGIR_VAMPIRE, SWORDS_TO_PLOWSHARES])
        .build();
    let s = cast(&s, P0, &SENGIR_VAMPIRE, vec![], Payment::from_pool());
    let edgar = bf(&s, P0, &EDGAR_MARKOV);
    let s = Scenario::new().mana(P0, ManaType::White, 1).add_to(&s);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SWORDS_TO_PLOWSHARES,
        vec![Target::Object(edgar)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(tokens(&s, "Vampire").is_empty());
}

/// "Whenever Edgar attacks": a counter on each Vampire you control.
#[test]
fn edgar_markov_attacks() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[EDGAR_MARKOV, SENGIR_VAMPIRE, GRIZZLY_BEARS])
        .battlefield(P1, &[SENGIR_VAMPIRE])
        .build();
    let edgar = bf(&s, P0, &EDGAR_MARKOV);
    let s = resolve_top(&attack(&s, P0, &[edgar], P1));
    assert_eq!(pt(&s, edgar), (5, 5));
    assert_eq!(pt(&s, bf(&s, P0, &SENGIR_VAMPIRE)), (5, 5));
    assert_eq!(pt(&s, bf(&s, P0, &GRIZZLY_BEARS)), (2, 2));
    assert_eq!(pt(&s, bf(&s, P1, &SENGIR_VAMPIRE)), (4, 4));
}

// ----- Fractured Identity --------------------------------------------------

/// Each player other than the exiled permanent's controller gets the copy,
/// whoever cast it; counters aren't copied.
#[test]
fn fractured_identity() {
    for controller in [P0, P1] {
        let s = pool_for(Scenario::new(), P0, "{3}{W}{U}")
            .hand(P0, &[FRACTURED_IDENTITY])
            .battlefield(controller, &[SERRA_ANGEL, FOREST])
            .counters(controller, &SERRA_ANGEL, CounterKind::PlusOnePlusOne, 2)
            .build();
        let angel = bf(&s, controller, &SERRA_ANGEL);
        let forest = bf(&s, controller, &FOREST);
        let id = hand_card(&s, P0, &FRACTURED_IDENTITY);
        let at = |t| cast_from(&s, P0, id, vec![Target::Object(t)], Payment::from_pool());
        assert!(at(forest).is_err(), "nonland");
        let s = resolve_top(&at(angel).unwrap());
        assert!(s.object(angel).is_none());
        let made = tokens(&s, "Serra Angel");
        assert_eq!(made.len(), 1);
        assert_ne!(s.object(made[0]).unwrap().controller, controller);
        assert_eq!(pt(&s, made[0]), (4, 4));
    }
}

/// An exiled token is copied as it was.
#[test]
fn fractured_identity_on_a_token() {
    let s = pool_for(Scenario::new(), P0, "{3}{W}{U}{3}{W}{U}")
        .hand(P0, &[FRACTURED_IDENTITY, FRACTURED_IDENTITY])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let first = cast(
        &s,
        P0,
        &FRACTURED_IDENTITY,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    );
    let s = resolve_top(&first);
    let token = tokens(&s, "Serra Angel")[0];
    let s = Scenario::new()
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 4)
        .add_to(&s);
    let s = resolve_top(&cast(
        &s,
        P0,
        &FRACTURED_IDENTITY,
        vec![Target::Object(token)],
        Payment::from_pool(),
    ));
    let made = tokens(&s, "Serra Angel");
    assert_eq!(made.len(), 1);
    assert_eq!(s.object(made[0]).unwrap().controller, P1);
}

// ----- Inalla, Archmage Ritualist -------------------------------------------

/// Eminence: a nontoken Wizard entering, {1}: a hasty copy, exiled at the
/// next end step. The token entering doesn't trigger it again.
#[test]
fn inalla_copies_a_wizard_from_the_command_zone() {
    let s = pool_for(Scenario::new(), P0, "{2}{U}")
        .command_zone(P0, &[INALLA_ARCHMAGE_RITUALIST])
        .battlefield(P0, &[ISLAND])
        .hand(P0, &[PRODIGAL_SORCERER])
        .build();
    let island = bf(&s, P0, &ISLAND);
    let s = resolve_top(&cast(
        &s,
        P0,
        &PRODIGAL_SORCERER,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 1);
    let asked = resolve_top(&s);
    let declined = pay(&asked, P0, None);
    assert!(tokens(&declined, "Prodigal Sorcerer").is_empty());
    let s = pay(&asked, P0, Some(Payment::tap(&[island])));
    let made = tokens(&s, "Prodigal Sorcerer");
    assert_eq!(made.len(), 1);
    assert!(s.has_keyword(made[0], Keyword::Haste));
    assert!(s.stack.is_empty(), "a token doesn't trigger it");
    let s = through_end_step(&s);
    assert!(tokens(&s, "Prodigal Sorcerer").is_empty());
    assert!(s.find_on_battlefield(P0, &PRODIGAL_SORCERER).is_some());
}

/// The Wizard gone before the ability resolves is still copied, as it last
/// existed.
#[test]
fn inalla_copies_a_wizard_that_left() {
    let s = pool_for(Scenario::new(), P0, "{2}{U}{R}{1}")
        .battlefield(P0, &[INALLA_ARCHMAGE_RITUALIST])
        .hand(P0, &[PRODIGAL_SORCERER, LIGHTNING_BOLT])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PRODIGAL_SORCERER,
        vec![],
        Payment::from_pool(),
    ));
    let tim = bf(&s, P0, &PRODIGAL_SORCERER);
    let s = Scenario::new().mana(P0, ManaType::Red, 2).add_to(&s);
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(tim)],
        Payment::from_pool(),
    ));
    let s = pay(&resolve_top(&s), P0, Some(Payment::from_pool()));
    assert_eq!(tokens(&s, "Prodigal Sorcerer").len(), 1);
}

/// Tapping five untapped Wizards, summoning sick ones and Inalla included;
/// not from the command zone.
#[test]
fn inalla_taps_five_wizards() {
    let sc = |wizards: usize| Scenario::new().battlefield(P0, &vec![PRODIGAL_SORCERER; wizards]);
    let s = sc(4).battlefield(P0, &[INALLA_ARCHMAGE_RITUALIST]).build();
    let inalla = bf(&s, P0, &INALLA_ARCHMAGE_RITUALIST);
    let index = ability_index(&s, inalla, "Tap five");
    let all = s.battlefield.clone();
    assert!(
        activate(
            &s,
            P0,
            inalla,
            index,
            vec![Target::Player(P1)],
            tapping(&all[..4])
        )
        .is_err()
    );
    let s = activate(
        &s,
        P0,
        inalla,
        index,
        vec![Target::Player(P1)],
        tapping(&all),
    )
    .unwrap();
    assert_eq!(resolve_top(&s).player(P1).life, 13);

    let s = sc(5).command_zone(P0, &[INALLA_ARCHMAGE_RITUALIST]).build();
    let all = s.battlefield.clone();
    let inalla = s.command[0];
    assert!(
        activate(
            &s,
            P0,
            inalla,
            index,
            vec![Target::Player(P1)],
            tapping(&all)
        )
        .is_err()
    );
}

// ----- Kess, Dissident Mage ---------------------------------------------------

/// Once during each of your turns, an instant or sorcery from your
/// graveyard, paying its cost, then exiled.
#[test]
fn kess_casts_one_spell_from_the_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[KESS_DISSIDENT_MAGE])
        .mana(P0, ManaType::Red, 4)
        .graveyard(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT, GRIZZLY_BEARS])
        .build();
    let bolts: Vec<ObjectId> = s.player(P0).graveyard.clone();
    let bolt = |s: &GameState, i: usize| {
        cast_from(
            s,
            P0,
            bolts[i],
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
    };
    assert!(
        cast_from(&s, P0, bolts[2], vec![], Payment::from_pool()).is_err(),
        "a creature card"
    );
    let s = resolve_top(&bolt(&s, 0).unwrap());
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(s.exile.len(), 1);
    assert_eq!(s.player(P0).mana_pool.units.len(), 3);
    assert!(bolt(&s, 1).is_err(), "once each turn");
}

/// Not during another player's turn.
#[test]
fn kess_only_works_during_your_turn() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[KESS_DISSIDENT_MAGE])
        .mana(P0, ManaType::Red, 1)
        .graveyard(P0, &[LIGHTNING_BOLT])
        .build();
    let s = act(&s, GameAction::pass(P1));
    let bolt = s.player(P0).graveyard[0];
    assert!(cast_from(&s, P0, bolt, vec![Target::Player(P1)], Payment::from_pool()).is_err());
}

// ----- Licia, Sanguine Tribune ----------------------------------------------

/// {1} less for each 1 life gained this turn, whatever was lost since, and
/// never below {R}{W}{B}.
#[test]
fn licia_costs_less_for_life_gained() {
    for (gained, cost) in [
        (0, "{5}{R}{W}{B}"),
        (3, "{2}{R}{W}{B}"),
        (5, "{R}{W}{B}"),
        (9, "{R}{W}{B}"),
    ] {
        let gain = CardDefinition::sorcery(OracleId::new("test-gain"), "Gain", "{0}").spell(
            vec![],
            Effect::seq(vec![
                Effect::gain_life(gained),
                Effect::LoseLife {
                    player: PlayerRef::Controller,
                    amount: Amount::Fixed(10),
                },
            ]),
        );
        let s = pool_for(Scenario::new(), P0, cost)
            .hand(P0, &[LICIA_SANGUINE_TRIBUNE])
            .card_in_hand(P0, gain)
            .build();
        let s = resolve_top(&cast(
            &s,
            P0,
            &OracleId::new("test-gain"),
            vec![],
            Payment::default(),
        ));
        let paid = try_cast(
            &s,
            P0,
            &LICIA_SANGUINE_TRIBUNE,
            vec![],
            Payment::from_pool(),
        )
        .unwrap();
        assert!(paid.player(P0).mana_pool.units.is_empty());
        let mut short = s.clone();
        short.players[0].mana_pool.units.pop();
        assert!(
            try_cast(
                &short,
                P0,
                &LICIA_SANGUINE_TRIBUNE,
                vec![],
                Payment::from_pool()
            )
            .is_err()
        );
    }
}

/// Pay 5 life: three counters; only during your turn, only once each turn.
#[test]
fn licia_pays_life_for_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[LICIA_SANGUINE_TRIBUNE])
        .build();
    let licia = bf(&s, P0, &LICIA_SANGUINE_TRIBUNE);
    let index = ability_index(&s, licia, "Pay 5 life");
    let s = activate(&s, P0, licia, index, vec![], Payment::default()).unwrap();
    assert!(activate(&s, P0, licia, index, vec![], Payment::default()).is_err());
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 15);
    assert_eq!(pt(&s, licia), (7, 7));
    assert!(activate(&s, P0, licia, index, vec![], Payment::default()).is_err());

    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[LICIA_SANGUINE_TRIBUNE])
        .build();
    let s = act(&s, GameAction::pass(P1));
    let licia = bf(&s, P0, &LICIA_SANGUINE_TRIBUNE);
    assert!(activate(&s, P0, licia, index, vec![], Payment::default()).is_err());
}

// ----- Mairsil, the Pretender -------------------------------------------------

fn cage() -> CounterKind {
    CounterKind::Named("cage".into())
}

/// The enters trigger exiles an artifact or creature card from the hand or
/// the graveyard with a cage counter, or nothing; Mairsil then has its
/// activated abilities, naming Mairsil.
#[test]
fn mairsil_cages_a_card_and_has_its_abilities() {
    let s = pool_for(Scenario::new(), P0, "{1}{U}{B}{R}")
        .hand(P0, &[MAIRSIL_THE_PRETENDER, SOL_RING, LIGHTNING_BOLT])
        .graveyard(P0, &[PRODIGAL_SORCERER])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MAIRSIL_THE_PRETENDER,
        vec![],
        Payment::from_pool(),
    ));
    let asked = resolve_top(&s);
    let bolt = hand_card(&asked, P0, &LIGHTNING_BOLT);
    let refused = GameAction::ChooseObjects {
        player: P0,
        objects: vec![bolt],
    };
    assert!(apply(&asked, refused, &ApplyFlags::NONE).is_err());
    let none = choose(&asked, P0, vec![]);
    assert!(none.exile.is_empty());
    for card in [
        asked.find_in_graveyard(P0, &PRODIGAL_SORCERER).unwrap(),
        hand_card(&asked, P0, &SOL_RING),
    ] {
        let s = choose(&asked, P0, vec![card]);
        assert_eq!(s.exile.len(), 1);
        assert_eq!(s.object(s.exile[0]).unwrap().counter(&cage()), 1);
        let mairsil = bf(&s, P0, &MAIRSIL_THE_PRETENDER);
        assert!(
            s.abilities_of(mairsil)
                .iter()
                .any(|a| matches!(a, Ability::Activated(_)))
        );
    }
}

/// Each of those abilities only once each turn, each instance on its own;
/// cards an opponent owns or without a cage counter give none.
#[test]
fn mairsil_activates_each_ability_once_each_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[MAIRSIL_THE_PRETENDER])
        .exile(P0, &[ROD_OF_RUIN, FROZEN_SHADE, DRAGON_WHELP])
        .exile(P1, &[PRODIGAL_SORCERER])
        .counters(P0, &ROD_OF_RUIN, cage(), 1)
        .counters(P0, &FROZEN_SHADE, cage(), 1)
        .counters(P1, &PRODIGAL_SORCERER, cage(), 1)
        .mana(P0, ManaType::Black, 5)
        .build();
    let mairsil = bf(&s, P0, &MAIRSIL_THE_PRETENDER);
    let activated: Vec<usize> = s
        .abilities_of(mairsil)
        .iter()
        .enumerate()
        .filter(|(_, a)| matches!(a, Ability::Activated(_)))
        .map(|(i, _)| i)
        .collect();
    assert_eq!(activated.len(), 2, "Rod of Ruin's and Frozen Shade's");
    let pump = ability_index(&s, mairsil, "+1/+1");
    let shade = |s: &GameState| activate(s, P0, mairsil, pump, vec![], Payment::from_pool());
    let s = resolve_top(&shade(&s).unwrap());
    assert_eq!(pt(&s, mairsil), (5, 5), "Mairsil, not the Shade");
    assert!(shade(&s).is_err(), "once each turn");
    let rod = ability_index(&s, mairsil, "1 damage");
    let s = activate(
        &s,
        P0,
        mairsil,
        rod,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 19);
}

/// Two caged cards with the same ability: two instances, each once.
#[test]
fn mairsil_has_each_instance_of_an_ability() {
    let s = Scenario::new()
        .battlefield(P0, &[MAIRSIL_THE_PRETENDER])
        .card_in_exile(P0, {
            let mut shade = mtg_engine::registry::card(&FROZEN_SHADE).unwrap();
            shade.oracle_id = Some(OracleId::new("test-second-shade"));
            shade
        })
        .exile(P0, &[FROZEN_SHADE])
        .counters(P0, &FROZEN_SHADE, cage(), 1)
        .counters(P0, &OracleId::new("test-second-shade"), cage(), 1)
        .mana(P0, ManaType::Black, 5)
        .build();
    let mairsil = bf(&s, P0, &MAIRSIL_THE_PRETENDER);
    let pumps: Vec<usize> = s
        .abilities_of(mairsil)
        .iter()
        .enumerate()
        .filter(|(_, a)| matches!(a, Ability::Activated(_)))
        .map(|(i, _)| i)
        .collect();
    assert_eq!(pumps.len(), 2);
    let mut s = s;
    for pump in &pumps {
        s = resolve_top(&activate(&s, P0, mairsil, *pump, vec![], Payment::from_pool()).unwrap());
    }
    assert_eq!(pt(&s, mairsil), (6, 6));
    for pump in pumps {
        assert!(activate(&s, P0, mairsil, pump, vec![], Payment::from_pool()).is_err());
    }
}

// ----- Mathas, Fiend Seeker ---------------------------------------------------

/// A bounty counter on an opponent's creature; when it dies, its
/// controller's opponents draw a card and gain 2 life, Mathas there or not.
#[test]
fn mathas_puts_a_bounty() {
    let s = Scenario::new()
        .step(Step::PostcombatMain)
        .battlefield(P0, &[MATHAS_FIEND_SEEKER, MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .library(P0, &[FOREST, FOREST])
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let mathas = bf(&s, P0, &MATHAS_FIEND_SEEKER);
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let s = advance_until(&s, |s| s.pending.is_some());
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    let bolt = |s: &GameState, at: ObjectId, land: usize| {
        cast(
            s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Object(at)],
            Payment::tap(&mountains[land..=land]),
        )
    };
    let s = resolve_top(&bolt(&s, mathas, 0));
    let s = resolve_stack(&bolt(&s, bears, 1));
    assert_eq!(s.player(P0).life, 22);
    assert_eq!(s.player(P0).hand.len(), 1, "drew a card");
    assert_eq!(s.player(P1).life, 20);
}

/// Without its bounty counter it no longer has the ability; a creature
/// with a bounty counter from elsewhere never had it.
#[test]
fn mathas_ability_lasts_as_long_as_the_counter() {
    let s = Scenario::new()
        .step(Step::PostcombatMain)
        .battlefield(P0, &[MATHAS_FIEND_SEEKER])
        .battlefield(P1, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
        .counters(P1, &SAVANNAH_LIONS, CounterKind::Named("bounty".into()), 1)
        .build();
    let (bears, lions) = (bf(&s, P1, &GRIZZLY_BEARS), bf(&s, P1, &SAVANNAH_LIONS));
    let s = advance_until(&s, |s| s.pending.is_some());
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    let has = |s: &GameState, id| {
        s.abilities_of(id)
            .iter()
            .any(|a| matches!(a, Ability::Triggered(_)))
    };
    assert!(has(&s, bears));
    assert!(!has(&s, lions));
    let remove = CardDefinition::instant(OracleId::new("test-remove"), "Remove", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::RemoveCounters {
            from: Objects::Target(0),
            counter: CounterKind::Named("bounty".into()),
            count: Amount::Fixed(1),
        },
    );
    let s = Scenario::new().card_in_hand(P0, remove).add_to(&s);
    let s = resolve_top(&cast(
        &s,
        P0,
        &OracleId::new("test-remove"),
        vec![Target::Object(bears)],
        Payment::default(),
    ));
    assert!(!has(&s, bears));
}

// ----- Mirri, Weatherlight Duelist --------------------------------------------

/// Mirri attacking: the opponent blocks with one creature at most this
/// combat, whichever attacker it blocks; without her attack, no limit.
#[test]
fn mirri_limits_blockers_as_she_attacks() {
    for mirri_attacks in [true, false] {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[MIRRI_WEATHERLIGHT_DUELIST, SAVANNAH_LIONS])
            .battlefield(P1, &[GRIZZLY_BEARS, SERRA_ANGEL])
            .build();
        let mirri = bf(&s, P0, &MIRRI_WEATHERLIGHT_DUELIST);
        let lions = bf(&s, P0, &SAVANNAH_LIONS);
        let attackers = if mirri_attacks {
            vec![mirri, lions]
        } else {
            vec![lions]
        };
        let s = to_declare_blockers(&resolve_stack(&attack(&s, P0, &attackers, P1)));
        let (bears, angel) = (bf(&s, P1, &GRIZZLY_BEARS), bf(&s, P1, &SERRA_ANGEL));
        let both = try_declare_blocks(&s, P1, &[(bears, lions), (angel, lions)]);
        assert_eq!(both.is_err(), mirri_attacks);
        assert!(try_declare_blocks(&s, P1, &[(bears, lions)]).is_ok());
    }
}

/// While Mirri is tapped, one creature at most attacks you.
#[test]
fn mirri_tapped_limits_attackers() {
    for tapped in [true, false] {
        let sc = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[GRIZZLY_BEARS, SAVANNAH_LIONS]);
        let s = if tapped {
            sc.battlefield_tapped(P1, &[MIRRI_WEATHERLIGHT_DUELIST])
        } else {
            sc.battlefield(P1, &[MIRRI_WEATHERLIGHT_DUELIST])
        }
        .build();
        let (bears, lions) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P0, &SAVANNAH_LIONS));
        assert_eq!(
            try_declare_attack(&s, P0, &[bears, lions], P1).is_err(),
            tapped
        );
        assert!(try_declare_attack(&s, P0, &[bears], P1).is_ok());
    }
}

// ----- Nazahn, Revered Bladesmith ---------------------------------------------

/// Hammer of Nazahn goes onto the battlefield, another Equipment into the
/// hand.
#[test]
fn nazahn_searches_for_an_equipment() {
    let s = pool_for(Scenario::new(), P0, "{4}{G}{W}")
        .hand(P0, &[NAZAHN_REVERED_BLADESMITH])
        .library(
            P0,
            &[FOREST, HAMMER_OF_NAZAHN, BLOODFORGED_BATTLE_AXE, SOL_RING],
        )
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &NAZAHN_REVERED_BLADESMITH,
        vec![],
        Payment::from_pool(),
    ));
    let asked = resolve_top(&s);
    let find = |card: &OracleId| find_in_library(&asked, P0, card).unwrap();
    let axe = choose(&asked, P0, vec![find(&BLOODFORGED_BATTLE_AXE)]);
    assert!(axe.find_in_hand(P0, &BLOODFORGED_BATTLE_AXE).is_some());
    assert_eq!(axe.player(P0).library.len(), 3);
    let hammer = choose(&asked, P0, vec![find(&HAMMER_OF_NAZAHN)]);
    assert!(hammer.find_on_battlefield(P0, &HAMMER_OF_NAZAHN).is_some());
    assert!(hammer.player(P0).hand.is_empty());
    let none = choose(&asked, P0, vec![]);
    assert_eq!(none.player(P0).library.len(), 4);
}

/// An equipped creature attacking may tap a creature of the opponent's; an
/// unequipped one doesn't trigger it, two Equipment trigger it once.
#[test]
fn nazahn_taps_as_equipped_creatures_attack() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[NAZAHN_REVERED_BLADESMITH, GRIZZLY_BEARS])
        .attached(P0, &BLOODFORGED_BATTLE_AXE, P0, &GRIZZLY_BEARS)
        .attached(P0, &HEIRLOOM_BLADE, P0, &GRIZZLY_BEARS)
        .battlefield(P1, &[SERRA_ANGEL, SAVANNAH_LIONS])
        .build();
    let (nazahn, bears) = (
        bf(&s, P0, &NAZAHN_REVERED_BLADESMITH),
        bf(&s, P0, &GRIZZLY_BEARS),
    );
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let alone = attack(&s, P0, &[nazahn], P1);
    assert!(
        alone.stack.is_empty() && !matches!(alone.pending, Some(Decision::TriggerTargets { .. }))
    );
    let s = attack(&s, P0, &[nazahn, bears], P1);
    let s = choose_targets(&s, P0, vec![Target::Object(angel)]);
    assert_eq!(s.stack.len(), 1);
    let asked = resolve_top(&s);
    assert!(option(&asked, P0, 1).object(angel).unwrap().tapped);
    assert!(!option(&asked, P0, 0).object(angel).unwrap().tapped);
}

// ----- O-Kagachi, Vengeful Kami -------------------------------------------------

/// Combat damage to a player who attacked you during their last turn exiles
/// a nonland permanent of theirs; one who didn't, nothing.
#[test]
fn o_kagachi_avenges_an_attack() {
    for attacked in [true, false] {
        let s = Scenario::new()
            .turn(2)
            .active_player(P1)
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[O_KAGACHI_VENGEFUL_KAMI])
            .battlefield(P1, &[SAVANNAH_LIONS, FOREST])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build();
        let lions = bf(&s, P1, &SAVANNAH_LIONS);
        let attackers = if attacked { vec![lions] } else { vec![] };
        let s = attack(&s, P1, &attackers, P0);
        let s = advance_until(&s, |s| {
            s.turn.active_player == P0
                && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
        });
        let kami = bf(&s, P0, &O_KAGACHI_VENGEFUL_KAMI);
        let s = attack(&s, P0, &[kami], P1);
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::TriggerTargets { .. }))
                || !s.stack.is_empty()
                || s.turn.step == Step::EndOfCombat
        });
        if !attacked {
            assert!(s.stack.is_empty() && s.pending.is_none());
            continue;
        }
        let s = if s.pending.is_some() {
            choose_targets(&s, P0, vec![Target::Object(lions)])
        } else {
            s
        };
        let s = resolve_top(&s);
        assert!(s.find_on_battlefield(P1, &SAVANNAH_LIONS).is_none());
        assert_eq!(s.exile.len(), 1);
    }
}

// ----- Taigam, Ojutai Master ------------------------------------------------------

/// Instant, sorcery and Dragon spells you control can't be countered;
/// others and the opponent's can.
#[test]
fn taigam_ojutai_master_protects_spells() {
    let countered = |caster: PlayerId, card: &OracleId, targets: Vec<Target>| {
        let other = if caster == P0 { P1 } else { P0 };
        let s = Scenario::new()
            .active_player(caster)
            .battlefield(P0, &[TAIGAM_OJUTAI_MASTER])
            .hand(caster, std::slice::from_ref(card))
            .hand(other, &[COUNTERSPELL])
            .mana(caster, ManaType::Red, 6)
            .mana(caster, ManaType::Green, 2)
            .mana(other, ManaType::Blue, 2)
            .build();
        let s = cast(&s, caster, card, targets, Payment::from_pool());
        let spell = spell_at(&s, 0);
        let s = act(&s, GameAction::pass(caster));
        let s = resolve_top(&cast(
            &s,
            other,
            &COUNTERSPELL,
            vec![Target::Object(spell)],
            Payment::from_pool(),
        ));
        s.object(spell).is_none()
    };
    assert!(!countered(P0, &LIGHTNING_BOLT, vec![Target::Player(P1)]));
    assert!(!countered(P0, &SHIVAN_DRAGON, vec![]));
    assert!(countered(P0, &GRIZZLY_BEARS, vec![]));
    assert!(countered(P1, &LIGHTNING_BOLT, vec![Target::Player(P0)]));
}

/// An instant or sorcery cast from the hand after Taigam attacked gains
/// rebound, even with Taigam gone by then; before the attack, nothing.
#[test]
fn taigam_ojutai_master_gives_rebound() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(
            P0,
            &[TAIGAM_OJUTAI_MASTER, MOUNTAIN, MOUNTAIN, SAVANNAH_LIONS],
        )
        .battlefield(P1, &[PLAINS])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .hand(P1, &[SWORDS_TO_PLOWSHARES])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let taigam = bf(&s, P0, &TAIGAM_OJUTAI_MASTER);
    let bolt = |s: &GameState, land: usize| {
        cast(
            s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Player(P1)],
            Payment::tap(&mountains[land..=land]),
        )
    };
    // Another creature attacked, not Taigam.
    let other = attack(&s, P0, &[bf(&s, P0, &SAVANNAH_LIONS)], P1);
    assert_eq!(bolt(&other, 0).stack.len(), 1);
    let s = bolt(&attack(&s, P0, &[taigam], P1), 0);
    assert_eq!(s.stack.len(), 2);
    // In response, Taigam is exiled.
    let plains = bf(&s, P1, &PLAINS);
    let s = cast(
        &act(&s, GameAction::pass(P0)),
        P1,
        &SWORDS_TO_PLOWSHARES,
        vec![Target::Object(taigam)],
        Payment::tap(&[plains]),
    );
    let s = resolve_top(&resolve_top(&resolve_top(&s)));
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(exiled_owned_by(&s, P0).len(), 2, "Taigam and the Bolt");
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    assert!(s.pending.is_some(), "cast it again?");
}

/// A spell cast from the graveyard doesn't gain rebound.
#[test]
fn taigam_ojutai_master_needs_the_hand() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[TAIGAM_OJUTAI_MASTER, KESS_DISSIDENT_MAGE, MOUNTAIN])
        .graveyard(P0, &[LIGHTNING_BOLT])
        .build();
    let s = attack(&s, P0, &[bf(&s, P0, &TAIGAM_OJUTAI_MASTER)], P1);
    let bolt = s.player(P0).graveyard[0];
    let mountain = bf(&s, P0, &MOUNTAIN);
    let s = cast_from(
        &s,
        P0,
        bolt,
        vec![Target::Player(P1)],
        Payment::tap(&[mountain]),
    )
    .unwrap();
    assert_eq!(s.stack.len(), 1);
}

// ----- Taigam, Sidisi's Hand ---------------------------------------------------------

/// The upkeep look at three (one to hand, two to the graveyard), and no
/// draw step.
#[test]
fn taigam_sidisis_hand_upkeep() {
    let s = Scenario::new()
        .turn(2)
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[TAIGAM_SIDISIS_HAND])
        .library(P0, &[FOREST, ISLAND, SWAMP, MOUNTAIN])
        .unknown_library(P1, 5)
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::Upkeep);
    let asked = resolve_top(&s);
    let island = find_in_library(&asked, P0, &ISLAND).unwrap();
    let refused = GameAction::ChooseObjects {
        player: P0,
        objects: vec![],
    };
    assert!(apply(&asked, refused, &ApplyFlags::NONE).is_err());
    let s = choose(&asked, P0, vec![island]);
    assert_eq!(s.player(P0).graveyard.len(), 2);
    let s = advance_until(&s, |s| {
        assert_ne!(s.turn.step, Step::Draw);
        s.turn.step == Step::PrecombatMain
    });
    assert_eq!(s.player(P0).hand.len(), 1);
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    assert_eq!(s.player(P0).library.len(), 1);
}

/// {B}, {T}, exile X cards from your graveyard: -X/-X.
#[test]
fn taigam_sidisis_hand_shrinks_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[TAIGAM_SIDISIS_HAND])
        .battlefield(P1, &[SERRA_ANGEL])
        .graveyard(P0, &[FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Black, 1)
        .build();
    let taigam = bf(&s, P0, &TAIGAM_SIDISIS_HAND);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let index = ability_index(&s, taigam, "Exile X cards");
    let cards = s.player(P0).graveyard[..2].to_vec();
    let s = activate(
        &s,
        P0,
        taigam,
        index,
        vec![Target::Object(angel)],
        Payment {
            additional: cards.into_iter().map(AdditionalCost::Exile).collect(),
            ..Payment::from_pool()
        },
    )
    .unwrap();
    assert_eq!(s.exile.len(), 2);
    let s = resolve_top(&s);
    assert_eq!(pt(&s, angel), (2, 2));
    assert!(s.object(taigam).unwrap().tapped);
}

// ----- The Ur-Dragon --------------------------------------------------------------------

/// Eminence: other Dragon spells cost {1} less from either zone, generic
/// mana only, and The Ur-Dragon itself doesn't.
#[test]
fn the_ur_dragon_makes_dragons_cheaper() {
    // Shivan Dragon costs {4}{R}{R}.
    let castable = |sc: Scenario, card: &OracleId, mana: u32| {
        let s = sc
            .hand(P0, std::slice::from_ref(card))
            .mana(P0, ManaType::Red, mana)
            .build();
        try_cast(&s, P0, card, vec![], Payment::from_pool()).is_ok()
    };
    let command = || Scenario::new().command_zone(P0, &[THE_UR_DRAGON]);
    assert!(castable(command(), &SHIVAN_DRAGON, 5));
    assert!(!castable(command(), &SHIVAN_DRAGON, 4));
    assert!(castable(
        Scenario::new().battlefield(P0, &[THE_UR_DRAGON]),
        &SHIVAN_DRAGON,
        5
    ));
    assert!(!castable(
        Scenario::new().graveyard(P0, &[THE_UR_DRAGON]),
        &SHIVAN_DRAGON,
        5
    ));
    assert!(!castable(
        Scenario::new().command_zone(P1, &[THE_UR_DRAGON]),
        &SHIVAN_DRAGON,
        5
    ));
    assert!(!castable(command(), &FIRE_ELEMENTAL, 4));
    let s = pool_for(Scenario::new(), P0, "{3}{W}{U}{B}{R}{G}")
        .hand(P0, &[THE_UR_DRAGON])
        .build();
    assert!(try_cast(&s, P0, &THE_UR_DRAGON, vec![], Payment::from_pool()).is_err());
}

/// One or more Dragons attacking: draw that many, then up to one permanent
/// card from the hand onto the battlefield.
#[test]
fn the_ur_dragon_attack() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[THE_UR_DRAGON, SHIVAN_DRAGON, GRIZZLY_BEARS])
        .library(P0, &[SERRA_ANGEL, LIGHTNING_BOLT, FOREST, FOREST])
        .build();
    let all = s.battlefield.clone();
    let s = attack(&s, P0, &all, P1);
    assert_eq!(s.stack.len(), 1);
    let asked = resolve_top(&s);
    assert_eq!(asked.player(P0).hand.len(), 2);
    let bolt = hand_card(&asked, P0, &LIGHTNING_BOLT);
    let refused = GameAction::ChooseObjects {
        player: P0,
        objects: vec![bolt],
    };
    assert!(apply(&asked, refused, &ApplyFlags::NONE).is_err());
    assert_eq!(choose(&asked, P0, vec![]).player(P0).hand.len(), 2);
    let angel = hand_card(&asked, P0, &SERRA_ANGEL);
    let s = choose(&asked, P0, vec![angel]);
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
    // A creature that isn't a Dragon.
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[THE_UR_DRAGON, GRIZZLY_BEARS])
        .build();
    let s = attack(&s, P0, &[bf(&s, P0, &GRIZZLY_BEARS)], P1);
    assert!(s.stack.is_empty());
}

// ----- Wasitora, Nekoru Queen ----------------------------------------------------------

/// The damaged player sacrifices a creature of their choice, or, with
/// none, you get a Cat Dragon.
#[test]
fn wasitora_hits_a_player() {
    let hit = |theirs: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, &[WASITORA_NEKORU_QUEEN])
            .battlefield(P1, theirs)
            .build();
        resolve_top(&hit_unblocked(&s, bf(&s, P0, &WASITORA_NEKORU_QUEEN)))
    };
    let s = hit(&[GRIZZLY_BEARS, SAVANNAH_LIONS, SOL_RING]);
    let s = choose(&s, P1, vec![bf(&s, P1, &GRIZZLY_BEARS)]);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P1, &SAVANNAH_LIONS).is_some());
    assert!(tokens(&s, "Cat Dragon").is_empty());
    let s = hit(&[SOL_RING]);
    let made = tokens(&s, "Cat Dragon");
    assert_eq!(made.len(), 1);
    assert_eq!(s.object(made[0]).unwrap().controller, P0);
    assert_eq!(pt(&s, made[0]), (3, 3));
    assert!(s.has_keyword(made[0], Keyword::Flying));
}
