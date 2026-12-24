//! Behaviour tests for the white Bloomburrow (BLB) cards, each checked
//! against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Jackdaw Savior: "Whenever this creature or another creature you
/// control with flying dies, return another target creature card with
/// lesser mana value from your graveyard to the battlefield." When it dies
/// itself (mana value 3), a 2 can come back, a 5 can't, nor can it.
#[test]
fn jackdaw_savior_returns_a_lesser_creature_card() {
    let s = Scenario::new()
        .battlefield(P0, &[JACKDAW_SAVIOR])
        .graveyard(P0, &[BEAR_CUB, SERRA_ANGEL])
        .hand(P0, &[MURDER])
        .mana(P0, ManaType::Black, 3)
        .build();
    let savior = s.find_on_battlefield(P0, &JACKDAW_SAVIOR).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(savior)],
        Payment::from_pool(),
    ));
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let itself = s.find_in_graveyard(P0, &JACKDAW_SAVIOR).unwrap();
    for refused in [angel, itself] {
        assert!(
            apply(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![Target::Object(refused)],
                },
                &ApplyFlags::NONE,
            )
            .is_err(),
            "not lesser than mana value 3"
        );
    }
    let cub = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(cub)]));
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
}

/// Jackdaw Savior: another creature with flying dying compares with that
/// creature's mana value (Serra Angel's 5), and one without flying doesn't
/// trigger it.
#[test]
fn jackdaw_savior_compares_with_the_creature_that_died() {
    let s = Scenario::new()
        .battlefield(P0, &[JACKDAW_SAVIOR, SERRA_ANGEL, SAVANNAH_LIONS])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[MURDER, MURDER])
        .mana(P0, ManaType::Black, 6)
        .build();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let no_flying = resolve_top(&cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(lions)],
        Payment::from_pool(),
    ));
    assert!(no_flying.pending.is_none() && no_flying.stack.is_empty());

    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// Mouse Trapper: "Flash. Valiant — Whenever this creature becomes the
/// target of a spell or ability you control for the first time each turn,
/// tap target creature an opponent controls."
#[test]
fn mouse_trapper_valiant_taps_on_the_first_targeting_only() {
    let s = Scenario::new()
        .battlefield(P0, &[MOUSE_TRAPPER])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[GIANT_GROWTH, GIANT_GROWTH])
        .mana(P0, ManaType::Green, 2)
        .build();
    let trapper = s.find_on_battlefield(P0, &MOUSE_TRAPPER).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = cast(
        &s,
        P0,
        &GIANT_GROWTH,
        vec![Target::Object(trapper)],
        Payment::from_pool(),
    );
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    // Its own controller's creature isn't a legal target.
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(trapper)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "only a creature an opponent controls"
    );
    let s = choose_targets(&s, P0, vec![Target::Object(bear)]);
    let s = resolve_top(&s);
    assert!(s.object(bear).unwrap().tapped);
    // The second spell this turn is not the first time.
    let s = resolve_top(&s);
    let s = cast(
        &s,
        P0,
        &GIANT_GROWTH,
        vec![Target::Object(trapper)],
        Payment::from_pool(),
    );
    assert!(s.pending.is_none());
    assert_eq!(s.stack.len(), 1, "no second trigger");
}

#[test]
fn mouse_trapper_ignores_an_opponents_spell_and_counts_an_ability() {
    // An opponent's spell neither triggers it nor uses up the first time.
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[MOUSE_TRAPPER, BLINDING_MAGE])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P1, &[GIANT_GROWTH])
        .mana(P1, ManaType::Green, 1)
        .build();
    let trapper = s.find_on_battlefield(P0, &MOUSE_TRAPPER).unwrap();
    let s = cast(
        &s,
        P1,
        &GIANT_GROWTH,
        vec![Target::Object(trapper)],
        Payment::from_pool(),
    );
    assert!(s.pending.is_none());
    assert_eq!(s.stack.len(), 1, "only the opponent's spell");
    // Your own ability targeting it is the first time you did so.
    let s = Scenario::new()
        .battlefield(P0, &[MOUSE_TRAPPER, BLINDING_MAGE])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::White, 1)
        .build();
    let trapper = s.find_on_battlefield(P0, &MOUSE_TRAPPER).unwrap();
    let mage = s.find_on_battlefield(P0, &BLINDING_MAGE).unwrap();
    let index = ability_index(&s, mage, "Tap target creature");
    let s = activate(
        &s,
        P0,
        mage,
        index,
        vec![Target::Object(trapper)],
        Payment::from_pool(),
    )
    .unwrap();
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
}

/// Carrot Cake: "When this artifact enters and when you sacrifice it,
/// create a 1/1 white Rabbit creature token and scry 1. {2}, {T}, Sacrifice
/// this artifact: You gain 3 life."
#[test]
fn carrot_cake_makes_a_rabbit_on_entering_and_when_sacrificed() {
    let rabbits = |s: &GameState| {
        s.permanents()
            .filter(|o| o.controller == P0 && o.card.name == "Rabbit Token")
            .count()
    };
    let s = Scenario::new()
        .hand(P0, &[CARROT_CAKE])
        .mana(P0, ManaType::White, 2)
        .library(P0, &[BEAR_CUB, SERRA_ANGEL])
        .build();
    let s = resolve_top(&cast(&s, P0, &CARROT_CAKE, vec![], Payment::from_pool()));
    assert!(s.find_on_battlefield(P0, &CARROT_CAKE).is_some());
    let s = resolve_top(&s);
    let s = keep_all(&s);
    assert_eq!(rabbits(&s), 1);
    // Sacrificing it with its own ability: the sacrifice trigger and the
    // life gain.
    let s = Scenario::new()
        .battlefield(P0, &[CARROT_CAKE])
        .mana(P0, ManaType::Colorless, 2)
        .library(P0, &[BEAR_CUB, SERRA_ANGEL])
        .build();
    let cake = s.find_on_battlefield(P0, &CARROT_CAKE).unwrap();
    let index = ability_index(&s, cake, "Sacrifice this artifact");
    let s = activate(&s, P0, cake, index, vec![], Payment::from_pool()).unwrap();
    assert!(s.find_on_battlefield(P0, &CARROT_CAKE).is_none());
    let s = keep_all(&resolve_top(&s));
    assert_eq!(rabbits(&s), 1, "the sacrifice trigger made a Rabbit");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 23);
}

