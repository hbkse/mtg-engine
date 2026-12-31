//! Behaviour tests for the white Final Fantasy (FIN) cards: each test
//! casts, activates, triggers or attacks with the card and checks the
//! result against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Zack Fair: "Zack Fair enters with a +1/+1 counter on it. {1}, Sacrifice
/// Zack Fair: Target creature you control gains indestructible until end
/// of turn. Put Zack Fair's counters on that creature and attach an
/// Equipment that was attached to Zack Fair to that creature." Cast, it's a
/// 1/2; with no Equipment, only the indestructible and the counter pass on.
/// (With an Equipment: `rules_object_filters`.)
#[test]
fn zack_fair_passes_on_his_counter_as_he_is_sacrificed() {
    let s = Scenario::new()
        .hand(P0, &[ZACK_FAIR])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::White, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &ZACK_FAIR, vec![], Payment::from_pool()));
    let zack = s.find_on_battlefield(P0, &ZACK_FAIR).unwrap();
    assert_eq!((s.power(zack), s.toughness(zack)), (Some(1), Some(2)));
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let i = ability_index(&s, zack, "Sacrifice Zack Fair");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            zack,
            i,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P0, &ZACK_FAIR).is_some());
    assert!(s.has_keyword(bear, Keyword::Indestructible));
    assert_eq!(s.power(bear), Some(3));
}

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn tokens_named(s: &GameState, p: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == p && o.card.is_token && o.card.name == name)
        .map(|o| o.id)
        .collect()
}

fn flashback() -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Flashback),
        ..Payment::from_pool()
    }
}

fn plus_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id)
        .map(|o| o.counter(&CounterKind::PlusOnePlusOne))
        .unwrap_or(0)
}

/// Casts a modal spell of player 0's from the pool, returning the result.
fn try_cast_mode(
    s: &GameState,
    card: &OracleId,
    targets: Vec<Target>,
    mode: usize,
) -> Result<GameState, InvalidAction> {
    let id = s.find_in_hand(P0, card).unwrap();
    apply(
        s,
        GameAction::cast(P0, id)
            .targets(targets)
            .payment(Payment::from_pool())
            .mode(Some(mode))
            .build(),
        &ApplyFlags::NONE,
    )
}

/// Resolves everything on the stack (no decisions expected).
fn resolve_all(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() {
        assert!(s.pending.is_none(), "unexpected decision {:?}", s.pending);
        s = resolve_top(&s);
    }
    s
}

/// Adelbert Steiner: "gets +1/+1 for each Equipment you control."
#[test]
fn adelbert_steiner_counts_your_equipment() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                ADELBERT_STEINER,
                ROCKET_POWERED_GOBLIN_GLIDER,
                WIZARDS_STAFF,
            ],
        )
        .battlefield(P1, &[SHREDDERS_ARMOR])
        .build();
    let adelbert = bf(&s, P0, &ADELBERT_STEINER);
    assert!(s.has_keyword(adelbert, Keyword::Lifelink));
    assert_eq!(
        (s.power(adelbert), s.toughness(adelbert)),
        (Some(4), Some(3))
    );
}

/// Aerith Gainsborough: "Whenever you gain life, put a +1/+1 counter on
/// Aerith Gainsborough."
#[test]
fn aerith_gainsborough_grows_when_you_gain_life() {
    let s = Scenario::new()
        .battlefield(P0, &[AERITH_GAINSBOROUGH])
        .hand(P0, &[BATTLE_MENU])
        .mana(P0, ManaType::White, 2)
        .build();
    let aerith = bf(&s, P0, &AERITH_GAINSBOROUGH);
    assert!(s.has_keyword(aerith, Keyword::Lifelink));
    let s = cast_mode(&s, P0, &BATTLE_MENU, vec![], Payment::from_pool(), Some(3));
    let s = resolve_all(&s);
    assert_eq!(s.player(P0).life, 24);
    assert_eq!(plus_counters(&s, aerith), 1);
}

/// Aerith Gainsborough: "When Aerith Gainsborough dies, put X +1/+1
/// counters on each legendary creature you control, where X is the number
/// of +1/+1 counters on Aerith Gainsborough."
#[test]
fn aerith_gainsborough_spreads_her_counters_to_your_legendary_creatures() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[AERITH_GAINSBOROUGH, ADELBERT_STEINER, BEAR_CUB])
        .battlefield(P1, &[ADELBERT_STEINER])
        .counters(P0, &AERITH_GAINSBOROUGH, CounterKind::PlusOnePlusOne, 2)
        .hand(P1, &[BATTLE_MENU])
        .mana(P1, ManaType::White, 2)
        .build();
    let aerith = bf(&s, P0, &AERITH_GAINSBOROUGH);
    let adelbert = bf(&s, P0, &ADELBERT_STEINER);
    let bear = bf(&s, P0, &BEAR_CUB);
    let theirs = bf(&s, P1, &ADELBERT_STEINER);
    let s = cast_mode(
        &s,
        P1,
        &BATTLE_MENU,
        vec![Target::Object(aerith)],
        Payment::from_pool(),
        Some(2),
    );
    let s = resolve_all(&s);
    assert!(s.find_in_graveyard(P0, &AERITH_GAINSBOROUGH).is_some());
    assert_eq!(plus_counters(&s, adelbert), 2);
    assert_eq!(plus_counters(&s, bear), 0, "not legendary");
    assert_eq!(plus_counters(&s, theirs), 0, "not yours");
}

/// Aerith Rescue Mission, "Take the Elevator": three Heroes.
#[test]
fn aerith_rescue_mission_creates_three_heroes() {
    let s = Scenario::new()
        .hand(P0, &[AERITH_RESCUE_MISSION])
        .mana(P0, ManaType::White, 4)
        .build();
    let s = resolve_all(&cast_mode(
        &s,
        P0,
        &AERITH_RESCUE_MISSION,
        vec![],
        Payment::from_pool(),
        Some(0),
    ));
    let heroes = tokens_named(&s, P0, "Hero Token");
    assert_eq!(heroes.len(), 3);
    let c = s.characteristics(heroes[0]).unwrap();
    assert_eq!((c.power, c.toughness), (Some(1), Some(1)));
    assert!(c.colors.is_empty());
}

/// Aerith Rescue Mission, "Take 59 Flights of Stairs": tap up to three
/// target creatures, a stun counter on one of them.
#[test]
fn aerith_rescue_mission_taps_three_and_stuns_one() {
    let s = Scenario::new()
        .hand(P0, &[AERITH_RESCUE_MISSION])
        .battlefield(P1, &[BEAR_CUB, SAVANNAH_LIONS, SERRA_ANGEL])
        .mana(P0, ManaType::White, 4)
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let targets = |ids: &[ObjectId]| ids.iter().map(|i| Target::Object(*i)).collect::<Vec<_>>();
    assert!(
        try_cast_mode(
            &s,
            &AERITH_RESCUE_MISSION,
            targets(&[bear, lions, angel, bear]),
            1,
        )
        .is_err(),
        "at most three targets"
    );
    let s = cast_mode(
        &s,
        P0,
        &AERITH_RESCUE_MISSION,
        targets(&[bear, lions, angel]),
        Payment::from_pool(),
        Some(1),
    );
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![angel]);
    for id in [bear, lions, angel] {
        assert!(s.object(id).unwrap().tapped);
    }
    let stun = CounterKind::Named("stun".into());
    assert_eq!(s.object(angel).unwrap().counter(&stun), 1);
    assert_eq!(s.object(bear).unwrap().counter(&stun), 0);
    assert_eq!(s.object(lions).unwrap().counter(&stun), 0);
}

/// Ambrosia Whiteheart: Flash; "When Ambrosia Whiteheart enters, you may
/// return another permanent you control to its owner's hand."
#[test]
fn ambrosia_whiteheart_may_return_another_permanent() {
    let s = Scenario::new()
        .hand(P0, &[AMBROSIA_WHITEHEART])
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS])
        .mana(P0, ManaType::White, 2)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast(
        &s,
        P0,
        &AMBROSIA_WHITEHEART,
        vec![],
        Payment::from_pool(),
    ));
    let ambrosia = bf(&s, P0, &AMBROSIA_WHITEHEART);
    assert!(s.has_keyword(ambrosia, Keyword::Flash));
    let s = resolve_top(&s);
    // Decline.
    let declined = option(&s, P0, 0);
    assert!(declined.pending.is_none());
    assert!(declined.find_on_battlefield(P0, &BEAR_CUB).is_some());
    // Accept: Ambrosia itself isn't a candidate ("another").
    let s = option(&s, P0, 1);
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseObjects { candidates, .. },
            ..
        }) => {
            assert_eq!(candidates.len(), 2);
            assert!(!candidates.contains(&ambrosia));
        }
        other => panic!("expected a choice, got {other:?}"),
    }
    let s = choose(&s, P0, vec![bear]);
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert!(s.find_on_battlefield(P0, &AMBROSIA_WHITEHEART).is_some());
}

/// Ambrosia Whiteheart, Landfall: +1/+0 until end of turn.
#[test]
fn ambrosia_whiteheart_landfall_gives_plus_one_power() {
    let s = Scenario::new()
        .battlefield(P0, &[AMBROSIA_WHITEHEART])
        .hand(P0, &[FOREST])
        .build();
    let ambrosia = bf(&s, P0, &AMBROSIA_WHITEHEART);
    let s = resolve_all(&play_land(&s, P0, &FOREST));
    assert_eq!(
        (s.power(ambrosia), s.toughness(ambrosia)),
        (Some(3), Some(2))
    );
}

