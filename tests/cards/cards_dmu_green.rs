//! Dominaria United, green cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// Barkweave Crusher: "Enlist": it may tap a creature that came under its
/// controller's control before the turn began (not one that just entered).
#[test]
fn barkweave_crusher_enlists() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BARKWEAVE_CRUSHER, HILL_GIANT])
        .build();
    let crusher = s.find_on_battlefield(P0, &BARKWEAVE_CRUSHER).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    // Not itself.
    assert!(try_attack_enlisting(&s, P0, &[crusher], &[(crusher, crusher)], P1).is_err());
    let s = attack_enlisting(&s, P0, &[crusher], &[(crusher, giant)], P1);
    assert!(s.object(giant).unwrap().tapped);
    let s = resolve_top(&s);
    assert_eq!(s.power(crusher), Some(5));
    assert_eq!(s.toughness(crusher), Some(5));
}

/// Hexbane Tortoise: "Ward {2}. Enlist."
#[test]
fn hexbane_tortoise_has_ward_and_enlists() {
    let s = Scenario::new()
        .battlefield(P0, &[HEXBANE_TORTOISE])
        .hand(P1, &[LIGHTNING_BOLT])
        .battlefield(P1, &[MOUNTAIN])
        .active_player(P1)
        .build();
    let tortoise = s.find_on_battlefield(P0, &HEXBANE_TORTOISE).unwrap();
    let mountain = s.find_on_battlefield(P1, &MOUNTAIN).unwrap();
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(tortoise)],
        Payment::tap(&[mountain]),
    );
    assert_eq!(s.stack.len(), 2, "ward triggers");
    // P1 declines to pay {2}: the Bolt is countered.
    let s = pay(&resolve_top(&s), P1, None);
    assert_eq!(s.stack.len(), 0);
    assert_eq!(s.player(P1).graveyard.len(), 1, "the countered Bolt");
    assert!(s.find_on_battlefield(P0, &HEXBANE_TORTOISE).is_some());

    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[HEXBANE_TORTOISE, GRIZZLY_BEARS])
        .build();
    let tortoise = s.find_on_battlefield(P0, &HEXBANE_TORTOISE).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&attack_enlisting(
        &s,
        P0,
        &[tortoise],
        &[(tortoise, bears)],
        P1,
    ));
    assert_eq!(s.power(tortoise), Some(5));
}

/// Linebreaker Baloth: "Enlist. This creature can't be blocked by
/// creatures with power 2 or less."
#[test]
fn linebreaker_baloth_cant_be_blocked_by_small_creatures() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[LINEBREAKER_BALOTH, GRIZZLY_BEARS])
        .battlefield(P1, &[GOBLIN_PIKER, HILL_GIANT])
        .build();
    let baloth = s.find_on_battlefield(P0, &LINEBREAKER_BALOTH).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let piker = s.find_on_battlefield(P1, &GOBLIN_PIKER).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&attack_enlisting(&s, P0, &[baloth], &[(baloth, bears)], P1));
    assert_eq!(s.power(baloth), Some(6));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let blocks = |blocker: ObjectId| {
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker,
                    attacker: baloth,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(blocks(piker).is_err());
    assert!(blocks(giant).is_ok());
}

/// Casts the read-ahead Saga `saga` from P0's hand (paying from the pool),
/// lets it resolve and chooses `chapter` as it enters (rule 702.155b).
fn green_read_ahead(s: &GameState, saga: &OracleId, chapter: usize) -> GameState {
    let s = resolve_top(&cast(s, P0, saga, vec![], Payment::from_pool()));
    assert!(
        matches!(
            s.pending,
            Some(Decision::EnterChoice {
                kind: EnterChoiceKind::Number {
                    min: 1,
                    max: Some(3),
                },
                ..
            })
        ),
        "read ahead asks for the chapter: {:?}",
        s.pending
    );
    option(&s, P0, chapter)
}

/// The Weatherseed Treaty I: "Search your library for a basic land card, put
/// it onto the battlefield tapped, then shuffle."
#[test]
fn the_weatherseed_treaty_chapter_one_fetches_a_tapped_basic() {
    let s = Scenario::new()
        .hand(P0, &[THE_WEATHERSEED_TREATY])
        .library(P0, &[SERRA_ANGEL, FOREST])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = resolve_top(&green_read_ahead(&s, &THE_WEATHERSEED_TREATY, 1));
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    let forest = s
        .find_on_battlefield(P0, &FOREST)
        .expect("onto the battlefield");
    assert!(s.object(forest).unwrap().tapped);
}

/// The Weatherseed Treaty II: "Create a 1/1 green Saproling creature
/// token."
#[test]
fn the_weatherseed_treaty_chapter_two_makes_a_saproling() {
    let s = Scenario::new()
        .hand(P0, &[THE_WEATHERSEED_TREATY])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = resolve_top(&green_read_ahead(&s, &THE_WEATHERSEED_TREATY, 2));
    let saproling = s
        .permanents()
        .find(|o| o.card.name == "Saproling Token")
        .expect("a Saproling token")
        .id;
    assert_eq!(
        (s.power(saproling), s.toughness(saproling)),
        (Some(1), Some(1))
    );
}

/// The Weatherseed Treaty III: "Domain — Target creature you control gets
/// +X/+X and gains trample until end of turn, where X is the number of
/// basic land types among lands you control."
#[test]
fn the_weatherseed_treaty_chapter_three_pumps_by_domain() {
    let s = Scenario::new()
        .hand(P0, &[THE_WEATHERSEED_TREATY])
        .battlefield(P0, &[GRIZZLY_BEARS, FOREST, FOREST, ISLAND, PLAINS])
        .mana(P0, ManaType::Green, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = green_read_ahead(&s, &THE_WEATHERSEED_TREATY, 3);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(5), Some(5)));
    assert!(s.has_keyword(bears, Keyword::Trample));
}

