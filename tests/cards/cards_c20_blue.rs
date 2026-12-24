//! Behaviour tests for the blue Commander 2020 (C20) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text and rulings.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

fn printed_free() -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Printed),
        ..Payment::default()
    }
}

/// A permanent that is a copy of this card now.
fn is_now(s: &GameState, id: ObjectId, name: &str) -> bool {
    s.characteristics(id).unwrap().name == name
}

// ----- Crystalline Resonance -----

/// Player 0 with the Resonance, two cards with cycling {1}, and permanents.
fn resonance() -> (GameState, ObjectId) {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[CRYSTALLINE_RESONANCE, SERRA_ANGEL])
            .battlefield(P1, &[HILL_GIANT, SOL_RING, PRODIGAL_SORCERER])
            .hand(
                P0,
                &[STARTLING_DEVELOPMENT, GO_FOR_BLOOD, IMPOSING_VANTASAUR],
            )
            .unknown_library(P0, 9)
            .unknown_library(P1, 9),
        P0,
    )
    .build();
    let id = bf(&s, P0, &CRYSTALLINE_RESONANCE);
    (s, id)
}

/// Cycles `card`, aiming the trigger at `target`; it waits on the stack.
fn cycle_at(s: &GameState, card: &OracleId, target: ObjectId) -> GameState {
    choose_targets(&cycle(s, P0, card), P0, vec![obj(target)])
}

#[test]
fn crystalline_resonance_becomes_a_copy_until_your_next_turn() {
    let (s, it) = resonance();
    let angel = bf(&s, P0, &SERRA_ANGEL);
    let cycled = cycle(&s, P0, &STARTLING_DEVELOPMENT);
    let itself = GameAction::ChooseTargets {
        player: P0,
        targets: vec![obj(it)],
    };
    assert!(apply(&cycled, itself, &ApplyFlags::NONE).is_err());
    let s = resolve_top(&choose_targets(&cycled, P0, vec![obj(angel)]));
    let declined = option(&s, P0, 0);
    assert!(is_now(&declined, it, "Crystalline Resonance"));
    let s = option(&s, P0, 1);
    assert!(is_now(&s, it, "Serra Angel"));
    assert_eq!(pt(&s, it), (4, 4));
    assert!(s.has_keyword(it, Keyword::Flying));
    // It keeps this ability, and lasts through the opponent's turn.
    ability_index(&s, it, "Whenever you cycle a card");
    let s = resolve_stack(&s);
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::End);
    assert!(is_now(&s, it, "Serra Angel"));
    let s = advance_until(&s, |s| s.turn.number == 3);
    assert!(is_now(&s, it, "Crystalline Resonance"));
    assert!(!s.is_creature(it));
}

/// The ruling: each trigger overwrites what it's copying, and they all wear
/// off together. Each keeps the Resonance's own ability, whatever abilities
/// what it was copying has.
#[test]
fn crystalline_resonance_triggering_twice_copies_the_last() {
    let (s, it) = resonance();
    let (angel, tim) = (bf(&s, P0, &SERRA_ANGEL), bf(&s, P1, &PRODIGAL_SORCERER));
    let s = cycle_at(&s, &STARTLING_DEVELOPMENT, angel);
    let s = cycle_at(&s, &GO_FOR_BLOOD, tim);
    let s = option(&resolve_top(&s), P0, 1);
    assert!(is_now(&s, it, "Prodigal Sorcerer"));
    // The second card's draw, then the first trigger.
    let s = resolve_top(&s);
    let s = option(&resolve_top(&s), P0, 1);
    assert!(is_now(&s, it, "Serra Angel"));
    let abilities = s.characteristics(it).unwrap().abilities;
    assert_eq!(abilities.len(), 3, "flying, vigilance and its own");
    ability_index(&s, it, "Whenever you cycle a card");
    let s = resolve_stack(&s);
    // And it still works from there.
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = resolve_top(&cycle_at(&s, &IMPOSING_VANTASAUR, giant));
    let s = resolve_stack(&option(&s, P0, 1));
    assert!(is_now(&s, it, "Hill Giant"));
    let s = advance_until(&s, |s| s.turn.number == 3);
    assert!(is_now(&s, it, "Crystalline Resonance"));
}

