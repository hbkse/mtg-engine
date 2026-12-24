//! Modern Horizons 3 (MH3) colorless and devoid cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

/// The Eldrazi Spawn tokens `player` controls.
fn spawns(s: &GameState, player: PlayerId) -> usize {
    s.permanents()
        .filter(|o| {
            o.controller == player
                && o.card.oracle_id.as_ref() == Some(&cards::token_ids::ELDRAZI_SPAWN)
        })
        .count()
}

fn hand(s: &GameState, player: PlayerId) -> usize {
    s.player(player).hand.len()
}

fn stunned(s: &GameState, id: ObjectId) -> bool {
    let o = s.object(id).unwrap();
    o.tapped && o.counter(&CounterKind::Named("stun".into())) == 1
}

fn plus(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// P0 with `card` in hand and `{C}` mana for it.
fn holding(card: OracleId, colorless: u32) -> Scenario {
    Scenario::new()
        .hand(P0, &[card])
        .mana(P0, ManaType::Colorless, colorless)
        .unknown_library(P0, 12)
        .unknown_library(P1, 12)
}

fn cast_it(s: &GameState, card: &OracleId) -> GameState {
    cast(s, P0, card, vec![], Payment::from_pool())
}

/// Casts P0's `card` from the pool with these additional costs.
fn cast_paying(s: &GameState, card: &OracleId, additional: Vec<AdditionalCost>) -> GameState {
    let payment = Payment {
        additional,
        ..Payment::from_pool()
    };
    cast(s, P0, card, vec![], payment)
}

/// Casts P0's modal `card` with X and these modes.
fn cast_modes(
    s: &GameState,
    card: &OracleId,
    x: u32,
    modes: Vec<usize>,
    targets: Vec<Target>,
) -> Result<GameState, InvalidAction> {
    let id = s.find_in_hand(P0, card).unwrap();
    apply(
        s,
        GameAction::cast(P0, id)
            .modes(modes)
            .x(x)
            .targets(targets)
            .payment(Payment::from_pool())
            .build(),
        &ApplyFlags::NONE,
    )
}

/// P0's `attacker` (on the battlefield) attacks P1; its attack triggers
/// are on the stack.
fn attacks(s: &GameState, attacker: &OracleId) -> GameState {
    attack(s, P0, &[bf(s, P0, attacker)], P1)
}

// ----- Breaker of Creation -----

/// The life comes from the cast trigger, before Breaker is there itself.
#[test]
fn breaker_of_creation_gains_life_for_your_colorless_permanents() {
    let s = holding(BREAKER_OF_CREATION, 8)
        .battlefield(P0, &[ORNITHOPTER, SOL_RING, FOREST, GRIZZLY_BEARS])
        .battlefield(P1, &[ORNITHOPTER])
        .build();
    let s = cast_it(&s, &BREAKER_OF_CREATION);
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 23);
    assert_eq!(s.stack.len(), 1);
}

#[test]
fn breaker_of_creation_has_hexproof_from_each_color_only() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[BREAKER_OF_CREATION])
        .hand(P1, &[TERMINATE, KOZILEKS_COMMAND])
        .mana(P1, ManaType::Black, 1)
        .mana(P1, ManaType::Red, 1)
        .mana(P1, ManaType::Colorless, 10)
        .build();
    let breaker = bf(&s, P0, &BREAKER_OF_CREATION);
    assert!(try_cast(&s, P1, &TERMINATE, vec![obj(breaker)], Payment::from_pool()).is_err());
    // A colorless spell may target it.
    let command = s.find_in_hand(P1, &KOZILEKS_COMMAND).unwrap();
    let s = act(
        &s,
        GameAction::cast(P1, command)
            .modes(vec![2, 3])
            .x(8)
            .targets(vec![obj(breaker)])
            .payment(Payment::from_pool())
            .build(),
    );
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &BREAKER_OF_CREATION).is_none());
}

#[test]
fn breaker_of_creation_annihilates_two() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BREAKER_OF_CREATION])
        .battlefield(P1, &[FOREST, SOL_RING, GRIZZLY_BEARS])
        .build();
    let s = resolve_top(&attacks(&s, &BREAKER_OF_CREATION));
    let (ring, bears) = (bf(&s, P1, &SOL_RING), bf(&s, P1, &GRIZZLY_BEARS));
    let s = choose(&s, P1, vec![ring, bears]);
    assert_eq!(s.permanents_controlled_by(P1).len(), 1);
}

// ----- Devourer of Destiny -----

/// Revealed from the opening hand, it looks at four cards in its owner's
/// first upkeep, and at no later one.
#[test]
fn devourer_of_destiny_looks_at_four_in_your_first_upkeep() {
    let mut deck = vec![DEVOURER_OF_DESTINY];
    deck.extend(vec![FOREST; 20]);
    let g = Game::new(&deck, &[FOREST; 20]);
    let devourer = g.hand(P0, &DEVOURER_OF_DESTINY);
    let s = choose(&g.s, P0, vec![devourer]);
    let s = to_upkeep_trigger(&s);
    assert_eq!(s.turn.active_player, P0);
    let library = s.player(P0).library.clone();
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![library[2]]);
    assert_eq!(s.player(P0).library.len(), library.len() - 3);
    assert_eq!(s.player(P0).library.first(), Some(&library[2]));
    assert_eq!(exiled_owned_by(&s, P0).len(), 3);
    assert!(s.find_in_hand(P0, &DEVOURER_OF_DESTINY).is_some());
    // To the main phase of P0's next turn, discarding down to seven.
    let mut s = s;
    while !(s.turn.number == 3 && s.turn.step == Step::PrecombatMain) {
        s = match s.pending.clone() {
            Some(Decision::Discard { player, count }) => {
                let extra = s.player(player).hand[..count].to_vec();
                choose(&s, player, extra)
            }
            _ => {
                let turn = (s.turn.number, s.turn.step);
                advance_until(&s, |s| {
                    (s.turn.number, s.turn.step) != turn
                        || matches!(s.pending, Some(Decision::Discard { .. }))
                })
            }
        };
    }
    assert_eq!(exiled_owned_by(&s, P0).len(), 3);
}

/// Revealed by the player who goes second, it waits for that player's own
/// upkeep; putting none back exiles all four.
#[test]
fn devourer_of_destiny_waits_for_its_owners_upkeep() {
    let mut deck = vec![DEVOURER_OF_DESTINY];
    deck.extend(vec![FOREST; 20]);
    let g = Game::new(&[FOREST; 20], &deck);
    let devourer = g.hand(P1, &DEVOURER_OF_DESTINY);
    let s = to_upkeep_trigger(&choose(&g.s, P1, vec![devourer]));
    assert_eq!((s.turn.active_player, s.turn.number), (P1, 2));
    let s = choose(&resolve_top(&s), P1, vec![]);
    assert_eq!(exiled_owned_by(&s, P1).len(), 4);
}

#[test]
fn devourer_of_destiny_exiles_a_colored_permanent() {
    let s = holding(DEVOURER_OF_DESTINY, 7)
        .battlefield(P1, &[GRIZZLY_BEARS, SERRA_ANGEL, SOL_RING])
        .build();
    let (angel, ring) = (bf(&s, P1, &SERRA_ANGEL), bf(&s, P1, &SOL_RING));
    let s = cast_it(&s, &DEVOURER_OF_DESTINY);
    let answer = |t| {
        let action = GameAction::ChooseTargets {
            player: P0,
            targets: vec![obj(t)],
        };
        apply(&s, action, &ApplyFlags::NONE)
    };
    assert!(answer(ring).is_err(), "colorless");
    let s = resolve_top(&answer(angel).unwrap());
    exiled(&s, &SERRA_ANGEL);
}

// ----- Drownyard Lurker, Warped Tusker -----

#[test]
fn drownyard_lurker_makes_a_spawn_when_cast_or_cycled() {
    let s = holding(DROWNYARD_LURKER, 7).build();
    let s = cast_it(&s, &DROWNYARD_LURKER);
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    assert_eq!(spawns(&s, P0), 1);
    let s = resolve_top(&s);
    assert!(s.stack.is_empty(), "nothing for entering");
    assert_eq!(spawns(&s, P0), 1);

    let s = holding(DROWNYARD_LURKER, 2)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let s = cycle(&s, P0, &DROWNYARD_LURKER);
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    assert_eq!((spawns(&s, P0), hand(&s, P0)), (1, 0), "before the draw");
    assert_eq!(hand(&resolve_top(&s), P0), 1);
}

#[test]
fn warped_tusker_makes_a_spawn_when_cast_or_cycled() {
    let s = holding(WARPED_TUSKER, 7).build();
    let s = resolve_top(&cast_it(&s, &WARPED_TUSKER));
    assert_eq!(spawns(&s, P0), 1);

    let s = holding(WARPED_TUSKER, 2)
        .mana(P0, ManaType::Green, 1)
        .build();
    let s = resolve_top(&cycle(&s, P0, &WARPED_TUSKER));
    assert_eq!(spawns(&s, P0), 1);
}

// ----- Echoes of Eternity -----

/// Nulldrifter's own cast trigger triggers twice (a colorless spell you
/// control), and the spell is copied once: Echoes doesn't double itself.
/// The copy isn't cast, so it draws nothing, and becomes a token.
#[test]
fn echoes_of_eternity_doubles_a_colorless_spells_triggers_and_copies_it() {
    let s = holding(NULLDRIFTER, 7)
        .battlefield(P0, &[ECHOES_OF_ETERNITY])
        .build();
    let s = cast_it(&s, &NULLDRIFTER);
    assert_eq!(s.stack.len(), 4, "the spell, two draws, one copying");
    let s = resolve_stack(&s);
    assert_eq!(hand(&s, P0), 4);
    let drifters: Vec<bool> = s
        .permanents()
        .filter(|o| o.card.name == "Nulldrifter")
        .map(|o| o.card.is_token)
        .collect();
    assert_eq!(drifters.len(), 2);
    assert_eq!(drifters.iter().filter(|token| **token).count(), 1);
}

/// Another colorless permanent's triggers are doubled; a colored one's and
/// an opponent's aren't.
#[test]
fn echoes_of_eternity_doubles_your_other_colorless_permanents_only() {
    let attack_with = |attacker: OracleId, echoes: PlayerId| {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(echoes, &[ECHOES_OF_ETERNITY])
            .battlefield(P0, std::slice::from_ref(&attacker))
            .battlefield(P1, &[FOREST, FOREST, FOREST, FOREST])
            .build();
        attacks(&s, &attacker).stack.len()
    };
    assert_eq!(attack_with(ELDRAZI_RAVAGER, P0), 2);
    assert_eq!(attack_with(ELDRAZI_RAVAGER, P1), 1);
    assert_eq!(attack_with(HERO_OF_BLADEHOLD, P0), 2, "its own two, once");
}

/// Ruling: with two of them, each one's second ability triggers twice: four
/// copies.
#[test]
fn two_echoes_of_eternity_make_four_copies() {
    let s = holding(ORNITHOPTER, 0)
        .battlefield(P0, &[ECHOES_OF_ETERNITY, ECHOES_OF_ETERNITY])
        .build();
    let s = resolve_stack(&cast_it(&s, &ORNITHOPTER));
    let n = s
        .permanents()
        .filter(|o| o.card.name == "Ornithopter")
        .count();
    assert_eq!(n, 5);
}

/// A colored spell isn't copied.
#[test]
fn echoes_of_eternity_ignores_a_colored_spell() {
    let s = holding(GRIZZLY_BEARS, 1)
        .mana(P0, ManaType::Green, 1)
        .battlefield(P0, &[ECHOES_OF_ETERNITY])
        .build();
    assert_eq!(cast_it(&s, &GRIZZLY_BEARS).stack.len(), 1);
}

// ----- Eldrazi Ravager -----

/// "Eldrazi" is any permanent of that type, and the ability works at
/// instant speed.
#[test]
fn eldrazi_ravager_returns_by_sacrificing_two_eldrazi() {
    let s = Scenario::new()
        .step(Step::Upkeep)
        .graveyard(P0, &[ELDRAZI_RAVAGER])
        .battlefield(P0, &[ECHOES_OF_ETERNITY, NULLDRIFTER, GRIZZLY_BEARS])
        .build();
    let ravager = s.find_in_graveyard(P0, &ELDRAZI_RAVAGER).unwrap();
    let i = ability_index(&s, ravager, "Sacrifice two Eldrazi");
    let echoes = bf(&s, P0, &ECHOES_OF_ETERNITY);
    let drifter = bf(&s, P0, &NULLDRIFTER);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let with = |a, b| {
        let payment = Payment {
            additional: vec![AdditionalCost::Sacrifice(a), AdditionalCost::Sacrifice(b)],
            ..Payment::default()
        };
        activate(&s, P0, ravager, i, vec![], payment)
    };
    assert!(with(echoes, bears).is_err());
    let s = resolve_top(&with(echoes, drifter).unwrap());
    assert!(s.find_in_hand(P0, &ELDRAZI_RAVAGER).is_some());
    assert_eq!(s.permanents_controlled_by(P0), vec![bears]);
}

// ----- Glaring Fleshraker -----

