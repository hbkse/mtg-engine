//! Homelands (HML): black cards.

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

/// Baron Sengir: a +2/+2 counter for each creature it damaged that dies,
/// and regeneration for another Vampire only.
#[test]
fn baron_sengir_feeds() {
    let s = Scenario::new()
        .battlefield(P0, &[BARON_SENGIR, KROVIKAN_VAMPIRE, HILL_GIANT])
        .battlefield(P1, &[AIR_ELEMENTAL])
        .build();
    let (baron, air) = (on(&s, P0, &BARON_SENGIR), on(&s, P1, &AIR_ELEMENTAL));
    let raise = |id| activated(&s, P0, baron, "Regenerate", &[id], vec![]);
    assert!(raise(on(&s, P0, &KROVIKAN_VAMPIRE)).is_ok());
    assert!(raise(baron).is_err() && raise(on(&s, P0, &HILL_GIANT)).is_err());
    let s = attack(&to_declare_attackers(&s), P0, &[baron], P1);
    let s = to_declare_blockers(&s);
    let s = block(&s, P1, air, baron);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert!(s.object(air).is_none());
    assert_eq!(size(&s, baron), (7, 7));
}

/// Black Carriage untaps only for a creature in your upkeep.
#[test]
fn black_carriage_needs_a_creature_to_pull_it() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[BLACK_CARRIAGE])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .active_player(P1)
        .step(Step::PostcombatMain)
        .build();
    let carriage = on(&s, P0, &BLACK_CARRIAGE);
    let feed = |s: &GameState| {
        let food = vec![AdditionalCost::Sacrifice(on(s, P0, &GRIZZLY_BEARS))];
        activated(s, P0, carriage, "Untap", &[], food)
    };
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Upkeep);
    assert!(s.object(carriage).unwrap().tapped);
    assert!(
        !resolve_top(&feed(&s).unwrap())
            .object(carriage)
            .unwrap()
            .tapped
    );
    let s = advance_until(&s, |s| s.turn.step == Step::PrecombatMain);
    assert!(feed(&s).is_err());
}

/// Drudge Spell: two creature cards for a Skeleton that regenerates, and
/// all Skeleton tokens go with it.
#[test]
fn drudge_spell_raises_skeletons_while_it_stays() {
    let s = Scenario::new()
        .battlefield(P0, &[DRUDGE_SPELL])
        .battlefield(P1, &[DRUDGE_SKELETONS])
        .graveyard(P0, &[HILL_GIANT, GRIZZLY_BEARS, FOREST])
        .hand(P1, &[DISENCHANT])
        .mana(P0, ManaType::Black, 1)
        .mana(P1, ManaType::White, 2)
        .build();
    let spell = on(&s, P0, &DRUDGE_SPELL);
    let with = |cards: [&OracleId; 2]| {
        let cards = cards.map(|c| s.find_in_graveyard(P0, c).unwrap());
        let cost = cards.map(AdditionalCost::Exile).to_vec();
        activated(&s, P0, spell, "Create", &[], cost)
    };
    assert!(with([&HILL_GIANT, &FOREST]).is_err());
    let s = resolve_top(&with([&HILL_GIANT, &GRIZZLY_BEARS]).unwrap());
    let token = s.find_on_battlefield_named(P0, "Skeleton Token").unwrap();
    ability_index(&s, token, "Regenerate");
    let s = act(&s, GameAction::pass(P0));
    let at = vec![Target::Object(spell)];
    let s = resolve_top(&cast(&s, P1, &DISENCHANT, at, Payment::from_pool()));
    let s = resolve_top(&s);
    assert!(s.object(token).is_none());
    on(&s, P1, &DRUDGE_SKELETONS);
}

/// Ghost Hounds: first strike against a white creature.
#[test]
fn ghost_hounds_bristle_at_white() {
    for (blocker, first) in [(SAVANNAH_LIONS, true), (HILL_GIANT, false)] {
        let s = Scenario::new()
            .battlefield(P0, &[GHOST_HOUNDS])
            .battlefield(P1, std::slice::from_ref(&blocker))
            .step(Step::DeclareAttackers)
            .build();
        let (hounds, blocker) = (on(&s, P0, &GHOST_HOUNDS), on(&s, P1, &blocker));
        let s = to_declare_blockers(&attack(&s, P0, &[hounds], P1));
        let s = block(&s, P1, blocker, hounds);
        let s = if s.stack.is_empty() {
            s
        } else {
            resolve_top(&s)
        };
        assert_eq!(s.has_keyword(hounds, Keyword::FirstStrike), first);
    }
}

/// Irini Sengir taxes green and white enchantments, not others.
#[test]
fn irini_sengir_taxes_green_and_white_enchantments() {
    for (spell, mana, taxed) in [
        (SERRA_AVIARY, ManaType::White, true),
        (FYNDHORN_POLLEN, ManaType::Green, true),
        (MUDSLIDE, ManaType::Red, false),
    ] {
        for (n, extra) in [(4, false), (6, true)] {
            let s = Scenario::new()
                .battlefield(P1, &[IRINI_SENGIR])
                .hand(P0, std::slice::from_ref(&spell))
                .mana(P0, mana, n)
                .build();
            let cast = try_cast(&s, P0, &spell, vec![], Payment::from_pool());
            assert_eq!(cast.is_ok(), extra || !taxed, "{spell} with {n}");
        }
    }
}

/// Koskun Falls: tap a creature each upkeep or lose it; {2} for each
/// attacker against you.
#[test]
fn koskun_falls_is_kept_up_by_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[KOSKUN_FALLS, HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS, FOREST, FOREST])
        .unknown_library(P0, 5)
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .build();
    let (falls, giant) = (on(&s, P0, &KOSKUN_FALLS), on(&s, P0, &HILL_GIANT));
    let bears = on(&s, P1, &GRIZZLY_BEARS);
    assert!(try_declare_attack(&s, P1, &[bears], P0).is_err());
    let paying = GameAction::DeclareAttackers {
        player: P1,
        attackers: vec![AttackDeclaration {
            attacker: bears,
            target: AttackTarget::Player(P0),
        }],
        enlist: vec![],
        exert: vec![],
        bands: vec![],
        payment: Payment::tap(&s.find_all_on_battlefield(P1, &FOREST)),
    };
    assert!(apply(&s, paying, &ApplyFlags::NONE).is_ok());
    let s = resolve_top(&next_upkeep(&s));
    let kept = choose(&s, P0, vec![giant]);
    assert!(kept.object(falls).is_some() && kept.object(giant).unwrap().tapped);
    let lost = choose(&s, P0, vec![]);
    assert!(lost.object(falls).is_none() && !lost.object(giant).unwrap().tapped);
}

/// Veldrane of Sengir: weaker, but walks through Forests.
#[test]
fn veldrane_walks_the_forest() {
    let s = Scenario::new()
        .battlefield(P0, &[VELDRANE_OF_SENGIR])
        .battlefield(P1, &[HILL_GIANT, FOREST])
        .mana(P0, ManaType::Black, 3)
        .build();
    let veldrane = on(&s, P0, &VELDRANE_OF_SENGIR);
    let s = resolve_top(&activated(&s, P0, veldrane, "forestwalk", &[], vec![]).unwrap());
    assert_eq!(size(&s, veldrane), (2, 5));
    let s = attack(&to_declare_attackers(&s), P0, &[veldrane], P1);
    let giant = on(&s, P1, &HILL_GIANT);
    assert!(try_declare_blocks(&to_declare_blockers(&s), P1, &[(giant, veldrane)]).is_err());
}
