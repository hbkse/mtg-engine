//! Forgotten Realms Commander (AFC): blue cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// The game's next dice, with `sides` sides, come up `naturals`.
fn rigged(s: &GameState, sides: u64, naturals: &[u64]) -> GameState {
    let seed = (0..200_000u64)
        .find(|seed| {
            let mut r = mtg_engine::rng::Rng::new(*seed);
            naturals.iter().all(|n| r.below(sides) + 1 == *n)
        })
        .expect("a seed");
    let mut s = s.clone();
    s.rng = mtg_engine::rng::Rng::new(seed);
    s
}

fn mine(s: &GameState, p: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == p && o.card.name == name)
        .map(|o| o.id)
        .collect()
}

// ----- Diviner's Portent

/// One other card in hand: a natural 13 is 14, a natural 14 is 15.
#[test]
fn diviners_portent_adds_the_cards_in_hand() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[DIVINERS_PORTENT, SHOCK])
        .library(P0, &[ISLAND, FOREST, PLAINS])
        .build();
    let s = cast_x(&s, P0, &DIVINERS_PORTENT, vec![], 2, Payment::from_pool());
    let low = resolve_top(&rigged(&s, 20, &[13]));
    assert!(low.pending.is_none());
    assert_eq!(low.player(P0).hand.len(), 3);
    let high = resolve_top(&rigged(&s, 20, &[14]));
    let island = find_in_library(&high, P0, &ISLAND).unwrap();
    let high = choose(&high, P0, vec![island]);
    let high = match high.pending {
        Some(_) => keep_all(&high),
        None => high,
    };
    assert!(high.find_in_hand(P0, &ISLAND).is_none(), "on the bottom");
    assert!(high.find_in_hand(P0, &FOREST).is_some() && high.find_in_hand(P0, &PLAINS).is_some());
}

/// With X = 0 nothing is drawn.
#[test]
fn diviners_portent_for_zero() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[DIVINERS_PORTENT])
        .library(P0, &[ISLAND])
        .build();
    let s = cast_x(&s, P0, &DIVINERS_PORTENT, vec![], 0, Payment::from_pool());
    let s = resolve_top(&rigged(&s, 20, &[20]));
    assert!(s.pending.is_none() && s.player(P0).hand.is_empty());
}

// ----- Minn, Wily Illusionist

/// The second draw each turn makes an Illusion; each counts the others.
#[test]
fn minn_makes_an_illusion_on_the_second_draw() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[MINN_WILY_ILLUSIONIST])
        .hand(P0, &[OPT, DIVINATION])
        .library(P0, &[ISLAND, ISLAND, ISLAND, ISLAND, ISLAND])
        .build();
    let s = resolve_stack(&cast(&s, P0, &DIVINATION, vec![], Payment::from_pool()));
    let token = mine(&s, P0, "Illusion Token");
    assert_eq!(
        token.len(),
        1,
        "{:?}",
        s.permanents()
            .map(|o| o.card.name.clone())
            .collect::<Vec<_>>()
    );
    assert_eq!(pt(&s, token[0]), (1, 1));
    let s = resolve_stack(&keep_all(&resolve_top(&cast(
        &s,
        P0,
        &OPT,
        vec![],
        Payment::from_pool(),
    ))));
    assert_eq!(mine(&s, P0, "Illusion Token").len(), 1, "the third draw");
    let two = Scenario::new()
        .battlefield(P0, &[PHANTASMAL_BEAR])
        .add_to(&s);
    assert_eq!(pt(&two, token[0]), (2, 1));
}

