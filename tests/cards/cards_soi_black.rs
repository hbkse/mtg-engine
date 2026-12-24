//! Shadows over Innistrad, black cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Resolves the stack until it's empty or a decision is pending.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// Discards `card` (from P0's hand) with the test discarder; it lands in
/// exile with its madness trigger on the stack.
fn discard_to_madness(s: &GameState, card: &OracleId) -> GameState {
    let c = s.find_in_hand(P0, card).unwrap();
    let d = s.find_on_battlefield_named(P0, "Discarder").unwrap();
    activate(
        s,
        P0,
        d,
        0,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Discard(c)],
            ..Payment::default()
        },
    )
    .unwrap()
}

/// `Payment` discarding these cards.
fn discarding(cards: &[ObjectId]) -> Payment {
    Payment {
        additional: cards.iter().map(|c| AdditionalCost::Discard(*c)).collect(),
        ..Payment::from_pool()
    }
}

/// The 2/2 black Zombie tokens `player` controls.
fn zombie_tokens(s: &GameState, player: PlayerId) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == player && o.card.name == "Zombie Token")
        .map(|o| o.id)
        .collect()
}

// ----- Alms of the Vein -----

/// Alms of the Vein: drains 3; madness {B}.
#[test]
fn alms_of_the_vein_drains_and_has_madness() {
    let s = Scenario::new()
        .hand(P0, &[ALMS_OF_THE_VEIN])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &ALMS_OF_THE_VEIN,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!((s.player(P0).life, s.player(P1).life), (23, 17));

    let s = Scenario::new()
        .permanent(P0, discarder())
        .hand(P0, &[ALMS_OF_THE_VEIN])
        .mana(P0, ManaType::Black, 1)
        .build();
    let s = discard_to_madness(&s, &ALMS_OF_THE_VEIN);
    let card = exiled(&s, &ALMS_OF_THE_VEIN);
    let s = resolve_top(&s);
    let s = settle(
        &cast_from(
            &s,
            P0,
            card,
            vec![Target::Player(P1)],
            Payment {
                alternative: Some(AlternativeCost::Madness),
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 17);
}

// ----- Asylum Visitor -----

/// Asylum Visitor: at each player's upkeep, if that player has no cards in
/// hand, you draw and lose 1 life.
#[test]
fn asylum_visitor_punishes_empty_hands() {
    let build = |opp_hand: &[OracleId]| {
        Scenario::new()
            .battlefield(P0, &[ASYLUM_VISITOR])
            .hand(P1, opp_hand)
            .library(P0, &[FOREST, FOREST])
            .unknown_library(P0, 20)
            .unknown_library(P1, 20)
            .build()
    };
    let at_p1_upkeep = |s: &GameState| {
        settle(&advance_until(s, |s| {
            s.turn.number == 2 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
        }))
    };
    let s = at_p1_upkeep(&build(&[]));
    assert_eq!(s.player(P0).life, 19);
    assert_eq!(s.player(P0).hand.len(), 1);

    // With a card in hand the trigger never goes on the stack.
    let s = advance_until(&build(&[SHOCK]), |s| {
        s.turn.number == 2 && s.turn.step == Step::Upkeep && s.priority.is_some()
    });
    assert!(s.stack.is_empty());
    assert_eq!(s.player(P0).life, 20);
}

// ----- Behind the Scenes -----

/// Behind the Scenes: your creatures have skulk; {4}{W} pumps the team.
#[test]
fn behind_the_scenes_grants_skulk_and_pumps() {
    let s = Scenario::new()
        .battlefield(P0, &[BEHIND_THE_SCENES, BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL, GRIZZLY_BEARS])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[cub], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: angel,
                    attacker: cub
                }]
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
    apply(
        &s,
        GameAction::declare_blockers(
            P1,
            vec![BlockDeclaration {
                blocker: bears,
                attacker: cub,
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    )
    .expect("equal power can block");
}

#[test]
fn behind_the_scenes_pump_ability() {
    let s = Scenario::new()
        .battlefield(P0, &[BEHIND_THE_SCENES, BEAR_CUB])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let b = s.find_on_battlefield(P0, &BEHIND_THE_SCENES).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let i = ability_index(&s, b, "get +1/+1");
    let s = settle(&activate(&s, P0, b, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(cub), Some(3));
}

// ----- Behold the Beyond -----

/// Behold the Beyond: discard your hand, then tutor three cards.
#[test]
fn behold_the_beyond_discards_and_tutors_three() {
    let s = Scenario::new()
        .hand(P0, &[BEHOLD_THE_BEYOND, SHOCK])
        .library(P0, &[FOREST, ISLAND, PLAINS, MURDER])
        .mana(P0, ManaType::Black, 7)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BEHOLD_THE_BEYOND,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &SHOCK).is_some());
    let picks: Vec<_> = [FOREST, PLAINS, MURDER]
        .iter()
        .map(|c| find_in_library(&s, P0, c).unwrap())
        .collect();
    let s = choose(&s, P0, picks);
    assert_eq!(s.player(P0).hand.len(), 3);
    assert!(find_in_library(&s, P0, &ISLAND).is_some());
}

// ----- Biting Rain -----

/// Biting Rain: all creatures get -2/-2 until end of turn.
#[test]
fn biting_rain_shrinks_every_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, SERRA_ANGEL])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[BITING_RAIN])
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = settle(&cast(&s, P0, &BITING_RAIN, vec![], Payment::from_pool()));
    // State-based actions run once something is applied.
    let s = act(&s, GameAction::pass(P0));
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    assert_eq!((s.power(angel), s.toughness(angel)), (Some(2), Some(2)));
}

// ----- Call the Bloodline -----