/// Ashe: "Whenever Ashe attacks, look at the top five cards of your
/// library. You may reveal an artifact card from among them and put it into
/// your hand. Put the rest on the bottom of your library in a random order."
#[test]
fn ashe_takes_an_artifact_from_the_top_five() {
    let scenario = || {
        Scenario::new()
            .battlefield(P0, &[ASHE_PRINCESS_OF_DALMASCA])
            .library(
                P0,
                &[
                    FOREST,
                    SHREDDERS_ARMOR,
                    FOREST,
                    FOREST,
                    FOREST,
                    WIZARDS_STAFF,
                ],
            )
            .build()
    };
    let s = scenario();
    let ashe = bf(&s, P0, &ASHE_PRINCESS_OF_DALMASCA);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[ashe], P1);
    let s = resolve_top(&s);
    let armor = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => {
            assert_eq!(candidates.len(), 1, "only the artifact among the top five");
            candidates[0]
        }
        other => panic!("expected a choice, got {other:?}"),
    };
    let taken = choose(&s, P0, vec![armor]);
    assert!(taken.find_in_hand(P0, &SHREDDERS_ARMOR).is_some());
    assert_eq!(taken.player(P0).library.len(), 5);
    // The sixth card isn't looked at; the rest go to the bottom.
    let declined = choose(&s, P0, vec![]);
    assert!(declined.find_in_hand(P0, &SHREDDERS_ARMOR).is_none());
    assert_eq!(declined.player(P0).library.len(), 6);
}

/// Auron's Inspiration: "Attacking creatures get +2/+0 until end of turn."
#[test]
fn aurons_inspiration_pumps_attackers_only() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS, PLAINS, PLAINS, PLAINS])
        .hand(P0, &[AURONS_INSPIRATION])
        .build();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let bear = bf(&s, P0, &BEAR_CUB);
    let lions = bf(&s, P0, &SAVANNAH_LIONS);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bear], P1);
    let s = resolve_top(&cast(
        &s,
        P0,
        &AURONS_INSPIRATION,
        vec![],
        Payment::tap(&plains),
    ));
    assert_eq!(s.power(bear), Some(4));
    assert_eq!(s.power(lions), Some(2), "not attacking");
}

/// Auron's Inspiration: Flashback {2}{W}{W}.
#[test]
fn aurons_inspiration_has_flashback() {
    let s = Scenario::new()
        .graveyard(P0, &[AURONS_INSPIRATION])
        .mana(P0, ManaType::White, 4)
        .build();
    let card = s.find_in_graveyard(P0, &AURONS_INSPIRATION).unwrap();
    let s = cast_from(&s, P0, card, vec![], flashback()).unwrap();
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &AURONS_INSPIRATION).is_none());
    exiled(&s, &AURONS_INSPIRATION);
}

/// Battle Menu, Attack: a 2/2 white Knight token.
#[test]
fn battle_menu_attack_creates_a_knight() {
    let s = Scenario::new()
        .hand(P0, &[BATTLE_MENU])
        .mana(P0, ManaType::White, 2)
        .build();
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &BATTLE_MENU,
        vec![],
        Payment::from_pool(),
        Some(0),
    ));
    let knights = tokens_named(&s, P0, "Knight Token");
    assert_eq!(knights.len(), 1);
    let c = s.characteristics(knights[0]).unwrap();
    assert_eq!((c.power, c.toughness), (Some(2), Some(2)));
    assert_eq!(c.colors, vec![Color::White]);
}

/// Battle Menu, Ability: target creature gets +0/+4 until end of turn.
#[test]
fn battle_menu_ability_gives_plus_four_toughness() {
    let s = Scenario::new()
        .hand(P0, &[BATTLE_MENU])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::White, 2)
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &BATTLE_MENU,
        vec![Target::Object(bear)],
        Payment::from_pool(),
        Some(1),
    ));
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(2), Some(6)));
}

/// Battle Menu, Magic: destroy target creature with power 4 or greater.
#[test]
fn battle_menu_magic_destroys_a_big_creature() {
    let s = Scenario::new()
        .hand(P0, &[BATTLE_MENU])
        .battlefield(P1, &[BEAR_CUB, SERRA_ANGEL])
        .mana(P0, ManaType::White, 2)
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    assert!(
        try_cast_mode(&s, &BATTLE_MENU, vec![Target::Object(bear)], 2).is_err(),
        "power 2 is too small"
    );
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &BATTLE_MENU,
        vec![Target::Object(angel)],
        Payment::from_pool(),
        Some(2),
    ));
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
}

/// Battle Menu, Item: you gain 4 life.
#[test]
fn battle_menu_item_gains_four_life() {
    let s = Scenario::new()
        .hand(P0, &[BATTLE_MENU])
        .mana(P0, ManaType::White, 2)
        .build();
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &BATTLE_MENU,
        vec![],
        Payment::from_pool(),
        Some(3),
    ));
    assert_eq!(s.player(P0).life, 24);
}

/// Beatrix, Loyal General: "At the beginning of combat on your turn, you may
/// attach any number of Equipment you control to target creature you
/// control."
#[test]
fn beatrix_attaches_any_number_of_equipment() {
    let mut g = Game::from(
        Scenario::new()
            .battlefield(
                P0,
                &[
                    BEATRIX_LOYAL_GENERAL,
                    BEAR_CUB,
                    ROCKET_POWERED_GOBLIN_GLIDER,
                    WIZARDS_STAFF,
                ],
            )
            .battlefield(P1, &[SHREDDERS_ARMOR]),
    );
    let bear = g.bf(P0, &BEAR_CUB);
    let glider = g.bf(P0, &ROCKET_POWERED_GOBLIN_GLIDER);
    let staff = g.bf(P0, &WIZARDS_STAFF);
    let theirs = g.bf(P1, &SHREDDERS_ARMOR);
    g.advance_to(1, Step::BeginningOfCombat);
    g.act(GameAction::ChooseTargets {
        player: P0,
        targets: vec![Target::Object(bear)],
    });
    g.resolve_top();
    // Only your own Equipment is offered; attach both.
    match &g.s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseObjects { candidates, .. },
            ..
        }) => {
            assert!(candidates.contains(&glider) && candidates.contains(&staff));
            assert!(!candidates.contains(&theirs));
        }
        other => panic!("expected a choice, got {other:?}"),
    }
    g.act(GameAction::ChooseObjects {
        player: P0,
        objects: vec![glider, staff],
    });
    assert_eq!(g.s.object(glider).unwrap().attached_to, Some(bear));
    assert_eq!(g.s.object(staff).unwrap().attached_to, Some(bear));
}

/// Cloud, Midgar Mercenary: "When Cloud enters, search your library for an
/// Equipment card, reveal it, put it into your hand, then shuffle."
#[test]
fn cloud_midgar_mercenary_fetches_an_equipment() {
    let s = Scenario::new()
        .hand(P0, &[CLOUD_MIDGAR_MERCENARY])
        .library(P0, &[FOREST, WIZARDS_STAFF, BEAR_CUB])
        .mana(P0, ManaType::White, 2)
        .build();
    let staff = find_in_library(&s, P0, &WIZARDS_STAFF).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CLOUD_MIDGAR_MERCENARY,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => assert_eq!(candidates, &vec![staff], "Equipment cards only"),
        other => panic!("expected a search, got {other:?}"),
    }
    let s = choose(&s, P0, vec![staff]);
    assert!(s.find_in_hand(P0, &WIZARDS_STAFF).is_some());
}

/// Cloud, Midgar Mercenary: "As long as Cloud is equipped, if a triggered
/// ability of Cloud or an Equipment attached to it triggers, that ability
/// triggers an additional time."
#[test]
fn cloud_midgar_mercenary_doubles_the_triggers_of_his_equipment() {
    let attack_with_knife_on = |host: OracleId| {
        let s = Scenario::new()
            .battlefield(P0, &[CLOUD_MIDGAR_MERCENARY, BEAR_CUB])
            .attached(P0, &THROWING_KNIFE, P0, &host)
            .build();
        let cloud = bf(&s, P0, &CLOUD_MIDGAR_MERCENARY);
        let attacker = bf(&s, P0, &host);
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
        });
        let mut s = attack(&s, P0, &[attacker], P1);
        let _ = cloud;
        while matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
            s = choose_targets(&s, P0, vec![Target::Player(P1)]);
        }
        s.stack.len()
    };
    assert_eq!(attack_with_knife_on(CLOUD_MIDGAR_MERCENARY), 2, "equipped");
    assert_eq!(
        attack_with_knife_on(BEAR_CUB),
        1,
        "the Equipment is attached to another creature"
    );
}

/// Cloudbound Moogle: Flying; "When this creature enters, put a +1/+1
/// counter on target creature."
#[test]
fn cloudbound_moogle_puts_a_counter_on_target_creature() {
    let s = Scenario::new()
        .hand(P0, &[CLOUDBOUND_MOOGLE])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::White, 5)
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = resolve_top(&cast(
        &s,
        P0,
        &CLOUDBOUND_MOOGLE,
        vec![],
        Payment::from_pool(),
    ));
    let moogle = bf(&s, P0, &CLOUDBOUND_MOOGLE);
    assert!(s.has_keyword(moogle, Keyword::Flying));
    let s = choose_targets(&s, P0, vec![Target::Object(bear)]);
    let s = resolve_top(&s);
    assert_eq!(plus_counters(&s, bear), 1);
}

