//! Behaviour tests for the black Final Fantasy Commander (FIC) cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

fn finality(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::finality())
}

fn souls(s: &GameState, id: ObjectId) -> u32 {
    s.object(id)
        .unwrap()
        .counter(&CounterKind::Named("soul".into()))
}

/// A 1/1 of these creature types.
fn member(name: &str, types: &[&str]) -> CardDefinition {
    CardDefinition::creature(OracleId::new(name), name, "{1}", types, 1, 1)
}

/// `player`'s permanents named `name`.
fn all_named(s: &GameState, player: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == player && o.card.name == name)
        .map(|o| o.id)
        .collect()
}

fn triggers_waiting(s: &GameState) -> bool {
    matches!(s.pending, Some(Decision::TriggerTargets { .. }))
}

fn try_choose(
    s: &GameState,
    player: PlayerId,
    objects: Vec<ObjectId>,
) -> Result<GameState, InvalidAction> {
    apply(
        s,
        GameAction::ChooseObjects { player, objects },
        &ApplyFlags::NONE,
    )
}

fn try_targets(
    s: &GameState,
    player: PlayerId,
    targets: Vec<Target>,
) -> Result<GameState, InvalidAction> {
    apply(
        s,
        GameAction::ChooseTargets { player, targets },
        &ApplyFlags::NONE,
    )
}

/// P0 casts Shock from the pool at `target`, and it resolves with its
/// triggers.
fn shock(s: &GameState, target: Target) -> GameState {
    resolve_stack(&cast(s, P0, &SHOCK, vec![target], Payment::from_pool()))
}

// ----- Chaos Shrine's Black Crystal ------------------------------------------------

/// "Whenever a nontoken creature you control dies, exile it": not a token,
/// nor an opponent's creature.
#[test]
fn chaos_shrines_black_crystal_exiles_your_dying_nontoken_creatures() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[CHAOS_SHRINES_BLACK_CRYSTAL, BEAR_CUB])
        .permanent(P0, {
            let mut token = member("A Token", &["Spirit"]);
            token.is_token = true;
            token
        })
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[SHOCK, SHOCK, SHOCK])
        .build();
    let s = shock(&s, obj(bf(&s, P0, &BEAR_CUB)));
    exiled(&s, &BEAR_CUB);
    let s = shock(&s, obj(all_named(&s, P0, "A Token")[0]));
    let s = shock(&s, obj(bf(&s, P1, &GRIZZLY_BEARS)));
    assert_eq!(s.exile.len(), 1);
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
}

/// "At the beginning of your upkeep, you may put a creature card exiled
/// with [it] onto the battlefield under your control with a finality
/// counter on it", whoever owns it. Destroyed again, the finality counter
/// exiles it: it didn't die, so it isn't exiled with the Crystal and can't
/// come back again.
#[test]
fn chaos_shrines_black_crystal_returns_a_card_with_a_finality_counter() {
    let s = plenty(Scenario::new(), P1)
        .active_player(P1)
        .turn(2)
        .battlefield(P0, &[CHAOS_SHRINES_BLACK_CRYSTAL, HILL_GIANT])
        .battlefield(P1, &[BEAR_CUB, MOUNTAIN])
        .hand(
            P1,
            &[
                HARMLESS_OFFERING,
                LIGHTNING_BOLT,
                LIGHTNING_BOLT,
                LIGHTNING_BOLT,
            ],
        )
        .exile(P0, &[SERRA_ANGEL])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let cub = bf(&s, P1, &BEAR_CUB);
    let bolt = |s: &GameState, id| {
        resolve_stack(&cast(
            s,
            P1,
            &LIGHTNING_BOLT,
            vec![obj(id)],
            Payment::from_pool(),
        ))
    };
    let s = bolt(&give_away(&s, P1, cub), cub);
    let s = bolt(&s, bf(&s, P0, &HILL_GIANT));
    let (cub, giant) = (exiled(&s, &BEAR_CUB), exiled(&s, &HILL_GIANT));
    let s = resolve_top(&to_upkeep_trigger(&s));
    // Not a card exiled some other way.
    assert!(try_choose(&s, P0, vec![exiled(&s, &SERRA_ANGEL)]).is_err());
    assert!(try_choose(&s, P0, vec![cub, giant]).is_err());
    let declined = choose(&s, P0, vec![]);
    assert_eq!(declined.exile.len(), 3);
    let s = choose(&s, P0, vec![cub]);
    let cub = bf(&s, P0, &BEAR_CUB);
    assert_eq!(finality(&s, cub), 1);
    assert_eq!(s.object(cub).unwrap().owner, P1);
    exiled(&s, &HILL_GIANT);

    let mountain = bf(&s, P1, &MOUNTAIN);
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_stack(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![obj(cub)],
        Payment::tap(&[mountain]),
    ));
    let cub = exiled(&s, &BEAR_CUB);
    let turn = s.turn.number;
    let s = advance_until(&s, |s| {
        s.turn.number == turn + 2 && s.turn.step == Step::Upkeep
    });
    let s = resolve_top(&s);
    assert!(try_choose(&s, P0, vec![cub]).is_err());
    let giant = exiled(&s, &HILL_GIANT);
    let s = choose(&s, P0, vec![giant]);
    bf(&s, P0, &HILL_GIANT);
}

