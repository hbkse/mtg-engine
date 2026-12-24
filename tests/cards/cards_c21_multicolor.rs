//! Commander 2021 (C21): multicolor cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn tokens(s: &GameState, player: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.card.is_token && o.card.name == name && o.controller == player)
        .map(|o| o.id)
        .collect()
}

fn has(s: &GameState, id: ObjectId, keyword: Keyword) -> bool {
    s.has_keyword(id, keyword)
}

/// Adrix and Nev: twice as many tokens, each with what the effect gives them
/// (a Fractal's counters); the opponent's tokens aren't doubled.
#[test]
fn adrix_and_nev_double_tokens_you_create() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[ADRIX_AND_NEV_TWINCASTERS])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .hand(P0, &[OVERSIMPLIFY]),
        P0,
        "{3}{G}{U}",
    )
    .build();
    // Oversimplify exiles them first, so nothing is doubled.
    let after = resolve_top(&cast(&s, P0, &OVERSIMPLIFY, vec![], Payment::from_pool()));
    assert_eq!(tokens(&after, P0, "Fractal Token").len(), 1);
    let s = Scenario::new()
        .battlefield(P0, &[ADRIX_AND_NEV_TWINCASTERS, SEQUENCE_ENGINE])
        .battlefield(P1, &[SEQUENCE_ENGINE])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let engine = bf(&s, P0, &SEQUENCE_ENGINE);
    let i = ability_index(&s, engine, "Fractal");
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(
        &activate_x(
            &s,
            P0,
            engine,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
            2,
        )
        .unwrap(),
    );
    let made = tokens(&s, P0, "Fractal Token");
    assert_eq!(
        made.iter().map(|f| pt(&s, *f)).collect::<Vec<_>>(),
        [(2, 2), (2, 2)]
    );
}

/// Adrix and Nev: ward {2}.
#[test]
fn adrix_and_nev_have_ward_two() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P1, &[ADRIX_AND_NEV_TWINCASTERS])
            .hand(P0, &[LIGHTNING_BOLT]),
        P0,
        "{2}{R}",
    )
    .build();
    let merfolk = bf(&s, P1, &ADRIX_AND_NEV_TWINCASTERS);
    let bolt = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(merfolk)],
        Payment::from_pool(),
    );
    let s = resolve_top(&bolt);
    let countered = pay(&s, P0, None);
    assert!(countered.stack.is_empty());
    bf(&countered, P1, &ADRIX_AND_NEV_TWINCASTERS);
    let paid = resolve_stack(&pay(&s, P0, Some(Payment::from_pool())));
    assert!(
        paid.find_on_battlefield(P1, &ADRIX_AND_NEV_TWINCASTERS)
            .is_none()
    );
}

/// Alibou: other artifact creatures have haste; when artifact creatures
/// attack, damage and scry for the tapped artifacts, once.
#[test]
fn alibou_deals_damage_and_scries_for_tapped_artifacts() {
    let build = |others: &[OracleId]| {
        Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[ALIBOU_ANCIENT_WITNESS])
            .battlefield(P0, others)
            .battlefield_tapped(P0, &[SOL_RING, FOREST])
            .library(P0, &[FOREST, SHOCK, DIVINATION, FOREST, FOREST])
            .build()
    };
    let s = build(&[MEMNITE, GRIZZLY_BEARS]);
    let (alibou, memnite, bears) = (
        bf(&s, P0, &ALIBOU_ANCIENT_WITNESS),
        bf(&s, P0, &MEMNITE),
        bf(&s, P0, &GRIZZLY_BEARS),
    );
    assert!(has(&s, memnite, Keyword::Haste));
    assert!(!has(&s, alibou, Keyword::Haste) && !has(&s, bears, Keyword::Haste));
    // Memnite and Alibou attack: they and the Sol Ring are tapped, the land isn't
    // an artifact.
    let s = attack(&s, P0, &[alibou, memnite, bears], P1);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!(s.player(P1).life, 17);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::Scry { .. },
        ..
    }) = &s.pending
    else {
        panic!("scry 3, got {:?}", s.pending)
    };
    let top: Vec<ObjectId> = s.player(P0).library[..3].to_vec();
    let s = choose(&s, P0, top.clone());
    let s = if s.pending.is_some() {
        choose(&s, P0, top)
    } else {
        s
    };
    assert_eq!(s.player(P0).library.len(), 5);
    // Only a nonartifact creature attacks: no trigger.
    let s = build(&[MEMNITE, GRIZZLY_BEARS]);
    let s = attack(&s, P0, &[bf(&s, P0, &GRIZZLY_BEARS)], P1);
    assert!(s.pending.is_none() && s.stack.is_empty());
}

