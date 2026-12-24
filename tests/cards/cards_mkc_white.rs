//! Behaviour tests for the white Murders at Karlov Manor Commander (MKC)
//! cards: each test plays the card and checks the result against its oracle
//! text and rulings.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// A `{0}` instant with this effect, named by its id.
fn free_instant(id: &str, targets: Vec<TargetSpec>, effect: Effect) -> CardDefinition {
    CardDefinition::instant(OracleId::new(id), id, "{0}").spell(targets, effect)
}

/// "Destroy target permanent", for {0}.
fn destroyer() -> CardDefinition {
    free_instant(
        "test-destroy",
        vec![TargetSpec::object(ObjectFilter::permanent())],
        Effect::Destroy(Objects::Target(0)),
    )
}

fn destroy(s: &GameState, player: PlayerId, what: ObjectId) -> GameState {
    play(
        s,
        player,
        &OracleId::new("test-destroy"),
        vec![Target::Object(what)],
    )
}

/// The disguise payment (casting face down, or turning face up).
fn disguise() -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Disguise),
        ..Payment::from_pool()
    }
}

/// Casts `card` face down (disguise, {3}) and resolves it.
fn cast_disguised(s: &GameState, card: &OracleId) -> (GameState, ObjectId) {
    let id = s.find_in_hand(P0, card).unwrap();
    let s = resolve_top(&cast_from(s, P0, id, vec![], disguise()).unwrap());
    let face_down = *s.permanents_controlled_by(P0).last().unwrap();
    assert!(s.object(face_down).unwrap().face_down);
    (s, face_down)
}

fn turn_up(s: &GameState, id: ObjectId) -> GameState {
    act(
        s,
        GameAction::turn_face_up(P0, id).payment(disguise()).build(),
    )
}

fn clues(s: &GameState, player: PlayerId) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.card.name == "Clue Token" && o.controller == player)
        .map(|o| o.id)
        .collect()
}

fn face_down_creatures(s: &GameState, player: PlayerId) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.face_down && o.controller == player)
        .map(|o| o.id)
        .collect()
}

fn equip(s: &GameState, equipment: ObjectId, creature: ObjectId) -> GameState {
    let i = ability_index(s, equipment, "Equip");
    resolve_top(
        &activate(
            s,
            P0,
            equipment,
            i,
            vec![Target::Object(creature)],
            Payment::from_pool(),
        )
        .unwrap(),
    )
}

/// Armed with Proof: "When this enchantment enters, investigate twice." and
/// "Clues you control are Equipment in addition to their other types and have
/// "Equipped creature gets +2/+0" and equip {2}." A second one gives another
/// +2/+0 for the same {2}; when they leave, the Clues fall off.
#[test]
fn armed_with_proof_makes_clues_equipment() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[ARMED_WITH_PROOF, ARMED_WITH_PROOF])
        .card_in_hand(P0, destroyer())
        .card_in_hand(P0, destroyer())
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&play(&s, P0, &ARMED_WITH_PROOF, vec![]));
    let first = bf(&s, P0, &ARMED_WITH_PROOF);
    let clue = *clues(&s, P0).first().unwrap();
    assert_eq!(clues(&s, P0).len(), 2);
    let types = s.characteristics(clue).unwrap();
    assert!(types.has_subtype("Equipment") && types.has_subtype("Clue"));
    let mana = s.player(P0).mana_pool.total();
    let s = equip(&s, clue, bears);
    assert_eq!(s.player(P0).mana_pool.total(), mana - 2);
    assert_eq!(s.object(clue).unwrap().attached_to, Some(bears));
    assert_eq!(pt(&s, bears), (4, 2));
    let two = play(&s, P0, &ARMED_WITH_PROOF, vec![]);
    assert_eq!(pt(&two, bears), (6, 2));

    let s = destroy(&s, P0, first);
    assert_eq!(s.object(clue).unwrap().attached_to, None);
    assert!(!s.characteristics(clue).unwrap().has_subtype("Equipment"));
    assert_eq!(pt(&s, bears), (2, 2));
}

