//! Behaviour tests for the white Alliances (ALL) cards: each test puts the
//! card in a position and checks it does what its oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

#[test]
fn royal_herbalist_exiles_the_top_card() {
    let s = Scenario::new()
        .battlefield(P0, &[ROYAL_HERBALIST])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let herbalist = s.find_on_battlefield(P0, &ROYAL_HERBALIST).unwrap();
    let s = activate(&s, P0, herbalist, 0, vec![], Payment::from_pool()).unwrap();
    assert_eq!(exiled_owned_by(&s, P0).len(), 1);
    // No card left to exile.
    assert!(activate(&s, P0, herbalist, 0, vec![], Payment::from_pool()).is_err());
    assert_eq!(resolve_top(&s).player(P0).life, 21);
}

#[test]
fn seasoned_tactician_prevents_the_next_damage_of_a_source() {
    let s = Scenario::new()
        .battlefield(P0, &[SEASONED_TACTICIAN])
        .battlefield(P1, &[PRODIGAL_SORCERER])
        .unknown_library(P0, 4)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let tactician = s.find_on_battlefield(P0, &SEASONED_TACTICIAN).unwrap();
    let tim = s.find_on_battlefield(P1, &PRODIGAL_SORCERER).unwrap();
    let s = activate(&s, P0, tactician, 0, vec![], Payment::from_pool()).unwrap();
    assert!(s.player(P0).library.is_empty());
    let s = choose(&resolve_top(&s), P0, vec![tim]);
    let s = act(&s, GameAction::pass(P0));
    let s = activate(&s, P1, tim, 0, vec![Target::Player(P0)], Payment::default()).unwrap();
    assert_eq!(resolve_top(&s).player(P0).life, 20);
}

#[test]
fn martyrdom_redirects_one_damage_at_a_time_for_its_caster_only() {
    let s = Scenario::new()
        .battlefield(P0, &[HILL_GIANT])
        .hand(P0, &[MARTYRDOM, SHOCK, HARMLESS_OFFERING])
        .mana(P0, ManaType::White, 3)
        .mana(P0, ManaType::Red, 4)
        .build();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let s = cast(
        &s,
        P0,
        &MARTYRDOM,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let i = ability_index(&s, giant, "next 1 damage");
    let protect =
        |s: &GameState, p| activate(s, p, giant, i, vec![Target::Player(P1)], Payment::default());
    // "Only you may activate": not whoever controls the creature.
    let given = give_away(&s, P0, giant);
    assert!(protect(&given, P0).is_ok());
    let passed = act(&given, GameAction::pass(P0));
    assert!(protect(&passed, P1).is_err());
    let s = resolve_top(&protect(&s, P0).unwrap());
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.object(giant).unwrap().damage, 1);
}

/// Martyrdom resolved on a Hill Giant: the Giant and the ability it has.
fn martyr(extra: Scenario) -> (GameState, ObjectId, usize) {
    let s = extra
        .battlefield(P0, &[HILL_GIANT])
        .hand(P0, &[MARTYRDOM, SHOCK])
        .mana(P0, ManaType::White, 3)
        .mana(P0, ManaType::Red, 4)
        .build();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MARTYRDOM,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    let i = ability_index(&s, giant, "next 1 damage");
    (s, giant, i)
}

#[test]
fn martyrdom_does_nothing_once_the_creature_isnt_one() {
    let (s, giant, i) = martyr(Scenario::new().battlefield(P1, &[GRIZZLY_BEARS]));
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let protect = |s: &GameState| {
        resolve_top(
            &activate(
                s,
                P0,
                giant,
                i,
                vec![Target::Object(bears)],
                Payment::default(),
            )
            .unwrap(),
        )
    };
    let shock = |s: &GameState| {
        resolve_top(&cast(
            s,
            P0,
            &SHOCK,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        ))
    };
    // Twice: both damage.
    let two = shock(&protect(&protect(&s)));
    assert_eq!(two.object(bears).unwrap().damage, 0);
    assert_eq!(two.object(giant).unwrap().damage, 2);
    // The Giant no longer a creature: nothing is redirected
    // (rule 614.9).
    let mut rock = protect(&s);
    rock.object_mut(giant).unwrap().card = std::sync::Arc::new(CardDefinition::artifact(
        OracleId::new("test-rock"),
        "Rock",
        "{1}",
    ));
    assert!(
        shock(&rock)
            .find_on_battlefield(P1, &GRIZZLY_BEARS)
            .is_none()
    );
}

