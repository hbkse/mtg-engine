//! Modern Horizons 3 (MH3) green cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::cards::token_ids;
use mtg_engine::*;

fn plus(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn on(id: ObjectId) -> Target {
    Target::Object(id)
}

/// P0's permanents that are this token.
fn tokens(s: &GameState, token: &OracleId) -> usize {
    s.permanents()
        .filter(|o| o.controller == P0 && o.card.oracle_id.as_ref() == Some(token))
        .count()
}

fn paid_with(alternative: AlternativeCost, additional: Vec<AdditionalCost>) -> Payment {
    Payment {
        alternative: Some(alternative),
        additional,
        ..Payment::from_pool()
    }
}

fn play_back_face(s: &GameState, card: &OracleId) -> GameState {
    let id = s.find_in_hand(P0, card).unwrap();
    act(s, GameAction::play_land(P0, id).back_face(true).build())
}

/// The card offered to cast (discover, cascade).
fn offered(s: &GameState) -> String {
    let Some(Decision::EffectChoice {
        choice: EffectChoice::CastIfAble { card, .. },
        ..
    }) = &s.pending
    else {
        panic!("expected a card to cast, got {:?}", s.pending);
    };
    s.object(*card).unwrap().card.name.clone()
}

// ----- Birthing Ritual ---------------------------------------------------------------------------

fn birthing_ritual() -> GameState {
    Scenario::new()
        .step(Step::PostcombatMain)
        .battlefield(P0, &[BIRTHING_RITUAL, GRIZZLY_BEARS])
        .library(
            P0,
            &[
                FOREST,
                HILL_GIANT,
                CENTAUR_COURSER,
                FOREST,
                FOREST,
                FOREST,
                FOREST,
                LLANOWAR_ELVES,
            ],
        )
        .build()
}

fn at_ritual(s: &GameState) -> GameState {
    resolve_top(&advance_until(s, |s| {
        s.turn.step == Step::End && !s.stack.is_empty()
    }))
}

/// Sacrificing a creature with mana value 2 finds one with mana value 3 or
/// less among the top seven; the rest go to the bottom.
#[test]
fn birthing_ritual_trades_up_by_one() {
    let s = at_ritual(&birthing_ritual());
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = choose(&s, P0, vec![bears]);
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    let library = |card: &OracleId| find_in_library(&s, P0, card).unwrap();
    let take = |card: &OracleId| {
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![library(card)],
            },
            &ApplyFlags::NONE,
        )
    };
    assert!(take(&HILL_GIANT).is_err(), "mana value 4");
    assert!(take(&LLANOWAR_ELVES).is_err(), "the eighth card");
    let s = take(&CENTAUR_COURSER).unwrap();
    assert!(s.find_on_battlefield(P0, &CENTAUR_COURSER).is_some());
    assert_eq!(s.player(P0).library.len(), 7);
    let top = s.player(P0).library[0];
    assert_eq!(
        s.object(top).unwrap().card.oracle_id.as_ref(),
        Some(&LLANOWAR_ELVES)
    );
}

/// Declining to sacrifice still puts all seven on the bottom, and without a
/// creature the ability doesn't trigger, or does nothing.
#[test]
fn birthing_ritual_without_a_sacrifice() {
    let s = at_ritual(&birthing_ritual());
    let s = choose(&s, P0, vec![]);
    assert!(s.pending.is_none());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    let top = s.player(P0).library[0];
    assert_eq!(
        s.object(top).unwrap().card.oracle_id.as_ref(),
        Some(&LLANOWAR_ELVES)
    );

    let s = Scenario::new()
        .step(Step::PostcombatMain)
        .battlefield(P0, &[BIRTHING_RITUAL])
        .unknown_library(P0, 8)
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert!(s.stack.is_empty());

    // The only creature dies in response: nothing moves.
    let s = Scenario::new()
        .step(Step::End)
        .active_player(P0)
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP])
        .hand(P0, &[MURDER])
        .add_to(&birthing_ritual());
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let first = s.player(P0).library[0];
    let lands: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.is_land())
        .map(|o| o.id)
        .collect();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MURDER,
        vec![on(bf(&s, P0, &GRIZZLY_BEARS))],
        Payment::tap(&lands),
    ));
    let s = resolve_top(&s);
    assert!(s.pending.is_none());
    assert_eq!(s.player(P0).library[0], first);
}

// ----- Instants and sorceries --------------------------------------------------------------------

/// Collective Resistance: each mode beyond the first costs {G} more.
#[test]
fn collective_resistance_escalates() {
    let build = |green| {
        Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[BONESPLITTER, GLORIOUS_ANTHEM])
            .hand(P0, &[COLLECTIVE_RESISTANCE])
            .mana(P0, ManaType::Green, green)
            .build()
    };
    let all = |s: &GameState| {
        let card = s.find_in_hand(P0, &COLLECTIVE_RESISTANCE).unwrap();
        apply(
            s,
            GameAction::cast(P0, card)
                .modes(vec![0, 1, 2])
                .targets(vec![
                    on(bf(s, P1, &BONESPLITTER)),
                    on(bf(s, P1, &GLORIOUS_ANTHEM)),
                    on(bf(s, P0, &GRIZZLY_BEARS)),
                ])
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(all(&build(3)).is_err(), "{{1}}{{G}} plus {{G}} twice");
    let s = resolve_top(&all(&build(4)).unwrap());
    assert!(s.find_in_graveyard(P1, &BONESPLITTER).is_some());
    assert!(s.find_in_graveyard(P1, &GLORIOUS_ANTHEM).is_some());
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert!(s.has_keyword(bears, Keyword::Hexproof));
    assert!(s.has_keyword(bears, Keyword::Indestructible));
}

/// Fangs of Kalonia: the target's counters double after the new one, and
/// overloaded, those of each creature its controller has.
#[test]
fn fangs_of_kalonia_doubles_and_overloads() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
            .battlefield(P1, &[CENTAUR_COURSER])
            .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 2)
            .hand(P0, &[FANGS_OF_KALONIA]),
        P0,
    )
    .build();
    let (bears, giant) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P0, &HILL_GIANT));
    let one = play(&s, P0, &FANGS_OF_KALONIA, vec![on(bears)]);
    assert_eq!((plus(&one, bears), plus(&one, giant)), (6, 0));
    let each = resolve_top(&cast(
        &s,
        P0,
        &FANGS_OF_KALONIA,
        vec![],
        paid_with(AlternativeCost::Overload, vec![]),
    ));
    assert_eq!((plus(&each, bears), plus(&each, giant)), (6, 2));
    assert_eq!(plus(&each, bf(&each, P1, &CENTAUR_COURSER)), 0);
}

