//! Behaviour tests for the multicolour cards whose first printing in scope is
//! in Commander Legends (CMR): each test puts the card in a position and
//! checks it does what its oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn library_top(s: &GameState, p: PlayerId) -> ObjectId {
    s.player(p).library[0]
}

fn attacks(s: &GameState, attacker: ObjectId) -> GameState {
    attack(&to_declare_attackers(s), P0, &[attacker], P1)
}

#[test]
fn abomination_of_llanowar_counts_elves_and_elf_cards() {
    let s = Scenario::new()
        .battlefield(P0, &[ABOMINATION_OF_LLANOWAR, LLANOWAR_ELVES])
        .battlefield(P1, &[LLANOWAR_ELVES])
        .graveyard(P0, &[LLANOWAR_ELVES, ELVISH_MYSTIC, GRIZZLY_BEARS])
        .graveyard(P1, &[LLANOWAR_ELVES])
        .build();
    assert_eq!(pt(&s, bf(&s, P0, &ABOMINATION_OF_LLANOWAR)), (4, 4));
    // In the graveyard it counts itself.
    let s = Scenario::new()
        .graveyard(P0, &[ABOMINATION_OF_LLANOWAR, LLANOWAR_ELVES])
        .build();
    let card = s.find_in_graveyard(P0, &ABOMINATION_OF_LLANOWAR).unwrap();
    assert_eq!(pt(&s, card), (2, 2));
}

#[test]
fn amareth_puts_a_card_sharing_a_type_into_hand() {
    let base = |top: OracleId| {
        let s = Scenario::new()
            .battlefield(P0, &[AMARETH_THE_LUSTROUS])
            .hand(P0, &[MEMNITE])
            .library(P0, &[top, FOREST])
            .build();
        resolve_top(&play(&s, P0, &MEMNITE, vec![]))
    };
    // An artifact creature: an artifact shares a type, a land doesn't.
    let s = base(SOL_RING);
    let ring = library_top(&s, P0);
    let taken = choose(&s, P0, vec![ring]);
    assert!(taken.find_in_hand(P0, &SOL_RING).is_some());
    let left = choose(&s, P0, vec![]);
    assert_eq!(library_top(&left, P0), ring);
    let s = base(FOREST);
    assert!(s.player(P0).hand.is_empty());
    if s.pending.is_some() {
        let land = library_top(&s, P0);
        let refused = GameAction::ChooseObjects {
            player: P0,
            objects: vec![land],
        };
        assert!(apply(&s, refused, &ApplyFlags::NONE).is_err());
    }
}

/// "That permanent" as it last existed, once it's gone.
#[test]
fn amareth_remembers_the_permanent_that_left() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[AMARETH_THE_LUSTROUS])
        .hand(P0, &[MEMNITE, UNSUMMON])
        .library(P0, &[SOL_RING, FOREST])
        .build();
    let s = play(&s, P0, &MEMNITE, vec![]);
    let memnite = Target::Object(bf(&s, P0, &MEMNITE));
    let s = resolve_top(&play(&s, P0, &UNSUMMON, vec![memnite]));
    let ring = library_top(&s, P0);
    let s = choose(&s, P0, vec![ring]);
    assert!(s.find_in_hand(P0, &SOL_RING).is_some());
}

#[test]
fn archelos_taps_or_untaps_what_enters() {
    let enters = |scenario: Scenario, card: &OracleId, p: PlayerId| {
        let s = plenty(scenario, p)
            .active_player(p)
            .hand(p, std::slice::from_ref(card))
            .build();
        let s = if *card == FOREST {
            play_land(&s, p, card)
        } else {
            play(&s, p, card, vec![])
        };
        s.object(bf(&s, p, card)).unwrap().tapped
    };
    let tapped = || Scenario::new().battlefield_tapped(P0, &[ARCHELOS_LAGOON_MYSTIC]);
    let untapped = || Scenario::new().battlefield(P0, &[ARCHELOS_LAGOON_MYSTIC]);
    assert!(enters(tapped(), &GRIZZLY_BEARS, P0));
    assert!(enters(tapped(), &GRIZZLY_BEARS, P1));
    assert!(!enters(untapped(), &GRIZZLY_BEARS, P0));
    assert!(enters(tapped(), &FOREST, P1));
    // It doesn't apply to itself.
    assert!(!enters(Scenario::new(), &ARCHELOS_LAGOON_MYSTIC, P0));
}

