//! Ice Age (ICE): green cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Dire Wolves have banding only while their controller has a Plains.
#[test]
fn dire_wolves_band_with_a_plains() {
    let banding = |mine: &[OracleId], theirs: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, &[DIRE_WOLVES])
            .battlefield(P0, mine)
            .battlefield(P1, theirs)
            .build();
        s.has_keyword(bf(&s, P0, &DIRE_WOLVES), Keyword::Banding)
    };
    assert!(banding(&[PLAINS], &[]));
    assert!(!banding(&[FOREST], &[PLAINS]));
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

/// Brown Ouphe counters an activated ability of an artifact only.
#[test]
fn brown_ouphe_counters_artifact_abilities() {
    let s = Scenario::new()
        .battlefield(P0, &[BROWN_OUPHE])
        .battlefield(P1, &[ICY_MANIPULATOR, PRODIGAL_SORCERER])
        .mana(P0, ManaType::Green, 2)
        .mana(P1, ManaType::Colorless, 1)
        .active_player(P1)
        .build();
    let ouphe = on(&s, P0, &BROWN_OUPHE);
    let icy = on(&s, P1, &ICY_MANIPULATOR);
    let ping = on(&s, P1, &PRODIGAL_SORCERER);
    let i = ability_index(&s, ping, "1 damage");
    let pinged = activate(
        &s,
        P1,
        ping,
        i,
        vec![Target::Player(P0)],
        Payment::default(),
    )
    .unwrap();
    let iced = activated(&s, P1, icy, "Tap target", &[ouphe], vec![]).unwrap();
    for (s, counters) in [(pinged, false), (iced, true)] {
        let s = act(&s, GameAction::pass(P1));
        let ability = s.stack[0].ability_id.unwrap();
        let tried = activated(&s, P0, ouphe, "Counter", &[ability], vec![]);
        assert_eq!(tried.is_ok(), counters);
        if let Ok(s) = tried {
            assert!(resolve_top(&s).stack.is_empty());
        }
    }
}

/// Earthlore: tapping the enchanted land, which must be untapped.
#[test]
fn earthlore_taps_its_land_for_a_blocker() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P1, &[HILL_GIANT])
        .battlefield(P0, &[FOREST, GRIZZLY_BEARS])
        .attached(P0, &EARTHLORE, P0, &FOREST)
        .step(Step::DeclareAttackers)
        .build();
    let (giant, bears) = (on(&s, P1, &HILL_GIANT), on(&s, P0, &GRIZZLY_BEARS));
    let earthlore = on(&s, P0, &EARTHLORE);
    let s = to_declare_blockers(&attack(&s, P1, &[giant], P0));
    let s = act(&block(&s, P0, bears, giant), GameAction::pass(P1));
    let i = ability_index(&s, earthlore, "+1/+2");
    let on_it = |s: &GameState, id| {
        let payment = Payment {
            additional: vec![AdditionalCost::Tap(vec![on(s, P0, &FOREST)])],
            ..Payment::default()
        };
        activate(s, P0, earthlore, i, vec![Target::Object(id)], payment)
    };
    assert!(on_it(&s, giant).is_err());
    let s = resolve_top(&on_it(&s, bears).unwrap());
    assert_eq!(size(&s, bears), (3, 4));
    assert!(s.object(on(&s, P0, &FOREST)).unwrap().tapped);
    assert!(on_it(&act(&s, GameAction::pass(P1)), bears).is_err());
}

/// Essence Filter: all enchantments, or all but the white ones, as it
/// resolves.
#[test]
fn essence_filter_may_spare_white() {
    let s = Scenario::new()
        .battlefield(P1, &[CRUSADE, MUDSLIDE])
        .hand(P0, &[ESSENCE_FILTER])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &ESSENCE_FILTER, vec![], Payment::from_pool()));
    assert!(option(&s, P0, 0).battlefield.is_empty());
    let spared = option(&s, P0, 1);
    assert_eq!(spared.battlefield.len(), 1);
    on(&spared, P1, &CRUSADE);
}

