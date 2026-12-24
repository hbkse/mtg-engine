//! Behaviour tests for the colorless Homelands (HML) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Apocalypse Chime destroys every Homelands permanent.
#[test]
fn apocalypse_chime_destroys_homelands_permanents() {
    let s = Scenario::new()
        .battlefield(P0, &[APOCALYPSE_CHIME, SERRATED_ARROWS])
        .battlefield(P1, &[SEA_SPRITE, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let id = s.find_on_battlefield(P0, &APOCALYPSE_CHIME).unwrap();
    let s = resolve_top(&activate(&s, P0, id, 0, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.battlefield.len(), 1);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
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

/// Clockwork Swarm: four +1/+0 counters, one fewer after combat, rewound in
/// your upkeep to four at most; no Wall blocks it.
#[test]
fn clockwork_swarm_winds_down_and_up() {
    let s = Scenario::new()
        .hand(P0, &[CLOCKWORK_SWARM])
        .battlefield(P0, &[FOREST, FOREST, FOREST])
        .battlefield(P1, &[WALL_OF_STONE])
        .mana(P0, ManaType::Colorless, 4)
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CLOCKWORK_SWARM,
        vec![],
        Payment::from_pool(),
    ));
    let swarm = on(&s, P0, &CLOCKWORK_SWARM);
    assert_eq!(size(&s, swarm), (4, 3));
    let to = |s: &GameState, turn, step| {
        advance_until(s, |s| s.turn.number == turn && s.turn.step == step)
    };
    let s = to_declare_attackers(&to(&s, 3, Step::PrecombatMain));
    let s = to_declare_blockers(&attack(&s, P0, &[swarm], P1));
    let wall = on(&s, P1, &WALL_OF_STONE);
    assert!(try_declare_blocks(&s, P1, &[(wall, swarm)]).is_err());
    let s = to(&s, 3, Step::PostcombatMain);
    assert_eq!(size(&s, swarm), (3, 3));
    let s = to(&s, 5, Step::Upkeep);
    let i = ability_index(&s, swarm, "Put up to X");
    let forests = Payment::tap(&s.find_all_on_battlefield(P0, &FOREST));
    let mut s = resolve_top(&activate_x(&s, P0, swarm, i, vec![], forests, 3).unwrap());
    if s.pending.is_some() {
        s = option(&s, P0, 1);
    }
    assert_eq!(size(&s, swarm), (4, 3), "four counters at most");
}

/// Didgeridoo: a Minotaur card, or nothing.
#[test]
fn didgeridoo_calls_a_minotaur() {
    let s = Scenario::new()
        .battlefield(P0, &[DIDGERIDOO])
        .hand(P0, &[ANABA_ANCESTOR, HILL_GIANT])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let didgeridoo = on(&s, P0, &DIDGERIDOO);
    let s = resolve_top(&activated(&s, P0, didgeridoo, "Minotaur", &[], vec![]).unwrap());
    assert!(
        choose(&s, P0, vec![])
            .find_on_battlefield(P0, &ANABA_ANCESTOR)
            .is_none()
    );
    let s = choose(&s, P0, vec![s.find_in_hand(P0, &ANABA_ANCESTOR).unwrap()]);
    on(&s, P0, &ANABA_ANCESTOR);
}

/// Roterothopter: twice a turn.
#[test]
fn roterothopter_revs_twice() {
    let s = Scenario::new()
        .battlefield(P0, &[ROTEROTHOPTER])
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let thopter = on(&s, P0, &ROTEROTHOPTER);
    let i = ability_index(&s, thopter, "+1/+0");
    let two = Payment::from_pool().with_pool(vec![0, 1]);
    let rev = |s: &GameState| activate(s, P0, thopter, i, vec![], two.clone());
    let s = resolve_top(&rev(&resolve_top(&rev(&s).unwrap())).unwrap());
    assert_eq!(size(&s, thopter), (2, 2));
    assert!(rev(&s).is_err());
}