/// Errand of Duty's Knight.
#[test]
fn errand_of_duty_makes_a_banding_knight() {
    let s = Scenario::new()
        .hand(P0, &[ERRAND_OF_DUTY])
        .mana(P0, ManaType::White, 2)
        .build();
    let s = play(&s, P0, &ERRAND_OF_DUTY, vec![]);
    let knight = s.permanents().find(|o| o.card.is_token).unwrap().id;
    assert_eq!(pt(&s, knight), (1, 1));
    assert!(s.has_keyword(knight, Keyword::Banding));
    let c = s.characteristics(knight).unwrap();
    assert_eq!(c.colors, [Color::White]);
    assert_eq!(c.subtypes, ["Knight"]);
}

/// `player`'s permanent of this card.
fn on(s: &GameState, player: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(player, card)
        .unwrap_or_else(|| panic!("{card} isn't {player}'s"))
}

/// Activates the ability with this text, paying from the pool.
fn activated(
    s: &GameState,
    player: PlayerId,
    source: ObjectId,
    text: &str,
    targets: &[ObjectId],
    additional: Vec<AdditionalCost>,
) -> Result<GameState, InvalidAction> {
    let payment = Payment {
        additional,
        ..Payment::from_pool()
    };
    let targets = targets.iter().map(|t| Target::Object(*t)).collect();
    activate(
        s,
        player,
        source,
        ability_index(s, source, text),
        targets,
        payment,
    )
}

fn size(s: &GameState, id: ObjectId) -> (i32, i32) {
    (s.power(id).unwrap(), s.toughness(id).unwrap())
}

/// Casting it for this card, exiled from your hand.
fn pitch(s: &GameState, card: &OracleId) -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Printed),
        additional: vec![AdditionalCost::Exile(s.find_in_hand(P0, card).unwrap())],
        ..Payment::default()
    }
}

/// Leaves the cards being put on a library in the order they're offered.
fn in_order(s: &GameState) -> GameState {
    match &s.pending {
        Some(Decision::EffectChoice {
            player,
            choice: EffectChoice::OrderCards { cards, .. },
        }) => choose(s, *player, cards.clone()),
        other => panic!("expected an order to choose, got {other:?}"),
    }
}

/// Ivory Gargoyle returns at the next end step, and its last controller
/// skips their next draw step.
#[test]
fn ivory_gargoyle_returns_for_a_draw_step() {
    let s = Scenario::new()
        .battlefield(P0, &[IVORY_GARGOYLE])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .build();
    let at = vec![Target::Object(on(&s, P0, &IVORY_GARGOYLE))];
    let s = resolve_top(&cast(&s, P0, &SHOCK, at, Payment::from_pool()));
    let s = resolve_top(&s);
    let s = through_end_step(&s);
    on(&s, P0, &IVORY_GARGOYLE);
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain
    });
    assert!(s.player(P0).hand.is_empty());
    let s = advance_until(&s, |s| {
        s.turn.number == 5 && s.turn.step == Step::PrecombatMain
    });
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Juniper Order Advocate helps green creatures while it's untapped.
#[test]
fn juniper_order_advocate_works_untapped() {
    for (tapped, is) in [(false, (3, 3)), (true, (2, 2))] {
        let s = Scenario::new().battlefield(P0, &[GRIZZLY_BEARS]);
        let s = match tapped {
            true => s.battlefield_tapped(P0, &[JUNIPER_ORDER_ADVOCATE]),
            false => s.battlefield(P0, &[JUNIPER_ORDER_ADVOCATE]),
        }
        .build();
        assert_eq!(size(&s, on(&s, P0, &GRIZZLY_BEARS)), is);
    }
}