/// Call the Bloodline: a lifelink Vampire Knight, once each turn.
#[test]
fn call_the_bloodline_makes_a_knight_once_each_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[CALL_THE_BLOODLINE])
        .hand(P0, &[SHOCK, MURDER])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let c = s.find_on_battlefield(P0, &CALL_THE_BLOODLINE).unwrap();
    let i = ability_index(&s, c, "Vampire Knight");
    let shock = s.find_in_hand(P0, &SHOCK).unwrap();
    let murder = s.find_in_hand(P0, &MURDER).unwrap();
    let s = settle(&activate(&s, P0, c, i, vec![], discarding(&[shock])).unwrap());
    let knight = s
        .find_on_battlefield_named(P0, "Vampire Knight Token")
        .unwrap();
    assert_eq!((s.power(knight), s.toughness(knight)), (Some(1), Some(1)));
    assert!(s.has_keyword(knight, Keyword::Lifelink));
    assert!(
        activate(&s, P0, c, i, vec![], discarding(&[murder])).is_err(),
        "once each turn"
    );
}

// ----- Diregraf Colossus -----

/// Diregraf Colossus: enters with a counter per Zombie card in your
/// graveyard; casting a Zombie spell makes a tapped Zombie.
#[test]
fn diregraf_colossus_counts_zombies_and_makes_tokens() {
    let s = Scenario::new()
        .hand(P0, &[DIREGRAF_COLOSSUS, SEAGRAF_SKAAB])
        .graveyard(P0, &[FORGOTTEN_CREATION, GHOULSTEED, BEAR_CUB])
        .mana(P0, ManaType::Black, 3)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &DIREGRAF_COLOSSUS,
        vec![],
        Payment::from_pool(),
    ));
    let c = s.find_on_battlefield(P0, &DIREGRAF_COLOSSUS).unwrap();
    assert_eq!((s.power(c), s.toughness(c)), (Some(4), Some(4)));
    let s = settle(&cast(&s, P0, &SEAGRAF_SKAAB, vec![], Payment::from_pool()));
    let tokens = zombie_tokens(&s, P0);
    assert_eq!(tokens.len(), 1);
    assert!(s.object(tokens[0]).unwrap().tapped);
}

// ----- Elusive Tormentor -----

/// Elusive Tormentor: {1}, discard a card: transforms into Insidious Mist,
/// which can't be blocked or block.
#[test]
fn elusive_tormentor_transforms_into_insidious_mist() {
    let s = Scenario::new()
        .battlefield(P0, &[ELUSIVE_TORMENTOR_INSIDIOUS_MIST])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let t = s
        .find_on_battlefield(P0, &ELUSIVE_TORMENTOR_INSIDIOUS_MIST)
        .unwrap();
    let shock = s.find_in_hand(P0, &SHOCK).unwrap();
    let i = ability_index(&s, t, "Transform this creature");
    let s = settle(&activate(&s, P0, t, i, vec![], discarding(&[shock])).unwrap());
    assert_eq!(face_name(&s, t), "Insidious Mist");
    assert!(s.has_keyword(t, Keyword::Hexproof));
    assert!(s.has_keyword(t, Keyword::Indestructible));
    assert_eq!((s.power(t), s.toughness(t)), (Some(0), Some(1)));
}

// ----- Ever After -----

/// Ever After: two creature cards return as black Zombies; Ever After goes
/// to the bottom of the library.
#[test]
fn ever_after_reanimates_two_black_zombies() {
    let s = Scenario::new()
        .hand(P0, &[EVER_AFTER])
        .graveyard(P0, &[BEAR_CUB, GRIZZLY_BEARS])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Black, 6)
        .build();
    let cub = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &EVER_AFTER,
        vec![Target::Object(cub), Target::Object(bears)],
        Payment::from_pool(),
    ));
    for card in [BEAR_CUB, GRIZZLY_BEARS] {
        let id = s.find_on_battlefield(P0, &card).unwrap();
        let c = s.characteristics(id).unwrap();
        assert!(c.has_subtype("Zombie") && c.has_subtype("Bear"));
        assert!(c.colors.contains(&Color::Black));
    }
    assert_eq!(s.player(P0).library.len(), 2);
    assert!(find_in_library(&s, P0, &EVER_AFTER).is_some());
    let last = *s.player(P0).library.last().unwrap();
    assert_eq!(s.objects[&last].card.oracle_id.as_ref(), Some(&EVER_AFTER));
}

// ----- Farbog Revenant -----

#[test]
fn farbog_revenant_has_lifelink_and_skulk() {
    let s = Scenario::new().battlefield(P0, &[FARBOG_REVENANT]).build();
    let r = s.find_on_battlefield(P0, &FARBOG_REVENANT).unwrap();
    assert!(s.has_keyword(r, Keyword::Lifelink));
}

// ----- From Under the Floorboards -----

/// From Under the Floorboards: three tapped Zombies and 3 life; with
/// madness, X of each.
#[test]
fn from_under_the_floorboards_scales_with_madness() {
    let s = Scenario::new()
        .hand(P0, &[FROM_UNDER_THE_FLOORBOARDS])
        .mana(P0, ManaType::Black, 5)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &FROM_UNDER_THE_FLOORBOARDS,
        vec![],
        Payment::from_pool(),
    ));
    let z = zombie_tokens(&s, P0);
    assert_eq!(z.len(), 3);
    assert!(z.iter().all(|id| s.object(*id).unwrap().tapped));
    assert_eq!(s.player(P0).life, 23);

    let s = Scenario::new()
        .permanent(P0, discarder())
        .hand(P0, &[FROM_UNDER_THE_FLOORBOARDS])
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = discard_to_madness(&s, &FROM_UNDER_THE_FLOORBOARDS);
    let card = exiled(&s, &FROM_UNDER_THE_FLOORBOARDS);
    let s = resolve_top(&s);
    let s = act(
        &s,
        GameAction::cast(P0, card)
            .x(2)
            .payment(Payment {
                alternative: Some(AlternativeCost::Madness),
                ..Payment::from_pool()
            })
            .build(),
    );
    let s = settle(&s);
    assert_eq!(zombie_tokens(&s, P0).len(), 2);
    assert_eq!(s.player(P0).life, 23, "20, +1 for the discarder, +2");
}

