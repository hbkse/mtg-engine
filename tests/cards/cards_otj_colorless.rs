//! Behaviour tests for the colorless Outlaws of Thunder Junction (OTJ) cards
//! and its Desert lands: each test casts, activates, triggers or attacks with
//! the card and checks the result against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Abraded Bluffs: "This land enters tapped. When this land enters, it deals
/// 1 damage to target opponent. {T}: Add {R} or {W}."
#[test]
fn abraded_bluffs_enters_tapped_and_pings_the_opponent() {
    let s = Scenario::new().hand(P0, &[ABRADED_BLUFFS]).build();
    let s = play_land(&s, P0, &ABRADED_BLUFFS);
    let land = s.find_on_battlefield(P0, &ABRADED_BLUFFS).unwrap();
    assert!(s.object(land).unwrap().tapped);
    assert!(s.characteristics(land).unwrap().has_subtype("Desert"));
    let s = if s.pending.is_some() {
        choose_targets(&s, P0, vec![Target::Player(P1)])
    } else {
        s
    };
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P0).life, 20);
}

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn pt(s: &GameState, id: ObjectId) -> (Option<i32>, Option<i32>) {
    let c = s.characteristics(id).unwrap();
    (c.power, c.toughness)
}

/// Resolves the stack until it's empty or a decision is pending.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn tap_payment(creatures: &[ObjectId]) -> Payment {
    Payment {
        additional: vec![AdditionalCost::Tap(creatures.to_vec())],
        ..Payment::from_pool()
    }
}

fn card_candidates(s: &GameState) -> Vec<ObjectId> {
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => candidates.clone(),
        other => panic!("expected a card choice, got {other:?}"),
    }
}

/// The indexes of `id`'s mana abilities (they have no text to search for).
fn mana_abilities(s: &GameState, id: ObjectId) -> Vec<usize> {
    s.characteristics(id)
        .unwrap()
        .abilities
        .iter()
        .enumerate()
        .filter(|(_, a)| matches!(a, Ability::Activated(a) if a.mana_ability))
        .map(|(i, _)| i)
        .collect()
}

fn tokens_named(s: &GameState, p: PlayerId, name: &str) -> usize {
    s.battlefield
        .iter()
        .filter(|id| {
            s.object(**id)
                .is_some_and(|o| o.controller == p && o.card.name == name)
        })
        .count()
}

/// The nine other Desert taplands: "This land enters tapped. When this land
/// enters, it deals 1 damage to target opponent. {T}: Add {A} or {B}."
#[test]
fn desert_taplands_ping_the_opponent_and_tap_for_two_colors() {
    use ManaType::*;
    let lands: [(OracleId, [ManaType; 2]); 9] = [
        (BRISTLING_BACKWOODS, [Red, Green]),
        (CREOSOTE_HEATH, [Green, White]),
        (ERODED_CANYON, [Blue, Red]),
        (FESTERING_GULCH, [Black, Green]),
        (FORLORN_FLATS, [White, Black]),
        (JAGGED_BARRENS, [Black, Red]),
        (LONELY_ARROYO, [White, Blue]),
        (LUSH_OASIS, [Green, Blue]),
        (SOURED_SPRINGS, [Blue, Black]),
    ];
    for (land, colors) in lands {
        let s = Scenario::new()
            .hand(P0, std::slice::from_ref(&land))
            .build();
        let s = play_land(&s, P0, &land);
        let id = bf(&s, P0, &land);
        assert!(s.object(id).unwrap().tapped, "{land} enters tapped");
        assert!(s.characteristics(id).unwrap().has_subtype("Desert"));
        let s = if s.pending.is_some() {
            choose_targets(&s, P0, vec![Target::Player(P1)])
        } else {
            s
        };
        let s = resolve_top(&s);
        assert_eq!(s.player(P1).life, 19, "{land} pings the opponent");
        assert_eq!(s.player(P0).life, 20);
        // Untapped, it makes either of its two colors, and no other.
        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(&land))
            .build();
        let id = bf(&s, P0, &land);
        let i = mana_abilities(&s, id)[0];
        for color in colors {
            let after = activate_for_mana(&s, P0, id, i, Payment::default(), color).unwrap();
            assert_eq!(after.player(P0).mana_pool.get(color), 1);
        }
        let other = [White, Blue, Black, Red, Green]
            .into_iter()
            .find(|c| !colors.contains(c))
            .unwrap();
        assert!(activate_for_mana(&s, P0, id, i, Payment::default(), other).is_err());
    }
}