/// Forgotten Lore: the opponent picks a card, and picks another for each
/// {G}, never the same; the last one is returned.
#[test]
fn forgotten_lore_repeats_for_green_mana() {
    let s = Scenario::new()
        .graveyard(P0, &[ISLAND, SWAMP, FOREST])
        .battlefield(P0, &[FOREST])
        .hand(P0, &[FORGOTTEN_LORE])
        .mana(P0, ManaType::Green, 1)
        .build();
    let at = vec![Target::Player(P1)];
    let s = resolve_top(&cast(&s, P0, &FORGOTTEN_LORE, at, Payment::from_pool()));
    let island = s.find_in_graveyard(P0, &ISLAND).unwrap();
    let swamp = s.find_in_graveyard(P0, &SWAMP).unwrap();
    let s = choose(&s, P1, vec![island]);
    let declined = pay(&s, P0, None);
    assert!(declined.pending.is_none() && declined.find_in_hand(P0, &ISLAND).is_some());
    let forest = Payment::tap(&[on(&s, P0, &FOREST)]);
    let s = pay(&s, P0, Some(forest));
    let again = GameAction::ChooseObjects {
        player: P1,
        objects: vec![island],
    };
    assert!(apply(&s, again, &ApplyFlags::NONE).is_err());
    let mut s = choose(&s, P1, vec![swamp]);
    if s.pending.is_some() {
        s = pay(&s, P0, None);
    }
    assert!(s.find_in_hand(P0, &SWAMP).is_some() && s.find_in_hand(P0, &ISLAND).is_none());
}

/// Freyalise Supplicant: half the sacrificed creature's power, rounded
/// down.
#[test]
fn freyalise_supplicant_throws_half_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[FREYALISE_SUPPLICANT, HILL_GIANT, GRIZZLY_BEARS])
        .build();
    let supplicant = on(&s, P0, &FREYALISE_SUPPLICANT);
    let with = |food: &OracleId| {
        let payment = Payment {
            additional: vec![AdditionalCost::Sacrifice(on(&s, P0, food))],
            ..Payment::default()
        };
        activate(&s, P0, supplicant, 0, vec![Target::Player(P1)], payment)
    };
    assert!(with(&GRIZZLY_BEARS).is_err());
    assert_eq!(resolve_top(&with(&HILL_GIANT).unwrap()).player(P1).life, 19);
}

/// Freyalise's Winds: a permanent that was tapped keeps its wind counter
/// through one untap step, instead of untapping.
#[test]
fn freyalises_winds_cost_a_whole_untap_step() {
    let s = Scenario::new()
        .battlefield(P0, &[FREYALISES_WINDS, HILL_GIANT])
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .step(Step::DeclareAttackers)
        .build();
    let giant = on(&s, P0, &HILL_GIANT);
    let s = resolve_top(&attack(&s, P0, &[giant], P1));
    let wind = CounterKind::Named("wind".into());
    assert_eq!(s.object(giant).unwrap().counters.get(&wind), Some(&1));
    let at = |s: &GameState, turn| {
        advance_until(s, |s| s.turn.number == turn && s.turn.step == Step::Upkeep)
    };
    let s = at(&s, 3);
    assert!(s.object(giant).unwrap().tapped);
    assert_eq!(s.object(giant).unwrap().counters.get(&wind), None);
    assert!(!at(&s, 5).object(giant).unwrap().tapped);
}

/// Ritual of Subdual: lands give colorless mana only.
#[test]
fn ritual_of_subdual_drains_the_color() {
    let s = Scenario::new()
        .battlefield(P1, &[RITUAL_OF_SUBDUAL])
        .battlefield(P0, &[FOREST])
        .build();
    let s = activate(&s, P0, on(&s, P0, &FOREST), 0, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Colorless), 1);
    assert_eq!(s.player(P0).mana_pool.total(), 1);
}

