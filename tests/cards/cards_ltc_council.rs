//! The Lord of the Rings Commander (LTC) cards about votes, the monarch,
//! partners, goaded creatures and commanders.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

fn plus_ones(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// The player's permanents of that name.
fn named(s: &GameState, player: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents_controlled_by(player)
        .into_iter()
        .filter(|id| s.object(*id).unwrap().card.name == name)
        .collect()
}

fn hand_size(s: &GameState, player: PlayerId) -> usize {
    s.player(player).hand.len()
}

fn can_block(s: &GameState, blocker: ObjectId, attacker: ObjectId) -> bool {
    try_declare_blocks(s, P1, &[(blocker, attacker)]).is_ok()
}

fn asked(s: &GameState) -> Option<PlayerId> {
    s.pending.as_ref().map(|d| d.player())
}

/// Casts a creature from hand with mana from the pool, up to its first
/// question, or until the stack is empty.
fn enter(s: &GameState, card: &OracleId) -> GameState {
    resolve_stack(&cast(s, P0, card, vec![], Payment::from_pool()))
}

fn rich(scenario: Scenario) -> Scenario {
    plenty(scenario, P0)
}

/// A free sorcery with this text.
fn free_spell(text: Effect) -> CardDefinition {
    CardDefinition::sorcery(OracleId::new("test-spell"), "Test Spell", "{0}").spell(vec![], text)
}

fn cast_free_spell(s: &GameState) -> GameState {
    let id = s.find_in_hand_named(P0, "Test Spell").unwrap();
    resolve_top(&cast_from(s, P0, id, vec![], Payment::default()).unwrap())
}

/// Frodo, Adventurous Hobbit: partner with Sam; the Ring tempts you only
/// with 3 life gained, and a card comes the second time Frodo bears it.
#[test]
fn frodo_adventurous_hobbit_follows_the_second_temptation() {
    let start = |life: i32, tempted: bool| {
        let s = Scenario::new()
            .battlefield(P0, &[FRODO_ADVENTUROUS_HOBBIT])
            .unknown_library(P0, 3)
            .card_in_hand(
                P0,
                free_spell(Effect::seq(vec![
                    Effect::gain_life(life),
                    if tempted {
                        Effect::ring_tempts_you()
                    } else {
                        Effect::seq(vec![])
                    },
                ])),
            )
            .build();
        let frodo = bf(&s, P0, &FRODO_ADVENTUROUS_HOBBIT);
        let s = cast_free_spell(&s);
        resolve_stack(&attack(&to_declare_attackers(&s), P0, &[frodo], P1))
    };
    let s = start(2, false);
    assert_eq!((s.player(P0).ring_tempted, hand_size(&s, P0)), (0, 0));
    let s = start(3, false);
    assert_eq!((s.player(P0).ring_tempted, hand_size(&s, P0)), (1, 0));
    let s = start(3, true);
    assert_eq!((s.player(P0).ring_tempted, hand_size(&s, P0)), (2, 1));
}

/// "Partner with": the target player may find the other half.
#[test]
fn partners_find_each_other() {
    for (one, other) in [
        (&FRODO_ADVENTUROUS_HOBBIT, &SAM_LOYAL_ATTENDANT),
        (&SAM_LOYAL_ATTENDANT, &FRODO_ADVENTUROUS_HOBBIT),
        (&MERRY_WARDEN_OF_ISENGARD, &PIPPIN_WARDEN_OF_ISENGARD),
        (&PIPPIN_WARDEN_OF_ISENGARD, &MERRY_WARDEN_OF_ISENGARD),
    ] {
        let s = rich(Scenario::new())
            .hand(P0, std::slice::from_ref(one))
            .library(P0, &[FOREST, other.clone(), FOREST])
            .build();
        let s = enter(&s, one);
        let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P0)]));
        let s = option(&s, P0, 1);
        let found = find_in_library(&s, P0, other).unwrap();
        let s = choose(&s, P0, vec![found]);
        assert!(s.find_in_hand(P0, other).is_some(), "{other}");
        assert!(s.has_keyword(bf(&s, P0, one), Keyword::Partner));
    }
}

