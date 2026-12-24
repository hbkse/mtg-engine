//! Behaviour tests for the white Phyrexia: All Will Be One (ONE) cards, each
//! checked against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Jawbone Duelist: double strike and toxic 1: its combat damage to a
/// player gives a poison counter in each combat damage step (rules
/// 702.4b, 702.164c).
#[test]
fn jawbone_duelist_gives_a_poison_counter_in_each_damage_step() {
    let s = Scenario::new().battlefield(P0, &[JAWBONE_DUELIST]).build();
    let duelist = s.find_on_battlefield(P0, &JAWBONE_DUELIST).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[duelist], P1);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P1).poison(), 2, "one in each damage step");
}

/// Apostle of Invasion: corrupted: it has double strike only while an
/// opponent has three or more poison counters.
#[test]
fn apostle_of_invasion_has_double_strike_while_an_opponent_is_corrupted() {
    let mut s = Scenario::new()
        .battlefield(P0, &[APOSTLE_OF_INVASION])
        .build();
    let apostle = s.find_on_battlefield(P0, &APOSTLE_OF_INVASION).unwrap();
    assert!(s.has_keyword(apostle, Keyword::Flying));
    s.player_mut(P1).set_poison(2);
    assert!(!s.has_keyword(apostle, Keyword::DoubleStrike));
    s.player_mut(P1).set_poison(3);
    assert!(s.has_keyword(apostle, Keyword::DoubleStrike));
    s.player_mut(P1).set_poison(0);
    s.player_mut(P0).set_poison(5);
    assert!(
        !s.has_keyword(apostle, Keyword::DoubleStrike),
        "its controller's counters don't count"
    );
}

/// The Fair Basilica: "This land enters tapped." and "{T}: Add {W}."
#[test]
fn the_fair_basilica_enters_tapped_and_taps_for_white() {
    let s = Scenario::new().hand(P0, &[THE_FAIR_BASILICA]).build();
    let s = play_land(&s, P0, &THE_FAIR_BASILICA);
    let land = s.find_on_battlefield(P0, &THE_FAIR_BASILICA).unwrap();
    assert!(s.object(land).unwrap().tapped);

    let s = Scenario::new()
        .battlefield(P0, &[THE_FAIR_BASILICA])
        .build();
    let land = s.find_on_battlefield(P0, &THE_FAIR_BASILICA).unwrap();
    let index = 1; // the mana ability carries no text
    let s = activate(&s, P0, land, index, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::White), 1);
}

/// The Fair Basilica: "{1}{W}, {T}, Sacrifice this land: Draw a card."
#[test]
fn the_fair_basilica_sacrifices_to_draw() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_FAIR_BASILICA])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 1)
        .library(P0, &[ISLAND, ISLAND])
        .build();
    let land = s.find_on_battlefield(P0, &THE_FAIR_BASILICA).unwrap();
    let hand = s.player(P0).hand.len();
    let index = ability_index(&s, land, "Draw a card");
    let s = activate(&s, P0, land, index, vec![], Payment::from_pool()).unwrap();
    assert!(
        s.find_on_battlefield(P0, &THE_FAIR_BASILICA).is_none(),
        "sacrificed as a cost"
    );
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), hand + 1);

    // Without the mana the cost can't be paid.
    let s = Scenario::new()
        .battlefield(P0, &[THE_FAIR_BASILICA])
        .build();
    let land = s.find_on_battlefield(P0, &THE_FAIR_BASILICA).unwrap();
    let index = ability_index(&s, land, "Draw a card");
    assert!(activate(&s, P0, land, index, vec![], Payment::from_pool()).is_err());
}

/// Goldwarden's Helm: "For Mirrodin! Equipped creature gets +0/+1. Equip
/// {1}{W}."
#[test]
fn goldwardens_helm_comes_with_a_rebel_and_gives_toughness() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[GOLDWARDENS_HELM])
        .mana(P0, ManaType::White, 5)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &GOLDWARDENS_HELM,
        vec![],
        Payment::from_pool(),
    )));
    let helm = s.find_on_battlefield(P0, &GOLDWARDENS_HELM).unwrap();
    let rebel = s.object(helm).unwrap().attached_to.expect("attached");
    assert_eq!(s.characteristics(rebel).unwrap().name, "Rebel Token");
    assert_eq!((s.power(rebel), s.toughness(rebel)), (Some(2), Some(3)));
    // Equip {1}{W} moves it to the Bear.
    let i = s
        .abilities_of(helm)
        .iter()
        .position(|a| matches!(a, Ability::Equip(_)))
        .unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            helm,
            i,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.object(helm).unwrap().attached_to, Some(bear));
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(2), Some(3)));
    assert_eq!(s.toughness(rebel), Some(2));
}

/// The Eternal Wanderer: "No more than one creature can attack The Eternal
/// Wanderer each combat. +1: Exile up to one target artifact or creature.
/// Return that card to the battlefield under its owner's control at the
/// beginning of that player's next end step. 0: Create a 2/2 white Samurai
/// creature token with double strike. −4: For each player, choose a
/// creature that player controls. Each player sacrifices all creatures
/// they control not chosen this way."
#[test]
fn the_eternal_wanderer_samurai_and_one_creature_each() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_ETERNAL_WANDERER])
        .build();
    let wanderer = s.find_on_battlefield(P0, &THE_ETERNAL_WANDERER).unwrap();
    let i = ability_index(&s, wanderer, "0: Create");
    let s = resolve_top(&activate(&s, P0, wanderer, i, vec![], Payment::default()).unwrap());
    let samurai = s.find_on_battlefield_named(P0, "Samurai Token").unwrap();
    assert!(s.has_keyword(samurai, Keyword::DoubleStrike));
    assert_eq!(
        s.object(wanderer).unwrap().counter(&CounterKind::Loyalty),
        5
    );

    // −4: you choose one creature of each player; the rest are sacrificed.
    let s = Scenario::new()
        .battlefield(P0, &[THE_ETERNAL_WANDERER, BEAR_CUB, SAVANNAH_LIONS])
        .battlefield(P1, &[GRIZZLY_BEARS, SIEGE_WURM])
        .build();
    let wanderer = s.find_on_battlefield(P0, &THE_ETERNAL_WANDERER).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let wurm = s.find_on_battlefield(P1, &SIEGE_WURM).unwrap();
    let i = ability_index(&s, wanderer, "For each player");
    let s = resolve_top(&activate(&s, P0, wanderer, i, vec![], Payment::default()).unwrap());
    let s = choose(&s, P0, vec![lions]);
    let s = choose(&s, P0, vec![wurm]);
    assert!(s.find_on_battlefield(P0, &SAVANNAH_LIONS).is_some());
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
    assert!(s.find_on_battlefield(P1, &SIEGE_WURM).is_some());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());

    // No more than one creature can attack it.
    let s = Scenario::new()
        .battlefield(P0, &[THE_ETERNAL_WANDERER])
        .battlefield(P1, &[BEAR_CUB, SAVANNAH_LIONS])
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .build();
    let wanderer = s.find_on_battlefield(P0, &THE_ETERNAL_WANDERER).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let both = |target: AttackTarget| {
        GameAction::declare_attackers(
            P1,
            vec![
                AttackDeclaration {
                    attacker: bear,
                    target: AttackTarget::Planeswalker(wanderer),
                },
                AttackDeclaration {
                    attacker: lions,
                    target,
                },
            ],
        )
        .build()
    };
    assert!(
        apply(
            &s,
            both(AttackTarget::Planeswalker(wanderer)),
            &ApplyFlags::NONE
        )
        .is_err()
    );
    assert!(apply(&s, both(AttackTarget::Player(P0)), &ApplyFlags::NONE).is_ok());
}

/// Elesh Norn, Mother of Machines: "If a permanent entering causes a
/// triggered ability of a permanent you control to trigger, that ability
/// triggers an additional time. Permanents entering don't cause abilities
/// of permanents your opponents control to trigger."
#[test]
fn elesh_norn_doubles_your_enter_triggers_and_stops_your_opponents() {
    let s = Scenario::new()
        .battlefield(P0, &[ELESH_NORN_MOTHER_OF_MACHINES])
        .battlefield(P1, &[SOUL_WARDEN])
        .hand(P0, &[THRABEN_INSPECTOR])
        .mana(P0, ManaType::White, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &THRABEN_INSPECTOR,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&resolve_top(&s));
    let clues = s
        .permanents()
        .filter(|o| o.controller == P0 && s.characteristics(o.id).unwrap().name == "Clue Token")
        .count();
    assert_eq!(clues, 2, "investigated twice");
    assert_eq!(s.player(P1).life, 20, "Soul Warden didn't trigger");
}

