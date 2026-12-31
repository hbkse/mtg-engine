//! Behaviour tests for the multicolour cards of Commander 2016 (C16): each
//! test puts the card in a position and checks it does what its oracle text
//! says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

fn counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn life(s: &GameState) -> (i32, i32) {
    (s.player(P0).life, s.player(P1).life)
}

fn hand(s: &GameState, player: PlayerId) -> usize {
    s.player(player).hand.len()
}

/// The position in the step named, on this turn, its triggers on the stack.
fn at_step(s: &GameState, step: Step) -> GameState {
    let turn = s.turn.number;
    advance_until(s, |s| {
        assert_eq!(s.turn.number, turn);
        s.turn.step == step && s.priority.is_some()
    })
}

/// "Draw cards equal to the number of cards in your hand", the spell itself
/// not counted, then as many discarded.
#[test]
fn ancient_excavation_draws_and_discards_a_hand() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[ANCIENT_EXCAVATION, SHOCK, FOREST])
        .unknown_library(P0, 5)
        .build();
    let old = [SHOCK, FOREST].map(|c| s.find_in_hand(P0, &c).unwrap());
    let s = play(&s, P0, &ANCIENT_EXCAVATION, vec![]);
    assert_eq!(hand(&s, P0), 4);
    let s = choose(&s, P0, old.to_vec());
    assert_eq!((hand(&s, P0), s.player(P0).graveyard.len()), (2, 3));
}

#[test]
fn ancient_excavation_cycles_for_a_basic_land() {
    let s = Scenario::new()
        .hand(P0, &[ANCIENT_EXCAVATION])
        .library(P0, &[SHOCK, ISLAND])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_top(&cycle(&s, P0, &ANCIENT_EXCAVATION));
    let island = find_in_library(&s, P0, &ISLAND).unwrap();
    let s = choose(&s, P0, vec![island]);
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
}

/// Artifacts and enchantments, in any mix, up to two.
#[test]
fn sylvan_reclamation_exiles_up_to_two() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[SYLVAN_RECLAMATION])
        .battlefield(P1, &[SOL_RING, GLORIOUS_ANTHEM, HILL_GIANT, BONESPLITTER])
        .build();
    let on = |c: &OracleId| Target::Object(bf(&s, P1, c));
    let with =
        |targets: Vec<Target>| try_cast(&s, P0, &SYLVAN_RECLAMATION, targets, Payment::from_pool());
    let left = |s: Result<GameState, InvalidAction>| resolve_top(&s.unwrap()).permanents().count();
    assert_eq!(left(with(vec![on(&SOL_RING), on(&GLORIOUS_ANTHEM)])), 2);
    assert_eq!(left(with(vec![])), 4);
    assert!(with(vec![on(&HILL_GIANT)]).is_err());
    let three = vec![on(&SOL_RING), on(&GLORIOUS_ANTHEM), on(&BONESPLITTER)];
    assert!(with(three).is_err());
}

/// The chosen artifact card may be cast this turn, for its cost, and only
/// that one.
#[test]
fn silas_renn_casts_an_artifact_from_the_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[SILAS_RENN_SEEKER_ADEPT, FOREST, FOREST])
        .graveyard(P0, &[BONESPLITTER, SOL_RING, HILL_GIANT])
        .graveyard(P1, &[ORNITHOPTER])
        .unknown_library(P1, 3)
        .build();
    let grave = |p, c: &OracleId| s.find_in_graveyard(p, c).unwrap();
    let (splitter, ring) = (grave(P0, &BONESPLITTER), grave(P0, &SOL_RING));
    let silas = bf(&s, P0, &SILAS_RENN_SEEKER_ADEPT);
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let theirs = grave(P1, &ORNITHOPTER);
    let giant = grave(P0, &HILL_GIANT);
    let s = attack(&to_declare_attackers(&s), P0, &[silas], P1);
    let s = advance_until(&to_declare_blockers(&s), |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    for bad in [theirs, giant] {
        let no = GameAction::ChooseTargets {
            player: P0,
            targets: vec![Target::Object(bad)],
        };
        assert!(apply(&s, no, &ApplyFlags::NONE).is_err());
    }
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(splitter)]));
    let s = at_step(&s, Step::PostcombatMain);
    let from = |s: &GameState, card| cast_from(s, P0, card, vec![], Payment::tap(&forests[..1]));
    assert!(from(&s, ring).is_err());
    bf(
        &resolve_top(&from(&s, splitter).unwrap()),
        P0,
        &BONESPLITTER,
    );
}

