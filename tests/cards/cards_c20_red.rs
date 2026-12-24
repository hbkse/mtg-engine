//! Behaviour tests for the red Commander 2020 (C20) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text and rulings.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

fn plus_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id)
        .and_then(|o| o.counters.get(&CounterKind::PlusOnePlusOne).copied())
        .unwrap_or(0)
}

fn discard(s: &GameState, card: &OracleId) -> GameState {
    let id = s.find_in_hand(P0, card).unwrap();
    let discarder = s.find_on_battlefield_named(P0, "Discarder").unwrap();
    let paid = Payment {
        additional: vec![AdditionalCost::Discard(id)],
        ..Payment::default()
    };
    activate(s, P0, discarder, 0, vec![], paid).unwrap()
}

// ----- Brallin, Skyshark Rider -----

#[test]
fn brallin_grows_and_pings_for_each_discard() {
    let s = Scenario::new()
        .battlefield(P0, &[BRALLIN_SKYSHARK_RIDER])
        .permanent(P0, discarder())
        .hand(P0, &[FOREST])
        .build();
    let it = bf(&s, P0, &BRALLIN_SKYSHARK_RIDER);
    // The ruling: discarded for a cost, it resolves before the ability.
    let s = resolve_top(&discard(&s, &FOREST));
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 19));
    assert_eq!(plus_counters(&s, it), 1);
}

/// The ruling: the damage is dealt even if Brallin has left.
#[test]
fn brallin_that_left_still_deals_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[BRALLIN_SKYSHARK_RIDER])
        .permanent(P0, discarder())
        .hand(P0, &[FOREST, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let it = bf(&s, P0, &BRALLIN_SKYSHARK_RIDER);
    let s = discard(&s, &FOREST);
    let s = resolve_stack(&play(&s, P0, &LIGHTNING_BOLT, vec![obj(it)]));
    assert!(s.find_in_graveyard(P0, &BRALLIN_SKYSHARK_RIDER).is_some());
    assert_eq!(s.player(P1).life, 19);
}

#[test]
fn brallin_gives_a_shark_trample() {
    let s = plenty(
        Scenario::new().battlefield(P0, &[BRALLIN_SKYSHARK_RIDER, SPINED_MEGALODON]),
        P0,
    )
    .build();
    let (it, shark) = (
        bf(&s, P0, &BRALLIN_SKYSHARK_RIDER),
        bf(&s, P0, &SPINED_MEGALODON),
    );
    let go = |t| {
        use_ability(
            &s,
            P0,
            &BRALLIN_SKYSHARK_RIDER,
            "Target Shark",
            vec![obj(t)],
        )
    };
    assert!(go(it).is_err());
    let s = resolve_top(&go(shark).unwrap());
    assert!(s.has_keyword(shark, Keyword::Trample));
    let s = advance_until(&s, |s| s.turn.number == 2);
    assert!(!s.has_keyword(shark, Keyword::Trample));
}

// ----- Deflecting Swat -----

#[test]
fn deflecting_swat_changes_a_spells_or_abilitys_targets() {
    let base = || {
        let s = Scenario::new()
            .active_player(P1)
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[PRODIGAL_SORCERER])
            .hand(P0, &[DEFLECTING_SWAT])
            .hand(P1, &[LIGHTNING_BOLT]);
        plenty(plenty(s, P0), P1).build()
    };
    let s = base();
    let bears = vec![obj(bf(&s, P0, &GRIZZLY_BEARS))];
    let tim = bf(&s, P1, &PRODIGAL_SORCERER);
    let bolted = cast(&s, P1, &LIGHTNING_BOLT, bears.clone(), Payment::from_pool());
    let pinged = use_ability(&s, P1, &PRODIGAL_SORCERER, "1 damage", bears.clone()).unwrap();
    for (s, target) in [
        (bolted.clone(), obj(spell_at(&bolted, 0))),
        (pinged.clone(), obj(pinged.stack[0].ability_id.unwrap())),
    ] {
        let s = act(&s, GameAction::pass(P1));
        let printed_free = Payment {
            alternative: Some(AlternativeCost::Printed),
            ..Payment::default()
        };
        // 903.3: nobody has a commander here.
        assert!(try_cast(&s, P0, &DEFLECTING_SWAT, vec![target], printed_free).is_err());
        let s = play(&s, P0, &DEFLECTING_SWAT, vec![target]);
        assert!(s.pending.is_some());
        let kept = choose_targets(&s, P0, bears.clone());
        let kept = resolve_stack(&kept);
        assert!(kept.find_on_battlefield(P1, &PRODIGAL_SORCERER).is_some());
        assert!(kept.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none() || pinged.stack.len() == 1);
        let s = resolve_stack(&choose_targets(&s, P0, vec![obj(tim)]));
        assert!(s.find_on_battlefield(P1, &PRODIGAL_SORCERER).is_none());
        assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    }
}