/// Cloudbound Moogle: "Plainscycling {2}".
#[test]
fn cloudbound_moogle_plainscycling() {
    let s = Scenario::new()
        .hand(P0, &[CLOUDBOUND_MOOGLE])
        .library(P0, &[SERRA_ANGEL, PLAINS])
        .mana(P0, ManaType::White, 2)
        .build();
    let me = s.find_in_hand(P0, &CLOUDBOUND_MOOGLE).unwrap();
    let i = s
        .abilities_of(me)
        .iter()
        .position(|a| matches!(a, Ability::Cycling { .. }))
        .unwrap();
    let s = resolve_top(&activate(&s, P0, me, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_graveyard(P0, &CLOUDBOUND_MOOGLE).is_some());
    let plains = s.player(P0).library[1];
    let s = choose(&s, P0, vec![plains]);
    assert!(s.find_in_hand(P0, &PLAINS).is_some());
}

/// Coeurl: "{1}{W}, {T}: Tap target nonenchantment creature."
#[test]
fn coeurl_taps_a_nonenchantment_creature() {
    let enchantment_creature = CardDefinition::creature(
        OracleId::new("test-enchantment-creature"),
        "Test Enchantment Creature",
        "{1}",
        &["Spirit"],
        1,
        1,
    )
    .also_type(CardType::Enchantment);
    let s = Scenario::new()
        .battlefield(P0, &[COEURL])
        .battlefield(P1, &[BEAR_CUB])
        .permanent(P1, enchantment_creature)
        .mana(P0, ManaType::White, 2)
        .build();
    let coeurl = bf(&s, P0, &COEURL);
    let bear = bf(&s, P1, &BEAR_CUB);
    let spirit = s
        .permanents()
        .find(|o| o.card.name == "Test Enchantment Creature")
        .unwrap()
        .id;
    let i = ability_index(&s, coeurl, "Tap target nonenchantment creature");
    assert!(
        activate(
            &s,
            P0,
            coeurl,
            i,
            vec![Target::Object(spirit)],
            Payment::from_pool()
        )
        .is_err(),
        "an enchantment creature"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            coeurl,
            i,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.object(bear).unwrap().tapped);
    assert!(s.object(coeurl).unwrap().tapped);
}

/// Crystal Fragments: "Equipped creature gets +1/+1."
#[test]
fn crystal_fragments_gives_plus_one_plus_one() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &CRYSTAL_FRAGMENTS_SUMMON_ALEXANDER, P0, &BEAR_CUB)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(3), Some(3)));
}

/// Crystal Fragments: "{5}{W}{W}: Exile this Equipment, then return it to
/// the battlefield transformed under its owner's control. Activate only as
/// a sorcery." Summon: Alexander chapters I, II: "Prevent all damage that
/// would be dealt to creatures you control this turn."
#[test]
fn crystal_fragments_transforms_into_alexander_which_prevents_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[CRYSTAL_FRAGMENTS_SUMMON_ALEXANDER, BEAR_CUB])
        .battlefield(P0, &[PLAINS; 7])
        .battlefield(P0, &[MOUNTAIN; 2])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .build();
    let fragments = bf(&s, P0, &CRYSTAL_FRAGMENTS_SUMMON_ALEXANDER);
    let bear = bf(&s, P0, &BEAR_CUB);
    let i = ability_index(&s, fragments, "{5}{W}{W}");
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let s = resolve_top(&activate(&s, P0, fragments, i, vec![], Payment::tap(&plains)).unwrap());
    let alexander = bf(&s, P0, &CRYSTAL_FRAGMENTS_SUMMON_ALEXANDER);
    assert_eq!(face_name(&s, alexander), "Summon: Alexander");
    assert_eq!(
        (s.power(alexander), s.toughness(alexander)),
        (Some(4), Some(3))
    );
    assert!(s.has_keyword(alexander, Keyword::Flying));
    // Chapter I is on the stack as it enters; damage to your creatures (and
    // only them) is then prevented this turn.
    let s = resolve_all(&s);
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bear)],
        Payment::tap(&mountains[..1]),
    ));
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some(), "prevented");
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::tap(&mountains[1..]),
    ));
    assert_eq!(s.player(P1).life, 17, "not prevented for the opponent");
}

/// Summon: Alexander, chapter III: "Tap all creatures your opponents
/// control." (Then the Saga is sacrificed, rule 715.4.)
#[test]
fn summon_alexander_chapter_three_taps_opposing_creatures() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[CRYSTAL_FRAGMENTS_SUMMON_ALEXANDER])
        .counters(
            P0,
            &CRYSTAL_FRAGMENTS_SUMMON_ALEXANDER,
            CounterKind::lore(),
            1,
        )
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB, SERRA_ANGEL])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let ours = bf(&s, P0, &BEAR_CUB);
    let s = advance_until(&s, |s| s.turn.number == 3 && !s.stack.is_empty());
    let s = resolve_all(&s);
    for id in s.find_all_on_battlefield(P1, &BEAR_CUB) {
        assert!(s.object(id).unwrap().tapped);
    }
    assert!(s.object(bf(&s, P1, &SERRA_ANGEL)).unwrap().tapped);
    assert!(!s.object(ours).unwrap().tapped, "only your opponents'");
    assert!(
        s.find_on_battlefield(P0, &CRYSTAL_FRAGMENTS_SUMMON_ALEXANDER)
            .is_none(),
        "sacrificed after chapter III"
    );
}

/// Delivery Moogle: Flying; "When this creature enters, search your
/// library and/or graveyard for an artifact card with mana value 2 or
/// less, reveal it, and put it into your hand. If you search your library
/// this way, shuffle."
#[test]
fn delivery_moogle_searches_library_and_or_graveyard_for_a_cheap_artifact() {
    let scenario = || {
        Scenario::new()
            .hand(P0, &[DELIVERY_MOOGLE])
            .library(P0, &[FOREST, WIZARDS_STAFF, MAGITEK_ARMOR])
            .graveyard(P0, &[THROWING_KNIFE])
            .mana(P0, ManaType::White, 4)
            .build()
    };
    let s = scenario();
    let staff = find_in_library(&s, P0, &WIZARDS_STAFF).unwrap();
    let armor = find_in_library(&s, P0, &MAGITEK_ARMOR).unwrap();
    let knife = s.find_in_graveyard(P0, &THROWING_KNIFE).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DELIVERY_MOOGLE,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.has_keyword(bf(&s, P0, &DELIVERY_MOOGLE), Keyword::Flying));
    let s = resolve_top(&s);
    // Both zones: the choice of where to search comes first.
    let both = option(&s, P0, 2);
    match &both.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => {
            assert!(candidates.contains(&staff) && candidates.contains(&knife));
            assert!(!candidates.contains(&armor), "mana value 4");
        }
        other => panic!("expected a search, got {other:?}"),
    }
    let taken = choose(&both, P0, vec![knife]);
    assert!(taken.find_in_hand(P0, &THROWING_KNIFE).is_some());
    // Graveyard only.
    let graveyard = option(&s, P0, 1);
    match &graveyard.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => assert_eq!(candidates, &vec![knife]),
        other => panic!("expected a search, got {other:?}"),
    }
}

/// Dion, Bahamut's Dominant: "During your turn, Dion and other Knights you
/// control have flying."
#[test]
fn dion_gives_knights_flying_during_your_turn() {
    let scenario = |active: PlayerId| {
        Scenario::new()
            .active_player(active)
            .battlefield(
                P0,
                &[
                    DION_BAHAMUTS_DOMINANT_BAHAMUT_WARDEN_OF_LIGHT,
                    ADELBERT_STEINER,
                    BEAR_CUB,
                ],
            )
            .battlefield(P1, &[ADELBERT_STEINER])
            .build()
    };
    let s = scenario(P0);
    let dion = bf(&s, P0, &DION_BAHAMUTS_DOMINANT_BAHAMUT_WARDEN_OF_LIGHT);
    assert!(s.has_keyword(dion, Keyword::Flying));
    assert!(s.has_keyword(bf(&s, P0, &ADELBERT_STEINER), Keyword::Flying));
    assert!(!s.has_keyword(bf(&s, P0, &BEAR_CUB), Keyword::Flying));
    assert!(!s.has_keyword(bf(&s, P1, &ADELBERT_STEINER), Keyword::Flying));
    let s = scenario(P1);
    let dion = bf(&s, P0, &DION_BAHAMUTS_DOMINANT_BAHAMUT_WARDEN_OF_LIGHT);
    assert!(!s.has_keyword(dion, Keyword::Flying), "only on your turn");
    assert!(!s.has_keyword(bf(&s, P0, &ADELBERT_STEINER), Keyword::Flying));
}

/// Dion, Bahamut's Dominant: "When Dion enters, create a 2/2 white Knight
/// creature token."
#[test]
fn dion_creates_a_knight_token_when_it_enters() {
    let s = Scenario::new()
        .hand(P0, &[DION_BAHAMUTS_DOMINANT_BAHAMUT_WARDEN_OF_LIGHT])
        .mana(P0, ManaType::White, 4)
        .build();
    let s = resolve_all(&cast(
        &s,
        P0,
        &DION_BAHAMUTS_DOMINANT_BAHAMUT_WARDEN_OF_LIGHT,
        vec![],
        Payment::from_pool(),
    ));
    let knights = tokens_named(&s, P0, "Knight Token");
    assert_eq!(knights.len(), 1);
    assert_eq!(
        (s.power(knights[0]), s.toughness(knights[0])),
        (Some(2), Some(2))
    );
}

/// Dion: "{4}{W}{W}, {T}: Exile Dion, then return it to the battlefield
/// transformed under its owner's control. Activate only as a sorcery."
/// Bahamut chapters I, II: "Put a +1/+1 counter on each other creature you
/// control. Those creatures gain flying until end of turn."
#[test]
fn dion_transforms_into_bahamut_which_pumps_your_other_creatures() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[DION_BAHAMUTS_DOMINANT_BAHAMUT_WARDEN_OF_LIGHT, BEAR_CUB],
        )
        .battlefield(P1, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::White, 6)
        .build();
    let dion = bf(&s, P0, &DION_BAHAMUTS_DOMINANT_BAHAMUT_WARDEN_OF_LIGHT);
    let bear = bf(&s, P0, &BEAR_CUB);
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let i = ability_index(&s, dion, "{4}{W}{W}, {T}");
    let s = resolve_top(&activate(&s, P0, dion, i, vec![], Payment::from_pool()).unwrap());
    let bahamut = bf(&s, P0, &DION_BAHAMUTS_DOMINANT_BAHAMUT_WARDEN_OF_LIGHT);
    assert_eq!(face_name(&s, bahamut), "Bahamut, Warden of Light");
    assert_eq!((s.power(bahamut), s.toughness(bahamut)), (Some(5), Some(5)));
    assert!(s.has_keyword(bahamut, Keyword::Flying));
    let s = resolve_all(&s);
    assert_eq!(plus_counters(&s, bear), 1);
    assert!(s.has_keyword(bear, Keyword::Flying));
    assert_eq!(plus_counters(&s, bahamut), 0, "each other creature");
    assert_eq!(plus_counters(&s, lions), 0, "yours only");
    assert!(!s.has_keyword(lions, Keyword::Flying));
}