/// Fangs of Kalonia: no counter is put, so none are doubled "this way".
#[test]
fn fangs_of_kalonia_under_solemnity_does_nothing() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS, SOLEMNITY])
            .hand(P0, &[FANGS_OF_KALONIA]),
        P0,
    )
    .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = play(&s, P0, &FANGS_OF_KALONIA, vec![on(bears)]);
    assert_eq!(plus(&s, bears), 0);
}

/// Flare of Cultivation: free for a nontoken green creature, and only that.
#[test]
fn flare_of_cultivation_sacrifices_a_nontoken_green_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .hand(P0, &[FLARE_OF_CULTIVATION, THE_HUNGER_TIDE_RISES])
        .library(P0, &[FOREST, SWAMP, ISLAND])
        .mana(P0, ManaType::Green, 3)
        .build();
    // A green Insect token.
    let s = resolve_stack(&cast(
        &s,
        P0,
        &THE_HUNGER_TIDE_RISES,
        vec![],
        Payment::from_pool(),
    ));
    let with = |creature: ObjectId| {
        try_cast(
            &s,
            P0,
            &FLARE_OF_CULTIVATION,
            vec![],
            paid_with(
                AlternativeCost::Printed,
                vec![AdditionalCost::Sacrifice(creature)],
            ),
        )
    };
    assert!(with(bf(&s, P0, &HILL_GIANT)).is_err(), "not green");
    assert!(
        with(bf(&s, P0, &token_ids::INSECT_1_1_BLACK_GREEN)).is_err(),
        "a token"
    );
    let s = resolve_top(&with(bf(&s, P0, &GRIZZLY_BEARS)).unwrap());
    let (forest, swamp) = (
        find_in_library(&s, P0, &FOREST).unwrap(),
        find_in_library(&s, P0, &SWAMP).unwrap(),
    );
    let s = choose(&s, P0, vec![forest, swamp]);
    let s = choose(&s, P0, vec![swamp]);
    let land = bf(&s, P0, &SWAMP);
    assert!(s.object(land).unwrap().tapped);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Fowl Strike: a flier only, or two counters by reinforce.
#[test]
fn fowl_strike_destroys_a_flier_or_reinforces() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[WIND_DRAKE])
            .hand(P0, &[FOWL_STRIKE]),
        P0,
    )
    .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert!(try_cast(&s, P0, &FOWL_STRIKE, vec![on(bears)], Payment::from_pool()).is_err());
    let hit = play(&s, P0, &FOWL_STRIKE, vec![on(bf(&s, P1, &WIND_DRAKE))]);
    assert!(hit.find_in_graveyard(P1, &WIND_DRAKE).is_some());
    let card = s.find_in_hand(P0, &FOWL_STRIKE).unwrap();
    let i = ability_index(&s, card, "Reinforce");
    let s = activate(&s, P0, card, i, vec![on(bears)], Payment::from_pool()).unwrap();
    assert!(s.find_in_graveyard(P0, &FOWL_STRIKE).is_some());
    assert_eq!(plus(&resolve_top(&s), bears), 2);
}

/// Gift of the Viper: three counters, two of them keywords, and an untap.
#[test]
fn gift_of_the_viper_gives_counters_and_untaps() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[GIFT_OF_THE_VIPER])
        .mana(P0, ManaType::Green, 1)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = play(&s, P0, &GIFT_OF_THE_VIPER, vec![on(bears)]);
    assert_eq!(pt(&s, bears), (3, 3));
    assert!(s.has_keyword(bears, Keyword::Reach));
    assert!(s.has_keyword(bears, Keyword::Deathtouch));
    assert!(!s.object(bears).unwrap().tapped);
}

/// Horrific Assault: the bite, and 3 life only with an Eldrazi, even when
/// one of the targets is gone.
#[test]
fn horrific_assault_bites_and_gains_life_with_an_eldrazi() {
    let build = |mine: &[OracleId]| {
        Scenario::new()
            .battlefield(P0, mine)
            .battlefield(P1, &[GRIZZLY_BEARS])
            .hand(P0, &[HORRIFIC_ASSAULT, SHOCK])
            .mana(P0, ManaType::Green, 1)
            .mana(P0, ManaType::Red, 1)
            .build()
    };
    let s = build(&[HILL_GIANT]);
    let targets = |s: &GameState| vec![on(bf(s, P0, &HILL_GIANT)), on(bf(s, P1, &GRIZZLY_BEARS))];
    let s = play(&s, P0, &HORRIFIC_ASSAULT, targets(&s));
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.player(P0).life, 20);

    let s = build(&[HILL_GIANT, ELDRAZI_DEVASTATOR]);
    let targets = targets(&s);
    let bears = targets[1];
    // Paid by its colour, so the red is left for the Shock.
    let s = cast(&s, P0, &HORRIFIC_ASSAULT, targets, Payment::from_pool());
    let s = resolve_top(&cast(&s, P0, &SHOCK, vec![bears], Payment::from_pool()));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 23, "one target is still legal");
}

/// Malevolent Rumble: a permanent card from the top four, the rest to the
/// graveyard, and an Eldrazi Spawn either way.
#[test]
fn malevolent_rumble_takes_a_permanent_card_and_makes_a_spawn() {
    let s = Scenario::new()
        .hand(P0, &[MALEVOLENT_RUMBLE])
        .library(
            P0,
            &[LIGHTNING_BOLT, BONESPLITTER, FOREST, SHOCK, GRIZZLY_BEARS],
        )
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = play(&s, P0, &MALEVOLENT_RUMBLE, vec![]);
    let bolt = find_in_library(&s, P0, &LIGHTNING_BOLT).unwrap();
    let refused = GameAction::ChooseObjects {
        player: P0,
        objects: vec![bolt],
    };
    assert!(apply(&s, refused, &ApplyFlags::NONE).is_err());
    let splitter = find_in_library(&s, P0, &BONESPLITTER).unwrap();
    let taken = choose(&s, P0, vec![splitter]);
    assert!(taken.find_in_hand(P0, &BONESPLITTER).is_some());
    // The three others and the Rumble.
    assert_eq!(taken.player(P0).graveyard.len(), 4);
    assert_eq!(taken.player(P0).library.len(), 1);
    assert_eq!(tokens(&taken, &token_ids::ELDRAZI_SPAWN), 1);
    let none = choose(&s, P0, vec![]);
    assert_eq!(none.player(P0).graveyard.len(), 5);
    assert_eq!(tokens(&none, &token_ids::ELDRAZI_SPAWN), 1);
}

