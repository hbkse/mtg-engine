//! Behaviour tests for the blue Star Trek Commander (TRC) cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

fn blue(s: Scenario, n: u32) -> Scenario {
    s.mana(P0, ManaType::Blue, n)
}

fn named(counter: &str) -> CounterKind {
    CounterKind::Named(counter.into())
}

fn counters(s: &GameState, id: ObjectId, kind: &CounterKind) -> u32 {
    s.object(id).unwrap().counter(kind)
}

fn plus(s: &GameState, id: ObjectId) -> u32 {
    counters(s, id, &CounterKind::PlusOnePlusOne)
}

fn charge(s: &GameState, id: ObjectId) -> u32 {
    counters(s, id, &named("charge"))
}

fn tapped(s: &GameState, id: ObjectId) -> bool {
    s.object(id).unwrap().tapped
}

fn hand(s: &GameState, player: PlayerId) -> usize {
    s.player(player).hand.len()
}

/// How many permanents with this name `player` controls.
fn called(s: &GameState, player: PlayerId, name: &str) -> usize {
    s.permanents_controlled_by(player)
        .iter()
        .filter(|id| s.object(**id).unwrap().card.name == name)
        .count()
}

fn mana_ability(s: &GameState, id: ObjectId) -> Option<usize> {
    s.abilities_of(id)
        .iter()
        .position(|a| matches!(a, Ability::Activated(a) if a.mana_ability))
}

/// P0 stations `ship` by tapping `creature`, and it resolves.
fn station(s: &GameState, ship: ObjectId, creature: ObjectId) -> GameState {
    let i = s
        .abilities_of(ship)
        .iter()
        .position(|a| *a == Ability::station())
        .unwrap();
    resolve_top(&activate(s, P0, ship, i, vec![], tapping(&[creature])).unwrap())
}

/// P0's `spell`, cast from the pool, leaves the stack and so does
/// everything it triggers.
fn play_all(s: &GameState, player: PlayerId, card: &OracleId, targets: Vec<Target>) -> GameState {
    resolve_stack(&cast(s, player, card, targets, Payment::from_pool()))
}

/// The same position, with P1 holding priority.
fn p0_passes(s: &GameState) -> GameState {
    act(s, GameAction::pass(P0))
}

// ----- Ambulatory Reactor ----------------------------------------------------

/// Ambulatory Reactor: "Artifact creatures you control have '{T}: Add {C}.
/// Spend this mana only to cast an artifact spell or activate an ability of
/// an artifact source.'" Itself included; not a noncreature artifact, a
/// nonartifact creature or an opponent's.
#[test]
fn ambulatory_reactor_gives_artifact_creatures_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[AMBULATORY_REACTOR, MEMNITE, SPELLBOOK, BEAR_CUB])
        .battlefield(P1, &[MEMNITE])
        .build();
    assert!(mana_ability(&s, bf(&s, P0, &AMBULATORY_REACTOR)).is_some());
    assert!(mana_ability(&s, bf(&s, P0, &MEMNITE)).is_some());
    assert!(mana_ability(&s, bf(&s, P0, &SPELLBOOK)).is_none());
    assert!(mana_ability(&s, bf(&s, P0, &BEAR_CUB)).is_none());
    assert!(mana_ability(&s, bf(&s, P1, &MEMNITE)).is_none());
}

/// The mana casts an artifact spell or pays for an artifact source's
/// ability, never a nonartifact spell.
#[test]
fn ambulatory_reactor_mana_is_for_artifacts() {
    let s = Scenario::new()
        .battlefield(P0, &[AMBULATORY_REACTOR, MEMNITE, MIND_STONE])
        .hand(P0, &[MIND_STONE, GOBLIN_PIKER])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Red, 1)
        .build();
    let memnite = bf(&s, P0, &MEMNITE);
    let i = mana_ability(&s, memnite).unwrap();
    let s = activate(&s, P0, memnite, i, vec![], Payment::default()).unwrap();
    assert!(
        try_cast(&s, P0, &GOBLIN_PIKER, vec![], Payment::from_pool()).is_err(),
        "not for a creature that isn't an artifact"
    );
    assert_eq!(
        called(&play(&s, P0, &MIND_STONE, vec![]), P0, "Mind Stone"),
        2
    );
    let s = Scenario::new()
        .battlefield(P0, &[AMBULATORY_REACTOR, MEMNITE, MIND_STONE])
        .unknown_library(P0, 3)
        .build();
    let memnite = bf(&s, P0, &MEMNITE);
    let s = activate(&s, P0, memnite, i, vec![], Payment::default()).unwrap();
    let s = resolve_top(&use_ability(&s, P0, &MIND_STONE, "Draw a card", vec![]).unwrap());
    assert_eq!(hand(&s, P0), 1, "an ability of an artifact source");
}

// ----- Borg Scout Sphere -----------------------------------------------------

/// Borg Scout Sphere: "When this Spacecraft enters, draw a card." At 6+
/// charge counters it's a 5/5 artifact creature and artifact creatures you
/// control, itself included, have flying.
#[test]
fn borg_scout_sphere_draws_then_gives_flying_at_six() {
    let s = blue(Scenario::new(), 3)
        .hand(P0, &[BORG_SCOUT_SPHERE])
        .battlefield(P0, &[SERRA_ANGEL, BEAR_CUB, MEMNITE])
        .battlefield(P1, &[MEMNITE])
        .unknown_library(P0, 3)
        .build();
    let s = play_all(&s, P0, &BORG_SCOUT_SPHERE, vec![]);
    assert_eq!(hand(&s, P0), 1);
    let sphere = bf(&s, P0, &BORG_SCOUT_SPHERE);
    let memnite = bf(&s, P0, &MEMNITE);
    let s = station(&s, sphere, bf(&s, P0, &SERRA_ANGEL));
    assert_eq!(charge(&s, sphere), 4);
    assert!(!s.is_creature(sphere) && !s.has_keyword(memnite, Keyword::Flying));
    let s = station(&s, sphere, bf(&s, P0, &BEAR_CUB));
    assert_eq!(charge(&s, sphere), 6);
    assert!(s.is_creature(sphere));
    assert_eq!(pt(&s, sphere), (5, 5));
    assert!(s.has_keyword(sphere, Keyword::Flying));
    assert!(s.has_keyword(memnite, Keyword::Flying));
    assert!(!s.has_keyword(bf(&s, P0, &BEAR_CUB), Keyword::Flying));
    assert!(!s.has_keyword(bf(&s, P1, &MEMNITE), Keyword::Flying));
}

// ----- Chief Miles O'Brien ---------------------------------------------------

/// Chief Miles O'Brien: on your second draw, "double the number of each
/// kind of counter on target artifact or creature you control". Not an
/// opponent's creature, nor a land.
#[test]
fn chief_miles_obrien_doubles_each_kind_of_counter() {
    let s = blue(Scenario::new(), 3)
        .hand(P0, &[DIVINATION])
        .battlefield(P0, &[CHIEF_MILES_OBRIEN, MEMNITE, SPELLBOOK, ISLAND])
        .counters(P0, &MEMNITE, CounterKind::PlusOnePlusOne, 2)
        .counters(P0, &MEMNITE, named("charge"), 3)
        .battlefield(P1, &[BEAR_CUB])
        .unknown_library(P0, 5)
        .build();
    let s = play(&s, P0, &DIVINATION, vec![]);
    let Some(Decision::TriggerTargets { .. }) = &s.pending else {
        panic!("expected targets, got {:?}", s.pending);
    };
    for bad in [bf(&s, P1, &BEAR_CUB), bf(&s, P0, &ISLAND)] {
        let targets = vec![obj(bad)];
        let action = GameAction::ChooseTargets {
            player: P0,
            targets,
        };
        assert!(apply(&s, action, &ApplyFlags::NONE).is_err());
    }
    let memnite = bf(&s, P0, &MEMNITE);
    let doubled = resolve_top(&choose_targets(&s, P0, vec![obj(memnite)]));
    assert_eq!(plus(&doubled, memnite), 4);
    assert_eq!(charge(&doubled, memnite), 6);
    let book = bf(&s, P0, &SPELLBOOK);
    let nothing = resolve_top(&choose_targets(&s, P0, vec![obj(book)]));
    assert!(nothing.pending.is_none() && nothing.stack.is_empty());
}

// ----- Co-Option Adjutant ----------------------------------------------------

/// Co-Option Adjutant: "Artifact creatures you control have 'Whenever this
/// creature deals combat damage to a player, draw a card.'"
#[test]
fn co_option_adjutant_draws_for_each_artifact_creature_that_hits() {
    let s = Scenario::new()
        .battlefield(P0, &[CO_OPTION_ADJUTANT, MEMNITE, BEAR_CUB])
        .unknown_library(P0, 5)
        .build();
    let all = [&CO_OPTION_ADJUTANT, &MEMNITE, &BEAR_CUB].map(|c| bf(&s, P0, c));
    let s = attack(&to_declare_attackers(&s), P0, &all, P1);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    });
    assert_eq!(s.stack.len(), 2, "not the bear's");
    assert_eq!(hand(&resolve_stack(&s), P0), 2);
}

// ----- Colossal Clone Master -------------------------------------------------

