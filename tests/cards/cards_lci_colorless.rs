//! Behaviour tests for The Lost Caverns of Ixalan (LCI) colorless cards:
//! artifacts and lands.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Matzalantli loots; with four permanent types among cards in your
/// graveyard it transforms into The Core, which adds X mana of one color
/// for the permanent cards there.
#[test]
fn matzalantli_transforms_into_the_core() {
    let build = |graveyard: &[OracleId]| {
        Scenario::new()
            .battlefield(P0, &[MATZALANTLI_THE_GREAT_DOOR_THE_CORE])
            .graveyard(P0, graveyard)
            .mana(P0, ManaType::Colorless, 4)
            .unknown_library(P0, 3)
            .build()
    };
    // Artifact, creature, land, and only an instant besides: three types.
    let s = build(&[MIND_STONE, BEAR_CUB, FOREST, SHOCK]);
    let door = s
        .find_on_battlefield(P0, &MATZALANTLI_THE_GREAT_DOOR_THE_CORE)
        .unwrap();
    let transform = ability_index(&s, door, "Transform Matzalantli");
    assert!(activate(&s, P0, door, transform, vec![], Payment::from_pool()).is_err());
    let loot = ability_index(&s, door, "Draw a card, then discard");
    let looted = resolve_top(&activate(&s, P0, door, loot, vec![], Payment::default()).unwrap());
    // Drew one card and discarded it (the only card in hand).
    assert_eq!(looted.player(P0).hand.len(), 0);
    assert_eq!(looted.player(P0).graveyard.len(), 5);

    // Plus an enchantment (Dryad Arbor adds nothing new: land creature).
    let s = build(&[MIND_STONE, BEAR_CUB, FOREST, DRYAD_ARBOR, GLORIOUS_ANTHEM]);
    let door = s
        .find_on_battlefield(P0, &MATZALANTLI_THE_GREAT_DOOR_THE_CORE)
        .unwrap();
    assert!(activate(&s, P0, door, transform, vec![], Payment::from_pool()).is_ok());
    let s = resolve_top(&activate(&s, P0, door, transform, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield_named(P0, "The Core").is_some());

    // Five permanent cards in the graveyard: five mana of one color.
    let s = Scenario::new()
        .battlefield_transformed(P0, &[MATZALANTLI_THE_GREAT_DOOR_THE_CORE])
        .graveyard(
            P0,
            &[
                MIND_STONE,
                BEAR_CUB,
                FOREST,
                DRYAD_ARBOR,
                GLORIOUS_ANTHEM,
                SHOCK,
            ],
        )
        .build();
    let core = s.find_on_battlefield_named(P0, "The Core").unwrap();
    let s = activate_for_mana(&s, P0, core, 0, Payment::default(), ManaType::Green).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 5);
}

/// Sunbird Standard taps for any color; crafted, Sunbird Effigy's power and
/// toughness are the colors among the cards used to craft it, and it adds
/// one mana of each.
#[test]
fn sunbird_standard_crafts_into_sunbird_effigy() {
    let s = Scenario::new()
        .battlefield(P0, &[SUNBIRD_STANDARD_SUNBIRD_EFFIGY, BEAR_CUB, MIND_STONE])
        .graveyard(P0, &[SHOCK, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let standard = s
        .find_on_battlefield(P0, &SUNBIRD_STANDARD_SUNBIRD_EFFIGY)
        .unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let stone = s.find_on_battlefield(P0, &MIND_STONE).unwrap();
    let shock = s.find_in_graveyard(P0, &SHOCK).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    assert!(try_craft(&s, P0, standard, &[]).is_err(), "one or more");
    // Green, colorless, red, green: two colors.
    let s = craft(&s, P0, standard, &[cub, stone, shock, bears]);
    let effigy = s.find_on_battlefield_named(P0, "Sunbird Effigy").unwrap();
    assert_eq!((s.power(effigy), s.toughness(effigy)), (Some(2), Some(2)));
    let mana = s
        .abilities_of(effigy)
        .iter()
        .position(|a| matches!(a, Ability::Activated(x) if x.mana_ability))
        .unwrap();
    let s = activate(&s, P0, effigy, mana, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 1);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 1);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Colorless), 0);
}

/// Throne of the Grim Captain mills two; crafted with a Dinosaur, a Merfolk,
/// a Pirate and a Vampire, The Grim Captain's attack makes each opponent
/// sacrifice a nonland permanent and may put a creature card used to craft
/// it onto the battlefield tapped and attacking.
#[test]
fn throne_of_the_grim_captain_crafts_into_the_grim_captain() {
    let typed = |name: &str, subtype: &str| {
        CardDefinition::creature(
            OracleId::new(format!("test-{name}")),
            name,
            "{1}",
            &[subtype],
            2,
            2,
        )
    };
    let s = Scenario::new()
        .battlefield(P0, &[THRONE_OF_THE_GRIM_CAPTAIN_THE_GRIM_CAPTAIN])
        .permanent(P0, typed("Dino", "Dinosaur"))
        .permanent(P0, typed("Fish", "Merfolk"))
        .card_in_graveyard(P0, typed("Buccaneer", "Pirate"))
        .card_in_graveyard(P0, typed("Biter", "Vampire"))
        .card_in_graveyard(P0, typed("Biter Two", "Vampire"))
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let throne = s
        .find_on_battlefield(P0, &THRONE_OF_THE_GRIM_CAPTAIN_THE_GRIM_CAPTAIN)
        .unwrap();
    let dino = s.find_on_battlefield_named(P0, "Dino").unwrap();
    let fish = s.find_on_battlefield_named(P0, "Fish").unwrap();
    let pirate = s.find_in_graveyard_named(P0, "Buccaneer").unwrap();
    let biter = s.find_in_graveyard_named(P0, "Biter").unwrap();
    let biter_two = s.find_in_graveyard_named(P0, "Biter Two").unwrap();
    assert!(
        try_craft(&s, P0, throne, &[dino, fish, biter, biter_two]).is_err(),
        "a Pirate is missing"
    );
    let s = craft(&s, P0, throne, &[dino, fish, pirate, biter]);
    assert!(
        s.find_on_battlefield_named(P0, "The Grim Captain")
            .is_some()
    );

    let mut g = Game::from(
        Scenario::new()
            .battlefield(P0, &[THRONE_OF_THE_GRIM_CAPTAIN_THE_GRIM_CAPTAIN])
            .permanent(P0, typed("Dino", "Dinosaur"))
            .permanent(P0, typed("Fish", "Merfolk"))
            .card_in_graveyard(P0, typed("Buccaneer", "Pirate"))
            .card_in_graveyard(P0, typed("Biter", "Vampire"))
            .battlefield(P1, &[MIND_STONE])
            .mana(P0, ManaType::Colorless, 4)
            .unknown_library(P0, 3)
            .unknown_library(P1, 3),
    );
    let throne = g.bf(P0, &THRONE_OF_THE_GRIM_CAPTAIN_THE_GRIM_CAPTAIN);
    let materials: Vec<ObjectId> = ["Dino", "Fish"]
        .iter()
        .map(|n| g.s.find_on_battlefield_named(P0, n).unwrap())
        .chain(
            ["Buccaneer", "Biter"]
                .iter()
                .map(|n| g.s.find_in_graveyard_named(P0, n).unwrap()),
        )
        .collect();
    g.s = craft(&g.s, P0, throne, &materials);
    let captain =
        g.s.find_on_battlefield_named(P0, "The Grim Captain")
            .unwrap();
    // Next turn it can attack.
    g.advance_to(3, Step::DeclareAttackers);
    g.attack(P0, &[captain], P1);
    g.resolve_top();
    assert!(g.s.find_in_graveyard(P1, &MIND_STONE).is_some());
    let fish =
        g.s.exile
            .iter()
            .copied()
            .find(|id| g.s.object(*id).unwrap().card.name == "Fish")
            .unwrap();
    if matches!(
        g.s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseObjects { .. },
            ..
        })
    ) {
        g.s = choose(&g.s, P0, vec![fish]);
    }
    if g.s.pending.is_some() {
        // Attacking P1 (the only defender).
        g.s = option(&g.s, P0, 0);
    }
    let fish = g.s.find_on_battlefield_named(P0, "Fish").expect("returned");
    let obj = g.s.object(fish).unwrap();
    assert!(obj.tapped && obj.is_attacking());
    assert_eq!(obj.controller, P0);
}

