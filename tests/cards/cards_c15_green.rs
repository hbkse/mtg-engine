//! Behaviour tests for the green Commander 2015 (C15) cards, each checked
//! against its Oracle text and its rulings.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

fn plus_ones(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

// ----- Pathbreaker Ibex ------------------------------------------------------

#[test]
fn pathbreaker_ibex_pumps_by_the_greatest_power() {
    let s = Scenario::new()
        .battlefield(P0, &[PATHBREAKER_IBEX, CRAW_WURM, LLANOWAR_ELVES])
        .battlefield(P1, &[SHIVAN_DRAGON])
        .build();
    let ibex = bf(&s, P0, &PATHBREAKER_IBEX);
    let s = attack(&to_declare_attackers(&s), P0, &[ibex], P1);
    let s = resolve_top(&s);
    assert_eq!(pt(&s, ibex), (9, 9));
    assert_eq!(pt(&s, bf(&s, P0, &CRAW_WURM)), (12, 10));
    let elves = bf(&s, P0, &LLANOWAR_ELVES);
    assert_eq!(pt(&s, elves), (7, 7));
    assert!(s.has_keyword(elves, Keyword::Trample));
    assert_eq!(pt(&s, bf(&s, P1, &SHIVAN_DRAGON)), (5, 5));
}

/// Ruling: "If the greatest power among creatures you control is negative
/// ..., X is considered to be 0" (rule 107.1b).
#[test]
fn pathbreaker_ibex_with_negative_power_gives_nothing() {
    let s = Scenario::new()
        .battlefield(P0, &[PATHBREAKER_IBEX])
        .hand(P1, &[HYDROSURGE])
        .battlefield(P1, &[ISLAND])
        .build();
    let ibex = bf(&s, P0, &PATHBREAKER_IBEX);
    let s = attack(&to_declare_attackers(&s), P0, &[ibex], P1);
    let s = act(&s, GameAction::pass(P0));
    let island = bf(&s, P1, &ISLAND);
    let s = cast(
        &s,
        P1,
        &HYDROSURGE,
        vec![obj(ibex)],
        Payment::tap(&[island]),
    );
    let s = resolve_top(&s);
    let shrunk = pt(&s, ibex);
    assert!(shrunk.0 < 0, "{shrunk:?}");
    let s = resolve_top(&s);
    assert!(s.has_keyword(ibex, Keyword::Trample));
    assert_eq!(pt(&s, ibex), shrunk);
}

// ----- Bloodspore Thrinax ----------------------------------------------------

/// Devour 1, then each other creature you control enters with as many
/// additional +1/+1 counters as the Thrinax has.
#[test]
fn bloodspore_thrinax_feeds_what_enters_after_it() {
    let s = plenty(
        plenty(
            Scenario::new()
                .hand(P0, &[BLOODSPORE_THRINAX, GRIZZLY_BEARS])
                .hand(P1, &[ILLUSORY_AMBUSHER])
                .battlefield(P0, &[LLANOWAR_ELVES, SAVANNAH_LIONS, HILL_GIANT]),
            P0,
        ),
        P1,
    )
    .build();
    let fodder = vec![bf(&s, P0, &LLANOWAR_ELVES), bf(&s, P0, &SAVANNAH_LIONS)];
    let s = play(&s, P0, &BLOODSPORE_THRINAX, vec![]);
    assert!(matches!(s.pending, Some(Decision::EnterSacrificing { .. })));
    let s = choose(&s, P0, fodder);
    let thrinax = bf(&s, P0, &BLOODSPORE_THRINAX);
    assert_eq!(pt(&s, thrinax), (4, 4));
    assert_eq!(pt(&s, bf(&s, P0, &HILL_GIANT)), (3, 3));
    let s = play(&s, P0, &GRIZZLY_BEARS, vec![]);
    assert_eq!(plus_ones(&s, bf(&s, P0, &GRIZZLY_BEARS)), 2);
    // An opponent's creature gets none.
    let s = act(&s, GameAction::pass(P0));
    let s = play(&s, P1, &ILLUSORY_AMBUSHER, vec![]);
    assert_eq!(plus_ones(&s, bf(&s, P1, &ILLUSORY_AMBUSHER)), 0);
}

#[test]
fn bloodspore_thrinax_devouring_nothing_gives_nothing() {
    let s = plenty(
        Scenario::new()
            .hand(P0, &[BLOODSPORE_THRINAX, GRIZZLY_BEARS])
            .battlefield(P0, &[HILL_GIANT]),
        P0,
    )
    .build();
    let s = choose(&play(&s, P0, &BLOODSPORE_THRINAX, vec![]), P0, vec![]);
    assert_eq!(pt(&s, bf(&s, P0, &BLOODSPORE_THRINAX)), (2, 2));
    let s = play(&s, P0, &GRIZZLY_BEARS, vec![]);
    assert_eq!(pt(&s, bf(&s, P0, &GRIZZLY_BEARS)), (2, 2));
}

/// Ruling: creatures entering at the same time get no counters from it and
/// "also can't be devoured by Bloodspore Thrinax".
#[test]
fn bloodspore_thrinax_ignores_what_enters_with_it() {
    let s = plenty(
        Scenario::new()
            .hand(P0, &[SYNTHETIC_DESTINY])
            .battlefield(P0, &[LLANOWAR_ELVES, HILL_GIANT, HARDENED_SCALES])
            .library(P0, &[BLOODSPORE_THRINAX, GRIZZLY_BEARS]),
        P0,
    )
    .build();
    let s = play(&s, P0, &SYNTHETIC_DESTINY, vec![]);
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_stack(&s);
    assert!(s.pending.is_none(), "nothing to devour");
    assert_eq!(pt(&s, bf(&s, P0, &BLOODSPORE_THRINAX)), (2, 2));
    assert_eq!(pt(&s, bf(&s, P0, &GRIZZLY_BEARS)), (2, 2));
}

// ----- Centaur Vinecrasher ---------------------------------------------------

/// "Land cards in all graveyards"; a creature's trample.
#[test]
fn centaur_vinecrasher_counts_the_lands_in_every_graveyard() {
    let s = plenty(
        Scenario::new()
            .hand(P0, &[CENTAUR_VINECRASHER])
            .graveyard(P0, &[FOREST, ISLAND, GRIZZLY_BEARS])
            .graveyard(P1, &[MOUNTAIN]),
        P0,
    )
    .build();
    let s = play(&s, P0, &CENTAUR_VINECRASHER, vec![]);
    let centaur = bf(&s, P0, &CENTAUR_VINECRASHER);
    assert_eq!(plus_ones(&s, centaur), 3);
    assert_eq!(pt(&s, centaur), (4, 4));
    assert!(s.has_keyword(centaur, Keyword::Trample));
}

/// A land card put into either graveyard offers it back for {G}{G}.
#[test]
fn centaur_vinecrasher_comes_back_for_two_green() {
    let s = plenty(
        Scenario::new()
            .graveyard(P0, &[CENTAUR_VINECRASHER])
            .battlefield(P0, &[STRIP_MINE])
            .battlefield(P1, &[ISLAND]),
        P0,
    )
    .build();
    let island = bf(&s, P1, &ISLAND);
    let s = use_ability(
        &s,
        P0,
        &STRIP_MINE,
        "Destroy target land",
        vec![obj(island)],
    )
    .unwrap();
    // Strip Mine itself first.
    let s = resolve_top(&s);
    let back = pay(&s, P0, Some(Payment::from_pool()));
    assert!(back.find_in_hand(P0, &CENTAUR_VINECRASHER).is_some());
    // Declined; then the Island, in the opponent's graveyard.
    let s = pay(&s, P0, None);
    assert!(s.find_in_graveyard(P0, &CENTAUR_VINECRASHER).is_some());
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &ISLAND).is_some());
    let s = pay(&resolve_top(&s), P0, Some(Payment::from_pool()));
    assert!(s.find_in_hand(P0, &CENTAUR_VINECRASHER).is_some());
}