/// Armed with Proof: a Clue that's also a creature (Red Herring) can't be
/// attached to anything (301.5c), though its equip ability can be activated.
#[test]
fn armed_with_proof_doesnt_attach_a_creature_clue() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[ARMED_WITH_PROOF, RED_HERRING, GRIZZLY_BEARS])
        .battlefield(P1, &[RED_HERRING])
        .build();
    let herring = bf(&s, P0, &RED_HERRING);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert!(s.characteristics(herring).unwrap().has_subtype("Equipment"));
    let theirs = bf(&s, P1, &RED_HERRING);
    assert!(!s.characteristics(theirs).unwrap().has_subtype("Equipment"));
    let s = equip(&s, herring, bears);
    assert_eq!(s.object(herring).unwrap().attached_to, None);
    assert_eq!(pt(&s, bears), (2, 2));
}

/// Merchant of Truth: "Whenever a nontoken creature you control dies,
/// investigate.", itself and each that dies with it included.
#[test]
fn merchant_of_truth_investigates_for_nontoken_creatures() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[MERCHANT_OF_TRUTH, GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[RAISE_THE_ALARM])
        .card_in_hand(
            P0,
            free_instant(
                "test-wrath",
                vec![],
                Effect::Destroy(Objects::Matching(ObjectFilter::creature())),
            ),
        )
        .build();
    let s = play(&s, P0, &RAISE_THE_ALARM, vec![]);
    let s = play(&s, P0, &OracleId::new("test-wrath"), vec![]);
    assert_eq!(
        s.stack.len(),
        2,
        "Merchant and Bears, not the tokens or theirs"
    );
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(clues(&s, P0).len(), 2);
}

/// Merchant of Truth: "Clues you control have exalted.": one +1/+1 for each,
/// only for a creature attacking alone.
#[test]
fn merchant_of_truth_gives_clues_exalted() {
    let investigate = || {
        free_instant(
            "test-investigate",
            vec![],
            Effect::investigate_by(PlayerRef::EachPlayer, Amount::Fixed(1)),
        )
    };
    let s = Scenario::new()
        .battlefield(P0, &[MERCHANT_OF_TRUTH, GRIZZLY_BEARS])
        .card_in_hand(P0, investigate())
        .card_in_hand(P0, investigate())
        .build();
    let id = OracleId::new("test-investigate");
    let s = play(&play(&s, P0, &id, vec![]), P0, &id, vec![]);
    assert_eq!((clues(&s, P0).len(), clues(&s, P1).len()), (2, 2));
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let merchant = bf(&s, P0, &MERCHANT_OF_TRUTH);
    let s = to_declare_attackers(&s);
    let alone = attack(&s, P0, &[bears], P1);
    assert_eq!(alone.stack.len(), 2);
    let alone = resolve_top(&resolve_top(&alone));
    assert_eq!(pt(&alone, bears), (4, 4));
    assert!(attack(&s, P0, &[bears, merchant], P1).stack.is_empty());
}

/// Otherworldly Escort: "When this creature dies, if it's not a Spirit,
/// return it to the battlefield under its owner's control with four charge
/// counters on it. It's a Spirit Detective." It doesn't come back twice.
#[test]
fn otherworldly_escort_returns_once_as_a_spirit() {
    let s = Scenario::new()
        .battlefield(P0, &[OTHERWORLDLY_ESCORT])
        .card_in_hand(P0, destroyer())
        .card_in_hand(P0, destroyer())
        .build();
    let s = destroy(&s, P0, bf(&s, P0, &OTHERWORLDLY_ESCORT));
    let s = resolve_top(&s);
    let escort = bf(&s, P0, &OTHERWORLDLY_ESCORT);
    let charge = CounterKind::Named("charge".into());
    assert_eq!(s.object(escort).unwrap().counter(&charge), 4);
    assert_eq!(pt(&s, escort), (4, 3));
    let types = s.characteristics(escort).unwrap();
    assert!(types.has_subtype("Spirit") && types.has_subtype("Detective"));
    assert!(!types.has_subtype("Human"));
    let s = destroy(&s, P0, escort);
    assert!(s.stack.is_empty(), "it's a Spirit");
    assert!(s.find_in_graveyard(P0, &OTHERWORLDLY_ESCORT).is_some());
}