/// Alibou: with no legal target as it resolves, no scry.
#[test]
fn alibou_does_nothing_if_its_target_is_gone() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ALIBOU_ANCIENT_WITNESS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[SHOCK])
        .battlefield(P0, &[MOUNTAIN])
        .library(P0, &[FOREST, SHOCK])
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let mountain = bf(&s, P0, &MOUNTAIN);
    let s = attack(&s, P0, &[bf(&s, P0, &ALIBOU_ANCIENT_WITNESS)], P1);
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(bears)],
        Payment::tap(&[mountain]),
    ));
    let s = resolve_top(&s);
    assert!(s.pending.is_none() && s.stack.is_empty());
}

/// Gyome: a Food for each nontoken creature that entered under your control
/// this turn, itself included, though it's gone since; tokens don't count.
#[test]
fn gyome_makes_food_for_nontoken_creatures_that_entered() {
    let s = pool_for(
        Scenario::new()
            .hand(P0, &[GYOME_MASTER_CHEF, MEMNITE, SHOCK, RAISE_THE_ALARM])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5),
        P0,
        "{2}{B}{G}{R}{1}{W}",
    )
    .build();
    let s = resolve_top(&cast(&s, P0, &MEMNITE, vec![], Payment::default()));
    let memnite = bf(&s, P0, &MEMNITE);
    let red = Payment::from_pool();
    let s = resolve_top(&cast(&s, P0, &SHOCK, vec![Target::Object(memnite)], red));
    assert!(s.find_on_battlefield(P0, &MEMNITE).is_none());
    let s = resolve_top(&cast(
        &s,
        P0,
        &RAISE_THE_ALARM,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&cast(
        &s,
        P0,
        &GYOME_MASTER_CHEF,
        vec![],
        Payment::from_pool(),
    ));
    let s = through_end_step(&s);
    assert_eq!(tokens(&s, P0, "Food Token").len(), 2, "Memnite and Gyome");
}

/// Gyome: {1} and a Food make a creature indestructible and tap it, tapped
/// already or not.
#[test]
fn gyome_protects_a_creature_for_a_food() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[GYOME_MASTER_CHEF])
            .unknown_library(P0, 5)
            .hand(P0, &[MEMNITE])
            .unknown_library(P1, 5),
        P0,
        "{0}",
    )
    .battlefield(P0, &[FOREST])
    .battlefield_tapped(P1, &[GRIZZLY_BEARS])
    .build();
    let s = resolve_top(&cast(&s, P0, &MEMNITE, vec![], Payment::default()));
    let s = through_end_step(&s);
    let [food] = tokens(&s, P0, "Food Token")[..] else {
        panic!("one Food")
    };
    let (gyome, bears, memnite) = (
        bf(&s, P0, &GYOME_MASTER_CHEF),
        bf(&s, P1, &GRIZZLY_BEARS),
        bf(&s, P0, &MEMNITE),
    );
    let i = ability_index(&s, gyome, "Sacrifice a Food");
    let land = Payment::tap(&[bf(&s, P0, &FOREST)]);
    let with = |id| Payment {
        additional: vec![AdditionalCost::Sacrifice(id)],
        ..land.clone()
    };
    let go = |target, paid| activate(&s, P0, gyome, i, vec![Target::Object(target)], paid);
    assert!(go(bears, with(memnite)).is_err(), "not a Food");
    for target in [bears, memnite] {
        let s = resolve_top(&go(target, with(food)).unwrap());
        assert!(has(&s, target, Keyword::Indestructible));
        assert!(s.object(target).unwrap().tapped);
        assert!(tokens(&s, P0, "Food Token").is_empty());
    }
}