/// Ruling: put into the graveyard at the same time as a land card, it
/// triggers. A nonland card doesn't set it off.
#[test]
fn centaur_vinecrasher_sees_a_land_die_with_it() {
    let s = plenty(
        Scenario::new()
            .hand(P0, &[JOKULHAUPS, LIGHTNING_BOLT])
            .battlefield(P0, &[CENTAUR_VINECRASHER, FOREST])
            .counters(P0, &CENTAUR_VINECRASHER, CounterKind::PlusOnePlusOne, 1),
        P0,
    )
    .build();
    let s = play(&s, P0, &JOKULHAUPS, vec![]);
    assert_eq!(s.stack.len(), 1);
    let s = pay(&resolve_top(&s), P0, Some(Payment::from_pool()));
    assert!(s.find_in_hand(P0, &CENTAUR_VINECRASHER).is_some());

    let s = plenty(
        Scenario::new()
            .hand(P0, &[LIGHTNING_BOLT])
            .graveyard(P0, &[CENTAUR_VINECRASHER]),
        P0,
    )
    .build();
    let s = play(&s, P0, &LIGHTNING_BOLT, vec![Target::Player(P1)]);
    assert!(s.stack.is_empty() && s.pending.is_none());
}

// ----- Skullwinder -----------------------------------------------------------

