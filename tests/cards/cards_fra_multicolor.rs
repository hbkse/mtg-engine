//! Behaviour tests for Reality Fracture's multicolored cards: each card's
//! oracle text, checked through `apply`.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn pool() -> Payment {
    Payment::from_pool()
}

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

/// Resolves the whole stack (answering nothing).
fn resolve_all(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// The permanents `p` controls with this name (tokens).
fn named(s: &GameState, p: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == p && o.card.name == name)
        .map(|o| o.id)
        .collect()
}

fn plus_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn loyalty(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::Loyalty)
}

fn pt(s: &GameState, id: ObjectId) -> (Option<i32>, Option<i32>) {
    (s.power(id), s.toughness(id))
}

fn mana(s: &GameState, p: PlayerId, kind: ManaType) -> u32 {
    s.player(p).mana_pool.get(kind)
}

/// Adds floating mana to a position.
fn with_mana(s: &GameState, p: PlayerId, mana: &[(ManaType, u32)]) -> GameState {
    let mut sc = Scenario::new();
    for (kind, n) in mana {
        sc = sc.mana(p, *kind, *n);
    }
    sc.add_to(s)
}

/// An ad-hoc instant: "Destroy target permanent."
fn destroy_spell() -> CardDefinition {
    CardDefinition::instant(OracleId::new("test-destroy"), "Test Destroy", "{B}").spell(
        vec![TargetSpec::permanent()],
        Effect::Destroy(Objects::Target(0)),
    )
}

fn cast_destroy(s: &GameState, p: PlayerId, target: ObjectId) -> GameState {
    let s = with_mana(s, p, &[(ManaType::Black, 1)]);
    let card = s.find_in_hand_named(p, "Test Destroy").unwrap();
    resolve_top(&cast_from(&s, p, card, vec![obj(target)], pool()).unwrap())
}

/// An ad-hoc instant: "You gain 3 life."
fn gain_three() -> CardDefinition {
    CardDefinition::instant(OracleId::new("test-gain-three"), "Test Gain", "{W}")
        .spell(vec![], Effect::gain_life(3))
}

fn cast_gain_three(s: &GameState) -> GameState {
    let s = with_mana(s, P0, &[(ManaType::White, 1)]);
    let card = s.find_in_hand_named(P0, "Test Gain").unwrap();
    cast_from(&s, P0, card, vec![], pool()).unwrap()
}

/// An ad-hoc instant: "Surveil 1."
fn surveil_spell() -> CardDefinition {
    CardDefinition::instant(OracleId::new("test-surveil"), "Test Surveil", "{U}")
        .spell(vec![], Effect::surveil(1))
}

/// A Jace planeswalker token, as empowering Jace makes.
fn jace_token(loyalty: u32) -> CardDefinition {
    let mut c =
        CardDefinition::planeswalker(OracleId::new("test-jace"), "Jace", "", "Jace", loyalty);
    c.mana_cost = None;
    c.colors = vec![Color::Blue];
    c.is_token = true;
    c
}

/// An ad-hoc colored artifact.
fn artifact(name: &str, cost: &str) -> CardDefinition {
    CardDefinition::artifact(OracleId::new(format!("test-{name}")), name, cost)
}

/// The Jace planeswalker tokens `p` controls.
fn jaces(s: &GameState, p: PlayerId) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == p && o.card.is_token && o.card.subtypes == ["Jace"])
        .map(|o| o.id)
        .collect()
}

/// Advances from the opponent's end step to P0's next upkeep.
fn to_my_upkeep(s: GameState) -> GameState {
    advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Upkeep
    })
}

/// The index of the ability of `id` whose text starts with `prefix`.
fn ability_index(s: &GameState, id: ObjectId, prefix: &str) -> usize {
    s.abilities_of(id)
        .iter()
        .position(|a| match a {
            Ability::Activated(a) => a.text.as_deref().is_some_and(|t| t.starts_with(prefix)),
            _ => false,
        })
        .unwrap_or_else(|| panic!("no ability starting {prefix:?}"))
}

#[test]
fn aerid_konstrari_makes_heartwoods_and_pumps_per_artifact() {
    // "Flying. When Aerid Konstrari enters or dies, create a Heartwood token.
    // (It's a red and green artifact with "{T}: Add {R} or {G}.") {6}: Create
    // a Heartwood token. Then Aerid Konstrari gets +X/+0 until end of turn,
    // where X is the number of artifacts you control."
    let s = Scenario::new()
        .hand(P0, &[AERID_KONSTRARI])
        .card_in_hand(P0, destroy_spell())
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = resolve_top(&cast(&s, P0, &AERID_KONSTRARI, vec![], pool()));
    let aerid = bf(&s, P0, &AERID_KONSTRARI);
    assert!(s.has_keyword(aerid, Keyword::Flying));
    let s = resolve_top(&s);
    let heartwoods = named(&s, P0, "Heartwood Token");
    assert_eq!(heartwoods.len(), 1);
    let hw = s.characteristics(heartwoods[0]).unwrap();
    assert!(hw.has_type(CardType::Artifact) && !hw.is_creature());
    assert_eq!(hw.colors, vec![Color::Red, Color::Green]);
    let tapped = activate_for_mana(&s, P0, heartwoods[0], 0, pool(), ManaType::Green).unwrap();
    assert_eq!(mana(&tapped, P0, ManaType::Green), 1);
    let tapped = activate_for_mana(&s, P0, heartwoods[0], 0, pool(), ManaType::Red).unwrap();
    assert_eq!(mana(&tapped, P0, ManaType::Red), 1);

    // {6}: another Heartwood, then +2/+0 for two artifacts.
    let s = with_mana(&s, P0, &[(ManaType::Colorless, 6)]);
    let s = resolve_top(&activate(&s, P0, aerid, 2, vec![], pool()).unwrap());
    assert_eq!(named(&s, P0, "Heartwood Token").len(), 2);
    assert_eq!(pt(&s, aerid), (Some(7), Some(4)));

    // When it dies, a third.
    let s = cast_destroy(&s, P0, aerid);
    assert!(s.find_in_graveyard(P0, &AERID_KONSTRARI).is_some());
    let s = resolve_top(&s);
    assert_eq!(named(&s, P0, "Heartwood Token").len(), 3);
}

#[test]
fn avatar_of_burgeoning_echoes_empowers_jace_on_landfall() {
    // "Landfall — Whenever a land you control enters, empower Jace 2.
    // Planeswalkers you control have "[−10]: Put a +1/+1 counter on target
    // creature for each land you control.""
    let s = Scenario::new()
        .battlefield(P0, &[AVATAR_OF_BURGEONING_ECHOES, FOREST])
        .hand(P0, &[FOREST])
        .build();
    let s = resolve_top(&play_land(&s, P0, &FOREST));
    let jace = jaces(&s, P0);
    assert_eq!(jace.len(), 1, "a Jace token was created");
    assert_eq!(loyalty(&s, jace[0]), 2);
    let token = s.characteristics(jace[0]).unwrap();
    assert_eq!(token.colors, vec![Color::Blue]);
    assert!(token.has_type(CardType::Planeswalker));

    // With a Jace already there, it gets the counters instead.
    let s = Scenario::new()
        .battlefield(P0, &[AVATAR_OF_BURGEONING_ECHOES])
        .permanent(P0, jace_token(3))
        .hand(P0, &[FOREST])
        .build();
    let s = resolve_top(&play_land(&s, P0, &FOREST));
    let jace = jaces(&s, P0);
    assert_eq!(jace.len(), 1, "no second token");
    assert_eq!(loyalty(&s, jace[0]), 5);

    // Planeswalkers get the −10.
    let s = Scenario::new()
        .battlefield(
            P0,
            &[AVATAR_OF_BURGEONING_ECHOES, LILIANA_DREADHORDE_GENERAL],
        )
        .battlefield(P0, &[FOREST, FOREST, FOREST])
        .counters(P0, &LILIANA_DREADHORDE_GENERAL, CounterKind::Loyalty, 4)
        .build();
    let liliana = bf(&s, P0, &LILIANA_DREADHORDE_GENERAL);
    let avatar = bf(&s, P0, &AVATAR_OF_BURGEONING_ECHOES);
    let index = ability_index(&s, liliana, "−10");
    let s = resolve_top(&activate(&s, P0, liliana, index, vec![obj(avatar)], pool()).unwrap());
    assert_eq!(plus_counters(&s, avatar), 3, "one per land");
    assert_eq!(pt(&s, avatar), (Some(5), Some(6)));
    assert!(
        s.find_in_graveyard(P0, &LILIANA_DREADHORDE_GENERAL)
            .is_some()
    );
}

#[test]
fn blessed_ghoul_has_lifelink_and_returns_from_the_graveyard() {
    // "Lifelink. {2}{W/B}: Return this card from your graveyard to your hand."
    let s = Scenario::new().battlefield(P0, &[BLESSED_GHOUL]).build();
    assert!(s.has_keyword(bf(&s, P0, &BLESSED_GHOUL), Keyword::Lifelink));

    let s = Scenario::new()
        .graveyard(P0, &[BLESSED_GHOUL])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let ghoul = s.find_in_graveyard(P0, &BLESSED_GHOUL).unwrap();
    let s = resolve_top(&activate(&s, P0, ghoul, 1, vec![], pool()).unwrap());
    assert!(s.find_in_hand(P0, &BLESSED_GHOUL).is_some());

    // Not from the battlefield.
    let s = Scenario::new()
        .battlefield(P0, &[BLESSED_GHOUL])
        .mana(P0, ManaType::White, 3)
        .build();
    assert!(activate(&s, P0, bf(&s, P0, &BLESSED_GHOUL), 1, vec![], pool()).is_err());
}

#[test]
fn bloombrute_draws_once_a_turn_on_life_gain_and_grants_trample_lifelink() {
    // "Whenever you gain life, draw a card. This ability triggers only once
    // each turn. {4}{G}{W}: Target creature gains trample and lifelink until
    // end of turn."
    let s = Scenario::new()
        .battlefield(P0, &[BLOOMBRUTE, BEAR_CUB])
        .card_in_hand(P0, gain_three())
        .card_in_hand(P0, gain_three())
        .library(P0, &[FOREST, FOREST])
        .build();
    let s = resolve_all(&cast_gain_three(&s));
    assert_eq!(s.player(P0).life, 23);
    assert_eq!(
        s.player(P0).hand.len(),
        2,
        "drew a card, one Test Gain left"
    );
    let s = resolve_all(&cast_gain_three(&s));
    assert_eq!(s.player(P0).life, 26);
    assert_eq!(s.player(P0).hand.len(), 1, "only once each turn");

    let bear = bf(&s, P0, &BEAR_CUB);
    let brute = bf(&s, P0, &BLOOMBRUTE);
    let s = with_mana(
        &s,
        P0,
        &[
            (ManaType::Green, 1),
            (ManaType::White, 1),
            (ManaType::Colorless, 4),
        ],
    );
    let s = resolve_top(&activate(&s, P0, brute, 1, vec![obj(bear)], pool()).unwrap());
    assert!(s.has_keyword(bear, Keyword::Trample));
    assert!(s.has_keyword(bear, Keyword::Lifelink));
}