fn signature_slam() -> (GameState, [ObjectId; 4]) {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT, CENTAUR_COURSER])
        .battlefield(P1, &[COLOSSAL_DREADMAW])
        .attached(P1, &BONESPLITTER, P0, &HILL_GIANT)
        .hand(P0, &[SIGNATURE_SLAM])
        .hand(P1, &[SHOCK])
        .mana(P0, ManaType::Green, 3)
        .mana(P1, ManaType::Red, 1)
        .build();
    let ids = [
        bf(&s, P0, &GRIZZLY_BEARS),
        bf(&s, P0, &HILL_GIANT),
        bf(&s, P0, &CENTAUR_COURSER),
        bf(&s, P1, &COLOSSAL_DREADMAW),
    ];
    (s, ids)
}

/// Signature Slam: the target with its new counter (3) and a creature
/// equipped by the opponent's Equipment (3 + 2) deal damage; the unmodified
/// one doesn't.
#[test]
fn signature_slam_hits_with_each_modified_creature() {
    let (s, [bears, _, _, dreadmaw]) = signature_slam();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SIGNATURE_SLAM,
        vec![on(bears), on(dreadmaw)],
        Payment::from_pool(),
    ));
    assert_eq!(plus(&s, bears), 1);
    // 3 + 5 on a 6/6.
    assert!(s.find_in_graveyard(P1, &COLOSSAL_DREADMAW).is_some());

    // Ruling: with its first target gone, the other modified creature still
    // deals its damage.
    let (s, [bears, _, _, dreadmaw]) = signature_slam();
    let s = cast(
        &s,
        P0,
        &SIGNATURE_SLAM,
        vec![on(bears), on(dreadmaw)],
        Payment::from_pool(),
    );
    let s = act(&s, GameAction::pass(P0));
    let s = cast(&s, P1, &SHOCK, vec![on(bears)], Payment::from_pool());
    let s = resolve_top(&resolve_top(&s));
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.object(dreadmaw).unwrap().damage, 5);
}

// ----- Creatures ---------------------------------------------------------------------------------

fn eladamri(hand: &[OracleId], library: &[OracleId]) -> GameState {
    Scenario::new()
        .battlefield(P0, &[ELADAMRI_KORVECDAL, FOREST, HILL_GIANT, BEAR_CUB])
        .hand(P0, hand)
        .library(P0, library)
        .mana(P0, ManaType::Green, 1)
        .build()
}

fn eladamri_reveals(s: &GameState) -> GameState {
    let tap = tapping(&[bf(s, P0, &HILL_GIANT), bf(s, P0, &BEAR_CUB)]);
    let source = bf(s, P0, &ELADAMRI_KORVECDAL);
    let i = ability_index(s, source, "Reveal a card");
    resolve_top(&activate(s, P0, source, i, vec![], tap).unwrap())
}

/// Eladamri: a creature card revealed from the hand, or on top of the
/// library, is put onto the battlefield; another card stays where it is.
#[test]
fn eladamri_reveals_from_hand_or_library() {
    let s = eladamri_reveals(&eladamri(&[CRAW_WURM, SHOCK], &[COLOSSAL_DREADMAW]));
    let from_hand = option(&s, P0, 0);
    let wurm = from_hand.find_in_hand(P0, &CRAW_WURM).unwrap();
    let shock = from_hand.find_in_hand(P0, &SHOCK).unwrap();
    let put = choose(&from_hand, P0, vec![wurm]);
    assert!(put.find_on_battlefield(P0, &CRAW_WURM).is_some());
    let not = choose(&from_hand, P0, vec![shock]);
    assert!(not.find_in_hand(P0, &SHOCK).is_some() && not.pending.is_none());
    let from_top = option(&s, P0, 1);
    assert!(
        from_top
            .find_on_battlefield(P0, &COLOSSAL_DREADMAW)
            .is_some()
    );
    assert_eq!(from_top.player(P0).hand.len(), 2);

    // With no card in hand only the library is left, and the other way round.
    let s = eladamri_reveals(&eladamri(&[], &[COLOSSAL_DREADMAW]));
    assert!(s.find_on_battlefield(P0, &COLOSSAL_DREADMAW).is_some());
    let s = eladamri_reveals(&eladamri(&[CRAW_WURM], &[]));
    let s = if s.pending.is_some() {
        choose(&s, P0, vec![s.player(P0).hand[0]])
    } else {
        s
    };
    assert!(s.find_on_battlefield(P0, &CRAW_WURM).is_some());
}

