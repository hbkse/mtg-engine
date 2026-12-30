//! Alliances (ALL): green cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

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

/// The next upkeep, with something on the stack or a target to choose.
fn next_upkeep(s: &GameState) -> GameState {
    let turn = s.turn.number;
    advance_until(s, |s| {
        s.turn.number > turn
            && s.turn.step == Step::Upkeep
            && (s.pending.is_some() || !s.stack.is_empty())
    })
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

/// Bounty of the Hunt: three +1/+1 counters spread, each gone at cleanup;
/// what's no longer a legal target gets none.
#[test]
fn bounty_of_the_hunt_lasts_a_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .hand(P0, &[BOUNTY_OF_THE_HUNT, TRAILBLAZER])
        .hand(P1, &[SWORDS_TO_PLOWSHARES])
        .mana(P1, ManaType::White, 1)
        .build();
    let (bears, giant) = (on(&s, P0, &GRIZZLY_BEARS), on(&s, P0, &HILL_GIANT));
    let at = [bears, bears, giant].map(Target::Object).to_vec();
    let s = cast(&s, P0, &BOUNTY_OF_THE_HUNT, at, pitch(&s, &TRAILBLAZER));
    let both = resolve_top(&s);
    assert_eq!((size(&both, bears), size(&both, giant)), ((4, 4), (4, 4)));
    let later = advance_until(&both, |s| s.turn.number == 2);
    assert_eq!((size(&later, bears), size(&later, giant)), ((2, 2), (3, 3)));
    let s = act(&s, GameAction::pass(P0));
    let at = vec![Target::Object(giant)];
    let s = resolve_top(&cast(
        &s,
        P1,
        &SWORDS_TO_PLOWSHARES,
        at,
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(size(&s, bears), (4, 4));
    let s = advance_until(&s, |s| s.turn.number == 2);
    assert_eq!(size(&s, bears), (2, 2));
}

/// Elvish Spirit Guide gives {G} from the hand.
#[test]
fn elvish_spirit_guide_guides_from_the_hand() {
    let s = Scenario::new().hand(P0, &[ELVISH_SPIRIT_GUIDE]).build();
    let guide = s.find_in_hand(P0, &ELVISH_SPIRIT_GUIDE).unwrap();
    let i = s
        .abilities_of(guide)
        .iter()
        .position(|a| matches!(a, Ability::Activated(_)))
        .unwrap();
    let s = activate(&s, P0, guide, i, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 1);
    exiled(&s, &ELVISH_SPIRIT_GUIDE);
}

/// Fyndhorn Druid: 4 life if it was blocked the turn it dies.
#[test]
fn fyndhorn_druid_rewards_a_blocked_death() {
    for blocked in [true, false] {
        let s = Scenario::new()
            .battlefield(P0, &[FYNDHORN_DRUID])
            .battlefield(P1, &[HILL_GIANT])
            .hand(P1, &[SHOCK])
            .mana(P1, ManaType::Red, 1)
            .active_player(P0)
            .step(Step::DeclareAttackers)
            .build();
        let (druid, giant) = (on(&s, P0, &FYNDHORN_DRUID), on(&s, P1, &HILL_GIANT));
        let s = if blocked {
            let s = to_declare_blockers(&attack(&s, P0, &[druid], P1));
            advance_until(&block(&s, P1, giant, druid), |s| s.object(druid).is_none())
        } else {
            let s = act(&attack(&s, P0, &[druid], P1), GameAction::pass(P0));
            let at = vec![Target::Object(druid)];
            let s = Scenario::new().mana(P1, ManaType::Red, 1).add_to(&s);
            resolve_top(&cast(&s, P1, &SHOCK, at, Payment::from_pool()))
        };
        assert_eq!(!s.stack.is_empty(), blocked);
        let s = if blocked { resolve_top(&s) } else { s };
        assert_eq!(s.player(P0).life, if blocked { 24 } else { 20 });
    }
}

/// Gargantuan Gorilla: a Forest, a snow one for trample, or it goes and
/// hurts you; it trades its power for the other creature's.
#[test]
fn gargantuan_gorilla_eats_forests() {
    let s = Scenario::new()
        .battlefield(P0, &[GARGANTUAN_GORILLA, FOREST, SNOW_COVERED_FOREST])
        .battlefield(P1, &[HILL_GIANT])
        .unknown_library(P0, 5)
        .active_player(P1)
        .step(Step::PostcombatMain)
        .build();
    let (gorilla, giant) = (on(&s, P0, &GARGANTUAN_GORILLA), on(&s, P1, &HILL_GIANT));
    let s = resolve_top(&next_upkeep(&s));
    for (forest, tramples) in [(FOREST, false), (SNOW_COVERED_FOREST, true)] {
        let s = choose(&s, P0, vec![on(&s, P0, &forest)]);
        assert!(s.object(on(&s, P0, &GARGANTUAN_GORILLA)).is_some());
        assert!(s.find_on_battlefield(P0, &forest).is_none());
        assert_eq!(s.has_keyword(gorilla, Keyword::Trample), tramples);
        let at = vec![Target::Object(giant)];
        let i = ability_index(&s, gorilla, "equal to its power");
        let s = resolve_top(&activate(&s, P0, gorilla, i, at, Payment::default()).unwrap());
        assert!(s.object(giant).is_none());
        assert_eq!(s.object(gorilla).unwrap().damage, 3);
    }
    let s = choose(&s, P0, vec![]);
    assert!(s.object(gorilla).is_none() && s.player(P0).life == 13);
}

/// Gift of the Woods: +0/+3 and 1 life for a block, given or taken.
#[test]
fn gift_of_the_woods_helps_in_a_fight() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .attached(P0, &GIFT_OF_THE_WOODS, P0, &GRIZZLY_BEARS)
        .step(Step::DeclareAttackers)
        .build();
    let (bears, giant) = (on(&s, P0, &GRIZZLY_BEARS), on(&s, P1, &HILL_GIANT));
    let s = to_declare_blockers(&attack(&s, P0, &[bears], P1));
    let s = resolve_top(&block(&s, P1, giant, bears));
    assert_eq!((size(&s, bears), s.player(P0).life), ((2, 5), 21));
}

/// Gorilla Berserkers: three blockers or none, and +2/+2 for each past the
/// first.
#[test]
fn gorilla_berserkers_need_three_blockers() {
    let s = Scenario::new()
        .battlefield(P0, &[GORILLA_BERSERKERS])
        .battlefield(P1, &[WALL_OF_STONE, WALL_OF_STONE, WALL_OF_STONE])
        .step(Step::DeclareAttackers)
        .build();
    let ape = on(&s, P0, &GORILLA_BERSERKERS);
    let walls = s.find_all_on_battlefield(P1, &WALL_OF_STONE);
    let s = to_declare_blockers(&attack(&s, P0, &[ape], P1));
    let blocks: Vec<_> = walls.iter().map(|w| (*w, ape)).collect();
    assert!(try_declare_blocks(&s, P1, &blocks[..2]).is_err());
    let s = resolve_top(&try_declare_blocks(&s, P1, &blocks).unwrap());
    assert_eq!(size(&s, ape), (6, 7));
}

/// Nature's Chosen: untaps its creature once in your turn, and a white one
/// may tap to untap something else, once a turn.
#[test]
fn natures_chosen_untaps() {
    for (host, white) in [(SAVANNAH_LIONS, true), (GRIZZLY_BEARS, false)] {
        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(&host))
            .battlefield_tapped(P0, &[FOREST, HILL_GIANT])
            .attached(P0, &NATURES_CHOSEN, P0, &host)
            .build();
        let (host, chosen) = (on(&s, P0, &host), on(&s, P0, &NATURES_CHOSEN));
        let forest = on(&s, P0, &FOREST);
        let tap = |s: &GameState, id| {
            let payment = Payment {
                additional: vec![AdditionalCost::Tap(vec![host])],
                ..Payment::default()
            };
            let i = ability_index(s, chosen, "Untap target");
            activate(s, P0, chosen, i, vec![Target::Object(id)], payment)
        };
        let s2 = tap(&s, forest);
        assert_eq!(s2.is_ok(), white);
        let Ok(s) = s2 else { continue };
        let s = resolve_top(&s);
        assert!(!s.object(forest).unwrap().tapped && s.object(host).unwrap().tapped);
        let wake = |s: &GameState| activated(s, P0, chosen, "Untap enchanted", &[], vec![]);
        let s = resolve_top(&wake(&s).unwrap());
        assert!(!s.object(host).unwrap().tapped);
        assert!(wake(&s).is_err());
        assert!(tap(&s, on(&s, P0, &HILL_GIANT)).is_err(), "once each turn");
    }
}