/// Sam, Loyal Attendant: a Food at your combat, and Foods cost {1} less to
/// eat.
#[test]
fn sam_loyal_attendant_serves_food() {
    let s = Scenario::new()
        .battlefield(P0, &[SAM_LOYAL_ATTENDANT])
        .build();
    let s = advance_until(&s, |s| {
        s.turn.step == Step::BeginningOfCombat && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    let food = named(&s, P0, "Food Token")[0];
    let i = ability_index(&s, food, "You gain 3 life");
    let mut s = s;
    assert!(activate(&s, P0, food, i, vec![], Payment::from_pool()).is_err());
    s.player_mut(P0).mana_pool.add(ManaType::Colorless, 1);
    let s = resolve_top(&activate(&s, P0, food, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).life, 23);
}

/// Merry, Warden of Isengard: one Soldier for the turn's first artifacts.
#[test]
fn merry_warden_of_isengard_musters_a_soldier() {
    let s = Scenario::new()
        .battlefield(P0, &[MERRY_WARDEN_OF_ISENGARD])
        .hand(P0, &[SOL_RING, ORNITHOPTER])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = enter(&s, &SOL_RING);
    let soldiers = named(&s, P0, "Soldier Token");
    assert_eq!(soldiers.len(), 1);
    assert!(s.has_keyword(soldiers[0], Keyword::Lifelink));
    let s = enter(&s, &ORNITHOPTER);
    assert_eq!(named(&s, P0, "Soldier Token").len(), 1);
}

/// Pippin, Warden of Isengard: a Food at a time, then four for the others.
#[test]
fn pippin_warden_of_isengard_feeds_the_company() {
    let food = || cards::token(&cards::token_ids::FOOD).unwrap();
    let mut s = Scenario::new()
        .battlefield(P0, &[PIPPIN_WARDEN_OF_ISENGARD, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 1);
    for _ in 0..4 {
        s = s.permanent(P0, food());
    }
    let s = s.build();
    let pippin = bf(&s, P0, &PIPPIN_WARDEN_OF_ISENGARD);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let made = resolve_top(
        &use_ability(&s, P0, &PIPPIN_WARDEN_OF_ISENGARD, "Create a Food", vec![]).unwrap(),
    );
    assert_eq!(named(&made, P0, "Food Token").len(), 5);
    let feast = |s: &GameState| {
        let foods = named(s, P0, "Food Token");
        let payment = Payment {
            additional: foods.into_iter().map(AdditionalCost::Sacrifice).collect(),
            ..Payment::default()
        };
        let i = ability_index(s, pippin, "Sacrifice four Foods");
        activate(s, P0, pippin, i, vec![], payment)
    };
    let s1 = resolve_top(&feast(&s).unwrap());
    assert!(named(&s1, P0, "Food Token").is_empty());
    assert_eq!((pt(&s1, bears), pt(&s1, pippin)), ((5, 5), (2, 2)));
    assert!(s1.has_keyword(bears, Keyword::Haste));
    let combat = advance_until(&s, |s| s.turn.step == Step::BeginningOfCombat);
    assert!(feast(&combat).is_err(), "only as a sorcery");
}

/// Galadriel, Elven-Queen: the vote is held only if another Elf entered this
/// turn; dominion needs more votes, a tie is guidance.
#[test]
fn galadriel_elven_queen_holds_a_council() {
    let start = |elf: &OracleId| {
        let s = rich(Scenario::new())
            .battlefield(P0, &[GALADRIEL_ELVEN_QUEEN])
            .hand(P0, std::slice::from_ref(elf))
            .unknown_library(P0, 3)
            .build();
        let s = enter(&s, elf);
        let s = advance_until(&s, |s| {
            s.turn.step == Step::BeginningOfCombat || s.turn.step == Step::DeclareAttackers
        });
        resolve_stack(&s)
    };
    assert_eq!(asked(&start(&GRIZZLY_BEARS)), None);
    let s = start(&LLANOWAR_ELVES);
    assert_eq!(queries::choice_labels(&s), ["dominion", "guidance"]);
    let elves = bf(&s, P0, &LLANOWAR_ELVES);
    let mine = option(&s, P0, 0);
    let tied = option(&mine, P1, 1);
    assert_eq!((hand_size(&tied, P0), tied.player(P0).ring_tempted), (1, 0));
    let s = option(&mine, P1, 0);
    let s = choose(&s, P0, vec![elves]);
    assert_eq!((hand_size(&s, P0), s.player(P0).ring_tempted), (0, 1));
    assert_eq!(plus_ones(&s, elves), 1);
}

/// Sauron, Lord of the Rings: as he's cast, an Army, five cards milled and
/// one of the creatures back.
#[test]
fn sauron_lord_of_the_rings_raises_an_army() {
    let s = rich(Scenario::new())
        .hand(P0, &[SAURON_LORD_OF_THE_RINGS])
        .library(P0, &[FOREST, HILL_GIANT, FOREST, FOREST, FOREST, CRAW_WURM])
        .build();
    let s = cast(
        &s,
        P0,
        &SAURON_LORD_OF_THE_RINGS,
        vec![],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let army = named(&s, P0, "Orc Army Token")[0];
    assert_eq!(pt(&s, army), (5, 5));
    // One of the five milled is a creature, or both are and you choose.
    let s = if s.pending.is_some() {
        let giant = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
        choose(&s, P0, vec![giant])
    } else {
        s
    };
    assert_eq!(s.stack.len(), 1, "Sauron is still a spell");
    let both = [HILL_GIANT, CRAW_WURM];
    let returned = both
        .into_iter()
        .filter(|c| s.find_on_battlefield(P0, c).is_some());
    assert_eq!(returned.count(), 1);
}

/// Aragorn, King of Gondor: the monarch as he enters; attacking, he keeps
/// one creature from blocking, or every one while you're the monarch.
#[test]
fn aragorn_king_of_gondor_leads_the_charge() {
    let s = rich(Scenario::new())
        .hand(P0, &[ARAGORN_KING_OF_GONDOR])
        .build();
    assert_eq!(enter(&s, &ARAGORN_KING_OF_GONDOR).monarch, Some(P0));
    for monarch in [P0, P1] {
        let s = Scenario::new()
            .battlefield(P0, &[ARAGORN_KING_OF_GONDOR])
            .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
            .monarch(monarch)
            .build();
        let aragorn = bf(&s, P0, &ARAGORN_KING_OF_GONDOR);
        let bears = bf(&s, P1, &GRIZZLY_BEARS);
        let giant = bf(&s, P1, &HILL_GIANT);
        let s = attack(&to_declare_attackers(&s), P0, &[aragorn], P1);
        let s = resolve_top(&choose_targets(&s, P0, vec![obj(bears)]));
        let s = to_declare_blockers(&s);
        assert!(!can_block(&s, bears, aragorn));
        assert_eq!(can_block(&s, giant, aragorn), monarch == P1);
    }
}

/// Champions of Minas Tirith: an opponent who doesn't pay {X} for the cards
/// in their hand can't attack the monarch this combat.
#[test]
fn champions_of_minas_tirith_ask_for_tribute() {
    let start = |monarch: PlayerId| {
        let s = Scenario::new()
            .active_player(P1)
            .battlefield(P0, &[CHAMPIONS_OF_MINAS_TIRITH])
            .battlefield(P1, &[HILL_GIANT, FOREST, FOREST])
            .hand(P1, &[FOREST, FOREST])
            .monarch(monarch)
            .build();
        advance_until(&s, |s| {
            matches!(s.turn.step, Step::BeginningOfCombat) && !s.stack.is_empty()
                || matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
        })
    };
    assert!(start(P1).stack.is_empty(), "not the monarch");
    let s = resolve_top(&start(P0));
    assert_eq!(asked(&s), Some(P1));
    let giant = bf(&s, P1, &HILL_GIANT);
    let forests = s.find_all_on_battlefield(P1, &FOREST);
    let may_attack = |s: &GameState| {
        let s = at_declare_attackers(s);
        try_declare_attack(&s, P1, &[giant], P0).is_ok()
    };
    assert!(!may_attack(&pay(&s, P1, None)));
    assert!(may_attack(&pay(&s, P1, Some(Payment::tap(&forests)))));
}

/// Archivist of Gondor: nobody here has a commander; the monarch draws
/// another card at their end step, whoever they are.
#[test]
fn archivist_of_gondor_serves_the_monarch() {
    for (active, cards) in [(P1, 2), (P0, 0)] {
        let s = Scenario::new()
            .active_player(active)
            .battlefield(P0, &[ARCHIVIST_OF_GONDOR])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .monarch(P1)
            .build();
        let s = advance_until(&s, |s| s.turn.step == Step::End && s.priority.is_some());
        let s = resolve_stack(&s);
        assert_eq!(hand_size(&s, P1), cards);
        assert_eq!(hand_size(&s, P0), 0);
    }
}

/// Denethor, Stone Seer: scry 2; his pyre crowns a player and burns.
#[test]
fn denethor_stone_seer_burns() {
    let s = rich(Scenario::new())
        .hand(P0, &[DENETHOR_STONE_SEER])
        .unknown_library(P0, 3)
        .build();
    let s = enter(&s, &DENETHOR_STONE_SEER);
    assert!(s.pending.is_some());
    let s = Scenario::new()
        .battlefield(P0, &[DENETHOR_STONE_SEER])
        .mana(P0, ManaType::Red, 4)
        .build();
    let targets = vec![Target::Player(P0), Target::Player(P1)];
    let s = use_ability(
        &s,
        P0,
        &DENETHOR_STONE_SEER,
        "Target player becomes the monarch",
        targets,
    )
    .unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.monarch, Some(P0));
    assert_eq!(s.player(P1).life, 17);
    assert!(s.find_in_graveyard(P0, &DENETHOR_STONE_SEER).is_some());
}

/// Fealty to the Realm: control of the enchanted creature follows the
/// crown, whoever controls the Aura; it must attack, but not the Aura's
/// controller.
#[test]
fn fealty_to_the_realm_follows_the_crown() {
    let s = rich(Scenario::new())
        .hand(P0, &[FEALTY_TO_THE_REALM])
        .card_in_hand(
            P0,
            free_spell(Effect::become_monarch(PlayerRef::EachOpponent)),
        )
        .battlefield(P1, &[HILL_GIANT])
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = play(&s, P0, &FEALTY_TO_THE_REALM, vec![obj(giant)]);
    // The trigger crowning you has yet to resolve.
    assert_eq!(s.object(giant).unwrap().controller, P1);
    let s = resolve_stack(&s);
    assert_eq!(s.monarch, Some(P0));
    assert_eq!(s.object(giant).unwrap().controller, P0);
    let s = cast_free_spell(&s);
    assert_eq!(s.object(giant).unwrap().controller, P1);
    // Goaded in all but name: it can't attack the only player it could.
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1
            && matches!(
                s.turn.step,
                Step::DeclareAttackers | Step::EndOfCombat | Step::PostcombatMain
            )
    });
    if matches!(s.pending, Some(Decision::DeclareAttackers { .. })) {
        assert!(try_declare_attack(&s, P1, &[giant], P0).is_err());
        assert!(try_declare_attack(&s, P1, &[], P0).is_ok());
    }
}

/// Subjugate the Hobbits: each creature of mana value 3 or less, for good.
#[test]
fn subjugate_the_hobbits_takes_the_small() {
    let s = rich(Scenario::new())
        .hand(P0, &[SUBJUGATE_THE_HOBBITS])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT, SOL_RING])
        .build();
    let s = play(&s, P0, &SUBJUGATE_THE_HOBBITS, vec![]);
    bf(&s, P0, &GRIZZLY_BEARS);
    bf(&s, P1, &HILL_GIANT);
    bf(&s, P1, &SOL_RING);
}