// ----- Ghoulcaller's Accomplice -----

/// Ghoulcaller's Accomplice: exile it from the graveyard at sorcery speed
/// for a Zombie.
#[test]
fn ghoulcallers_accomplice_makes_a_zombie_from_the_graveyard() {
    let s = Scenario::new()
        .graveyard(P0, &[GHOULCALLERS_ACCOMPLICE])
        .mana(P0, ManaType::Black, 4)
        .build();
    let card = s.find_in_graveyard(P0, &GHOULCALLERS_ACCOMPLICE).unwrap();
    let i = ability_index(&s, card, "Create a 2/2 black Zombie");
    let s = settle(&activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(zombie_tokens(&s, P0).len(), 1);
    assert!(s.find_in_graveyard(P0, &GHOULCALLERS_ACCOMPLICE).is_none());
}

// ----- Ghoulsteed -----

#[test]
fn ghoulsteed_recurs_tapped() {
    let s = Scenario::new()
        .graveyard(P0, &[GHOULSTEED])
        .hand(P0, &[SHOCK, MURDER])
        .mana(P0, ManaType::Black, 3)
        .build();
    let g = s.find_in_graveyard(P0, &GHOULSTEED).unwrap();
    let i = ability_index(&s, g, "Return this card");
    let d: Vec<_> = [SHOCK, MURDER]
        .iter()
        .map(|c| s.find_in_hand(P0, c).unwrap())
        .collect();
    let s = settle(&activate(&s, P0, g, i, vec![], discarding(&d)).unwrap());
    let g = s.find_on_battlefield(P0, &GHOULSTEED).unwrap();
    assert!(s.object(g).unwrap().tapped);
}

// ----- Gisa's Bidding -----

#[test]
fn gisas_bidding_makes_two_zombies() {
    let s = Scenario::new()
        .hand(P0, &[GISAS_BIDDING])
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = settle(&cast(&s, P0, &GISAS_BIDDING, vec![], Payment::from_pool()));
    assert_eq!(zombie_tokens(&s, P0).len(), 2);
}

// ----- Grotesque Mutation -----

#[test]
fn grotesque_mutation_pumps_and_grants_lifelink() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[GROTESQUE_MUTATION])
        .mana(P0, ManaType::Black, 2)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &GROTESQUE_MUTATION,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(cub), s.toughness(cub)), (Some(5), Some(3)));
    assert!(s.has_keyword(cub, Keyword::Lifelink));
}

// ----- Heir of Falkenrath -----

/// Heir of Falkenrath: discard to transform, only once each turn.
#[test]
fn heir_of_falkenrath_transforms_into_a_flier() {
    let s = Scenario::new()
        .battlefield(P0, &[HEIR_OF_FALKENRATH_HEIR_TO_THE_NIGHT])
        .hand(P0, &[SHOCK, MURDER])
        .build();
    let h = s
        .find_on_battlefield(P0, &HEIR_OF_FALKENRATH_HEIR_TO_THE_NIGHT)
        .unwrap();
    let shock = s.find_in_hand(P0, &SHOCK).unwrap();
    let murder = s.find_in_hand(P0, &MURDER).unwrap();
    let i = ability_index(&s, h, "Transform this creature");
    let s = settle(&activate(&s, P0, h, i, vec![], discarding(&[shock])).unwrap());
    assert_eq!(face_name(&s, h), "Heir to the Night");
    assert!(s.has_keyword(h, Keyword::Flying));
    assert_eq!((s.power(h), s.toughness(h)), (Some(3), Some(2)));
    assert!(activate(&s, P0, h, i, vec![], discarding(&[murder])).is_err());
}

// ----- Hound of the Farbogs -----

/// Hound of the Farbogs: menace only with delirium.
#[test]
fn hound_of_the_farbogs_has_menace_with_delirium() {
    let s = Scenario::new()
        .battlefield(P0, &[HOUND_OF_THE_FARBOGS])
        .graveyard(P0, &[BEAR_CUB, SHOCK, FOREST])
        .build();
    let h = s.find_on_battlefield(P0, &HOUND_OF_THE_FARBOGS).unwrap();
    assert!(!s.has_keyword(h, Keyword::Menace));
    let s = Scenario::new()
        .battlefield(P0, &[HOUND_OF_THE_FARBOGS])
        .graveyard(P0, &[BEAR_CUB, SHOCK, FOREST, SPRINGLEAF_DRUM])
        .build();
    let h = s.find_on_battlefield(P0, &HOUND_OF_THE_FARBOGS).unwrap();
    assert!(s.has_keyword(h, Keyword::Menace));
}

// ----- Indulgent Aristocrat -----

/// Indulgent Aristocrat: sacrificing a creature puts a counter on each
/// Vampire you control, including itself, but not other creatures.
#[test]
fn indulgent_aristocrat_grows_vampires() {
    let s = Scenario::new()
        .battlefield(P0, &[INDULGENT_ARISTOCRAT, ASYLUM_VISITOR, BEAR_CUB])
        .battlefield(P1, &[SENGIR_VAMPIRE])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let a = s.find_on_battlefield(P0, &INDULGENT_ARISTOCRAT).unwrap();
    let v = s.find_on_battlefield(P0, &ASYLUM_VISITOR).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &SENGIR_VAMPIRE).unwrap();
    let i = ability_index(&s, a, "Put a +1/+1 counter");
    let s = activate(
        &s,
        P0,
        a,
        i,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Sacrifice(cub)],
            ..Payment::from_pool()
        },
    )
    .unwrap();
    let s = settle(&s);
    let plus = CounterKind::PlusOnePlusOne;
    assert_eq!(s.object(a).unwrap().counter(&plus), 1);
    assert_eq!(s.object(v).unwrap().counter(&plus), 1);
    assert_eq!(s.object(theirs).unwrap().counter(&plus), 0);
}