/// Inkshield: all combat damage to you is prevented, an Inkling for each 1.
#[test]
fn inkshield_turns_combat_damage_into_inklings() {
    let s = pool_for(
        Scenario::new()
            .active_player(P1)
            .step(Step::DeclareAttackers)
            .battlefield(P1, &[GRIZZLY_BEARS, MEMNITE])
            .hand(P0, &[INKSHIELD])
            .battlefield(P0, &[PLAINS, PLAINS, PLAINS, PLAINS, SWAMP])
            .hand(P1, &[SHOCK])
            .battlefield(P1, &[MOUNTAIN]),
        P0,
        "{0}",
    )
    .build();
    let s = attack(
        &s,
        P1,
        &[bf(&s, P1, &GRIZZLY_BEARS), bf(&s, P1, &MEMNITE)],
        P0,
    );
    let s = act(&s, GameAction::pass(P1));
    let lands: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.controller == P0)
        .map(|o| o.id)
        .collect();
    let s = resolve_top(&cast(&s, P0, &INKSHIELD, vec![], Payment::tap(&lands)));
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    });
    assert_eq!(s.player(P0).life, 20);
    let made = tokens(&s, P0, "Inkling Token");
    assert_eq!(made.len(), 3);
    assert_eq!(pt(&s, made[0]), (2, 1));
    assert!(has(&s, made[0], Keyword::Flying));
    // Noncombat damage isn't prevented.
    let mountain = Payment::tap(&[bf(&s, P1, &MOUNTAIN)]);
    let s = resolve_top(&cast(&s, P1, &SHOCK, vec![Target::Player(P0)], mountain));
    assert_eq!(s.player(P0).life, 18);
    assert_eq!(tokens(&s, P0, "Inkling Token").len(), 3);
}

/// Osgir: {1} and an artifact give a creature of yours +2/+0.
#[test]
fn osgir_sacrifices_an_artifact_for_power() {
    let s = Scenario::new()
        .battlefield(P0, &[OSGIR_THE_RECONSTRUCTOR, SOL_RING])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let osgir = bf(&s, P0, &OSGIR_THE_RECONSTRUCTOR);
    let i = ability_index(&s, osgir, "+2/+0");
    let go = |target| {
        let paid = sacrificing(bf(&s, P0, &SOL_RING));
        activate(&s, P0, osgir, i, vec![Target::Object(target)], paid)
    };
    assert!(go(bf(&s, P1, &GRIZZLY_BEARS)).is_err());
    let s = resolve_top(&go(osgir).unwrap());
    assert_eq!(pt(&s, osgir), (6, 4));
    assert!(s.find_in_graveyard(P0, &SOL_RING).is_some());
}