#[test]
fn ishai_grows_with_the_opponents_spells() {
    let s = plenty(plenty(Scenario::new(), P0), P1)
        .battlefield(P0, &[ISHAI_OJUTAI_DRAGONSPEAKER])
        .hand(P0, &[SHOCK])
        .hand(P1, &[SHOCK])
        .build();
    let ishai = bf(&s, P0, &ISHAI_OJUTAI_DRAGONSPEAKER);
    let face = |p| vec![Target::Player(p)];
    let s = cast(&s, P0, &SHOCK, face(P1), Payment::from_pool());
    assert_eq!(s.stack.len(), 1);
    let s = act(&s, GameAction::pass(P0));
    let s = play(&s, P1, &SHOCK, face(P0));
    assert_eq!(counters(&s, ishai), 1);
    assert_eq!(s.stack.len(), 2, "before the spell");
}

#[test]
fn tana_sows_as_many_saprolings_as_the_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[TANA_THE_BLOODSOWER])
        .attached(P0, &BONESPLITTER, P0, &TANA_THE_BLOODSOWER)
        .build();
    let s = resolve_top(&hit_unblocked(&s, bf(&s, P0, &TANA_THE_BLOODSOWER)));
    assert_eq!(s.creatures_controlled_by(P0).len(), 5);
}

/// The first spell of each turn only, on the player or a planeswalker of
/// theirs, as its controller chooses.
#[test]
fn vial_smasher_throws_the_first_spells_mana_value() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[VIAL_SMASHER_THE_FIERCE])
        .battlefield(P1, &[AJANI_CALLER_OF_THE_PRIDE])
        .hand(P0, &[HILL_GIANT, GRIZZLY_BEARS])
        .build();
    let s = resolve_top(&cast(&s, P0, &HILL_GIANT, vec![], Payment::from_pool()));
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            player: P0,
            choice: EffectChoice::DamageRecipient { .. },
            ..
        })
    ));
    let walker = option(&s, P0, 1);
    assert!(
        walker
            .find_on_battlefield(P1, &AJANI_CALLER_OF_THE_PRIDE)
            .is_none()
    );
    let s = option(&s, P0, 0);
    assert_eq!(life(&s), (20, 16));
    let s = resolve_top(&s);
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1, "the second spell");
}

/// Ruling: the spell's mana value is used even once it has been countered,
/// {X} as chosen.
#[test]
fn vial_smasher_counts_a_countered_spell() {
    let s = plenty(plenty(Scenario::new(), P0), P1)
        .battlefield(P0, &[VIAL_SMASHER_THE_FIERCE])
        .hand(P0, &[BLACK_SUNS_ZENITH])
        .hand(P1, &[COUNTERSPELL])
        .build();
    let s = cast_x(&s, P0, &BLACK_SUNS_ZENITH, vec![], 3, Payment::from_pool());
    let zenith = Target::Object(s.stack[0].source_object());
    let s = act(&s, GameAction::pass(P0));
    let s = play(&s, P1, &COUNTERSPELL, vec![zenith]);
    assert_eq!(s.stack.len(), 1);
    assert_eq!(life(&resolve_top(&s)), (20, 15));
}

/// On the opponent's turn too.
#[test]
fn vial_smasher_works_on_the_opponents_turn() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[VIAL_SMASHER_THE_FIERCE])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = act(&s, GameAction::pass(P1));
    let s = play(&s, P0, &SHOCK, vec![Target::Player(P0)]);
    assert_eq!(life(&s), (20, 19), "Shock still on the stack");
}