/// Pit of Offerings: enters tapped, exiles up to three cards from
/// graveyards, and adds one mana of a color among those cards (never {C}
/// from that ability).
#[test]
fn pit_of_offerings_adds_a_color_of_the_exiled_cards() {
    let s = Scenario::new()
        .hand(P0, &[PIT_OF_OFFERINGS])
        .graveyard(P1, &[LIGHTNING_BOLT, SOL_RING, COUNTERSPELL])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = play_land(&s, P0, &PIT_OF_OFFERINGS);
    let pit = s.find_on_battlefield(P0, &PIT_OF_OFFERINGS).unwrap();
    assert!(s.object(pit).unwrap().tapped);
    let bolt = s.find_in_graveyard(P1, &LIGHTNING_BOLT).unwrap();
    let ring = s.find_in_graveyard(P1, &SOL_RING).unwrap();
    let s = choose_targets(&s, P0, vec![Target::Object(bolt), Target::Object(ring)]);
    let s = resolve_top(&s);
    assert_eq!(s.exile.len(), 2);
    assert!(s.find_in_graveyard(P1, &COUNTERSPELL).is_some());
    // P0's next turn: the Pit has untapped.
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain && s.priority.is_some()
    });
    let index = 3;
    let combination = |mana: ManaType| Payment {
        additional: vec![AdditionalCost::ManaCombination {
            source: pit,
            ability: index,
            mana: vec![mana],
        }],
        ..Payment::default()
    };
    assert!(
        activate(&s, P0, pit, index, vec![], combination(ManaType::Blue)).is_err(),
        "the blue card wasn't exiled"
    );
    assert!(activate(&s, P0, pit, index, vec![], combination(ManaType::Colorless)).is_err());
    let s = activate(&s, P0, pit, index, vec![], combination(ManaType::Red)).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 1);
}

/// Echoing Deeps: enters tapped as a copy of a land card in any graveyard,
/// a Cave too; declining, it enters untapped as itself.
#[test]
fn echoing_deeps_enters_tapped_as_a_copy() {
    let s = Scenario::new()
        .hand(P0, &[ECHOING_DEEPS])
        .graveyard(P1, &[FOREST])
        .build();
    let s = play_land(&s, P0, &ECHOING_DEEPS);
    let forest = s.find_in_graveyard(P1, &FOREST).unwrap();
    let copied = choose(&s, P0, vec![forest]);
    let land = copied.find_on_battlefield(P0, &FOREST).unwrap();
    let chars = copied.characteristics(land).unwrap();
    assert!(chars.has_subtype("Forest") && chars.has_subtype("Cave"));
    assert!(copied.object(land).unwrap().tapped);

    let declined = choose(&s, P0, vec![]);
    let deeps = declined.find_on_battlefield(P0, &ECHOING_DEEPS).unwrap();
    assert!(!declined.object(deeps).unwrap().tapped);
    assert!(declined.characteristics(deeps).unwrap().has_subtype("Cave"));
}

/// Cavern of Souls: its colored mana casts only a creature spell of the
/// chosen type, which then can't be countered.
#[test]
fn cavern_of_souls_makes_the_chosen_type_uncounterable() {
    let s = Scenario::new()
        .hand(P0, &[CAVERN_OF_SOULS, BEAR_CUB, SAVANNAH_LIONS])
        .battlefield(P0, &[FOREST])
        .hand(P1, &[COUNTERSPELL])
        .mana(P1, ManaType::Blue, 2)
        .build();
    let s = play_land(&s, P0, &CAVERN_OF_SOULS);
    let cavern = enter_choice_for(&s, &CAVERN_OF_SOULS);
    let s = name(&s, P0, "Bear");
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let mana_from = |color: ManaType| Payment {
        mana_sources: vec![
            ManaSource::new(cavern, 2, Some(color)),
            ManaSource::new(forest, 0, None),
        ],
        ..Payment::default()
    };
    let lions = s.find_in_hand(P0, &SAVANNAH_LIONS).unwrap();
    assert!(
        cast_from(&s, P0, lions, vec![], mana_from(ManaType::White)).is_err(),
        "a Cat can't use it"
    );
    let cub = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    let s = cast_from(&s, P0, cub, vec![], mana_from(ManaType::Green)).unwrap();
    let spell = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P0));
    let s = cast(
        &s,
        P1,
        &COUNTERSPELL,
        vec![Target::Object(spell)],
        Payment::from_pool(),
    );
    let s = resolve_top(&resolve_top(&s));
    assert!(
        s.find_on_battlefield(P0, &BEAR_CUB).is_some(),
        "not countered"
    );
}

fn named_count(s: &GameState, player: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == player && o.card.name == name)
        .count()
}