/// Otherworldly Escort: "{1}{W}, {T}, Remove a charge counter from this
/// creature: Destroy target creature that dealt damage to you this turn."
#[test]
fn otherworldly_escort_destroys_a_creature_that_damaged_you() {
    let charge = CounterKind::Named("charge".into());
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[OTHERWORLDLY_ESCORT, PLAINS, PLAINS])
        .battlefield(P1, &[GRIZZLY_BEARS, BEAR_CUB])
        .counters(P0, &OTHERWORLDLY_ESCORT, charge.clone(), 1)
        .build();
    let escort = bf(&s, P0, &OTHERWORLDLY_ESCORT);
    let (bears, cub) = (bf(&s, P1, &GRIZZLY_BEARS), bf(&s, P1, &BEAR_CUB));
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let i = ability_index(&s, escort, "Destroy target creature");
    let shoot = |s: &GameState, at: ObjectId| {
        activate(
            s,
            P0,
            escort,
            i,
            vec![Target::Object(at)],
            Payment::tap(&plains),
        )
    };
    let s = attack(&to_declare_attackers(&s), P1, &[bears], P0);
    let before = act(&s, GameAction::pass(P1));
    assert!(shoot(&before, bears).is_err(), "no damage yet");
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority == Some(P0)
    });
    assert_eq!(s.player(P0).life, 18);
    assert!(shoot(&s, cub).is_err(), "it dealt no damage");
    let s = shoot(&s, bears).unwrap();
    assert_eq!(s.object(escort).unwrap().counter(&charge), 0);
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
}

/// Otherworldly Escort: its counter is part of the cost.
#[test]
fn otherworldly_escort_needs_a_charge_counter() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[OTHERWORLDLY_ESCORT, GRIZZLY_BEARS])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert!(
        use_ability(
            &s,
            P0,
            &OTHERWORLDLY_ESCORT,
            "Destroy target creature",
            vec![Target::Object(bears)]
        )
        .is_err()
    );
}

/// True Identity: "Whenever this enchantment or another permanent you control
/// is turned face up, scry 1, then draw a card. This ability triggers only
/// once each turn." and "Disguise {W}".
#[test]
fn true_identity_draws_once_each_turn_for_permanents_turned_face_up() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[TRUE_IDENTITY, EXPERIMENT_TWELVE])
        .unknown_library(P0, 5)
        .build();
    let (s, identity) = cast_disguised(&s, &TRUE_IDENTITY);
    let (s, twelve) = cast_disguised(&s, &EXPERIMENT_TWELVE);
    assert_eq!(pt(&s, identity), (2, 2));
    let mana = s.player(P0).mana_pool.total();
    let s = turn_up(&s, identity);
    assert_eq!(s.player(P0).mana_pool.total(), mana - 1);
    let types = s.characteristics(identity).unwrap();
    assert!(types.has_type(CardType::Enchantment) && !types.has_type(CardType::Creature));
    let s = resolve_top(&s);
    assert!(
        matches!(
            s.pending,
            Some(Decision::EffectChoice {
                choice: EffectChoice::Scry { .. },
                ..
            })
        ),
        "{:?}",
        s.pending
    );
    let hand = s.player(P0).hand.len();
    let s = keep_all(&s);
    assert_eq!(s.player(P0).hand.len(), hand + 1);
    let s = turn_up(&s, twelve);
    assert_eq!(s.stack.len(), 1, "Experiment Twelve's own trigger alone");
}

/// True Identity: another permanent you control triggers it.
#[test]
fn true_identity_triggers_for_another_permanent() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[TRUE_IDENTITY])
        .hand(P0, &[EXPERIMENT_TWELVE])
        .unknown_library(P0, 5)
        .build();
    let (s, twelve) = cast_disguised(&s, &EXPERIMENT_TWELVE);
    assert_eq!(turn_up(&s, twelve).stack.len(), 2);
}

