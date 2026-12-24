//! Behaviour tests for the white Guildpact (GPT) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn bolt(s: &GameState, what: ObjectId) -> GameState {
    resolve_top(&cast(
        s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(what)],
        Payment::from_pool(),
    ))
}

/// Absolver Thrull: destroys an enchantment as it enters; when it dies it
/// haunts a creature, and when that creature dies it destroys another.
#[test]
fn absolver_thrull_enters_then_haunts() {
    let s = Scenario::new()
        .hand(P0, &[ABSOLVER_THRULL, LIGHTNING_BOLT, LIGHTNING_BOLT])
        .battlefield(P1, &[GLORIOUS_ANTHEM, GLORIOUS_ANTHEM, GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 4)
        .mana(P0, ManaType::Red, 2)
        .build();
    let anthems: Vec<ObjectId> = s
        .battlefield
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().card.oracle_id.as_ref() == Some(&GLORIOUS_ANTHEM))
        .collect();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ABSOLVER_THRULL,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(anthems[0])]));
    assert!(s.object(anthems[0]).is_none());
    let thrull = s.find_on_battlefield(P0, &ABSOLVER_THRULL).unwrap();
    let s = bolt(&s, thrull);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    let exiled = s
        .exile
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.name == "Absolver Thrull")
        .expect("exiled haunting the Bears");
    assert_eq!(s.object(exiled).unwrap().haunting, Some(bears));
    let s = bolt(&s, bears);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(anthems[1])]));
    assert!(s.object(anthems[1]).is_none());
}

// ----- Haunt, Magemarks, Leylines, white utility -----

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on the battlefield"))
}

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    for _ in 0..30 {
        if s.stack.is_empty() || s.pending.is_some() {
            break;
        }
        s = resolve_top(&s);
    }
    s
}

fn tokens(s: &GameState, p: PlayerId) -> Vec<ObjectId> {
    s.battlefield
        .iter()
        .copied()
        .filter(|id| {
            let o = s.object(*id).unwrap();
            o.card.is_token && o.controller == p
        })
        .collect()
}

/// P1's turn-less shortcut: the opponent has priority with one red mana.
fn p1(s: &GameState) -> GameState {
    act(s, GameAction::pass(P0))
}

/// Belfry Spirit: "When this creature enters or the creature it haunts
/// dies, create two 1/1 black Bat creature tokens with flying." Entering,
/// then dying (haunting the Bears) and the Bears dying.
#[test]
fn belfry_spirit_makes_bats_when_entering_and_when_the_haunted_creature_dies() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[BELFRY_SPIRIT, LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::White, 5)
        .mana(P0, ManaType::Red, 2)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &BELFRY_SPIRIT,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(tokens(&s, P0).len(), 2);
    let bat = tokens(&s, P0)[0];
    assert!(s.has_keyword(bat, Keyword::Flying));
    assert_eq!((s.power(bat), s.toughness(bat)), (Some(1), Some(1)));
    let spirit = bf(&s, P0, &BELFRY_SPIRIT);
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(spirit)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert!(
        s.exile
            .iter()
            .any(|id| s.object(*id).unwrap().haunting == Some(bears))
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let s = settle(&s);
    assert_eq!(tokens(&s, P0).len(), 4, "two more Bats");
}

/// Benediction of Moons: "You gain 1 life for each player." Haunt: when the
/// haunted creature dies, the same again.
#[test]
fn benediction_of_moons_gains_life_for_each_player_and_haunts() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[BENEDICTION_OF_MOONS, LIGHTNING_BOLT])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &BENEDICTION_OF_MOONS,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 22);
    let s = settle(&s);
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    let s = settle(&s);
    assert!(
        s.exile
            .iter()
            .any(|id| s.object(*id).unwrap().haunting == Some(bears))
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let s = settle(&s);
    assert_eq!(s.player(P0).life, 24);
}

