//! Behaviour tests for the green Mercadian Masques (MMQ) cards, against their oracle text and
//! rulings.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// Pays with `n` untapped lands of this name `p` controls.
fn mmq_lands(s: &GameState, p: PlayerId, land: &OracleId, n: usize) -> Payment {
    let lands: Vec<ObjectId> = s
        .find_all_on_battlefield(p, land)
        .into_iter()
        .filter(|id| !s.object(*id).unwrap().tapped)
        .take(n)
        .collect();
    assert_eq!(lands.len(), n);
    Payment::tap(&lands)
}

fn mmq_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// Erithizon: the defending player chooses the target.
#[test]
fn erithizons_target_is_the_defending_players_choice() {
    let s = Scenario::new()
        .battlefield(P0, &[ERITHIZON])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let erithizon = s.find_on_battlefield(P0, &ERITHIZON).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = attack(&to_declare_attackers(&s), P0, &[erithizon], P1);
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { player, .. }) if player == P1));
    let s = resolve_top(&choose_targets(&s, P1, vec![Target::Object(bears)]));
    assert_eq!(
        (mmq_counters(&s, bears), mmq_counters(&s, erithizon)),
        (1, 0)
    );
}

/// Ley Line: each player, in their own upkeep, chooses the target and
/// whether to put the counter.
#[test]
fn ley_line_serves_each_player_in_turn() {
    let s = Scenario::new()
        .step(Step::End)
        .battlefield(P0, &[LEY_LINE, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let choosing = |s: &GameState, p: PlayerId| {
        advance_until(
            s,
            |s| matches!(s.pending, Some(Decision::TriggerTargets { player, .. }) if player == p),
        )
    };
    let s = choosing(&s, P1);
    assert_eq!((s.turn.step, s.turn.active_player), (Step::Upkeep, P1));
    let s = resolve_top(&choose_targets(&s, P1, vec![Target::Object(giant)]));
    let declined = option(&s, P1, 0);
    assert_eq!(mmq_counters(&declined, giant), 0);
    let s = option(&s, P1, 1);
    assert_eq!(mmq_counters(&s, giant), 1);
    let s = choosing(&s, P0);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert_eq!(mmq_counters(&option(&s, P0, 1), bears), 1);
}

/// Venomous Breath: every creature that blocked the target, or that it
/// blocked, is destroyed at this turn's end of combat; the target and others
/// aren't.
#[test]
fn venomous_breath_destroys_what_fought_the_target() {
    let wall = |name: &str| CardDefinition::creature(OracleId::new(name), name, "{0}", &[], 0, 9);
    let build = || {
        Scenario::new()
            .permanent(P0, wall("Snake"))
            .permanent(P0, wall("Friend"))
            .permanent(P1, wall("One"))
            .permanent(P1, wall("Two"))
            .permanent(P1, wall("Three"))
            .hand(P0, &[VENOMOUS_BREATH])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
    };
    let there = |s: &GameState, p, name| s.find_on_battlefield_named(p, name).is_some();
    let find = |s: &GameState, p, name| s.find_on_battlefield_named(p, name).unwrap();
    // It attacks; One and Two block it, Three the friend.
    let s = build().mana(P0, ManaType::Green, 4).build();
    let (snake, friend) = (find(&s, P0, "Snake"), find(&s, P0, "Friend"));
    let (one, two, three) = (
        find(&s, P1, "One"),
        find(&s, P1, "Two"),
        find(&s, P1, "Three"),
    );
    let target = vec![Target::Object(snake)];
    let s = resolve_top(&cast(
        &s,
        P0,
        &VENOMOUS_BREATH,
        target.clone(),
        Payment::from_pool(),
    ));
    let s = attack(&to_declare_attackers(&s), P0, &[snake, friend], P1);
    let s = try_declare_blocks(
        &to_declare_blockers(&s),
        P1,
        &[(one, snake), (two, snake), (three, friend)],
    )
    .unwrap();
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert!(there(&s, P1, "One"));
    let s = resolve_top(&s);
    assert!(!there(&s, P1, "One") && !there(&s, P1, "Two"));
    assert!(there(&s, P1, "Three") && there(&s, P0, "Snake") && there(&s, P0, "Friend"));
    // It blocks, and the spell comes after damage.
    let s = build()
        .active_player(P1)
        .battlefield(P0, &[FOREST; 4])
        .build();
    let (snake, one) = (find(&s, P0, "Snake"), find(&s, P1, "One"));
    let s = attack(&to_declare_attackers(&s), P1, &[one], P0);
    let s = block(&to_declare_blockers(&s), P0, snake, one);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority == Some(P0)
    });
    let pay = mmq_lands(&s, P0, &FOREST, 4);
    let s = resolve_top(&cast(
        &s,
        P0,
        &VENOMOUS_BREATH,
        vec![Target::Object(snake)],
        pay,
    ));
    let s = resolve_top(&advance_until(&s, |s| s.turn.step == Step::EndOfCombat));
    assert!(!there(&s, P1, "One") && there(&s, P0, "Snake"));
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

/// Bifurcate: finds a permanent card with the target's name and puts it onto
/// the battlefield; finding none is allowed (ruling); not a token's name.
#[test]
fn bifurcate_fetches_another() {
    let s = rich(Scenario::new(), P0)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .library(P0, &[HILL_GIANT, GRIZZLY_BEARS, FOREST])
        .hand(P0, &[BIFURCATE, RAISE_THE_ALARM])
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = play(&s, &RAISE_THE_ALARM, vec![]);
    let token = s.permanents().find(|o| o.card.is_token).unwrap().id;
    let at = |id| vec![Target::Object(id)];
    assert!(try_cast(&s, P0, &BIFURCATE, at(token), Payment::from_pool()).is_err());
    let s = play(&s, &BIFURCATE, at(bears));
    let card = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
    let giant = find_in_library(&s, P0, &HILL_GIANT).unwrap();
    let pick = |ids: Vec<ObjectId>| {
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: ids,
            },
            &ApplyFlags::NONE,
        )
    };
    assert!(pick(vec![giant]).is_err());
    let found = pick(vec![card]).unwrap();
    assert!(found.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    let none = pick(vec![]).unwrap();
    assert!(none.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert_eq!(none.player(P0).library.len(), 3);
}

/// Clear the Land: each player's lands among their top five enter tapped
/// under their control; the rest are exiled.
#[test]
fn clear_the_land_sorts_five_cards_each() {
    let s = rich(Scenario::new(), P0)
        .library(
            P0,
            &[
                FOREST,
                GRIZZLY_BEARS,
                FOREST,
                SOL_RING,
                HILL_GIANT,
                MOUNTAIN,
            ],
        )
        .library(P1, &[ISLAND, LIGHTNING_BOLT])
        .hand(P0, &[CLEAR_THE_LAND])
        .build();
    let s = play(&s, &CLEAR_THE_LAND, vec![]);
    let lands = |p| {
        s.permanents()
            .filter(|o| o.controller == p && o.tapped)
            .count()
    };
    assert_eq!((lands(P0), lands(P1)), (2, 1));
    assert_eq!(exiled_owned_by(&s, P0).len(), 3);
    assert_eq!(exiled_owned_by(&s, P1).len(), 1);
    assert_eq!(s.player(P0).library.len(), 1, "the sixth card stays");
    assert!(s.player(P1).library.is_empty());
}

/// Game Preserve: only if every card revealed is a creature card do they all
/// enter, each under its owner's control.
#[test]
fn game_preserve_needs_creatures_from_everyone() {
    let run = |mine: &[OracleId], theirs: &[OracleId]| {
        let s = Scenario::new()
            .turn(2)
            .active_player(P1)
            .step(Step::End)
            .battlefield(P0, &[GAME_PRESERVE])
            .library(P0, mine)
            .library(P1, theirs)
            .build();
        resolve_top(&advance_until(&s, |s| {
            s.turn.step == Step::Upkeep && !s.stack.is_empty()
        }))
    };
    let s = run(&[GRIZZLY_BEARS, FOREST], &[HILL_GIANT, FOREST]);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
    let s = run(&[GRIZZLY_BEARS, FOREST], &[ISLAND, HILL_GIANT]);
    assert_eq!(s.battlefield.len(), 1);
    assert_eq!(
        (s.player(P0).library.len(), s.player(P1).library.len()),
        (2, 2)
    );
    // An empty library reveals nothing: the only card revealed is a creature.
    let s = run(&[GRIZZLY_BEARS], &[]);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// Caller of the Hunt: a creature type is chosen as it's cast; it counts
/// that type's creatures, everyone's and itself, and a copy, for which no
/// type was chosen, is 0/0.
#[test]
fn caller_of_the_hunt_counts_the_type_chosen_as_it_was_cast() {
    let s = Scenario::new()
        .hand(P0, &[CALLER_OF_THE_HUNT, CLONE])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .mana(P0, ManaType::Green, 3)
        .mana(P0, ManaType::Blue, 4)
        .build();
    let green = |additional| Payment {
        additional,
        pool: Some(vec![0, 1, 2]),
        ..Payment::default()
    };
    let of = |ty: &str| green(vec![AdditionalCost::CreatureType(ty.to_string())]);
    let caller = |payment| try_cast(&s, P0, &CALLER_OF_THE_HUNT, vec![], payment);
    assert!(caller(green(vec![])).is_err());
    assert!(caller(of("Forest")).is_err());
    let size = |s: &GameState| {
        let id = s.find_on_battlefield(P0, &CALLER_OF_THE_HUNT).unwrap();
        (s.power(id).unwrap(), s.toughness(id).unwrap())
    };
    let bears = resolve_top(&caller(of("Bear")).unwrap());
    assert_eq!(size(&bears), (2, 2));
    let humans = resolve_top(&caller(of("Human")).unwrap());
    assert_eq!(size(&humans), (1, 1));
    // A type nothing has: 0/0, so it dies.
    let none = resolve_top(&caller(of("Kraken")).unwrap());
    assert!(none.find_in_graveyard(P0, &CALLER_OF_THE_HUNT).is_some());

    let original = bears.find_on_battlefield(P0, &CALLER_OF_THE_HUNT).unwrap();
    let s = resolve_top(&cast(&bears, P0, &CLONE, vec![], Payment::from_pool()));
    let s = choose(&s, P0, vec![original]);
    assert!(s.find_in_graveyard(P0, &CLONE).is_some());
}

/// Food Chain: 1 plus the exiled creature's mana value, in one color, for
/// creature spells only.
#[test]
fn food_chain_turns_a_creature_into_mana_for_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[FOOD_CHAIN, HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[SERRA_ANGEL, WRATH_OF_GOD])
        .build();
    let chain = s.find_on_battlefield(P0, &FOOD_CHAIN).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let exile = |id| Payment {
        additional: vec![AdditionalCost::Exile(id)],
        ..Payment::default()
    };
    assert!(activate_for_mana(&s, P0, chain, 0, exile(bears), ManaType::White).is_err());
    let s = activate_for_mana(&s, P0, chain, 0, exile(giant), ManaType::White).unwrap();
    assert!(s.stack.is_empty());
    exiled(&s, &HILL_GIANT);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::White), 5);
    assert!(try_cast(&s, P0, &WRATH_OF_GOD, vec![], Payment::from_pool()).is_err());
    assert!(try_cast(&s, P0, &SERRA_ANGEL, vec![], Payment::from_pool()).is_ok());
}