/// Arid Archway: "This land enters tapped. When this land enters, return a
/// land you control to its owner's hand. If another Desert was returned this
/// way, surveil 1. {T}: Add {C}{C}."
#[test]
fn arid_archway_returns_a_land_and_surveils_for_another_desert() {
    let run = |others: &[OracleId], returned: Option<&OracleId>| {
        let s = Scenario::new()
            .hand(P0, &[ARID_ARCHWAY])
            .battlefield(P0, others)
            .library(P0, &[FOREST, FOREST])
            .build();
        let s = play_land(&s, P0, &ARID_ARCHWAY);
        let archway = bf(&s, P0, &ARID_ARCHWAY);
        assert!(s.object(archway).unwrap().tapped);
        let s = resolve_top(&s);
        match returned {
            Some(card) => {
                let land = bf(&s, P0, card);
                choose(&s, P0, vec![land])
            }
            None => s,
        }
    };
    // Itself is the only land: it returns itself (and it isn't "another").
    let s = run(&[], None);
    assert!(s.find_in_hand(P0, &ARID_ARCHWAY).is_some());
    assert!(s.pending.is_none());
    // Another land, not a Desert: no surveil.
    let s = run(&[FOREST], Some(&FOREST));
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert!(s.pending.is_none(), "no surveil");
    // Another Desert: surveil 1.
    let s = run(&[SANDSTORM_VERGE], Some(&SANDSTORM_VERGE));
    assert!(s.find_in_hand(P0, &SANDSTORM_VERGE).is_some());
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Surveil { .. },
            ..
        })
    ));
    // Choosing Arid Archway itself is a Desert, but not another one.
    let s = run(&[SANDSTORM_VERGE], None);
    let archway = bf(&s, P0, &ARID_ARCHWAY);
    let s = choose(&s, P0, vec![archway]);
    assert!(s.find_in_hand(P0, &ARID_ARCHWAY).is_some());
    assert!(s.pending.is_none(), "itself isn't another Desert");
    // It taps for {C}{C}.
    let s = Scenario::new().battlefield(P0, &[ARID_ARCHWAY]).build();
    let id = bf(&s, P0, &ARID_ARCHWAY);
    let i = mana_abilities(&s, id)[0];
    let s = activate(&s, P0, id, i, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Colorless), 2);
}

/// Conduit Pylons: "When this land enters, surveil 1. {T}: Add {C}. {1},
/// {T}: Add one mana of any color."
#[test]
fn conduit_pylons_surveils_and_filters_mana() {
    let s = Scenario::new()
        .hand(P0, &[CONDUIT_PYLONS])
        .library(P0, &[FOREST, ISLAND])
        .build();
    let s = play_land(&s, P0, &CONDUIT_PYLONS);
    let pylons = bf(&s, P0, &CONDUIT_PYLONS);
    assert!(!s.object(pylons).unwrap().tapped, "it enters untapped");
    let s = resolve_top(&s);
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    let i = mana_abilities(&s, pylons);
    let s = activate(&s, P0, pylons, i[0], vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Colorless), 1);
    // {1}, {T}: any color (paid with a Treasure's... a Forest).
    let s = Scenario::new()
        .battlefield(P0, &[CONDUIT_PYLONS, FOREST])
        .build();
    let pylons = bf(&s, P0, &CONDUIT_PYLONS);
    let forest = bf(&s, P0, &FOREST);
    let i = mana_abilities(&s, pylons)[1];
    let s = apply(
        &s,
        GameAction::activate(P0, pylons, i)
            .payment(Payment::tap(&[forest]))
            .mana_choice(ManaType::Blue)
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Blue), 1);
}

