//! Modern Horizons 3 (MH3) blue cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::cards::token_ids;
use mtg_engine::*;

fn on(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn plus(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn from_pool(s: &GameState, p: PlayerId, card: &OracleId, targets: Vec<Target>) -> GameState {
    cast(s, p, card, targets, Payment::from_pool())
}

/// P0 has `energy` {E}.
fn with_energy(mut s: GameState, energy: u32) -> GameState {
    s.player_mut(P0).set_energy(energy);
    s
}

/// The answer to "pay any amount of {E}" that leaves `left`.
fn pay_energy_down_to(s: &GameState, left: u32) -> GameState {
    (0..5)
        .filter_map(|i| {
            apply(
                s,
                GameAction::ChooseOption {
                    player: P0,
                    option: i,
                },
                &ApplyFlags::NONE,
            )
            .ok()
        })
        .find(|s| s.player(P0).energy() == left)
        .unwrap_or_else(|| panic!("no answer leaves {left}: {:?}", s.pending))
}

/// P1 has cast `spell` on their turn and passed; P0 has priority.
fn p1_casts(scenario: Scenario, spell: &OracleId, targets: Vec<Target>) -> GameState {
    let s = plenty(plenty(scenario, P0), P1)
        .active_player(P1)
        .hand(P1, std::slice::from_ref(spell))
        .build();
    let s = from_pool(&s, P1, spell, targets);
    act(&s, GameAction::pass(P1))
}

/// Resolves everything, giving each copy's new-target question `target`.
fn settle_copies(s: &GameState, target: ObjectId) -> GameState {
    let mut s = s.clone();
    for _ in 0..20 {
        s = match &s.pending {
            Some(Decision::EffectChoice {
                choice: EffectChoice::NewTargets { .. },
                ..
            }) => choose_targets(&s, P0, vec![Target::Object(target)]),
            None if !s.stack.is_empty() => resolve_top(&s),
            _ => break,
        };
    }
    s
}

/// Aether Spike: the spell's controller pays {1} for each {E} paid, or it's
/// countered; with none paid they still choose whether to pay {0}.
#[test]
fn aether_spike_counters_unless_paid_for_the_energy() {
    let s = p1_casts(
        Scenario::new().hand(P0, &[AETHER_SPIKE]),
        &GRIZZLY_BEARS,
        vec![],
    );
    let bears = Target::Object(spell_at(&s, 0));
    let s = resolve_top(&from_pool(&s, P0, &AETHER_SPIKE, vec![bears]));
    assert_eq!(s.player(P0).energy(), 2);

    let two = pay_energy_down_to(&s, 0);
    let mana = two.player(P1).mana_pool.units.len();
    let countered = pay(&two, P1, None);
    assert!(countered.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    let paid = pay(&two, P1, Some(Payment::from_pool()));
    assert_eq!(paid.player(P1).mana_pool.units.len(), mana - 2);
    assert!(
        resolve_stack(&paid)
            .find_on_battlefield(P1, &GRIZZLY_BEARS)
            .is_some()
    );

    let none = pay_energy_down_to(&s, 2);
    let resolves = resolve_stack(&pay(&none, P1, Some(Payment::default())));
    assert!(resolves.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
    let countered = pay(&none, P1, None);
    assert!(countered.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
}

/// Amphibian Downpour: storm copies it for each spell cast before it, and
/// the copies become Aura tokens on the creatures chosen for them.
#[test]
fn amphibian_downpour_storms_into_aura_tokens() {
    let s = plenty(
        Scenario::new()
            .hand(P0, &[AMPHIBIAN_DOWNPOUR, SHOCK])
            .battlefield(P1, &[SERRA_ANGEL, ORNITHOPTER]),
        P0,
    )
    .build();
    let angel = on(&s, P1, &SERRA_ANGEL);
    let thopter = on(&s, P1, &ORNITHOPTER);
    let s = resolve_top(&from_pool(&s, P0, &SHOCK, vec![Target::Player(P1)]));
    let s = from_pool(&s, P0, &AMPHIBIAN_DOWNPOUR, vec![Target::Object(angel)]);
    let s = settle_copies(&s, thopter);
    let auras: Vec<bool> = s
        .find_all_on_battlefield(P0, &AMPHIBIAN_DOWNPOUR)
        .iter()
        .map(|id| s.object(*id).unwrap().card.is_token)
        .collect();
    assert_eq!(auras.len(), 2);
    assert_eq!(auras.iter().filter(|t| **t).count(), 1);
    for id in [angel, thopter] {
        assert_eq!(pt(&s, id), (1, 1));
        let c = s.characteristics(id).unwrap();
        assert_eq!(c.types, vec![CardType::Creature]);
        assert_eq!(c.subtypes, vec!["Frog".to_string()]);
        assert_eq!(c.colors, vec![Color::Blue]);
        assert!(!s.has_keyword(id, Keyword::Flying));
    }
}

/// Bespoke Battlewagon: each ability costs its {E}, and it becomes an
/// artifact creature with its own 5/6.
#[test]
fn bespoke_battlewagon_spends_energy() {
    let s = Scenario::new()
        .battlefield(P0, &[BESPOKE_BATTLEWAGON])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .unknown_library(P0, 3)
        .build();
    let wagon = on(&s, P0, &BESPOKE_BATTLEWAGON);
    let bears = on(&s, P1, &GRIZZLY_BEARS);
    let use_it = |s: &GameState, text: &str, targets| {
        let i = ability_index(s, wagon, text);
        activate(s, P0, wagon, i, targets, Payment::default()).map(|s| resolve_top(&s))
    };
    let two = use_it(&s, "You get {E}{E}", vec![]).unwrap();
    assert_eq!(two.player(P0).energy(), 2);

    let s = with_energy(s, 2);
    let tapped = use_it(&s, "Tap target creature", vec![Target::Object(bears)]).unwrap();
    assert!(tapped.object(bears).unwrap().tapped);
    assert_eq!(tapped.player(P0).energy(), 0);
    assert!(use_it(&s, "Draw a card", vec![]).is_err(), "only two {{E}}");
    assert!(use_it(&s, "This Vehicle becomes", vec![]).is_err());

    let s = with_energy(s, 7);
    let drew = use_it(&s, "Draw a card", vec![]).unwrap();
    assert_eq!(drew.player(P0).hand.len(), 1);
    assert_eq!(drew.player(P0).energy(), 4);
    let s = use_it(&drew, "This Vehicle becomes", vec![]).unwrap();
    let c = s.characteristics(wagon).unwrap();
    assert!(c.types.contains(&CardType::Artifact) && c.types.contains(&CardType::Creature));
    assert_eq!(pt(&s, wagon), (5, 6));
}

/// Brainsurge: the two cards may be a drawn one and one already in hand.
#[test]
fn brainsurge_puts_back_two_of_the_whole_hand() {
    let s = plenty(
        Scenario::new()
            .hand(P0, &[BRAINSURGE, SHOCK])
            .library(P0, &[OPT, ISLAND, FOREST, SWAMP, PLAINS]),
        P0,
    )
    .build();
    let s = resolve_top(&from_pool(&s, P0, &BRAINSURGE, vec![]));
    assert_eq!(s.player(P0).hand.len(), 5);
    let back = vec![
        s.find_in_hand(P0, &SHOCK).unwrap(),
        s.find_in_hand(P0, &OPT).unwrap(),
    ];
    let s = choose(&s, P0, back);
    // "In any order".
    let Some(Decision::EffectChoice {
        choice: EffectChoice::OrderCards { cards, .. },
        ..
    }) = &s.pending
    else {
        panic!("{:?}", s.pending)
    };
    let s = choose(&s, P0, cards.clone());
    assert_eq!(s.player(P0).hand.len(), 3);
    assert_eq!(s.player(P0).library.len(), 3);
    for card in [SHOCK, OPT] {
        let id = find_in_library(&s, P0, &card).unwrap();
        assert!(s.player(P0).library[..2].contains(&id));
    }
}

/// Consign to Memory: a triggered ability or a colorless spell, and with
/// replicate one of each.
#[test]
fn consign_to_memory_counters_a_trigger_and_a_colorless_spell() {
    let s = plenty(
        Scenario::new()
            .hand(P0, &[CONSIGN_TO_MEMORY, SERUM_VISIONARY, SHOCK])
            .battlefield(P0, &[MIND_STONE])
            .unknown_library(P0, 5),
        P0,
    )
    .build();
    let s = resolve_top(&from_pool(&s, P0, &SERUM_VISIONARY, vec![]));
    let trigger = s.stack[0].ability_id.unwrap();
    let countered = resolve_top(&from_pool(
        &s,
        P0,
        &CONSIGN_TO_MEMORY,
        vec![Target::Object(trigger)],
    ));
    assert!(countered.stack.is_empty() && countered.pending.is_none());
    assert_eq!(countered.player(P0).library.len(), 5, "nothing drawn");

    // Neither a colored spell nor an activated ability.
    let shocked = from_pool(&s, P0, &SHOCK, vec![Target::Player(P1)]);
    let shock = Target::Object(spell_at(&shocked, 1));
    assert!(
        try_cast(
            &shocked,
            P0,
            &CONSIGN_TO_MEMORY,
            vec![shock],
            Payment::from_pool()
        )
        .is_err()
    );
    let stone = on(&s, P0, &MIND_STONE);
    let i = ability_index(&s, stone, "Draw a card");
    let drawing = activate(&s, P0, stone, i, vec![], Payment::from_pool()).unwrap();
    let ability = Target::Object(drawing.stack.last().unwrap().ability_id.unwrap());
    assert!(
        try_cast(
            &drawing,
            P0,
            &CONSIGN_TO_MEMORY,
            vec![ability],
            Payment::from_pool()
        )
        .is_err()
    );
}

#[test]
fn consign_to_memory_replicates_onto_a_colorless_spell() {
    // Two colorless spells of P1's, the second cast with the first on the
    // stack.
    let s = plenty(
        plenty(
            Scenario::new()
                .active_player(P1)
                .battlefield(P1, &[LEYLINE_OF_ANTICIPATION])
                .hand(P1, &[ORNITHOPTER, SOL_RING])
                .hand(P0, &[CONSIGN_TO_MEMORY]),
            P0,
        ),
        P1,
    )
    .build();
    let s = from_pool(&s, P1, &ORNITHOPTER, vec![]);
    let s = from_pool(&s, P1, &SOL_RING, vec![]);
    let s = act(&s, GameAction::pass(P1));
    let (first, second) = (spell_at(&s, 0), spell_at(&s, 1));
    let mut payment = Payment::from_pool();
    payment.additional = vec![AdditionalCost::Replicate {
        instance: 0,
        times: 1,
    }];
    let s = cast(
        &s,
        P0,
        &CONSIGN_TO_MEMORY,
        vec![Target::Object(first)],
        payment,
    );
    let s = settle_copies(&s, second);
    assert!(s.find_in_graveyard(P1, &ORNITHOPTER).is_some());
    assert!(s.find_in_graveyard(P1, &SOL_RING).is_some());
}

/// Copycrook: a copy that also connives as it attacks; copying nothing, it's
/// a 0/0 without the ability.
#[test]
fn copycrook_connives_as_the_creature_it_copies() {
    let s = plenty(
        Scenario::new()
            .turn(2)
            .hand(P0, &[COPYCROOK, SHOCK])
            .battlefield(P1, &[RAGING_GOBLIN])
            .library(P0, &[ISLAND, ISLAND]),
        P0,
    )
    .build();
    let goblin = on(&s, P1, &RAGING_GOBLIN);
    let s = resolve_top(&from_pool(&s, P0, &COPYCROOK, vec![]));
    let alone = act(&choose(&s, P0, vec![]), GameAction::pass(P0));
    assert!(alone.find_in_graveyard(P0, &COPYCROOK).is_some());

    let s = choose(&s, P0, vec![goblin]);
    let copy = on(&s, P0, &RAGING_GOBLIN);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = resolve_top(&attack(&s, P0, &[copy], P1));
    let shock = s.find_in_hand(P0, &SHOCK).unwrap();
    let s = choose(&s, P0, vec![shock]);
    assert_eq!(plus(&s, copy), 1);
}

/// Deem Inferior: {1} less for each card drawn this turn; the permanent's
/// owner chooses second from the top or the bottom.
#[test]
fn deem_inferior_is_cheaper_and_its_owner_chooses() {
    let s = Scenario::new()
        .hand(P0, &[DEEM_INFERIOR, TUNE_THE_NARRATIVE])
        .unknown_library(P0, 2)
        .unknown_library(P1, 3)
        .battlefield(P1, &[GRIZZLY_BEARS, ISLAND])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let bears = on(&s, P1, &GRIZZLY_BEARS);
    let s = resolve_top(&from_pool(&s, P0, &TUNE_THE_NARRATIVE, vec![]));
    assert_eq!(s.player(P0).energy(), 2);
    let land = Target::Object(on(&s, P1, &ISLAND));
    assert!(try_cast(&s, P0, &DEEM_INFERIOR, vec![land], Payment::from_pool()).is_err());
    // Three mana, one card drawn.
    let s = resolve_top(&from_pool(
        &s,
        P0,
        &DEEM_INFERIOR,
        vec![Target::Object(bears)],
    ));
    let places: Vec<usize> = (0..2)
        .map(|i| {
            let s = option(&s, P1, i);
            let id = find_in_library(&s, P1, &GRIZZLY_BEARS).unwrap();
            s.player(P1).library.iter().position(|x| *x == id).unwrap()
        })
        .collect();
    assert!(places.contains(&1) && places.contains(&3), "{places:?}");
}

/// Dreamtide Whale: each player's own second spell, not the second overall.
#[test]
fn dreamtide_whale_proliferates_on_a_players_second_spell() {
    let s = plenty(
        plenty(
            Scenario::new()
                .battlefield(P0, &[DREAMTIDE_WHALE])
                .counters(P0, &DREAMTIDE_WHALE, CounterKind::time(), 2)
                .hand(P0, &[SHOCK])
                .hand(P1, &[SHOCK, SHOCK]),
            P0,
        ),
        P1,
    )
    .build();
    let whale = on(&s, P0, &DREAMTIDE_WHALE);
    let at = |p| vec![Target::Player(p)];
    let s = from_pool(&s, P0, &SHOCK, at(P1));
    let s = act(&s, GameAction::pass(P0));
    let s = from_pool(&s, P1, &SHOCK, at(P0));
    assert_eq!(s.stack.len(), 2, "each player's first");
    let s = from_pool(&s, P1, &SHOCK, at(P0));
    assert_eq!(s.stack.len(), 4, "P1's second");
    let s = resolve_top(&s);
    let s = choose_targets(&s, P0, vec![Target::Object(whale)]);
    assert_eq!(s.object(whale).unwrap().counter(&CounterKind::time()), 3);
}

/// Dreamtide Whale vanishes at the second upkeep: the last counter removed.
#[test]
fn dreamtide_whale_enters_with_two_time_counters() {
    let (s, whale) = cast_creature(&DREAMTIDE_WHALE, "{2}{U}");
    assert_eq!(s.object(whale).unwrap().counter(&CounterKind::time()), 2);
}

/// Electrozoa: paying {E} keeps it untapped.
#[test]
fn electrozoa_taps_unless_you_pay_energy() {
    let s = with_energy(
        at_upkeep_of(Scenario::new().battlefield(P0, &[ELECTROZOA]), P0),
        1,
    );
    let zoa = on(&s, P0, &ELECTROZOA);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::PrecombatMain && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    let answers: Vec<(u32, bool)> = (0..2)
        .map(|i| {
            let s = option(&s, P0, i);
            (s.player(P0).energy(), s.object(zoa).unwrap().tapped)
        })
        .collect();
    assert!(answers.contains(&(0, false)), "{answers:?}");
    assert!(answers.contains(&(1, true)), "{answers:?}");
}

/// Flare of Denial: a nontoken blue creature may pay for it.
#[test]
fn flare_of_denial_is_paid_with_a_nontoken_blue_creature() {
    let s = plenty(
        Scenario::new()
            .active_player(P1)
            .hand(P1, &[SHOCK])
            .hand(P0, &[FLARE_OF_DENIAL])
            .battlefield(P0, &[AIR_ELEMENTAL, GRIZZLY_BEARS])
            .permanent(P0, cards::token(&token_ids::BIRD_2_2_BLUE_FLYING).unwrap()),
        P1,
    )
    .build();
    let s = from_pool(&s, P1, &SHOCK, vec![Target::Player(P0)]);
    let s = act(&s, GameAction::pass(P1));
    let shock = Target::Object(spell_at(&s, 0));
    let flare = |sacrificed| {
        let payment = Payment {
            alternative: Some(AlternativeCost::Printed),
            additional: vec![AdditionalCost::Sacrifice(sacrificed)],
            ..Payment::default()
        };
        try_cast(&s, P0, &FLARE_OF_DENIAL, vec![shock], payment)
    };
    assert!(flare(on(&s, P0, &GRIZZLY_BEARS)).is_err(), "not blue");
    assert!(
        flare(on(&s, P0, &token_ids::BIRD_2_2_BLUE_FLYING)).is_err(),
        "a token"
    );
    let s = resolve_top(&flare(on(&s, P0, &AIR_ELEMENTAL)).unwrap());
    assert!(s.find_in_graveyard(P1, &SHOCK).is_some());
    assert_eq!(s.player(P0).life, 20);
}

/// Harbinger of the Seas: a nonbasic land entering has lost "as this land
/// enters" already, and taps only for {U}.
#[test]
fn harbinger_of_the_seas_makes_nonbasic_lands_islands() {
    let s = Scenario::new()
        .battlefield(P0, &[HARBINGER_OF_THE_SEAS])
        .battlefield(P1, &[FOREST])
        .hand(P0, &[BLOOD_CRYPT])
        .build();
    let s = play_land(&s, P0, &BLOOD_CRYPT);
    assert!(s.pending.is_none());
    let crypt = on(&s, P0, &BLOOD_CRYPT);
    assert!(!s.object(crypt).unwrap().tapped);
    let c = s.characteristics(crypt).unwrap();
    assert_eq!(c.subtypes, vec!["Island".to_string()]);
    assert_eq!(c.name, "Blood Crypt");
    let s = activate(&s, P0, crypt, 0, vec![], Payment::default()).unwrap();
    let pool = &s.player(P0).mana_pool.units;
    assert_eq!(pool.len(), 1);
    assert_eq!(pool[0].kind, ManaType::Blue);
    let forest = on(&s, P1, &FOREST);
    assert!(s.characteristics(forest).unwrap().has_subtype("Forest"));
}

/// Roil Cartographer: {E} for a land, and six for three cards.
#[test]
fn roil_cartographer_turns_lands_into_cards() {
    let s = Scenario::new()
        .battlefield(P0, &[ROIL_CARTOGRAPHER])
        .hand(P0, &[ISLAND])
        .unknown_library(P0, 5)
        .build();
    let who = on(&s, P0, &ROIL_CARTOGRAPHER);
    let s = with_energy(s, 5);
    let i = ability_index(&s, who, "Draw three cards");
    assert!(activate(&s, P0, who, i, vec![], Payment::default()).is_err());
    let s = resolve_top(&play_land(&s, P0, &ISLAND));
    assert_eq!(s.player(P0).energy(), 6);
    let s = resolve_top(&activate(&s, P0, who, i, vec![], Payment::default()).unwrap());
    assert_eq!(s.player(P0).energy(), 0);
    assert_eq!(s.player(P0).hand.len(), 3);
}

/// Sage of the Unknowable: its {C} pays for a colorless spell or any
/// ability, never a colored spell.
#[test]
fn sage_of_the_unknowables_mana_is_restricted() {
    let s = Scenario::new()
        .battlefield(P0, &[SAGE_OF_THE_UNKNOWABLE, UTTER_INSIGNIFICANCE])
        .battlefield(P0, &[MIND_STONE])
        .hand(P0, &[SOL_RING, GRIZZLY_BEARS])
        .unknown_library(P0, 2)
        .mana(P0, ManaType::Green, 1)
        .build();
    let sage = on(&s, P0, &SAGE_OF_THE_UNKNOWABLE);
    let s = activate(&s, P0, sage, 0, vec![], Payment::default()).unwrap();
    assert!(try_cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()).is_err());
    let ring = |s: &GameState| try_cast(s, P0, &SOL_RING, vec![], Payment::from_pool());
    let mut only_c = s.clone();
    only_c
        .player_mut(P0)
        .mana_pool
        .units
        .retain(|u| u.kind == ManaType::Colorless);
    assert!(ring(&only_c).is_ok());
    let stone = on(&s, P0, &MIND_STONE);
    let i = ability_index(&s, stone, "Draw a card");
    assert!(activate(&only_c, P0, stone, i, vec![], Payment::from_pool()).is_ok());
}

/// Serum Visionary: draws first, then scries.
#[test]
fn serum_visionary_draws_then_scries() {
    let s = plenty(
        Scenario::new()
            .hand(P0, &[SERUM_VISIONARY])
            .library(P0, &[OPT, ISLAND, FOREST]),
        P0,
    )
    .build();
    let s = resolve_top(&resolve_top(&from_pool(&s, P0, &SERUM_VISIONARY, vec![])));
    assert!(s.find_in_hand(P0, &OPT).is_some());
    let island = find_in_library(&s, P0, &ISLAND).unwrap();
    let mut s = choose(&s, P0, vec![island]);
    if s.pending.is_some() {
        s = keep_all(&s);
    }
    assert_eq!(*s.player(P0).library.last().unwrap(), island);
}

/// Strix Serenade: the Bird goes to the spell's controller, also when the
/// spell can't be countered.
#[test]
fn strix_serenade_gives_a_bird_even_for_an_uncounterable_spell() {
    for (creature, countered) in [(GRIZZLY_BEARS, true), (GREAT_SABLE_STAG, false)] {
        let s = p1_casts(
            Scenario::new().hand(P0, &[STRIX_SERENADE]),
            &creature,
            vec![],
        );
        let spell = Target::Object(spell_at(&s, 0));
        let s = resolve_top(&from_pool(&s, P0, &STRIX_SERENADE, vec![spell]));
        assert_eq!(s.find_in_graveyard(P1, &creature).is_some(), countered);
        let bird = on(&s, P1, &token_ids::BIRD_2_2_BLUE_FLYING);
        assert_eq!(pt(&s, bird), (2, 2));
        assert!(s.has_keyword(bird, Keyword::Flying));
    }
    let s = p1_casts(
        Scenario::new().hand(P0, &[STRIX_SERENADE]),
        &SHOCK,
        vec![Target::Player(P0)],
    );
    let shock = Target::Object(spell_at(&s, 0));
    assert!(try_cast(&s, P0, &STRIX_SERENADE, vec![shock], Payment::from_pool()).is_err());
}

/// Tamiyo Meets the Story Circle, I: until your next turn, attackers get
/// -2/-0.
#[test]
fn tamiyo_meets_the_story_circle_weakens_attackers() {
    let s = plenty(
        Scenario::new()
            .turn(2)
            .hand(P0, &[TAMIYO_MEETS_THE_STORY_CIRCLE])
            .battlefield(P1, &[SERRA_ANGEL])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5),
        P0,
    )
    .build();
    let angel = on(&s, P1, &SERRA_ANGEL);
    let s = resolve_stack(&from_pool(&s, P0, &TAMIYO_MEETS_THE_STORY_CIRCLE, vec![]));
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = resolve_top(&attack(&s, P1, &[angel], P0));
    assert_eq!(pt(&s, angel), (2, 4));
}

/// II: two Clues for each card discarded. III: up to three cards from your
/// graveyard.
#[test]
fn tamiyo_meets_the_story_circle_investigates_then_shuffles() {
    let s = Scenario::new()
        .turn(2)
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[TAMIYO_MEETS_THE_STORY_CIRCLE])
        .hand(P0, &[SHOCK, OPT, ISLAND])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = resolve_top(&advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::PrecombatMain && !s.stack.is_empty()
    }));
    let none = choose(&s, P0, vec![]);
    assert!(none.find_on_battlefield(P0, &token_ids::CLUE).is_none());
    let two = vec![
        s.find_in_hand(P0, &SHOCK).unwrap(),
        s.find_in_hand(P0, &OPT).unwrap(),
    ];
    let s = choose(&s, P0, two);
    assert_eq!(s.find_all_on_battlefield(P0, &token_ids::CLUE).len(), 4);

    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let cards = [SHOCK, OPT].map(|c| Target::Object(s.find_in_graveyard(P0, &c).unwrap()));
    let library = s.player(P0).library.len();
    let s = resolve_stack(&choose_targets(&s, P0, cards.to_vec()));
    assert_eq!(s.player(P0).library.len(), library + 2);
    assert!(
        s.find_in_graveyard(P0, &TAMIYO_MEETS_THE_STORY_CIRCLE)
            .is_some(),
        "sacrificed"
    );
}