/// Eladamri: {T} and two other creatures, during its controller's turn only;
/// creature spells, not others, are cast from the top of the library.
#[test]
fn eladamri_costs_and_casting_from_the_top() {
    let s = eladamri(&[CRAW_WURM], &[LLANOWAR_ELVES, SHOCK]);
    let source = bf(&s, P0, &ELADAMRI_KORVECDAL);
    let i = ability_index(&s, source, "Reveal a card");
    let own = tapping(&[source, bf(&s, P0, &HILL_GIANT)]);
    assert!(activate(&s, P0, source, i, vec![], own).is_err());

    let elves = s.player(P0).library[0];
    let s = resolve_top(&cast_from(&s, P0, elves, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P0, &LLANOWAR_ELVES).is_some());

    let s = Scenario::new()
        .battlefield(P0, &[ELADAMRI_KORVECDAL])
        .library(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let shock = s.player(P0).library[0];
    assert!(
        cast_from(
            &s,
            P0,
            shock,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err()
    );

    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[ELADAMRI_KORVECDAL, HILL_GIANT, BEAR_CUB])
        .library(P0, &[CRAW_WURM])
        .mana(P0, ManaType::Green, 1)
        .build();
    let s = act(&s, GameAction::pass(P1));
    let source = bf(&s, P0, &ELADAMRI_KORVECDAL);
    let tap = tapping(&[bf(&s, P0, &HILL_GIANT), bf(&s, P0, &BEAR_CUB)]);
    assert!(activate(&s, P0, source, i, vec![], tap).is_err());
}

/// Evolution Witness: two counters at once are one trigger, which returns a
/// permanent card.
#[test]
fn evolution_witness_adapts_and_returns_a_permanent_card() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[EVOLUTION_WITNESS])
            .graveyard(P0, &[SHOCK, FOREST, HILL_GIANT]),
        P0,
    )
    .build();
    let s = resolve_top(&use_ability(&s, P0, &EVOLUTION_WITNESS, "Adapt", vec![]).unwrap());
    assert_eq!(plus(&s, bf(&s, P0, &EVOLUTION_WITNESS)), 2);
    let shock = s.find_in_graveyard(P0, &SHOCK).unwrap();
    let refused = GameAction::ChooseTargets {
        player: P0,
        targets: vec![on(shock)],
    };
    assert!(apply(&s, refused, &ApplyFlags::NONE).is_err());
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let s = choose_targets(&s, P0, vec![on(forest)]);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    // It has counters now: adapting again does nothing.
    let s = resolve_top(&use_ability(&s, P0, &EVOLUTION_WITNESS, "Adapt", vec![]).unwrap());
    assert_eq!(plus(&s, bf(&s, P0, &EVOLUTION_WITNESS)), 2);
    assert!(s.pending.is_none() && s.stack.is_empty());
}

/// Fanatic of Rhonas: {G}{G}{G}{G} only with power 4 or greater, which its
/// eternalized 4/4 copy has itself.
#[test]
fn fanatic_of_rhonas_is_ferocious_and_eternalizes() {
    let ferocious = |s: &GameState| {
        let fanatic = bf(s, P0, &FANATIC_OF_RHONAS);
        activate(s, P0, fanatic, 1, vec![], Payment::default())
    };
    let s = Scenario::new()
        .battlefield(P0, &[FANATIC_OF_RHONAS])
        .build();
    assert!(ferocious(&s).is_err());
    let s = Scenario::new()
        .battlefield(P0, &[FANATIC_OF_RHONAS, CRAW_WURM])
        .build();
    let s = ferocious(&s).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 4);

    let s = Scenario::new()
        .graveyard(P0, &[FANATIC_OF_RHONAS])
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = activate_from_graveyard(
        &s,
        P0,
        &FANATIC_OF_RHONAS,
        "Eternalize",
        Payment::from_pool(),
    );
    let token = s.permanents().next().unwrap().id;
    let c = s.characteristics(token).unwrap();
    assert_eq!((c.power, c.toughness), (Some(4), Some(4)));
    assert_eq!(c.colors, vec![Color::Black]);
    assert!(c.has_subtype("Zombie") && c.has_subtype("Snake") && c.has_subtype("Druid"));
}

/// Hydra Trainer: exerted, it counts every counter on its controller's
/// permanents, of any kind, as the ability resolves.
#[test]
fn hydra_trainer_counts_all_counters_when_exerted() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[HYDRA_TRAINER, FOREST, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .counters(P0, &HYDRA_TRAINER, CounterKind::PlusOnePlusOne, 2)
        .counters(P0, &FOREST, CounterKind::Named("charge".into()), 3)
        .counters(P1, &HILL_GIANT, CounterKind::PlusOnePlusOne, 4)
        .build();
    let (trainer, bears) = (bf(&s, P0, &HYDRA_TRAINER), bf(&s, P0, &GRIZZLY_BEARS));
    let plain = attack(&s, P0, &[trainer], P1);
    assert!(plain.pending.is_none() && plain.stack.is_empty());
    let s = attack_exerting(&s, P0, &[trainer], &[trainer], P1);
    let s = resolve_top(&choose_targets(&s, P0, vec![on(bears)]));
    assert_eq!(pt(&s, bears), (7, 7));
}

/// Nightshade Dryad taps for colorless or for any colour.
#[test]
fn nightshade_dryad_makes_mana() {
    let s = Scenario::new().battlefield(P0, &[NIGHTSHADE_DRYAD]).build();
    let dryad = bf(&s, P0, &NIGHTSHADE_DRYAD);
    assert!(s.has_keyword(dryad, Keyword::Deathtouch));
    let c = activate(&s, P0, dryad, 1, vec![], Payment::default()).unwrap();
    assert_eq!(c.player(P0).mana_pool.get(ManaType::Colorless), 1);
    let u = activate_for_mana(&s, P0, dryad, 2, Payment::default(), ManaType::Blue).unwrap();
    assert_eq!(u.player(P0).mana_pool.get(ManaType::Blue), 1);
}

/// Six: one land card of the three milled may go to the hand.
#[test]
fn six_mills_three_and_takes_a_land() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SIX])
        .library(P0, &[FOREST, SHOCK, SWAMP, ISLAND])
        .build();
    let s = resolve_top(&attack(&s, P0, &[bf(&s, P0, &SIX)], P1));
    let swamp = s.find_in_graveyard(P0, &SWAMP).unwrap();
    let s = choose(&s, P0, vec![swamp]);
    assert!(s.find_in_hand(P0, &SWAMP).is_some());
    assert_eq!(s.player(P0).graveyard.len(), 2);
    assert_eq!(s.player(P0).library.len(), 1);
}