#[test]
fn charge_the_sanctum_pumps_the_team_or_one_creature() {
    // "Choose one — • Creatures you control get +2/+0 until end of turn.
    // • Target creature gets +2/+0 and gains first strike until end of turn.
    // Put a +1/+1 counter on it."
    let setup = || {
        Scenario::new()
            .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS])
            .battlefield(P1, &[BEAR_CUB])
            .hand(P0, &[CHARGE_THE_SANCTUM])
            .mana(P0, ManaType::Red, 1)
            .mana(P0, ManaType::Colorless, 2)
            .build()
    };
    let s = setup();
    let bear = bf(&s, P0, &BEAR_CUB);
    let lions = bf(&s, P0, &SAVANNAH_LIONS);
    let theirs = bf(&s, P1, &BEAR_CUB);
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &CHARGE_THE_SANCTUM,
        vec![],
        pool(),
        Some(0),
    ));
    assert_eq!(pt(&s, bear), (Some(4), Some(2)));
    assert_eq!(pt(&s, lions), (Some(4), Some(1)));
    assert_eq!(pt(&s, theirs), (Some(2), Some(2)));

    let s = setup();
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &CHARGE_THE_SANCTUM,
        vec![obj(bear)],
        pool(),
        Some(1),
    ));
    assert_eq!(pt(&s, bear), (Some(5), Some(3)));
    assert_eq!(plus_counters(&s, bear), 1);
    assert!(s.has_keyword(bear, Keyword::FirstStrike));
    assert_eq!(pt(&s, lions), (Some(2), Some(1)));
}

#[test]
fn clash_of_elements_owner_may_put_it_on_top_for_damage() {
    // "Choose target nonland permanent. Its owner may put it on top of their
    // library. If they do, Clash of Elements deals 2 damage to them. If they
    // didn't put the card on top of their library, they put it on the
    // bottom."
    let after = |permanent: CardDefinition, on_top: bool| {
        let name = permanent.name.clone();
        let s = Scenario::new()
            .permanent(P1, permanent)
            .library(P1, &[FOREST, FOREST])
            .hand(P0, &[CLASH_OF_ELEMENTS])
            .mana(P0, ManaType::Blue, 1)
            .mana(P0, ManaType::Red, 1)
            .mana(P0, ManaType::Colorless, 1)
            .build();
        let it = s.find_on_battlefield_named(P1, &name).unwrap();
        let s = resolve_top(&cast(&s, P0, &CLASH_OF_ELEMENTS, vec![obj(it)], pool()));
        assert!(matches!(
            s.pending,
            Some(Decision::EffectChoice { player: P1, .. })
        ));
        let s = option(&s, P1, usize::from(on_top));
        assert!(s.find_on_battlefield_named(P1, &name).is_none());
        let library = &s.player(P1).library;
        let place = library
            .iter()
            .position(|id| s.object(*id).unwrap().card.name == name);
        (s.player(P1).life, place)
    };
    let bear = mtg_engine::cards::card(&BEAR_CUB).unwrap();
    assert_eq!(after(bear.clone(), true), (18, Some(0)));
    assert_eq!(after(bear, false), (20, Some(2)));

    // Rules 111.7, 704.5d: a token is put there too, and is gone the next
    // time state-based actions are checked.
    let cat = CardDefinition::creature_token("Cat", &[Color::White], &["Cat"], 1, 1);
    assert_eq!(after(cat.clone(), true), (18, None));
    assert_eq!(after(cat, false), (20, None));
}

#[test]
fn craftwork_crusher_chooses_two_different_modes() {
    // "Trample. When this creature enters, choose two — • This creature deals
    // 4 damage to target creature or planeswalker. • Create a 2/2 colorless
    // Wizard Soldier creature token named Cadet. • Draw a card."
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[CRAFTWORK_CRUSHER])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_top(&cast(&s, P0, &CRAFTWORK_CRUSHER, vec![], pool()));
    let crusher = bf(&s, P0, &CRAFTWORK_CRUSHER);
    assert!(s.has_keyword(crusher, Keyword::Trample));
    assert!(
        s.characteristics(crusher)
            .unwrap()
            .has_type(CardType::Artifact)
    );
    let Some(Decision::TriggerMode { available, .. }) = &s.pending else {
        panic!("expected a mode choice, got {:?}", s.pending);
    };
    assert_eq!(available, &vec![0, 1, 2]);
    let s = option(&s, P0, 0);
    let Some(Decision::TriggerMode { available, .. }) = &s.pending else {
        panic!("expected a second mode choice, got {:?}", s.pending);
    };
    assert_eq!(
        available,
        &vec![1, 2],
        "the same mode can't be chosen twice"
    );
    let s = option(&s, P0, 1);
    let s = choose_targets(&s, P0, vec![obj(angel)]);
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    let cadets = named(&s, P0, "Cadet");
    assert_eq!(cadets.len(), 1);
    let cadet = s.characteristics(cadets[0]).unwrap();
    assert_eq!(cadet.subtypes, vec!["Wizard", "Soldier"]);
    assert!(cadet.colors.is_empty());
    assert_eq!(pt(&s, cadets[0]), (Some(2), Some(2)));
    assert!(s.player(P0).hand.is_empty(), "didn't draw");
}

#[test]
fn denzilore_fatehold_grows_the_team_on_scry_and_surveil() {
    // "Flash. Flying. Whenever you scry or surveil, put a +1/+1 counter on
    // each creature you control."
    let s = Scenario::new()
        .battlefield(P0, &[DENZILORE_FATEHOLD, BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[OPT])
        .card_in_hand(P0, surveil_spell())
        .library(P0, &[FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let den = bf(&s, P0, &DENZILORE_FATEHOLD);
    let bear = bf(&s, P0, &BEAR_CUB);
    let theirs = bf(&s, P1, &BEAR_CUB);
    assert!(s.has_keyword(den, Keyword::Flash));
    assert!(s.has_keyword(den, Keyword::Flying));
    let s = resolve_top(&cast(&s, P0, &OPT, vec![], pool()));
    let s = choose(&s, P0, vec![]);
    let s = resolve_all(&s);
    assert_eq!(plus_counters(&s, den), 1);
    assert_eq!(plus_counters(&s, bear), 1);
    assert_eq!(plus_counters(&s, theirs), 0);
    let card = s.find_in_hand_named(P0, "Test Surveil").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], pool()).unwrap());
    let s = choose(&s, P0, vec![]);
    let s = resolve_all(&s);
    assert_eq!(plus_counters(&s, bear), 2);
    assert_eq!(pt(&s, den), (Some(5), Some(6)));
}

#[test]
fn desperate_futurescribe_pumps_or_counters_at_beginning_of_combat() {
    // "Flying. At the beginning of combat on your turn, another target
    // creature you control gets +1/+1 until end of turn. If you've scried or
    // surveilled this turn, put a +1/+1 counter on that creature instead."
    let to_combat = |s: &GameState| {
        advance_until(s, |s| {
            matches!(s.pending, Some(Decision::TriggerTargets { .. }))
        })
    };
    let s = Scenario::new()
        .battlefield(P0, &[DESPERATE_FUTURESCRIBE, BEAR_CUB])
        .build();
    let scribe = bf(&s, P0, &DESPERATE_FUTURESCRIBE);
    let bear = bf(&s, P0, &BEAR_CUB);
    assert!(s.has_keyword(scribe, Keyword::Flying));
    let s = to_combat(&s);
    assert_eq!(s.turn.step, Step::BeginningOfCombat);
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(bear)]));
    assert_eq!(pt(&s, bear), (Some(3), Some(3)));
    assert_eq!(plus_counters(&s, bear), 0);

    // After a scry, a counter instead.
    let s = Scenario::new()
        .battlefield(P0, &[DESPERATE_FUTURESCRIBE, BEAR_CUB])
        .hand(P0, &[OPT])
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let s = resolve_top(&cast(&s, P0, &OPT, vec![], pool()));
    let s = choose(&s, P0, vec![]);
    let s = to_combat(&s);
    // "Another": not itself.
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![obj(scribe)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(bear)]));
    assert_eq!(plus_counters(&s, bear), 1);
    assert_eq!(pt(&s, bear), (Some(3), Some(3)), "a counter, not +1/+1 too");
}

#[test]
fn emergency_phytomedic_enters_prepared_with_seed_suture() {
    let s = Scenario::new()
        .hand(P0, &[EMERGENCY_PHYTOMEDIC_SEED_SUTURE])
        .mana(P0, ManaType::White, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &EMERGENCY_PHYTOMEDIC_SEED_SUTURE,
        vec![],
        Payment::from_pool(),
    ));
    let medic = s
        .find_on_battlefield(P0, &EMERGENCY_PHYTOMEDIC_SEED_SUTURE)
        .unwrap();
    let s = resolve_top(
        &cast_prepared(
            &s,
            P0,
            medic,
            vec![Target::Object(medic)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.power(medic), Some(2));
    assert_eq!(s.player(P0).life, 21);
    assert!(!is_prepared(&s, medic));
}

#[test]
fn entrust_the_spark_trades_a_planeswalker_for_one_from_the_library() {
    // "You may sacrifice a planeswalker. If you do, search your library for a
    // planeswalker card, put it onto the battlefield, then shuffle."
    let setup = || {
        Scenario::new()
            .battlefield(P0, &[AJANI_CALLER_OF_THE_PRIDE])
            .library(P0, &[FOREST, LILIANA_DREADHORDE_GENERAL])
            .hand(P0, &[ENTRUST_THE_SPARK])
            .mana(P0, ManaType::Green, 1)
            .mana(P0, ManaType::Blue, 1)
            .mana(P0, ManaType::Colorless, 3)
            .build()
    };
    let s = setup();
    let ajani = bf(&s, P0, &AJANI_CALLER_OF_THE_PRIDE);
    let s = resolve_top(&cast(&s, P0, &ENTRUST_THE_SPARK, vec![], pool()));
    let s = choose(&s, P0, vec![ajani]);
    assert!(
        s.find_in_graveyard(P0, &AJANI_CALLER_OF_THE_PRIDE)
            .is_some()
    );
    let liliana = s
        .player(P0)
        .library
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.oracle_id == Some(LILIANA_DREADHORDE_GENERAL))
        .unwrap();
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = &s.pending
    else {
        panic!("expected the search, got {:?}", s.pending);
    };
    assert_eq!(candidates, &vec![liliana], "only planeswalker cards");
    let s = choose(&s, P0, vec![liliana]);
    let lili = bf(&s, P0, &LILIANA_DREADHORDE_GENERAL);
    assert_eq!(loyalty(&s, lili), 6);

    // Declining the sacrifice: no search.
    let s = setup();
    let s = resolve_top(&cast(&s, P0, &ENTRUST_THE_SPARK, vec![], pool()));
    let s = choose(&s, P0, vec![]);
    assert!(s.pending.is_none());
    assert!(
        s.find_on_battlefield(P0, &AJANI_CALLER_OF_THE_PRIDE)
            .is_some()
    );
    assert!(
        s.find_on_battlefield(P0, &LILIANA_DREADHORDE_GENERAL)
            .is_none()
    );
}