fn clone_master_entering(s: Scenario) -> GameState {
    let s = blue(s, 6).hand(P0, &[COLOSSAL_CLONE_MASTER]).build();
    let s = play(&s, P0, &COLOSSAL_CLONE_MASTER, vec![]);
    assert!(matches!(s.pending, Some(Decision::EnterAsCopy { .. })));
    s
}

/// Colossal Clone Master: a copy of any creature, "except it isn't
/// legendary and it has 'This creature's power and toughness are each equal
/// to the number of differently named lands you control.'"
#[test]
fn colossal_clone_master_copies_a_legend_sized_by_your_lands() {
    let s = clone_master_entering(
        Scenario::new()
            .battlefield(
                P0,
                &[ISAMARU_HOUND_OF_KONDA, ISLAND, ISLAND, FOREST, PLAINS],
            )
            .battlefield(P1, &[SWAMP]),
    );
    let isamaru = bf(&s, P0, &ISAMARU_HOUND_OF_KONDA);
    let s = choose(&s, P0, vec![isamaru]);
    assert!(s.pending.is_none(), "no legend rule: {:?}", s.pending);
    let both = s.find_all_on_battlefield(P0, &ISAMARU_HOUND_OF_KONDA);
    assert_eq!(both.len(), 2);
    let copy = *both.iter().find(|id| **id != isamaru).unwrap();
    assert_eq!(pt(&s, copy), (3, 3), "Island, Forest and Plains");
    assert_eq!(pt(&s, isamaru), (2, 2));
}

/// Two characteristic-defining abilities: a copied Tarmogoyf still has its
/// own, but the one it gained applies after it. A Clone of the copy has the
/// ability too (707.9a: it's part of the copiable values).
#[test]
fn colossal_clone_master_copying_tarmogoyf_and_copied_in_turn() {
    let s = clone_master_entering(
        Scenario::new()
            .battlefield(P0, &[ISLAND, FOREST])
            .hand(P0, &[CLONE])
            .mana(P0, ManaType::Blue, 4)
            .graveyard(P1, &[SHOCK, DIVINATION, BEAR_CUB, SPELLBOOK])
            .battlefield(P1, &[TARMOGOYF]),
    );
    let goyf = bf(&s, P1, &TARMOGOYF);
    assert_eq!(pt(&s, goyf), (4, 5));
    let s = choose(&s, P0, vec![goyf]);
    let copy = bf(&s, P0, &TARMOGOYF);
    assert_eq!(pt(&s, copy), (2, 2));
    let s = choose(&play(&s, P0, &CLONE, vec![]), P0, vec![copy]);
    let copies = s.find_all_on_battlefield(P0, &TARMOGOYF);
    assert_eq!(copies.len(), 2);
    assert!(copies.iter().all(|c| pt(&s, *c) == (2, 2)));
}

/// The copied creature's enters ability triggers. Copying nothing (you
/// "may"), or with no land, it's a 0/0 and dies.
#[test]
fn colossal_clone_master_enter_abilities_and_declining() {
    let s = clone_master_entering(
        Scenario::new()
            .battlefield(P0, &[ISLAND])
            .battlefield(P1, &[ELVISH_VISIONARY])
            .unknown_library(P0, 3),
    );
    let visionary = bf(&s, P1, &ELVISH_VISIONARY);
    let copied = resolve_stack(&choose(&s, P0, vec![visionary]));
    assert_eq!(hand(&copied, P0), 1, "the copy's enters ability");
    assert_eq!(pt(&copied, bf(&copied, P0, &ELVISH_VISIONARY)), (1, 1));
    let declined = choose(&s, P0, vec![]);
    assert!(
        declined
            .find_in_graveyard(P0, &COLOSSAL_CLONE_MASTER)
            .is_some()
    );
    let s = clone_master_entering(Scenario::new().battlefield(P1, &[BEAR_CUB]));
    let s = choose(&s, P0, vec![bf(&s, P1, &BEAR_CUB)]);
    assert!(s.find_in_graveyard(P0, &COLOSSAL_CLONE_MASTER).is_some());
}

// ----- Cryogenic Stasis ------------------------------------------------------

/// Cryogenic Stasis: "Tap target creature and put a stun counter on it.
/// Draw a card." With its target gone it doesn't resolve: no card.
#[test]
fn cryogenic_stasis_taps_stuns_and_draws() {
    let s = blue(Scenario::new(), 2)
        .hand(P0, &[CRYOGENIC_STASIS])
        .hand(P1, &[UNSUMMON])
        .mana(P1, ManaType::Blue, 1)
        .battlefield(P1, &[BEAR_CUB])
        .unknown_library(P0, 3)
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = cast(
        &s,
        P0,
        &CRYOGENIC_STASIS,
        vec![obj(bear)],
        Payment::from_pool(),
    );
    let done = resolve_top(&s);
    assert!(tapped(&done, bear));
    assert_eq!(counters(&done, bear, &named("stun")), 1);
    assert_eq!(hand(&done, P0), 1);
    let s = play_all(&p0_passes(&s), P1, &UNSUMMON, vec![obj(bear)]);
    assert!(s.stack.is_empty());
    assert_eq!(hand(&s, P0), 0);
}

// ----- Data, Exploring Humanity ----------------------------------------------

/// Data, Exploring Humanity: on your second draw, discover 4: past lands
/// and cards of mana value 5 or more, then cast the card free or put it
/// into your hand; the rest go to the bottom.
#[test]
fn data_exploring_humanity_discovers_four_on_the_second_draw() {
    let s = blue(Scenario::new(), 3)
        .hand(P0, &[DIVINATION])
        .battlefield(P0, &[DATA_EXPLORING_HUMANITY])
        .library(
            P0,
            &[
                ISLAND,
                ISLAND,
                FOREST,
                SERRA_ANGEL,
                HILL_GIANT,
                PLAINS,
                BEAR_CUB,
            ],
        )
        .build();
    let s = resolve_stack(&play(&s, P0, &DIVINATION, vec![]));
    let Some(Decision::EffectChoice {
        choice: EffectChoice::CastIfAble { card, .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected the discover cast, got {:?}", s.pending);
    };
    assert_eq!(
        s.object(card).unwrap().card.name,
        "Hill Giant",
        "Serra Angel has mana value 5"
    );
    let cast_it = resolve_top(&cast_from(&s, P0, card, vec![], free()).unwrap());
    assert!(cast_it.find_on_battlefield(P0, &HILL_GIANT).is_some());
    let kept = option(&s, P0, 0);
    assert!(kept.find_in_hand(P0, &HILL_GIANT).is_some());
    let library = &kept.player(P0).library;
    assert_eq!(library.len(), 4);
    assert_eq!(
        find_in_library(&kept, P0, &PLAINS),
        library.first().copied(),
        "the Forest and the Angel went under"
    );
}

// ----- Data, Professor of Humanities -----------------------------------------

/// Data, Professor of Humanities: "Whenever you draw your second card each
/// turn, create two 1/1 blue Faerie creature tokens with flying." He needn't
/// have been there for the first; the third draw doesn't trigger.
#[test]
fn data_professor_of_humanities_makes_two_faeries_on_the_second_draw() {
    let s = blue(Scenario::new(), 10)
        .hand(
            P0,
            &[
                THINK_TWICE,
                THINK_TWICE,
                THINK_TWICE,
                DATA_PROFESSOR_OF_HUMANITIES,
            ],
        )
        .unknown_library(P0, 5)
        .build();
    let s = play_all(&s, P0, &THINK_TWICE, vec![]);
    let s = play_all(&s, P0, &DATA_PROFESSOR_OF_HUMANITIES, vec![]);
    assert_eq!(called(&s, P0, "Faerie Token"), 0);
    let s = play_all(&s, P0, &THINK_TWICE, vec![]);
    assert_eq!(called(&s, P0, "Faerie Token"), 2);
    let faerie = s
        .permanents_controlled_by(P0)
        .into_iter()
        .find(|id| s.object(*id).unwrap().card.name == "Faerie Token")
        .unwrap();
    assert_eq!(pt(&s, faerie), (1, 1));
    assert!(s.has_keyword(faerie, Keyword::Flying));
    let s = play_all(&s, P0, &THINK_TWICE, vec![]);
    assert_eq!(called(&s, P0, "Faerie Token"), 2);
}

// ----- Exocomp ---------------------------------------------------------------

/// Exocomp: a 3/1 artifact creature with flying.
#[test]
fn exocomp_flies() {
    let s = Scenario::new().battlefield(P0, &[EXOCOMP]).build();
    let exocomp = bf(&s, P0, &EXOCOMP);
    assert_eq!(pt(&s, exocomp), (3, 1));
    assert!(s.has_keyword(exocomp, Keyword::Flying));
}

// ----- Fleet Captain Christopher Pike ----------------------------------------

/// Fleet Captain Christopher Pike: "{1}, {T}: Untap two other target
/// creatures" and "{2}, {T}: Tap two other target creatures": exactly two,
/// different, never himself, tapped or not.
#[test]
fn fleet_captain_christopher_pike_untaps_or_taps_two_others() {
    let s = blue(Scenario::new(), 2)
        .battlefield(P0, &[FLEET_CAPTAIN_CHRISTOPHER_PIKE, BEAR_CUB])
        .battlefield_tapped(P1, &[SERRA_ANGEL])
        .build();
    let pike = bf(&s, P0, &FLEET_CAPTAIN_CHRISTOPHER_PIKE);
    let bear = bf(&s, P0, &BEAR_CUB);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let go = |fragment: &str, targets: Vec<Target>| {
        use_ability(&s, P0, &FLEET_CAPTAIN_CHRISTOPHER_PIKE, fragment, targets)
    };
    let both = vec![obj(bear), obj(angel)];
    let untapped = resolve_top(&go("Untap", both.clone()).unwrap());
    assert!(!tapped(&untapped, bear) && !tapped(&untapped, angel));
    assert!(tapped(&untapped, pike));
    assert_eq!(untapped.player(P0).mana_pool.total(), 1);
    let all = resolve_top(&go(": Tap two", both).unwrap());
    assert!(tapped(&all, bear) && tapped(&all, angel));
    assert_eq!(all.player(P0).mana_pool.total(), 0);
    for bad in [
        vec![obj(bear)],
        vec![obj(bear), obj(bear)],
        vec![obj(bear), obj(pike)],
    ] {
        assert!(go("Untap", bad.clone()).is_err());
        assert!(go(": Tap two", bad).is_err());
    }
}

// ----- Geordi La Forge, Innovator --------------------------------------------

/// Geordi La Forge, Innovator "can't be blocked if you control a
/// Spacecraft" (a noncreature one counts, an opponent's doesn't), and draws
/// a card on combat damage to a player.
#[test]
fn geordi_la_forge_innovator_is_unblockable_with_a_spacecraft() {
    let blocked = |yours: &[OracleId], theirs: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, &[GEORDI_LA_FORGE_INNOVATOR])
            .battlefield(P0, yours)
            .battlefield(P1, &[BEAR_CUB])
            .battlefield(P1, theirs)
            .build();
        let geordi = bf(&s, P0, &GEORDI_LA_FORGE_INNOVATOR);
        let s = to_declare_blockers(&attack(&to_declare_attackers(&s), P0, &[geordi], P1));
        try_declare_blocks(&s, P1, &[(bf(&s, P1, &BEAR_CUB), geordi)]).is_ok()
    };
    assert!(blocked(&[], &[]));
    assert!(blocked(&[], &[BORG_CUBE]));
    assert!(!blocked(&[BORG_CUBE], &[]));
    let s = Scenario::new()
        .battlefield(P0, &[GEORDI_LA_FORGE_INNOVATOR])
        .unknown_library(P0, 3)
        .build();
    let s = hit_unblocked(&s, bf(&s, P0, &GEORDI_LA_FORGE_INNOVATOR));
    assert_eq!(hand(&resolve_stack(&s), P0), 1);
}