fn oil_counter() -> CounterKind {
    CounterKind::Named("oil".into())
}

/// Whether the action is refused.
fn refused(s: &GameState, action: GameAction) -> bool {
    apply(s, action, &ApplyFlags::NONE).is_err()
}

/// Whether `player`'s `id` has toxic (total toxic value of at least 1).
fn has_toxic(s: &GameState, player: PlayerId, id: ObjectId) -> bool {
    s.objects_matching(&ObjectFilter::creature().with_toxic(), player, None)
        .contains(&id)
}

/// How many Phyrexian Mite tokens `player` controls.
fn mites(s: &GameState, player: PlayerId) -> usize {
    s.permanents()
        .filter(|o| o.controller == player && o.card.name == "Phyrexian Mite Token")
        .count()
}

/// Whether a "you may" is waiting for an answer.
fn is_optional(s: &GameState) -> bool {
    matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Optional { .. },
            ..
        })
    )
}

/// Casts `card` choosing `modes` (in printed order) with `targets`, and
/// resolves it.
fn cast_modes(
    s: &GameState,
    card: &OracleId,
    modes: Vec<usize>,
    targets: Vec<Target>,
) -> Result<GameState, InvalidAction> {
    let id = s.find_in_hand(P0, card).unwrap();
    apply(
        s,
        GameAction::cast(P0, id)
            .targets(targets)
            .modes(modes)
            .payment(Payment::from_pool())
            .build(),
        &ApplyFlags::NONE,
    )
    .map(|s| resolve_top(&s))
}

/// Against All Odds: choose one or both: blink your artifact or creature
/// (returns as a new object, so without its counters); return an artifact or
/// creature card with mana value 3 or less from your graveyard.
#[test]
fn against_all_odds_blinks_and_returns_a_cheap_card() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB])
        .counters(P0, &GRIZZLY_BEARS, oil_counter(), 1)
        .graveyard(P0, &[SOL_RING, SERRA_ANGEL])
        .hand(P0, &[AGAINST_ALL_ODDS])
        .mana(P0, ManaType::White, 4)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let ring = s.find_in_graveyard(P0, &SOL_RING).unwrap();
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();

    let both = cast_modes(
        &s,
        &AGAINST_ALL_ODDS,
        vec![0, 1],
        vec![Target::Object(bears), Target::Object(ring)],
    )
    .unwrap();
    let new_bears = both.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(both.object(new_bears).unwrap().counter(&oil_counter()), 0);
    assert!(both.find_on_battlefield(P0, &SOL_RING).is_some());

    let blink_only =
        cast_modes(&s, &AGAINST_ALL_ODDS, vec![0], vec![Target::Object(bears)]).unwrap();
    assert!(blink_only.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(blink_only.find_in_graveyard(P0, &SOL_RING).is_some());

    let reanimate_only =
        cast_modes(&s, &AGAINST_ALL_ODDS, vec![1], vec![Target::Object(ring)]).unwrap();
    assert!(reanimate_only.find_on_battlefield(P0, &SOL_RING).is_some());

    // Refused: an opponent's creature to blink, a card with mana value 5.
    assert!(
        cast_modes(&s, &AGAINST_ALL_ODDS, vec![0], vec![Target::Object(cub)]).is_err(),
        "your own artifact or creature"
    );
    assert!(
        cast_modes(&s, &AGAINST_ALL_ODDS, vec![1], vec![Target::Object(angel)]).is_err(),
        "mana value 3 or less"
    );
}

/// Annex Sentry: toxic 1; its enters trigger exiles an artifact or creature
/// an opponent controls with mana value 3 or less until it leaves.
#[test]
fn annex_sentry_exiles_until_it_leaves_the_battlefield() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB, GIANT_SPIDER])
        .hand(P0, &[ANNEX_SENTRY, MURDER])
        .mana(P0, ManaType::White, 3)
        .mana(P0, ManaType::Black, 3)
        .build();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let spider = s.find_on_battlefield(P1, &GIANT_SPIDER).unwrap();
    let s = resolve_top(&cast(&s, P0, &ANNEX_SENTRY, vec![], Payment::from_pool()));
    let sentry = s.find_on_battlefield(P0, &ANNEX_SENTRY).unwrap();
    assert!(has_toxic(&s, P0, sentry));
    for illegal in [mine, spider] {
        assert!(
            refused(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![Target::Object(illegal)],
                }
            ),
            "an opponent's permanent with mana value 3 or less"
        );
    }
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(cub)]));
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    assert!(
        s.exile
            .iter()
            .any(|id| s.object(*id).unwrap().card.name == "Bear Cub")
    );

    // It returns when the Sentry leaves the battlefield.
    let s = resolve_top(&cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(sentry)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &ANNEX_SENTRY).is_none());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
}

/// Basilica Shepherd: flying; when it enters, two Mites.
#[test]
fn basilica_shepherd_makes_two_mites() {
    let s = Scenario::new()
        .hand(P0, &[BASILICA_SHEPHERD])
        .mana(P0, ManaType::White, 5)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &BASILICA_SHEPHERD,
        vec![],
        Payment::from_pool(),
    )));
    let shepherd = s.find_on_battlefield(P0, &BASILICA_SHEPHERD).unwrap();
    assert!(s.has_keyword(shepherd, Keyword::Flying));
    assert_eq!(mites(&s, P0), 2);
}

/// Bladed Ambassador: enters with an oil counter; "{1}, Remove an oil
/// counter from this creature: This creature gains indestructible until end
/// of turn."
#[test]
fn bladed_ambassador_removes_oil_for_indestructible() {
    let s = Scenario::new()
        .hand(P0, &[BLADED_AMBASSADOR])
        .mana(P0, ManaType::White, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BLADED_AMBASSADOR,
        vec![],
        Payment::from_pool(),
    ));
    let ambassador = s.find_on_battlefield(P0, &BLADED_AMBASSADOR).unwrap();
    assert_eq!(s.object(ambassador).unwrap().counter(&oil_counter()), 1);
    assert!(!s.has_keyword(ambassador, Keyword::Indestructible));
    let index = ability_index(&s, ambassador, "indestructible");
    let s =
        resolve_top(&activate(&s, P0, ambassador, index, vec![], Payment::from_pool()).unwrap());
    assert!(s.has_keyword(ambassador, Keyword::Indestructible));
    assert_eq!(s.object(ambassador).unwrap().counter(&oil_counter()), 0);
    // With no oil counter left it can't be activated again.
    assert!(activate(&s, P0, ambassador, index, vec![], Payment::from_pool()).is_err());
}

/// Charge of the Mites: choose one: damage equal to the number of creatures
/// you control to a creature or planeswalker; or two Mites.
#[test]
fn charge_of_the_mites_damages_by_creature_count_or_makes_mites() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, BEAR_CUB])
        .battlefield(P1, &[GIANT_SPIDER])
        .hand(P0, &[CHARGE_OF_THE_MITES])
        .mana(P0, ManaType::White, 3)
        .build();
    let spider = s.find_on_battlefield(P1, &GIANT_SPIDER).unwrap();
    let id = s.find_in_hand(P0, &CHARGE_OF_THE_MITES).unwrap();
    let damage = resolve_top(&act(
        &s,
        GameAction::cast(P0, id)
            .targets(vec![Target::Object(spider)])
            .mode(0)
            .payment(Payment::from_pool())
            .build(),
    ));
    assert_eq!(damage.object(spider).unwrap().damage, 2, "two creatures");
    // A player isn't a legal target.
    assert!(
        refused(
            &s,
            GameAction::cast(P0, id)
                .targets(vec![Target::Player(P1)])
                .mode(0)
                .payment(Payment::from_pool())
                .build()
        ),
        "creature or planeswalker"
    );
    let tokens = resolve_top(&act(
        &s,
        GameAction::cast(P0, id)
            .mode(1)
            .payment(Payment::from_pool())
            .build(),
    ));
    assert_eq!(mites(&tokens, P0), 2);
}

