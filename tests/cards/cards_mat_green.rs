//! Behaviour tests for the green March of the Machine: The Aftermath (MAT)
//! cards, each checked against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Open the Way: "X can't be greater than the number of players in the
/// game. Reveal cards from the top of your library until you reveal X land
/// cards. Put those land cards onto the battlefield tapped and the rest on
/// the bottom of your library in a random order."
#[test]
fn open_the_way_puts_x_lands_onto_the_battlefield_with_x_at_most_the_players() {
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 5)
        .hand(P0, &[OPEN_THE_WAY])
        .library(
            P0,
            &[GRIZZLY_BEARS, FOREST, LIGHTNING_BOLT, ISLAND, MOUNTAIN],
        )
        .build();
    let card = s.find_in_hand(P0, &OPEN_THE_WAY).unwrap();
    let with_x = |x: u32| {
        apply(
            &s,
            GameAction::cast(P0, card)
                .x(x)
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(with_x(3).is_err(), "two players in the game");

    let s = resolve_top(&with_x(2).unwrap());
    for land in [FOREST, ISLAND] {
        let id = s.find_on_battlefield(P0, &land).unwrap();
        assert!(s.object(id).unwrap().tapped);
    }
    assert!(s.find_on_battlefield(P0, &MOUNTAIN).is_none());
    assert_eq!(
        s.player(P0).library.len(),
        3,
        "Mountain and two on the bottom"
    );
    let top = s.object(s.player(P0).library[0]).unwrap();
    assert_eq!(top.card.oracle_id.as_ref(), Some(&MOUNTAIN));
}

/// Animist's Might: "This spell costs {2} less to cast if it targets a
/// legendary creature you control." and "Target creature you control deals
/// damage equal to twice its power to target creature or planeswalker you
/// don't control."
#[test]
fn animists_might_deals_twice_its_power_and_is_cheaper_with_a_legend() {
    let s = Scenario::new()
        .battlefield(P0, &[TAZRI_STALWART_SURVIVOR, GRIZZLY_BEARS])
        .battlefield(P1, &[SHIVAN_DRAGON, BEAR_CUB])
        .permanent(P1, test_jace())
        .hand(P0, &[ANIMISTS_MIGHT])
        .mana(P0, ManaType::Green, 1)
        .build();
    let tazri = s.find_on_battlefield(P0, &TAZRI_STALWART_SURVIVOR).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let dragon = s.find_on_battlefield(P1, &SHIVAN_DRAGON).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let jace = s.find_on_battlefield_named(P1, "Test Jace").unwrap();
    // Not legendary: {2}{G} costs too much for one mana.
    assert!(
        try_cast(
            &s,
            P0,
            &ANIMISTS_MIGHT,
            vec![Target::Object(bears), Target::Object(dragon)],
            Payment::from_pool()
        )
        .is_err()
    );
    // Only creatures and planeswalkers you don't control.
    assert!(
        try_cast(
            &s,
            P0,
            &ANIMISTS_MIGHT,
            vec![Target::Object(tazri), Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    // A legendary creature: {G}; Tazri has power 3, so 6 damage kills the
    // 5/5 Dragon.
    let after = resolve_top(&cast(
        &s,
        P0,
        &ANIMISTS_MIGHT,
        vec![Target::Object(tazri), Target::Object(dragon)],
        Payment::from_pool(),
    ));
    assert!(after.find_on_battlefield(P1, &SHIVAN_DRAGON).is_none());
    // The same legend targets a planeswalker: 6 damage to a 3-loyalty Jace.
    let after = resolve_top(&cast(
        &s,
        P0,
        &ANIMISTS_MIGHT,
        vec![Target::Object(tazri), Target::Object(jace)],
        Payment::from_pool(),
    ));
    assert!(after.find_on_battlefield_named(P1, "Test Jace").is_none());
    // Full price with a nonlegendary creature: twice 2 is 4 damage.
    let full = Scenario::new().mana(P0, ManaType::Green, 2).add_to(&s);
    let after = resolve_top(&cast(
        &full,
        P0,
        &ANIMISTS_MIGHT,
        vec![Target::Object(bears), Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert!(after.find_on_battlefield(P1, &BEAR_CUB).is_none());
}

/// Leyline Immersion: "Enchant legendary creature", "Enchanted creature has
/// ward {2} and '{T}: Add five mana in any combination of colors. Spend
/// this mana only to cast spells.'"
#[test]
fn leyline_immersion_gives_ward_and_spell_only_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[TAZRI_STALWART_SURVIVOR, GRIZZLY_BEARS, CLAY_STATUE])
        .hand(P0, &[LEYLINE_IMMERSION, LIGHTNING_BOLT])
        .mana(P0, ManaType::Green, 4)
        .build();
    let tazri = s.find_on_battlefield(P0, &TAZRI_STALWART_SURVIVOR).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    // Only a legendary creature can be enchanted.
    assert!(
        try_cast(
            &s,
            P0,
            &LEYLINE_IMMERSION,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &LEYLINE_IMMERSION,
        vec![Target::Object(tazri)],
        Payment::from_pool(),
    ));
    assert!(
        s.abilities_of(tazri)
            .iter()
            .any(|a| matches!(a, Ability::Triggered(t) if t.text.as_deref() == Some("Ward {2}"))),
        "enchanted creature has ward {{2}}"
    );
    let ability = s
        .abilities_of(tazri)
        .iter()
        .position(|a| {
            matches!(a, Ability::Activated(a)
                if a.mana_ability && a.text.is_none()
                    && matches!(&a.effect, Effect::ProduceMana { mana: ManaProduce::AnyCombination { colors_of: None, .. }, .. }))
        })
        .expect("the granted mana ability");
    let tapped = activate(
        &s,
        P0,
        tazri,
        ability,
        vec![],
        Payment {
            additional: vec![AdditionalCost::ManaCombination {
                source: tazri,
                ability,
                mana: vec![ManaType::Red; 5],
            }],
            ..Payment::default()
        },
    )
    .unwrap();
    assert_eq!(tapped.player(P0).mana_pool.get(ManaType::Red), 5);
    // Spend this mana only to cast spells: not on an ability.
    let statue = tapped.find_on_battlefield(P0, &CLAY_STATUE).unwrap();
    let regenerate = ability_index(&tapped, statue, "Regenerate");
    assert!(
        activate(
            &tapped,
            P0,
            statue,
            regenerate,
            vec![],
            Payment::from_pool()
        )
        .is_err()
    );
    let cast_it = try_cast(
        &tapped,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert!(cast_it.is_ok(), "the mana can cast a spell");
}

/// Nissa, Resurgent Animist: "Landfall — Whenever a land you control enters,
/// add one mana of any color. Then if this is the second time this ability
/// has resolved this turn, reveal cards from the top of your library until
/// you reveal an Elf or Elemental card. Put that card into your hand and the
/// rest on the bottom of your library in a random order."
#[test]
fn nissa_resurgent_animist_adds_mana_and_digs_on_the_second_landfall() {
    let s = Scenario::new()
        .battlefield(P0, &[NISSA_RESURGENT_ANIMIST])
        .hand(P0, &[FOREST, OPEN_THE_WAY])
        .library(
            P0,
            &[FOREST, GRIZZLY_BEARS, LLANOWAR_ELVES, SHIVAN_DRAGON, ISLAND],
        )
        .mana(P0, ManaType::Green, 3)
        .build();
    // First land: one mana of any color, no reveal.
    let s = play_land(&s, P0, &FOREST);
    let s = resolve_top(&s);
    let s = option(&s, P0, 0);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::White), 1);
    assert!(s.find_in_hand(P0, &LLANOWAR_ELVES).is_none());
    // Open the Way puts a land onto the battlefield: the second landfall.
    let card = s.find_in_hand(P0, &OPEN_THE_WAY).unwrap();
    let s = apply(
        &s,
        GameAction::cast(P0, card)
            .x(1)
            .payment(Payment::from_pool())
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    let s = resolve_top(&s);
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert!(
        s.find_in_hand(P0, &LLANOWAR_ELVES).is_some(),
        "the Elf is put into your hand"
    );
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_none());
    // The rest went to the bottom: Shivan Dragon and Island remain on top.
    assert_eq!(s.player(P0).library.len(), 4 - 1);
}

/// Tranquil Frillback: "When this creature enters, you may pay {G} up to
/// three times. When you pay this cost one or more times, choose up to that
/// many — • Destroy target artifact or enchantment. • Exile target player's
/// graveyard. • You gain 4 life."
#[test]
fn tranquil_frillback_pays_green_for_that_many_modes() {
    let build = || {
        Scenario::new()
            .battlefield(P1, &[SOL_RING])
            .graveyard(P1, &[GRIZZLY_BEARS])
            .hand(P0, &[TRANQUIL_FRILLBACK])
            .mana(P0, ManaType::Green, 6)
            .build()
    };
    // Pay {G}{G}: two modes (destroy the artifact and gain 4 life).
    let s = build();
    let s = cast(&s, P0, &TRANQUIL_FRILLBACK, vec![], Payment::from_pool());
    let s = resolve_top(&resolve_top(&s));
    let s = option(&s, P0, 2);
    let s = pay(&s, P0, Some(Payment::from_pool()));
    let sol_ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    let s = option(&option(&s, P0, 0), P0, 2);
    let s = choose_targets(&s, P0, vec![Target::Object(sol_ring)]);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P1, &SOL_RING).is_none());
    assert_eq!(s.player(P0).life, 24);
    assert!(
        s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some(),
        "that mode wasn't chosen"
    );
    // Pay {G}{G}{G}: all three modes, each with its own target.
    let s = build();
    let s = cast(&s, P0, &TRANQUIL_FRILLBACK, vec![], Payment::from_pool());
    let s = resolve_top(&resolve_top(&s));
    let s = option(&s, P0, 3);
    let s = pay(&s, P0, Some(Payment::from_pool()));
    let sol_ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    let s = option(&option(&option(&s, P0, 0), P0, 1), P0, 2);
    let s = choose_targets(&s, P0, vec![Target::Object(sol_ring), Target::Player(P1)]);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P1, &SOL_RING).is_none());
    // In the order written: the destroyed Sol Ring is exiled with the rest.
    assert!(s.player(P1).graveyard.is_empty());
    assert_eq!(s.player(P0).life, 24);
    // Declining the payment does nothing.
    let s = build();
    let s = cast(&s, P0, &TRANQUIL_FRILLBACK, vec![], Payment::from_pool());
    let s = resolve_top(&resolve_top(&s));
    let s = option(&s, P0, 0);
    assert!(s.stack.is_empty());
    assert_eq!(s.player(P0).life, 20);
}