/// Land Grant: with no land in hand it can be cast by revealing the hand;
/// it finds a Forest card, a nonbasic one too, or none.
#[test]
fn land_grant_for_a_hand_without_lands() {
    let board = |hand: &[OracleId]| {
        Scenario::new()
            .hand(P0, &[LAND_GRANT])
            .hand(P0, hand)
            .library(P0, &[SHOCK, ISLAND, STOMPING_GROUND])
            .build()
    };
    let reveal = || Payment {
        alternative: Some(AlternativeCost::Printed),
        ..Payment::default()
    };
    let with_land = board(&[ISLAND]);
    assert!(try_cast(&with_land, P0, &LAND_GRANT, vec![], reveal()).is_err());
    let s = board(&[SERRA_ANGEL]);
    assert!(try_cast(&s, P0, &LAND_GRANT, vec![], Payment::default()).is_err());
    let s = resolve_top(&cast(&s, P0, &LAND_GRANT, vec![], reveal()));
    let ground = find_in_library(&s, P0, &STOMPING_GROUND).unwrap();
    let island = find_in_library(&s, P0, &ISLAND).unwrap();
    let pick = |ids| {
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: ids,
            },
            &ApplyFlags::NONE,
        )
    };
    assert!(pick(vec![island]).is_err());
    let found = pick(vec![ground]).unwrap();
    assert!(found.find_in_hand(P0, &STOMPING_GROUND).is_some());
    assert_eq!(pick(vec![]).unwrap().player(P0).hand.len(), 1);
}