/// Unexplained Absence: "For each player, exile up to one target nonland
/// permanent that player controls. For each permanent exiled this way, its
/// controller cloaks the top card of their library."
#[test]
fn unexplained_absence_replaces_a_permanent_of_each_player() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[GRIZZLY_BEARS, FOREST])
        .battlefield(P1, &[BEAR_CUB, HILL_GIANT])
        .hand(P0, &[UNEXPLAINED_ABSENCE])
        .library(P0, &[SHOCK, FOREST])
        .library(P1, &[CENTAUR_COURSER, FOREST])
        .build();
    let (bears, forest) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P0, &FOREST));
    let (cub, giant) = (bf(&s, P1, &BEAR_CUB), bf(&s, P1, &HILL_GIANT));
    let try_at = |targets: Vec<Target>| {
        try_cast(&s, P0, &UNEXPLAINED_ABSENCE, targets, Payment::from_pool())
    };
    let at = |id: ObjectId| Target::Object(id);
    assert!(
        try_at(vec![at(cub), at(giant)]).is_err(),
        "one for each player"
    );
    assert!(try_at(vec![at(cub), at(forest)]).is_err(), "nonland");

    let both = resolve_top(&try_at(vec![at(cub), at(bears)]).unwrap());
    assert!(both.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(both.find_on_battlefield(P1, &BEAR_CUB).is_none());
    for p in [P0, P1] {
        let cloaked = face_down_creatures(&both, p);
        assert_eq!(cloaked.len(), 1);
        assert_eq!(both.abilities_of(cloaked[0]), vec![Ability::ward("{2}", 0)]);
        assert_eq!(both.object(cloaked[0]).unwrap().owner, p);
        assert_eq!(both.player(p).library.len(), 1);
    }

    let theirs = resolve_top(&try_at(vec![at(giant), Target::Unchosen]).unwrap());
    assert_eq!(face_down_creatures(&theirs, P1).len(), 1);
    assert_eq!(face_down_creatures(&theirs, P0).len(), 0);
    let mine = resolve_top(&try_at(vec![Target::Unchosen, at(bears)]).unwrap());
    assert_eq!(face_down_creatures(&mine, P1).len(), 0);
    assert_eq!(face_down_creatures(&mine, P0).len(), 1);
}

/// Unexplained Absence: a permanent that couldn't be exiled has nothing
/// cloaked for it, and one that's no longer that player's isn't a target.
#[test]
fn unexplained_absence_cloaks_only_for_what_was_exiled() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[UNEXPLAINED_ABSENCE])
        .card_in_hand(P0, destroyer())
        .library(P0, &[SHOCK])
        .library(P1, &[CENTAUR_COURSER])
        .build();
    let (bears, cub) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P1, &BEAR_CUB));
    let s = cast(
        &s,
        P0,
        &UNEXPLAINED_ABSENCE,
        vec![Target::Object(cub), Target::Object(bears)],
        Payment::from_pool(),
    );
    let s = resolve_top(&destroy(&s, P0, cub));
    assert_eq!(face_down_creatures(&s, P1).len(), 0);
    assert_eq!(face_down_creatures(&s, P0).len(), 1);
}

/// Veiled Ascension: "When this enchantment enters, put a flying counter on
/// each face-down creature you control." and "Face-down creatures you control
/// enter with a flying counter on them."
#[test]
fn veiled_ascension_gives_face_down_creatures_flying_counters() {
    let cloak = || free_instant("test-cloak", vec![], Effect::cloak_top(1));
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(
            P0,
            &[
                EXPERIMENT_TWELVE,
                VEILED_ASCENSION,
                CROWD_CONTROL_WARDEN,
                BEAR_CUB,
            ],
        )
        .card_in_hand(P0, cloak())
        .card_in_hand(P1, cloak())
        .library(P0, &[SHOCK])
        .library(P1, &[SHOCK])
        .build();
    let flying = |s: &GameState, id: ObjectId| {
        let n = s
            .object(id)
            .unwrap()
            .counter(&CounterKind::Named("flying".into()));
        assert_eq!(s.has_keyword(id, Keyword::Flying), n > 0);
        n
    };
    let (s, before) = cast_disguised(&s, &EXPERIMENT_TWELVE);
    let s = play(&s, P0, &VEILED_ASCENSION, vec![]);
    assert_eq!(flying(&s, before), 0);
    let s = resolve_top(&s);
    assert_eq!(flying(&s, before), 1);
    assert_eq!(flying(&s, bf(&s, P0, &GRIZZLY_BEARS)), 0);
    // Cast face down, and cloaked.
    let (s, after) = cast_disguised(&s, &CROWD_CONTROL_WARDEN);
    assert_eq!(flying(&s, after), 1);
    let id = OracleId::new("test-cloak");
    let s = play(&s, P0, &id, vec![]);
    let cloaked = *face_down_creatures(&s, P0).last().unwrap();
    assert_eq!(flying(&s, cloaked), 1);
    let s = play(&s, P0, &BEAR_CUB, vec![]);
    assert_eq!(flying(&s, bf(&s, P0, &BEAR_CUB)), 0, "face up");
    let s = play(&act(&s, GameAction::pass(P0)), P1, &id, vec![]);
    assert_eq!(flying(&s, face_down_creatures(&s, P1)[0]), 0, "not yours");
    // Turned face up, it keeps the counter.
    assert_eq!(flying(&turn_up(&s, before), before), 1);
}