/// Ruling: "put onto the battlefield tapped" with no replacement effect saying
/// so enters untapped.
#[test]
fn archelos_untaps_what_an_instruction_puts_in_tapped() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[ARCHELOS_LAGOON_MYSTIC, AVERNA_THE_CHAOS_BLOOM])
        .hand(P0, &[BLOODBRAID_ELF])
        .library(P0, &[FOREST, FOREST])
        .build();
    let s = resolve_top(&cast(&s, P0, &BLOODBRAID_ELF, vec![], Payment::from_pool()));
    let s = choose(&s, P0, vec![exiled(&s, &FOREST)]);
    assert!(!s.object(bf(&s, P0, &FOREST)).unwrap().tapped);
}

fn averna_cascade(library: &[OracleId]) -> GameState {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[AVERNA_THE_CHAOS_BLOOM])
        .hand(P0, &[BLOODBRAID_ELF])
        .library(P0, library)
        .build();
    resolve_top(&cast(&s, P0, &BLOODBRAID_ELF, vec![], Payment::from_pool()))
}

#[test]
fn averna_puts_a_cascaded_land_onto_the_battlefield_tapped() {
    let s = averna_cascade(&[FOREST, HILL_GIANT, FOREST, MEMNITE, SHOCK]);
    // The Hill Giant costs 4, as much as the Elf: exiled, not cast.
    assert_eq!(s.exile.len(), 4);
    let giant = exiled(&s, &HILL_GIANT);
    let refused = GameAction::ChooseObjects {
        player: P0,
        objects: vec![giant],
    };
    assert!(apply(&s, refused, &ApplyFlags::NONE).is_err());
    let forest = exiled(&s, &FOREST);
    let none = choose(&s, P0, vec![]);
    let one = choose(&s, P0, vec![forest]);
    let land = bf(&one, P0, &FOREST);
    assert!(one.object(land).unwrap().tapped);
    for (s, bottomed) in [(none, 3), (one, 2)] {
        // Then the nonland card may be cast.
        let memnite = exiled(&s, &MEMNITE);
        let s = cast_from(&s, P0, memnite, vec![], free()).unwrap();
        assert!(s.exile.is_empty());
        assert_eq!(s.player(P0).library.len(), 1 + bottomed);
    }
}

#[test]
fn averna_works_with_no_card_to_cast() {
    let s = averna_cascade(&[FOREST, FOREST]);
    let forest = exiled(&s, &FOREST);
    let s = choose(&s, P0, vec![forest]);
    assert_eq!(s.find_all_on_battlefield(P0, &FOREST).len(), 1);
    assert_eq!(s.player(P0).library.len(), 1);
    // Another player's cascade isn't yours.
    let s = plenty(Scenario::new(), P1)
        .active_player(P1)
        .battlefield(P0, &[AVERNA_THE_CHAOS_BLOOM])
        .hand(P1, &[BLOODBRAID_ELF])
        .library(P1, &[FOREST, FOREST])
        .build();
    let s = resolve_top(&cast(&s, P1, &BLOODBRAID_ELF, vec![], Payment::from_pool()));
    assert!(s.pending.is_none());
    assert_eq!(s.player(P1).library.len(), 2);
}

#[test]
fn belbe_rewards_an_opponents_lost_life() {
    // (active player, who was dealt damage) -> the active player's mana.
    let mana = |active: PlayerId, hit: PlayerId| {
        let s = Scenario::new()
            .active_player(active)
            .battlefield(P0, &[BELBE_CORRUPTED_OBSERVER])
            .hand(active, &[SHOCK])
            .mana(active, ManaType::Red, 1)
            .build();
        let s = play(&s, active, &SHOCK, vec![Target::Player(hit)]);
        let s = advance_until(&s, |s| {
            s.turn.step == Step::PostcombatMain && s.priority.is_some()
        });
        let s = resolve_top(&s);
        let other = if active == P0 { P1 } else { P0 };
        let total = |p| s.player(p).mana_pool.total();
        assert_eq!(total(other), 0);
        total(active)
    };
    assert_eq!(mana(P0, P1), 2);
    assert_eq!(mana(P0, P0), 0);
    assert_eq!(mana(P1, P1), 2);
    assert_eq!(mana(P1, P0), 0);
}