/// Snowblind: X counts its controller's snow lands, the defending player's
/// while it attacks; the toughness stays 1 at least.
#[test]
fn snowblind_counts_snow_lands_of_whoever_it_faces() {
    let s = Scenario::new()
        .battlefield(P0, &[HILL_GIANT, SNOW_COVERED_FOREST])
        .battlefield(P1, &[SNOW_COVERED_FOREST; 4])
        .attached(P1, &SNOWBLIND, P0, &HILL_GIANT)
        .step(Step::DeclareAttackers)
        .build();
    let giant = on(&s, P0, &HILL_GIANT);
    assert_eq!(size(&s, giant), (2, 2));
    let s = attack(&s, P0, &[giant], P1);
    assert_eq!(size(&s, giant), (-1, 1));
}

/// Stunted Growth: three cards of that player's choice, in their order.
#[test]
fn stunted_growth_buries_a_hand() {
    let s = Scenario::new()
        .hand(P0, &[STUNTED_GROWTH])
        .hand(P1, &[ISLAND, SWAMP, FOREST, PLAINS])
        .mana(P0, ManaType::Green, 5)
        .library(P1, &[MOUNTAIN])
        .build();
    let at = vec![Target::Player(P1)];
    let s = resolve_top(&cast(&s, P0, &STUNTED_GROWTH, at, Payment::from_pool()));
    let ids = [&ISLAND, &SWAMP, &FOREST].map(|c| s.find_in_hand(P1, c).unwrap());
    let s = choose(&s, P1, ids.to_vec());
    assert!(matches!(&s.pending, Some(d) if d.player() == P1));
    let s = choose(&s, P1, vec![ids[2], ids[0], ids[1]]);
    assert_eq!(
        (s.player(P1).hand.len(), s.player(P1).library.len()),
        (1, 4)
    );
}

/// Thermokarst: 1 life for a snow land.
#[test]
fn thermokarst_thaws_a_snow_land() {
    for (land, life) in [(SNOW_COVERED_FOREST, 21), (FOREST, 20)] {
        let s = Scenario::new()
            .battlefield(P1, std::slice::from_ref(&land))
            .hand(P0, &[THERMOKARST])
            .mana(P0, ManaType::Green, 3)
            .build();
        let at = vec![Target::Object(on(&s, P1, &land))];
        let s = resolve_top(&cast(&s, P0, &THERMOKARST, at, Payment::from_pool()));
        assert!(s.battlefield.is_empty());
        assert_eq!(s.player(P0).life, life);
    }
}

/// Tinder Wall: {R}{R} for itself, or 2 damage to a creature it's blocking.
#[test]
fn tinder_wall_burns() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P0, &[TINDER_WALL, MOUNTAIN])
        .step(Step::DeclareAttackers)
        .build();
    let wall = on(&s, P0, &TINDER_WALL);
    let (bears, giant) = (on(&s, P1, &GRIZZLY_BEARS), on(&s, P1, &HILL_GIANT));
    let s = to_declare_blockers(&attack(&s, P1, &[bears, giant], P0));
    let s = act(&block(&s, P0, wall, bears), GameAction::pass(P1));
    let i = ability_index(&s, wall, "2 damage");
    let at = |id| {
        let mountain = Payment::tap(&[on(&s, P0, &MOUNTAIN)]);
        activate(&s, P0, wall, i, vec![Target::Object(id)], mountain)
    };
    assert!(at(giant).is_err());
    let burned = resolve_top(&at(bears).unwrap());
    assert!(burned.object(bears).is_none() && burned.object(wall).is_none());
    let s = activate(&s, P0, wall, i - 1, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 2);
}