/// Osgir: X is the exiled artifact card's mana value; two tokens copy it;
/// only as a sorcery.
#[test]
fn osgir_copies_an_exiled_artifact_card_twice() {
    let build = |p| {
        Scenario::new()
            .active_player(p)
            .battlefield(P0, &[OSGIR_THE_RECONSTRUCTOR])
            .graveyard(P0, &[SOL_RING, GRIZZLY_BEARS])
            .graveyard(P1, &[SOL_RING])
            .mana(P0, ManaType::Colorless, 2)
            .build()
    };
    let go = |s: &GameState, card, x| {
        let osgir = bf(s, P0, &OSGIR_THE_RECONSTRUCTOR);
        let i = ability_index(s, osgir, "Create two tokens");
        let paid = Payment {
            additional: vec![AdditionalCost::Exile(card)],
            ..Payment::from_pool()
        };
        activate_x(s, P0, osgir, i, vec![], paid, x)
    };
    let s = build(P0);
    let ring = s.find_in_graveyard(P0, &SOL_RING).unwrap();
    assert!(go(&s, ring, 2).is_err(), "mana value 1");
    assert!(go(&s, s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap(), 2).is_err());
    assert!(go(&s, s.find_in_graveyard(P1, &SOL_RING).unwrap(), 1).is_err());
    let after = go(&s, ring, 1).unwrap();
    exiled(&after, &SOL_RING);
    let after = resolve_top(&after);
    assert_eq!(tokens(&after, P0, "Sol Ring").len(), 2);
    let s = act(&build(P1), GameAction::pass(P1));
    let ring = s.find_in_graveyard(P0, &SOL_RING).unwrap();
    assert!(go(&s, ring, 1).is_err(), "only as a sorcery");
}

/// Oversimplify: each player's Fractal has the total power of the creatures
/// they controlled (not owned), as they last existed; a player who had none
/// has a 0/0, which dies.
#[test]
fn oversimplify_counts_the_power_each_player_controlled() {
    let s = pool_for(
        Scenario::new()
            .hand(P0, &[OVERSIMPLIFY, HARMLESS_OFFERING, RAISE_THE_ALARM])
            .battlefield(P0, &[SERRA_ANGEL, GRIZZLY_BEARS])
            .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 3)
            .battlefield(P1, &[MEMNITE]),
        P0,
        "{4}{W}{R}{G}{U}{2}{2}",
    )
    .build();
    // P1 controls P0's Serra Angel; P0 has two 1/1 tokens too.
    let s = give_away(&s, P0, bf(&s, P0, &SERRA_ANGEL));
    let s = resolve_top(&cast(
        &s,
        P0,
        &RAISE_THE_ALARM,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&cast(&s, P0, &OVERSIMPLIFY, vec![], Payment::from_pool()));
    exiled(&s, &GRIZZLY_BEARS);
    let sizes = |p| -> Vec<_> {
        tokens(&s, p, "Fractal Token")
            .iter()
            .map(|f| pt(&s, *f))
            .collect()
    };
    assert_eq!(sizes(P0), [(7, 7)], "5 and two 1s");
    assert_eq!(sizes(P1), [(5, 5)], "4 and 1");
    assert_eq!(
        s.permanents().filter(|o| s.power(o.id).is_some()).count(),
        2
    );

    let s = pool_for(
        Scenario::new()
            .hand(P0, &[OVERSIMPLIFY])
            .battlefield(P0, &[MEMNITE]),
        P0,
        "{3}{G}{U}",
    )
    .build();
    let s = resolve_top(&cast(&s, P0, &OVERSIMPLIFY, vec![], Payment::from_pool()));
    assert_eq!(tokens(&s, P0, "Fractal Token").len(), 1);
    assert!(tokens(&s, P1, "Fractal Token").is_empty());
}

fn reinterpret_a(spell: &OracleId, cost: &str, targets: Vec<Target>, x: u32) -> GameState {
    let s = pool_for(
        Scenario::new()
            .active_player(P1)
            .hand(P1, std::slice::from_ref(spell))
            .hand(P0, &[REINTERPRET, GRIZZLY_BEARS, SERRA_ANGEL, FOREST]),
        P1,
        cost,
    );
    let s = pool_for(s, P0, "{2}{U}{R}").build();
    let s = cast_x(&s, P1, spell, targets, x, Payment::from_pool());
    let s = act(&s, GameAction::pass(P1));
    let on_stack = spell_at(&s, 0);
    let target = vec![Target::Object(on_stack)];
    resolve_top(&cast(&s, P0, &REINTERPRET, target, Payment::from_pool()))
}