#[test]
fn bruse_tarl_helps_as_he_enters_and_attacks() {
    let both = |s: &GameState, id| {
        s.has_keyword(id, Keyword::DoubleStrike) && s.has_keyword(id, Keyword::Lifelink)
    };
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[BRUSE_TARL_BOORISH_HERDER])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = play(&s, P0, &BRUSE_TARL_BOORISH_HERDER, vec![]);
    let theirs = GameAction::ChooseTargets {
        player: P0,
        targets: vec![Target::Object(bf(&s, P1, &HILL_GIANT))],
    };
    assert!(apply(&s, theirs, &ApplyFlags::NONE).is_err());
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert!(both(&s, bears));
    let s = Scenario::new()
        .battlefield(P0, &[BRUSE_TARL_BOORISH_HERDER])
        .step(Step::DeclareAttackers)
        .build();
    let bruse = bf(&s, P0, &BRUSE_TARL_BOORISH_HERDER);
    let s = attack(&s, P0, &[bruse], P1);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bruse)]));
    assert!(both(&s, bruse));
}

/// 1 life for 1 card once the opponent was dealt combat damage, if you want;
/// without it, nothing to pay or draw.
#[test]
fn tymna_pays_life_for_cards() {
    let s = Scenario::new()
        .battlefield(P0, &[TYMNA_THE_WEAVER, GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .build();
    let hit = hit_unblocked(&s, bf(&s, P0, &GRIZZLY_BEARS));
    let hit = resolve_top(&at_step(&hit, Step::PostcombatMain));
    let paid = pay(&hit, P0, Some(Payment::default()));
    assert_eq!((life(&paid), hand(&paid, P0)), ((19, 18), 1));
    let declined = pay(&hit, P0, None);
    assert_eq!((life(&declined), hand(&declined, P0)), ((20, 18), 0));
    let mut calm = resolve_top(&at_step(&s, Step::PostcombatMain));
    if calm.pending.is_some() {
        calm = pay(&calm, P0, Some(Payment::default()));
    }
    assert_eq!((life(&calm), hand(&calm, P0)), ((20, 20), 0));
}

#[test]
fn ravos_brings_creatures_back_to_hand() {
    let s = Scenario::new()
        .battlefield(P0, &[RAVOS_SOULTENDER, GRIZZLY_BEARS])
        .graveyard(P0, &[HILL_GIANT, SHOCK])
        .graveyard(P1, &[SERRA_ANGEL]);
    let s = at_upkeep_of(s, P0);
    assert_eq!(pt(&s, bf(&s, P0, &GRIZZLY_BEARS)), (3, 3));
    assert_eq!(pt(&s, bf(&s, P0, &RAVOS_SOULTENDER)), (2, 2));
    let giant = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(giant)]));
    assert_eq!(hand(&option(&s, P0, 0), P0), 0);
    let yes = option(&s, P0, 1);
    assert!(yes.find_in_hand(P0, &HILL_GIANT).is_some());
}

/// Ground creatures can't block power 2 or less; fliers and bigger attackers
/// are as usual, and a blocker without flanking shrinks.
#[test]
fn sidar_kondo_slips_past_ground_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[SIDAR_KONDO_OF_JAMURAA, HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS, WIND_DRAKE, GIANT_SPIDER])
        .step(Step::DeclareAttackers)
        .build();
    let sidar = bf(&s, P0, &SIDAR_KONDO_OF_JAMURAA);
    let giant = bf(&s, P0, &HILL_GIANT);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let drake = bf(&s, P1, &WIND_DRAKE);
    let spider = bf(&s, P1, &GIANT_SPIDER);
    let s = to_declare_blockers(&attack(&s, P0, &[sidar, giant], P1));
    assert!(try_declare_blocks(&s, P1, &[(bears, sidar)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(bears, giant)]).is_ok());
    assert!(try_declare_blocks(&s, P1, &[(spider, sidar)]).is_ok());
    let s = resolve_top(&try_declare_blocks(&s, P1, &[(drake, sidar)]).unwrap());
    assert_eq!(pt(&s, drake), (1, 1));
}

/// The creature deals the damage again, to the chosen player, whoever that
/// is; it isn't combat damage, so it doesn't do so again.
#[test]
fn saskia_repeats_combat_damage_to_the_chosen_player() {
    for (chosen, left) in [(P1, (20, 16)), (P0, (18, 18))] {
        let s = Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS, SASKIA_THE_UNYIELDING])
            .chosen_player(P0, &SASKIA_THE_UNYIELDING, chosen)
            .build();
        let s = resolve_stack(&hit_unblocked(&s, bf(&s, P0, &GRIZZLY_BEARS)));
        assert_eq!(life(&s), left);
    }
    // The choice is made as she enters.
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[SASKIA_THE_UNYIELDING])
        .build();
    let s = play(&s, P0, &SASKIA_THE_UNYIELDING, vec![]);
    assert!(s.pending.is_some());
}