/// Casting a colorless creature makes a Spawn, whose entering deals 1, and
/// so does the creature's.
#[test]
fn glaring_fleshraker_makes_spawns_and_pings() {
    let s = holding(ORNITHOPTER, 0)
        .battlefield(P0, &[GLARING_FLESHRAKER])
        .build();
    let s = resolve_top(&cast_it(&s, &ORNITHOPTER));
    assert_eq!((spawns(&s, P0), s.player(P1).life), (1, 20));
    let s = resolve_stack(&s);
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 18));
}

#[test]
fn glaring_fleshraker_ignores_itself_and_colored_creatures() {
    let s = Scenario::new()
        .hand(P0, &[GLARING_FLESHRAKER, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 4)
        .mana(P0, ManaType::Green, 1)
        .build();
    let s = resolve_top(&cast_it(&s, &GLARING_FLESHRAKER));
    let s = resolve_top(&cast_it(&s, &GRIZZLY_BEARS));
    assert!(s.stack.is_empty());
    assert_eq!((spawns(&s, P0), s.player(P1).life), (0, 20));
}

// ----- It That Heralds the End -----

#[test]
fn it_that_heralds_the_end_cuts_big_colorless_spells_and_pumps() {
    let with = |card: OracleId, mana: u32| {
        let s = holding(card.clone(), mana)
            .battlefield(P0, &[IT_THAT_HERALDS_THE_END, ORNITHOPTER, GRIZZLY_BEARS])
            .battlefield(P1, &[ORNITHOPTER])
            .build();
        (
            try_cast(&s, P0, &card, vec![], Payment::from_pool()).is_ok(),
            s,
        )
    };
    let (cheaper, s) = with(NULLDRIFTER, 6);
    assert!(cheaper);
    assert!(!with(NULLDRIFTER, 5).0);
    assert!(!with(ELDRAZI_RAVAGER, 5).0, "mana value 6");
    assert_eq!(pt(&s, bf(&s, P0, &IT_THAT_HERALDS_THE_END)), (2, 2));
    assert_eq!(pt(&s, bf(&s, P0, &ORNITHOPTER)), (1, 3));
    assert_eq!(pt(&s, bf(&s, P0, &GRIZZLY_BEARS)), (2, 2));
    assert_eq!(pt(&s, bf(&s, P1, &ORNITHOPTER)), (0, 2));
}

/// Kozilek's Command's mana value on the stack counts the X chosen.
#[test]
fn it_that_heralds_the_end_counts_x() {
    let cast_with_x = |x: u32, mana: u32| {
        let s = holding(KOZILEKS_COMMAND, mana)
            .battlefield(P0, &[IT_THAT_HERALDS_THE_END])
            .build();
        let players = vec![Target::Player(P0), Target::Player(P0)];
        cast_modes(&s, &KOZILEKS_COMMAND, x, vec![0, 1], players).is_ok()
    };
    assert!(cast_with_x(5, 6));
    assert!(!cast_with_x(4, 5));
}

// ----- Kozilek, the Broken Reality -----

fn face_down(s: &GameState, player: PlayerId) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == player && o.face_down)
        .map(|o| o.id)
        .collect()
}

/// Each target player chooses their own two; a player with one card
/// manifests that one. Kozilek's controller draws for all of them.
#[test]
fn kozilek_the_broken_reality_has_both_players_manifest() {
    let s = holding(KOZILEK_THE_BROKEN_REALITY, 9)
        .hand(P0, &[SERRA_ANGEL, LIGHTNING_BOLT, FOREST])
        .hand(P1, &[GRIZZLY_BEARS])
        .build();
    let s = cast_it(&s, &KOZILEK_THE_BROKEN_REALITY);
    let both = vec![Target::Player(P0), Target::Player(P1)];
    let s = resolve_top(&choose_targets(&s, P0, both));
    let angel = s.find_in_hand(P0, &SERRA_ANGEL).unwrap();
    let bolt = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    let s = choose(&s, P0, vec![angel, bolt]);
    let s = if s.pending.is_some() {
        choose(&s, P1, s.player(P1).hand.to_vec())
    } else {
        s
    };
    assert_eq!((face_down(&s, P0).len(), face_down(&s, P1).len()), (2, 1));
    assert_eq!(hand(&s, P0), 1 + 3);
    assert_eq!(hand(&s, P1), 0);
    // Kozilek's own +3/+2 on face-down (colorless) 2/2s, its own only.
    let s = resolve_top(&s);
    assert_eq!(pt(&s, bf(&s, P0, &KOZILEK_THE_BROKEN_REALITY)), (9, 9));
    assert_eq!(pt(&s, face_down(&s, P0)[0]), (5, 4));
    assert_eq!(pt(&s, face_down(&s, P1)[0]), (2, 2));
}

#[test]
fn kozilek_the_broken_reality_may_target_nobody() {
    let s = holding(KOZILEK_THE_BROKEN_REALITY, 9)
        .hand(P0, &[SERRA_ANGEL])
        .build();
    let s = cast_it(&s, &KOZILEK_THE_BROKEN_REALITY);
    let s = resolve_stack(&choose_targets(&s, P0, vec![]));
    assert_eq!(hand(&s, P0), 1);
    assert!(face_down(&s, P0).is_empty());
}

// ----- Kozilek's Command -----

#[test]
fn kozileks_command_makes_spawns_and_has_a_player_scry_and_draw() {
    let s = Scenario::new()
        .hand(P0, &[KOZILEKS_COMMAND])
        .mana(P0, ManaType::Colorless, 5)
        .library(P1, &[GRIZZLY_BEARS, SERRA_ANGEL, FOREST, SHOCK])
        .build();
    let targets = vec![Target::Player(P0), Target::Player(P1)];
    let s = cast_modes(&s, &KOZILEKS_COMMAND, 3, vec![0, 1], targets).unwrap();
    let s = resolve_top(&s);
    assert_eq!(spawns(&s, P0), 3);
    let Some(Decision::EffectChoice {
        player,
        choice: EffectChoice::Scry { .. },
        ..
    }) = &s.pending
    else {
        panic!("{:?}", s.pending);
    };
    assert_eq!(*player, P1);
    let bears = find_in_library(&s, P1, &GRIZZLY_BEARS).unwrap();
    let s = choose(&s, P1, vec![bears]);
    assert_eq!(hand(&s, P1), 1);
    assert_eq!(hand(&s, P0), 0);
}

/// Its mode with X targets takes them from any graveyards, and the creature
/// exiled by the mode before isn't among them.
#[test]
fn kozileks_command_exiles_a_creature_and_cards_from_graveyards() {
    let s = holding(KOZILEKS_COMMAND, 4)
        .battlefield(P1, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .graveyard(P0, &[SHOCK, FOREST])
        .graveyard(P1, &[LIGHTNING_BOLT])
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let shock = s.find_in_graveyard(P0, &SHOCK).unwrap();
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let bolt = s.find_in_graveyard(P1, &LIGHTNING_BOLT).unwrap();
    let with = |targets: &[ObjectId]| {
        let targets = targets.iter().map(|id| obj(*id)).collect();
        cast_modes(&s, &KOZILEKS_COMMAND, 2, vec![2, 3], targets)
    };
    assert!(with(&[angel, shock]).is_err(), "mana value 5");
    assert!(with(&[bears, shock, bolt, forest]).is_err(), "X is 2");
    let s = resolve_top(&with(&[bears, shock, bolt]).unwrap());
    exiled(&s, &GRIZZLY_BEARS);
    exiled(&s, &SHOCK);
    exiled(&s, &LIGHTNING_BOLT);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
}

// ----- Null Elemental Blast -----

#[test]
fn null_elemental_blast_hits_only_multicolored() {
    let s = holding(NULL_ELEMENTAL_BLAST, 1)
        .battlefield(P1, &[WATCHWOLF, GRIZZLY_BEARS])
        .build();
    let blast = |s: &GameState, mode, target| {
        let id = s.find_in_hand(P0, &NULL_ELEMENTAL_BLAST).unwrap();
        let cast = GameAction::cast(P0, id)
            .mode(Some(mode))
            .targets(vec![obj(target)])
            .payment(Payment::from_pool())
            .build();
        apply(s, cast, &ApplyFlags::NONE)
    };
    assert!(blast(&s, 1, bf(&s, P1, &GRIZZLY_BEARS)).is_err());
    let s = resolve_top(&blast(&s, 1, bf(&s, P1, &WATCHWOLF)).unwrap());
    assert!(s.find_on_battlefield(P1, &WATCHWOLF).is_none());

    let s = holding(NULL_ELEMENTAL_BLAST, 1)
        .hand(P0, &[TERMINATE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = cast(&s, P0, &TERMINATE, vec![obj(bears)], Payment::from_pool());
    let s = resolve_top(&blast(&s, 0, spell_at(&s, 0)).unwrap());
    assert!(s.stack.is_empty());
    bf(&s, P1, &GRIZZLY_BEARS);
}

// ----- Nulldrifter -----

/// Evoked, it draws as it's cast and is sacrificed as it enters.
#[test]
fn nulldrifter_evoked_draws_two_and_dies() {
    let s = holding(NULLDRIFTER, 2).mana(P0, ManaType::Blue, 1).build();
    let evoke = Payment {
        alternative: Some(AlternativeCost::Evoke),
        ..Payment::from_pool()
    };
    let s = resolve_top(&cast(&s, P0, &NULLDRIFTER, vec![], evoke));
    assert_eq!(hand(&s, P0), 2);
    let s = resolve_top(&s);
    bf(&s, P0, &NULLDRIFTER);
    let s = resolve_stack(&s);
    assert!(s.find_in_graveyard(P0, &NULLDRIFTER).is_some());
    assert_eq!(hand(&s, P0), 2);
}

// ----- Twisted Riddlekeeper -----

/// Emerged by sacrificing Craw Wurm (mana value 6): {C}{U}, the {C} not
/// reduced. An already tapped permanent gets its stun counter.
#[test]
fn twisted_riddlekeeper_emerges_and_stuns_two() {
    let emerge = |blue: u32| {
        let s = holding(TWISTED_RIDDLEKEEPER, 2 - blue)
            .mana(P0, ManaType::Blue, blue)
            .battlefield(P0, &[CRAW_WURM])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .battlefield_tapped(P1, &[SOL_RING])
            .build();
        let payment = Payment {
            alternative: Some(AlternativeCost::Emerge),
            additional: vec![AdditionalCost::Emerge(bf(&s, P0, &CRAW_WURM))],
            ..Payment::from_pool()
        };
        try_cast(&s, P0, &TWISTED_RIDDLEKEEPER, vec![], payment)
    };
    assert!(emerge(2).is_err(), "{{C}} isn't generic");
    let s = emerge(1).unwrap();
    assert!(s.find_in_graveyard(P0, &CRAW_WURM).is_some());
    let (bears, ring) = (bf(&s, P1, &GRIZZLY_BEARS), bf(&s, P1, &SOL_RING));
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(bears), obj(ring)]));
    assert!(stunned(&s, bears) && stunned(&s, ring));
}

// ----- Ulamog, the Defiler -----

/// Seven cards: four exiled. It enters with counters equal to the greatest
/// mana value in exile, whoever owns the card.
#[test]
fn ulamog_the_defiler_exiles_half_rounded_up_and_counts_exile() {
    let s = Scenario::new()
        .hand(P0, &[ULAMOG_THE_DEFILER])
        .mana(P0, ManaType::Colorless, 10)
        .exile(P0, &[GRIZZLY_BEARS])
        .library(
            P1,
            &[
                FOREST,
                CRAW_WURM,
                SHOCK,
                FOREST,
                NULLDRIFTER,
                FOREST,
                FOREST,
            ],
        )
        .build();
    let s = cast_it(&s, &ULAMOG_THE_DEFILER);
    let s = if s.pending.is_some() {
        choose_targets(&s, P0, vec![Target::Player(P1)])
    } else {
        s
    };
    let s = resolve_top(&s);
    assert_eq!(exiled_owned_by(&s, P1).len(), 4);
    assert_eq!(s.player(P1).library.len(), 3);
    let s = resolve_top(&s);
    let ulamog = bf(&s, P0, &ULAMOG_THE_DEFILER);
    assert_eq!(plus(&s, ulamog), 6);
    assert_eq!(pt(&s, ulamog), (13, 13));
}

/// Ruling: entering directly from exile, it sees itself there.
#[test]
fn ulamog_the_defiler_entering_from_exile_counts_itself() {
    let gate = CardDefinition::artifact(OracleId::new("test-gate"), "Gate", "{1}").with_ability(
        Ability::activated(
            vec![],
            vec![TargetSpec::object(ObjectFilter::card_in_exile())],
            Effect::put_onto_battlefield(Objects::Target(0)),
        ),
    );
    let s = Scenario::new()
        .permanent(P0, gate)
        .exile(P0, &[ULAMOG_THE_DEFILER])
        .build();
    let gate = s.find_on_battlefield_named(P0, "Gate").unwrap();
    let card = exiled(&s, &ULAMOG_THE_DEFILER);
    let s = activate(&s, P0, gate, 0, vec![obj(card)], Payment::default()).unwrap();
    let s = resolve_top(&s);
    assert_eq!(plus(&s, bf(&s, P0, &ULAMOG_THE_DEFILER)), 10);
}