/// Skullwinder on the battlefield, its trigger's target asked for.
fn winding(theirs: &[OracleId]) -> GameState {
    let s = plenty(
        Scenario::new()
            .hand(P0, &[SKULLWINDER])
            .graveyard(P0, &[LIGHTNING_BOLT, CRAW_WURM])
            .graveyard(P1, theirs),
        P0,
    )
    .build();
    play(&s, P0, &SKULLWINDER, vec![])
}

/// The opponent chooses their card, of any type.
#[test]
fn skullwinder_returns_a_card_for_each_player() {
    let s = winding(&[HILL_GIANT, ISLAND, SOL_RING]);
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let theirs = s.find_in_graveyard(P1, &ISLAND).unwrap();
    let bad = GameAction::ChooseTargets {
        player: P0,
        targets: vec![obj(theirs)],
    };
    assert!(apply(&s, bad, &ApplyFlags::NONE).is_err());
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(bolt)]));
    assert!(s.find_in_hand(P0, &LIGHTNING_BOLT).is_some());
    let s = choose(&s, P1, vec![theirs]);
    assert!(s.find_in_hand(P1, &ISLAND).is_some());
    assert_eq!(s.player(P1).graveyard.len(), 2);
    assert_eq!(s.player(P0).graveyard.len(), 1);
}

/// Ruling: with no cards in their graveyard, "they will not get to return
/// anything".
#[test]
fn skullwinder_returns_nothing_from_an_empty_graveyard() {
    let s = winding(&[]);
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(bolt)]));
    assert!(s.pending.is_none());
    assert_eq!((s.player(P0).hand.len(), s.player(P1).hand.len()), (1, 0));
}

/// Ruling: with an illegal target "No cards will be returned to any
/// player's hand."
#[test]
fn skullwinder_does_nothing_once_its_target_is_gone() {
    let s = Scenario::new()
        .hand(P0, &[SKULLWINDER])
        .graveyard(P0, &[CRAW_WURM])
        .graveyard(P1, &[HILL_GIANT])
        .battlefield(P0, &[SCAVENGING_OOZE])
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = play(&s, P0, &SKULLWINDER, vec![]);
    let wurm = s.find_in_graveyard(P0, &CRAW_WURM).unwrap();
    let s = choose_targets(&s, P0, vec![obj(wurm)]);
    let s = use_ability(
        &s,
        P0,
        &SCAVENGING_OOZE,
        "Exile target card",
        vec![obj(wurm)],
    )
    .unwrap();
    let s = resolve_stack(&s);
    assert!(s.player(P0).hand.is_empty() && s.player(P1).hand.is_empty());
}

// ----- Great Oak Guardian ----------------------------------------------------

/// Creatures the target player controls, untapped ones too; not those that
/// enter later (rule 611.2c).
#[test]
fn great_oak_guardian_pumps_and_untaps_a_players_creatures() {
    let s = plenty(
        Scenario::new()
            .hand(P0, &[GREAT_OAK_GUARDIAN, LLANOWAR_ELVES])
            .battlefield_tapped(P0, &[GRIZZLY_BEARS, FOREST])
            .battlefield(P0, &[INVISIBLE_STALKER])
            .battlefield_tapped(P1, &[HILL_GIANT]),
        P0,
    )
    .build();
    let s = play(&s, P0, &GREAT_OAK_GUARDIAN, vec![]);
    let mine = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P0)]));
    let bears = bf(&mine, P0, &GRIZZLY_BEARS);
    assert_eq!(pt(&mine, bears), (4, 4));
    assert!(!mine.object(bears).unwrap().tapped);
    assert!(mine.object(bf(&mine, P0, &FOREST)).unwrap().tapped);
    assert_eq!(pt(&mine, bf(&mine, P0, &INVISIBLE_STALKER)), (3, 3));
    assert_eq!(pt(&mine, bf(&mine, P0, &GREAT_OAK_GUARDIAN)), (6, 7));
    let giant = bf(&mine, P1, &HILL_GIANT);
    assert_eq!(pt(&mine, giant), (3, 3));
    assert!(mine.object(giant).unwrap().tapped);
    let later = play(&mine, P0, &LLANOWAR_ELVES, vec![]);
    assert_eq!(pt(&later, bf(&later, P0, &LLANOWAR_ELVES)), (1, 1));

    let theirs = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!(pt(&theirs, giant), (5, 5));
    assert!(!theirs.object(giant).unwrap().tapped);
    assert_eq!(pt(&theirs, bears), (2, 2));
}

