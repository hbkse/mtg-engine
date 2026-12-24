//! Behaviour tests for the green Prophecy (PCY) cards, against their oracle text and
//! rulings.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// Snag: cast by discarding a Forest card (only a Forest); unblocked
/// creatures deal no combat damage, blocked ones do.
#[test]
fn snag_stops_unblocked_creatures() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .hand(P0, &[SNAG, FOREST, ISLAND])
        .build();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let discarding = |card: &OracleId| Payment {
        alternative: Some(AlternativeCost::Printed),
        additional: vec![AdditionalCost::Discard(s.find_in_hand(P0, card).unwrap())],
        ..Payment::default()
    };
    // Cast before blocks: it's about who is unblocked as damage is dealt.
    let attacked = attack(&to_declare_attackers(&s), P1, &[bears, angel], P0);
    let attacked = act(&attacked, GameAction::pass(P1));
    assert!(try_cast(&attacked, P0, &SNAG, vec![], discarding(&ISLAND)).is_err());
    let s = resolve_top(&cast(&attacked, P0, &SNAG, vec![], discarding(&FOREST)));
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    let s = block(&to_declare_blockers(&s), P0, giant, bears);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P0).life, 20);
    assert_eq!(s.object(giant).unwrap().damage, 2);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
}

/// Mungha Wurm: its controller untaps one land of their choice; their other
/// permanents, and the opponent's lands, untap.
#[test]
fn mungha_wurm_untaps_one_land() {
    let s = Scenario::new()
        .step(Step::End)
        .active_player(P1)
        .battlefield_tapped(P0, &[MUNGHA_WURM, FOREST, ISLAND, ORNITHOPTER])
        .battlefield_tapped(P1, &[FOREST, FOREST])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let tapped = |s: &GameState, p| {
        s.permanents()
            .filter(|o| o.controller == p && o.tapped)
            .map(|o| o.id)
            .collect::<Vec<_>>()
    };
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let island = s.find_on_battlefield(P0, &ISLAND).unwrap();
    let wurm = s.find_on_battlefield(P0, &MUNGHA_WURM).unwrap();
    let thopter = s.find_on_battlefield(P0, &ORNITHOPTER).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::UntapStep { .. }))
    });
    let all = vec![wurm, thopter, forest, island];
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: all
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose(&s, P0, vec![wurm, thopter, island]);
    assert_eq!(tapped(&s, P0), vec![forest]);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::Upkeep
    });
    assert!(tapped(&s, P1).is_empty());
}

/// Ten mana of each colour in `player`'s pool.
fn rich(scenario: Scenario, player: PlayerId) -> Scenario {
    [
        ManaType::White,
        ManaType::Blue,
        ManaType::Black,
        ManaType::Red,
        ManaType::Green,
    ]
    .into_iter()
    .fold(scenario, |sc, m| sc.mana(player, m, 10))
}

/// P0 casts `card` from the pool and it resolves.
fn play(s: &GameState, card: &OracleId, targets: Vec<Target>) -> GameState {
    resolve_top(&cast(s, P0, card, targets, Payment::from_pool()))
}

fn pt(s: &GameState, id: ObjectId) -> (i32, i32) {
    (s.power(id).unwrap(), s.toughness(id).unwrap())
}

fn tokens(s: &GameState, player: PlayerId) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.card.is_token && o.controller == player)
        .map(|o| o.id)
        .collect()
}