/// Annihilator X counts the counters as it resolves.
#[test]
fn ulamog_the_defiler_annihilates_by_its_counters() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ULAMOG_THE_DEFILER])
        .counters(P0, &ULAMOG_THE_DEFILER, CounterKind::PlusOnePlusOne, 2)
        .battlefield(P1, &[FOREST, FOREST, FOREST])
        .build();
    let s = resolve_top(&attacks(&s, &ULAMOG_THE_DEFILER));
    let forests = s.permanents_controlled_by(P1);
    let s = choose(&s, P1, forests[..2].to_vec());
    assert_eq!(s.permanents_controlled_by(P1).len(), 1);
}

/// Ward: two permanents or the spell is countered; one isn't enough.
#[test]
fn ulamog_the_defiler_has_ward_sacrifice_two_permanents() {
    let doomed = |lands: &[OracleId]| {
        let s = Scenario::new()
            .active_player(P1)
            .battlefield(P0, &[ULAMOG_THE_DEFILER])
            .battlefield(P1, lands)
            .hand(P1, &[DOOM_BLADE])
            .mana(P1, ManaType::Black, 2)
            .build();
        let ulamog = bf(&s, P0, &ULAMOG_THE_DEFILER);
        resolve_top(&cast(
            &s,
            P1,
            &DOOM_BLADE,
            vec![obj(ulamog)],
            Payment::from_pool(),
        ))
    };
    let s = doomed(&[FOREST]);
    assert!(s.pending.is_none() && s.stack.is_empty(), "countered");
    let s = doomed(&[FOREST, FOREST, FOREST]);
    let forests = s.permanents_controlled_by(P1);
    let s = resolve_stack(&choose(&s, P1, forests[..2].to_vec()));
    assert!(s.find_on_battlefield(P0, &ULAMOG_THE_DEFILER).is_none());
}

// ----- Wastescape Battlemage -----

/// Each ability triggers for its own kicker, as the spell is cast.
#[test]
fn wastescape_battlemage_does_what_it_was_kicked_with() {
    let kicked_with = |kicks: &[usize]| {
        let s = holding(WASTESCAPE_BATTLEMAGE, 3)
            .mana(P0, ManaType::Green, 1)
            .mana(P0, ManaType::Blue, 1)
            .battlefield(P0, &[SOL_RING, ORNITHOPTER])
            .battlefield(P1, &[GRIZZLY_BEARS, SOL_RING])
            .build();
        let kicks = kicks.iter().map(|k| AdditionalCost::KickerAt(*k)).collect();
        cast_paying(&s, &WASTESCAPE_BATTLEMAGE, kicks)
    };
    let finish = |mut s: GameState| {
        while matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
            let ring = bf(&s, P1, &SOL_RING);
            let bears = bf(&s, P1, &GRIZZLY_BEARS);
            let give = |t| GameAction::ChooseTargets {
                player: P0,
                targets: vec![obj(t)],
            };
            s = apply(&s, give(ring), &ApplyFlags::NONE)
                .or_else(|_| apply(&s, give(bears), &ApplyFlags::NONE))
                .unwrap();
        }
        let s = resolve_stack(&s);
        (
            s.find_on_battlefield(P1, &SOL_RING).is_some(),
            s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some(),
        )
    };
    assert_eq!(finish(kicked_with(&[])), (true, true));
    assert_eq!(finish(kicked_with(&[0])), (false, true));
    assert_eq!(finish(kicked_with(&[1])), (true, false));
    assert_eq!(finish(kicked_with(&[0, 1])), (false, false));
}

// ----- Corrupted Shapeshifter -----

#[test]
fn corrupted_shapeshifter_enters_as_one_of_three() {
    for (i, size, keyword) in [
        (0, (3, 3), Keyword::Flying),
        (1, (2, 5), Keyword::Vigilance),
        (2, (0, 12), Keyword::Defender),
    ] {
        let s = holding(CORRUPTED_SHAPESHIFTER, 3)
            .mana(P0, ManaType::Blue, 1)
            .build();
        let s = resolve_top(&cast_it(&s, &CORRUPTED_SHAPESHIFTER));
        let s = option(&s, P0, i);
        let it = bf(&s, P0, &CORRUPTED_SHAPESHIFTER);
        assert_eq!(pt(&s, it), size);
        for k in [Keyword::Flying, Keyword::Vigilance, Keyword::Defender] {
            assert_eq!(s.has_keyword(it, k), k == keyword);
        }
        assert!(s.characteristics(it).unwrap().colors.is_empty());
    }
}

// ----- Depth Defiler -----

fn depth_defiler(kick: bool, creatures: &[OracleId]) -> GameState {
    let s = holding(DEPTH_DEFILER, 4)
        .mana(P0, ManaType::Blue, 2)
        .battlefield(P1, creatures)
        .build();
    let kicks = if kick {
        vec![AdditionalCost::Kicker { times: 1 }]
    } else {
        vec![]
    };
    cast_paying(&s, &DEPTH_DEFILER, kicks)
}

#[test]
fn depth_defiler_unkicked_does_one() {
    let s = depth_defiler(false, &[GRIZZLY_BEARS]);
    assert!(matches!(s.pending, Some(Decision::TriggerMode { .. })));
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = option(&s, P0, 0);
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(bears)]));
    assert_eq!((hand(&s, P0), hand(&s, P1)), (0, 1));

    let s = option(&depth_defiler(false, &[GRIZZLY_BEARS]), P0, 1);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P0)]));
    assert_eq!(hand(&s, P0), 2);
    let discarded = s.player(P0).hand[0];
    let s = choose(&s, P0, vec![discarded]);
    assert_eq!((hand(&s, P0), s.player(P0).graveyard.len()), (1, 1));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

/// Kicked, it does both, in the order written.
#[test]
fn depth_defiler_kicked_does_both() {
    let mut s = depth_defiler(true, &[GRIZZLY_BEARS]);
    while let Some(Decision::TriggerMode { available, .. }) = s.pending.clone() {
        s = option(&s, P0, available[0]);
    }
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = choose_targets(&s, P0, vec![obj(bears), Target::Player(P1)]);
    let s = resolve_top(&s);
    assert_eq!(hand(&s, P1), 3, "Bears and two cards, one to discard");
    let bears = s.find_in_hand(P1, &GRIZZLY_BEARS).unwrap();
    let s = choose(&s, P1, vec![bears]);
    assert_eq!(hand(&s, P1), 2);
}

// ----- Emrakul's Messenger -----

#[test]
fn emrakuls_messenger_makes_a_spawn_on_the_second_draw() {
    let s = holding(UNFATHOMABLE_TRUTHS, 4)
        .mana(P0, ManaType::Blue, 1)
        .battlefield(P0, &[EMRAKULS_MESSENGER])
        .build();
    let s = resolve_top(&cast_it(&s, &UNFATHOMABLE_TRUTHS));
    assert_eq!((hand(&s, P0), spawns(&s, P0)), (3, 1));
    assert_eq!(s.stack.len(), 1, "once, for the second");
    assert_eq!(spawns(&resolve_stack(&s), P0), 2);
}

// ----- Hope-Ender Coatl -----

#[test]
fn hope_ender_coatl_counters_unless_one_is_paid() {
    let countering = |spare: u32| {
        let s = Scenario::new()
            .active_player(P1)
            .hand(P1, &[GRIZZLY_BEARS])
            .mana(P1, ManaType::Green, 2 + spare)
            .hand(P0, &[HOPE_ENDER_COATL])
            .mana(P0, ManaType::Blue, 3)
            .build();
        let s = cast(&s, P1, &GRIZZLY_BEARS, vec![], Payment::from_pool());
        let s = act(&s, GameAction::pass(P1));
        let bears = spell_at(&s, 0);
        let s = cast_it(&s, &HOPE_ENDER_COATL);
        let s = if s.pending.is_some() {
            choose_targets(&s, P0, vec![obj(bears)])
        } else {
            s
        };
        resolve_top(&s)
    };
    let s = countering(1);
    let paid = resolve_stack(&pay(&s, P1, Some(Payment::from_pool())));
    bf(&paid, P1, &GRIZZLY_BEARS);
    bf(&paid, P0, &HOPE_ENDER_COATL);
    let declined = pay(&s, P1, None);
    assert!(declined.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
}

// ----- Kozilek's Unsealing -----

#[test]
fn kozileks_unsealing_counts_the_creature_spells_mana_value() {
    let casting = |card: OracleId, cost: &str| {
        let s = pool_for(holding(card.clone(), 0), P0, cost)
            .battlefield(P0, &[KOZILEKS_UNSEALING])
            .build();
        let s = cast_it(&s, &card);
        let triggers = s.stack.len() - 1;
        let s = if triggers > 0 { resolve_top(&s) } else { s };
        (triggers, spawns(&s, P0), hand(&s, P0))
    };
    assert_eq!(casting(GRIZZLY_BEARS, "{1}{G}"), (0, 0, 0));
    assert_eq!(casting(HILL_GIANT, "{3}{R}"), (1, 2, 0));
    assert_eq!(casting(CRAW_WURM, "{4}{G}{G}"), (1, 2, 0));
    assert_eq!(casting(SIEGE_WURM, "{5}{G}{G}"), (1, 0, 3));
    assert_eq!(casting(UNFATHOMABLE_TRUTHS, "{4}{U}"), (0, 0, 0));
}

// ----- Petrifying Meddler -----

#[test]
fn petrifying_meddler_stuns_up_to_one() {
    let cast_meddler = || {
        let s = holding(PETRIFYING_MEDDLER, 4)
            .mana(P0, ManaType::Blue, 1)
            .battlefield(P1, &[GRIZZLY_BEARS])
            .build();
        cast_it(&s, &PETRIFYING_MEDDLER)
    };
    let s = cast_meddler();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(bears)]));
    assert!(stunned(&s, bears));
    let s = resolve_stack(&choose_targets(&cast_meddler(), P0, vec![Target::Unchosen]));
    assert!(!s.object(bf(&s, P1, &GRIZZLY_BEARS)).unwrap().tapped);
}

// ----- Ugin's Binding -----

/// Nulldrifter cast with the Binding in the graveyard: its trigger is
/// waiting for "you may" with nothing else left above the spell.
fn binding_triggered() -> GameState {
    let s = holding(NULLDRIFTER, 7)
        .graveyard(P0, &[UGINS_BINDING])
        .battlefield(P0, &[SERRA_ANGEL])
        .battlefield(P1, &[GRIZZLY_BEARS, SOL_RING, FOREST])
        .battlefield(P1, &[TORMODS_CRYPT])
        .build();
    let s = cast_it(&s, &NULLDRIFTER);
    assert_eq!(s.stack.len(), 3);
    s
}

/// Resolves P0's triggers down to the Binding's choice.
fn to_optional(s: &GameState) -> GameState {
    let mut s = s.clone();
    while s.pending.is_none() && s.stack.len() > 1 {
        s = resolve_top(&s);
    }
    s
}

#[test]
fn ugins_binding_exiled_from_the_graveyard_returns_everything() {
    let s = to_optional(&binding_triggered());
    let s = option(&s, P0, 1);
    exiled(&s, &UGINS_BINDING);
    assert!(
        s.find_on_battlefield(P1, &SOL_RING).is_some(),
        "when you do"
    );
    let s = resolve_stack(&s);
    assert_eq!(hand(&s, P1), 3);
    bf(&s, P1, &FOREST);
    bf(&s, P0, &SERRA_ANGEL);
}

#[test]
fn ugins_binding_does_nothing_declined_or_gone() {
    let s = to_optional(&binding_triggered());
    let s = resolve_stack(&option(&s, P0, 0));
    assert!(s.find_in_graveyard(P0, &UGINS_BINDING).is_some());
    assert_eq!(hand(&s, P1), 0);

    // Tormod's Crypt in response: there's nothing to exile, so no "when
    // you do".
    let s = act(&binding_triggered(), GameAction::pass(P0));
    let crypt = bf(&s, P1, &TORMODS_CRYPT);
    let i = s
        .characteristics(crypt)
        .unwrap()
        .abilities
        .iter()
        .position(|a| matches!(a, Ability::Activated(_)))
        .unwrap();
    let s = activate(
        &s,
        P1,
        crypt,
        i,
        vec![Target::Player(P0)],
        sacrificing(crypt),
    )
    .or_else(|_| {
        activate(
            &s,
            P1,
            crypt,
            i,
            vec![Target::Player(P0)],
            Payment::default(),
        )
    })
    .unwrap();
    let s = to_optional(&s);
    let s = if s.pending.is_some() {
        option(&s, P0, 1)
    } else {
        s
    };
    let s = resolve_stack(&s);
    assert_eq!(hand(&s, P1), 0);
}

/// A colored spell, or a small one, doesn't trigger it.
#[test]
fn ugins_binding_needs_a_colorless_seven() {
    for (card, cost) in [(SIEGE_WURM, "{5}{G}{G}"), (ELDRAZI_RAVAGER, "{6}")] {
        let s = pool_for(holding(card.clone(), 0), P0, cost)
            .graveyard(P0, &[UGINS_BINDING])
            .build();
        assert_eq!(cast_it(&s, &card).stack.len(), 1);
    }
}