#[test]
fn fatehold_charm_modes() {
    // "Choose one — • Draw a card. Empower Jace 2. • Return target spell or
    // creature to its owner's hand. • Creatures you control get +1/+2 until
    // end of turn."
    let setup = || {
        Scenario::new()
            .battlefield(P0, &[BEAR_CUB])
            .battlefield(P1, &[SAVANNAH_LIONS])
            .hand(P0, &[FATEHOLD_CHARM, LIGHTNING_BOLT])
            .library(P0, &[FOREST])
            .mana(P0, ManaType::White, 1)
            .mana(P0, ManaType::Blue, 1)
            .mana(P0, ManaType::Red, 1)
            .build()
    };
    let s = setup();
    let s = resolve_top(&cast_mode(&s, P0, &FATEHOLD_CHARM, vec![], pool(), Some(0)));
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    let jace = jaces(&s, P0);
    assert_eq!(jace.len(), 1);
    assert_eq!(loyalty(&s, jace[0]), 2);

    // A creature...
    let s = setup();
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &FATEHOLD_CHARM,
        vec![obj(lions)],
        pool(),
        Some(1),
    ));
    assert!(s.find_in_hand(P1, &SAVANNAH_LIONS).is_some());
    // ... or a spell.
    let s = setup();
    let s = cast(&s, P0, &LIGHTNING_BOLT, vec![Target::Player(P1)], pool());
    let bolt = s.stack.last().unwrap().source_object();
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &FATEHOLD_CHARM,
        vec![obj(bolt)],
        pool(),
        Some(1),
    ));
    assert!(s.find_in_hand(P0, &LIGHTNING_BOLT).is_some());
    assert!(s.stack.is_empty());
    assert_eq!(s.player(P1).life, 20);

    let s = setup();
    let bear = bf(&s, P0, &BEAR_CUB);
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let s = resolve_top(&cast_mode(&s, P0, &FATEHOLD_CHARM, vec![], pool(), Some(2)));
    assert_eq!(pt(&s, bear), (Some(3), Some(4)));
    assert_eq!(pt(&s, lions), (Some(2), Some(1)));
}

#[test]
fn fatehold_chronologist_flies_and_peer_reviews() {
    let s = Scenario::new()
        .battlefield(P0, &[FATEHOLD_CHRONOLOGIST_PEER_REVIEW])
        .prepared(P0, &FATEHOLD_CHRONOLOGIST_PEER_REVIEW)
        .library(P0, &[FOREST])
        .mana(P0, ManaType::White, 3)
        .build();
    let bird = s
        .find_on_battlefield(P0, &FATEHOLD_CHRONOLOGIST_PEER_REVIEW)
        .unwrap();
    assert!(s.has_keyword(bird, Keyword::Flying));
    let s = keep_all(&resolve_top(
        &cast_prepared(&s, P0, bird, vec![], Payment::from_pool()).unwrap(),
    ));
    assert_eq!(named(&s, P0, "Cadet").len(), 1);
}

#[test]
fn ferocity_of_the_hunt_pumps_grants_deathtouch_and_brings_the_creature_back() {
    // "Flash. Enchant creature. Enchanted creature gets +1/+0 and has
    // deathtouch. When enchanted creature dies, return that card to the
    // battlefield tapped under its owner's control."
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[FEROCITY_OF_THE_HUNT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    // Flash: cast in response to a spell.
    let s = cast(&s, P0, &LIGHTNING_BOLT, vec![Target::Player(P1)], pool());
    let s = resolve_top(&cast(
        &s,
        P0,
        &FEROCITY_OF_THE_HUNT,
        vec![obj(bear)],
        pool(),
    ));
    assert_eq!(pt(&s, bear), (Some(3), Some(2)));
    assert!(s.has_keyword(bear, Keyword::Deathtouch));
    let s = resolve_top(&s);
    let s = with_mana(&s, P0, &[(ManaType::Black, 1)]);
    let s = Scenario::new().card_in_hand(P0, destroy_spell()).add_to(&s);
    let s = cast_destroy(&s, P0, bear);
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    let s = resolve_all(&s);
    let back = bf(&s, P0, &BEAR_CUB);
    assert!(s.object(back).unwrap().tapped);
    assert!(s.find_in_graveyard(P0, &FEROCITY_OF_THE_HUNT).is_some());
}

#[test]
fn frostbite_pyromental_draws_two_on_combat_damage_and_is_sacrificed_at_end_step() {
    // "Trample, haste. Whenever this creature deals combat damage to a player,
    // draw two cards. At the beginning of the end step, sacrifice this
    // creature."
    let s = Scenario::new()
        .hand(P0, &[FROSTBITE_PYROMENTAL])
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &FROSTBITE_PYROMENTAL, vec![], pool()));
    let pyro = bf(&s, P0, &FROSTBITE_PYROMENTAL);
    assert!(s.has_keyword(pyro, Keyword::Trample));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    // Haste: it can attack the turn it arrived.
    let s = attack(&s, P0, &[pyro], P1);
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 16);
    assert_eq!(s.player(P0).hand.len(), 2);
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &FROSTBITE_PYROMENTAL).is_some());
}

#[test]
fn grim_repriser_returns_with_a_finality_counter_after_noncombat_damage() {
    // "Prowess. {B}{R}: Return this card from your graveyard to the
    // battlefield with a finality counter on it. Activate only if an opponent
    // has been dealt noncombat damage this turn."
    let s = Scenario::new()
        .graveyard(P0, &[GRIM_REPRISER])
        .hand(P0, &[LIGHTNING_BOLT])
        .card_in_hand(P0, destroy_spell())
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 2)
        .build();
    let card = s.find_in_graveyard(P0, &GRIM_REPRISER).unwrap();
    assert!(activate(&s, P0, card, 1, vec![], pool()).is_err());
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        pool(),
    ));
    let s = resolve_top(&activate(&s, P0, card, 1, vec![], pool()).unwrap());
    let grim = bf(&s, P0, &GRIM_REPRISER);
    assert_eq!(s.object(grim).unwrap().counter(&CounterKind::finality()), 1);
    // Prowess.
    let s = with_mana(&s, P0, &[(ManaType::White, 1)]);
    let s = Scenario::new().card_in_hand(P0, gain_three()).add_to(&s);
    let s = cast_gain_three(&s);
    let s = resolve_top(&s);
    assert_eq!(pt(&s, grim), (Some(3), Some(3)));
    // Finality counter: exiled instead of dying.
    let s = resolve_all(&s);
    let s = resolve_all(&cast_destroy(&s, P0, grim));
    assert!(s.find_on_battlefield(P0, &GRIM_REPRISER).is_none());
    assert!(s.find_in_graveyard(P0, &GRIM_REPRISER).is_none());
    assert_eq!(s.exile.len(), 1);
}

#[test]
fn grim_repriser_combat_damage_doesnt_enable_it() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB])
        .graveyard(P0, &[GRIM_REPRISER])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = attack(&s, P0, &[bear], P1);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P1).life, 18);
    let card = s.find_in_graveyard(P0, &GRIM_REPRISER).unwrap();
    let s = with_mana(&s, P0, &[(ManaType::Black, 1), (ManaType::Red, 1)]);
    assert!(activate(&s, P0, card, 1, vec![], pool()).is_err());
}

#[test]
fn ingris_stingerquill_pings_for_each_attacker_and_makes_hasty_cadets() {
    // "Flying. Whenever a creature you control attacks, that creature deals 1
    // damage to each opponent. {4}: Create a 2/2 colorless Wizard Soldier
    // creature token named Cadet. Then creatures you control gain haste until
    // end of turn."
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[INGRIS_STINGERQUILL, BEAR_CUB, SAVANNAH_LIONS])
        .build();
    let ingris = bf(&s, P0, &INGRIS_STINGERQUILL);
    let bear = bf(&s, P0, &BEAR_CUB);
    let lions = bf(&s, P0, &SAVANNAH_LIONS);
    assert!(s.has_keyword(ingris, Keyword::Flying));
    let s = resolve_all(&attack(&s, P0, &[bear, lions], P1));
    assert_eq!(s.player(P1).life, 18);

    let s = Scenario::new()
        .battlefield(P0, &[INGRIS_STINGERQUILL])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let ingris = bf(&s, P0, &INGRIS_STINGERQUILL);
    let s = resolve_top(&activate(&s, P0, ingris, 2, vec![], pool()).unwrap());
    let cadet = named(&s, P0, "Cadet");
    assert_eq!(cadet.len(), 1);
    assert!(s.has_keyword(cadet[0], Keyword::Haste));
    assert!(s.has_keyword(ingris, Keyword::Haste));
}

#[test]
fn konstrari_charm_modes() {
    // "Choose one — • Konstrari Charm deals 6 damage to target creature with
    // flying. • Put two +1/+1 counters on target creature. It gains trample
    // until end of turn. • Add {C}{C}{C}."
    let setup = || {
        Scenario::new()
            .battlefield(P0, &[BEAR_CUB])
            .battlefield(P1, &[SERRA_ANGEL])
            .hand(P0, &[KONSTRARI_CHARM])
            .mana(P0, ManaType::Red, 1)
            .mana(P0, ManaType::Green, 1)
            .build()
    };
    let s = setup();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let bear = bf(&s, P0, &BEAR_CUB);
    let card = s.find_in_hand(P0, &KONSTRARI_CHARM).unwrap();
    let no_flying = apply(
        &s,
        GameAction::cast(P0, card)
            .targets(vec![obj(bear)])
            .payment(pool())
            .mode(0)
            .build(),
        &ApplyFlags::NONE,
    );
    assert!(no_flying.is_err(), "only a creature with flying");
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &KONSTRARI_CHARM,
        vec![obj(angel)],
        pool(),
        Some(0),
    ));
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());

    let s = setup();
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &KONSTRARI_CHARM,
        vec![obj(bear)],
        pool(),
        Some(1),
    ));
    assert_eq!(pt(&s, bear), (Some(4), Some(4)));
    assert!(s.has_keyword(bear, Keyword::Trample));

    let s = setup();
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &KONSTRARI_CHARM,
        vec![],
        pool(),
        Some(2),
    ));
    assert_eq!(mana(&s, P0, ManaType::Colorless), 3);
}

#[test]
fn konstrari_improviser_soul_tether_makes_a_heartwood() {
    let s = Scenario::new()
        .battlefield(P0, &[KONSTRARI_IMPROVISER_SOUL_TETHER])
        .prepared(P0, &KONSTRARI_IMPROVISER_SOUL_TETHER)
        .mana(P0, ManaType::Red, 3)
        .build();
    let improviser = s
        .find_on_battlefield(P0, &KONSTRARI_IMPROVISER_SOUL_TETHER)
        .unwrap();
    let s = resolve_top(&cast_prepared(&s, P0, improviser, vec![], Payment::from_pool()).unwrap());
    assert_eq!(named(&s, P0, "Heartwood Token").len(), 1);
}

