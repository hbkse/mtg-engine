//! Neon Dynasty Commander (NEC): green cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

const PLUS: CounterKind = CounterKind::PlusOnePlusOne;

fn plus(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&PLUS)
}

/// How many permanents with that name `player` controls (a token's name is
/// its subtypes plus "Token", rule 111.4).
fn named_count(s: &GameState, player: PlayerId, name: &str) -> usize {
    s.permanents_controlled_by(player)
        .into_iter()
        .filter(|id| {
            s.object(*id)
                .is_some_and(|o| o.card.name.trim_end_matches(" Token") == name)
        })
        .count()
}

fn murder(s: &GameState, id: ObjectId) -> GameState {
    play(s, P0, &MURDER, vec![Target::Object(id)])
}

/// Ascendant Acolyte: a +1/+1 counter for each on your other creatures (not
/// other kinds of counters, noncreatures or the opponent's).
#[test]
fn ascendant_acolyte_counts_your_counters() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[ASCENDANT_ACOLYTE])
        .battlefield(P0, &[GRIZZLY_BEARS, LLANOWAR_ELVES, SOL_RING])
        .battlefield(P1, &[HILL_GIANT])
        .counters(P0, &GRIZZLY_BEARS, PLUS, 2)
        .counters(P0, &LLANOWAR_ELVES, PLUS, 1)
        .counters(P0, &LLANOWAR_ELVES, CounterKind::Named("stun".into()), 1)
        .counters(P0, &SOL_RING, PLUS, 5)
        .counters(P1, &HILL_GIANT, PLUS, 4)
        .build();
    let s = play(&s, P0, &ASCENDANT_ACOLYTE, vec![]);
    let acolyte = bf(&s, P0, &ASCENDANT_ACOLYTE);
    assert_eq!(pt(&s, acolyte), (4, 4));
}

/// Its upkeep trigger doubles the +1/+1 counters on it.
#[test]
fn ascendant_acolyte_doubles_at_your_upkeep() {
    let s = at_upkeep_of(
        Scenario::new()
            .battlefield(P0, &[ASCENDANT_ACOLYTE])
            .counters(P0, &ASCENDANT_ACOLYTE, PLUS, 3),
        P0,
    );
    let s = resolve_top(&s);
    assert_eq!(plus(&s, bf(&s, P0, &ASCENDANT_ACOLYTE)), 6);
}

/// Concord with the Kami, at your end step.
fn concord(scenario: Scenario) -> GameState {
    let s = scenario
        .battlefield(P0, &[CONCORD_WITH_THE_KAMI])
        .unknown_library(P0, 3)
        .build();
    advance_until(&s, |s| s.pending.is_some() && s.turn.step == Step::End)
}

/// Concord with the Kami: all three modes, the counter on any creature that
/// has one of any kind.
#[test]
fn concord_with_the_kami_does_all_three() {
    let s = concord(
        Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[HILL_GIANT])
            .counters(P1, &HILL_GIANT, CounterKind::Named("stun".into()), 1)
            .attached(P0, &HOLY_STRENGTH, P0, &GRIZZLY_BEARS)
            .attached(P0, &BONESPLITTER, P0, &GRIZZLY_BEARS),
    );
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = option(&option(&option(&s, P0, 0), P0, 1), P0, 2);
    let bears = GameAction::ChooseTargets {
        player: P0,
        targets: vec![Target::Object(bf(&s, P0, &GRIZZLY_BEARS))],
    };
    assert!(apply(&s, bears, &ApplyFlags::NONE).is_err(), "no counter");
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(giant)]));
    assert_eq!(plus(&s, giant), 1);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(named_count(&s, P0, "Spirit"), 1);
}

/// With no creature with a counter the first mode can't be chosen; the
/// other two can (ruling), but do nothing without an enchanted or equipped
/// creature.
#[test]
fn concord_with_the_kami_without_a_target() {
    let s = concord(Scenario::new().battlefield(P0, &[GRIZZLY_BEARS]));
    let Some(Decision::TriggerMode {
        available,
        choose_none,
        ..
    }) = &s.pending
    else {
        panic!("{:?}", s.pending)
    };
    assert_eq!(available, &vec![1, 2]);
    assert!(choose_none.is_none(), "one or more");
    let s = option(&option(&s, P0, 1), P0, 2);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 0);
    assert_eq!(named_count(&s, P0, "Spirit"), 0);
}