// ----- Giant Space Amoeba ----------------------------------------------------

fn amoeba_attacks(s: Scenario) -> GameState {
    let s = s.battlefield(P0, &[GIANT_SPACE_AMOEBA, HILL_GIANT]).build();
    let amoeba = bf(&s, P0, &GIANT_SPACE_AMOEBA);
    attack(&to_declare_attackers(&s), P0, &[amoeba], P1)
}

/// Giant Space Amoeba: attacking, "target creature defending player
/// controls gets -3/-0 until end of turn, then create a token that's a copy
/// of this creature". The token isn't attacking and has the abilities.
#[test]
fn giant_space_amoeba_shrinks_and_splits() {
    let s = amoeba_attacks(Scenario::new().battlefield(P1, &[SERRA_ANGEL]));
    let action = GameAction::ChooseTargets {
        player: P0,
        targets: vec![obj(bf(&s, P0, &HILL_GIANT))],
    };
    assert!(
        apply(&s, action, &ApplyFlags::NONE).is_err(),
        "the defending player's"
    );
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(angel)]));
    assert_eq!(pt(&s, angel), (1, 4));
    let all = s.find_all_on_battlefield(P0, &GIANT_SPACE_AMOEBA);
    assert_eq!(all.len(), 2);
    let token = all[1];
    assert!(!tapped(&s, token));
    assert!(!s.object(token).unwrap().is_attacking());
    assert!(s.has_keyword(token, Keyword::Flying));
    assert_eq!(s.abilities_of(token).len(), s.abilities_of(all[0]).len());
}

/// No creature to target: no trigger and no token. Its target gone: it
/// doesn't resolve, no token. The Amoeba itself gone: still a token.
#[test]
fn giant_space_amoeba_without_a_target_or_without_itself() {
    let s = amoeba_attacks(Scenario::new());
    assert!(s.pending.is_none() && s.stack.is_empty());
    let s = amoeba_attacks(
        Scenario::new()
            .battlefield(P1, &[SERRA_ANGEL, ISLAND])
            .hand(P1, &[UNSUMMON]),
    );
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let amoeba = bf(&s, P0, &GIANT_SPACE_AMOEBA);
    let s = p0_passes(&choose_targets(&s, P0, vec![obj(angel)]));
    let island = bf(&s, P1, &ISLAND);
    let bounce = |what: ObjectId| {
        resolve_stack(&cast(
            &s,
            P1,
            &UNSUMMON,
            vec![obj(what)],
            Payment::tap(&[island]),
        ))
    };
    let no_target = bounce(angel);
    assert_eq!(called(&no_target, P0, "Giant Space Amoeba"), 1);
    let no_amoeba = bounce(amoeba);
    assert!(no_amoeba.find_in_hand(P0, &GIANT_SPACE_AMOEBA).is_some());
    assert_eq!(called(&no_amoeba, P0, "Giant Space Amoeba"), 1);
    assert_eq!(pt(&no_amoeba, angel), (1, 4));
}

// ----- Gift of Perfection ----------------------------------------------------

/// Gift of Perfection: the opponent reveals until a creature card, which
/// you assimilate (a Borg artifact creature with a +1/+1 counter, no other
/// creature type); the others go to the bottom.
#[test]
fn gift_of_perfection_assimilates_the_first_creature_card() {
    let s = blue(Scenario::new(), 5)
        .hand(P0, &[GIFT_OF_PERFECTION])
        .library(P1, &[FOREST, SHOCK, BEAR_CUB, ISLAND, HILL_GIANT])
        .build();
    let s = play_all(&s, P0, &GIFT_OF_PERFECTION, vec![]);
    let bear = bf(&s, P0, &BEAR_CUB);
    assert_eq!(pt(&s, bear), (3, 3));
    assert_eq!(plus(&s, bear), 1);
    let c = s.characteristics(bear).unwrap();
    assert!(c.has_subtype("Borg") && !c.has_subtype("Bear"));
    assert!(c.types.contains(&CardType::Artifact));
    assert_eq!(s.object(bear).unwrap().owner, P1);
    let names: Vec<_> = s
        .player(P1)
        .library
        .iter()
        .map(|id| s.object(*id).unwrap().card.name.clone())
        .collect();
    assert_eq!(names.len(), 4);
    assert_eq!(names[..2], ["Island", "Hill Giant"]);
}

/// With no creature card, everything revealed goes back; a creature card
/// that can't enter (Grafdigger's Cage) stays, and only the others go to
/// the bottom.
#[test]
fn gift_of_perfection_with_nothing_to_assimilate() {
    let s = blue(Scenario::new(), 5)
        .hand(P0, &[GIFT_OF_PERFECTION])
        .library(P1, &[FOREST, SHOCK, ISLAND])
        .build();
    let s = play_all(&s, P0, &GIFT_OF_PERFECTION, vec![]);
    assert!(s.pending.is_none());
    assert_eq!(s.player(P1).library.len(), 3);
    assert!(s.battlefield.is_empty());
    let s = blue(Scenario::new(), 5)
        .hand(P0, &[GIFT_OF_PERFECTION])
        .battlefield(P1, &[GRAFDIGGERS_CAGE])
        .library(P1, &[FOREST, SHOCK, BEAR_CUB, ISLAND])
        .build();
    let s = play_all(&s, P0, &GIFT_OF_PERFECTION, vec![]);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
    let library = &s.player(P1).library;
    assert_eq!(library.len(), 4);
    assert_eq!(find_in_library(&s, P1, &BEAR_CUB), library.first().copied());
}

/// "The assimilated creature card ... keeps any other supertypes, types,
/// and subtypes it has": Dryad Arbor is an Artifact Land Creature — Forest
/// Borg.
#[test]
fn gift_of_perfection_keeps_a_land_creatures_land_type() {
    let s = blue(Scenario::new(), 5)
        .hand(P0, &[GIFT_OF_PERFECTION])
        .library(P1, &[DRYAD_ARBOR])
        .build();
    let s = play_all(&s, P0, &GIFT_OF_PERFECTION, vec![]);
    let c = s.characteristics(bf(&s, P0, &DRYAD_ARBOR)).unwrap();
    for t in [CardType::Artifact, CardType::Land, CardType::Creature] {
        assert!(c.types.contains(&t));
    }
    assert!(c.has_subtype("Forest") && c.has_subtype("Borg"));
    assert!(!c.has_subtype("Dryad"));
}

// ----- Kes, Evolving Telepath ------------------------------------------------

fn kes_with(counters: u32) -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[KES_EVOLVING_TELEPATH])
        .counters(P0, &KES_EVOLVING_TELEPATH, named("time"), counters)
        .battlefield(P1, &[ISLAND])
        .hand(P1, &[UNSUMMON])
        .unknown_library(P0, 20)
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::End && s.priority.is_some());
    assert_eq!(s.stack.len(), 1);
    s
}