#[test]
fn kwia_vigorbloom_makes_one_lotus_a_turn() {
    // "Flying, vigilance, lifelink, ward {2}. Whenever you gain life, create a
    // colorless artifact token named Lotus with "{T}, Sacrifice this token:
    // Add three mana of any one color." This ability triggers only once each
    // turn."
    let s = Scenario::new()
        .battlefield(P0, &[KWIA_VIGORBLOOM])
        .card_in_hand(P0, gain_three())
        .card_in_hand(P0, gain_three())
        .build();
    let kwia = bf(&s, P0, &KWIA_VIGORBLOOM);
    for k in [Keyword::Flying, Keyword::Vigilance, Keyword::Lifelink] {
        assert!(s.has_keyword(kwia, k));
    }
    let s = resolve_all(&cast_gain_three(&s));
    let s = resolve_all(&cast_gain_three(&s));
    let lotus = named(&s, P0, "Lotus");
    assert_eq!(lotus.len(), 1, "only once each turn");
    let c = s.characteristics(lotus[0]).unwrap();
    assert!(c.has_type(CardType::Artifact) && c.colors.is_empty());
    let s = activate_for_mana(&s, P0, lotus[0], 0, pool(), ManaType::Black).unwrap();
    assert_eq!(mana(&s, P0, ManaType::Black), 3);
    assert!(named(&s, P0, "Lotus").is_empty(), "sacrificed");

    // Ward {2}: an opponent's spell targeting it is countered unless paid.
    let s = Scenario::new()
        .battlefield(P0, &[KWIA_VIGORBLOOM])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .active_player(P1)
        .build();
    let kwia = bf(&s, P0, &KWIA_VIGORBLOOM);
    let s = cast(&s, P1, &LIGHTNING_BOLT, vec![obj(kwia)], pool());
    let s = resolve_top(&s);
    let s = pay(&s, P1, None);
    assert!(s.stack.is_empty(), "Bolt was countered");
    assert_eq!(s.object(kwia).unwrap().damage, 0);
}

#[test]
fn mind_meanderer_fights_and_has_vigilance_with_a_jace() {
    // "Flying. This creature has vigilance as long as you control a Jace
    // planeswalker. When this creature enters, it fights up to one target
    // creature an opponent controls."
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[MIND_MEANDERER])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = resolve_top(&cast(&s, P0, &MIND_MEANDERER, vec![], pool()));
    let mind = bf(&s, P0, &MIND_MEANDERER);
    assert!(s.has_keyword(mind, Keyword::Flying));
    assert!(!s.has_keyword(mind, Keyword::Vigilance));
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(bear)]));
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    assert_eq!(s.object(mind).unwrap().damage, 2);

    // Up to one: no target is fine; and a Jace gives vigilance.
    let s = Scenario::new()
        .permanent(P0, jace_token(2))
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[MIND_MEANDERER])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &MIND_MEANDERER, vec![], pool()));
    let mind = bf(&s, P0, &MIND_MEANDERER);
    assert!(s.has_keyword(mind, Keyword::Vigilance));
    let s = resolve_top(&choose_targets(&s, P0, vec![]));
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
}

#[test]
fn null_summoner_exiles_a_card_castable_with_threshold() {
    // "When this creature enters, if you cast it, target opponent reveals
    // their hand. You choose a nonland card from it. Exile that card.
    // Threshold — As long as there are seven or more cards in your graveyard,
    // you may cast the exiled card, and mana of any type can be spent to cast
    // that spell."
    let run = |graveyard: usize| {
        let s = Scenario::new()
            .hand(P0, &[NULL_SUMMONER])
            .hand(P1, &[LIGHTNING_BOLT, FOREST])
            .graveyard(P0, &vec![FOREST; graveyard])
            .mana(P0, ManaType::Blue, 2)
            .mana(P0, ManaType::Black, 1)
            .mana(P0, ManaType::Colorless, 1)
            .build();
        let s = resolve_top(&cast(&s, P0, &NULL_SUMMONER, vec![], pool()));
        let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
        let Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            player,
            ..
        }) = &s.pending
        else {
            panic!("expected a choice from the hand, got {:?}", s.pending);
        };
        assert_eq!(*player, P0, "you choose");
        let bolt = s.find_in_hand(P1, &LIGHTNING_BOLT).unwrap();
        assert_eq!(candidates, &vec![bolt], "nonland cards only");
        choose(&s, P0, vec![bolt])
    };
    let s = run(7);
    let bolt = exiled(&s, &LIGHTNING_BOLT);
    // Blue mana pays for the red spell.
    let s = with_mana(&s, P0, &[(ManaType::Blue, 1)]);
    let s = resolve_top(&cast_from(&s, P0, bolt, vec![Target::Player(P1)], pool()).unwrap());
    assert_eq!(s.player(P1).life, 17);
    assert!(s.find_in_graveyard(P1, &LIGHTNING_BOLT).is_some());

    // Without threshold, it can't be cast.
    let s = run(6);
    let bolt = exiled(&s, &LIGHTNING_BOLT);
    let s = with_mana(&s, P0, &[(ManaType::Red, 1)]);
    assert!(cast_from(&s, P0, bolt, vec![Target::Player(P1)], pool()).is_err());
}

#[test]
fn paradox_shaper_prepares_in_upkeep_and_recycles_a_card() {
    let base = Scenario::new()
        .battlefield(P0, &[PARADOX_SHAPER_OMIT_VARIABLES])
        .graveyard(P0, &[BEAR_CUB])
        .library(P0, &[ISLAND; 5])
        .active_player(P1)
        .step(Step::End);
    let s = to_my_upkeep(base.clone().build());
    assert_eq!(s.stack.len(), 1, "the upkeep trigger");
    let s = resolve_top(&s);
    let shaper = s
        .find_on_battlefield(P0, &PARADOX_SHAPER_OMIT_VARIABLES)
        .unwrap();
    assert_eq!(
        s.object(prepared_copy(&s, shaper)).unwrap().card.name,
        "Omit Variables"
    );
    // Already prepared: it doesn't trigger (rule 603.4).
    let s = to_my_upkeep(base.prepared(P0, &PARADOX_SHAPER_OMIT_VARIABLES).build());
    assert!(s.stack.is_empty());

    let s = Scenario::new()
        .battlefield(P0, &[PARADOX_SHAPER_OMIT_VARIABLES])
        .graveyard(P0, &[BEAR_CUB])
        .library(P0, &[ISLAND])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let shaper = s
        .find_on_battlefield(P0, &PARADOX_SHAPER_OMIT_VARIABLES)
        .unwrap();
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            shaper,
            1,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let bottom = *s.player(P0).library.last().unwrap();
    assert_eq!(s.object(bottom).unwrap().card.oracle_id, Some(BEAR_CUB));
}

#[test]
fn primal_witchstalker_mills_four_and_returns_a_land() {
    // "Menace. When this creature enters, mill four cards. When you do,
    // return target land card from your graveyard to the battlefield
    // tapped."
    let s = Scenario::new()
        .hand(P0, &[PRIMAL_WITCHSTALKER])
        .library(P0, &[OPT, ISLAND, BEAR_CUB, LIGHTNING_BOLT, FOREST])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = resolve_top(&cast(&s, P0, &PRIMAL_WITCHSTALKER, vec![], pool()));
    assert!(s.has_keyword(bf(&s, P0, &PRIMAL_WITCHSTALKER), Keyword::Menace));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).graveyard.len(), 4);
    assert_eq!(s.player(P0).library.len(), 1);
    let island = s.find_in_graveyard(P0, &ISLAND).unwrap();
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![obj(bear)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "a land card"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(island)]));
    let land = bf(&s, P0, &ISLAND);
    assert!(s.object(land).unwrap().tapped);
}

#[test]
fn proctor_of_potential_surveils_and_returns_after_a_scry() {
    // "Whenever this creature or another creature you control enters,
    // surveil 1. {W}{U}: Return this card from your graveyard to the
    // battlefield with a finality counter on it. Activate only if you've
    // scried or surveilled this turn."
    let s = Scenario::new()
        .hand(P0, &[PROCTOR_OF_POTENTIAL, BEAR_CUB])
        .library(P0, &[FOREST, ISLAND])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = resolve_top(&cast(&s, P0, &PROCTOR_OF_POTENTIAL, vec![], pool()));
    let s = resolve_top(&s);
    let forest = s.player(P0).library[0];
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    // Another creature entering.
    let s = resolve_top(&cast(&s, P0, &BEAR_CUB, vec![], pool()));
    let s = resolve_top(&s);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Surveil { .. },
            ..
        })
    ));

    let s = Scenario::new()
        .graveyard(P0, &[PROCTOR_OF_POTENTIAL])
        .hand(P0, &[OPT])
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let card = s.find_in_graveyard(P0, &PROCTOR_OF_POTENTIAL).unwrap();
    assert!(activate(&s, P0, card, 1, vec![], pool()).is_err());
    let s = resolve_top(&cast(&s, P0, &OPT, vec![], pool()));
    let s = choose(&s, P0, vec![]);
    let s = resolve_top(&activate(&s, P0, card, 1, vec![], pool()).unwrap());
    let proctor = bf(&s, P0, &PROCTOR_OF_POTENTIAL);
    assert_eq!(
        s.object(proctor).unwrap().counter(&CounterKind::finality()),
        1
    );
}

#[test]
fn prudent_fateseer_pumps_the_team_once_each_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[PRUDENT_FATESEER_PEER_REVIEW, BEAR_CUB])
        .prepared(P0, &PRUDENT_FATESEER_PEER_REVIEW)
        .library(P0, &[FOREST, FOREST, FOREST])
        .mana(P0, ManaType::White, 3)
        .build();
    let fateseer = s
        .find_on_battlefield(P0, &PRUDENT_FATESEER_PEER_REVIEW)
        .unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = keep_all(&resolve_top(
        &cast_prepared(&s, P0, fateseer, vec![], Payment::from_pool()).unwrap(),
    ));
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(s.power(bear), Some(3));
    assert_eq!(s.power(fateseer), Some(2));
    let cadet = named(&s, P0, "Cadet")[0];
    assert_eq!(s.power(cadet), Some(3), "the Cadet was there already");
    // A second surveil this turn doesn't trigger it again.
    let opt_like = CardDefinition::instant(OracleId::new("test-surveil"), "Test Surveil", "{0}")
        .spell(vec![], Effect::surveil(1));
    let s = Scenario::new().card_in_hand(P0, opt_like).add_to(&s);
    let card = s.find_in_hand_named(P0, "Test Surveil").unwrap();
    let s = keep_all(&resolve_top(
        &cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap(),
    ));
    assert!(s.stack.is_empty());
    assert_eq!(s.power(bear), Some(3));
}