/// Trap the Trespassers: as many stun counters as votes, then tapped.
#[test]
fn trap_the_trespassers_stuns_by_votes() {
    let s = rich(Scenario::new())
        .hand(P0, &[TRAP_THE_TRESPASSERS])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT, CRAW_WURM])
        .build();
    let ids = [&GRIZZLY_BEARS, &HILL_GIANT, &CRAW_WURM].map(|c| bf(&s, P1, c));
    let s = play(&s, P0, &TRAP_THE_TRESPASSERS, vec![]);
    let s = choose(&s, P0, vec![ids[0]]);
    let state = |s: &GameState| {
        ids.map(|id| {
            let o = s.object(id).unwrap();
            (o.counter(&CounterKind::Named("stun".to_string())), o.tapped)
        })
    };
    let same = choose(&s, P1, vec![ids[0]]);
    assert_eq!(state(&same), [(2, true), (0, false), (0, false)]);
    let split = choose(&s, P1, vec![ids[1]]);
    assert_eq!(state(&split), [(1, true), (1, true), (0, false)]);
}

/// Travel Through Caradhras: your lands for one path, your cards for the
/// other, whoever voted for it; and the spell is exiled.
#[test]
fn travel_through_caradhras_takes_both_paths() {
    let s = rich(Scenario::new())
        .hand(P0, &[TRAVEL_THROUGH_CARADHRAS])
        .library(P0, &[FOREST, ISLAND, GRIZZLY_BEARS])
        .library(P1, &[SWAMP])
        .graveyard(P0, &[HILL_GIANT, CRAW_WURM])
        .graveyard(P1, &[LIGHTNING_BOLT])
        .build();
    let s = play(&s, P0, &TRAVEL_THROUGH_CARADHRAS, vec![]);
    assert_eq!(
        queries::choice_labels(&s),
        ["Redhorn Pass", "Mines of Moria"]
    );
    // One each: the opponent's vote sends you searching.
    let s = option(&option(&s, P0, 1), P1, 0);
    assert_eq!(asked(&s), Some(P0));
    let island = find_in_library(&s, P0, &ISLAND).unwrap();
    let s = choose(&s, P0, vec![island]);
    assert!(s.object(bf(&s, P0, &ISLAND)).unwrap().tapped);
    assert_eq!(asked(&s), Some(P0));
    let giant = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    let s = choose(&s, P0, vec![giant]);
    assert!(s.find_in_hand(P0, &HILL_GIANT).is_some());
    assert_eq!(hand_size(&s, P0), 1);
    exiled(&s, &TRAVEL_THROUGH_CARADHRAS);
}

