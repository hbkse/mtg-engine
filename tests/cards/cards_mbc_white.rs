//! Behaviour tests for the white Mystery Booster Commander (MBC) cards: each
//! test plays the card and checks the result against its Oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// The tokens `p` controls with this name.
fn tokens(s: &GameState, p: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == p && o.card.is_token && o.card.name.starts_with(name))
        .map(|o| o.id)
        .collect()
}

#[test]
fn ekthi_gives_your_equipment_living_weapon_and_your_phyrexians_a_bonus() {
    // "Other Phyrexians you control get +1/+1. Each Equipment you control has
    // living weapon."
    let s = Scenario::new()
        .battlefield(P0, &[EKTHI_CONTAMINATOR_PRIEST])
        .battlefield(P1, &[ICHORCLAW_MYR])
        .hand(P0, &[BONESPLITTER])
        .hand(P1, &[BONESPLITTER])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let ekthi = bf(&s, P0, &EKTHI_CONTAMINATOR_PRIEST);
    assert_eq!(pt(&s, ekthi), (3, 3));
    assert_eq!(pt(&s, bf(&s, P1, &ICHORCLAW_MYR)), (1, 1), "theirs");
    let s = play(&s, P0, &BONESPLITTER, vec![]);
    assert_eq!(s.stack.len(), 1, "living weapon");
    let s = resolve_top(&s);
    let germ = tokens(&s, P0, "Phyrexian Germ");
    assert_eq!(germ.len(), 1);
    // 0/0, +1/+1 from Ekthi, +2/+0 from the Equipment.
    assert_eq!(pt(&s, germ[0]), (3, 1));
    let splitter = bf(&s, P0, &BONESPLITTER);
    assert_eq!(s.object(splitter).unwrap().attached_to, Some(germ[0]));
}

#[test]
fn grakk_draws_once_a_turn_for_an_aura_on_their_creature_and_stays_out_of_combat() {
    // "Whenever you cast an Aura spell that targets a creature an opponent
    // controls, draw a card. This ability triggers only once each turn."
    let s = Scenario::new()
        .battlefield(P0, &[GRAKK_THE_PACIFIST])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[HOLY_STRENGTH, PACIFISM, PACIFISM])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::White, 9)
        .build();
    let grakk = bf(&s, P0, &GRAKK_THE_PACIFIST);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = cast(
        &s,
        P0,
        &HOLY_STRENGTH,
        vec![Target::Object(grakk)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 1, "your own creature");
    let s = resolve_top(&s);
    let s = cast(
        &s,
        P0,
        &PACIFISM,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2);
    let hand = s.player(P0).hand.len();
    let s = resolve_stack(&s);
    assert_eq!(s.player(P0).hand.len(), hand + 1);
    let s = cast(
        &s,
        P0,
        &PACIFISM,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 1, "once each turn");

    // "Grakk can't attack or block."
    let s = Scenario::new()
        .battlefield(P0, &[GRAKK_THE_PACIFIST])
        .step(Step::DeclareAttackers)
        .build();
    assert!(try_declare_attack(&s, P0, &[bf(&s, P0, &GRAKK_THE_PACIFIST)], P1).is_err());
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[GRAKK_THE_PACIFIST])
        .step(Step::DeclareAttackers)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = to_declare_blockers(&attack(&s, P0, &[bears], P1));
    assert!(try_declare_blocks(&s, P1, &[(bf(&s, P1, &GRAKK_THE_PACIFIST), bears)]).is_err());
}

#[test]
fn nivea_may_take_your_blocked_creatures_out_of_combat() {
    // "Whenever a creature you control becomes blocked, you may untap it and
    // remove it from combat."
    let s = Scenario::new()
        .battlefield(P0, &[NIVEA_BELOVED_BATTLEMAGE, GRIZZLY_BEARS])
        .battlefield(P1, &[GIANT_SPIDER])
        .step(Step::DeclareAttackers)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let spider = bf(&s, P1, &GIANT_SPIDER);
    let s = to_declare_blockers(&attack(&s, P0, &[bears], P1));
    let s = resolve_top(&block(&s, P1, spider, bears));
    let after = |choice| {
        advance_until(&option(&s, P0, choice), |s| {
            s.turn.step == Step::PostcombatMain && s.priority.is_some()
        })
    };
    let saved = after(1);
    assert!(!saved.object(bears).unwrap().tapped);
    assert_eq!(saved.player(P1).life, 20);
    let fought = after(0);
    assert!(fought.object(bears).is_none_or(|o| !o.is_on_battlefield()));
}