/// Tempest Harvester loots for {E}.
#[test]
fn tempest_harvester_loots_for_energy() {
    let s = Scenario::new()
        .battlefield(P0, &[TEMPEST_HARVESTER])
        .hand(P0, &[SHOCK])
        .library(P0, &[OPT])
        .build();
    let who = on(&s, P0, &TEMPEST_HARVESTER);
    let i = ability_index(&s, who, "Draw a card, then discard");
    assert!(activate(&s, P0, who, i, vec![], Payment::default()).is_err());
    let s = with_energy(s, 1);
    let s = resolve_top(&activate(&s, P0, who, i, vec![], Payment::default()).unwrap());
    let shock = s.find_in_hand(P0, &SHOCK).unwrap();
    let s = choose(&s, P0, vec![shock]);
    assert!(s.find_in_hand(P0, &OPT).is_some());
    assert_eq!(s.player(P0).energy(), 0);
}

/// Triton Wavebreaker: prowess is its own only while it's a creature; as an
/// Aura the enchanted creature has it instead.
#[test]
fn triton_wavebreaker_has_prowess_as_a_creature() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[TRITON_WAVEBREAKER, GRIZZLY_BEARS])
            .hand(P0, &[TRITON_WAVEBREAKER, SHOCK]),
        P0,
    )
    .build();
    let triton = on(&s, P0, &TRITON_WAVEBREAKER);
    let bears = on(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_stack(&cast_bestowed(&s, P0, &TRITON_WAVEBREAKER, bears));
    assert_eq!(pt(&s, bears), (3, 3));
    // The bestowed one was an enchantment spell, not a creature spell.
    assert_eq!(pt(&s, triton), (2, 2));
    let s = from_pool(&s, P0, &SHOCK, vec![Target::Player(P1)]);
    assert_eq!(s.stack.len(), 3, "the creature and the enchanted creature");
    let s = resolve_stack(&s);
    assert_eq!(pt(&s, bears), (4, 4));
    assert_eq!(pt(&s, triton), (3, 3));
}