/// Compleat Devotion: +2/+2 until end of turn; draw a card if the creature
/// has toxic.
#[test]
fn compleat_devotion_draws_only_for_toxic() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, JAWBONE_DUELIST])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[COMPLEAT_DEVOTION])
        .library(P0, &[ISLAND, ISLAND])
        .mana(P0, ManaType::White, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let duelist = s.find_on_battlefield(P0, &JAWBONE_DUELIST).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let hand = s.player(P0).hand.len();
    let plain = resolve_top(&cast(
        &s,
        P0,
        &COMPLEAT_DEVOTION,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(plain.power(bears), Some(4));
    assert_eq!(plain.player(P0).hand.len(), hand - 1, "no card drawn");
    let toxic = resolve_top(&cast(
        &s,
        P0,
        &COMPLEAT_DEVOTION,
        vec![Target::Object(duelist)],
        Payment::from_pool(),
    ));
    assert_eq!(toxic.power(duelist), Some(3));
    assert_eq!(toxic.player(P0).hand.len(), hand, "drew a card");
    assert!(
        try_cast(
            &s,
            P0,
            &COMPLEAT_DEVOTION,
            vec![Target::Object(cub)],
            Payment::from_pool()
        )
        .is_err(),
        "a creature you control"
    );
}

/// Crawling Chorus: toxic 1; when it dies, a Mite.
#[test]
fn crawling_chorus_leaves_a_mite_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[CRAWLING_CHORUS])
        .hand(P0, &[MURDER])
        .mana(P0, ManaType::Black, 3)
        .build();
    let chorus = s.find_on_battlefield(P0, &CRAWLING_CHORUS).unwrap();
    assert!(has_toxic(&s, P0, chorus));
    let s = cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(chorus)],
        Payment::from_pool(),
    );
    let s = resolve_top(&resolve_top(&s));
    assert!(s.find_in_graveyard(P0, &CRAWLING_CHORUS).is_some());
    assert_eq!(mites(&s, P0), 1);
}

/// Duelist of Deep Faith: toxic 1; first strike during your turn only.
#[test]
fn duelist_of_deep_faith_has_first_strike_on_your_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[DUELIST_OF_DEEP_FAITH])
        .build();
    let duelist = s.find_on_battlefield(P0, &DUELIST_OF_DEEP_FAITH).unwrap();
    assert!(has_toxic(&s, P0, duelist));
    assert!(s.has_keyword(duelist, Keyword::FirstStrike));
    let theirs = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[DUELIST_OF_DEEP_FAITH])
        .build();
    let duelist = theirs
        .find_on_battlefield(P0, &DUELIST_OF_DEEP_FAITH)
        .unwrap();
    assert!(!theirs.has_keyword(duelist, Keyword::FirstStrike));
}

/// Flensing Raptor: flying, toxic 1; when it enters, another target creature
/// you control with toxic gets +1/+1 and flying until end of turn.
#[test]
fn flensing_raptor_boosts_another_creature_with_toxic() {
    let s = Scenario::new()
        .battlefield(P0, &[JAWBONE_DUELIST, GRIZZLY_BEARS])
        .battlefield(P1, &[CRAWLING_CHORUS])
        .hand(P0, &[FLENSING_RAPTOR])
        .mana(P0, ManaType::White, 3)
        .build();
    let duelist = s.find_on_battlefield(P0, &JAWBONE_DUELIST).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &CRAWLING_CHORUS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FLENSING_RAPTOR,
        vec![],
        Payment::from_pool(),
    ));
    let raptor = s.find_on_battlefield(P0, &FLENSING_RAPTOR).unwrap();
    assert!(s.has_keyword(raptor, Keyword::Flying));
    assert!(has_toxic(&s, P0, raptor));
    for illegal in [raptor, bears, theirs] {
        assert!(
            refused(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![Target::Object(illegal)],
                }
            ),
            "another creature you control with toxic"
        );
    }
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(duelist)]));
    assert_eq!(s.power(duelist), Some(2));
    assert!(s.has_keyword(duelist, Keyword::Flying));
}

/// Incisor Glider: flying; corrupted: when it attacks, if an opponent has
/// three or more poison counters, creatures you control get +1/+1.
#[test]
fn incisor_glider_pumps_the_team_only_when_corrupted() {
    for (poison, pumped) in [(2, false), (3, true)] {
        let mut s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[INCISOR_GLIDER, GRIZZLY_BEARS])
            .build();
        s.player_mut(P1).set_poison(poison);
        let glider = s.find_on_battlefield(P0, &INCISOR_GLIDER).unwrap();
        let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
        let s = attack(&s, P0, &[glider], P1);
        assert_eq!(s.stack.len(), usize::from(pumped));
        let s = if pumped { resolve_top(&s) } else { s };
        assert_eq!(s.power(bears), Some(if pumped { 3 } else { 2 }));
        assert_eq!(s.power(glider), Some(if pumped { 2 } else { 1 }));
    }
}

/// Indoctrination Attendant: toxic 1; when it enters, you may return another
/// permanent you control to hand; if you do, a Mite.
#[test]
fn indoctrination_attendant_returns_a_permanent_for_a_mite() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[INDOCTRINATION_ATTENDANT])
        .mana(P0, ManaType::White, 4)
        .build();
    let asked = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &INDOCTRINATION_ATTENDANT,
        vec![],
        Payment::from_pool(),
    )));
    assert!(is_optional(&asked));
    let declined = option(&asked, P0, 0);
    assert_eq!(mites(&declined, P0), 0);
    assert!(declined.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    let accepted = option(&asked, P0, 1);
    assert!(accepted.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(mites(&accepted, P0), 1);
}

/// Indoctrination Attendant with another permanent to choose from: the
/// choice is the player's.
#[test]
fn indoctrination_attendant_lets_you_choose_which_permanent() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, BEAR_CUB])
        .hand(P0, &[INDOCTRINATION_ATTENDANT])
        .mana(P0, ManaType::White, 4)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let asked = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &INDOCTRINATION_ATTENDANT,
        vec![],
        Payment::from_pool(),
    )));
    let chosen = option(&asked, P0, 1);
    let chosen = choose(&chosen, P0, vec![cub]);
    assert!(chosen.find_in_hand(P0, &BEAR_CUB).is_some());
    assert!(chosen.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(mites(&chosen, P0), 1);
}

/// Indoctrination Attendant alone: nothing else to return, so no Mite.
#[test]
fn indoctrination_attendant_alone_makes_no_mite() {
    let s = Scenario::new()
        .hand(P0, &[INDOCTRINATION_ATTENDANT])
        .mana(P0, ManaType::White, 4)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &INDOCTRINATION_ATTENDANT,
        vec![],
        Payment::from_pool(),
    )));
    let s = if is_optional(&s) {
        option(&s, P0, 1)
    } else {
        s
    };
    assert_eq!(mites(&s, P0), 0);
    assert!(
        s.find_on_battlefield(P0, &INDOCTRINATION_ATTENDANT)
            .is_some()
    );
}

/// Infested Fleshcutter: equipped creature gets +2/+0; whenever it attacks,
/// a Mite. Equip {2}{W}.
#[test]
fn infested_fleshcutter_pumps_and_makes_a_mite_on_attack() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &INFESTED_FLESHCUTTER, P0, &GRIZZLY_BEARS)
        .step(Step::DeclareAttackers)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(s.power(bears), Some(4));
    let s = attack(&s, P0, &[bears], P1);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(mites(&s, P0), 1);
    // Unequipped, there is no trigger.
    let bare = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, INFESTED_FLESHCUTTER])
        .step(Step::DeclareAttackers)
        .build();
    let bears = bare.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let bare = attack(&bare, P0, &[bears], P1);
    assert!(bare.stack.is_empty());
}