/// Herigast emerges, trades an empty hand for three cards, and gives
/// creature spells emerge for their mana cost, for which it can be the
/// creature sacrificed.
#[test]
fn herigast_emerges_and_gives_emerge() {
    let emerge = |creature: ObjectId, instance: usize| Payment {
        alternative: Some(AlternativeCost::Emerge),
        alternative_instance: Some(instance),
        additional: vec![AdditionalCost::Emerge(creature)],
        ..Payment::from_pool()
    };
    let s = Scenario::new()
        .hand(P0, &[HERIGAST_ERUPTING_NULLKITE])
        .battlefield(P0, &[HILL_GIANT])
        .library(P0, &[SERRA_ANGEL, SHOCK, TWISTED_RIDDLEKEEPER])
        .mana(P0, ManaType::Red, 4)
        .build();
    let giant = bf(&s, P0, &HILL_GIANT);
    let s = cast(
        &s,
        P0,
        &HERIGAST_ERUPTING_NULLKITE,
        vec![],
        emerge(giant, 0),
    );
    assert_eq!(s.player(P0).mana_pool.total(), 0, "{{6}}{{R}}{{R}} less 4");
    let s = resolve_stack(&option(&to_optional(&s), P0, 1));
    assert_eq!(hand(&s, P0), 3);
    let herigast = bf(&s, P0, &HERIGAST_ERUPTING_NULLKITE);
    assert!(s.has_keyword(herigast, Keyword::Flying));

    let s = Scenario::new()
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Blue, 2)
        .add_to(&s);
    let angel = cast(&s, P0, &SERRA_ANGEL, vec![], emerge(herigast, 0));
    assert_eq!(angel.player(P0).mana_pool.total(), 2, "{{W}}{{W}}");
    assert!(
        angel
            .find_on_battlefield(P0, &HERIGAST_ERUPTING_NULLKITE)
            .is_none()
    );
    // A creature spell with emerge of its own has both.
    let keeper = s.find_in_hand(P0, &TWISTED_RIDDLEKEEPER).unwrap();
    let costs = queries::cast_info(&s, keeper, false).unwrap().keyword_costs;
    let emerges = costs
        .iter()
        .filter(|k| k.alternative == AlternativeCost::Emerge);
    assert_eq!(emerges.count(), 2);
    let face = vec![Target::Player(P1)];
    assert!(try_cast(&s, P0, &SHOCK, face, emerge(herigast, 0)).is_err());
}
// ----- Emrakul, the World Anew -----

#[test]
fn emrakul_the_world_anew_takes_a_players_creatures_for_good() {
    let s = holding(EMRAKUL_THE_WORLD_ANEW, 12)
        .battlefield(P1, &[GRIZZLY_BEARS, SERRA_ANGEL, FOREST])
        .build();
    let s = cast_it(&s, &EMRAKUL_THE_WORLD_ANEW);
    let s = resolve_stack(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!(s.permanents_controlled_by(P1).len(), 1);
    bf(&s, P0, &GRIZZLY_BEARS);
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Upkeep);
    bf(&s, P0, &SERRA_ANGEL);
}

/// Protection from every spell, and from a permanent only in the turn it
/// was cast (Flametongue Kavu's trigger), not from one put there otherwise.
#[test]
fn emrakul_the_world_anew_is_protected_from_what_was_cast_this_turn() {
    let kavu_targets_emrakul = |s: &GameState| {
        let emrakul = bf(s, P0, &EMRAKUL_THE_WORLD_ANEW);
        let Some(Decision::TriggerTargets { .. }) = &s.pending else {
            panic!("{:?}", s.pending);
        };
        let action = GameAction::ChooseTargets {
            player: P1,
            targets: vec![obj(emrakul)],
        };
        apply(s, action, &ApplyFlags::NONE).is_ok()
    };
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[EMRAKUL_THE_WORLD_ANEW, SERRA_ANGEL])
        .graveyard(P1, &[FLAMETONGUE_KAVU])
        .hand(P1, &[KOZILEKS_COMMAND, FLAMETONGUE_KAVU, REANIMATE])
        .mana(P1, ManaType::Colorless, 14)
        .mana(P1, ManaType::Red, 1)
        .build();
    let emrakul = bf(&s, P0, &EMRAKUL_THE_WORLD_ANEW);
    let command = s.find_in_hand(P1, &KOZILEKS_COMMAND).unwrap();
    let spell = GameAction::cast(P1, command)
        .modes(vec![2, 3])
        .x(12)
        .targets(vec![obj(emrakul)])
        .payment(Payment::from_pool())
        .build();
    assert!(
        apply(&s, spell, &ApplyFlags::NONE).is_err(),
        "a colorless spell too"
    );
    let cast_kavu = resolve_top(&cast(
        &s,
        P1,
        &FLAMETONGUE_KAVU,
        vec![],
        Payment::from_pool(),
    ));
    assert!(!kavu_targets_emrakul(&cast_kavu));

    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[EMRAKUL_THE_WORLD_ANEW, SERRA_ANGEL])
        .graveyard(P1, &[FLAMETONGUE_KAVU])
        .hand(P1, &[REANIMATE])
        .mana(P1, ManaType::Black, 1)
        .build();
    let kavu = s.find_in_graveyard(P1, &FLAMETONGUE_KAVU).unwrap();
    let s = resolve_top(&cast(
        &s,
        P1,
        &REANIMATE,
        vec![obj(kavu)],
        Payment::from_pool(),
    ));
    assert!(kavu_targets_emrakul(&s));
}

/// A creature cast this turn can't block it; one that was there can.
#[test]
fn emrakul_the_world_anew_takes_damage_from_last_turns_creatures() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[EMRAKUL_THE_WORLD_ANEW])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let emrakul = bf(&s, P0, &EMRAKUL_THE_WORLD_ANEW);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = to_declare_blockers(&attacks(&s, &EMRAKUL_THE_WORLD_ANEW));
    let s = block(&s, P1, angel, emrakul);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.object(emrakul).unwrap().damage, 4);
}

/// The source of a spell's own cast trigger is a spell; that of a "when
/// this dies" trigger is the permanent as it last existed (rule 603.10a),
/// here one cast this turn.
#[test]
fn emrakul_the_world_anew_is_protected_from_a_spells_own_trigger() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[EMRAKUL_THE_WORLD_ANEW])
        .hand(P1, &[PETRIFYING_MEDDLER])
        .mana(P1, ManaType::Blue, 5)
        .build();
    let emrakul = bf(&s, P0, &EMRAKUL_THE_WORLD_ANEW);
    let s = cast(&s, P1, &PETRIFYING_MEDDLER, vec![], Payment::from_pool());
    if s.pending.is_some() {
        let targets = vec![obj(emrakul)];
        let action = GameAction::ChooseTargets {
            player: P1,
            targets,
        };
        assert!(apply(&s, action, &ApplyFlags::NONE).is_err());
    }
}

#[test]
fn emrakul_the_world_anew_is_protected_from_a_dead_permanent_cast_this_turn() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[EMRAKUL_THE_WORLD_ANEW, SERRA_ANGEL])
        .hand(P1, &[FESTERING_GOBLIN, SHOCK])
        .mana(P1, ManaType::Black, 1)
        .mana(P1, ManaType::Red, 1)
        .build();
    let emrakul = bf(&s, P0, &EMRAKUL_THE_WORLD_ANEW);
    let s = resolve_top(&cast(
        &s,
        P1,
        &FESTERING_GOBLIN,
        vec![],
        Payment::from_pool(),
    ));
    let goblin = bf(&s, P1, &FESTERING_GOBLIN);
    let s = resolve_top(&cast(
        &s,
        P1,
        &SHOCK,
        vec![obj(goblin)],
        Payment::from_pool(),
    ));
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    let action = GameAction::ChooseTargets {
        player: P1,
        targets: vec![obj(emrakul)],
    };
    assert!(apply(&s, action, &ApplyFlags::NONE).is_err());
}

/// The sacrifice is of what its controller has as the trigger resolves; it
/// was exiled by an ability (protection from spells).
#[test]
fn emrakul_the_world_anew_costs_its_controller_everything_when_it_leaves() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[EMRAKUL_THE_WORLD_ANEW, GRIZZLY_BEARS, ORNITHOPTER, FOREST],
        )
        .battlefield(P1, &[SERRA_ANGEL])
        .permanent(
            P0,
            CardDefinition::artifact(OracleId::new("test-bouncer"), "Bouncer", "{1}").with_ability(
                Ability::activated(
                    vec![],
                    vec![TargetSpec::creature()],
                    Effect::ReturnToHand(Objects::Target(0)),
                ),
            ),
        )
        .build();
    let emrakul = bf(&s, P0, &EMRAKUL_THE_WORLD_ANEW);
    let bouncer = s.find_on_battlefield_named(P0, "Bouncer").unwrap();
    let s = activate(&s, P0, bouncer, 0, vec![obj(emrakul)], Payment::default()).unwrap();
    let s = resolve_stack(&s);
    assert!(s.find_in_hand(P0, &EMRAKUL_THE_WORLD_ANEW).is_some());
    assert_eq!(s.permanents_controlled_by(P0).len(), 2);
    bf(&s, P1, &SERRA_ANGEL);
}

/// Madness costs six colorless mana: colored mana won't do. The cast
/// trigger comes with it.
#[test]
fn emrakul_the_world_anew_can_be_cast_for_madness() {
    let discarded = |kind: ManaType| {
        let s = Scenario::new()
            .permanent(P0, discarder())
            .hand(P0, &[EMRAKUL_THE_WORLD_ANEW])
            .battlefield(P1, &[SERRA_ANGEL])
            .mana(P0, kind, 1)
            .mana(P0, ManaType::Colorless, 5)
            .build();
        let card = s.find_in_hand(P0, &EMRAKUL_THE_WORLD_ANEW).unwrap();
        let s = discard_for_life(&s, card);
        let card = exiled(&s, &EMRAKUL_THE_WORLD_ANEW);
        let payment = Payment {
            alternative: Some(AlternativeCost::Madness),
            ..Payment::from_pool()
        };
        cast_from(&s, P0, card, vec![], payment)
    };
    assert!(discarded(ManaType::Blue).is_err());
    let s = discarded(ManaType::Colorless).unwrap();
    let s = resolve_stack(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    bf(&s, P0, &EMRAKUL_THE_WORLD_ANEW);
    bf(&s, P0, &SERRA_ANGEL);
}

fn spawn_tokens(s: &GameState, player: PlayerId) -> Vec<ObjectId> {
    s.battlefield
        .iter()
        .copied()
        .filter(|id| {
            s.object(*id).unwrap().controller == player
                && s.characteristics(*id).unwrap().has_subtype("Spawn")
        })
        .collect()
}

fn tapped(s: &GameState, id: ObjectId) -> bool {
    s.object(id).unwrap().tapped
}

fn pool(s: &GameState, player: PlayerId, mana: ManaType) -> u32 {
    s.player(player).mana_pool.get(mana)
}

/// The index of the permanent's nth mana ability.
fn mana_ability_at(s: &GameState, source: ObjectId, nth: usize) -> usize {
    s.abilities_of(source)
        .iter()
        .enumerate()
        .filter(|(_, a)| matches!(a, Ability::Activated(a) if a.mana_ability))
        .nth(nth)
        .unwrap()
        .0
}

fn kicked_from_pool() -> Payment {
    Payment {
        additional: vec![AdditionalCost::Kicker { times: 1 }],
        ..Payment::from_pool()
    }
}

/// Sacrifices the Spawn for {C}.
fn crack(s: &GameState, spawn: ObjectId) -> GameState {
    let i = mana_ability_at(s, spawn, 0);
    let player = s.object(spawn).unwrap().controller;
    activate(s, player, spawn, i, vec![], Payment::default()).unwrap()
}

/// `spell` cast from P0's hand at `target`, paid from the pool, and resolved.
fn cast_at(s: &GameState, spell: &OracleId, target: ObjectId) -> GameState {
    resolve_top(&cast(
        s,
        P0,
        spell,
        vec![Target::Object(target)],
        Payment::from_pool(),
    ))
}

/// Eldrazi Linebreaker counts every Eldrazi you control, itself included,
/// and the opponent's not; X is fixed as the ability resolves.
#[test]
fn eldrazi_linebreaker_hastes_and_pumps_by_your_eldrazi() {
    let s = Scenario::new()
        .battlefield(P0, &[ELDRAZI_LINEBREAKER, IDOL_OF_FALSE_GODS, BEAR_CUB])
        .battlefield(P1, &[PATHRAZER_OF_ULAMOG])
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    // The Idol is an Eldrazi, though not a creature.
    assert_eq!(pt(&s, bear), (4, 2));
    assert!(s.has_keyword(bear, Keyword::Haste));
    let breaker = bf(&s, P0, &ELDRAZI_LINEBREAKER);
    assert!(s.characteristics(breaker).unwrap().colors.is_empty());
}

/// Fanged Flames exiles what would die, planeswalkers included.
#[test]
fn fanged_flames_exiles_what_it_kills() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL, MIND_STONE])
        .hand(P0, &[FANGED_FLAMES])
        .mana(P0, ManaType::Red, 2)
        .build();
    let stone = bf(&s, P1, &MIND_STONE);
    assert!(
        try_cast(
            &s,
            P0,
            &FANGED_FLAMES,
            vec![Target::Object(stone)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = cast_at(&s, &FANGED_FLAMES, bf(&s, P1, &SERRA_ANGEL));
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_none());
    assert_eq!(exiled_owned_by(&s, P1).len(), 1);
}

/// Frogmyr Enforcer: affinity applies to its cost either way it's cast.
#[test]
fn frogmyr_enforcer_has_affinity_prototyped_or_not() {
    let artifacts = [MIND_STONE, ORNITHOPTER, DARKSTEEL_CITADEL];
    let s = Scenario::new()
        .battlefield(P0, &artifacts)
        .hand(P0, &[FROGMYR_ENFORCER])
        .mana(P0, ManaType::Red, 1)
        .build();
    let id = s.find_in_hand(P0, &FROGMYR_ENFORCER).unwrap();
    // {7} less three is {4}: one mana isn't enough.
    assert!(cast_from(&s, P0, id, vec![], Payment::from_pool()).is_err());
    // {3}{R} less three is {R}.
    let s = resolve_top(&act(&s, GameAction::cast(P0, id).prototyped().build()));
    let frog = bf(&s, P0, &FROGMYR_ENFORCER);
    assert_eq!(pt(&s, frog), (2, 2));
    assert_eq!(s.characteristics(frog).unwrap().colors.len(), 1);

    let s = Scenario::new()
        .battlefield(P0, &artifacts)
        .hand(P0, &[FROGMYR_ENFORCER])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FROGMYR_ENFORCER,
        vec![],
        Payment::from_pool(),
    ));
    let frog = bf(&s, P0, &FROGMYR_ENFORCER);
    assert_eq!(pt(&s, frog), (4, 4));
    assert!(s.characteristics(frog).unwrap().colors.is_empty());
}