/// The cards it exiled can be returned once it's gone, by a trigger already
/// on the stack (rules 608.2h, 607.2a).
#[test]
fn chaos_shrines_black_crystal_gone_still_returns_a_card() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[CHAOS_SHRINES_BLACK_CRYSTAL, BEAR_CUB, FOREST, FOREST])
        .hand(P0, &[SHOCK, NATURALIZE])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = shock(&s, obj(bf(&s, P0, &BEAR_CUB)));
    let cub = exiled(&s, &BEAR_CUB);
    let s = to_upkeep_trigger(&advance_until(&s, |s| s.turn.number == 2));
    let crystal = bf(&s, P0, &CHAOS_SHRINES_BLACK_CRYSTAL);
    let lands = Payment::tap(&all_named(&s, P0, "Forest"));
    let s = resolve_top(&cast(&s, P0, &NATURALIZE, vec![obj(crystal)], lands));
    assert!(s.object(crystal).is_none());
    let s = choose(&resolve_top(&s), P0, vec![cub]);
    assert_eq!(finality(&s, bf(&s, P0, &BEAR_CUB)), 1);
}

// ----- Espers to Magicite ------------------------------------------------------------

/// "Exile each opponent's graveyard. When you do, choose up to one target
/// creature card exiled this way. Create a token that's a copy of that
/// card, except it's an artifact and it loses all other card types", with
/// its enters ability.
#[test]
fn espers_to_magicite_copies_an_exiled_creature_card_as_an_artifact() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[ESPERS_TO_MAGICITE])
        .graveyard(P0, &[HILL_GIANT])
        .graveyard(P1, &[ELVISH_VISIONARY, SHOCK, BEAR_CUB])
        .exile(P1, &[SERRA_ANGEL])
        .unknown_library(P0, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ESPERS_TO_MAGICITE,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.player(P1).graveyard.is_empty());
    assert!(s.find_in_graveyard(P0, &HILL_GIANT).is_some());
    // A reflexive trigger: the target is chosen now (ruling).
    assert!(triggers_waiting(&s));
    for wrong in [exiled(&s, &SHOCK), exiled(&s, &SERRA_ANGEL)] {
        assert!(try_targets(&s, P0, vec![obj(wrong)]).is_err());
    }
    let none = resolve_stack(&choose_targets(&s, P0, vec![]));
    assert_eq!(none.permanents().count(), 0);
    let visionary = exiled(&s, &ELVISH_VISIONARY);
    let s = resolve_stack(&choose_targets(&s, P0, vec![obj(visionary)]));
    let token = all_named(&s, P0, "Elvish Visionary")[0];
    let it = s.characteristics(token).unwrap();
    assert_eq!(it.types, vec![CardType::Artifact]);
    assert!(it.subtypes.is_empty(), "{:?}", it.subtypes);
    assert_eq!(it.colors, vec![Color::Green]);
    assert_eq!(s.player(P0).hand.len(), 1, "it entered");
    exiled(&s, &ELVISH_VISIONARY);
}

