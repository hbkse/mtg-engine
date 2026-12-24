//! Behaviour tests for the colorless Guildpact (GPT) cards and lands.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on the battlefield"))
}

/// The Signets: "{1}, {T}: Add" their two colors.
#[test]
fn signets_add_their_two_colors_for_one() {
    for (signet, a, b) in [
        (GRUUL_SIGNET, ManaType::Red, ManaType::Green),
        (IZZET_SIGNET, ManaType::Blue, ManaType::Red),
        (ORZHOV_SIGNET, ManaType::White, ManaType::Black),
    ] {
        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(&signet))
            .mana(P0, ManaType::Colorless, 1)
            .build();
        let id = bf(&s, P0, &signet);
        let s = activate(&s, P0, id, 0, vec![], Payment::from_pool()).unwrap();
        assert_eq!(s.player(P0).mana_pool.get(a), 1);
        assert_eq!(s.player(P0).mana_pool.get(b), 1);
        assert_eq!(s.player(P0).mana_pool.total(), 2);
    }
}

/// The bouncelands: enter tapped, return a land you control (themselves with
/// no other land), tap for two colors.
#[test]
fn bouncelands_return_a_land_and_tap_for_two() {
    for (karoo, a, b) in [
        (GRUUL_TURF, ManaType::Red, ManaType::Green),
        (IZZET_BOILERWORKS, ManaType::Blue, ManaType::Red),
        (ORZHOV_BASILICA, ManaType::White, ManaType::Black),
    ] {
        let s = Scenario::new()
            .battlefield(P0, &[PLAINS])
            .hand(P0, std::slice::from_ref(&karoo))
            .build();
        let s = play_land(&s, P0, &karoo);
        let s = resolve_top(&s);
        let plains = bf(&s, P0, &PLAINS);
        let s = choose(&s, P0, vec![plains]);
        assert!(s.find_in_hand(P0, &PLAINS).is_some());
        assert!(s.object(bf(&s, P0, &karoo)).unwrap().tapped);

        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(&karoo))
            .build();
        let id = bf(&s, P0, &karoo);
        let i = s
            .abilities_of(id)
            .iter()
            .position(|x| matches!(x, Ability::Activated(_)))
            .unwrap();
        let s = activate(&s, P0, id, i, vec![], Payment::default()).unwrap();
        assert_eq!(s.player(P0).mana_pool.get(a), 1);
        assert_eq!(s.player(P0).mana_pool.get(b), 1);
    }
}