// ----- Fireflux Squad -----

fn fireflux(library: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[FIREFLUX_SQUAD, GRIZZLY_BEARS, HILL_GIANT])
        .library(P0, library)
        .build();
    let [squad, bears] = [FIREFLUX_SQUAD, GRIZZLY_BEARS].map(|c| bf(&s, P0, &c));
    let s = attack(&s, P0, &[squad, bears], P1);
    for wrong in [squad, bf(&s, P0, &HILL_GIANT)] {
        let a = GameAction::ChooseTargets {
            player: P0,
            targets: vec![obj(wrong)],
        };
        assert!(s.pending.is_none() || apply(&s, a, &ApplyFlags::NONE).is_err());
    }
    let s = if s.pending.is_some() {
        choose_targets(&s, P0, vec![obj(bears)])
    } else {
        s
    };
    resolve_top(&s)
}

#[test]
fn fireflux_squad_swaps_an_attacker_for_the_next_creature_card() {
    let s = fireflux(&[FOREST, SHOCK, SERRA_ANGEL, RAGING_GOBLIN]);
    let declined = option(&s, P0, 0);
    assert_eq!(declined.player(P0).library.len(), 4);
    let s = option(&s, P0, 1);
    exiled(&s, &GRIZZLY_BEARS);
    let angel = s.object(bf(&s, P0, &SERRA_ANGEL)).unwrap();
    assert!(angel.tapped);
    assert_eq!(angel.attacking, Some(AttackTarget::Player(P1)));
    let library = &s.player(P0).library;
    assert_eq!(library.len(), 3);
    let top = s.object(library[0]).unwrap();
    assert_eq!(top.card.name, "Raging Goblin");
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P1).life, 20 - 4 - 4);
}

/// The ruling: with no creature card, the exiled attacker is lost.
#[test]
fn fireflux_squad_may_find_nothing() {
    let s = option(&fireflux(&[FOREST, SHOCK]), P0, 1);
    exiled(&s, &GRIZZLY_BEARS);
    assert_eq!(s.player(P0).library.len(), 2);
    assert_eq!(s.permanents().count(), 2);
}

/// "If you do": the attacker left before it could be exiled.
#[test]
fn fireflux_squad_needs_the_attacker_to_exile() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[FIREFLUX_SQUAD])
        .library(P0, &[SERRA_ANGEL])
        .build();
    let squad = bf(&s, P0, &FIREFLUX_SQUAD);
    let s = attack(&s, P0, &[squad], P1);
    assert!(s.pending.is_none() && s.stack.is_empty());
}

// ----- Frontier Warmonger -----

#[test]
fn frontier_warmonger_gives_the_attackers_menace() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(
            P0,
            &[FRONTIER_WARMONGER, GRIZZLY_BEARS, HILL_GIANT, SERRA_ANGEL],
        )
        .battlefield(P1, &[JACE_BELEREN])
        .build();
    let [bears, giant, angel] = [GRIZZLY_BEARS, HILL_GIANT, SERRA_ANGEL].map(|c| bf(&s, P0, &c));
    let jace = bf(&s, P1, &JACE_BELEREN);
    let at = |attacker, target| AttackDeclaration { attacker, target };
    let attackers = vec![
        at(bears, AttackTarget::Player(P1)),
        at(giant, AttackTarget::Planeswalker(jace)),
    ];
    let s = act(&s, GameAction::declare_attackers(P0, attackers).build());
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let menace = |s: &GameState| [bears, giant, angel].map(|c| s.has_keyword(c, Keyword::Menace));
    assert_eq!(menace(&s), [true, true, false]);
    let s = advance_until(&s, |s| s.turn.number == 2);
    assert_eq!(menace(&s), [false; 3]);
}

