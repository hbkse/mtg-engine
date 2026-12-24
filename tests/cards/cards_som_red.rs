//! Behaviour tests for the red Scars of Mirrodin (SOM) cards: each test
//! casts, activates, triggers or attacks with the card and checks the
//! result against its oracle text and rulings.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Resolves the stack until it's empty or a decision is pending.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn sac(id: ObjectId) -> Payment {
    Payment {
        additional: vec![AdditionalCost::Sacrifice(id)],
        ..Payment::from_pool()
    }
}

/// Arc Trail: "deals 2 damage to any target and 1 damage to any other
/// target." The two targets must differ.
#[test]
fn arc_trail_deals_two_and_one_to_different_targets() {
    let s = Scenario::new()
        .hand(P0, &[ARC_TRAIL])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &ARC_TRAIL,
            vec![Target::Player(P1), Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &ARC_TRAIL,
        vec![Target::Object(bears), Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(s.player(P1).life, 19);
}

/// Assault Strobe: "Target creature gains double strike until end of turn."
#[test]
fn assault_strobe_grants_double_strike() {
    let s = Scenario::new()
        .hand(P0, &[ASSAULT_STROBE])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ASSAULT_STROBE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.has_keyword(bears, Keyword::DoubleStrike));
    let s = hit_unblocked(&s, bears);
    assert_eq!(s.player(P1).life, 16, "both strikes");
}

/// Barrage Ogre: "{T}, Sacrifice an artifact: This creature deals 2 damage
/// to any target."
#[test]
fn barrage_ogre_sacrifices_an_artifact_to_shoot() {
    let s = Scenario::new()
        .battlefield(P0, &[BARRAGE_OGRE, SOL_RING])
        .build();
    let ogre = s.find_on_battlefield(P0, &BARRAGE_OGRE).unwrap();
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    let i = ability_index(&s, ogre, "2 damage");
    assert!(
        activate(
            &s,
            P0,
            ogre,
            i,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err(),
        "an artifact must be sacrificed"
    );
    let s = resolve_top(&activate(&s, P0, ogre, i, vec![Target::Player(P1)], sac(ring)).unwrap());
    assert_eq!(s.player(P1).life, 18);
    assert!(s.find_on_battlefield(P0, &SOL_RING).is_none());
    assert!(s.object(ogre).unwrap().tapped);
}

/// Blade-Tribe Berserkers: "Metalcraft - When this creature enters, if you
/// control three or more artifacts, this creature gets +3/+3 and gains haste
/// until end of turn." Ruling: the bonus stays even if you lose artifacts.
#[test]
fn blade_tribe_berserkers_get_big_and_hasty_with_metalcraft() {
    let build = |rings: usize| {
        let mut mine = vec![];
        mine.extend(std::iter::repeat_n(SOL_RING, rings));
        Scenario::new()
            .hand(P0, &[BLADE_TRIBE_BERSERKERS, SHATTER])
            .battlefield(P0, &mine)
            .mana(P0, ManaType::Red, 3)
            .mana(P0, ManaType::Colorless, 3)
            .build()
    };
    let s = build(3);
    let s = resolve_top(&cast(
        &s,
        P0,
        &BLADE_TRIBE_BERSERKERS,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let b = s.find_on_battlefield(P0, &BLADE_TRIBE_BERSERKERS).unwrap();
    assert_eq!((s.power(b), s.toughness(b)), (Some(6), Some(6)));
    assert!(s.has_keyword(b, Keyword::Haste));
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHATTER,
        vec![Target::Object(ring)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(b), Some(6), "bonus stays");
    let s = build(2);
    let s = resolve_top(&cast(
        &s,
        P0,
        &BLADE_TRIBE_BERSERKERS,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.stack.is_empty(), "no trigger");
    let b = s.find_on_battlefield(P0, &BLADE_TRIBE_BERSERKERS).unwrap();
    assert_eq!(s.power(b), Some(3));
    assert!(!s.has_keyword(b, Keyword::Haste));
}

/// Cerebral Eruption: "Target opponent reveals the top card of their
/// library. Cerebral Eruption deals damage equal to the revealed card's mana
/// value to that player and each creature that player controls."
#[test]
fn cerebral_eruption_deals_damage_equal_to_the_top_cards_mana_value() {
    let s = Scenario::new()
        .hand(P0, &[CEREBRAL_ERUPTION])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .library(P1, &[HILL_GIANT, ISLAND])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CEREBRAL_ERUPTION,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 16, "Hill Giant has mana value 4");
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(
        s.find_on_battlefield(P1, &SERRA_ANGEL).is_none(),
        "4 damage on a 4/4"
    );
    let _ = angel;
    assert!(
        s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some(),
        "yours is safe"
    );
    assert!(s.find_in_graveyard(P0, &CEREBRAL_ERUPTION).is_some());
}

/// Cerebral Eruption ruling: a land on top has mana value 0, and the spell
/// returns to its owner's hand (not the graveyard).
#[test]
fn cerebral_eruption_returns_when_a_land_is_revealed() {
    let s = Scenario::new()
        .hand(P0, &[CEREBRAL_ERUPTION])
        .library(P1, &[ISLAND, HILL_GIANT])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CEREBRAL_ERUPTION,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 20);
    assert!(s.find_in_hand(P0, &CEREBRAL_ERUPTION).is_some());
    assert!(s.find_in_graveyard(P0, &CEREBRAL_ERUPTION).is_none());
}

/// Embersmith: "Whenever you cast an artifact spell, you may pay {1}. If you
/// do, this creature deals 1 damage to any target."
#[test]
fn embersmith_pings_when_you_pay() {
    let s = Scenario::new()
        .battlefield(P0, &[EMBERSMITH])
        .hand(P0, &[SOL_RING])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let c = cast(&s, P0, &SOL_RING, vec![], Payment::from_pool());
    let c = choose_targets(&c, P0, vec![Target::Player(P1)]);
    let c = resolve_top(&c);
    let paid = settle(&pay(&c, P0, Some(Payment::from_pool())));
    assert_eq!(paid.player(P1).life, 19);
    let declined = settle(&pay(&c, P0, None));
    assert_eq!(declined.player(P1).life, 20);
}

/// Ferrovore: "{R}, Sacrifice an artifact: This creature gets +3/+0 until
/// end of turn."
#[test]
fn ferrovore_pumps_by_sacrificing_an_artifact() {
    let s = Scenario::new()
        .battlefield(P0, &[FERROVORE, SOL_RING])
        .mana(P0, ManaType::Red, 1)
        .build();
    let f = s.find_on_battlefield(P0, &FERROVORE).unwrap();
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    let i = ability_index(&s, f, "+3/+0");
    let s = resolve_top(&activate(&s, P0, f, i, vec![], sac(ring)).unwrap());
    assert_eq!(s.power(f), Some(5));
    assert!(s.find_on_battlefield(P0, &SOL_RING).is_none());
}

/// Flameborn Hellion: "Haste. This creature attacks each combat if able."
#[test]
fn flameborn_hellion_must_attack() {
    let s = Scenario::new()
        .battlefield(P0, &[FLAMEBORN_HELLION])
        .build();
    let hellion = s.find_on_battlefield(P0, &FLAMEBORN_HELLION).unwrap();
    assert!(s.has_keyword(hellion, Keyword::Haste));
    let s = to_declare_attackers(&s);
    assert!(try_declare_attack(&s, P0, &[], P1).is_err(), "must attack");
    assert!(try_declare_attack(&s, P0, &[hellion], P1).is_ok());
}

/// Furnace Celebration: "Whenever you sacrifice another permanent, you may
/// pay {2}. If you do, this enchantment deals 2 damage to any target."
#[test]
fn furnace_celebration_pings_when_you_sacrifice_another_permanent() {
    let s = Scenario::new()
        .battlefield(P0, &[FURNACE_CELEBRATION, FUME_SPITTER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let spitter = s.find_on_battlefield(P0, &FUME_SPITTER).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, spitter, "Put a -1/-1 counter");
    let c = activate(
        &s,
        P0,
        spitter,
        i,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    )
    .unwrap();
    let c = choose_targets(&c, P0, vec![Target::Player(P1)]);
    let c = resolve_top(&c);
    let paid = settle(&pay(&c, P0, Some(Payment::from_pool())));
    assert_eq!(paid.player(P1).life, 18);
    let declined = settle(&pay(&c, P0, None));
    assert_eq!(declined.player(P1).life, 20);
}

/// Galvanic Blast: 2 damage to any target; "Metalcraft - 4 damage instead
/// if you control three or more artifacts."
#[test]
fn galvanic_blast_deals_four_with_metalcraft() {
    let build = |rings: usize| {
        let mut mine = vec![];
        mine.extend(std::iter::repeat_n(SOL_RING, rings));
        Scenario::new()
            .hand(P0, &[GALVANIC_BLAST])
            .battlefield(P0, &mine)
            .mana(P0, ManaType::Red, 1)
            .build()
    };
    let go = |s: &GameState| {
        resolve_top(&cast(
            s,
            P0,
            &GALVANIC_BLAST,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        ))
    };
    assert_eq!(go(&build(3)).player(P1).life, 16);
    assert_eq!(go(&build(2)).player(P1).life, 18);
}

/// Goblin Gaveleer: "Trample. This creature gets +2/+0 for each Equipment
/// attached to it." Ruling: in addition to the Equipment's own bonus.
#[test]
fn goblin_gaveleer_grows_per_attached_equipment() {
    let s = Scenario::new().battlefield(P0, &[GOBLIN_GAVELEER]).build();
    let g = s.find_on_battlefield(P0, &GOBLIN_GAVELEER).unwrap();
    assert!(s.has_keyword(g, Keyword::Trample));
    assert_eq!(s.power(g), Some(1));
    let s = Scenario::new()
        .battlefield(P0, &[GOBLIN_GAVELEER])
        .attached(P0, &LEONIN_SCIMITAR, P0, &GOBLIN_GAVELEER)
        .build();
    let g = s.find_on_battlefield(P0, &GOBLIN_GAVELEER).unwrap();
    assert_eq!(
        (s.power(g), s.toughness(g)),
        (Some(4), Some(2)),
        "+1/+1 and +2/+0"
    );
    let two = Scenario::new()
        .battlefield(P0, &[GOBLIN_GAVELEER])
        .attached(P0, &LEONIN_SCIMITAR, P0, &GOBLIN_GAVELEER)
        .attached(P1, &BONE_SAW, P0, &GOBLIN_GAVELEER)
        .build();
    let g = two.find_on_battlefield(P0, &GOBLIN_GAVELEER).unwrap();
    assert!(
        two.power(g).unwrap() >= 6,
        "any controller's Equipment counts"
    );
}

/// Hoard-Smelter Dragon: "{3}{R}: Destroy target artifact. This creature
/// gets +X/+0 until end of turn, where X is that artifact's mana value."
/// Ruling: it still gets the bonus if the artifact isn't destroyed.
#[test]
fn hoard_smelter_dragon_destroys_an_artifact_and_grows() {
    let s = Scenario::new()
        .battlefield(P0, &[HOARD_SMELTER_DRAGON])
        .battlefield(P1, &[LOXODON_WARHAMMER, DARKSTEEL_COLOSSUS])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let dragon = s.find_on_battlefield(P0, &HOARD_SMELTER_DRAGON).unwrap();
    let hammer = s.find_on_battlefield(P1, &LOXODON_WARHAMMER).unwrap();
    let colossus = s.find_on_battlefield(P1, &DARKSTEEL_COLOSSUS).unwrap();
    let i = ability_index(&s, dragon, "Destroy target artifact");
    let a = resolve_top(
        &activate(
            &s,
            P0,
            dragon,
            i,
            vec![Target::Object(hammer)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(a.find_on_battlefield(P1, &LOXODON_WARHAMMER).is_none());
    assert_eq!(a.power(dragon), Some(8), "5 + mana value 3");
    let b = resolve_top(
        &activate(
            &s,
            P0,
            dragon,
            i,
            vec![Target::Object(colossus)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(b.find_on_battlefield(P1, &DARKSTEEL_COLOSSUS).is_some());
    assert_eq!(
        b.power(dragon),
        Some(16),
        "5 + mana value 11 although indestructible"
    );
}

/// Koth of the Hammer: "+1: Untap target Mountain. It becomes a 4/4 red
/// Elemental creature until end of turn. It's still a land."
#[test]
fn koth_animates_a_mountain() {
    let s = Scenario::new()
        .battlefield(P0, &[KOTH_OF_THE_HAMMER])
        .battlefield_tapped(P0, &[MOUNTAIN])
        .build();
    let koth = s.find_on_battlefield(P0, &KOTH_OF_THE_HAMMER).unwrap();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let i = ability_index(&s, koth, "Untap target Mountain");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            koth,
            i,
            vec![Target::Object(mountain)],
            Payment::default(),
        )
        .unwrap(),
    );
    let o = s.object(mountain).unwrap();
    assert!(!o.tapped);
    let c = s.characteristics(mountain).unwrap();
    assert!(c.types.contains(&CardType::Creature) && c.types.contains(&CardType::Land));
    assert!(c.has_subtype("Elemental"));
    assert_eq!(c.colors, vec![Color::Red]);
    assert_eq!(
        (s.power(mountain), s.toughness(mountain)),
        (Some(4), Some(4))
    );
}

/// Koth's +1 targets Mountains only.
#[test]
fn koth_plus_one_needs_a_mountain() {
    let s = Scenario::new()
        .battlefield(P0, &[KOTH_OF_THE_HAMMER, FOREST])
        .build();
    let koth = s.find_on_battlefield(P0, &KOTH_OF_THE_HAMMER).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let i = ability_index(&s, koth, "Untap target Mountain");
    assert!(
        activate(
            &s,
            P0,
            koth,
            i,
            vec![Target::Object(forest)],
            Payment::default()
        )
        .is_err()
    );
}

/// Koth of the Hammer: "-2: Add {R} for each Mountain you control."
#[test]
fn koth_minus_two_adds_red_per_mountain() {
    let s = Scenario::new()
        .battlefield(P0, &[KOTH_OF_THE_HAMMER, MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[MOUNTAIN])
        .build();
    let koth = s.find_on_battlefield(P0, &KOTH_OF_THE_HAMMER).unwrap();
    let i = ability_index(&s, koth, "Add {R} for each Mountain");
    let s = resolve_top(&activate(&s, P0, koth, i, vec![], Payment::default()).unwrap());
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 2);
}

/// Koth of the Hammer: "-5: You get an emblem with 'Mountains you control
/// have {T}: This land deals 1 damage to any target.'" Ruling: it covers
/// Mountains that arrive later too.
#[test]
fn koth_emblem_lets_mountains_ping() {
    let s = Scenario::new()
        .battlefield(P0, &[KOTH_OF_THE_HAMMER, MOUNTAIN])
        .counters(P0, &KOTH_OF_THE_HAMMER, CounterKind::Loyalty, 3)
        .battlefield(P1, &[MOUNTAIN])
        .build();
    let koth = s.find_on_battlefield(P0, &KOTH_OF_THE_HAMMER).unwrap();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let theirs = s.find_on_battlefield(P1, &MOUNTAIN).unwrap();
    let i = ability_index(&s, koth, "emblem");
    let s = resolve_top(&activate(&s, P0, koth, i, vec![], Payment::default()).unwrap());
    let j = ability_index(&s, mountain, "deals 1 damage");
    let pinged = resolve_top(
        &activate(
            &s,
            P0,
            mountain,
            j,
            vec![Target::Player(P1)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(pinged.player(P1).life, 19);
    assert!(
        s.abilities_of(theirs)
            .iter()
            .all(|a| !matches!(a, Ability::Activated(a) if a.text.as_deref().is_some_and(|t| t.contains("deals 1 damage")))),
        "only your Mountains"
    );
}

/// Kuldotha Phoenix: "Flying, haste. Metalcraft - {4}: Return this card from
/// your graveyard to the battlefield. Activate only during your upkeep and
/// only if you control three or more artifacts."
#[test]
fn kuldotha_phoenix_returns_during_your_upkeep_with_metalcraft() {
    let build = |rings: usize| {
        let mut mine = vec![MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN];
        mine.extend(std::iter::repeat_n(SOL_RING, rings));
        Scenario::new()
            .active_player(P1)
            .step(Step::End)
            .battlefield(P0, &mine)
            .graveyard(P0, &[KULDOTHA_PHOENIX])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build()
    };
    let to_upkeep = |s: &GameState| {
        settle(&advance_until(s, |s| {
            s.turn.step == Step::Upkeep && s.turn.active_player == P0
        }))
    };
    let s = to_upkeep(&build(3));
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let s = activate_from_graveyard(
        &s,
        P0,
        &KULDOTHA_PHOENIX,
        "Return this card",
        Payment::tap(&mountains),
    );
    let phoenix = s.find_on_battlefield(P0, &KULDOTHA_PHOENIX).unwrap();
    assert!(s.has_keyword(phoenix, Keyword::Flying) && s.has_keyword(phoenix, Keyword::Haste));
    // Without metalcraft, or outside the upkeep: refused.
    let s = to_upkeep(&build(2));
    let id = s.find_in_graveyard(P0, &KULDOTHA_PHOENIX).unwrap();
    let i = ability_index(&s, id, "Return this card");
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    assert!(activate(&s, P0, id, i, vec![], Payment::tap(&mountains)).is_err());
    let s = build(3);
    let id = s.find_in_graveyard(P0, &KULDOTHA_PHOENIX).unwrap();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    assert!(activate(&s, P0, id, i, vec![], Payment::tap(&mountains)).is_err());
}

/// Kuldotha Rebirth: "As an additional cost, sacrifice an artifact. Create
/// three 1/1 red Goblin creature tokens."
#[test]
fn kuldotha_rebirth_trades_an_artifact_for_three_goblins() {
    let s = Scenario::new()
        .hand(P0, &[KULDOTHA_REBIRTH])
        .battlefield(P0, &[SOL_RING])
        .mana(P0, ManaType::Red, 1)
        .build();
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    let s = resolve_top(&cast(&s, P0, &KULDOTHA_REBIRTH, vec![], sac(ring)));
    assert!(s.find_on_battlefield(P0, &SOL_RING).is_none());
    let goblins = s
        .battlefield
        .iter()
        .filter(|id| {
            s.object(**id)
                .is_some_and(|o| o.card.name == "Goblin Token")
        })
        .count();
    assert_eq!(goblins, 3);
    let none = Scenario::new()
        .hand(P0, &[KULDOTHA_REBIRTH])
        .mana(P0, ManaType::Red, 1)
        .build();
    assert!(try_cast(&none, P0, &KULDOTHA_REBIRTH, vec![], Payment::from_pool()).is_err());
}

/// Melt Terrain: "Destroy target land. Melt Terrain deals 2 damage to that
/// land's controller."
#[test]
fn melt_terrain_destroys_a_land_and_hurts_its_controller() {
    let s = Scenario::new()
        .hand(P0, &[MELT_TERRAIN])
        .battlefield(P1, &[ISLAND])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let island = s.find_on_battlefield(P1, &ISLAND).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MELT_TERRAIN,
        vec![Target::Object(island)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &ISLAND).is_none());
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).life, 20);
}

/// Molten Psyche: "Each player shuffles the cards from their hand into their
/// library, then draws that many cards. Metalcraft - If you control three or
/// more artifacts, Molten Psyche deals damage to each opponent equal to the
/// number of cards that player has drawn this turn."
#[test]
fn molten_psyche_wheels_hands_and_burns_with_metalcraft() {
    let build = |rings: usize| {
        let mut mine = vec![];
        mine.extend(std::iter::repeat_n(SOL_RING, rings));
        Scenario::new()
            .hand(P0, &[MOLTEN_PSYCHE, GRIZZLY_BEARS])
            .hand(P1, &[ISLAND, FOREST, HILL_GIANT])
            .battlefield(P0, &mine)
            .unknown_library(P0, 6)
            .unknown_library(P1, 6)
            .mana(P0, ManaType::Red, 2)
            .mana(P0, ManaType::Colorless, 1)
            .build()
    };
    let go =
        |s: &GameState| resolve_top(&cast(s, P0, &MOLTEN_PSYCHE, vec![], Payment::from_pool()));
    let with = go(&build(3));
    assert_eq!(with.player(P0).hand.len(), 1, "drew as many as it shuffled");
    assert_eq!(with.player(P1).hand.len(), 3);
    assert_eq!(with.player(P1).life, 17, "three cards drawn");
    assert_eq!(with.player(P0).life, 20);
    let without = go(&build(2));
    assert_eq!(without.player(P1).hand.len(), 3);
    assert_eq!(without.player(P1).life, 20);
}

/// Molten Psyche ruling: with an empty hand a player still shuffles and
/// draws nothing.
#[test]
fn molten_psyche_with_empty_hands_draws_nothing() {
    let s = Scenario::new()
        .hand(P0, &[MOLTEN_PSYCHE])
        .battlefield(P0, &[SOL_RING, SOL_RING, SOL_RING])
        .unknown_library(P0, 4)
        .unknown_library(P1, 4)
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = resolve_top(&cast(&s, P0, &MOLTEN_PSYCHE, vec![], Payment::from_pool()));
    assert_eq!(s.player(P1).life, 20);
    assert_eq!(s.player(P1).library.len(), 4);
}

/// Ogre Geargrabber: "Whenever this creature attacks, gain control of target
/// Equipment an opponent controls until end of turn. Attach it to this
/// creature. When you lose control of that Equipment, unattach it."
#[test]
fn ogre_geargrabber_borrows_an_equipment_until_end_of_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[OGRE_GEARGRABBER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .attached(P1, &LEONIN_SCIMITAR, P1, &GRIZZLY_BEARS)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let ogre = s.find_on_battlefield(P0, &OGRE_GEARGRABBER).unwrap();
    let scimitar = s.find_on_battlefield(P1, &LEONIN_SCIMITAR).unwrap();
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[ogre], P1);
    let s = choose_targets(&s, P0, vec![Target::Object(scimitar)]);
    let s = settle(&s);
    let o = s.object(scimitar).unwrap();
    assert_eq!(o.controller, P0, "gained control");
    assert_eq!(o.attached_to, Some(ogre), "attached to the Ogre");
    assert_eq!(s.power(ogre), Some(5));
    // It goes back at end of turn and comes off the Ogre.
    let s = settle(&advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::Upkeep
    }));
    let o = s.object(scimitar).unwrap();
    assert_eq!(o.controller, P1);
    assert_eq!(o.attached_to, None);
}

/// Oxidda Daredevil: "Sacrifice an artifact: This creature gains haste until
/// end of turn."
#[test]
fn oxidda_daredevil_gains_haste_by_sacrificing_an_artifact() {
    let s = Scenario::new()
        .battlefield(P0, &[OXIDDA_DAREDEVIL, SOL_RING])
        .build();
    let d = s.find_on_battlefield(P0, &OXIDDA_DAREDEVIL).unwrap();
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    let i = ability_index(&s, d, "gains haste");
    let s = resolve_top(&activate(&s, P0, d, i, vec![], sac(ring)).unwrap());
    assert!(s.has_keyword(d, Keyword::Haste));
    assert!(s.find_on_battlefield(P0, &SOL_RING).is_none());
}

/// Oxidda Scrapmelter: "When this creature enters, destroy target artifact."
/// Ruling: mandatory, even if the only artifacts are yours.
#[test]
fn oxidda_scrapmelter_destroys_an_artifact() {
    let s = Scenario::new()
        .hand(P0, &[OXIDDA_SCRAPMELTER])
        .battlefield(P1, &[SOL_RING])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    let c = resolve_top(&cast(
        &s,
        P0,
        &OXIDDA_SCRAPMELTER,
        vec![],
        Payment::from_pool(),
    ));
    let c = settle(&choose_targets(&c, P0, vec![Target::Object(ring)]));
    assert!(c.find_on_battlefield(P1, &SOL_RING).is_none());
    let mine = Scenario::new()
        .hand(P0, &[OXIDDA_SCRAPMELTER])
        .battlefield(P0, &[SOL_RING])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let ring = mine.find_on_battlefield(P0, &SOL_RING).unwrap();
    let c = resolve_top(&cast(
        &mine,
        P0,
        &OXIDDA_SCRAPMELTER,
        vec![],
        Payment::from_pool(),
    ));
    let c = settle(&choose_targets(&c, P0, vec![Target::Object(ring)]));
    assert!(c.find_on_battlefield(P0, &SOL_RING).is_none());
}

/// Scoria Elemental: a vanilla 6/1.
#[test]
fn scoria_elemental_is_a_vanilla_six_one() {
    let s = Scenario::new().battlefield(P0, &[SCORIA_ELEMENTAL]).build();
    let id = s.find_on_battlefield(P0, &SCORIA_ELEMENTAL).unwrap();
    assert_eq!((s.power(id), s.toughness(id)), (Some(6), Some(1)));
}

/// Spikeshot Elder: "{1}{R}{R}: This creature deals damage equal to its
/// power to any target."
#[test]
fn spikeshot_elder_deals_damage_equal_to_its_power() {
    let s = Scenario::new()
        .battlefield(P0, &[SPIKESHOT_ELDER])
        .attached(P0, &LEONIN_SCIMITAR, P0, &SPIKESHOT_ELDER)
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let e = s.find_on_battlefield(P0, &SPIKESHOT_ELDER).unwrap();
    let i = ability_index(&s, e, "damage equal to its power");
    let s = resolve_top(
        &activate(&s, P0, e, i, vec![Target::Player(P1)], Payment::from_pool()).unwrap(),
    );
    assert_eq!(s.player(P1).life, 18, "power 2 with the Scimitar");
}

/// Tunnel Ignus: "Whenever a land enters under an opponent's control, if
/// that player had another land enter the battlefield under their control
/// this turn, this creature deals 3 damage to that player." Ruling: the
/// other land need not still be there; the first land doesn't trigger it.
#[test]
fn tunnel_ignus_punishes_a_second_land_in_a_turn() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[TUNNEL_IGNUS])
        .hand(P1, &[FOREST, RAMPANT_GROWTH])
        .library(P1, &[FOREST, FOREST, ISLAND])
        .mana(P1, ManaType::Green, 1)
        .mana(P1, ManaType::Colorless, 1)
        .build();
    let s = play_land(&s, P1, &FOREST);
    assert!(s.stack.is_empty(), "the first land: no trigger");
    assert_eq!(s.player(P1).life, 20);
    let s = resolve_top(&cast(&s, P1, &RAMPANT_GROWTH, vec![], Payment::from_pool()));
    let forest = find_in_library(&s, P1, &FOREST).unwrap();
    let s = choose(&s, P1, vec![forest]);
    let s = settle(&s);
    assert_eq!(s.player(P1).life, 17, "the second land");
    assert_eq!(s.player(P0).life, 20);
}

/// Tunnel Ignus ignores lands entering under its own controller's control.
#[test]
fn tunnel_ignus_ignores_your_own_lands() {
    let s = Scenario::new()
        .battlefield(P0, &[TUNNEL_IGNUS])
        .hand(P0, &[FOREST, RAMPANT_GROWTH])
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = play_land(&s, P0, &FOREST);
    let s = resolve_top(&cast(&s, P0, &RAMPANT_GROWTH, vec![], Payment::from_pool()));
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = settle(&choose(&s, P0, vec![forest]));
    assert_eq!(s.player(P0).life, 20);
    assert_eq!(s.player(P1).life, 20);
}

/// Vulshok Heartstoker: "When this creature enters, target creature gets
/// +2/+0 until end of turn."
#[test]
fn vulshok_heartstoker_pumps_a_creature() {
    let s = Scenario::new()
        .hand(P0, &[VULSHOK_HEARTSTOKER])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let c = resolve_top(&cast(
        &s,
        P0,
        &VULSHOK_HEARTSTOKER,
        vec![],
        Payment::from_pool(),
    ));
    let c = choose_targets(&c, P0, vec![Target::Object(bears)]);
    let c = resolve_top(&c);
    assert_eq!(c.power(bears), Some(4));
    assert_eq!(c.toughness(bears), Some(2));
}

/// Molten Psyche: every player's cards are shuffled in before anyone draws
/// (rule 608.2e).
#[test]
fn molten_psyche_shuffles_both_hands_before_the_draws() {
    let s = Scenario::new()
        .hand(P0, &[MOLTEN_PSYCHE, FOREST])
        .hand(P1, &[MOUNTAIN, MOUNTAIN])
        .graveyard(P0, &[DARKBLAST])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &MOLTEN_PSYCHE, vec![], Payment::from_pool()));
    // The first player's draw, which dredge may replace.
    assert!(s.pending.is_some());
    assert_eq!((s.player(P0).hand.len(), s.player(P1).hand.len()), (0, 0));
    let s = option(&s, P0, 0);
    assert_eq!((s.player(P0).hand.len(), s.player(P1).hand.len()), (1, 2));
}