/// Kes, Evolving Telepath: at your end step a time counter, then that many
/// cards; at nine or more, she's sacrificed after the draw.
#[test]
fn kes_evolving_telepath_draws_for_her_time_counters() {
    let s = resolve_top(&kes_with(0));
    assert_eq!(hand(&s, P0), 1);
    let s = resolve_top(&kes_with(2));
    assert_eq!(hand(&s, P0), 3);
    let kes = bf(&s, P0, &KES_EVOLVING_TELEPATH);
    assert_eq!(counters(&s, kes, &named("time")), 3);
    let s = resolve_top(&kes_with(7));
    assert_eq!(hand(&s, P0), 8);
    assert!(s.find_on_battlefield(P0, &KES_EVOLVING_TELEPATH).is_some());
    let s = resolve_top(&kes_with(8));
    assert_eq!(hand(&s, P0), 9);
    assert!(s.find_in_graveyard(P0, &KES_EVOLVING_TELEPATH).is_some());
}

/// "If Kes leaves the battlefield while her ability is on the stack, use
/// the number of time counters that were on her as she last existed."
#[test]
fn kes_evolving_telepath_gone_before_her_ability_resolves() {
    for n in [4, 9] {
        let s = p0_passes(&kes_with(n));
        let kes = bf(&s, P0, &KES_EVOLVING_TELEPATH);
        let pay = Payment::tap(&[bf(&s, P1, &ISLAND)]);
        let s = resolve_stack(&cast(&s, P1, &UNSUMMON, vec![obj(kes)], pay));
        assert_eq!(hand(&s, P0), n as usize + 1, "Kes and {n} cards");
        assert!(s.find_in_hand(P0, &KES_EVOLVING_TELEPATH).is_some());
    }
}

// ----- Kolinahr Priest -------------------------------------------------------

/// Kolinahr Priest: a 3/2 with flash.
#[test]
fn kolinahr_priest_has_flash() {
    let s = blue(Scenario::new(), 3)
        .active_player(P1)
        .hand(P0, &[KOLINAHR_PRIEST])
        .build();
    let s = play(&act(&s, GameAction::pass(P1)), P0, &KOLINAHR_PRIEST, vec![]);
    assert_eq!(pt(&s, bf(&s, P0, &KOLINAHR_PRIEST)), (3, 2));
}

// ----- La Forge, Perceptive Engineer -----------------------------------------

/// La Forge, Perceptive Engineer: vigilance, and "{T}: Add {U}. Spend this
/// mana only to cast an artifact spell": not another spell, nor an
/// artifact's ability.
#[test]
fn la_forge_perceptive_engineer_makes_mana_for_artifact_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[LA_FORGE_PERCEPTIVE_ENGINEER, MIND_STONE])
        .hand(P0, &[UNSUMMON, SOL_RING])
        .unknown_library(P0, 2)
        .build();
    let geordi = bf(&s, P0, &LA_FORGE_PERCEPTIVE_ENGINEER);
    assert!(s.has_keyword(geordi, Keyword::Vigilance));
    let i = mana_ability(&s, geordi).unwrap();
    let s = activate(&s, P0, geordi, i, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).mana_pool.total(), 1);
    assert!(try_cast(&s, P0, &UNSUMMON, vec![obj(geordi)], Payment::from_pool()).is_err());
    assert!(use_ability(&s, P0, &MIND_STONE, "Draw a card", vec![]).is_err());
    let s = play(&s, P0, &SOL_RING, vec![]);
    assert!(s.find_on_battlefield(P0, &SOL_RING).is_some());
}

// ----- La Forge, Thoughtful as Ever ------------------------------------------

/// La Forge, Thoughtful as Ever: a Faerie "for each permanent you control
/// that you've put a counter on this turn": once however many counters,
/// any kind; not one an opponent put, nor on an opponent's permanent, nor
/// counters from before. Entering with counters counts (122.6a).
#[test]
fn la_forge_thoughtful_as_ever_counts_permanents_you_put_counters_on() {
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 3)
        .mana(P0, ManaType::Colorless, 3)
        .mana(P1, ManaType::Green, 1)
        .battlefield(
            P0,
            &[
                LA_FORGE_THOUGHTFUL_AS_EVER,
                BEAR_CUB,
                MEMNITE,
                HILL_GIANT,
                BORG_CUBE,
                ELITE_VANGUARD,
            ],
        )
        .counters(P0, &HILL_GIANT, CounterKind::PlusOnePlusOne, 1)
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(
            P0,
            &[BATTLEGROWTH, BATTLEGROWTH, BATTLEGROWTH, ASTRAL_CORNUCOPIA],
        )
        .hand(P1, &[BATTLEGROWTH])
        .build();
    let faeries = |s: &GameState| {
        let i = "For each permanent";
        let s = use_ability(s, P0, &LA_FORGE_THOUGHTFUL_AS_EVER, i, vec![]).unwrap();
        called(&resolve_top(&s), P0, "Faerie Token")
    };
    assert_eq!(faeries(&s), 0);
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = play(&s, P0, &BATTLEGROWTH, vec![obj(bear)]);
    assert_eq!(faeries(&s), 1);
    let s = play(&s, P0, &BATTLEGROWTH, vec![obj(bear)]);
    assert_eq!(faeries(&s), 1, "the same permanent");
    let s = play(&s, P0, &BATTLEGROWTH, vec![obj(bf(&s, P1, &SERRA_ANGEL))]);
    assert_eq!(faeries(&s), 1, "not one you control");
    let memnite = bf(&s, P0, &MEMNITE);
    let s = play(&p0_passes(&s), P1, &BATTLEGROWTH, vec![obj(memnite)]);
    assert_eq!(plus(&s, memnite), 1);
    assert_eq!(faeries(&s), 1, "the opponent put it there");
    let s = station(&s, bf(&s, P0, &BORG_CUBE), bf(&s, P0, &ELITE_VANGUARD));
    assert_eq!(faeries(&s), 2, "charge counters on the Cube");
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &ASTRAL_CORNUCOPIA,
        vec![],
        1,
        Payment::from_pool(),
    ));
    assert_eq!(charge(&s, bf(&s, P0, &ASTRAL_CORNUCOPIA)), 1);
    assert_eq!(faeries(&s), 3, "it entered with a counter you put on it");
}

// ----- Lieutenant Nyota Uhura ------------------------------------------------

fn uhura_scans(lands: &[OracleId], library: &[OracleId]) -> GameState {
    let s = blue(Scenario::new(), 4)
        .battlefield(P0, &[LIEUTENANT_NYOTA_UHURA])
        .battlefield(P0, lands)
        .battlefield(P1, &[SWAMP, PLAINS])
        .library(P1, library)
        .unknown_library(P0, 5)
        .build();
    let targets = vec![Target::Player(P1)];
    resolve_top(&use_ability(&s, P0, &LIEUTENANT_NYOTA_UHURA, "exiles", targets).unwrap())
}

/// Lieutenant Nyota Uhura: the opponent exiles a card per differently named
/// land you control; you may cast one instant or sorcery among them free;
/// the rest go to the bottom of their library.
#[test]
fn lieutenant_nyota_uhura_casts_one_of_the_exiled_spells() {
    let s = uhura_scans(
        &[ISLAND, ISLAND, FOREST, MOUNTAIN],
        &[DIVINATION, OPT, BEAR_CUB, SHOCK, SWAMP],
    );
    let Some(Decision::EffectChoice {
        player: P0,
        choice: EffectChoice::CastAnyOf { cards, .. },
    }) = s.pending.clone()
    else {
        panic!("expected the cast, got {:?}", s.pending);
    };
    assert_eq!(cards.len(), 2, "Divination and Opt: three cards exiled");
    assert_eq!(s.player(P1).library.len(), 2);
    assert!(cast_from(&s, P0, exiled(&s, &BEAR_CUB), vec![], free()).is_err());
    let cast_it = cast_from(&s, P0, exiled(&s, &DIVINATION), vec![], free()).unwrap();
    assert!(cast_it.pending.is_none(), "only one");
    assert_eq!(cast_it.player(P1).library.len(), 4);
    assert!(cast_it.exile.is_empty());
    let cast_it = resolve_top(&cast_it);
    assert_eq!(hand(&cast_it, P0), 2);
    assert!(cast_it.find_in_graveyard(P1, &DIVINATION).is_some());
    let declined = option(&s, P0, 0);
    let library = &declined.player(P1).library;
    assert_eq!(library.len(), 5);
    assert_eq!(
        find_in_library(&declined, P1, &SHOCK),
        library.first().copied()
    );
}

/// With no land X is 0: nothing is exiled and nothing asked. Nothing
/// castable among them: they go straight to the bottom.
#[test]
fn lieutenant_nyota_uhura_with_nothing_to_cast() {
    let s = uhura_scans(&[], &[DIVINATION, OPT]);
    assert!(s.pending.is_none() && s.exile.is_empty());
    assert_eq!(
        find_in_library(&s, P1, &DIVINATION),
        s.player(P1).library.first().copied()
    );
    let s = uhura_scans(&[ISLAND], &[BEAR_CUB, OPT]);
    assert!(s.pending.is_none() && s.exile.is_empty());
    assert_eq!(
        find_in_library(&s, P1, &OPT),
        s.player(P1).library.first().copied()
    );
}