/// Mirage Mesa: "This land enters tapped. As it enters, choose a color. {T}:
/// Add one mana of the chosen color."
#[test]
fn mirage_mesa_makes_the_chosen_color() {
    let s = Scenario::new()
        .hand(P0, &[MIRAGE_MESA])
        .library(P0, &[FOREST; 5])
        .library(P1, &[FOREST; 5])
        .build();
    let s = play_land(&s, P0, &MIRAGE_MESA);
    assert!(matches!(s.pending, Some(Decision::EnterChoice { .. })));
    let s = option(&s, P0, 3);
    let mesa = bf(&s, P0, &MIRAGE_MESA);
    assert!(s.object(mesa).unwrap().tapped);
    // Untapped on my next turn, it taps for the chosen color (red).
    let mut g = Game { s };
    g.advance_to(3, Step::PrecombatMain);
    let mesa = g.bf(P0, &MIRAGE_MESA);
    assert!(!g.s.object(mesa).unwrap().tapped);
    let i = mana_abilities(&g.s, mesa)[0];
    let s = activate(&g.s, P0, mesa, i, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 1);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Blue), 0);
}

/// Sandstorm Verge: "{T}: Add {C}. {3}, {T}: Target creature can't block
/// this turn. Activate only as a sorcery."
#[test]
fn sandstorm_verge_stops_a_creature_blocking_at_sorcery_speed() {
    let s = Scenario::new()
        .battlefield(P0, &[SANDSTORM_VERGE, GRIZZLY_BEARS])
        .battlefield(P1, &[LLANOWAR_ELVES, BEAR_CUB])
        .mana(P0, ManaType::Green, 3)
        .build();
    let verge = bf(&s, P0, &SANDSTORM_VERGE);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let elves = bf(&s, P1, &LLANOWAR_ELVES);
    let cub = bf(&s, P1, &BEAR_CUB);
    let i = ability_index(&s, verge, "can't block");
    let s =
        resolve_top(&activate(&s, P0, verge, i, vec![obj(elves)], Payment::from_pool()).unwrap());
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bears], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let blocks = |blocker| {
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker,
                    attacker: bears,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(blocks(elves).is_err(), "it can't block");
    assert!(blocks(cub).is_ok());
    // Only as a sorcery.
    let s = Scenario::new()
        .step(Step::BeginningOfCombat)
        .battlefield(P0, &[SANDSTORM_VERGE])
        .battlefield(P1, &[LLANOWAR_ELVES])
        .mana(P0, ManaType::Green, 3)
        .build();
    let verge = bf(&s, P0, &SANDSTORM_VERGE);
    let elves = bf(&s, P1, &LLANOWAR_ELVES);
    assert!(activate(&s, P0, verge, i, vec![obj(elves)], Payment::from_pool()).is_err());
    // {T}: Add {C}.
    let s = Scenario::new().battlefield(P0, &[SANDSTORM_VERGE]).build();
    let mana = mana_abilities(&s, bf(&s, P0, &SANDSTORM_VERGE))[0];
    let verge = bf(&s, P0, &SANDSTORM_VERGE);
    let s = activate(&s, P0, verge, mana, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Colorless), 1);
}

/// Bucolic Ranch: "{T}: Add {C}. {T}: Add one mana of any color. Spend this
/// mana only to cast a Mount spell. {3}, {T}: Look at the top card of your
/// library. If it's a Mount card, you may reveal it and put it into your
/// hand. If you don't put it into your hand, you may put it on the bottom
/// of your library."
#[test]
fn bucolic_ranch_mana_is_for_mount_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[BUCOLIC_RANCH, BUCOLIC_RANCH])
        .hand(P0, &[STUBBORN_BURROWFIEND, GRIZZLY_BEARS])
        .build();
    let ranches = s.find_all_on_battlefield(P0, &BUCOLIC_RANCH);
    let abilities = mana_abilities(&s, ranches[0]);
    let colorless = activate(&s, P0, ranches[0], abilities[0], vec![], Payment::default()).unwrap();
    assert_eq!(colorless.player(P0).mana_pool.get(ManaType::Colorless), 1);
    let mut s = s;
    for ranch in &ranches {
        s = activate_for_mana(
            &s,
            P0,
            *ranch,
            abilities[1],
            Payment::default(),
            ManaType::Green,
        )
        .unwrap();
    }
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 2);
    // {1}{G}: a plain creature spell can't use it, a Mount spell can.
    assert!(try_cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()).is_err());
    let s = resolve_top(&cast(
        &s,
        P0,
        &STUBBORN_BURROWFIEND,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &STUBBORN_BURROWFIEND).is_some());
}