// ----- Arachnogenesis --------------------------------------------------------

/// A Spider for each creature attacking you; only non-Spider creatures'
/// combat damage is prevented.
#[test]
fn arachnogenesis_makes_spiders_that_fight_unharmed() {
    let s = plenty(
        Scenario::new()
            .active_player(P1)
            .step(Step::DeclareAttackers)
            .hand(P0, &[ARACHNOGENESIS])
            .battlefield(P0, &[FOREST, FOREST, FOREST, JACE_BELEREN])
            .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS, CRAW_WURM]),
        P0,
    )
    .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let wurm = bf(&s, P1, &CRAW_WURM);
    let jace = bf(&s, P0, &JACE_BELEREN);
    let attackers = [
        (giant, AttackTarget::Player(P0)),
        (bears, AttackTarget::Player(P0)),
        (wurm, AttackTarget::Planeswalker(jace)),
    ]
    .map(|(attacker, target)| AttackDeclaration { attacker, target });
    let s = act(
        &s,
        GameAction::declare_attackers(P1, attackers.to_vec()).build(),
    );
    let s = act(&s, GameAction::pass(P1));
    let forests: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.oracle_id.as_ref() == Some(&FOREST))
        .map(|o| o.id)
        .collect();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ARACHNOGENESIS,
        vec![],
        Payment::tap(&forests),
    ));
    let spiders: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.name == "Spider Token")
        .map(|o| o.id)
        .collect();
    assert_eq!(spiders.len(), 2, "the Wurm attacks Jace, not you");
    assert_eq!(pt(&s, spiders[0]), (1, 2));
    assert!(s.has_keyword(spiders[0], Keyword::Reach));
    let s = to_declare_blockers(&s);
    let s = try_declare_blocks(&s, P0, &[(spiders[0], bears), (spiders[1], bears)]).unwrap();
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P0).life, 20);
    assert_eq!(s.object(jace).unwrap().counter(&CounterKind::Loyalty), 3);
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert!(spiders.iter().all(|id| s.object(*id).is_some()));
}

// ----- Verdant Confluence ----------------------------------------------------

fn verdant(
    s: &GameState,
    modes: Vec<usize>,
    targets: Vec<Target>,
) -> Result<GameState, InvalidAction> {
    let card = s.find_in_hand(P0, &VERDANT_CONFLUENCE).unwrap();
    apply(
        s,
        GameAction::cast(P0, card)
            .modes(modes)
            .targets(targets)
            .payment(Payment::from_pool())
            .build(),
        &ApplyFlags::NONE,
    )
}

fn before_verdant() -> GameState {
    plenty(
        Scenario::new()
            .hand(P0, &[VERDANT_CONFLUENCE])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .graveyard(P0, &[SOL_RING, LIGHTNING_BOLT])
            .library(P0, &[FOREST, ISLAND, TUNDRA, SWAMP]),
        P0,
    )
    .build()
}

#[test]
fn verdant_confluence_does_all_three() {
    let s = before_verdant();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let ring = s.find_in_graveyard(P0, &SOL_RING).unwrap();
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    assert!(
        verdant(&s, vec![0, 1, 2], vec![obj(bears), obj(bolt)]).is_err(),
        "a permanent card"
    );
    let s = resolve_top(&verdant(&s, vec![0, 1, 2], vec![obj(bears), obj(ring)]).unwrap());
    assert_eq!(pt(&s, bears), (4, 4));
    assert!(s.find_in_hand(P0, &SOL_RING).is_some());
    let tundra = find_in_library(&s, P0, &TUNDRA).unwrap();
    let bad = GameAction::ChooseObjects {
        player: P0,
        objects: vec![tundra],
    };
    assert!(apply(&s, bad, &ApplyFlags::NONE).is_err(), "a basic land");
    let island = find_in_library(&s, P0, &ISLAND).unwrap();
    let s = choose(&s, P0, vec![island]);
    assert!(s.object(bf(&s, P0, &ISLAND)).unwrap().tapped);
}