// ----- On the Shoulders of Giants --------------------------------------------

/// On the Shoulders of Giants: "Historic creatures you control have
/// flying": artifact or legendary ones.
#[test]
fn on_the_shoulders_of_giants_lifts_historic_creatures() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                ON_THE_SHOULDERS_OF_GIANTS,
                MEMNITE,
                ISAMARU_HOUND_OF_KONDA,
                BEAR_CUB,
            ],
        )
        .battlefield(P1, &[MEMNITE])
        .build();
    let flies = |p: PlayerId, c: &OracleId| s.has_keyword(bf(&s, p, c), Keyword::Flying);
    assert!(flies(P0, &MEMNITE) && flies(P0, &ISAMARU_HOUND_OF_KONDA));
    assert!(!flies(P0, &BEAR_CUB) && !flies(P1, &MEMNITE));
}

// ----- Optimization Annex ----------------------------------------------------

/// Optimization Annex: one more charge counter on an artifact you control,
/// also as it enters; another Annex adds another; other counters aren't
/// changed.
#[test]
fn optimization_annex_adds_a_charge_counter() {
    let s = Scenario::new()
        .mana(P0, ManaType::Colorless, 3)
        .mana(P0, ManaType::Green, 1)
        .hand(P0, &[ASTRAL_CORNUCOPIA, BATTLEGROWTH])
        .battlefield(P0, &[OPTIMIZATION_ANNEX, BORG_CUBE, BEAR_CUB])
        .build();
    let cube = bf(&s, P0, &BORG_CUBE);
    let annex = bf(&s, P0, &OPTIMIZATION_ANNEX);
    let s = station(&s, cube, bf(&s, P0, &BEAR_CUB));
    assert_eq!(charge(&s, cube), 3, "2, plus one");
    let s = play(&s, P0, &BATTLEGROWTH, vec![obj(annex)]);
    assert_eq!(plus(&s, annex), 1);
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &ASTRAL_CORNUCOPIA,
        vec![],
        1,
        Payment::from_pool(),
    ));
    assert_eq!(charge(&s, bf(&s, P0, &ASTRAL_CORNUCOPIA)), 2);
}

/// Two Annexes: two more. An opponent's Annex does nothing for you, and no
/// counters put stay none.
#[test]
fn optimization_annex_twice_and_the_opponents() {
    let s = Scenario::new()
        .battlefield(P0, &[OPTIMIZATION_ANNEX, OPTIMIZATION_ANNEX])
        .battlefield(P0, &[BORG_CUBE, BEAR_CUB, SEVEN_OF_NINE_UNASSIMILATED])
        .build();
    let cube = bf(&s, P0, &BORG_CUBE);
    let none = station(&s, cube, bf(&s, P0, &SEVEN_OF_NINE_UNASSIMILATED));
    assert_eq!(charge(&none, cube), 0, "power 0: no counters are put");
    let s = station(&s, cube, bf(&s, P0, &BEAR_CUB));
    assert_eq!(charge(&s, cube), 4);
    let s = Scenario::new()
        .battlefield(P0, &[BORG_CUBE, BEAR_CUB])
        .battlefield(P1, &[OPTIMIZATION_ANNEX])
        .build();
    let cube = bf(&s, P0, &BORG_CUBE);
    let s = station(&s, cube, bf(&s, P0, &BEAR_CUB));
    assert_eq!(charge(&s, cube), 2);
}

// ----- Pelia, Immortal Innovator ---------------------------------------------

/// Pelia, Immortal Innovator: "When Pelia enters, return target creature an
/// opponent controls to its owner's hand."
#[test]
fn pelia_immortal_innovator_bounces_an_opponents_creature() {
    let s = blue(Scenario::new(), 4)
        .hand(P0, &[PELIA_IMMORTAL_INNOVATOR])
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P1, &[BEAR_CUB, SERRA_ANGEL])
        .build();
    let s = play(&s, P0, &PELIA_IMMORTAL_INNOVATOR, vec![]);
    let action = GameAction::ChooseTargets {
        player: P0,
        targets: vec![obj(bf(&s, P0, &HILL_GIANT))],
    };
    assert!(apply(&s, action, &ApplyFlags::NONE).is_err());
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(bf(&s, P1, &BEAR_CUB))]));
    assert!(s.find_in_hand(P1, &BEAR_CUB).is_some());
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
}

// ----- Sam Kirk, Xenoanthropologist ------------------------------------------

/// Sam Kirk: "Whenever an opponent casts a creature spell, investigate."
/// Before the spell resolves; not for another spell or for yours.
#[test]
fn sam_kirk_investigates_when_an_opponent_casts_a_creature_spell() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[SAM_KIRK_XENOANTHROPOLOGIST])
        .hand(P1, &[MEMNITE, SHOCK])
        .mana(P1, ManaType::Red, 1)
        .build();
    let shocked = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    assert_eq!(shocked.stack.len(), 1);
    let s = resolve_top(&cast(&s, P1, &MEMNITE, vec![], Payment::from_pool()));
    assert_eq!(called(&s, P0, "Clue Token"), 1);
    assert_eq!(s.stack.len(), 1, "Memnite is still a spell");
    let s = Scenario::new()
        .battlefield(P0, &[SAM_KIRK_XENOANTHROPOLOGIST])
        .hand(P0, &[MEMNITE])
        .build();
    let s = play_all(&s, P0, &MEMNITE, vec![]);
    assert_eq!(called(&s, P0, "Clue Token"), 0);
}

// ----- Scotty, Chief Engineer ------------------------------------------------

/// Scotty, Chief Engineer: "Tap an untapped artifact you control: Target
/// creature can't be blocked this turn." Even an artifact that just came,
/// a creature one included; never a tapped one or a nonartifact.
#[test]
fn scotty_chief_engineer_makes_a_creature_unblockable() {
    let s = Scenario::new()
        .battlefield(P0, &[SCOTTY_CHIEF_ENGINEER, BEAR_CUB])
        .battlefield_tapped(P0, &[MIND_STONE])
        .hand(P0, &[MEMNITE])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let s = play(&s, P0, &MEMNITE, vec![]);
    let scotty = bf(&s, P0, &SCOTTY_CHIEF_ENGINEER);
    let bear = bf(&s, P0, &BEAR_CUB);
    let i = ability_index(&s, scotty, "Tap an untapped");
    let with = |cost: ObjectId, target: ObjectId| {
        activate(&s, P0, scotty, i, vec![obj(target)], tapping(&[cost]))
    };
    assert!(with(bf(&s, P0, &MIND_STONE), bear).is_err(), "tapped");
    assert!(with(bear, bear).is_err(), "not an artifact");
    assert!(with(bf(&s, P0, &MEMNITE), bf(&s, P1, &HILL_GIANT)).is_ok());
    let s = resolve_top(&with(bf(&s, P0, &MEMNITE), bear).unwrap());
    let s = attack(&to_declare_attackers(&s), P0, &[bear, scotty], P1);
    let s = to_declare_blockers(&s);
    let giant = bf(&s, P1, &HILL_GIANT);
    assert!(try_declare_blocks(&s, P1, &[(giant, bear)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(giant, scotty)]).is_ok());
}

// ----- Seven of Nine, Tertiary Adjunct ---------------------------------------

/// Seven of Nine, Tertiary Adjunct: "Draw a card, then discard a card. When
/// you discard a nonland card this way, put two charge counters on up to
/// one target artifact" (chosen only then; no target is fine).
#[test]
fn seven_of_nine_tertiary_adjunct_charges_an_artifact_for_a_nonland() {
    let s = Scenario::new()
        .battlefield(P0, &[SEVEN_OF_NINE_TERTIARY_ADJUNCT, BEAR_CUB])
        .battlefield(P1, &[MIND_STONE])
        .hand(P0, &[SHOCK])
        .library(P0, &[ISLAND, ISLAND])
        .build();
    let seven = bf(&s, P0, &SEVEN_OF_NINE_TERTIARY_ADJUNCT);
    let i = ability_index(&s, seven, "Draw a card");
    let s = activate(&s, P0, seven, i, vec![], Payment::default()).unwrap();
    let s = resolve_top(&s);
    assert_eq!(hand(&s, P0), 2, "drawn before discarding");
    let land = choose(&s, P0, vec![s.find_in_hand(P0, &ISLAND).unwrap()]);
    assert!(land.pending.is_none() && land.stack.is_empty());
    let s = choose(&s, P0, vec![s.find_in_hand(P0, &SHOCK).unwrap()]);
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    let action = GameAction::ChooseTargets {
        player: P0,
        targets: vec![obj(bf(&s, P0, &BEAR_CUB))],
    };
    assert!(apply(&s, action, &ApplyFlags::NONE).is_err());
    let stone = bf(&s, P1, &MIND_STONE);
    let on_stone = choose_targets(&s, P0, vec![obj(stone)]);
    assert_eq!(on_stone.stack.len(), 1, "players may respond");
    assert_eq!(charge(&resolve_top(&on_stone), stone), 2);
    let none = resolve_stack(&choose_targets(&s, P0, vec![Target::Unchosen]));
    assert!(none.pending.is_none());
    assert_eq!(charge(&none, stone), 0);
}