/// Droning Bureaucrats: "{X}, {T}: Each creature with mana value X can't
/// attack or block this turn." X = 2: Grizzly Bears can't attack, Hill Giant
/// (mana value 4) can.
#[test]
fn droning_bureaucrats_stops_creatures_with_mana_value_x() {
    let s = Scenario::new()
        .battlefield(P0, &[DRONING_BUREAUCRATS, GRIZZLY_BEARS, HILL_GIANT])
        .mana(P0, ManaType::White, 2)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bureaucrats = bf(&s, P0, &DRONING_BUREAUCRATS);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P0, &HILL_GIANT);
    let i = ability_index(&s, bureaucrats, "can't attack or block");
    let s =
        resolve_top(&activate_x(&s, P0, bureaucrats, i, vec![], Payment::from_pool(), 2).unwrap());
    let s = to_declare_attackers(&s);
    assert!(try_declare_attack(&s, P0, &[bears], P1).is_err());
    assert!(try_declare_attack(&s, P0, &[giant], P1).is_ok());
}

/// Ghostway: "Exile each creature you control. Return those cards to the
/// battlefield under their owner's control at the beginning of the next end
/// step." Tokens don't return (ruling): the Bats are gone, the Belfry Spirit
/// returns and makes two new ones.
#[test]
fn ghostway_returns_cards_but_not_tokens() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[BELFRY_SPIRIT, GHOSTWAY])
        .mana(P0, ManaType::White, 8)
        .build();
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &BELFRY_SPIRIT,
        vec![],
        Payment::from_pool(),
    )));
    let old_bats = tokens(&s, P0);
    assert_eq!(old_bats.len(), 2);
    let s = resolve_top(&cast(&s, P0, &GHOSTWAY, vec![], Payment::from_pool()));
    assert!(s.battlefield.is_empty(), "everything of yours was exiled");
    let s = advance_until(&s, |s| s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    let s = settle(&s);
    assert!(s.find_on_battlefield(P0, &BELFRY_SPIRIT).is_some());
    let bats = tokens(&s, P0);
    assert_eq!(bats.len(), 2, "two new Bats from the Spirit entering again");
    assert!(bats.iter().all(|b| !old_bats.contains(b)));
}

/// Graven Dominator: "When this creature enters ... each other creature has
/// base power and toughness 1/1 until end of turn." A locked set: a
/// creature that arrives later keeps its size.
#[test]
fn graven_dominator_shrinks_the_other_creatures_present() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[GRAVEN_DOMINATOR, HILL_GIANT])
        .mana(P0, ManaType::White, 6)
        .mana(P0, ManaType::Red, 4)
        .build();
    let serra = bf(&s, P1, &SERRA_ANGEL);
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &GRAVEN_DOMINATOR,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!((s.power(serra), s.toughness(serra)), (Some(1), Some(1)));
    let dominator = bf(&s, P0, &GRAVEN_DOMINATOR);
    assert_eq!(
        (s.power(dominator), s.toughness(dominator)),
        (Some(4), Some(4))
    );
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &HILL_GIANT,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(s.power(bf(&s, P0, &HILL_GIANT)), Some(3));
}

/// Guardian's Magemark: "Flash. Enchant creature. Creatures you control that
/// are enchanted get +1/+1." Only your enchanted creatures.
#[test]
fn guardians_magemark_buffs_your_enchanted_creatures_only() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .attached(P1, &PACIFISM, P1, &GRIZZLY_BEARS)
        .hand(P0, &[GUARDIANS_MAGEMARK])
        .mana(P0, ManaType::White, 3)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &GUARDIANS_MAGEMARK,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(bears), Some(3));
    assert_eq!(s.power(bf(&s, P0, &SERRA_ANGEL)), Some(4), "not enchanted");
    assert_eq!(s.power(bf(&s, P1, &GRIZZLY_BEARS)), Some(2), "not yours");
}

/// Harrier Griffin: "Flying. At the beginning of your upkeep, tap target
/// creature."
#[test]
fn harrier_griffin_taps_a_creature_each_upkeep() {
    let s = Scenario::new()
        .battlefield(P0, &[HARRIER_GRIFFIN])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    assert!(s.has_keyword(bf(&s, P0, &HARRIER_GRIFFIN), Keyword::Flying));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    let s = settle(&s);
    assert!(s.object(bf(&s, P1, &GRIZZLY_BEARS)).unwrap().tapped);
}