#[test]
fn blim_gives_a_permanent_and_punishes_borrowers() {
    let s = plenty(Scenario::new(), P1)
        .active_player(P1)
        .battlefield(P0, &[BLIM_COMEDIC_GENIUS, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, MEMNITE])
        .hand(P1, &[HARMLESS_OFFERING, HARMLESS_OFFERING])
        .unknown_hand(P1, 2)
        .unknown_hand(P0, 3)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    // P0 gets two permanents P1 owns.
    let s = give_away(&s, P1, bf(&s, P1, &HILL_GIANT));
    let s = give_away(&s, P1, bf(&s, P1, &MEMNITE));
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::PrecombatMain && s.priority.is_some()
    });
    let hands = |s: &GameState| [P0, P1].map(|p| s.player(p).hand.len());
    let s = attacks(&s, bf(&s, P0, &BLIM_COMEDIC_GENIUS));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let lives = [s.player(P0).life, s.player(P1).life];
    let before = hands(&s);
    let bears = Target::Object(bf(&s, P0, &GRIZZLY_BEARS));
    let mut s = resolve_top(&choose_targets(&s, P0, vec![bears]));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
    // Two for P0, one for P1.
    let card = s.player(P0).hand[..2].to_vec();
    s = choose(&s, P0, card);
    let card = s.player(P1).hand[..1].to_vec();
    s = choose(&s, P1, card);
    assert_eq!(hands(&s), [before[0] - 2, before[1] - 1]);
    let after = [s.player(P0).life, s.player(P1).life];
    assert_eq!(after, [lives[0] - 2, lives[1] - 1]);
}

/// Outside a Commander game no commander was cast; and one cast from the
/// hand wouldn't count, only from the command zone.
#[test]
fn captain_vargus_wrath_gives_nothing_without_a_commander() {
    let plain = registry::card(&CAPTAIN_VARGUS_WRATH).unwrap();
    for captain in [plain, with_commanders(&CAPTAIN_VARGUS_WRATH)] {
        let s = Scenario::new()
            .permanent(P0, captain)
            .hand(P0, &[MEMNITE])
            .build();
        let mut s = play(&s, P0, &MEMNITE, vec![]);
        for (from, bonus) in [(Zone::Hand(P0), 0), (Zone::Command, 1)] {
            let mut events = s.history.this_turn.to_vec();
            for e in &mut events {
                if let GameEvent::SpellCast { from: cast, .. } = e {
                    *cast = from;
                }
            }
            s.history.this_turn = events.into();
            let captain = bf(&s, P0, &CAPTAIN_VARGUS_WRATH);
            let commanders = with_commanders(&CAPTAIN_VARGUS_WRATH);
            let counts = *s.object(captain).unwrap().card == commanders;
            let s = resolve_top(&attacks(&s, captain));
            let bonus = if counts { bonus } else { 0 };
            assert_eq!(pt(&s, captain), (1 + bonus, 1 + bonus));
        }
    }
}

#[test]
fn colfenor_returns_a_card_with_lesser_toughness() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[COLFENOR_THE_LAST_YEW, GRIZZLY_BEARS])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
        .graveyard(P0, &[SERRA_ANGEL, HILL_GIANT, MEMNITE, FOREST])
        .graveyard(P1, &[LLANOWAR_ELVES])
        .hand(P0, &[MURDER])
        .build();
    let bears = Target::Object(bf(&s, P0, &GRIZZLY_BEARS));
    let s = play(&s, P0, &MURDER, vec![bears]);
    // Toughness 3 as it died: lesser is 2 or less.
    let refused = |p, card: &OracleId| {
        let id = s.find_in_graveyard(p, card).unwrap();
        let action = GameAction::ChooseTargets {
            player: P0,
            targets: vec![Target::Object(id)],
        };
        apply(&s, action, &ApplyFlags::NONE).is_err()
    };
    assert!(refused(P0, &SERRA_ANGEL));
    assert!(refused(P0, &HILL_GIANT));
    assert!(refused(P0, &FOREST));
    assert!(refused(P1, &LLANOWAR_ELVES));
    // The card that died, though its toughness is 2 now.
    assert!(refused(P0, &GRIZZLY_BEARS));
    let memnite = s.find_in_graveyard(P0, &MEMNITE).unwrap();
    let none = resolve_top(&choose_targets(&s, P0, vec![]));
    assert!(none.player(P0).hand.is_empty());
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(memnite)]));
    assert!(s.find_in_hand(P0, &MEMNITE).is_some());
}