fn kynaios() -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[KYNAIOS_AND_TIRO_OF_MELETIS])
        .hand(P0, &[SHOCK])
        .hand(P1, &[ISLAND, SHOCK])
        .library(P0, &[FOREST, SHOCK])
        .unknown_library(P1, 5)
        .build();
    resolve_top(&at_step(&s, Step::End))
}

/// You may put in the land you just drew; the opponent chooses without
/// seeing yours, and draws only if they put none in.
#[test]
fn kynaios_and_tiro_offer_everyone_a_land() {
    let s = kynaios();
    let forest = s.find_in_hand(P0, &FOREST).expect("just drawn");
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_on_battlefield(P0, &FOREST).is_none(), "not revealed");
    let island = s.find_in_hand(P1, &ISLAND).unwrap();
    let put = choose(&s, P1, vec![island]);
    bf(&put, P0, &FOREST);
    bf(&put, P1, &ISLAND);
    assert_eq!((hand(&put, P0), hand(&put, P1)), (1, 1));
    let kept = choose(&s, P1, vec![]);
    bf(&kept, P0, &FOREST);
    assert_eq!((hand(&kept, P0), hand(&kept, P1)), (1, 3));
    // You don't draw for keeping yours.
    let s = choose(&kynaios(), P0, vec![]);
    let s = choose(&s, P1, vec![island]);
    assert_eq!((hand(&s, P0), hand(&s, P1)), (2, 1));
}

/// Her own counters move on as she dies.
#[test]
fn reyhan_passes_counters_on() {
    let s = plenty(Scenario::new(), P0)
        .hand(
            P0,
            &[REYHAN_LAST_OF_THE_ABZAN, LIGHTNING_BOLT, SHOCK, SHOCK],
        )
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .counters(P1, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
        .build();
    let s = play(&s, P0, &REYHAN_LAST_OF_THE_ABZAN, vec![]);
    let reyhan = bf(&s, P0, &REYHAN_LAST_OF_THE_ABZAN);
    assert_eq!(pt(&s, reyhan), (3, 3));
    let cub = bf(&s, P0, &BEAR_CUB);
    let theirs = bf(&s, P1, &GRIZZLY_BEARS);
    // Neither a creature without counters nor an opponent's.
    let none = play(&s, P0, &SHOCK, vec![Target::Object(cub)]);
    assert!(none.pending.is_none() && none.stack.is_empty());
    let none = play(&s, P0, &LIGHTNING_BOLT, vec![Target::Object(theirs)]);
    assert!(none.pending.is_none() && none.stack.is_empty());
    let s = play(&s, P0, &LIGHTNING_BOLT, vec![Target::Object(reyhan)]);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(cub)]));
    assert_eq!(counters(&option(&s, P0, 0), cub), 0);
    assert_eq!(counters(&option(&s, P0, 1), cub), 3);
}

/// "Or is put into the command zone": the same for a creature that goes
/// there from the battlefield, but not one going to a hand.
#[test]
fn reyhan_passes_counters_on_from_a_creature_put_into_the_command_zone() {
    let sorcery = |name: &str, effect| {
        CardDefinition::sorcery(OracleId::new(name), name, "{0}")
            .spell(vec![TargetSpec::creature()], effect)
    };
    let s = Scenario::new()
        .battlefield(P0, &[REYHAN_LAST_OF_THE_ABZAN, BEAR_CUB, GRIZZLY_BEARS])
        .counters(
            P0,
            &REYHAN_LAST_OF_THE_ABZAN,
            CounterKind::PlusOnePlusOne,
            3,
        )
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 2)
        .card_in_hand(
            P0,
            sorcery("Retreat", Effect::PutIntoCommandZone(Objects::Target(0))),
        )
        .card_in_hand(
            P0,
            sorcery("Return", Effect::ReturnToHand(Objects::Target(0))),
        )
        .build();
    let cub = bf(&s, P0, &BEAR_CUB);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let play = |name: &str| {
        let card = s.find_in_hand_named(P0, name).unwrap();
        let targets = vec![Target::Object(cub)];
        resolve_top(&cast_from(&s, P0, card, targets, Payment::default()).unwrap())
    };
    let gone = play("Return");
    assert!(gone.pending.is_none() && gone.stack.is_empty());
    let s = resolve_top(&choose_targets(
        &play("Retreat"),
        P0,
        vec![Target::Object(bears)],
    ));
    assert_eq!(counters(&option(&s, P0, 1), bears), 2);
}