/// Círdan the Shipwright: a card for each vote, a permanent for whoever got
/// none; secretly.
#[test]
fn cirdan_the_shipwright_welcomes_the_overlooked() {
    let s = rich(Scenario::new())
        .hand(P0, &[CIRDAN_THE_SHIPWRIGHT])
        .hand(P1, &[HILL_GIANT, LIGHTNING_BOLT])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = enter(&s, &CIRDAN_THE_SHIPWRIGHT);
    let s = option(&s, P0, 0);
    let both = option(&s, P1, 0);
    assert_eq!((hand_size(&both, P0), hand_size(&both, P1)), (2, 2));
    assert_eq!(asked(&both), Some(P1));
    let giant = both.find_in_hand(P1, &HILL_GIANT).unwrap();
    let bolt = both.find_in_hand(P1, &LIGHTNING_BOLT).unwrap();
    let wrong = GameAction::ChooseObjects {
        player: P1,
        objects: vec![bolt],
    };
    assert!(apply(&both, wrong, &ApplyFlags::NONE).is_err());
    bf(&choose(&both, P1, vec![giant]), P1, &HILL_GIANT);
    let split = option(&s, P1, 1);
    assert_eq!((hand_size(&split, P0), hand_size(&split, P1)), (1, 3));
    assert_eq!(asked(&split), None);
}