/// Kemba, Kha Enduring: whenever Kemba or another Cat you control enters,
/// attach up to one target Equipment you control to that creature; equipped
/// creatures you control get +1/+1.
#[test]
fn kemba_attaches_equipment_to_cats_that_enter() {
    let build = || {
        Scenario::new()
            .battlefield(P0, &[ANCESTRAL_BLADE])
            .hand(P0, &[KEMBA_KHA_ENDURING])
            .mana(P0, ManaType::White, 2)
            .build()
    };
    let s = build();
    let blade = s.find_on_battlefield(P0, &ANCESTRAL_BLADE).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &KEMBA_KHA_ENDURING,
        vec![],
        Payment::from_pool(),
    ));
    let kemba = s.find_on_battlefield(P0, &KEMBA_KHA_ENDURING).unwrap();
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(blade)]));
    assert_eq!(s.object(blade).unwrap().attached_to, Some(kemba));
    // 2/2 plus +1/+1 from the Equipment and +1/+1 from Kemba herself.
    assert_eq!(s.power(kemba), Some(4));

    // "Up to one": none is fine.
    let s = resolve_top(&cast(
        &build(),
        P0,
        &KEMBA_KHA_ENDURING,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![]));
    let blade = s.find_on_battlefield(P0, &ANCESTRAL_BLADE).unwrap();
    assert_eq!(s.object(blade).unwrap().attached_to, None);
}

/// Kemba: a Cat token she makes gets the Equipment; a non-Cat doesn't
/// trigger her. "{3}{W}{W}: Create a 2/2 white Cat creature token."
#[test]
fn kemba_triggers_for_cats_only_and_makes_cat_tokens() {
    let s = Scenario::new()
        .battlefield(P0, &[KEMBA_KHA_ENDURING, ANCESTRAL_BLADE])
        .mana(P0, ManaType::White, 5)
        .build();
    let kemba = s.find_on_battlefield(P0, &KEMBA_KHA_ENDURING).unwrap();
    let blade = s.find_on_battlefield(P0, &ANCESTRAL_BLADE).unwrap();
    let index = ability_index(&s, kemba, "Create a 2/2 white Cat");
    let s = resolve_top(&activate(&s, P0, kemba, index, vec![], Payment::from_pool()).unwrap());
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(blade)]));
    let cat = s.find_on_battlefield_named(P0, "Cat Token").unwrap();
    assert_eq!(s.object(blade).unwrap().attached_to, Some(cat));

    // A non-Cat entering doesn't trigger her.
    let s = Scenario::new()
        .battlefield(P0, &[KEMBA_KHA_ENDURING])
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert!(s.pending.is_none() && s.stack.is_empty());
}

/// Leonin Lightbringer: ward {2}; +1/+1 while equipped.
#[test]
fn leonin_lightbringer_grows_while_equipped() {
    let bare = Scenario::new()
        .battlefield(P0, &[LEONIN_LIGHTBRINGER])
        .build();
    let lightbringer = bare.find_on_battlefield(P0, &LEONIN_LIGHTBRINGER).unwrap();
    assert_eq!(bare.power(lightbringer), Some(3));
    let equipped = Scenario::new()
        .battlefield(P0, &[LEONIN_LIGHTBRINGER])
        .attached(P0, &INFESTED_FLESHCUTTER, P0, &LEONIN_LIGHTBRINGER)
        .build();
    let lightbringer = equipped
        .find_on_battlefield(P0, &LEONIN_LIGHTBRINGER)
        .unwrap();
    // +2/+0 from the Equipment, +1/+1 from itself.
    assert_eq!(equipped.power(lightbringer), Some(6));
    assert_eq!(equipped.toughness(lightbringer), Some(3));
}

/// The fastlands enter tapped only with three or more other lands.
#[test]
fn fastlands_enter_tapped_with_three_or_more_other_lands() {
    for (fast, other_lands, tapped) in [
        (BLACKCLEAVE_CLIFFS, 2, false),
        (COPPERLINE_GORGE, 3, true),
        (DARKSLICK_SHORES, 2, false),
        (RAZORVERGE_THICKET, 3, true),
        (SEACHROME_COAST, 0, false),
    ] {
        let s = Scenario::new()
            .battlefield(P0, &vec![ISLAND; other_lands])
            .hand(P0, std::slice::from_ref(&fast))
            .build();
        let s = play_land(&s, P0, &fast);
        let land = s.find_on_battlefield(P0, &fast).unwrap();
        assert_eq!(s.object(land).unwrap().tapped, tapped);
    }
}

/// Each fastland taps for its two colors.
#[test]
fn fastlands_tap_for_either_color() {
    for (fast, colors) in [
        (BLACKCLEAVE_CLIFFS, [ManaType::Black, ManaType::Red]),
        (COPPERLINE_GORGE, [ManaType::Red, ManaType::Green]),
        (DARKSLICK_SHORES, [ManaType::Blue, ManaType::Black]),
        (RAZORVERGE_THICKET, [ManaType::Green, ManaType::White]),
        (SEACHROME_COAST, [ManaType::White, ManaType::Blue]),
    ] {
        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(&fast))
            .build();
        let land = s.find_on_battlefield(P0, &fast).unwrap();
        let mut options = s.mana_choices(land, 1);
        options.sort_by_key(|m| format!("{m:?}"));
        let mut expected = colors.to_vec();
        expected.sort_by_key(|m| format!("{m:?}"));
        assert_eq!(options, expected);
    }
}

/// The Spheres enter tapped, tap for their color, and sacrifice to draw.
#[test]
fn the_spheres_tap_for_their_color_and_sacrifice_to_draw() {
    for (sphere, color) in [
        (THE_AUTONOMOUS_FURNACE, ManaType::Red),
        (THE_DROSS_PITS, ManaType::Black),
        (THE_HUNTER_MAZE, ManaType::Green),
        (THE_SURGICAL_BAY, ManaType::Blue),
    ] {
        let s = Scenario::new()
            .hand(P0, std::slice::from_ref(&sphere))
            .build();
        let s = play_land(&s, P0, &sphere);
        let land = s.find_on_battlefield(P0, &sphere).unwrap();
        assert!(s.object(land).unwrap().tapped, "enters tapped");

        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(&sphere))
            .mana(P0, color, 1)
            .mana(P0, ManaType::Colorless, 1)
            .library(P0, &[ISLAND, ISLAND])
            .build();
        let land = s.find_on_battlefield(P0, &sphere).unwrap();
        let tapped = activate(&s, P0, land, 1, vec![], Payment::from_pool()).unwrap();
        assert_eq!(tapped.player(P0).mana_pool.get(color), 2);
        let index = ability_index(&s, land, "Draw a card");
        let hand = s.player(P0).hand.len();
        let s = resolve_top(&activate(&s, P0, land, index, vec![], Payment::from_pool()).unwrap());
        assert_eq!(s.player(P0).hand.len(), hand + 1);
        assert!(s.find_on_battlefield(P0, &sphere).is_none());
    }
}