/// Jolly Gerbils: "Whenever you give a gift, draw a card." A promised gift
/// on a spell of yours triggers it as the spell resolves; an unpromised one
/// doesn't.
#[test]
fn jolly_gerbils_draws_when_you_give_a_gift() {
    let s = Scenario::new()
        .battlefield(P0, &[JOLLY_GERBILS])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[INTO_THE_FLOOD_MAW])
        .library(P0, &[FOREST; 3])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let hand = s.player(P0).hand.len();
    let mut gift = Payment::from_pool();
    gift.additional.push(AdditionalCost::Gift(P1));
    let g = resolve_top(&cast(
        &s,
        P0,
        &INTO_THE_FLOOD_MAW,
        vec![Target::Object(cub)],
        gift,
    ));
    assert_eq!(g.stack.len(), 1, "Jolly Gerbils triggers");
    let g = resolve_top(&g);
    assert_eq!(g.player(P0).hand.len(), hand, "cast one, drew one");
    let n = resolve_top(&cast(
        &s,
        P0,
        &INTO_THE_FLOOD_MAW,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert!(n.stack.is_empty());
    assert_eq!(n.player(P0).hand.len(), hand - 1);
}

/// Intrepid Rabbit: "Offspring {1}. When this creature enters, target
/// creature you control gets +1/+1 until end of turn." With offspring paid,
/// a 1/1 token copy enters too, with its own enters trigger.
#[test]
fn intrepid_rabbit_with_offspring_makes_a_one_one_copy() {
    let s = Scenario::new()
        .hand(P0, &[INTREPID_RABBIT])
        .mana(P0, ManaType::White, 4)
        .build();
    let mut paid = Payment::from_pool();
    paid.additional.push(AdditionalCost::Offspring(0));
    let mut g = resolve_top(&cast(&s, P0, &INTREPID_RABBIT, vec![], paid));
    let rabbit = g.find_on_battlefield(P0, &INTREPID_RABBIT).unwrap();
    while !g.stack.is_empty() || g.pending.is_some() {
        g = match &g.pending {
            Some(Decision::TriggerTargets { .. }) => {
                choose_targets(&g, P0, vec![Target::Object(rabbit)])
            }
            _ => resolve_top(&g),
        };
    }
    let token = g
        .permanents_controlled_by(P0)
        .into_iter()
        .find(|id| *id != rabbit && g.object(*id).unwrap().card.name == "Intrepid Rabbit")
        .expect("the offspring token");
    assert!(g.object(token).unwrap().card.is_token);
    assert_eq!(g.power(token), Some(1));
    assert_eq!(g.toughness(token), Some(1));
    assert_eq!(g.power(rabbit), Some(5), "both enters triggers pumped it");
    // Without offspring: only the pump.
    let n = resolve_top(&cast(
        &s,
        P0,
        &INTREPID_RABBIT,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(n.player(P0).mana_pool.total(), 1);
    assert_eq!(n.permanents_controlled_by(P0).len(), 1);
}

/// Season of the Burrow: "Choose up to five {P} worth of modes. You may
/// choose the same mode more than once. {P} — Create a 1/1 white Rabbit
/// creature token. {P}{P} — Exile target nonland permanent. Its controller
/// draws a card. {P}{P}{P} — Return target permanent card with mana value 3
/// or less from your graveyard to the battlefield with an indestructible
/// counter on it."
#[test]
fn season_of_the_burrow_exiles_and_returns() {
    let s = Scenario::new()
        .hand(P0, &[SEASON_OF_THE_BURROW])
        .battlefield(P1, &[SERRA_ANGEL])
        .graveyard(P0, &[BEAR_CUB])
        .library(P1, &[FOREST])
        .mana(P0, ManaType::White, 5)
        .build();
    let season = s.find_in_hand(P0, &SEASON_OF_THE_BURROW).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let cub = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&act(
        &s,
        GameAction::cast(P0, season)
            .targets(vec![Target::Object(angel), Target::Object(cub)])
            .payment(Payment::from_pool())
            .modes(vec![1, 2])
            .build(),
    ));
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert_eq!(s.player(P1).hand.len(), 1, "its controller draws");
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!(
        s.object(cub)
            .unwrap()
            .counter(&CounterKind::Named("indestructible".into())),
        1
    );
    assert!(s.has_keyword(cub, Keyword::Indestructible));
}

/// Season of the Burrow: "{P} — Create a 1/1 white Rabbit creature token",
/// five times.
#[test]
fn season_of_the_burrow_makes_five_rabbits() {
    let s = Scenario::new()
        .hand(P0, &[SEASON_OF_THE_BURROW])
        .mana(P0, ManaType::White, 5)
        .build();
    let season = s.find_in_hand(P0, &SEASON_OF_THE_BURROW).unwrap();
    let s = resolve_top(&act(
        &s,
        GameAction::cast(P0, season)
            .payment(Payment::from_pool())
            .modes(vec![0; 5])
            .build(),
    ));
    let rabbits = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Rabbit Token")
        .count();
    assert_eq!(rabbits, 5);
}

// ---------------------------------------------------------------------------

fn gift_to(p: PlayerId) -> Payment {
    Payment {
        additional: vec![AdditionalCost::Gift(p)],
        ..Payment::default()
    }
}

fn named(s: &GameState, p: PlayerId, name: &str) -> usize {
    s.permanents_controlled_by(p)
        .into_iter()
        .filter(|id| s.object(*id).unwrap().card.name == name)
        .count()
}

fn token_card(name: &str, subtype: &str, power: i32, toughness: i32) -> CardDefinition {
    CardDefinition::creature_token(name, &[Color::White], &[subtype], power, toughness)
}

/// Brave-Kin Duo: "{1}, {T}: Target creature gets +1/+1 until end of turn.
/// Activate only as a sorcery."
#[test]
fn brave_kin_duo_pumps_at_sorcery_speed_only() {
    let s = Scenario::new()
        .battlefield(P0, &[BRAVE_KIN_DUO, BEAR_CUB])
        .mana(P0, ManaType::White, 1)
        .build();
    let duo = s.find_on_battlefield(P0, &BRAVE_KIN_DUO).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let i = ability_index(&s, duo, "Target creature gets +1/+1");
    let after = resolve_top(
        &activate(
            &s,
            P0,
            duo,
            i,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(after.power(bear), Some(3));
    assert_eq!(after.toughness(bear), Some(3));
    // In combat (not a main phase with an empty stack) it can't be activated.
    let s = Scenario::new()
        .step(Step::BeginningOfCombat)
        .battlefield(P0, &[BRAVE_KIN_DUO, BEAR_CUB])
        .mana(P0, ManaType::White, 1)
        .build();
    let duo = s.find_on_battlefield(P0, &BRAVE_KIN_DUO).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(
        activate(
            &s,
            P0,
            duo,
            i,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Brightblade Stoat: "First strike, lifelink".
#[test]
fn brightblade_stoat_has_first_strike_and_lifelink() {
    let s = Scenario::new()
        .battlefield(P0, &[BRIGHTBLADE_STOAT])
        .build();
    let stoat = s.find_on_battlefield(P0, &BRIGHTBLADE_STOAT).unwrap();
    assert!(s.has_keyword(stoat, Keyword::FirstStrike));
    assert!(s.has_keyword(stoat, Keyword::Lifelink));
    assert_eq!((s.power(stoat), s.toughness(stoat)), (Some(2), Some(2)));
}

/// Hop to It: "Create three 1/1 white Rabbit creature tokens."
#[test]
fn hop_to_it_makes_three_rabbits() {
    let s = Scenario::new()
        .hand(P0, &[HOP_TO_IT])
        .mana(P0, ManaType::White, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &HOP_TO_IT, vec![], Payment::from_pool()));
    assert_eq!(named(&s, P0, "Rabbit Token"), 3);
    let rabbit = s.find_on_battlefield_named(P0, "Rabbit Token").unwrap();
    assert!(s.object(rabbit).unwrap().card.is_token);
    assert_eq!((s.power(rabbit), s.toughness(rabbit)), (Some(1), Some(1)));
    assert!(s.characteristics(rabbit).unwrap().has_subtype("Rabbit"));
}

/// Lifecreed Duo: "Flying. Whenever another creature you control enters,
/// you gain 1 life."
#[test]
fn lifecreed_duo_gains_life_for_other_creatures_you_control() {
    let s = Scenario::new()
        .battlefield(P0, &[LIFECREED_DUO])
        .hand(P0, &[SAVANNAH_LIONS])
        .hand(P1, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::White, 1)
        .mana(P1, ManaType::White, 1)
        .build();
    let duo = s.find_on_battlefield(P0, &LIFECREED_DUO).unwrap();
    assert!(s.has_keyword(duo, Keyword::Flying));
    let after = resolve_top(&cast(&s, P0, &SAVANNAH_LIONS, vec![], Payment::from_pool()));
    assert_eq!(after.stack.len(), 1, "the life gain trigger");
    let after = resolve_top(&after);
    assert_eq!(after.player(P0).life, 21);
    // The Duo entering itself doesn't trigger it.
    let s = Scenario::new()
        .hand(P0, &[LIFECREED_DUO])
        .mana(P0, ManaType::White, 2)
        .build();
    let after = resolve_top(&cast(&s, P0, &LIFECREED_DUO, vec![], Payment::from_pool()));
    assert!(after.stack.is_empty());
    assert_eq!(after.player(P0).life, 20);
}

/// Lifecreed Duo: an opponent's creature entering doesn't trigger it.
#[test]
fn lifecreed_duo_ignores_an_opponents_creatures() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[LIFECREED_DUO])
        .hand(P1, &[SAVANNAH_LIONS])
        .mana(P1, ManaType::White, 1)
        .build();
    let after = resolve_top(&cast(&s, P1, &SAVANNAH_LIONS, vec![], Payment::from_pool()));
    assert!(after.stack.is_empty());
    assert_eq!(after.player(P0).life, 20);
}

/// Shrike Force: "Flying, double strike, vigilance".
#[test]
fn shrike_force_has_flying_double_strike_and_vigilance() {
    let s = Scenario::new().battlefield(P0, &[SHRIKE_FORCE]).build();
    let bird = s.find_on_battlefield(P0, &SHRIKE_FORCE).unwrap();
    assert!(s.has_keyword(bird, Keyword::Flying));
    assert!(s.has_keyword(bird, Keyword::DoubleStrike));
    assert!(s.has_keyword(bird, Keyword::Vigilance));
}

/// Warren Elder: "{3}{W}: Creatures you control get +1/+1 until end of turn."
#[test]
fn warren_elder_pumps_your_creatures_only() {
    let s = Scenario::new()
        .battlefield(P0, &[WARREN_ELDER, BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 4)
        .build();
    let elder = s.find_on_battlefield(P0, &WARREN_ELDER).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, elder, "Creatures you control get +1/+1");
    let s = resolve_top(&activate(&s, P0, elder, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(elder), Some(3));
    assert_eq!(s.power(bear), Some(3));
    assert_eq!(s.power(theirs), Some(2));
}

/// Seasoned Warrenguard: "Whenever this creature attacks while you control
/// a token, this creature gets +2/+0 until end of turn."
#[test]
fn seasoned_warrenguard_gets_bonus_only_with_a_token() {
    let with_token = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SEASONED_WARRENGUARD])
        .permanent(P0, token_card("Rabbit", "Rabbit", 1, 1))
        .build();
    let guard = with_token
        .find_on_battlefield(P0, &SEASONED_WARRENGUARD)
        .unwrap();
    let s = attack(&with_token, P0, &[guard], P1);
    let s = resolve_top(&s);
    assert_eq!(s.power(guard), Some(3));
    let without = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SEASONED_WARRENGUARD, BEAR_CUB])
        .build();
    let guard = without
        .find_on_battlefield(P0, &SEASONED_WARRENGUARD)
        .unwrap();
    let s = attack(&without, P0, &[guard], P1);
    assert!(s.stack.is_empty(), "no token, no trigger");
    assert_eq!(s.power(guard), Some(1));
}

/// Thistledown Players: "Whenever this creature attacks, untap target
/// nonland permanent."
#[test]
fn thistledown_players_untaps_a_nonland_permanent() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[THISTLEDOWN_PLAYERS])
        .battlefield_tapped(P0, &[BEAR_CUB, PLAINS])
        .build();
    let players = s.find_on_battlefield(P0, &THISTLEDOWN_PLAYERS).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let plains = s.find_on_battlefield(P0, &PLAINS).unwrap();
    let s = attack(&s, P0, &[players], P1);
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    // A land is refused.
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(plains)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose_targets(&s, P0, vec![Target::Object(bear)]);
    let s = resolve_top(&s);
    assert!(!s.object(bear).unwrap().tapped);
    assert!(s.object(plains).unwrap().tapped);
}

/// Repel Calamity: "Destroy target creature with power or toughness 4 or
/// greater."
#[test]
fn repel_calamity_needs_power_or_toughness_four() {
    let s = Scenario::new()
        .hand(P0, &[REPEL_CALAMITY])
        .battlefield(P1, &[SERRA_ANGEL, BEAR_CUB])
        .permanent(P1, token_card("Wall", "Wall", 0, 4))
        .mana(P0, ManaType::White, 2)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let wall = s.find_on_battlefield_named(P1, "Wall Token").unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &REPEL_CALAMITY,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err(),
        "2/2"
    );
    let after = resolve_top(&cast(
        &s,
        P0,
        &REPEL_CALAMITY,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(after.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    // Toughness 4 alone is enough.
    let after = resolve_top(&cast(
        &s,
        P0,
        &REPEL_CALAMITY,
        vec![Target::Object(wall)],
        Payment::from_pool(),
    ));
    assert!(after.find_on_battlefield_named(P1, "Wall Token").is_none());
}

/// Pileated Provisioner: "Flying. When this creature enters, put a +1/+1
/// counter on target creature you control without flying."
#[test]
fn pileated_provisioner_targets_a_creature_without_flying() {
    let s = Scenario::new()
        .hand(P0, &[PILEATED_PROVISIONER])
        .battlefield(P0, &[BEAR_CUB, SERRA_ANGEL])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 5)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PILEATED_PROVISIONER,
        vec![],
        Payment::from_pool(),
    ));
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    for bad in [angel, theirs] {
        assert!(
            apply(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![Target::Object(bad)]
                },
                &ApplyFlags::NONE
            )
            .is_err()
        );
    }
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    assert_eq!(
        s.object(bear)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
}

/// Serra Redeemer: "Flying. Whenever another creature you control with
/// power 2 or less enters, put two +1/+1 counters on that creature."
#[test]
fn serra_redeemer_adds_counters_to_small_creatures_entering() {
    let s = Scenario::new()
        .battlefield(P0, &[SERRA_REDEEMER])
        .hand(P0, &[SAVANNAH_LIONS, SERRA_ANGEL])
        .mana(P0, ManaType::White, 7)
        .build();
    let s = resolve_top(&cast(&s, P0, &SAVANNAH_LIONS, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    assert_eq!(
        s.object(lions)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        2
    );
    assert_eq!(s.power(lions), Some(4));
    // Power 4 is too big.
    let s = resolve_top(&cast(&s, P0, &SERRA_ANGEL, vec![], Payment::from_pool()));
    assert!(s.stack.is_empty());
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    assert_eq!(s.power(angel), Some(4));
}

/// Serra Redeemer: its own entering, and an opponent's creature, don't
/// trigger it.
#[test]
fn serra_redeemer_ignores_itself_and_opponents() {
    let s = Scenario::new()
        .hand(P0, &[SERRA_REDEEMER])
        .mana(P0, ManaType::White, 5)
        .build();
    let s = resolve_top(&cast(&s, P0, &SERRA_REDEEMER, vec![], Payment::from_pool()));
    assert!(s.stack.is_empty());
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[SERRA_REDEEMER])
        .hand(P1, &[SAVANNAH_LIONS])
        .mana(P1, ManaType::White, 1)
        .build();
    let s = resolve_top(&cast(&s, P1, &SAVANNAH_LIONS, vec![], Payment::from_pool()));
    assert!(s.stack.is_empty());
}

/// Valley Questcaller: "Whenever one or more other Rabbits, Bats, Birds,
/// and/or Mice you control enter, scry 1. Other Rabbits, Bats, Birds, and
/// Mice you control get +1/+1."
#[test]
fn valley_questcaller_scries_and_pumps_its_tribes() {
    let s = Scenario::new()
        .battlefield(P0, &[VALLEY_QUESTCALLER, BEAR_CUB])
        .permanent(P0, token_card("Bat", "Bat", 1, 1))
        .hand(P0, &[HOP_TO_IT])
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::White, 3)
        .build();
    let caller = s.find_on_battlefield(P0, &VALLEY_QUESTCALLER).unwrap();
    let duo = s.find_on_battlefield_named(P0, "Bat Token").unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!(s.power(caller), Some(2), "not itself");
    assert_eq!(s.power(duo), Some(2), "a Bat gets +1/+1");
    assert_eq!(s.power(bear), Some(2), "a Bear doesn't");
    // Three Rabbits entering at once: one scry, and each gets +1/+1.
    let s = resolve_top(&cast(&s, P0, &HOP_TO_IT, vec![], Payment::from_pool()));
    assert_eq!(s.stack.len(), 1);
    let rabbit = s.find_on_battlefield_named(P0, "Rabbit Token").unwrap();
    assert_eq!(s.power(rabbit), Some(2));
    let s = keep_all(&resolve_top(&s));
    assert!(s.pending.is_none());
}