/// Leyline of the Meek: "Creature tokens get +1/+1." Not nontoken creatures.
#[test]
fn leyline_of_the_meek_pumps_only_tokens() {
    let s = Scenario::new()
        .battlefield(P0, &[LEYLINE_OF_THE_MEEK, GRIZZLY_BEARS])
        .hand(P0, &[BELFRY_SPIRIT])
        .mana(P0, ManaType::White, 5)
        .build();
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &BELFRY_SPIRIT,
        vec![],
        Payment::from_pool(),
    )));
    let bat = tokens(&s, P0)[0];
    assert_eq!((s.power(bat), s.toughness(bat)), (Some(2), Some(2)));
    assert_eq!(s.power(bf(&s, P0, &GRIZZLY_BEARS)), Some(2));
    assert_eq!(s.power(bf(&s, P0, &BELFRY_SPIRIT)), Some(1));
}

/// Lionheart Maverick: "Vigilance. {4}{W}: This creature gets +1/+2 until
/// end of turn."
#[test]
fn lionheart_maverick_pumps_for_five() {
    let s = Scenario::new()
        .battlefield(P0, &[LIONHEART_MAVERICK])
        .mana(P0, ManaType::White, 5)
        .build();
    let maverick = bf(&s, P0, &LIONHEART_MAVERICK);
    assert!(s.has_keyword(maverick, Keyword::Vigilance));
    let i = ability_index(&s, maverick, "+1/+2");
    let s = resolve_top(&activate(&s, P0, maverick, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(
        (s.power(maverick), s.toughness(maverick)),
        (Some(2), Some(3))
    );
}

/// Martyred Rusalka: "{W}, Sacrifice a creature: Target creature can't
/// attack this turn."
#[test]
fn martyred_rusalka_sacrifices_a_creature_to_stop_an_attack() {
    let s = Scenario::new()
        .battlefield(P0, &[MARTYRED_RUSALKA, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .active_player(P1)
        .mana(P0, ManaType::White, 1)
        .step(Step::BeginningOfCombat)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let rusalka = bf(&s, P0, &MARTYRED_RUSALKA);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let i = ability_index(&s, rusalka, "can't attack");
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(
        &activate(
            &s,
            P0,
            rusalka,
            i,
            vec![Target::Object(giant)],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(bears)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    assert!(try_declare_attack(&s, P1, &[giant], P0).is_err());
}

/// Order of the Stars: "Defender. As this creature enters, choose a color.
/// This creature has protection from the chosen color."
#[test]
fn order_of_the_stars_has_protection_from_the_chosen_color() {
    let s = Scenario::new()
        .hand(P0, &[ORDER_OF_THE_STARS])
        .hand(P1, &[SHOCK])
        .mana(P0, ManaType::White, 1)
        .mana(P1, ManaType::Red, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ORDER_OF_THE_STARS,
        vec![],
        Payment::from_pool(),
    ));
    let red = Color::ALL.iter().position(|c| *c == Color::Red).unwrap();
    let s = option(&s, P0, red);
    let order = bf(&s, P0, &ORDER_OF_THE_STARS);
    assert!(s.has_keyword(order, Keyword::Defender));
    assert!(
        try_cast(
            &p1(&s),
            P1,
            &SHOCK,
            vec![Target::Object(order)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Shadow Lance: "Enchanted creature has first strike. {1}{B}: Enchanted
/// creature gets +2/+2 until end of turn."
#[test]
fn shadow_lance_grants_first_strike_and_pumps() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[SHADOW_LANCE])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHADOW_LANCE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.has_keyword(bears, Keyword::FirstStrike));
    let lance = bf(&s, P0, &SHADOW_LANCE);
    let i = ability_index(&s, lance, "+2/+2");
    let s = resolve_top(&activate(&s, P0, lance, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(4), Some(4)));
}

/// Shrieking Grotesque: "Flying. When this creature enters, if {B} was spent
/// to cast it, target player discards a card."
#[test]
fn shrieking_grotesque_discards_only_with_black_mana() {
    let s = Scenario::new()
        .hand(P0, &[SHRIEKING_GROTESQUE])
        .hand(P1, &[SHOCK])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHRIEKING_GROTESQUE,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = settle(&s);
    assert!(s.find_in_graveyard(P1, &SHOCK).is_some());

    let s = Scenario::new()
        .hand(P0, &[SHRIEKING_GROTESQUE])
        .hand(P1, &[SHOCK])
        .mana(P0, ManaType::White, 3)
        .build();
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &SHRIEKING_GROTESQUE,
        vec![],
        Payment::from_pool(),
    )));
    assert!(s.pending.is_none(), "no trigger without black mana");
    assert!(s.find_in_hand(P1, &SHOCK).is_some());
    assert!(s.has_keyword(bf(&s, P0, &SHRIEKING_GROTESQUE), Keyword::Flying));
}

/// Sinstriker's Will: "Enchanted creature has '{T}: This creature deals damage
/// equal to its power to target attacking or blocking creature.'"
#[test]
fn sinstrikers_will_lets_the_creature_shoot_an_attacker() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SERRA_ANGEL])
        .battlefield(P1, &[HILL_GIANT])
        .attached(P0, &SINSTRIKERS_WILL, P0, &SERRA_ANGEL)
        .build();
    let serra = bf(&s, P0, &SERRA_ANGEL);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = attack(&s, P1, &[giant], P0);
    let s = act(&s, GameAction::pass(P1));
    let i = ability_index(&s, serra, "deals damage equal to its power");
    assert!(
        activate(
            &s,
            P0,
            serra,
            i,
            vec![Target::Object(serra)],
            Payment::default()
        )
        .is_err(),
        "only an attacking or blocking creature"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            serra,
            i,
            vec![Target::Object(giant)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(
        s.find_in_graveyard(P1, &HILL_GIANT).is_some(),
        "4 damage kills the Giant"
    );
}

/// Skyrider Trainee: "This creature has flying as long as it's enchanted."
#[test]
fn skyrider_trainee_flies_only_while_enchanted() {
    let s = Scenario::new().battlefield(P0, &[SKYRIDER_TRAINEE]).build();
    assert!(!s.has_keyword(bf(&s, P0, &SKYRIDER_TRAINEE), Keyword::Flying));
    let s = Scenario::new()
        .battlefield(P0, &[SKYRIDER_TRAINEE])
        .attached(P1, &PACIFISM, P0, &SKYRIDER_TRAINEE)
        .build();
    assert!(s.has_keyword(bf(&s, P0, &SKYRIDER_TRAINEE), Keyword::Flying));
}

/// Spelltithe Enforcer: "Whenever an opponent casts a spell, that player
/// sacrifices a permanent of their choice unless they pay {1}." Paying, and
/// not paying (the caster sacrifices, not you).
#[test]
fn spelltithe_enforcer_taxes_opponents_spells() {
    let build = || {
        Scenario::new()
            .battlefield(P0, &[SPELLTITHE_ENFORCER])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .hand(P1, &[SHOCK])
            .mana(P1, ManaType::Red, 1)
            .mana(P1, ManaType::Green, 1)
            .build()
    };
    let s = p1(&build());
    let s = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    assert!(!s.stack.is_empty());
    let s = settle(&s);
    let s = if matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::PayCost { .. },
            ..
        })
    ) {
        pay(&s, P1, Some(Payment::from_pool()))
    } else {
        panic!("expected the payment choice, got {:?}", s.pending)
    };
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some(), "paid");

    let s = p1(&build());
    let s = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let s = settle(&s);
    let s = pay(&s, P1, None);
    let s = settle(&s);
    assert!(
        s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none(),
        "sacrificed"
    );
    assert!(s.find_on_battlefield(P0, &SPELLTITHE_ENFORCER).is_some());
}