/// The rulings: what copies it copies what it's copying, with its ability.
#[test]
fn crystalline_resonance_is_copied_as_what_it_copies() {
    let (s, it) = resonance();
    let angel = bf(&s, P0, &SERRA_ANGEL);
    let s = resolve_top(&cycle_at(&s, &STARTLING_DEVELOPMENT, angel));
    let s = resolve_stack(&option(&s, P0, 1));
    let s = plenty(Scenario::new().hand(P0, &[CLONE]), P0).add_to(&s);
    let s = play(&s, P0, &CLONE, vec![]);
    let s = choose(&s, P0, vec![it]);
    let clone = s
        .permanents()
        .find(|o| o.controller == P0 && ![it, angel].contains(&o.id) && s.is_creature(o.id))
        .unwrap()
        .id;
    ability_index(&s, clone, "Whenever you cycle a card");
    let s = advance_until(&s, |s| s.turn.number == 3);
    assert!(is_now(&s, clone, "Serra Angel"));
    assert!(is_now(&s, it, "Crystalline Resonance"));
}

/// The ruling: as an Aura attached to nothing it's put into the graveyard.
#[test]
fn crystalline_resonance_as_an_aura_goes_to_the_graveyard() {
    let (s, _) = resonance();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = Scenario::new().hand(P0, &[PACIFISM]).add_to(&s);
    let s = play(&s, P0, &PACIFISM, vec![obj(giant)]);
    let pacifism = bf(&s, P0, &PACIFISM);
    let s = resolve_top(&cycle_at(&s, &STARTLING_DEVELOPMENT, pacifism));
    let s = option(&s, P0, 1);
    assert!(s.find_in_graveyard(P0, &CRYSTALLINE_RESONANCE).is_some());
}

// ----- Decoy Gambit -----

fn gambit(library: usize) -> (GameState, ObjectId) {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[HILL_GIANT, SERRA_ANGEL])
            .unknown_library(P0, library)
            .hand(P0, &[DECOY_GAMBIT]),
        P0,
    )
    .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    (s, giant)
}

#[test]
fn decoy_gambit_bounces_unless_its_controller_has_you_draw() {
    let (s, giant) = gambit(3);
    let s = play(&s, P0, &DECOY_GAMBIT, vec![obj(giant)]);
    assert!(s.pending.is_some());
    // The creature's controller answers, not the caster.
    let by_you = GameAction::ChooseOption {
        player: P0,
        option: 0,
    };
    assert!(apply(&s, by_you, &ApplyFlags::NONE).is_err());
    let paid = option(&s, P1, 0);
    assert_eq!(paid.player(P0).hand.len(), 1);
    assert!(paid.find_on_battlefield(P1, &HILL_GIANT).is_some());
    let bounced = option(&s, P1, 1);
    assert_eq!(bounced.player(P0).hand.len(), 0);
    assert!(bounced.find_in_hand(P1, &HILL_GIANT).is_some());
}

#[test]
fn decoy_gambit_targets_up_to_one_creature_of_an_opponent() {
    let (s, giant) = gambit(3);
    let (bears, angel) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P1, &SERRA_ANGEL));
    let tries = |t: Vec<Target>| try_cast(&s, P0, &DECOY_GAMBIT, t, Payment::from_pool());
    assert!(tries(vec![obj(bears)]).is_err());
    assert!(tries(vec![obj(giant), obj(angel)]).is_err());
    let s = resolve_top(&tries(vec![]).unwrap());
    assert!(s.pending.is_none());
    assert!(s.player(P0).hand.is_empty());
}