/// Veiled Ascension: "At the beginning of your upkeep, you may cloak the top
/// card of your library."
#[test]
fn veiled_ascension_may_cloak_each_upkeep() {
    let s = at_upkeep_of(Scenario::new().battlefield(P0, &[VEILED_ASCENSION]), P0);
    let s = resolve_top(&s);
    assert_eq!(face_down_creatures(&option(&s, P0, 0), P0).len(), 0);
    let s = option(&s, P0, 1);
    let cloaked = face_down_creatures(&s, P0);
    assert_eq!(cloaked.len(), 1);
    assert!(s.has_keyword(cloaked[0], Keyword::Flying));
}

/// Unexplained Absence: "its controller" is whoever controlled the permanent
/// as it was exiled, not its owner; a token counts too.
#[test]
fn unexplained_absence_cloaks_for_the_controller_of_a_stolen_permanent() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[UNEXPLAINED_ABSENCE, ACT_OF_TREASON])
        .card_in_hand(
            P0,
            free_instant(
                "test-investigate",
                vec![],
                Effect::investigate_by(PlayerRef::EachPlayer, Amount::Fixed(1)),
            ),
        )
        .library(P0, &[SHOCK, SHOCK])
        .library(P1, &[SHOCK, SHOCK])
        .build();
    let cub = bf(&s, P1, &BEAR_CUB);
    let s = play(&s, P0, &ACT_OF_TREASON, vec![Target::Object(cub)]);
    let s = play(&s, P0, &OracleId::new("test-investigate"), vec![]);
    let absence = |targets: Vec<Target>| {
        let s = play(&s, P0, &UNEXPLAINED_ABSENCE, targets);
        (
            face_down_creatures(&s, P0).len(),
            face_down_creatures(&s, P1).len(),
        )
    };
    assert_eq!(absence(vec![Target::Unchosen, Target::Object(cub)]), (1, 0));
    let clue = clues(&s, P1)[0];
    assert_eq!(
        absence(vec![Target::Object(clue), Target::Unchosen]),
        (0, 1)
    );
}

/// Otherworldly Escort: "if it's not a Spirit" asks what it was as it died,
/// not what its card is.
#[test]
fn otherworldly_escort_made_a_spirit_stays_dead() {
    let haunt = free_instant(
        "test-haunt",
        vec![TargetSpec::creature()],
        Effect::until_end_of_turn(
            Objects::Target(0),
            ContinuousEffectKind::Characteristics(CharacteristicChanges {
                add_subtypes: vec!["Spirit".to_string()],
                ..Default::default()
            }),
        ),
    );
    let s = Scenario::new()
        .battlefield(P0, &[OTHERWORLDLY_ESCORT])
        .card_in_hand(P0, haunt)
        .card_in_hand(P0, destroyer())
        .build();
    let escort = bf(&s, P0, &OTHERWORLDLY_ESCORT);
    let id = OracleId::new("test-haunt");
    let s = play(&s, P0, &id, vec![Target::Object(escort)]);
    let s = destroy(&s, P0, escort);
    assert!(s.stack.is_empty());
    assert!(s.find_in_graveyard(P0, &OTHERWORLDLY_ESCORT).is_some());
}

/// Goads target creature, for {0}.
fn goader() -> CardDefinition {
    free_instant(
        "test-goad",
        vec![TargetSpec::creature()],
        Effect::goad(Objects::Target(0)),
    )
}

/// `player`'s next declaration of attackers.
fn attackers_of(s: &GameState, player: PlayerId) -> GameState {
    advance_until(s, |s| {
        s.turn.active_player == player
            && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    })
}