/// Touch of Vitae: haste, one untap, and a card at the next upkeep.
#[test]
fn touch_of_vitae_untaps_a_creature_once() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[HILL_GIANT])
        .hand(P0, &[TOUCH_OF_VITAE])
        .mana(P0, ManaType::Green, 3)
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let giant = on(&s, P0, &HILL_GIANT);
    let at = vec![Target::Object(giant)];
    let s = resolve_top(&cast(&s, P0, &TOUCH_OF_VITAE, at, Payment::from_pool()));
    assert!(s.has_keyword(giant, Keyword::Haste));
    let s = resolve_top(&activated(&s, P0, giant, "Untap", &[], vec![]).unwrap());
    assert!(!s.object(giant).unwrap().tapped);
    assert!(activated(&s, P0, giant, "Untap", &[], vec![]).is_err());
    let s = resolve_top(&next_upkeep(&s));
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Whiteout: no creature flies, and a snow land buys it back.
#[test]
fn whiteout_comes_back_for_a_snow_land() {
    let s = Scenario::new()
        .battlefield(P1, &[AIR_ELEMENTAL])
        .battlefield(P0, &[SNOW_COVERED_FOREST, FOREST])
        .hand(P0, &[WHITEOUT])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &WHITEOUT, vec![], Payment::from_pool()));
    assert!(!s.has_keyword(on(&s, P1, &AIR_ELEMENTAL), Keyword::Flying));
    let card = s.find_in_graveyard(P0, &WHITEOUT).unwrap();
    let with = |land: &OracleId| {
        let payment = Payment {
            additional: vec![AdditionalCost::Sacrifice(on(&s, P0, land))],
            ..Payment::default()
        };
        activate(
            &s,
            P0,
            card,
            ability_index(&s, card, "Return this"),
            vec![],
            payment,
        )
    };
    assert!(with(&FOREST).is_err());
    let s = resolve_top(&with(&SNOW_COVERED_FOREST).unwrap());
    assert!(s.find_in_hand(P0, &WHITEOUT).is_some());
}

/// Wiitigo: grows after a turn cycle in which it fought, shrinks otherwise.
#[test]
fn wiitigo_must_fight() {
    for (blocks, power) in [(true, 7), (false, 5)] {
        let s = Scenario::new()
            .battlefield(P1, &[WALL_OF_STONE])
            .hand(P0, &[WIITIGO])
            .mana(P0, ManaType::Green, 6)
            .unknown_library(P0, 9)
            .unknown_library(P1, 9)
            .build();
        let s = resolve_top(&cast(&s, P0, &WIITIGO, vec![], Payment::from_pool()));
        let wiitigo = on(&s, P0, &WIITIGO);
        assert_eq!(size(&s, wiitigo), (6, 6));
        let s = resolve_top(&next_upkeep(&s));
        assert_eq!(size(&s, wiitigo), (5, 5));
        let s = attack(&to_declare_attackers(&s), P0, &[wiitigo], P1);
        let s = to_declare_blockers(&s);
        let wall = on(&s, P1, &WALL_OF_STONE);
        let blocks: &[_] = if blocks { &[(wall, wiitigo)] } else { &[] };
        let s = try_declare_blocks(&s, P1, blocks).unwrap();
        let s = resolve_top(&next_upkeep(&s));
        assert_eq!(size(&s, wiitigo), (power - 1, power - 1));
    }
}

/// Woolly Spider: +0/+2 for blocking a flyer, not for others.
#[test]
fn woolly_spider_braces_against_flyers() {
    for (attacker, toughness) in [(AIR_ELEMENTAL, 5), (HILL_GIANT, 3)] {
        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(&attacker))
            .battlefield(P1, &[WOOLLY_SPIDER])
            .step(Step::DeclareAttackers)
            .build();
        let (attacker, spider) = (on(&s, P0, &attacker), on(&s, P1, &WOOLLY_SPIDER));
        let s = to_declare_blockers(&attack(&s, P0, &[attacker], P1));
        let s = block(&s, P1, spider, attacker);
        let s = if s.stack.is_empty() {
            s
        } else {
            resolve_top(&s)
        };
        assert_eq!(size(&s, spider), (2, toughness));
    }
}