/// Ghostfire Slice costs {R} only while an opponent has a multicolored
/// permanent: yours, or their one-colour ones, don't count.
#[test]
fn ghostfire_slice_is_cheaper_against_multicolored_permanents() {
    let slice = |yours: &OracleId, theirs: &OracleId| {
        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(yours))
            .battlefield(P1, std::slice::from_ref(theirs))
            .hand(P0, &[GHOSTFIRE_SLICE])
            .mana(P0, ManaType::Red, 1)
            .build();
        try_cast(
            &s,
            P0,
            &GHOSTFIRE_SLICE,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
    };
    assert!(slice(&WATCHWOLF, &BEAR_CUB).is_err());
    let s = resolve_top(&slice(&BEAR_CUB, &WATCHWOLF).unwrap());
    assert_eq!(s.player(P1).life, 16);
}

/// Skittering Precursor sees nontoken permanents sacrificed, not tokens,
/// and not what the opponent sacrifices.
#[test]
fn skittering_precursor_makes_a_spawn_for_a_nontoken_sacrifice() {
    let s = Scenario::new()
        .battlefield(P0, &[SKITTERING_PRECURSOR, MIND_STONE])
        .mana(P0, ManaType::Colorless, 1)
        .unknown_library(P0, 2)
        .build();
    let s = use_ability(&s, P0, &MIND_STONE, "Draw a card", vec![]).unwrap();
    assert_eq!(s.stack.len(), 2, "the draw, and the trigger above it");
    let s = resolve_stack(&s);
    let made = spawn_tokens(&s, P0);
    assert_eq!(made.len(), 1);
    let s = crack(&s, made[0]);
    assert!(s.stack.is_empty(), "a token was sacrificed");
    assert!(spawn_tokens(&s, P0).is_empty());

    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[SKITTERING_PRECURSOR])
        .battlefield(P1, &[MIND_STONE])
        .mana(P1, ManaType::Colorless, 1)
        .unknown_library(P1, 2)
        .build();
    let s = use_ability(&s, P1, &MIND_STONE, "Draw a card", vec![]).unwrap();
    assert_eq!(s.stack.len(), 1);
}

/// Spawn-Gang Commander's tokens come as it's cast, even if it's countered,
/// and any Eldrazi pays for its ability, itself included.
#[test]
fn spawn_gang_commander_makes_three_spawns_and_throws_eldrazi() {
    let s = Scenario::new()
        .hand(P0, &[SPAWN_GANG_COMMANDER])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Red, 5)
        .hand(P1, &[COUNTERSPELL])
        .mana(P1, ManaType::Blue, 2)
        .build();
    let s = cast(&s, P0, &SPAWN_GANG_COMMANDER, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 2);
    // Countered in response, the trigger still resolves.
    let spell = spell_at(&s, 0);
    let countered = act(&s, GameAction::pass(P0));
    let countered = resolve_stack(&cast(
        &countered,
        P1,
        &COUNTERSPELL,
        vec![Target::Object(spell)],
        Payment::from_pool(),
    ));
    assert!(
        countered
            .find_on_battlefield(P0, &SPAWN_GANG_COMMANDER)
            .is_none()
    );
    assert_eq!(spawn_tokens(&countered, P0).len(), 3);

    let s = resolve_top(&s);
    assert_eq!(spawn_tokens(&s, P0).len(), 3, "before the spell resolves");
    let s = resolve_top(&s);
    let commander = bf(&s, P0, &SPAWN_GANG_COMMANDER);
    let made = spawn_tokens(&s, P0);
    let s = crack(&crack(&s, made[0]), made[1]);
    let i = ability_index(&s, commander, "Sacrifice an Eldrazi");
    let throw = |what: ObjectId| {
        activate(
            &s,
            P0,
            commander,
            i,
            vec![Target::Player(P1)],
            sacrificing(what),
        )
    };
    assert!(throw(bf(&s, P0, &BEAR_CUB)).is_err());
    assert!(throw(commander).is_ok());
    let s = resolve_top(&throw(made[2]).unwrap());
    assert_eq!(s.player(P1).life, 18);
}

/// Voidpouncer kicked: 5/3 with haste and a trample counter; otherwise a
/// plain 3/1.
#[test]
fn voidpouncer_kicked_enters_with_counters_and_haste() {
    let s = Scenario::new()
        .hand(P0, &[VOIDPOUNCER])
        .mana(P0, ManaType::Colorless, 3)
        .mana(P0, ManaType::Red, 2)
        .build();
    let big = resolve_top(&cast(&s, P0, &VOIDPOUNCER, vec![], kicked_from_pool()));
    let id = bf(&big, P0, &VOIDPOUNCER);
    assert_eq!(pt(&big, id), (5, 3));
    assert_eq!(plus(&big, id), 2);
    assert_eq!(
        big.object(id)
            .unwrap()
            .counter(&CounterKind::Named("trample".into())),
        1
    );
    assert!(big.has_keyword(id, Keyword::Haste) && big.has_keyword(id, Keyword::Trample));
    let small = resolve_top(&cast(&s, P0, &VOIDPOUNCER, vec![], Payment::from_pool()));
    let id = bf(&small, P0, &VOIDPOUNCER);
    assert_eq!(pt(&small, id), (3, 1));
    assert!(!small.has_keyword(id, Keyword::Haste) && !small.has_keyword(id, Keyword::Trample));
}

/// Basking Broodscale adapts once, and its token is optional; adapting with
/// a counter on it puts none.
#[test]
fn basking_broodscale_adapts_for_a_spawn() {
    let s = Scenario::new()
        .battlefield(P0, &[BASKING_BROODSCALE])
        .mana(P0, ManaType::Green, 4)
        .build();
    let id = bf(&s, P0, &BASKING_BROODSCALE);
    let s = resolve_top(&use_ability(&s, P0, &BASKING_BROODSCALE, "Adapt", vec![]).unwrap());
    assert_eq!(plus(&s, id), 1);
    let asked = resolve_top(&s);
    assert!(spawn_tokens(&option(&asked, P0, 0), P0).is_empty());
    let s = option(&asked, P0, 1);
    assert_eq!(spawn_tokens(&s, P0).len(), 1);
    let s = resolve_top(&use_ability(&s, P0, &BASKING_BROODSCALE, "Adapt", vec![]).unwrap());
    assert_eq!(plus(&s, id), 1);
    assert!(s.stack.is_empty());
}

/// Eldrazi Repurposer makes a Spawn as it's cast and one as it dies.
#[test]
fn eldrazi_repurposer_makes_a_spawn_cast_and_dying() {
    let s = Scenario::new()
        .hand(P0, &[ELDRAZI_REPURPOSER, MURDER])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ELDRAZI_REPURPOSER,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(spawn_tokens(&s, P0).len(), 1);
    let s = resolve_top(&s);
    assert!(s.stack.is_empty(), "entering makes none");
    let s = Scenario::new().mana(P0, ManaType::Black, 3).add_to(&s);
    let s = cast_at(&s, &MURDER, bf(&s, P0, &ELDRAZI_REPURPOSER));
    assert_eq!(spawn_tokens(&resolve_top(&s), P0).len(), 2);
}