/// Undercity Upheaval: "Distribute X +1/+1 counters among any number of
/// target creatures you control, where X is the number of creature cards in
/// your graveyard as you cast this spell. Creatures you control gain
/// vigilance until end of turn."
#[test]
fn undercity_upheaval_distributes_counters_and_grants_vigilance() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, BEAR_CUB, LLANOWAR_ELVES])
        .battlefield(P1, &[SHIVAN_DRAGON])
        .graveyard(P0, &[GRIZZLY_BEARS, SHIVAN_DRAGON, SHOCK])
        .hand(P0, &[UNDERCITY_UPHEAVAL])
        .mana(P0, ManaType::Green, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    let dragon = s.find_on_battlefield(P1, &SHIVAN_DRAGON).unwrap();
    // Two creature cards in the graveyard: X is 2.
    assert!(
        try_cast(
            &s,
            P0,
            &UNDERCITY_UPHEAVAL,
            vec![Target::Object(dragon)],
            Payment::from_pool()
        )
        .is_err(),
        "only creatures you control"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &UNDERCITY_UPHEAVAL,
        vec![Target::Object(bears), Target::Object(bears)],
        Payment::from_pool(),
    ));
    let plus = CounterKind::PlusOnePlusOne;
    assert_eq!(s.object(bears).unwrap().counter(&plus), 2);
    assert_eq!(s.object(cub).unwrap().counter(&plus), 0);
    for creature in [bears, cub, elves] {
        assert!(s.has_keyword(creature, Keyword::Vigilance));
    }
    assert!(
        !s.has_keyword(dragon, Keyword::Vigilance),
        "only creatures you control"
    );
}