/// With an empty graveyard, or no creature card in it, nothing is created.
#[test]
fn espers_to_magicite_with_nothing_to_copy() {
    for graveyard in [&[][..], &[SHOCK][..]] {
        let s = plenty(Scenario::new(), P0)
            .hand(P0, &[ESPERS_TO_MAGICITE])
            .graveyard(P1, graveyard)
            .build();
        let mut s = resolve_top(&cast(
            &s,
            P0,
            &ESPERS_TO_MAGICITE,
            vec![],
            Payment::from_pool(),
        ));
        if triggers_waiting(&s) {
            s = resolve_stack(&choose_targets(&s, P0, vec![]));
        }
        let s = resolve_stack(&s);
        assert!(s.pending.is_none());
        assert_eq!(s.permanents().count(), 0);
        assert_eq!(s.exile.len(), graveyard.len());
    }
}

// ----- Fandaniel, Telophoroi Ascian ----------------------------------------------------

/// "Whenever you cast an instant or sorcery spell, surveil 1", before the
/// spell resolves.
#[test]
fn fandaniel_surveils_for_instants_and_sorceries() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[FANDANIEL_TELOPHOROI_ASCIAN])
        .hand(P0, &[SHOCK, BEAR_CUB])
        .library(P0, &[FOREST, ISLAND])
        .build();
    let cub = cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool());
    assert_eq!(cub.stack.len(), 1);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert!(matches!(
        &s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Surveil { .. },
            ..
        })
    ));
    assert_eq!(s.player(P1).life, 20);
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
}

/// "At the beginning of your end step, each opponent may sacrifice a
/// nontoken creature of their choice. Each opponent who doesn't loses 2
/// life for each instant and sorcery card in your graveyard."
#[test]
fn fandaniel_makes_the_opponent_sacrifice_or_lose_life() {
    let s = Scenario::new()
        .battlefield(P0, &[FANDANIEL_TELOPHOROI_ASCIAN])
        .battlefield(P1, &[BEAR_CUB, HILL_GIANT, FOREST])
        .permanent(P1, {
            let mut token = member("A Token", &["Spirit"]);
            token.is_token = true;
            token
        })
        .graveyard(P0, &[SHOCK, DIVINATION, SERRA_ANGEL])
        .graveyard(P1, &[SHOCK])
        .build();
    let (cub, giant) = (bf(&s, P1, &BEAR_CUB), bf(&s, P1, &HILL_GIANT));
    let s = through_end_step(&s);
    let Some(Decision::EffectChoice {
        player: P1,
        choice: EffectChoice::Sacrifice { candidates, .. },
        ..
    }) = &s.pending
    else {
        panic!("{:?}", s.pending)
    };
    // Not the token or the land.
    let mut candidates = candidates.clone();
    candidates.sort();
    let mut creatures = vec![cub, giant];
    creatures.sort();
    assert_eq!(candidates, creatures);
    let gave = choose(&s, P1, vec![cub]);
    assert_eq!(gave.player(P1).life, 20);
    assert!(gave.object(cub).is_none() && gave.object(giant).is_some());
    let kept = choose(&s, P1, vec![]);
    assert_eq!((kept.player(P1).life, kept.player(P0).life), (16, 20));
}

/// With no nontoken creature to sacrifice, they lose the life.
#[test]
fn fandaniel_drains_an_opponent_without_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[FANDANIEL_TELOPHOROI_ASCIAN])
        .graveyard(P0, &[SHOCK])
        .build();
    let s = through_end_step(&s);
    assert!(s.pending.is_none(), "{:?}", s.pending);
    assert_eq!(s.player(P1).life, 18);
}

/// "Your graveyard" is his controller's, counted as it resolves, though he's
/// gone.
#[test]
fn fandaniel_gone_still_counts_your_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[FANDANIEL_TELOPHOROI_ASCIAN, SWAMP, SWAMP, SWAMP])
        .graveyard(P0, &[SHOCK])
        .graveyard(P1, &[SHOCK, SHOCK, SHOCK])
        .hand(P0, &[MURDER])
        .unknown_library(P0, 5)
        .build();
    let fandaniel = bf(&s, P0, &FANDANIEL_TELOPHOROI_ASCIAN);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::End && s.priority == Some(P0) && !s.stack.is_empty()
    });
    let swamps = Payment::tap(&s.find_all_on_battlefield(P0, &SWAMP));
    let s = resolve_top(&cast(&s, P0, &MURDER, vec![obj(fandaniel)], swamps));
    let s = resolve_stack(&keep_all(&s));
    assert!(s.object(fandaniel).is_none());
    assert_eq!(s.player(P1).life, 16, "Shock and Murder");
}