#[test]
fn bucolic_ranch_looks_at_the_top_card_for_a_mount() {
    let position = |library: &[OracleId]| {
        Scenario::new()
            .battlefield(P0, &[BUCOLIC_RANCH])
            .library(P0, library)
            .mana(P0, ManaType::Green, 3)
            .build()
    };
    let activate_ranch = |s: &GameState| {
        let ranch = bf(s, P0, &BUCOLIC_RANCH);
        let i = ability_index(s, ranch, "Look at the top card");
        resolve_top(&activate(s, P0, ranch, i, vec![], Payment::from_pool()).unwrap())
    };
    // A Mount on top: it may go to the hand.
    let s = activate_ranch(&position(&[DROVER_GRIZZLY, FOREST]));
    let mount = card_candidates(&s);
    assert_eq!(mount.len(), 1);
    let taken = choose(&s, P0, mount.clone());
    assert!(taken.find_in_hand(P0, &DROVER_GRIZZLY).is_some());
    assert!(taken.pending.is_none(), "put into the hand: nothing more");
    // Declined: it may go to the bottom instead.
    let declined = choose(&s, P0, vec![]);
    assert!(matches!(
        declined.pending,
        Some(Decision::EffectChoice { .. })
    ));
    let bottom = option(&declined, P0, 1);
    assert_eq!(bottom.player(P0).library.len(), 2);
    assert_eq!(
        bottom
            .object(*bottom.player(P0).library.last().unwrap())
            .unwrap()
            .card
            .name,
        "Drover Grizzly"
    );
    let stays = option(&declined, P0, 0);
    assert_eq!(
        stays
            .object(*stays.player(P0).library.first().unwrap())
            .unwrap()
            .card
            .name,
        "Drover Grizzly"
    );
    // Not a Mount: it can't be taken, but may be put on the bottom.
    let s = activate_ranch(&position(&[FOREST, DROVER_GRIZZLY]));
    assert!(s.find_in_hand(P0, &FOREST).is_none());
    let bottom = option(&s, P0, 1);
    assert_eq!(
        bottom
            .object(*bottom.player(P0).library.last().unwrap())
            .unwrap()
            .card
            .name,
        "Forest"
    );
}