/// Its Aura left alone is a creature again, with prowess.
#[test]
fn triton_wavebreaker_left_alone_gains_prowess_again() {
    let s = plenty(
        Scenario::new()
            .hand(P0, &[TRITON_WAVEBREAKER, MURDER, SHOCK])
            .battlefield(P0, &[BEAR_CUB]),
        P0,
    )
    .build();
    let bear = on(&s, P0, &BEAR_CUB);
    let s = cast_bestowed(&s, P0, &TRITON_WAVEBREAKER, bear);
    let aura = on(&s, P0, &TRITON_WAVEBREAKER);
    let s = resolve_stack(&from_pool(&s, P0, &MURDER, vec![Target::Object(bear)]));
    assert_eq!(pt(&s, aura), (1, 1));
    let s = from_pool(&s, P0, &SHOCK, vec![Target::Player(P1)]);
    assert_eq!(s.stack.len(), 2);
    assert_eq!(pt(&resolve_stack(&s), aura), (2, 2));
}

/// Utter Insignificance: a 1/1 without abilities that keeps its types, then
/// exiled for {2}{C}.
#[test]
fn utter_insignificance_shrinks_then_exiles() {
    let s = plenty(
        Scenario::new()
            .hand(P0, &[UTTER_INSIGNIFICANCE])
            .battlefield(P1, &[SERRA_ANGEL]),
        P0,
    )
    .build();
    let angel = on(&s, P1, &SERRA_ANGEL);
    let s = resolve_top(&from_pool(
        &s,
        P0,
        &UTTER_INSIGNIFICANCE,
        vec![Target::Object(angel)],
    ));
    assert_eq!(pt(&s, angel), (1, 1));
    assert!(!s.has_keyword(angel, Keyword::Flying));
    assert!(s.characteristics(angel).unwrap().has_subtype("Angel"));
    let aura = on(&s, P0, &UTTER_INSIGNIFICANCE);
    let i = ability_index(&s, aura, "Exile enchanted creature");
    let mut no_c = s.clone();
    no_c.player_mut(P0)
        .mana_pool
        .units
        .retain(|u| u.kind != ManaType::Colorless);
    assert!(
        activate(&no_c, P0, aura, i, vec![], Payment::from_pool()).is_err(),
        "{{C}} is colorless mana"
    );
    let s = resolve_top(&activate(&s, P0, aura, i, vec![], Payment::from_pool()).unwrap());
    exiled(&s, &SERRA_ANGEL);
}