// ----- Interceptor, Shadow's Hound -------------------------------------------------------

/// "Menace. Assassins you control have menace."
#[test]
fn interceptor_gives_your_assassins_menace() {
    let s = Scenario::new()
        .battlefield(P0, &[INTERCEPTOR_SHADOWS_HOUND, BEAR_CUB])
        .permanent(P0, member("Mine", &["Assassin"]))
        .permanent(P1, member("Theirs", &["Assassin"]))
        .build();
    let has = |id| s.has_keyword(id, Keyword::Menace);
    assert!(has(bf(&s, P0, &INTERCEPTOR_SHADOWS_HOUND)));
    assert!(has(all_named(&s, P0, "Mine")[0]));
    assert!(!has(all_named(&s, P1, "Theirs")[0]));
    assert!(!has(bf(&s, P0, &BEAR_CUB)));
}

/// "Whenever you attack with one or more legendary creatures, you may pay
/// {2}{B}. If you do, return this card from your graveyard to the
/// battlefield tapped and attacking": once for two of them, not for a
/// nonlegendary one, and never having attacked (ruling).
#[test]
fn interceptor_returns_attacking_with_a_legendary_creature() {
    let setup = |attackers: &[OracleId]| {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, attackers)
            .battlefield(P0, &[SWAMP, SWAMP, SWAMP])
            .graveyard(P0, &[INTERCEPTOR_SHADOWS_HOUND])
            .build();
        let ids: Vec<ObjectId> = attackers.iter().map(|c| bf(&s, P0, c)).collect();
        attack(&s, P0, &ids, P1)
    };
    assert!(setup(&[BEAR_CUB]).stack.is_empty());
    let s = setup(&[
        SIEGFRIED_FAMED_SWORDSMAN,
        SHADOW_MYSTERIOUS_ASSASSIN,
        BEAR_CUB,
    ]);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let declined = pay(&s, P0, None);
    assert!(
        declined
            .find_in_graveyard(P0, &INTERCEPTOR_SHADOWS_HOUND)
            .is_some()
    );
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let s = pay(&s, P0, Some(Payment::tap(&swamps)));
    let hound = s.object(bf(&s, P0, &INTERCEPTOR_SHADOWS_HOUND)).unwrap();
    assert!(hound.tapped && hound.is_attacking());
    assert!(s.stack.is_empty());
}

/// "Return this card from your graveyard": not from where it went since
/// (rule 400.7).
#[test]
fn interceptor_exiled_in_response_stays_exiled() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SIEGFRIED_FAMED_SWORDSMAN, SWAMP, SWAMP, SWAMP])
        .battlefield(P0, &[TORMODS_CRYPT])
        .graveyard(P0, &[INTERCEPTOR_SHADOWS_HOUND])
        .build();
    let siegfried = bf(&s, P0, &SIEGFRIED_FAMED_SWORDSMAN);
    let s = attack(&s, P0, &[siegfried], P1);
    assert_eq!(s.stack.len(), 1);
    let crypt = bf(&s, P0, &TORMODS_CRYPT);
    let me = vec![Target::Player(P0)];
    let s = resolve_top(&activate(&s, P0, crypt, 0, me, Payment::default()).unwrap());
    let s = resolve_top(&s);
    let s = if s.pending.is_some() {
        let swamps = s.find_all_on_battlefield(P0, &SWAMP);
        pay(&s, P0, Some(Payment::tap(&swamps)))
    } else {
        s
    };
    exiled(&s, &INTERCEPTOR_SHADOWS_HOUND);
}

// ----- Reaper's Scythe ----------------------------------------------------------------------