/// Valley Questcaller: a creature of another type entering does nothing.
#[test]
fn valley_questcaller_ignores_other_creature_types() {
    let s = Scenario::new()
        .battlefield(P0, &[VALLEY_QUESTCALLER])
        .hand(P0, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::White, 1)
        .build();
    let s = resolve_top(&cast(&s, P0, &SAVANNAH_LIONS, vec![], Payment::from_pool()));
    assert!(s.stack.is_empty());
}

/// Wax-Wane Witness: "Flying, vigilance. Whenever you gain or lose life
/// during your turn, this creature gets +1/+0 until end of turn."
#[test]
fn wax_wane_witness_grows_when_you_gain_or_lose_life_on_your_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[WAX_WANE_WITNESS, CARROT_CAKE])
        .library(P0, &[BEAR_CUB, SERRA_ANGEL])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let witness = s.find_on_battlefield(P0, &WAX_WANE_WITNESS).unwrap();
    let cake = s.find_on_battlefield(P0, &CARROT_CAKE).unwrap();
    assert!(s.has_keyword(witness, Keyword::Flying));
    assert!(s.has_keyword(witness, Keyword::Vigilance));
    let i = ability_index(&s, cake, "Sacrifice this artifact");
    let s = activate(&s, P0, cake, i, vec![], Payment::from_pool()).unwrap();
    // Resolve the Rabbit trigger and the life gain (the gain triggers it).
    let s = keep_all(&resolve_top(&s));
    let s = resolve_top(&s);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 23);
    assert_eq!(s.power(witness), Some(3));
    // Losing life on your own turn counts too.
    let s = Scenario::new()
        .battlefield(P0, &[WAX_WANE_WITNESS])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let witness = s.find_on_battlefield(P0, &WAX_WANE_WITNESS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(s.power(witness), Some(3));
}

/// Wax-Wane Witness: not on the opponent's turn.
#[test]
fn wax_wane_witness_ignores_life_changes_on_the_opponents_turn() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[WAX_WANE_WITNESS])
        .hand(P1, &[SHOCK])
        .mana(P1, ManaType::Red, 1)
        .build();
    let witness = s.find_on_battlefield(P0, &WAX_WANE_WITNESS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    assert!(s.stack.is_empty());
    assert_eq!(s.power(witness), Some(2));
}

/// Beza, the Bounding Spring: "When Beza enters, create a Treasure token if
/// an opponent controls more lands than you. You gain 4 life if an opponent
/// has more life than you. Create two 1/1 blue Fish creature tokens if an
/// opponent controls more creatures than you. Draw a card if an opponent
/// has more cards in hand than you." All four conditions true.
#[test]
fn beza_does_everything_when_the_opponent_is_ahead() {
    let s = Scenario::new()
        .hand(P0, &[BEZA_THE_BOUNDING_SPRING])
        .library(P0, &[FOREST, FOREST])
        .battlefield(P1, &[PLAINS, PLAINS, BEAR_CUB, BEAR_CUB])
        .hand(P1, &[FOREST, FOREST, FOREST])
        .life(P1, 25)
        .mana(P0, ManaType::White, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BEZA_THE_BOUNDING_SPRING,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(named(&s, P0, "Treasure Token"), 1);
    assert_eq!(s.player(P0).life, 24);
    assert_eq!(named(&s, P0, "Fish Token"), 2);
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Beza: nothing when no opponent has more (equal isn't more).
#[test]
fn beza_does_nothing_when_nobody_is_ahead() {
    let s = Scenario::new()
        .hand(P0, &[BEZA_THE_BOUNDING_SPRING])
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::White, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BEZA_THE_BOUNDING_SPRING,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(named(&s, P0, "Treasure Token"), 0);
    assert_eq!(s.player(P0).life, 20);
    assert_eq!(named(&s, P0, "Fish Token"), 0);
    assert_eq!(s.player(P0).hand.len(), 0);
}

/// Beza: each condition is judged on its own (only lands ahead).
#[test]
fn beza_judges_each_condition_separately() {
    let s = Scenario::new()
        .hand(P0, &[BEZA_THE_BOUNDING_SPRING])
        .library(P0, &[FOREST, FOREST])
        .battlefield(P1, &[PLAINS])
        .mana(P0, ManaType::White, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BEZA_THE_BOUNDING_SPRING,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(named(&s, P0, "Treasure Token"), 1);
    assert_eq!(s.player(P0).life, 20);
    assert_eq!(named(&s, P0, "Fish Token"), 0);
    assert_eq!(s.player(P0).hand.len(), 0);
}

/// Builder's Talent: "When this Class enters, create a 0/4 white Wall
/// creature token with defender."
#[test]
fn builders_talent_makes_a_wall() {
    let s = Scenario::new()
        .hand(P0, &[BUILDERS_TALENT])
        .mana(P0, ManaType::White, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BUILDERS_TALENT,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let wall = s.find_on_battlefield_named(P0, "Wall Token").unwrap();
    assert_eq!((s.power(wall), s.toughness(wall)), (Some(0), Some(4)));
    assert!(s.has_keyword(wall, Keyword::Defender));
}

/// Builder's Talent level 2: "Whenever one or more noncreature, nonland
/// permanents you control enter, put a +1/+1 counter on target creature you
/// control." A noncreature artifact triggers it; a creature and a land don't.
#[test]
fn builders_talent_level_two_counts_noncreature_nonland_permanents() {
    let s = Scenario::new()
        .battlefield(P0, &[BUILDERS_TALENT, BEAR_CUB])
        .class_level(P0, &BUILDERS_TALENT, 2)
        .hand(P0, &[SHORT_BOW, SAVANNAH_LIONS, PLAINS])
        .mana(P0, ManaType::White, 3)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(&s, P0, &SAVANNAH_LIONS, vec![], Payment::from_pool()));
    assert!(s.stack.is_empty(), "a creature");
    let s = play_land(&s, P0, &PLAINS);
    assert!(s.stack.is_empty(), "a land");
    let s = resolve_top(&cast(&s, P0, &SHORT_BOW, vec![], Payment::from_pool()));
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Object(bear)])
    } else {
        s
    };
    let s = resolve_top(&s);
    assert_eq!(
        s.object(bear)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
}

/// Builder's Talent level 1 doesn't have that trigger yet.
#[test]
fn builders_talent_level_one_has_no_counter_trigger() {
    let s = Scenario::new()
        .battlefield(P0, &[BUILDERS_TALENT, BEAR_CUB])
        .hand(P0, &[SHORT_BOW])
        .mana(P0, ManaType::White, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &SHORT_BOW, vec![], Payment::from_pool()));
    assert!(s.stack.is_empty());
}

/// Builder's Talent level 3: "When this Class becomes level 3, return
/// target noncreature, nonland permanent card from your graveyard to the
/// battlefield."
#[test]
fn builders_talent_level_three_returns_a_noncreature_permanent() {
    let s = Scenario::new()
        .battlefield(P0, &[BUILDERS_TALENT])
        .class_level(P0, &BUILDERS_TALENT, 2)
        .graveyard(P0, &[SHORT_BOW, BEAR_CUB, PLAINS])
        .mana(P0, ManaType::White, 5)
        .build();
    let talent = s.find_on_battlefield(P0, &BUILDERS_TALENT).unwrap();
    let bow = s.find_in_graveyard(P0, &SHORT_BOW).unwrap();
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let plains = s.find_in_graveyard(P0, &PLAINS).unwrap();
    let i = ability_index(&s, talent, "Level 3");
    let s = activate(&s, P0, talent, i, vec![], Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    for bad in [bear, plains] {
        assert!(
            apply(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![Target::Object(bad)]
                },
                &ApplyFlags::NONE
            )
            .is_err()
        );
    }
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bow)]));
    assert!(s.find_on_battlefield(P0, &SHORT_BOW).is_some());
}

/// Caretaker's Talent: "Whenever one or more tokens you control enter,
/// draw a card. This ability triggers only once each turn."
#[test]
fn caretakers_talent_draws_once_each_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[CARETAKERS_TALENT])
        .hand(P0, &[HOP_TO_IT, HOP_TO_IT])
        .library(P0, &[FOREST, FOREST, FOREST])
        .mana(P0, ManaType::White, 6)
        .build();
    let s = resolve_top(&cast(&s, P0, &HOP_TO_IT, vec![], Payment::from_pool()));
    assert_eq!(s.stack.len(), 1, "one trigger for three tokens");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 2, "Hop to It and a drawn card");
    let s = resolve_top(&cast(&s, P0, &HOP_TO_IT, vec![], Payment::from_pool()));
    assert!(s.stack.is_empty(), "only once each turn");
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Caretaker's Talent level 2: "When this Class becomes level 2, create a
/// token that's a copy of target token you control." A nontoken isn't a
/// legal target.
#[test]
fn caretakers_talent_level_two_copies_a_token() {
    let s = Scenario::new()
        .battlefield(P0, &[CARETAKERS_TALENT, BEAR_CUB])
        .permanent(P0, token_card("Rabbit", "Rabbit", 1, 1))
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::White, 1)
        .build();
    let talent = s.find_on_battlefield(P0, &CARETAKERS_TALENT).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let rabbit = s.find_on_battlefield_named(P0, "Rabbit Token").unwrap();
    let i = ability_index(&s, talent, "Level 2");
    let s = activate(&s, P0, talent, i, vec![], Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(bear)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(rabbit)]));
    assert_eq!(named(&s, P0, "Rabbit Token"), 2);
}

/// Caretaker's Talent level 3: "Creature tokens you control get +2/+2."
#[test]
fn caretakers_talent_level_three_pumps_creature_tokens() {
    let s = Scenario::new()
        .battlefield(P0, &[CARETAKERS_TALENT, BEAR_CUB])
        .class_level(P0, &CARETAKERS_TALENT, 3)
        .permanent(P0, token_card("Rabbit", "Rabbit", 1, 1))
        .permanent(P1, token_card("Rabbit", "Rabbit", 1, 1))
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let mine = s.find_on_battlefield_named(P0, "Rabbit Token").unwrap();
    let theirs = s.find_on_battlefield_named(P1, "Rabbit Token").unwrap();
    assert_eq!(s.power(mine), Some(3));
    assert_eq!(s.toughness(mine), Some(3));
    assert_eq!(s.power(bear), Some(2));
    assert_eq!(s.power(theirs), Some(1));
}