/// Rules 121.3 / 121.3a: they can have you draw from an empty library, but
/// not if you can't draw.
#[test]
fn decoy_gambit_cant_have_you_draw_if_you_cant() {
    let (s, giant) = gambit(0);
    let s = play(&s, P0, &DECOY_GAMBIT, vec![obj(giant)]);
    let s = option(&s, P1, 0);
    assert!(act_if(&s).is_finished(), "drew from an empty library");

    let (s, giant) = gambit(3);
    let no_drawing = CardDefinition::enchantment(OracleId::new("test-x"), "No Drawing", "{0}")
        .with_ability(Ability::Static(StaticAbility::cant_draw(Who::Any)));
    let s = Scenario::new().permanent(P1, no_drawing).add_to(&s);
    let s = play(&s, P0, &DECOY_GAMBIT, vec![obj(giant)]);
    if s.pending.is_some() {
        let draw = GameAction::ChooseOption {
            player: P1,
            option: 0,
        };
        assert!(apply(&s, draw, &ApplyFlags::NONE).is_err());
    } else {
        assert!(s.find_in_hand(P1, &HILL_GIANT).is_some());
    }
}

/// The next check of state-based actions, if the game goes on.
fn act_if(s: &GameState) -> GameState {
    if s.is_finished() {
        s.clone()
    } else {
        act(s, GameAction::pass(s.priority.unwrap()))
    }
}

// ----- Ethereal Forager -----

/// The Forager cast by exiling Shock, Divination and Grizzly Bears, attacking.
fn forager() -> (GameState, ObjectId) {
    let s = Scenario::new()
        .graveyard(P0, &[SHOCK, DIVINATION, GRIZZLY_BEARS])
        .exile(P0, &[LIGHTNING_BOLT])
        .hand(P0, &[ETHEREAL_FORAGER])
        .mana(P0, ManaType::Blue, 3)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let yard = s.player(P0).graveyard.to_vec();
    let paid = Payment {
        additional: vec![AdditionalCost::Delve(yard)],
        ..Payment::from_pool()
    };
    let s = resolve_top(&cast(&s, P0, &ETHEREAL_FORAGER, vec![], paid));
    let id = bf(&s, P0, &ETHEREAL_FORAGER);
    let s = advance_until(&s, |s| s.turn.number == 3);
    let s = attack(&at_declare_attackers(&s), P0, &[id], P1);
    (s, id)
}

#[test]
fn ethereal_forager_returns_an_instant_or_sorcery_it_delved() {
    let (s, _) = forager();
    let s = resolve_top(&s);
    let declined = option(&s, P0, 0);
    assert!(declined.find_in_hand(P0, &SHOCK).is_none());
    let s = option(&s, P0, 1);
    let pick = |id| GameAction::ChooseObjects {
        player: P0,
        objects: vec![id],
    };
    for wrong in [GRIZZLY_BEARS, LIGHTNING_BOLT] {
        assert!(apply(&s, pick(exiled(&s, &wrong)), &ApplyFlags::NONE).is_err());
    }
    let s = act(&s, pick(exiled(&s, &SHOCK)));
    assert!(s.find_in_hand(P0, &SHOCK).is_some());
    assert!(s.find_in_hand(P0, &DIVINATION).is_none());
}

/// The ruling: the ability finds the cards even if the Forager has left.
#[test]
fn ethereal_forager_finds_its_cards_after_it_left() {
    let (s, id) = forager();
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .add_to(&s);
    let s = play(&s, P0, &LIGHTNING_BOLT, vec![obj(id)]);
    assert!(s.find_in_graveyard(P0, &ETHEREAL_FORAGER).is_some());
    let s = option(&resolve_top(&s), P0, 1);
    let s = choose(&s, P0, vec![exiled(&s, &DIVINATION)]);
    assert!(s.find_in_hand(P0, &DIVINATION).is_some());
}

// ----- Fierce Guardianship -----