/// The card a discover offers and who's asked.
fn discover_offer(s: &GameState) -> (PlayerId, ObjectId) {
    match &s.pending {
        Some(Decision::EffectChoice {
            player,
            choice: EffectChoice::CastIfAble { card, .. },
            ..
        }) => (*player, *card),
        other => panic!("expected a discover cast, got {other:?}"),
    }
}

fn counters_of(s: &GameState, id: ObjectId, name: &str) -> u32 {
    s.object(id)
        .unwrap()
        .counter(&CounterKind::Named(name.into()))
}

/// Buried Treasure is a Treasure; from your graveyard {5} and exile it to
/// discover 5, at sorcery speed.
#[test]
fn buried_treasure_taps_for_mana_and_discovers_from_the_graveyard() {
    let s = Scenario::new().battlefield(P0, &[BURIED_TREASURE]).build();
    let treasure = s.find_on_battlefield(P0, &BURIED_TREASURE).unwrap();
    let s = activate_for_mana(&s, P0, treasure, 0, Payment::default(), ManaType::Red).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 1);
    assert!(
        s.find_in_graveyard(P0, &BURIED_TREASURE).is_some(),
        "sacrificed"
    );

    let s = Scenario::new()
        .graveyard(P0, &[BURIED_TREASURE])
        .library(P0, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let card = s.find_in_graveyard(P0, &BURIED_TREASURE).unwrap();
    let index = ability_index(&s, card, "Discover 5");
    let s = resolve_top(&activate(&s, P0, card, index, vec![], Payment::from_pool()).unwrap());
    let (player, lions) = discover_offer(&s);
    assert_eq!(player, P0);
    assert_eq!(s.object(lions).unwrap().card.name, "Savannah Lions");
    let s = Scenario::new()
        .graveyard(P0, &[BURIED_TREASURE])
        .active_player(P1)
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let card = s.find_in_graveyard(P0, &BURIED_TREASURE).unwrap();
    assert!(activate(&s, P0, card, index, vec![], Payment::from_pool()).is_err());
}

/// Careening Mine Cart: crew 1; whenever it attacks, create a Treasure.
#[test]
fn careening_mine_cart_makes_a_treasure_when_it_attacks() {
    let s = Scenario::new()
        .step(Step::BeginningOfCombat)
        .battlefield(P0, &[CAREENING_MINE_CART, GRIZZLY_BEARS])
        .build();
    let cart = s.find_on_battlefield(P0, &CAREENING_MINE_CART).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let crew = ability_index(&s, cart, "Crew");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            cart,
            crew,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Tap(vec![bears])],
                ..Payment::default()
            },
        )
        .unwrap(),
    );
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = resolve_top(&attack(&s, P0, &[cart], P1));
    assert_eq!(named_count(&s, P0, "Treasure Token"), 1);
    assert_eq!(s.characteristics(cart).unwrap().power, Some(3));
}

/// Cartographer's Companion makes a Map token as it enters.
#[test]
fn cartographers_companion_makes_a_map() {
    let s = Scenario::new()
        .hand(P0, &[CARTOGRAPHERS_COMPANION])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &CARTOGRAPHERS_COMPANION,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(named_count(&s, P0, "Map Token"), 1);
}

/// Chimil: your spells can't be countered; at your end step, discover 5.
#[test]
fn chimil_protects_your_spells_and_discovers() {
    let s = Scenario::new()
        .battlefield(P0, &[CHIMIL_THE_INNER_SUN])
        .hand(P0, &[BEAR_CUB])
        .hand(P1, &[COUNTERSPELL])
        .mana(P0, ManaType::Green, 2)
        .mana(P1, ManaType::Blue, 2)
        .build();
    let s = cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool());
    let spell = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P0));
    let s = cast(
        &s,
        P1,
        &COUNTERSPELL,
        vec![Target::Object(spell)],
        Payment::from_pool(),
    );
    let s = resolve_top(&resolve_top(&s));
    assert!(
        s.find_on_battlefield(P0, &BEAR_CUB).is_some(),
        "not countered"
    );

    let s = Scenario::new()
        .battlefield(P0, &[CHIMIL_THE_INNER_SUN])
        .library(P0, &[SAVANNAH_LIONS])
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    let (player, lions) = discover_offer(&s);
    assert_eq!(player, P0);
    assert_eq!(s.object(lions).unwrap().card.name, "Savannah Lions");
}

/// Compass Gnome: you may search for a basic land or Cave and put it on top.
#[test]
fn compass_gnome_puts_a_land_or_cave_on_top() {
    let play = || {
        let s = Scenario::new()
            .hand(P0, &[COMPASS_GNOME])
            .library(P0, &[GRIZZLY_BEARS, FOREST, CAPTIVATING_CAVE, SHOCK])
            .mana(P0, ManaType::Colorless, 2)
            .build();
        resolve_top(&resolve_top(&cast(
            &s,
            P0,
            &COMPASS_GNOME,
            vec![],
            Payment::from_pool(),
        )))
    };
    let s = option(&play(), P0, 1);
    let cave = find_in_library(&s, P0, &CAPTIVATING_CAVE).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![find_in_library(&s, P0, &SHOCK).unwrap()]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "a basic land or Cave only"
    );
    let s = choose(&s, P0, vec![cave]);
    assert_eq!(
        s.player(P0).library[0],
        find_in_library(&s, P0, &CAPTIVATING_CAVE).unwrap()
    );
    let s = option(&play(), P0, 0);
    assert!(s.pending.is_none());
}

/// Contested Game Ball: when you're dealt combat damage, the attacking player
/// gains control of it and untaps it; {2},{T} draws and adds a point counter,
/// and five points sacrifice it for a Treasure.
#[test]
fn contested_game_ball_changes_hands_and_pays_out() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield_tapped(P0, &[CONTESTED_GAME_BALL])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = attack(&s, P1, &[bears], P0);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    let ball = s.find_on_battlefield(P1, &CONTESTED_GAME_BALL).unwrap();
    assert!(!s.object(ball).unwrap().tapped);
    assert_eq!(s.player(P0).life, 18);

    let s = Scenario::new()
        .battlefield(P0, &[CONTESTED_GAME_BALL])
        .counters(
            P0,
            &CONTESTED_GAME_BALL,
            CounterKind::Named("point".into()),
            4,
        )
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let ball = s.find_on_battlefield(P0, &CONTESTED_GAME_BALL).unwrap();
    let index = ability_index(&s, ball, "Draw a card and put");
    let s = resolve_top(&activate(&s, P0, ball, index, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).hand.len(), 1);
    assert!(
        s.find_on_battlefield(P0, &CONTESTED_GAME_BALL).is_none(),
        "five points"
    );
    assert_eq!(named_count(&s, P0, "Treasure Token"), 1);

    let s = Scenario::new()
        .battlefield(P0, &[CONTESTED_GAME_BALL])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let ball = s.find_on_battlefield(P0, &CONTESTED_GAME_BALL).unwrap();
    let s = resolve_top(&activate(&s, P0, ball, index, vec![], Payment::from_pool()).unwrap());
    assert_eq!(counters_of(&s, ball, "point"), 1);
}