#[test]
fn recursive_recruitment_counters_the_cadets_only_from_the_graveyard() {
    // "Create two 2/2 colorless Wizard Soldier creature tokens named Cadet. If
    // this spell was cast from a graveyard, put a +1/+1 counter on each of
    // them for every three cards in your graveyard. Flashback {6}{U}{B}"
    let s = Scenario::new()
        .hand(P0, &[RECURSIVE_RECRUITMENT])
        .graveyard(P0, &[FOREST; 6])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &RECURSIVE_RECRUITMENT, vec![], pool()));
    let cadets = named(&s, P0, "Cadet");
    assert_eq!(cadets.len(), 2);
    assert!(cadets.iter().all(|c| plus_counters(&s, *c) == 0));

    // Flashback: seven cards left in the graveyard as it resolves (the
    // spell itself is on the stack), so two counters each.
    let s = Scenario::new()
        .graveyard(P0, &[RECURSIVE_RECRUITMENT])
        .graveyard(P0, &[FOREST; 7])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let card = s.find_in_graveyard(P0, &RECURSIVE_RECRUITMENT).unwrap();
    let flashback = Payment {
        alternative: Some(AlternativeCost::Flashback),
        ..Payment::default()
    };
    let s = resolve_top(&cast_from(&s, P0, card, vec![], flashback).unwrap());
    let cadets = named(&s, P0, "Cadet");
    assert_eq!(cadets.len(), 2);
    assert!(cadets.iter().all(|c| plus_counters(&s, *c) == 2));
    assert!(s.exile.len() == 1, "flashback exiles it");
}

#[test]
fn solarium_sentry_gains_life_on_cheap_opponent_spells() {
    // "Whenever an opponent casts a spell with mana value 2 or less, you gain
    // 2 life."
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[SOLARIUM_SENTRY])
        .hand(P1, &[LIGHTNING_BOLT, SERRA_ANGEL])
        .mana(P1, ManaType::Red, 1)
        .mana(P1, ManaType::White, 2)
        .mana(P1, ManaType::Colorless, 3)
        .build();
    let s = cast(&s, P1, &LIGHTNING_BOLT, vec![Target::Player(P0)], pool());
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 22);
    let s = resolve_all(&s);
    assert_eq!(s.player(P0).life, 19);
    let s = cast(&s, P1, &SERRA_ANGEL, vec![], pool());
    assert_eq!(s.stack.len(), 1, "mana value 5: no trigger");

    // Not your own spells.
    let s = Scenario::new()
        .battlefield(P0, &[SOLARIUM_SENTRY])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = cast(&s, P0, &LIGHTNING_BOLT, vec![Target::Player(P1)], pool());
    assert_eq!(s.stack.len(), 1);
}

#[test]
fn solitary_cell_exiles_until_it_leaves_and_loots_legendary_cards() {
    // "When this artifact enters, exile target nonland permanent an opponent
    // controls with mana value 3 or less until this artifact leaves the
    // battlefield. {1}, {T}, Discard a legendary card: Draw a card."
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB, SERRA_ANGEL])
        .hand(P0, &[SOLITARY_CELL, EDGAR_ANCIENT_BLOODLORD, OPT])
        .card_in_hand(P0, destroy_spell())
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_top(&cast(&s, P0, &SOLITARY_CELL, vec![], pool()));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![obj(angel)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "mana value 3 or less"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(bear)]));
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    exiled(&s, &BEAR_CUB);

    // Loot: only a legendary card pays.
    let cell = bf(&s, P0, &SOLITARY_CELL);
    let discard = |id| Payment {
        additional: vec![AdditionalCost::Discard(id)],
        ..Payment::default()
    };
    let opt = s.find_in_hand(P0, &OPT).unwrap();
    let edgar = s.find_in_hand(P0, &EDGAR_ANCIENT_BLOODLORD).unwrap();
    assert!(activate(&s, P0, cell, 1, vec![], discard(opt)).is_err());
    let looted = resolve_top(&activate(&s, P0, cell, 1, vec![], discard(edgar)).unwrap());
    assert!(
        looted
            .find_in_graveyard(P0, &EDGAR_ANCIENT_BLOODLORD)
            .is_some()
    );
    assert!(looted.find_in_hand(P0, &FOREST).is_some());

    // When it leaves, the Bear returns.
    let s = cast_destroy(&s, P0, cell);
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
}

#[test]
fn stingerquill_charm_modes() {
    // "Choose one — • Stingerquill Charm deals 3 damage to any target.
    // • Target creature gains first strike and deathtouch until end of turn.
    // • Create a 2/2 colorless Wizard Soldier creature token named Cadet. It
    // gains haste until end of turn."
    let setup = || {
        Scenario::new()
            .battlefield(P0, &[BEAR_CUB])
            .hand(P0, &[STINGERQUILL_CHARM])
            .mana(P0, ManaType::Black, 1)
            .mana(P0, ManaType::Red, 1)
            .build()
    };
    let s = setup();
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &STINGERQUILL_CHARM,
        vec![Target::Player(P1)],
        pool(),
        Some(0),
    ));
    assert_eq!(s.player(P1).life, 17);

    let s = setup();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &STINGERQUILL_CHARM,
        vec![obj(bear)],
        pool(),
        Some(1),
    ));
    assert!(s.has_keyword(bear, Keyword::FirstStrike));
    assert!(s.has_keyword(bear, Keyword::Deathtouch));

    let s = setup();
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &STINGERQUILL_CHARM,
        vec![],
        pool(),
        Some(2),
    ));
    let cadet = named(&s, P0, "Cadet");
    assert_eq!(cadet.len(), 1);
    assert!(s.has_keyword(cadet[0], Keyword::Haste));
    assert!(!s.has_keyword(bear, Keyword::Haste));
}

#[test]
fn stingerquill_voxmancer_prepares_in_upkeep_and_verses() {
    let s = Scenario::new()
        .battlefield(P0, &[STINGERQUILL_VOXMANCER_VICIOUS_VERSE])
        .library(P0, &[ISLAND; 3])
        .active_player(P1)
        .step(Step::End)
        .build();
    let s = resolve_top(&to_my_upkeep(s));
    let vox = s
        .find_on_battlefield(P0, &STINGERQUILL_VOXMANCER_VICIOUS_VERSE)
        .unwrap();
    assert!(is_prepared(&s, vox));
    let s = advance_until(&s, |s| s.turn.step == Step::PrecombatMain);
    let s = Scenario::new().mana(P0, ManaType::Black, 1).add_to(&s);
    let s = resolve_top(
        &cast_prepared(&s, P0, vox, vec![Target::Player(P1)], Payment::from_pool()).unwrap(),
    );
    assert_eq!(s.player(P1).life, 19);
}

#[test]
fn stinging_vitriol_burns_and_strips_a_nonland_card() {
    // "Stinging Vitriol deals 2 damage to target opponent. That player reveals
    // their hand. You choose a nonland card from it. They discard that card."
    let s = Scenario::new()
        .hand(P0, &[STINGING_VITRIOL])
        .hand(P1, &[LIGHTNING_BOLT, FOREST])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &STINGING_VITRIOL,
        vec![Target::Player(P1)],
        pool(),
    ));
    assert_eq!(s.player(P1).life, 18);
    let Some(Decision::EffectChoice {
        player,
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = &s.pending
    else {
        panic!("expected a choice, got {:?}", s.pending);
    };
    assert_eq!(*player, P0);
    let bolt = s.find_in_hand(P1, &LIGHTNING_BOLT).unwrap();
    assert_eq!(candidates, &vec![bolt]);
    let s = choose(&s, P0, vec![bolt]);
    assert!(s.find_in_graveyard(P1, &LIGHTNING_BOLT).is_some());
    assert!(s.find_in_hand(P1, &FOREST).is_some());
}

#[test]
fn tams_resistance_counters_grants_vigilance_and_empowers_jace_four() {
    // "Put a +1/+1 counter on up to one target creature. It gains vigilance
    // until end of turn. Empower Jace 4."
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[TAMS_RESISTANCE])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast(&s, P0, &TAMS_RESISTANCE, vec![obj(bear)], pool()));
    assert_eq!(pt(&s, bear), (Some(3), Some(3)));
    assert!(s.has_keyword(bear, Keyword::Vigilance));
    let jace = jaces(&s, P0);
    assert_eq!(loyalty(&s, jace[0]), 4);

    // No target: still empowers.
    let s = Scenario::new()
        .permanent(P0, jace_token(1))
        .hand(P0, &[TAMS_RESISTANCE])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = resolve_top(&cast(&s, P0, &TAMS_RESISTANCE, vec![], pool()));
    let jace = jaces(&s, P0);
    assert_eq!(jace.len(), 1);
    assert_eq!(loyalty(&s, jace[0]), 5);
}

#[test]
fn tenured_tethermage_trades_a_land_for_heartwoods_and_taps_artifacts_to_grow() {
    // "When this creature enters, you may sacrifice a land. If you do, create
    // two tapped Heartwood tokens. Tap two untapped artifacts you control: Put
    // two +1/+1 counters on this creature."
    let setup = || {
        Scenario::new()
            .battlefield(P0, &[FOREST])
            .hand(P0, &[TENURED_TETHERMAGE])
            .mana(P0, ManaType::Red, 1)
            .mana(P0, ManaType::Green, 1)
            .mana(P0, ManaType::Colorless, 1)
            .build()
    };
    let s = setup();
    let forest = bf(&s, P0, &FOREST);
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &TENURED_TETHERMAGE,
        vec![],
        pool(),
    )));
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    let heartwoods = named(&s, P0, "Heartwood Token");
    assert_eq!(heartwoods.len(), 2);
    assert!(heartwoods.iter().all(|h| s.object(*h).unwrap().tapped));
    // Tapped artifacts can't pay.
    let mage = bf(&s, P0, &TENURED_TETHERMAGE);
    let tap = |ids: Vec<ObjectId>| Payment {
        additional: vec![AdditionalCost::Tap(ids)],
        ..Payment::default()
    };
    assert!(activate(&s, P0, mage, 1, vec![], tap(heartwoods.clone())).is_err());

    // Declining keeps the land.
    let s = setup();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &TENURED_TETHERMAGE,
        vec![],
        pool(),
    )));
    let s = choose(&s, P0, vec![]);
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
    assert!(named(&s, P0, "Heartwood Token").is_empty());

    // Two untapped artifacts: +2 counters, even while it's summoning sick.
    let s = Scenario::new()
        .battlefield(P0, &[TENURED_TETHERMAGE])
        .permanent(P0, artifact("Relic A", "{1}"))
        .permanent(P0, artifact("Relic B", "{1}"))
        .build();
    let mage = bf(&s, P0, &TENURED_TETHERMAGE);
    let a = s.find_on_battlefield_named(P0, "Relic A").unwrap();
    let b = s.find_on_battlefield_named(P0, "Relic B").unwrap();
    let s = resolve_top(&activate(&s, P0, mage, 1, vec![], tap(vec![a, b])).unwrap());
    assert_eq!(pt(&s, mage), (Some(3), Some(3)));
    assert!(s.object(a).unwrap().tapped && s.object(b).unwrap().tapped);
}