/// The World Spell I, II: "Look at the top seven cards of your library. You
/// may reveal a non-Saga permanent card from among them and put it into
/// your hand. Put the rest on the bottom of your library in a random
/// order."
#[test]
fn the_world_spell_chapter_one_finds_a_non_saga_permanent() {
    let s = Scenario::new()
        .hand(P0, &[THE_WORLD_SPELL])
        .library(
            P0,
            &[
                LOVE_SONG_OF_NIGHT_AND_DAY,
                LIGHTNING_BOLT,
                SERRA_ANGEL,
                SHOCK,
                SHOCK,
                SHOCK,
                SHOCK,
                FOREST,
            ],
        )
        .mana(P0, ManaType::Green, 7)
        .build();
    let s = resolve_top(&green_read_ahead(&s, &THE_WORLD_SPELL, 1));
    let saga = find_in_library(&s, P0, &LOVE_SONG_OF_NIGHT_AND_DAY).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![saga]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "a Saga can't be chosen"
    );
    let angel = find_in_library(&s, P0, &SERRA_ANGEL).unwrap();
    let s = choose(&s, P0, vec![angel]);
    assert!(s.find_in_hand(P0, &SERRA_ANGEL).is_some());
    // The eighth card is now on top; the six others went to the bottom.
    let top = s.player(P0).library[0];
    assert_eq!(s.object(top).unwrap().card.name, "Forest");
    assert_eq!(s.player(P0).library.len(), 7);
}

/// The World Spell III: "Put up to two non-Saga permanent cards from your
/// hand onto the battlefield."
#[test]
fn the_world_spell_chapter_three_puts_two_permanents_onto_the_battlefield() {
    let s = Scenario::new()
        .hand(
            P0,
            &[
                THE_WORLD_SPELL,
                SERRA_ANGEL,
                GRIZZLY_BEARS,
                LOVE_SONG_OF_NIGHT_AND_DAY,
                LIGHTNING_BOLT,
            ],
        )
        .mana(P0, ManaType::Green, 7)
        .build();
    let s = resolve_top(&green_read_ahead(&s, &THE_WORLD_SPELL, 3));
    for not_allowed in [LOVE_SONG_OF_NIGHT_AND_DAY, LIGHTNING_BOLT] {
        let card = s.find_in_hand(P0, &not_allowed).unwrap();
        assert!(
            apply(
                &s,
                GameAction::ChooseObjects {
                    player: P0,
                    objects: vec![card]
                },
                &ApplyFlags::NONE
            )
            .is_err(),
            "{not_allowed:?}"
        );
    }
    let angel = s.find_in_hand(P0, &SERRA_ANGEL).unwrap();
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let s = choose(&s, P0, vec![angel, bears]);
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// Defiler of Vigor: "As an additional cost to cast green permanent
/// spells, you may pay 2 life. Those spells cost {G} less ... Whenever you
/// cast a green permanent spell, put a +1/+1 counter on each creature you
/// control."
#[test]
fn defiler_of_vigor_pays_life_for_green_and_grows_the_team() {
    let s = Scenario::new()
        .battlefield(P0, &[DEFILER_OF_VIGOR, HILL_GIANT])
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let defiler = s.find_on_battlefield(P0, &DEFILER_OF_VIGOR).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let s = cast(
        &s,
        P0,
        &GRIZZLY_BEARS,
        vec![],
        Payment {
            additional: vec![AdditionalCost::LifeForReduction(defiler)],
            ..Payment::from_pool()
        },
    );
    assert_eq!(s.player(P0).life, 18);
    let s = resolve_top(&s);
    assert_eq!(s.power(giant), Some(4));
    assert_eq!(s.power(defiler), Some(7));
    let s = resolve_top(&s);
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(s.power(bears), Some(2), "the Bears were a spell then");
}

/// Urborg Lhurgoyf: "Kicker {U} and/or {B}. As this creature enters, mill
/// three cards for each time it was kicked. Urborg Lhurgoyf's power is
/// equal to the number of creature cards in your graveyard and its
/// toughness is equal to that number plus 1."
#[test]
fn urborg_lhurgoyf_mills_per_kick_and_counts_creatures() {
    let s = Scenario::new()
        .hand(P0, &[URBORG_LHURGOYF])
        .library(
            P0,
            &[
                GRIZZLY_BEARS,
                HILL_GIANT,
                FOREST,
                CRAW_WURM,
                ISLAND,
                SWAMP,
                PLAINS,
            ],
        )
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = cast(
        &s,
        P0,
        &URBORG_LHURGOYF,
        vec![],
        Payment {
            additional: vec![AdditionalCost::KickerAt(0), AdditionalCost::KickerAt(1)],
            ..Payment::from_pool()
        },
    );
    let s = resolve_top(&s);
    assert_eq!(
        s.player(P0).graveyard.len(),
        6,
        "three for each of two kicks"
    );
    let goyf = s.find_on_battlefield(P0, &URBORG_LHURGOYF).unwrap();
    assert_eq!(s.power(goyf), Some(3));
    assert_eq!(s.toughness(goyf), Some(4));

    let s = Scenario::new()
        .hand(P0, &[URBORG_LHURGOYF])
        .library(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &URBORG_LHURGOYF,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.player(P0).graveyard.is_empty(), "unkicked: no mill");
}

/// Pays from the pool, kicking the kickers at these indexes (702.33).
fn green_kick(kickers: &[usize]) -> Payment {
    Payment {
        additional: kickers
            .iter()
            .map(|&i| AdditionalCost::KickerAt(i))
            .collect(),
        ..Payment::from_pool()
    }
}

/// Whether the pending target choice refuses these targets.
fn targets_refused(s: &GameState, player: PlayerId, targets: Vec<Target>) -> bool {
    apply(
        s,
        GameAction::ChooseTargets { player, targets },
        &ApplyFlags::NONE,
    )
    .is_err()
}

/// Whether the pending object choice refuses these objects.
fn objects_refused(s: &GameState, player: PlayerId, objects: Vec<ObjectId>) -> bool {
    apply(
        s,
        GameAction::ChooseObjects { player, objects },
        &ApplyFlags::NONE,
    )
    .is_err()
}

/// Bog Badger: "Kicker {B}. When this creature enters, if it was kicked,
/// creatures you control gain menace until end of turn."
#[test]
fn bog_badger_kicked_gives_the_team_menace() {
    let build = || {
        Scenario::new()
            .hand(P0, &[BOG_BADGER])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .mana(P0, ManaType::Green, 3)
            .mana(P0, ManaType::Black, 1)
            .build()
    };
    let s = build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(&s, P0, &BOG_BADGER, vec![], green_kick(&[0])));
    let s = resolve_top(&s);
    let badger = s.find_on_battlefield(P0, &BOG_BADGER).unwrap();
    assert!(s.has_keyword(bears, Keyword::Menace));
    assert!(s.has_keyword(badger, Keyword::Menace));

    let s = build();
    let s = resolve_top(&cast(&s, P0, &BOG_BADGER, vec![], Payment::from_pool()));
    assert!(s.stack.is_empty(), "no trigger unkicked");
    assert!(!s.has_keyword(bears, Keyword::Menace));
}