/// Ruling: killed by -1/-1 counters, she still had her +1/+1 counters.
#[test]
fn reyhan_counts_counters_before_minus_counters_cancel_them() {
    let s = plenty(plenty(Scenario::new(), P0), P0)
        .hand(P0, &[BLACK_SUNS_ZENITH])
        .battlefield(P0, &[REYHAN_LAST_OF_THE_ABZAN, DARKSTEEL_COLOSSUS])
        .counters(
            P0,
            &REYHAN_LAST_OF_THE_ABZAN,
            CounterKind::PlusOnePlusOne,
            3,
        )
        .build();
    let colossus = bf(&s, P0, &DARKSTEEL_COLOSSUS);
    let paid = Payment::from_pool();
    let s = resolve_top(&cast_x(&s, P0, &BLACK_SUNS_ZENITH, vec![], 6, paid));
    assert!(s.find_in_graveyard(P0, &REYHAN_LAST_OF_THE_ABZAN).is_some());
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(colossus)]));
    let s = option(&s, P0, 1);
    // 6 -1/-1 counters less the three that came.
    assert_eq!(pt(&s, colossus), (8, 8));
}

/// The player whose end step it is may draw, if anyone but Ludevic's
/// controller lost life, even life gained back.
#[test]
fn ludevic_rewards_a_turn_that_hurt() {
    let end = |active: PlayerId, hurt: PlayerId| {
        let s = Scenario::new()
            .active_player(active)
            .battlefield(P0, &[LUDEVIC_NECRO_ALCHEMIST])
            .hand(active, &[SHOCK])
            .mana(active, ManaType::Red, 1)
            .unknown_library(P0, 3)
            .unknown_library(P1, 3)
            .build();
        let s = play(&s, active, &SHOCK, vec![Target::Player(hurt)]);
        resolve_top(&at_step(&s, Step::End))
    };
    for active in [P0, P1] {
        let s = end(active, P1);
        assert_eq!(hand(&option(&s, active, 1), active), 1);
        assert_eq!(hand(&option(&s, active, 0), active), 0);
        let s = end(active, P0);
        assert!(s.pending.is_none(), "only its controller lost life");
        assert_eq!(hand(&s, active), 0);
    }
}

/// Cards drawn before she came count.
#[test]
fn kydele_adds_mana_for_cards_drawn() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[KYDELE_CHOSEN_OF_KRUPHIX])
        .hand(P0, &[DIVINATION])
        .unknown_library(P0, 5)
        .build();
    let kydele = bf(&s, P0, &KYDELE_CHOSEN_OF_KRUPHIX);
    let i = s
        .abilities_of(kydele)
        .iter()
        .position(|a| matches!(a, Ability::Activated(a) if a.mana_ability))
        .unwrap();
    let added = |s: &GameState| {
        let after = activate(s, P0, kydele, i, vec![], Payment::default()).unwrap();
        let of = |s: &GameState| s.player(P0).mana_pool.total();
        of(&after) - of(s)
    };
    assert_eq!(added(&s), 0);
    assert_eq!(added(&play(&s, P0, &DIVINATION, vec![])), 2);
}

#[test]
fn akiri_counts_your_artifacts() {
    let s = Scenario::new()
        .battlefield(P0, &[AKIRI_LINE_SLINGER, SOL_RING, ORNITHOPTER])
        .battlefield(P1, &[BONESPLITTER])
        .build();
    assert_eq!(pt(&s, bf(&s, P0, &AKIRI_LINE_SLINGER)), (2, 3));
}