/// Crumb and Get It: "Gift a Food. Target creature you control gets +2/+2
/// until end of turn. If the gift was promised, that creature also gains
/// indestructible until end of turn."
#[test]
fn crumb_and_get_it_pumps_and_maybe_protects() {
    let s = Scenario::new()
        .hand(P0, &[CRUMB_AND_GET_IT])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 1)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &CRUMB_AND_GET_IT,
            vec![Target::Object(theirs)],
            Payment::from_pool()
        )
        .is_err(),
        "a creature you control"
    );
    let promised = resolve_top(
        &try_cast(
            &s,
            P0,
            &CRUMB_AND_GET_IT,
            vec![Target::Object(bear)],
            gift_to(P1),
        )
        .unwrap(),
    );
    assert_eq!(promised.power(bear), Some(4));
    assert!(promised.has_keyword(bear, Keyword::Indestructible));
    assert_eq!(named(&promised, P1, "Food Token"), 1);
    let plain = resolve_top(&cast(
        &s,
        P0,
        &CRUMB_AND_GET_IT,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert_eq!(plain.power(bear), Some(4));
    assert!(!plain.has_keyword(bear, Keyword::Indestructible));
    assert_eq!(named(&plain, P1, "Food Token"), 0);
}

/// Dawn's Truce: "Gift a card. You and permanents you control gain hexproof
/// until end of turn. If the gift was promised, permanents you control also
/// gain indestructible until end of turn."
#[test]
fn dawns_truce_protects_you_and_your_permanents() {
    let s = Scenario::new()
        .hand(P0, &[DAWNS_TRUCE])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P1, &[SHOCK])
        .library(P1, &[FOREST, FOREST])
        .mana(P0, ManaType::White, 2)
        .mana(P1, ManaType::Red, 1)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let promised = resolve_top(&try_cast(&s, P0, &DAWNS_TRUCE, vec![], gift_to(P1)).unwrap());
    assert_eq!(
        promised.player(P1).hand.len(),
        2,
        "Shock and the gifted card"
    );
    assert!(promised.has_keyword(bear, Keyword::Hexproof));
    assert!(promised.has_keyword(bear, Keyword::Indestructible));
    assert!(!promised.has_keyword(theirs, Keyword::Hexproof));
    // The opponent can't target you or your permanents, but can target their own.
    let p = act(&promised, GameAction::pass(P0));
    for target in [Target::Player(P0), Target::Object(bear)] {
        assert!(try_cast(&p, P1, &SHOCK, vec![target], Payment::from_pool()).is_err());
    }
    assert!(
        try_cast(
            &p,
            P1,
            &SHOCK,
            vec![Target::Object(theirs)],
            Payment::from_pool()
        )
        .is_ok()
    );
    // Without the gift: hexproof only.
    let plain = resolve_top(&cast(&s, P0, &DAWNS_TRUCE, vec![], Payment::from_pool()));
    assert_eq!(plain.player(P1).hand.len(), 1);
    assert!(plain.has_keyword(bear, Keyword::Hexproof));
    assert!(!plain.has_keyword(bear, Keyword::Indestructible));
    let p = act(&plain, GameAction::pass(P0));
    assert!(
        try_cast(
            &p,
            P1,
            &SHOCK,
            vec![Target::Player(P0)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Driftgloom Coyote: "When this creature enters, exile target creature an
/// opponent controls until this creature leaves the battlefield. If that
/// creature had power 2 or less, put a +1/+1 counter on this creature."
#[test]
fn driftgloom_coyote_exiles_and_grows_on_small_creatures() {
    let s = Scenario::new()
        .hand(P0, &[DRIFTGLOOM_COYOTE])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .mana(P0, ManaType::White, 5)
        .build();
    let mine = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let small = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let big = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let cast_it = resolve_top(&cast(
        &s,
        P0,
        &DRIFTGLOOM_COYOTE,
        vec![],
        Payment::from_pool(),
    ));
    assert!(matches!(
        cast_it.pending,
        Some(Decision::TriggerTargets { .. })
    ));
    assert!(
        apply(
            &cast_it,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(mine)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "an opponent's creature"
    );
    let after = resolve_top(&choose_targets(&cast_it, P0, vec![Target::Object(small)]));
    let coyote = after.find_on_battlefield(P0, &DRIFTGLOOM_COYOTE).unwrap();
    assert!(after.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(
        after
            .object(coyote)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1,
        "power 2"
    );
    let after = resolve_top(&choose_targets(&cast_it, P0, vec![Target::Object(big)]));
    let coyote = after.find_on_battlefield(P0, &DRIFTGLOOM_COYOTE).unwrap();
    assert!(after.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert_eq!(
        after
            .object(coyote)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        0,
        "power 4"
    );
}

/// Driftgloom Coyote: "had power 2 or less" is the creature's power as it
/// last existed on the battlefield (rule 608.2h), counters included, not
/// the card's in exile.
#[test]
fn driftgloom_coyote_judges_the_power_it_had_on_the_battlefield() {
    let s = Scenario::new()
        .hand(P0, &[DRIFTGLOOM_COYOTE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .counters(P1, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
        .mana(P0, ManaType::White, 5)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert_eq!(s.power(bears), Some(3));
    let s = resolve_top(&cast(
        &s,
        P0,
        &DRIFTGLOOM_COYOTE,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    let coyote = s.find_on_battlefield(P0, &DRIFTGLOOM_COYOTE).unwrap();
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(
        s.object(coyote)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        0,
        "it had power 3"
    );

    // A pump until end of turn counts the same way.
    let s = Scenario::new()
        .hand(P0, &[GIANT_GROWTH, DRIFTGLOOM_COYOTE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::White, 5)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GIANT_GROWTH,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(bears), Some(5));
    let s = resolve_top(&cast(
        &s,
        P0,
        &DRIFTGLOOM_COYOTE,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    let coyote = s.find_on_battlefield(P0, &DRIFTGLOOM_COYOTE).unwrap();
    assert_eq!(
        s.object(coyote)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        0,
        "it had power 5"
    );

    // A 3/3 shrunk to power 2 on the battlefield had power 2.
    let s = Scenario::new()
        .hand(P0, &[DRIFTGLOOM_COYOTE])
        .battlefield(P1, &[HILL_GIANT])
        .counters(P1, &HILL_GIANT, CounterKind::MinusOneMinusOne, 1)
        .mana(P0, ManaType::White, 5)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DRIFTGLOOM_COYOTE,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(giant)]));
    let coyote = s.find_on_battlefield(P0, &DRIFTGLOOM_COYOTE).unwrap();
    assert_eq!(
        s.object(coyote)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1,
        "it had power 2"
    );
}

/// Driftgloom Coyote: the exiled creature comes back when the Coyote leaves.
#[test]
fn driftgloom_coyote_returns_the_creature_when_it_leaves() {
    let s = Scenario::new()
        .hand(P0, &[DRIFTGLOOM_COYOTE, DOOM_BLADE])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::White, 5)
        .mana(P0, ManaType::Black, 2)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DRIFTGLOOM_COYOTE,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    let coyote = s.find_on_battlefield(P0, &DRIFTGLOOM_COYOTE).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DOOM_BLADE,
        vec![Target::Object(coyote)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &DRIFTGLOOM_COYOTE).is_none());
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
}

/// Essence Channeler: "Whenever you gain life, put a +1/+1 counter on this
/// creature."
#[test]
fn essence_channeler_grows_when_you_gain_life() {
    let s = Scenario::new()
        .battlefield(P0, &[ESSENCE_CHANNELER, CARROT_CAKE])
        .library(P0, &[BEAR_CUB, SERRA_ANGEL])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let channeler = s.find_on_battlefield(P0, &ESSENCE_CHANNELER).unwrap();
    let cake = s.find_on_battlefield(P0, &CARROT_CAKE).unwrap();
    let i = ability_index(&s, cake, "Sacrifice this artifact");
    let s = activate(&s, P0, cake, i, vec![], Payment::from_pool()).unwrap();
    let s = keep_all(&resolve_top(&s));
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.player(P0).life, 23);
    assert_eq!(
        s.object(channeler)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
}

/// Essence Channeler: "As long as you've lost life this turn, this creature
/// has flying and vigilance."
#[test]
fn essence_channeler_flies_after_you_lose_life() {
    let s = Scenario::new()
        .battlefield(P0, &[ESSENCE_CHANNELER])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let channeler = s.find_on_battlefield(P0, &ESSENCE_CHANNELER).unwrap();
    assert!(!s.has_keyword(channeler, Keyword::Flying));
    assert!(!s.has_keyword(channeler, Keyword::Vigilance));
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    assert!(s.has_keyword(channeler, Keyword::Flying));
    assert!(s.has_keyword(channeler, Keyword::Vigilance));
}

/// Essence Channeler: "When this creature dies, put its counters on target
/// creature you control."
#[test]
fn essence_channeler_passes_its_counters_on_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[ESSENCE_CHANNELER, BEAR_CUB])
        .counters(P0, &ESSENCE_CHANNELER, CounterKind::PlusOnePlusOne, 1)
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let channeler = s.find_on_battlefield(P0, &ESSENCE_CHANNELER).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(channeler)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &ESSENCE_CHANNELER).is_none());
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Object(bear)])
    } else {
        s
    };
    let s = resolve_top(&s);
    assert_eq!(
        s.object(bear)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
}

/// Feather of Flight: "Flash. Enchant creature. When this Aura enters, draw
/// a card. Enchanted creature gets +1/+0 and has flying."
#[test]
fn feather_of_flight_draws_and_gives_flying() {
    let s = Scenario::new()
        .hand(P0, &[FEATHER_OF_FLIGHT])
        .battlefield(P0, &[BEAR_CUB])
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::White, 2)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let feather = s.find_in_hand(P0, &FEATHER_OF_FLIGHT).unwrap();
    assert!(s.has_keyword(feather, Keyword::Flash));
    let s = resolve_top(&cast(
        &s,
        P0,
        &FEATHER_OF_FLIGHT,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(3), Some(2)));
    assert!(s.has_keyword(bear, Keyword::Flying));
}

/// Harvestrite Host: "Whenever this creature or another Rabbit you control
/// enters, target creature you control gets +1/+0 until end of turn. Then
/// draw a card if this is the second time this ability has resolved this
/// turn."
#[test]
fn harvestrite_host_pumps_and_draws_on_the_second_resolution() {
    let s = Scenario::new()
        .battlefield(P0, &[HARVESTRITE_HOST])
        .hand(P0, &[BRAVE_KIN_DUO, BRAVE_KIN_DUO, SAVANNAH_LIONS])
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::White, 3)
        .build();
    let host = s.find_on_battlefield(P0, &HARVESTRITE_HOST).unwrap();
    let hand = s.player(P0).hand.len();
    let first = resolve_top(&cast(&s, P0, &BRAVE_KIN_DUO, vec![], Payment::from_pool()));
    assert!(matches!(
        first.pending,
        Some(Decision::TriggerTargets { .. })
    ));
    let first = resolve_top(&choose_targets(&first, P0, vec![Target::Object(host)]));
    assert_eq!(first.power(host), Some(4));
    assert_eq!(first.player(P0).hand.len(), hand - 1, "no draw yet");
    let second = resolve_top(&cast(
        &first,
        P0,
        &BRAVE_KIN_DUO,
        vec![],
        Payment::from_pool(),
    ));
    let second = resolve_top(&choose_targets(&second, P0, vec![Target::Object(host)]));
    assert_eq!(second.power(host), Some(5));
    assert_eq!(second.player(P0).hand.len(), hand - 2 + 1, "drew a card");
    // A non-Rabbit doesn't trigger it.
    let third = resolve_top(&cast(
        &second,
        P0,
        &SAVANNAH_LIONS,
        vec![],
        Payment::from_pool(),
    ));
    assert!(third.stack.is_empty());
}

/// Mabel's Mettle: "Target creature gets +2/+2 until end of turn. Up to one
/// other target creature gets +1/+1 until end of turn."
#[test]
fn mabels_mettle_pumps_two_different_creatures() {
    let s = Scenario::new()
        .hand(P0, &[MABELS_METTLE])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 2)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &MABELS_METTLE,
            vec![Target::Object(bear), Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err(),
        "the second must be another creature"
    );
    let both = resolve_top(&cast(
        &s,
        P0,
        &MABELS_METTLE,
        vec![Target::Object(bear), Target::Object(theirs)],
        Payment::from_pool(),
    ));
    assert_eq!(both.power(bear), Some(4));
    assert_eq!(both.power(theirs), Some(3));
    let one = resolve_top(&cast(
        &s,
        P0,
        &MABELS_METTLE,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert_eq!(one.power(bear), Some(4));
    assert_eq!(one.power(theirs), Some(2));
}

fn resolve_all(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    s
}

/// The index of the `n`th activated ability (mana abilities included).
fn activated(s: &GameState, id: ObjectId, n: usize) -> usize {
    s.abilities_of(id)
        .iter()
        .enumerate()
        .filter(|(_, a)| matches!(a, Ability::Activated(_)))
        .nth(n)
        .unwrap()
        .0
}

/// Parting Gust: "Gift a tapped Fish. Exile target nontoken creature. If the
/// gift wasn't promised, return that card to the battlefield under its
/// owner's control with a +1/+1 counter on it at the beginning of the next
/// end step." Promised: it stays exiled and the opponent gets a tapped Fish.
#[test]
fn parting_gust_with_the_gift_exiles_for_good() {
    let s = Scenario::new()
        .hand(P0, &[PARTING_GUST])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .permanent(P1, token_card("Rabbit", "Rabbit", 1, 1))
        .mana(P0, ManaType::White, 2)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let token = s.find_on_battlefield_named(P1, "Rabbit Token").unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &PARTING_GUST,
            vec![Target::Object(token)],
            Payment::from_pool()
        )
        .is_err(),
        "a token"
    );
    let s = resolve_top(
        &try_cast(
            &s,
            P0,
            &PARTING_GUST,
            vec![Target::Object(bears)],
            gift_to(P1),
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    let fish = s.find_on_battlefield_named(P1, "Fish Token").unwrap();
    assert!(s.object(fish).unwrap().tapped);
    let s = advance_until(&s, |s| s.turn.step == Step::End && s.priority.is_some());
    assert!(s.stack.is_empty());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
}

/// Parting Gust without the gift: the creature returns at the next end
/// step with a +1/+1 counter.
#[test]
fn parting_gust_without_the_gift_returns_it_with_a_counter() {
    let s = Scenario::new()
        .hand(P0, &[PARTING_GUST])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 2)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PARTING_GUST,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(named(&s, P1, "Fish Token"), 0);
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    let back = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert_eq!(
        s.object(back)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
    assert_eq!(s.power(back), Some(3));
}

/// Rabbit Response: "Creatures you control get +2/+1 until end of turn. If
/// you control a Rabbit, scry 2."
#[test]
fn rabbit_response_pumps_and_scries_with_a_rabbit() {
    let s = Scenario::new()
        .hand(P0, &[RABBIT_RESPONSE])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .permanent(P0, token_card("Rabbit", "Rabbit", 1, 1))
        .library(P0, &[FOREST, FOREST, FOREST])
        .mana(P0, ManaType::White, 4)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let rabbit = s.find_on_battlefield_named(P0, "Rabbit Token").unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RABBIT_RESPONSE,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(bear), Some(4));
    assert_eq!(s.toughness(bear), Some(3));
    assert_eq!(s.power(rabbit), Some(3));
    assert_eq!(s.power(theirs), Some(2));
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ));
}