/// Resolves the stack until it's empty or a decision is pending.
fn resolve_all(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// Whether declaring `attacker` as an attacker (on P0's turn) is refused.
fn attack_refused(s: &GameState, attacker: ObjectId) -> bool {
    refused(
        s,
        GameAction::declare_attackers(
            P0,
            vec![AttackDeclaration {
                attacker,
                target: AttackTarget::Player(P1),
            }],
        )
        .build(),
    )
}

/// Mandible Justiciar: lifelink; whenever another artifact you control
/// enters, +1/+1 until end of turn.
#[test]
fn mandible_justiciar_grows_when_another_artifact_enters() {
    let s = Scenario::new()
        .battlefield(P0, &[MANDIBLE_JUSTICIAR])
        .hand(P0, &[SOL_RING, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 1)
        .mana(P0, ManaType::Green, 2)
        .build();
    let justiciar = s.find_on_battlefield(P0, &MANDIBLE_JUSTICIAR).unwrap();
    assert!(s.has_keyword(justiciar, Keyword::Lifelink));
    assert_eq!(s.power(justiciar), Some(2));
    // A nonartifact doesn't trigger it.
    let s = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert_eq!(s.power(justiciar), Some(2));
    let s = cast(&s, P0, &SOL_RING, vec![], Payment::from_pool());
    let s = resolve_all(&s);
    assert_eq!(s.power(justiciar), Some(3));
    assert_eq!(s.toughness(justiciar), Some(2));
    // An opponent's artifact doesn't either.
    let theirs = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[MANDIBLE_JUSTICIAR])
        .hand(P1, &[SOL_RING])
        .mana(P1, ManaType::Colorless, 1)
        .build();
    let justiciar = theirs.find_on_battlefield(P0, &MANDIBLE_JUSTICIAR).unwrap();
    let theirs = resolve_top(&cast(&theirs, P1, &SOL_RING, vec![], Payment::from_pool()));
    assert_eq!(theirs.power(justiciar), Some(2));
}

/// Mondrak, Glory Dominus: tokens you would create are doubled; "{1}{W/P}{W/P},
/// Sacrifice two other artifacts and/or creatures: Put an indestructible
/// counter on Mondrak."
#[test]
fn mondrak_doubles_tokens_and_sacrifices_for_an_indestructible_counter() {
    let s = Scenario::new()
        .battlefield(P0, &[MONDRAK_GLORY_DOMINUS])
        .hand(P0, &[CHARGE_OF_THE_MITES])
        .mana(P0, ManaType::White, 3)
        .build();
    let s = resolve_top(&act(
        &s,
        GameAction::cast(P0, s.find_in_hand(P0, &CHARGE_OF_THE_MITES).unwrap())
            .mode(1)
            .payment(Payment::from_pool())
            .build(),
    ));
    assert_eq!(mites(&s, P0), 4, "twice two Mites");

    // The opponent's tokens aren't doubled.
    let s = Scenario::new()
        .battlefield(P0, &[MONDRAK_GLORY_DOMINUS])
        .active_player(P1)
        .hand(P1, &[CHARGE_OF_THE_MITES])
        .mana(P1, ManaType::White, 3)
        .build();
    let s = resolve_top(&act(
        &s,
        GameAction::cast(P1, s.find_in_hand(P1, &CHARGE_OF_THE_MITES).unwrap())
            .mode(1)
            .payment(Payment::from_pool())
            .build(),
    ));
    assert_eq!(mites(&s, P1), 2);

    let s = Scenario::new()
        .battlefield(
            P0,
            &[MONDRAK_GLORY_DOMINUS, GRIZZLY_BEARS, BEAR_CUB, SOL_RING],
        )
        .mana(P0, ManaType::White, 3)
        .build();
    let mondrak = s.find_on_battlefield(P0, &MONDRAK_GLORY_DOMINUS).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    let index = ability_index(&s, mondrak, "indestructible counter");
    let pay = |sacrifice: Vec<ObjectId>, life: u32| Payment {
        additional: sacrifice
            .into_iter()
            .map(AdditionalCost::Sacrifice)
            .collect(),
        phyrexian_life: life,
        ..Payment::from_pool()
    };
    // One sacrifice isn't enough, nor is sacrificing Mondrak himself.
    assert!(activate(&s, P0, mondrak, index, vec![], pay(vec![bears], 0)).is_err());
    assert!(activate(&s, P0, mondrak, index, vec![], pay(vec![bears, mondrak], 0)).is_err());
    let paid =
        resolve_top(&activate(&s, P0, mondrak, index, vec![], pay(vec![bears, ring], 0)).unwrap());
    let indestructible = CounterKind::Named("indestructible".into());
    assert_eq!(paid.object(mondrak).unwrap().counter(&indestructible), 1);
    assert!(paid.has_keyword(mondrak, Keyword::Indestructible));
    assert!(paid.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    // Both Phyrexian symbols may be paid with life.
    let with_life = Scenario::new()
        .battlefield(P0, &[MONDRAK_GLORY_DOMINUS, GRIZZLY_BEARS, BEAR_CUB])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let mondrak = with_life
        .find_on_battlefield(P0, &MONDRAK_GLORY_DOMINUS)
        .unwrap();
    let bears = with_life.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = with_life.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let life = resolve_top(
        &activate(
            &with_life,
            P0,
            mondrak,
            index,
            vec![],
            pay(vec![bears, cub], 2),
        )
        .unwrap(),
    );
    assert_eq!(life.player(P0).life, 16);
    assert_eq!(life.object(mondrak).unwrap().counter(&indestructible), 1);
}

/// Norn's Wellspring: whenever a creature you control dies, scry 1 and put
/// an oil counter on it; "{1}, {T}, Remove two oil counters: Draw a card."
#[test]
fn norns_wellspring_scrys_and_draws_for_oil() {
    let s = Scenario::new()
        .battlefield(P0, &[NORNS_WELLSPRING, GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[MURDER])
        .library(P0, &[ISLAND, PLAINS])
        .mana(P0, ManaType::Black, 3)
        .build();
    let wellspring = s.find_on_battlefield(P0, &NORNS_WELLSPRING).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    // An opponent's creature dying doesn't trigger it.
    let theirs = cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    );
    let theirs = resolve_top(&theirs);
    assert!(theirs.stack.is_empty());
    assert_eq!(
        theirs.object(wellspring).unwrap().counter(&oil_counter()),
        0
    );
    // Its controller's creature does.
    let mine = cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let mine = resolve_all(&mine);
    let top = mine.player(P0).library[0];
    let mine = if matches!(
        mine.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ) {
        choose(&mine, P0, vec![top])
    } else {
        mine
    };
    assert_eq!(mine.object(wellspring).unwrap().counter(&oil_counter()), 1);

    // Two counters: draw a card; one counter isn't enough.
    let loaded = Scenario::new()
        .battlefield(P0, &[NORNS_WELLSPRING])
        .counters(P0, &NORNS_WELLSPRING, oil_counter(), 2)
        .library(P0, &[ISLAND])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let well = loaded.find_on_battlefield(P0, &NORNS_WELLSPRING).unwrap();
    let index = ability_index(&loaded, well, "Draw a card");
    let hand = loaded.player(P0).hand.len();
    let drawn =
        resolve_top(&activate(&loaded, P0, well, index, vec![], Payment::from_pool()).unwrap());
    assert_eq!(drawn.player(P0).hand.len(), hand + 1);
    assert_eq!(drawn.object(well).unwrap().counter(&oil_counter()), 0);
    let short = Scenario::new()
        .battlefield(P0, &[NORNS_WELLSPRING])
        .counters(P0, &NORNS_WELLSPRING, oil_counter(), 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let well = short.find_on_battlefield(P0, &NORNS_WELLSPRING).unwrap();
    assert!(activate(&short, P0, well, index, vec![], Payment::from_pool()).is_err());
}

/// Orthodoxy Enforcer: vigilance; +2/+0 as long as you control two or more
/// artifacts.
#[test]
fn orthodoxy_enforcer_needs_two_artifacts() {
    let one = Scenario::new()
        .battlefield(P0, &[ORTHODOXY_ENFORCER, SOL_RING])
        .battlefield(P1, &[SWOOPING_LOOKOUT, SWOOPING_LOOKOUT])
        .build();
    let enforcer = one.find_on_battlefield(P0, &ORTHODOXY_ENFORCER).unwrap();
    assert!(one.has_keyword(enforcer, Keyword::Vigilance));
    assert_eq!(
        one.power(enforcer),
        Some(2),
        "an opponent's artifacts don't count"
    );
    let two = Scenario::new()
        .battlefield(P0, &[ORTHODOXY_ENFORCER, SOL_RING, SWOOPING_LOOKOUT])
        .build();
    let enforcer = two.find_on_battlefield(P0, &ORTHODOXY_ENFORCER).unwrap();
    assert_eq!(two.power(enforcer), Some(4));
    assert_eq!(two.toughness(enforcer), Some(4));
}

/// Ossification: enchant basic land you control; when it enters, exile a
/// creature or planeswalker an opponent controls until it leaves.
#[test]
fn ossification_exiles_until_the_aura_leaves() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST, SOL_RING, GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB, FOREST, SOL_RING])
        .hand(P0, &[OSSIFICATION, STONE_RAIN])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Red, 3)
        .build();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let their_forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let their_ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    for illegal in [their_forest, ring, bears] {
        assert!(
            try_cast(
                &s,
                P0,
                &OSSIFICATION,
                vec![Target::Object(illegal)],
                Payment::from_pool()
            )
            .is_err(),
            "a basic land you control only"
        );
    }
    let s = resolve_top(&cast(
        &s,
        P0,
        &OSSIFICATION,
        vec![Target::Object(forest)],
        Payment::from_pool(),
    ));
    for illegal in [bears, their_ring] {
        assert!(
            refused(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![Target::Object(illegal)],
                }
            ),
            "a creature or planeswalker an opponent controls"
        );
    }
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(cub)]));
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    // The Aura leaving (its land is destroyed) returns the creature.
    let s = resolve_top(&cast(
        &s,
        P0,
        &STONE_RAIN,
        vec![Target::Object(forest)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &OSSIFICATION).is_none());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
}