/// Attacking you isn't attacking one of your opponents.
#[test]
fn frontier_warmonger_ignores_attacks_on_you() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[FRONTIER_WARMONGER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let s = attack(&s, P1, &[bf(&s, P1, &GRIZZLY_BEARS)], P0);
    assert!(s.stack.is_empty());
}

// ----- Lavabrink Floodgates -----

fn doom(s: &GameState, id: ObjectId) -> u32 {
    let doom = CounterKind::Named("doom".into());
    s.object(id)
        .unwrap()
        .counters
        .get(&doom)
        .copied()
        .unwrap_or(0)
}

#[test]
fn lavabrink_floodgates_adds_two_red() {
    let s = Scenario::new()
        .battlefield(P0, &[LAVABRINK_FLOODGATES])
        .build();
    let id = bf(&s, P0, &LAVABRINK_FLOODGATES);
    let s = activate(&s, P0, id, 0, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).mana_pool.total(), 2);
}

/// Each player's upkeep: that player puts one, removes one or does nothing.
#[test]
fn lavabrink_floodgates_asks_the_player_whose_upkeep_it_is() {
    let counters = |n| {
        let s = Scenario::new().battlefield(P0, &[LAVABRINK_FLOODGATES]);
        let s = if n > 0 {
            s.counters(
                P0,
                &LAVABRINK_FLOODGATES,
                CounterKind::Named("doom".into()),
                n,
            )
        } else {
            s
        };
        resolve_top(&at_upkeep_of(s, P1))
    };
    let s = counters(1);
    let id = bf(&s, P0, &LAVABRINK_FLOODGATES);
    let yes = |player| GameAction::ChooseOption { player, option: 1 };
    assert!(apply(&s, yes(P0), &ApplyFlags::NONE).is_err());
    assert_eq!(doom(&option(&s, P1, 0), id), 1);
    let s = option(&s, P1, 1);
    assert_eq!(doom(&option(&s, P1, 0), id), 2);
    assert_eq!(doom(&option(&s, P1, 1), id), 0);
    // With none, none can be removed.
    let s = option(&counters(0), P1, 1);
    let s = if s.pending.is_some() {
        assert!(apply(&s, yes(P1), &ApplyFlags::NONE).is_err());
        option(&s, P1, 0)
    } else {
        s
    };
    assert_eq!(doom(&s, bf(&s, P0, &LAVABRINK_FLOODGATES)), 1);
}

#[test]
fn lavabrink_floodgates_floods_at_three_counters() {
    let at = |n| {
        let s = Scenario::new()
            .battlefield(P0, &[LAVABRINK_FLOODGATES, GRIZZLY_BEARS])
            .battlefield(P1, &[SERRA_ANGEL])
            .counters(
                P0,
                &LAVABRINK_FLOODGATES,
                CounterKind::Named("doom".into()),
                n,
            );
        resolve_top(&at_upkeep_of(s, P0))
    };
    let s = option(&option(&at(2), P0, 1), P0, 0);
    assert!(s.find_in_graveyard(P0, &LAVABRINK_FLOODGATES).is_some());
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
    // A reflexive trigger players can respond to.
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 20));
    // Three already there: it waits for this ability, whatever's chosen.
    let s = option(&at(3), P0, 0);
    assert!(s.find_in_graveyard(P0, &LAVABRINK_FLOODGATES).is_some());
    // Down to two: it stays.
    let s = option(&option(&at(3), P0, 1), P0, 1);
    assert!(s.find_on_battlefield(P0, &LAVABRINK_FLOODGATES).is_some());
    assert!(s.stack.is_empty());
}

// ----- Molten Echoes -----

fn echoes(card: OracleId) -> GameState {
    let s = plenty(
        Scenario::new()
            .hand(P0, &[MOLTEN_ECHOES, card.clone(), LIGHTNING_BOLT])
            .unknown_library(P1, 3),
        P0,
    )
    .build();
    let s = play(&s, P0, &MOLTEN_ECHOES, vec![]);
    let s = name(&s, P0, "Bear");
    play(&s, P0, &card, vec![])
}

fn tokens(s: &GameState) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.card.is_token)
        .map(|o| o.id)
        .collect()
}