/// Path of Annihilation: two Spawn, Eldrazi (noncreature ones too) tap for
/// any colour, and 4 life for a creature spell of mana value 7 or more.
#[test]
fn path_of_annihilation_gives_eldrazi_mana_and_life_for_big_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[IDOL_OF_FALSE_GODS, BEAR_CUB])
        .hand(P0, &[PATH_OF_ANNIHILATION, PATHRAZER_OF_ULAMOG, HILL_GIANT])
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = resolve_stack(&cast(
        &s,
        P0,
        &PATH_OF_ANNIHILATION,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(spawn_tokens(&s, P0).len(), 2);
    let idol = bf(&s, P0, &IDOL_OF_FALSE_GODS);
    let i = mana_ability_at(&s, idol, 0);
    let s = activate_for_mana(&s, P0, idol, i, Payment::default(), ManaType::Blue).unwrap();
    assert_eq!(pool(&s, P0, ManaType::Blue), 1);
    let bear = bf(&s, P0, &BEAR_CUB);
    assert!(s.abilities_of(bear).is_empty());
    let s = Scenario::new().mana(P0, ManaType::Red, 15).add_to(&s);
    let s = cast(&s, P0, &HILL_GIANT, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let s = cast(&s, P0, &PATHRAZER_OF_ULAMOG, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 2);
    assert_eq!(resolve_top(&s).player(P0).life, 24);
}

/// Propagator Drone's tokens evolve for bigger creatures, the Drone itself
/// included; nontoken creatures don't, nor for one no bigger.
#[test]
fn propagator_drone_gives_your_creature_tokens_evolve() {
    let s = Scenario::new()
        .battlefield(P0, &[IDOL_OF_FALSE_GODS, MEMNITE])
        .hand(P0, &[PROPAGATOR_DRONE])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_top(&use_ability(&s, P0, &IDOL_OF_FALSE_GODS, "Create", vec![]).unwrap());
    let first = spawn_tokens(&s, P0)[0];
    let s = Scenario::new().mana(P0, ManaType::Green, 6).add_to(&s);
    // The Drone enters: the token sees it.
    let s = resolve_top(&cast(
        &s,
        P0,
        &PROPAGATOR_DRONE,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(pt(&s, first), (1, 2));
    assert_eq!(plus(&s, bf(&s, P0, &MEMNITE)), 0);
    // Another 0/1 is no bigger.
    let s = resolve_top(&use_ability(&s, P0, &PROPAGATOR_DRONE, "Create", vec![]).unwrap());
    assert_eq!(spawn_tokens(&s, P0).len(), 2);
    assert!(s.stack.is_empty());
}

/// Sowing Mycospawn finds any land untapped as it's cast; kicked, it also
/// exiles a land.
#[test]
fn sowing_mycospawn_finds_a_land_and_kicked_exiles_one() {
    let s = Scenario::new()
        .hand(P0, &[SOWING_MYCOSPAWN])
        .library(P0, &[BEAR_CUB, STRIP_MINE])
        .battlefield(P1, &[FOREST, MIND_STONE])
        .mana(P0, ManaType::Colorless, 2)
        .mana(P0, ManaType::Green, 4)
        .build();
    let forest = bf(&s, P1, &FOREST);
    let find = |s: &GameState| {
        let land = find_in_library(s, P0, &STRIP_MINE).unwrap();
        let bear = find_in_library(s, P0, &BEAR_CUB).unwrap();
        assert!(
            apply(
                s,
                GameAction::ChooseObjects {
                    player: P0,
                    objects: vec![bear]
                },
                &ApplyFlags::NONE
            )
            .is_err()
        );
        choose(s, P0, vec![land])
    };
    let plain = cast(&s, P0, &SOWING_MYCOSPAWN, vec![], Payment::from_pool());
    assert_eq!(plain.stack.len(), 2);
    let plain = find(&resolve_top(&plain));
    assert!(!tapped(&plain, bf(&plain, P0, &STRIP_MINE)));

    let s = cast(&s, P0, &SOWING_MYCOSPAWN, vec![], kicked_from_pool());
    let s = choose_targets(&s, P0, vec![Target::Object(forest)]);
    assert_eq!(s.stack.len(), 3);
    let mut s = resolve_top(&s);
    if s.pending.is_some() {
        s = find(&s);
        s = resolve_top(&s);
    } else {
        s = find(&resolve_top(&s));
    }
    assert!(s.find_on_battlefield(P1, &FOREST).is_none());
    assert_eq!(exiled_owned_by(&s, P1).len(), 1);
    assert!(s.find_on_battlefield(P0, &STRIP_MINE).is_some());
    assert_eq!(s.stack.len(), 1, "the spell itself");
}

/// Territory Culler: a creature card may go to hand; otherwise the card may
/// go to the graveyard, or stay.
#[test]
fn territory_culler_takes_a_creature_or_bins_the_card() {
    let landfall = |top: OracleId| {
        let s = Scenario::new()
            .battlefield(P0, &[TERRITORY_CULLER])
            .hand(P0, &[FOREST])
            .library(P0, &[top, ISLAND])
            .build();
        resolve_top(&play_land(&s, P0, &FOREST))
    };
    let s = landfall(BEAR_CUB);
    let bear = find_in_library(&s, P0, &BEAR_CUB).unwrap();
    let taken = choose(&s, P0, vec![bear]);
    assert!(taken.find_in_hand(P0, &BEAR_CUB).is_some());
    assert!(taken.pending.is_none(), "not into the graveyard as well");
    let left = choose(&s, P0, vec![]);
    assert!(
        option(&left, P0, 1)
            .find_in_graveyard(P0, &BEAR_CUB)
            .is_some()
    );
    assert!(find_in_library(&option(&left, P0, 0), P0, &BEAR_CUB).is_some());

    // Not a creature card: only the graveyard is offered.
    let s = landfall(SHOCK);
    let s = if matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Optional { .. },
            ..
        })
    ) {
        s
    } else {
        choose(&s, P0, vec![])
    };
    assert!(option(&s, P0, 1).find_in_graveyard(P0, &SHOCK).is_some());
}

/// Thief of Existence gains its leaves trigger only if it exiled something.
#[test]
fn thief_of_existence_gives_the_opponent_a_card_when_it_exiled() {
    let start = Scenario::new()
        .hand(P0, &[THIEF_OF_EXISTENCE, MURDER])
        .battlefield(P0, &[ORNITHOPTER])
        .battlefield(P1, &[MIND_STONE, FOREST, MEMNITE, THRAN_DYNAMO])
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Colorless, 2)
        .mana(P0, ManaType::Green, 1)
        .build();
    let s = cast(
        &start,
        P0,
        &THIEF_OF_EXISTENCE,
        vec![],
        Payment::from_pool(),
    );
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    for bad in [&FOREST, &MEMNITE] {
        assert!(
            apply(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![Target::Object(bf(&s, P1, bad))],
                },
                &ApplyFlags::NONE
            )
            .is_err()
        );
    }
    let kill = |s: &GameState| {
        let s = Scenario::new().mana(P0, ManaType::Black, 3).add_to(s);
        cast_at(&s, &MURDER, bf(&s, P0, &THIEF_OF_EXISTENCE))
    };
    let stone = bf(&s, P1, &MIND_STONE);
    let took = resolve_top(&choose_targets(&s, P0, vec![Target::Object(stone)]));
    assert_eq!(exiled_owned_by(&took, P1).len(), 1);
    let took = kill(&resolve_top(&took));
    let took = resolve_stack(&choose_targets(&took, P0, vec![Target::Player(P1)]));
    assert_eq!(took.player(P1).hand.len(), 1);

    // Up to one: none chosen, nothing gained.
    let none = resolve_stack(&choose_targets(&s, P0, vec![]));
    let none = resolve_stack(&kill(&none));
    assert_eq!(none.player(P1).hand.len(), 0);
    assert!(none.find_on_battlefield(P1, &MIND_STONE).is_some());
}

/// Thief of Existence: with its target gone, the trigger doesn't resolve and
/// it gains nothing.
#[test]
fn thief_of_existence_gains_nothing_when_its_target_is_gone() {
    let s = Scenario::new()
        .hand(P0, &[THIEF_OF_EXISTENCE, MURDER])
        .battlefield(P1, &[MIND_STONE])
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Colorless, 2)
        .mana(P0, ManaType::Green, 1)
        .mana(P1, ManaType::Colorless, 1)
        .build();
    let s = cast(&s, P0, &THIEF_OF_EXISTENCE, vec![], Payment::from_pool());
    let stone = bf(&s, P1, &MIND_STONE);
    let s = choose_targets(&s, P0, vec![Target::Object(stone)]);
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_stack(&use_ability(&s, P1, &MIND_STONE, "Draw a card", vec![]).unwrap());
    assert_eq!(s.player(P1).hand.len(), 1);
    let s = Scenario::new().mana(P0, ManaType::Black, 3).add_to(&s);
    let s = resolve_stack(&cast_at(&s, &MURDER, bf(&s, P0, &THIEF_OF_EXISTENCE)));
    assert_eq!(s.player(P1).hand.len(), 1);
}

/// Wumpus Aberration lets the opponent put a creature in unless {C} was
/// spent on it.
#[test]
fn wumpus_aberration_has_a_drawback_without_colorless_mana() {
    let start = |colorless: u32| {
        let s = Scenario::new()
            .hand(P0, &[WUMPUS_ABERRATION])
            .hand(P1, &[SERRA_ANGEL, SHOCK])
            .mana(P0, ManaType::Colorless, colorless)
            .mana(P0, ManaType::Green, 4 - colorless)
            .build();
        cast(&s, P0, &WUMPUS_ABERRATION, vec![], Payment::from_pool())
    };
    assert_eq!(start(1).stack.len(), 1);
    let s = start(0);
    let s = if s.pending.is_some() {
        choose_targets(&s, P0, vec![Target::Player(P1)])
    } else {
        s
    };
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    let angel = s.find_in_hand(P1, &SERRA_ANGEL).unwrap();
    let declined = choose(&s, P1, vec![]);
    assert!(declined.find_in_hand(P1, &SERRA_ANGEL).is_some());
    let s = choose(&s, P1, vec![angel]);
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
    assert_eq!(s.stack.len(), 1, "the Wumpus is still a spell");
}

/// Snapping Voidcraw makes {C}{C}, and {C} is required to draw.
#[test]
fn snapping_voidcraw_makes_two_colorless() {
    let s = Scenario::new()
        .battlefield(P0, &[SNAPPING_VOIDCRAW])
        .unknown_library(P0, 1)
        .mana(P0, ManaType::Green, 4)
        .build();
    let id = bf(&s, P0, &SNAPPING_VOIDCRAW);
    assert!(use_ability(&s, P0, &SNAPPING_VOIDCRAW, "Draw a card", vec![]).is_err());
    let i = mana_ability_at(&s, id, 0);
    let s = activate(&s, P0, id, i, vec![], Payment::default()).unwrap();
    assert_eq!(pool(&s, P0, ManaType::Colorless), 2);
}

/// Titans' Vanguard counts itself only when it attacks: as it's cast it
/// isn't on the battlefield.
#[test]
fn titans_vanguard_grows_your_colorless_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[MEMNITE, BEAR_CUB])
        .battlefield(P1, &[ORNITHOPTER])
        .hand(P0, &[TITANS_VANGUARD])
        .mana(P0, ManaType::Red, 4)
        .mana(P0, ManaType::Green, 1)
        .build();
    let s = cast(&s, P0, &TITANS_VANGUARD, vec![], Payment::from_pool());
    let s = resolve_stack(&s);
    assert_eq!(plus(&s, bf(&s, P0, &MEMNITE)), 1);
    assert_eq!(plus(&s, bf(&s, P0, &BEAR_CUB)), 0);
    assert_eq!(plus(&s, bf(&s, P1, &ORNITHOPTER)), 0);
    assert_eq!(plus(&s, bf(&s, P0, &TITANS_VANGUARD)), 0);

    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[TITANS_VANGUARD, MEMNITE])
        .build();
    let vanguard = bf(&s, P0, &TITANS_VANGUARD);
    let s = resolve_top(&attack(&s, P0, &[vanguard], P1));
    assert_eq!(plus(&s, vanguard), 1);
    assert_eq!(plus(&s, bf(&s, P0, &MEMNITE)), 1);
}

/// Writhing Chrysalis grows for each other Eldrazi you sacrifice.
#[test]
fn writhing_chrysalis_grows_for_sacrificed_eldrazi() {
    let s = Scenario::new()
        .hand(P0, &[WRITHING_CHRYSALIS])
        .battlefield(P0, &[MIND_STONE])
        .unknown_library(P0, 1)
        .mana(P0, ManaType::Red, 3)
        .mana(P0, ManaType::Green, 1)
        .build();
    let s = resolve_stack(&cast(
        &s,
        P0,
        &WRITHING_CHRYSALIS,
        vec![],
        Payment::from_pool(),
    ));
    let id = bf(&s, P0, &WRITHING_CHRYSALIS);
    let made = spawn_tokens(&s, P0);
    assert_eq!(made.len(), 2);
    let s = resolve_top(&crack(&s, made[0]));
    assert_eq!(pt(&s, id), (3, 4));
    // Mind Stone isn't an Eldrazi.
    let s = resolve_stack(&use_ability(&s, P0, &MIND_STONE, "Draw a card", vec![]).unwrap());
    assert_eq!(plus(&s, id), 1);
}

/// Disruptor Flute taxes the named spells of every player, and stops the
/// named sources' abilities except mana abilities.
#[test]
fn disruptor_flute_taxes_and_stops_the_named_card() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P0, &[DISRUPTOR_FLUTE, MIND_STONE])
        .hand(P1, &[MIND_STONE])
        .battlefield(P0, &[MIND_STONE])
        .mana(P0, ManaType::Colorless, 2)
        .mana(P1, ManaType::Colorless, 4)
        .build();
    let s = act(&s, GameAction::pass(P1));
    // Flash: on the opponent's turn.
    let s = resolve_top(&cast(
        &s,
        P0,
        &DISRUPTOR_FLUTE,
        vec![],
        Payment::from_pool(),
    ));
    let s = name(&s, P0, "Mind Stone");
    let stone = bf(&s, P0, &MIND_STONE);
    let mana = mana_ability_at(&s, stone, 0);
    assert!(try_cast(&s, P1, &MIND_STONE, vec![], Payment::from_pool()).is_err());
    let five = Scenario::new().mana(P1, ManaType::Colorless, 1).add_to(&s);
    assert!(try_cast(&five, P1, &MIND_STONE, vec![], Payment::from_pool()).is_ok());
    let s = act(&s, GameAction::pass(P1));
    let s = activate(&s, P0, stone, mana, vec![], Payment::default()).unwrap();
    assert_eq!(pool(&s, P0, ManaType::Colorless), 1);
    let s = Scenario::new()
        .battlefield(P0, &[MIND_STONE])
        .hand(P0, &[DISRUPTOR_FLUTE])
        .mana(P0, ManaType::Colorless, 3)
        .unknown_library(P0, 1)
        .build();
    assert!(use_ability(&s, P0, &MIND_STONE, "Draw a card", vec![]).is_ok());
    let s = resolve_top(&cast(
        &s,
        P0,
        &DISRUPTOR_FLUTE,
        vec![],
        Payment::from_pool(),
    ));
    let s = name(&s, P0, "Mind Stone");
    assert!(use_ability(&s, P0, &MIND_STONE, "Draw a card", vec![]).is_err());
}

/// Idol of False Gods counts each other Eldrazi dying, creature or not, and
/// with eight counters is a creature with annihilator 2.
#[test]
fn idol_of_false_gods_wakes_at_eight_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[IDOL_OF_FALSE_GODS])
        .counters(P0, &IDOL_OF_FALSE_GODS, CounterKind::PlusOnePlusOne, 7)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let idol = bf(&s, P0, &IDOL_OF_FALSE_GODS);
    assert!(
        !s.characteristics(idol)
            .unwrap()
            .types
            .contains(&CardType::Creature)
    );
    let s = resolve_top(&use_ability(&s, P0, &IDOL_OF_FALSE_GODS, "Create", vec![]).unwrap());
    let s = crack(&s, spawn_tokens(&s, P0)[0]);
    let s = resolve_top(&s);
    assert_eq!(pt(&s, idol), (8, 8));
    let c = s.characteristics(idol).unwrap();
    for t in [CardType::Creature, CardType::Artifact, CardType::Kindred] {
        assert!(c.types.contains(&t));
    }
    assert!(c.has_subtype("Eldrazi"));
}

#[test]
fn idol_of_false_gods_annihilates_two_when_it_attacks() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[IDOL_OF_FALSE_GODS])
        .counters(P0, &IDOL_OF_FALSE_GODS, CounterKind::PlusOnePlusOne, 8)
        .battlefield(P1, &[FOREST, FOREST, FOREST])
        .build();
    let idol = bf(&s, P0, &IDOL_OF_FALSE_GODS);
    let s = resolve_top(&attack(&s, P0, &[idol], P1));
    let forests: Vec<_> = s
        .battlefield
        .iter()
        .copied()
        .filter(|id| *id != idol)
        .take(2)
        .collect();
    let s = choose(&s, P1, forests);
    assert_eq!(s.battlefield.len(), 2);
}