/// Six: nonland permanent cards in its controller's graveyard have retrace,
/// only during that player's turn.
#[test]
fn six_gives_retrace_during_your_turn() {
    let build = |active| {
        plenty(
            Scenario::new()
                .active_player(active)
                .battlefield(P0, &[SIX])
                .graveyard(P0, &[GRIZZLY_BEARS, SHOCK])
                .hand(P0, &[FOREST, HILL_GIANT]),
            P0,
        )
        .build()
    };
    let discarding = |s: &GameState, card: &OracleId| Payment {
        additional: vec![AdditionalCost::Discard(s.find_in_hand(P0, card).unwrap())],
        ..Payment::from_pool()
    };
    let s = build(P0);
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let shock = s.find_in_graveyard(P0, &SHOCK).unwrap();
    assert!(cast_from(&s, P0, bears, vec![], Payment::from_pool()).is_err());
    assert!(cast_from(&s, P0, bears, vec![], discarding(&s, &HILL_GIANT)).is_err());
    let face = vec![Target::Player(P1)];
    assert!(cast_from(&s, P0, shock, face, discarding(&s, &FOREST)).is_err());
    let cast = cast_from(&s, P0, bears, vec![], discarding(&s, &FOREST)).unwrap();
    let cast = resolve_top(&cast);
    assert!(cast.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(cast.find_in_graveyard(P0, &FOREST).is_some());
    // The static ability itself, on the opponent's turn.
    let has = |s: &GameState| {
        let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
        s.characteristics(bears)
            .unwrap()
            .abilities
            .contains(&Ability::retrace())
    };
    assert!(has(&s));
    assert!(!has(&build(P1)));
}

/// Temperamental Oozewagg: a creature equipped by anyone, one with a
/// counter, or one enchanted by its controller has trample.
#[test]
fn temperamental_oozewagg_gives_modified_creatures_trample() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                TEMPERAMENTAL_OOZEWAGG,
                GRIZZLY_BEARS,
                HILL_GIANT,
                CENTAUR_COURSER,
                BEAR_CUB,
            ],
        )
        .attached(P1, &BONESPLITTER, P0, &GRIZZLY_BEARS)
        .attached(P1, &HOLY_STRENGTH, P0, &HILL_GIANT)
        .attached(P0, &HOLY_STRENGTH, P0, &CENTAUR_COURSER)
        .mana(P0, ManaType::Green, 3)
        .build();
    let tramples =
        |s: &GameState, card: &OracleId| s.has_keyword(bf(s, P0, card), Keyword::Trample);
    assert!(tramples(&s, &GRIZZLY_BEARS));
    assert!(!tramples(&s, &HILL_GIANT), "an opponent's Aura");
    assert!(tramples(&s, &CENTAUR_COURSER));
    assert!(!tramples(&s, &BEAR_CUB));
    assert!(!tramples(&s, &TEMPERAMENTAL_OOZEWAGG));
    let s = resolve_top(&use_ability(&s, P0, &TEMPERAMENTAL_OOZEWAGG, "Adapt", vec![]).unwrap());
    assert!(tramples(&s, &TEMPERAMENTAL_OOZEWAGG));
}

/// Annoyed Altisaur cascades into a card that costs less than seven.
#[test]
fn annoyed_altisaur_cascades() {
    let s = plenty(
        Scenario::new()
            .hand(P0, &[ANNOYED_ALTISAUR])
            .library(P0, &[FOREST, CRAW_WURM, SHOCK]),
        P0,
    )
    .build();
    let s = cast(&s, P0, &ANNOYED_ALTISAUR, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    assert_eq!(offered(&s), "Craw Wurm");
}

// ----- Enchantments and artifacts ----------------------------------------------------------------

/// Colossal Dreadmask enters on a 0/0 Germ, a 6/6 trampler with it.
#[test]
fn colossal_dreadmask_makes_a_six_six_germ() {
    let s = plenty(Scenario::new().hand(P0, &[COLOSSAL_DREADMASK]), P0).build();
    let s = resolve_stack(&cast(
        &s,
        P0,
        &COLOSSAL_DREADMASK,
        vec![],
        Payment::from_pool(),
    ));
    let germ = bf(&s, P0, &token_ids::GERM);
    assert_eq!(pt(&s, germ), (6, 6));
    assert!(s.has_keyword(germ, Keyword::Trample));
}

/// Branching Evolution doubles counters put on its controller's creatures;
/// two of them quadruple.
#[test]
fn branching_evolution_doubles_counters() {
    for (evolutions, counters) in [(1, 4), (2, 8)] {
        let s = Scenario::new()
            .battlefield(P0, &vec![BRANCHING_EVOLUTION; evolutions])
            .battlefield(P0, &[EVOLUTION_WITNESS])
            .mana(P0, ManaType::Green, 2)
            .build();
        let s = resolve_top(&use_ability(&s, P0, &EVOLUTION_WITNESS, "Adapt", vec![]).unwrap());
        assert_eq!(plus(&s, bf(&s, P0, &EVOLUTION_WITNESS)), counters);
    }
}

fn hunger_tide() -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[THE_HUNGER_TIDE_RISES, GRIZZLY_BEARS, HILL_GIANT])
        .counters(P0, &THE_HUNGER_TIDE_RISES, CounterKind::lore(), 2)
        .library(P0, &[FOREST, LLANOWAR_ELVES, CENTAUR_COURSER, FOREST])
        .graveyard(P0, &[BEAR_CUB, CRAW_WURM])
        .unknown_library(P1, 5)
        .active_player(P1)
        .step(Step::End)
        .build();
    let s = advance_until(&s, |s| s.turn.active_player == P0 && !s.stack.is_empty());
    resolve_top(&s)
}

/// The Hunger Tide Rises: chapter IV's sacrifices set the greatest mana
/// value, from the library or the graveyard.
#[test]
fn the_hunger_tide_rises_finds_a_creature_by_the_number_sacrificed() {
    let s = hunger_tide();
    let two = vec![bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P0, &HILL_GIANT)];
    let s = choose(&s, P0, two);
    assert!(s.find_in_graveyard(P0, &HILL_GIANT).is_some());
    let graveyard = option(&s, P0, 1);
    let of = |s: &GameState, card: &OracleId| s.find_in_graveyard(P0, card).unwrap();
    let take = |objects| {
        apply(
            &graveyard,
            GameAction::ChooseObjects {
                player: P0,
                objects,
            },
            &ApplyFlags::NONE,
        )
    };
    assert!(take(vec![of(&graveyard, &CRAW_WURM)]).is_err());
    let s = take(vec![of(&graveyard, &BEAR_CUB)]).unwrap();
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert!(s.find_on_battlefield(P0, &THE_HUNGER_TIDE_RISES).is_none());
}

/// The Hunger Tide Rises: with none sacrificed, only a creature card with
/// mana value 0 could be found.
#[test]
fn the_hunger_tide_rises_may_sacrifice_none() {
    let s = choose(&hunger_tide(), P0, vec![]);
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some());
    let s = if s.pending.is_some() {
        option(&s, P0, 0)
    } else {
        s
    };
    let elves = find_in_library(&s, P0, &LLANOWAR_ELVES).unwrap();
    let take = GameAction::ChooseObjects {
        player: P0,
        objects: vec![elves],
    };
    assert!(apply(&s, take, &ApplyFlags::NONE).is_err());
}