/// Dual Nature: a nontoken creature's controller gets a token copy, whose
/// own arrival makes no more; the creature leaving takes every token with
/// its name, and Dual Nature leaving takes the tokens it made.
#[test]
fn dual_nature_doubles_creatures() {
    let s = rich(Scenario::new(), P0)
        .battlefield(P0, &[DUAL_NATURE])
        .hand(P0, &[GRIZZLY_BEARS, HILL_GIANT, LIGHTNING_BOLT, NATURALIZE])
        .build();
    let s = resolve_stack(&play(&s, &GRIZZLY_BEARS, vec![]));
    let s = resolve_stack(&play(&s, &HILL_GIANT, vec![]));
    let made = tokens(&s, P0);
    assert_eq!(made.len(), 2);
    assert_eq!(pt(&s, made[0]), (2, 2));
    assert_eq!(pt(&s, made[1]), (3, 3));
    let bears = s
        .permanents()
        .find(|o| !o.card.is_token && o.card.name == "Grizzly Bears")
        .unwrap()
        .id;
    let bolted = resolve_stack(&play(&s, &LIGHTNING_BOLT, vec![Target::Object(bears)]));
    assert_eq!(
        tokens(&bolted, P0),
        vec![made[1]],
        "the Bears token is gone"
    );
    let nature = s.find_on_battlefield(P0, &DUAL_NATURE).unwrap();
    let gone = resolve_stack(&play(&s, &NATURALIZE, vec![Target::Object(nature)]));
    assert!(tokens(&gone, P0).is_empty());
    assert!(gone.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// Dual Nature: the opponent's creature gives the opponent the token; a copy
/// leaving is judged by the name it had; other tokens with that name go too.
#[test]
fn dual_nature_uses_the_name_the_creature_had() {
    let s = rich(Scenario::new(), P0)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[DUAL_NATURE])
        .hand(P0, &[CLONE, UNSUMMON])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_stack(&choose(&play(&s, &CLONE, vec![]), P0, vec![bears]));
    assert_eq!(tokens(&s, P0).len(), 1, "a token copy of the Bears");
    let clone = s
        .permanents()
        .find(|o| !o.card.is_token && o.id != bears && o.controller == P0)
        .unwrap()
        .id;
    let s = resolve_stack(&play(&s, &UNSUMMON, vec![Target::Object(clone)]));
    assert!(s.find_in_hand(P0, &CLONE).is_some());
    assert!(tokens(&s, P0).is_empty(), "named Grizzly Bears as it left");
    assert!(s.object(bears).is_some());
}

/// Dual Nature gone before its trigger resolves: the token stays (ruling).
#[test]
fn dual_nature_leaving_first_leaves_the_token() {
    let s = rich(Scenario::new(), P0)
        .battlefield(P0, &[DUAL_NATURE])
        .hand(P0, &[GRIZZLY_BEARS, NATURALIZE])
        .build();
    let nature = s.find_on_battlefield(P0, &DUAL_NATURE).unwrap();
    let s = play(&s, &GRIZZLY_BEARS, vec![]);
    let s = cast(
        &s,
        P0,
        &NATURALIZE,
        vec![Target::Object(nature)],
        Payment::from_pool(),
    );
    let s = resolve_stack(&s);
    assert!(s.find_on_battlefield(P0, &DUAL_NATURE).is_none());
    assert_eq!(tokens(&s, P0).len(), 1);
}

/// Elephant Resurgence: each player's Elephant is as big as the creature
/// cards in its controller's graveyard, all the time (ruling).
#[test]
fn elephant_resurgence_grows_with_each_graveyard() {
    let s = rich(Scenario::new(), P0)
        .graveyard(P0, &[GRIZZLY_BEARS, FOREST])
        .graveyard(P1, &[GRIZZLY_BEARS, HILL_GIANT, HILL_GIANT])
        .battlefield(P0, &[HILL_GIANT])
        .hand(
            P0,
            &[ELEPHANT_RESURGENCE, LIGHTNING_BOLT, HARMLESS_OFFERING],
        )
        .build();
    let s = play(&s, &ELEPHANT_RESURGENCE, vec![]);
    let (mine, theirs) = (tokens(&s, P0)[0], tokens(&s, P1)[0]);
    assert_eq!((pt(&s, mine), pt(&s, theirs)), ((1, 1), (3, 3)));
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let s = play(&s, &LIGHTNING_BOLT, vec![Target::Object(giant)]);
    assert_eq!(pt(&s, mine), (2, 2));
    let stolen = give_away(&s, P0, mine);
    assert_eq!(pt(&stolen, mine), (3, 3), "its controller's graveyard");
}

/// Wild Might: +1/+1, and +4/+4 more unless a player pays {2}.
#[test]
fn wild_might_grows_more_unless_someone_pays() {
    let s = Scenario::new()
        .hand(P0, &[WILD_MIGHT])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .mana(P1, ManaType::Red, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &WILD_MIGHT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let s = pay(&s, P0, None);
    let size = |s: &GameState| (s.power(bears).unwrap(), s.toughness(bears).unwrap());
    assert_eq!(size(&pay(&s, P1, None)), (7, 7));
    let paid = pay(&s, P1, Some(Payment::from_pool()));
    assert_eq!(size(&paid), (3, 3));
}

fn on(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn run(
    s: &GameState,
    p: PlayerId,
    source: ObjectId,
    fragment: &str,
    targets: Vec<Target>,
) -> GameState {
    let i = ability_index(s, source, fragment);
    resolve_stack(&activate(s, p, source, i, targets, Payment::from_pool()).unwrap())
}

/// Passes to P0's next upkeep, its triggers on the stack or their choices pending.
fn to_upkeep(scenario: Scenario) -> GameState {
    let s = scenario
        .active_player(P1)
        .step(Step::End)
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    advance_until(&s, |s| {
        s.pending.is_some() || (s.turn.step == Step::Upkeep && !s.stack.is_empty())
    })
}

#[test]
fn calming_verse_takes_yours_too_only_with_an_untapped_land() {
    for tapped in [false, true] {
        let mut scenario = Scenario::new()
            .hand(P0, &[CALMING_VERSE])
            .battlefield(P0, &[ROOT_CAGE])
            .battlefield(P1, &[VERDANT_FIELD, FOREST])
            .mana(P0, ManaType::Green, 4);
        scenario = if tapped {
            scenario.battlefield_tapped(P0, &[FOREST])
        } else {
            scenario.battlefield(P0, &[FOREST])
        };
        let s = scenario.build();
        let s = resolve_stack(&cast(&s, P0, &CALMING_VERSE, vec![], Payment::from_pool()));
        assert!(s.find_on_battlefield(P1, &VERDANT_FIELD).is_none());
        assert_eq!(s.find_on_battlefield(P0, &ROOT_CAGE).is_some(), tapped);
    }
}

#[test]
fn darba_is_sacrificed_unless_paid() {
    for pays in [false, true] {
        let s = to_upkeep(Scenario::new().battlefield(P0, &[DARBA, FOREST, FOREST]));
        let s = resolve_top(&s);
        let payment = pays.then(|| {
            let lands: Vec<ObjectId> = s
                .battlefield
                .iter()
                .copied()
                .filter(|id| *id != on(&s, P0, &DARBA))
                .collect();
            Payment::tap(&lands)
        });
        let s = pay(&s, P0, payment);
        assert_eq!(s.find_on_battlefield(P0, &DARBA).is_some(), pays);
    }
}

#[test]
fn forgotten_harvest_exiles_a_land_card_for_a_counter() {
    let scenario = || {
        Scenario::new()
            .battlefield(P0, &[FORGOTTEN_HARVEST, GRIZZLY_BEARS])
            .graveyard(P0, &[FOREST, GRIZZLY_BEARS])
    };
    for accept in [false, true] {
        let s = to_upkeep(scenario());
        let bears = on(&s, P0, &GRIZZLY_BEARS);
        let s = if matches!(s.pending, Some(Decision::EffectChoice { .. })) || s.pending.is_some() {
            choose_targets(&s, P0, vec![Target::Object(bears)])
        } else {
            s
        };
        let s = resolve_top(&s);
        let mut s = option(&s, P0, usize::from(accept));
        if let Some(Decision::EffectChoice { .. }) = s.pending {
            let land = s.find_in_graveyard(P0, &FOREST).unwrap();
            s = choose(&s, P0, vec![land]);
        }
        assert_eq!(pt(&s, bears), if accept { (3, 3) } else { (2, 2) });
        assert_eq!(s.find_in_graveyard(P0, &FOREST).is_some(), !accept);
    }
}

#[test]
fn forgotten_harvest_does_nothing_without_a_land_card() {
    let s = to_upkeep(
        Scenario::new()
            .battlefield(P0, &[FORGOTTEN_HARVEST, GRIZZLY_BEARS])
            .graveyard(P0, &[GRIZZLY_BEARS])
            .graveyard(P1, &[FOREST]),
    );
    let bears = on(&s, P0, &GRIZZLY_BEARS);
    let s = if s.pending.is_some() {
        choose_targets(&s, P0, vec![Target::Object(bears)])
    } else {
        s
    };
    let s = resolve_top(&s);
    assert!(s.pending.is_none());
    assert_eq!(pt(&s, bears), (2, 2));
}

#[test]
fn jolraels_favor_has_flash_and_regenerates() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[JOLRAELS_FAVOR, LIGHTNING_BOLT])
        .mana(P0, ManaType::Green, 6)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = on(&s, P0, &GRIZZLY_BEARS);
    // Cast on the opponent's turn.
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_stack(&cast(
        &s,
        P0,
        &JOLRAELS_FAVOR,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let favor = on(&s, P0, &JOLRAELS_FAVOR);
    let s = if s.priority == Some(P1) {
        act(&s, GameAction::pass(P1))
    } else {
        s
    };
    let s = run(&s, P0, favor, "Regenerate", vec![]);
    let s = if s.priority == Some(P1) {
        act(&s, GameAction::pass(P1))
    } else {
        s
    };
    let s = resolve_stack(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.object(bears).unwrap().tapped);
    assert_eq!(on(&s, P0, &GRIZZLY_BEARS), bears);
}

#[test]
fn marsh_boa_cannot_be_blocked_with_a_swamp() {
    for swamp in [false, true] {
        let lands = if swamp { SWAMP } else { FOREST };
        let s = Scenario::new()
            .battlefield(P0, &[MARSH_BOA])
            .battlefield(P1, &[GRIZZLY_BEARS, lands])
            .build();
        let boa = on(&s, P0, &MARSH_BOA);
        let bears = on(&s, P1, &GRIZZLY_BEARS);
        let s = attack(&to_declare_attackers(&s), P0, &[boa], P1);
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
                || s.turn.step == Step::PostcombatMain
        });
        let blocked = matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
            && try_declare_blocks(&s, P1, &[(bears, boa)]).is_ok();
        assert_eq!(blocked, !swamp);
    }
}

#[test]
fn pygmy_razorback_and_rib_cage_spider_have_their_keywords() {
    let s = Scenario::new()
        .battlefield(P0, &[PYGMY_RAZORBACK, RIB_CAGE_SPIDER])
        .build();
    let razorback = on(&s, P0, &PYGMY_RAZORBACK);
    let spider = on(&s, P0, &RIB_CAGE_SPIDER);
    assert!(s.has_keyword(razorback, Keyword::Trample));
    assert!(s.has_keyword(spider, Keyword::Reach));
}

#[test]
fn root_cage_keeps_mercenaries_tapped() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[ROOT_CAGE])
        .battlefield_tapped(P0, &[SPINELESS_THUG, GRIZZLY_BEARS])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let thug = on(&s, P0, &SPINELESS_THUG);
    let bears = on(&s, P0, &GRIZZLY_BEARS);
    let s = advance_until(&s, |s| s.turn.step == Step::Upkeep);
    assert!(s.object(thug).unwrap().tapped);
    assert!(!s.object(bears).unwrap().tapped);
}