/// Boom Box: "{6}, {T}, Sacrifice this artifact: Destroy up to one target
/// artifact, up to one target creature, and up to one target land."
#[test]
fn boom_box_destroys_an_artifact_a_creature_and_a_land() {
    let position = || {
        Scenario::new()
            .battlefield(P0, &[BOOM_BOX])
            .battlefield(P1, &[GOLD_PAN, GRIZZLY_BEARS, FOREST, OASIS_GARDENER])
            .mana(P0, ManaType::Green, 6)
            .build()
    };
    let s = position();
    let boom = bf(&s, P0, &BOOM_BOX);
    let pan = bf(&s, P1, &GOLD_PAN);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let forest = bf(&s, P1, &FOREST);
    let gardener = bf(&s, P1, &OASIS_GARDENER);
    let i = ability_index(&s, boom, "Destroy up to one target artifact");
    let all = resolve_top(
        &activate(
            &s,
            P0,
            boom,
            i,
            vec![obj(pan), obj(bears), obj(forest)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(all.find_on_battlefield(P1, &GOLD_PAN).is_none());
    assert!(all.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(all.find_on_battlefield(P1, &FOREST).is_none());
    assert!(
        all.find_on_battlefield(P0, &BOOM_BOX).is_none(),
        "sacrificed"
    );
    assert!(all.find_on_battlefield(P1, &OASIS_GARDENER).is_some());
    // Each is "up to one": only the creature.
    let some = resolve_top(
        &activate(
            &s,
            P0,
            boom,
            i,
            vec![Target::Unchosen, obj(bears), Target::Unchosen],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(some.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(some.find_on_battlefield(P1, &GOLD_PAN).is_some());
    assert!(some.find_on_battlefield(P1, &FOREST).is_some());
    // The wrong kinds are refused.
    assert!(
        activate(
            &s,
            P0,
            boom,
            i,
            vec![obj(bears), Target::Unchosen, Target::Unchosen],
            Payment::from_pool()
        )
        .is_err()
    );
    // An artifact creature is both an artifact and a creature: the three
    // "target" words are separate (rule 115.3).
    let both = resolve_top(
        &activate(
            &s,
            P0,
            boom,
            i,
            vec![obj(gardener), obj(gardener), Target::Unchosen],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(both.find_on_battlefield(P1, &OASIS_GARDENER).is_none());
}

/// Gold Pan: "When this Equipment enters, create a Treasure token. Equipped
/// creature gets +1/+1. Equip {1}"
#[test]
fn gold_pan_makes_a_treasure_and_equips_for_1() {
    let s = Scenario::new()
        .hand(P0, &[GOLD_PAN])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 3)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &GOLD_PAN,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(tokens_named(&s, P0, "Treasure Token"), 1);
    let pan = bf(&s, P0, &GOLD_PAN);
    let i = ability_index(&s, pan, "Equip");
    let s = resolve_top(&activate(&s, P0, pan, i, vec![obj(bears)], Payment::from_pool()).unwrap());
    assert_eq!(pt(&s, bears), (Some(3), Some(3)));
}

/// Lavaspur Boots: "Equipped creature gets +1/+0 and has haste and ward {1}.
/// Equip {1}"
#[test]
fn lavaspur_boots_give_power_haste_and_ward() {
    let run = |pays: bool| {
        let s = Scenario::new()
            .active_player(P1)
            .battlefield(P0, &[GRIZZLY_BEARS])
            .attached(P0, &LAVASPUR_BOOTS, P0, &GRIZZLY_BEARS)
            .hand(P1, &[LIGHTNING_BOLT])
            .mana(P1, ManaType::Red, 2)
            .build();
        let bears = bf(&s, P0, &GRIZZLY_BEARS);
        assert_eq!(pt(&s, bears), (Some(3), Some(2)));
        assert!(
            s.characteristics(bears)
                .unwrap()
                .has_printed_keyword(Keyword::Haste)
        );
        let s = cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![obj(bears)],
            Payment::from_pool(),
        );
        let s = resolve_top(&s);
        let s = pay(
            &s,
            P1,
            if pays {
                Some(Payment::from_pool())
            } else {
                None
            },
        );
        let s = settle(&s);
        s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some()
    };
    assert!(run(false), "ward {{1}} unpaid: the Bolt is countered");
    assert!(!run(true), "ward paid: the Bolt kills the Bears");
}

/// Luxurious Locomotive: "Whenever this Vehicle attacks, create a Treasure
/// token for each creature that crewed it this turn. Crew 1. Activate only
/// once each turn."
#[test]
fn luxurious_locomotive_makes_a_treasure_per_crew_member() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                LUXURIOUS_LOCOMOTIVE,
                GRIZZLY_BEARS,
                BEAR_CUB,
                LLANOWAR_ELVES,
            ],
        )
        .build();
    let train = bf(&s, P0, &LUXURIOUS_LOCOMOTIVE);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let cub = bf(&s, P0, &BEAR_CUB);
    let elves = bf(&s, P0, &LLANOWAR_ELVES);
    assert_eq!(pt(&s, train), (Some(6), Some(5)));
    let i = ability_index(&s, train, "Crew");
    let s = resolve_top(&activate(&s, P0, train, i, vec![], tap_payment(&[bears, cub])).unwrap());
    // Only once each turn.
    assert!(activate(&s, P0, train, i, vec![], tap_payment(&[elves])).is_err());
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[train], P1);
    let s = settle(&s);
    assert_eq!(
        tokens_named(&s, P0, "Treasure Token"),
        2,
        "two creatures crewed it"
    );
}

/// Luxurious Locomotive counts each creature that crewed it this turn,
/// "including creatures that are no longer on the battlefield as the
/// ability resolves" (ruling; 702.122c): the Bear Cub dies after crewing,
/// still two Treasures.
#[test]
fn luxurious_locomotive_counts_a_crew_member_that_left() {
    let s = Scenario::new()
        .battlefield(P0, &[LUXURIOUS_LOCOMOTIVE, GRIZZLY_BEARS, BEAR_CUB])
        .hand(P0, &[MURDER])
        .mana(P0, ManaType::Black, 3)
        .build();
    let train = bf(&s, P0, &LUXURIOUS_LOCOMOTIVE);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let cub = bf(&s, P0, &BEAR_CUB);
    let i = ability_index(&s, train, "Crew");
    let s = resolve_top(&activate(&s, P0, train, i, vec![], tap_payment(&[bears, cub])).unwrap());
    let s = resolve_top(&cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[train], P1);
    let s = settle(&s);
    assert_eq!(tokens_named(&s, P0, "Treasure Token"), 2);
}

/// Mobile Homestead: "This Vehicle has haste as long as you control a Mount.
/// Whenever this Vehicle attacks, look at the top card of your library. If
/// it's a land card, you may put it onto the battlefield tapped. Crew 2"
#[test]
fn mobile_homestead_has_haste_with_a_mount() {
    let haste = |others: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, &[MOBILE_HOMESTEAD])
            .battlefield(P0, others)
            .build();
        let homestead = bf(&s, P0, &MOBILE_HOMESTEAD);
        s.characteristics(homestead)
            .unwrap()
            .has_printed_keyword(Keyword::Haste)
    };
    assert!(haste(&[STUBBORN_BURROWFIEND]));
    assert!(!haste(&[GRIZZLY_BEARS]));
}

#[test]
fn mobile_homestead_puts_a_top_land_onto_the_battlefield_when_it_attacks() {
    let attack_with = |library: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, &[MOBILE_HOMESTEAD, SERRA_ANGEL])
            .library(P0, library)
            .build();
        let home = bf(&s, P0, &MOBILE_HOMESTEAD);
        let angel = bf(&s, P0, &SERRA_ANGEL);
        let i = ability_index(&s, home, "Crew");
        let s = resolve_top(&activate(&s, P0, home, i, vec![], tap_payment(&[angel])).unwrap());
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
        });
        resolve_top(&attack(&s, P0, &[home], P1))
    };
    let s = attack_with(&[FOREST, GRIZZLY_BEARS]);
    let lands = card_candidates(&s);
    assert_eq!(lands.len(), 1);
    let s = choose(&s, P0, lands);
    let forest = bf(&s, P0, &FOREST);
    assert!(s.object(forest).unwrap().tapped);
    // "You may": decline.
    let s = attack_with(&[FOREST, GRIZZLY_BEARS]);
    let s = choose(&s, P0, vec![]);
    assert!(s.find_on_battlefield(P0, &FOREST).is_none());
    assert_eq!(s.player(P0).library.len(), 2);
    // Not a land card: nothing to choose.
    let s = attack_with(&[GRIZZLY_BEARS, FOREST]);
    assert!(s.pending.is_none());
    assert_eq!(s.player(P0).library.len(), 2);
}