/// Kjeldoran Home Guard: a -0/-1 counter and a Deserter after each combat
/// it fought in.
#[test]
fn kjeldoran_home_guard_deserts() {
    let s = Scenario::new()
        .battlefield(P0, &[KJELDORAN_HOME_GUARD, GRIZZLY_BEARS])
        .step(Step::DeclareAttackers)
        .build();
    let (guard, bears) = (
        on(&s, P0, &KJELDORAN_HOME_GUARD),
        on(&s, P0, &GRIZZLY_BEARS),
    );
    for (attacker, deserters, toughness) in [(guard, 1, 5), (bears, 0, 6)] {
        let s = attack(&s, P0, &[attacker], P1);
        let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
        let deserter = s.find_on_battlefield_named(P0, "Deserter Token");
        assert_eq!(deserter.is_some(), deserters == 1);
        assert_eq!(size(&s, guard), (1, toughness));
    }
}

/// Kjeldoran Pride moves to another creature, not the same one.
#[test]
fn kjeldoran_pride_moves() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .attached(P0, &KJELDORAN_PRIDE, P0, &GRIZZLY_BEARS)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let (bears, giant) = (on(&s, P0, &GRIZZLY_BEARS), on(&s, P0, &HILL_GIANT));
    let pride = on(&s, P0, &KJELDORAN_PRIDE);
    let to = |id| activated(&s, P0, pride, "Attach", &[id], vec![]);
    assert!(to(bears).is_err());
    let s = resolve_top(&to(giant).unwrap());
    assert_eq!((size(&s, bears), size(&s, giant)), ((2, 2), (4, 5)));
}

/// Reinforcements: up to three creature cards on top, in your order.
#[test]
fn reinforcements_line_up() {
    let s = Scenario::new()
        .graveyard(P0, &[HILL_GIANT, GRIZZLY_BEARS, FOREST])
        .unknown_library(P0, 2)
        .hand(P0, &[REINFORCEMENTS])
        .mana(P0, ManaType::White, 1)
        .build();
    let id = |c: &OracleId| s.find_in_graveyard(P0, c).unwrap();
    let forest = vec![Target::Object(id(&FOREST))];
    assert!(try_cast(&s, P0, &REINFORCEMENTS, forest, Payment::from_pool()).is_err());
    let at = [&HILL_GIANT, &GRIZZLY_BEARS].map(|c| Target::Object(id(c)));
    let s = resolve_top(&cast(
        &s,
        P0,
        &REINFORCEMENTS,
        at.to_vec(),
        Payment::from_pool(),
    ));
    assert!(matches!(&s.pending, Some(d) if d.player() == P0));
    assert_eq!(in_order(&s).player(P0).library.len(), 4);
}

/// Royal Decree: 1 damage for each Swamp, Mountain, black or red permanent
/// tapped, once even for a black creature that's also red.
#[test]
fn royal_decree_punishes_black_and_red() {
    let s = Scenario::new()
        .battlefield(P0, &[ROYAL_DECREE])
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS, MOUNTAIN, FOREST])
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .build();
    let [giant, bears] = [&HILL_GIANT, &GRIZZLY_BEARS].map(|c| on(&s, P1, c));
    let s = attack(&s, P1, &[giant, bears], P0);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 19);
    let tapped = |s: &GameState, c: &OracleId| {
        activate(s, P1, on(s, P1, c), 0, vec![], Payment::default()).unwrap()
    };
    assert!(tapped(&s, &FOREST).stack.is_empty());
    assert_eq!(resolve_top(&tapped(&s, &MOUNTAIN)).player(P1).life, 18);
}