/// Hydroelectric Specimen takes an instant's single target over, if it may
/// and if that spell can target it.
#[test]
fn hydroelectric_specimen_takes_the_target_over() {
    let specimen = HYDROELECTRIC_SPECIMEN_HYDROELECTRIC_LABORATORY;
    let s = p1_casts(
        Scenario::new().hand(P0, std::slice::from_ref(&specimen)),
        &SHOCK,
        vec![Target::Player(P0)],
    );
    let shock = Target::Object(spell_at(&s, 0));
    let s = resolve_top(&from_pool(&s, P0, &specimen, vec![]));
    let mine = on(&s, P0, &specimen);
    let s = resolve_top(&choose_targets(&s, P0, vec![shock]));
    let declined = resolve_stack(&option(&s, P0, 0));
    assert_eq!(declined.player(P0).life, 18);
    let mut s = option(&s, P0, 1);
    if s.pending.is_some() {
        s = choose_targets(&s, P0, vec![Target::Object(mine)]);
    }
    let s = resolve_stack(&s);
    assert_eq!(s.player(P0).life, 20);
    assert_eq!(s.object(mine).unwrap().damage, 2);
}

#[test]
fn hydroelectric_specimen_cant_become_an_illegal_target() {
    let specimen = HYDROELECTRIC_SPECIMEN_HYDROELECTRIC_LABORATORY;
    // Demystify: destroy target enchantment.
    let s = Scenario::new()
        .hand(P0, std::slice::from_ref(&specimen))
        .battlefield(P0, &[GLORIOUS_ANTHEM])
        .active_player(P1)
        .hand(P1, &[DEMYSTIFY]);
    let s = plenty(plenty(s, P0), P1).build();
    let anthem = on(&s, P0, &GLORIOUS_ANTHEM);
    let s = from_pool(&s, P1, &DEMYSTIFY, vec![Target::Object(anthem)]);
    let s = act(&s, GameAction::pass(P1));
    let spell = Target::Object(spell_at(&s, 0));
    let s = resolve_top(&from_pool(&s, P0, &specimen, vec![]));
    let mut s = resolve_top(&choose_targets(&s, P0, vec![spell]));
    if s.pending.is_some() {
        s = option(&s, P0, 1);
    }
    assert!(s.pending.is_none());
    let s = resolve_stack(&s);
    assert!(s.find_in_graveyard(P0, &GLORIOUS_ANTHEM).is_some());
}

