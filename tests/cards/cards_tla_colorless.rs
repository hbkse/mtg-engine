//! Behaviour tests for the colorless Avatar: The Last Airbender (TLA)
//! cards: each test casts, activates, triggers or attacks with the card and
//! checks the result against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// White Lotus Tile: "This artifact enters tapped"; "{T}: Add X mana of any
/// one color, where X is the greatest number of creatures you control that
/// have a creature type in common."
#[test]
fn white_lotus_tile_adds_mana_for_the_biggest_tribe() {
    let s = Scenario::new()
        .mana(P0, ManaType::Colorless, 4)
        .hand(P0, &[WHITE_LOTUS_TILE])
        .battlefield(P0, &[BEAR_CUB, BEAR_CUB, SAVANNAH_LIONS])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &WHITE_LOTUS_TILE,
        vec![],
        Payment::from_pool(),
    ));
    let tile = s.find_on_battlefield(P0, &WHITE_LOTUS_TILE).unwrap();
    assert!(s.object(tile).unwrap().tapped);

    let s = Scenario::new()
        .battlefield(P0, &[WHITE_LOTUS_TILE, BEAR_CUB, BEAR_CUB, SAVANNAH_LIONS])
        .build();
    let tile = s.find_on_battlefield(P0, &WHITE_LOTUS_TILE).unwrap();
    let s = activate_for_mana(&s, P0, tile, 1, Payment::default(), ManaType::Blue).unwrap();
    assert_eq!(s.player(P0).mana_pool.total(), 2, "two Bears");
}

/// The index of `id`'s Crew ability.
fn crew_index(s: &GameState, id: ObjectId) -> usize {
    s.abilities_of(id)
        .iter()
        .position(|a| matches!(a, Ability::Activated(a) if a.costs.iter().any(|c| matches!(c, Cost::Crew(_)))))
        .unwrap()
}

/// The index of `id`'s Equip ability.
fn equip_index(s: &GameState, id: ObjectId) -> usize {
    s.abilities_of(id)
        .iter()
        .position(|a| matches!(a, Ability::Equip(_)))
        .unwrap()
}

/// Barrels of Blasting Jelly: "{1}: Add one mana of any color. Activate
/// only once each turn."; "{5}, {T}, Sacrifice this artifact: It deals 5
/// damage to target creature."
#[test]
fn barrels_of_blasting_jelly_filters_once_and_blows_up() {
    let s = Scenario::new()
        .battlefield(P0, &[BARRELS_OF_BLASTING_JELLY])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let barrels = s
        .find_on_battlefield(P0, &BARRELS_OF_BLASTING_JELLY)
        .unwrap();
    let s = activate_for_mana(&s, P0, barrels, 0, Payment::from_pool(), ManaType::Red).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 1);
    assert_eq!(s.player(P0).mana_pool.total(), 2, "one {{C}} became {{R}}");
    assert!(
        activate_for_mana(&s, P0, barrels, 0, Payment::from_pool(), ManaType::Red).is_err(),
        "only once each turn"
    );

    let s = Scenario::new()
        .battlefield(P0, &[BARRELS_OF_BLASTING_JELLY])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let barrels = s
        .find_on_battlefield(P0, &BARRELS_OF_BLASTING_JELLY)
        .unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let index = ability_index(&s, barrels, "5 damage");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            barrels,
            index,
            vec![Target::Object(angel)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(
        s.find_in_graveyard(P0, &BARRELS_OF_BLASTING_JELLY)
            .is_some()
    );
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some(), "5 damage");
}

/// Bender's Waterskin: "Untap this artifact during each other player's
/// untap step."; "{T}: Add one mana of any color."
#[test]
fn benders_waterskin_untaps_on_other_turns() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[BENDERS_WATERSKIN, FOREST])
        .library(P1, &[FOREST])
        .build();
    let skin = s.find_on_battlefield(P0, &BENDERS_WATERSKIN).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Upkeep);
    assert!(
        !s.object(skin).unwrap().tapped,
        "untapped in P1's untap step"
    );
    assert!(s.object(forest).unwrap().tapped);
    assert_eq!(s.mana_choices(skin, 1).len(), 5);
}

/// Fire Nation Warship: "Reach"; "When this Vehicle dies, create a Clue
/// token."; "Crew 2".
#[test]
fn fire_nation_warship_crews_and_leaves_a_clue() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[FIRE_NATION_WARSHIP, BEAR_CUB, BARRELS_OF_BLASTING_JELLY],
        )
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let ship = s.find_on_battlefield(P0, &FIRE_NATION_WARSHIP).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(!s.is_creature(ship));
    let s = resolve_top(
        &activate(
            &s,
            P0,
            ship,
            crew_index(&s, ship),
            vec![],
            Payment {
                additional: vec![AdditionalCost::Tap(vec![bear])],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert!(s.is_creature(ship));
    assert_eq!((s.power(ship), s.toughness(ship)), (Some(4), Some(4)));
    assert!(s.has_keyword(ship, Keyword::Reach));

    // It dies: Barrels of Blasting Jelly deals it 5 damage.
    let barrels = s
        .find_on_battlefield(P0, &BARRELS_OF_BLASTING_JELLY)
        .unwrap();
    let index = ability_index(&s, barrels, "5 damage");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            barrels,
            index,
            vec![Target::Object(ship)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P0, &FIRE_NATION_WARSHIP).is_some());
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield_named(P0, "Clue Token").is_some());
}