/// Colossal Growth: "+3/+3; if kicked, instead +4/+4 and trample and haste."
#[test]
fn colossal_growth_kicked_and_unkicked() {
    let build = || {
        Scenario::new()
            .hand(P0, &[COLOSSAL_GROWTH])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .mana(P0, ManaType::Green, 2)
            .mana(P0, ManaType::Red, 1)
            .build()
    };
    let s = build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let u = resolve_top(&cast(
        &s,
        P0,
        &COLOSSAL_GROWTH,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!((u.power(bears), u.toughness(bears)), (Some(5), Some(5)));
    assert!(!u.has_keyword(bears, Keyword::Trample));
    assert!(!u.has_keyword(bears, Keyword::Haste));
    let k = resolve_top(&cast(
        &s,
        P0,
        &COLOSSAL_GROWTH,
        vec![Target::Object(bears)],
        green_kick(&[0]),
    ));
    assert_eq!((k.power(bears), k.toughness(bears)), (Some(6), Some(6)));
    assert!(k.has_keyword(bears, Keyword::Trample));
    assert!(k.has_keyword(bears, Keyword::Haste));
}

/// Deathbloom Gardener: "Deathtouch. {T}: Add one mana of any color."
#[test]
fn deathbloom_gardener_taps_for_any_color() {
    let s = Scenario::new()
        .battlefield(P0, &[DEATHBLOOM_GARDENER])
        .build();
    let g = s.find_on_battlefield(P0, &DEATHBLOOM_GARDENER).unwrap();
    assert!(s.has_keyword(g, Keyword::Deathtouch));
    let i = s
        .abilities_of(g)
        .iter()
        .position(|a| matches!(a, Ability::Activated(x) if x.mana_ability))
        .unwrap();
    for color in [ManaType::White, ManaType::Red, ManaType::Green] {
        let t = activate_for_mana(&s, P0, g, i, Payment::default(), color).unwrap();
        assert_eq!(t.player(P0).mana_pool.get(color), 1);
    }
}

/// Elfhame Wurm: "Vigilance, trample".
#[test]
fn elfhame_wurm_has_vigilance_and_trample() {
    let s = Scenario::new().battlefield(P0, &[ELFHAME_WURM]).build();
    let w = s.find_on_battlefield(P0, &ELFHAME_WURM).unwrap();
    assert!(s.has_keyword(w, Keyword::Vigilance));
    assert!(s.has_keyword(w, Keyword::Trample));
}

/// Elvish Hydromancer: "Kicker {3}{U}. When this creature enters, if it was
/// kicked, create a token that's a copy of target creature you control."
#[test]
fn elvish_hydromancer_copies_a_creature_when_kicked() {
    let build = || {
        Scenario::new()
            .hand(P0, &[ELVISH_HYDROMANCER])
            .battlefield(P0, &[SERRA_ANGEL])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .mana(P0, ManaType::Green, 6)
            .mana(P0, ManaType::Blue, 1)
            .build()
    };
    let s = build();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(&s, P0, &ELVISH_HYDROMANCER, vec![], green_kick(&[0])));
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    assert!(targets_refused(&s, P0, vec![Target::Object(theirs)]));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    let angels = s
        .permanents()
        .filter(|o| o.card.name == "Serra Angel")
        .count();
    assert_eq!(angels, 2, "the original and the token copy");

    let s = build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ELVISH_HYDROMANCER,
        vec![],
        Payment::from_pool(),
    ));
    assert!(
        s.pending.is_none() && s.stack.is_empty(),
        "no trigger unkicked"
    );
}

/// Floriferous Vinewall: "Defender. When this creature enters, look at the
/// top six cards ... You may reveal a land card from among them and put it
/// into your hand. Put the rest on the bottom ... in a random order."
#[test]
fn floriferous_vinewall_finds_a_land_among_the_top_six() {
    let build = || {
        Scenario::new()
            .hand(P0, &[FLORIFEROUS_VINEWALL])
            .library(
                P0,
                &[
                    GRIZZLY_BEARS,
                    GRIZZLY_BEARS,
                    FOREST,
                    GRIZZLY_BEARS,
                    GRIZZLY_BEARS,
                    GRIZZLY_BEARS,
                    ISLAND,
                    SWAMP,
                ],
            )
            .mana(P0, ManaType::Green, 2)
            .build()
    };
    let s = build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FLORIFEROUS_VINEWALL,
        vec![],
        Payment::from_pool(),
    ));
    let wall = s.find_on_battlefield(P0, &FLORIFEROUS_VINEWALL).unwrap();
    assert!(s.has_keyword(wall, Keyword::Defender));
    let s = resolve_top(&s);
    let island = find_in_library(&s, P0, &ISLAND).unwrap();
    assert!(
        objects_refused(&s, P0, vec![island]),
        "the seventh card isn't among the top six"
    );
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert_eq!(s.player(P0).library.len(), 7);

    let s = build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &FLORIFEROUS_VINEWALL,
        vec![],
        Payment::from_pool(),
    )));
    let s = choose(&s, P0, vec![]);
    assert!(s.find_in_hand(P0, &FOREST).is_none());
    assert_eq!(s.player(P0).library.len(), 8);
}