/// Nature's Wrath: whoever puts an Island or blue permanent onto the
/// battlefield sacrifices one, that one perhaps.
#[test]
fn natures_wrath_strikes_blue_and_black() {
    let s = Scenario::new()
        .battlefield(P1, &[NATURES_WRATH])
        .battlefield(P0, &[AIR_ELEMENTAL, SWAMP])
        .hand(P0, &[ISLAND, FOREST])
        .build();
    assert!(play_land(&s, P0, &FOREST).stack.is_empty());
    let s = resolve_top(&play_land(&s, P0, &ISLAND));
    let swamp = GameAction::ChooseObjects {
        player: P0,
        objects: vec![on(&s, P0, &SWAMP)],
    };
    assert!(apply(&s, swamp, &ApplyFlags::NONE).is_err());
    let s = choose(&s, P0, vec![on(&s, P0, &AIR_ELEMENTAL)]);
    on(&s, P0, &ISLAND);
    assert!(s.find_in_graveyard(P0, &AIR_ELEMENTAL).is_some());
}

/// Splintering Wind: 1 damage and a flying Splinter, which stings you and
/// your creatures as it goes.
#[test]
fn splintering_wind_stings_on_the_way_out() {
    let s = Scenario::new()
        .battlefield(P0, &[SPLINTERING_WIND, HILL_GIANT])
        .battlefield(P1, &[SAVANNAH_LIONS, WALL_OF_STONE])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Green, 3)
        .mana(P0, ManaType::Red, 1)
        .build();
    let wind = on(&s, P0, &SPLINTERING_WIND);
    let lions = on(&s, P1, &SAVANNAH_LIONS);
    let three = Payment::from_pool().with_pool(vec![0, 1, 2]);
    let s = resolve_top(&activate(&s, P0, wind, 0, vec![Target::Object(lions)], three).unwrap());
    assert!(s.object(lions).is_none());
    let splinter = s.find_on_battlefield_named(P0, "Splinter Token").unwrap();
    assert!(s.has_keyword(splinter, Keyword::Flying));
    let at = vec![Target::Object(splinter)];
    let s = resolve_top(&cast(&s, P0, &SHOCK, at, Payment::from_pool()));
    let s = resolve_top(&s);
    let damage = |p, c: &OracleId| s.object(on(&s, p, c)).unwrap().damage;
    assert_eq!((s.player(P0).life, s.player(P1).life), (19, 20));
    assert_eq!(
        (damage(P0, &HILL_GIANT), damage(P1, &WALL_OF_STONE)),
        (1, 0)
    );
}