/// The Hunger Tide Rises: chapters I to III each make an Insect.
#[test]
fn the_hunger_tide_rises_makes_insects() {
    let s = Scenario::new()
        .hand(P0, &[THE_HUNGER_TIDE_RISES])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = resolve_stack(&cast(
        &s,
        P0,
        &THE_HUNGER_TIDE_RISES,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(tokens(&s, &token_ids::INSECT_1_1_BLACK_GREEN), 1);
}

/// Lion Umbra enchants only a modified creature; its controller's own
/// creature then stays modified by the Umbra itself, an opponent's doesn't.
#[test]
fn lion_umbra_needs_a_modified_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P1, &[CENTAUR_COURSER])
        .attached(P0, &BONESPLITTER, P0, &GRIZZLY_BEARS)
        .attached(P1, &HOLY_STRENGTH, P1, &CENTAUR_COURSER)
        .hand(P0, &[LION_UMBRA, NATURALIZE])
        .mana(P0, ManaType::Green, 4)
        .build();
    let refused = vec![on(bf(&s, P0, &HILL_GIANT))];
    assert!(try_cast(&s, P0, &LION_UMBRA, refused, Payment::from_pool()).is_err());

    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let mine = play(&s, P0, &LION_UMBRA, vec![on(bears)]);
    assert_eq!(pt(&mine, bears), (7, 5));
    assert!(mine.has_keyword(bears, Keyword::Reach));
    assert!(mine.has_keyword(bears, Keyword::Vigilance));
    let splitter = on(bf(&mine, P0, &BONESPLITTER));
    let mine = play(&mine, P0, &NATURALIZE, vec![splitter]);
    assert_eq!(pt(&mine, bears), (5, 5), "still enchanted");

    let courser = bf(&s, P1, &CENTAUR_COURSER);
    let theirs = play(&s, P0, &LION_UMBRA, vec![on(courser)]);
    assert_eq!(pt(&theirs, courser), (7, 8));
    let strength = on(bf(&theirs, P1, &HOLY_STRENGTH));
    let theirs = play(&theirs, P0, &NATURALIZE, vec![strength]);
    assert!(theirs.find_in_graveyard(P0, &LION_UMBRA).is_some());
    assert_eq!(pt(&theirs, courser), (3, 3));
}

/// Lion Umbra: the Umbra is destroyed instead of the creature.
#[test]
fn lion_umbra_saves_its_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &LION_UMBRA, P0, &GRIZZLY_BEARS)
        .hand(P0, &[MURDER])
        .mana(P0, ManaType::Black, 3)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = play(&s, P0, &MURDER, vec![on(bears)]);
    assert!(s.find_in_graveyard(P0, &LION_UMBRA).is_some());
    assert_eq!(pt(&s, bears), (2, 2));
}

/// Monstrous Vortex: a creature spell with power 5 or greater discovers its
/// mana value; one with less power doesn't.
#[test]
fn monstrous_vortex_discovers_the_spells_mana_value() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[MONSTROUS_VORTEX])
            .hand(P0, &[CRAW_WURM, HILL_GIANT])
            .library(P0, &[ELDRAZI_DEVASTATOR, FOREST, COLOSSAL_DREADMAW, SHOCK]),
        P0,
    )
    .build();
    let small = cast(&s, P0, &HILL_GIANT, vec![], Payment::from_pool());
    assert_eq!(small.stack.len(), 1);
    let s = cast(&s, P0, &CRAW_WURM, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    assert_eq!(offered(&s), "Colossal Dreadmaw", "past mana value 8");
    let s = option(&s, P0, 0);
    assert!(s.find_in_hand(P0, &COLOSSAL_DREADMAW).is_some());
}

// ----- Bestow ------------------------------------------------------------------------------------

/// Nyxborn Hydra: X counters whichever cost was paid; bestowed, they pump
/// the enchanted creature, and after it they're the Hydra's own.
#[test]
fn nyxborn_hydra_enters_with_x_counters_either_way() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[NYXBORN_HYDRA, MURDER])
        .mana(P0, ManaType::Green, 5)
        .mana(P0, ManaType::Black, 3)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let creature = cast_x(&s, P0, &NYXBORN_HYDRA, vec![], 2, Payment::from_pool());
    let creature = resolve_top(&creature);
    assert_eq!(pt(&creature, bf(&creature, P0, &NYXBORN_HYDRA)), (2, 3));

    let payment = paid_with(AlternativeCost::Bestow, vec![]);
    let s = cast_x(&s, P0, &NYXBORN_HYDRA, vec![on(bears)], 3, payment);
    let s = resolve_top(&s);
    let hydra = bf(&s, P0, &NYXBORN_HYDRA);
    assert_eq!(plus(&s, hydra), 3);
    assert_eq!(pt(&s, bears), (5, 5));
    assert!(s.has_keyword(bears, Keyword::Reach) && s.has_keyword(bears, Keyword::Trample));
    let s = play(&s, P0, &MURDER, vec![on(bears)]);
    assert_eq!(pt(&s, hydra), (3, 4));
}

fn nantuko(bestowed_on: Option<PlayerId>) -> GameState {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[HILL_GIANT])
            .hand(P0, &[SPRINGHEART_NANTUKO, FOREST, MURDER]),
        P0,
    )
    .build();
    let host = match bestowed_on {
        None => return play(&s, P0, &SPRINGHEART_NANTUKO, vec![]),
        Some(P0) => bf(&s, P0, &GRIZZLY_BEARS),
        Some(_) => bf(&s, P1, &HILL_GIANT),
    };
    cast_bestowed(&s, P0, &SPRINGHEART_NANTUKO, host)
}

fn bears(s: &GameState) -> usize {
    s.permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Grizzly Bears")
        .count()
}