/// Gaea's Might: "Domain — Target creature gets +1/+1 until end of turn for
/// each basic land type among lands you control."
#[test]
fn gaeas_might_pumps_by_domain() {
    let s = Scenario::new()
        .hand(P0, &[GAEAS_MIGHT])
        .battlefield(P0, &[GRIZZLY_BEARS, FOREST, FOREST, ISLAND, SWAMP])
        .battlefield(P1, &[MOUNTAIN])
        .mana(P0, ManaType::Green, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GAEAS_MIGHT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(5), Some(5)));
}

/// Herd Migration: "Domain — Create a 3/3 green Beast creature token for
/// each basic land type among lands you control."
#[test]
fn herd_migration_makes_beasts_by_domain() {
    let s = Scenario::new()
        .hand(P0, &[HERD_MIGRATION])
        .battlefield(P0, &[FOREST, FOREST, ISLAND])
        .mana(P0, ManaType::Green, 7)
        .build();
    let s = resolve_top(&cast(&s, P0, &HERD_MIGRATION, vec![], Payment::from_pool()));
    let beasts: Vec<_> = s
        .permanents()
        .filter(|o| o.card.name == "Beast Token")
        .collect();
    assert_eq!(beasts.len(), 2);
    assert_eq!(s.power(beasts[0].id), Some(3));
}

/// Herd Migration: "{1}{G}, Discard this card: Search your library for a
/// basic land card, reveal it, put it into your hand, then shuffle. You
/// gain 3 life."
#[test]
fn herd_migration_discards_to_fetch_a_basic_land() {
    let s = Scenario::new()
        .hand(P0, &[HERD_MIGRATION])
        .library(P0, &[FOREST, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let card = s.find_in_hand(P0, &HERD_MIGRATION).unwrap();
    let i = ability_index(&s, card, "Discard this card");
    let life = s.player(P0).life;
    let s = resolve_top(&activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap());
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert!(s.find_in_hand(P0, &HERD_MIGRATION).is_none());
    assert_eq!(s.player(P0).graveyard.len(), 1);
    assert_eq!(s.player(P0).life, life + 3);
}

/// Leaf-Crowned Visionary: "Other Elves you control get +1/+1. Whenever you
/// cast an Elf spell, you may pay {G}. If you do, draw a card."
#[test]
fn leaf_crowned_visionary_pumps_elves_and_draws() {
    let s = Scenario::new()
        .hand(P0, &[LLANOWAR_ELVES, GRIZZLY_BEARS])
        .battlefield(P0, &[LEAF_CROWNED_VISIONARY, ELVISH_MYSTIC, GRIZZLY_BEARS])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Green, 3)
        .build();
    let visionary = s.find_on_battlefield(P0, &LEAF_CROWNED_VISIONARY).unwrap();
    let mystic = s.find_on_battlefield(P0, &ELVISH_MYSTIC).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(s.power(mystic), Some(2));
    assert_eq!(s.power(visionary), Some(1), "other Elves only");
    assert_eq!(s.power(bears), Some(2));

    let c = cast(&s, P0, &LLANOWAR_ELVES, vec![], Payment::from_pool());
    let paid = pay(&resolve_top(&c), P0, Some(Payment::from_pool()));
    assert!(paid.find_in_hand(P0, &FOREST).is_some(), "drew a card");
    let declined = pay(&resolve_top(&c), P0, None);
    assert!(declined.find_in_hand(P0, &FOREST).is_none());

    let n = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    assert_eq!(n.stack.len(), 1, "a non-Elf spell doesn't trigger");
}

/// Llanowar Greenwidow: "Reach, trample. Domain — {7}{G}: Return this card
/// from your graveyard to the battlefield tapped. It gains 'If this
/// permanent would leave the battlefield, exile it instead ...' This
/// ability costs {1} less to activate for each basic land type."
#[test]
fn llanowar_greenwidow_returns_from_the_graveyard_and_exiles_when_it_leaves() {
    let build = |lands: &[OracleId], green: u32, black: u32| {
        Scenario::new()
            .graveyard(P0, &[LLANOWAR_GREENWIDOW])
            .battlefield(P0, lands)
            .hand(P0, &[MURDER])
            .mana(P0, ManaType::Green, green)
            .mana(P0, ManaType::Black, black)
            .build()
    };
    // Three basic land types: {4}{G}.
    let s = build(&[FOREST, ISLAND, PLAINS], 5, 3);
    let widow = s.player(P0).graveyard[0];
    let i = ability_index(&s, widow, "Return this card from your graveyard");
    let s = resolve_top(&activate(&s, P0, widow, i, vec![], Payment::from_pool()).unwrap());
    let widow = s.find_on_battlefield(P0, &LLANOWAR_GREENWIDOW).unwrap();
    assert!(s.object(widow).unwrap().tapped);
    assert!(s.has_keyword(widow, Keyword::Reach));
    assert!(s.has_keyword(widow, Keyword::Trample));
    let s = resolve_top(&cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(widow)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &LLANOWAR_GREENWIDOW).is_none());
    assert!(
        s.player(P0)
            .graveyard
            .iter()
            .all(|id| s.object(*id).unwrap().card.name != "Llanowar Greenwidow"),
        "exiled instead of dying"
    );
    exiled(&s, &LLANOWAR_GREENWIDOW);

    // One basic land type: {6}{G}, five mana isn't enough.
    let s = build(&[FOREST], 5, 0);
    let widow = s.player(P0).graveyard[0];
    let i = ability_index(&s, widow, "Return this card from your graveyard");
    assert!(activate(&s, P0, widow, i, vec![], Payment::from_pool()).is_err());
}

