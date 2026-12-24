//! Behaviour tests for the nonbasic lands of Avatar: The Last Airbender
//! (TLA): each test plays, taps or activates the land and checks the
//! result against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Passes priority until the active player is asked to declare attackers.
fn to_attacks(s: &GameState) -> GameState {
    advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    })
}

/// Passes priority until the defending player is asked to declare blockers.
fn to_blocks(s: &GameState) -> GameState {
    advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    })
}

/// Whether P1 may block `attacker` with `blocker`.
fn can_block(s: &GameState, blocker: ObjectId, attacker: ObjectId) -> bool {
    apply(
        s,
        GameAction::declare_blockers(P1, vec![BlockDeclaration { blocker, attacker }]).build(),
        &ApplyFlags::NONE,
    )
    .is_ok()
}

/// The indices of `id`'s mana abilities, in order.
fn mana_abilities(s: &GameState, id: ObjectId) -> Vec<usize> {
    s.abilities_of(id)
        .iter()
        .enumerate()
        .filter(|(_, a)| matches!(a, Ability::Activated(x) if x.mana_ability))
        .map(|(i, _)| i)
        .collect()
}

/// The one mana `id`'s fixed mana ability `index` adds.
fn tapped_for(s: &GameState, id: ObjectId, index: usize) -> ManaType {
    let s = activate(s, P0, id, index, vec![], Payment::default()).unwrap();
    let pool = &s.player(P0).mana_pool;
    assert_eq!(pool.total(), 1);
    [
        ManaType::White,
        ManaType::Blue,
        ManaType::Black,
        ManaType::Red,
        ManaType::Green,
        ManaType::Colorless,
    ]
    .into_iter()
    .find(|m| pool.get(*m) == 1)
    .unwrap()
}

/// A payment tapping `source`'s ability `ability`, the rest from the pool.
fn tap(source: ObjectId, ability: usize, choice: Option<ManaType>) -> Payment {
    Payment {
        mana_sources: vec![ManaSource::new(source, ability, choice)],
        ..Payment::from_pool()
    }
}

/// The ten tapped duals ("This land enters tapped. {T}: Add {A} or {B}.
/// {4}, {T}, Sacrifice this land: Draw a card."): each enters tapped, taps
/// for either color, and cycles itself for {4}.
#[test]
fn tla_sac_draw_duals_enter_tapped_tap_for_two_colors_and_draw() {
    use ManaType::*;
    let duals = [
        (AIRSHIP_ENGINE_ROOM, [Blue, Red]),
        (BOILING_ROCK_PRISON, [Black, Red]),
        (FOGGY_BOTTOM_SWAMP, [Black, Green]),
        (KYOSHI_VILLAGE, [Green, White]),
        (MEDITATION_POOLS, [Green, Blue]),
        (MISTY_PALMS_OASIS, [White, Black]),
        (NORTH_POLE_GATES, [White, Blue]),
        (OMASHU_CITY, [Red, Green]),
        (SERPENTS_PASS, [Blue, Black]),
        (SUN_BLESSED_PEAK, [Red, White]),
    ];
    for (land, colors) in duals {
        let s = Scenario::new()
            .hand(P0, std::slice::from_ref(&land))
            .build();
        let s = play_land(&s, P0, &land);
        let id = s.find_on_battlefield(P0, &land).unwrap();
        assert!(s.object(id).unwrap().tapped, "{land}: enters tapped");
        let choices = s.mana_choices(id, mana_abilities(&s, id)[0]);
        assert_eq!(choices.len(), 2, "{land}");
        for c in colors {
            assert!(choices.contains(&c), "{land}: taps for {c:?}");
        }

        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(&land))
            .mana(P0, Colorless, 4)
            .library(P0, &[FOREST])
            .build();
        let id = s.find_on_battlefield(P0, &land).unwrap();
        let index = ability_index(&s, id, "Sacrifice this land");
        let s = resolve_top(&activate(&s, P0, id, index, vec![], Payment::from_pool()).unwrap());
        assert_eq!(s.player(P0).hand.len(), 1, "{land}: drew a card");
        assert!(
            s.find_in_graveyard(P0, &land).is_some(),
            "{land}: sacrificed"
        );
    }
}