#[test]
fn theorix_charm_modes() {
    // "Choose one — • Counter target noncreature spell unless its controller
    // pays {2}. • Target creature gets -2/-2 until end of turn. • Mill three
    // cards, then draw a card."
    let setup = || {
        Scenario::new()
            .battlefield(P1, &[BEAR_CUB])
            .hand(P0, &[THEORIX_CHARM])
            .hand(P1, &[LIGHTNING_BOLT])
            .library(P0, &[FOREST, FOREST, FOREST, ISLAND])
            .mana(P0, ManaType::Blue, 1)
            .mana(P0, ManaType::Black, 1)
            .mana(P1, ManaType::Red, 1)
            .build()
    };
    // P1 casts Bolt at P0, who responds.
    let s = Scenario::new()
        .active_player(P1)
        .hand(P0, &[THEORIX_CHARM])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P1, ManaType::Red, 1)
        .build();
    let s = cast(&s, P1, &LIGHTNING_BOLT, vec![Target::Player(P0)], pool());
    let bolt = s.stack.last().unwrap().source_object();
    let s = apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap();
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &THEORIX_CHARM,
        vec![obj(bolt)],
        pool(),
        Some(0),
    ));
    let s = pay(&s, P1, None);
    assert!(s.stack.is_empty(), "countered");
    assert_eq!(s.player(P0).life, 20);

    let s = setup();
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &THEORIX_CHARM,
        vec![obj(bear)],
        pool(),
        Some(1),
    ));
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());

    let s = setup();
    let s = resolve_top(&cast_mode(&s, P0, &THEORIX_CHARM, vec![], pool(), Some(2)));
    assert_eq!(
        s.player(P0).graveyard.len(),
        4,
        "three milled, and the charm"
    );
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
}

#[test]
fn theorix_metamage_gets_bigger_and_flies_with_threshold() {
    let s = Scenario::new()
        .battlefield(P0, &[THEORIX_METAMAGE_OMIT_VARIABLES])
        .prepared(P0, &THEORIX_METAMAGE_OMIT_VARIABLES)
        .graveyard(P0, &[FOREST; 4])
        .library(P0, &[ISLAND; 3])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let shade = s
        .find_on_battlefield(P0, &THEORIX_METAMAGE_OMIT_VARIABLES)
        .unwrap();
    assert!(!s.has_keyword(shade, Keyword::Flying));
    let s = resolve_top(&cast_prepared(&s, P0, shade, vec![], Payment::from_pool()).unwrap());
    assert!(s.has_keyword(shade, Keyword::Flying));
    assert_eq!((s.power(shade), s.toughness(shade)), (Some(3), Some(3)));
}

#[test]
fn twinned_vision_draws_two_with_flashback() {
    // "Draw a card. If this spell wasn't cast from your hand, draw two cards
    // instead. Flashback—{1}{U/R}{U/R}, Discard a card."
    let s = Scenario::new()
        .hand(P0, &[TWINNED_VISION])
        .library(P0, &[FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = resolve_top(&cast(&s, P0, &TWINNED_VISION, vec![], pool()));
    assert_eq!(s.player(P0).hand.len(), 1);

    let s = Scenario::new()
        .graveyard(P0, &[TWINNED_VISION])
        .hand(P0, &[OPT])
        .library(P0, &[FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let card = s.find_in_graveyard(P0, &TWINNED_VISION).unwrap();
    let opt = s.find_in_hand(P0, &OPT).unwrap();
    let flashback = |extra: Vec<AdditionalCost>| Payment {
        alternative: Some(AlternativeCost::Flashback),
        additional: extra,
        ..Payment::default()
    };
    assert!(
        cast_from(&s, P0, card, vec![], flashback(vec![])).is_err(),
        "the discard is part of the flashback cost"
    );
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            card,
            vec![],
            flashback(vec![AdditionalCost::Discard(opt)]),
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P0, &OPT).is_some());
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.exile.len(), 1);
}

#[test]
fn twisted_fates_destroys_and_grows_a_players_creatures() {
    // "Destroy target nonland permanent. Put a +1/+1 counter on each creature
    // target player controls."
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS])
        .battlefield(P1, &[SERRA_ANGEL, BEAR_CUB])
        .hand(P0, &[TWISTED_FATES])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let bear = bf(&s, P0, &BEAR_CUB);
    let lions = bf(&s, P0, &SAVANNAH_LIONS);
    let theirs = bf(&s, P1, &BEAR_CUB);
    let s = resolve_top(&cast(
        &s,
        P0,
        &TWISTED_FATES,
        vec![obj(angel), Target::Player(P0)],
        pool(),
    ));
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    assert_eq!(plus_counters(&s, bear), 1);
    assert_eq!(plus_counters(&s, lions), 1);
    assert_eq!(plus_counters(&s, theirs), 0);
}

#[test]
fn uldaros_theorix_casts_copies_up_to_six_total_mana_value() {
    // "Flying. When Uldaros Theorix enters, if you cast him, exile up to one
    // target nonland card of each card type from your graveyard. Copy those
    // cards. You may cast any number of spells with total mana value 6 or
    // less from among the copies without paying their mana costs."
    let s = Scenario::new()
        .hand(P0, &[ULDAROS_THEORIX])
        .graveyard(P0, &[LIGHTNING_BOLT, OPT, SERRA_ANGEL, BEAR_CUB, FOREST])
        .library(P0, &[ISLAND, ISLAND])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &ULDAROS_THEORIX, vec![], pool()));
    assert!(s.has_keyword(bf(&s, P0, &ULDAROS_THEORIX), Keyword::Flying));
    let gy = |card| s.find_in_graveyard(P0, card).unwrap();
    let (bolt, opt, angel, bear, forest) = (
        gy(&LIGHTNING_BOLT),
        gy(&OPT),
        gy(&SERRA_ANGEL),
        gy(&BEAR_CUB),
        gy(&FOREST),
    );
    let try_targets = |targets: Vec<ObjectId>| {
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: targets.into_iter().map(obj).collect(),
            },
            &ApplyFlags::NONE,
        )
    };
    assert!(try_targets(vec![bolt, opt]).is_err(), "two instants");
    assert!(try_targets(vec![angel, bear]).is_err(), "two creatures");
    assert!(try_targets(vec![forest]).is_err(), "nonland");
    let s = resolve_top(&try_targets(vec![bolt, angel]).unwrap());
    assert_eq!(s.exile.len(), 2);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::CastOneOfCopies { copies, .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected copies to cast, got {:?}", s.pending);
    };
    assert_eq!(copies.len(), 2);
    let angel_copy = copies
        .iter()
        .copied()
        .find(|c| s.object(*c).unwrap().card.oracle_id == Some(SERRA_ANGEL))
        .unwrap();
    // Cast the Angel copy (5); the Bolt (1) still fits in 6.
    let s = apply(
        &s,
        GameAction::cast(P0, angel_copy).payment(free()).build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    let Some(Decision::EffectChoice {
        choice: EffectChoice::CastOneOfCopies { copies, .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected the Bolt copy, got {:?}", s.pending);
    };
    assert_eq!(copies.len(), 1);
    let s = apply(
        &s,
        GameAction::cast(P0, copies[0])
            .targets(vec![Target::Player(P1)])
            .payment(free())
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    assert!(s.pending.is_none());
    let s = resolve_all(&s);
    assert_eq!(s.player(P1).life, 17);
    let angels: Vec<_> = named(&s, P0, "Serra Angel");
    assert_eq!(angels.len(), 1);
    assert!(s.object(angels[0]).unwrap().card.is_token, "a token copy");
    assert_eq!(s.exile.len(), 2, "the cards stay exiled");
}

#[test]
fn uldaros_theorix_total_mana_value_limits_the_copies() {
    let s = Scenario::new()
        .hand(P0, &[ULDAROS_THEORIX])
        .graveyard(P0, &[SERRA_ANGEL, LILIANA_DREADHORDE_GENERAL])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &ULDAROS_THEORIX, vec![], pool()));
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let lili = s
        .find_in_graveyard(P0, &LILIANA_DREADHORDE_GENERAL)
        .unwrap();
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(angel), obj(lili)]));
    let Some(Decision::EffectChoice {
        choice: EffectChoice::CastOneOfCopies { copies, .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected copies to cast, got {:?}", s.pending);
    };
    assert_eq!(copies.len(), 2, "each fits alone");
    let lili_copy = copies
        .iter()
        .copied()
        .find(|c| s.object(*c).unwrap().card.oracle_id == Some(LILIANA_DREADHORDE_GENERAL))
        .unwrap();
    let s = apply(
        &s,
        GameAction::cast(P0, lili_copy).payment(free()).build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    assert!(s.pending.is_none(), "the Angel (5) no longer fits");
    let s = resolve_all(&s);
    assert_eq!(named(&s, P0, "Liliana, Dreadhorde General").len(), 1);
    assert!(named(&s, P0, "Serra Angel").is_empty());

    // Declining casts nothing.
    let s = Scenario::new()
        .hand(P0, &[ULDAROS_THEORIX])
        .graveyard(P0, &[SERRA_ANGEL])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &ULDAROS_THEORIX, vec![], pool()));
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(angel)]));
    let s = option(&s, P0, 0);
    assert!(s.pending.is_none() && s.stack.is_empty());
    assert!(named(&s, P0, "Serra Angel").is_empty());
}

#[test]
fn vigorbloom_charm_modes() {
    // "Choose one — • Target permanent you control gains hexproof and
    // indestructible until end of turn. • You draw a card and gain 3 life.
    // • Put a +1/+1 counter on target creature you control. Then it fights
    // target creature an opponent controls."
    let setup = || {
        Scenario::new()
            .battlefield(P0, &[BEAR_CUB])
            .battlefield(P1, &[SAVANNAH_LIONS])
            .hand(P0, &[VIGORBLOOM_CHARM])
            .library(P0, &[FOREST])
            .mana(P0, ManaType::Green, 1)
            .mana(P0, ManaType::White, 1)
            .build()
    };
    let s = setup();
    let bear = bf(&s, P0, &BEAR_CUB);
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &VIGORBLOOM_CHARM,
        vec![obj(bear)],
        pool(),
        Some(0),
    ));
    assert!(s.has_keyword(bear, Keyword::Hexproof));
    assert!(s.has_keyword(bear, Keyword::Indestructible));

    let s = setup();
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &VIGORBLOOM_CHARM,
        vec![],
        pool(),
        Some(1),
    ));
    assert_eq!(s.player(P0).life, 23);
    assert_eq!(s.player(P0).hand.len(), 1);

    let s = setup();
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &VIGORBLOOM_CHARM,
        vec![obj(bear), obj(lions)],
        pool(),
        Some(2),
    ));
    assert!(s.find_in_graveyard(P1, &SAVANNAH_LIONS).is_some());
    assert_eq!(pt(&s, bear), (Some(3), Some(3)));
    assert_eq!(s.object(bear).unwrap().damage, 2);
}