/// Bahamut, Warden of Light, chapter III: "Destroy target permanent. Exile
/// Bahamut, then return it to the battlefield (front face up)."
#[test]
fn bahamut_chapter_three_destroys_a_permanent_and_returns_as_dion() {
    let scenario = || {
        Scenario::new()
            .battlefield_transformed(P0, &[DION_BAHAMUTS_DOMINANT_BAHAMUT_WARDEN_OF_LIGHT])
            .counters(
                P0,
                &DION_BAHAMUTS_DOMINANT_BAHAMUT_WARDEN_OF_LIGHT,
                CounterKind::lore(),
                1,
            )
            .battlefield(P1, &[SERRA_ANGEL])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build()
    };
    let s = scenario();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let s = choose_targets(&s, P0, vec![Target::Object(angel)]);
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    let dion = bf(&s, P0, &DION_BAHAMUTS_DOMINANT_BAHAMUT_WARDEN_OF_LIGHT);
    assert_eq!(face_name(&s, dion), "Dion, Bahamut's Dominant");
    // Dion entering again creates a Knight.
    let s = resolve_all(&s);
    assert_eq!(tokens_named(&s, P0, "Knight Token").len(), 1);

    // Destroying Bahamut itself: nothing is left to exile and return.
    let s = scenario();
    let bahamut = bf(&s, P0, &DION_BAHAMUTS_DOMINANT_BAHAMUT_WARDEN_OF_LIGHT);
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let s = choose_targets(&s, P0, vec![Target::Object(bahamut)]);
    let s = resolve_all(&s);
    assert!(
        s.find_on_battlefield(P0, &DION_BAHAMUTS_DOMINANT_BAHAMUT_WARDEN_OF_LIGHT)
            .is_none()
    );
    assert!(
        s.find_in_graveyard(P0, &DION_BAHAMUTS_DOMINANT_BAHAMUT_WARDEN_OF_LIGHT)
            .is_some()
    );
}

/// Dwarven Castle Guard: "When this creature dies, create a 1/1 colorless
/// Hero creature token."
#[test]
fn dwarven_castle_guard_leaves_a_hero() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[DWARVEN_CASTLE_GUARD])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .build();
    let guard = bf(&s, P0, &DWARVEN_CASTLE_GUARD);
    let s = resolve_all(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(guard)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &DWARVEN_CASTLE_GUARD).is_some());
    let heroes = tokens_named(&s, P0, "Hero Token");
    assert_eq!(heroes.len(), 1);
    assert_eq!(
        (s.power(heroes[0]), s.toughness(heroes[0])),
        (Some(1), Some(1))
    );
}

/// Fate of the Sun-Cryst: "This spell costs {2} less to cast if it targets
/// a tapped creature. Destroy target nonland permanent."
#[test]
fn fate_of_the_sun_cryst_is_cheaper_against_a_tapped_creature() {
    let s = Scenario::new()
        .hand(P0, &[FATE_OF_THE_SUN_CRYST])
        .battlefield_tapped(P1, &[SERRA_ANGEL, WIZARDS_STAFF])
        .battlefield(P1, &[BEAR_CUB, FOREST])
        .mana(P0, ManaType::White, 3)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let bear = bf(&s, P1, &BEAR_CUB);
    let staff = bf(&s, P1, &WIZARDS_STAFF);
    let forest = bf(&s, P1, &FOREST);
    let attempt = |t: ObjectId| {
        try_cast(
            &s,
            P0,
            &FATE_OF_THE_SUN_CRYST,
            vec![Target::Object(t)],
            Payment::from_pool(),
        )
    };
    assert!(attempt(bear).is_err(), "untapped: full cost");
    assert!(
        attempt(staff).is_err(),
        "a tapped artifact isn't a creature"
    );
    assert!(attempt(forest).is_err(), "a land");
    let after = resolve_top(&attempt(angel).unwrap());
    assert!(after.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
}

/// Fate of the Sun-Cryst at full cost destroys any nonland permanent.
#[test]
fn fate_of_the_sun_cryst_destroys_a_nonland_permanent() {
    let s = Scenario::new()
        .hand(P0, &[FATE_OF_THE_SUN_CRYST])
        .battlefield(P1, &[WIZARDS_STAFF])
        .mana(P0, ManaType::White, 5)
        .build();
    let staff = bf(&s, P1, &WIZARDS_STAFF);
    let s = resolve_top(&cast(
        &s,
        P0,
        &FATE_OF_THE_SUN_CRYST,
        vec![Target::Object(staff)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &WIZARDS_STAFF).is_some());
}

/// From Father to Son: "Search your library for a Vehicle card, reveal it,
/// and put it into your hand. If this spell was cast from a graveyard, put
/// that card onto the battlefield instead."
#[test]
fn from_father_to_son_fetches_a_vehicle() {
    let s = Scenario::new()
        .hand(P0, &[FROM_FATHER_TO_SON])
        .library(P0, &[FOREST, GREAT_GILDED_BOAT, BEAR_CUB])
        .mana(P0, ManaType::White, 2)
        .build();
    let boat = find_in_library(&s, P0, &GREAT_GILDED_BOAT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FROM_FATHER_TO_SON,
        vec![],
        Payment::from_pool(),
    ));
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => assert_eq!(candidates, &vec![boat], "Vehicles only"),
        other => panic!("expected a search, got {other:?}"),
    }
    let s = choose(&s, P0, vec![boat]);
    assert!(s.find_in_hand(P0, &GREAT_GILDED_BOAT).is_some());
}

/// From Father to Son: cast from a graveyard (flashback {4}{W}{W}{W}), the
/// Vehicle goes onto the battlefield instead.
#[test]
fn from_father_to_son_flashback_puts_the_vehicle_onto_the_battlefield() {
    let s = Scenario::new()
        .graveyard(P0, &[FROM_FATHER_TO_SON])
        .library(P0, &[FOREST, GREAT_GILDED_BOAT])
        .mana(P0, ManaType::White, 7)
        .build();
    let boat = find_in_library(&s, P0, &GREAT_GILDED_BOAT).unwrap();
    let card = s.find_in_graveyard(P0, &FROM_FATHER_TO_SON).unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], flashback()).unwrap());
    let s = choose(&s, P0, vec![boat]);
    assert!(s.find_on_battlefield(P0, &GREAT_GILDED_BOAT).is_some());
    assert!(s.find_in_hand(P0, &GREAT_GILDED_BOAT).is_none());
    exiled(&s, &FROM_FATHER_TO_SON);
}

/// G'raha Tia: Reach; "Whenever one or more other creatures and/or
/// artifacts you control die, draw a card. This ability triggers only once
/// each turn."
#[test]
fn graha_tia_draws_once_each_turn_when_your_other_permanents_die() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[GRAHA_TIA, BEAR_CUB, SAVANNAH_LIONS])
        .library(P0, &[FOREST; 3])
        .hand(P1, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 2)
        .build();
    let graha = bf(&s, P0, &GRAHA_TIA);
    assert!(s.has_keyword(graha, Keyword::Reach));
    let bear = bf(&s, P0, &BEAR_CUB);
    let lions = bf(&s, P0, &SAVANNAH_LIONS);
    let bolt = |s: &GameState, target: ObjectId| {
        resolve_all(&cast(
            s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Object(target)],
            Payment::from_pool(),
        ))
    };
    let s = bolt(&s, bear);
    assert_eq!(s.player(P0).hand.len(), 1, "drew");
    let s = bolt(&s, lions);
    assert_eq!(s.player(P0).hand.len(), 1, "only once each turn");
    assert!(s.find_on_battlefield(P0, &GRAHA_TIA).is_some());
}

/// Gaelicat: Flying, vigilance; "As long as you control two or more
/// artifacts, this creature gets +2/+0."
#[test]
fn gaelicat_gets_bigger_with_two_artifacts() {
    let s = Scenario::new()
        .battlefield(P0, &[GAELICAT, WIZARDS_STAFF])
        .battlefield(P1, &[SHREDDERS_ARMOR, THROWING_KNIFE])
        .build();
    let cat = bf(&s, P0, &GAELICAT);
    assert!(s.has_keyword(cat, Keyword::Flying) && s.has_keyword(cat, Keyword::Vigilance));
    assert_eq!(s.power(cat), Some(1), "one artifact; theirs don't count");
    let s = Scenario::new()
        .battlefield(P0, &[GAELICAT, WIZARDS_STAFF, SHREDDERS_ARMOR])
        .build();
    assert_eq!(s.power(bf(&s, P0, &GAELICAT)), Some(3));
}

/// Magitek Armor: "When this Vehicle enters, create a 1/1 colorless Hero
/// creature token." Crew 1.
#[test]
fn magitek_armor_creates_a_hero_and_crews() {
    let s = Scenario::new()
        .hand(P0, &[MAGITEK_ARMOR])
        .mana(P0, ManaType::White, 4)
        .build();
    let s = resolve_all(&cast(&s, P0, &MAGITEK_ARMOR, vec![], Payment::from_pool()));
    let heroes = tokens_named(&s, P0, "Hero Token");
    assert_eq!(heroes.len(), 1);
    let armor = bf(&s, P0, &MAGITEK_ARMOR);
    assert_eq!(s.power(armor), None, "not a creature yet");
    let crew = s
        .abilities_of(armor)
        .iter()
        .position(|a| matches!(a, Ability::Activated(x) if x.text.as_deref() == Some("Crew 1")))
        .unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            armor,
            crew,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Tap(heroes.clone())],
                ..Payment::default()
            },
        )
        .unwrap(),
    );
    assert_eq!((s.power(armor), s.toughness(armor)), (Some(4), Some(4)));
}

/// Magitek Infantry: "This creature gets +1/+0 as long as you control
/// another artifact."
#[test]
fn magitek_infantry_gets_plus_one_with_another_artifact() {
    let s = Scenario::new().battlefield(P0, &[MAGITEK_INFANTRY]).build();
    assert_eq!(s.power(bf(&s, P0, &MAGITEK_INFANTRY)), Some(1), "it alone");
    let s = Scenario::new()
        .battlefield(P0, &[MAGITEK_INFANTRY, WIZARDS_STAFF])
        .build();
    assert_eq!(s.power(bf(&s, P0, &MAGITEK_INFANTRY)), Some(2));
    let s = Scenario::new()
        .battlefield(P0, &[MAGITEK_INFANTRY])
        .battlefield(P1, &[WIZARDS_STAFF])
        .build();
    assert_eq!(s.power(bf(&s, P0, &MAGITEK_INFANTRY)), Some(1), "yours");
}