/// Oasis Gardener: "When this creature enters, you gain 2 life. {T}: Add one
/// mana of any color."
#[test]
fn oasis_gardener_gains_life_and_makes_any_color() {
    let s = Scenario::new()
        .hand(P0, &[OASIS_GARDENER])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &OASIS_GARDENER,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(s.player(P0).life, 22);
    let s = Scenario::new().battlefield(P0, &[OASIS_GARDENER]).build();
    let gardener = bf(&s, P0, &OASIS_GARDENER);
    assert!(
        s.characteristics(gardener)
            .unwrap()
            .types
            .contains(&CardType::Artifact)
    );
    let i = mana_abilities(&s, gardener)[0];
    let s = activate_for_mana(&s, P0, gardener, i, Payment::default(), ManaType::White).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::White), 1);
}

/// Redrock Sentinel: "Defender. {2}, {T}, Sacrifice a land: Draw a card and
/// create a Treasure token."
#[test]
fn redrock_sentinel_trades_a_land_for_a_card_and_a_treasure() {
    let s = Scenario::new()
        .battlefield(P0, &[REDROCK_SENTINEL, FOREST])
        .battlefield(P1, &[FOREST])
        .library(P0, &[ISLAND, ISLAND])
        .mana(P0, ManaType::Green, 2)
        .build();
    let sentinel = bf(&s, P0, &REDROCK_SENTINEL);
    assert!(s.has_keyword(sentinel, Keyword::Defender));
    let forest = bf(&s, P0, &FOREST);
    let theirs = bf(&s, P1, &FOREST);
    let i = ability_index(&s, sentinel, "Sacrifice a land");
    let pay_with = |land| Payment {
        additional: vec![AdditionalCost::Sacrifice(land)],
        ..Payment::from_pool()
    };
    assert!(activate(&s, P0, sentinel, i, vec![], pay_with(theirs)).is_err());
    let s = settle(&activate(&s, P0, sentinel, i, vec![], pay_with(forest)).unwrap());
    assert!(s.find_on_battlefield(P0, &FOREST).is_none());
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(tokens_named(&s, P0, "Treasure Token"), 1);
}