#[test]
fn molten_echoes_copies_the_chosen_type_until_the_end_step() {
    let s = echoes(GRIZZLY_BEARS);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    // The token isn't nontoken: no second trigger.
    assert!(s.stack.is_empty());
    let [token] = tokens(&s)[..] else { panic!() };
    assert_eq!(pt(&s, token), (2, 2));
    assert!(s.has_keyword(token, Keyword::Haste));
    let s = at_declare_attackers(&s);
    assert!(try_declare_attack(&s, P0, &[token], P1).is_ok());
    let s = resolve_stack(&advance_until(&s, |s| s.turn.step == Step::End));
    assert!(tokens(&s).is_empty());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(echoes(HILL_GIANT).stack.is_empty());
}

/// The ruling: last known information if it left before the trigger resolved.
#[test]
fn molten_echoes_copies_a_creature_that_left() {
    let s = echoes(GRIZZLY_BEARS);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = play(&s, P0, &LIGHTNING_BOLT, vec![obj(bears)]);
    let s = resolve_top(&s);
    assert_eq!(tokens(&s).len(), 1);
}

// ----- Spellpyre Phoenix -----

#[test]
fn spellpyre_phoenix_may_return_a_spell_with_cycling() {
    let s = plenty(
        Scenario::new()
            .graveyard(
                P0,
                &[STARTLING_DEVELOPMENT, GO_FOR_BLOOD, DRANNITH_HEALER, SHOCK],
            )
            .hand(P0, &[SPELLPYRE_PHOENIX]),
        P0,
    )
    .build();
    let s = play(&s, P0, &SPELLPYRE_PHOENIX, vec![]);
    let card = |c| obj(s.find_in_graveyard(P0, &c).unwrap());
    for wrong in [DRANNITH_HEALER, SHOCK] {
        let a = GameAction::ChooseTargets {
            player: P0,
            targets: vec![card(wrong)],
        };
        assert!(apply(&s, a, &ApplyFlags::NONE).is_err());
    }
    let s = resolve_top(&choose_targets(&s, P0, vec![card(GO_FOR_BLOOD)]));
    let declined = option(&s, P0, 0);
    assert!(declined.find_in_hand(P0, &GO_FOR_BLOOD).is_none());
    let s = option(&s, P0, 1);
    assert!(s.find_in_hand(P0, &GO_FOR_BLOOD).is_some());
}

/// Two cards cycled this turn, even before the Phoenix was in the graveyard
/// (the ruling), on anyone's turn.
#[test]
fn spellpyre_phoenix_returns_after_two_cyclings() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[SPELLPYRE_PHOENIX])
            .hand(P0, &[STARTLING_DEVELOPMENT, GO_FOR_BLOOD, LIGHTNING_BOLT])
            .unknown_library(P0, 5),
        P0,
    )
    .build();
    let one = resolve_top(&cycle(&s, P0, &STARTLING_DEVELOPMENT));
    let kill = |s: &GameState| {
        let phoenix = vec![obj(bf(s, P0, &SPELLPYRE_PHOENIX))];
        let s = play(s, P0, &LIGHTNING_BOLT, phoenix);
        resolve_stack(&advance_until(&s, |s| s.turn.step == Step::End))
    };
    assert!(kill(&one).find_in_hand(P0, &SPELLPYRE_PHOENIX).is_none());
    let two = resolve_top(&cycle(&one, P0, &GO_FOR_BLOOD));
    assert!(kill(&two).find_in_hand(P0, &SPELLPYRE_PHOENIX).is_some());
}

// ----- Surly Badgersaur -----

fn badgersaur() -> GameState {
    Scenario::new()
        .battlefield(P0, &[SURLY_BADGERSAUR])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .permanent(P0, discarder())
        .hand(P0, &[HILL_GIANT, FOREST, SHOCK, SOL_RING, DRYAD_ARBOR])
        .build()
}

#[test]
fn surly_badgersaur_pays_off_each_kind_of_discard() {
    let s = badgersaur();
    let it = bf(&s, P0, &SURLY_BADGERSAUR);
    let creature = resolve_stack(&discard(&s, &HILL_GIANT));
    assert_eq!(plus_counters(&creature, it), 1);
    assert_eq!(creature.permanents().count(), 3);
    let land = resolve_stack(&discard(&s, &FOREST));
    assert_eq!(plus_counters(&land, it), 0);
    assert!(
        land.find_on_battlefield_named(P0, "Treasure Token")
            .is_some()
    );
    // A land creature card is both.
    let both = resolve_stack(&discard(&s, &DRYAD_ARBOR));
    assert_eq!(plus_counters(&both, it), 1);
    assert!(
        both.find_on_battlefield_named(P0, "Treasure Token")
            .is_some()
    );
}