/// Elrond of the White Council: the voter for fellowship lends a creature,
/// which can't attack its owner; then aid grows your creatures, the lent
/// ones too.
#[test]
fn elrond_of_the_white_council_gathers_a_fellowship() {
    let s = rich(Scenario::new())
        .hand(P0, &[ELROND_OF_THE_WHITE_COUNCIL])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .build();
    let s = enter(&s, &ELROND_OF_THE_WHITE_COUNCIL);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = option(&option(&s, P0, 1), P1, 0);
    assert_eq!(asked(&s), Some(P1));
    let s = choose(&s, P1, vec![giant]);
    assert_eq!(s.object(giant).unwrap().controller, P0);
    for (id, n) in [
        (giant, 1),
        (bf(&s, P0, &BEAR_CUB), 1),
        (bf(&s, P0, &ELROND_OF_THE_WHITE_COUNCIL), 1),
        (bf(&s, P1, &GRIZZLY_BEARS), 0),
    ] {
        assert_eq!(plus_ones(&s, id), n);
    }
    // On your next turn it could attack, but not its owner.
    let s = advance_until(&s, |s| {
        s.turn.number > 2
            && s.turn.active_player == P0
            && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let cub = bf(&s, P0, &BEAR_CUB);
    assert!(try_declare_attack(&s, P0, &[giant], P1).is_err());
    assert!(try_declare_attack(&s, P0, &[cub], P1).is_ok());
}

/// Éomer, King of Rohan: a counter for each other Human, the crown for
/// one player and his power for any target.
#[test]
fn eomer_king_of_rohan_rides_with_humans() {
    let s = rich(Scenario::new())
        .hand(P0, &[EOMER_KING_OF_ROHAN])
        .battlefield(P0, &[FARAMIR_STEWARD_OF_GONDOR, GRIZZLY_BEARS])
        .battlefield(P1, &[CHAMPIONS_OF_MINAS_TIRITH])
        .build();
    let s = enter(&s, &EOMER_KING_OF_ROHAN);
    let eomer = bf(&s, P0, &EOMER_KING_OF_ROHAN);
    assert_eq!(pt(&s, eomer), (3, 3));
    // His own trigger, and Faramir's for a legend of mana value 5.
    let s = resolve_stack(&choose_targets(
        &s,
        P0,
        vec![Target::Player(P1), Target::Player(P1)],
    ));
    assert_eq!(s.player(P1).life, 17);
    assert!(s.monarch.is_some());
}

/// Faramir, Steward of Gondor: the crown for a legend of mana value 4, and
/// two Soldiers at the monarch's end step.
#[test]
fn faramir_steward_of_gondor_keeps_the_throne() {
    let s = rich(Scenario::new())
        .battlefield(P0, &[FARAMIR_STEWARD_OF_GONDOR])
        .hand(
            P0,
            &[SAM_LOYAL_ATTENDANT, HILL_GIANT, ELROND_OF_THE_WHITE_COUNCIL],
        )
        .unknown_library(P0, 5)
        .build();
    let small = enter(&enter(&s, &HILL_GIANT), &SAM_LOYAL_ATTENDANT);
    let small = resolve_stack(&choose_targets(&small, P0, vec![Target::Player(P1)]));
    assert_eq!(small.monarch, None);
    let s = cast(
        &s,
        P0,
        &ELROND_OF_THE_WHITE_COUNCIL,
        vec![],
        Payment::from_pool(),
    );
    let mut s = resolve_stack(&s);
    while s.pending.is_some() {
        let player = asked(&s).unwrap();
        s = resolve_stack(&option(&s, player, 1));
    }
    assert_eq!(s.monarch, Some(P0));
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_stack(&s);
    assert_eq!(named(&s, P0, "Human Soldier Token").len(), 2);
}

/// Erestor of the Council and Model of Unity: they reward an opponent who
/// voted as you did, and Erestor scries for one who didn't.
#[test]
fn erestor_and_the_model_of_unity_count_the_votes() {
    let start = |card: &OracleId, theirs: usize| {
        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(card))
            .card_in_hand(P0, free_spell(Effect::vote(&["time", "money"])))
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build();
        let s = option(&option(&cast_free_spell(&s), P0, 0), P1, theirs);
        assert_eq!(s.stack.len(), 1);
        resolve_top(&s)
    };
    let same = start(&ERESTOR_OF_THE_COUNCIL, 0);
    assert_eq!(asked(&same), None);
    assert_eq!(named(&same, P1, "Treasure Token").len(), 1);
    assert_eq!(hand_size(&same, P0), 1);
    let split = start(&ERESTOR_OF_THE_COUNCIL, 1);
    assert!(named(&split, P1, "Treasure Token").is_empty());
    assert_eq!(asked(&split), Some(P0));
    assert_eq!(hand_size(&keep_all(&split), P0), 1);

    // "May scry 2": you, then the opponent who agreed.
    let mut s = start(&MODEL_OF_UNITY, 0);
    let mut scried = vec![];
    while let Some(player) = asked(&s) {
        s = option(&s, player, 1);
        s = keep_all(&s);
        scried.push(player);
    }
    assert_eq!(scried, [P0, P1]);
    let s = option(&start(&MODEL_OF_UNITY, 1), P0, 0);
    assert_eq!(asked(&s), None);
}

/// Forth Eorlingas!: X Knights, and the crown the first time your creatures
/// connect this turn.
#[test]
fn forth_eorlingas_rides_for_the_crown() {
    let s = rich(Scenario::new()).hand(P0, &[FORTH_EORLINGAS]).build();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &FORTH_EORLINGAS,
        vec![],
        2,
        Payment::from_pool(),
    ));
    let knights = named(&s, P0, "Human Knight Token");
    assert_eq!(knights.len(), 2);
    let s = attack(&to_declare_attackers(&s), P0, &knights, P1);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && !s.stack.is_empty()
    });
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!((s.monarch, s.player(P1).life), (Some(P0), 16));
}