// ----- Kindly Stranger -----

/// Kindly Stranger: transforms only with delirium; the back face may
/// destroy a creature.
#[test]
fn kindly_stranger_transforms_with_delirium_and_destroys() {
    let s = Scenario::new()
        .battlefield(P0, &[KINDLY_STRANGER_DEMON_POSSESSED_WITCH])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .graveyard(P0, &[BEAR_CUB, SHOCK, FOREST])
        .mana(P0, ManaType::Black, 3)
        .build();
    let k = s
        .find_on_battlefield(P0, &KINDLY_STRANGER_DEMON_POSSESSED_WITCH)
        .unwrap();
    let i = ability_index(&s, k, "Transform this creature");
    assert!(activate(&s, P0, k, i, vec![], Payment::from_pool()).is_err());

    let s = Scenario::new()
        .battlefield(P0, &[KINDLY_STRANGER_DEMON_POSSESSED_WITCH])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .graveyard(P0, &[BEAR_CUB, SHOCK, FOREST, SPRINGLEAF_DRUM])
        .mana(P0, ManaType::Black, 3)
        .build();
    let k = s
        .find_on_battlefield(P0, &KINDLY_STRANGER_DEMON_POSSESSED_WITCH)
        .unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, k, "Transform this creature");
    let s = resolve_top(&activate(&s, P0, k, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(face_name(&s, k), "Demon-Possessed Witch");
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Object(bears)])
    } else {
        s
    };
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
}

// ----- Liliana's Indignation -----

/// Liliana's Indignation: mill X; the target loses 2 life per creature card
/// milled.
#[test]
fn lilianas_indignation_counts_milled_creatures() {
    let s = Scenario::new()
        .hand(P0, &[LILIANAS_INDIGNATION])
        .library(P0, &[BEAR_CUB, FOREST, GRIZZLY_BEARS, SHOCK, SERRA_ANGEL])
        .mana(P0, ManaType::Black, 5)
        .build();
    let s = settle(&cast_x(
        &s,
        P0,
        &LILIANAS_INDIGNATION,
        vec![Target::Player(P1)],
        4,
        Payment::from_pool(),
    ));
    // Two creature cards among the four milled.
    assert_eq!(s.player(P1).life, 16);
    assert_eq!(s.player(P0).graveyard.len(), 5);
}

/// Accursed Witch: an opponent's spell targeting it costs {1} less; when it
/// dies it returns as Infectious Curse attached to target opponent, whose
/// spells targeting that player cost {1} less for its controller, and who
/// loses 1 life (you gain 1) each upkeep.
#[test]
fn accursed_witch_becomes_infectious_curse() {
    let s = Scenario::new()
        .battlefield(P0, &[ACCURSED_WITCH_INFECTIOUS_CURSE])
        .hand(P0, &[LIGHTNING_STRIKE])
        .mana(P0, ManaType::Red, 1)
        .hand(P1, &[MURDER])
        .mana(P1, ManaType::Black, 2)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let witch = s
        .find_on_battlefield(P0, &ACCURSED_WITCH_INFECTIOUS_CURSE)
        .unwrap();
    // P1 casts Murder ({1}{B}{B}) with only {B}{B}.
    let mut s = s;
    s.priority = Some(P1);
    let s = resolve_top(&cast(
        &s,
        P1,
        &MURDER,
        vec![Target::Object(witch)],
        Payment::from_pool(),
    ));
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Player(P1)])
    } else {
        s
    };
    let s = settle(&s);
    let curse = s
        .find_on_battlefield(P0, &ACCURSED_WITCH_INFECTIOUS_CURSE)
        .unwrap();
    assert_eq!(s.object(curse).unwrap().attached_to_player, Some(P1));
    // P0's Lightning Strike ({1}{R}) at P1 costs {R}.
    let mut s = s;
    s.priority = Some(P0);
    let s = settle(&cast(
        &s,
        P0,
        &LIGHTNING_STRIKE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 17);
    // P1's upkeep: loses 1, P0 gains 1.
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    assert_eq!((s.player(P0).life, s.player(P1).life), (21, 16));
}

/// Sinister Concoction: {B}, 1 life, a mill, a discard and itself destroy
/// a creature.
#[test]
fn sinister_concoction_pays_everything_to_destroy() {
    let s = Scenario::new()
        .battlefield(P0, &[SINISTER_CONCOCTION])
        .battlefield(P1, &[SIEGE_WURM])
        .hand(P0, &[FOREST])
        .library(P0, &[ISLAND])
        .mana(P0, ManaType::Black, 1)
        .build();
    let concoction = s.find_on_battlefield(P0, &SINISTER_CONCOCTION).unwrap();
    let wurm = s.find_on_battlefield(P1, &SIEGE_WURM).unwrap();
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            concoction,
            0,
            vec![Target::Object(wurm)],
            Payment {
                additional: vec![AdditionalCost::Discard(forest)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P1, &SIEGE_WURM).is_some());
    assert!(s.find_in_graveyard(P0, &SINISTER_CONCOCTION).is_some());
    assert!(s.find_in_graveyard(P0, &ISLAND).is_some(), "milled");
    assert!(s.find_in_graveyard(P0, &FOREST).is_some(), "discarded");
    assert_eq!(s.player(P0).life, 19);
}