/// Rabbit Response without a Rabbit: no scry.
#[test]
fn rabbit_response_without_a_rabbit_doesnt_scry() {
    let s = Scenario::new()
        .hand(P0, &[RABBIT_RESPONSE])
        .battlefield(P0, &[BEAR_CUB])
        .library(P0, &[FOREST, FOREST, FOREST])
        .mana(P0, ManaType::White, 4)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RABBIT_RESPONSE,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(bear), Some(4));
    assert!(s.pending.is_none());
}

/// Sonar Strike: "Sonar Strike deals 4 damage to target attacking,
/// blocking, or tapped creature. You gain 3 life if you control a Bat."
#[test]
fn sonar_strike_hits_a_tapped_creature_and_gains_life_with_a_bat() {
    let s = Scenario::new()
        .hand(P0, &[SONAR_STRIKE])
        .battlefield(P0, &[LIFECREED_DUO])
        .battlefield_tapped(P1, &[SERRA_ANGEL])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 2)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &SONAR_STRIKE,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err(),
        "untapped and not in combat"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &SONAR_STRIKE,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    assert_eq!(s.player(P0).life, 23);
}

/// Sonar Strike: no life without a Bat; an untapped attacker is a legal
/// target.
#[test]
fn sonar_strike_hits_an_attacker_and_gains_nothing_without_a_bat() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .hand(P0, &[SONAR_STRIKE])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::White, 2)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = attack(&s, P1, &[angel], P0);
    assert!(!s.object(angel).unwrap().tapped, "vigilance");
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&cast(
        &s,
        P0,
        &SONAR_STRIKE,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    assert_eq!(s.player(P0).life, 20);
}

/// Salvation Swan: "Flash. Flying. Whenever this creature or another Bird
/// you control enters, exile up to one target creature you control without
/// flying. Return it to the battlefield under its owner's control with a
/// flying counter on it at the beginning of the next end step."
#[test]
fn salvation_swan_flickers_a_creature_without_flying() {
    let s = Scenario::new()
        .hand(P0, &[SALVATION_SWAN])
        .battlefield(P0, &[BEAR_CUB, SERRA_ANGEL])
        .mana(P0, ManaType::White, 4)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let swan = s.find_in_hand(P0, &SALVATION_SWAN).unwrap();
    assert!(s.has_keyword(swan, Keyword::Flash));
    let s = resolve_top(&cast(&s, P0, &SALVATION_SWAN, vec![], Payment::from_pool()));
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(angel)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "it has flying"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    let back = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(s.has_keyword(back, Keyword::Flying));
    assert_eq!(
        s.object(back)
            .unwrap()
            .counter(&CounterKind::Named("flying".to_string())),
        1
    );
}

/// Salvation Swan: another Bird entering triggers it too, and "up to one"
/// allows choosing no creature.
#[test]
fn salvation_swan_triggers_for_other_birds_and_may_choose_nothing() {
    let s = Scenario::new()
        .battlefield(P0, &[SALVATION_SWAN, BEAR_CUB])
        .hand(P0, &[LIFECREED_DUO, SAVANNAH_LIONS])
        .mana(P0, ManaType::White, 4)
        .build();
    let after = resolve_top(&cast(&s, P0, &LIFECREED_DUO, vec![], Payment::from_pool()));
    assert!(matches!(
        after.pending,
        Some(Decision::TriggerTargets { .. })
    ));
    let after = resolve_top(&choose_targets(&after, P0, vec![]));
    assert!(after.find_on_battlefield(P0, &BEAR_CUB).is_some());
    let after = resolve_top(&cast(&s, P0, &SAVANNAH_LIONS, vec![], Payment::from_pool()));
    assert!(after.stack.is_empty(), "not a Bird");
}

/// Star Charter: "Flying. At the beginning of your end step, if you gained
/// or lost life this turn, look at the top four cards of your library. You
/// may reveal a creature card with power 3 or less from among them and put
/// it into your hand. Put the rest on the bottom of your library in a
/// random order."
#[test]
fn star_charter_digs_for_a_small_creature_after_life_changes() {
    let s = Scenario::new()
        .battlefield(P0, &[STAR_CHARTER])
        .hand(P0, &[SHOCK])
        .library(P0, &[SERRA_ANGEL, FOREST, GRIZZLY_BEARS, PLAINS, ISLAND])
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    let angel = find_in_library(&s, P0, &SERRA_ANGEL).unwrap();
    let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
    // Power 4 isn't an option.
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![angel]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose(&s, P0, vec![bears]);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    let bottom = s.player(P0).library.last().copied().unwrap();
    assert_ne!(
        s.object(bottom).unwrap().card.oracle_id.as_ref(),
        Some(&GRIZZLY_BEARS)
    );
    assert!(find_in_library(&s, P0, &SERRA_ANGEL).is_some());
}

/// Star Charter: no trigger when no life changed this turn.
#[test]
fn star_charter_does_nothing_without_a_life_change() {
    let s = Scenario::new()
        .battlefield(P0, &[STAR_CHARTER])
        .library(P0, &[GRIZZLY_BEARS, FOREST, FOREST, FOREST, FOREST])
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::End && s.priority.is_some());
    assert!(s.stack.is_empty());
}

/// Starfall Invocation: "Gift a card. Destroy all creatures. If the gift
/// was promised, return a creature card put into your graveyard this way to
/// the battlefield under your control."
#[test]
fn starfall_invocation_returns_one_of_your_creatures_if_promised() {
    let s = Scenario::new()
        .hand(P0, &[STARFALL_INVOCATION])
        .battlefield(P0, &[BEAR_CUB, SERRA_ANGEL])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .library(P1, &[FOREST, FOREST])
        .mana(P0, ManaType::White, 5)
        .build();
    let after = resolve_top(&try_cast(&s, P0, &STARFALL_INVOCATION, vec![], gift_to(P1)).unwrap());
    assert_eq!(after.player(P1).hand.len(), 1, "the gifted card");
    assert!(
        matches!(after.pending, Some(Decision::EffectChoice { .. })),
        "choose which creature card returns"
    );
    let after = choose(
        &after,
        P0,
        vec![after.find_in_graveyard(P0, &SERRA_ANGEL).unwrap()],
    );
    assert!(after.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
    assert!(after.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert!(after.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    // Not promised: everything just dies.
    let plain = resolve_top(&cast(
        &s,
        P0,
        &STARFALL_INVOCATION,
        vec![],
        Payment::from_pool(),
    ));
    assert!(plain.pending.is_none());
    assert!(plain.find_in_graveyard(P0, &SERRA_ANGEL).is_some());
    assert!(plain.find_on_battlefield(P0, &SERRA_ANGEL).is_none());
    assert_eq!(plain.player(P1).hand.len(), 0);
}

/// Whiskervale Forerunner: "Valiant — ... look at the top five cards of your
/// library. You may reveal a creature card with mana value 3 or less from
/// among them. You may put it onto the battlefield if it's your turn. If you
/// don't put it onto the battlefield, put it into your hand. Put the rest on
/// the bottom of your library in a random order." On your turn, put onto the
/// battlefield.
#[test]
fn whiskervale_forerunner_puts_a_small_creature_onto_the_battlefield() {
    let s = Scenario::new()
        .battlefield(P0, &[WHISKERVALE_FORERUNNER])
        .hand(P0, &[GIANT_GROWTH])
        .library(
            P0,
            &[SERRA_ANGEL, SAVANNAH_LIONS, FOREST, FOREST, FOREST, FOREST],
        )
        .mana(P0, ManaType::Green, 1)
        .build();
    let forerunner = s.find_on_battlefield(P0, &WHISKERVALE_FORERUNNER).unwrap();
    let s = cast(
        &s,
        P0,
        &GIANT_GROWTH,
        vec![Target::Object(forerunner)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let lions = find_in_library(&s, P0, &SAVANNAH_LIONS).unwrap();
    let angel = find_in_library(&s, P0, &SERRA_ANGEL).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![angel]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "mana value 5"
    );
    let s = choose(&s, P0, vec![lions]);
    let s = option(&s, P0, 1);
    assert!(s.find_on_battlefield(P0, &SAVANNAH_LIONS).is_some());
    assert!(s.find_in_hand(P0, &SAVANNAH_LIONS).is_none());
}

/// Whiskervale Forerunner: declining the battlefield puts it into your hand;
/// choosing nothing leaves it all on the bottom.
#[test]
fn whiskervale_forerunner_otherwise_puts_it_into_your_hand() {
    let s = Scenario::new()
        .battlefield(P0, &[WHISKERVALE_FORERUNNER])
        .hand(P0, &[GIANT_GROWTH])
        .library(
            P0,
            &[SAVANNAH_LIONS, SERRA_ANGEL, FOREST, FOREST, FOREST, FOREST],
        )
        .mana(P0, ManaType::Green, 1)
        .build();
    let forerunner = s.find_on_battlefield(P0, &WHISKERVALE_FORERUNNER).unwrap();
    let cast_it = resolve_top(&cast(
        &s,
        P0,
        &GIANT_GROWTH,
        vec![Target::Object(forerunner)],
        Payment::from_pool(),
    ));
    let lions = find_in_library(&cast_it, P0, &SAVANNAH_LIONS).unwrap();
    let declined = option(&choose(&cast_it, P0, vec![lions]), P0, 0);
    assert!(declined.find_in_hand(P0, &SAVANNAH_LIONS).is_some());
    assert!(declined.find_on_battlefield(P0, &SAVANNAH_LIONS).is_none());
    let none = choose(&cast_it, P0, vec![]);
    assert!(none.find_in_hand(P0, &SAVANNAH_LIONS).is_none());
    assert!(none.find_on_battlefield(P0, &SAVANNAH_LIONS).is_none());
}

/// Whiskervale Forerunner: on the opponent's turn it can't be put onto the
/// battlefield, so it goes into your hand.
#[test]
fn whiskervale_forerunner_goes_to_hand_on_the_opponents_turn() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[WHISKERVALE_FORERUNNER])
        .hand(P0, &[GIANT_GROWTH])
        .library(P0, &[SAVANNAH_LIONS, FOREST, FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Green, 1)
        .build();
    let forerunner = s.find_on_battlefield(P0, &WHISKERVALE_FORERUNNER).unwrap();
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&cast(
        &s,
        P0,
        &GIANT_GROWTH,
        vec![Target::Object(forerunner)],
        Payment::from_pool(),
    ));
    let lions = find_in_library(&s, P0, &SAVANNAH_LIONS).unwrap();
    let s = choose(&s, P0, vec![lions]);
    assert!(s.pending.is_none());
    assert!(s.find_in_hand(P0, &SAVANNAH_LIONS).is_some());
}

/// Nettle Guard: "Valiant — Whenever this creature becomes the target of a
/// spell or ability you control for the first time each turn, it gets +0/+2
/// until end of turn. {1}, Sacrifice this creature: Destroy target artifact
/// or enchantment."
#[test]
fn nettle_guard_grows_when_targeted_and_sacrifices_to_destroy() {
    let s = Scenario::new()
        .battlefield(P0, &[NETTLE_GUARD])
        .hand(P0, &[GIANT_GROWTH])
        .mana(P0, ManaType::Green, 1)
        .build();
    let guard = s.find_on_battlefield(P0, &NETTLE_GUARD).unwrap();
    let s = cast(
        &s,
        P0,
        &GIANT_GROWTH,
        vec![Target::Object(guard)],
        Payment::from_pool(),
    );
    let s = resolve_top(&resolve_top(&s));
    assert_eq!((s.power(guard), s.toughness(guard)), (Some(6), Some(6)));
    let s = Scenario::new()
        .battlefield(P0, &[NETTLE_GUARD])
        .battlefield(P1, &[SHORT_BOW, BEAR_CUB])
        .mana(P0, ManaType::White, 1)
        .build();
    let guard = s.find_on_battlefield(P0, &NETTLE_GUARD).unwrap();
    let bow = s.find_on_battlefield(P1, &SHORT_BOW).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let i = ability_index(&s, guard, "Destroy target artifact");
    assert!(
        activate(
            &s,
            P0,
            guard,
            i,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            guard,
            i,
            vec![Target::Object(bow)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P0, &NETTLE_GUARD).is_none());
    assert!(s.find_on_battlefield(P1, &SHORT_BOW).is_none());
}

/// Short Bow: "Equipped creature gets +1/+1 and has reach and vigilance.
/// Equip {1}"
#[test]
fn short_bow_equips_for_a_bonus_and_keywords() {
    let s = Scenario::new()
        .battlefield(P0, &[SHORT_BOW, BEAR_CUB])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let bow = s.find_on_battlefield(P0, &SHORT_BOW).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let i = ability_index(&s, bow, "Equip");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            bow,
            i,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(3), Some(3)));
    assert!(s.has_keyword(bear, Keyword::Reach));
    assert!(s.has_keyword(bear, Keyword::Vigilance));
}

/// Starforged Sword: "Gift a tapped Fish. When this Equipment enters, if the
/// gift was promised, attach this Equipment to target creature you control.
/// Equipped creature gets +3/+3 and loses flying. Equip {3}"
#[test]
fn starforged_sword_attaches_when_promised_and_removes_flying() {
    let s = Scenario::new()
        .hand(P0, &[STARFORGED_SWORD])
        .battlefield(P0, &[SERRA_ANGEL])
        .mana(P0, ManaType::White, 4)
        .build();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let promised = resolve_top(&try_cast(&s, P0, &STARFORGED_SWORD, vec![], gift_to(P1)).unwrap());
    let promised = if matches!(promised.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&promised, P0, vec![Target::Object(angel)])
    } else {
        promised
    };
    let promised = resolve_all(&promised);
    assert_eq!(named(&promised, P1, "Fish Token"), 1);
    assert_eq!(
        (promised.power(angel), promised.toughness(angel)),
        (Some(7), Some(7))
    );
    assert!(!promised.has_keyword(angel, Keyword::Flying));
    assert!(promised.has_keyword(angel, Keyword::Vigilance));
    // Not promised: no Fish, nothing attached.
    let plain = resolve_top(&cast(
        &s,
        P0,
        &STARFORGED_SWORD,
        vec![],
        Payment::from_pool(),
    ));
    assert!(plain.stack.is_empty());
    assert_eq!(named(&plain, P1, "Fish Token"), 0);
    assert_eq!(plain.power(angel), Some(4));
    assert!(plain.has_keyword(angel, Keyword::Flying));
}