/// Phyrexian Vindicator: flying; damage to it is prevented, and it deals
/// that much damage to any other target.
#[test]
fn phyrexian_vindicator_prevents_damage_and_redirects_it() {
    let s = Scenario::new()
        .battlefield(P0, &[PHYREXIAN_VINDICATOR])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P1, &[LIGHTNING_BOLT])
        .active_player(P1)
        .mana(P1, ManaType::Red, 1)
        .build();
    let vindicator = s.find_on_battlefield(P0, &PHYREXIAN_VINDICATOR).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert!(s.has_keyword(vindicator, Keyword::Flying));
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(vindicator)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert_eq!(s.object(vindicator).unwrap().damage, 0, "prevented");
    // The reflexive trigger: any other target, so not itself.
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    assert!(
        refused(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(vindicator)],
            }
        ),
        "any other target"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(cub)]));
    assert!(
        s.find_on_battlefield(P1, &BEAR_CUB).is_none(),
        "3 damage to a 2/2"
    );
    let _ = cub;
}

/// Planar Disruption: enchant artifact, creature, or planeswalker; it can't
/// attack or block and its activated abilities can't be activated.
#[test]
fn planar_disruption_stops_attacking_blocking_and_abilities() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, SOL_RING, FOREST])
        .hand(P0, &[PLANAR_DISRUPTION])
        .mana(P0, ManaType::White, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &PLANAR_DISRUPTION,
            vec![Target::Object(forest)],
            Payment::from_pool()
        )
        .is_err(),
        "not a land"
    );
    let on_creature = resolve_top(&cast(
        &s,
        P0,
        &PLANAR_DISRUPTION,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let at_attackers = advance_until(&on_creature, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    assert!(attack_refused(&at_attackers, bears));

    let on_artifact = resolve_top(&cast(
        &s,
        P0,
        &PLANAR_DISRUPTION,
        vec![Target::Object(ring)],
        Payment::from_pool(),
    ));
    assert!(activate(&on_artifact, P0, ring, 0, vec![], Payment::from_pool()).is_err());
    assert!(activate(&s, P0, ring, 0, vec![], Payment::from_pool()).is_ok());
}

/// Planar Disruption: it can't block either.
#[test]
fn planar_disruption_stops_blocking() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB])
        .attached(P0, &PLANAR_DISRUPTION, P0, &GRIZZLY_BEARS)
        .step(Step::DeclareAttackers)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = attack_as(&s, P1, cub);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(refused(
        &s,
        GameAction::declare_blockers(
            P0,
            vec![BlockDeclaration {
                blocker: bears,
                attacker: cub,
            }]
        )
        .build()
    ));
}

fn attack_as(s: &GameState, player: PlayerId, attacker: ObjectId) -> GameState {
    let defender = if player == P0 { P1 } else { P0 };
    attack(s, player, &[attacker], defender)
}

/// Plated Onslaught: affinity for artifacts; creatures you control get
/// +2/+1 until end of turn (only those there as it resolves).
#[test]
fn plated_onslaught_costs_less_and_pumps_the_creatures_there() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, SOL_RING, SWOOPING_LOOKOUT])
        .hand(P0, &[PLATED_ONSLAUGHT, BEAR_CUB])
        .mana(P0, ManaType::White, 3)
        .mana(P0, ManaType::Green, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lookout = s.find_on_battlefield(P0, &SWOOPING_LOOKOUT).unwrap();
    // {3}{W}{W} less two artifacts: {1}{W}{W}.
    let spell = cast(&s, P0, &PLATED_ONSLAUGHT, vec![], Payment::from_pool());
    // A creature entering later isn't affected (rule 611.2c).
    let after = resolve_top(&spell);
    assert_eq!(after.power(bears), Some(4));
    assert_eq!(after.toughness(bears), Some(3));
    assert_eq!(after.power(lookout), Some(3));
    let after = resolve_top(&cast(&after, P0, &BEAR_CUB, vec![], Payment::from_pool()));
    let cub = after.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!(after.power(cub), Some(2));
    // Without artifacts it costs the full {3}{W}{W}.
    let bare = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[PLATED_ONSLAUGHT])
        .mana(P0, ManaType::White, 3)
        .build();
    assert!(try_cast(&bare, P0, &PLATED_ONSLAUGHT, vec![], Payment::from_pool()).is_err());
}

/// Porcelain Zealot: at the beginning of combat on your turn, target
/// creature you control gets +1/+1, or +2/+2 if it has toxic.
#[test]
fn porcelain_zealot_pumps_more_for_toxic() {
    for (target, power) in [(GRIZZLY_BEARS, 3), (JAWBONE_DUELIST, 3)] {
        let s = Scenario::new()
            .battlefield(P0, &[PORCELAIN_ZEALOT, GRIZZLY_BEARS, JAWBONE_DUELIST])
            .build();
        let creature = s.find_on_battlefield(P0, &target).unwrap();
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::TriggerTargets { .. }))
        });
        let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(creature)]));
        // A 2/2 Bear gets +1/+1; a 1/1 Duelist with toxic gets +2/+2.
        assert_eq!(s.power(creature), Some(power), "{target:?}");
    }
}

/// Porcelain Zealot: only your own creature is a legal target.
#[test]
fn porcelain_zealot_targets_only_your_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[PORCELAIN_ZEALOT])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    assert!(refused(
        &s,
        GameAction::ChooseTargets {
            player: P0,
            targets: vec![Target::Object(cub)],
        }
    ));
}

/// Resistance Reunited: target creature gets +2/+2; equipped creatures you
/// control gain indestructible until end of turn.
#[test]
fn resistance_reunited_pumps_and_protects_equipped_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, BEAR_CUB])
        .attached(P0, &INFESTED_FLESHCUTTER, P0, &GRIZZLY_BEARS)
        .battlefield(P1, &[GIANT_SPIDER])
        .hand(P0, &[RESISTANCE_REUNITED])
        .mana(P0, ManaType::White, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let spider = s.find_on_battlefield(P1, &GIANT_SPIDER).unwrap();
    let after = resolve_top(&cast(
        &s,
        P0,
        &RESISTANCE_REUNITED,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert_eq!(after.power(cub), Some(4));
    assert!(after.has_keyword(bears, Keyword::Indestructible));
    assert!(
        !after.has_keyword(cub, Keyword::Indestructible),
        "not equipped"
    );
    // It may target any creature.
    let theirs = resolve_top(&cast(
        &s,
        P0,
        &RESISTANCE_REUNITED,
        vec![Target::Object(spider)],
        Payment::from_pool(),
    ));
    assert_eq!(theirs.power(spider), Some(4));
}

/// Sinew Dancer: "{3}{W}, {T}: Tap target creature." and, corrupted, "{W},
/// {T}: Tap target creature."
#[test]
fn sinew_dancer_taps_cheaply_only_when_corrupted() {
    let build = |poison| {
        let mut s = Scenario::new()
            .battlefield(P0, &[SINEW_DANCER])
            .battlefield(P1, &[BEAR_CUB])
            .mana(P0, ManaType::White, 1)
            .build();
        s.player_mut(P1).set_poison(poison);
        s
    };
    let s = build(2);
    let dancer = s.find_on_battlefield(P0, &SINEW_DANCER).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let corrupted = ability_index(&s, dancer, "Corrupted");
    let expensive = ability_index(&s, dancer, "{3}{W}, {T}");
    assert!(
        activate(
            &s,
            P0,
            dancer,
            corrupted,
            vec![Target::Object(cub)],
            Payment::from_pool()
        )
        .is_err(),
        "not corrupted"
    );
    assert!(
        activate(
            &s,
            P0,
            dancer,
            expensive,
            vec![Target::Object(cub)],
            Payment::from_pool()
        )
        .is_err(),
        "one mana can't pay {{3}}{{W}}"
    );
    let s = build(3);
    let dancer = s.find_on_battlefield(P0, &SINEW_DANCER).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            dancer,
            corrupted,
            vec![Target::Object(cub)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.object(cub).unwrap().tapped);
}

/// Sinew Dancer: the {3}{W} ability works without poison.
#[test]
fn sinew_dancer_taps_for_four_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[SINEW_DANCER])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::White, 4)
        .build();
    let dancer = s.find_on_battlefield(P0, &SINEW_DANCER).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let index = ability_index(&s, dancer, "{3}{W}, {T}");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            dancer,
            index,
            vec![Target::Object(cub)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.object(cub).unwrap().tapped);
}