// ----- Spock, Logical Choice -------------------------------------------------

/// Spock, Logical Choice: vigilance; "{T}: Draw a card."
#[test]
fn spock_logical_choice_draws() {
    let s = Scenario::new()
        .battlefield(P0, &[SPOCK_LOGICAL_CHOICE])
        .unknown_library(P0, 2)
        .build();
    let spock = bf(&s, P0, &SPOCK_LOGICAL_CHOICE);
    assert!(s.has_keyword(spock, Keyword::Vigilance));
    assert_eq!(pt(&s, spock), (3, 5));
    let s = use_ability(&s, P0, &SPOCK_LOGICAL_CHOICE, "Draw", vec![]).unwrap();
    assert!(tapped(&s, spock));
    assert_eq!(hand(&resolve_top(&s), P0), 1);
}

// ----- Spock, Voice of Reason ------------------------------------------------

/// Spock, Voice of Reason: "Draw a card for each nontoken permanent you
/// control that entered this turn", as it resolves: lands count, tokens and
/// older or opposing permanents don't, nor one that has left.
#[test]
fn spock_voice_of_reason_draws_for_new_nontoken_permanents() {
    let s = blue(Scenario::new(), 6)
        .mana(P1, ManaType::Blue, 1)
        .battlefield(P0, &[SPOCK_VOICE_OF_REASON, BEAR_CUB])
        .battlefield(P0, &[DATA_PROFESSOR_OF_HUMANITIES])
        .hand(P0, &[MEMNITE, ISLAND, DIVINATION])
        .hand(P1, &[UNSUMMON])
        .unknown_library(P0, 9)
        .build();
    let go = |s: &GameState| use_ability(s, P0, &SPOCK_VOICE_OF_REASON, "for each", vec![]);
    assert_eq!(hand(&resolve_top(&go(&s).unwrap()), P0), 3, "none entered");
    let s = play_land(&s, P0, &ISLAND);
    let s = play_all(&s, P0, &MEMNITE, vec![]);
    let s = play_all(&s, P0, &DIVINATION, vec![]);
    assert_eq!(called(&s, P0, "Faerie Token"), 2);
    assert_eq!(hand(&s, P0), 2);
    let s = go(&s).unwrap();
    assert_eq!(hand(&resolve_top(&s), P0), 4, "the Island and Memnite");
    let memnite = bf(&s, P0, &MEMNITE);
    let s = play_all(&p0_passes(&s), P1, &UNSUMMON, vec![obj(memnite)]);
    assert_eq!(hand(&s, P0), 4, "Memnite itself, and a card for the Island");
}

// ----- T'Pol, Vulcan Representative ------------------------------------------

/// T'Pol, Vulcan Representative: "tap target creature an opponent controls
/// and put two stun counters on it": it stays tapped for two untap steps.
#[test]
fn tpol_vulcan_representative_stuns_for_two_untap_steps() {
    let s = blue(Scenario::new(), 5)
        .hand(P0, &[TPOL_VULCAN_REPRESENTATIVE])
        .battlefield(P1, &[BEAR_CUB])
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = play(&s, P0, &TPOL_VULCAN_REPRESENTATIVE, vec![]);
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(bear)]));
    let stun = |s: &GameState| counters(s, bear, &named("stun"));
    assert!(tapped(&s, bear) && stun(&s) == 2);
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Upkeep);
    assert!(tapped(&s, bear) && stun(&s) == 1);
    let s = advance_until(&s, |s| s.turn.number == 4 && s.turn.step == Step::Upkeep);
    assert!(tapped(&s, bear) && stun(&s) == 0);
    let s = advance_until(&s, |s| s.turn.number == 6 && s.turn.step == Step::Upkeep);
    assert!(!tapped(&s, bear));
}

// ----- Temporal Tribulation --------------------------------------------------

/// Temporal Tribulation: "Exile two target permanents you control. Return
/// those cards ... at the beginning of the next end step", as new objects;
/// any permanents, two different ones, yours.
#[test]
fn temporal_tribulation_exiles_two_and_returns_them() {
    let s = blue(Scenario::new(), 3)
        .hand(P0, &[TEMPORAL_TRIBULATION])
        .battlefield(P0, &[BEAR_CUB, ISLAND])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let island = bf(&s, P0, &ISLAND);
    let giant = bf(&s, P1, &HILL_GIANT);
    let go = |targets: Vec<Target>| {
        try_cast(&s, P0, &TEMPORAL_TRIBULATION, targets, Payment::from_pool())
    };
    assert!(go(vec![obj(bear)]).is_err());
    assert!(go(vec![obj(bear), obj(bear)]).is_err());
    assert!(go(vec![obj(bear), obj(giant)]).is_err());
    let s = resolve_top(&go(vec![obj(bear), obj(island)]).unwrap());
    assert_eq!(s.exile.len(), 2);
    assert!(s.permanents_controlled_by(P0).is_empty());
    let s = through_end_step(&s);
    assert!(s.exile.is_empty());
    let back = bf(&s, P0, &BEAR_CUB);
    assert_ne!(back, bear);
    assert_eq!(plus(&s, back), 0);
    assert!(s.find_on_battlefield(P0, &ISLAND).is_some());
}

/// Flashback {5}{U}: cast from the graveyard, then exiled. A token exiled
/// this way doesn't return.
#[test]
fn temporal_tribulation_flashback_and_a_token() {
    let s = blue(Scenario::new(), 9)
        .graveyard(P0, &[TEMPORAL_TRIBULATION])
        .battlefield(P0, &[DATA_PROFESSOR_OF_HUMANITIES, BEAR_CUB])
        .hand(P0, &[DIVINATION])
        .unknown_library(P0, 5)
        .build();
    let s = play_all(&s, P0, &DIVINATION, vec![]);
    let faerie = s
        .permanents_controlled_by(P0)
        .into_iter()
        .find(|id| s.object(*id).unwrap().card.name == "Faerie Token")
        .unwrap();
    let card = s.find_in_graveyard(P0, &TEMPORAL_TRIBULATION).unwrap();
    let payment = Payment {
        alternative: Some(AlternativeCost::Flashback),
        ..Payment::from_pool()
    };
    let targets = vec![obj(faerie), obj(bf(&s, P0, &BEAR_CUB))];
    let s = resolve_top(&cast_from(&s, P0, card, targets, payment).unwrap());
    assert_eq!(s.player(P0).mana_pool.total(), 0);
    assert_eq!(s.exile.len(), 2, "itself and the bear");
    let s = through_end_step(&s);
    assert_eq!(called(&s, P0, "Faerie Token"), 1, "the other token");
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert_eq!(s.exile.len(), 1, "exiled, not returned");
}

/// A target that's gone is left out, the other is still exiled; a permanent
/// someone else owns returns under its owner's control.
#[test]
fn temporal_tribulation_missing_target_and_borrowed_permanent() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 3)
        .mana(P0, ManaType::Blue, 1)
        .mana(P1, ManaType::Blue, 3)
        .hand(P0, &[HARMLESS_OFFERING, UNSUMMON])
        .hand(P1, &[TEMPORAL_TRIBULATION])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = p0_passes(&give_away(&s, P0, bear));
    let s = cast(
        &s,
        P1,
        &TEMPORAL_TRIBULATION,
        vec![obj(giant), obj(bear)],
        Payment::from_pool(),
    );
    let s = act(&s, GameAction::pass(P1));
    let s = play_all(&s, P0, &UNSUMMON, vec![obj(giant)]);
    assert!(s.find_in_hand(P1, &HILL_GIANT).is_some());
    assert_eq!(s.exile.len(), 1);
    let s = through_end_step(&s);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
}

// ----- Transwarp Hub ---------------------------------------------------------

/// Transwarp Hub: "mill five cards. You may put up to two artifact cards
/// from among them into your hand."
#[test]
fn transwarp_hub_mills_five_and_takes_up_to_two_artifacts() {
    let s = blue(Scenario::new(), 3)
        .hand(P0, &[TRANSWARP_HUB])
        .library(
            P0,
            &[MEMNITE, BEAR_CUB, SOL_RING, SPELLBOOK, ISLAND, MIND_STONE],
        )
        .build();
    let s = resolve_stack(&play(&s, P0, &TRANSWARP_HUB, vec![]));
    assert_eq!(s.player(P0).graveyard.len(), 5);
    let g = |c: &OracleId| s.find_in_graveyard(P0, c).unwrap();
    let pick = |objects: Vec<ObjectId>| {
        let action = GameAction::ChooseObjects {
            player: P0,
            objects,
        };
        apply(&s, action, &ApplyFlags::NONE)
    };
    assert!(pick(vec![g(&BEAR_CUB)]).is_err());
    assert!(pick(vec![g(&MEMNITE), g(&SOL_RING), g(&SPELLBOOK)]).is_err());
    let two = pick(vec![g(&MEMNITE), g(&SOL_RING)]).unwrap();
    assert_eq!(hand(&two, P0), 2);
    assert_eq!(two.player(P0).graveyard.len(), 3);
    assert_eq!(hand(&pick(vec![g(&MEMNITE)]).unwrap(), P0), 1);
    assert_eq!(hand(&pick(vec![]).unwrap(), P0), 0);
}