/// The five "enters tapped unless you control a basic land" lands: tapped
/// with no basic land, untapped with one (a nonbasic land doesn't count),
/// and each taps for its color.
#[test]
fn tla_basic_check_lands_enter_tapped_unless_you_control_a_basic_land() {
    let lands = [
        (ABANDONED_AIR_TEMPLE, ManaType::White),
        (AGNA_QELA, ManaType::Blue),
        (BA_SING_SE, ManaType::Green),
        (FIRE_NATION_PALACE, ManaType::Red),
        (REALM_OF_KOH, ManaType::Black),
    ];
    for (land, color) in lands {
        let s = Scenario::new()
            .battlefield(P0, &[KYOSHI_VILLAGE])
            .battlefield(P1, &[PLAINS])
            .hand(P0, std::slice::from_ref(&land))
            .build();
        let s = play_land(&s, P0, &land);
        let id = s.find_on_battlefield(P0, &land).unwrap();
        assert!(
            s.object(id).unwrap().tapped,
            "{land}: no basic land of yours, enters tapped"
        );

        let s = Scenario::new()
            .battlefield(P0, &[PLAINS])
            .hand(P0, std::slice::from_ref(&land))
            .build();
        let s = play_land(&s, P0, &land);
        let id = s.find_on_battlefield(P0, &land).unwrap();
        assert!(!s.object(id).unwrap().tapped, "{land}: enters untapped");
        assert_eq!(tapped_for(&s, id, mana_abilities(&s, id)[0]), color);
    }
}

/// Abandoned Air Temple: "{3}{W}, {T}: Put a +1/+1 counter on each creature
/// you control."
#[test]
fn abandoned_air_temple_counters_each_creature_you_control() {
    let s = Scenario::new()
        .battlefield(P0, &[ABANDONED_AIR_TEMPLE, BEAR_CUB, SAVANNAH_LIONS])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::White, 4)
        .build();
    let temple = s.find_on_battlefield(P0, &ABANDONED_AIR_TEMPLE).unwrap();
    let index = ability_index(&s, temple, "+1/+1 counter");
    let s = resolve_top(&activate(&s, P0, temple, index, vec![], Payment::from_pool()).unwrap());
    let counters = |id: ObjectId| s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne);
    assert_eq!(counters(s.find_on_battlefield(P0, &BEAR_CUB).unwrap()), 1);
    assert_eq!(
        counters(s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap()),
        1
    );
    assert_eq!(
        counters(s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap()),
        0
    );
    assert!(s.object(temple).unwrap().tapped);
}