/// Go-Shintai of Life's Origin: a Shrine token for itself and each other
/// nontoken Shrine of yours; its ability returns an enchantment card.
#[test]
fn go_shintai_of_lifes_origin_makes_shrines() {
    let s = plenty(plenty(Scenario::new(), P0), P0)
        .hand(P0, &[GO_SHINTAI_OF_LIFES_ORIGIN, HONDEN_OF_LIFES_WEB])
        .graveyard(P0, &[RANCOR, HOWLING_MINE])
        .build();
    let s = resolve_stack(&play(&s, P0, &GO_SHINTAI_OF_LIFES_ORIGIN, vec![]));
    assert_eq!(named_count(&s, P0, "Shrine"), 1, "itself, not the token");
    let shrine = *s.battlefield.last().unwrap();
    let c = s.characteristics(shrine).unwrap();
    assert!(c.has_type(CardType::Enchantment) && c.has_type(CardType::Creature));
    let s = resolve_stack(&play(&s, P0, &HONDEN_OF_LIFES_WEB, vec![]));
    assert_eq!(named_count(&s, P0, "Shrine"), 2);
}

/// Its activated ability: only an enchantment card of yours.
#[test]
fn go_shintai_of_lifes_origin_returns_an_enchantment() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[GO_SHINTAI_OF_LIFES_ORIGIN])
        .graveyard(P0, &[HONDEN_OF_LIFES_WEB, HOWLING_MINE])
        .build();
    let go = |card: &OracleId| {
        let id = s.find_in_graveyard(P0, card).unwrap();
        use_ability(
            &s,
            P0,
            &GO_SHINTAI_OF_LIFES_ORIGIN,
            "Return target enchantment",
            vec![Target::Object(id)],
        )
    };
    assert!(go(&HOWLING_MINE).is_err());
    let s = resolve_stack(&go(&HONDEN_OF_LIFES_WEB).unwrap());
    assert!(s.find_on_battlefield(P0, &HONDEN_OF_LIFES_WEB).is_some());
    assert_eq!(named_count(&s, P0, "Shrine"), 1);
}

/// Ruling: a token copy of it triggers its own ability (and not the
/// original's).
#[test]
fn a_token_go_shintai_triggers_itself() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[GO_SHINTAI_OF_LIFES_ORIGIN])
        .hand(P0, &[CACKLING_COUNTERPART])
        .build();
    let original = bf(&s, P0, &GO_SHINTAI_OF_LIFES_ORIGIN);
    let s = play(
        &s,
        P0,
        &CACKLING_COUNTERPART,
        vec![Target::Object(original)],
    );
    let s = if s.pending.is_some() {
        choose(&s, P0, vec![original])
    } else {
        s
    };
    assert_eq!(s.stack.len(), 1);
    assert_eq!(named_count(&resolve_stack(&s), P0, "Shrine"), 1);
}

/// Kosei, Penitent Warlord: enchanted, equipped and with a counter, its
/// combat damage to an opponent draws that many cards; missing one, nothing.
#[test]
fn kosei_draws_when_enchanted_equipped_and_counted() {
    let hit = |aura: bool, equipment: bool, counter: bool| {
        let mut scenario = Scenario::new()
            .battlefield(P0, &[KOSEI_PENITENT_WARLORD])
            .unknown_library(P0, 9);
        if aura {
            scenario = scenario.attached(P0, &HOLY_STRENGTH, P0, &KOSEI_PENITENT_WARLORD);
        }
        if equipment {
            scenario = scenario.attached(P0, &BONESPLITTER, P0, &KOSEI_PENITENT_WARLORD);
        }
        if counter {
            scenario = scenario.counters(P0, &KOSEI_PENITENT_WARLORD, PLUS, 1);
        }
        let s = scenario.build();
        let s = hit_unblocked(&s, bf(&s, P0, &KOSEI_PENITENT_WARLORD));
        let s = resolve_stack(&s);
        (s.player(P1).life, s.player(P0).hand.len())
    };
    assert_eq!(hit(true, true, true), (16, 4));
    assert_eq!(hit(false, true, true), (17, 0));
    assert_eq!(hit(true, false, true), (18, 0));
    assert_eq!(hit(true, true, false), (17, 0));
}