/// Oath of Eorl: Soldiers, then Knights, then an indestructible Human and
/// the crown.
#[test]
fn oath_of_eorl_ends_with_the_crown() {
    let s = rich(Scenario::new())
        .hand(P0, &[OATH_OF_EORL])
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .build();
    let s = enter(&s, &OATH_OF_EORL);
    let soldiers = named(&s, P0, "Human Soldier Token");
    assert_eq!(soldiers.len(), 2);
    let chapter = |s: &GameState, n: u32| {
        advance_until(s, |s| {
            s.turn.number > n
                && s.turn.active_player == P0
                && (!s.stack.is_empty()
                    || matches!(s.pending, Some(Decision::TriggerTargets { .. })))
        })
    };
    let s = resolve_top(&chapter(&s, s.turn.number));
    assert_eq!(named(&s, P0, "Human Knight Token").len(), 2);
    let s = chapter(&s, s.turn.number);
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(soldiers[0])]));
    assert!(s.has_keyword(soldiers[0], Keyword::Indestructible));
    assert_eq!(s.monarch, Some(P0));
}

/// Sail into the West: cards back and the spell exiled, or, tied, a new hand
/// for each player who wants one.
#[test]
fn sail_into_the_west_or_embark() {
    let s = rich(Scenario::new())
        .hand(P0, &[SAIL_INTO_THE_WEST, FOREST])
        .graveyard(P0, &[HILL_GIANT, CRAW_WURM, GRIZZLY_BEARS])
        .graveyard(P1, &[LIGHTNING_BOLT])
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .build();
    let giant = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    let wurm = s.find_in_graveyard(P0, &CRAW_WURM).unwrap();
    let s = play(&s, P0, &SAIL_INTO_THE_WEST, vec![]);
    let s = option(&s, P0, 0);
    let back = choose(&option(&s, P1, 0), P0, vec![giant, wurm]);
    let back = choose(&back, P1, vec![]);
    assert_eq!((hand_size(&back, P0), hand_size(&back, P1)), (3, 0));
    exiled(&back, &SAIL_INTO_THE_WEST);
    let tied = option(&s, P1, 1);
    let tied = option(&option(&tied, P0, 1), P1, 0);
    assert_eq!((hand_size(&tied, P0), hand_size(&tied, P1)), (7, 0));
    assert!(tied.find_in_graveyard(P0, &SAIL_INTO_THE_WEST).is_some());
}