/// A dead Illusion's last power (3) bounds the permanent card; not its
/// power in the graveyard.
#[test]
fn minn_puts_in_a_permanent_by_the_illusions_last_power() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[MINN_WILY_ILLUSIONIST, PHANTASMAL_BEAR, GRIZZLY_BEARS])
        .attached(P0, &HOLY_STRENGTH, P0, &PHANTASMAL_BEAR)
        .hand(
            P0,
            &[
                HILL_GIANT,
                BLACK_KNIGHT,
                SERRA_ANGEL,
                ISLAND,
                DIVINATION,
                MURDER,
                MURDER,
            ],
        )
        .build();
    let illusion = bf(&s, P0, &PHANTASMAL_BEAR);
    assert_eq!(pt(&s, illusion), (3, 4));
    // Targeting it already sacrifices it.
    let s2 = resolve_top(&cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(illusion)],
        Payment::from_pool(),
    ));
    let asked = resolve_top(&s2);
    let hand = |c: &OracleId| asked.find_in_hand(P0, c).unwrap();
    for wrong in [&HILL_GIANT, &SERRA_ANGEL, &DIVINATION] {
        let action = GameAction::ChooseObjects {
            player: P0,
            objects: vec![hand(wrong)],
        };
        assert!(apply(&asked, action, &ApplyFlags::NONE).is_err());
    }
    let put = choose(&asked, P0, vec![hand(&BLACK_KNIGHT)]);
    assert!(put.find_on_battlefield(P0, &BLACK_KNIGHT).is_some());
    let land = choose(&asked, P0, vec![hand(&ISLAND)]);
    assert!(land.find_on_battlefield(P0, &ISLAND).is_some());
    let declined = choose(&asked, P0, vec![]);
    assert_eq!(declined.player(P0).hand.len(), 6);
    // Another creature dying does nothing.
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let other = resolve_top(&cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(other.stack.is_empty() && other.pending.is_none());
}

// ----- Phantom Steed