/// 3+: "{T}: Target creature can't be blocked this turn." It isn't a
/// creature, so it may tap the turn it came. Used after blocks, the
/// creature stays blocked.
#[test]
fn transwarp_hub_makes_a_creature_unblockable_at_three() {
    let s = Scenario::new()
        .battlefield(P0, &[TRANSWARP_HUB, BEAR_CUB, HILL_GIANT])
        .counters(P0, &TRANSWARP_HUB, named("charge"), 1)
        .battlefield(P1, &[ELITE_VANGUARD])
        .build();
    let hub = bf(&s, P0, &TRANSWARP_HUB);
    let has = |s: &GameState| {
        s.abilities_of(hub).iter().any(
            |a| matches!(a, Ability::Activated(a) if a.text.as_deref().is_some_and(|t| t.contains("blocked"))),
        )
    };
    assert!(!has(&s));
    let s = station(&s, hub, bf(&s, P0, &BEAR_CUB));
    assert_eq!(charge(&s, hub), 3);
    assert!(has(&s) && !s.is_creature(hub));
    let giant = bf(&s, P0, &HILL_GIANT);
    let vanguard = bf(&s, P1, &ELITE_VANGUARD);
    let zap = |s: &GameState| {
        resolve_top(&use_ability(s, P0, &TRANSWARP_HUB, "blocked", vec![obj(giant)]).unwrap())
    };
    let at_blocks =
        |s: &GameState| to_declare_blockers(&attack(&to_declare_attackers(s), P0, &[giant], P1));
    let before = at_blocks(&zap(&s));
    assert!(try_declare_blocks(&before, P1, &[(vanguard, giant)]).is_err());
    let after = zap(&block(&at_blocks(&s), P1, vanguard, giant));
    let after = advance_until(&after, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(after.player(P1).life, 20, "still blocked");
}

// ----- Trelane, Squire of Gothos ---------------------------------------------

/// Trelane, Squire of Gothos: vigilance, ward {2}, can't be blocked.
#[test]
fn trelane_squire_of_gothos_cant_be_blocked_and_wards() {
    let s = Scenario::new()
        .battlefield(P0, &[TRELANE_SQUIRE_OF_GOTHOS])
        .battlefield(P1, &[HILL_GIANT, ISLAND])
        .hand(P1, &[UNSUMMON])
        .build();
    let trelane = bf(&s, P0, &TRELANE_SQUIRE_OF_GOTHOS);
    let s = attack(&to_declare_attackers(&s), P0, &[trelane], P1);
    assert!(!tapped(&s, trelane), "vigilance");
    let island = Payment::tap(&[bf(&s, P1, &ISLAND)]);
    let warded = cast(&p0_passes(&s), P1, &UNSUMMON, vec![obj(trelane)], island);
    let warded = resolve_top(&warded);
    let warded = if warded.pending.is_some() {
        pay(&warded, P1, None)
    } else {
        warded
    };
    assert!(warded.stack.is_empty(), "countered by ward");
    assert!(
        warded
            .find_on_battlefield(P0, &TRELANE_SQUIRE_OF_GOTHOS)
            .is_some()
    );
    let s = to_declare_blockers(&s);
    let giant = bf(&s, P1, &HILL_GIANT);
    assert!(try_declare_blocks(&s, P1, &[(giant, trelane)]).is_err());
}

// ----- Tuvok, Chief Tactical Officer -----------------------------------------

/// P0's Bear and Giant attack P1; P1, with Ajani, casts Tuvok.
fn tuvok_ambushes() -> (GameState, ObjectId, ObjectId, ObjectId) {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB, HILL_GIANT, SERRA_ANGEL])
        .battlefield(P1, &[AJANI_CALLER_OF_THE_PRIDE])
        .hand(P1, &[TUVOK_CHIEF_TACTICAL_OFFICER])
        .mana(P1, ManaType::Blue, 3)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let giant = bf(&s, P0, &HILL_GIANT);
    let ajani = bf(&s, P1, &AJANI_CALLER_OF_THE_PRIDE);
    let s = p0_passes(&attack(&s, P0, &[bear, giant], P1));
    let s = play(&s, P1, &TUVOK_CHIEF_TACTICAL_OFFICER, vec![]);
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    (s, bear, giant, ajani)
}

/// Answers "what does it attack now" with `to`.
fn reselect(s: &GameState, player: PlayerId, to: AttackTarget) -> GameState {
    let Some(Decision::EffectChoice {
        choice: EffectChoice::AttackTarget { options, .. },
        ..
    }) = &s.pending
    else {
        panic!("expected an attack target, got {:?}", s.pending);
    };
    let i = options.iter().position(|o| *o == to).unwrap();
    option(s, player, i)
}

/// Tuvok, Chief Tactical Officer: up to two target attacking creatures;
/// "for each of them, you may reselect which player or permanent that
/// creature is attacking", each on its own.
#[test]
fn tuvok_chief_tactical_officer_reselects_for_each_of_two() {
    let (s, bear, giant, ajani) = tuvok_ambushes();
    let not_attacking = GameAction::ChooseTargets {
        player: P1,
        targets: vec![obj(bf(&s, P0, &SERRA_ANGEL)), Target::Unchosen],
    };
    assert!(apply(&s, not_attacking, &ApplyFlags::NONE).is_err());
    let attacking = |s: &GameState, id| s.object(id).unwrap().attacking.unwrap();
    let both = resolve_top(&choose_targets(&s, P1, vec![obj(bear), obj(giant)]));
    let pw = AttackTarget::Planeswalker(ajani);
    let both = reselect(&both, P1, pw);
    let one = reselect(&both, P1, AttackTarget::Player(P1));
    assert_eq!(attacking(&one, bear), pw);
    assert_eq!(attacking(&one, giant), AttackTarget::Player(P1), "you may");
    let both = reselect(&both, P1, pw);
    assert_eq!(attacking(&both, giant), pw);
    let end = advance_until(&both, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(end.player(P1).life, 20);
    let single = resolve_top(&choose_targets(&s, P1, vec![obj(giant), Target::Unchosen]));
    let single = reselect(&single, P1, pw);
    assert!(single.pending.is_none());
    assert_eq!(attacking(&single, bear), AttackTarget::Player(P1));
    let none = choose_targets(&s, P1, vec![Target::Unchosen, Target::Unchosen]);
    assert!(resolve_stack(&none).pending.is_none());
}

/// Entering at any other time, it doesn't trigger, even with creatures
/// attacking.
#[test]
fn tuvok_chief_tactical_officer_only_in_the_declare_attackers_step() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[AJANI_CALLER_OF_THE_PRIDE, ISLAND, ISLAND, ISLAND])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P1, &[TUVOK_CHIEF_TACTICAL_OFFICER])
        .build();
    let s = attack(&to_declare_attackers(&s), P0, &[bf(&s, P0, &BEAR_CUB)], P1);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::DeclareBlockers && s.priority == Some(P1)
    });
    let islands = s.find_all_on_battlefield(P1, &ISLAND);
    let tuvok = &TUVOK_CHIEF_TACTICAL_OFFICER;
    let s = resolve_top(&cast(&s, P1, tuvok, vec![], Payment::tap(&islands)));
    assert!(s.find_on_battlefield(P1, tuvok).is_some());
    assert!(s.pending.is_none() && s.stack.is_empty());
}

// ----- Uhura, Xenolinguist ---------------------------------------------------

/// Uhura, Xenolinguist: "Whenever a non-Human creature enters, you may pay
/// {1}. If you do, draw a card." Anyone's; herself is Human.
#[test]
fn uhura_xenolinguist_draws_for_non_human_creatures() {
    let s = blue(Scenario::new(), 6)
        .hand(P0, &[UHURA_XENOLINGUIST, MEMNITE])
        .unknown_library(P0, 5)
        .build();
    let s = play_all(&s, P0, &UHURA_XENOLINGUIST, vec![]);
    assert!(s.pending.is_none(), "she's Human");
    let s = play_all(&s, P0, &MEMNITE, vec![]);
    assert_eq!(hand(&pay(&s, P0, None), P0), 0);
    let paid = pay(&s, P0, Some(Payment::from_pool()));
    assert_eq!(hand(&paid, P0), 1);
    assert_eq!(paid.player(P0).mana_pool.total(), 0);
    let theirs = |card: OracleId| {
        let s = blue(Scenario::new(), 1)
            .active_player(P1)
            .battlefield(P0, &[UHURA_XENOLINGUIST])
            .hand(P1, std::slice::from_ref(&card))
            .mana(P1, ManaType::White, 1)
            .unknown_library(P0, 5)
            .build();
        play_all(&s, P1, &card, vec![])
    };
    let s = pay(&theirs(MEMNITE), P0, Some(Payment::from_pool()));
    assert_eq!(hand(&s, P0), 1);
    let human = theirs(ELITE_VANGUARD);
    assert!(human.pending.is_none() && human.stack.is_empty());
}

// ----- Võx, Child of the Collective ------------------------------------------