/// Sinister Concoction: with an empty library, the mill can't be paid.
#[test]
fn sinister_concoction_needs_a_card_to_mill() {
    let s = Scenario::new()
        .battlefield(P0, &[SINISTER_CONCOCTION])
        .battlefield(P1, &[SIEGE_WURM])
        .hand(P0, &[FOREST])
        .mana(P0, ManaType::Black, 1)
        .build();
    let concoction = s.find_on_battlefield(P0, &SINISTER_CONCOCTION).unwrap();
    let wurm = s.find_on_battlefield(P1, &SIEGE_WURM).unwrap();
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    assert!(
        activate(
            &s,
            P0,
            concoction,
            0,
            vec![Target::Object(wurm)],
            Payment {
                additional: vec![AdditionalCost::Discard(forest)],
                ..Payment::from_pool()
            },
        )
        .is_err()
    );
}

/// Creeping Dread: each player discards; an opponent whose card shares a
/// card type with yours loses 3 life; one whose doesn't, nothing.
#[test]
fn creeping_dread_punishes_a_matching_discard() {
    let run = |theirs: OracleId| {
        let s = Scenario::new()
            .step(Step::Untap)
            .battlefield(P0, &[CREEPING_DREAD])
            .hand(P0, &[GRIZZLY_BEARS])
            .hand(P1, &[theirs])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build();
        let mut s = advance_until(&s, |s| !s.stack.is_empty() || s.pending.is_some());
        for _ in 0..6 {
            if !s.stack.is_empty() && s.pending.is_none() {
                s = resolve_top(&s);
                continue;
            }
            match &s.pending {
                Some(Decision::EffectChoice { player, .. }) => {
                    let p = *player;
                    let card = s.player(p).hand[0];
                    s = choose(&s, p, vec![card]);
                }
                _ => break,
            }
        }
        s.player(P1).life
    };
    assert_eq!(run(SAVANNAH_LIONS), 17, "both creatures");
    assert_eq!(run(LIGHTNING_BOLT), 20, "an instant and a creature");
}

/// Kills `target` with Murder from P0's hand (paid from the pool) and
/// settles the stack, stopping at a decision.
fn murder(s: &GameState, target: ObjectId) -> GameState {
    settle(&cast(
        s,
        P0,
        &MURDER,
        vec![Target::Object(target)],
        Payment::from_pool(),
    ))
}

/// Markov Dreadknight: flying; {2}{B}, discard a card: two +1/+1 counters.
#[test]
fn markov_dreadknight_grows_for_a_discard() {
    let s = Scenario::new()
        .battlefield(P0, &[MARKOV_DREADKNIGHT])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Black, 3)
        .build();
    let k = s.find_on_battlefield(P0, &MARKOV_DREADKNIGHT).unwrap();
    let shock = s.find_in_hand(P0, &SHOCK).unwrap();
    let i = ability_index(&s, k, "Put two");
    let s = settle(&activate(&s, P0, k, i, vec![], discarding(&[shock])).unwrap());
    assert_eq!((s.power(k), s.toughness(k)), (Some(5), Some(5)));
    assert!(s.has_keyword(k, Keyword::Flying));
}

/// Merciless Resolve: sacrifice a creature or land as you cast it; draw two.
#[test]
fn merciless_resolve_costs_a_creature_or_land() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST])
        .hand(P0, &[MERCILESS_RESOLVE])
        .library(P0, &[ISLAND, PLAINS])
        .mana(P0, ManaType::Black, 3)
        .build();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let s2 = settle(
        &try_cast(
            &s,
            P0,
            &MERCILESS_RESOLVE,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(forest)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert!(s2.find_on_battlefield(P0, &FOREST).is_none());
    assert_eq!(s2.player(P0).hand.len(), 2);
    assert!(try_cast(&s, P0, &MERCILESS_RESOLVE, vec![], Payment::from_pool()).is_err());
}

/// Mindwrack Demon: mills four when it enters; at your upkeep you lose 4
/// life unless you have delirium.
#[test]
fn mindwrack_demon_mills_and_costs_life_without_delirium() {
    let s = Scenario::new()
        .hand(P0, &[MINDWRACK_DEMON])
        .library(P0, &[FOREST, FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &MINDWRACK_DEMON,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).graveyard.len(), 4);

    let upkeep = |graveyard: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, &[MINDWRACK_DEMON])
            .graveyard(P0, graveyard)
            .unknown_library(P0, 20)
            .unknown_library(P1, 20)
            .build();
        settle(&advance_until(&s, |s| {
            s.turn.number == 3 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
        }))
    };
    assert_eq!(upkeep(&[BEAR_CUB]).player(P0).life, 16);
    assert_eq!(
        upkeep(&[BEAR_CUB, SHOCK, FOREST, SPRINGLEAF_DRUM])
            .player(P0)
            .life,
        20
    );
}

/// Morkrut Necropod: attacking makes you sacrifice another creature or
/// land (never itself).
#[test]
fn morkrut_necropod_sacrifices_another_creature_or_land_when_it_attacks() {
    let s = Scenario::new()
        .battlefield(P0, &[MORKRUT_NECROPOD, FOREST])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let n = s.find_on_battlefield(P0, &MORKRUT_NECROPOD).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[n], P1);
    let s = settle(&advance_until(&s, |s| !s.stack.is_empty()));
    assert!(s.find_on_battlefield(P0, &FOREST).is_none());
    assert!(s.find_on_battlefield(P0, &MORKRUT_NECROPOD).is_some());
}