/// Llanowar Loamspeaker: "{T}: Add one mana of any color. {T}: Target land
/// you control becomes a 3/3 Elemental creature with haste until end of
/// turn. It's still a land. Activate only as a sorcery."
#[test]
fn llanowar_loamspeaker_animates_a_land_and_makes_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[LLANOWAR_LOAMSPEAKER, FOREST])
        .battlefield(P1, &[ISLAND])
        .build();
    let speaker = s.find_on_battlefield(P0, &LLANOWAR_LOAMSPEAKER).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let island = s.find_on_battlefield(P1, &ISLAND).unwrap();
    let i = ability_index(&s, speaker, "becomes a 3/3 Elemental");
    assert!(
        activate(
            &s,
            P0,
            speaker,
            i,
            vec![Target::Object(island)],
            Payment::default()
        )
        .is_err()
    );
    let a = resolve_top(
        &activate(
            &s,
            P0,
            speaker,
            i,
            vec![Target::Object(forest)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!((a.power(forest), a.toughness(forest)), (Some(3), Some(3)));
    assert!(a.has_keyword(forest, Keyword::Haste));
    assert!(
        a.characteristics(forest)
            .unwrap()
            .types
            .contains(&CardType::Land)
    );
    let m = s
        .abilities_of(speaker)
        .iter()
        .position(|a| matches!(a, Ability::Activated(x) if x.mana_ability))
        .unwrap();
    let t = activate_for_mana(&s, P0, speaker, m, Payment::default(), ManaType::Blue).unwrap();
    assert_eq!(t.player(P0).mana_pool.get(ManaType::Blue), 1);
}

/// Llanowar Stalker: "Whenever another creature you control enters, this
/// creature gets +1/+0 until end of turn."
#[test]
fn llanowar_stalker_grows_when_another_creature_enters() {
    let s = Scenario::new()
        .hand(P0, &[GRIZZLY_BEARS, LLANOWAR_STALKER])
        .battlefield(P0, &[LLANOWAR_STALKER])
        .mana(P0, ManaType::Green, 3)
        .build();
    let stalker = s.find_on_battlefield(P0, &LLANOWAR_STALKER).unwrap();
    let s = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    assert_eq!(s.power(stalker), Some(2));
    assert_eq!(s.toughness(stalker), Some(1));
    // The new Stalker doesn't trigger on itself; the first one does.
    let s = resolve_top(&cast(
        &s,
        P0,
        &LLANOWAR_STALKER,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 1, "only the first Stalker triggers");
}

/// Mossbeard Ancient: "Trample. When this creature enters, you gain 5 life."
#[test]
fn mossbeard_ancient_gains_five_life() {
    let s = Scenario::new()
        .hand(P0, &[MOSSBEARD_ANCIENT])
        .mana(P0, ManaType::Green, 7)
        .build();
    let life = s.player(P0).life;
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &MOSSBEARD_ANCIENT,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(s.player(P0).life, life + 5);
    let a = s.find_on_battlefield(P0, &MOSSBEARD_ANCIENT).unwrap();
    assert!(s.has_keyword(a, Keyword::Trample));
}

/// Nishoba Brawler: "Trample. Domain — its power is equal to the number of
/// basic land types among lands you control."
#[test]
fn nishoba_brawler_power_is_domain() {
    let s = Scenario::new()
        .battlefield(P0, &[NISHOBA_BRAWLER, FOREST, FOREST, ISLAND])
        .battlefield(P1, &[MOUNTAIN])
        .build();
    let b = s.find_on_battlefield(P0, &NISHOBA_BRAWLER).unwrap();
    assert_eq!((s.power(b), s.toughness(b)), (Some(2), Some(3)));
    assert!(s.has_keyword(b, Keyword::Trample));
    let s = Scenario::new()
        .battlefield(P0, &[NISHOBA_BRAWLER, FOREST, ISLAND, SWAMP, MOUNTAIN])
        .build();
    let b = s.find_on_battlefield(P0, &NISHOBA_BRAWLER).unwrap();
    assert_eq!(s.power(b), Some(4));
}

/// Territorial Maro: "Domain — power and toughness are each equal to twice
/// the number of basic land types among lands you control."
#[test]
fn territorial_maro_is_twice_domain() {
    let s = Scenario::new()
        .battlefield(P0, &[TERRITORIAL_MARO, FOREST, ISLAND, ISLAND])
        .build();
    let m = s.find_on_battlefield(P0, &TERRITORIAL_MARO).unwrap();
    assert_eq!((s.power(m), s.toughness(m)), (Some(4), Some(4)));
}

/// Yavimaya Sojourner: "Domain — This spell costs {1} less to cast for each
/// basic land type among lands you control."
#[test]
fn yavimaya_sojourner_costs_less_by_domain() {
    let build = |green: u32| {
        Scenario::new()
            .hand(P0, &[YAVIMAYA_SOJOURNER])
            .battlefield(P0, &[FOREST, ISLAND])
            .mana(P0, ManaType::Green, green)
            .build()
    };
    assert!(
        try_cast(
            &build(6),
            P0,
            &YAVIMAYA_SOJOURNER,
            vec![],
            Payment::from_pool()
        )
        .is_ok()
    );
    assert!(
        try_cast(
            &build(5),
            P0,
            &YAVIMAYA_SOJOURNER,
            vec![],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Yavimaya Iconoclast: "Kicker {R}. Trample. When this creature enters, if
/// it was kicked, it gets +1/+1 and gains haste until end of turn."
#[test]
fn yavimaya_iconoclast_kicked_gets_bigger_and_hasty() {
    let build = || {
        Scenario::new()
            .hand(P0, &[YAVIMAYA_ICONOCLAST])
            .mana(P0, ManaType::Green, 2)
            .mana(P0, ManaType::Red, 1)
            .build()
    };
    let s = build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &YAVIMAYA_ICONOCLAST,
        vec![],
        green_kick(&[0]),
    )));
    let c = s.find_on_battlefield(P0, &YAVIMAYA_ICONOCLAST).unwrap();
    assert_eq!((s.power(c), s.toughness(c)), (Some(4), Some(3)));
    assert!(s.has_keyword(c, Keyword::Haste));
    assert!(s.has_keyword(c, Keyword::Trample));

    let s = build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &YAVIMAYA_ICONOCLAST,
        vec![],
        Payment::from_pool(),
    ));
    let c = s.find_on_battlefield(P0, &YAVIMAYA_ICONOCLAST).unwrap();
    assert_eq!((s.power(c), s.toughness(c)), (Some(3), Some(2)));
    assert!(!s.has_keyword(c, Keyword::Haste));
}

/// Vineshaper Prodigy: "Kicker {1}{U}. When this creature enters, if it was
/// kicked, look at the top three cards of your library. Put one of them
/// into your hand and the rest on the bottom of your library in any order."
#[test]
fn vineshaper_prodigy_kicked_digs_three() {
    let build = || {
        Scenario::new()
            .hand(P0, &[VINESHAPER_PRODIGY])
            .library(P0, &[FOREST, ISLAND, SWAMP, PLAINS])
            .mana(P0, ManaType::Green, 2)
            .mana(P0, ManaType::Blue, 2)
            .build()
    };
    let s = build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &VINESHAPER_PRODIGY,
        vec![],
        green_kick(&[0]),
    )));
    let plains = find_in_library(&s, P0, &PLAINS).unwrap();
    assert!(
        objects_refused(&s, P0, vec![plains]),
        "the fourth card isn't among the top three"
    );
    let island = find_in_library(&s, P0, &ISLAND).unwrap();
    let s = choose(&s, P0, vec![island]);
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    assert_eq!(s.player(P0).library.len(), 3);

    let s = build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &VINESHAPER_PRODIGY,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.pending.is_none() && s.stack.is_empty());
    assert_eq!(s.player(P0).library.len(), 4);
}