/// Two dying together: each may return the other's lesser card, and
/// Colfenor sees them all.
#[test]
fn colfenor_dying_with_others_triggers_for_each() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[COLFENOR_THE_LAST_YEW, HILL_GIANT])
        .hand(P0, &[DAMNATION])
        .build();
    let s = play(&s, P0, &DAMNATION, vec![]);
    let giant = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    let colfenor = s.find_in_graveyard(P0, &COLFENOR_THE_LAST_YEW).unwrap();
    // Only Colfenor's death can return the Giant (3 < 7); nothing has less
    // toughness than the Giant.
    let mut s = s;
    let mut returned = 0;
    while s.pending.is_some() || !s.stack.is_empty() {
        s = if s.pending.is_some() {
            let action = |id| GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(id)],
            };
            assert!(apply(&s, action(colfenor), &ApplyFlags::NONE).is_err());
            match apply(&s, action(giant), &ApplyFlags::NONE) {
                Ok(next) => {
                    returned += 1;
                    next
                }
                Err(_) => choose_targets(&s, P0, vec![]),
            }
        } else {
            resolve_top(&s)
        };
    }
    assert_eq!(returned, 1);
    assert!(s.find_in_hand(P0, &HILL_GIANT).is_some());
}

#[test]
fn ghen_trades_an_enchantment_for_another() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[GHEN_ARCANUM_WEAVER, PHYREXIAN_ARENA, GRIZZLY_BEARS])
        .graveyard(P0, &[GLORIOUS_ANTHEM, MEMNITE])
        .build();
    let ghen = bf(&s, P0, &GHEN_ARCANUM_WEAVER);
    let arena = bf(&s, P0, &PHYREXIAN_ARENA);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let anthem = Target::Object(s.find_in_graveyard(P0, &GLORIOUS_ANTHEM).unwrap());
    let memnite = Target::Object(s.find_in_graveyard(P0, &MEMNITE).unwrap());
    let i = ability_index(&s, ghen, "Sacrifice an enchantment");
    let go = |target, sacrifice| activate(&s, P0, ghen, i, vec![target], sacrificing(sacrifice));
    assert!(go(memnite, arena).is_err());
    assert!(go(anthem, bears).is_err());
    // Targets come before costs: not the enchantment being sacrificed.
    assert!(go(Target::Object(arena), arena).is_err());
    let s = resolve_top(&go(anthem, arena).unwrap());
    assert!(s.find_on_battlefield(P0, &GLORIOUS_ANTHEM).is_some());
    assert!(s.find_in_graveyard(P0, &PHYREXIAN_ARENA).is_some());
    assert!(s.object(ghen).unwrap().tapped);
}

fn gnostro_mode(s: &GameState, mode: usize, targets: Vec<Target>) -> GameState {
    let gnostro = bf(s, P0, &GNOSTRO_VOICE_OF_THE_CRAGS);
    let i = ability_index(s, gnostro, "Choose one");
    act(
        s,
        GameAction::activate(P0, gnostro, i)
            .targets(targets)
            .mode(mode)
            .build(),
    )
}

/// X is counted as the ability resolves: a spell cast in response counts.
#[test]
fn gnostro_counts_your_spells_as_it_resolves() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[GNOSTRO_VOICE_OF_THE_CRAGS])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[MEMNITE, SHOCK])
        .library(P0, &[FOREST, HILL_GIANT, MEMNITE])
        .build();
    let s = play(&s, P0, &MEMNITE, vec![]);
    let shocked = |s: &GameState| play(s, P0, &SHOCK, vec![Target::Player(P1)]);
    let scry = resolve_top(&shocked(&gnostro_mode(&s, 0, vec![])));
    match &scry.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { looked },
            ..
        }) => assert_eq!(looked.len(), 2),
        other => panic!("expected scry 2, got {other:?}"),
    }
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let burn = resolve_top(&shocked(&gnostro_mode(&s, 1, vec![Target::Object(angel)])));
    assert_eq!(burn.object(angel).unwrap().damage, 2);
    let gain = resolve_top(&shocked(&gnostro_mode(&s, 2, vec![])));
    assert_eq!(gain.player(P0).life, 22);
}

fn salamanders(s: &GameState) -> [usize; 2] {
    [P0, P1].map(|p| {
        let filter = ObjectFilter::creature().subtype("Salamander").you_control();
        s.objects_matching(&filter, p, None).len()
    })
}