/// Gruul War Plow: "Creatures you control have trample. {1}{R}{G}: This
/// artifact becomes a 4/4 Juggernaut artifact creature until end of turn."
#[test]
fn gruul_war_plow_grants_trample_and_animates() {
    let s = Scenario::new()
        .battlefield(P0, &[GRUUL_WAR_PLOW, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Green, 1)
        .build();
    let plow = bf(&s, P0, &GRUUL_WAR_PLOW);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert!(s.has_keyword(bears, Keyword::Trample));
    assert!(!s.has_keyword(plow, Keyword::Trample), "not a creature yet");
    let i = ability_index(&s, plow, "Juggernaut");
    let s = resolve_top(&activate(&s, P0, plow, i, vec![], Payment::from_pool()).unwrap());
    let c = s.characteristics(plow).unwrap();
    assert!(c.is_creature() && c.has_subtype("Juggernaut"));
    assert_eq!((s.power(plow), s.toughness(plow)), (Some(4), Some(4)));
    assert!(
        s.has_keyword(plow, Keyword::Trample),
        "it gives itself trample"
    );
}

/// Mizzium Transreliquat: "{3}: This artifact becomes a copy of target
/// artifact until end of turn. {1}{U}{R}: ... except it has this ability."
#[test]
fn mizzium_transreliquat_copies_an_artifact() {
    let s = Scenario::new()
        .battlefield(P0, &[MIZZIUM_TRANSRELIQUAT, ORNITHOPTER])
        .mana(P0, ManaType::Colorless, 3)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let t = bf(&s, P0, &MIZZIUM_TRANSRELIQUAT);
    let orni = bf(&s, P0, &ORNITHOPTER);
    let i = ability_index(&s, t, "until end of turn");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            t,
            i,
            vec![Target::Object(orni)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.characteristics(t).unwrap().name, "Ornithopter");
    let s = advance_until(&s, |s| s.turn.number == 2);
    assert_eq!(s.characteristics(t).unwrap().name, "Mizzium Transreliquat");

    let s = Scenario::new()
        .battlefield(P0, &[MIZZIUM_TRANSRELIQUAT, ORNITHOPTER])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 1)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let t = bf(&s, P0, &MIZZIUM_TRANSRELIQUAT);
    let orni = bf(&s, P0, &ORNITHOPTER);
    let i = ability_index(&s, t, "except it has this ability");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            t,
            i,
            vec![Target::Object(orni)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let s = advance_until(&s, |s| s.turn.number == 2);
    assert_eq!(
        s.characteristics(t).unwrap().name,
        "Ornithopter",
        "permanent"
    );
    assert!(
        s.abilities_of(t)
            .iter()
            .any(|a| matches!(a, Ability::Activated(_)))
    );
}

/// Moratorium Stone: "{2}, {T}: Exile target card from a graveyard. {2}{W}{B},
/// {T}, Sacrifice this artifact: Exile target nonland card from a graveyard,
/// all other cards from graveyards with the same name as that card, and all
/// permanents with that name."
#[test]
fn moratorium_stone_exiles_cards_and_every_copy() {
    let s = Scenario::new()
        .battlefield(P0, &[MORATORIUM_STONE])
        .graveyard(P1, &[SHOCK, PLAINS])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let stone = bf(&s, P0, &MORATORIUM_STONE);
    let plains = s.find_in_graveyard(P1, &PLAINS).unwrap();
    let i = ability_index(&s, stone, "Exile target card");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            stone,
            i,
            vec![Target::Object(plains)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.exile.len(), 1);

    let s = Scenario::new()
        .battlefield(P0, &[MORATORIUM_STONE, GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .graveyard(P0, &[GRIZZLY_BEARS, PLAINS])
        .graveyard(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 2)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Black, 1)
        .build();
    let stone = bf(&s, P0, &MORATORIUM_STONE);
    let target = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let plains = s.find_in_graveyard(P0, &PLAINS).unwrap();
    let i = ability_index(&s, stone, "Sacrifice this artifact");
    assert!(
        activate(
            &s,
            P0,
            stone,
            i,
            vec![Target::Object(plains)],
            Payment::from_pool()
        )
        .is_err(),
        "nonland only"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            stone,
            i,
            vec![Target::Object(target)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(
        s.exile.len(),
        4,
        "three graveyard-or-battlefield copies and the target"
    );
    assert!(s.find_in_graveyard(P0, &PLAINS).is_some());
}

/// Sword of the Paruns: tapped equipped creature gives tapped creatures +2/+0;
/// untapped gives untapped +0/+2; "{3}: You may tap or untap equipped
/// creature".
#[test]
fn sword_of_the_paruns_pumps_by_tapped_state() {
    let s = Scenario::new()
        .battlefield(P0, &[SWORD_OF_THE_PARUNS, GRIZZLY_BEARS, SAVANNAH_LIONS])
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let sword = bf(&s, P0, &SWORD_OF_THE_PARUNS);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let lions = bf(&s, P0, &SAVANNAH_LIONS);
    let i = ability_index(&s, sword, "Equip");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            sword,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.toughness(bears), Some(4), "untapped: +0/+2");
    assert_eq!(s.toughness(lions), Some(3));
    let i = ability_index(&s, sword, "tap or untap");
    let s = resolve_top(&activate(&s, P0, sword, i, vec![], Payment::from_pool()).unwrap());
    let s = if s.pending.is_some() {
        option(&s, P0, 1)
    } else {
        s
    };
    let s = if s.pending.is_some() {
        option(&s, P0, 0)
    } else {
        s
    };
    assert!(s.object(bears).unwrap().tapped);
    assert_eq!(s.power(bears), Some(4), "tapped: +2/+0");
    assert_eq!(s.power(lions), Some(2), "the Lions are untapped");
}

/// Nivix, Aerie of the Firemind: "{T}: Add {C}. {2}{U}{R}, {T}: Exile the top
/// card of your library. Until your next turn, you may cast it if it's an
/// instant or sorcery spell." A creature card can't be cast.
#[test]
fn nivix_exiles_the_top_card_and_lets_you_cast_an_instant() {
    let build = |top: OracleId| {
        Scenario::new()
            .battlefield(P0, &[NIVIX_AERIE_OF_THE_FIREMIND])
            .library(P0, &[top, PLAINS])
            .mana(P0, ManaType::Blue, 3)
            .mana(P0, ManaType::Red, 2)
            .build()
    };
    let s = build(SHOCK);
    let nivix = bf(&s, P0, &NIVIX_AERIE_OF_THE_FIREMIND);
    let i = ability_index(&s, nivix, "Exile the top card");
    let s = resolve_top(&activate(&s, P0, nivix, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.exile.len(), 1);
    let shock = s.exile[0];
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            shock,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 18);

    let s = build(GRIZZLY_BEARS);
    let nivix = bf(&s, P0, &NIVIX_AERIE_OF_THE_FIREMIND);
    let i = ability_index(&s, nivix, "Exile the top card");
    let s = resolve_top(&activate(&s, P0, nivix, i, vec![], Payment::from_pool()).unwrap());
    let bears = s.exile[0];
    assert!(cast_from(&s, P0, bears, vec![], Payment::from_pool()).is_err());
}

/// Orzhova, the Church of Deals: "{T}: Add {C}. {3}{W}{B}, {T}: Target player
/// loses 1 life and you gain 1 life."
#[test]
fn orzhova_drains_one() {
    let s = Scenario::new()
        .battlefield(P0, &[ORZHOVA_THE_CHURCH_OF_DEALS])
        .mana(P0, ManaType::White, 4)
        .mana(P0, ManaType::Black, 1)
        .build();
    let land = bf(&s, P0, &ORZHOVA_THE_CHURCH_OF_DEALS);
    let i = ability_index(&s, land, "loses 1 life");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            land,
            i,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P0).life, 21);
}

/// Skarrg, the Rage Pits: "{T}: Add {C}. {R}{G}, {T}: Target creature gets
/// +1/+1 and gains trample until end of turn."
#[test]
fn skarrg_pumps_and_gives_trample() {
    let s = Scenario::new()
        .battlefield(P0, &[SKARRG_THE_RAGE_PITS, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .build();
    let land = bf(&s, P0, &SKARRG_THE_RAGE_PITS);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, land, "+1/+1");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            land,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.power(bears), Some(3));
    assert!(s.has_keyword(bears, Keyword::Trample));
}