// ----- Immortal Obligation --------------------------------------------------------------------

/// "Return target creature card from an opponent's graveyard to the
/// battlefield under their control with a duty counter on it. For as long as
/// that creature has a duty counter on it, it is goaded, can't attack you or
/// a permanent you control, and can't block creatures you control."
#[test]
fn immortal_obligation_binds_it_while_it_has_the_counter() {
    let duty = || CounterKind::Named("duty".to_string());
    let release = free_instant(
        "test-release",
        vec![TargetSpec::creature()],
        Effect::RemoveCounters {
            from: Objects::Target(0),
            counter: duty(),
            count: Amount::Fixed(1),
        },
    );
    let s = pool_for(
        Scenario::new()
            .turn(3)
            .graveyard(P0, &[BEAR_CUB])
            .graveyard(P1, &[GRIZZLY_BEARS, SHOCK])
            .battlefield(P0, &[HILL_GIANT])
            .battlefield(P1, &[SAVANNAH_LIONS])
            .permanent(P0, test_jace())
            .hand(P0, &[IMMORTAL_OBLIGATION])
            .card_in_hand(P0, release.clone())
            .card_in_hand(P0, release)
            .unknown_library(P0, 20)
            .unknown_library(P1, 20),
        P0,
        "{1}{W}",
    )
    .build();
    let aim = |id: ObjectId| {
        try_cast(
            &s,
            P0,
            &IMMORTAL_OBLIGATION,
            vec![Target::Object(id)],
            Payment::from_pool(),
        )
    };
    assert!(aim(s.find_in_graveyard(P0, &BEAR_CUB).unwrap()).is_err());
    assert!(aim(s.find_in_graveyard(P1, &SHOCK).unwrap()).is_err());
    let s = resolve_top(&aim(s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap()).unwrap());
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    assert_eq!(s.object(bears).unwrap().counter(&duty()), 1);
    assert_eq!(s.goaders(bears), vec![P0]);
    let giant = bf(&s, P0, &HILL_GIANT);
    let jace = s.find_on_battlefield_named(P0, "Test Jace").unwrap();
    let free_it = |s: &GameState| {
        let s = play(
            s,
            P0,
            &OracleId::new("test-release"),
            vec![Target::Object(bears)],
        );
        assert!(s.goaders(bears).is_empty());
        s
    };

    // It can't block your creature, another may.
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let blocking = |s: &GameState| {
        let s = to_declare_blockers(&attack(&attackers_of(s, P0), P0, &[giant], P1));
        assert!(try_declare_blocks(&s, P1, &[(lions, giant)]).is_ok());
        try_declare_blocks(&s, P1, &[(bears, giant)])
    };
    assert!(blocking(&s).is_err());
    assert!(blocking(&free_it(&s)).is_ok());

    // It attacks neither you nor your planeswalker, so it needn't attack;
    // it lasts past your next turn.
    let at_jace = |s: &GameState| {
        let attack = AttackDeclaration {
            attacker: bears,
            target: AttackTarget::Planeswalker(jace),
        };
        let action = GameAction::declare_attackers(P1, vec![attack]).build();
        apply(s, action, &ApplyFlags::NONE)
    };
    let mut now = s.clone();
    for _ in 0..2 {
        now = attackers_of(&now, P1);
        assert!(try_declare_attack(&now, P1, &[bears], P0).is_err());
        assert!(at_jace(&now).is_err());
        now = act(&now, GameAction::declare_attackers(P1, vec![]).build());
        now = attackers_of(&now, P0);
        assert_eq!(now.goaders(bears), vec![P0]);
        now = act(&now, GameAction::declare_attackers(P0, vec![]).build());
    }
    let s = attackers_of(&free_it(&s), P1);
    assert!(at_jace(&s).is_ok());
    assert!(try_declare_attack(&s, P1, &[bears], P0).is_ok());
}

// ----- Redemption Arc -------------------------------------------------------------------------