#[test]
fn gor_muldraks_tokens_go_to_whoever_has_the_fewest_creatures() {
    let ends = |mine: &[OracleId], theirs: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, &[GOR_MULDRAK_AMPHINOLOGIST])
            .battlefield(P0, mine)
            .battlefield(P1, theirs)
            .build();
        salamanders(&through_end_step(&s))
    };
    assert_eq!(ends(&[], &[]), [0, 1]);
    assert_eq!(ends(&[], &[MEMNITE]), [1, 1], "tied for the fewest");
    // Counted before any token is created: P1 has more, though the token
    // evens them.
    assert_eq!(ends(&[], &[MEMNITE, MEMNITE]), [1, 0]);
    assert_eq!(ends(&[MEMNITE], &[MEMNITE]), [0, 1]);
}

#[test]
fn gor_muldrak_protects_you_and_your_permanents_from_salamanders() {
    let salamander = || {
        CardDefinition::creature(
            OracleId::new("test-salamander"),
            "Test Salamander",
            "{U}",
            &["Salamander"],
            4,
            3,
        )
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::any_target()],
                Effect::damage(1, 0),
            )
            .with_text("{T}: This creature deals 1 damage to any target."),
        )
    };
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[GOR_MULDRAK_AMPHINOLOGIST, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .permanent(P1, salamander())
        .build();
    let newt = s
        .permanents_controlled_by(P1)
        .into_iter()
        .find(|id| face_name(&s, *id) == "Test Salamander")
        .unwrap();
    let ping = |target| activate(&s, P1, newt, 0, vec![target], Payment::default());
    let gor = bf(&s, P0, &GOR_MULDRAK_AMPHINOLOGIST);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    assert!(ping(Target::Player(P0)).is_err());
    assert!(ping(Target::Object(gor)).is_err());
    assert!(ping(Target::Object(bears)).is_err());
    assert!(ping(Target::Object(giant)).is_ok());
    // Its combat damage to the player is prevented (702.16e).
    let s = to_declare_attackers(&s);
    let s = advance_until(&attack(&s, P1, &[newt, giant], P0), |s| {
        s.turn.step == Step::PostcombatMain
    });
    assert_eq!(s.player(P0).life, 17);
}

#[test]
fn hamza_and_your_creature_spells_cost_less() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT, LLANOWAR_ELVES])
        .battlefield(P1, &[SERRA_ANGEL])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 2)
        .counters(P0, &HILL_GIANT, CounterKind::PlusOnePlusOne, 1)
        .counters(P1, &SERRA_ANGEL, CounterKind::PlusOnePlusOne, 1)
        .hand(P0, &[HAMZA_GUARDIAN_OF_ARASHIN]);
    // Two of yours have a counter: {2}{G}{W}.
    let mana = |s: Scenario, n| {
        s.mana(P0, ManaType::Green, n)
            .mana(P0, ManaType::White, 1)
            .build()
    };
    let short = mana(s.clone(), 2);
    let hamza = &HAMZA_GUARDIAN_OF_ARASHIN;
    assert!(try_cast(&short, P0, hamza, vec![], Payment::from_pool()).is_err());
    let s = play(&mana(s, 3), P0, hamza, vec![]);
    assert!(s.find_on_battlefield(P0, hamza).is_some());
    // Hill Giant ({3}{R}) for {1}{R}, an artifact at full price.
    let pool = |red| {
        Scenario::new()
            .hand(P0, &[HILL_GIANT, SOL_RING])
            .mana(P0, ManaType::Red, red)
            .add_to(&s)
    };
    assert!(try_cast(&pool(1), P0, &HILL_GIANT, vec![], Payment::from_pool()).is_err());
    assert!(try_cast(&pool(2), P0, &HILL_GIANT, vec![], Payment::from_pool()).is_ok());
    assert!(try_cast(&pool(0), P0, &SOL_RING, vec![], Payment::from_pool()).is_err());
}

#[test]
fn juri_grows_and_deals_its_last_power() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[JURI_MASTER_OF_THE_REVUE, MEMNITE])
        .hand(P0, &[VILLAGE_RITES, MURDER])
        .unknown_library(P0, 5)
        .build();
    let juri = bf(&s, P0, &JURI_MASTER_OF_THE_REVUE);
    let memnite = sacrificing(bf(&s, P0, &MEMNITE));
    let s = cast(&s, P0, &VILLAGE_RITES, vec![], memnite);
    let s = resolve_top(&s);
    assert_eq!(pt(&s, juri), (2, 2));
    let s = play(&resolve_top(&s), P0, &MURDER, vec![Target::Object(juri)]);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!(s.player(P1).life, 18);
}