/// Barkform Harvester: "Changeling. Reach. {2}: Put target card from your
/// graveyard on the bottom of your library."
#[test]
fn barkform_harvester_puts_a_graveyard_card_on_the_bottom() {
    let s = Scenario::new()
        .battlefield(P0, &[BARKFORM_HARVESTER])
        .graveyard(P0, &[BEAR_CUB])
        .graveyard(P1, &[GRIZZLY_BEARS])
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let harvester = s.find_on_battlefield(P0, &BARKFORM_HARVESTER).unwrap();
    assert!(s.has_keyword(harvester, Keyword::Reach));
    assert!(s.characteristics(harvester).unwrap().has_subtype("Elf"));
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, harvester, "bottom of your library");
    assert!(
        activate(
            &s,
            P0,
            harvester,
            i,
            vec![Target::Object(theirs)],
            Payment::from_pool()
        )
        .is_err(),
        "not your graveyard"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            harvester,
            i,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_none());
    let bottom = s.player(P0).library.last().copied().unwrap();
    assert_eq!(
        s.object(bottom).unwrap().card.oracle_id.as_ref(),
        Some(&BEAR_CUB)
    );
}

/// Bumbleflower's Sharepot: "When this artifact enters, create a Food token.
/// {5}, {T}, Sacrifice this artifact: Destroy target nonland permanent.
/// Activate only as a sorcery."
#[test]
fn bumbleflowers_sharepot_makes_a_food_and_destroys_a_permanent() {
    let s = Scenario::new()
        .hand(P0, &[BUMBLEFLOWERS_SHAREPOT])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BUMBLEFLOWERS_SHAREPOT,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(named(&s, P0, "Food Token"), 1);
    let s = Scenario::new()
        .battlefield(P0, &[BUMBLEFLOWERS_SHAREPOT])
        .battlefield(P1, &[BEAR_CUB, PLAINS])
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let pot = s.find_on_battlefield(P0, &BUMBLEFLOWERS_SHAREPOT).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let plains = s.find_on_battlefield(P1, &PLAINS).unwrap();
    let i = ability_index(&s, pot, "Destroy target nonland permanent");
    assert!(
        activate(
            &s,
            P0,
            pot,
            i,
            vec![Target::Object(plains)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            pot,
            i,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    assert!(s.find_on_battlefield(P0, &BUMBLEFLOWERS_SHAREPOT).is_none());
}

/// Patchwork Banner: "As this artifact enters, choose a creature type.
/// Creatures you control of the chosen type get +1/+1. {T}: Add one mana of
/// any color."
#[test]
fn patchwork_banner_pumps_the_chosen_type_and_makes_mana() {
    let s = Scenario::new()
        .hand(P0, &[PATCHWORK_BANNER, SAVANNAH_LIONS])
        .battlefield(P0, &[BEAR_CUB, SERRA_ANGEL])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let ours = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PATCHWORK_BANNER,
        vec![],
        Payment::from_pool(),
    ));
    enter_choice_for(&s, &PATCHWORK_BANNER);
    let s = name(&s, P0, "Bear");
    assert_eq!(s.power(bear), Some(3));
    assert_eq!(s.power(angel), Some(2), "an opponent's Bear");
    assert_eq!(s.power(ours), Some(4), "not a Bear");
    // Its mana pays for a white spell.
    let banner = s.find_on_battlefield(P0, &PATCHWORK_BANNER).unwrap();
    let mana = activated(&s, banner, 0);
    let pay = Payment {
        mana_sources: vec![ManaSource::new(banner, mana, Some(ManaType::White))],
        ..Payment::default()
    };
    let s = resolve_top(&cast(&s, P0, &SAVANNAH_LIONS, vec![], pay));
    assert!(s.find_on_battlefield(P0, &SAVANNAH_LIONS).is_some());
}

/// Tangle Tumbler: "Vigilance. {3}, {T}: Put a +1/+1 counter on target
/// creature. Tap two untapped tokens you control: This Vehicle becomes an
/// artifact creature until end of turn."
#[test]
fn tangle_tumbler_is_crewed_by_two_tokens() {
    let s = Scenario::new()
        .battlefield(P0, &[TANGLE_TUMBLER])
        .permanent(P0, token_card("Rabbit", "Rabbit", 1, 1))
        .permanent(P0, token_card("Rabbit", "Rabbit", 1, 1))
        .permanent(P1, token_card("Rabbit", "Rabbit", 1, 1))
        .build();
    let tumbler = s.find_on_battlefield(P0, &TANGLE_TUMBLER).unwrap();
    assert_eq!(s.power(tumbler), None, "not a creature");
    assert_eq!(s.characteristics(tumbler).unwrap().power, Some(6));
    let tokens: Vec<ObjectId> = s
        .permanents_controlled_by(P0)
        .into_iter()
        .filter(|id| s.object(*id).unwrap().card.is_token)
        .collect();
    assert_eq!(tokens.len(), 2);
    let i = ability_index(&s, tumbler, "Tap two untapped tokens");
    let one = Payment {
        additional: vec![AdditionalCost::Tap(vec![tokens[0]])],
        ..Payment::default()
    };
    assert!(activate(&s, P0, tumbler, i, vec![], one).is_err());
    let theirs = s.find_on_battlefield_named(P1, "Rabbit Token").unwrap();
    let wrong = Payment {
        additional: vec![AdditionalCost::Tap(vec![tokens[0], theirs])],
        ..Payment::default()
    };
    assert!(activate(&s, P0, tumbler, i, vec![], wrong).is_err());
    let two = Payment {
        additional: vec![AdditionalCost::Tap(tokens.clone())],
        ..Payment::default()
    };
    let s = resolve_top(&activate(&s, P0, tumbler, i, vec![], two).unwrap());
    assert_eq!((s.power(tumbler), s.toughness(tumbler)), (Some(6), Some(6)));
    assert!(s.has_keyword(tumbler, Keyword::Vigilance));
    assert!(tokens.iter().all(|t| s.object(*t).unwrap().tapped));
}

/// Tangle Tumbler: "{3}, {T}: Put a +1/+1 counter on target creature."
#[test]
fn tangle_tumbler_puts_a_counter_on_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[TANGLE_TUMBLER, BEAR_CUB])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let tumbler = s.find_on_battlefield(P0, &TANGLE_TUMBLER).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let i = ability_index(&s, tumbler, "Put a +1/+1 counter");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            tumbler,
            i,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(
        s.object(bear)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
}

/// Fountainport: "{T}: Add {C}."
#[test]
fn fountainport_taps_for_colorless() {
    let s = Scenario::new().battlefield(P0, &[FOUNTAINPORT]).build();
    let land = s.find_on_battlefield(P0, &FOUNTAINPORT).unwrap();
    let s = activate(&s, P0, land, 0, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Colorless), 1);
}