#[test]
fn silt_crawler_taps_only_your_lands() {
    let s = Scenario::new()
        .hand(P0, &[SILT_CRAWLER])
        .battlefield(P0, &[FOREST])
        .battlefield(P1, &[SWAMP])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = resolve_stack(&cast(&s, P0, &SILT_CRAWLER, vec![], Payment::from_pool()));
    assert!(s.object(on(&s, P0, &FOREST)).unwrap().tapped);
    assert!(!s.object(on(&s, P1, &SWAMP)).unwrap().tapped);
}

#[test]
fn spore_frog_prevents_combat_damage() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[SPORE_FROG])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let frog = on(&s, P0, &SPORE_FROG);
    let bears = on(&s, P1, &GRIZZLY_BEARS);
    let s = act(&s, GameAction::pass(P1));
    let s = run(&s, P0, frog, "Prevent all combat damage", vec![]);
    assert!(s.find_on_battlefield(P0, &SPORE_FROG).is_none());
    let s = attack(&to_declare_attackers(&s), P1, &[bears], P0);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(s.player(P0).life, 20);
}

#[test]
fn squirrel_wrangler_makes_and_pumps_squirrels() {
    let s = Scenario::new()
        .battlefield(P0, &[SQUIRREL_WRANGLER, FOREST, FOREST])
        .mana(P0, ManaType::Green, 4)
        .build();
    let wrangler = on(&s, P0, &SQUIRREL_WRANGLER);
    let lands: Vec<ObjectId> = s
        .battlefield
        .iter()
        .copied()
        .filter(|id| *id != wrangler)
        .collect();
    let sacrificing = |land| Payment {
        additional: vec![AdditionalCost::Sacrifice(land)],
        ..Payment::from_pool()
    };
    // Pumped first, then made: the ruling says later Squirrels get nothing.
    let i = ability_index(&s, wrangler, "Squirrel creatures get");
    assert!(activate(&s, P0, wrangler, i, vec![], Payment::from_pool()).is_err());
    let made = ability_index(&s, wrangler, "Create two");
    let squirrels = |s: &GameState| -> Vec<ObjectId> {
        s.battlefield
            .iter()
            .copied()
            .filter(|id| s.characteristics(*id).unwrap().has_subtype("Squirrel"))
            .collect()
    };
    let t =
        resolve_stack(&activate(&s, P0, wrangler, made, vec![], sacrificing(lands[0])).unwrap());
    assert_eq!(squirrels(&t).len(), 2);
    let u = resolve_stack(&activate(&t, P0, wrangler, i, vec![], sacrificing(lands[1])).unwrap());
    assert_eq!(pt(&u, squirrels(&u)[0]), (2, 2));
    assert_eq!(pt(&u, wrangler), (2, 2));
    let t = resolve_stack(&activate(&s, P0, wrangler, i, vec![], sacrificing(lands[0])).unwrap());
    let u =
        resolve_stack(&activate(&t, P0, wrangler, made, vec![], sacrificing(lands[1])).unwrap());
    assert_eq!(pt(&u, squirrels(&u)[0]), (1, 1));
}