/// Springheart Nantuko: attached to its controller's creature, {1}{G} makes
/// a copy of it; unpaid, an Insect.
#[test]
fn springheart_nantuko_copies_the_enchanted_creature_or_makes_an_insect() {
    let s = nantuko(Some(P0));
    assert_eq!(pt(&s, bf(&s, P0, &GRIZZLY_BEARS)), (3, 3));
    let s = resolve_top(&play_land(&s, P0, &FOREST));
    let paid = pay(&s, P0, Some(Payment::from_pool()));
    assert_eq!(bears(&paid), 2);
    assert_eq!(tokens(&paid, &token_ids::INSECT_1_1_GREEN), 0);
    let unpaid = pay(&s, P0, None);
    assert_eq!(bears(&unpaid), 1);
    assert_eq!(tokens(&unpaid, &token_ids::INSECT_1_1_GREEN), 1);
}

/// Springheart Nantuko: not attached, attached to an opponent's creature, or
/// no longer attached as it resolves, there's nothing to pay for.
#[test]
fn springheart_nantuko_makes_an_insect_when_not_attached_to_your_creature() {
    for s in [nantuko(None), nantuko(Some(P1))] {
        let s = resolve_top(&play_land(&s, P0, &FOREST));
        assert!(s.pending.is_none());
        assert_eq!(tokens(&s, &token_ids::INSECT_1_1_GREEN), 1);
    }
    let s = play_land(&nantuko(Some(P0)), P0, &FOREST);
    let bear = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&play(&s, P0, &MURDER, vec![on(bear)]));
    assert!(s.pending.is_none());
    assert_eq!(tokens(&s, &token_ids::INSECT_1_1_GREEN), 1);
    assert_eq!(pt(&s, bf(&s, P0, &SPRINGHEART_NANTUKO)), (1, 1));
}

/// Trickster's Elk: the enchanted creature is only a green 3/3 Elk creature,
/// still legendary, with no abilities; the Elk itself is a 3/3 creature.
#[test]
fn tricksters_elk_makes_an_elk() {
    let s = plenty(
        Scenario::new()
            .battlefield(P1, &[ISAMARU_HOUND_OF_KONDA, SERRA_ANGEL])
            .hand(P0, &[TRICKSTERS_ELK]),
        P0,
    )
    .build();
    let isamaru = bf(&s, P1, &ISAMARU_HOUND_OF_KONDA);
    let dog = cast_bestowed(&s, P0, &TRICKSTERS_ELK, isamaru);
    let c = dog.characteristics(isamaru).unwrap();
    assert_eq!(c.colors, vec![Color::Green]);
    assert!(c.is_legendary() && c.has_subtype("Elk") && !c.has_subtype("Dog"));
    assert_eq!((c.power, c.toughness), (Some(3), Some(3)));
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = cast_bestowed(&s, P0, &TRICKSTERS_ELK, angel);
    assert_eq!(pt(&s, angel), (3, 3));
    assert!(!s.has_keyword(angel, Keyword::Flying));
}

// ----- Double-faced cards ------------------------------------------------------------------------

/// Bridgeworks Battle: the fight's other creature is optional, and with its
/// own creature gone nobody fights.
#[test]
fn bridgeworks_battle_pumps_and_fights_up_to_one() {
    let card = BRIDGEWORKS_BATTLE_TANGLESPAN_BRIDGEWORKS;
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[card.clone(), SHOCK])
        .mana(P0, ManaType::Green, 3)
        .mana(P0, ManaType::Red, 1)
        .build();
    let (bears, giant) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P1, &HILL_GIANT));
    let alone = play(&s, P0, &card, vec![on(bears)]);
    assert_eq!(pt(&alone, bears), (4, 4));
    assert_eq!(alone.object(bears).unwrap().damage, 0);
    let fight = play(&s, P0, &card, vec![on(bears), on(giant)]);
    assert!(fight.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert_eq!(fight.object(bears).unwrap().damage, 3);

    let s = cast(
        &s,
        P0,
        &card,
        vec![on(bears), on(giant)],
        Payment::from_pool(),
    );
    let s = resolve_stack(&cast(&s, P0, &SHOCK, vec![on(bears)], Payment::from_pool()));
    assert_eq!(s.object(giant).unwrap().damage, 0);
}

/// The land faces: 3 life, or tapped.
#[test]
fn green_land_faces_pay_life_or_enter_tapped() {
    for (card, face) in [
        (
            BRIDGEWORKS_BATTLE_TANGLESPAN_BRIDGEWORKS,
            "Tanglespan Bridgeworks",
        ),
        (
            DISCIPLE_OF_FREYALISE_GARDEN_OF_FREYALISE,
            "Garden of Freyalise",
        ),
    ] {
        let s = Scenario::new()
            .hand(P0, std::slice::from_ref(&card))
            .build();
        let s = play_back_face(&s, &card);
        let paid = option(&s, P0, 1);
        let land = bf(&paid, P0, &card);
        assert_eq!(face_name(&paid, land), face);
        assert!(!paid.object(land).unwrap().tapped);
        assert_eq!(paid.player(P0).life, 17);
        let unpaid = option(&s, P0, 0);
        assert!(unpaid.object(bf(&unpaid, P0, &card)).unwrap().tapped);
    }
}

/// Disciple of Freyalise: sacrificing another creature gains its power, as
/// it last was, in life and cards; declining does nothing.
#[test]
fn disciple_of_freyalise_draws_the_sacrificed_power() {
    let card = DISCIPLE_OF_FREYALISE_GARDEN_OF_FREYALISE;
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &BONESPLITTER, P0, &GRIZZLY_BEARS)
        .hand(P0, std::slice::from_ref(&card))
        .unknown_library(P0, 6)
        .mana(P0, ManaType::Green, 6)
        .build();
    let s = resolve_stack(&cast(&s, P0, &card, vec![], Payment::from_pool()));
    let itself = GameAction::ChooseObjects {
        player: P0,
        objects: vec![bf(&s, P0, &card)],
    };
    assert!(apply(&s, itself, &ApplyFlags::NONE).is_err());
    let did = choose(&s, P0, vec![bf(&s, P0, &GRIZZLY_BEARS)]);
    assert_eq!((did.player(P0).life, did.player(P0).hand.len()), (24, 4));
    let not = choose(&s, P0, vec![]);
    assert_eq!((not.player(P0).life, not.player(P0).hand.len()), (20, 0));
    assert!(not.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

const GRIST: OracleId = GRIST_VORACIOUS_LARVA_GRIST_THE_PLAGUE_SWARM;

/// Grist: another creature reanimated from its controller's graveyard, for
/// {G}, returns Grist transformed with 3 loyalty; not one from an
/// opponent's graveyard, nor one cast from hand.
#[test]
fn grist_transforms_when_a_creature_enters_from_your_graveyard() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[GRIST])
            .graveyard(P0, &[GRIZZLY_BEARS])
            .graveyard(P1, &[HILL_GIANT])
            .hand(P0, &[REANIMATE, BEAR_CUB]),
        P0,
    )
    .build();
    let theirs = on(s.find_in_graveyard(P1, &HILL_GIANT).unwrap());
    assert!(play(&s, P0, &REANIMATE, vec![theirs]).stack.is_empty());
    assert!(play(&s, P0, &BEAR_CUB, vec![]).stack.is_empty());

    let mine = on(s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap());
    let s = play(&s, P0, &REANIMATE, vec![mine]);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let not = pay(&s, P0, None);
    assert_eq!(
        face_name(&not, bf(&not, P0, &GRIST)),
        "Grist, Voracious Larva"
    );
    let s = pay(&s, P0, Some(Payment::from_pool()));
    let grist = bf(&s, P0, &GRIST);
    assert_eq!(face_name(&s, grist), "Grist, the Plague Swarm");
    assert_eq!(s.object(grist).unwrap().counter(&CounterKind::Loyalty), 3);
}