#[test]
fn fierce_guardianship_counters_a_noncreature_spell() {
    let s = |card: OracleId| {
        let s = plenty(
            Scenario::new()
                .hand(P0, &[FIERCE_GUARDIANSHIP])
                .hand(P1, std::slice::from_ref(&card))
                .active_player(P1),
            P0,
        );
        let s = plenty(s, P1).build();
        let s = cast(&s, P1, &card, vec![], Payment::from_pool());
        act(&s, GameAction::pass(P1))
    };
    let ring = s(SOL_RING);
    let target = vec![obj(spell_at(&ring, 0))];
    // 903.3: nobody has a commander here.
    assert!(
        try_cast(
            &ring,
            P0,
            &FIERCE_GUARDIANSHIP,
            target.clone(),
            printed_free()
        )
        .is_err()
    );
    let after = play(&ring, P0, &FIERCE_GUARDIANSHIP, target);
    assert!(after.find_in_graveyard(P1, &SOL_RING).is_some());
    let bears = s(GRIZZLY_BEARS);
    let target = vec![obj(spell_at(&bears, 0))];
    assert!(
        try_cast(
            &bears,
            P0,
            &FIERCE_GUARDIANSHIP,
            target,
            Payment::from_pool()
        )
        .is_err()
    );
}

// ----- Haldan, Avid Arcanist -----

/// Cards exiled with fetch counters, by an ability `by` controlled.
fn fetched(by: PlayerId) -> GameState {
    let mut s = Scenario::new()
        .battlefield(P0, &[HALDAN_AVID_ARCANIST])
        .exile(P0, &[GRIZZLY_BEARS, FOREST])
        .exile(P1, &[SHOCK, SOL_RING])
        .mana(P0, ManaType::Green, 3)
        .build();
    for id in s.exile.clone() {
        let o = s.object_mut(id).unwrap();
        if o.card.name != "Sol Ring" {
            o.counters.insert(CounterKind::Named("fetch".into()), 1);
        }
        o.exiled_by_ability_of = Some(by);
    }
    s
}

#[test]
fn haldan_plays_lands_and_noncreature_spells_it_fetched() {
    let s = fetched(P0);
    let face = vec![Target::Player(P1)];
    let pool = Payment::from_pool;
    // Any color of mana.
    let after = resolve_top(&cast_from(&s, P0, exiled(&s, &SHOCK), face.clone(), pool()).unwrap());
    assert_eq!(after.player(P1).life, 18);
    assert!(cast_from(&s, P0, exiled(&s, &GRIZZLY_BEARS), vec![], pool()).is_err());
    assert!(cast_from(&s, P0, exiled(&s, &SOL_RING), vec![], pool()).is_err());
    let land = GameAction::play_land(P0, exiled(&s, &FOREST)).build();
    assert!(
        act(&s, land.clone())
            .find_on_battlefield(P0, &FOREST)
            .is_some()
    );
    // Not cards someone else exiled.
    let s = fetched(P1);
    assert!(cast_from(&s, P0, exiled(&s, &SHOCK), face, pool()).is_err());
    assert!(apply(&s, land, &ApplyFlags::NONE).is_err());
}

/// The ruling: a creature card may be cast as a noncreature spell (its
/// Adventure), but not as the creature.
#[test]
fn haldan_casts_the_adventure_of_a_creature_card() {
    let mut s = Scenario::new()
        .battlefield(P0, &[HALDAN_AVID_ARCANIST])
        .exile(P1, &[BONECRUSHER_GIANT_STOMP])
        .mana(P0, ManaType::Green, 5)
        .build();
    let card = exiled(&s, &BONECRUSHER_GIANT_STOMP);
    let o = s.object_mut(card).unwrap();
    o.counters.insert(CounterKind::Named("fetch".into()), 1);
    o.exiled_by_ability_of = Some(P0);
    assert!(cast_from(&s, P0, card, vec![], Payment::from_pool()).is_err());
    let stomp = vec![Target::Player(P1)];
    let s = resolve_top(&cast_adventure(&s, P0, card, stomp, Payment::from_pool()).unwrap());
    assert_eq!(s.player(P1).life, 18);
}

// ----- Nascent Metamorph -----