/// Hydroelectric Laboratory and Soporific Springs: 3 life, or tapped.
#[test]
fn blue_modal_lands_enter_tapped_unless_three_life_is_paid() {
    for card in [
        HYDROELECTRIC_SPECIMEN_HYDROELECTRIC_LABORATORY,
        SINK_INTO_STUPOR_SOPORIFIC_SPRINGS,
    ] {
        let s = Scenario::new()
            .hand(P0, std::slice::from_ref(&card))
            .build();
        let id = s.find_in_hand(P0, &card).unwrap();
        let s = act(&s, GameAction::play_land(P0, id).back_face(true).build());
        let outcomes: Vec<(i32, bool)> = (0..2)
            .map(|i| {
                let s = option(&s, P0, i);
                let land = on(&s, P0, &card);
                (s.player(P0).life, s.object(land).unwrap().tapped)
            })
            .collect();
        assert!(outcomes.contains(&(17, false)), "{outcomes:?}");
        assert!(outcomes.contains(&(20, true)), "{outcomes:?}");
    }
}

/// Sink into Stupor: an opponent's spell or nonland permanent.
#[test]
fn sink_into_stupor_returns_an_opponents_spell_or_permanent() {
    let sink = SINK_INTO_STUPOR_SOPORIFIC_SPRINGS;
    let s = p1_casts(
        Scenario::new()
            .hand(P0, &[sink.clone(), SHOCK])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[SERRA_ANGEL, ISLAND]),
        &GREAT_SABLE_STAG,
        vec![],
    );
    let stag = Target::Object(spell_at(&s, 0));
    let returned = resolve_top(&from_pool(&s, P0, &sink, vec![stag]));
    assert!(returned.find_in_hand(P1, &GREAT_SABLE_STAG).is_some());
    let angel = Target::Object(on(&s, P1, &SERRA_ANGEL));
    let returned = resolve_top(&from_pool(&s, P0, &sink, vec![angel]));
    assert!(returned.find_in_hand(P1, &SERRA_ANGEL).is_some());

    let s = from_pool(&s, P0, &SHOCK, vec![Target::Player(P1)]);
    for refused in [
        spell_at(&s, 1),
        on(&s, P0, &GRIZZLY_BEARS),
        on(&s, P1, &ISLAND),
    ] {
        let targets = vec![Target::Object(refused)];
        assert!(try_cast(&s, P0, &sink, targets, Payment::from_pool()).is_err());
    }
}