#[test]
fn kangee_helps_the_fliers_in_combat() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[KANGEE_SKY_WARDEN, SERRA_ANGEL, GRIZZLY_BEARS, FLYING_MEN],
        )
        .build();
    let [kangee, angel, bears, men] =
        [KANGEE_SKY_WARDEN, SERRA_ANGEL, GRIZZLY_BEARS, FLYING_MEN].map(|c| bf(&s, P0, &c));
    let s = attack(&to_declare_attackers(&s), P0, &[kangee, angel, bears], P1);
    let s = resolve_top(&s);
    let sizes = [kangee, angel, bears, men].map(|id| pt(&s, id));
    assert_eq!(sizes, [(5, 3), (6, 4), (2, 2), (1, 1)]);

    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[KANGEE_SKY_WARDEN, SERRA_ANGEL])
        .battlefield(P1, &[HILL_GIANT, FLYING_MEN])
        .build();
    let [kangee, angel] = [KANGEE_SKY_WARDEN, SERRA_ANGEL].map(|c| bf(&s, P0, &c));
    let [giant, men] = [HILL_GIANT, FLYING_MEN].map(|c| bf(&s, P1, &c));
    let s = attack(&to_declare_attackers(&s), P1, &[giant, men], P0);
    let s = block(&to_declare_blockers(&s), P0, kangee, giant);
    let s = resolve_top(&s);
    let sizes = [kangee, angel, giant, men].map(|id| pt(&s, id));
    assert_eq!(sizes, [(3, 5), (4, 4), (3, 3), (1, 1)]);
}

#[test]
fn nevinyrral_raises_the_dead_of_the_turn() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[MEMNITE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[MURDER, VILLAGE_RITES, NEVINYRRAL_URBORG_TYRANT])
        .unknown_library(P0, 5)
        .build();
    let bears = Target::Object(bf(&s, P1, &GRIZZLY_BEARS));
    let s = play(&s, P0, &MURDER, vec![bears]);
    let memnite = sacrificing(bf(&s, P0, &MEMNITE));
    let s = resolve_top(&cast(&s, P0, &VILLAGE_RITES, vec![], memnite));
    let s = resolve_top(&play(&s, P0, &NEVINYRRAL_URBORG_TYRANT, vec![]));
    let zombies = s.objects_matching(&ObjectFilter::creature().token(true), P0, None);
    assert_eq!(zombies.len(), 2);
    for z in zombies {
        assert!(s.object(z).unwrap().tapped);
        assert_eq!(pt(&s, z), (2, 2));
    }
}

#[test]
fn nevinyrral_may_destroy_everything_when_he_dies() {
    let s = plenty(Scenario::new(), P1)
        .active_player(P1)
        .mana(P0, ManaType::Black, 1)
        .battlefield(P0, &[NEVINYRRAL_URBORG_TYRANT, SOL_RING, FOREST])
        .battlefield(P1, &[GLORIOUS_ANTHEM, GRIZZLY_BEARS, FOREST])
        .hand(P1, &[MURDER, HOLY_STRENGTH])
        .build();
    let tyrant = Target::Object(bf(&s, P0, &NEVINYRRAL_URBORG_TYRANT));
    // Hexproof from enchantments, not from instants.
    assert!(try_cast(&s, P1, &HOLY_STRENGTH, vec![tyrant], Payment::from_pool()).is_err());
    let s = resolve_top(&play(&s, P1, &MURDER, vec![tyrant]));
    let declined = pay(&s, P0, None);
    assert!(declined.stack.is_empty());
    assert!(declined.find_on_battlefield(P0, &SOL_RING).is_some());
    let s = pay(&s, P0, Some(Payment::from_pool()));
    // "When you do" is another ability, which players may respond to.
    assert_eq!(s.stack.len(), 1);
    assert!(s.find_on_battlefield(P0, &SOL_RING).is_some());
    let s = resolve_top(&s);
    assert_eq!(s.permanents_controlled_by(P0).len(), 1);
    assert_eq!(s.permanents_controlled_by(P1).len(), 1);
}