/// Storm Herd: "Create X 1/1 white Pegasus creature tokens with flying,
/// where X is your life total."
#[test]
fn storm_herd_makes_pegasi_equal_to_life() {
    let s = Scenario::new()
        .life(P0, 4)
        .hand(P0, &[STORM_HERD])
        .mana(P0, ManaType::White, 10)
        .build();
    let s = resolve_top(&cast(&s, P0, &STORM_HERD, vec![], Payment::from_pool()));
    let pegasi = tokens(&s, P0);
    assert_eq!(pegasi.len(), 4);
    assert!(s.has_keyword(pegasi[0], Keyword::Flying));
    assert_eq!(
        (s.power(pegasi[0]), s.toughness(pegasi[0])),
        (Some(1), Some(1))
    );
}

/// To Arms!: "Untap all creatures you control. Draw a card."
#[test]
fn to_arms_untaps_your_creatures_and_draws() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[GRIZZLY_BEARS])
        .battlefield_tapped(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[TO_ARMS])
        .library(P0, &[PLAINS])
        .mana(P0, ManaType::White, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &TO_ARMS, vec![], Payment::from_pool()));
    assert!(!s.object(bf(&s, P0, &GRIZZLY_BEARS)).unwrap().tapped);
    assert!(s.object(bf(&s, P1, &GRIZZLY_BEARS)).unwrap().tapped);
    assert!(s.find_in_hand(P0, &PLAINS).is_some());
}