/// Tamiyo, Inquisitive Student investigates as she attacks, and returns
/// transformed on the third card drawn in a turn.
#[test]
fn tamiyo_inquisitive_student_transforms_on_the_third_draw() {
    let tamiyo = TAMIYO_INQUISITIVE_STUDENT_TAMIYO_SEASONED_SCHOLAR;
    let s = plenty(
        Scenario::new()
            .battlefield(P0, std::slice::from_ref(&tamiyo))
            .hand(P0, &[DIVINATION, OPT])
            .unknown_library(P0, 5),
        P0,
    )
    .build();
    let front = on(&s, P0, &tamiyo);
    let s = resolve_stack(&from_pool(&s, P0, &DIVINATION, vec![]));
    assert_eq!(on(&s, P0, &tamiyo), front, "two cards");
    let mut s = resolve_top(&from_pool(&s, P0, &OPT, vec![]));
    if s.pending.is_some() {
        s = keep_all(&s);
    }
    let s = resolve_stack(&s);
    let back = on(&s, P0, &tamiyo);
    assert_eq!(face_name(&s, back), "Tamiyo, Seasoned Scholar");
    assert_eq!(s.object(back).unwrap().counter(&CounterKind::Loyalty), 2);
    assert_eq!(
        s.characteristics(back).unwrap().colors.len(),
        2,
        "green and blue"
    );
}

#[test]
fn tamiyo_inquisitive_student_investigates_as_she_attacks() {
    let tamiyo = TAMIYO_INQUISITIVE_STUDENT_TAMIYO_SEASONED_SCHOLAR;
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, std::slice::from_ref(&tamiyo))
        .build();
    let id = on(&s, P0, &tamiyo);
    let s = resolve_top(&attack(&s, P0, &[id], P1));
    on(&s, P0, &token_ids::CLUE);
}

/// Tamiyo, Seasoned Scholar's -3 adds mana only for a green card.
#[test]
fn tamiyo_seasoned_scholar_adds_mana_for_a_green_card() {
    let tamiyo = TAMIYO_INQUISITIVE_STUDENT_TAMIYO_SEASONED_SCHOLAR;
    let s = Scenario::new()
        .battlefield_transformed(P0, std::slice::from_ref(&tamiyo))
        .counters(P0, &tamiyo, CounterKind::Loyalty, 5)
        .graveyard(P0, &[GIANT_GROWTH, OPT, GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .build();
    let id = on(&s, P0, &tamiyo);
    let minus = |card: &OracleId| {
        let card = Target::Object(s.find_in_graveyard(P0, card).unwrap());
        let i = ability_index(&s, id, "Return target instant or sorcery");
        activate(&s, P0, id, i, vec![card], Payment::default()).map(|s| resolve_top(&s))
    };
    assert!(minus(&GRIZZLY_BEARS).is_err());
    let blue = minus(&OPT).unwrap();
    assert!(blue.find_in_hand(P0, &OPT).is_some());
    assert!(blue.pending.is_none());
    assert!(blue.player(P0).mana_pool.units.is_empty());
    let green = minus(&GIANT_GROWTH).unwrap();
    assert!(green.find_in_hand(P0, &GIANT_GROWTH).is_some());
    let red = option(&green, P0, 3);
    assert_eq!(red.player(P0).mana_pool.units[0].kind, ManaType::Red);

    // -7: half of five, rounded up, and no maximum hand size.
    let i = ability_index(&s, id, "Draw cards equal to half");
    let s = resolve_top(&activate(&s, P0, id, i, vec![], Payment::default()).unwrap());
    assert_eq!(s.player(P0).hand.len(), 3);
    assert_eq!(s.max_hand_size(P0), None);
}

/// Tamiyo, Seasoned Scholar's +2 weakens the opponent's attackers.
#[test]
fn tamiyo_seasoned_scholar_weakens_attackers_of_hers() {
    let tamiyo = TAMIYO_INQUISITIVE_STUDENT_TAMIYO_SEASONED_SCHOLAR;
    let s = Scenario::new()
        .turn(2)
        .battlefield_transformed(P0, std::slice::from_ref(&tamiyo))
        .battlefield(P1, &[SERRA_ANGEL])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let id = on(&s, P0, &tamiyo);
    let angel = on(&s, P1, &SERRA_ANGEL);
    let i = ability_index(&s, id, "Until your next turn");
    let s = resolve_top(&activate(&s, P0, id, i, vec![], Payment::default()).unwrap());
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let attack = AttackDeclaration {
        attacker: angel,
        target: AttackTarget::Planeswalker(id),
    };
    let s = act(&s, GameAction::declare_attackers(P1, vec![attack]).build());
    assert_eq!(pt(&resolve_top(&s), angel), (3, 4));
}

/// Estrid's Invocation: a copy that may leave and come back at your upkeep,
/// copying something else or nothing.
#[test]
fn estrids_invocation_blinks_into_another_copy() {
    let s = plenty(
        Scenario::new()
            .turn(2)
            .hand(P0, &[ESTRIDS_INVOCATION])
            .battlefield(P0, &[GLORIOUS_ANTHEM, CASTLE, GRIZZLY_BEARS])
            .battlefield(P1, &[BLOOD_MOON])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5),
        P0,
    )
    .build();
    let bears = on(&s, P0, &GRIZZLY_BEARS);
    let anthem = on(&s, P0, &GLORIOUS_ANTHEM);
    let s = resolve_top(&from_pool(&s, P0, &ESTRIDS_INVOCATION, vec![]));
    let moon = on(&s, P1, &BLOOD_MOON);
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![moon]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "only an enchantment you control"
    );
    // Copying nothing, it has no ability.
    let nothing = choose(&s, P0, vec![]);
    let blank = on(&nothing, P0, &ESTRIDS_INVOCATION);
    assert!(
        !nothing
            .ability_list(blank)
            .iter()
            .any(|a| matches!(a, Ability::Triggered(_)))
    );

    let s = choose(&s, P0, vec![anthem]);
    // Two Anthems (Castle's +0/+2 is on both sides).
    assert_eq!(pt(&s, bears), (4, 6));
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    let stays = option(&s, P0, 0);
    assert_eq!(pt(&stays, bears), (4, 6));
    let s = option(&s, P0, 1);
    let castle = on(&s, P0, &CASTLE);
    let s = choose(&s, P0, vec![castle]);
    assert_eq!(s.find_all_on_battlefield(P0, &CASTLE).len(), 2);
    assert_eq!(s.find_all_on_battlefield(P0, &GLORIOUS_ANTHEM).len(), 1);
}