#[test]
fn thresher_beast_makes_the_defender_sacrifice_a_land_when_blocked() {
    let s = Scenario::new()
        .battlefield(P0, &[THRESHER_BEAST, FOREST])
        .battlefield(P1, &[GRIZZLY_BEARS, SWAMP])
        .build();
    let beast = on(&s, P0, &THRESHER_BEAST);
    let bears = on(&s, P1, &GRIZZLY_BEARS);
    let s = attack(&to_declare_attackers(&s), P0, &[beast], P1);
    let s = block(&to_declare_blockers(&s), P1, bears, beast);
    let s = resolve_stack(&s);
    assert!(s.find_on_battlefield(P1, &SWAMP).is_none());
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
}

#[test]
fn verdant_field_lets_the_land_pump() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST, GRIZZLY_BEARS])
        .attached(P0, &VERDANT_FIELD, P0, &FOREST)
        .build();
    let forest = on(&s, P0, &FOREST);
    let bears = on(&s, P0, &GRIZZLY_BEARS);
    let s = run(&s, P0, forest, "gets +1/+1", vec![Target::Object(bears)]);
    assert_eq!(pt(&s, bears), (3, 3));
    assert!(s.object(forest).unwrap().tapped);
}

#[test]
fn vintara_elephant_loses_trample_for_any_player() {
    let s = Scenario::new()
        .battlefield(P0, &[VINTARA_ELEPHANT])
        .mana(P1, ManaType::Colorless, 3)
        .build();
    let elephant = on(&s, P0, &VINTARA_ELEPHANT);
    let s = act(&s, GameAction::pass(P0));
    let s = run(&s, P1, elephant, "loses trample", vec![]);
    assert!(!s.has_keyword(elephant, Keyword::Trample));
}