/// Digsite Conservator: sacrifice it to exile up to four cards from one
/// graveyard; when it dies you may pay {4} to discover 4.
#[test]
fn digsite_conservator_exiles_a_graveyard_and_discovers_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[DIGSITE_CONSERVATOR])
        .graveyard(P1, &[GRIZZLY_BEARS, BEAR_CUB, SHOCK])
        .graveyard(P0, &[FOREST])
        .mana(P0, ManaType::Colorless, 4)
        .library(P0, &[SAVANNAH_LIONS])
        .build();
    let conservator = s.find_on_battlefield(P0, &DIGSITE_CONSERVATOR).unwrap();
    let bears = s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_in_graveyard(P1, &BEAR_CUB).unwrap();
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let index = ability_index(&s, conservator, "Exile up to four");
    let go =
        |targets: Vec<Target>| activate(&s, P0, conservator, index, targets, Payment::default());
    assert!(
        go(vec![
            Target::Object(bears),
            Target::Object(forest),
            Target::Unchosen,
            Target::Unchosen
        ])
        .is_err(),
        "a single graveyard"
    );
    let after = go(vec![
        Target::Object(bears),
        Target::Object(cub),
        Target::Unchosen,
        Target::Unchosen,
    ])
    .unwrap();
    // The death trigger is on top of the exile ability: pay {4}, discover 4.
    let paid = pay(&resolve_top(&after), P0, Some(Payment::from_pool()));
    let (_, lions) = discover_offer(&paid);
    assert_eq!(paid.object(lions).unwrap().card.name, "Savannah Lions");
    let paid = resolve_top(&option(&paid, P0, 0));
    exiled(&paid, &GRIZZLY_BEARS);
    exiled(&paid, &BEAR_CUB);
    assert!(paid.find_in_graveyard(P1, &SHOCK).is_some());
    let declined = pay(&resolve_top(&after), P0, None);
    assert!(declined.pending.is_none());
    let declined = resolve_top(&declined);
    exiled(&declined, &GRIZZLY_BEARS);
}

/// Disruptor Wanderglyph exiles a card from an opponent's graveyard when it
/// attacks.
#[test]
fn disruptor_wanderglyph_exiles_from_their_graveyard() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[DISRUPTOR_WANDERGLYPH])
        .graveyard(P0, &[SHOCK])
        .graveyard(P1, &[GRIZZLY_BEARS])
        .build();
    let glyph = s.find_on_battlefield(P0, &DISRUPTOR_WANDERGLYPH).unwrap();
    let ours = s.find_in_graveyard(P0, &SHOCK).unwrap();
    let theirs = s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap();
    let s = attack(&s, P0, &[glyph], P1);
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(ours)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "an opponent's graveyard"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(theirs)]));
    exiled(&s, &GRIZZLY_BEARS);
}

/// Hoverstone Pilgrim: {2} puts a card from a graveyard on the bottom of its
/// owner's library.
#[test]
fn hoverstone_pilgrim_bottoms_a_graveyard_card() {
    let s = Scenario::new()
        .battlefield(P0, &[HOVERSTONE_PILGRIM])
        .graveyard(P1, &[GRIZZLY_BEARS])
        .library(P1, &[FOREST, SWAMP])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let pilgrim = s.find_on_battlefield(P0, &HOVERSTONE_PILGRIM).unwrap();
    assert!(s.has_keyword(pilgrim, Keyword::Flying));
    let bears = s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap();
    let index = ability_index(&s, pilgrim, "bottom of its owner's library");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            pilgrim,
            index,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let bottom = *s.player(P1).library.last().unwrap();
    assert_eq!(s.object(bottom).unwrap().card.name, "Grizzly Bears");
}

/// Hunter's Blowgun: +1/+1, deathtouch during your turn, otherwise reach.
#[test]
fn hunters_blowgun_switches_between_deathtouch_and_reach() {
    for (turn_of, deathtouch) in [(P0, true), (P1, false)] {
        let s = Scenario::new()
            .active_player(turn_of)
            .battlefield(P0, &[GRIZZLY_BEARS])
            .attached(P0, &HUNTERS_BLOWGUN, P0, &GRIZZLY_BEARS)
            .build();
        let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
        assert_eq!(s.power(bears), Some(3));
        assert_eq!(s.has_keyword(bears, Keyword::Deathtouch), deathtouch);
        assert_eq!(s.has_keyword(bears, Keyword::Reach), !deathtouch);
    }
}

/// The Millennium Calendar: untapping permanents in your untap step adds that
/// many time counters; {2},{T} doubles them; at 1,000 it's sacrificed and each
/// opponent loses 1,000 life.
#[test]
fn the_millennium_calendar_counts_untaps_and_doubles() {
    let s = Scenario::new()
        .step(Step::End)
        .turn(2)
        .active_player(P1)
        .battlefield_tapped(P0, &[GRIZZLY_BEARS, BEAR_CUB, THE_MILLENNIUM_CALENDAR])
        .battlefield(P0, &[SAVANNAH_LIONS])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let calendar = s.find_on_battlefield(P0, &THE_MILLENNIUM_CALENDAR).unwrap();
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    assert_eq!(s.stack.len(), 1, "one trigger for the whole untap step");
    let s = resolve_top(&s);
    assert_eq!(
        counters_of(&s, calendar, "time"),
        3,
        "the Calendar counts itself"
    );

    let s = Scenario::new()
        .battlefield(P0, &[THE_MILLENNIUM_CALENDAR])
        .counters(
            P0,
            &THE_MILLENNIUM_CALENDAR,
            CounterKind::Named("time".into()),
            3,
        )
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let calendar = s.find_on_battlefield(P0, &THE_MILLENNIUM_CALENDAR).unwrap();
    let index = ability_index(&s, calendar, "Double the number");
    let s = resolve_top(&activate(&s, P0, calendar, index, vec![], Payment::from_pool()).unwrap());
    assert_eq!(counters_of(&s, calendar, "time"), 6);

    let s = Scenario::new()
        .battlefield(P0, &[THE_MILLENNIUM_CALENDAR])
        .counters(
            P0,
            &THE_MILLENNIUM_CALENDAR,
            CounterKind::Named("time".into()),
            600,
        )
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let calendar = s.find_on_battlefield(P0, &THE_MILLENNIUM_CALENDAR).unwrap();
    let s = resolve_top(&activate(&s, P0, calendar, index, vec![], Payment::from_pool()).unwrap());
    let s = if s.stack.is_empty() {
        s
    } else {
        resolve_top(&s)
    };
    assert!(s.find_in_graveyard(P0, &THE_MILLENNIUM_CALENDAR).is_some());
    assert_eq!(s.player(P1).life, 20 - 1000);
}