/// Taunt from the Rampart: their creatures are goaded and can't block until
/// your next turn; yours, and theirs that come later, may.
#[test]
fn taunt_from_the_rampart_goads_and_stops_blocks() {
    let s = rich(Scenario::new())
        .hand(P0, &[TAUNT_FROM_THE_RAMPART])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let cub = bf(&s, P0, &BEAR_CUB);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = play(&s, P0, &TAUNT_FROM_THE_RAMPART, vec![]);
    assert_eq!(s.goaders(bears), [P0]);
    assert!(s.goaders(cub).is_empty());
    let s = attack(&to_declare_attackers(&s), P0, &[cub], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
            || s.turn.step == Step::PostcombatMain
    });
    if matches!(s.pending, Some(Decision::DeclareBlockers { .. })) {
        assert!(!can_block(&s, bears, cub));
    } else {
        assert_eq!(s.player(P1).life, 18);
    }
}

/// Crown of Gondor: +1/+1 for each creature, the crown for a legend while
/// nobody has it, and a cheap equip for the monarch.
#[test]
fn crown_of_gondor_finds_its_king() {
    let start = |monarch: Option<PlayerId>, mana: u32| {
        let s = Scenario::new()
            .battlefield(P0, &[CROWN_OF_GONDOR, GRIZZLY_BEARS, HILL_GIANT])
            .hand(P0, &[ARWEN_WEAVER_OF_HOPE])
            .mana(P0, ManaType::Green, mana);
        match monarch {
            Some(p) => s.monarch(p),
            None => s,
        }
        .build()
    };
    let equip = |s: &GameState| {
        let bears = bf(s, P0, &GRIZZLY_BEARS);
        use_ability(s, P0, &CROWN_OF_GONDOR, "Equip", vec![obj(bears)])
    };
    assert!(equip(&start(Some(P1), 1)).is_err());
    let s = resolve_top(&equip(&start(Some(P0), 1)).unwrap());
    assert_eq!(pt(&s, bf(&s, P0, &GRIZZLY_BEARS)), (4, 4));
    let s = start(None, 9);
    let s = resolve_top(&equip(&s).unwrap());
    assert_eq!(s.monarch, None);
    let crowned = enter(&s, &ARWEN_WEAVER_OF_HOPE);
    assert_eq!(crowned.monarch, Some(P0));
    let taken = enter(&start(Some(P1), 9), &ARWEN_WEAVER_OF_HOPE);
    assert_eq!(taken.monarch, Some(P1));
}