/// The same mode three times: three searches.
#[test]
fn verdant_confluence_can_find_three_lands() {
    let mut s = resolve_top(&verdant(&before_verdant(), vec![2, 2, 2], vec![]).unwrap());
    for land in [FOREST, ISLAND, SWAMP] {
        let id = find_in_library(&s, P0, &land).unwrap();
        s = choose(&s, P0, vec![id]);
    }
    assert!(s.pending.is_none());
    assert_eq!(s.permanents_controlled_by(P0).len(), 4);
    let s = before_verdant();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&verdant(&s, vec![0, 0, 0], vec![obj(bears); 3]).unwrap());
    assert_eq!(pt(&s, bears), (8, 8));
}

// ----- Ezuri's Predation -----------------------------------------------------

fn predation(mine: &[OracleId], theirs: &[OracleId]) -> GameState {
    let s = plenty(
        Scenario::new()
            .hand(P0, &[EZURIS_PREDATION])
            .battlefield(P0, mine)
            .battlefield(P1, theirs),
        P0,
    )
    .build();
    play(&s, P0, &EZURIS_PREDATION, vec![])
}

fn beasts(s: &GameState) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.card.name == "Phyrexian Beast Token" && o.controller == P0)
        .map(|o| o.id)
        .collect()
}

/// Ruling: "You choose which Beast is fighting which creature"; each fights
/// a different one, all at once.
#[test]
fn ezuris_predation_pairs_each_beast_with_a_creature() {
    let s = predation(&[LLANOWAR_ELVES], &[SERRA_ANGEL, GRIZZLY_BEARS, FOREST]);
    let made = beasts(&s);
    assert_eq!(made.len(), 2);
    assert_eq!(pt(&s, made[0]), (4, 4));
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    // Which Beast fights each of them, in turn; the last pair is left.
    let (with, candidates) = match &s.pending {
        Some(Decision::EffectChoice {
            player: P0,
            choice: EffectChoice::Fight { with, candidates },
        }) => (*with, candidates.clone()),
        other => panic!("expected a pairing, got {other:?}"),
    };
    assert_eq!(candidates, made);
    assert_eq!(s.object(bears).unwrap().damage, 0);
    for (i, first_fights_bears) in [(0, with == bears), (1, with != bears)] {
        let after = choose(&s, P0, vec![made[i]]);
        assert!(after.pending.is_none());
        assert!(after.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
        assert!(after.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
        // The Beast that fights the Bears lives.
        let lives = if first_fights_bears { made[0] } else { made[1] };
        assert_eq!(beasts(&after), [lives]);
        assert_eq!(after.object(lives).unwrap().damage, 2);
    }
}

#[test]
fn ezuris_predation_with_one_creature_or_none() {
    let s = predation(&[], &[SHIVAN_DRAGON]);
    assert!(s.pending.is_none());
    assert!(beasts(&s).is_empty(), "5 damage");
    assert_eq!(s.object(bf(&s, P1, &SHIVAN_DRAGON)).unwrap().damage, 4);
    let s = predation(&[GRIZZLY_BEARS], &[FOREST]);
    assert!(beasts(&s).is_empty() && s.pending.is_none());
}

/// Ruling: more than one token for a creature: "the extra tokens won't fight
/// any creature".
#[test]
fn ezuris_predation_doubled_leaves_the_extra_beasts_out() {
    let s = predation(&[PARALLEL_LIVES], &[GRIZZLY_BEARS]);
    let made = beasts(&s);
    assert_eq!(made.len(), 2);
    let s = choose(&s, P0, vec![made[1]]);
    assert!(s.pending.is_none());
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    let damage = |id: ObjectId| s.object(id).unwrap().damage;
    assert_eq!((damage(made[0]), damage(made[1])), (0, 2));
}

// ----- Caller of the Pack ----------------------------------------------------

/// Ruling: against its only opponent it makes no tokens; it tramples.
#[test]
fn caller_of_the_pack_tramples_alone() {
    let s = Scenario::new()
        .battlefield(P0, &[CALLER_OF_THE_PACK])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let caller = bf(&s, P0, &CALLER_OF_THE_PACK);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = attack(&to_declare_attackers(&s), P0, &[caller], P1);
    assert_eq!(s.stack.len(), 1, "myriad");
    let s = resolve_top(&s);
    assert_eq!(s.permanents_controlled_by(P0).len(), 1);
    let s = block(&to_declare_blockers(&s), P1, bears, caller);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P1).life, 14);
}