/// Its attack copies the exiled creature, tapped and attacking, an Illusion
/// too, until end of combat; the card returns when the Steed leaves.
#[test]
fn phantom_steed_copies_the_exiled_creature() {
    let s = plenty(Scenario::new().turn(2), P0)
        .battlefield(P0, &[SERRA_ANGEL])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[PHANTOM_STEED])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let angel = bf(&s, P0, &SERRA_ANGEL);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = resolve_top(&cast(&s, P0, &PHANTOM_STEED, vec![], Payment::from_pool()));
    let steed = bf(&s, P0, &PHANTOM_STEED);
    let s = match s.pending {
        Some(Decision::TriggerTargets { .. }) => {
            for wrong in [giant, steed] {
                let action = GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![Target::Object(wrong)],
                };
                assert!(apply(&s, action, &ApplyFlags::NONE).is_err());
            }
            choose_targets(&s, P0, vec![Target::Object(angel)])
        }
        _ => s,
    };
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_none());
    let s = advance_until(&s, |s| {
        s.turn.number == 4 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = resolve_top(&attack(&s, P0, &[steed], P1));
    let copy = mine(&s, P0, "Serra Angel")[0];
    let o = s.object(copy).unwrap();
    assert!(o.tapped);
    let c = s.characteristics(copy).unwrap();
    assert!(c.has_subtype("Illusion") && c.has_subtype("Angel"));
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(s.player(P1).life, 12, "4 from each");
    assert!(mine(&s, P0, "Serra Angel").is_empty(), "sacrificed");
    let mut dead = plenty(Scenario::new().hand(P0, &[MURDER]), P0).add_to(&s);
    dead.priority = Some(P0);
    let dead = resolve_stack(&cast(
        &dead,
        P0,
        &MURDER,
        vec![Target::Object(steed)],
        Payment::from_pool(),
    ));
    assert!(dead.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
}

/// Ruling: an exiled noncreature card (an animated land) is copied tapped,
/// not attacking and not an Illusion; it's still sacrificed.
#[test]
fn phantom_steed_copies_a_noncreature_card() {
    let mut s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[PHANTOM_STEED])
        .exile(P0, &[MISHRAS_FACTORY])
        .build();
    let steed = bf(&s, P0, &PHANTOM_STEED);
    let card = exiled(&s, &MISHRAS_FACTORY);
    s.object_mut(steed).unwrap().exiled_with.push(card);
    let s = resolve_top(&attack(&s, P0, &[steed], P1));
    let copy = mine(&s, P0, "Mishra's Factory")[0];
    assert!(s.object(copy).unwrap().tapped);
    let c = s.characteristics(copy).unwrap();
    assert!(!c.has_subtype("Illusion") && !c.types.contains(&CardType::Creature));
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(s.player(P1).life, 16);
    assert!(mine(&s, P0, "Mishra's Factory").is_empty());
}

// ----- Rod of Absorption

/// Any player's instant or sorcery is exiled with the Rod as it resolves,
/// not when it's countered; then spells up to X in total are cast free.
#[test]
fn rod_of_absorption_exiles_spells_and_casts_them() {
    let s = plenty(plenty(Scenario::new(), P0), P1)
        .battlefield(P0, &[ROD_OF_ABSORPTION])
        .hand(P0, &[DIVINATION, LIGHTNING_BOLT, GRIZZLY_BEARS, SHOCK])
        .hand(P1, &[LIGHTNING_BOLT, COUNTERSPELL])
        .library(P0, &[ISLAND, ISLAND, ISLAND, ISLAND])
        .build();
    let rod = bf(&s, P0, &ROD_OF_ABSORPTION);
    let s = resolve_stack(&cast(&s, P0, &DIVINATION, vec![], Payment::from_pool()));
    let s = resolve_stack(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_stack(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    assert_eq!(s.exile.len(), 3);
    assert!(s.player(P0).graveyard.is_empty() && s.player(P1).graveyard.is_empty());
    // A creature spell isn't exiled.
    let s = resolve_stack(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    // A countered spell goes to the graveyard (the Counterspell, resolving,
    // is exiled).
    let shock = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let spell = spell_at(&shock, 0);
    let countered = act(&shock, GameAction::pass(P0));
    let countered = resolve_stack(&cast(
        &countered,
        P1,
        &COUNTERSPELL,
        vec![Target::Object(spell)],
        Payment::from_pool(),
    ));
    assert!(countered.find_in_graveyard(P0, &SHOCK).is_some());
    assert_eq!(countered.exile.len(), 4);

    let i = ability_index(&s, rod, "cast any number");
    let bolts: Vec<ObjectId> = s
        .exile
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().card.name == "Lightning Bolt")
        .collect();
    let divination = exiled(&s, &DIVINATION);
    let go = |x| resolve_top(&activate_x(&s, P0, rod, i, vec![], Payment::from_pool(), x).unwrap());
    // X = 3: both Bolts (2 in total), but not Divination (3) after one.
    let three = go(3);
    let one = cast_from(&three, P0, bolts[0], vec![Target::Player(P1)], free()).unwrap();
    assert!(cast_from(&one, P0, divination, vec![], free()).is_err());
    let two = cast_from(&one, P0, bolts[1], vec![Target::Player(P1)], free()).unwrap();
    let done = resolve_stack(&two);
    assert_eq!(done.player(P1).life, 20 - 3 - 6);
    // X = 2: Divination is too much; declining leaves the cards in exile.
    let low = go(2);
    assert!(cast_from(&low, P0, divination, vec![], free()).is_err());
    let none = option(&low, P0, 0);
    assert_eq!(none.exile.len(), 3);
    assert!(none.find_in_graveyard(P0, &ROD_OF_ABSORPTION).is_some());
}

/// Gone before the spell resolves, its trigger still exiles the spell.
#[test]
fn rod_of_absorption_destroyed_in_response() {
    let s = plenty(plenty(Scenario::new(), P0), P1)
        .battlefield(P0, &[ROD_OF_ABSORPTION])
        .hand(P0, &[SHOCK])
        .hand(P1, &[DISENCHANT])
        .build();
    let rod = bf(&s, P0, &ROD_OF_ABSORPTION);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = act(&s, GameAction::pass(P0));
    let s = cast(
        &s,
        P1,
        &DISENCHANT,
        vec![Target::Object(rod)],
        Payment::from_pool(),
    );
    let s = resolve_stack(&s);
    assert_eq!(s.player(P1).life, 18);
    exiled(&s, &SHOCK);
}

// ----- Winged Boots

/// Flying and ward {4}: an opponent's spell is countered unless they pay.
#[test]
fn winged_boots_give_flying_and_ward() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &WINGED_BOOTS, P0, &GRIZZLY_BEARS)
        .hand(P1, &[SHOCK])
        .mana(P1, ManaType::Red, 5)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert!(s.has_keyword(bears, Keyword::Flying));
    let s = resolve_top(&cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let refused = resolve_stack(&pay(&s, P1, None));
    assert!(refused.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    let paid = resolve_stack(&pay(&s, P1, Some(Payment::from_pool())));
    assert!(paid.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
}

// ----- Arcane Endeavor

/// Either die may be "that result": the cards come first, and the spell's
/// mana value is judged by the other one.
#[test]
fn arcane_endeavor_draws_one_result_and_casts_by_the_other() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[ARCANE_ENDEAVOR, DIVINATION, SHOCK, SOL_RING])
        .library(P0, &[ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND])
        .build();
    let s = cast(&s, P0, &ARCANE_ENDEAVOR, vec![], Payment::from_pool());
    let s = resolve_top(&rigged(&s, 8, &[2, 5]));
    assert_eq!(
        s.player(P0).hand.len(),
        3,
        "nothing drawn before the choice"
    );
    let [divination, shock, ring] =
        [&DIVINATION, &SHOCK, &SOL_RING].map(|c| s.find_in_hand(P0, c).unwrap());
    // Draw five, cast one of mana value 2 or less.
    let five = option(&s, P0, 1);
    assert_eq!(five.player(P0).hand.len(), 8);
    let bolt = vec![Target::Player(P1)];
    assert!(cast_from(&five, P0, divination, vec![], free()).is_err());
    assert!(
        cast_from(&five, P0, ring, vec![], free()).is_err(),
        "an artifact"
    );
    let done = cast_from(&five, P0, shock, bolt, free()).unwrap();
    assert_eq!(resolve_stack(&done).player(P1).life, 18);
    assert!(option(&five, P0, 0).stack.is_empty(), "or none");
    // Draw two, cast one of mana value 5 or less.
    let two = option(&s, P0, 0);
    assert_eq!(two.player(P0).hand.len(), 5);
    let two = choose(&two, P0, vec![divination]);
    let two = resolve_stack(&cast_from(&two, P0, divination, vec![], free()).unwrap());
    assert_eq!(two.player(P0).hand.len(), 6);
}

// ----- Netherese Puzzle-Ward

/// The scry comes before the card a natural 4 draws.
#[test]
fn netherese_puzzle_ward_scries_then_draws_on_a_four() {
    let s = Scenario::new()
        .turn(2)
        .step(Step::Untap)
        .battlefield(P0, &[NETHERESE_PUZZLE_WARD])
        .library(P0, &[ISLAND, FOREST, PLAINS, SWAMP, MOUNTAIN])
        .build();
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let looked = |s: &GameState| match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { looked },
            ..
        }) => looked.clone(),
        other => panic!("no scry: {other:?}"),
    };
    let three = resolve_top(&rigged(&s, 4, &[3]));
    assert_eq!(looked(&three).len(), 3);
    assert!(keep_all(&three).stack.is_empty());
    let four = resolve_top(&rigged(&s, 4, &[4]));
    let cards = looked(&four);
    assert_eq!(cards.len(), 4);
    assert!(four.player(P0).hand.is_empty());
    let four = choose(&four, P0, vec![cards[0]]);
    assert_eq!(four.stack.len(), 1);
    let four = resolve_top(&four);
    assert!(four.find_in_hand(P0, &FOREST).is_some());
}

/// Every die of a roll that shows its highest number draws, an ignored roll
/// never.
#[test]
fn netherese_puzzle_ward_counts_each_highest_result() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[NETHERESE_PUZZLE_WARD, PIXIE_GUIDE])
        .hand(P0, &[WILD_ENDEAVOR])
        .build();
    let s = cast(&s, P0, &WILD_ENDEAVOR, vec![], Payment::from_pool());
    let triggers = |naturals: &[u64]| {
        let s = resolve_top(&rigged(&s, 4, naturals));
        let s = match &s.pending {
            Some(Decision::EffectChoice {
                choice: EffectChoice::ChoiceOf { .. },
                ..
            }) => option(&s, P0, 0),
            _ => s,
        };
        assert_eq!(s.pending, None, "no basic land in the library");
        s.stack.len()
    };
    assert_eq!(triggers(&[4, 4, 4]), 2, "the third is ignored");
    assert_eq!(triggers(&[1, 4, 2]), 1);
    assert_eq!(triggers(&[1, 3, 2]), 0);
}
