//! Homelands (HML): white cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Soraya the Falconer: every Bird creature, an opponent's too, and banding
/// for a Bird only.
#[test]
fn soraya_leads_the_birds() {
    let s = Scenario::new()
        .battlefield(P0, &[SORAYA_THE_FALCONER, GRIZZLY_BEARS])
        .battlefield(P1, &[SUNTAIL_HAWK])
        .mana(P0, ManaType::White, 2)
        .build();
    let hawk = bf(&s, P1, &SUNTAIL_HAWK);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert_eq!(pt(&s, hawk), (2, 2));
    assert_eq!(pt(&s, bears), (2, 2));
    let give = |id| {
        use_ability(
            &s,
            P0,
            &SORAYA_THE_FALCONER,
            "banding",
            vec![Target::Object(id)],
        )
    };
    assert!(give(bears).is_err());
    assert!(resolve_top(&give(hawk).unwrap()).has_keyword(hawk, Keyword::Banding));
}

/// Beast Walkers gain banding for {G}.
#[test]
fn beast_walkers_gain_banding() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAST_WALKERS])
        .mana(P0, ManaType::Green, 1)
        .build();
    let id = bf(&s, P0, &BEAST_WALKERS);
    assert!(!s.has_keyword(id, Keyword::Banding));
    let s = resolve_top(&use_ability(&s, P0, &BEAST_WALKERS, "banding", vec![]).unwrap());
    assert!(s.has_keyword(id, Keyword::Banding));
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

/// Aysen Crusader: 2 plus each Soldier and Warrior you control, creature or
/// not, itself not among them.
#[test]
fn aysen_crusader_counts_soldiers_and_warriors() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[AYSEN_CRUSADER, KJELDORAN_ELITE_GUARD, ORCISH_CANNONEERS],
        )
        .battlefield(P1, &[KJELDORAN_ELITE_GUARD])
        .build();
    assert_eq!(size(&s, on(&s, P0, &AYSEN_CRUSADER)), (4, 4));
}

/// Hazduhr the Abbot takes the next X damage in place of your white
/// creature.
#[test]
fn hazduhr_the_abbot_takes_the_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[HAZDUHR_THE_ABBOT, SAVANNAH_LIONS, GRIZZLY_BEARS])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::White, 2)
        .mana(P1, ManaType::Red, 1)
        .build();
    let (abbot, lions) = (on(&s, P0, &HAZDUHR_THE_ABBOT), on(&s, P0, &SAVANNAH_LIONS));
    let cover = |id| {
        activate_x(
            &s,
            P0,
            abbot,
            0,
            vec![Target::Object(id)],
            Payment::from_pool(),
            2,
        )
    };
    assert!(cover(on(&s, P0, &GRIZZLY_BEARS)).is_err());
    let s = act(&resolve_top(&cover(lions).unwrap()), GameAction::pass(P0));
    let at = vec![Target::Object(lions)];
    let s = resolve_top(&cast(&s, P1, &LIGHTNING_BOLT, at, Payment::from_pool()));
    assert_eq!(s.object(abbot).unwrap().damage, 2);
    assert!(s.object(lions).is_none(), "the third point still kills it");
}

/// Leeches: the poison counters go, and hurt as many.
#[test]
fn leeches_draw_the_poison() {
    let mut s = Scenario::new()
        .hand(P0, &[LEECHES])
        .mana(P0, ManaType::White, 3)
        .build();
    s.player_mut(P0).counters.insert(CounterKind::poison(), 4);
    let at = vec![Target::Player(P0)];
    let s = resolve_top(&cast(&s, P0, &LEECHES, at, Payment::from_pool()));
    assert_eq!(s.player(P0).life, 16);
    assert!(
        s.player(P0)
            .counters
            .get(&CounterKind::poison())
            .is_none_or(|n| *n == 0)
    );
}

/// Prophecy: 1 life for a land on top, and a card at the next upkeep.
#[test]
fn prophecy_foresees_a_land() {
    for (top, life) in [(FOREST, 21), (SHOCK, 20)] {
        let s = Scenario::new()
            .hand(P0, &[PROPHECY])
            .library(P1, &[top.clone(), top])
            .unknown_library(P0, 2)
            .mana(P0, ManaType::White, 1)
            .build();
        let at = vec![Target::Player(P1)];
        let s = resolve_top(&cast(&s, P0, &PROPHECY, at, Payment::from_pool()));
        assert_eq!(s.player(P0).life, life);
        let s = resolve_top(&next_upkeep(&s));
        assert_eq!(s.player(P0).hand.len(), 1);
    }
}