/// Reinterpret: counters the spell; then a spell with equal or lesser mana
/// value from hand, free, at instant speed, or none.
#[test]
fn reinterpret_counters_and_casts_a_cheaper_spell() {
    let s = reinterpret_a(&DIVINATION, "{2}{U}", vec![], 0);
    assert!(s.find_in_graveyard(P1, &DIVINATION).is_some());
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_in_hand(P0, &SERRA_ANGEL).unwrap();
    assert!(
        cast_from(&s, P0, angel, vec![], free()).is_err(),
        "5 is more than 3"
    );
    let cast_it = resolve_stack(&cast_from(&s, P0, bears, vec![], free()).unwrap());
    bf(&cast_it, P0, &GRIZZLY_BEARS);
    let declined = resolve_stack(&option(&s, P0, 0));
    assert!(declined.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
}

/// Reinterpret: a countered {X} spell's mana value has the X it was cast
/// with; a spell that can't be countered still lets you cast one.
#[test]
fn reinterpret_uses_x_and_works_on_an_uncounterable_spell() {
    let s = reinterpret_a(&BLAZE, "{4}{R}", vec![Target::Player(P0)], 4);
    let angel = s.find_in_hand(P0, &SERRA_ANGEL).unwrap();
    let s = choose(&s, P0, vec![angel]);
    let s = resolve_stack(&cast_from(&s, P0, angel, vec![], free()).unwrap());
    bf(&s, P0, &SERRA_ANGEL);
    assert_eq!(s.player(P0).life, 20);
    // Shock's mana value 1: nothing in hand is cheap enough.
    let s = reinterpret_a(&SHOCK, "{R}", vec![Target::Player(P0)], 0);
    assert!(s.pending.is_none(), "{:?}", s.pending);

    let s = pool_for(
        pool_for(
            Scenario::new()
                .active_player(P1)
                .battlefield(P1, &[SERRA_ANGEL])
                .hand(P1, &[HEATED_DEBATE])
                .hand(P0, &[REINTERPRET, GRIZZLY_BEARS]),
            P1,
            "{2}{R}",
        ),
        P0,
        "{2}{U}{R}",
    )
    .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = cast(
        &s,
        P1,
        &HEATED_DEBATE,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    );
    let s = act(&s, GameAction::pass(P1));
    let debate = Target::Object(spell_at(&s, 0));
    let s = resolve_top(&cast(
        &s,
        P0,
        &REINTERPRET,
        vec![debate],
        Payment::from_pool(),
    ));
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let s = cast_from(&s, P0, bears, vec![], free()).unwrap();
    assert_eq!(s.stack.len(), 2, "Heated Debate is still there");
}

/// Revival Experiment: one card for each permanent type, an artifact creature
/// standing for one of its types; 3 life for each; it's exiled.
#[test]
fn revival_experiment_returns_one_card_of_each_type() {
    let s = pool_for(
        Scenario::new()
            .hand(P0, &[REVIVAL_EXPERIMENT])
            .graveyard(P0, &[MEMNITE, GRIZZLY_BEARS, SERRA_ANGEL, FOREST, SHOCK]),
        P0,
        "{4}{B}{G}",
    )
    .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &REVIVAL_EXPERIMENT,
        vec![],
        Payment::from_pool(),
    ));
    let find = |c: &OracleId| s.find_in_graveyard(P0, c).unwrap();
    let pick = |cards: &[&OracleId]| {
        let objects = cards.iter().map(|c| find(c)).collect();
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects,
            },
            &ApplyFlags::NONE,
        )
    };
    assert!(
        pick(&[&GRIZZLY_BEARS, &SERRA_ANGEL]).is_err(),
        "two creature cards"
    );
    assert!(pick(&[&MEMNITE, &GRIZZLY_BEARS, &SERRA_ANGEL]).is_err());
    assert!(pick(&[&SHOCK]).is_err());
    let all = pick(&[&MEMNITE, &GRIZZLY_BEARS, &FOREST]).unwrap();
    bf(&all, P0, &MEMNITE);
    bf(&all, P0, &GRIZZLY_BEARS);
    bf(&all, P0, &FOREST);
    assert_eq!(all.player(P0).life, 11);
    exiled(&all, &REVIVAL_EXPERIMENT);
    let none = pick(&[]).unwrap();
    assert_eq!(none.player(P0).life, 20);
    exiled(&none, &REVIVAL_EXPERIMENT);
}