/// A land goes onto the battlefield tapped; otherwise the revealed card is
/// the one drawn.
#[test]
fn thrasios_scrys_then_takes_the_top_card() {
    let s = Scenario::new()
        .battlefield(P0, &[THRASIOS_TRITON_HERO])
        .library(P0, &[FOREST, SHOCK, ISLAND])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = resolve_top(&use_ability(&s, P0, &THRASIOS_TRITON_HERO, "Scry 1", vec![]).unwrap());
    let kept = keep_all(&s);
    let forest = bf(&kept, P0, &FOREST);
    assert!(kept.object(forest).unwrap().tapped);
    assert_eq!(hand(&kept, P0), 0);
    let bottomed = choose(&s, P0, vec![find_in_library(&s, P0, &FOREST).unwrap()]);
    assert!(bottomed.find_in_hand(P0, &SHOCK).is_some());
    assert_eq!(bottomed.cards_drawn_this_turn(P0), 1);
}

/// After Yidris hit, spells cast from hand cascade, once for each time the
/// ability resolved; not from elsewhere, nor the next turn.
#[test]
fn yidris_gives_spells_from_your_hand_cascade() {
    let s = Scenario::new()
        .battlefield(P0, &[YIDRIS_MAELSTROM_WIELDER, BRUSE_TARL_BOORISH_HERDER])
        .battlefield(P0, &[MOUNTAIN; 6])
        .hand(P0, &[HILL_GIANT, SHOCK])
        .library(P0, &[LIGHTNING_BOLT, FOREST, FOREST, FOREST])
        .unknown_library(P1, 5)
        .build();
    let yidris = bf(&s, P0, &YIDRIS_MAELSTROM_WIELDER);
    let bruse = bf(&s, P0, &BRUSE_TARL_BOORISH_HERDER);
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let after = |attackers: &[ObjectId]| {
        let mut s = attack(&to_declare_attackers(&s), P0, attackers, P1);
        if s.pending.is_some() {
            s = choose_targets(&s, P0, vec![Target::Object(yidris)]);
        }
        let s = at_step(&s, Step::PostcombatMain);
        cast(&s, P0, &HILL_GIANT, vec![], Payment::tap(&mountains[..4]))
    };
    let once = after(&[yidris]);
    assert_eq!(once.stack.len(), 2);
    // Cascaded into the Lightning Bolt, which wasn't cast from the hand.
    let s = resolve_top(&once);
    let bolt = exiled(&s, &LIGHTNING_BOLT);
    let s = cast_from(&s, P0, bolt, vec![Target::Player(P1)], free()).unwrap();
    assert_eq!(s.stack.len(), 2, "no cascade for it");
    let s = resolve_stack(&s);
    assert_eq!(life(&s), (20, 12));
    let tomorrow = advance_until(&s, |s| s.turn.number == 2);
    let tomorrow = advance_until(&tomorrow, |s| s.priority == Some(P0));
    let shock = |s: &GameState| {
        let shock = [Target::Player(P1)].to_vec();
        let paid = Payment::tap(&mountains[4..5]);
        cast(s, P0, &SHOCK, shock, paid).stack.len()
    };
    assert_eq!(shock(&s), 2);
    assert_eq!(shock(&tomorrow), 1);
    // Double strike: two hits, two cascades.
    let twice = after(&[yidris, bruse]);
    assert_eq!(twice.stack.len(), 3);
}

#[test]
fn atraxa_proliferates_each_end_step() {
    let s = Scenario::new()
        .battlefield(P0, &[ATRAXA_PRAETORS_VOICE, GRIZZLY_BEARS])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&at_step(&s, Step::End));
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    assert_eq!(counters(&s, bears), 2);
}

/// Toughness, not damage.
#[test]
fn ikra_shidiqi_gains_life_for_toughness() {
    let s = Scenario::new()
        .battlefield(P0, &[IKRA_SHIDIQI_THE_USURPER])
        .build();
    let s = resolve_top(&hit_unblocked(&s, bf(&s, P0, &IKRA_SHIDIQI_THE_USURPER)));
    assert_eq!(life(&s), (27, 17));
}