/// Kyoshi Battle Fan: "When this Equipment enters, create a 1/1 white Ally
/// creature token, then attach this Equipment to it."; "Equipped creature
/// gets +1/+0."; "Equip {2}".
#[test]
fn kyoshi_battle_fan_arrives_with_an_ally() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[KYOSHI_BATTLE_FAN])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &KYOSHI_BATTLE_FAN,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let ally = s.find_on_battlefield_named(P0, "Ally Token").unwrap();
    let fan = s.find_on_battlefield(P0, &KYOSHI_BATTLE_FAN).unwrap();
    assert_eq!(s.object(fan).unwrap().attached_to, Some(ally));
    assert_eq!((s.power(ally), s.toughness(ally)), (Some(2), Some(1)));

    let s = resolve_top(
        &activate(
            &s,
            P0,
            fan,
            equip_index(&s, fan),
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.object(fan).unwrap().attached_to, Some(bear));
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(3), Some(2)));
    assert_eq!(s.power(ally), Some(1));
}

/// Meteor Sword: "When this Equipment enters, destroy target permanent.";
/// "Equipped creature gets +3/+3."; "Equip {3}".
#[test]
fn meteor_sword_destroys_a_permanent_and_pumps() {
    let s = Scenario::new()
        .battlefield(P1, &[FOREST])
        .hand(P0, &[METEOR_SWORD])
        .mana(P0, ManaType::Colorless, 7)
        .build();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let s = resolve_top(&cast(&s, P0, &METEOR_SWORD, vec![], Payment::from_pool()));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(forest)]));
    assert!(s.find_in_graveyard(P1, &FOREST).is_some(), "any permanent");

    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &METEOR_SWORD, P0, &BEAR_CUB)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(5), Some(5)));
}

/// Planetarium of Wan Shi Tong: "{1}, {T}: Scry 2."; "Whenever you scry or
/// surveil, look at the top card of your library. You may cast that card
/// without paying its mana cost. Do this only once each turn."
#[test]
fn planetarium_of_wan_shi_tong_casts_the_top_card_once_each_turn() {
    let setup = || {
        let s = Scenario::new()
            .battlefield(P0, &[PLANETARIUM_OF_WAN_SHI_TONG])
            .hand(P0, &[OPT])
            .library(P0, &[SERRA_ANGEL, FOREST, FOREST, FOREST])
            .mana(P0, ManaType::Colorless, 1)
            .build();
        let planetarium = s
            .find_on_battlefield(P0, &PLANETARIUM_OF_WAN_SHI_TONG)
            .unwrap();
        let index = ability_index(&s, planetarium, "Scry 2");
        let s = resolve_top(
            &activate(&s, P0, planetarium, index, vec![], Payment::from_pool()).unwrap(),
        );
        let s = keep_all(&s);
        assert_eq!(s.stack.len(), 1, "scrying triggers it");
        let s = resolve_top(&s);
        Scenario::new().mana(P0, ManaType::Blue, 1).add_to(&s)
    };
    // Cast: the Angel, free; a second scry this turn doesn't trigger.
    let s = setup();
    let angel = s.player(P0).library[0];
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::CastIfAble { card, free: true, optional: true, .. },
            ..
        }) if card == angel
    ));
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            angel,
            vec![],
            Payment {
                alternative: Some(AlternativeCost::WithoutPayingManaCost),
                ..Payment::default()
            },
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
    let s = resolve_top(&cast(&s, P0, &OPT, vec![], Payment::from_pool()));
    let s = keep_all(&s);
    assert!(s.stack.is_empty(), "done once this turn");

    // Declined: the next scry this turn triggers it again.
    let s = setup();
    let s = option(&s, P0, 0);
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_none());
    let s = resolve_top(&cast(&s, P0, &OPT, vec![], Payment::from_pool()));
    let s = keep_all(&s);
    assert_eq!(s.stack.len(), 1, "not done yet: it triggers again");
}

/// Trusty Boomerang: "Equipped creature has '{1}, {T}: Tap target
/// creature. Return Trusty Boomerang to its owner's hand.'"; "Equip {1}".
#[test]
fn trusty_boomerang_taps_and_comes_back() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &TRUSTY_BOOMERANG, P0, &BEAR_CUB)
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let index = ability_index(&s, bear, "Tap target creature");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            bear,
            index,
            vec![Target::Object(angel)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.object(angel).unwrap().tapped);
    assert!(s.object(bear).unwrap().tapped);
    assert!(s.find_in_hand(P0, &TRUSTY_BOOMERANG).is_some());
    assert!(s.find_on_battlefield(P0, &TRUSTY_BOOMERANG).is_none());
}

/// The Walls of Ba Sing Se: "Defender"; "Other permanents you control have
/// indestructible."
#[test]
fn the_walls_of_ba_sing_se_protect_your_other_permanents() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_WALLS_OF_BA_SING_SE, BEAR_CUB, FOREST])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let walls = s.find_on_battlefield(P0, &THE_WALLS_OF_BA_SING_SE).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    assert!(s.has_keyword(walls, Keyword::Defender));
    assert!(!s.has_keyword(walls, Keyword::Indestructible), "other");
    assert!(s.has_keyword(bear, Keyword::Indestructible));
    assert!(s.has_keyword(forest, Keyword::Indestructible));
    assert!(
        !s.has_keyword(angel, Keyword::Indestructible),
        "you control"
    );
    assert_eq!((s.power(walls), s.toughness(walls)), (Some(0), Some(30)));
}