/// Võx, Child of the Collective: as he enters, the next artifact creature
/// spell and the next Spacecraft spell you cast this turn each cost {1}
/// less; other spells don't, and don't use it up.
#[test]
fn vox_child_of_the_collective_makes_the_next_spells_cheaper() {
    let s = blue(Scenario::new(), 5)
        .hand(P0, &[VOX_CHILD_OF_THE_COLLECTIVE, MIND_STONE])
        .hand(P0, &[STONE_GOLEM, STONE_GOLEM])
        .hand(P0, &[SUUROK_CLASS_SCIENCE_VESSEL, BORG_SCOUT_SPHERE])
        .unknown_library(P0, 5)
        .build();
    let s = play_all(&s, P0, &VOX_CHILD_OF_THE_COLLECTIVE, vec![]);
    let with = |s: &GameState, n: u32| Scenario::new().mana(P0, ManaType::Blue, n).add_to(s);
    let can = |s: &GameState, card: &OracleId, n: u32| {
        try_cast(&with(s, n), P0, card, vec![], Payment::from_pool()).is_ok()
    };
    assert!(!can(&s, &MIND_STONE, 1), "an artifact, but neither");
    let s = play_all(&with(&s, 2), P0, &MIND_STONE, vec![]);
    assert!(!can(&s, &STONE_GOLEM, 3) && can(&s, &STONE_GOLEM, 4));
    let s = play_all(&with(&s, 4), P0, &STONE_GOLEM, vec![]);
    assert!(!can(&s, &STONE_GOLEM, 4), "only the next one");
    assert!(can(&s, &SUUROK_CLASS_SCIENCE_VESSEL, 2), "still its own");
    let s = play_all(&with(&s, 2), P0, &SUUROK_CLASS_SCIENCE_VESSEL, vec![]);
    assert!(!can(&s, &BORG_SCOUT_SPHERE, 2));
}

/// It also triggers at the beginning of your first main phase, and only
/// yours.
#[test]
fn vox_child_of_the_collective_at_your_first_main_phase() {
    let s = at_upkeep_of(
        Scenario::new()
            .battlefield(P0, &[VOX_CHILD_OF_THE_COLLECTIVE])
            .hand(P0, &[STONE_GOLEM]),
        P0,
    );
    let s = advance_until(&s, |s| s.turn.step == Step::PrecombatMain);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_stack(&s);
    let four = Scenario::new().mana(P0, ManaType::Blue, 4);
    assert!(
        try_cast(
            &four.add_to(&s),
            P0,
            &STONE_GOLEM,
            vec![],
            Payment::from_pool()
        )
        .is_ok()
    );
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::PrecombatMain
    });
    assert!(s.stack.is_empty(), "not the opponent's");
}

// ----- Rulings and corner cases ----------------------------------------------

/// La Forge, Thoughtful as Ever: a lore counter put on your Saga as your main
/// phase began (703.4f) and a loyalty counter put as a cost (606.4) are
/// counters you've put.
#[test]
fn la_forge_thoughtful_as_ever_counts_lore_and_loyalty_counters() {
    let s = at_upkeep_of(
        Scenario::new()
            .battlefield(P0, &[LA_FORGE_THOUGHTFUL_AS_EVER, HISTORY_OF_BENALIA])
            .battlefield(P0, &[AJANI_CALLER_OF_THE_PRIDE]),
        P0,
    );
    let s = resolve_stack(&advance_until(&s, |s| s.turn.step == Step::PrecombatMain));
    let faeries = |s: &GameState| {
        let i = "For each permanent";
        let s = use_ability(s, P0, &LA_FORGE_THOUGHTFUL_AS_EVER, i, vec![]).unwrap();
        called(&resolve_top(&s), P0, "Faerie Token")
    };
    assert_eq!(faeries(&s), 1, "the Saga");
    let i = "Put a +1/+1 counter";
    let s = use_ability(&s, P0, &AJANI_CALLER_OF_THE_PRIDE, i, vec![]).unwrap();
    assert_eq!(faeries(&resolve_top(&s)), 2, "and Ajani");
}

/// Lieutenant Nyota Uhura: "an instant or sorcery spell from among them" may
/// be an adventurer card's Adventure (716.3a), never the creature.
#[test]
fn lieutenant_nyota_uhura_may_cast_an_adventure() {
    let s = uhura_scans(
        &[ISLAND, FOREST],
        &[LOVESTRUCK_BEAST_HEARTS_DESIRE, BEAR_CUB, SHOCK],
    );
    assert!(s.pending.is_some());
    let beast = exiled(&s, &LOVESTRUCK_BEAST_HEARTS_DESIRE);
    assert!(cast_from(&s, P0, beast, vec![], free()).is_err());
    let s = cast_adventure(&s, P0, beast, vec![], free()).unwrap();
    assert!(s.pending.is_none());
    assert_eq!(s.player(P1).library.len(), 2, "the bear went back");
    let s = resolve_top(&s);
    assert_eq!(called(&s, P0, "Human Token"), 1);
}

/// Transwarp Hub: the cards milled are found wherever they went (701.17c).
#[test]
fn transwarp_hub_takes_artifacts_milled_into_exile() {
    let s = blue(Scenario::new(), 3)
        .hand(P0, &[TRANSWARP_HUB])
        .battlefield(P0, &[REST_IN_PEACE])
        .library(P0, &[MEMNITE, BEAR_CUB, SOL_RING, ISLAND, ISLAND])
        .build();
    let s = resolve_stack(&play(&s, P0, &TRANSWARP_HUB, vec![]));
    let picks = vec![exiled(&s, &MEMNITE), exiled(&s, &SOL_RING)];
    let s = choose(&s, P0, picks);
    assert_eq!(hand(&s, P0), 2);
}

/// Seven of Nine, Tertiary Adjunct: a nonland card discarded into exile
/// (701.9c) was still discarded this way.
#[test]
fn seven_of_nine_tertiary_adjunct_sees_a_discard_that_went_to_exile() {
    let s = Scenario::new()
        .battlefield(P0, &[SEVEN_OF_NINE_TERTIARY_ADJUNCT, REST_IN_PEACE])
        .hand(P0, &[SHOCK])
        .library(P0, &[ISLAND])
        .build();
    let card = &SEVEN_OF_NINE_TERTIARY_ADJUNCT;
    let s = resolve_top(&use_ability(&s, P0, card, "Draw a card", vec![]).unwrap());
    let s = choose(&s, P0, vec![s.find_in_hand(P0, &SHOCK).unwrap()]);
    let seven = bf(&s, P0, card);
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(seven)]));
    assert_eq!(charge(&s, seven), 2);
}

/// Kes, Evolving Telepath: under someone else's control by then, she isn't
/// sacrificed (701.21a); the counter and the cards are the same.
#[test]
fn kes_evolving_telepath_stolen_in_response_is_not_sacrificed() {
    let s = Scenario::new()
        .battlefield(P0, &[KES_EVOLVING_TELEPATH])
        .counters(P0, &KES_EVOLVING_TELEPATH, named("time"), 8)
        .battlefield(P1, &[ISLAND, ISLAND, ISLAND, ISLAND])
        .hand(P1, &[RAY_OF_COMMAND])
        .unknown_library(P0, 20)
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::End && s.priority.is_some());
    let kes = bf(&s, P0, &KES_EVOLVING_TELEPATH);
    let pay = Payment::tap(&s.find_all_on_battlefield(P1, &ISLAND));
    let s = cast(&p0_passes(&s), P1, &RAY_OF_COMMAND, vec![obj(kes)], pay);
    let s = resolve_stack(&s);
    assert_eq!(hand(&s, P0), 9);
    assert_eq!(s.object(kes).unwrap().controller, P1);
    assert_eq!(counters(&s, kes, &named("time")), 9);
}

/// Võx, Child of the Collective: entering twice, the next artifact creature
/// spell has undaunted twice, each instance counting (702.125c).
#[test]
fn vox_child_of_the_collective_twice_adds_up() {
    let s = blue(Scenario::new(), 5)
        .mana(P0, ManaType::White, 1)
        .hand(P0, &[VOX_CHILD_OF_THE_COLLECTIVE, CLOUDSHIFT])
        .hand(P0, &[STONE_GOLEM, STONE_GOLEM])
        .build();
    let vox = &VOX_CHILD_OF_THE_COLLECTIVE;
    let s = play_all(&s, P0, vox, vec![]);
    let target = vec![obj(bf(&s, P0, vox))];
    let s = play_all(&s, P0, &CLOUDSHIFT, target);
    let three = Scenario::new().mana(P0, ManaType::Blue, 3).add_to(&s);
    let s = play_all(&three, P0, &STONE_GOLEM, vec![]);
    let four = Scenario::new().mana(P0, ManaType::Blue, 4).add_to(&s);
    let next = try_cast(&four, P0, &STONE_GOLEM, vec![], Payment::from_pool());
    assert!(next.is_err());
}

/// Colossal Clone Master copying a stationed Spacecraft doesn't copy its
/// charge counters: it's no creature, and stays though its power would be 0.
#[test]
fn colossal_clone_master_copying_a_stationed_spacecraft() {
    let s = clone_master_entering(
        Scenario::new()
            .unknown_library(P0, 3)
            .battlefield(P1, &[BORG_SCOUT_SPHERE])
            .counters(P1, &BORG_SCOUT_SPHERE, named("charge"), 6),
    );
    let s = resolve_stack(&choose(&s, P0, vec![bf(&s, P1, &BORG_SCOUT_SPHERE)]));
    let copy = bf(&s, P0, &BORG_SCOUT_SPHERE);
    assert!(!s.is_creature(copy));
    assert_eq!(hand(&s, P0), 1, "its enters ability");
}