/// Magitek Infantry: "{2}{W}: Search your library for a card named Magitek
/// Infantry, put it onto the battlefield tapped, then shuffle."
#[test]
fn magitek_infantry_fetches_another_infantry_tapped() {
    let s = Scenario::new()
        .battlefield(P0, &[MAGITEK_INFANTRY])
        .library(P0, &[FOREST, MAGITEK_INFANTRY, BEAR_CUB])
        .mana(P0, ManaType::White, 3)
        .build();
    let first = bf(&s, P0, &MAGITEK_INFANTRY);
    let other = find_in_library(&s, P0, &MAGITEK_INFANTRY).unwrap();
    let i = ability_index(&s, first, "Search your library for a card named");
    let s = resolve_top(&activate(&s, P0, first, i, vec![], Payment::from_pool()).unwrap());
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => assert_eq!(candidates, &vec![other], "only a card by that name"),
        other => panic!("expected a search, got {other:?}"),
    }
    let s = choose(&s, P0, vec![other]);
    let infantry = s.find_all_on_battlefield(P0, &MAGITEK_INFANTRY);
    assert_eq!(infantry.len(), 2);
    let entered = *infantry.iter().find(|id| **id != first).unwrap();
    assert!(s.object(entered).unwrap().tapped);
}

/// The Crystal's Chosen: "Create four 1/1 colorless Hero creature tokens.
/// Then put a +1/+1 counter on each creature you control."
#[test]
fn the_crystals_chosen_creates_heroes_and_pumps_every_creature() {
    let s = Scenario::new()
        .hand(P0, &[THE_CRYSTALS_CHOSEN])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::White, 7)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &THE_CRYSTALS_CHOSEN,
        vec![],
        Payment::from_pool(),
    ));
    let heroes = tokens_named(&s, P0, "Hero Token");
    assert_eq!(heroes.len(), 4);
    for hero in heroes {
        assert_eq!((s.power(hero), s.toughness(hero)), (Some(2), Some(2)));
    }
    assert_eq!(plus_counters(&s, bear), 1);
    assert_eq!(plus_counters(&s, lions), 0);
}

/// Minwu, White Mage: Vigilance, lifelink; "Whenever you gain life, put a
/// +1/+1 counter on each Cleric you control."
#[test]
fn minwu_white_mage_grows_your_clerics_when_you_gain_life() {
    let s = Scenario::new()
        .battlefield(P0, &[MINWU_WHITE_MAGE, AERITH_GAINSBOROUGH, BEAR_CUB])
        .battlefield(P1, &[ROSA_RESOLUTE_WHITE_MAGE])
        .hand(P0, &[BATTLE_MENU])
        .mana(P0, ManaType::White, 2)
        .build();
    let minwu = bf(&s, P0, &MINWU_WHITE_MAGE);
    let aerith = bf(&s, P0, &AERITH_GAINSBOROUGH);
    let bear = bf(&s, P0, &BEAR_CUB);
    let rosa = bf(&s, P1, &ROSA_RESOLUTE_WHITE_MAGE);
    assert!(s.has_keyword(minwu, Keyword::Vigilance) && s.has_keyword(minwu, Keyword::Lifelink));
    let s = resolve_all(&cast_mode(
        &s,
        P0,
        &BATTLE_MENU,
        vec![],
        Payment::from_pool(),
        Some(3),
    ));
    // Minwu is a Cleric too; Aerith's own trigger adds a second counter.
    assert_eq!(plus_counters(&s, minwu), 1);
    assert_eq!(plus_counters(&s, aerith), 2);
    assert_eq!(plus_counters(&s, bear), 0, "not a Cleric");
    assert_eq!(plus_counters(&s, rosa), 0, "yours only");
}

/// Moogles' Valor: "For each creature you control, create a 1/2 white
/// Moogle creature token with lifelink. Then creatures you control gain
/// indestructible until end of turn."
#[test]
fn moogles_valor_makes_a_moogle_per_creature_and_protects_them() {
    let s = Scenario::new()
        .hand(P0, &[MOOGLES_VALOR])
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::White, 5)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_top(&cast(&s, P0, &MOOGLES_VALOR, vec![], Payment::from_pool()));
    let moogles = tokens_named(&s, P0, "Moogle Token");
    assert_eq!(moogles.len(), 2);
    let c = s.characteristics(moogles[0]).unwrap();
    assert_eq!((c.power, c.toughness), (Some(1), Some(2)));
    assert_eq!(c.colors, vec![Color::White]);
    assert!(s.has_keyword(moogles[0], Keyword::Lifelink));
    assert!(s.has_keyword(bear, Keyword::Indestructible));
    for m in moogles {
        assert!(s.has_keyword(m, Keyword::Indestructible), "new Moogles too");
    }
    assert!(!s.has_keyword(angel, Keyword::Indestructible));
}

/// Moogles' Valor with no creatures creates nothing.
#[test]
fn moogles_valor_without_creatures_creates_nothing() {
    let s = Scenario::new()
        .hand(P0, &[MOOGLES_VALOR])
        .mana(P0, ManaType::White, 5)
        .build();
    let s = resolve_top(&cast(&s, P0, &MOOGLES_VALOR, vec![], Payment::from_pool()));
    assert!(tokens_named(&s, P0, "Moogle Token").is_empty());
}

/// Activates a modal ability with the chosen mode.
fn activate_mode(
    s: &GameState,
    source: ObjectId,
    index: usize,
    targets: Vec<Target>,
    mode: usize,
) -> Result<GameState, InvalidAction> {
    apply(
        s,
        GameAction::activate(P0, source, index)
            .targets(targets)
            .payment(Payment::from_pool())
            .mode(mode)
            .build(),
        &ApplyFlags::NONE,
    )
}

fn tribal(name: &str, subtype: &str) -> CardDefinition {
    CardDefinition::creature(
        OracleId::new(format!("test-{name}")),
        name,
        "{1}",
        &[subtype],
        1,
        1,
    )
}

/// Phoenix Down: "{1}{W}, {T}, Exile this artifact: Choose one — • Return
/// target creature card with mana value 4 or less from your graveyard to
/// the battlefield tapped."
#[test]
fn phoenix_down_returns_a_cheap_creature_tapped() {
    let s = Scenario::new()
        .battlefield(P0, &[PHOENIX_DOWN])
        .graveyard(P0, &[BEAR_CUB, SERRA_ANGEL])
        .mana(P0, ManaType::White, 2)
        .build();
    let down = bf(&s, P0, &PHOENIX_DOWN);
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let i = ability_index(&s, down, "Exile this artifact");
    assert!(
        activate_mode(&s, down, i, vec![Target::Object(angel)], 0).is_err(),
        "mana value 5"
    );
    let s = resolve_top(&activate_mode(&s, down, i, vec![Target::Object(bear)], 0).unwrap());
    let returned = bf(&s, P0, &BEAR_CUB);
    assert!(s.object(returned).unwrap().tapped);
    assert!(s.find_on_battlefield(P0, &PHOENIX_DOWN).is_none());
    exiled(&s, &PHOENIX_DOWN);
}

/// Phoenix Down: "• Exile target Skeleton, Spirit, or Zombie."
#[test]
fn phoenix_down_exiles_a_skeleton_spirit_or_zombie() {
    let s = Scenario::new()
        .battlefield(P0, &[PHOENIX_DOWN])
        .battlefield(P1, &[BEAR_CUB])
        .permanent(P1, tribal("Test Skeleton", "Skeleton"))
        .permanent(P1, tribal("Test Spirit", "Spirit"))
        .permanent(P1, tribal("Test Zombie", "Zombie"))
        .mana(P0, ManaType::White, 2)
        .build();
    let down = bf(&s, P0, &PHOENIX_DOWN);
    let named = |n: &str| s.permanents().find(|o| o.card.name == n).unwrap().id;
    let bear = bf(&s, P1, &BEAR_CUB);
    let i = ability_index(&s, down, "Exile this artifact");
    assert!(
        activate_mode(&s, down, i, vec![Target::Object(bear)], 1).is_err(),
        "a Bear"
    );
    for n in ["Test Skeleton", "Test Spirit", "Test Zombie"] {
        let t = named(n);
        let after = resolve_top(&activate_mode(&s, down, i, vec![Target::Object(t)], 1).unwrap());
        assert!(!after.permanents().any(|o| o.card.name == n), "{n} exiled");
    }
}

/// Rosa, Resolute White Mage: Reach; "At the beginning of combat on your
/// turn, put a +1/+1 counter on target creature you control. It gains
/// lifelink until end of turn."
#[test]
fn rosa_puts_a_counter_and_lifelink_on_a_creature_at_combat() {
    let mut g = Game::from(
        Scenario::new()
            .battlefield(P0, &[ROSA_RESOLUTE_WHITE_MAGE, BEAR_CUB])
            .battlefield(P1, &[SAVANNAH_LIONS]),
    );
    let rosa = g.bf(P0, &ROSA_RESOLUTE_WHITE_MAGE);
    let bear = g.bf(P0, &BEAR_CUB);
    let lions = g.bf(P1, &SAVANNAH_LIONS);
    assert!(g.s.has_keyword(rosa, Keyword::Reach));
    g.advance_to(1, Step::BeginningOfCombat);
    assert!(
        !g.rejected(GameAction::ChooseTargets {
            player: P0,
            targets: vec![Target::Object(lions)],
        })
        .to_string()
        .is_empty(),
        "yours only"
    );
    g.act(GameAction::ChooseTargets {
        player: P0,
        targets: vec![Target::Object(bear)],
    });
    g.resolve_top();
    assert_eq!(plus_counters(&g.s, bear), 1);
    assert!(g.s.has_keyword(bear, Keyword::Lifelink));
    assert!(!g.s.has_keyword(rosa, Keyword::Lifelink));
}