#[test]
fn nascent_metamorph_becomes_a_copy_of_the_revealed_creature() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[NASCENT_METAMORPH])
        .library(P1, &[FOREST, SHOCK, SERRA_ANGEL, HILL_GIANT])
        .unknown_library(P0, 3)
        .build();
    let id = bf(&s, P0, &NASCENT_METAMORPH);
    let s = choose_targets(&attack(&s, P0, &[id], P1), P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    assert!(is_now(&s, id, "Serra Angel"));
    assert_eq!(pt(&s, id), (4, 4));
    // The creature card goes to the bottom with the rest.
    let library = &s.player(P1).library;
    assert_eq!(library.len(), 4);
    let name = |i: usize| s.object(library[i]).unwrap().card.name.clone();
    assert_eq!(name(0), "Hill Giant");
    assert!((1..4).any(|i| name(i) == "Serra Angel"));
    let s = advance_until(&s, |s| s.turn.number == 2);
    assert!(is_now(&s, id, "Nascent Metamorph"));
}

#[test]
fn nascent_metamorph_blocking_an_opponent_with_no_creature_cards() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[NASCENT_METAMORPH])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .library(P1, &[FOREST, SHOCK])
        .build();
    let (id, bears) = (bf(&s, P0, &NASCENT_METAMORPH), bf(&s, P1, &GRIZZLY_BEARS));
    let s = to_declare_blockers(&attack(&s, P1, &[bears], P0));
    let s = choose_targets(&block(&s, P0, id, bears), P0, vec![Target::Player(P1)]);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert!(is_now(&s, id, "Nascent Metamorph"));
    assert_eq!(s.player(P1).library.len(), 2);
}

// ----- Tidal Barracuda -----