/// Silver Deputy: "When this creature enters, you may search your library for
/// a basic land card or a Desert card, reveal it, then shuffle and put it on
/// top. {T}: Target creature you control gets +1/+0 until end of turn.
/// Activate only as a sorcery."
#[test]
fn silver_deputy_puts_a_land_on_top_of_the_library() {
    let s = Scenario::new()
        .hand(P0, &[SILVER_DEPUTY])
        .library(P0, &[GRIZZLY_BEARS, FOREST, SANDSTORM_VERGE, BEAR_CUB])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &SILVER_DEPUTY, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    // "You may": decline first, then accept.
    let declined = option(&s, P0, 0);
    assert!(declined.pending.is_none());
    let s = option(&s, P0, 1);
    let verge = find_in_library(&s, P0, &SANDSTORM_VERGE).unwrap();
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let mut candidates = card_candidates(&s);
    candidates.sort();
    let mut expected = vec![verge, forest];
    expected.sort();
    assert_eq!(candidates, expected, "basic lands and Deserts");
    let s = choose(&s, P0, vec![verge]);
    let top = *s.player(P0).library.first().unwrap();
    assert_eq!(s.object(top).unwrap().card.name, "Sandstorm Verge");
    assert_eq!(s.player(P0).library.len(), 4);
}

#[test]
fn silver_deputy_pumps_a_creature_at_sorcery_speed() {
    let s = Scenario::new()
        .battlefield(P0, &[SILVER_DEPUTY, GRIZZLY_BEARS])
        .battlefield(P1, &[LLANOWAR_ELVES])
        .build();
    let deputy = bf(&s, P0, &SILVER_DEPUTY);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let elves = bf(&s, P1, &LLANOWAR_ELVES);
    let i = ability_index(&s, deputy, "Target creature you control gets +1/+0");
    assert!(activate(&s, P0, deputy, i, vec![obj(elves)], Payment::default()).is_err());
    let after =
        resolve_top(&activate(&s, P0, deputy, i, vec![obj(bears)], Payment::default()).unwrap());
    assert_eq!(pt(&after, bears), (Some(3), Some(2)));
    let combat = Scenario::new()
        .step(Step::BeginningOfCombat)
        .battlefield(P0, &[SILVER_DEPUTY, GRIZZLY_BEARS])
        .build();
    let deputy = bf(&combat, P0, &SILVER_DEPUTY);
    let bears = bf(&combat, P0, &GRIZZLY_BEARS);
    assert!(activate(&combat, P0, deputy, i, vec![obj(bears)], Payment::default()).is_err());
}