#[test]
fn vintara_snapper_has_shroud_only_without_untapped_lands() {
    for tapped in [false, true] {
        let mut scenario = Scenario::new().battlefield(P0, &[VINTARA_SNAPPER]);
        scenario = if tapped {
            scenario.battlefield_tapped(P0, &[FOREST])
        } else {
            scenario.battlefield(P0, &[FOREST])
        };
        // An opponent's untapped land doesn't matter.
        let s = scenario.battlefield(P1, &[SWAMP]).build();
        let snapper = on(&s, P0, &VINTARA_SNAPPER);
        assert_eq!(s.has_keyword(snapper, Keyword::Shroud), tapped);
    }
}

#[test]
fn vitalizing_wind_pumps_your_creatures_only() {
    let s = Scenario::new()
        .hand(P0, &[VITALIZING_WIND])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 9)
        .build();
    let s = resolve_stack(&cast(
        &s,
        P0,
        &VITALIZING_WIND,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(pt(&s, on(&s, P0, &GRIZZLY_BEARS)), (9, 9));
    assert_eq!(pt(&s, on(&s, P1, &GRIZZLY_BEARS)), (2, 2));
}

#[test]
fn wing_storm_counts_each_players_own_fliers() {
    let s = Scenario::new()
        .hand(P0, &[WING_STORM])
        .battlefield(P0, &[SERRA_ANGEL, GRIZZLY_BEARS])
        .battlefield(P1, &[SERRA_ANGEL, SERRA_ANGEL])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = resolve_stack(&cast(&s, P0, &WING_STORM, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).life, 18);
    assert_eq!(s.player(P1).life, 16);
}

#[test]
fn calming_verse_checks_for_the_untapped_land_as_it_resolves() {
    let s = Scenario::new()
        .hand(P0, &[CALMING_VERSE])
        .battlefield(P0, &[ROOT_CAGE, FOREST])
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = cast(&s, P0, &CALMING_VERSE, vec![], Payment::from_pool());
    let forest = on(&s, P0, &FOREST);
    let s = activate_for_mana(&s, P0, forest, 0, Payment::default(), ManaType::Green).unwrap();
    let s = resolve_stack(&s);
    assert!(s.find_on_battlefield(P0, &ROOT_CAGE).is_some());
}

/// Wing Storm damages both players at the same time (120.4): with lifelink
/// that's one life gain.
#[test]
fn wing_storm_deals_its_damage_at_once() {
    let s = rich(Scenario::new(), P0)
        .hand(P0, &[WING_STORM])
        .battlefield(P0, &[SERRA_ANGEL, SOULFIRE_GRAND_MASTER, AJANIS_PRIDEMATE])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let s = play(&s, &WING_STORM, vec![]);
    assert_eq!((s.player(P0).life, s.player(P1).life), (22, 18));
    assert_eq!(s.stack.len(), 1, "Ajani's Pridemate triggers once");
}

/// Thresher Beast gone before its trigger resolves: the player it was
/// attacking still sacrifices (508.5).
#[test]
fn thresher_beast_killed_in_response_still_costs_a_land() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[THRESHER_BEAST, SWAMP, SWAMP, SWAMP])
        .hand(P0, &[MURDER])
        .battlefield(P1, &[GRIZZLY_BEARS, SWAMP])
        .build();
    let (beast, bears) = (on(&s, P0, &THRESHER_BEAST), on(&s, P1, &GRIZZLY_BEARS));
    let s = to_declare_blockers(&attack(&s, P0, &[beast], P1));
    let s = block(&s, P1, bears, beast);
    let payment = Payment::tap(&s.find_all_on_battlefield(P0, &SWAMP));
    let s = resolve_stack(&cast(&s, P0, &MURDER, vec![Target::Object(beast)], payment));
    assert!(s.object(beast).is_none());
    assert!(s.find_on_battlefield(P1, &SWAMP).is_none());
    assert_eq!(s.find_all_on_battlefield(P0, &SWAMP).len(), 3);
}

/// Dual Nature: the tokens an earlier Dual Nature made aren't "created with"
/// the one the same card becomes when it returns (400.7).
#[test]
fn dual_nature_replayed_does_not_own_the_old_tokens() {
    let s = rich(Scenario::new(), P0)
        .battlefield(P0, &[DUAL_NATURE, DUAL_NATURE])
        .hand(P0, &[GRIZZLY_BEARS, NATURALIZE])
        .build();
    let s = resolve_stack(&play(&s, &GRIZZLY_BEARS, vec![]));
    assert_eq!(tokens(&s, P0).len(), 2);
    let nature = s.find_on_battlefield(P0, &DUAL_NATURE).unwrap();
    let s = resolve_stack(&play(&s, &NATURALIZE, vec![Target::Object(nature)]));
    assert_eq!(tokens(&s, P0).len(), 1, "each took only its own");
}