#[test]
fn vigorbloom_vanguard_gives_countered_creatures_vigilance() {
    let s = Scenario::new()
        .battlefield(P0, &[VIGORBLOOM_VANGUARD_SEED_SUTURE, BEAR_CUB])
        .prepared(P0, &VIGORBLOOM_VANGUARD_SEED_SUTURE)
        .mana(P0, ManaType::Green, 1)
        .build();
    let troll = s
        .find_on_battlefield(P0, &VIGORBLOOM_VANGUARD_SEED_SUTURE)
        .unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(!s.has_keyword(bear, Keyword::Vigilance));
    let s = resolve_top(
        &cast_prepared(
            &s,
            P0,
            troll,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.has_keyword(bear, Keyword::Vigilance));
    assert!(!s.has_keyword(troll, Keyword::Vigilance));
}

#[test]
fn vindictive_triumph_steals_cheap_permanents_until_the_end_step() {
    // "Exile target creature or planeswalker. If that permanent's mana value
    // was 3 or less, return it to the battlefield tapped under your control.
    // Exile it at the beginning of the next end step."
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB, SERRA_ANGEL])
        .hand(P0, &[VINDICTIVE_TRIUMPH])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Black, 2)
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = resolve_top(&cast(&s, P0, &VINDICTIVE_TRIUMPH, vec![obj(bear)], pool()));
    let stolen = bf(&s, P0, &BEAR_CUB);
    assert!(s.object(stolen).unwrap().tapped);
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
    exiled(&s, &BEAR_CUB);

    // Mana value 4 or more: it stays exiled.
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[VINDICTIVE_TRIUMPH])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Black, 2)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_top(&cast(&s, P0, &VINDICTIVE_TRIUMPH, vec![obj(angel)], pool()));
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_none());
    exiled(&s, &SERRA_ANGEL);
    assert!(s.delayed_triggers.is_empty());
}

#[test]
fn warriors_blades_enters_shooting_and_equips_cheaper_per_counter() {
    // "When this Equipment enters, it deals 3 damage to any target and you
    // gain 3 life. Equipped creature gets +2/+1. Equip {3}. This ability
    // costs {1} less to activate for each +1/+1 counter on the creature it
    // targets."
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 2)
        .hand(P0, &[WARRIORS_BLADES])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &WARRIORS_BLADES, vec![], pool()));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(s.player(P0).life, 23);
    let blades = bf(&s, P0, &WARRIORS_BLADES);
    let bear = bf(&s, P0, &BEAR_CUB);
    let lions = bf(&s, P0, &SAVANNAH_LIONS);
    // One mana left over: enough for the Bear (two counters), not the Lions.
    assert_eq!(mana(&s, P0, ManaType::Colorless), 1);
    assert!(activate(&s, P0, blades, 2, vec![obj(lions)], pool()).is_err());
    let s = resolve_top(&activate(&s, P0, blades, 2, vec![obj(bear)], pool()).unwrap());
    assert_eq!(s.object(blades).unwrap().attached_to, Some(bear));
    assert_eq!(pt(&s, bear), (Some(6), Some(5)));
    assert_eq!(mana(&s, P0, ManaType::Colorless), 0);
}

#[test]
fn whiplash_wordsmith_flies_and_hastes_after_noncombat_damage_to_an_opponent() {
    let s = Scenario::new()
        .battlefield(P0, &[WHIPLASH_WORDSMITH_VICIOUS_VERSE])
        .prepared(P0, &WHIPLASH_WORDSMITH_VICIOUS_VERSE)
        .mana(P0, ManaType::Red, 1)
        .build();
    let vamp = s
        .find_on_battlefield(P0, &WHIPLASH_WORDSMITH_VICIOUS_VERSE)
        .unwrap();
    assert!(!s.has_keyword(vamp, Keyword::Flying));
    let s = resolve_top(
        &cast_prepared(&s, P0, vamp, vec![Target::Player(P1)], Payment::from_pool()).unwrap(),
    );
    assert!(s.has_keyword(vamp, Keyword::Flying));
    assert!(s.has_keyword(vamp, Keyword::Haste));
    // Only this turn.
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Upkeep);
    assert!(!s.has_keyword(vamp, Keyword::Flying));
}

#[test]
fn woodwork_prodigy_prepares_in_upkeep_and_tethers() {
    let s = Scenario::new()
        .battlefield(P0, &[WOODWORK_PRODIGY_SOUL_TETHER])
        .library(P0, &[ISLAND; 3])
        .active_player(P1)
        .step(Step::End)
        .build();
    let s = resolve_top(&to_my_upkeep(s));
    let cat = s
        .find_on_battlefield(P0, &WOODWORK_PRODIGY_SOUL_TETHER)
        .unwrap();
    let s = advance_until(&s, |s| s.turn.step == Step::PrecombatMain);
    let s = Scenario::new().mana(P0, ManaType::Green, 3).add_to(&s);
    let s = resolve_top(&cast_prepared(&s, P0, cat, vec![], Payment::from_pool()).unwrap());
    assert_eq!(named(&s, P0, "Heartwood Token").len(), 1);
    assert!(!is_prepared(&s, cat));
}

#[test]
fn edgar_gains_life_on_deaths_and_sacrifices_for_counters_and_menace() {
    // "Whenever another creature or planeswalker you control dies, you gain 1
    // life. {2}, Sacrifice another creature or planeswalker: Put a +1/+1
    // counter on Edgar. He gains menace until end of turn."
    let s = Scenario::new()
        .battlefield(
            P0,
            &[EDGAR_ANCIENT_BLOODLORD, BEAR_CUB, AJANI_CALLER_OF_THE_PRIDE],
        )
        .battlefield(P1, &[SAVANNAH_LIONS])
        .card_in_hand(P0, destroy_spell())
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let edgar = bf(&s, P0, &EDGAR_ANCIENT_BLOODLORD);
    let bear = bf(&s, P0, &BEAR_CUB);
    let ajani = bf(&s, P0, &AJANI_CALLER_OF_THE_PRIDE);
    let sac = |id| Payment {
        additional: vec![AdditionalCost::Sacrifice(id)],
        ..Payment::default()
    };
    assert!(
        activate(&s, P0, edgar, 1, vec![], sac(edgar)).is_err(),
        "another"
    );
    let s = activate(&s, P0, edgar, 1, vec![], sac(bear)).unwrap();
    let s = resolve_all(&s);
    assert_eq!(s.player(P0).life, 21, "the Bear died");
    assert_eq!(plus_counters(&s, edgar), 1);
    assert!(s.has_keyword(edgar, Keyword::Menace));
    let s = resolve_all(&activate(&s, P0, edgar, 1, vec![], sac(ajani)).unwrap());
    assert_eq!(s.player(P0).life, 22, "a planeswalker counts");
    assert_eq!(pt(&s, edgar), (Some(4), Some(5)));
    // An opponent's creature doesn't.
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let s = resolve_all(&cast_destroy(&s, P0, lions));
    assert_eq!(s.player(P0).life, 22);
}

#[test]
fn hapatra_shrinks_a_creature_per_opponent_by_greatest_mana_value() {
    // "When Hapatra enters, for each opponent, put X -1/-1 counters on up to
    // one target creature that player controls, where X is the greatest mana
    // value among cards in your graveyard."
    let s = Scenario::new()
        .players(3)
        .battlefield(P1, &[SERRA_ANGEL, BEAR_CUB])
        .battlefield(PlayerId(2), &[SERRA_ANGEL])
        .hand(P0, &[HAPATRA_THE_DESERT_FANG])
        .graveyard(P0, &[LIGHTNING_BOLT, BEAR_CUB, FOREST])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let angel1 = bf(&s, P1, &SERRA_ANGEL);
    let bear1 = bf(&s, P1, &BEAR_CUB);
    let angel2 = bf(&s, PlayerId(2), &SERRA_ANGEL);
    let s = resolve_top(&cast(&s, P0, &HAPATRA_THE_DESERT_FANG, vec![], pool()));
    let try_targets = |targets: Vec<ObjectId>| {
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: targets.into_iter().map(obj).collect(),
            },
            &ApplyFlags::NONE,
        )
    };
    assert!(
        try_targets(vec![angel1, bear1]).is_err(),
        "one per opponent"
    );
    let s = resolve_top(&try_targets(vec![angel1, angel2]).unwrap());
    let counters = |id| {
        s.object(id)
            .unwrap()
            .counter(&CounterKind::MinusOneMinusOne)
    };
    assert_eq!(counters(angel1), 2, "Bear Cub's mana value is 2");
    assert_eq!(counters(angel2), 2);
    assert_eq!(pt(&s, angel1), (Some(2), Some(2)));
    assert_eq!(counters(bear1), 0);
}

#[test]
fn karn_draws_per_color_among_other_artifacts() {
    // "Vigilance, trample. When Karn enters, draw a card for each color among
    // other artifacts you control."
    let s = Scenario::new()
        .permanent(P0, artifact("Red Relic", "{R}"))
        .permanent(P0, artifact("Second Red Relic", "{1}{R}"))
        .permanent(P0, artifact("Azorius Relic", "{W}{U}"))
        .permanent(P0, artifact("Colorless Relic", "{3}"))
        .permanent(P1, artifact("Green Relic", "{G}"))
        .hand(P0, &[KARN_GILDED_GUARDIAN])
        .library(P0, &[FOREST, FOREST, FOREST, FOREST, FOREST])
        // {2/W}{2/U}{2/B}{2/R}{2/G}: one of each color, or two for any.
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let s = resolve_top(&cast(&s, P0, &KARN_GILDED_GUARDIAN, vec![], pool()));
    assert_eq!(s.player(P0).mana_pool.units.len(), 0);
    let karn = bf(&s, P0, &KARN_GILDED_GUARDIAN);
    assert!(s.has_keyword(karn, Keyword::Vigilance));
    assert!(s.has_keyword(karn, Keyword::Trample));
    assert_eq!(s.characteristics(karn).unwrap().mana_value(), 10);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 3, "red, white and blue");
}

#[test]
fn kiora_untaps_an_attacker_after_a_loyalty_ability_and_gives_planeswalkers_a_leviathan() {
    // "Whenever you attack, if you've activated a loyalty ability this turn,
    // untap target attacking creature. It can't be blocked this turn.
    // Planeswalkers you control have "[−8]: Create an 8/8 blue Leviathan
    // creature token with hexproof.""
    let s = Scenario::new()
        .battlefield(
            P0,
            &[KIORA_OF_SALT_AND_SAND, BEAR_CUB, AJANI_CALLER_OF_THE_PRIDE],
        )
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let ajani = bf(&s, P0, &AJANI_CALLER_OF_THE_PRIDE);
    let attack_with_bear = |s: &GameState| {
        let s = advance_until(s, |s| {
            matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
        });
        attack(&s, P0, &[bear], P1)
    };
    // No loyalty ability yet: no trigger.
    let s1 = attack_with_bear(&s);
    assert!(s1.stack.is_empty() && s1.pending.is_none());
    // After Ajani's +1, the Bear untaps and can't be blocked.
    let s = resolve_top(&activate(&s, P0, ajani, 0, vec![obj(bear)], pool()).unwrap());
    let s = attack_with_bear(&s);
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(bear)]));
    assert!(!s.object(bear).unwrap().tapped);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = Scenario::new()
        .battlefield(P1, &[SAVANNAH_LIONS])
        .add_to(&s);
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    assert!(
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: lions,
                    attacker: bear
                }]
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );

    // The granted −8.
    let s = Scenario::new()
        .battlefield(P0, &[KIORA_OF_SALT_AND_SAND, LILIANA_DREADHORDE_GENERAL])
        .counters(P0, &LILIANA_DREADHORDE_GENERAL, CounterKind::Loyalty, 2)
        .build();
    let lili = bf(&s, P0, &LILIANA_DREADHORDE_GENERAL);
    let index = ability_index(&s, lili, "−8");
    let s = resolve_top(&activate(&s, P0, lili, index, vec![], pool()).unwrap());
    let leviathan = named(&s, P0, "Leviathan Token");
    assert_eq!(leviathan.len(), 1);
    assert_eq!(pt(&s, leviathan[0]), (Some(8), Some(8)));
    assert!(s.has_keyword(leviathan[0], Keyword::Hexproof));
    assert_eq!(
        s.characteristics(leviathan[0]).unwrap().colors,
        vec![Color::Blue]
    );
}