/// Another Eldrazi that isn't a creature dies too.
#[test]
fn idol_of_false_gods_sees_a_noncreature_eldrazi_die() {
    let s = Scenario::new()
        .battlefield(P0, &[IDOL_OF_FALSE_GODS, IDOL_OF_FALSE_GODS])
        .hand(P0, &[DISENCHANT])
        .mana(P0, ManaType::White, 2)
        .build();
    let idol = bf(&s, P0, &IDOL_OF_FALSE_GODS);
    let s = resolve_top(&cast_at(&s, &DISENCHANT, idol));
    assert_eq!(plus(&s, bf(&s, P0, &IDOL_OF_FALSE_GODS)), 1);
}

/// Losing its abilities, Idol of False Gods with eight counters stays a
/// creature (613.6) without annihilator.
#[test]
fn idol_of_false_gods_without_abilities_stays_a_creature() {
    let silence = CardDefinition::instant(OracleId::new("test-silence"), "Silence It", "{0}")
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Artifact),
            )],
            Effect::until_end_of_turn(
                Objects::Target(0),
                ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    lose_all_abilities: true,
                    ..Default::default()
                }),
            ),
        );
    let s = Scenario::new()
        .battlefield(P0, &[IDOL_OF_FALSE_GODS])
        .counters(P0, &IDOL_OF_FALSE_GODS, CounterKind::PlusOnePlusOne, 8)
        .card_in_hand(P0, silence)
        .build();
    let idol = bf(&s, P0, &IDOL_OF_FALSE_GODS);
    let s = cast_at(&s, &OracleId::new("test-silence"), idol);
    assert_eq!(pt(&s, idol), (8, 8));
    assert!(s.abilities_of(idol).is_empty());
}

/// Solar Transformer enters tapped with three energy, one of which buys any
/// colour.
#[test]
fn solar_transformer_turns_energy_into_colors() {
    let s = Scenario::new()
        .hand(P0, &[SOLAR_TRANSFORMER])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_stack(&cast(
        &s,
        P0,
        &SOLAR_TRANSFORMER,
        vec![],
        Payment::from_pool(),
    ));
    assert!(tapped(&s, bf(&s, P0, &SOLAR_TRANSFORMER)));
    assert_eq!(s.player(P0).energy(), 3);
    // Without energy, only {C}.
    let s = Scenario::new()
        .battlefield(P0, &[SOLAR_TRANSFORMER])
        .build();
    let id = bf(&s, P0, &SOLAR_TRANSFORMER);
    let paid = mana_ability_at(&s, id, 1);
    assert!(activate_for_mana(&s, P0, id, paid, Payment::default(), ManaType::Blue).is_err());
    let free = mana_ability_at(&s, id, 0);
    let s = activate(&s, P0, id, free, vec![], Payment::default()).unwrap();
    assert_eq!(pool(&s, P0, ManaType::Colorless), 1);
}

/// Vexing Bauble counters either player's free spells only.
#[test]
fn vexing_bauble_counters_spells_no_mana_was_spent_on() {
    for player in [P0, P1] {
        let s = Scenario::new()
            .active_player(player)
            .battlefield(P0, &[VEXING_BAUBLE])
            .hand(player, &[ORNITHOPTER, MIND_STONE])
            .mana(player, ManaType::Colorless, 2)
            .build();
        let s = cast(&s, player, &ORNITHOPTER, vec![], Payment::from_pool());
        assert_eq!(s.stack.len(), 2);
        let s = resolve_stack(&s);
        assert!(s.find_in_graveyard(player, &ORNITHOPTER).is_some());
        let s = cast(&s, player, &MIND_STONE, vec![], Payment::from_pool());
        assert_eq!(s.stack.len(), 1);
    }
}

/// Winter Moon: one nonbasic land untaps, and every basic one.
#[test]
fn winter_moon_untaps_one_nonbasic_land() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P1, &[WINTER_MOON])
        .battlefield_tapped(P0, &[FOREST, ISLAND, STRIP_MINE, URZAS_CAVE, BEAR_CUB])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::UntapStep { .. }))
    });
    let [forest, island, mine, cave, bear] =
        [&FOREST, &ISLAND, &STRIP_MINE, &URZAS_CAVE, &BEAR_CUB].map(|c| bf(&s, P0, c));
    let untap = |objects: Vec<ObjectId>| {
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects,
            },
            &ApplyFlags::NONE,
        )
    };
    assert!(untap(vec![forest, island, mine, cave, bear]).is_err());
    let s = untap(vec![forest, island, mine, bear]).unwrap();
    assert!(
        ![forest, island, mine, bear]
            .iter()
            .any(|id| tapped(&s, *id))
    );
    assert!(tapped(&s, cave));
}

/// Drowner of Truth makes its Spawn only if {C} was spent, and its back face
/// is a tapped dual land.
#[test]
fn drowner_of_truth_wants_colorless_mana() {
    let start = |colorless: u32| {
        let s = Scenario::new()
            .hand(P0, &[DROWNER_OF_TRUTH_DROWNED_JUNGLE])
            .mana(P0, ManaType::Colorless, colorless)
            .mana(P0, ManaType::Blue, 7 - colorless)
            .build();
        cast(
            &s,
            P0,
            &DROWNER_OF_TRUTH_DROWNED_JUNGLE,
            vec![],
            Payment::from_pool(),
        )
    };
    assert_eq!(start(0).stack.len(), 1);
    let s = start(1);
    assert_eq!(s.stack.len(), 2);
    let s = resolve_stack(&s);
    assert_eq!(spawn_tokens(&s, P0).len(), 2);
    let id = bf(&s, P0, &DROWNER_OF_TRUTH_DROWNED_JUNGLE);
    assert_eq!(pt(&s, id), (7, 6));

    let s = Scenario::new()
        .hand(P0, &[DROWNER_OF_TRUTH_DROWNED_JUNGLE])
        .build();
    let id = s
        .find_in_hand(P0, &DROWNER_OF_TRUTH_DROWNED_JUNGLE)
        .unwrap();
    let s = act(&s, GameAction::play_land(P0, id).back_face(true).build());
    let land = bf(&s, P0, &DROWNER_OF_TRUTH_DROWNED_JUNGLE);
    assert_eq!(face_name(&s, land), "Drowned Jungle");
    assert!(tapped(&s, land));
}

/// The lands that enter untapped only beside the right basic land type,
/// a nonbasic land with that type included.
#[test]
fn mh3_utility_lands_check_for_their_land_type() {
    for (land, basic, dual, mana) in [
        (ARCHWAY_OF_INNOVATION, ISLAND, TUNDRA, ManaType::Blue),
        (ARENA_OF_GLORY, MOUNTAIN, BADLANDS, ManaType::Red),
        (MONUMENTAL_HENGE, PLAINS, TUNDRA, ManaType::White),
        (SHIFTING_WOODLAND, FOREST, BAYOU, ManaType::Green),
        (SPYMASTERS_VAULT, SWAMP, BADLANDS, ManaType::Black),
    ] {
        for (yours, theirs, enters_tapped) in [
            (basic.clone(), WASTES, false),
            (dual, WASTES, false),
            (WASTES, basic, true),
        ] {
            let s = Scenario::new()
                .battlefield(P0, &[yours])
                .battlefield(P1, &[theirs])
                .hand(P0, std::slice::from_ref(&land))
                .build();
            let s = play_land(&s, P0, &land);
            let id = bf(&s, P0, &land);
            assert_eq!(tapped(&s, id), enters_tapped, "{land}");
            if !enters_tapped {
                let i = mana_ability_at(&s, id, 0);
                let s = activate(&s, P0, id, i, vec![], Payment::default()).unwrap();
                assert_eq!(pool(&s, P0, mana), 1);
            }
        }
    }
}

/// Archway of Innovation gives improvise to the next spell only.
#[test]
fn archway_of_innovation_gives_the_next_spell_improvise() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[ARCHWAY_OF_INNOVATION, MIND_STONE, MEMNITE, ORNITHOPTER],
        )
        .hand(P0, &[HILL_GIANT, HILL_GIANT])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 3)
        .build();
    let improvising = |s: &GameState, artifacts: &[&OracleId]| {
        try_cast(
            s,
            P0,
            &HILL_GIANT,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Improvise(
                    artifacts.iter().map(|c| bf(s, P0, c)).collect(),
                )],
                ..Payment::from_pool()
            },
        )
    };
    assert!(improvising(&s, &[&MIND_STONE, &MEMNITE, &ORNITHOPTER]).is_err());
    let s = resolve_top(&use_ability(&s, P0, &ARCHWAY_OF_INNOVATION, "improvise", vec![]).unwrap());
    // {3}{R}: two artifacts and two red mana.
    let s = improvising(&s, &[&MIND_STONE, &MEMNITE]).unwrap();
    assert_eq!(pool(&s, P0, ManaType::Red), 1);
    assert!(tapped(&s, bf(&s, P0, &MIND_STONE)));
    let s = resolve_top(&s);
    let s = Scenario::new().mana(P0, ManaType::Red, 2).add_to(&s);
    assert!(improvising(&s, &[&ORNITHOPTER]).is_err());
}

/// Arena of Glory's exert mana hastes the creature it's spent on this turn,
/// and the land stays tapped through your next untap step.
#[test]
fn arena_of_glory_hastes_a_creature_and_stays_tapped() {
    let s = Scenario::new()
        .battlefield(P0, &[ARENA_OF_GLORY, ISLAND])
        .hand(P0, &[HILL_GIANT])
        .mana(P0, ManaType::Red, 1)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let arena = bf(&s, P0, &ARENA_OF_GLORY);
    let i = mana_ability_at(&s, arena, 1);
    let s = activate(&s, P0, arena, i, vec![], Payment::from_pool()).unwrap();
    assert_eq!(pool(&s, P0, ManaType::Red), 2);
    let s = Scenario::new().mana(P0, ManaType::Colorless, 2).add_to(&s);
    let s = resolve_top(&cast(&s, P0, &HILL_GIANT, vec![], Payment::from_pool()));
    let giant = bf(&s, P0, &HILL_GIANT);
    assert!(s.has_keyword(giant, Keyword::Haste));
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Upkeep);
    assert!(!s.has_keyword(giant, Keyword::Haste));
    let s = advance_until(&s, |s| s.turn.number == 3 && s.turn.step == Step::Upkeep);
    assert!(tapped(&s, arena));
}

/// Every Landscape finds a basic land of its three types, tapped, and no
/// other, and cycles for its three colours.
#[test]
fn landscapes_fetch_their_three_types_and_cycle() {
    use ManaType::{Black, Blue, Green, Red, White};
    let basics = [
        (PLAINS, White),
        (ISLAND, Blue),
        (SWAMP, Black),
        (MOUNTAIN, Red),
        (FOREST, Green),
    ];
    for (land, colors) in [
        (BOUNTIFUL_LANDSCAPE, [Green, Blue, Red]),
        (CONTAMINATED_LANDSCAPE, [White, Blue, Black]),
        (DECEPTIVE_LANDSCAPE, [White, Black, Green]),
        (FOREBODING_LANDSCAPE, [Black, Green, Blue]),
        (PERILOUS_LANDSCAPE, [Blue, Red, White]),
        (SEETHING_LANDSCAPE, [Blue, Black, Red]),
        (SHATTERED_LANDSCAPE, [Red, White, Black]),
        (SHELTERING_LANDSCAPE, [Red, Green, White]),
        (TRANQUIL_LANDSCAPE, [Green, White, Blue]),
        (TWISTED_LANDSCAPE, [Black, Red, Green]),
    ] {
        // Each basic land type, and a nonbasic land with all the types it
        // could want.
        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(&land))
            .library(
                P0,
                &[
                    PLAINS, ISLAND, SWAMP, MOUNTAIN, FOREST, WASTES, TUNDRA, BADLANDS, BAYOU,
                ],
            )
            .build();
        let s = resolve_top(&use_ability(&s, P0, &land, "Search", vec![]).unwrap());
        assert!(s.find_in_graveyard(P0, &land).is_some());
        let take = |card: &OracleId| {
            apply(
                &s,
                GameAction::ChooseObjects {
                    player: P0,
                    objects: vec![find_in_library(&s, P0, card).unwrap()],
                },
                &ApplyFlags::NONE,
            )
        };
        for (basic, color) in &basics {
            let found = take(basic);
            assert_eq!(found.is_ok(), colors.contains(color), "{land} {basic}");
            if let Ok(s) = found {
                assert!(tapped(&s, bf(&s, P0, basic)));
            }
        }
        for other in [WASTES, TUNDRA, BADLANDS, BAYOU] {
            assert!(take(&other).is_err());
        }
        let mut s = Scenario::new()
            .hand(P0, std::slice::from_ref(&land))
            .unknown_library(P0, 1);
        for c in colors {
            s = s.mana(P0, c, 1);
        }
        let s = resolve_top(&cycle(&s.build(), P0, &land));
        assert_eq!(s.player(P0).hand.len(), 1);
        assert_eq!(s.player(P0).mana_pool.total(), 0);
    }
}