/// Briar Hydra: "Trample. Domain — Whenever this creature deals combat
/// damage to a player, put X +1/+1 counters on target creature you control,
/// where X is the number of basic land types among lands you control."
#[test]
fn briar_hydra_puts_domain_counters_on_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[BRIAR_HYDRA, GRIZZLY_BEARS, FOREST, ISLAND])
        .battlefield(P1, &[MOUNTAIN])
        .build();
    let hydra = s.find_on_battlefield(P0, &BRIAR_HYDRA).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &MOUNTAIN).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[hydra], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    assert!(targets_refused(&s, P0, vec![Target::Object(theirs)]));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert_eq!(s.power(bears), Some(4), "two basic land types");
    assert_eq!(s.power(hydra), Some(6));
}

/// Quirion Beastcaller: "Whenever you cast a creature spell, put a +1/+1
/// counter on this creature. When this creature dies, distribute X +1/+1
/// counters among any number of target creatures you control, where X is
/// the number of +1/+1 counters on this creature."
#[test]
fn quirion_beastcaller_grows_then_distributes_its_counters() {
    let s = Scenario::new()
        .hand(P0, &[GRIZZLY_BEARS, LIGHTNING_BOLT])
        .battlefield(P0, &[QUIRION_BEASTCALLER])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let caller = s.find_on_battlefield(P0, &QUIRION_BEASTCALLER).unwrap();
    // A creature spell, not a noncreature one, adds a counter.
    let c = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let c = resolve_top(&c);
    assert_eq!(c.power(caller), Some(3));
    let bolt = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(bolt.stack.len(), 1, "no trigger for a noncreature spell");

    let s = Scenario::new()
        .hand(P0, &[MURDER])
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P0, &[QUIRION_BEASTCALLER])
        .counters(P0, &QUIRION_BEASTCALLER, CounterKind::PlusOnePlusOne, 3)
        .mana(P0, ManaType::Black, 3)
        .build();
    let caller = s.find_on_battlefield(P0, &QUIRION_BEASTCALLER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(caller)],
        Payment::from_pool(),
    ));
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    let s = resolve_top(&choose_targets(
        &s,
        P0,
        vec![
            Target::Object(bears),
            Target::Object(bears),
            Target::Object(giant),
        ],
    ));
    assert_eq!(s.power(bears), Some(4), "two of the three counters");
    assert_eq!(s.power(giant), Some(4), "the third");
}

/// Scout the Wilderness: "Kicker {1}{W}. Search your library for a basic
/// land card, put it onto the battlefield tapped, then shuffle. If this
/// spell was kicked, create two 1/1 white Soldier creature tokens."
#[test]
fn scout_the_wilderness_fetches_a_land_and_kicked_makes_soldiers() {
    let build = || {
        Scenario::new()
            .hand(P0, &[SCOUT_THE_WILDERNESS])
            .library(P0, &[FOREST, MOUNTAIN])
            .mana(P0, ManaType::Green, 3)
            .mana(P0, ManaType::White, 2)
            .build()
    };
    let s = build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SCOUT_THE_WILDERNESS,
        vec![],
        Payment::from_pool(),
    ));
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    let land = s.find_on_battlefield(P0, &FOREST).unwrap();
    assert!(s.object(land).unwrap().tapped);
    assert!(s.permanents().all(|o| o.card.name != "Soldier Token"));

    let s = build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SCOUT_THE_WILDERNESS,
        vec![],
        green_kick(&[0]),
    ));
    let mountain = find_in_library(&s, P0, &MOUNTAIN).unwrap();
    let s = choose(&s, P0, vec![mountain]);
    assert!(s.find_on_battlefield(P0, &MOUNTAIN).is_some());
    let soldiers = s
        .permanents()
        .filter(|o| o.card.name == "Soldier Token")
        .count();
    assert_eq!(soldiers, 2);
}