/// Sidequest: Catch a Fish: "At the beginning of your upkeep, look at the
/// top card of your library. If it's an artifact or creature card, you may
/// reveal it and put it into your hand. If you put a card into your hand
/// this way, create a Food token and transform this enchantment."
#[test]
fn sidequest_catch_a_fish_takes_a_creature_creates_food_and_transforms() {
    let scenario = |top: OracleId| {
        Game::from(
            Scenario::new()
                .battlefield(P0, &[SIDEQUEST_CATCH_A_FISH_COOKING_CAMPSITE])
                .library(P0, &[top, FOREST, FOREST, FOREST])
                .unknown_library(P1, 5),
        )
    };
    // A creature card, taken.
    let mut g = scenario(BEAR_CUB);
    g.advance_to(3, Step::Upkeep);
    g.resolve_top();
    let quest = g.bf(P0, &SIDEQUEST_CATCH_A_FISH_COOKING_CAMPSITE);
    g.act(GameAction::ChooseObjects {
        player: P0,
        objects: vec![g.s.player(P0).library[0]],
    });
    assert!(g.s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert_eq!(tokens_named(&g.s, P0, "Food Token").len(), 1);
    assert_eq!(face_name(&g.s, quest), "Cooking Campsite");

    // A creature card, declined: no Food, no transform.
    let mut g = scenario(BEAR_CUB);
    g.advance_to(3, Step::Upkeep);
    g.resolve_top();
    g.act(GameAction::ChooseObjects {
        player: P0,
        objects: vec![],
    });
    let quest = g.bf(P0, &SIDEQUEST_CATCH_A_FISH_COOKING_CAMPSITE);
    assert!(g.s.find_in_hand(P0, &BEAR_CUB).is_none());
    assert!(tokens_named(&g.s, P0, "Food Token").is_empty());
    assert_eq!(face_name(&g.s, quest), "Sidequest: Catch a Fish");

    // An artifact card is a legal pick too.
    let mut g = scenario(WIZARDS_STAFF);
    g.advance_to(3, Step::Upkeep);
    g.resolve_top();
    g.act(GameAction::ChooseObjects {
        player: P0,
        objects: vec![g.s.player(P0).library[0]],
    });
    assert!(g.s.find_in_hand(P0, &WIZARDS_STAFF).is_some());

    // A land card: nothing to take, so nothing happens.
    let mut g = scenario(FOREST);
    g.advance_to(3, Step::Upkeep);
    g.resolve_top();
    let quest = g.bf(P0, &SIDEQUEST_CATCH_A_FISH_COOKING_CAMPSITE);
    assert_eq!(face_name(&g.s, quest), "Sidequest: Catch a Fish");
    assert!(tokens_named(&g.s, P0, "Food Token").is_empty());
}

/// Cooking Campsite: "{T}: Add {W}." and "{3}, {T}, Sacrifice an artifact:
/// Put a +1/+1 counter on each creature you control. Activate only as a
/// sorcery."
#[test]
fn cooking_campsite_pumps_your_creatures_by_sacrificing_an_artifact() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[SIDEQUEST_CATCH_A_FISH_COOKING_CAMPSITE])
        .battlefield(P0, &[WIZARDS_STAFF, BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let camp = bf(&s, P0, &SIDEQUEST_CATCH_A_FISH_COOKING_CAMPSITE);
    let staff = bf(&s, P0, &WIZARDS_STAFF);
    let bear = bf(&s, P0, &BEAR_CUB);
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let mana_i = s
        .abilities_of(camp)
        .iter()
        .position(|a| matches!(a, Ability::Activated(x) if x.mana_ability))
        .unwrap();
    let added = activate(&s, P0, camp, mana_i, vec![], Payment::default()).unwrap();
    assert_eq!(added.player(P0).mana_pool.get(ManaType::White), 1);

    let i = ability_index(&s, camp, "Sacrifice an artifact");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            camp,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(staff)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P0, &WIZARDS_STAFF).is_some());
    assert_eq!(plus_counters(&s, bear), 1);
    assert_eq!(plus_counters(&s, lions), 0);
}

/// Slash of Light: "deals damage equal to the number of creatures you
/// control plus the number of Equipment you control to target creature."
#[test]
fn slash_of_light_counts_creatures_and_equipment() {
    let s = Scenario::new()
        .hand(P0, &[SLASH_OF_LIGHT])
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS, WIZARDS_STAFF])
        .battlefield(P1, &[SERRA_ANGEL, SHREDDERS_ARMOR])
        .mana(P0, ManaType::White, 2)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SLASH_OF_LIGHT,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert_eq!(
        s.object(angel).unwrap().damage,
        3,
        "two creatures + one Equipment"
    );
}

/// Snow Villiers: Vigilance; "power is equal to the number of creatures
/// you control."
#[test]
fn snow_villiers_power_is_your_creature_count() {
    let s = Scenario::new()
        .battlefield(P0, &[SNOW_VILLIERS])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let snow = bf(&s, P0, &SNOW_VILLIERS);
    assert!(s.has_keyword(snow, Keyword::Vigilance));
    assert_eq!((s.power(snow), s.toughness(snow)), (Some(1), Some(3)));
    let s = Scenario::new()
        .battlefield(P0, &[SNOW_VILLIERS, BEAR_CUB, SAVANNAH_LIONS])
        .build();
    assert_eq!(s.power(bf(&s, P0, &SNOW_VILLIERS)), Some(3));
}

/// Stiltzkin, Moogle Merchant: "{2}, {T}: Target opponent gains control of
/// another target permanent you control. If they do, you draw a card."
#[test]
fn stiltzkin_gives_a_permanent_away_and_draws() {
    let s = Scenario::new()
        .battlefield(P0, &[STILTZKIN_MOOGLE_MERCHANT, BEAR_CUB])
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::White, 2)
        .build();
    let stiltzkin = bf(&s, P0, &STILTZKIN_MOOGLE_MERCHANT);
    let bear = bf(&s, P0, &BEAR_CUB);
    assert!(s.has_keyword(stiltzkin, Keyword::Lifelink));
    let i = ability_index(&s, stiltzkin, "Target opponent gains control");
    assert!(
        activate(
            &s,
            P0,
            stiltzkin,
            i,
            vec![Target::Player(P1), Target::Object(stiltzkin)],
            Payment::from_pool()
        )
        .is_err(),
        "another permanent"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            stiltzkin,
            i,
            vec![Target::Player(P1), Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.object(bear).unwrap().controller, P1);
    assert_eq!(s.player(P0).hand.len(), 1, "drew a card");
}

/// Summon: Choco/Mog: Saga creature; chapters I-IV "Other creatures you
/// control get +1/+0 until end of turn."
#[test]
fn summon_choco_mog_pumps_your_other_creatures() {
    let s = Scenario::new()
        .hand(P0, &[SUMMON_CHOCO_MOG])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::White, 3)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let s = resolve_all(&cast(
        &s,
        P0,
        &SUMMON_CHOCO_MOG,
        vec![],
        Payment::from_pool(),
    ));
    let choco = bf(&s, P0, &SUMMON_CHOCO_MOG);
    assert_eq!((s.power(choco), s.toughness(choco)), (Some(3), Some(3)));
    assert_eq!(s.power(bear), Some(3));
    assert_eq!(s.power(lions), Some(2), "yours only");
}

/// Summon: Knights of Round: "I, II, III, IV — Create three 2/2 white
/// Knight creature tokens."
#[test]
fn summon_knights_of_round_creates_three_knights() {
    let s = Scenario::new()
        .hand(P0, &[SUMMON_KNIGHTS_OF_ROUND])
        .mana(P0, ManaType::White, 8)
        .build();
    let s = resolve_all(&cast(
        &s,
        P0,
        &SUMMON_KNIGHTS_OF_ROUND,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(tokens_named(&s, P0, "Knight Token").len(), 3);
    let saga = bf(&s, P0, &SUMMON_KNIGHTS_OF_ROUND);
    assert!(s.has_keyword(saga, Keyword::Indestructible));
    assert_eq!((s.power(saga), s.toughness(saga)), (Some(3), Some(3)));
}

/// Summon: Knights of Round, chapter V: "Other creatures you control get
/// +2/+2 until end of turn. Put an indestructible counter on each of them."
#[test]
fn summon_knights_of_round_chapter_five_pumps_and_protects() {
    let s = Scenario::new()
        .battlefield(P0, &[SUMMON_KNIGHTS_OF_ROUND, BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .counters(P0, &SUMMON_KNIGHTS_OF_ROUND, CounterKind::lore(), 3)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let s = advance_until(&s, |s| s.turn.number == 3 && !s.stack.is_empty());
    let s = resolve_all(&s);
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(4), Some(4)));
    assert_eq!(
        s.object(bear)
            .unwrap()
            .counter(&CounterKind::Named("indestructible".into())),
        1
    );
    assert!(s.has_keyword(bear, Keyword::Indestructible));
    assert_eq!(s.power(lions), Some(2), "yours only");
    assert!(
        s.find_on_battlefield(P0, &SUMMON_KNIGHTS_OF_ROUND)
            .is_none(),
        "sacrificed after V"
    );
}

/// Summon: Primal Garuda, chapter I: "This creature deals 4 damage to
/// target tapped creature an opponent controls."
#[test]
fn summon_primal_garuda_chapter_one_hits_a_tapped_opposing_creature() {
    let s = Scenario::new()
        .hand(P0, &[SUMMON_PRIMAL_GARUDA])
        .battlefield_tapped(P1, &[SERRA_ANGEL])
        .battlefield(P1, &[BEAR_CUB])
        .battlefield_tapped(P0, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::White, 4)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let bear = bf(&s, P1, &BEAR_CUB);
    let lions = bf(&s, P0, &SAVANNAH_LIONS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SUMMON_PRIMAL_GARUDA,
        vec![],
        Payment::from_pool(),
    ));
    let garuda = bf(&s, P0, &SUMMON_PRIMAL_GARUDA);
    assert!(s.has_keyword(garuda, Keyword::Flying));
    for illegal in [bear, lions] {
        assert!(
            apply(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![Target::Object(illegal)],
                },
                &ApplyFlags::NONE
            )
            .is_err(),
            "untapped, or not an opponent's"
        );
    }
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
}