/// Roaming Throne: it's the chosen type, and another creature of that type
/// you control has its triggered abilities trigger an additional time.
#[test]
fn roaming_throne_doubles_triggers_of_the_chosen_type() {
    let s = Scenario::new()
        .hand(P0, &[ROAMING_THRONE, PLUNDERING_PIRATE, HOTFOOT_GNOME])
        .mana(P0, ManaType::Colorless, 4)
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &ROAMING_THRONE, vec![], Payment::from_pool()));
    let s = name(&s, P0, "Pirate");
    let throne = s.find_on_battlefield(P0, &ROAMING_THRONE).unwrap();
    assert!(s.characteristics(throne).unwrap().has_subtype("Pirate"));
    let s = resolve_top(&cast(
        &s,
        P0,
        &PLUNDERING_PIRATE,
        vec![],
        Payment::from_pool(),
    ));
    let mut s = s;
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    assert_eq!(
        named_count(&s, P0, "Treasure Token"),
        2,
        "triggers an additional time"
    );
}

/// Runaway Boulder: flash, 6 damage to a creature an opponent controls;
/// Cycling {2}.
#[test]
fn runaway_boulder_hits_a_creature_and_cycles() {
    let s = Scenario::new()
        .hand(P0, &[RUNAWAY_BOULDER])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let ours = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RUNAWAY_BOULDER,
        vec![],
        Payment::from_pool(),
    ));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(ours)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "an opponent's creature"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(giant)]));
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());

    let s = Scenario::new()
        .hand(P0, &[RUNAWAY_BOULDER])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let card = s.find_in_hand(P0, &RUNAWAY_BOULDER).unwrap();
    let index = ability_index(&s, card, "cycling");
    let s = resolve_top(&activate(&s, P0, card, index, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Scampering Surveyor puts a basic land or Cave onto the battlefield tapped.
#[test]
fn scampering_surveyor_fetches_a_land_or_cave() {
    let s = Scenario::new()
        .hand(P0, &[SCAMPERING_SURVEYOR])
        .library(P0, &[SHOCK, CAPTIVATING_CAVE, FOREST])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &SCAMPERING_SURVEYOR,
        vec![],
        Payment::from_pool(),
    )));
    let cave = find_in_library(&s, P0, &CAPTIVATING_CAVE).unwrap();
    let s = choose(&s, P0, vec![cave]);
    let cave = s.find_on_battlefield(P0, &CAPTIVATING_CAVE).unwrap();
    assert!(s.object(cave).unwrap().tapped);
}

/// Swashbuckler's Whip: equip {1}; the creature gains reach, {2},{T}: tap
/// target artifact or creature, and {8},{T}: discover 10.
#[test]
fn swashbucklers_whip_grants_abilities() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, SWASHBUCKLERS_WHIP])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let whip = s.find_on_battlefield(P0, &SWASHBUCKLERS_WHIP).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let equip = ability_index(&s, whip, "Equip");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            whip,
            equip,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.has_keyword(bears, Keyword::Reach));
    let tap = ability_index(&s, bears, "Tap target artifact or creature");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            bears,
            tap,
            vec![Target::Object(giant)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.object(giant).unwrap().tapped);
}

/// Swashbuckler's Whip's {8},{T} ability discovers 10.
#[test]
fn swashbucklers_whip_discovers_ten() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &SWASHBUCKLERS_WHIP, P0, &GRIZZLY_BEARS)
        .library(P0, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::Colorless, 8)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let index = ability_index(&s, bears, "Discover 10");
    let s = resolve_top(&activate(&s, P0, bears, index, vec![], Payment::from_pool()).unwrap());
    let (_, lions) = discover_offer(&s);
    assert_eq!(s.object(lions).unwrap().card.name, "Savannah Lions");
}

/// Tarrian's Soulcleaver: vigilance; another artifact or creature going to a
/// graveyard from the battlefield puts a +1/+1 counter on the equipped creature.
#[test]
fn tarrians_soulcleaver_grows_the_equipped_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, BEAR_CUB])
        .battlefield(P1, &[MIND_STONE])
        .attached(P0, &TARRIANS_SOULCLEAVER, P0, &GRIZZLY_BEARS)
        .hand(P0, &[SHOCK, SHOCK, DISENCHANT])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::White, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let stone = s.find_on_battlefield(P1, &MIND_STONE).unwrap();
    assert!(s.has_keyword(bears, Keyword::Vigilance));
    let resolve_all = |s: GameState| {
        let mut s = s;
        while !s.stack.is_empty() {
            s = resolve_top(&s);
        }
        s
    };
    let s = resolve_all(cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(bears), Some(3), "a creature died");
    let s = resolve_all(cast(
        &s,
        P0,
        &DISENCHANT,
        vec![Target::Object(stone)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(bears), Some(4), "an artifact was destroyed");
    // The equipped creature itself surviving damage isn't another creature
    // dying: no counter.
    let s = resolve_all(cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(bears), Some(4));
}

/// Threefold Thunderhulk enters with three counters and makes that many
/// Gnomes, again each attack; {2} and another artifact for a counter.
#[test]
fn threefold_thunderhulk_makes_gnomes() {
    let s = Scenario::new()
        .hand(P0, &[THREEFOLD_THUNDERHULK])
        .mana(P0, ManaType::Colorless, 7)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &THREEFOLD_THUNDERHULK,
        vec![],
        Payment::from_pool(),
    )));
    let hulk = s.find_on_battlefield(P0, &THREEFOLD_THUNDERHULK).unwrap();
    assert_eq!((s.power(hulk), s.toughness(hulk)), (Some(3), Some(3)));
    assert_eq!(named_count(&s, P0, "Gnome Token"), 3);

    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[THREEFOLD_THUNDERHULK])
        .counters(P0, &THREEFOLD_THUNDERHULK, CounterKind::PlusOnePlusOne, 3)
        .build();
    let hulk = s.find_on_battlefield(P0, &THREEFOLD_THUNDERHULK).unwrap();
    let s = resolve_top(&attack(&s, P0, &[hulk], P1));
    assert_eq!(named_count(&s, P0, "Gnome Token"), 3);

    let s = Scenario::new()
        .battlefield(P0, &[THREEFOLD_THUNDERHULK, MIND_STONE])
        .counters(P0, &THREEFOLD_THUNDERHULK, CounterKind::PlusOnePlusOne, 3)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let hulk = s.find_on_battlefield(P0, &THREEFOLD_THUNDERHULK).unwrap();
    let stone = s.find_on_battlefield(P0, &MIND_STONE).unwrap();
    let index = ability_index(&s, hulk, "Sacrifice another artifact");
    let go = |victim| {
        activate(
            &s,
            P0,
            hulk,
            index,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(victim)],
                ..Payment::from_pool()
            },
        )
    };
    assert!(go(hulk).is_err(), "another artifact");
    let s = resolve_top(&go(stone).unwrap());
    assert_eq!(s.power(hulk), Some(4));
}