/// Vernal Equinox: any player may cast creature and enchantment spells at
/// instant speed, not other sorcery-speed ones.
#[test]
fn vernal_equinox_gives_everyone_flash() {
    let s = Scenario::new()
        .battlefield(P0, &[VERNAL_EQUINOX])
        .hand(P1, &[GRIZZLY_BEARS, GLORIOUS_ANTHEM, SOL_RING])
        .mana(P1, ManaType::Green, 2)
        .mana(P1, ManaType::White, 3)
        .build();
    let s = act(&s, GameAction::pass(P0));
    let can = |card: &OracleId| try_cast(&s, P1, card, vec![], Payment::from_pool()).is_ok();
    assert!(can(&GRIZZLY_BEARS));
    assert!(can(&GLORIOUS_ANTHEM));
    assert!(!can(&SOL_RING));
}

fn on(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn pt(s: &GameState, id: ObjectId) -> (i32, i32) {
    (s.power(id).unwrap(), s.toughness(id).unwrap())
}

fn discarding(card: ObjectId) -> Payment {
    Payment {
        additional: vec![AdditionalCost::Discard(card)],
        ..Payment::from_pool()
    }
}

#[test]
fn ancestral_mask_counts_the_other_enchantments() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &ANCESTRAL_MASK, P0, &GRIZZLY_BEARS)
        .build();
    let bears = on(&s, P0, &GRIZZLY_BEARS);
    assert_eq!(pt(&s, bears), (2, 2), "not itself");
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, BRIAR_PATCH])
        .battlefield(P1, &[BRIAR_PATCH])
        .attached(P0, &ANCESTRAL_MASK, P0, &GRIZZLY_BEARS)
        .build();
    let bears = on(&s, P0, &GRIZZLY_BEARS);
    assert_eq!(pt(&s, bears), (6, 6), "anyone's enchantments");
}

#[test]
fn boa_constrictor_taps_to_grow() {
    let s = Scenario::new().battlefield(P0, &[BOA_CONSTRICTOR]).build();
    let boa = on(&s, P0, &BOA_CONSTRICTOR);
    let i = ability_index(&s, boa, "+3/+3");
    let s = activate(&s, P0, boa, i, vec![], Payment::from_pool()).unwrap();
    let s = resolve_stack(&s);
    assert_eq!(pt(&s, boa), (6, 6));
    assert!(s.object(boa).unwrap().tapped);
    assert!(activate(&s, P0, boa, i, vec![], Payment::from_pool()).is_err());
}

#[test]
fn briar_patch_shrinks_each_attacker() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[HILL_GIANT, GRIZZLY_BEARS])
        .battlefield(P1, &[BRIAR_PATCH])
        .build();
    let giant = on(&s, P0, &HILL_GIANT);
    let bears = on(&s, P0, &GRIZZLY_BEARS);
    let s = attack(&s, P0, &[giant, bears], P1);
    assert_eq!(s.stack.len(), 2);
    let s = resolve_stack(&s);
    assert_eq!(pt(&s, giant), (2, 3));
    assert_eq!(pt(&s, bears), (1, 2));
}

#[test]
fn caustic_wasps_may_destroy_the_damaged_players_artifact() {
    for accept in [false, true] {
        let s = Scenario::new()
            .battlefield(P0, &[CAUSTIC_WASPS, ORNITHOPTER])
            .battlefield(P1, &[ORNITHOPTER])
            .build();
        let wasps = on(&s, P0, &CAUSTIC_WASPS);
        let mine = on(&s, P0, &ORNITHOPTER);
        let theirs = on(&s, P1, &ORNITHOPTER);
        let s = to_declare_attackers(&s);
        let s = attack(&s, P0, &[wasps], P1);
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::TriggerTargets { .. }))
        });
        // Only the damaged player's artifact can be targeted.
        let target = |t| GameAction::ChooseTargets {
            player: P0,
            targets: vec![Target::Object(t)],
        };
        assert!(apply(&s, target(mine), &ApplyFlags::NONE).is_err());
        let s = choose_targets(&s, P0, vec![Target::Object(theirs)]);
        let s = resolve_top(&s);
        let s = option(&s, P0, usize::from(accept));
        assert_eq!(s.find_on_battlefield(P1, &ORNITHOPTER).is_none(), accept);
        assert!(s.find_on_battlefield(P0, &ORNITHOPTER).is_some());
    }
}

#[test]
fn dawnstrider_prevents_all_combat_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P1, &[DAWNSTRIDER])
        .hand(P1, &[FOREST])
        .mana(P1, ManaType::Green, 1)
        .step(Step::DeclareAttackers)
        .build();
    let giant = on(&s, P0, &HILL_GIANT);
    let strider = on(&s, P1, &DAWNSTRIDER);
    let card = s.find_in_hand(P1, &FOREST).unwrap();
    let s = attack(&s, P0, &[giant], P1);
    let s = act(&s, GameAction::pass(P0));
    let i = ability_index(&s, strider, "Prevent all combat damage");
    let s = activate(&s, P1, strider, i, vec![], discarding(card)).unwrap();
    let s = resolve_stack(&s);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.players[1].life, 20);
}

#[test]
fn deadly_insect_has_shroud() {
    let s = Scenario::new()
        .battlefield(P0, &[DEADLY_INSECT])
        .hand(P0, &[INVIGORATE])
        .mana(P0, ManaType::Green, 3)
        .build();
    let insect = on(&s, P0, &DEADLY_INSECT);
    assert_eq!(pt(&s, insect), (6, 1));
    let target = vec![Target::Object(insect)];
    assert!(try_cast(&s, P0, &INVIGORATE, target, Payment::from_pool()).is_err());
}

#[test]
fn deepwood_drummer_pumps_by_discarding() {
    let s = Scenario::new()
        .battlefield(P0, &[DEEPWOOD_DRUMMER, GRIZZLY_BEARS])
        .hand(P0, &[FOREST])
        .mana(P0, ManaType::Green, 1)
        .build();
    let drummer = on(&s, P0, &DEEPWOOD_DRUMMER);
    let bears = on(&s, P0, &GRIZZLY_BEARS);
    let card = s.find_in_hand(P0, &FOREST).unwrap();
    let i = ability_index(&s, drummer, "+2/+2");
    let target = vec![Target::Object(bears)];
    let no_discard = activate(&s, P0, drummer, i, target.clone(), Payment::from_pool());
    assert!(no_discard.is_err());
    let s = activate(&s, P0, drummer, i, target, discarding(card)).unwrap();
    let s = resolve_stack(&s);
    assert_eq!(pt(&s, bears), (4, 4));
}