/// "Enchanted creature has indestructible and is goaded." "{1}{W}: Exile
/// enchanted creature."
#[test]
fn redemption_arc_goads_protects_and_exiles() {
    let s = Scenario::new()
        .turn(3)
        .battlefield(P0, &[PLAINS, PLAINS, PLAINS, PLAINS, PLAINS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[REDEMPTION_ARC])
        .card_in_hand(P0, destroyer())
        .card_in_hand(P0, destroyer())
        .unknown_library(P0, 20)
        .unknown_library(P1, 20)
        .build();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &REDEMPTION_ARC,
        vec![Target::Object(bears)],
        Payment::tap(&plains[..3]),
    ));
    let arc = bf(&s, P0, &REDEMPTION_ARC);
    assert_eq!(s.goaders(bears), vec![P0]);
    let s = destroy(&s, P0, bears);
    assert_eq!(bf(&s, P1, &GRIZZLY_BEARS), bears, "indestructible");
    let freed = destroy(&s, P0, arc);
    assert!(freed.goaders(bears).is_empty());
    assert!(!freed.has_keyword(bears, Keyword::Indestructible));

    let i = ability_index(&s, arc, "Exile enchanted");
    let exile = activate(&s, P0, arc, i, vec![], Payment::tap(&plains[3..])).unwrap();
    let exile = resolve_top(&exile);
    exiled(&exile, &GRIZZLY_BEARS);
    assert!(exile.find_in_graveyard(P0, &REDEMPTION_ARC).is_some());

    // It lasts with the Aura, past your next turn.
    let s = attackers_of(&s, P1);
    assert!(try_declare_attack(&s, P1, &[], P0).is_err());
    let s = attackers_of(&attack(&s, P1, &[bears], P0), P0);
    assert_eq!(s.goaders(bears), vec![P0]);
}

// ----- Serene Sleuth --------------------------------------------------------------------------

/// "When this creature enters, investigate." "At the beginning of combat on
/// your turn, investigate for each goaded creature you control. Then each
/// creature you control is no longer goaded." Whoever goaded them; an
/// opponent's creature neither counts nor is freed.
#[test]
fn serene_sleuth_investigates_for_the_goaded_and_frees_them() {
    let id = OracleId::new("test-goad");
    let s = pool_for(
        Scenario::new()
            .turn(3)
            .battlefield(P0, &[GRIZZLY_BEARS, BEAR_CUB, HILL_GIANT])
            .battlefield(P1, &[SAVANNAH_LIONS])
            .hand(P0, &[SERENE_SLEUTH])
            .card_in_hand(P0, goader())
            .card_in_hand(P0, goader())
            .card_in_hand(P1, goader())
            .unknown_library(P0, 5)
            .unknown_library(P1, 5),
        P0,
        "{1}{W}",
    )
    .build();
    let s = resolve_stack(&play(&s, P0, &SERENE_SLEUTH, vec![]));
    assert_eq!(clues(&s, P0).len(), 1);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let cub = bf(&s, P0, &BEAR_CUB);
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let goad =
        |s: &GameState, by: PlayerId, what: ObjectId| play(s, by, &id, vec![Target::Object(what)]);
    let s = goad(&goad(&s, P0, lions), P0, cub);
    let s = goad(&act(&s, GameAction::pass(P0)), P1, bears);
    assert_eq!((s.goaders(bears), s.goaders(cub)), (vec![P1], vec![P0]));
    let s = to_declare_attackers(&s);
    assert_eq!(clues(&s, P0).len(), 1 + 2);
    assert!(s.goaders(bears).is_empty() && s.goaders(cub).is_empty());
    assert_eq!(s.goaders(lions), vec![P0]);
    assert!(try_declare_attack(&s, P0, &[], P1).is_ok());
}

// ----- Trouble in Pairs -----------------------------------------------------------------------

/// "If an opponent would begin an extra turn, that player skips that turn
/// instead." Yours still happen.
#[test]
fn trouble_in_pairs_skips_only_opponents_extra_turns() {
    let next = |player: PlayerId| {
        let s = pool_for(
            Scenario::new()
                .turn(3)
                .active_player(player)
                .battlefield(P0, &[TROUBLE_IN_PAIRS])
                .hand(player, &[TIME_WARP])
                .unknown_library(P0, 9)
                .unknown_library(P1, 9),
            player,
            "{3}{U}{U}",
        )
        .build();
        let s = play(&s, player, &TIME_WARP, vec![Target::Player(player)]);
        let s = advance_until(&s, |s| s.turn.number > 3 && s.priority.is_some());
        s.turn.active_player
    };
    assert_eq!(next(P1), P0, "skipped");
    assert_eq!(next(P0), P0, "your own");
}