/// Silverback Elder: "Whenever you cast a creature spell, choose one —
/// Destroy target artifact or enchantment; look at the top five cards ...
/// put a land card onto the battlefield tapped ...; you gain 4 life."
#[test]
fn silverback_elder_destroys_digs_for_a_land_or_gains_life() {
    let build = || {
        Scenario::new()
            .hand(P0, &[GRIZZLY_BEARS, LIGHTNING_BOLT])
            .battlefield(P0, &[SILVERBACK_ELDER])
            .battlefield(P1, &[SOL_RING, GRIZZLY_BEARS])
            .library(
                P0,
                &[
                    GRIZZLY_BEARS,
                    FOREST,
                    GRIZZLY_BEARS,
                    GRIZZLY_BEARS,
                    GRIZZLY_BEARS,
                    ISLAND,
                ],
            )
            .mana(P0, ManaType::Green, 2)
            .mana(P0, ManaType::Red, 1)
            .build()
    };
    // Mode 1: destroy target artifact or enchantment.
    let s = build();
    let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    assert!(matches!(s.pending, Some(Decision::TriggerMode { .. })));
    let s = option(&s, P0, 0);
    assert!(targets_refused(&s, P0, vec![Target::Object(theirs)]));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(ring)]));
    assert!(s.find_on_battlefield(P1, &SOL_RING).is_none());

    // Mode 2: the top five; the Island is the sixth card.
    let s = build();
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let s = resolve_top(&option(&s, P0, 1));
    let island = find_in_library(&s, P0, &ISLAND).unwrap();
    assert!(objects_refused(&s, P0, vec![island]));
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    let land = s.find_on_battlefield(P0, &FOREST).unwrap();
    assert!(s.object(land).unwrap().tapped);

    // Mode 3: gain 4 life.
    let s = build();
    let life = s.player(P0).life;
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let s = resolve_top(&option(&s, P0, 2));
    assert_eq!(s.player(P0).life, life + 4);

    // A noncreature spell doesn't trigger it.
    let s = build();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment {
            ..Payment::from_pool()
        },
    );
    assert!(s.pending.is_none());
}

/// Slimefoot's Survey: "Domain — Search your library for up to two land
/// cards that each have a basic land type, put them onto the battlefield
/// tapped, then shuffle. Look at the top X cards of your library, where X is
/// the number of basic land types among lands you control. Put up to one of
/// them on top of your library and the rest on the bottom ... in a random
/// order."
#[test]
fn slimefoots_survey_fetches_typed_lands_then_rearranges() {
    let s = Scenario::new()
        .hand(P0, &[SLIMEFOOTS_SURVEY])
        .battlefield(P0, &[FOREST, ISLAND])
        .library(P0, &[FOREST, MOUNTAIN, CRYSTAL_GROTTO, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SLIMEFOOTS_SURVEY,
        vec![],
        Payment::from_pool(),
    ));
    let grotto = find_in_library(&s, P0, &CRYSTAL_GROTTO).unwrap();
    assert!(
        objects_refused(&s, P0, vec![grotto]),
        "Crystal Grotto has no basic land type"
    );
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let mountain = find_in_library(&s, P0, &MOUNTAIN).unwrap();
    let s = choose(&s, P0, vec![forest, mountain]);
    assert!(s.find_on_battlefield(P0, &MOUNTAIN).is_some());
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    assert!(s.object(mountain).unwrap().tapped);
    // Three basic land types now: look at the top three, of the two left.
    let grotto = find_in_library(&s, P0, &CRYSTAL_GROTTO).unwrap();
    let s = choose(&s, P0, vec![grotto]);
    let top = s.player(P0).library[0];
    assert_eq!(s.object(top).unwrap().card.name, "Crystal Grotto");
    assert_eq!(s.player(P0).library.len(), 2);
}