/// Withstand: "Prevent the next 3 damage that would be dealt to any target
/// this turn. Draw a card." (the card is drawn on resolution)
#[test]
fn withstand_prevents_three_and_draws() {
    let s = Scenario::new()
        .hand(P0, &[WITHSTAND, LIGHTNING_BOLT, LIGHTNING_BOLT])
        .library(P0, &[PLAINS])
        .mana(P0, ManaType::White, 3)
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &WITHSTAND,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P0, &PLAINS).is_some());
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 20, "3 prevented");
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 17, "the shield is used up");
}

/// Benediction of Moons: "You gain 1 life for each player" is one life gain
/// of 2, so a "whenever you gain life" trigger (Ajani's Pridemate) fires
/// once.
#[test]
fn benediction_of_moons_is_a_single_life_gain() {
    let s = Scenario::new()
        .battlefield(P0, &[AJANIS_PRIDEMATE])
        .hand(P0, &[BENEDICTION_OF_MOONS])
        .mana(P0, ManaType::White, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BENEDICTION_OF_MOONS,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 22);
    let triggers = s
        .stack
        .iter()
        .filter(|e| format!("{e:?}").contains("Ajani"))
        .count();
    assert_eq!(triggers, 1, "one gain, one trigger");
}

/// Droning Bureaucrats ruling: it affects creatures with mana value X that
/// arrive after it resolved. X = 3: an Ambush Wolf flashed in afterwards
/// can't block, while a mana value 4 Hill Giant could.
#[test]
fn droning_bureaucrats_covers_creatures_that_arrive_later() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .battlefield(P0, &[DRONING_BUREAUCRATS])
        .hand(P0, &[AMBUSH_WOLF])
        .mana(P0, ManaType::White, 3)
        .mana(P0, ManaType::Green, 3)
        .build();
    let bureaucrats = bf(&s, P0, &DRONING_BUREAUCRATS);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = attack(&s, P1, &[bears], P0);
    let s = act(&s, GameAction::pass(P1));
    let i = ability_index(&s, bureaucrats, "can't attack or block");
    let s = resolve_top(
        &activate_x(
            &s,
            P0,
            bureaucrats,
            i,
            vec![],
            Payment {
                additional: vec![],
                ..Payment::from_pool()
            },
            3,
        )
        .unwrap(),
    );
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&cast(&s, P0, &AMBUSH_WOLF, vec![], Payment::from_pool()));
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Unchosen])
    } else {
        s
    };
    let s = settle(&s);
    let wolf = bf(&s, P0, &AMBUSH_WOLF);
    let s = to_declare_blockers(&s);
    assert!(try_declare_blocks(&s, P0, &[(wolf, bears)]).is_err());
}