/// Job select; "At the beginning of your end step, put a soul counter on
/// this Equipment for each player who lost life this turn": two for both
/// players, one for one (however often), none for none; each is +1/+1.
#[test]
fn reapers_scythe_counts_players_who_lost_life() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[REAPERS_SCYTHE, SHOCK, SHOCK])
        .battlefield(P0, &[BEAR_CUB])
        .build();
    let s = resolve_stack(&cast(&s, P0, &REAPERS_SCYTHE, vec![], Payment::from_pool()));
    let hero = all_named(&s, P0, "Hero Token")[0];
    let scythe = bf(&s, P0, &REAPERS_SCYTHE);
    assert_eq!(pt(&s, hero), (1, 1));
    assert!(s.characteristics(hero).unwrap().has_subtype("Assassin"));
    assert_eq!(souls(&through_end_step(&s), scythe), 0);

    let one = shock(&shock(&s, Target::Player(P1)), Target::Player(P1));
    let one = through_end_step(&one);
    assert_eq!((souls(&one, scythe), pt(&one, hero)), (1, (2, 2)));

    let both = shock(&shock(&s, Target::Player(P0)), Target::Player(P1));
    let both = through_end_step(&both);
    assert_eq!((souls(&both, scythe), pt(&both, hero)), (2, (3, 3)));

    // "Death Sickle — Equip {2}".
    let cub = bf(&s, P0, &BEAR_CUB);
    let i = ability_index(&s, scythe, "Equip");
    let s =
        resolve_top(&activate(&s, P0, scythe, i, vec![obj(cub)], Payment::from_pool()).unwrap());
    assert_eq!(s.object(scythe).unwrap().attached_to, Some(cub));
    assert!(!s.characteristics(hero).unwrap().has_subtype("Assassin"));
}

// ----- Rejoin the Fight ------------------------------------------------------------------------

/// "Mill three cards. Then ... each opponent chooses a creature card in
/// your graveyard .... Return each card chosen this way to the battlefield
/// under your control": the opponent chooses, the milled cards included.
#[test]
fn rejoin_the_fight_returns_the_card_the_opponent_chooses() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[REJOIN_THE_FIGHT])
        .library(P0, &[BEAR_CUB, FOREST, SHOCK, ISLAND])
        .graveyard(P0, &[SERRA_ANGEL])
        .graveyard(P1, &[HILL_GIANT])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &REJOIN_THE_FIGHT,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).library.len(), 1);
    let cub = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    for wrong in [
        s.find_in_graveyard(P1, &HILL_GIANT).unwrap(),
        s.find_in_graveyard(P0, &FOREST).unwrap(),
    ] {
        assert!(try_choose(&s, P1, vec![wrong]).is_err());
    }
    assert!(try_choose(&s, P1, vec![]).is_err());
    let s = choose(&s, P1, vec![cub]);
    bf(&s, P0, &BEAR_CUB);
    assert!(s.find_in_graveyard(P0, &SERRA_ANGEL).is_some());
}

/// With no creature card there, nothing returns.
#[test]
fn rejoin_the_fight_with_no_creature_card() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[REJOIN_THE_FIGHT])
        .library(P0, &[FOREST, SHOCK])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &REJOIN_THE_FIGHT,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.pending.is_none() && !s.is_finished());
    assert_eq!(s.permanents().count(), 0);
}

// ----- Shadow, Mysterious Assassin -----------------------------------------------------------------

/// "Throw — Whenever Shadow deals combat damage to a player, you may
/// sacrifice another nonland permanent. If you do, draw two cards and each
/// opponent loses life equal to the mana value of the sacrificed
/// permanent." Ruling: X is 0.
#[test]
fn shadow_throws_another_nonland_permanent() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                SHADOW_MYSTERIOUS_ASSASSIN,
                SERRA_ANGEL,
                BLITZBALL_STADIUM,
                FOREST,
            ],
        )
        .battlefield(P1, &[BEAR_CUB])
        .unknown_library(P0, 5)
        .build();
    let shadow = bf(&s, P0, &SHADOW_MYSTERIOUS_ASSASSIN);
    assert!(s.has_keyword(shadow, Keyword::Deathtouch));
    let s = resolve_top(&hit_unblocked(&s, shadow));
    assert_eq!(s.player(P1).life, 17);
    for wrong in [shadow, bf(&s, P0, &FOREST), bf(&s, P1, &BEAR_CUB)] {
        assert!(try_choose(&s, P0, vec![wrong]).is_err());
    }
    // Serra Angel's mana value is 5; Blitzball Stadium's ({X}{U}) is 1.
    let angel = choose(&s, P0, vec![bf(&s, P0, &SERRA_ANGEL)]);
    assert_eq!(
        (angel.player(P1).life, angel.player(P0).hand.len()),
        (12, 2)
    );
    let stadium = choose(&s, P0, vec![bf(&s, P0, &BLITZBALL_STADIUM)]);
    assert_eq!(
        (stadium.player(P1).life, stadium.player(P0).hand.len()),
        (16, 2)
    );
    let declined = choose(&s, P0, vec![]);
    assert_eq!(
        (declined.player(P1).life, declined.player(P0).hand.len()),
        (17, 0)
    );
}