/// Strength of the Coalition: "Kicker {2}{W}. Target creature you control
/// gets +2/+2 until end of turn. If this spell was kicked, put a +1/+1
/// counter on each creature you control."
#[test]
fn strength_of_the_coalition_kicked_adds_counters_to_the_team() {
    let build = || {
        Scenario::new()
            .hand(P0, &[STRENGTH_OF_THE_COALITION])
            .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
            .battlefield(P1, &[CRAW_WURM])
            .mana(P0, ManaType::Green, 1)
            .mana(P0, ManaType::White, 3)
            .build()
    };
    let s = build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let wurm = s.find_on_battlefield(P1, &CRAW_WURM).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &STRENGTH_OF_THE_COALITION,
            vec![Target::Object(wurm)],
            Payment::from_pool()
        )
        .is_err()
    );
    let u = resolve_top(&cast(
        &s,
        P0,
        &STRENGTH_OF_THE_COALITION,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(u.power(bears), Some(4));
    assert_eq!(u.power(giant), Some(3));
    let k = resolve_top(&cast(
        &s,
        P0,
        &STRENGTH_OF_THE_COALITION,
        vec![Target::Object(bears)],
        green_kick(&[0]),
    ));
    assert_eq!(k.power(bears), Some(5));
    assert_eq!(k.power(giant), Some(4));
    assert_eq!(k.power(wurm), Some(6), "only creatures you control");
}

/// Sunbathing Rootwalla: "Domain — {3}{G}: Until end of turn, this creature
/// gets +1/+1 for each basic land type among lands you control. Activate
/// only once each turn."
#[test]
fn sunbathing_rootwalla_pumps_once_each_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[SUNBATHING_ROOTWALLA, FOREST, ISLAND])
        .mana(P0, ManaType::Green, 8)
        .build();
    let r = s.find_on_battlefield(P0, &SUNBATHING_ROOTWALLA).unwrap();
    let i = ability_index(&s, r, "+1/+1 for each basic land type");
    let a = resolve_top(&activate(&s, P0, r, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((a.power(r), a.toughness(r)), (Some(4), Some(4)));
    assert!(activate(&a, P0, r, i, vec![], Payment::from_pool()).is_err());
}

/// Tail Swipe: "Choose target creature you control and target creature you
/// don't control. If you cast this spell during your main phase, the
/// creature you control gets +1/+1 until end of turn. Then those creatures
/// fight each other."
#[test]
fn tail_swipe_pumps_in_your_main_phase_then_fights() {
    let build = |step: Step| {
        Scenario::new()
            .step(step)
            .hand(P0, &[TAIL_SWIPE])
            .battlefield(P0, &[CRAW_WURM])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .mana(P0, ManaType::Green, 1)
            .build()
    };
    let s = build(Step::PrecombatMain);
    let wurm = s.find_on_battlefield(P0, &CRAW_WURM).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &TAIL_SWIPE,
            vec![Target::Object(bears), Target::Object(wurm)],
            Payment::from_pool()
        )
        .is_err()
    );
    let m = resolve_top(&cast(
        &s,
        P0,
        &TAIL_SWIPE,
        vec![Target::Object(wurm), Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(m.power(wurm), Some(7), "+1/+1 in a main phase");
    assert!(
        m.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none(),
        "fought"
    );
    assert_eq!(m.object(wurm).unwrap().damage, 2);

    let s = build(Step::BeginningOfCombat);
    let c = resolve_top(&cast(
        &s,
        P0,
        &TAIL_SWIPE,
        vec![Target::Object(wurm), Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(c.power(wurm), Some(6), "no bonus outside a main phase");
    assert!(c.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
}

/// Tear Asunder: "Kicker {1}{B}. Exile target artifact or enchantment. If
/// this spell was kicked, exile target nonland permanent instead."
#[test]
fn tear_asunder_exiles_an_artifact_or_when_kicked_any_nonland_permanent() {
    let build = || {
        Scenario::new()
            .hand(P0, &[TEAR_ASUNDER])
            .battlefield(P1, &[SOL_RING, GRIZZLY_BEARS, FOREST])
            .mana(P0, ManaType::Green, 2)
            .mana(P0, ManaType::Black, 2)
            .build()
    };
    let s = build();
    let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &TEAR_ASUNDER,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let u = resolve_top(&cast(
        &s,
        P0,
        &TEAR_ASUNDER,
        vec![Target::Object(ring)],
        Payment::from_pool(),
    ));
    exiled(&u, &SOL_RING);
    assert!(
        try_cast(
            &s,
            P0,
            &TEAR_ASUNDER,
            vec![Target::Object(forest)],
            green_kick(&[0])
        )
        .is_err()
    );
    let k = resolve_top(&cast(
        &s,
        P0,
        &TEAR_ASUNDER,
        vec![Target::Object(bears)],
        green_kick(&[0]),
    ));
    exiled(&k, &GRIZZLY_BEARS);
}

/// Threats Undetected: "Search your library for up to four creature cards
/// with different powers and reveal them. An opponent chooses two of those
/// cards. Shuffle the chosen cards into your library and put the rest into
/// your hand."
#[test]
fn threats_undetected_opponent_picks_two_to_shuffle_back() {
    let s = Scenario::new()
        .hand(P0, &[THREATS_UNDETECTED])
        .library(
            P0,
            &[
                GRIZZLY_BEARS,
                HILL_GIANT,
                CRAW_WURM,
                SERRA_ANGEL,
                GRIZZLY_BEARS,
                FOREST,
            ],
        )
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &THREATS_UNDETECTED,
        vec![],
        Payment::from_pool(),
    ));
    let in_library: Vec<ObjectId> = s
        .player(P0)
        .library
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().card.name == "Grizzly Bears")
        .collect();
    assert!(
        objects_refused(&s, P0, in_library.clone()),
        "two Bears share a power"
    );
    let bears = in_library[0];
    let giant = find_in_library(&s, P0, &HILL_GIANT).unwrap();
    let wurm = find_in_library(&s, P0, &CRAW_WURM).unwrap();
    let angel = find_in_library(&s, P0, &SERRA_ANGEL).unwrap();
    let s = choose(&s, P0, vec![bears, giant, wurm, angel]);
    // The opponent chooses two of them.
    assert_eq!(s.pending.as_ref().map(Decision::player), Some(P1));
    let s = choose(&s, P1, vec![wurm, angel]);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_hand(P0, &HILL_GIANT).is_some());
    assert!(s.find_in_hand(P0, &CRAW_WURM).is_none());
    assert!(find_in_library(&s, P0, &CRAW_WURM).is_some());
    assert!(find_in_library(&s, P0, &SERRA_ANGEL).is_some());
}

/// Threats Undetected with fewer than two creatures found: the opponent
/// still chooses (up to) two, i.e. all of them.
#[test]
fn threats_undetected_with_one_creature_found() {
    let s = Scenario::new()
        .hand(P0, &[THREATS_UNDETECTED])
        .library(P0, &[CRAW_WURM, FOREST])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &THREATS_UNDETECTED,
        vec![],
        Payment::from_pool(),
    ));
    let wurm = find_in_library(&s, P0, &CRAW_WURM).unwrap();
    let s = choose(&s, P0, vec![wurm]);
    // With one card there is nothing to choose between: it's chosen.
    assert!(s.find_in_hand(P0, &CRAW_WURM).is_none());
    assert!(find_in_library(&s, P0, &CRAW_WURM).is_some());
}

/// Quirion Beastcaller's death trigger with three counters: Rules 107.1c / 115.6 / 601.2d: "any number" includes zero, whatever the total, so it may
/// be put on the stack with no targets, and distributes nothing.
#[test]
fn quirion_beastcaller_may_distribute_to_no_targets() {
    let s = Scenario::new()
        .hand(P0, &[MURDER])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P0, &[QUIRION_BEASTCALLER])
        .counters(P0, &QUIRION_BEASTCALLER, CounterKind::PlusOnePlusOne, 3)
        .mana(P0, ManaType::Black, 3)
        .build();
    let caller = s.find_on_battlefield(P0, &QUIRION_BEASTCALLER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(caller)],
        Payment::from_pool(),
    ));
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    let s = resolve_top(&choose_targets(&s, P0, vec![]));
    assert!(s.pending.is_none());
    assert_eq!(s.power(bears), Some(2));
}