#[test]
fn deepwood_elder_turns_exactly_x_lands_into_forests() {
    let s = Scenario::new()
        .battlefield(P0, &[DEEPWOOD_ELDER])
        .battlefield(P1, &[SWAMP, ISLAND, MOUNTAIN])
        .hand(P0, &[PLAINS])
        .mana(P0, ManaType::Green, 4)
        .unknown_library(P1, 3)
        .build();
    let elder = on(&s, P0, &DEEPWOOD_ELDER);
    let swamp = on(&s, P1, &SWAMP);
    let island = on(&s, P1, &ISLAND);
    let mountain = on(&s, P1, &MOUNTAIN);
    let card = s.find_in_hand(P0, &PLAINS).unwrap();
    let i = ability_index(&s, elder, "become Forests");
    let too_few = activate_x(
        &s,
        P0,
        elder,
        i,
        vec![Target::Object(swamp)],
        discarding(card),
        2,
    );
    assert!(too_few.is_err());
    let targets = vec![Target::Object(swamp), Target::Object(island)];
    let s = activate_x(&s, P0, elder, i, targets, discarding(card), 2).unwrap();
    let s = resolve_stack(&s);
    let types = |s: &GameState, id| s.characteristics(id).unwrap().subtypes.clone();
    assert_eq!(types(&s, swamp), ["Forest"]);
    assert_eq!(types(&s, island), ["Forest"]);
    assert_eq!(types(&s, mountain), ["Mountain"]);
    let s = advance_until(&s, |s| s.turn.number == 2);
    assert_eq!(types(&s, swamp), ["Swamp"]);
}

fn blocked_by_two(card: OracleId) -> (GameState, ObjectId) {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, std::slice::from_ref(&card))
        .battlefield(P1, &[GRIZZLY_BEARS, BEAR_CUB])
        .build();
    let attacker = on(&s, P0, &card);
    let blockers = [on(&s, P1, &GRIZZLY_BEARS), on(&s, P1, &BEAR_CUB)];
    let s = attack(&s, P0, &[attacker], P1);
    let s = to_declare_blockers(&s);
    let s =
        try_declare_blocks(&s, P1, &[(blockers[0], attacker), (blockers[1], attacker)]).unwrap();
    (s, attacker)
}

#[test]
fn deepwood_tantiv_gains_two_once_when_blocked() {
    let (s, _) = blocked_by_two(DEEPWOOD_TANTIV);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(s.players[0].life, 22);
}

#[test]
fn deepwood_wolverine_grows_once_when_blocked() {
    let (s, wolverine) = blocked_by_two(DEEPWOOD_WOLVERINE);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(pt(&s, wolverine), (3, 1));
}

#[test]
fn ferocity_may_put_a_counter_on_a_blocker_or_blocked_creature() {
    for (enchanted_blocks, accept) in [(false, true), (false, false), (true, true)] {
        let mine = if enchanted_blocks { P1 } else { P0 };
        let host = if enchanted_blocks {
            GRIZZLY_BEARS
        } else {
            HILL_GIANT
        };
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[HILL_GIANT])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .attached(mine, &FEROCITY, mine, &host)
            .build();
        let giant = on(&s, P0, &HILL_GIANT);
        let bears = on(&s, P1, &GRIZZLY_BEARS);
        let s = attack(&s, P0, &[giant], P1);
        let s = to_declare_blockers(&s);
        let s = block(&s, P1, bears, giant);
        let s = resolve_top(&s);
        let s = option(&s, mine, usize::from(accept));
        let (who, base) = if enchanted_blocks {
            (bears, (2, 2))
        } else {
            (giant, (3, 3))
        };
        let grown = i32::from(accept);
        assert_eq!(pt(&s, who), (base.0 + grown, base.1 + grown));
    }
}

#[test]
fn foster_reveals_to_the_next_creature_if_paid() {
    for paid in [true, false] {
        let s = Scenario::new()
            .battlefield(P0, &[FOSTER, GRIZZLY_BEARS])
            .hand(P0, &[LIGHTNING_BOLT])
            .library(P0, &[FOREST, SWAMP, HILL_GIANT, PLAINS])
            .mana(P0, ManaType::Red, 1)
            .mana(P0, ManaType::Colorless, 1)
            .build();
        let bears = on(&s, P0, &GRIZZLY_BEARS);
        let s = cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        );
        let s = resolve_top(&s);
        let s = resolve_top(&s);
        let s = pay(&s, P0, paid.then(Payment::from_pool));
        assert_eq!(s.find_in_hand(P0, &HILL_GIANT).is_some(), paid);
        assert_eq!(s.find_in_graveyard(P0, &FOREST).is_some(), paid);
        assert_eq!(s.find_in_graveyard(P0, &SWAMP).is_some(), paid);
        assert_eq!(s.player(P0).library.len(), if paid { 1 } else { 4 });
    }
}

#[test]
fn giant_caterpillar_leaves_a_butterfly_at_the_next_end_step() {
    let s = Scenario::new()
        .battlefield(P0, &[GIANT_CATERPILLAR])
        .mana(P0, ManaType::Green, 1)
        .build();
    let caterpillar = on(&s, P0, &GIANT_CATERPILLAR);
    let i = ability_index(&s, caterpillar, "Butterfly");
    let s = activate(&s, P0, caterpillar, i, vec![], Payment::from_pool()).unwrap();
    let s = resolve_stack(&s);
    assert!(s.find_in_graveyard(P0, &GIANT_CATERPILLAR).is_some());
    assert!(s.battlefield.is_empty(), "not yet");
    let s = advance_until(&s, |s| !s.stack.is_empty());
    assert_eq!(s.turn.step, Step::End);
    let s = resolve_stack(&s);
    let token = s.battlefield[0];
    let c = s.characteristics(token).unwrap();
    assert_eq!(c.name, "Butterfly");
    assert_eq!(c.subtypes, ["Insect"]);
    assert_eq!(pt(&s, token), (1, 1));
    assert!(s.has_keyword(token, Keyword::Flying));
}

#[test]
fn howling_wolf_fetches_up_to_three_more() {
    let s = Scenario::new()
        .hand(P0, &[HOWLING_WOLF])
        .library(P0, &[HOWLING_WOLF, FOREST, HOWLING_WOLF])
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = cast(&s, P0, &HOWLING_WOLF, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    let wolves: Vec<ObjectId> = s
        .player(P0)
        .library
        .iter()
        .copied()
        .filter(|id| {
            s.object(*id)
                .is_some_and(|o| o.card.oracle_id == Some(HOWLING_WOLF))
        })
        .collect();
    let s = choose(&s, P0, wolves);
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.player(P0).library.len(), 1);
}