/// Taste of Paradise: 3 life, and 3 more for each {1}{G}.
#[test]
fn taste_of_paradise_multiplies() {
    let s = Scenario::new()
        .hand(P0, &[TASTE_OF_PARADISE])
        .mana(P0, ManaType::Green, 8)
        .build();
    let payment = Payment {
        additional: vec![AdditionalCost::Repeatable {
            instance: 0,
            times: 2,
        }],
        ..Payment::from_pool()
    };
    let s = resolve_top(&cast(&s, P0, &TASTE_OF_PARADISE, vec![], payment));
    assert_eq!((s.player(P0).life, s.player(P0).mana_pool.total()), (29, 0));
}

/// Tornado: 3 life for each velocity counter, once a turn.
#[test]
fn tornado_speeds_up() {
    let s = Scenario::new()
        .battlefield(P0, &[TORNADO])
        .battlefield(P1, &[FOREST, HILL_GIANT])
        .mana(P0, ManaType::Green, 3)
        .build();
    let tornado = on(&s, P0, &TORNADO);
    let hit =
        |s: &GameState, c: &OracleId| activated(s, P0, tornado, "Destroy", &[on(s, P1, c)], vec![]);
    let s2 = resolve_top(&hit(&s, &FOREST).unwrap());
    assert_eq!(s2.player(P0).life, 20);
    let again = Scenario::new().mana(P0, ManaType::Green, 3).add_to(&s2);
    assert!(hit(&again, &HILL_GIANT).is_err());
    let mut s = s;
    let velocity = CounterKind::Named("velocity".into());
    s.object_mut(tornado).unwrap().counters.insert(velocity, 2);
    assert_eq!(hit(&s, &FOREST).unwrap().player(P0).life, 14);
}