/// Kappa Cannoneer: itself and each other artifact of yours, not the
/// opponent's.
#[test]
fn kappa_cannoneer_grows_with_artifacts() {
    let s = plenty(
        Scenario::new()
            .hand(P0, &[KAPPA_CANNONEER, SOL_RING])
            .battlefield(P0, &[ORNITHOPTER, ORNITHOPTER, ORNITHOPTER]),
        P0,
    )
    .build();
    let mut s = s;
    // Improvise: {5}{U} with three artifacts and three mana.
    s.player_mut(P0)
        .mana_pool
        .units
        .retain(|u| matches!(u.kind, ManaType::Blue));
    let blue = s.player(P0).mana_pool.units.len();
    let thopters = s.find_all_on_battlefield(P0, &ORNITHOPTER);
    let payment = Payment {
        additional: vec![AdditionalCost::Improvise(thopters)],
        ..Payment::from_pool()
    };
    let s = cast(&s, P0, &KAPPA_CANNONEER, vec![], payment);
    assert_eq!(s.player(P0).mana_pool.units.len(), blue - 3);
    let s = resolve_stack(&s);
    let kappa = on(&s, P0, &KAPPA_CANNONEER);
    assert_eq!(pt(&s, kappa), (5, 5));
    assert!(s.cant_be_blocked(kappa));
    let s = resolve_stack(&from_pool(&s, P0, &SOL_RING, vec![]));
    assert_eq!(pt(&s, kappa), (6, 6));
}

#[test]
fn kappa_cannoneer_ignores_the_opponents_artifacts() {
    let s = plenty(
        Scenario::new()
            .active_player(P1)
            .battlefield(P0, &[KAPPA_CANNONEER])
            .hand(P1, &[SOL_RING, SHOCK]),
        P1,
    )
    .build();
    let kappa = on(&s, P0, &KAPPA_CANNONEER);
    let s = resolve_top(&from_pool(&s, P1, &SOL_RING, vec![]));
    assert!(s.stack.is_empty());
    assert!(!s.cant_be_blocked(kappa));
    // Ward {4}.
    let s = from_pool(&s, P1, &SHOCK, vec![Target::Object(kappa)]);
    let s = pay(&resolve_top(&s), P1, None);
    assert!(s.find_in_graveyard(P1, &SHOCK).is_some());
    assert_eq!(s.object(kappa).unwrap().damage, 0);
}

/// Reef Worm: a Fish, a Whale, a Kraken.
#[test]
fn reef_worm_becomes_bigger_and_bigger() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[REEF_WORM])
            .hand(P0, &[MURDER, MURDER, MURDER]),
        P0,
    )
    .mana(P0, ManaType::Black, 9)
    .build();
    let mut s = s;
    let mut dying = REEF_WORM;
    for (next, size) in [
        (token_ids::FISH_3_3_BLUE, (3, 3)),
        (token_ids::WHALE, (6, 6)),
        (token_ids::KRAKEN_9_9_BLUE, (9, 9)),
    ] {
        let id = on(&s, P0, &dying);
        s = resolve_stack(&from_pool(&s, P0, &MURDER, vec![Target::Object(id)]));
        assert_eq!(pt(&s, on(&s, P0, &next)), size);
        dying = next;
    }
}

/// Flusterstorm: storm counts both players' spells, countered ones too, and
/// each copy asks for its own {1}.
#[test]
fn flusterstorm_asks_for_one_mana_per_copy() {
    let s = plenty(
        plenty(
            Scenario::new()
                .active_player(P1)
                .hand(P1, &[SHOCK, GRIZZLY_BEARS])
                .hand(P0, &[FLUSTERSTORM]),
            P0,
        ),
        P1,
    )
    .build();
    let s = resolve_top(&from_pool(&s, P1, &GRIZZLY_BEARS, vec![]));
    let s = from_pool(&s, P1, &SHOCK, vec![Target::Player(P0)]);
    let s = act(&s, GameAction::pass(P1));
    let shock = spell_at(&s, 0);
    let s = from_pool(&s, P0, &FLUSTERSTORM, vec![Target::Object(shock)]);
    // Two spells before it: two copies, three demands.
    let mut s = s;
    let mut asked = 0;
    for _ in 0..20 {
        s = match &s.pending {
            Some(Decision::EffectChoice {
                choice: EffectChoice::NewTargets { .. },
                ..
            }) => choose_targets(&s, P0, vec![Target::Object(shock)]),
            Some(Decision::EffectChoice {
                choice: EffectChoice::PayCost { .. },
                ..
            }) => {
                asked += 1;
                pay(&s, P1, (asked < 3).then(Payment::from_pool))
            }
            None if !s.stack.is_empty() => resolve_top(&s),
            _ => break,
        };
    }
    assert_eq!(asked, 3);
    assert!(s.find_in_graveyard(P1, &SHOCK).is_some());
    assert_eq!(s.player(P0).life, 20);
}