#[test]
fn invigorate_may_give_the_opponent_life_with_a_forest() {
    let go = |land: OracleId| {
        let s = Scenario::new()
            .battlefield(P0, &[land, GRIZZLY_BEARS])
            .hand(P0, &[INVIGORATE])
            .build();
        let bears = on(&s, P0, &GRIZZLY_BEARS);
        let pay = Payment {
            alternative: Some(AlternativeCost::Printed),
            ..Payment::from_pool()
        };
        try_cast(&s, P0, &INVIGORATE, vec![Target::Object(bears)], pay).map(|s| {
            assert_eq!(s.players[1].life, 23, "a cost, paid at once");
            let s = resolve_stack(&s);
            assert_eq!(pt(&s, bears), (6, 6));
        })
    };
    assert!(go(FOREST).is_ok());
    assert!(go(SWAMP).is_err());
}

#[test]
fn lumbering_satyr_gives_everyone_forestwalk() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[LUMBERING_SATYR, FOREST])
        .build();
    let bears = on(&s, P0, &GRIZZLY_BEARS);
    let satyr = on(&s, P1, &LUMBERING_SATYR);
    assert!(s.has_keyword(satyr, Keyword::Forestwalk));
    let s = attack(&s, P0, &[bears], P1);
    let s = to_declare_blockers(&s);
    assert!(try_declare_blocks(&s, P1, &[(satyr, bears)]).is_err());
}

#[test]
fn megatherium_costs_one_per_card_in_hand_to_keep() {
    for paid in [true, false] {
        let s = Scenario::new()
            .hand(P0, &[MEGATHERIUM, FOREST, SWAMP])
            .mana(P0, ManaType::Green, 5)
            .build();
        let s = cast(&s, P0, &MEGATHERIUM, vec![], Payment::from_pool());
        let s = resolve_top(&s);
        let s = resolve_top(&s);
        let s = pay(&s, P0, paid.then(Payment::from_pool));
        assert_eq!(s.find_on_battlefield(P0, &MEGATHERIUM).is_some(), paid);
        let left = s.player(P0).mana_pool.total();
        assert_eq!(left, if paid { 0 } else { 2 });
    }
}

fn pool() -> Payment {
    Payment::from_pool()
}

fn tokens(s: &GameState, p: PlayerId, subtype: &str) -> usize {
    s.battlefield
        .iter()
        .filter(|&&id| {
            s.object(id).unwrap().controller == p
                && s.characteristics(id).unwrap().has_subtype(subtype)
        })
        .count()
}

fn activated(
    s: &GameState,
    p: PlayerId,
    source: ObjectId,
    fragment: &str,
    targets: Vec<Target>,
    payment: Payment,
) -> Result<GameState, InvalidAction> {
    let i = ability_index(s, source, fragment);
    activate(s, p, source, i, targets, payment).map(|s| resolve_stack(&s))
}

/// `attacker` attacks P1 and `blocker` blocks it; the triggers are resolved.
fn blocked_attack(s: &GameState, attacker: ObjectId, blocker: ObjectId) -> GameState {
    let s = to_declare_attackers(s);
    let s = attack(&s, P0, &[attacker], P1);
    let s = to_declare_blockers(&s);
    resolve_stack(&block(&s, P1, blocker, attacker))
}

#[test]
fn pangosaur_returns_when_any_player_plays_a_land() {
    for p in [P0, P1] {
        let s = Scenario::new()
            .active_player(p)
            .battlefield(P0, &[PANGOSAUR])
            .hand(p, &[FOREST])
            .build();
        let s = resolve_stack(&play_land(&s, p, &FOREST));
        assert!(s.find_on_battlefield(P0, &PANGOSAUR).is_none());
        assert!(s.find_in_hand(P0, &PANGOSAUR).is_some());
    }
}

#[test]
fn rushwood_elemental_may_grow_at_its_controllers_upkeep() {
    for (answer, counters) in [(1, 1), (0, 0)] {
        let s = Scenario::new()
            .turn(2)
            .active_player(P1)
            .step(Step::End)
            .battlefield(P0, &[RUSHWOOD_ELEMENTAL])
            .unknown_library(P0, 3)
            .unknown_library(P1, 3)
            .build();
        let e = on(&s, P0, &RUSHWOOD_ELEMENTAL);
        let s = advance_until(&s, |s| s.turn.step == Step::Upkeep && !s.stack.is_empty());
        let s = option(&resolve_top(&s), P0, answer);
        assert_eq!(s.power(e), Some(4 + counters));
    }
}

#[test]
fn rushwood_herbalist_regenerates_any_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[RUSHWOOD_HERBALIST])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[FOREST, LIGHTNING_BOLT])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let herbalist = on(&s, P0, &RUSHWOOD_HERBALIST);
    let bears = on(&s, P1, &GRIZZLY_BEARS);
    let card = s.find_in_hand(P0, &FOREST).unwrap();
    let s = activated(
        &s,
        P0,
        herbalist,
        "Regenerate",
        vec![Target::Object(bears)],
        discarding(card),
    )
    .unwrap();
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    let s = resolve_stack(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        pool(),
    ));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

#[test]
fn rushwood_legate_is_free_only_with_island_and_forest() {
    let free = Payment {
        alternative: Some(AlternativeCost::Printed),
        ..Payment::default()
    };
    let go = |theirs: &[OracleId], mine: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, mine)
            .battlefield(P1, theirs)
            .hand(P0, &[RUSHWOOD_LEGATE])
            .build();
        try_cast(&s, P0, &RUSHWOOD_LEGATE, vec![], free.clone()).is_ok()
    };
    assert!(go(&[ISLAND], &[FOREST]));
    assert!(!go(&[ISLAND], &[]));
    assert!(!go(&[FOREST], &[FOREST]));
    assert!(!go(&[], &[FOREST, ISLAND]));
}

#[test]
fn saber_ants_may_make_an_insect_per_damage() {
    for (answer, made) in [(1, 3), (0, 0)] {
        let s = Scenario::new()
            .battlefield(P0, &[SABER_ANTS])
            .hand(P0, &[LIGHTNING_BOLT])
            .mana(P0, ManaType::Red, 1)
            .build();
        let ants = on(&s, P0, &SABER_ANTS);
        let s = cast(&s, P0, &LIGHTNING_BOLT, vec![Target::Object(ants)], pool());
        let s = resolve_top(&s);
        let s = option(&resolve_top(&s), P0, answer);
        // The Ants are dead (3 damage), so every Insect left is a token.
        assert_eq!(tokens(&s, P0, "Insect"), made);
    }
}

#[test]
fn sacred_prey_gains_one_life_when_blocked() {
    let s = Scenario::new()
        .battlefield(P0, &[SACRED_PREY])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let s = blocked_attack(&s, on(&s, P0, &SACRED_PREY), on(&s, P1, &GRIZZLY_BEARS));
    assert_eq!(s.player(P0).life, 21);
}