/// Galadhrim Brigade: squad copies, each pumping the other Elves.
#[test]
fn galadhrim_brigade_brings_its_squad() {
    let s = rich(Scenario::new())
        .hand(P0, &[GALADHRIM_BRIGADE])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .build();
    let payment = Payment {
        additional: vec![AdditionalCost::Repeatable {
            instance: 0,
            times: 2,
        }],
        ..Payment::from_pool()
    };
    let s = resolve_stack(&cast(&s, P0, &GALADHRIM_BRIGADE, vec![], payment));
    let brigade = named(&s, P0, "Galadhrim Brigade");
    assert_eq!(brigade.len(), 3);
    for id in brigade {
        assert_eq!(pt(&s, id), (4, 4));
    }
    assert_eq!(pt(&s, bf(&s, P0, &GRIZZLY_BEARS)), (2, 2));
}

/// Fell Beast's Shriek: the opponent chooses; tapped and goaded. It splices
/// onto an instant.
#[test]
fn fell_beasts_shriek_goads_their_choice() {
    let s = rich(Scenario::new())
        .hand(P0, &[FELL_BEASTS_SHRIEK, LIGHTNING_BOLT])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let shrieked = |s: &GameState| {
        let s = choose(s, P1, vec![giant]);
        assert!(s.object(giant).unwrap().tapped);
        assert_eq!(s.goaders(giant), [P0]);
        assert!(s.goaders(bf(&s, P1, &GRIZZLY_BEARS)).is_empty());
        s
    };
    shrieked(&play(&s, P0, &FELL_BEASTS_SHRIEK, vec![]));
    let shriek = s.find_in_hand(P0, &FELL_BEASTS_SHRIEK).unwrap();
    let payment = Payment {
        additional: vec![AdditionalCost::Splice(shriek)],
        ..Payment::from_pool()
    };
    let bolted = cast(&s, P0, &LIGHTNING_BOLT, vec![Target::Player(P1)], payment);
    let s = shrieked(&resolve_top(&bolted));
    assert_eq!(s.player(P1).life, 17);
    assert!(s.find_in_hand(P0, &FELL_BEASTS_SHRIEK).is_some());
}

/// Archivist of Gondor: "that player draws" is whoever was the monarch as
/// their end step began, also if someone else is by then (ruling).
#[test]
fn archivist_of_gondor_draws_for_who_was_the_monarch() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[ARCHIVIST_OF_GONDOR])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .monarch(P1)
        .build();
    let mut s = advance_until(&s, |s| s.turn.step == Step::End && s.priority.is_some());
    s.monarch = Some(P0);
    let s = resolve_stack(&s);
    assert_eq!((hand_size(&s, P0), hand_size(&s, P1)), (0, 2));
}