// ----- Siegfried, Famed Swordsman --------------------------------------------------------------------

/// "When Siegfried enters, mill three cards. Then put X +1/+1 counters on
/// Siegfried, where X is twice the number of creature cards in your
/// graveyard": the milled ones count, an opponent's don't, and X is
/// calculated once (ruling).
#[test]
fn siegfried_enters_with_two_counters_for_each_creature_card() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[SIEGFRIED_FAMED_SWORDSMAN, SHOCK])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .library(P0, &[BEAR_CUB, FOREST, SHOCK, ISLAND])
        .graveyard(P0, &[SERRA_ANGEL])
        .graveyard(P1, &[HILL_GIANT])
        .build();
    let s = resolve_stack(&cast(
        &s,
        P0,
        &SIEGFRIED_FAMED_SWORDSMAN,
        vec![],
        Payment::from_pool(),
    ));
    let siegfried = bf(&s, P0, &SIEGFRIED_FAMED_SWORDSMAN);
    assert!(s.has_keyword(siegfried, Keyword::Menace));
    assert_eq!(s.player(P0).library.len(), 1);
    assert_eq!(pt(&s, siegfried), (6, 6));
    let s = shock(&s, obj(bf(&s, P0, &GRIZZLY_BEARS)));
    assert_eq!(pt(&s, siegfried), (6, 6));
}

// ----- The Destined Black Mage ----------------------------------------------------------------------------

/// "Whenever you cast a noncreature spell, The Destined Black Mage deals 1
/// damage to each opponent. If you have a full party, it deals 3 damage to
/// each opponent instead."
#[test]
fn the_destined_black_mage_pings_for_one_or_three() {
    let setup = |types: &[&str]| {
        let s = plenty(Scenario::new(), P0)
            .battlefield(P0, &[THE_DESTINED_BLACK_MAGE])
            .permanent(P0, member("One", &["Cleric"]))
            .permanent(P0, member("Two", &["Rogue"]))
            .permanent(P0, member("Three", types))
            .hand(P0, &[LIGHTNING_BOLT, GRIZZLY_BEARS])
            .battlefield(P1, &[HILL_GIANT])
            .build();
        let giant = bf(&s, P1, &HILL_GIANT);
        let bears = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
        assert_eq!(bears.stack.len(), 1, "a creature spell");
        let s = resolve_top(&cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![obj(giant)],
            Payment::from_pool(),
        ));
        assert!(s.object(giant).is_some(), "the Bolt is still on the stack");
        s.player(P1).life
    };
    assert_eq!(setup(&["Wizard"]), 19);
    assert_eq!(setup(&["Warrior"]), 17);
}

/// "{B}, {T}: Another target creature you control gains deathtouch until
/// end of turn."
#[test]
fn the_destined_black_mage_gives_another_creature_deathtouch() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_DESTINED_BLACK_MAGE, BEAR_CUB])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Black, 1)
        .unknown_library(P1, 3)
        .build();
    let (mage, cub) = (bf(&s, P0, &THE_DESTINED_BLACK_MAGE), bf(&s, P0, &BEAR_CUB));
    let gain = |id| {
        use_ability(
            &s,
            P0,
            &THE_DESTINED_BLACK_MAGE,
            "Another target creature",
            vec![obj(id)],
        )
    };
    assert!(gain(mage).is_err() && gain(bf(&s, P1, &HILL_GIANT)).is_err());
    let s = resolve_top(&gain(cub).unwrap());
    assert!(s.has_keyword(cub, Keyword::Deathtouch));
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    assert!(!s.has_keyword(cub, Keyword::Deathtouch));
    assert!(s.has_keyword(mage, Keyword::Deathtouch));
}