#[test]
fn surly_badgersaur_fights_for_a_noncreature_nonland_card() {
    let s = badgersaur();
    let it = bf(&s, P0, &SURLY_BADGERSAUR);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    for card in [SHOCK, SOL_RING] {
        let s = discard(&s, &card);
        let itself = GameAction::ChooseTargets {
            player: P0,
            targets: vec![obj(it)],
        };
        assert!(apply(&s, itself, &ApplyFlags::NONE).is_err());
        let none = resolve_top(&choose_targets(&s, P0, vec![]));
        assert!(none.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
        let s = resolve_top(&choose_targets(&s, P0, vec![obj(bears)]));
        assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
        assert_eq!(s.object(it).unwrap().damage, 2);
    }
}

// ----- Shiny Impetus -----

/// The ruling: you create the Treasure, not the attacker's controller.
#[test]
fn shiny_impetus_goads_and_you_create_a_treasure() {
    let s = plenty(
        Scenario::new()
            .battlefield(P1, &[HILL_GIANT])
            .hand(P0, &[SHINY_IMPETUS])
            .unknown_library(P1, 3),
        P0,
    )
    .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = play(&s, P0, &SHINY_IMPETUS, vec![obj(giant)]);
    assert_eq!((s.power(giant), s.toughness(giant)), (Some(5), Some(5)));
    assert_eq!(s.goaders(giant), vec![P0]);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = resolve_top(&attack(&s, P1, &[giant], P0));
    assert!(s.find_on_battlefield_named(P0, "Treasure Token").is_some());
    assert!(s.find_on_battlefield_named(P1, "Treasure Token").is_none());
}

// ----- Agitator Ant -----

fn ant(theirs: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[AGITATOR_ANT])
        .battlefield(P1, theirs)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    resolve_top(&s)
}

/// Both players choose, you first, then the counters are put and those
/// creatures goaded until your next turn.
#[test]
fn agitator_ant_goads_the_creatures_that_got_counters() {
    let s = ant(&[HILL_GIANT, GRIZZLY_BEARS]);
    let (ant, giant) = (bf(&s, P0, &AGITATOR_ANT), bf(&s, P1, &HILL_GIANT));
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let mine = GameAction::ChooseObjects {
        player: P0,
        objects: vec![giant],
    };
    assert!(apply(&s, mine, &ApplyFlags::NONE).is_err());
    let s = choose(&s, P0, vec![ant]);
    assert_eq!(plus_counters(&s, ant), 0, "not before all have chosen");
    let s = choose(&s, P1, vec![giant]);
    assert_eq!((plus_counters(&s, ant), plus_counters(&s, giant)), (2, 2));
    assert_eq!(plus_counters(&s, bears), 0);
    let goaded = |s: &GameState| [ant, giant, bears].map(|id| s.goaders(id).len());
    assert_eq!(goaded(&s), [1, 1, 0]);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let none = GameAction::declare_attackers(P1, vec![]).build();
    assert!(apply(&s, none, &ApplyFlags::NONE).is_err());
    let s = attack(&s, P1, &[giant], P0);
    let s = advance_until(&s, |s| s.turn.active_player == P0);
    assert_eq!(goaded(&s), [0, 0, 0]);
}

/// "May"; and a creature that gets no counters isn't goaded.
#[test]
fn agitator_ant_goads_nothing_without_counters() {
    let s = ant(&[HILL_GIANT]);
    let (it, giant) = (bf(&s, P0, &AGITATOR_ANT), bf(&s, P1, &HILL_GIANT));
    let s = choose(&choose(&s, P0, vec![]), P1, vec![giant]);
    assert_eq!((plus_counters(&s, it), plus_counters(&s, giant)), (0, 2));
    assert_eq!((s.goaders(it).len(), s.goaders(giant).len()), (0, 1));

    let mut s = ant(&[HILL_GIANT, SOLEMNITY]);
    let (it, giant) = (bf(&s, P0, &AGITATOR_ANT), bf(&s, P1, &HILL_GIANT));
    for (player, creature) in [(P0, it), (P1, giant)] {
        if s.pending.is_some() {
            s = choose(&s, player, vec![creature]);
        }
    }
    assert_eq!(plus_counters(&s, giant), 0);
    assert!(s.goaders(it).is_empty() && s.goaders(giant).is_empty());
}