/// Skrelv, Defector Mite: toxic 1, can't block; "{W/P}, {T}: Choose a color.
/// Another target creature you control gains toxic 1 and hexproof from that
/// color until end of turn. It can't be blocked by creatures of that color
/// this turn."
#[test]
fn skrelv_grants_toxic_hexproof_and_evasion_from_a_color() {
    let s = Scenario::new()
        .battlefield(P0, &[SKRELV_DEFECTOR_MITE, GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB, SAVANNAH_LIONS])
        .mana(P0, ManaType::White, 1)
        .build();
    let skrelv = s.find_on_battlefield(P0, &SKRELV_DEFECTOR_MITE).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    assert!(has_toxic(&s, P0, skrelv));
    assert!(s.cant_block(skrelv));
    let index = ability_index(&s, skrelv, "Choose a color");
    // Another creature only.
    assert!(
        activate(
            &s,
            P0,
            skrelv,
            index,
            vec![Target::Object(skrelv)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            skrelv,
            index,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let green = Color::ALL.iter().position(|c| *c == Color::Green).unwrap();
    let s = option(&s, P0, green);
    assert!(has_toxic(&s, P0, bears));

    // The green Bear Cub can't block it; the white Lions can.
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bears], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(refused(
        &s,
        GameAction::declare_blockers(
            P1,
            vec![BlockDeclaration {
                blocker: cub,
                attacker: bears,
            }]
        )
        .build()
    ));
    let blocked = block(&s, P1, lions, bears);
    assert!(blocked.pending.is_none() || blocked.priority.is_some());
}

/// Skrelv: "that color" is fixed as the ability resolves (rules 608.2d,
/// 611.2c): choosing white for another creature later doesn't change the
/// first creature's "can't be blocked by green creatures".
#[test]
fn skrelv_keeps_each_activations_color() {
    let s = Scenario::new()
        .battlefield(P0, &[SKRELV_DEFECTOR_MITE, GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P1, &[BEAR_CUB, SAVANNAH_LIONS])
        .mana(P0, ManaType::White, 2)
        .build();
    let skrelv = s.find_on_battlefield(P0, &SKRELV_DEFECTOR_MITE).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let index = ability_index(&s, skrelv, "Choose a color");
    let color = |c: Color| Color::ALL.iter().position(|x| *x == c).unwrap();
    let grant = |s: &GameState, target: ObjectId, c: Color| {
        let s = resolve_top(
            &activate(
                s,
                P0,
                skrelv,
                index,
                vec![Target::Object(target)],
                Payment::from_pool(),
            )
            .unwrap(),
        );
        option(&s, P0, color(c))
    };
    let mut s = grant(&s, bears, Color::Green);
    s.object_mut(skrelv).unwrap().tapped = false;
    let s = grant(&s, giant, Color::White);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bears], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(refused(
        &s,
        GameAction::declare_blockers(
            P1,
            vec![BlockDeclaration {
                blocker: cub,
                attacker: bears,
            }]
        )
        .build()
    ));
    assert!(!refused(
        &s,
        GameAction::declare_blockers(
            P1,
            vec![BlockDeclaration {
                blocker: lions,
                attacker: bears,
            }]
        )
        .build()
    ));
}

/// Skrelv, Defector Mite: paying {W/P} with 2 life.
#[test]
fn skrelv_pays_phyrexian_mana_with_life() {
    let s = Scenario::new()
        .battlefield(P0, &[SKRELV_DEFECTOR_MITE, GRIZZLY_BEARS])
        .build();
    let skrelv = s.find_on_battlefield(P0, &SKRELV_DEFECTOR_MITE).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let index = ability_index(&s, skrelv, "Choose a color");
    let s = activate(
        &s,
        P0,
        skrelv,
        index,
        vec![Target::Object(bears)],
        Payment {
            phyrexian_life: 1,
            ..Payment::from_pool()
        },
    )
    .unwrap();
    assert_eq!(s.player(P0).life, 18);
}

/// Skrelv's Hive: at the beginning of your upkeep you lose 1 life and
/// create a Mite; corrupted: your creatures with toxic have lifelink.
#[test]
fn skrelvs_hive_makes_mites_and_gives_toxic_creatures_lifelink() {
    let s = Scenario::new()
        .turn(2)
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[SKRELVS_HIVE, GRIZZLY_BEARS, JAWBONE_DUELIST])
        .unknown_library(P0, 8)
        .unknown_library(P1, 8)
        .build();
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 19);
    assert_eq!(mites(&s, P0), 1);

    let mut s = Scenario::new()
        .battlefield(P0, &[SKRELVS_HIVE, GRIZZLY_BEARS, JAWBONE_DUELIST])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let duelist = s.find_on_battlefield(P0, &JAWBONE_DUELIST).unwrap();
    assert!(!s.has_keyword(duelist, Keyword::Lifelink));
    s.player_mut(P1).set_poison(3);
    assert!(s.has_keyword(duelist, Keyword::Lifelink));
    assert!(!s.has_keyword(bears, Keyword::Lifelink), "no toxic");
}

/// Swooping Lookout: flying, vigilance.
#[test]
fn swooping_lookout_has_flying_and_vigilance() {
    let s = Scenario::new().battlefield(P0, &[SWOOPING_LOOKOUT]).build();
    let lookout = s.find_on_battlefield(P0, &SWOOPING_LOOKOUT).unwrap();
    assert!(s.has_keyword(lookout, Keyword::Flying));
    assert!(s.has_keyword(lookout, Keyword::Vigilance));
}

/// Vanish into Eternity: costs {3} more if it targets a creature; exile
/// target nonland permanent.
#[test]
fn vanish_into_eternity_costs_more_for_creatures_and_refuses_lands() {
    let s = Scenario::new()
        .battlefield(P0, &[SOL_RING, FOREST])
        .battlefield(P1, &[BEAR_CUB, SOL_RING])
        .hand(P0, &[VANISH_INTO_ETERNITY])
        .mana(P0, ManaType::White, 3)
        .build();
    let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let artifact = resolve_top(&cast(
        &s,
        P0,
        &VANISH_INTO_ETERNITY,
        vec![Target::Object(ring)],
        Payment::from_pool(),
    ));
    assert!(artifact.find_on_battlefield(P1, &SOL_RING).is_none());
    assert!(
        try_cast(
            &s,
            P0,
            &VANISH_INTO_ETERNITY,
            vec![Target::Object(cub)],
            Payment::from_pool()
        )
        .is_err(),
        "{{3}} more for a creature"
    );
    assert!(
        try_cast(
            &s,
            P0,
            &VANISH_INTO_ETERNITY,
            vec![Target::Object(forest)],
            Payment::from_pool()
        )
        .is_err(),
        "nonland only"
    );
    let rich = Scenario::new()
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[VANISH_INTO_ETERNITY])
        .mana(P0, ManaType::White, 6)
        .build();
    let cub = rich.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let exiled = resolve_top(&cast(
        &rich,
        P0,
        &VANISH_INTO_ETERNITY,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert!(exiled.find_on_battlefield(P1, &BEAR_CUB).is_none());
}

/// Veil of Assimilation: whenever this artifact or another artifact you
/// control enters, target creature you control gets +1/+1 and gains
/// vigilance until end of turn.
#[test]
fn veil_of_assimilation_triggers_for_itself_and_other_artifacts() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[VEIL_OF_ASSIMILATION, SOL_RING])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &VEIL_OF_ASSIMILATION,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert_eq!(s.power(bears), Some(3));
    assert!(s.has_keyword(bears, Keyword::Vigilance));
    let s = resolve_top(&cast(&s, P0, &SOL_RING, vec![], Payment::from_pool()));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert_eq!(s.power(bears), Some(4));
}