/// Everyone's spells gain the timing, but opponents can't cast on your turn.
#[test]
fn tidal_barracuda_lets_all_cast_at_instant_speed_except_on_your_turn() {
    let at = |active| {
        let s = Scenario::new()
            .active_player(active)
            .step(Step::Upkeep)
            .battlefield(P0, &[TIDAL_BARRACUDA])
            .hand(P0, &[GRIZZLY_BEARS])
            .hand(P1, &[GRIZZLY_BEARS, SHOCK]);
        plenty(plenty(s, P0), P1).build()
    };
    let bears = |s: &GameState, p| try_cast(s, p, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let yours = at(P0);
    assert!(bears(&yours, P0).is_ok());
    let theirs = act(&yours, GameAction::pass(P0));
    assert!(bears(&theirs, P1).is_err());
    let face = vec![Target::Player(P0)];
    assert!(try_cast(&theirs, P1, &SHOCK, face, Payment::from_pool()).is_err());
    let s = at(P1);
    assert!(bears(&s, P1).is_ok());
    assert!(bears(&act(&s, GameAction::pass(P1)), P0).is_ok());
}

// ----- Psychic Impetus -----

/// The ruling: you scry, not the attacking creature's controller.
#[test]
fn psychic_impetus_goads_and_you_scry() {
    let s = plenty(
        Scenario::new()
            .battlefield(P1, &[HILL_GIANT])
            .hand(P0, &[PSYCHIC_IMPETUS])
            .library(P0, &[FOREST, ISLAND, SHOCK, SWAMP]),
        P0,
    )
    .unknown_library(P1, 3)
    .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = play(&s, P0, &PSYCHIC_IMPETUS, vec![obj(giant)]);
    assert_eq!((s.power(giant), s.toughness(giant)), (Some(5), Some(5)));
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let none = GameAction::declare_attackers(P1, vec![]).build();
    assert!(apply(&s, none, &ApplyFlags::NONE).is_err(), "it's goaded");
    let s = resolve_top(&attack(&s, P1, &[giant], P0));
    let pending = s.pending.as_ref().expect("a scry");
    assert_eq!(pending.player(), P0);
    let looked = s.player(P0).library[..2].to_vec();
    let s = choose(&s, P0, looked.clone());
    let library = &s.player(P0).library;
    assert!(
        looked
            .iter()
            .all(|c| library[library.len() - 2..].contains(c))
    );
}

// ----- Eon Frolicker -----

/// The opponent takes the extra turn; until your next turn, nothing that
/// player controls targets or damages you or the planeswalkers you control.
#[test]
fn eon_frolicker_protects_you_and_your_planeswalkers_from_that_player() {
    let s = Scenario::new()
        .battlefield(P0, &[JACE_BELEREN])
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS])
        .hand(P0, &[EON_FROLICKER, SHOCK])
        .hand(P1, &[SHOCK])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5);
    let s = plenty(plenty(s, P0), P1).build();
    let jace = bf(&s, P0, &JACE_BELEREN);
    let me = || vec![Target::Player(P0)];
    let burn = |s: &GameState, p, t| try_cast(s, p, &SHOCK, t, Payment::from_pool());
    assert!(burn(&act(&s, GameAction::pass(P0)), P1, me()).is_ok());

    let s = play(&s, P0, &EON_FROLICKER, vec![]);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    // From that player only, and only the two the text names.
    assert!(burn(&s, P0, me()).is_ok());
    let theirs = act(&s, GameAction::pass(P0));
    assert!(burn(&theirs, P1, me()).is_err());
    assert!(burn(&theirs, P1, vec![obj(jace)]).is_err());
    let otter = bf(&s, P0, &EON_FROLICKER);
    assert!(burn(&theirs, P1, vec![obj(otter)]).is_ok());

    // They can attack both, for nothing (the ruling).
    let s = advance_until(&s, |s| {
        s.turn.number == 2 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    assert_eq!(s.turn.active_player, P1);
    let loyalty = |s: &GameState| s.object(jace).unwrap().counters[&CounterKind::Loyalty];
    let before = loyalty(&s);
    let attacks = [
        (HILL_GIANT, AttackTarget::Player(P0)),
        (GRIZZLY_BEARS, AttackTarget::Planeswalker(jace)),
    ]
    .map(|(card, target)| AttackDeclaration {
        attacker: bf(&s, P1, &card),
        target,
    });
    let s = act(
        &s,
        GameAction::declare_attackers(P1, attacks.to_vec()).build(),
    );
    // The extra turn is theirs too.
    let s = advance_until(&s, |s| s.turn.number == 3);
    assert_eq!((s.player(P0).life, loyalty(&s)), (20, before));
    assert_eq!(s.turn.active_player, P1);

    // Your next turn ends it.
    let s = advance_until(&s, |s| {
        s.turn.number == 4 && s.priority == Some(P0) && s.stack.is_empty()
    });
    assert_eq!(s.turn.active_player, P0);
    let s = plenty(Scenario::new(), P1).add_to(&s);
    assert!(burn(&act(&s, GameAction::pass(P0)), P1, me()).is_ok());
}

/// "If you cast it": not when it's put onto the battlefield.
#[test]
fn eon_frolicker_not_cast_gives_no_turn() {
    let s = plenty(
        Scenario::new()
            .graveyard(P0, &[EON_FROLICKER])
            .hand(P0, &[ZOMBIFY]),
        P0,
    )
    .build();
    let card = s.find_in_graveyard(P0, &EON_FROLICKER).unwrap();
    let s = play(&s, P0, &ZOMBIFY, vec![obj(card)]);
    bf(&s, P0, &EON_FROLICKER);
    assert!(s.stack.is_empty() && s.pending.is_none());
}

/// Souvenir Snatcher takes a noncreature artifact for good.
#[test]
fn souvenir_snatcher_takes_an_artifact() {
    let sc = Scenario::new()
        .battlefield(P1, &[SOL_RING, ORNITHOPTER])
        .hand(P0, &[MURDER]);
    let (s, id) = mutate_onto_bear(sc, &SOUVENIR_SNATCHER, &GRIZZLY_BEARS, true);
    let artifact_creature = GameAction::ChooseTargets {
        player: P0,
        targets: vec![Target::Object(bf(&s, P1, &ORNITHOPTER))],
    };
    assert!(apply(&s, artifact_creature, &ApplyFlags::NONE).is_err());
    let ring = bf(&s, P1, &SOL_RING);
    let s = resolve_stack(&choose_targets(&s, P0, vec![Target::Object(ring)]));
    assert_eq!(s.object(ring).unwrap().controller, P0);
    let s = resolve_stack(&cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(id)],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(ring).unwrap().controller, P0);
}