#[test]
fn snorting_gahr_grows_when_blocked() {
    let s = Scenario::new()
        .battlefield(P0, &[SNORTING_GAHR])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let gahr = on(&s, P0, &SNORTING_GAHR);
    let s = blocked_attack(&s, gahr, on(&s, P1, &GRIZZLY_BEARS));
    assert_eq!(s.power(gahr), Some(5));
    assert_eq!(s.toughness(gahr), Some(5));
}

#[test]
fn silverglade_elemental_may_put_a_forest_onto_the_battlefield() {
    for answer in [1, 0] {
        let s = Scenario::new()
            .hand(P0, &[SILVERGLADE_ELEMENTAL])
            .library(P0, &[GRIZZLY_BEARS, FOREST])
            .mana(P0, ManaType::Green, 5)
            .build();
        let s = cast(&s, P0, &SILVERGLADE_ELEMENTAL, vec![], pool());
        let s = resolve_top(&s);
        let s = option(&resolve_top(&s), P0, answer);
        if answer == 1 {
            let forest = find_in_library(&s, P0, &FOREST).unwrap();
            // The search may find nothing.
            let none = choose(&s, P0, vec![]);
            assert!(none.find_on_battlefield(P0, &FOREST).is_none());
            let s = choose(&s, P0, vec![forest]);
            assert!(s.find_on_battlefield(P0, &FOREST).is_some());
        } else {
            assert!(s.pending.is_none());
            assert!(s.find_on_battlefield(P0, &FOREST).is_none());
        }
    }
}

#[test]
fn silverglade_pathfinder_fetches_a_tapped_basic_land() {
    let s = Scenario::new()
        .battlefield(P0, &[SILVERGLADE_PATHFINDER])
        .hand(P0, &[GRIZZLY_BEARS])
        .library(P0, &[HILL_GIANT, ISLAND])
        .mana(P0, ManaType::Green, 2)
        .build();
    let finder = on(&s, P0, &SILVERGLADE_PATHFINDER);
    let card = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let s = activated(&s, P0, finder, "basic land", vec![], discarding(card)).unwrap();
    let island = find_in_library(&s, P0, &ISLAND).unwrap();
    let s = choose(&s, P0, vec![island]);
    assert!(s.object(on(&s, P0, &ISLAND)).unwrap().tapped);
}

#[test]
fn snake_pit_answers_an_opponents_blue_or_black_spell() {
    for (spell, mana, snakes) in [
        (DARK_RITUAL, ManaType::Black, 1),
        (OPT, ManaType::Blue, 1),
        (GIANT_GROWTH, ManaType::Green, 0),
    ] {
        let s = Scenario::new()
            .active_player(P1)
            .battlefield(P0, &[SNAKE_PIT])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .hand(P1, std::slice::from_ref(&spell))
            .unknown_library(P1, 3)
            .mana(P1, mana, 1)
            .build();
        let targets = if spell == GIANT_GROWTH {
            vec![Target::Object(on(&s, P1, &GRIZZLY_BEARS))]
        } else {
            vec![]
        };
        let s = cast(&s, P1, &spell, targets, pool());
        let s = if snakes == 1 {
            option(&resolve_top(&s), P0, 1)
        } else {
            assert_eq!(s.stack.len(), 1);
            s
        };
        assert_eq!(tokens(&s, P0, "Snake"), snakes);
    }
}

#[test]
fn snake_pit_ignores_its_controllers_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[SNAKE_PIT])
        .hand(P0, &[DARK_RITUAL])
        .mana(P0, ManaType::Black, 1)
        .build();
    let s = cast(&s, P0, &DARK_RITUAL, vec![], pool());
    assert_eq!(s.stack.len(), 1);
}

#[test]
fn spidersilk_armor_toughens_and_gives_reach() {
    let s = Scenario::new()
        .battlefield(P0, &[SPIDERSILK_ARMOR, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let bears = on(&s, P0, &GRIZZLY_BEARS);
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(2), Some(3)));
    assert!(s.has_keyword(bears, Keyword::Reach));
    assert_eq!(s.toughness(on(&s, P1, &HILL_GIANT)), Some(3));
}

#[test]
fn spontaneous_generation_counts_the_rest_of_the_hand() {
    let s = Scenario::new()
        .hand(P0, &[SPONTANEOUS_GENERATION, FOREST, ISLAND])
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = resolve_stack(&cast(&s, P0, &SPONTANEOUS_GENERATION, vec![], pool()));
    assert_eq!(tokens(&s, P0, "Saproling"), 2);
}

#[test]
fn squallmonger_is_anyones_to_activate() {
    let s = Scenario::new()
        .battlefield(P0, &[SQUALLMONGER, ORNITHOPTER, GRIZZLY_BEARS])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P1, ManaType::Green, 2)
        .active_player(P1)
        .build();
    let monger = on(&s, P0, &SQUALLMONGER);
    let angel = on(&s, P1, &SERRA_ANGEL);
    let s = activated(&s, P1, monger, "deals 1 damage", vec![], pool()).unwrap();
    assert_eq!(s.player(P0).life, 19);
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.object(angel).unwrap().damage, 1);
    assert_eq!(s.object(on(&s, P0, &ORNITHOPTER)).unwrap().damage, 1);
    assert_eq!(s.object(on(&s, P0, &GRIZZLY_BEARS)).unwrap().damage, 0);
    assert_eq!(s.object(monger).unwrap().damage, 0);
}

#[test]
fn stamina_gives_vigilance_and_can_be_sacrificed_to_regenerate() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &STAMINA, P0, &GRIZZLY_BEARS)
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = on(&s, P0, &GRIZZLY_BEARS);
    assert!(s.has_keyword(bears, Keyword::Vigilance));
    let aura = on(&s, P0, &STAMINA);
    let s = activated(&s, P0, aura, "Regenerate", vec![], pool()).unwrap();
    assert!(s.find_in_graveyard(P0, &STAMINA).is_some());
    let s = resolve_stack(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        pool(),
    ));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