/// White Sun's Twilight: gain X life, X Mites; with X of 5 or more destroy
/// all other creatures (the new Mites survive).
#[test]
fn white_suns_twilight_makes_mites_and_wipes_at_five() {
    let build = |x: u32| {
        Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[BEAR_CUB])
            .hand(P0, &[WHITE_SUNS_TWILIGHT])
            .mana(P0, ManaType::White, x + 2)
            .build()
    };
    let small = build(4);
    let small = resolve_top(&cast_x(
        &small,
        P0,
        &WHITE_SUNS_TWILIGHT,
        vec![],
        4,
        Payment::from_pool(),
    ));
    assert_eq!(small.player(P0).life, 24);
    assert_eq!(mites(&small, P0), 4);
    assert!(small.find_on_battlefield(P1, &BEAR_CUB).is_some());
    let big = build(5);
    let big = resolve_top(&cast_x(
        &big,
        P0,
        &WHITE_SUNS_TWILIGHT,
        vec![],
        5,
        Payment::from_pool(),
    ));
    assert_eq!(big.player(P0).life, 25);
    assert_eq!(mites(&big, P0), 5);
    assert!(big.find_on_battlefield(P1, &BEAR_CUB).is_none());
    assert!(big.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
}

/// Zealot's Conviction: flash; +1/+1; corrupted: an additional +1/+0 and
/// first strike.
#[test]
fn zealots_conviction_grows_with_corruption() {
    let mut s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[ZEALOTS_CONVICTION])
        .mana(P0, ManaType::White, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    s = resolve_top(&cast(
        &s,
        P0,
        &ZEALOTS_CONVICTION,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(bears), Some(3));
    assert!(!s.has_keyword(bears, Keyword::FirstStrike));
    s.player_mut(P1).set_poison(3);
    assert_eq!(s.power(bears), Some(4));
    assert_eq!(s.toughness(bears), Some(3));
    assert!(s.has_keyword(bears, Keyword::FirstStrike));
    // Creatures only.
    let other = Scenario::new()
        .battlefield(P0, &[SOL_RING])
        .hand(P0, &[ZEALOTS_CONVICTION])
        .mana(P0, ManaType::White, 1)
        .build();
    let ring = other.find_on_battlefield(P0, &SOL_RING).unwrap();
    assert!(
        try_cast(
            &other,
            P0,
            &ZEALOTS_CONVICTION,
            vec![Target::Object(ring)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Mite Overseer: first strike; during your turn creature tokens you
/// control get +1/+0 and have first strike; "{3}{W/P}: Create a Mite".
#[test]
fn mite_overseer_boosts_tokens_on_your_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[MITE_OVERSEER, GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 3)
        .unknown_library(P0, 8)
        .unknown_library(P1, 8)
        .build();
    let overseer = s.find_on_battlefield(P0, &MITE_OVERSEER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(s.has_keyword(overseer, Keyword::FirstStrike));
    let index = ability_index(&s, overseer, "Create a 1/1");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            overseer,
            index,
            vec![],
            Payment {
                phyrexian_life: 1,
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert_eq!(s.player(P0).life, 18);
    let mite = s
        .find_on_battlefield_named(P0, "Phyrexian Mite Token")
        .unwrap();
    assert_eq!(s.power(mite), Some(2));
    assert!(s.has_keyword(mite, Keyword::FirstStrike));
    assert_eq!(s.power(bears), Some(2), "not a token");
    assert!(!s.has_keyword(bears, Keyword::FirstStrike));
    // On the opponent's turn the Mite is a plain 1/1.
    let theirs = advance_until(&s, |s| {
        s.turn.number == 2 && s.turn.step == Step::PrecombatMain
    });
    let mite = theirs
        .find_on_battlefield_named(P0, "Phyrexian Mite Token")
        .unwrap();
    assert_eq!(theirs.power(mite), Some(1));
    assert!(!theirs.has_keyword(mite, Keyword::FirstStrike));
}

/// Skrelv, Defector Mite: the creature has hexproof from the chosen color
/// only.
#[test]
fn skrelv_grants_hexproof_from_the_chosen_color_only() {
    for (chosen, bolt_is_legal) in [(Color::Red, false), (Color::Green, true)] {
        let s = Scenario::new()
            .battlefield(P0, &[SKRELV_DEFECTOR_MITE, GRIZZLY_BEARS])
            .hand(P1, &[LIGHTNING_BOLT])
            .mana(P0, ManaType::White, 1)
            .mana(P1, ManaType::Red, 1)
            .build();
        let skrelv = s.find_on_battlefield(P0, &SKRELV_DEFECTOR_MITE).unwrap();
        let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
        let index = ability_index(&s, skrelv, "Choose a color");
        let s = resolve_top(
            &activate(
                &s,
                P0,
                skrelv,
                index,
                vec![Target::Object(bears)],
                Payment::from_pool(),
            )
            .unwrap(),
        );
        let position = Color::ALL.iter().position(|c| *c == chosen).unwrap();
        let s = option(&s, P0, position);
        // P0 passes, so the opponent gets priority.
        let s = act(&s, GameAction::pass(P0));
        let cast_at_bears = try_cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        );
        assert_eq!(cast_at_bears.is_ok(), bolt_is_legal, "{chosen:?}");
    }
}

/// Casts an Equipment with For Mirrodin! from hand and resolves the spell
/// and the trigger: the Equipment and its Rebel.
fn equipment_with_rebel(s: &GameState, card: &OracleId) -> (GameState, ObjectId, ObjectId) {
    let s = resolve_top(&resolve_top(&cast(
        s,
        P0,
        card,
        vec![],
        Payment::from_pool(),
    )));
    let equipment = s.find_on_battlefield(P0, card).unwrap();
    let rebel = s.object(equipment).unwrap().attached_to.expect("attached");
    assert_eq!(s.characteristics(rebel).unwrap().name, "Rebel Token");
    (s, equipment, rebel)
}

/// Hexgold Hoverwings: For Mirrodin!, "Equipped creature has flying." and
/// "Creatures you control that are equipped get +1/+0."
#[test]
fn hexgold_hoverwings_gives_flying_and_pumps_each_of_your_equipped_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, GRIZZLY_BEARS])
        .attached(P0, &GOLDWARDENS_HELM, P0, &BEAR_CUB)
        .battlefield(P1, &[BEAR_CUB])
        .attached(P1, &GOLDWARDENS_HELM, P1, &BEAR_CUB)
        .hand(P0, &[HEXGOLD_HOVERWINGS])
        .mana(P0, ManaType::White, 4)
        .build();
    let (s, wings, rebel) = equipment_with_rebel(&s, &HEXGOLD_HOVERWINGS);
    assert_eq!(s.object(wings).unwrap().attached_to, Some(rebel));
    assert!(s.has_keyword(rebel, Keyword::Flying));
    assert_eq!((s.power(rebel), s.toughness(rebel)), (Some(3), Some(2)));
    // The Bear Cub with Goldwarden's Helm (+0/+1) is equipped too: +1/+0
    // but no flying; the unequipped Grizzly Bears and the opponent's
    // equipped Bear Cub are untouched.
    let mine = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!((s.power(mine), s.toughness(mine)), (Some(3), Some(3)));
    assert!(!s.has_keyword(mine, Keyword::Flying));
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(s.power(bears), Some(2));
    let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert_eq!((s.power(theirs), s.toughness(theirs)), (Some(2), Some(3)));
}

/// Mirran Bardiche: For Mirrodin! and "Equipped creature gets +2/+1 and has
/// vigilance."
#[test]
fn mirran_bardiche_comes_with_a_rebel_and_gives_plus_two_plus_one_and_vigilance() {
    let s = Scenario::new()
        .hand(P0, &[MIRRAN_BARDICHE])
        .mana(P0, ManaType::White, 5)
        .build();
    let (s, _bardiche, rebel) = equipment_with_rebel(&s, &MIRRAN_BARDICHE);
    assert_eq!((s.power(rebel), s.toughness(rebel)), (Some(4), Some(3)));
    assert!(s.has_keyword(rebel, Keyword::Vigilance));
}

/// Phyrexian Vindicator: "when damage is prevented this way": damage that
/// can't be prevented wasn't (rule 615.12).
#[test]
fn phyrexian_vindicator_answers_no_unpreventable_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[PHYREXIAN_VINDICATOR])
        .battlefield(P1, &[LEYLINE_OF_PUNISHMENT])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let vindicator = bf(&s, P0, &PHYREXIAN_VINDICATOR);
    let s = play(&s, P0, &LIGHTNING_BOLT, vec![Target::Object(vindicator)]);
    assert!(s.pending.is_none(), "{:?}", s.pending);
    assert_eq!(s.object(vindicator).unwrap().damage, 3);
}