/// Myojin of Towering Might: eight counters divided as it's activated, at
/// least one each, and trample for the targets.
#[test]
fn myojin_of_towering_might_distributes_eight_counters() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[MYOJIN_OF_TOWERING_MIGHT])
        .battlefield(P0, &[GRIZZLY_BEARS, LLANOWAR_ELVES])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let s = play(&s, P0, &MYOJIN_OF_TOWERING_MIGHT, vec![]);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let elves = bf(&s, P0, &LLANOWAR_ELVES);
    let giant = bf(&s, P1, &HILL_GIANT);
    let go = |targets: Vec<ObjectId>| {
        let targets = targets.into_iter().map(Target::Object).collect();
        use_ability(
            &s,
            P0,
            &MYOJIN_OF_TOWERING_MIGHT,
            "Distribute eight",
            targets,
        )
    };
    assert!(go(vec![bears; 7]).is_err(), "all eight");
    assert!(go([vec![bears; 7], vec![giant]].concat()).is_err());
    let s = resolve_top(&go([vec![bears; 5], vec![elves; 3]].concat()).unwrap());
    assert_eq!((pt(&s, bears), pt(&s, elves)), ((7, 7), (4, 4)));
    assert!(s.has_keyword(bears, Keyword::Trample) && s.has_keyword(elves, Keyword::Trample));
    assert!(!s.has_keyword(bf(&s, P0, &MYOJIN_OF_TOWERING_MIGHT), Keyword::Trample));
}

/// One with the Kami: the enchanted creature dying makes Spirits equal to
/// its power, once though it's also modified.
#[test]
fn one_with_the_kami_replaces_the_enchanted_creature() {
    let s = plenty(plenty(Scenario::new(), P0), P0)
        .hand(P0, &[ONE_WITH_THE_KAMI, MURDER])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = vec![Target::Object(bf(&s, P1, &HILL_GIANT))];
    assert!(try_cast(&s, P0, &ONE_WITH_THE_KAMI, giant, Payment::from_pool()).is_err());
    let s = play(&s, P0, &ONE_WITH_THE_KAMI, vec![Target::Object(bears)]);
    let s = murder(&s, bears);
    assert_eq!(s.stack.len(), 1);
    assert_eq!(named_count(&resolve_stack(&s), P0, "Spirit"), 2);
}

/// One with the Kami: another modified creature of yours counts (its last
/// power, counters included), an unmodified one or an opponent's doesn't;
/// an opponent's Aura doesn't modify yours (ruling).
#[test]
fn one_with_the_kami_sees_other_modified_creatures() {
    let spirits = |scenario: Scenario, player, card: &OracleId| {
        let s = plenty(scenario, P0)
            .hand(P0, &[MURDER])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .attached(P0, &ONE_WITH_THE_KAMI, P0, &GRIZZLY_BEARS)
            .build();
        let s = resolve_stack(&murder(&s, bf(&s, player, card)));
        named_count(&s, P0, "Spirit")
    };
    let mine = || Scenario::new().battlefield(P0, &[HILL_GIANT]);
    let counted = mine().counters(P0, &HILL_GIANT, PLUS, 1);
    assert_eq!(spirits(counted, P0, &HILL_GIANT), 4);
    assert_eq!(spirits(mine(), P0, &HILL_GIANT), 0);
    let theirs = mine().attached(P1, &HOLY_STRENGTH, P0, &HILL_GIANT);
    assert_eq!(spirits(theirs, P0, &HILL_GIANT), 0);
    let theirs = Scenario::new()
        .battlefield(P1, &[HILL_GIANT])
        .counters(P1, &HILL_GIANT, PLUS, 1);
    assert_eq!(spirits(theirs, P1, &HILL_GIANT), 0);
}

/// Rampant Rejuvenator: a 0/0 with two counters; dying, up to its last
/// power in basic lands, untapped.
#[test]
fn rampant_rejuvenator_becomes_lands() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[RAMPANT_REJUVENATOR, MURDER])
        .library(P0, &[FOREST, DRYAD_ARBOR, PLAINS, ISLAND])
        .build();
    let s = play(&s, P0, &RAMPANT_REJUVENATOR, vec![]);
    let hydra = bf(&s, P0, &RAMPANT_REJUVENATOR);
    assert_eq!(pt(&s, hydra), (2, 2));
    let s = resolve_top(&murder(&s, hydra));
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards {
            candidates, max, ..
        },
        ..
    }) = &s.pending
    else {
        panic!("{:?}", s.pending)
    };
    assert_eq!((*max, candidates.len()), (2, 3));
    let lands = vec![
        find_in_library(&s, P0, &FOREST).unwrap(),
        find_in_library(&s, P0, &ISLAND).unwrap(),
    ];
    let t = choose(&s, P0, lands);
    assert!(
        !t.object(bf(&t, P0, &FOREST)).unwrap().tapped
            && !t.object(bf(&t, P0, &ISLAND)).unwrap().tapped
    );
    let t = choose(&s, P0, vec![]);
    assert_eq!(t.player(P0).library.len(), 4);
}