#[test]
fn sustenance_sacrifices_a_land_for_a_boost() {
    let s = Scenario::new()
        .battlefield(P0, &[SUSTENANCE, FOREST, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let sustenance = on(&s, P0, &SUSTENANCE);
    let bears = on(&s, P0, &GRIZZLY_BEARS);
    let sacrificing = |id| Payment {
        additional: vec![AdditionalCost::Sacrifice(id)],
        ..Payment::from_pool()
    };
    let target = vec![Target::Object(bears)];
    assert!(
        activated(
            &s,
            P0,
            sustenance,
            "Target creature",
            target.clone(),
            sacrificing(bears)
        )
        .is_err()
    );
    let forest = on(&s, P0, &FOREST);
    let s = activated(
        &s,
        P0,
        sustenance,
        "Target creature",
        target,
        sacrificing(forest),
    )
    .unwrap();
    assert_eq!(s.power(bears), Some(3));
    assert_eq!(s.toughness(bears), Some(3));
}

#[test]
fn tiger_claws_has_flash_and_grants_trample() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[TIGER_CLAWS])
        .mana(P0, ManaType::Green, 3)
        .unknown_library(P1, 3)
        .build();
    let bears = on(&s, P0, &GRIZZLY_BEARS);
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_stack(&cast(
        &s,
        P0,
        &TIGER_CLAWS,
        vec![Target::Object(bears)],
        pool(),
    ));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(3), Some(3)));
    assert!(s.has_keyword(bears, Keyword::Trample));
}

#[test]
fn venomous_dragonfly_destroys_its_blocker_at_end_of_combat() {
    let s = Scenario::new()
        .battlefield(P0, &[VENOMOUS_DRAGONFLY])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let s = blocked_attack(
        &s,
        on(&s, P0, &VENOMOUS_DRAGONFLY),
        on(&s, P1, &SERRA_ANGEL),
    );
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
}

#[test]
fn venomous_dragonfly_destroys_what_it_blocks() {
    let s = Scenario::new()
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P1, &[VENOMOUS_DRAGONFLY])
        .build();
    let s = blocked_attack(&s, on(&s, P0, &HILL_GIANT), on(&s, P1, &VENOMOUS_DRAGONFLY));
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert!(s.find_in_graveyard(P0, &HILL_GIANT).is_some());
}

#[test]
fn vine_dryad_can_exile_a_green_card_instead_of_mana() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P0, &[VINE_DRYAD, LIGHTNING_BOLT, GRIZZLY_BEARS])
        .unknown_library(P1, 3)
        .build();
    let s = act(&s, GameAction::pass(P1));
    let exiling = |card| Payment {
        alternative: Some(AlternativeCost::Printed),
        additional: vec![AdditionalCost::Exile(card)],
        ..Payment::default()
    };
    let bolt = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    assert!(try_cast(&s, P0, &VINE_DRYAD, vec![], exiling(bolt)).is_err());
    let s = resolve_stack(&cast(&s, P0, &VINE_DRYAD, vec![], exiling(bears)));
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_none());
    let dryad = on(&s, P0, &VINE_DRYAD);
    assert!(s.has_keyword(dryad, Keyword::Forestwalk));
}

/// A creature with `card` attached attacks; with its trigger on the stack,
/// Crown of the Ages or Brass Squire moves the card to another creature, then
/// the trigger resolves: the state, the attacker and the other creature.
fn attacks_then_moved(card: &OracleId, equipment: bool) -> (GameState, ObjectId, ObjectId) {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS, CROWN_OF_THE_AGES, BRASS_SQUIRE])
        .battlefield(P0, &[FOREST; 4])
        .battlefield(P0, &[SAVANNAH_LIONS])
        .battlefield(P1, &[SERRA_ANGEL])
        .attached(P0, card, P0, &GRIZZLY_BEARS)
        .build();
    let bears = on(&s, P0, &GRIZZLY_BEARS);
    let other = if equipment {
        on(&s, P0, &SAVANNAH_LIONS)
    } else {
        on(&s, P1, &SERRA_ANGEL)
    };
    let s = attack(&s, P0, &[bears], P1);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&moved_to(&s, card, other));
    (s, bears, other)
}

fn moved_to(s: &GameState, card: &OracleId, to: ObjectId) -> GameState {
    let it = on(s, P0, card);
    let s = if s.object(it).unwrap().card.has_subtype("Equipment") {
        let squire = on(s, P0, &BRASS_SQUIRE);
        let i = ability_index(s, squire, "Attach target Equipment");
        let targets = vec![Target::Object(it), Target::Object(to)];
        resolve_top(&activate(s, P0, squire, i, targets, Payment::default()).unwrap())
    } else {
        let crown = on(s, P0, &CROWN_OF_THE_AGES);
        let i = ability_index(s, crown, "Attach target Aura");
        let cost = mmq_lands(s, P0, &FOREST, 4);
        let s = activate(s, P0, crown, i, vec![Target::Object(it)], cost).unwrap();
        let s = resolve_top(&s);
        // With one other creature it isn't asked.
        if s.pending.is_some() {
            choose(&s, P0, vec![to])
        } else {
            s
        }
    };
    assert_eq!(s.object(it).unwrap().attached_to, Some(to));
    s
}

/// Rule 608.2k: "it" in "whenever enchanted creature blocks or becomes
/// blocked, ... it" is the creature that did, wherever the Aura is by then.
#[test]
fn ferocity_moved_in_response_still_grows_the_blocked_creature() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[HILL_GIANT, CROWN_OF_THE_AGES])
        .battlefield(P0, &[FOREST; 4])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .attached(P0, &FEROCITY, P0, &HILL_GIANT)
        .build();
    let (giant, bears) = (on(&s, P0, &HILL_GIANT), on(&s, P1, &GRIZZLY_BEARS));
    let s = to_declare_blockers(&attack(&s, P0, &[giant], P1));
    let s = moved_to(&block(&s, P1, bears, giant), &FEROCITY, bears);
    let s = option(&resolve_top(&s), P0, 1);
    assert_eq!((mmq_counters(&s, giant), mmq_counters(&s, bears)), (1, 0));
}

/// The same for the attack triggers of older Auras and Equipment.
#[test]
fn attack_triggers_mean_the_attacker_after_the_aura_or_equipment_moves() {
    for (card, lost) in [
        (SINISTER_POSSESSION, 2),
        (NETTLING_CURSE, 3),
        (CONTAMINATED_BOND, 3),
    ] {
        let (s, _, _) = attacks_then_moved(&card, false);
        assert_eq!((s.player(P0).life, s.player(P1).life), (20 - lost, 20));
    }
    let (s, bears, lions) = attacks_then_moved(&ARMORY_OF_IROAS, true);
    assert_eq!((mmq_counters(&s, bears), mmq_counters(&s, lions)), (1, 0));
    let (s, bears, _) = attacks_then_moved(&SLAB_HAMMER, true);
    let s = option(&s, P0, 1);
    let s = choose(&s, P0, vec![on(&s, P0, &FOREST)]);
    assert_eq!(pt(&s, bears), (4, 4));
    let (s, _, _) = attacks_then_moved(&MIRROR_MOCKERY, false);
    let s = option(&s, P0, 1);
    let copy = s.permanents().find(|o| o.card.is_token).unwrap();
    assert_eq!(copy.card.name, "Grizzly Bears");
    // The attacker can't be blocked, though the 4/4 Angel has the Aura.
    let (s, bears, _) = attacks_then_moved(&WRIT_OF_PASSAGE, false);
    let angel = on(&s, P1, &SERRA_ANGEL);
    let s = to_declare_blockers(&s);
    assert!(try_declare_blocks(&s, P1, &[(angel, bears)]).is_err());
}