/// Treasure Map: scry and a landmark counter; the third transforms it into
/// Treasure Cove and makes three Treasures; Treasure Cove sacrifices a
/// Treasure to draw.
#[test]
fn treasure_map_transforms_after_three_landmarks() {
    let s = Scenario::new()
        .battlefield(P0, &[TREASURE_MAP_TREASURE_COVE])
        .counters(
            P0,
            &TREASURE_MAP_TREASURE_COVE,
            CounterKind::Named("landmark".into()),
            2,
        )
        .library(P0, &[FOREST, SWAMP])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let map = s
        .find_on_battlefield(P0, &TREASURE_MAP_TREASURE_COVE)
        .unwrap();
    let index = ability_index(&s, map, "Scry 1");
    let s = resolve_top(&activate(&s, P0, map, index, vec![], Payment::from_pool()).unwrap());
    let s = keep_all(&s);
    let cove = s
        .find_on_battlefield(P0, &TREASURE_MAP_TREASURE_COVE)
        .unwrap();
    assert_eq!(face_name(&s, cove), "Treasure Cove");
    assert_eq!(named_count(&s, P0, "Treasure Token"), 3);
    assert_eq!(counters_of(&s, cove, "landmark"), 0);

    let s = Scenario::new()
        .battlefield_transformed(P0, &[TREASURE_MAP_TREASURE_COVE])
        .battlefield(P0, &[MIND_STONE])
        .library(P0, &[FOREST])
        .build();
    let cove = s
        .find_on_battlefield(P0, &TREASURE_MAP_TREASURE_COVE)
        .unwrap();
    let index = ability_index(&s, cove, "Sacrifice a Treasure");
    let treasure = s.find_on_battlefield(P0, &MIND_STONE).unwrap();
    assert!(
        activate(
            &s,
            P0,
            cove,
            index,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(treasure)],
                ..Payment::default()
            },
        )
        .is_err(),
        "a Treasure only"
    );
    let s = Scenario::new()
        .battlefield_transformed(P0, &[TREASURE_MAP_TREASURE_COVE])
        .battlefield(P0, &[BURIED_TREASURE])
        .library(P0, &[FOREST])
        .build();
    let cove = s
        .find_on_battlefield(P0, &TREASURE_MAP_TREASURE_COVE)
        .unwrap();
    let treasure = s.find_on_battlefield(P0, &BURIED_TREASURE).unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            cove,
            index,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(treasure)],
                ..Payment::default()
            },
        )
        .unwrap(),
    );
    assert_eq!(s.player(P0).hand.len(), 1);

    let s = Scenario::new()
        .battlefield(P0, &[TREASURE_MAP_TREASURE_COVE])
        .library(P0, &[FOREST, SWAMP])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let map = s
        .find_on_battlefield(P0, &TREASURE_MAP_TREASURE_COVE)
        .unwrap();
    let index = ability_index(&s, map, "Scry 1");
    let s = resolve_top(&activate(&s, P0, map, index, vec![], Payment::from_pool()).unwrap());
    let s = keep_all(&s);
    assert_eq!(face_name(&s, map), "Treasure Map");
    assert_eq!(counters_of(&s, map, "landmark"), 1);
}

/// Captivating Cave: {T}: {C}; {1},{T}: one mana of any color; {4},{T},
/// sacrifice it for two +1/+1 counters on a creature, at sorcery speed.
#[test]
fn captivating_cave_has_three_abilities() {
    let s = Scenario::new()
        .battlefield(P0, &[CAPTIVATING_CAVE, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let cave = s.find_on_battlefield(P0, &CAPTIVATING_CAVE).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(s.characteristics(cave).unwrap().has_subtype("Cave"));
    let colorless = activate(&s, P0, cave, 0, vec![], Payment::default()).unwrap();
    assert_eq!(colorless.player(P0).mana_pool.get(ManaType::Colorless), 6);
    let any = activate_for_mana(&s, P0, cave, 1, Payment::from_pool(), ManaType::Blue).unwrap();
    assert_eq!(any.player(P0).mana_pool.get(ManaType::Blue), 1);
    let index = ability_index(&s, cave, "Put two +1/+1 counters");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            cave,
            index,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.power(bears), Some(4));
    assert!(s.find_in_graveyard(P0, &CAPTIVATING_CAVE).is_some());
}

/// Cavernous Maw becomes a 3/3 Elemental creature (still a Cave land) only
/// with three or more other Caves you control and Cave cards in your graveyard.
#[test]
fn cavernous_maw_needs_three_other_caves() {
    let animate = |s: &GameState| {
        let maw = s.find_on_battlefield(P0, &CAVERNOUS_MAW).unwrap();
        let index = ability_index(s, maw, "becomes a 3/3");
        (
            maw,
            activate(s, P0, maw, index, vec![], Payment::from_pool()),
        )
    };
    let s = Scenario::new()
        .battlefield(P0, &[CAVERNOUS_MAW, CAPTIVATING_CAVE, PROMISING_VEIN])
        .battlefield(P1, &[VOLATILE_FAULT])
        .graveyard(P0, &[VOLATILE_FAULT])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let (_, two_and_one) = animate(&s);
    assert!(
        two_and_one.is_ok(),
        "two Caves and a Cave card in the graveyard"
    );
    let s = Scenario::new()
        .battlefield(P0, &[CAVERNOUS_MAW, CAPTIVATING_CAVE, PROMISING_VEIN])
        .battlefield(P1, &[VOLATILE_FAULT, VOLATILE_FAULT])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let (_, refused) = animate(&s);
    assert!(refused.is_err(), "their Caves don't count");
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                CAVERNOUS_MAW,
                CAPTIVATING_CAVE,
                PROMISING_VEIN,
                VOLATILE_FAULT,
            ],
        )
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let (maw, go) = animate(&s);
    let s = resolve_top(&go.unwrap());
    let chars = s.characteristics(maw).unwrap();
    assert!(chars.is_land() && chars.has_subtype("Cave") && chars.has_subtype("Elemental"));
    assert_eq!((s.power(maw), s.toughness(maw)), (Some(3), Some(3)));
}