/// Revival Experiment: a card that couldn't be put onto the battlefield (an
/// Aura with nothing to enchant, 303.4g) wasn't returned, so it costs no life.
#[test]
fn revival_experiment_costs_life_only_for_cards_returned() {
    let s = pool_for(
        Scenario::new()
            .hand(P0, &[REVIVAL_EXPERIMENT])
            .graveyard(P0, &[PACIFISM, SOL_RING]),
        P0,
        "{4}{B}{G}",
    )
    .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &REVIVAL_EXPERIMENT,
        vec![],
        Payment::from_pool(),
    ));
    let aura = s.find_in_graveyard(P0, &PACIFISM).unwrap();
    let ring = s.find_in_graveyard(P0, &SOL_RING).unwrap();
    let objects = vec![aura, ring];
    let s = match apply(
        &s,
        GameAction::ChooseObjects {
            player: P0,
            objects,
        },
        &ApplyFlags::NONE,
    ) {
        Ok(s) => s,
        Err(_) => choose(&s, P0, vec![ring]),
    };
    assert!(s.find_in_graveyard(P0, &PACIFISM).is_some());
    bf(&s, P0, &SOL_RING);
    assert_eq!(s.player(P0).life, 17);
}

/// Veyran: magecraft triggers twice, its own too, when you cast; another
/// trigger (a creature entering) doesn't.
#[test]
fn veyran_doubles_triggers_caused_by_casting() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[VEYRAN_VOICE_OF_DUALITY, CLEVER_LUMIMANCER])
            .hand(P0, &[SHOCK, MEMNITE])
            .battlefield(P0, &[SOUL_WARDEN]),
        P0,
        "{R}",
    )
    .build();
    let veyran = bf(&s, P0, &VEYRAN_VOICE_OF_DUALITY);
    let mage = bf(&s, P0, &CLEVER_LUMIMANCER);
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 5, "Shock, two of each magecraft ability");
    let s = resolve_stack(&s);
    assert_eq!((pt(&s, veyran), pt(&s, mage)), ((4, 4), (4, 5)));
    // A creature spell, and a creature entering, aren't its cause.
    let s = cast(&s, P0, &MEMNITE, vec![], Payment::default());
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(s.stack.len(), 1, "Soul Warden once");
}