/// ... and for "when enchanted creature is dealt damage".
#[test]
fn damage_triggers_mean_the_damaged_creature_after_the_aura_moves() {
    for card in [
        MIRE_BLIGHT,
        FROZEN_SOLID,
        CRACKED_SKULL,
        SPOROGENIC_INFECTION,
        SPITEFUL_SHADOWS,
    ] {
        let s = Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS, CROWN_OF_THE_AGES])
            .battlefield(P0, &[FOREST; 4])
            .battlefield(P1, &[SERRA_ANGEL])
            .attached(P0, &card, P1, &SERRA_ANGEL)
            .hand(P0, &[LIGHTNING_BOLT])
            .mana(P0, ManaType::Red, 1)
            .build();
        let (bears, angel) = (on(&s, P0, &GRIZZLY_BEARS), on(&s, P1, &SERRA_ANGEL));
        let s = play(&s, &LIGHTNING_BOLT, vec![Target::Object(angel)]);
        assert_eq!(s.stack.len(), 1);
        let s = resolve_top(&moved_to(&s, &card, bears));
        assert!(s.object(bears).is_some());
        if card == SPITEFUL_SHADOWS {
            assert_eq!((s.player(P0).life, s.player(P1).life), (20, 17));
        } else {
            assert!(s.object(angel).is_none());
        }
    }
}

/// Super-Soldier Serum: "it" after any number of targets.
#[test]
fn super_soldier_serum_moved_in_response_still_equips_the_attacker() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT, CROWN_OF_THE_AGES])
        .battlefield(P0, &[FOREST; 4])
        .battlefield(P0, &[BASILISK_COLLAR, ADVENTURING_GEAR])
        .attached(P0, &SUPER_SOLDIER_SERUM, P0, &GRIZZLY_BEARS)
        .build();
    let (bears, giant) = (on(&s, P0, &GRIZZLY_BEARS), on(&s, P0, &HILL_GIANT));
    let gear = [on(&s, P0, &BASILISK_COLLAR), on(&s, P0, &ADVENTURING_GEAR)];
    let s = attack(&s, P0, &[bears], P1);
    for n in 0..=2 {
        let targets = gear[..n].iter().map(|id| Target::Object(*id)).collect();
        let s = choose_targets(&s, P0, targets);
        let s = resolve_top(&moved_to(&s, &SUPER_SOLDIER_SERUM, giant));
        for (i, id) in gear.iter().enumerate() {
            let on = (i < n).then_some(bears);
            assert_eq!(s.object(*id).unwrap().attached_to, on);
        }
    }
}

/// Clear the Land: a land that can't enter isn't "the rest", so it stays in
/// its library.
#[test]
fn clear_the_land_leaves_a_land_that_cannot_enter() {
    let s = rich(Scenario::new(), P0)
        .battlefield(P0, &[GRAFDIGGERS_CAGE])
        .library(P0, &[DRYAD_ARBOR, FOREST, HILL_GIANT])
        .hand(P0, &[CLEAR_THE_LAND])
        .build();
    let s = play(&s, &CLEAR_THE_LAND, vec![]);
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
    let left: Vec<_> = s.player(P0).library.iter().collect();
    assert_eq!(left.len(), 1);
    assert_eq!(s.object(*left[0]).unwrap().card.name, "Dryad Arbor");
    assert_eq!(exiled_owned_by(&s, P0).len(), 1);
}

/// Pangosaur dead before its trigger resolves stays in the graveyard (400.7).
#[test]
fn pangosaur_killed_in_response_stays_dead() {
    let s = rich(Scenario::new(), P0)
        .battlefield(P0, &[PANGOSAUR])
        .hand(P0, &[FOREST, MURDER])
        .build();
    let pangosaur = on(&s, P0, &PANGOSAUR);
    let s = play_land(&s, P0, &FOREST);
    let s = play(&s, &MURDER, vec![Target::Object(pangosaur)]);
    let s = resolve_stack(&s);
    assert!(s.find_in_graveyard(P0, &PANGOSAUR).is_some());
}

/// Megatherium: with no cards in hand there's nothing to pay.
#[test]
fn megatherium_with_an_empty_hand_can_stay() {
    let s = rich(Scenario::new(), P0).hand(P0, &[MEGATHERIUM]).build();
    let s = resolve_top(&play(&s, &MEGATHERIUM, vec![]));
    let s = if s.pending.is_some() {
        pay(&s, P0, Some(Payment::default()))
    } else {
        s
    };
    assert!(s.find_on_battlefield(P0, &MEGATHERIUM).is_some());
}

/// Foster: with no creature card left, the whole library goes to the
/// graveyard.
#[test]
fn foster_without_a_creature_card_mills_everything() {
    let s = rich(Scenario::new(), P0)
        .battlefield(P0, &[FOSTER, GRIZZLY_BEARS])
        .library(P0, &[FOREST, SWAMP])
        .hand(P0, &[MURDER])
        .build();
    let bears = on(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&play(&s, &MURDER, vec![Target::Object(bears)]));
    let s = pay(&s, P0, Some(Payment::from_pool()));
    assert!(s.player(P0).library.is_empty() && s.player(P0).hand.is_empty());
    assert_eq!(s.player(P0).graveyard.len(), 4);
}

/// Food Chain: a token's mana value is the copied card's (as it last existed).
#[test]
fn food_chain_counts_a_token_copys_mana_value() {
    let s = rich(Scenario::new(), P0)
        .battlefield(P0, &[FOOD_CHAIN, DUAL_NATURE])
        .hand(P0, &[HILL_GIANT])
        .build();
    let s = resolve_stack(&play(&s, &HILL_GIANT, vec![]));
    let token = s.permanents().find(|o| o.card.is_token).unwrap().id;
    let chain = on(&s, P0, &FOOD_CHAIN);
    let before = s.player(P0).mana_pool.get(ManaType::Green);
    let payment = Payment {
        additional: vec![AdditionalCost::Exile(token)],
        ..Payment::default()
    };
    let s = activate_for_mana(&s, P0, chain, 0, payment, ManaType::Green).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), before + 5);
}