/// Summon: Primal Garuda, chapters II, III: "Another target creature you
/// control gets +1/+0 and gains flying until end of turn."
#[test]
fn summon_primal_garuda_chapter_two_gives_another_creature_flying() {
    let s = Scenario::new()
        .battlefield(P0, &[SUMMON_PRIMAL_GARUDA, BEAR_CUB])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let garuda = bf(&s, P0, &SUMMON_PRIMAL_GARUDA);
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(garuda)],
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "another creature"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    assert_eq!(s.power(bear), Some(3));
    assert!(s.has_keyword(bear, Keyword::Flying));
}

/// The Wind Crystal: "White spells you cast cost {1} less to cast."
#[test]
fn the_wind_crystal_makes_white_spells_cheaper() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_WIND_CRYSTAL])
        .hand(P0, &[SERRA_ANGEL, BEAR_CUB])
        .mana(P0, ManaType::White, 4)
        .build();
    assert!(try_cast(&s, P0, &SERRA_ANGEL, vec![], Payment::from_pool()).is_ok());
    let s = Scenario::new()
        .battlefield(P0, &[THE_WIND_CRYSTAL])
        .hand(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 1)
        .build();
    assert!(
        try_cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()).is_err(),
        "a green spell costs full"
    );
}

/// The Wind Crystal: "If you would gain life, you gain twice that much
/// life instead."
#[test]
fn the_wind_crystal_doubles_your_life_gain() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_WIND_CRYSTAL])
        .hand(P0, &[BATTLE_MENU])
        .mana(P0, ManaType::White, 2)
        .build();
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &BATTLE_MENU,
        vec![],
        Payment::from_pool(),
        Some(3),
    ));
    assert_eq!(s.player(P0).life, 28, "4 doubled");
}

/// The Wind Crystal: "{4}{W}{W}, {T}: Creatures you control gain flying and
/// lifelink until end of turn."
#[test]
fn the_wind_crystal_grants_flying_and_lifelink() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_WIND_CRYSTAL, BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::White, 6)
        .build();
    let crystal = bf(&s, P0, &THE_WIND_CRYSTAL);
    let bear = bf(&s, P0, &BEAR_CUB);
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let i = ability_index(&s, crystal, "gain flying and lifelink");
    let s = resolve_top(&activate(&s, P0, crystal, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.has_keyword(bear, Keyword::Flying) && s.has_keyword(bear, Keyword::Lifelink));
    assert!(!s.has_keyword(lions, Keyword::Flying));
}

/// Ultima: "Destroy all artifacts and creatures. End the turn."
#[test]
fn ultima_destroys_artifacts_and_creatures_and_ends_the_turn() {
    let s = Scenario::new()
        .hand(P0, &[ULTIMA])
        .battlefield(P0, &[BEAR_CUB, WIZARDS_STAFF, FOREST])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::White, 5)
        .unknown_library(P1, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &ULTIMA, vec![], Payment::from_pool()));
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_graveyard(P0, &WIZARDS_STAFF).is_some());
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
    assert!(
        s.turn.active_player == P1 || s.turn.step == Step::Cleanup,
        "the turn ended: {:?}",
        s.turn.step
    );
}

/// Venat, Heart of Hydaelyn: "Whenever you cast a legendary spell, draw a
/// card. This ability triggers only once each turn."
#[test]
fn venat_draws_on_your_first_legendary_spell_each_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[VENAT_HEART_OF_HYDAELYN_HYDAELYN_THE_MOTHERCRYSTAL])
        .hand(P0, &[ADELBERT_STEINER, AMBROSIA_WHITEHEART, BEAR_CUB])
        .library(P0, &[FOREST; 3])
        .mana(P0, ManaType::White, 4)
        .mana(P0, ManaType::Green, 2)
        .build();
    let hand = |s: &GameState| s.player(P0).hand.len();
    let s = resolve_all(&cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()));
    assert_eq!(hand(&s), 2, "not legendary");
    let s = resolve_all(&cast(
        &s,
        P0,
        &ADELBERT_STEINER,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(hand(&s), 2, "cast one (-1), drew one (+1)");
    let s = resolve_all(&cast(
        &s,
        P0,
        &AMBROSIA_WHITEHEART,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(hand(&s), 1, "only once each turn");
}

/// Venat: "Hero's Sundering — {7}, {T}: Exile target nonland permanent.
/// Transform Venat. Activate only as a sorcery."
#[test]
fn venat_exiles_a_permanent_and_transforms_into_hydaelyn() {
    let s = Scenario::new()
        .battlefield(P0, &[VENAT_HEART_OF_HYDAELYN_HYDAELYN_THE_MOTHERCRYSTAL])
        .battlefield(P1, &[SERRA_ANGEL, FOREST])
        .mana(P0, ManaType::White, 7)
        .build();
    let venat = bf(&s, P0, &VENAT_HEART_OF_HYDAELYN_HYDAELYN_THE_MOTHERCRYSTAL);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let forest = bf(&s, P1, &FOREST);
    let i = ability_index(&s, venat, "Hero's Sundering");
    assert!(
        activate(
            &s,
            P0,
            venat,
            i,
            vec![Target::Object(forest)],
            Payment::from_pool()
        )
        .is_err(),
        "a land"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            venat,
            i,
            vec![Target::Object(angel)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    exiled(&s, &SERRA_ANGEL);
    assert_eq!(face_name(&s, venat), "Hydaelyn, the Mothercrystal");
    assert!(s.has_keyword(venat, Keyword::Indestructible));
    assert_eq!((s.power(venat), s.toughness(venat)), (Some(4), Some(4)));
}

/// Hydaelyn, the Mothercrystal: "At the beginning of combat on your turn,
/// put a +1/+1 counter on another target creature you control. Until your
/// next turn, it gains indestructible. If that creature is legendary, draw
/// a card."
#[test]
fn hydaelyn_blesses_a_creature_and_draws_for_a_legendary_one() {
    let scenario = || {
        Game::from(
            Scenario::new()
                .battlefield_transformed(P0, &[VENAT_HEART_OF_HYDAELYN_HYDAELYN_THE_MOTHERCRYSTAL])
                .battlefield(P0, &[ADELBERT_STEINER, BEAR_CUB])
                .library(P0, &[FOREST; 3])
                .unknown_library(P1, 5),
        )
    };
    let mut g = scenario();
    let hydaelyn = g.bf(P0, &VENAT_HEART_OF_HYDAELYN_HYDAELYN_THE_MOTHERCRYSTAL);
    let adelbert = g.bf(P0, &ADELBERT_STEINER);
    g.advance_to(1, Step::BeginningOfCombat);
    assert!(
        !g.rejected(GameAction::ChooseTargets {
            player: P0,
            targets: vec![Target::Object(hydaelyn)],
        })
        .to_string()
        .is_empty(),
        "another creature"
    );
    g.act(GameAction::ChooseTargets {
        player: P0,
        targets: vec![Target::Object(adelbert)],
    });
    g.resolve_top();
    assert_eq!(plus_counters(&g.s, adelbert), 1);
    assert!(g.s.has_keyword(adelbert, Keyword::Indestructible));
    assert_eq!(g.s.player(P0).hand.len(), 1, "legendary: drew");
    // Until your next turn.
    g.advance_to(2, Step::Upkeep);
    assert!(g.s.has_keyword(adelbert, Keyword::Indestructible));
    g.advance_to(3, Step::Upkeep);
    assert!(!g.s.has_keyword(adelbert, Keyword::Indestructible));

    // A nonlegendary creature: no card.
    let mut g = scenario();
    let bear = g.bf(P0, &BEAR_CUB);
    g.advance_to(1, Step::BeginningOfCombat);
    g.act(GameAction::ChooseTargets {
        player: P0,
        targets: vec![Target::Object(bear)],
    });
    g.resolve_top();
    assert_eq!(plus_counters(&g.s, bear), 1);
    assert_eq!(g.s.player(P0).hand.len(), 0);
}

/// Weapons Vendor: "When this creature enters, draw a card."
#[test]
fn weapons_vendor_draws_when_it_enters() {
    let s = Scenario::new()
        .hand(P0, &[WEAPONS_VENDOR])
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::White, 4)
        .build();
    let s = resolve_all(&cast(&s, P0, &WEAPONS_VENDOR, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Weapons Vendor: "At the beginning of combat on your turn, if you control
/// an Equipment, you may pay {1}. When you do, attach target Equipment you
/// control to target creature you control."
#[test]
fn weapons_vendor_attaches_an_equipment_for_one_mana() {
    let scenario = || {
        Game::from(
            Scenario::new()
                .battlefield(P0, &[WEAPONS_VENDOR, WIZARDS_STAFF, BEAR_CUB, PLAINS])
                .battlefield(P1, &[SHREDDERS_ARMOR]),
        )
    };
    let mut g = scenario();
    let staff = g.bf(P0, &WIZARDS_STAFF);
    let bear = g.bf(P0, &BEAR_CUB);
    let plains = g.bf(P0, &PLAINS);
    g.advance_to(1, Step::BeginningOfCombat);
    g.resolve_top();
    g.act(GameAction::PayCost {
        player: P0,
        payment: Some(Payment::tap(&[plains])),
    });
    // The reflexive trigger asks for its targets; theirs isn't offered.
    g.act(GameAction::ChooseTargets {
        player: P0,
        targets: vec![Target::Object(staff), Target::Object(bear)],
    });
    g.resolve_top();
    assert_eq!(g.s.object(staff).unwrap().attached_to, Some(bear));

    // Declined: nothing is attached.
    let mut g = scenario();
    let staff = g.bf(P0, &WIZARDS_STAFF);
    g.advance_to(1, Step::BeginningOfCombat);
    g.resolve_top();
    g.act(GameAction::PayCost {
        player: P0,
        payment: None,
    });
    assert_eq!(g.s.object(staff).unwrap().attached_to, None);

    // No Equipment: the ability doesn't trigger.
    let mut g = Game::from(Scenario::new().battlefield(P0, &[WEAPONS_VENDOR, PLAINS]));
    g.advance_to(1, Step::BeginningOfCombat);
    assert!(g.s.stack.is_empty());
}

/// White Auracite: "When this artifact enters, exile target nonland
/// permanent an opponent controls until this artifact leaves the
/// battlefield. {T}: Add {W}."
#[test]
fn white_auracite_exiles_a_permanent_until_it_leaves() {
    let s = Scenario::new()
        .hand(P0, &[WHITE_AURACITE])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL, FOREST])
        .mana(P0, ManaType::White, 4)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let bear = bf(&s, P0, &BEAR_CUB);
    let forest = bf(&s, P1, &FOREST);
    let s = resolve_top(&cast(&s, P0, &WHITE_AURACITE, vec![], Payment::from_pool()));
    for illegal in [bear, forest] {
        assert!(
            apply(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![Target::Object(illegal)],
                },
                &ApplyFlags::NONE
            )
            .is_err(),
            "yours, or a land"
        );
    }
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    exiled(&s, &SERRA_ANGEL);
    let auracite = bf(&s, P0, &WHITE_AURACITE);
    let mana_i = s
        .abilities_of(auracite)
        .iter()
        .position(|a| matches!(a, Ability::Activated(x) if x.mana_ability))
        .unwrap();
    let tapped = activate(&s, P0, auracite, mana_i, vec![], Payment::default()).unwrap();
    assert_eq!(tapped.player(P0).mana_pool.get(ManaType::White), 1);
}

/// White Auracite leaving the battlefield returns the exiled permanent.
#[test]
fn white_auracite_leaving_returns_the_permanent() {
    let s = Scenario::new()
        .hand(P0, &[WHITE_AURACITE, FATE_OF_THE_SUN_CRYST])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::White, 9)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_top(&cast(&s, P0, &WHITE_AURACITE, vec![], Payment::from_pool()));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    exiled(&s, &SERRA_ANGEL);
    let auracite = bf(&s, P0, &WHITE_AURACITE);
    let s = resolve_all(&cast(
        &s,
        P0,
        &FATE_OF_THE_SUN_CRYST,
        vec![Target::Object(auracite)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &WHITE_AURACITE).is_some());
    assert!(
        s.find_on_battlefield(P1, &SERRA_ANGEL).is_some(),
        "returned"
    );
}

/// You're Not Alone: "Target creature gets +2/+2 until end of turn. If you
/// control three or more creatures, it gets +4/+4 until end of turn
/// instead."
#[test]
fn youre_not_alone_is_bigger_with_three_creatures() {
    let s = Scenario::new()
        .hand(P0, &[YOURE_NOT_ALONE])
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS])
        .mana(P0, ManaType::White, 1)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let after = resolve_top(&cast(
        &s,
        P0,
        &YOURE_NOT_ALONE,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert_eq!(
        (after.power(bear), after.toughness(bear)),
        (Some(4), Some(4))
    );
    let s = Scenario::new()
        .hand(P0, &[YOURE_NOT_ALONE])
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS, SERRA_ANGEL])
        .mana(P0, ManaType::White, 1)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let after = resolve_top(&cast(
        &s,
        P0,
        &YOURE_NOT_ALONE,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert_eq!(
        (after.power(bear), after.toughness(bear)),
        (Some(6), Some(6))
    );
}

/// Casts a job select Equipment from P0's hand and resolves it and its
/// trigger (rule 702.182a): the state, the Hero and the Equipment, attached
/// to it.
fn job_select(s: &GameState, card: &OracleId) -> (GameState, ObjectId, ObjectId) {
    let s = resolve_top(&cast(s, P0, card, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    let hero = s
        .find_on_battlefield_named(P0, "Hero Token")
        .expect("a Hero");
    let equipment = s.find_on_battlefield(P0, card).unwrap();
    assert_eq!(s.object(equipment).unwrap().attached_to, Some(hero));
    (s, hero, equipment)
}

#[test]
fn dragoons_lance_makes_a_flying_knight_hero_during_your_turn() {
    let s = Scenario::new()
        .hand(P0, &[DRAGOONS_LANCE])
        .mana(P0, ManaType::White, 2)
        .build();
    let (s, hero, _) = job_select(&s, &DRAGOONS_LANCE);
    assert_eq!((s.power(hero), s.toughness(hero)), (Some(2), Some(1)));
    assert!(s.characteristics(hero).unwrap().has_subtype("Knight"));
    assert!(s.has_keyword(hero, Keyword::Flying));
    // Not during an opponent's turn.
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &DRAGOONS_LANCE, P0, &BEAR_CUB)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(!s.has_keyword(bear, Keyword::Flying));
    assert_eq!(s.power(bear), Some(3));
}

#[test]
fn machinists_arsenal_gives_two_two_for_each_artifact() {
    let s = Scenario::new()
        .battlefield(P0, &[ORNITHOPTER])
        .hand(P0, &[MACHINISTS_ARSENAL])
        .mana(P0, ManaType::White, 5)
        .build();
    let (s, hero, _) = job_select(&s, &MACHINISTS_ARSENAL);
    // The Arsenal and the Ornithopter: +4/+4.
    assert_eq!((s.power(hero), s.toughness(hero)), (Some(5), Some(5)));
    assert!(s.characteristics(hero).unwrap().has_subtype("Artificer"));
}

#[test]
fn paladins_arms_gives_ward_and_makes_a_knight() {
    let s = Scenario::new()
        .hand(P0, &[PALADINS_ARMS])
        .mana(P0, ManaType::White, 3)
        .build();
    let (s, hero, _) = job_select(&s, &PALADINS_ARMS);
    assert_eq!((s.power(hero), s.toughness(hero)), (Some(3), Some(2)));
    assert!(s.characteristics(hero).unwrap().has_subtype("Knight"));
    // Ward {1}: an opponent's Shock is countered unless they pay {1}.
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &PALADINS_ARMS, P0, &BEAR_CUB)
        .hand(P1, &[SHOCK])
        .mana(P1, ManaType::Red, 1)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = pay(&s, P1, None);
    assert!(
        s.find_on_battlefield(P0, &BEAR_CUB).is_some(),
        "Shock was countered"
    );
    assert!(s.find_in_graveyard(P1, &SHOCK).is_some());
}

#[test]
fn white_mages_staff_equipped_creature_gains_life_when_attacking() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &WHITE_MAGES_STAFF, P0, &BEAR_CUB)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(3), Some(3)));
    assert!(s.characteristics(bear).unwrap().has_subtype("Cleric"));
    let s = resolve_top(&attack(&s, P0, &[bear], P1));
    assert_eq!(s.player(P0).life, 21);
}