/// Veyran: copying a spell is a cause too; two Veyrans make three triggers;
/// the opponent's spells do nothing.
#[test]
fn veyran_doubles_triggers_caused_by_copying() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[CLEVER_LUMIMANCER])
            .hand(P0, &[SHOCK, TWINCAST]),
        P0,
        "{R}{U}{U}",
    );
    let s = s.battlefield(P0, &[VEYRAN_VOICE_OF_DUALITY]).build();
    let mage = bf(&s, P0, &CLEVER_LUMIMANCER);
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let shock = Target::Object(spell_at(&s, 0));
    let mut s = cast(&s, P0, &TWINCAST, vec![shock], Payment::from_pool());
    // Twincast resolves: its copy triggers again.
    while !s.stack.is_empty() {
        s = match &s.pending {
            Some(Decision::EffectChoice { .. }) => choose_targets(&s, P0, vec![Target::Player(P1)]),
            Some(_) => choose_targets(&s, P0, vec![Target::Player(P1)]),
            None => resolve_top(&s),
        };
    }
    assert_eq!(pt(&s, mage), (12, 13), "two casts and a copy, twice each");
    assert_eq!(s.player(P1).life, 16);

    let s = pool_for(
        Scenario::new()
            .permanent(P0, {
                let mut twin = registry::card(&VEYRAN_VOICE_OF_DUALITY).unwrap();
                twin.supertypes.clear();
                twin
            })
            .battlefield(P0, &[VEYRAN_VOICE_OF_DUALITY, CLEVER_LUMIMANCER])
            .hand(P0, &[SHOCK])
            .hand(P1, &[SHOCK])
            .mana(P1, ManaType::Red, 1),
        P0,
        "{R}",
    )
    .build();
    let mage = bf(&s, P0, &CLEVER_LUMIMANCER);
    let theirs = act(&s, GameAction::pass(P0));
    let theirs = cast(
        &theirs,
        P1,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    assert_eq!(theirs.stack.len(), 1);
    let s = resolve_stack(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(pt(&s, mage), (6, 7), "three times");
}

/// Wake the Past: every artifact card in your graveyard, with haste.
#[test]
fn wake_the_past_returns_artifacts_with_haste() {
    let s = pool_for(
        Scenario::new()
            .hand(P0, &[WAKE_THE_PAST])
            .graveyard(P0, &[MEMNITE, SOL_RING, GRIZZLY_BEARS])
            .graveyard(P1, &[MEMNITE])
            .unknown_library(P1, 5),
        P0,
        "{5}{R}{W}",
    )
    .build();
    let s = resolve_top(&cast(&s, P0, &WAKE_THE_PAST, vec![], Payment::from_pool()));
    let memnite = bf(&s, P0, &MEMNITE);
    bf(&s, P0, &SOL_RING);
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P1, &MEMNITE).is_some());
    assert!(has(&s, memnite, Keyword::Haste));
    let s = advance_until(&s, |s| s.turn.number == 2);
    assert!(!has(&s, memnite, Keyword::Haste));
}

/// Willowdusk: the greater of the life gained and the life lost this turn,
/// each a total; another creature; only as a sorcery.
#[test]
fn willowdusk_counts_the_greater_of_life_gained_and_lost() {
    let go = |spells: &[(&OracleId, bool)]| {
        let mut s = pool_for(
            Scenario::new()
                .battlefield(P0, &[WILLOWDUSK_ESSENCE_SEER, GRIZZLY_BEARS])
                .hand(P0, &[SHOCK, LIGHTNING_BOLT, HEALING_SALVE])
                .unknown_library(P0, 3),
            P0,
            "{R}{R}{W}{1}",
        )
        .build();
        for (spell, modal) in spells {
            let target = vec![Target::Player(P0)];
            s = resolve_top(&cast_mode(
                &s,
                P0,
                spell,
                target,
                Payment::from_pool(),
                modal.then_some(0),
            ));
        }
        let (seer, bears) = (
            bf(&s, P0, &WILLOWDUSK_ESSENCE_SEER),
            bf(&s, P0, &GRIZZLY_BEARS),
        );
        let i = ability_index(&s, seer, "whichever is greater");
        let aim = |t| {
            activate(
                &s,
                P0,
                seer,
                i,
                vec![Target::Object(t)],
                Payment::from_pool(),
            )
        };
        assert!(aim(seer).is_err(), "another creature");
        let s = resolve_top(&aim(bears).unwrap());
        s.object(bears)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne)
    };
    assert_eq!(go(&[]), 0);
    assert_eq!(
        go(&[(&HEALING_SALVE, true), (&SHOCK, false)]),
        3,
        "gained 3, lost 2"
    );
    assert_eq!(
        go(&[
            (&HEALING_SALVE, true),
            (&SHOCK, false),
            (&LIGHTNING_BOLT, false)
        ]),
        5,
        "gained 3, lost 5"
    );
}