/// Fountainport: "{2}, {T}, Sacrifice a token: Draw a card."
#[test]
fn fountainport_sacrifices_a_token_to_draw() {
    let s = Scenario::new()
        .battlefield(P0, &[FOUNTAINPORT, BEAR_CUB])
        .permanent(P0, token_card("Rabbit", "Rabbit", 1, 1))
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let land = s.find_on_battlefield(P0, &FOUNTAINPORT).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let token = s.find_on_battlefield_named(P0, "Rabbit Token").unwrap();
    let i = ability_index(&s, land, "Sacrifice a token");
    let nontoken = Payment {
        additional: vec![AdditionalCost::Sacrifice(bear)],
        ..Payment::default()
    };
    assert!(activate(&s, P0, land, i, vec![], nontoken).is_err());
    let pay = Payment {
        additional: vec![AdditionalCost::Sacrifice(token)],
        ..Payment::default()
    };
    let s = resolve_top(&activate(&s, P0, land, i, vec![], pay).unwrap());
    assert!(s.find_on_battlefield_named(P0, "Rabbit Token").is_none());
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Fountainport: "{3}, {T}, Pay 1 life: Create a 1/1 blue Fish creature
/// token." and "{4}, {T}: Create a Treasure token."
#[test]
fn fountainport_makes_fish_and_treasure() {
    let s = Scenario::new()
        .battlefield(P0, &[FOUNTAINPORT])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let land = s.find_on_battlefield(P0, &FOUNTAINPORT).unwrap();
    let i = ability_index(&s, land, "Create a 1/1 blue Fish");
    let s = resolve_top(&activate(&s, P0, land, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(named(&s, P0, "Fish Token"), 1);
    assert_eq!(s.player(P0).life, 19);
    let s = Scenario::new()
        .battlefield(P0, &[FOUNTAINPORT])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let land = s.find_on_battlefield(P0, &FOUNTAINPORT).unwrap();
    let i = ability_index(&s, land, "Create a Treasure token");
    let s = resolve_top(&activate(&s, P0, land, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(named(&s, P0, "Treasure Token"), 1);
}

/// Hidden Grotto: "When this land enters, surveil 1. {T}: Add {C}. {1},
/// {T}: Add one mana of any color."
#[test]
fn hidden_grotto_surveils_and_filters_mana() {
    let s = Scenario::new()
        .hand(P0, &[HIDDEN_GROTTO])
        .library(P0, &[FOREST, FOREST])
        .build();
    let s = play_land(&s, P0, &HIDDEN_GROTTO);
    let s = resolve_top(&s);
    let s = keep_all(&s);
    assert!(s.pending.is_none());
    let s = Scenario::new()
        .battlefield(P0, &[HIDDEN_GROTTO])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let land = s.find_on_battlefield(P0, &HIDDEN_GROTTO).unwrap();
    let filter = activated(&s, land, 1);
    let s = activate_for_mana(&s, P0, land, filter, Payment::from_pool(), ManaType::Blue).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Blue), 1);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Colorless), 0);
}

/// Three Tree City: "As Three Tree City enters, choose a creature type. {T}:
/// Add {C}. {2}, {T}: Choose a color. Add an amount of mana of that color
/// equal to the number of creatures you control of the chosen type."
#[test]
fn three_tree_city_adds_mana_for_the_chosen_type() {
    let s = Scenario::new().hand(P0, &[THREE_TREE_CITY]).build();
    let s = play_land(&s, P0, &THREE_TREE_CITY);
    enter_choice_for(&s, &THREE_TREE_CITY);
    let s = name(&s, P0, "Rabbit");
    let s = Scenario::new().mana(P0, ManaType::Colorless, 2).add_to(&s);
    let s = Scenario::new()
        .permanent(P0, token_card("Rabbit", "Rabbit", 1, 1))
        .permanent(P0, token_card("Rabbit", "Rabbit", 1, 1))
        .permanent(P0, token_card("Rabbit", "Rabbit", 1, 1))
        .battlefield(P0, &[BEAR_CUB])
        .add_to(&s);
    let city = s.find_on_battlefield(P0, &THREE_TREE_CITY).unwrap();
    let i = activated(&s, city, 1);
    let tapped = activate_for_mana(&s, P0, city, i, Payment::from_pool(), ManaType::White).unwrap();
    assert_eq!(tapped.player(P0).mana_pool.get(ManaType::White), 3);
    let t = activated(&s, city, 0);
    let plain = activate(&s, P0, city, t, vec![], Payment::from_pool()).unwrap();
    assert_eq!(plain.player(P0).mana_pool.get(ManaType::Colorless), 3);
}

/// Each Village: "{T}: Add {C}." and "{T}: Add [colour]. Spend this mana only
/// to cast a creature spell."
fn village_mana_is_for_creature_spells(village: &OracleId, cost: &str) {
    let creature = CardDefinition::creature(
        OracleId::new("test-village-creature"),
        "Test Village Creature",
        cost,
        &["Bear"],
        1,
        1,
    );
    let instant = CardDefinition::instant(
        OracleId::new("test-village-instant"),
        "Test Village Instant",
        cost,
    )
    .spell(vec![], Effect::gain_life(1));
    let s = Scenario::new()
        .battlefield(P0, std::slice::from_ref(village))
        .card_in_hand(P0, creature)
        .card_in_hand(P0, instant)
        .build();
    let land = s.find_on_battlefield(P0, village).unwrap();
    let creature = s.find_in_hand_named(P0, "Test Village Creature").unwrap();
    let instant = s.find_in_hand_named(P0, "Test Village Instant").unwrap();
    let pay = Payment {
        mana_sources: vec![ManaSource::new(land, 1, None)],
        ..Payment::default()
    };
    assert!(cast_from(&s, P0, instant, vec![], pay.clone()).is_err());
    let s = cast_from(&s, P0, creature, vec![], pay).unwrap();
    assert_eq!(s.stack.len(), 1, "a creature spell can use the mana");
    assert!(s.object(land).unwrap().tapped);
}

/// Lilypad Village: "{U}, {T}: Surveil 2. Activate only if a Bird, Frog,
/// Otter, or Rat entered the battlefield under your control this turn."
#[test]
fn lilypad_village_surveils_after_a_bird_enters() {
    village_mana_is_for_creature_spells(&LILYPAD_VILLAGE, "{U}");
    let s = Scenario::new()
        .battlefield(P0, &[LILYPAD_VILLAGE])
        .hand(P0, &[LIFECREED_DUO, SAVANNAH_LIONS])
        .library(P0, &[FOREST, FOREST, FOREST])
        .mana(P0, ManaType::White, 3)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let land = s.find_on_battlefield(P0, &LILYPAD_VILLAGE).unwrap();
    let i = ability_index(&s, land, "Surveil 2");
    assert!(
        activate(&s, P0, land, i, vec![], Payment::from_pool()).is_err(),
        "nothing entered"
    );
    let s = resolve_top(&cast(&s, P0, &SAVANNAH_LIONS, vec![], Payment::from_pool()));
    assert!(
        activate(&s, P0, land, i, vec![], Payment::from_pool()).is_err(),
        "a Cat isn't one of those types"
    );
    let s = resolve_top(&cast(&s, P0, &LIFECREED_DUO, vec![], Payment::from_pool()));
    let s = resolve_top(&activate(&s, P0, land, i, vec![], Payment::from_pool()).unwrap());
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Surveil { .. },
            ..
        })
    ));
}

/// Lilypad Village: a Bird "entered the battlefield under your control" by
/// who controlled it as it entered (rule 110.2): one given away afterwards
/// still counts.
#[test]
fn lilypad_village_counts_a_bird_that_entered_under_your_control() {
    let s = Scenario::new()
        .battlefield(P0, &[LILYPAD_VILLAGE])
        .hand(P0, &[LIFECREED_DUO, HARMLESS_OFFERING])
        .library(P0, &[FOREST, FOREST, FOREST])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Red, 3)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let land = s.find_on_battlefield(P0, &LILYPAD_VILLAGE).unwrap();
    let i = ability_index(&s, land, "Surveil 2");
    let s = resolve_top(&cast(&s, P0, &LIFECREED_DUO, vec![], Payment::from_pool()));
    let duo = s.find_on_battlefield(P0, &LIFECREED_DUO).unwrap();
    let s = give_away(&s, P0, duo);
    let s = resolve_top(&activate(&s, P0, land, i, vec![], Payment::from_pool()).unwrap());
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Surveil { .. },
            ..
        })
    ));
}

/// Lupinflower Village: "{1}{W}, {T}, Sacrifice this land: Look at the top
/// six cards of your library. You may reveal a Bat, Bird, Mouse, or Rabbit
/// card from among them and put it into your hand. Put the rest on the
/// bottom of your library in a random order."
#[test]
fn lupinflower_village_finds_a_bat_bird_mouse_or_rabbit() {
    village_mana_is_for_creature_spells(&LUPINFLOWER_VILLAGE, "{W}");
    let s = Scenario::new()
        .battlefield(P0, &[LUPINFLOWER_VILLAGE])
        .library(
            P0,
            &[
                SAVANNAH_LIONS,
                LIFECREED_DUO,
                FOREST,
                FOREST,
                FOREST,
                FOREST,
            ],
        )
        .mana(P0, ManaType::White, 2)
        .build();
    let land = s.find_on_battlefield(P0, &LUPINFLOWER_VILLAGE).unwrap();
    let lions = find_in_library(&s, P0, &SAVANNAH_LIONS).unwrap();
    let duo = find_in_library(&s, P0, &LIFECREED_DUO).unwrap();
    let i = ability_index(&s, land, "Look at the top six");
    let s = resolve_top(&activate(&s, P0, land, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P0, &LUPINFLOWER_VILLAGE).is_none());
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![lions]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "a Cat"
    );
    let s = choose(&s, P0, vec![duo]);
    assert!(s.find_in_hand(P0, &LIFECREED_DUO).is_some());
}

/// Mudflat Village: "{1}{B}, {T}, Sacrifice this land: Return target Bat,
/// Lizard, Rat, or Squirrel card from your graveyard to your hand."
#[test]
fn mudflat_village_returns_a_bat_from_the_graveyard() {
    village_mana_is_for_creature_spells(&MUDFLAT_VILLAGE, "{B}");
    let s = Scenario::new()
        .battlefield(P0, &[MUDFLAT_VILLAGE])
        .graveyard(P0, &[LIFECREED_DUO, BEAR_CUB])
        .mana(P0, ManaType::Black, 2)
        .build();
    let land = s.find_on_battlefield(P0, &MUDFLAT_VILLAGE).unwrap();
    let duo = s.find_in_graveyard(P0, &LIFECREED_DUO).unwrap();
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let i = ability_index(&s, land, "Return target Bat");
    assert!(
        activate(
            &s,
            P0,
            land,
            i,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            land,
            i,
            vec![Target::Object(duo)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_in_hand(P0, &LIFECREED_DUO).is_some());
    assert!(s.find_on_battlefield(P0, &MUDFLAT_VILLAGE).is_none());
}

/// Oakhollow Village: "{G}, {T}: Put a +1/+1 counter on each Frog, Rabbit,
/// Raccoon, or Squirrel you control that entered the battlefield this turn."
#[test]
fn oakhollow_village_counters_only_new_creatures_of_its_types() {
    village_mana_is_for_creature_spells(&OAKHOLLOW_VILLAGE, "{G}");
    let s = Scenario::new()
        .battlefield(P0, &[OAKHOLLOW_VILLAGE])
        .permanent(P0, token_card("Rabbit", "Rabbit", 1, 1))
        .hand(P0, &[BRAVE_KIN_DUO, SAVANNAH_LIONS])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Green, 1)
        .build();
    let land = s.find_on_battlefield(P0, &OAKHOLLOW_VILLAGE).unwrap();
    let old = s.find_on_battlefield_named(P0, "Rabbit Token").unwrap();
    let s = resolve_top(&cast(&s, P0, &BRAVE_KIN_DUO, vec![], Payment::from_pool()));
    let s = resolve_top(&cast(&s, P0, &SAVANNAH_LIONS, vec![], Payment::from_pool()));
    let duo = s.find_on_battlefield(P0, &BRAVE_KIN_DUO).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let i = ability_index(&s, land, "Put a +1/+1 counter");
    let s = resolve_top(&activate(&s, P0, land, i, vec![], Payment::from_pool()).unwrap());
    let counters = |id| s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne);
    assert_eq!(counters(duo), 1);
    assert_eq!(counters(old), 0, "didn't enter this turn");
    assert_eq!(counters(lions), 0, "a Cat");
}