/// Agna Qel'a: "{2}{U}, {T}: Draw a card, then discard a card."
#[test]
fn agna_qela_loots() {
    let s = Scenario::new()
        .battlefield(P0, &[AGNA_QELA])
        .hand(P0, &[OPT])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let land = s.find_on_battlefield(P0, &AGNA_QELA).unwrap();
    let index = ability_index(&s, land, "Draw a card, then discard");
    let s = resolve_top(&activate(&s, P0, land, index, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).hand.len(), 2, "drew");
    let opt = s.find_in_hand(P0, &OPT).unwrap();
    let s = choose(&s, P0, vec![opt]);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert!(s.find_in_graveyard(P0, &OPT).is_some());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Ba Sing Se: "{2}{G}, {T}: Earthbend 2. Activate only as a sorcery."
#[test]
fn ba_sing_se_earthbends_two_at_sorcery_speed() {
    let s = Scenario::new()
        .battlefield(P0, &[BA_SING_SE, FOREST])
        .mana(P0, ManaType::Green, 3)
        .build();
    let city = s.find_on_battlefield(P0, &BA_SING_SE).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let index = ability_index(&s, city, "Earthbend 2");
    let s2 = resolve_top(
        &activate(
            &s,
            P0,
            city,
            index,
            vec![Target::Object(forest)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s2.is_creature(forest));
    assert!(s2.has_keyword(forest, Keyword::Haste));
    assert_eq!((s2.power(forest), s2.toughness(forest)), (Some(2), Some(2)));

    let s = Scenario::new()
        .step(Step::Upkeep)
        .battlefield(P0, &[BA_SING_SE, FOREST])
        .mana(P0, ManaType::Green, 3)
        .build();
    let city = s.find_on_battlefield(P0, &BA_SING_SE).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    assert!(
        activate(
            &s,
            P0,
            city,
            index,
            vec![Target::Object(forest)],
            Payment::from_pool()
        )
        .is_err(),
        "only as a sorcery"
    );
}

/// Fire Nation Palace: "{1}{R}, {T}: Target creature you control gains
/// firebending 4 until end of turn."
#[test]
fn fire_nation_palace_grants_firebending_four() {
    let s = Scenario::new()
        .battlefield(P0, &[FIRE_NATION_PALACE, BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::Red, 2)
        .build();
    let palace = s.find_on_battlefield(P0, &FIRE_NATION_PALACE).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let index = ability_index(&s, palace, "firebending 4");
    assert!(
        activate(
            &s,
            P0,
            palace,
            index,
            vec![Target::Object(lions)],
            Payment::from_pool()
        )
        .is_err(),
        "a creature you control"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            palace,
            index,
            vec![Target::Object(cub)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let s = attack(&to_attacks(&s), P0, &[cub], P1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 4);
}

/// Jasmine Dragon Tea Shop: "{T}: Add {C}."; "{T}: Add one mana of any
/// color. Spend this mana only to cast an Ally spell or activate an ability
/// of an Ally source."; "{5}, {T}: Create a 1/1 white Ally creature token."
#[test]
fn jasmine_dragon_tea_shop_mana_is_for_allies() {
    let s = Scenario::new()
        .battlefield(P0, &[JASMINE_DRAGON_TEA_SHOP, EARTHEN_ALLY, FOREST])
        .hand(P0, &[EARTH_KINGDOM_PROTECTORS, SEISMIC_SENSE])
        .build();
    let shop = s.find_on_battlefield(P0, &JASMINE_DRAGON_TEA_SHOP).unwrap();
    let mana = mana_abilities(&s, shop);
    assert_eq!(tapped_for(&s, shop, mana[0]), ManaType::Colorless);
    assert!(
        try_cast(
            &s,
            P0,
            &EARTH_KINGDOM_PROTECTORS,
            vec![],
            tap(shop, mana[1], Some(ManaType::White))
        )
        .is_ok(),
        "an Ally spell"
    );
    assert!(
        try_cast(
            &s,
            P0,
            &SEISMIC_SENSE,
            vec![],
            tap(shop, mana[1], Some(ManaType::Green))
        )
        .is_err(),
        "not a non-Ally spell"
    );
    // An ability of an Ally source: Earthen Ally's earthbend.
    let ally = s.find_on_battlefield(P0, &EARTHEN_ALLY).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let s = Scenario::new()
        .mana(P0, ManaType::Colorless, 2)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .add_to(&s);
    let index = ability_index(&s, ally, "Earthbend 5");
    assert!(
        activate(
            &s,
            P0,
            ally,
            index,
            vec![Target::Object(forest)],
            tap(shop, mana[1], Some(ManaType::Green))
        )
        .is_ok()
    );

    let s = Scenario::new()
        .battlefield(P0, &[JASMINE_DRAGON_TEA_SHOP])
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let shop = s.find_on_battlefield(P0, &JASMINE_DRAGON_TEA_SHOP).unwrap();
    let index = ability_index(&s, shop, "Create a 1/1 white Ally");
    let s = resolve_top(&activate(&s, P0, shop, index, vec![], Payment::from_pool()).unwrap());
    let allies: Vec<ObjectId> = s
        .permanents_controlled_by(P0)
        .into_iter()
        .filter(|id| s.characteristics(*id).unwrap().has_subtype("Ally"))
        .collect();
    assert_eq!(allies.len(), 1);
    assert!(s.object(allies[0]).unwrap().card.is_token);
}

/// Realm of Koh: "{3}{B}, {T}: Create a 1/1 colorless Spirit creature token
/// with 'This token can't block or be blocked by non-Spirit creatures.'"
#[test]
fn realm_of_koh_makes_a_spirit() {
    let s = Scenario::new()
        .battlefield(P0, &[REALM_OF_KOH])
        .mana(P0, ManaType::Black, 4)
        .build();
    let realm = s.find_on_battlefield(P0, &REALM_OF_KOH).unwrap();
    let index = ability_index(&s, realm, "Spirit creature token");
    let s = resolve_top(&activate(&s, P0, realm, index, vec![], Payment::from_pool()).unwrap());
    let spirit = s
        .permanents_controlled_by(P0)
        .into_iter()
        .find(|id| *id != realm)
        .unwrap();
    let c = s.characteristics(spirit).unwrap();
    assert!(c.has_subtype("Spirit"));
    assert_eq!((s.power(spirit), s.toughness(spirit)), (Some(1), Some(1)));
    assert!(c.colors.is_empty());
}

/// Rumble Arena: "Vigilance"; "When this land enters, scry 1."; "{T}: Add
/// {C}."; "{1}, {T}: Add one mana of any color."
#[test]
fn rumble_arena_scries_and_filters_mana() {
    let s = Scenario::new()
        .hand(P0, &[RUMBLE_ARENA])
        .library(P0, &[FOREST, ISLAND])
        .build();
    let s = play_land(&s, P0, &RUMBLE_ARENA);
    let arena = s.find_on_battlefield(P0, &RUMBLE_ARENA).unwrap();
    assert!(!s.object(arena).unwrap().tapped);
    assert!(s.has_keyword(arena, Keyword::Vigilance));
    let s = resolve_top(&s);
    let top = s.player(P0).library[0];
    let s = choose(&s, P0, vec![top]);
    assert_eq!(
        s.player(P0).library.last(),
        Some(&top),
        "scried to the bottom"
    );

    let mana = mana_abilities(&s, arena);
    assert_eq!(tapped_for(&s, arena, mana[0]), ManaType::Colorless);
    assert_eq!(s.mana_choices(arena, mana[1]).len(), 5);
    let s = Scenario::new().mana(P0, ManaType::Colorless, 1).add_to(&s);
    let s = activate_for_mana(&s, P0, arena, mana[1], Payment::from_pool(), ManaType::Red).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 1);
    assert_eq!(s.player(P0).mana_pool.total(), 1, "the {{1}} was spent");
}

/// Secret Tunnel: "{4}, {T}: Two target creatures you control that share a
/// creature type can't be blocked this turn."
#[test]
fn secret_tunnel_makes_two_kin_unblockable() {
    let s = Scenario::new()
        .battlefield(P0, &[SECRET_TUNNEL, BEAR_CUB, BEAR_CUB, SAVANNAH_LIONS])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let tunnel = s.find_on_battlefield(P0, &SECRET_TUNNEL).unwrap();
    let cubs = s.find_all_on_battlefield(P0, &BEAR_CUB);
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let index = ability_index(&s, tunnel, "can't be blocked this turn");
    assert!(
        activate(
            &s,
            P0,
            tunnel,
            index,
            vec![Target::Object(cubs[0]), Target::Object(lions)],
            Payment::from_pool()
        )
        .is_err(),
        "a Bear and a Cat share no creature type"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            tunnel,
            index,
            vec![Target::Object(cubs[0]), Target::Object(cubs[1])],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let s = attack(&to_attacks(&s), P0, &[cubs[0], cubs[1], lions], P1);
    let s = to_blocks(&s);
    assert!(!can_block(&s, angel, cubs[0]));
    assert!(!can_block(&s, angel, cubs[1]));
    assert!(can_block(&s, angel, lions));
}

/// Secret Tunnel: "This land can't be blocked." (it matters once the land
/// is a creature: earthbent by Ba Sing Se).
#[test]
fn secret_tunnel_cant_be_blocked_as_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[SECRET_TUNNEL, BA_SING_SE])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Green, 3)
        .build();
    let tunnel = s.find_on_battlefield(P0, &SECRET_TUNNEL).unwrap();
    let city = s.find_on_battlefield(P0, &BA_SING_SE).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let index = ability_index(&s, city, "Earthbend 2");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            city,
            index,
            vec![Target::Object(tunnel)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let s = attack(&to_attacks(&s), P0, &[tunnel], P1);
    let s = to_blocks(&s);
    assert!(!can_block(&s, angel, tunnel));
}

/// White Lotus Hideout: "{T}: Add {C}."; "{T}: Add one mana of any color.
/// Spend this mana only to cast a Lesson or Shrine spell."; "{1}, {T}: Add
/// one mana of any color."
#[test]
fn white_lotus_hideout_mana_is_for_lessons_and_shrines() {
    let s = Scenario::new()
        .battlefield(P0, &[WHITE_LOTUS_HIDEOUT])
        .hand(P0, &[SEISMIC_SENSE, NORTHERN_AIR_TEMPLE, EARTHEN_ALLY])
        .build();
    let hideout = s.find_on_battlefield(P0, &WHITE_LOTUS_HIDEOUT).unwrap();
    let mana = mana_abilities(&s, hideout);
    assert_eq!(tapped_for(&s, hideout, mana[0]), ManaType::Colorless);
    let green = tap(hideout, mana[1], Some(ManaType::Green));
    assert!(
        try_cast(&s, P0, &SEISMIC_SENSE, vec![], green.clone()).is_ok(),
        "a Lesson"
    );
    assert!(
        try_cast(
            &s,
            P0,
            &NORTHERN_AIR_TEMPLE,
            vec![],
            tap(hideout, mana[1], Some(ManaType::Black))
        )
        .is_ok(),
        "a Shrine"
    );
    assert!(
        try_cast(&s, P0, &EARTHEN_ALLY, vec![], green).is_err(),
        "neither"
    );

    assert!(
        activate_for_mana(
            &s,
            P0,
            hideout,
            mana[2],
            Payment::from_pool(),
            ManaType::Green
        )
        .is_err(),
        "{{1}}, {{T}}: nothing to pay the {{1}} with"
    );
    let s = Scenario::new().mana(P0, ManaType::Colorless, 1).add_to(&s);
    let s = activate_for_mana(
        &s,
        P0,
        hideout,
        mana[2],
        Payment::from_pool(),
        ManaType::Green,
    )
    .unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 1);
    let s = cast(&s, P0, &EARTHEN_ALLY, vec![], Payment::from_pool());
    assert!(s.find_in_hand(P0, &EARTHEN_ALLY).is_none(), "unrestricted");
}