#[test]
fn white_mages_staff_job_select_makes_a_cleric_hero() {
    let s = Scenario::new()
        .hand(P0, &[WHITE_MAGES_STAFF])
        .mana(P0, ManaType::White, 2)
        .build();
    let (s, hero, _) = job_select(&s, &WHITE_MAGES_STAFF);
    assert_eq!((s.power(hero), s.toughness(hero)), (Some(2), Some(2)));
}

fn restoration(white: u32, colorless: u32) -> GameState {
    Scenario::new()
        .battlefield(P0, &[BEAR_CUB, ORNITHOPTER])
        .hand(P0, &[RESTORATION_MAGIC])
        .mana(P0, ManaType::White, white)
        .mana(P0, ManaType::Colorless, colorless)
        .build()
}

#[test]
fn restoration_magic_cure_protects_a_permanent_for_free() {
    let s = restoration(1, 0);
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = cast_mode(
        &s,
        P0,
        &RESTORATION_MAGIC,
        vec![Target::Object(bear)],
        Payment::from_pool(),
        Some(0),
    );
    let s = resolve_top(&s);
    assert!(s.has_keyword(bear, Keyword::Hexproof));
    assert!(s.has_keyword(bear, Keyword::Indestructible));
    assert_eq!(s.player(P0).life, 20);
}

#[test]
fn restoration_magic_cura_costs_one_more_and_gains_three_life() {
    let s = restoration(1, 0);
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let card = s.find_in_hand(P0, &RESTORATION_MAGIC).unwrap();
    let cura = GameAction::cast(P0, card)
        .targets(vec![Target::Object(bear)])
        .payment(Payment::from_pool())
        .mode(Some(1))
        .build();
    assert!(
        apply(&s, cura.clone(), &ApplyFlags::NONE).is_err(),
        "{{W}} + {{1}}"
    );
    let s = restoration(1, 1);
    let s = resolve_top(&act(&s, cura));
    assert!(s.has_keyword(bear, Keyword::Hexproof));
    assert_eq!(s.player(P0).life, 23);
}

#[test]
fn restoration_magic_curaga_protects_every_permanent_you_control() {
    let s = restoration(2, 3);
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let thopter = s.find_on_battlefield(P0, &ORNITHOPTER).unwrap();
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &RESTORATION_MAGIC,
        vec![],
        Payment::from_pool(),
        Some(2),
    ));
    assert!(s.has_keyword(bear, Keyword::Indestructible));
    assert!(s.has_keyword(thopter, Keyword::Hexproof));
    assert_eq!(s.player(P0).life, 26);
    assert_eq!(s.player(P0).mana_pool.total(), 0);
}

/// Cloud, equipped with Skullclamp, dies of it: Skullclamp's ability
/// triggers an additional time (603.10a, both as they last existed).
#[test]
fn cloud_midgar_mercenary_dying_with_skullclamp_draws_four() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[CLOUD_MIDGAR_MERCENARY, SKULLCLAMP])
        .unknown_library(P0, 9)
        .build();
    let cloud = Target::Object(bf(&s, P0, &CLOUD_MIDGAR_MERCENARY));
    let s = resolve_stack(&use_ability(&s, P0, &SKULLCLAMP, "Equip", vec![cloud]).unwrap());
    assert!(s.find_on_battlefield(P0, &CLOUD_MIDGAR_MERCENARY).is_none());
    assert_eq!(s.player(P0).hand.len(), 4);
}