#[test]
fn nymris_triggers_on_the_first_spell_of_an_opponents_turn() {
    let s = |active| {
        plenty(Scenario::new(), P0)
            .active_player(active)
            .battlefield(P0, &[NYMRIS_OONAS_TRICKSTER])
            .hand(P0, &[SHOCK, SHOCK])
            .library(P0, &[FOREST, SOL_RING, MEMNITE])
            .build()
    };
    let shock = |s: &GameState| {
        cast(
            s,
            P0,
            &SHOCK,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
    };
    assert_eq!(shock(&s(P0)).stack.len(), 1, "your own turn");
    let s = shock(&act(&s(P1), GameAction::pass(P1)));
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    let ring = find_in_library(&s, P0, &SOL_RING).unwrap();
    let s = choose(&s, P0, vec![ring]);
    assert!(s.find_in_hand(P0, &SOL_RING).is_some());
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert_eq!(s.player(P0).library.len(), 1);
    let s = act(&resolve_top(&s), GameAction::pass(P1));
    assert_eq!(shock(&s).stack.len(), 1, "the second spell");
}

/// The player whose turn it is chooses, whoever activates it.
#[test]
fn obeka_lets_the_active_player_end_the_turn() {
    for active in [P0, P1] {
        let s = plenty(Scenario::new(), active)
            .active_player(active)
            .battlefield(P0, &[OBEKA_BRUTE_CHRONOLOGIST])
            .hand(active, &[SHOCK])
            .unknown_library(P0, 3)
            .unknown_library(P1, 3)
            .build();
        let s = cast(
            &s,
            active,
            &SHOCK,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        );
        let s = if active == P1 {
            act(&s, GameAction::pass(P1))
        } else {
            s
        };
        let s = use_ability(&s, P0, &OBEKA_BRUTE_CHRONOLOGIST, "end the turn", vec![]).unwrap();
        let s = resolve_top(&s);
        let other = if active == P0 { P1 } else { P0 };
        let wrong = GameAction::ChooseOption {
            player: other,
            option: 1,
        };
        assert!(apply(&s, wrong, &ApplyFlags::NONE).is_err());
        let declined = option(&s, active, 0);
        assert_eq!(declined.turn.active_player, active);
        assert_eq!(declined.stack.len(), 1);
        let ended = option(&s, active, 1);
        assert_eq!(ended.turn.active_player, other);
        assert_eq!(ended.player(P1).life, 20);
        exiled(&ended, &SHOCK);
    }
}

#[test]
fn thalisse_makes_a_spirit_for_each_token_you_created() {
    let spirits = |s: &GameState| {
        let filter = ObjectFilter::creature().subtype("Spirit").you_control();
        s.objects_matching(&filter, P0, None).len()
    };
    let s = plenty(plenty(Scenario::new(), P0), P1)
        .battlefield(P0, &[THALISSE_REVERENT_MEDIUM])
        .hand(P0, &[RAISE_THE_ALARM, SHOCK])
        .hand(P1, &[RAISE_THE_ALARM])
        .unknown_library(P1, 3)
        .build();
    let s = play(&s, P0, &RAISE_THE_ALARM, vec![]);
    // One that's gone still counts; the opponent's don't.
    let soldiers = s.objects_matching(&ObjectFilter::creature().token(true), P0, None);
    let s = play(&s, P0, &SHOCK, vec![Target::Object(soldiers[0])]);
    let s = act(&s, GameAction::pass(P0));
    let s = play(&s, P1, &RAISE_THE_ALARM, vec![]);
    let s = through_end_step(&s);
    assert_eq!(spirits(&s), 2);
    // The next turn's end step counts anew.
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    let s = through_end_step(&s);
    assert_eq!(spirits(&s), 2);
}

/// Ruling: the token a copy of a permanent spell becomes wasn't created.
#[test]
fn thalisse_ignores_the_token_a_spell_copy_becomes() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[THALISSE_REVERENT_MEDIUM])
        .hand(P0, &[MEMNITE, DOUBLE_MAJOR])
        .build();
    let s = cast(&s, P0, &MEMNITE, vec![], Payment::from_pool());
    let memnite = Target::Object(spell_at(&s, 0));
    let s = play(&s, P0, &DOUBLE_MAJOR, vec![memnite]);
    let s = resolve_stack(&s);
    assert_eq!(s.find_all_on_battlefield(P0, &MEMNITE).len(), 2);
    let s = through_end_step(&s);
    let tokens = s.objects_matching(&ObjectFilter::creature().token(true), P0, None);
    assert_eq!(tokens.len(), 1, "the copy, and no Spirit");
}

#[test]
fn tuya_grows_by_the_greatest_other_power() {
    let grown = |others: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, &[TUYA_BEARCLAW])
            .battlefield(P0, others)
            .battlefield(P1, &[SERRA_ANGEL])
            .build();
        let tuya = bf(&s, P0, &TUYA_BEARCLAW);
        pt(&resolve_top(&attacks(&s, tuya)), tuya)
    };
    assert_eq!(grown(&[HILL_GIANT, MEMNITE]), (5, 5));
    assert_eq!(grown(&[]), (2, 2));
}