/// Rockface Village: "{R}, {T}: Target Lizard, Mouse, Otter, or Raccoon you
/// control gets +1/+0 and gains haste until end of turn. Activate only as a
/// sorcery."
#[test]
fn rockface_village_pumps_a_mouse_at_sorcery_speed() {
    village_mana_is_for_creature_spells(&ROCKFACE_VILLAGE, "{R}");
    let s = Scenario::new()
        .battlefield(P0, &[ROCKFACE_VILLAGE, BRAVE_KIN_DUO, BEAR_CUB])
        .mana(P0, ManaType::Red, 1)
        .build();
    let land = s.find_on_battlefield(P0, &ROCKFACE_VILLAGE).unwrap();
    let duo = s.find_on_battlefield(P0, &BRAVE_KIN_DUO).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let i = ability_index(&s, land, "Target Lizard, Mouse");
    assert!(
        activate(
            &s,
            P0,
            land,
            i,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err()
    );
    let after = resolve_top(
        &activate(
            &s,
            P0,
            land,
            i,
            vec![Target::Object(duo)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(after.power(duo), Some(2));
    assert!(after.has_keyword(duo, Keyword::Haste));
    let s = Scenario::new()
        .step(Step::BeginningOfCombat)
        .battlefield(P0, &[ROCKFACE_VILLAGE, BRAVE_KIN_DUO])
        .mana(P0, ManaType::Red, 1)
        .build();
    let land = s.find_on_battlefield(P0, &ROCKFACE_VILLAGE).unwrap();
    let duo = s.find_on_battlefield(P0, &BRAVE_KIN_DUO).unwrap();
    assert!(
        activate(
            &s,
            P0,
            land,
            i,
            vec![Target::Object(duo)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Dewdrop Cure: "Gift a card. Return up to two target creature cards each
/// with mana value 2 or less from your graveyard to the battlefield. If the
/// gift was promised, instead return up to three ..."
#[test]
fn dewdrop_cure_returns_two_cheap_creatures_or_three_with_the_gift() {
    let s = Scenario::new()
        .hand(P0, &[DEWDROP_CURE])
        .graveyard(P0, &[BEAR_CUB, GRIZZLY_BEARS, LLANOWAR_ELVES, SERRA_ANGEL])
        .library(P1, &[FOREST])
        .mana(P0, ManaType::White, 3)
        .build();
    let ids: Vec<ObjectId> = [BEAR_CUB, GRIZZLY_BEARS, LLANOWAR_ELVES]
        .iter()
        .map(|c| s.find_in_graveyard(P0, c).unwrap())
        .collect();
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let all3: Vec<Target> = ids.iter().map(|i| Target::Object(*i)).collect();
    let two = all3[..2].to_vec();
    // No gift: at most two, and nothing above mana value 2.
    assert!(try_cast(&s, P0, &DEWDROP_CURE, all3.clone(), Payment::from_pool()).is_err());
    assert!(
        try_cast(
            &s,
            P0,
            &DEWDROP_CURE,
            vec![Target::Object(angel)],
            Payment::from_pool()
        )
        .is_err()
    );
    let n = resolve_top(&cast(&s, P0, &DEWDROP_CURE, two, Payment::from_pool()));
    assert!(n.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert!(n.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(n.find_in_graveyard(P0, &LLANOWAR_ELVES).is_some());
    assert_eq!(n.player(P1).hand.len(), 0, "no gift");
    // With the gift: three, and the opponent draws a card.
    let mut gift = Payment::from_pool();
    gift.additional.push(AdditionalCost::Gift(P1));
    let g = resolve_top(&cast(&s, P0, &DEWDROP_CURE, all3, gift));
    for c in [BEAR_CUB, GRIZZLY_BEARS, LLANOWAR_ELVES] {
        assert!(g.find_on_battlefield(P0, &c).is_some());
    }
    assert_eq!(g.player(P1).hand.len(), 1, "the gift: the opponent draws");
}

/// Flowerfoot Swordmaster: "Offspring {2}. Valiant — Whenever this creature
/// becomes the target of a spell or ability you control for the first time
/// each turn, Mice you control get +1/+0 until end of turn."
#[test]
fn flowerfoot_swordmaster_valiant_pumps_the_mice() {
    let s = Scenario::new()
        .battlefield(P0, &[FLOWERFOOT_SWORDMASTER, MOUSE_TRAPPER, BEAR_CUB])
        .battlefield(P1, &[MOUSE_TRAPPER])
        .hand(P0, &[GIANT_GROWTH])
        .mana(P0, ManaType::Green, 1)
        .build();
    let sword = s.find_on_battlefield(P0, &FLOWERFOOT_SWORDMASTER).unwrap();
    let mouse = s.find_on_battlefield(P0, &MOUSE_TRAPPER).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &MOUSE_TRAPPER).unwrap();
    let before = (s.power(mouse), s.power(bear), s.power(theirs));
    let s = cast(
        &s,
        P0,
        &GIANT_GROWTH,
        vec![Target::Object(sword)],
        Payment::from_pool(),
    );
    // The trigger resolves first: Mice you control (itself too) get +1/+0.
    let s = resolve_top(&s);
    assert_eq!(s.power(mouse), before.0.map(|p| p + 1));
    assert_eq!(s.power(sword), Some(2));
    assert_eq!(s.power(bear), before.1, "not a Mouse");
    assert_eq!(s.power(theirs), before.2, "not yours");
}

#[test]
fn flowerfoot_swordmaster_with_offspring_makes_a_one_one_copy() {
    let s = Scenario::new()
        .hand(P0, &[FLOWERFOOT_SWORDMASTER])
        .mana(P0, ManaType::White, 3)
        .build();
    let mut paid = Payment::from_pool();
    paid.additional.push(AdditionalCost::Offspring(0));
    let g = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &FLOWERFOOT_SWORDMASTER,
        vec![],
        paid,
    )));
    let copies: Vec<_> = g
        .permanents_controlled_by(P0)
        .into_iter()
        .filter(|id| g.object(*id).unwrap().card.name == "Flowerfoot Swordmaster")
        .collect();
    assert_eq!(copies.len(), 2);
    let token = copies
        .into_iter()
        .find(|id| g.object(*id).unwrap().card.is_token)
        .expect("the offspring token");
    assert_eq!(g.power(token), Some(1));
    assert_eq!(g.toughness(token), Some(1));
}

/// Warren Warleader: "Offspring {2}. Whenever you attack, choose one — •
/// Create a 1/1 white Rabbit creature token that's tapped and attacking. •
/// Attacking creatures you control get +1/+1 until end of turn."
#[test]
fn warren_warleader_makes_an_attacking_rabbit() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[WARREN_WARLEADER])
        .build();
    let leader = s.find_on_battlefield(P0, &WARREN_WARLEADER).unwrap();
    let s = attack(&s, P0, &[leader], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerMode { .. }))
    });
    let s = resolve_top(&option(&s, P0, 0));
    let rabbit = s.find_on_battlefield_named(P0, "Rabbit Token").unwrap();
    let o = s.object(rabbit).unwrap();
    assert!(o.card.is_token);
    assert!(o.tapped);
    assert!(o.is_attacking());
    assert_eq!(s.power(leader), Some(4), "the other mode didn't happen");
}

#[test]
fn warren_warleader_pumps_the_attackers_only() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[WARREN_WARLEADER, BEAR_CUB, GRIZZLY_BEARS])
        .build();
    let leader = s.find_on_battlefield(P0, &WARREN_WARLEADER).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let home = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = attack(&s, P0, &[leader, cub], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerMode { .. }))
    });
    let s = resolve_top(&option(&s, P0, 1));
    assert_eq!(s.power(leader), Some(5));
    assert_eq!(s.toughness(cub), Some(3));
    assert_eq!(s.power(home), Some(2), "not attacking");
}

#[test]
fn warren_warleader_with_offspring_makes_a_one_one_copy() {
    let s = Scenario::new()
        .hand(P0, &[WARREN_WARLEADER])
        .mana(P0, ManaType::White, 6)
        .build();
    let mut paid = Payment::from_pool();
    paid.additional.push(AdditionalCost::Offspring(0));
    let g = resolve_top(&resolve_top(&cast(&s, P0, &WARREN_WARLEADER, vec![], paid)));
    let token = g
        .permanents_controlled_by(P0)
        .into_iter()
        .find(|id| g.object(*id).unwrap().card.is_token)
        .expect("the offspring token");
    assert_eq!(g.power(token), Some(1));
    assert_eq!(g.toughness(token), Some(1));
    assert_eq!(g.object(token).unwrap().card.name, "Warren Warleader");
}

// ---------------------------------------------------------------------------
// Exact wording and rulings

/// A test enchantment: "Creatures lose all creature types."
fn type_eraser() -> CardDefinition {
    CardDefinition::enchantment(OracleId::new("Type Eraser"), "Type Eraser", "{0}").with_ability(
        Ability::Static(StaticAbility::SetCharacteristics {
            filter: ObjectFilter::creature(),
            changes: CharacteristicChanges {
                lose_all_creature_types: true,
                ..Default::default()
            },
        }),
    )
}

/// Whether an ability triggered: a trigger waits for targets or is on the
/// stack.
fn triggered(s: &GameState) -> bool {
    matches!(s.pending, Some(Decision::TriggerTargets { .. })) || !s.stack.is_empty()
}

/// Builder's Talent level 3: "target noncreature, nonland permanent card":
/// an artifact creature card is refused (it is an artifact, but a creature).
#[test]
fn builders_talent_level_three_refuses_an_artifact_creature_card() {
    let s = Scenario::new()
        .battlefield(P0, &[BUILDERS_TALENT])
        .class_level(P0, &BUILDERS_TALENT, 2)
        .graveyard(P0, &[ORNITHOPTER, SHORT_BOW])
        .mana(P0, ManaType::White, 5)
        .build();
    let talent = s.find_on_battlefield(P0, &BUILDERS_TALENT).unwrap();
    let thopter = s.find_in_graveyard(P0, &ORNITHOPTER).unwrap();
    let i = ability_index(&s, talent, "Level 3");
    let s = resolve_top(&activate(&s, P0, talent, i, vec![], Payment::from_pool()).unwrap());
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(thopter)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "an artifact creature card is a creature card"
    );
}

/// Jackdaw Savior: "Whenever this creature or another creature you control
/// with flying dies": "with flying" is only about the other creatures, so
/// it triggers on its own death after losing flying (Starforged Sword).
#[test]
fn jackdaw_savior_triggers_on_its_own_death_without_flying() {
    let s = Scenario::new()
        .battlefield(P0, &[JACKDAW_SAVIOR])
        .attached(P0, &STARFORGED_SWORD, P0, &JACKDAW_SAVIOR)
        .graveyard(P0, &[BEAR_CUB])
        .hand(P0, &[MURDER])
        .mana(P0, ManaType::Black, 3)
        .build();
    let savior = s.find_on_battlefield(P0, &JACKDAW_SAVIOR).unwrap();
    assert!(!s.has_keyword(savior, Keyword::Flying));
    let s = resolve_top(&cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(savior)],
        Payment::from_pool(),
    ));
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    let cub = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(cub)]));
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
}

/// Harvestrite Host: "Whenever this creature or another Rabbit you control
/// enters": it triggers on entering even when it isn't a Rabbit.
#[test]
fn harvestrite_host_triggers_for_itself_without_its_creature_types() {
    let s = Scenario::new()
        .permanent(P0, type_eraser())
        .hand(P0, &[HARVESTRITE_HOST])
        .mana(P0, ManaType::White, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &HARVESTRITE_HOST,
        vec![],
        Payment::from_pool(),
    ));
    let host = s.find_on_battlefield(P0, &HARVESTRITE_HOST).unwrap();
    assert!(!s.characteristics(host).unwrap().has_subtype("Rabbit"));
    assert!(triggered(&s));
}

/// Salvation Swan: "Whenever this creature or another Bird you control
/// enters": it triggers on entering even when it isn't a Bird.
#[test]
fn salvation_swan_triggers_for_itself_without_its_creature_types() {
    let s = Scenario::new()
        .permanent(P0, type_eraser())
        .hand(P0, &[SALVATION_SWAN])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::White, 4)
        .build();
    let s = resolve_top(&cast(&s, P0, &SALVATION_SWAN, vec![], Payment::from_pool()));
    assert!(triggered(&s));
}

/// Sonar Strike: "if you control a Bat" counts a noncreature Bat
/// permanent (a changeling artifact).
#[test]
fn sonar_strike_gains_life_with_a_noncreature_bat() {
    let s = Scenario::new()
        .hand(P0, &[SONAR_STRIKE])
        .battlefield(P0, &[FIRDOCH_CORE])
        .battlefield_tapped(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 2)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SONAR_STRIKE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 23);
}