/// Zaffai: scry 1 for any instant or sorcery, a 4/4 at mana value 5, 10
/// damage at 10, X counted as cast.
#[test]
fn zaffai_rewards_big_spells() {
    let go = |x: u32| {
        let s = Scenario::new()
            .battlefield(P0, &[ZAFFAI_THUNDER_CONDUCTOR])
            .battlefield(P1, &[SERRA_ANGEL])
            .hand(P0, &[BLAZE])
            .library(P0, &[FOREST, FOREST])
            .mana(P0, ManaType::Red, x + 1)
            .build();
        let angel = Target::Object(bf(&s, P1, &SERRA_ANGEL));
        let s = cast_x(&s, P0, &BLAZE, vec![angel], x, Payment::from_pool());
        let s = resolve_top(&s);
        assert!(matches!(
            s.pending,
            Some(Decision::EffectChoice {
                choice: EffectChoice::Scry { .. },
                ..
            })
        ));
        let s = keep_all(&s);
        assert_eq!(s.stack.len(), 1, "Blaze hasn't resolved");
        let made = tokens(&s, P0, "Elemental Token");
        if let Some(e) = made.first() {
            assert_eq!(pt(&s, *e), (4, 4));
        }
        (made.len(), s.player(P1).life)
    };
    assert_eq!(go(3), (0, 20));
    assert_eq!(go(4), (1, 20));
    assert_eq!(go(8), (1, 20));
    assert_eq!(go(9), (1, 10));
}

/// Veyran: prowess is a triggered ability of a permanent too.
#[test]
fn veyran_doubles_prowess() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[VEYRAN_VOICE_OF_DUALITY, MONASTERY_SWIFTSPEAR])
            .hand(P0, &[SHOCK]),
        P0,
        "{R}",
    )
    .build();
    let s = resolve_stack(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(pt(&s, bf(&s, P0, &MONASTERY_SWIFTSPEAR)), (3, 4));
}

/// Esix: the first time you'd create tokens during each of your turns, you
/// may choose another creature (anyone's) and make that many copies of it
/// instead, whatever tokens they'd be; declined, or on another player's
/// turn, there's no other chance.
#[test]
fn esix_makes_copies_of_a_chosen_creature_instead() {
    let s = Scenario::new()
        .battlefield(P0, &[ESIX_FRACTAL_BLOOM, BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[RAISE_THE_ALARM, RAISE_THE_ALARM])
        .mana(P0, ManaType::White, 4)
        .build();
    let esix = s.find_on_battlefield(P0, &ESIX_FRACTAL_BLOOM).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let alarm =
        |s: &GameState| resolve_top(&cast(s, P0, &RAISE_THE_ALARM, vec![], Payment::from_pool()));
    let asked = alarm(&s);
    let s = option(&asked, P0, 1);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseObjects { candidates, .. },
        ..
    }) = &s.pending
    else {
        panic!("{:?}", s.pending)
    };
    assert!(candidates.contains(&bears) && !candidates.contains(&esix));
    let s = choose(&s, P0, vec![bears]);
    assert_eq!(tokens(&s, P0, "Grizzly Bears").len(), 2);
    let s = alarm(&s);
    assert_eq!(s.pending, None, "not the first time this turn");
    assert_eq!(tokens(&s, P0, "Soldier Token").len(), 2);

    let s = option(&asked, P0, 0);
    assert_eq!(tokens(&s, P0, "Soldier Token").len(), 2);
    assert_eq!(alarm(&s).pending, None);

    // On the opponent's turn.
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[ESIX_FRACTAL_BLOOM, BEAR_CUB])
        .hand(P0, &[RAISE_THE_ALARM])
        .mana(P0, ManaType::White, 2)
        .build();
    let s = alarm(&act(&s, GameAction::pass(P1)));
    assert_eq!(s.pending, None);
    assert_eq!(tokens(&s, P0, "Soldier Token").len(), 2);
}