/// "Whenever an opponent attacks you with two or more creatures, ..., you
/// draw a card": each time, but not for one, nor for creatures attacking a
/// planeswalker.
#[test]
fn trouble_in_pairs_draws_when_attacked_by_two() {
    let s = Scenario::new()
        .turn(3)
        .active_player(P1)
        .battlefield(P0, &[TROUBLE_IN_PAIRS])
        .permanent(P0, test_jace())
        .battlefield(P1, &[GRIZZLY_BEARS, BEAR_CUB, HILL_GIANT])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let jace = s.find_on_battlefield_named(P0, "Test Jace").unwrap();
    let three = [GRIZZLY_BEARS, BEAR_CUB, HILL_GIANT].map(|c| bf(&s, P1, &c));
    let s = to_declare_attackers(&s);
    let triggers = |at_you: usize, at_jace: usize| {
        let attacks = three
            .iter()
            .take(at_you + at_jace)
            .enumerate()
            .map(|(n, attacker)| AttackDeclaration {
                attacker: *attacker,
                target: if n < at_you {
                    AttackTarget::Player(P0)
                } else {
                    AttackTarget::Planeswalker(jace)
                },
            })
            .collect();
        let s = act(&s, GameAction::declare_attackers(P1, attacks).build());
        let drawn = resolve_stack(&s).player(P0).hand.len();
        assert_eq!(drawn, s.stack.len());
        drawn
    };
    assert_eq!(triggers(1, 0), 0);
    assert_eq!(triggers(1, 2), 0, "one attacks you");
    assert_eq!(triggers(2, 1), 1);
    assert_eq!(triggers(3, 0), 1, "once");
}

/// "... draws their second card each turn, or casts their second spell each
/// turn": each on its own; the first ones needn't have been seen (ruling),
/// and yours don't count.
#[test]
fn trouble_in_pairs_draws_for_second_cards_and_spells() {
    let s = plenty(
        plenty(
            Scenario::new()
                .turn(3)
                .active_player(P1)
                .hand(P1, &[SAVANNAH_LIONS, DIVINATION, SHOCK])
                .hand(P0, &[SHOCK, SHOCK])
                .unknown_library(P0, 9)
                .unknown_library(P1, 9),
            P0,
        ),
        P1,
    )
    .build();
    // Before the enchantment is there.
    let s = play(&s, P1, &SAVANNAH_LIONS, vec![]);
    let s = Scenario::new()
        .battlefield(P0, &[TROUBLE_IN_PAIRS])
        .add_to(&s);
    let s = cast(&s, P1, &DIVINATION, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 2, "their second spell");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 3);
    let s = resolve_top(&s);
    assert_eq!(s.stack.len(), 1, "their second card");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 4);
    let shock = |s: &GameState, by: PlayerId, at: PlayerId| {
        cast(
            s,
            by,
            &SHOCK,
            vec![Target::Player(at)],
            Payment::from_pool(),
        )
    };
    let s = shock(&s, P1, P0);
    assert_eq!(s.stack.len(), 1, "their third spell");
    let s = act(&resolve_top(&s), GameAction::pass(P1));
    let s = resolve_top(&shock(&s, P0, P1));
    let s = act(&s, GameAction::pass(P1));
    assert_eq!(shock(&s, P0, P1).stack.len(), 1, "your second spell");
}

/// Redemption Arc: with the Aura gone in response, "enchanted creature" is
/// the one it last enchanted (608.2h).
#[test]
fn redemption_arc_gone_in_response_still_exiles() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .attached(P0, &REDEMPTION_ARC, P1, &GRIZZLY_BEARS)
        .card_in_hand(P0, destroyer())
        .build();
    let arc = bf(&s, P0, &REDEMPTION_ARC);
    let s = use_ability(&s, P0, &REDEMPTION_ARC, "Exile enchanted", vec![]).unwrap();
    let s = destroy(&s, P0, arc);
    assert!(s.find_in_graveyard(P0, &REDEMPTION_ARC).is_some());
    exiled(&resolve_top(&s), &GRIZZLY_BEARS);
}