/// Sterling Hound: "When this creature enters, surveil 2."
#[test]
fn sterling_hound_surveils_2() {
    let s = Scenario::new()
        .hand(P0, &[STERLING_HOUND])
        .library(P0, &[FOREST, ISLAND, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &STERLING_HOUND, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert_eq!(s.player(P0).library.len(), 2);
    assert!(s.pending.is_none());
}

/// Tomb Trawler: "{2}: Put target card from your graveyard on the bottom of
/// your library."
#[test]
fn tomb_trawler_returns_a_graveyard_card_to_the_library_bottom() {
    let s = Scenario::new()
        .battlefield(P0, &[TOMB_TRAWLER])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .graveyard(P1, &[BEAR_CUB])
        .library(P0, &[FOREST, ISLAND])
        .mana(P0, ManaType::Green, 2)
        .build();
    let trawler = bf(&s, P0, &TOMB_TRAWLER);
    assert_eq!(pt(&s, trawler), (Some(0), Some(4)));
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_in_graveyard(P1, &BEAR_CUB).unwrap();
    let i = ability_index(&s, trawler, "Put target card");
    assert!(activate(&s, P0, trawler, i, vec![obj(cub)], Payment::from_pool()).is_err());
    let s =
        resolve_top(&activate(&s, P0, trawler, i, vec![obj(bears)], Payment::from_pool()).unwrap());
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_none());
    let bottom = *s.player(P0).library.last().unwrap();
    assert_eq!(s.object(bottom).unwrap().card.name, "Grizzly Bears");
}

/// Bandit's Haul: "Whenever you commit a crime, put a loot counter on this
/// artifact. This ability triggers only once each turn."
#[test]
fn bandits_haul_gets_one_loot_counter_each_turn() {
    let loot = CounterKind::Named("loot".into());
    let s = Scenario::new()
        .battlefield(P0, &[BANDITS_HAUL])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 3)
        .build();
    let haul = bf(&s, P0, &BANDITS_HAUL);
    let bolt = |s: &GameState, target: Target| {
        cast(s, P0, &LIGHTNING_BOLT, vec![target], Payment::from_pool())
    };
    // Targeting yourself isn't a crime.
    let s = settle(&bolt(&s, Target::Player(P0)));
    assert_eq!(s.object(haul).unwrap().counter(&loot), 0);
    let s = settle(&bolt(&s, Target::Player(P1)));
    assert_eq!(s.object(haul).unwrap().counter(&loot), 1);
    let s = settle(&bolt(&s, Target::Player(P1)));
    assert_eq!(s.object(haul).unwrap().counter(&loot), 1, "once each turn");
}

/// Bandit's Haul: "{T}: Add one mana of any color. {2}, {T}, Remove two loot
/// counters from this artifact: Draw a card."
#[test]
fn bandits_haul_taps_for_mana_and_draws_for_two_loot_counters() {
    let loot = CounterKind::Named("loot".into());
    let s = Scenario::new()
        .battlefield(P0, &[BANDITS_HAUL])
        .counters(P0, &BANDITS_HAUL, loot.clone(), 2)
        .mana(P0, ManaType::Colorless, 2)
        .library(P0, &[FOREST, FOREST])
        .build();
    let haul = bf(&s, P0, &BANDITS_HAUL);
    let draw = ability_index(&s, haul, "Remove two loot counters");
    let s = resolve_top(&activate(&s, P0, haul, draw, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.object(haul).unwrap().counter(&loot), 0);
    assert!(s.object(haul).unwrap().tapped);
    // With only one counter the cost can't be paid.
    let s = Scenario::new()
        .battlefield(P0, &[BANDITS_HAUL])
        .counters(P0, &BANDITS_HAUL, loot, 1)
        .mana(P0, ManaType::Colorless, 2)
        .library(P0, &[FOREST, FOREST])
        .build();
    let haul = bf(&s, P0, &BANDITS_HAUL);
    assert!(activate(&s, P0, haul, draw, vec![], Payment::from_pool()).is_err());
    // The mana ability adds one mana of the chosen color.
    let mana = s
        .characteristics(haul)
        .unwrap()
        .abilities
        .iter()
        .position(|a| matches!(a, Ability::Activated(a) if a.mana_ability))
        .unwrap();
    let s = activate_for_mana(&s, P0, haul, mana, Payment::default(), ManaType::Green).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 1);
}