#[test]
fn kraum_draws_for_the_second_spell() {
    let s = plenty(Scenario::new(), P1)
        .active_player(P1)
        .battlefield(P0, &[KRAUM_LUDEVICS_OPUS])
        .hand(P1, &[SHOCK, SHOCK, SHOCK])
        .unknown_library(P0, 3)
        .build();
    let mut s = s;
    let mut drawn = vec![];
    for _ in 0..3 {
        s = resolve_stack(&play(&s, P1, &SHOCK, vec![Target::Player(P0)]));
        drawn.push(hand(&s, P0));
    }
    assert_eq!(drawn, [0, 1, 1]);
}

#[test]
fn migratory_route_makes_four_birds() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[MIGRATORY_ROUTE])
        .build();
    let s = play(&s, P0, &MIGRATORY_ROUTE, vec![]);
    let birds = s.creatures_controlled_by(P0);
    assert_eq!(birds.len(), 4);
    assert!(birds.iter().all(|b| s.has_keyword(*b, Keyword::Flying)));
}

#[test]
fn treacherous_terrain_counts_the_opponents_lands() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[TREACHEROUS_TERRAIN])
        .battlefield(P0, &[FOREST])
        .battlefield(P1, &[ISLAND, ISLAND, TUNDRA, SOL_RING])
        .build();
    let s = play(&s, P0, &TREACHEROUS_TERRAIN, vec![]);
    assert_eq!(life(&s), (20, 17));
}

/// From any graveyard, and the haste stays.
#[test]
fn grave_upheaval_takes_a_creature_from_any_graveyard() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[GRAVE_UPHEAVAL])
        .graveyard(P1, &[HILL_GIANT])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let giant = Target::Object(s.find_in_graveyard(P1, &HILL_GIANT).unwrap());
    let s = play(&s, P0, &GRAVE_UPHEAVAL, vec![giant]);
    let giant = bf(&s, P0, &HILL_GIANT);
    assert!(s.has_keyword(giant, Keyword::Haste));
    let s = advance_until(&s, |s| s.turn.number == 3);
    assert!(s.has_keyword(giant, Keyword::Haste));
}

/// Rule 702.124: partner is an ability they have, though it does nothing
/// outside the Commander variant.
#[test]
fn the_legends_with_partner_have_it() {
    let partners = [
        AKIRI_LINE_SLINGER,
        BRUSE_TARL_BOORISH_HERDER,
        IKRA_SHIDIQI_THE_USURPER,
        ISHAI_OJUTAI_DRAGONSPEAKER,
        KRAUM_LUDEVICS_OPUS,
        KYDELE_CHOSEN_OF_KRUPHIX,
        LUDEVIC_NECRO_ALCHEMIST,
        RAVOS_SOULTENDER,
        REYHAN_LAST_OF_THE_ABZAN,
        SIDAR_KONDO_OF_JAMURAA,
        SILAS_RENN_SEEKER_ADEPT,
        TANA_THE_BLOODSOWER,
        THRASIOS_TRITON_HERO,
        TYMNA_THE_WEAVER,
        VIAL_SMASHER_THE_FIERCE,
    ];
    let mut scenario = Scenario::new().battlefield(P0, &partners);
    // Printed 0/0.
    let reyhan = &REYHAN_LAST_OF_THE_ABZAN;
    scenario = scenario.counters(P0, reyhan, CounterKind::PlusOnePlusOne, 3);
    let s = scenario.build();
    for card in partners {
        assert!(s.has_keyword(bf(&s, P0, &card), Keyword::Partner), "{card}");
    }
}

/// "Then discard a card for each card drawn this way": the one its caster
/// drew because of Alms Collector counts, not the one its controller drew.
#[test]
fn ancient_excavation_counts_the_card_drawn_for_alms_collector() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[ANCIENT_EXCAVATION, SHOCK, FOREST])
        .battlefield(P1, &[ALMS_COLLECTOR])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let shock = s.find_in_hand(P0, &SHOCK).unwrap();
    let s = play(&s, P0, &ANCIENT_EXCAVATION, vec![]);
    assert_eq!((hand(&s, P0), hand(&s, P1)), (3, 1));
    let s = choose(&s, P0, vec![shock]);
    assert!(s.pending.is_none());
    assert_eq!((hand(&s, P0), s.player(P0).graveyard.len()), (2, 2));
}