/// Forgotten Monument gives your other Caves "{T}, Pay 1 life: Add one mana
/// of any color."
#[test]
fn forgotten_monument_lets_other_caves_make_any_color() {
    let s = Scenario::new()
        .battlefield(P0, &[FORGOTTEN_MONUMENT, PROMISING_VEIN])
        .battlefield(P1, &[CAPTIVATING_CAVE])
        .build();
    let monument = s.find_on_battlefield(P0, &FORGOTTEN_MONUMENT).unwrap();
    let vein = s.find_on_battlefield(P0, &PROMISING_VEIN).unwrap();
    let theirs = s.find_on_battlefield(P1, &CAPTIVATING_CAVE).unwrap();
    let abilities = |id| s.abilities_of(id).len();
    assert_eq!(abilities(vein), 3, "its own two and the granted one");
    assert_eq!(
        abilities(monument),
        2,
        "its mana ability and the grant, not the granted one"
    );
    assert_eq!(abilities(theirs), 3, "theirs is its own");
    let s = activate_for_mana(&s, P0, vein, 2, Payment::default(), ManaType::Green).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 1);
    assert_eq!(s.player(P0).life, 19);
}

/// The Hidden Caves: enter tapped, tap for one color, and discover 4 for five
/// mana, tap and sacrifice, at sorcery speed.
#[test]
fn hidden_caves_discover_four() {
    for (land, color) in [
        (HIDDEN_CATARACT, ManaType::Blue),
        (HIDDEN_COURTYARD, ManaType::White),
        (HIDDEN_NECROPOLIS, ManaType::Black),
        (HIDDEN_NURSERY, ManaType::Green),
        (HIDDEN_VOLCANO, ManaType::Red),
    ] {
        let s = Scenario::new()
            .hand(P0, std::slice::from_ref(&land))
            .build();
        let s = play_land(&s, P0, &land);
        let id = s.find_on_battlefield(P0, &land).unwrap();
        assert!(s.object(id).unwrap().tapped, "enters tapped");

        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(&land))
            .library(P0, &[SAVANNAH_LIONS])
            .mana(P0, color, 1)
            .mana(P0, ManaType::Colorless, 4)
            .build();
        let id = s.find_on_battlefield(P0, &land).unwrap();
        assert!(s.characteristics(id).unwrap().has_subtype("Cave"));
        let index = ability_index(&s, id, "Discover 4");
        let s = resolve_top(&activate(&s, P0, id, index, vec![], Payment::from_pool()).unwrap());
        let (player, lions) = discover_offer(&s);
        assert_eq!(player, P0);
        assert_eq!(s.object(lions).unwrap().card.name, "Savannah Lions");
        assert!(s.find_on_battlefield(P0, &land).is_none(), "sacrificed");

        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(&land))
            .active_player(P1)
            .mana(P0, color, 1)
            .mana(P0, ManaType::Colorless, 4)
            .build();
        let id = s.find_on_battlefield(P0, &land).unwrap();
        assert!(
            activate(&s, P0, id, index, vec![], Payment::from_pool()).is_err(),
            "only as a sorcery"
        );
    }
}

/// Promising Vein: sacrifice it for {1} to fetch a basic land, tapped.
#[test]
fn promising_vein_fetches_a_basic_land() {
    let s = Scenario::new()
        .battlefield(P0, &[PROMISING_VEIN])
        .library(P0, &[SHOCK, FOREST])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let vein = s.find_on_battlefield(P0, &PROMISING_VEIN).unwrap();
    let index = ability_index(&s, vein, "Search your library");
    let s = resolve_top(&activate(&s, P0, vein, index, vec![], Payment::from_pool()).unwrap());
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    assert!(s.object(forest).unwrap().tapped);
    assert!(s.find_in_graveyard(P0, &PROMISING_VEIN).is_some());
}

/// The animation of a Restless land, then its attack trigger.
fn animate_and_attack(
    land: OracleId,
    others: &[OracleId],
    mana: &[(ManaType, u32)],
    animate_text: &str,
) -> (GameState, ObjectId) {
    let mut sc = Scenario::new()
        .battlefield(P0, std::slice::from_ref(&land))
        .battlefield(P0, others);
    for (kind, n) in mana {
        sc = sc.mana(P0, *kind, *n);
    }
    let s = sc.build();
    let id = s.find_on_battlefield(P0, &land).unwrap();
    let index = ability_index(&s, id, animate_text);
    let s = resolve_top(&activate(&s, P0, id, index, vec![], Payment::from_pool()).unwrap());
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    (s, id)
}

/// Restless Anchorage: enters tapped; a 2/3 white and blue flying Bird; makes a
/// Map token when it attacks.
#[test]
fn restless_anchorage_attacks_for_a_map() {
    let s = Scenario::new().hand(P0, &[RESTLESS_ANCHORAGE]).build();
    let s = play_land(&s, P0, &RESTLESS_ANCHORAGE);
    assert!(
        s.object(s.find_on_battlefield(P0, &RESTLESS_ANCHORAGE).unwrap())
            .unwrap()
            .tapped
    );

    let (s, land) = animate_and_attack(
        RESTLESS_ANCHORAGE,
        &[],
        &[
            (ManaType::White, 1),
            (ManaType::Blue, 1),
            (ManaType::Colorless, 1),
        ],
        "2/3 white and blue Bird",
    );
    let chars = s.characteristics(land).unwrap();
    assert!(chars.is_land() && chars.has_subtype("Bird"));
    assert_eq!((s.power(land), s.toughness(land)), (Some(2), Some(3)));
    assert!(s.has_keyword(land, Keyword::Flying));
    let s = resolve_top(&attack(&s, P0, &[land], P1));
    assert_eq!(named_count(&s, P0, "Map Token"), 1);
}