#[test]
fn nivea_becomes_akroma() {
    let s = Scenario::new()
        .battlefield(P0, &[NIVEA_BELOVED_BATTLEMAGE])
        .mana(P0, ManaType::White, 8)
        .build();
    let s = use_ability(&s, P0, &NIVEA_BELOVED_BATTLEMAGE, "Sacrifice Nivea", vec![]).unwrap();
    assert!(s.find_in_graveyard(P0, &NIVEA_BELOVED_BATTLEMAGE).is_some());
    let s = resolve_top(&s);
    let akroma = bf(&s, P0, &AKROMA_ANGEL_OF_WRATH);
    let o = s.object(akroma).unwrap();
    assert!(o.card.is_token && o.card.is_legendary());
    assert_eq!(pt(&s, akroma), (6, 6));
    for k in [
        Keyword::Flying,
        Keyword::FirstStrike,
        Keyword::Vigilance,
        Keyword::Trample,
        Keyword::Haste,
    ] {
        assert!(s.has_keyword(akroma, k));
    }
}

#[test]
fn seluma_returns_an_angel_card() {
    let s = Scenario::new()
        .battlefield(P0, &[SELUMA_LIGHT_OF_AYSEN])
        .graveyard(P0, &[SERRA_ANGEL, GRIZZLY_BEARS])
        .graveyard(P1, &[SERRA_ANGEL])
        .build();
    let seluma = bf(&s, P0, &SELUMA_LIGHT_OF_AYSEN);
    let s = attack(&to_declare_attackers(&s), P0, &[seluma], P1);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && (s.pending.is_some() || !s.stack.is_empty())
    });
    assert_eq!(s.player(P1).life, 16);
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let s = if s.pending.is_some() {
        for wrong in [
            s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap(),
            s.find_in_graveyard(P1, &SERRA_ANGEL).unwrap(),
        ] {
            let targets = vec![Target::Object(wrong)];
            let action = GameAction::ChooseTargets {
                player: P0,
                targets,
            };
            assert!(apply(&s, action, &ApplyFlags::NONE).is_err());
        }
        choose_targets(&s, P0, vec![Target::Object(angel)])
    } else {
        s
    };
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
}

#[test]
fn worzel_makes_a_cat_that_adds_loyalty_to_each_of_your_planeswalkers() {
    let s = Scenario::new()
        .battlefield(P0, &[WORZEL_THE_PROTECTOR])
        .permanent(P0, test_jace())
        .permanent(P1, test_jace())
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let worzel = bf(&s, P0, &WORZEL_THE_PROTECTOR);
    let jace = OracleId::new("test-jace");
    let s =
        resolve_top(&use_ability(&s, P0, &WORZEL_THE_PROTECTOR, "Create a 1/1", vec![]).unwrap());
    let cat = tokens(&s, P0, "Cat")[0];
    assert_eq!(pt(&s, cat), (1, 1));
    let i = ability_index(&s, cat, "loyalty counter");
    assert!(
        activate(&s, P0, cat, i, vec![], Payment::default()).is_err(),
        "summoning sick"
    );
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain && s.priority == Some(P0)
    });
    let s = resolve_top(&activate(&s, P0, cat, i, vec![], Payment::default()).unwrap());
    let loyalty = |p, id: ObjectId| {
        let o = s.object(id).unwrap();
        assert_eq!(o.controller, p);
        o.counter(&CounterKind::Loyalty)
    };
    assert_eq!(loyalty(P0, worzel), 5);
    assert_eq!(loyalty(P0, bf(&s, P0, &jace)), 4);
    assert_eq!(loyalty(P1, bf(&s, P1, &jace)), 3);
}