// ----- The Falcon, Airship Restored ---------------------------------------------------------------------------

/// Crew 2, flying; "Whenever The Falcon deals combat damage to a player,
/// you may sacrifice it. When you do, return target creature card from your
/// graveyard to the battlefield": the target is chosen after the sacrifice
/// (ruling).
#[test]
fn the_falcon_trades_itself_for_a_creature_card() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_FALCON_AIRSHIP_RESTORED, BEAR_CUB])
        .permanent(P0, member("Weakling", &["Human"]))
        .graveyard(P0, &[SERRA_ANGEL, SHOCK])
        .graveyard(P1, &[HILL_GIANT])
        .build();
    let falcon = bf(&s, P0, &THE_FALCON_AIRSHIP_RESTORED);
    let cub = bf(&s, P0, &BEAR_CUB);
    let i = ability_index(&s, falcon, "Crew");
    let crew = |id| activate(&s, P0, falcon, i, vec![], tapping(&[id]));
    assert!(crew(all_named(&s, P0, "Weakling")[0]).is_err());
    let s = resolve_top(&crew(cub).unwrap());
    assert!(s.has_keyword(falcon, Keyword::Flying));
    let s = resolve_top(&hit_unblocked(&s, falcon));
    assert_eq!(s.player(P1).life, 16);
    let kept = choose(&s, P0, vec![]);
    assert!(kept.object(falcon).is_some() && kept.pending.is_none());
    let s = choose(&s, P0, vec![falcon]);
    assert!(
        s.find_in_graveyard(P0, &THE_FALCON_AIRSHIP_RESTORED)
            .is_some()
    );
    assert!(triggers_waiting(&s));
    for wrong in [
        s.find_in_graveyard(P0, &SHOCK).unwrap(),
        s.find_in_graveyard(P1, &HILL_GIANT).unwrap(),
    ] {
        assert!(try_targets(&s, P0, vec![obj(wrong)]).is_err());
    }
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(angel)]));
    assert!(!s.object(bf(&s, P0, &SERRA_ANGEL)).unwrap().tapped);
}

/// "{4}{B}: Return this card from your graveyard to the battlefield
/// tapped."
#[test]
fn the_falcon_returns_from_the_graveyard_tapped() {
    let s = Scenario::new()
        .graveyard(P0, &[THE_FALCON_AIRSHIP_RESTORED])
        .mana(P0, ManaType::Black, 5)
        .build();
    let card = s
        .find_in_graveyard(P0, &THE_FALCON_AIRSHIP_RESTORED)
        .unwrap();
    let i = ability_index(&s, card, "Return this card");
    let s = resolve_top(&activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap());
    let falcon = bf(&s, P0, &THE_FALCON_AIRSHIP_RESTORED);
    assert!(s.object(falcon).unwrap().tapped);
    // On the battlefield the ability doesn't work.
    let s = Scenario::new()
        .battlefield(P0, &[THE_FALCON_AIRSHIP_RESTORED])
        .mana(P0, ManaType::Black, 5)
        .build();
    let falcon = bf(&s, P0, &THE_FALCON_AIRSHIP_RESTORED);
    assert!(activate(&s, P0, falcon, i, vec![], Payment::from_pool()).is_err());
}

// ----- Transpose ----------------------------------------------------------------------------------------------------

/// "Draw a card, then discard a card. You lose 1 life. If this spell was
/// cast from your hand, create a 0/1 black Wizard creature token ...";
/// rebound casts it again from exile, without another Wizard, whose own
/// trigger sees that spell.
#[test]
fn transpose_makes_a_wizard_only_from_your_hand_and_rebounds() {
    let s = Scenario::new()
        .hand(P0, &[TRANSPOSE])
        .mana(P0, ManaType::Black, 3)
        .library(P0, &[FOREST, ISLAND, MOUNTAIN, SWAMP])
        .unknown_library(P1, 5)
        .build();
    let s = resolve_stack(&cast(&s, P0, &TRANSPOSE, vec![], Payment::from_pool()));
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert_eq!(s.player(P0).life, 19);
    let wizard = all_named(&s, P0, "Wizard Token")[0];
    assert_eq!(pt(&s, wizard), (0, 1));
    assert_eq!(
        s.characteristics(wizard).unwrap().colors,
        vec![Color::Black]
    );
    let card = exiled(&s, &TRANSPOSE);
    let s = resolve_top(&advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::Upkeep
    }));
    let declined = resolve_stack(&option(&s, P0, 0));
    exiled(&declined, &TRANSPOSE);
    let s = cast_from(&s, P0, card, vec![], free()).unwrap();
    // The Wizard's trigger resolves before the spell (ruling).
    let s = resolve_top(&s);
    assert_eq!((s.player(P1).life, s.player(P0).life), (19, 19));
    let s = resolve_stack(&s);
    assert_eq!(s.player(P0).life, 18);
    assert!(s.find_in_graveyard(P0, &ISLAND).is_some());
    assert_eq!(all_named(&s, P0, "Wizard Token").len(), 1);
    assert!(s.find_in_graveyard(P0, &TRANSPOSE).is_some());
}