/// Restless Prairie: a 3/3 green and white Llama; when it attacks, other
/// creatures you control get +1/+1.
#[test]
fn restless_prairie_pumps_the_other_creatures() {
    let (s, land) = animate_and_attack(
        RESTLESS_PRAIRIE,
        &[GRIZZLY_BEARS],
        &[
            (ManaType::Green, 1),
            (ManaType::White, 1),
            (ManaType::Colorless, 2),
        ],
        "3/3 green and white Llama",
    );
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!((s.power(land), s.toughness(land)), (Some(3), Some(3)));
    let s = resolve_top(&attack(&s, P0, &[land], P1));
    assert_eq!(s.power(bears), Some(3), "not attacking, still pumped");
    assert_eq!(s.power(land), Some(3), "other creatures only");
}

/// Restless Ridgeline: a 3/4 red and green Dinosaur; when it attacks, another
/// attacking creature gets +2/+0 and untaps.
#[test]
fn restless_ridgeline_pumps_and_untaps_another_attacker() {
    let (s, land) = animate_and_attack(
        RESTLESS_RIDGELINE,
        &[GRIZZLY_BEARS, BEAR_CUB],
        &[
            (ManaType::Red, 1),
            (ManaType::Green, 1),
            (ManaType::Colorless, 2),
        ],
        "3/4 red and green Dinosaur",
    );
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!((s.power(land), s.toughness(land)), (Some(3), Some(4)));
    let s = attack(&s, P0, &[land, bears], P1);
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(cub)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "an attacking creature"
    );
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(land)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "another creature"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert_eq!(s.power(bears), Some(4));
    assert!(!s.object(bears).unwrap().tapped);
}

/// Restless Vents: a 2/3 black and red Insect with menace; when it attacks you
/// may discard a card to draw a card.
#[test]
fn restless_vents_loots_when_it_attacks() {
    let mut sc = Scenario::new()
        .battlefield(P0, &[RESTLESS_VENTS])
        .hand(P0, &[FOREST])
        .library(P0, &[SWAMP, SHOCK]);
    for (kind, n) in [
        (ManaType::Black, 1),
        (ManaType::Red, 1),
        (ManaType::Colorless, 1),
    ] {
        sc = sc.mana(P0, kind, n);
    }
    let s = sc.build();
    let land = s.find_on_battlefield(P0, &RESTLESS_VENTS).unwrap();
    let index = ability_index(&s, land, "2/3 black and red Insect");
    let s = resolve_top(&activate(&s, P0, land, index, vec![], Payment::from_pool()).unwrap());
    assert!(s.has_keyword(land, Keyword::Menace));
    assert_eq!((s.power(land), s.toughness(land)), (Some(2), Some(3)));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = resolve_top(&attack(&s, P0, &[land], P1));
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_hand(P0, &SWAMP).is_some());
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
}

/// Sunken Citadel: enters tapped, as it enters choose a color; one mana of it,
/// or two to activate abilities of lands only.
#[test]
fn sunken_citadel_makes_the_chosen_color() {
    let s = Scenario::new()
        .hand(P0, &[SUNKEN_CITADEL, SHOCK])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = play_land(&s, P0, &SUNKEN_CITADEL);
    // Red, the fourth color.
    let s = option(&s, P0, 3);
    let citadel = s.find_on_battlefield(P0, &SUNKEN_CITADEL).unwrap();
    assert!(s.object(citadel).unwrap().tapped);
    assert!(s.characteristics(citadel).unwrap().has_subtype("Cave"));
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain
    });
    let citadel = s.find_on_battlefield(P0, &SUNKEN_CITADEL).unwrap();
    assert!(!s.object(citadel).unwrap().tapped);
    let one = activate_for_mana(&s, P0, citadel, 2, Payment::default(), ManaType::Red)
        .or_else(|_| activate(&s, P0, citadel, 2, vec![], Payment::default()))
        .unwrap();
    assert_eq!(one.player(P0).mana_pool.get(ManaType::Red), 1);
    let two = activate_for_mana(&s, P0, citadel, 3, Payment::default(), ManaType::Red)
        .or_else(|_| activate(&s, P0, citadel, 3, vec![], Payment::default()))
        .unwrap();
    assert_eq!(two.player(P0).mana_pool.get(ManaType::Red), 2);
    assert!(
        try_cast(
            &two,
            P0,
            &SHOCK,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err(),
        "land abilities only"
    );
    assert!(
        try_cast(
            &one,
            P0,
            &SHOCK,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_ok()
    );
}

/// Volatile Fault: destroys a nonbasic land an opponent controls; that player
/// may fetch a basic land (untapped); you create a Treasure.
#[test]
fn volatile_fault_destroys_a_nonbasic_land() {
    let setup = || {
        Scenario::new()
            .battlefield(P0, &[VOLATILE_FAULT, PROMISING_VEIN])
            .battlefield(P1, &[CAPTIVATING_CAVE, FOREST])
            .library(P1, &[SWAMP, FOREST])
            .mana(P0, ManaType::Colorless, 1)
            .build()
    };
    let s = setup();
    let fault = s.find_on_battlefield(P0, &VOLATILE_FAULT).unwrap();
    let mine = s.find_on_battlefield(P0, &PROMISING_VEIN).unwrap();
    let basic = s.find_on_battlefield(P1, &FOREST).unwrap();
    let cave = s.find_on_battlefield(P1, &CAPTIVATING_CAVE).unwrap();
    let index = ability_index(&s, fault, "Destroy target nonbasic land");
    let go = |target| {
        activate(
            &s,
            P0,
            fault,
            index,
            vec![Target::Object(target)],
            Payment::from_pool(),
        )
    };
    assert!(go(basic).is_err(), "nonbasic");
    assert!(go(mine).is_err(), "an opponent's");
    let after = resolve_top(&go(cave).unwrap());
    assert!(after.find_in_graveyard(P1, &CAPTIVATING_CAVE).is_some());
    let accepted = option(&after, P1, 1);
    let swamp = find_in_library(&accepted, P1, &SWAMP).unwrap();
    let accepted = choose(&accepted, P1, vec![swamp]);
    let swamp = accepted.find_on_battlefield(P1, &SWAMP).unwrap();
    assert!(!accepted.object(swamp).unwrap().tapped);
    assert_eq!(named_count(&accepted, P0, "Treasure Token"), 1);
    let declined = option(&after, P1, 0);
    assert!(declined.find_on_battlefield(P1, &SWAMP).is_none());
    assert_eq!(named_count(&declined, P0, "Treasure Token"), 1);
}