/// Undergrowth: no combat damage, or none but from red creatures for
/// {2}{R} more.
#[test]
fn undergrowth_lets_red_through_for_a_price() {
    for (paid, life) in [(false, 20), (true, 17)] {
        let s = Scenario::new()
            .battlefield(P0, &[HILL_GIANT, GRIZZLY_BEARS])
            .hand(P0, &[UNDERGROWTH])
            .mana(P0, ManaType::Green, 1)
            .mana(P0, ManaType::Red, 3)
            .build();
        let additional = match paid {
            true => vec![AdditionalCost::OptionalCost],
            false => vec![],
        };
        let payment = Payment {
            additional,
            ..Payment::from_pool()
        };
        let s = resolve_top(&cast(&s, P0, &UNDERGROWTH, vec![], payment));
        assert_eq!(s.player(P0).mana_pool.total(), if paid { 0 } else { 3 });
        let ids = [&HILL_GIANT, &GRIZZLY_BEARS].map(|c| on(&s, P0, c));
        let s = attack(&to_declare_attackers(&s), P0, &ids, P1);
        let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
        assert_eq!(s.player(P1).life, life);
    }
}

/// Whip Vine holds a flyer it blocked for as long as it stays tapped.
#[test]
fn whip_vine_lashes_a_flyer() {
    let s = Scenario::new()
        .battlefield(P0, &[STORM_CROW])
        .battlefield(P1, &[WHIP_VINE])
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .step(Step::DeclareAttackers)
        .build();
    let (air, vine) = (on(&s, P0, &STORM_CROW), on(&s, P1, &WHIP_VINE));
    let s = to_declare_blockers(&attack(&s, P0, &[air], P1));
    let s = act(&block(&s, P1, vine, air), GameAction::pass(P0));
    let s = resolve_top(&activated(&s, P1, vine, "Tap target", &[air], vec![]).unwrap());
    let mut held = s.clone();
    let mut asked = 0;
    // The vine's controller keeps it tapped at each of their untap steps.
    while !(held.turn.number == 3 && held.turn.step == Step::PrecombatMain) {
        held = match &held.pending {
            Some(Decision::UntapStep { .. }) => {
                asked += 1;
                choose(&held, P1, vec![])
            }
            _ => advance_until(&held, |s| {
                matches!(s.pending, Some(Decision::UntapStep { .. }))
                    || (s.turn.number == 3 && s.turn.step == Step::PrecombatMain)
            }),
        };
    }
    assert_eq!(asked, 1);
    assert!(held.object(vine).unwrap().tapped && held.object(air).unwrap().tapped);
}