/// Rashka the Slayer: +1/+2 for blocking a black creature, not another.
#[test]
fn rashka_slays_black_creatures() {
    for (attacker, is) in [(DRUDGE_SKELETONS, (4, 5)), (HILL_GIANT, (3, 3))] {
        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(&attacker))
            .battlefield(P1, &[RASHKA_THE_SLAYER])
            .step(Step::DeclareAttackers)
            .build();
        let (attacker, rashka) = (on(&s, P0, &attacker), on(&s, P1, &RASHKA_THE_SLAYER));
        let s = to_declare_blockers(&attack(&s, P0, &[attacker], P1));
        let s = block(&s, P1, rashka, attacker);
        let s = if s.stack.is_empty() {
            s
        } else {
            resolve_top(&s)
        };
        assert_eq!(size(&s, rashka), is);
    }
}

/// Samite Alchemist: 4 damage prevented, and the creature sleeps through
/// your next untap step.
#[test]
fn samite_alchemist_puts_a_creature_to_bed() {
    let s = Scenario::new()
        .battlefield(P0, &[SAMITE_ALCHEMIST, HILL_GIANT])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::White, 2)
        .mana(P1, ManaType::Red, 1)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let (alchemist, giant) = (on(&s, P0, &SAMITE_ALCHEMIST), on(&s, P0, &HILL_GIANT));
    let s = resolve_top(&activated(&s, P0, alchemist, "next 4 damage", &[giant], vec![]).unwrap());
    let s = act(&s, GameAction::pass(P0));
    let at = vec![Target::Object(giant)];
    let s = resolve_top(&cast(&s, P1, &LIGHTNING_BOLT, at, Payment::from_pool()));
    assert!(s.object(giant).unwrap().tapped);
    let main = |s: &GameState, turn| {
        advance_until(s, |s| {
            s.turn.number == turn && s.turn.step == Step::PrecombatMain
        })
    };
    let s = main(&s, 3);
    assert!(s.object(giant).unwrap().tapped && !s.object(alchemist).unwrap().tapped);
    assert!(!main(&s, 5).object(giant).unwrap().tapped);
}

/// Serra Inquisitors: +2/+0 against black creatures, once however many.
#[test]
fn serra_inquisitors_burn_with_zeal_once() {
    let s = Scenario::new()
        .battlefield(P0, &[SERRA_INQUISITORS])
        .battlefield(P1, &[DRUDGE_SKELETONS, DRUDGE_SKELETONS])
        .step(Step::DeclareAttackers)
        .build();
    let inquisitors = on(&s, P0, &SERRA_INQUISITORS);
    let bones = s.find_all_on_battlefield(P1, &DRUDGE_SKELETONS);
    let s = to_declare_blockers(&attack(&s, P0, &[inquisitors], P1));
    let blocks = [(bones[0], inquisitors), (bones[1], inquisitors)];
    let s = try_declare_blocks(&s, P1, &blocks).unwrap();
    assert_eq!(s.stack.len(), 1);
    assert_eq!(size(&resolve_top(&s), inquisitors), (5, 3));
}

/// Trade Caravan: two currency counters untap a basic land in an
/// opponent's upkeep only.
#[test]
fn trade_caravan_untaps_a_basic_on_their_upkeep() {
    let s = Scenario::new()
        .battlefield(P0, &[TRADE_CARAVAN])
        .battlefield_tapped(P0, &[FOREST, GLACIAL_CHASM])
        .active_player(P1)
        .step(Step::Upkeep)
        .build();
    let caravan = on(&s, P0, &TRADE_CARAVAN);
    let currency = CounterKind::Named("currency".into());
    let mut s = act(&s, GameAction::pass(P1));
    let forest = on(&s, P0, &FOREST);
    assert!(activated(&s, P0, caravan, "Untap", &[forest], vec![]).is_err());
    s.object_mut(caravan).unwrap().counters.insert(currency, 2);
    let chasm = on(&s, P0, &GLACIAL_CHASM);
    assert!(activated(&s, P0, caravan, "Untap", &[chasm], vec![]).is_err());
    let s2 = resolve_top(&activated(&s, P0, caravan, "Untap", &[forest], vec![]).unwrap());
    assert!(!s2.object(forest).unwrap().tapped);
    let later = act(&s, GameAction::pass(P0));
    assert!(activated(&later, P0, caravan, "Untap", &[forest], vec![]).is_err());
}