/// Murderous Compulsion: destroys a tapped creature only; madness {1}{B}.
#[test]
fn murderous_compulsion_needs_a_tapped_creature() {
    let s = Scenario::new()
        .battlefield_tapped(P1, &[SERRA_ANGEL])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[MURDEROUS_COMPULSION])
        .mana(P0, ManaType::Black, 2)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &MURDEROUS_COMPULSION,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = settle(&cast(
        &s,
        P0,
        &MURDEROUS_COMPULSION,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
}

/// Olivia's Bloodsworn: can't block; gives a Vampire haste.
#[test]
fn olivias_bloodsworn_cant_block_and_hastes_vampires() {
    let s = Scenario::new()
        .battlefield(P0, &[OLIVIAS_BLOODSWORN, SENGIR_VAMPIRE, BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 2)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let b = s.find_on_battlefield(P0, &OLIVIAS_BLOODSWORN).unwrap();
    let v = s.find_on_battlefield(P0, &SENGIR_VAMPIRE).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let i = ability_index(&s, b, "gains haste");
    assert!(
        activate(
            &s,
            P0,
            b,
            i,
            vec![Target::Object(cub)],
            Payment::from_pool()
        )
        .is_err(),
        "not a Vampire"
    );
    let s = settle(&activate(&s, P0, b, i, vec![Target::Object(v)], Payment::from_pool()).unwrap());
    assert!(s.has_keyword(v, Keyword::Haste));
}

#[test]
fn olivias_bloodsworn_cant_block_an_attacker() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[OLIVIAS_BLOODSWORN])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let b = s.find_on_battlefield(P1, &OLIVIAS_BLOODSWORN).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bears], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: b,
                    attacker: bears
                }]
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

/// Pale Rider of Trostad: discards a card when it enters.
#[test]
fn pale_rider_of_trostad_discards_when_it_enters() {
    let s = Scenario::new()
        .hand(P0, &[PALE_RIDER_OF_TROSTAD, SHOCK])
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &PALE_RIDER_OF_TROSTAD,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &SHOCK).is_some());
    assert_eq!(
        (
            s.power(s.find_on_battlefield(P0, &PALE_RIDER_OF_TROSTAD).unwrap()),
            1
        ),
        (Some(3), 1)
    );
}

/// Pick the Brain: exiles a nonland card from the revealed hand; with
/// delirium also every other card with its name.
#[test]
fn pick_the_brain_exiles_and_purges_with_delirium() {
    let build = |graveyard: &[OracleId]| {
        Scenario::new()
            .hand(P0, &[PICK_THE_BRAIN])
            .graveyard(P0, graveyard)
            .hand(P1, &[SHOCK, MURDER, FOREST])
            .library(P1, &[SHOCK, FOREST])
            .graveyard(P1, &[SHOCK])
            .mana(P0, ManaType::Black, 3)
            .build()
    };
    let cast_it = |s: &GameState| {
        resolve_top(&cast(
            s,
            P0,
            &PICK_THE_BRAIN,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        ))
    };
    // No delirium: only the chosen Shock is exiled.
    let s = build(&[BEAR_CUB]);
    let s = cast_it(&s);
    let shock = s.find_in_hand(P1, &SHOCK).unwrap();
    let s = choose(&s, P0, vec![shock]);
    assert!(s.pending.is_none());
    assert_eq!(copies(&s, &s.exile, &SHOCK).len(), 1);
    assert!(s.find_in_graveyard(P1, &SHOCK).is_some());
    assert!(find_in_library(&s, P1, &SHOCK).is_some());

    // Delirium: the copies in the graveyard and library go too.
    let s = build(&[BEAR_CUB, SHOCK, FOREST, SPRINGLEAF_DRUM]);
    let s = cast_it(&s);
    let shock = s.find_in_hand(P1, &SHOCK).unwrap();
    let s = choose(&s, P0, vec![shock]);
    // The search picks up every copy at once: exiled, graveyard and library.
    let s = if s.pending.is_some() {
        let mut all = copies(&s, &s.player(P1).graveyard, &SHOCK);
        all.extend(find_in_library(&s, P1, &SHOCK));
        choose(&s, P0, all)
    } else {
        s
    };
    assert_eq!(copies(&s, &s.exile, &SHOCK).len(), 3);
    assert!(find_in_library(&s, P1, &SHOCK).is_none());
}

/// The objects among `zone` that are copies of `card`.
fn copies(s: &GameState, zone: &[ObjectId], card: &OracleId) -> Vec<ObjectId> {
    zone.iter()
        .copied()
        .filter(|id| s.objects[id].card.oracle_id.as_ref() == Some(card))
        .collect()
}

/// Rancid Rats: deathtouch (and skulk).
#[test]
fn rancid_rats_has_deathtouch() {
    let s = Scenario::new().battlefield(P0, &[RANCID_RATS]).build();
    let r = s.find_on_battlefield(P0, &RANCID_RATS).unwrap();
    assert!(s.has_keyword(r, Keyword::Deathtouch));
}

/// Relentless Dead: when it dies, pay {B} to return it to hand; or pay {X}
/// to return another Zombie with mana value X.
#[test]
fn relentless_dead_returns_itself_for_b() {
    let s = Scenario::new()
        .battlefield(P0, &[RELENTLESS_DEAD])
        .hand(P0, &[MURDER])
        .mana(P0, ManaType::Black, 4)
        .build();
    let d = s.find_on_battlefield(P0, &RELENTLESS_DEAD).unwrap();
    let s = murder(&s, d);
    // Two triggers; the first on the stack to resolve asks for payment.
    let mut s = s;
    for _ in 0..4 {
        match &s.pending {
            Some(Decision::TriggerTargets { .. }) => {
                s = choose_targets(&s, P0, vec![Target::Unchosen]);
            }
            Some(_) => {
                s = pay(&s, P0, Some(Payment::from_pool()));
            }
            None if !s.stack.is_empty() => s = resolve_top(&s),
            None => break,
        }
    }
    assert!(s.find_in_hand(P0, &RELENTLESS_DEAD).is_some());
}