/// Grist: a creature its controller casts from their graveyard, and Grist
/// itself returning from there; gone in response, it stays gone.
#[test]
fn grist_sees_creatures_cast_from_the_graveyard_and_itself() {
    let s = plenty(
        Scenario::new()
            .battlefield(P0, &[GRIST, SIX])
            .graveyard(P0, &[GRIZZLY_BEARS])
            .hand(P0, &[FOREST, MURDER]),
        P0,
    )
    .build();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let payment = Payment {
        additional: vec![AdditionalCost::Discard(
            s.find_in_hand(P0, &FOREST).unwrap(),
        )],
        ..Payment::from_pool()
    };
    let s = resolve_top(&cast_from(&s, P0, bears, vec![], payment).unwrap());
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&play(&s, P0, &MURDER, vec![on(bf(&s, P0, &GRIST))]));
    let s = pay(&s, P0, Some(Payment::from_pool()));
    assert!(s.find_in_graveyard(P0, &GRIST).is_some());

    let s = plenty(
        Scenario::new()
            .graveyard(P0, &[GRIST])
            .hand(P0, &[REANIMATE]),
        P0,
    )
    .build();
    let grist = on(s.find_in_graveyard(P0, &GRIST).unwrap());
    let s = play(&s, P0, &REANIMATE, vec![grist]);
    assert_eq!(s.stack.len(), 1);
}

fn plague_swarm(scenario: Scenario) -> GameState {
    scenario
        .battlefield_transformed(P0, std::slice::from_ref(&GRIST))
        .build()
}

/// Grist, the Plague Swarm's +1: the Insect gets a deathtouch counter only
/// if a black card was milled.
#[test]
fn grist_the_plague_swarm_plus_one() {
    for (library, deathtouch) in [([MURDER, FOREST], true), ([GRIZZLY_BEARS, FOREST], false)] {
        let s = plague_swarm(Scenario::new().library(P0, &library));
        let s = resolve_top(&use_ability(&s, P0, &GRIST, "+1", vec![]).unwrap());
        assert_eq!(s.player(P0).graveyard.len(), 2);
        let insect = bf(&s, P0, &token_ids::INSECT_1_1_BLACK_GREEN);
        assert_eq!(s.has_keyword(insect, Keyword::Deathtouch), deathtouch);
    }
}

/// Grist, the Plague Swarm's -6: a 1/1 black and green Insect copy of each
/// creature card in its controller's graveyard, Grist's own included: with
/// no loyalty left it's there, front face up, before the ability resolves.
#[test]
fn grist_the_plague_swarm_minus_six() {
    let s = plague_swarm(
        Scenario::new()
            .counters(P0, &GRIST, CounterKind::Loyalty, 3)
            .graveyard(P0, &[SERRA_ANGEL, GRIZZLY_BEARS, SHOCK, ORNITHOPTER])
            .graveyard(P1, &[HILL_GIANT]),
    );
    let s = resolve_top(&use_ability(&s, P0, &GRIST, "\u{2212}6", vec![]).unwrap());
    assert_eq!(s.permanents().count(), 4);
    for o in s.permanents() {
        let c = s.characteristics(o.id).unwrap();
        assert_eq!((c.power, c.toughness), (Some(1), Some(1)));
        assert_eq!(c.colors.len(), 2);
        assert!(c.has_subtype("Insect") && c.subtypes.len() == 1);
    }
    let angel = s
        .permanents()
        .find(|o| o.card.name == "Serra Angel")
        .unwrap();
    assert!(s.has_keyword(angel.id, Keyword::Flying));
    assert!(
        s.permanents()
            .any(|o| o.card.name == "Grist, Voracious Larva")
    );
    assert_eq!(s.player(P0).graveyard.len(), 5);
}

/// Primal Prayers: small creature spells for {E}, any time; otherwise as
/// ever.
#[test]
fn primal_prayers_casts_small_creatures_for_energy() {
    let s = Scenario::new()
        .hand(
            P0,
            &[PRIMAL_PRAYERS, GRIZZLY_BEARS, HILL_GIANT, GRIZZLY_BEARS],
        )
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = cast(&s, P0, &PRIMAL_PRAYERS, vec![], Payment::from_pool());
    let mut s = resolve_stack(&s);
    assert_eq!(s.player(P0).energy(), 2);
    let pray = || paid_with(AlternativeCost::Allowed, vec![]);
    let own = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], pray()));
    assert_eq!(own.player(P0).energy(), 1);
    // On the opponent's turn too.
    s.turn.active_player = P1;
    let theirs = cast(&s, P0, &GRIZZLY_BEARS, vec![], pray());
    assert_eq!(theirs.player(P0).energy(), 1);
    assert!(try_cast(&s, P0, &HILL_GIANT, vec![], pray()).is_err());
    let s = Scenario::new().mana(P0, ManaType::Green, 2).add_to(&s);
    let paid = try_cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    assert_eq!(paid.unwrap_err(), InvalidAction::SorceryTiming);
}