#[test]
fn worzel_finds_a_planeswalker_or_basic_plains_and_makes_ten_sprites() {
    let s = Scenario::new()
        .battlefield(P0, &[WORZEL_THE_PROTECTOR])
        .counters(P0, &WORZEL_THE_PROTECTOR, CounterKind::Loyalty, 4)
        .library(
            P0,
            &[TUNDRA, PLAINS, FOREST, ARZAKON, ISLAND, SWAMP, PLAINS],
        )
        .build();
    let one = resolve_top(&use_ability(&s, P0, &WORZEL_THE_PROTECTOR, "top six", vec![]).unwrap());
    let lib = one.player(P0).library.clone();
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = &one.pending
    else {
        panic!("{:?}", one.pending)
    };
    assert_eq!(*candidates, vec![lib[1], lib[3]]);
    let s2 = choose(&one, P0, vec![lib[3]]);
    assert!(s2.find_in_hand(P0, &ARZAKON).is_some());
    assert_eq!(s2.player(P0).library.len(), 6);
    assert_eq!(
        s2.player(P0).library[0],
        lib[6],
        "the rest went to the bottom"
    );
    assert_eq!(choose(&one, P0, vec![]).player(P0).hand.len(), 0, "may");

    let s =
        resolve_top(&use_ability(&s, P0, &WORZEL_THE_PROTECTOR, "Scryb Sprites", vec![]).unwrap());
    let sprites = tokens(&s, P0, "Scryb Sprites");
    assert_eq!(sprites.len(), 10);
    assert!(s.has_keyword(sprites[0], Keyword::Flying));
}

/// Yume: your first spell on your turn has assist, and if the opponent
/// spent mana to cast it, each player draws a card.
#[test]
fn yume_lets_the_opponent_help_with_your_first_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[YUME_CHRONICLER_OF_VALOR])
        .battlefield(P0, &[PLAINS; 6])
        .battlefield(P1, &[FOREST; 3])
        .hand(P0, &[HILL_GIANT, DARKSTEEL_INGOT, DARKSTEEL_INGOT])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let ingot = s.find_in_hand(P0, &DARKSTEEL_INGOT).unwrap();
    let ask = |s: &GameState, card| {
        let with = Payment {
            additional: vec![AdditionalCost::Assist(P1)],
            ..Payment::default()
        };
        cast_from(s, P0, card, vec![], with)
    };
    let pays = |s: &GameState, player, n: usize| {
        let lands: Vec<ObjectId> = s
            .permanents()
            .filter(|o| o.controller == player && !o.tapped && o.card.has_type(CardType::Land))
            .map(|o| o.id)
            .take(n)
            .collect();
        let payment = (n > 0).then(|| Payment {
            times: n as u32,
            ..Payment::tap(&lands)
        });
        let action = GameAction::PayCost { player, payment };
        apply(s, action, &ApplyFlags::NONE).unwrap()
    };
    let hands = |s: &GameState| (s.player(P0).hand.len(), s.player(P1).hand.len());
    let asked = ask(&s, ingot).unwrap();
    let helped = pays(&pays(&asked, P1, 2), P0, 1);
    assert_eq!(helped.stack.len(), 2);
    let helped = resolve_stack(&helped);
    assert_eq!(hands(&helped), (3, 1));
    // Only the first spell has it.
    let second = helped.find_in_hand(P0, &DARKSTEEL_INGOT).unwrap();
    assert!(ask(&helped, second).is_err());
    // Asked, but no mana spent.
    let alone = pays(&pays(&asked, P1, 0), P0, 3);
    assert_eq!(hands(&resolve_stack(&alone)), (2, 0));
    // Not on the opponent's turn.
    let flash = CardDefinition::instant(OracleId::new("test-calm"), "Test Calm", "{2}")
        .spell(vec![], Effect::gain_life(1));
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[YUME_CHRONICLER_OF_VALOR, PLAINS, PLAINS])
        .battlefield(P1, &[FOREST; 3])
        .card_in_hand(P0, flash)
        .build();
    let s = act(&s, GameAction::PassPriority { player: P1 });
    let calm = s.find_in_hand_named(P0, "Test Calm").unwrap();
    assert!(ask(&s, calm).is_err());
}