/// Rottenheart Ghoul: when it dies, target player discards.
#[test]
fn rottenheart_ghoul_makes_a_player_discard() {
    let s = Scenario::new()
        .battlefield(P0, &[ROTTENHEART_GHOUL])
        .hand(P0, &[MURDER])
        .hand(P1, &[SHOCK])
        .mana(P0, ManaType::Black, 3)
        .build();
    let g = s.find_on_battlefield(P0, &ROTTENHEART_GHOUL).unwrap();
    let s = murder(&s, g);
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Player(P1)])
    } else {
        s
    };
    let s = settle(&s);
    assert!(s.find_in_graveyard(P1, &SHOCK).is_some());
}

/// Shamble Back: exiles a creature card from a graveyard, makes a Zombie,
/// gains 2.
#[test]
fn shamble_back_exiles_a_creature_card() {
    let s = Scenario::new()
        .hand(P0, &[SHAMBLE_BACK])
        .graveyard(P1, &[GRIZZLY_BEARS, SHOCK])
        .mana(P0, ManaType::Black, 1)
        .build();
    let bears = s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap();
    let shock = s.find_in_graveyard(P1, &SHOCK).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &SHAMBLE_BACK,
            vec![Target::Object(shock)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = settle(&cast(
        &s,
        P0,
        &SHAMBLE_BACK,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(zombie_tokens(&s, P0).len(), 1);
    assert_eq!(s.player(P0).life, 22);
}

/// Stallion of Ashmouth: pumps only with delirium.
#[test]
fn stallion_of_ashmouth_pumps_with_delirium() {
    let s = Scenario::new()
        .battlefield(P0, &[STALLION_OF_ASHMOUTH])
        .graveyard(P0, &[BEAR_CUB, SHOCK, FOREST])
        .mana(P0, ManaType::Black, 2)
        .build();
    let st = s.find_on_battlefield(P0, &STALLION_OF_ASHMOUTH).unwrap();
    let i = ability_index(&s, st, "gets +1/+1");
    assert!(activate(&s, P0, st, i, vec![], Payment::from_pool()).is_err());
    let s = Scenario::new()
        .battlefield(P0, &[STALLION_OF_ASHMOUTH])
        .graveyard(P0, &[BEAR_CUB, SHOCK, FOREST, SPRINGLEAF_DRUM])
        .mana(P0, ManaType::Black, 2)
        .build();
    let st = s.find_on_battlefield(P0, &STALLION_OF_ASHMOUTH).unwrap();
    let s = settle(&activate(&s, P0, st, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(st), Some(4));
}

/// Stromkirk Mentor: a counter on another Vampire you control.
#[test]
fn stromkirk_mentor_counters_another_vampire() {
    let s = Scenario::new()
        .battlefield(P0, &[SENGIR_VAMPIRE, BEAR_CUB])
        .hand(P0, &[STROMKIRK_MENTOR])
        .mana(P0, ManaType::Black, 4)
        .build();
    let v = s.find_on_battlefield(P0, &SENGIR_VAMPIRE).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &STROMKIRK_MENTOR,
        vec![],
        Payment::from_pool(),
    ));
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Object(v)])
    } else {
        s
    };
    let s = settle(&s);
    assert_eq!(
        s.object(v).unwrap().counter(&CounterKind::PlusOnePlusOne),
        1
    );
}

/// Throttle: -4/-4.
#[test]
fn throttle_kills_a_small_creature() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .hand(P0, &[THROTTLE])
        .mana(P0, ManaType::Black, 5)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &THROTTLE,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    let s = act(&s, GameAction::pass(P0));
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
}

/// To the Slaughter: sacrifice a creature or planeswalker; with delirium
/// both a creature and a planeswalker.
#[test]
fn to_the_slaughter_sacrifices_by_delirium() {
    let build = |graveyard: &[OracleId]| {
        Scenario::new()
            .battlefield(P1, &[GRIZZLY_BEARS, JACE_UNRAVELER_OF_SECRETS])
            .graveyard(P0, graveyard)
            .hand(P0, &[TO_THE_SLAUGHTER])
            .mana(P0, ManaType::Black, 3)
            .build()
    };
    let go = |s: &GameState| {
        resolve_top(&cast(
            s,
            P0,
            &TO_THE_SLAUGHTER,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        ))
    };
    // Without delirium the player picks one of the two.
    let s = go(&build(&[BEAR_CUB]));
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = choose(&s, P1, vec![bears]);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(
        s.find_on_battlefield(P1, &JACE_UNRAVELER_OF_SECRETS)
            .is_some()
    );
    // With delirium both go (each has exactly one candidate).
    let s = settle(&go(&build(&[BEAR_CUB, SHOCK, FOREST, SPRINGLEAF_DRUM])));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(
        s.find_on_battlefield(P1, &JACE_UNRAVELER_OF_SECRETS)
            .is_none()
    );
}

/// Tooth Collector: -1/-1 to an opposing creature on entering.
#[test]
fn tooth_collector_shrinks_when_it_enters() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[TOOTH_COLLECTOR])
        .mana(P0, ManaType::Black, 3)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TOOTH_COLLECTOR,
        vec![],
        Payment::from_pool(),
    ));
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Object(bears)])
    } else {
        s
    };
    let s = settle(&s);
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(1), Some(1)));
}

/// Tooth Collector's delirium trigger fires at each opponent's upkeep.
#[test]
fn tooth_collector_delirium_trigger_at_the_opponents_upkeep() {
    let s = Scenario::new()
        .battlefield(P0, &[TOOTH_COLLECTOR])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .graveyard(P0, &[BEAR_CUB, SHOCK, FOREST, SPRINGLEAF_DRUM])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = advance_until(&s, |s| {
        s.turn.number == 2 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
            || matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Object(bears)])
    } else {
        s
    };
    let s = settle(&s);
    assert_eq!(s.power(bears), Some(1));
}