#[test]
fn mabel_counters_a_creature_that_entered_this_turn() {
    // "Whenever Mabel or another creature you control enters, put a +1/+1
    // counter on target creature that entered this turn."
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[MABEL_VALLEY_HERO, SAVANNAH_LIONS])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let old_bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast(&s, P0, &MABEL_VALLEY_HERO, vec![], pool()));
    let mabel = bf(&s, P0, &MABEL_VALLEY_HERO);
    let rejected = apply(
        &s,
        GameAction::ChooseTargets {
            player: P0,
            targets: vec![obj(old_bear)],
        },
        &ApplyFlags::NONE,
    );
    assert!(rejected.is_err(), "the Bear was already there");
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(mabel)]));
    assert_eq!(pt(&s, mabel), (Some(2), Some(3)));
    let s = resolve_top(&cast(&s, P0, &SAVANNAH_LIONS, vec![], pool()));
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(mabel)]));
    assert_eq!(plus_counters(&s, mabel), 2);
}

#[test]
fn saheeli_makes_hasty_thopters_on_noncreature_spells() {
    // "Thopters you control have haste. Whenever you cast a noncreature
    // spell, create a 1/1 colorless Thopter artifact creature token with
    // flying."
    let s = Scenario::new()
        .battlefield(P0, &[SAHEELI_JEWEL_OF_AVISHKAR])
        .hand(P0, &[LIGHTNING_BOLT, SAVANNAH_LIONS])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::White, 1)
        .build();
    let s = resolve_all(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        pool(),
    ));
    let thopters = named(&s, P0, "Thopter Token");
    assert_eq!(thopters.len(), 1);
    let t = thopters[0];
    let c = s.characteristics(t).unwrap();
    assert!(c.has_type(CardType::Artifact) && c.is_creature() && c.colors.is_empty());
    assert!(s.has_keyword(t, Keyword::Flying));
    assert!(s.has_keyword(t, Keyword::Haste));
    let s = cast(&s, P0, &SAVANNAH_LIONS, vec![], pool());
    assert_eq!(s.stack.len(), 1, "a creature spell doesn't trigger it");
}

#[test]
fn tam_discounts_planeswalkers_and_proliferates_per_planeswalker_type() {
    // "Planeswalker spells you cast cost {1} less to cast. {W}{U}{B}{R}{G},
    // {T}: Proliferate X times, where X is the number of planeswalker types
    // among planeswalkers you control."
    let s = Scenario::new()
        .battlefield(P0, &[TAM_THE_POSSIBILITY])
        .hand(P0, &[AJANI_CALLER_OF_THE_PRIDE])
        .mana(P0, ManaType::White, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &AJANI_CALLER_OF_THE_PRIDE, vec![], pool()));
    assert!(
        s.find_on_battlefield(P0, &AJANI_CALLER_OF_THE_PRIDE)
            .is_some()
    );

    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                TAM_THE_POSSIBILITY,
                AJANI_CALLER_OF_THE_PRIDE,
                LILIANA_DREADHORDE_GENERAL,
            ],
        )
        .permanent(P0, jace_token(1))
        .permanent(P0, jace_token(1))
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .build();
    let tam = bf(&s, P0, &TAM_THE_POSSIBILITY);
    let ajani = bf(&s, P0, &AJANI_CALLER_OF_THE_PRIDE);
    let mut s = resolve_top(&activate(&s, P0, tam, 1, vec![], pool()).unwrap());
    // Ajani, Liliana, Jace: three types, so three proliferates.
    for _ in 0..3 {
        let Some(Decision::EffectChoice {
            choice: EffectChoice::Proliferate { .. },
            ..
        }) = &s.pending
        else {
            panic!("expected a proliferate choice, got {:?}", s.pending);
        };
        s = choose_targets(&s, P0, vec![obj(ajani)]);
    }
    assert!(s.pending.is_none());
    assert_eq!(loyalty(&s, ajani), 7);
}

#[test]
fn vraska_soul_of_stone_makes_sculptures_with_vigilance() {
    // "Artifact creatures you control have vigilance. Whenever you cast a
    // noncreature spell, create a 1/1 colorless Sculpture Treasure artifact
    // creature token with "{T}, Sacrifice this token: Add one mana of any
    // color.""
    let s = Scenario::new()
        .battlefield(P0, &[VRASKA_SOUL_OF_STONE, BEAR_CUB])
        .hand(P0, &[LIGHTNING_BOLT])
        .library(P0, &[FOREST])
        .library(P1, &[FOREST])
        .mana(P0, ManaType::Red, 1)
        .build();
    let vraska = bf(&s, P0, &VRASKA_SOUL_OF_STONE);
    let s = resolve_all(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        pool(),
    ));
    let sculpture = named(&s, P0, "Sculpture Treasure Token");
    assert_eq!(sculpture.len(), 1);
    let t = sculpture[0];
    let c = s.characteristics(t).unwrap();
    assert!(c.has_type(CardType::Artifact) && c.is_creature());
    assert_eq!(c.subtypes, vec!["Sculpture", "Treasure"]);
    assert_eq!(pt(&s, t), (Some(1), Some(1)));
    assert!(s.has_keyword(t, Keyword::Vigilance));
    assert!(!s.has_keyword(bf(&s, P0, &BEAR_CUB), Keyword::Vigilance));
    assert!(!s.has_keyword(vraska, Keyword::Vigilance));
    // Summoning sick: a creature can't tap for mana yet; next turn it can.
    assert!(activate_for_mana(&s, P0, t, 0, pool(), ManaType::Blue).is_err());
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain && s.priority == Some(P0)
    });
    let s = activate_for_mana(&s, P0, t, 0, pool(), ManaType::Blue).unwrap();
    assert_eq!(mana(&s, P0, ManaType::Blue), 1);
    assert!(named(&s, P0, "Sculpture Treasure Token").is_empty());
}

#[test]
fn vraska_the_cutting_glare_destroys_with_six_lands_and_they_get_a_treasure() {
    // "Deathtouch. When Vraska enters, if you control six or more lands,
    // destroy target permanent an opponent controls. They create a Treasure
    // token."
    let run = |lands: usize| {
        Scenario::new()
            .battlefield(P0, &vec![FOREST; lands])
            .battlefield(P1, &[SERRA_ANGEL])
            .hand(P0, &[VRASKA_THE_CUTTING_GLARE])
            .mana(P0, ManaType::Black, 2)
            .mana(P0, ManaType::Green, 1)
            .build()
    };
    let s = run(6);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_top(&cast(&s, P0, &VRASKA_THE_CUTTING_GLARE, vec![], pool()));
    assert!(s.has_keyword(bf(&s, P0, &VRASKA_THE_CUTTING_GLARE), Keyword::Deathtouch));
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(angel)]));
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    let treasure = named(&s, P1, "Treasure Token");
    assert_eq!(treasure.len(), 1);
    assert!(named(&s, P0, "Treasure Token").is_empty());
    let s = activate_for_mana(&s, P1, treasure[0], 0, pool(), ManaType::Red);
    assert!(s.is_err(), "not P1's priority");

    // Five lands: no trigger.
    let s = run(5);
    let s = resolve_top(&cast(&s, P0, &VRASKA_THE_CUTTING_GLARE, vec![], pool()));
    assert!(s.pending.is_none() && s.stack.is_empty());
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
}

#[test]
fn keyword_behaviour_lifelink_menace_vigilance() {
    // Blessed Ghoul's lifelink, Primal Witchstalker's menace, Kwia
    // Vigorbloom's vigilance.
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BLESSED_GHOUL, PRIMAL_WITCHSTALKER, KWIA_VIGORBLOOM])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let ghoul = bf(&s, P0, &BLESSED_GHOUL);
    let stalker = bf(&s, P0, &PRIMAL_WITCHSTALKER);
    let kwia = bf(&s, P0, &KWIA_VIGORBLOOM);
    let blocker = bf(&s, P1, &BEAR_CUB);
    let s = attack(&s, P0, &[ghoul, stalker, kwia], P1);
    assert!(!s.object(kwia).unwrap().tapped, "vigilance");
    assert!(s.object(ghoul).unwrap().tapped);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let lone_block = apply(
        &s,
        GameAction::declare_blockers(
            P1,
            vec![BlockDeclaration {
                blocker,
                attacker: stalker,
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    );
    assert!(lone_block.is_err(), "menace");
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    // 1 (Ghoul) + 2 (Witchstalker) + 6 (Kwia), and 1 + 6 life from lifelink.
    assert_eq!(s.player(P1).life, 11);
    assert_eq!(s.player(P0).life, 27);
}

#[test]
fn if_you_cast_it_abilities_dont_trigger_when_put_onto_the_battlefield() {
    // Null Summoner and Uldaros Theorix returned by Ferocity of the Hunt
    // weren't cast.
    for card in [NULL_SUMMONER, ULDAROS_THEORIX] {
        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(&card))
            .attached(P0, &FEROCITY_OF_THE_HUNT, P0, &card)
            .graveyard(P0, &[LIGHTNING_BOLT])
            .hand(P1, &[LIGHTNING_BOLT])
            .card_in_hand(P0, destroy_spell())
            .build();
        let creature = bf(&s, P0, &card);
        let s = resolve_all(&cast_destroy(&s, P0, creature));
        assert!(s.find_on_battlefield(P0, &card).is_some(), "returned");
        assert!(
            s.pending.is_none() && s.stack.is_empty(),
            "no trigger for {card}"
        );
    }
}

#[test]
fn craftwork_crusher_can_make_a_cadet_and_draw() {
    let s = Scenario::new()
        .hand(P0, &[CRAFTWORK_CRUSHER])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &CRAFTWORK_CRUSHER, vec![], pool()));
    let s = option(&s, P0, 2);
    let s = option(&s, P0, 1);
    assert!(s.pending.is_none(), "no targets to choose");
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert_eq!(named(&s, P0, "Cadet").len(), 1);
}

#[test]
fn theorix_charm_counter_is_avoided_by_paying_two() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P0, &[THEORIX_CHARM])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P1, ManaType::Red, 1)
        .mana(P1, ManaType::Colorless, 2)
        .build();
    let s = cast(&s, P1, &LIGHTNING_BOLT, vec![Target::Player(P0)], pool());
    let bolt = s.stack.last().unwrap().source_object();
    let s = apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap();
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &THEORIX_CHARM,
        vec![obj(bolt)],
        pool(),
        Some(0),
    ));
    let s = pay(&s, P1, Some(Payment::from_pool()));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 17, "the Bolt resolved");
}