#[test]
fn wyleth_draws_for_auras_and_equipment() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[WYLETH_SOUL_OF_STEEL, SOL_RING])
        .attached(P0, &BONESPLITTER, P0, &WYLETH_SOUL_OF_STEEL)
        .attached(P1, &HOLY_STRENGTH, P0, &WYLETH_SOUL_OF_STEEL)
        .hand(P0, &[UNSUMMON])
        .battlefield(P0, &[FOREST])
        .unknown_library(P0, 5)
        .build();
    let wyleth = bf(&s, P0, &WYLETH_SOUL_OF_STEEL);
    let s = attacks(&s, wyleth);
    let drawn = resolve_top(&s);
    assert_eq!(drawn.player(P0).hand.len(), 3);
    // Gone by then: as it last existed.
    let s = Scenario::new().mana(P0, ManaType::Blue, 1).add_to(&s);
    let s = play(&s, P0, &UNSUMMON, vec![Target::Object(wyleth)]);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 3, "Wyleth and two cards");
}

// ----- Yurlok of Scorch Thrash -----

/// Rulings: the life is lost as the mana is; two Yurloks cost no more.
#[test]
fn yurlok_makes_unspent_mana_cost_life() {
    let s = Scenario::new()
        .battlefield(P0, &[YURLOK_OF_SCORCH_THRASH])
        .battlefield(P1, &[YURLOK_OF_SCORCH_THRASH])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let yurlok = bf(&s, P0, &YURLOK_OF_SCORCH_THRASH);
    let s = act(&s, GameAction::activate(P0, yurlok, 2).build());
    assert!(s.stack.is_empty(), "a mana ability");
    for p in [P0, P1] {
        let pool = &s.player(p).mana_pool;
        assert_eq!(pool.total(), 3);
        for kind in [ManaType::Black, ManaType::Red, ManaType::Green] {
            assert_eq!(pool.get(kind), 1);
        }
    }
    let s = advance_until(&s, |s| s.turn.step == Step::BeginningOfCombat);
    assert_eq!((s.player(P0).life, s.player(P1).life), (17, 17));
}

// ----- Bell Borca, Spectral Sergeant -----

#[test]
fn bell_borca_grows_with_the_card_it_exiles() {
    let s = Scenario::new()
        .battlefield(P0, &[BELL_BORCA_SPECTRAL_SERGEANT])
        .library(P0, &[HILL_GIANT, FOREST, FOREST])
        .unknown_library(P1, 5)
        .step(Step::Untap)
        .build();
    let borca = bf(&s, P0, &BELL_BORCA_SPECTRAL_SERGEANT);
    assert_eq!(pt(&s, borca), (0, 5));
    let s = advance_until(&s, |s| s.turn.step == Step::Draw);
    assert_eq!(pt(&s, borca), (4, 5), "Hill Giant");
    let giant = exiled(&s, &HILL_GIANT);
    assert!(
        s.play_permissions
            .iter()
            .any(|p| p.player == P0 && p.card == giant)
    );
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    assert_eq!(pt(&s, borca), (0, 5));
}

/// Ruling: with Archelos untapped, a land that says it enters tapped does
/// either, as its controller chooses (616.1).
#[test]
fn archelos_and_a_land_that_enters_tapped() {
    let build = |up: bool| {
        let s = Scenario::new().hand(P0, &[JUNGLE_HOLLOW]);
        match up {
            true => s.battlefield(P0, &[ARCHELOS_LAGOON_MYSTIC]).build(),
            false => s.battlefield_tapped(P0, &[ARCHELOS_LAGOON_MYSTIC]).build(),
        }
    };
    let play = |s: &GameState| {
        let land = s.find_in_hand(P0, &JUNGLE_HOLLOW).unwrap();
        GameAction::play_land(P0, land).build()
    };
    let tapped = |s: &GameState| s.object(bf(s, P0, &JUNGLE_HOLLOW)).unwrap().tapped;
    let s = build(true);
    let first = act(&s, play(&s));
    assert_eq!(first.replacement_choices.len(), 1);
    let other = ReplacementOrder {
        choice: 0,
        order: vec![1, 0],
    };
    let second = act(&s, play(&s).replacement_order(vec![other]));
    assert_ne!(tapped(&first), tapped(&second));
    let s = build(false);
    assert!(tapped(&act(&s, play(&s))));
}