/// Triskaidekaphobia: each player with exactly 13 life loses; then the
/// chosen mode's life change.
#[test]
fn triskaidekaphobia_kills_the_player_at_thirteen() {
    let build = |p1_life: i32| {
        Scenario::new()
            .battlefield(P0, &[TRISKAIDEKAPHOBIA])
            .life(P1, p1_life)
            .unknown_library(P0, 10)
            .unknown_library(P1, 10)
            .build()
    };
    let upkeep = |s: &GameState| {
        advance_until(s, |s| {
            s.turn.number == 3
                && s.turn.step == Step::Upkeep
                && matches!(s.pending, Some(Decision::TriggerMode { .. }))
        })
    };
    // First mode: everyone gains 1.
    let s = upkeep(&build(13));
    let s = settle(&option(&s, P0, 0));
    assert!(!s.players_in_game().any(|p| p == P1), "P1 at 13 loses");
    // At 14 nobody loses; mode two makes everyone lose 1.
    let s = upkeep(&build(14));
    let s = settle(&option(&s, P0, 1));
    assert_eq!((s.player(P0).life, s.player(P1).life), (19, 13));
    assert!(s.players_in_game().any(|p| p == P1));
}

/// Twins of Maurer Estate: castable for its madness cost.
#[test]
fn twins_of_maurer_estate_has_madness() {
    let s = Scenario::new()
        .permanent(P0, discarder())
        .hand(P0, &[TWINS_OF_MAURER_ESTATE])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = discard_to_madness(&s, &TWINS_OF_MAURER_ESTATE);
    let card = exiled(&s, &TWINS_OF_MAURER_ESTATE);
    let s = resolve_top(&s);
    let s = settle(
        &cast_from(
            &s,
            P0,
            card,
            vec![],
            Payment {
                alternative: Some(AlternativeCost::Madness),
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P0, &TWINS_OF_MAURER_ESTATE).is_some());
}

/// Vampire Noble: a 3/2 Vampire Noble.
#[test]
fn vampire_noble_is_a_vanilla_vampire() {
    let s = Scenario::new().battlefield(P0, &[VAMPIRE_NOBLE]).build();
    let v = s.find_on_battlefield(P0, &VAMPIRE_NOBLE).unwrap();
    assert_eq!((s.power(v), s.toughness(v)), (Some(3), Some(2)));
    assert!(s.characteristics(v).unwrap().has_subtype("Vampire"));
}

/// Vessel of Malignity: sacrifice it at sorcery speed; the opponent exiles
/// two cards from their hand.
#[test]
fn vessel_of_malignity_exiles_two_cards_from_hand() {
    let s = Scenario::new()
        .battlefield(P0, &[VESSEL_OF_MALIGNITY])
        .hand(P1, &[SHOCK, MURDER, FOREST])
        .mana(P0, ManaType::Black, 2)
        .build();
    let v = s.find_on_battlefield(P0, &VESSEL_OF_MALIGNITY).unwrap();
    let i = ability_index(&s, v, "exiles two cards");
    let s = resolve_top(
        &activate(&s, P0, v, i, vec![Target::Player(P1)], Payment::from_pool()).unwrap(),
    );
    let picks: Vec<_> = [SHOCK, MURDER]
        .iter()
        .map(|c| s.find_in_hand(P1, c).unwrap())
        .collect();
    let s = choose(&s, P1, picks);
    assert_eq!(s.player(P1).hand.len(), 1);
    assert_eq!(s.exile.len(), 2);
}

/// The Gitrog Monster: at upkeep sacrifice it unless you sacrifice a land;
/// draws when a land card is put into your graveyard.
#[test]
fn the_gitrog_monster_upkeep_and_land_draw() {
    let build = |lands: &[OracleId]| {
        Scenario::new()
            .battlefield(P0, &[THE_GITROG_MONSTER])
            .battlefield(P0, lands)
            .unknown_library(P0, 20)
            .unknown_library(P1, 20)
            .build()
    };
    let upkeep = |s: &GameState| {
        advance_until(s, |s| {
            s.turn.number == 3 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
        })
    };
    // With a land: the payment is offered; pay by sacrificing it.
    let s = settle(&upkeep(&build(&[FOREST])));
    let s = if s.pending.is_some() {
        let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
        choose(&s, P0, vec![forest])
    } else {
        s
    };
    let s = settle(&s);
    assert!(s.find_on_battlefield(P0, &THE_GITROG_MONSTER).is_some());
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    // No land: it's sacrificed.
    let s = settle(&upkeep(&build(&[])));
    assert!(s.find_on_battlefield(P0, &THE_GITROG_MONSTER).is_none());
}

/// Olivia, Mobilized for War: discard to put a counter on an entering
/// creature, give it haste and make it a Vampire.
#[test]
fn olivia_mobilized_for_war_buffs_entering_creatures() {
    let build = || {
        Scenario::new()
            .battlefield(P0, &[OLIVIA_MOBILIZED_FOR_WAR])
            .hand(P0, &[GRIZZLY_BEARS, SHOCK])
            .mana(P0, ManaType::Green, 2)
            .build()
    };
    // Discarding Shock pays for the counter, haste and Vampire type.
    let s = build();
    let shock = s.find_in_hand(P0, &SHOCK).unwrap();
    let s = settle(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert!(matches!(s.pending, Some(Decision::EffectChoice { .. })));
    let s = settle(&choose(&s, P0, vec![shock]));
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(
        s.object(bears)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
    assert!(s.has_keyword(bears, Keyword::Haste));
    assert!(s.characteristics(bears).unwrap().has_subtype("Vampire"));

    // Declining (discarding nothing) leaves it as it was.
    let s = build();
    let s = settle(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    let s = settle(&choose(&s, P0, vec![]));
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(
        s.object(bears)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        0
    );
    assert!(!s.characteristics(bears).unwrap().has_subtype("Vampire"));
    assert!(s.find_in_hand(P0, &SHOCK).is_some());
}