/// Estrid's Invocation as a copy of an Aura: its controller chooses what it
/// enchants, untargeted.
#[test]
fn estrids_invocation_copies_an_aura() {
    let s = plenty(
        Scenario::new()
            .hand(P0, &[ESTRIDS_INVOCATION])
            .battlefield(P1, &[GRIZZLY_BEARS, SERRA_ANGEL])
            .attached(P0, &PACIFISM, P1, &GRIZZLY_BEARS),
        P0,
    )
    .build();
    let pacifism = on(&s, P0, &PACIFISM);
    let angel = on(&s, P1, &SERRA_ANGEL);
    let s = resolve_top(&from_pool(&s, P0, &ESTRIDS_INVOCATION, vec![]));
    let s = choose(&s, P0, vec![pacifism]);
    let s = choose(&s, P0, vec![angel]);
    let auras = s.find_all_on_battlefield(P0, &PACIFISM);
    assert_eq!(auras.len(), 2);
    assert!(
        auras
            .iter()
            .any(|a| s.object(*a).unwrap().attached_to == Some(angel))
    );
}

/// Copy Enchantment copying an Aura asks the same.
#[test]
fn copy_enchantment_as_an_aura_asks_what_it_enchants() {
    let s = plenty(
        Scenario::new()
            .hand(P0, &[COPY_ENCHANTMENT])
            .battlefield(P1, &[GRIZZLY_BEARS, SERRA_ANGEL])
            .attached(P0, &PACIFISM, P1, &GRIZZLY_BEARS),
        P0,
    )
    .build();
    let pacifism = on(&s, P0, &PACIFISM);
    let angel = on(&s, P1, &SERRA_ANGEL);
    let s = resolve_top(&from_pool(&s, P0, &COPY_ENCHANTMENT, vec![]));
    let s = choose(&choose(&s, P0, vec![pacifism]), P0, vec![angel]);
    assert!(
        s.find_all_on_battlefield(P0, &PACIFISM)
            .iter()
            .any(|a| s.object(*a).unwrap().attached_to == Some(angel))
    );
}

/// Volatile Stormdrake: the exchange, then {E}{E}{E}{E} and the creature's
/// mana value in {E} to keep it.
#[test]
fn volatile_stormdrake_exchanges_itself_for_a_creature() {
    let s = plenty(
        Scenario::new()
            .hand(P0, &[VOLATILE_STORMDRAKE])
            .battlefield(P1, &[GRIZZLY_BEARS, SERRA_ANGEL]),
        P0,
    )
    .build();
    let entered = resolve_top(&from_pool(&s, P0, &VOLATILE_STORMDRAKE, vec![]));
    let drake = on(&entered, P0, &VOLATILE_STORMDRAKE);
    let take = |card: &OracleId| {
        let target = on(&entered, P1, card);
        let s = choose_targets(&entered, P0, vec![Target::Object(target)]);
        (resolve_top(&s), target)
    };

    let (s, bears) = take(&GRIZZLY_BEARS);
    assert_eq!(s.object(drake).unwrap().controller, P1);
    assert_eq!(s.object(bears).unwrap().controller, P0);
    assert_eq!(s.player(P0).energy(), 4);
    let paid = option(&s, P0, 0);
    assert_eq!(paid.player(P0).energy(), 2);
    assert_eq!(paid.object(bears).unwrap().controller, P0);
    let declined = option(&s, P0, 1);
    assert_eq!(declined.player(P0).energy(), 4);
    assert!(declined.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert_eq!(declined.object(drake).unwrap().controller, P1);

    // Five for the Angel: more than the four gotten.
    let (s, _) = take(&SERRA_ANGEL);
    let s = if s.pending.is_some() {
        option(&s, P0, 1)
    } else {
        s
    };
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    assert_eq!(s.player(P0).energy(), 4);
}

/// Volatile Stormdrake gone before its trigger resolves: nothing happens.
#[test]
fn volatile_stormdrake_does_nothing_without_the_exchange() {
    let s = plenty(
        plenty(
            Scenario::new()
                .hand(P0, &[VOLATILE_STORMDRAKE])
                .hand(P1, &[LIGHTNING_BOLT])
                .battlefield(P1, &[GRIZZLY_BEARS]),
            P0,
        ),
        P1,
    )
    .build();
    let s = resolve_top(&from_pool(&s, P0, &VOLATILE_STORMDRAKE, vec![]));
    let (drake, bears) = (on(&s, P0, &VOLATILE_STORMDRAKE), on(&s, P1, &GRIZZLY_BEARS));
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    // A spell may target it.
    let s = act(&s, GameAction::pass(P0));
    let s = from_pool(&s, P1, &LIGHTNING_BOLT, vec![Target::Object(drake)]);
    let s = resolve_stack(&s);
    assert!(s.pending.is_none(), "{:?}", s.pending);
    assert_eq!(s.object(bears).unwrap().controller, P1);
    assert_eq!(s.player(P0).energy(), 0);
}

/// Volatile Stormdrake can't be the target of opponents' abilities.
#[test]
fn volatile_stormdrake_has_hexproof_from_abilities() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[VOLATILE_STORMDRAKE, GRIZZLY_BEARS])
        .battlefield(P1, &[PRODIGAL_SORCERER])
        .build();
    let ping = |card: &OracleId| {
        use_ability(
            &s,
            P1,
            &PRODIGAL_SORCERER,
            "1 damage",
            vec![Target::Object(on(&s, P0, card))],
        )
    };
    assert!(ping(&VOLATILE_STORMDRAKE).is_err());
    assert!(ping(&GRIZZLY_BEARS).is_ok());
}

/// Shadow of the Second Sun: after the enchanted player's postcombat main
/// phase, another untap, upkeep and draw, then the end step.
#[test]
fn shadow_of_the_second_sun_adds_a_beginning_phase() {
    let s = plenty(
        // Not turn 1, whose draw step the first player skips (103.8a).
        Scenario::new()
            .turn(3)
            .hand(P0, &[SHADOW_OF_THE_SECOND_SUN])
            .library(P0, &[FOREST, FOREST, FOREST])
            .library(P1, &[FOREST, FOREST, FOREST]),
        P0,
    )
    .build();
    let s = resolve_stack(&from_pool(
        &s,
        P0,
        &SHADOW_OF_THE_SECOND_SUN,
        vec![Target::Player(P0)],
    ));
    let turn = s.turn.number;
    let hand = s.player(P0).hand.len();
    let s = advance_until(&s, |s| !s.stack.is_empty());
    assert_eq!(s.turn.step, Step::PostcombatMain);
    let s = advance_until(&s, |s| s.turn.step == Step::Upkeep);
    assert_eq!((s.turn.number, s.turn.active_player), (turn, P0));
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert_eq!(s.turn.number, turn);
    assert_eq!(s.player(P0).hand.len(), hand + 1);
    // The other player's turn has none.
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert!(s.stack.is_empty());
}