/// Silkguard: counters on up to X of your creatures, then hexproof for your
/// Auras, Equipment and modified creatures (the ones just given a counter
/// too), not the rest.
#[test]
fn silkguard_protects_what_is_modified() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[SILKGUARD])
        .battlefield(P0, &[GRIZZLY_BEARS, MEMNITE, LLANOWAR_ELVES, BONESPLITTER])
        .battlefield(P1, &[HILL_GIANT])
        .counters(P1, &HILL_GIANT, PLUS, 1)
        .attached(P0, &HOLY_STRENGTH, P0, &LLANOWAR_ELVES)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let elves = bf(&s, P0, &LLANOWAR_ELVES);
    let hexproof = |s: &GameState, player, card: &OracleId| {
        s.has_keyword(bf(s, player, card), Keyword::Hexproof)
    };
    let two = GameAction::cast(P0, s.find_in_hand(P0, &SILKGUARD).unwrap())
        .targets(vec![Target::Object(bears), Target::Object(elves)])
        .x(1)
        .payment(Payment::from_pool())
        .build();
    assert!(apply(&s, two, &ApplyFlags::NONE).is_err(), "at most X");
    let target = vec![Target::Object(bears)];
    let t = cast_x(&s, P0, &SILKGUARD, target, 1, Payment::from_pool());
    let t = resolve_top(&t);
    assert_eq!(plus(&t, bears), 1);
    for card in [GRIZZLY_BEARS, LLANOWAR_ELVES, BONESPLITTER, HOLY_STRENGTH] {
        assert!(hexproof(&t, P0, &card));
    }
    assert!(!hexproof(&t, P0, &MEMNITE));
    assert!(!hexproof(&t, P1, &HILL_GIANT));
    // X = 0 still gives hexproof.
    let t = cast_x(&s, P0, &SILKGUARD, vec![], 0, Payment::from_pool());
    let t = resolve_top(&t);
    assert!(hexproof(&t, P0, &LLANOWAR_ELVES) && !hexproof(&t, P0, &GRIZZLY_BEARS));
}

/// Tanuki Transplanter: {G} equal to the attacker's power, itself or the
/// equipped creature, kept until end of turn.
#[test]
fn tanuki_transplanter_adds_green_for_the_attackers_power() {
    let green = |s: &GameState| {
        let s = resolve_top(s);
        let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
        s.player(P0).mana_pool.get(ManaType::Green)
    };
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[TANUKI_TRANSPLANTER, HILL_GIANT])
        .build();
    let tanuki = bf(&s, P0, &TANUKI_TRANSPLANTER);
    let giant = bf(&s, P0, &HILL_GIANT);
    assert_eq!(green(&attack(&s, P0, &[tanuki, giant], P1)), 2);
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[HILL_GIANT])
        .attached(P0, &TANUKI_TRANSPLANTER, P0, &HILL_GIANT)
        .build();
    let giant = bf(&s, P0, &HILL_GIANT);
    assert_eq!(green(&attack(&s, P0, &[giant], P1)), 3);
}

/// Tanuki Transplanter's reconfigure: attached it isn't a creature.
#[test]
fn tanuki_transplanter_reconfigures() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[TANUKI_TRANSPLANTER, HILL_GIANT])
        .build();
    let tanuki = bf(&s, P0, &TANUKI_TRANSPLANTER);
    let giant = Target::Object(bf(&s, P0, &HILL_GIANT));
    assert!(s.is_creature(tanuki));
    let s = use_ability(&s, P0, &TANUKI_TRANSPLANTER, "Reconfigure", vec![giant]);
    let s = resolve_top(&s.unwrap());
    assert!(!s.is_creature(tanuki));
    let s = use_ability(&s, P0, &TANUKI_TRANSPLANTER, "Unattach", vec![]);
    assert!(resolve_top(&s.unwrap()).is_creature(tanuki));
}