/// Scars of the Veteran, for a white card: up to 7 damage prevented, and a
/// +0/+1 counter for each at the end step.
#[test]
fn scars_of_the_veteran_harden_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[HILL_GIANT])
        .hand(
            P0,
            &[SCARS_OF_THE_VETERAN, SAVANNAH_LIONS, SHOCK, LIGHTNING_BOLT],
        )
        .mana(P0, ManaType::Red, 2)
        .build();
    let giant = on(&s, P0, &HILL_GIANT);
    let at = vec![Target::Object(giant)];
    let pitching = |card: &OracleId| pitch(&s, card);
    assert!(try_cast(&s, P0, &SCARS_OF_THE_VETERAN, at.clone(), pitching(&SHOCK)).is_err());
    let s = resolve_top(&cast(
        &s,
        P0,
        &SCARS_OF_THE_VETERAN,
        at.clone(),
        pitching(&SAVANNAH_LIONS),
    ));
    let one = || Payment::from_pool().with_pool(vec![0]);
    let s = resolve_top(&cast(&s, P0, &SHOCK, at.clone(), one()));
    let s = resolve_top(&cast(&s, P0, &LIGHTNING_BOLT, at, one()));
    assert_eq!(s.object(giant).unwrap().damage, 0);
    let s = through_end_step(&s);
    assert_eq!(size(&s, giant), (3, 8));
}

/// Sustaining Spirit: damage can't take you below 1 life; losing life can.
#[test]
fn sustaining_spirit_keeps_one_life() {
    let s = Scenario::new()
        .battlefield(P0, &[SUSTAINING_SPIRIT])
        .life(P0, 2)
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let at = vec![Target::Player(P0)];
    let s = resolve_top(&cast(&s, P0, &LIGHTNING_BOLT, at, Payment::from_pool()));
    assert_eq!(s.player(P0).life, 1);
}

/// Sworn Defender mirrors the creature it's fighting, as it is on
/// resolution.
#[test]
fn sworn_defender_matches_its_foe() {
    let s = Scenario::new()
        .battlefield(P0, &[AIR_ELEMENTAL, HILL_GIANT])
        .battlefield(P1, &[SWORN_DEFENDER, FOREST])
        .step(Step::DeclareAttackers)
        .build();
    let defender = on(&s, P1, &SWORN_DEFENDER);
    let (air, giant) = (on(&s, P0, &AIR_ELEMENTAL), on(&s, P0, &HILL_GIANT));
    let s = to_declare_blockers(&attack(&s, P0, &[air, giant], P1));
    let s = act(&block(&s, P1, defender, giant), GameAction::pass(P0));
    let i = ability_index(&s, defender, "power becomes");
    let forest = Payment::tap(&[on(&s, P1, &FOREST)]);
    let at = |id| {
        activate(
            &s,
            P1,
            defender,
            i,
            vec![Target::Object(id)],
            forest.clone(),
        )
    };
    assert!(at(air).is_err());
    assert_eq!(size(&resolve_top(&at(giant).unwrap()), defender), (2, 4));
}

/// Unlikely Alliance: no creature in combat.
#[test]
fn unlikely_alliance_helps_bystanders() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[UNLIKELY_ALLIANCE, HILL_GIANT, GRIZZLY_BEARS, PLAINS, PLAINS],
        )
        .step(Step::DeclareAttackers)
        .build();
    let (giant, bears) = (on(&s, P0, &HILL_GIANT), on(&s, P0, &GRIZZLY_BEARS));
    let alliance = on(&s, P0, &UNLIKELY_ALLIANCE);
    let s = attack(&s, P0, &[giant], P1);
    let plains = Payment::tap(&s.find_all_on_battlefield(P0, &PLAINS));
    let at = |id| {
        activate(
            &s,
            P0,
            alliance,
            0,
            vec![Target::Object(id)],
            plains.clone(),
        )
    };
    assert!(at(giant).is_err());
    assert_eq!(size(&resolve_top(&at(bears).unwrap()), bears), (2, 4));
}