/// It discards a card of its controller's choice.
#[test]
fn transpose_chooses_the_discard() {
    let s = Scenario::new()
        .hand(P0, &[TRANSPOSE, SHOCK])
        .mana(P0, ManaType::Black, 3)
        .library(P0, &[FOREST, ISLAND])
        .build();
    let s = resolve_top(&cast(&s, P0, &TRANSPOSE, vec![], Payment::from_pool()));
    let shock = s.find_in_hand(P0, &SHOCK).unwrap();
    let s = choose(&s, P0, vec![shock]);
    assert!(s.find_in_graveyard(P0, &SHOCK).is_some());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

// ----- Eye of Nidhogg ---------------------------------------------------------------

/// "Enchanted creature is a black Dragon with base power and toughness 4/2,
/// has flying and deathtouch, and is goaded." It keeps its other types and
/// supertypes and its counters (rulings). "When Eye of Nidhogg is put into a
/// graveyard from the battlefield, return it to its owner's hand."
#[test]
fn eye_of_nidhogg_makes_a_goaded_dragon_and_comes_back() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[EYE_OF_NIDHOGG, SHOCK])
        .battlefield(P1, &[ORNITHOPTER, GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let thopter = bf(&s, P1, &ORNITHOPTER);
    let s = play(&s, P0, &EYE_OF_NIDHOGG, vec![obj(thopter)]);
    let c = s.characteristics(thopter).unwrap();
    assert_eq!(c.subtypes, vec!["Dragon".to_string()]);
    assert!(c.has_type(CardType::Artifact) && c.has_type(CardType::Creature));
    assert_eq!(c.colors, vec![Color::Black]);
    assert_eq!(pt(&s, thopter), (4, 2));
    assert!(s.has_keyword(thopter, Keyword::Flying));
    assert!(s.has_keyword(thopter, Keyword::Deathtouch));
    assert_eq!(s.goaders(thopter), vec![P0]);
    let theirs = advance_until(&s, |s| {
        s.turn.active_player == P1 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    assert!(try_declare_attack(&theirs, P1, &[], P0).is_err());
    let s = shock(&s, obj(thopter));
    assert!(s.find_on_battlefield(P1, &ORNITHOPTER).is_none());
    assert!(s.find_in_hand(P0, &EYE_OF_NIDHOGG).is_some());
}

/// A copy wasn't cast: no Wizard, and no rebound (rules 707.10, 702.88a).
#[test]
fn transpose_copied_makes_no_wizard() {
    let copy = CardDefinition::instant(OracleId::new("copy"), "Copy", "{0}").spell(
        vec![TargetSpec::object(ObjectFilter::spell())],
        Effect::copy_spell(0),
    );
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[TRANSPOSE])
        .card_in_hand(P0, copy)
        .library(P0, &[ISLAND; 5])
        .build();
    let s = cast(&s, P0, &TRANSPOSE, vec![], Payment::from_pool());
    let spell = vec![obj(s.stack[0].source_object())];
    let copy = OracleId::new("copy");
    let s = resolve_top(&cast(&s, P0, &copy, spell, Payment::default()));
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    assert_eq!((s.stack.len(), s.player(P0).life), (1, 19));
    assert!(all_named(&s, P0, "Wizard Token").is_empty() && s.exile.is_empty());
    let s = resolve_stack(&s);
    assert_eq!(all_named(&s, P0, "Wizard Token").len(), 1);
}