/// Monumental Henge takes a historic card (legendary, artifact or Saga) from
/// the top five, or nothing.
#[test]
fn monumental_henge_digs_for_a_historic_card() {
    let s = Scenario::new()
        .battlefield(P0, &[MONUMENTAL_HENGE])
        .library(
            P0,
            &[BEAR_CUB, MIND_STONE, ISLAND, SHOCK, SWAMP, ORNITHOPTER],
        )
        .mana(P0, ManaType::White, 4)
        .build();
    let s = resolve_top(&use_ability(&s, P0, &MONUMENTAL_HENGE, "historic", vec![]).unwrap());
    let pick = |card: &OracleId| {
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![find_in_library(&s, P0, card).unwrap()],
            },
            &ApplyFlags::NONE,
        )
    };
    assert!(pick(&BEAR_CUB).is_err());
    assert!(pick(&ORNITHOPTER).is_err(), "it's the sixth card");
    let took = pick(&MIND_STONE).unwrap();
    assert!(took.find_in_hand(P0, &MIND_STONE).is_some());
    assert_eq!(
        took.player(P0).library.first().copied(),
        find_in_library(&took, P0, &ORNITHOPTER)
    );
    let none = choose(&s, P0, vec![]);
    assert!(none.player(P0).hand.is_empty());
}

/// Shifting Woodland copies any permanent card in your graveyard for the
/// turn, with delirium.
#[test]
fn shifting_woodland_becomes_a_permanent_card_with_delirium() {
    let start = |graveyard: &[OracleId]| {
        Scenario::new()
            .battlefield(P0, &[SHIFTING_WOODLAND])
            .graveyard(P0, graveyard)
            .graveyard(P1, &[HILL_GIANT])
            .mana(P0, ManaType::Green, 4)
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build()
    };
    let become_ = |s: &GameState, card: ObjectId| {
        use_ability(
            s,
            P0,
            &SHIFTING_WOODLAND,
            "becomes a copy",
            vec![Target::Object(card)],
        )
    };
    let s = start(&[SERRA_ANGEL, SHOCK, ISLAND]);
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    assert!(become_(&s, angel).is_err(), "three card types");

    let s = start(&[SERRA_ANGEL, SHOCK, ISLAND, MIND_STONE]);
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    assert!(become_(&s, s.find_in_graveyard(P0, &SHOCK).unwrap()).is_err());
    assert!(become_(&s, s.find_in_graveyard(P1, &HILL_GIANT).unwrap()).is_err());
    let land = bf(&s, P0, &SHIFTING_WOODLAND);
    let s = resolve_top(&become_(&s, angel).unwrap());
    let c = s.characteristics(land).unwrap();
    assert_eq!(c.name, "Serra Angel");
    assert!(!c.types.contains(&CardType::Land));
    assert_eq!(pt(&s, land), (4, 4));
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Upkeep);
    assert_eq!(s.characteristics(land).unwrap().name, "Shifting Woodland");
}

/// Snow-Covered Wastes: a basic snow land without a land type.
#[test]
fn snow_covered_wastes_is_a_typeless_basic_snow_land() {
    let s = Scenario::new()
        .battlefield(P0, &[SNOW_COVERED_WASTES])
        .build();
    let id = bf(&s, P0, &SNOW_COVERED_WASTES);
    let c = s.characteristics(id).unwrap();
    assert!(c.supertypes.contains(&Supertype::Basic) && c.supertypes.contains(&Supertype::Snow));
    assert!(c.subtypes.is_empty());
    let s = activate(&s, P0, id, 0, vec![], Payment::default()).unwrap();
    assert_eq!(pool(&s, P0, ManaType::Colorless), 1);
}

/// Spymaster's Vault: X is how many creatures died this turn, whoever's.
#[test]
fn spymasters_vault_connives_for_the_creatures_that_died() {
    let s = Scenario::new()
        .battlefield(P0, &[SPYMASTERS_VAULT, HILL_GIANT])
        .battlefield(P1, &[BEAR_CUB, MEMNITE])
        .hand(P0, &[SHOCK, SHOCK])
        .library(P0, &[SERRA_ANGEL, ISLAND, SWAMP])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 2)
        .build();
    let giant = bf(&s, P0, &HILL_GIANT);
    let connive = |s: &GameState| {
        resolve_top(
            &use_ability(
                s,
                P0,
                &SPYMASTERS_VAULT,
                "connives",
                vec![Target::Object(giant)],
            )
            .unwrap(),
        )
    };
    // None died: X is 0.
    let none = connive(&s);
    assert!(none.pending.is_none());
    assert_eq!(none.player(P0).hand.len(), 2);
    let s = cast_at(&s, &SHOCK, bf(&s, P1, &BEAR_CUB));
    let s = cast_at(&s, &SHOCK, bf(&s, P1, &MEMNITE));
    let s = connive(&s);
    // Two drawn, two discarded, one of them a land.
    assert_eq!(s.player(P0).library.len(), 1);
    let s = if s.pending.is_some() {
        let hand = s.player(P0).hand.to_vec();
        choose(&s, P0, hand)
    } else {
        s
    };
    assert!(s.player(P0).hand.is_empty());
    assert_eq!(plus(&s, giant), 1);
}

/// Ugin's Labyrinth imprints a colourless card of mana value 7 or more,
/// makes {C}{C} while it's exiled, and gives it back.
#[test]
fn ugins_labyrinth_holds_a_big_colorless_card() {
    let s = Scenario::new()
        .hand(
            P0,
            &[UGINS_LABYRINTH, PATHRAZER_OF_ULAMOG, MIND_STONE, BEAR_CUB],
        )
        .build();
    let asked = resolve_top(&play_land(&s, P0, &UGINS_LABYRINTH));
    let land = bf(&asked, P0, &UGINS_LABYRINTH);
    let stone = asked.find_in_hand(P0, &MIND_STONE).unwrap();
    let big = asked.find_in_hand(P0, &PATHRAZER_OF_ULAMOG).unwrap();
    assert!(
        apply(
            &asked,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![stone]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let mana = |s: &GameState| {
        let i = mana_ability_at(s, land, 0);
        let s = activate(s, P0, land, i, vec![], Payment::default()).unwrap();
        pool(&s, P0, ManaType::Colorless)
    };
    assert_eq!(mana(&choose(&asked, P0, vec![])), 1);
    let s = choose(&asked, P0, vec![big]);
    assert_eq!(exiled_owned_by(&s, P0).len(), 1);
    assert_eq!(mana(&s), 2);
    let s = resolve_top(&use_ability(&s, P0, &UGINS_LABYRINTH, "Return", vec![]).unwrap());
    assert!(s.find_in_hand(P0, &PATHRAZER_OF_ULAMOG).is_some());
    assert!(exiled_owned_by(&s, P0).is_empty());
}

/// Urza's Cave finds any land, tapped.
#[test]
fn urzas_cave_finds_any_land_tapped() {
    let s = Scenario::new()
        .battlefield(P0, &[URZAS_CAVE])
        .library(P0, &[BEAR_CUB, STRIP_MINE])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let c = s.characteristics(bf(&s, P0, &URZAS_CAVE)).unwrap();
    assert!(c.has_subtype("Urza's") && c.has_subtype("Cave"));
    let s = resolve_top(&use_ability(&s, P0, &URZAS_CAVE, "Search", vec![]).unwrap());
    let mine = find_in_library(&s, P0, &STRIP_MINE).unwrap();
    let s = choose(&s, P0, vec![mine]);
    assert!(tapped(&s, bf(&s, P0, &STRIP_MINE)));
    assert!(s.find_in_graveyard(P0, &URZAS_CAVE).is_some());
}

/// Nesting Grounds moves a counter of the chosen kind from your permanent to
/// any other permanent, only as a sorcery.
#[test]
fn nesting_grounds_moves_a_counter_of_your_choice() {
    let start = |step: Step| {
        Scenario::new()
            .step(step)
            .battlefield(P0, &[NESTING_GROUNDS, BEAR_CUB])
            .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 2)
            .counters(P0, &BEAR_CUB, CounterKind::Named("trample".into()), 1)
            .battlefield(P1, &[MIND_STONE])
            .mana(P0, ManaType::Colorless, 1)
            .build()
    };
    let s = start(Step::PrecombatMain);
    let bear = bf(&s, P0, &BEAR_CUB);
    let stone = bf(&s, P1, &MIND_STONE);
    let go = |s: &GameState, from: ObjectId, to: ObjectId| {
        use_ability(
            s,
            P0,
            &NESTING_GROUNDS,
            "Move a counter",
            vec![Target::Object(from), Target::Object(to)],
        )
    };
    assert!(go(&s, bear, bear).is_err());
    assert!(go(&s, stone, bear).is_err(), "the first is one you control");
    assert!(go(&start(Step::End), bear, stone).is_err());
    let s = resolve_top(&go(&s, bear, stone).unwrap());
    assert!(s.pending.is_some(), "which kind of counter");
    let trample = CounterKind::Named("trample".into());
    let results: Vec<_> = [0, 1]
        .map(|i| {
            let s = option(&s, P0, i);
            let stone = s.object(stone).unwrap();
            (
                stone.counter(&CounterKind::PlusOnePlusOne),
                stone.counter(&trample),
                plus(&s, bear),
            )
        })
        .to_vec();
    assert!(results.contains(&(1, 0, 1)) && results.contains(&(0, 1, 2)));
}

/// Nesting Grounds: with the second target gone, no counter is removed.
#[test]
fn nesting_grounds_moves_nothing_onto_a_missing_target() {
    let s = Scenario::new()
        .battlefield(P0, &[NESTING_GROUNDS, BEAR_CUB])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
        .battlefield(P1, &[MIND_STONE])
        .unknown_library(P1, 1)
        .mana(P0, ManaType::Colorless, 1)
        .mana(P1, ManaType::Colorless, 1)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let targets = vec![
        Target::Object(bear),
        Target::Object(bf(&s, P1, &MIND_STONE)),
    ];
    let s = use_ability(&s, P0, &NESTING_GROUNDS, "Move a counter", targets).unwrap();
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_stack(&use_ability(&s, P1, &MIND_STONE, "Draw a card", vec![]).unwrap());
    assert!(s.stack.is_empty());
    assert_eq!(plus(&s, bear), 1);
}

/// Thief of Existence exiling a token still exiled something.
#[test]
fn thief_of_existence_gains_its_trigger_for_a_token() {
    let relic = OracleId::new("test-relic");
    let gift = OracleId::new("test-gift");
    let s = Scenario::new()
        .hand(P0, &[THIEF_OF_EXISTENCE])
        .card_in_hand(
            P0,
            CardDefinition::instant(gift.clone(), "Test Gift", "{0}").spell(
                vec![],
                Effect::create_tokens_for(
                    PlayerRef::EachOpponent,
                    CardDefinition::artifact(relic, "Test Relic", "{0}"),
                    Amount::Fixed(1),
                ),
            ),
        )
        .mana(P0, ManaType::Colorless, 2)
        .mana(P0, ManaType::Green, 1)
        .build();
    let s = resolve_top(&cast(&s, P0, &gift, vec![], Payment::from_pool()));
    let token = s.battlefield[0];
    let s = cast(&s, P0, &THIEF_OF_EXISTENCE, vec![], Payment::from_pool());
    let s = resolve_stack(&choose_targets(&s, P0, vec![Target::Object(token)]));
    assert_eq!(s.battlefield.len(), 1);
    let thief = bf(&s, P0, &THIEF_OF_EXISTENCE);
    ability_index(&s, thief, "leaves the battlefield");
}

/// Abstruse Appropriation: the exiled card is castable while it stays
/// exiled, {C} paying for any color of it, and only for it.
#[test]
fn abstruse_appropriation_casts_the_card_with_colorless_mana() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[ABSTRUSE_APPROPRIATION, SAVANNAH_LIONS])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 7)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = cast_at(&s, &ABSTRUSE_APPROPRIATION, angel);
    let angel = exiled(&s, &SERRA_ANGEL);
    let s = resolve_stack(&s);
    assert!(
        try_cast(&s, P0, &SAVANNAH_LIONS, vec![], Payment::from_pool()).is_err(),
        "{{C}} is colorless for other spells"
    );
    assert_eq!(pool(&s, P0, ManaType::Colorless), 5);
    let s = resolve_top(&cast_from(&s, P0, angel, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
}

/// Colored mana isn't any color for Abstruse Appropriation's card.
#[test]
fn abstruse_appropriation_leaves_colored_mana_as_it_is() {
    let s = Scenario::new()
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[ABSTRUSE_APPROPRIATION])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let mut s = cast_at(&s, &ABSTRUSE_APPROPRIATION, lions);
    let lions = exiled(&s, &SAVANNAH_LIONS);
    s.player_mut(P0).mana_pool.add(ManaType::Red, 1);
    assert!(cast_from(&s, P0, lions, vec![], Payment::from_pool()).is_err());
}
