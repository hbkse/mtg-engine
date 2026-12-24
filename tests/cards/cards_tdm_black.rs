//! Behaviour tests for the black Tarkir: Dragonstorm (TDM) cards: each
//! test casts, activates, triggers or attacks with the card and checks the
//! result against its oracle text.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// Hundred-Battle Veteran: +2/+4 only with three different kinds of
/// counters among your creatures; cast from the graveyard, it enters with a
/// finality counter, from the hand without one.
#[test]
fn hundred_battle_veteran() {
    let s = Scenario::new()
        .battlefield(P0, &[HUNDRED_BATTLE_VETERAN, BEAR_CUB])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 2)
        .counters(P0, &BEAR_CUB, CounterKind::shield(), 1)
        .build();
    let vet = s.find_on_battlefield(P0, &HUNDRED_BATTLE_VETERAN).unwrap();
    assert_eq!((s.power(vet), s.toughness(vet)), (Some(4), Some(2)));
    let s = Scenario::new()
        .battlefield(P0, &[HUNDRED_BATTLE_VETERAN, BEAR_CUB])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 2)
        .counters(P0, &BEAR_CUB, CounterKind::shield(), 1)
        .counters(P0, &HUNDRED_BATTLE_VETERAN, CounterKind::finality(), 1)
        .build();
    let vet = s.find_on_battlefield(P0, &HUNDRED_BATTLE_VETERAN).unwrap();
    assert_eq!((s.power(vet), s.toughness(vet)), (Some(6), Some(6)));

    // From the graveyard: a finality counter.
    let s = Scenario::new()
        .mana(P0, ManaType::Black, 4)
        .graveyard(P0, &[HUNDRED_BATTLE_VETERAN])
        .build();
    let card = s.find_in_graveyard(P0, &HUNDRED_BATTLE_VETERAN).unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    let vet = s.find_on_battlefield(P0, &HUNDRED_BATTLE_VETERAN).unwrap();
    assert_eq!(s.object(vet).unwrap().counter(&CounterKind::finality()), 1);

    // From the hand: none.
    let s = Scenario::new()
        .mana(P0, ManaType::Black, 4)
        .hand(P0, &[HUNDRED_BATTLE_VETERAN])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &HUNDRED_BATTLE_VETERAN,
        vec![],
        Payment::from_pool(),
    ));
    let vet = s.find_on_battlefield(P0, &HUNDRED_BATTLE_VETERAN).unwrap();
    assert_eq!(s.object(vet).unwrap().counter(&CounterKind::finality()), 0);
}

fn sacrificing(id: ObjectId) -> Payment {
    Payment {
        additional: vec![AdditionalCost::Sacrifice(id)],
        ..Payment::from_pool()
    }
}

/// Sidisi, Regent of the Mire: sacrificing Bear Cub (mana value 2, X = 2)
/// returns Centaur Courser (mana value 3) from the graveyard to the
/// battlefield; Hill Giant (4) isn't X plus 1.
#[test]
fn sidisi_trades_a_creature_for_one_costing_one_more() {
    let s = Scenario::new()
        .battlefield(P0, &[SIDISI_REGENT_OF_THE_MIRE, BEAR_CUB])
        .graveyard(P0, &[HILL_GIANT, CENTAUR_COURSER])
        .build();
    let sidisi = s
        .find_on_battlefield(P0, &SIDISI_REGENT_OF_THE_MIRE)
        .unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let giant = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    let courser = s.find_in_graveyard(P0, &CENTAUR_COURSER).unwrap();
    let with = |target: ObjectId, x: u32| {
        activate_x(
            &s,
            P0,
            sidisi,
            0,
            vec![Target::Object(target)],
            sacrificing(bear),
            x,
        )
    };
    assert!(with(giant, 2).is_err(), "Hill Giant isn't mana value 3");
    assert!(with(giant, 3).is_err(), "Bear Cub isn't mana value 3");
    let s = resolve_top(&with(courser, 2).unwrap());
    assert!(s.find_on_battlefield(P0, &CENTAUR_COURSER).is_some());
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert!(s.object(sidisi).unwrap().tapped);
}

/// Sidisi's ability is activated only as a sorcery.
#[test]
fn sidisi_activates_only_as_a_sorcery() {
    let s = Scenario::new()
        .battlefield(P0, &[SIDISI_REGENT_OF_THE_MIRE, BEAR_CUB])
        .graveyard(P0, &[CENTAUR_COURSER])
        .step(Step::Upkeep)
        .build();
    let sidisi = s
        .find_on_battlefield(P0, &SIDISI_REGENT_OF_THE_MIRE)
        .unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let courser = s.find_in_graveyard(P0, &CENTAUR_COURSER).unwrap();
    assert_eq!(
        activate_x(
            &s,
            P0,
            sidisi,
            0,
            vec![Target::Object(courser)],
            sacrificing(bear),
            2
        )
        .unwrap_err(),
        InvalidAction::SorceryTiming
    );
}

/// The Warrior tokens P0 controls.
fn warrior_tokens(s: &GameState) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.card.name == "Warrior Token" && o.card.is_token && o.controller == P0)
        .map(|o| o.id)
        .collect()
}

/// The white Spirit tokens P0 controls.
fn spirit_tokens(s: &GameState) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.card.name == "Spirit Token" && o.card.is_token && o.controller == P0)
        .map(|o| o.id)
        .collect()
}

/// Resolves the stack until it's empty or a decision is pending.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

// ----- Avenger of the Fallen --------------------------------------------------

/// Mobilize X, X the number of creature cards in your graveyard.
#[test]
fn avenger_of_the_fallen_mobilizes_one_warrior_per_creature_card() {
    let s = Scenario::new()
        .battlefield(P0, &[AVENGER_OF_THE_FALLEN])
        .graveyard(P0, &[BEAR_CUB, LLANOWAR_ELVES, SWAMP])
        .graveyard(P1, &[BEAR_CUB])
        .step(Step::DeclareAttackers)
        .build();
    let avenger = s.find_on_battlefield(P0, &AVENGER_OF_THE_FALLEN).unwrap();
    assert!(s.has_keyword(avenger, Keyword::Deathtouch));
    let s = settle(&attack(&s, P0, &[avenger], P1));
    let tokens = warrior_tokens(&s);
    assert_eq!(tokens.len(), 2);
    assert!(
        tokens
            .iter()
            .all(|t| s.object(*t).unwrap().attacking.is_some())
    );
}

/// With no creature card in your graveyard, mobilize 0 makes nothing.
#[test]
fn avenger_of_the_fallen_with_an_empty_graveyard_makes_nothing() {
    let s = Scenario::new()
        .battlefield(P0, &[AVENGER_OF_THE_FALLEN])
        .step(Step::DeclareAttackers)
        .build();
    let avenger = s.find_on_battlefield(P0, &AVENGER_OF_THE_FALLEN).unwrap();
    let s = settle(&attack(&s, P0, &[avenger], P1));
    assert!(warrior_tokens(&s).is_empty());
}

// ----- Rot-Curse Rakshasa -----------------------------------------------------

/// Trample and decayed: it can't block, and it's sacrificed at end of
/// combat after attacking.
#[test]
fn rot_curse_rakshasa_is_decayed() {
    let s = Scenario::new()
        .battlefield(P0, &[ROT_CURSE_RAKSHASA])
        .battlefield(P1, &[BEAR_CUB])
        .unknown_library(P1, 3)
        .step(Step::DeclareAttackers)
        .build();
    let rakshasa = s.find_on_battlefield(P0, &ROT_CURSE_RAKSHASA).unwrap();
    assert!(s.has_keyword(rakshasa, Keyword::Trample));
    assert!(s.cant_block(rakshasa));
    let s = settle(&attack(&s, P0, &[rakshasa], P1));
    let s = advance_until(&s, |s| {
        s.turn.step == Step::EndOfCombat && !s.stack.is_empty()
    });
    assert_eq!(s.player(P1).life, 15);
    let s = settle(&s);
    assert!(s.find_on_battlefield(P0, &ROT_CURSE_RAKSHASA).is_none());
}

/// Renew: exile it from your graveyard to put a decayed counter on each of
/// X target creatures, which then can't block.
#[test]
fn rot_curse_rakshasa_renews_with_decayed_counters() {
    let s = Scenario::new()
        .graveyard(P0, &[ROT_CURSE_RAKSHASA])
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP, SWAMP])
        .battlefield(P1, &[BEAR_CUB, GRIZZLY_BEARS])
        .build();
    let card = s.player(P0).graveyard[0];
    let swamps: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.name == "Swamp")
        .map(|o| o.id)
        .collect();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let grizzly = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let index = ability_index(&s, card, "Renew");
    let s = activate_x(
        &s,
        P0,
        card,
        index,
        vec![Target::Object(cub), Target::Object(grizzly)],
        Payment::tap(&swamps),
        2,
    )
    .unwrap();
    assert!(s.player(P0).graveyard.is_empty(), "exiled as a cost");
    let s = resolve_top(&s);
    for id in [cub, grizzly] {
        assert_eq!(
            s.object(id)
                .unwrap()
                .counter(&CounterKind::Named("decayed".into())),
            1
        );
        assert!(s.has_keyword(id, Keyword::Decayed));
        assert!(s.cant_block(id));
    }
}

/// X target creatures: exactly X.
#[test]
fn rot_curse_rakshasa_renew_needs_exactly_x_targets() {
    let s = Scenario::new()
        .graveyard(P0, &[ROT_CURSE_RAKSHASA])
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP, SWAMP])
        .battlefield(P1, &[BEAR_CUB, GRIZZLY_BEARS])
        .build();
    let card = s.player(P0).graveyard[0];
    let swamps: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.name == "Swamp")
        .map(|o| o.id)
        .collect();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let index = ability_index(&s, card, "Renew");
    assert!(
        activate_x(
            &s,
            P0,
            card,
            index,
            vec![Target::Object(cub)],
            Payment::tap(&swamps),
            2,
        )
        .is_err()
    );
}

// ----- Krumar Initiate --------------------------------------------------------

fn krumar_activated(x: u32) -> (GameState, ObjectId) {
    let s = Scenario::new()
        .battlefield(P0, &[KRUMAR_INITIATE, SWAMP, SWAMP, SWAMP])
        .build();
    let initiate = s.find_on_battlefield(P0, &KRUMAR_INITIATE).unwrap();
    let swamps: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.name == "Swamp")
        .map(|o| o.id)
        .take(x as usize + 1)
        .collect();
    let index = ability_index(&s, initiate, "endures X");
    let s = activate_x(&s, P0, initiate, index, vec![], Payment::tap(&swamps), x).unwrap();
    (s, initiate)
}

/// "{X}{B}, {T}, Pay X life: This creature endures X": X counters ...
#[test]
fn krumar_initiate_endures_x_with_counters() {
    let (s, initiate) = krumar_activated(2);
    assert_eq!(s.player(P0).life, 18, "paid X life");
    assert!(s.object(initiate).unwrap().tapped);
    let s = option(&resolve_top(&s), P0, 0);
    assert_eq!(s.power(initiate), Some(4));
    assert!(spirit_tokens(&s).is_empty());
}

/// ... or an X/X Spirit.
#[test]
fn krumar_initiate_endures_x_with_a_spirit() {
    let (s, initiate) = krumar_activated(2);
    let s = option(&resolve_top(&s), P0, 1);
    assert_eq!(s.power(initiate), Some(2));
    let spirits = spirit_tokens(&s);
    assert_eq!(spirits.len(), 1);
    assert_eq!(s.power(spirits[0]), Some(2));
    assert_eq!(s.toughness(spirits[0]), Some(2));
}

/// Activate only as a sorcery.
#[test]
fn krumar_initiate_activates_only_as_a_sorcery() {
    let s = Scenario::new()
        .battlefield(P0, &[KRUMAR_INITIATE, SWAMP])
        .step(Step::Upkeep)
        .build();
    let initiate = s.find_on_battlefield(P0, &KRUMAR_INITIATE).unwrap();
    let swamp = s.find_on_battlefield(P0, &SWAMP).unwrap();
    let index = ability_index(&s, initiate, "endures X");
    assert!(activate_x(&s, P0, initiate, index, vec![], Payment::tap(&[swamp]), 0).is_err());
}

// ----- Shared helpers for the cards below ---------------------------------------

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

fn counters_of(s: &GameState, id: ObjectId, kind: CounterKind) -> u32 {
    s.object(id).unwrap().counter(&kind)
}

fn test_dragon() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-tdm-black-dragon"),
        "Test Dragon",
        "{R}",
        &["Dragon"],
        2,
        2,
    )
}

fn named_on_battlefield(s: &GameState, p: PlayerId, name: &str) -> ObjectId {
    s.permanents()
        .find(|o| o.card.name == name && o.controller == p)
        .unwrap_or_else(|| panic!("no {name} for {p}"))
        .id
}

/// Whether `p` owns a card called `name` in exile.
fn exiled_named(s: &GameState, p: PlayerId, name: &str) -> bool {
    s.exile.iter().any(|id| {
        s.object(*id)
            .is_some_and(|o| o.owner == p && o.card.name == name)
    })
}

// ----- Abzan Devotee ----------------------------------------------------------

/// "{1}: Add {W}, {B}, or {G}. Activate only once each turn."
#[test]
fn abzan_devotee_adds_one_of_its_colors_once_each_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[ABZAN_DEVOTEE])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let devotee = s.find_on_battlefield(P0, &ABZAN_DEVOTEE).unwrap();
    let index = s
        .abilities_of(devotee)
        .iter()
        .position(|a| matches!(a, Ability::Activated(a) if a.mana_ability))
        .unwrap();
    let after = activate_for_mana(
        &s,
        P0,
        devotee,
        index,
        Payment::from_pool(),
        ManaType::Green,
    )
    .unwrap();
    assert_eq!(after.player(P0).mana_pool.get(ManaType::Green), 1);
    assert!(
        activate_for_mana(
            &after,
            P0,
            devotee,
            index,
            Payment::from_pool(),
            ManaType::Black
        )
        .is_err(),
        "only once each turn"
    );
    assert!(
        activate_for_mana(&s, P0, devotee, index, Payment::from_pool(), ManaType::Red).is_err(),
        "red isn't one of its colors"
    );
}

/// "{2}{B}: Return this card from your graveyard to your hand."
#[test]
fn abzan_devotee_returns_from_the_graveyard() {
    let s = Scenario::new()
        .graveyard(P0, &[ABZAN_DEVOTEE])
        .mana(P0, ManaType::Black, 3)
        .build();
    let card = s.find_in_graveyard(P0, &ABZAN_DEVOTEE).unwrap();
    let index = ability_index(&s, card, "Return this card");
    let s = resolve_top(&activate(&s, P0, card, index, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_hand(P0, &ABZAN_DEVOTEE).is_some());
    assert!(s.find_in_graveyard(P0, &ABZAN_DEVOTEE).is_none());
}

// ----- Adorned Crocodile ------------------------------------------------------

/// "When this creature dies, create a 2/2 black Zombie Druid creature token."
#[test]
fn adorned_crocodile_leaves_a_zombie_druid_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[ADORNED_CROCODILE])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let croc = s.find_on_battlefield(P0, &ADORNED_CROCODILE).unwrap();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![obj(croc)],
        Payment::from_pool(),
    );
    let s = settle(&s);
    assert!(s.find_in_graveyard(P0, &ADORNED_CROCODILE).is_some());
    let zombie = named_on_battlefield(&s, P0, "Zombie Druid Token");
    assert_eq!((s.power(zombie), s.toughness(zombie)), (Some(2), Some(2)));
}

/// "Renew — {B}, Exile this card from your graveyard: Put a +1/+1 counter on
/// target creature. Activate only as a sorcery."
#[test]
fn adorned_crocodile_renews_with_a_counter() {
    let s = Scenario::new()
        .graveyard(P0, &[ADORNED_CROCODILE])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Black, 1)
        .build();
    let card = s.find_in_graveyard(P0, &ADORNED_CROCODILE).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let index = ability_index(&s, card, "Renew");
    let s =
        resolve_top(&activate(&s, P0, card, index, vec![obj(cub)], Payment::from_pool()).unwrap());
    assert_eq!(counters_of(&s, cub, CounterKind::PlusOnePlusOne), 1);
    assert!(s.find_in_graveyard(P0, &ADORNED_CROCODILE).is_none());
}

// ----- Aggressive Negotiations --------------------------------------------------

/// The opponent's nonland card you choose is exiled (lands can't be
/// chosen), and the up-to-one creature gets a +1/+1 counter.
#[test]
fn aggressive_negotiations_exiles_a_nonland_card_and_adds_a_counter() {
    let s = Scenario::new()
        .hand(P0, &[AGGRESSIVE_NEGOTIATIONS])
        .battlefield(P0, &[BEAR_CUB])
        .hand(P1, &[FOREST, GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 3)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = cast(
        &s,
        P0,
        &AGGRESSIVE_NEGOTIATIONS,
        vec![Target::Player(P1), obj(cub)],
        Payment::from_pool(),
    );
    let s = settle(&s);
    // Only Grizzly Bears is a legal candidate (the Forest isn't).
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected a choice, got {:?}", s.pending);
    };
    assert_eq!(candidates.len(), 1);
    let s = choose(&s, P0, candidates);
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_none());
    assert!(exiled_named(&s, P1, "Grizzly Bears"));
    assert!(s.find_in_hand(P1, &FOREST).is_some());
    assert_eq!(counters_of(&s, cub, CounterKind::PlusOnePlusOne), 1);
}

/// With two nonland cards, the caster picks; the creature target is
/// optional.
#[test]
fn aggressive_negotiations_lets_you_choose_and_needs_no_creature() {
    let s = Scenario::new()
        .hand(P0, &[AGGRESSIVE_NEGOTIATIONS])
        .hand(P1, &[HILL_GIANT, GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 3)
        .build();
    let giant = s.find_in_hand(P1, &HILL_GIANT).unwrap();
    let s = cast(
        &s,
        P0,
        &AGGRESSIVE_NEGOTIATIONS,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = settle(&s);
    let s = choose(&s, P0, vec![giant]);
    assert!(s.find_in_hand(P1, &HILL_GIANT).is_none());
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
    assert!(exiled_named(&s, P1, "Hill Giant"));
}

// ----- Alchemist's Assistant ----------------------------------------------------

/// Lifelink; renew puts a lifelink counter on target creature.
#[test]
fn alchemists_assistant_renews_with_a_lifelink_counter() {
    let s = Scenario::new()
        .graveyard(P0, &[ALCHEMISTS_ASSISTANT])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Black, 2)
        .build();
    let card = s.find_in_graveyard(P0, &ALCHEMISTS_ASSISTANT).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(!s.has_keyword(cub, Keyword::Lifelink));
    let index = ability_index(&s, card, "Renew");
    let s =
        resolve_top(&activate(&s, P0, card, index, vec![obj(cub)], Payment::from_pool()).unwrap());
    assert!(s.has_keyword(cub, Keyword::Lifelink));
    assert!(s.find_in_graveyard(P0, &ALCHEMISTS_ASSISTANT).is_none());
    let live = Scenario::new()
        .battlefield(P0, &[ALCHEMISTS_ASSISTANT])
        .build();
    let live_id = live.find_on_battlefield(P0, &ALCHEMISTS_ASSISTANT).unwrap();
    assert!(live.has_keyword(live_id, Keyword::Lifelink));
}

// ----- Alesha's Legacy ----------------------------------------------------------

/// Your creature gains deathtouch and indestructible until end of turn; an
/// opponent's creature isn't a legal target.
#[test]
fn aleshas_legacy_grants_deathtouch_and_indestructible() {
    let s = Scenario::new()
        .hand(P0, &[ALESHAS_LEGACY])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 2)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &ALESHAS_LEGACY,
            vec![obj(theirs)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &ALESHAS_LEGACY,
        vec![obj(cub)],
        Payment::from_pool(),
    ));
    assert!(s.has_keyword(cub, Keyword::Deathtouch));
    assert!(s.has_keyword(cub, Keyword::Indestructible));
}

// ----- Caustic Exhale -----------------------------------------------------------

fn caustic_exhale_on_bears(
    payment: impl Fn(&GameState) -> Payment,
    spare: u32,
) -> Option<GameState> {
    let s = Scenario::new()
        .hand(P0, &[CAUSTIC_EXHALE])
        .permanent(P0, test_dragon())
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, spare)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    try_cast(&s, P0, &CAUSTIC_EXHALE, vec![obj(bears)], payment(&s)).ok()
}

/// Pay {1} as the additional cost: the creature gets -3/-3 and dies.
#[test]
fn caustic_exhale_pays_one_to_shrink_a_creature() {
    let s = resolve_top(&caustic_exhale_on_bears(|_| Payment::from_pool(), 1).unwrap());
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
}

/// Beholding a Dragon replaces the {1}; with neither, it can't be cast.
#[test]
fn caustic_exhale_beholds_a_dragon_or_needs_one_more_mana() {
    let beholding = |s: &GameState| Payment {
        additional: vec![AdditionalCost::Behold(
            s.find_on_battlefield_named(P0, "Test Dragon").unwrap(),
        )],
        ..Payment::from_pool()
    };
    let s =
        resolve_top(&caustic_exhale_on_bears(beholding, 0).expect("beholding replaces the {1}"));
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert!(
        caustic_exhale_on_bears(|_| Payment::from_pool(), 0).is_none(),
        "no behold and no spare mana"
    );
}

// ----- Corroding Dragonstorm ----------------------------------------------------

/// Entering: each opponent loses 2 life, you gain 2, surveil 2.
#[test]
fn corroding_dragonstorm_drains_two_and_surveils() {
    let s = Scenario::new()
        .hand(P0, &[CORRODING_DRAGONSTORM])
        .library(P0, &[FOREST, SWAMP, PLAINS])
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &CORRODING_DRAGONSTORM,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).life, 22);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Surveil { .. },
            ..
        })
    ));
}

/// A Dragon entering under your control returns it to your hand.
#[test]
fn corroding_dragonstorm_returns_to_hand_when_a_dragon_enters() {
    let s = Scenario::new()
        .battlefield(P0, &[CORRODING_DRAGONSTORM])
        .card_in_hand(P0, test_dragon())
        .mana(P0, ManaType::Red, 1)
        .build();
    let dragon = s.find_in_hand_named(P0, "Test Dragon").unwrap();
    let s = settle(&resolve_top(
        &cast_from(&s, P0, dragon, vec![], Payment::from_pool()).unwrap(),
    ));
    assert!(s.find_on_battlefield(P0, &CORRODING_DRAGONSTORM).is_none());
    assert!(s.find_in_hand(P0, &CORRODING_DRAGONSTORM).is_some());
}

// ----- Cruel Truths -------------------------------------------------------------

/// Surveil 2, then draw two cards; you lose 2 life.
#[test]
fn cruel_truths_surveils_draws_two_and_loses_two_life() {
    let s = Scenario::new()
        .hand(P0, &[CRUEL_TRUTHS])
        .library(P0, &[FOREST, SWAMP, PLAINS, ISLAND])
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = resolve_top(&cast(&s, P0, &CRUEL_TRUTHS, vec![], Payment::from_pool()));
    let s = keep_all(&s);
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.player(P0).life, 18);
}

// ----- Delta Bloodflies ---------------------------------------------------------

fn bloodflies_attack(with_counter: bool) -> GameState {
    let mut sc = Scenario::new()
        .battlefield(P0, &[DELTA_BLOODFLIES, BEAR_CUB])
        .step(Step::DeclareAttackers);
    if with_counter {
        sc = sc.counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1);
    }
    let s = sc.build();
    let flies = s.find_on_battlefield(P0, &DELTA_BLOODFLIES).unwrap();
    settle(&attack(&s, P0, &[flies], P1))
}

/// Attacking while you control a creature with a counter: each opponent
/// loses 1 life (and not otherwise).
#[test]
fn delta_bloodflies_drains_only_with_a_counter_on_a_creature() {
    let s = bloodflies_attack(true);
    assert_eq!(s.player(P1).life, 19);
    let s = bloodflies_attack(false);
    assert_eq!(s.player(P1).life, 20);
}

// ----- Desperate Measures -------------------------------------------------------

/// P0 casts Desperate Measures on `target` (a creature of `owner`'s).
fn desperate_measures_on(owner: PlayerId, target: OracleId) -> GameState {
    let s = Scenario::new()
        .hand(P0, &[DESPERATE_MEASURES])
        .battlefield(owner, std::slice::from_ref(&target))
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Black, 1)
        .build();
    let id = s.find_on_battlefield(owner, &target).unwrap();
    settle(&cast(
        &s,
        P0,
        &DESPERATE_MEASURES,
        vec![obj(id)],
        Payment::from_pool(),
    ))
}

/// +1/-1 kills a 1/1 you control: when it dies under your control, draw two.
#[test]
fn desperate_measures_draws_two_when_your_creature_dies() {
    let s = desperate_measures_on(P0, LLANOWAR_ELVES);
    assert!(s.find_in_graveyard(P0, &LLANOWAR_ELVES).is_some());
    assert_eq!(s.player(P0).hand.len(), 2);
}

/// A creature that survives (Bear Cub is 3/1) draws nothing, and gets the
/// pump.
#[test]
fn desperate_measures_pumps_and_draws_nothing_if_it_survives() {
    let s = desperate_measures_on(P0, BEAR_CUB);
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!((s.power(cub), s.toughness(cub)), (Some(3), Some(1)));
    assert!(s.player(P0).hand.is_empty());
}

/// It dies under an opponent's control: no cards.
#[test]
fn desperate_measures_draws_nothing_when_an_opponents_creature_dies() {
    let s = desperate_measures_on(P1, LLANOWAR_ELVES);
    assert!(s.find_in_graveyard(P1, &LLANOWAR_ELVES).is_some());
    assert!(s.player(P0).hand.is_empty());
}

/// If it survives the spell but dies later this turn under your control,
/// you still draw.
#[test]
fn desperate_measures_draws_when_it_dies_later_this_turn() {
    let s = Scenario::new()
        .hand(P0, &[DESPERATE_MEASURES, LIGHTNING_BOLT])
        .battlefield(P0, &[BEAR_CUB])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &DESPERATE_MEASURES,
        vec![obj(cub)],
        Payment::from_pool(),
    ));
    assert!(s.player(P0).hand.len() == 1, "only the Bolt is in hand");
    let s = settle(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![obj(cub)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert_eq!(s.player(P0).hand.len(), 2);
}

// ----- Dragon's Prey ------------------------------------------------------------

/// Costs {2} more if it targets a Dragon.
#[test]
fn dragons_prey_costs_two_more_against_a_dragon() {
    let build = |black: u32| {
        Scenario::new()
            .hand(P0, &[DRAGONS_PREY])
            .permanent(P1, test_dragon())
            .battlefield(P1, &[GRIZZLY_BEARS])
            .mana(P0, ManaType::Black, black)
            .build()
    };
    let s = build(3);
    let dragon = s.find_on_battlefield_named(P1, "Test Dragon").unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &DRAGONS_PREY,
            vec![obj(dragon)],
            Payment::from_pool()
        )
        .is_err()
    );
    let after = resolve_top(&cast(
        &s,
        P0,
        &DRAGONS_PREY,
        vec![obj(bears)],
        Payment::from_pool(),
    ));
    assert!(after.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    let s = build(5);
    let dragon = s.find_on_battlefield_named(P1, "Test Dragon").unwrap();
    let after = resolve_top(&cast(
        &s,
        P0,
        &DRAGONS_PREY,
        vec![obj(dragon)],
        Payment::from_pool(),
    ));
    assert!(after.find_on_battlefield_named(P1, "Test Dragon").is_none());
}

// ----- Feral Deathgorger // Dusk Sight ------------------------------------------

/// Flying, deathtouch; when it enters, exile up to two target cards from a
/// single graveyard.
#[test]
fn feral_deathgorger_exiles_two_cards_from_one_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[FERAL_DEATHGORGER_DUSK_SIGHT])
        .graveyard(P1, &[BEAR_CUB, HILL_GIANT])
        .graveyard(P0, &[FOREST])
        .mana(P0, ManaType::Black, 6)
        .build();
    let cub = s.find_in_graveyard(P1, &BEAR_CUB).unwrap();
    let giant = s.find_in_graveyard(P1, &HILL_GIANT).unwrap();
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FERAL_DEATHGORGER_DUSK_SIGHT,
        vec![],
        Payment::from_pool(),
    ));
    let dragon = s
        .find_on_battlefield(P0, &FERAL_DEATHGORGER_DUSK_SIGHT)
        .unwrap();
    assert!(s.has_keyword(dragon, Keyword::Flying));
    assert!(s.has_keyword(dragon, Keyword::Deathtouch));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![obj(cub), obj(forest)],
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "both cards must be in a single graveyard"
    );
    let s = settle(&choose_targets(&s, P0, vec![obj(cub), obj(giant)]));
    assert!(exiled_named(&s, P1, "Bear Cub"));
    assert!(exiled_named(&s, P1, "Hill Giant"));
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
}

/// "Up to two": one card is fine.
#[test]
fn feral_deathgorger_exiles_just_one_card() {
    let s = Scenario::new()
        .hand(P0, &[FERAL_DEATHGORGER_DUSK_SIGHT])
        .graveyard(P1, &[BEAR_CUB, HILL_GIANT])
        .mana(P0, ManaType::Black, 6)
        .build();
    let cub = s.find_in_graveyard(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FERAL_DEATHGORGER_DUSK_SIGHT,
        vec![],
        Payment::from_pool(),
    ));
    let s = settle(&choose_targets(&s, P0, vec![obj(cub), Target::Unchosen]));
    assert!(exiled_named(&s, P1, "Bear Cub"));
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
}

/// Dusk Sight: +1/+1 counter on up to one target creature, draw a card,
/// then it's shuffled into its owner's library.
#[test]
fn dusk_sight_adds_a_counter_draws_and_is_shuffled_away() {
    let s = Scenario::new()
        .hand(P0, &[FERAL_DEATHGORGER_DUSK_SIGHT])
        .battlefield(P0, &[BEAR_CUB])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Black, 2)
        .build();
    let card = s.find_in_hand(P0, &FERAL_DEATHGORGER_DUSK_SIGHT).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast_omen(&s, P0, card, vec![obj(cub)], Payment::from_pool()).unwrap());
    assert_eq!(counters_of(&s, cub, CounterKind::PlusOnePlusOne), 1);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert!(find_in_library(&s, P0, &FERAL_DEATHGORGER_DUSK_SIGHT).is_some());
}

// ----- Gurmag Rakshasa ----------------------------------------------------------

fn gurmag_entering() -> GameState {
    let s = Scenario::new()
        .hand(P0, &[GURMAG_RAKSHASA])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .mana(P0, ManaType::Black, 6)
        .build();
    resolve_top(&cast(
        &s,
        P0,
        &GURMAG_RAKSHASA,
        vec![],
        Payment::from_pool(),
    ))
}

/// -2/-2 on an opponent's creature and +2/+2 on one of yours.
#[test]
fn gurmag_rakshasa_shrinks_theirs_and_grows_yours() {
    let s = gurmag_entering();
    let rakshasa = s.find_on_battlefield(P0, &GURMAG_RAKSHASA).unwrap();
    assert!(s.has_keyword(rakshasa, Keyword::Menace));
    let mine = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    // The first target must be an opponent's creature, the second yours.
    for bad in [
        vec![obj(mine), obj(mine)],
        vec![obj(bears), obj(giant)],
        vec![obj(giant), obj(bears)],
    ] {
        assert!(
            apply(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: bad
                },
                &ApplyFlags::NONE
            )
            .is_err()
        );
    }
    let s = settle(&choose_targets(&s, P0, vec![obj(bears), obj(mine)]));
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert_eq!((s.power(mine), s.toughness(mine)), (Some(4), Some(4)));
    assert_eq!(s.toughness(giant), Some(3));
}

// ----- Kin-Tree Nurturer --------------------------------------------------------

fn nurturer_entering() -> GameState {
    let s = Scenario::new()
        .hand(P0, &[KIN_TREE_NURTURER])
        .mana(P0, ManaType::Black, 3)
        .build();
    settle(&resolve_top(&cast(
        &s,
        P0,
        &KIN_TREE_NURTURER,
        vec![],
        Payment::from_pool(),
    )))
}

/// Lifelink; endures 1: a +1/+1 counter on it ...
#[test]
fn kin_tree_nurturer_endures_with_a_counter() {
    let s = nurturer_entering();
    let nurturer = s.find_on_battlefield(P0, &KIN_TREE_NURTURER).unwrap();
    assert!(s.has_keyword(nurturer, Keyword::Lifelink));
    let s = option(&s, P0, 0);
    assert_eq!(
        (s.power(nurturer), s.toughness(nurturer)),
        (Some(3), Some(2))
    );
    assert!(spirit_tokens(&s).is_empty());
}

/// ... or a 1/1 white Spirit token.
#[test]
fn kin_tree_nurturer_endures_with_a_spirit() {
    let s = nurturer_entering();
    let nurturer = s.find_on_battlefield(P0, &KIN_TREE_NURTURER).unwrap();
    let s = option(&s, P0, 1);
    assert_eq!(s.power(nurturer), Some(2));
    let spirits = spirit_tokens(&s);
    assert_eq!(spirits.len(), 1);
    assert_eq!(s.power(spirits[0]), Some(1));
}

// ----- Nightblade Brigade -------------------------------------------------------

/// Deathtouch; mobilize 1 makes a tapped and attacking Warrior.
#[test]
fn nightblade_brigade_mobilizes_one_warrior() {
    let s = Scenario::new()
        .battlefield(P0, &[NIGHTBLADE_BRIGADE])
        .step(Step::DeclareAttackers)
        .build();
    let brigade = s.find_on_battlefield(P0, &NIGHTBLADE_BRIGADE).unwrap();
    assert!(s.has_keyword(brigade, Keyword::Deathtouch));
    let s = settle(&attack(&s, P0, &[brigade], P1));
    let tokens = warrior_tokens(&s);
    assert_eq!(tokens.len(), 1);
    assert!(s.object(tokens[0]).unwrap().attacking.is_some());
}

/// When it enters, surveil 1.
#[test]
fn nightblade_brigade_surveils_one_when_it_enters() {
    let s = Scenario::new()
        .hand(P0, &[NIGHTBLADE_BRIGADE])
        .library(P0, &[FOREST, SWAMP])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &NIGHTBLADE_BRIGADE,
        vec![],
        Payment::from_pool(),
    )));
    let forest = s.player(P0).library[0];
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert_eq!(s.player(P0).library.len(), 1);
}

// ----- Qarsi Revenant -----------------------------------------------------------

/// Flying, deathtouch, lifelink; renew puts one counter of each on a
/// creature.
#[test]
fn qarsi_revenant_renews_with_three_keyword_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[QARSI_REVENANT, BEAR_CUB])
        .graveyard(P0, &[QARSI_REVENANT])
        .mana(P0, ManaType::Black, 3)
        .build();
    let live = s.find_on_battlefield(P0, &QARSI_REVENANT).unwrap();
    for k in [Keyword::Flying, Keyword::Deathtouch, Keyword::Lifelink] {
        assert!(s.has_keyword(live, k));
    }
    let card = s.find_in_graveyard(P0, &QARSI_REVENANT).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    for k in [Keyword::Flying, Keyword::Deathtouch, Keyword::Lifelink] {
        assert!(!s.has_keyword(cub, k));
    }
    let index = ability_index(&s, card, "Renew");
    let s =
        resolve_top(&activate(&s, P0, card, index, vec![obj(cub)], Payment::from_pool()).unwrap());
    for k in [Keyword::Flying, Keyword::Deathtouch, Keyword::Lifelink] {
        assert!(s.has_keyword(cub, k));
    }
    assert!(s.find_in_graveyard(P0, &QARSI_REVENANT).is_none());
}

// ----- Salt Road Skirmish -------------------------------------------------------

/// Destroys the creature, then two hasty 1/1 Warriors that are sacrificed
/// at the beginning of the next end step.
#[test]
fn salt_road_skirmish_destroys_and_makes_two_temporary_warriors() {
    let s = Scenario::new()
        .hand(P0, &[SALT_ROAD_SKIRMISH])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 4)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SALT_ROAD_SKIRMISH,
        vec![obj(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    let tokens = warrior_tokens(&s);
    assert_eq!(tokens.len(), 2);
    for t in &tokens {
        assert!(s.has_keyword(*t, Keyword::Haste));
        assert!(!s.object(*t).unwrap().attacking.is_some());
    }
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = settle(&s);
    assert!(warrior_tokens(&s).is_empty(), "sacrificed at the end step");
}

// ----- Sandskitter Outrider -----------------------------------------------------

fn outrider_entering() -> GameState {
    let s = Scenario::new()
        .hand(P0, &[SANDSKITTER_OUTRIDER])
        .mana(P0, ManaType::Black, 4)
        .build();
    settle(&resolve_top(&cast(
        &s,
        P0,
        &SANDSKITTER_OUTRIDER,
        vec![],
        Payment::from_pool(),
    )))
}

/// Menace; endures 2: two +1/+1 counters on it ...
#[test]
fn sandskitter_outrider_endures_with_counters() {
    let s = outrider_entering();
    let outrider = s.find_on_battlefield(P0, &SANDSKITTER_OUTRIDER).unwrap();
    assert!(s.has_keyword(outrider, Keyword::Menace));
    let s = option(&s, P0, 0);
    assert_eq!(s.power(outrider), Some(4));
    assert!(spirit_tokens(&s).is_empty());
}

/// ... or a 2/2 white Spirit.
#[test]
fn sandskitter_outrider_endures_with_a_spirit() {
    let s = outrider_entering();
    let outrider = s.find_on_battlefield(P0, &SANDSKITTER_OUTRIDER).unwrap();
    let s = option(&s, P0, 1);
    assert_eq!(s.power(outrider), Some(2));
    let spirits = spirit_tokens(&s);
    assert_eq!(spirits.len(), 1);
    assert_eq!(
        (s.power(spirits[0]), s.toughness(spirits[0])),
        (Some(2), Some(2))
    );
}

// ----- Scavenger Regent // Exude Toxin ------------------------------------------

/// Flying; Ward—Discard a card: the opponent's Bolt is countered unless
/// they discard.
#[test]
fn scavenger_regent_has_flying_and_ward_discard() {
    let s = Scenario::new()
        .battlefield(P0, &[SCAVENGER_REGENT_EXUDE_TOXIN])
        .active_player(P1)
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .build();
    let regent = s
        .find_on_battlefield(P0, &SCAVENGER_REGENT_EXUDE_TOXIN)
        .unwrap();
    assert!(s.has_keyword(regent, Keyword::Flying));
    // No card left to discard: the ward trigger counters the Bolt.
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![obj(regent)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2, "ward triggers");
    let s = settle(&s);
    assert_eq!(
        s.object(regent).unwrap().damage,
        0,
        "Lightning Bolt was countered"
    );
}

/// With a card to discard, paying the ward lets the Bolt through.
#[test]
fn scavenger_regent_ward_can_be_paid_by_discarding() {
    let s = Scenario::new()
        .battlefield(P0, &[SCAVENGER_REGENT_EXUDE_TOXIN])
        .active_player(P1)
        .hand(P1, &[LIGHTNING_BOLT, FOREST])
        .mana(P1, ManaType::Red, 1)
        .build();
    let regent = s
        .find_on_battlefield(P0, &SCAVENGER_REGENT_EXUDE_TOXIN)
        .unwrap();
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![obj(regent)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let forest = s.find_in_hand(P1, &FOREST).unwrap();
    let s = if matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::PayCost { .. },
            ..
        })
    ) {
        pay(&s, P1, Some(Payment::from_pool()))
    } else {
        s
    };
    let s = choose(&s, P1, vec![forest]);
    assert!(s.find_in_graveyard(P1, &FOREST).is_some());
    let s = settle(&s);
    assert_eq!(s.object(regent).unwrap().damage, 3, "the Bolt resolved");
}

/// Exude Toxin: each non-Dragon creature gets -X/-X (both sides), Dragons
/// are untouched, and it's shuffled into its owner's library.
#[test]
fn exude_toxin_shrinks_each_non_dragon_creature() {
    let s = Scenario::new()
        .hand(P0, &[SCAVENGER_REGENT_EXUDE_TOXIN])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .permanent(P1, test_dragon())
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Black, 4)
        .build();
    let card = s.find_in_hand(P0, &SCAVENGER_REGENT_EXUDE_TOXIN).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let dragon = s.find_on_battlefield_named(P1, "Test Dragon").unwrap();
    let s = apply(
        &s,
        GameAction::cast(P0, card)
            .payment(Payment::from_pool())
            .omen(true)
            .x(2)
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert_eq!((s.power(giant), s.toughness(giant)), (Some(1), Some(1)));
    assert_eq!((s.power(dragon), s.toughness(dragon)), (Some(2), Some(2)));
    assert!(find_in_library(&s, P0, &SCAVENGER_REGENT_EXUDE_TOXIN).is_some());
}

// ----- The Sibsig Ceremony ------------------------------------------------------

/// Creature spells you cast cost {2} less; an opponent's don't.
#[test]
fn the_sibsig_ceremony_discounts_only_your_creature_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_SIBSIG_CEREMONY])
        .hand(P0, &[HILL_GIANT])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    // {3}{R} costs {1}{R}.
    assert!(try_cast(&s, P0, &HILL_GIANT, vec![], Payment::from_pool()).is_ok());
    let s = Scenario::new()
        .battlefield(P0, &[THE_SIBSIG_CEREMONY])
        .active_player(P1)
        .hand(P1, &[HILL_GIANT])
        .mana(P1, ManaType::Red, 1)
        .mana(P1, ManaType::Colorless, 1)
        .build();
    assert!(try_cast(&s, P1, &HILL_GIANT, vec![], Payment::from_pool()).is_err());
}

/// A creature you cast is destroyed as it enters, and you get a 2/2 Zombie
/// Druid.
#[test]
fn the_sibsig_ceremony_destroys_a_creature_you_cast_and_makes_a_zombie() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_SIBSIG_CEREMONY])
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 1)
        .build();
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &GRIZZLY_BEARS,
        vec![],
        Payment::from_pool(),
    )));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    let zombie = named_on_battlefield(&s, P0, "Zombie Druid Token");
    assert_eq!((s.power(zombie), s.toughness(zombie)), (Some(2), Some(2)));
}

/// A creature that entered without being cast (a Warrior token) is left
/// alone.
#[test]
fn the_sibsig_ceremony_ignores_creatures_that_were_not_cast() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_SIBSIG_CEREMONY])
        .hand(P0, &[SALT_ROAD_SKIRMISH])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 4)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &SALT_ROAD_SKIRMISH,
        vec![obj(bears)],
        Payment::from_pool(),
    )));
    assert_eq!(warrior_tokens(&s).len(), 2);
    assert!(s.permanents().all(|o| o.card.name != "Zombie Druid Token"));
}

// ----- Sinkhole Surveyor --------------------------------------------------------

fn surveyor_attacking() -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[SINKHOLE_SURVEYOR])
        .step(Step::DeclareAttackers)
        .build();
    let surveyor = s.find_on_battlefield(P0, &SINKHOLE_SURVEYOR).unwrap();
    assert!(s.has_keyword(surveyor, Keyword::Flying));
    settle(&attack(&s, P0, &[surveyor], P1))
}

/// Attacking: you lose 1 life and it endures 1 (a counter ...).
#[test]
fn sinkhole_surveyor_loses_life_and_endures_with_a_counter() {
    let s = surveyor_attacking();
    assert_eq!(s.player(P0).life, 19);
    let surveyor = s.find_on_battlefield(P0, &SINKHOLE_SURVEYOR).unwrap();
    let s = option(&s, P0, 0);
    assert_eq!(
        (s.power(surveyor), s.toughness(surveyor)),
        (Some(2), Some(4))
    );
}

/// ... or a 1/1 white Spirit.
#[test]
fn sinkhole_surveyor_endures_with_a_spirit() {
    let s = option(&surveyor_attacking(), P0, 1);
    assert_eq!(spirit_tokens(&s).len(), 1);
}

// ----- Strategic Betrayal -------------------------------------------------------

/// The opponent exiles a creature of their choice and their graveyard;
/// yours is untouched.
#[test]
fn strategic_betrayal_exiles_a_creature_and_the_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[STRATEGIC_BETRAYAL])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .graveyard(P1, &[FOREST, SWAMP])
        .graveyard(P0, &[PLAINS])
        .mana(P0, ManaType::Black, 2)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &STRATEGIC_BETRAYAL,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    // The opponent chooses which creature (not the caster).
    let s = choose(&s, P1, vec![giant]);
    assert!(exiled_named(&s, P1, "Hill Giant"));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.player(P1).graveyard.is_empty());
    assert!(exiled_named(&s, P1, "Forest"));
    assert!(exiled_named(&s, P1, "Swamp"));
    assert!(s.find_in_graveyard(P0, &PLAINS).is_some());
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
}

// ----- Unburied Earthcarver -----------------------------------------------------

/// {2}, Sacrifice another creature: a +1/+1 counter on this creature; it
/// can't sacrifice itself.
#[test]
fn unburied_earthcarver_sacrifices_another_creature_for_a_counter() {
    let s = Scenario::new()
        .battlefield(P0, &[UNBURIED_EARTHCARVER, BEAR_CUB])
        .mana(P0, ManaType::Black, 2)
        .build();
    let carver = s.find_on_battlefield(P0, &UNBURIED_EARTHCARVER).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let index = ability_index(&s, carver, "Sacrifice another creature");
    assert!(
        activate(&s, P0, carver, index, vec![], sacrificing(carver)).is_err(),
        "another creature"
    );
    let s = resolve_top(&activate(&s, P0, carver, index, vec![], sacrificing(cub)).unwrap());
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert_eq!(counters_of(&s, carver, CounterKind::PlusOnePlusOne), 1);
}

// ----- Unrooted Ancestor --------------------------------------------------------

/// Flash; {1}, Sacrifice another creature: gains indestructible until end
/// of turn, and it taps.
#[test]
fn unrooted_ancestor_gains_indestructible_and_taps() {
    let s = Scenario::new()
        .battlefield(P0, &[UNROOTED_ANCESTOR, BEAR_CUB])
        .mana(P0, ManaType::Black, 1)
        .build();
    let ancestor = s.find_on_battlefield(P0, &UNROOTED_ANCESTOR).unwrap();
    assert!(s.has_keyword(ancestor, Keyword::Flash));
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let index = ability_index(&s, ancestor, "Sacrifice another creature");
    assert!(!s.has_keyword(ancestor, Keyword::Indestructible));
    assert!(activate(&s, P0, ancestor, index, vec![], sacrificing(ancestor)).is_err());
    let s = resolve_top(&activate(&s, P0, ancestor, index, vec![], sacrificing(cub)).unwrap());
    assert!(s.has_keyword(ancestor, Keyword::Indestructible));
    assert!(s.object(ancestor).unwrap().tapped);
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
}

// ----- Venerated Stormsinger ----------------------------------------------------

/// Mobilize 1.
#[test]
fn venerated_stormsinger_mobilizes_one_warrior() {
    let s = Scenario::new()
        .battlefield(P0, &[VENERATED_STORMSINGER])
        .step(Step::DeclareAttackers)
        .build();
    let singer = s.find_on_battlefield(P0, &VENERATED_STORMSINGER).unwrap();
    let s = settle(&attack(&s, P0, &[singer], P1));
    assert_eq!(warrior_tokens(&s).len(), 1);
}

/// Whenever it or another creature you control dies, each opponent loses
/// 1 life and you gain 1; an opponent's creature dying does nothing.
#[test]
fn venerated_stormsinger_drains_when_your_creatures_die() {
    let s = Scenario::new()
        .battlefield(P0, &[VENERATED_STORMSINGER, BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 3)
        .build();
    let singer = s.find_on_battlefield(P0, &VENERATED_STORMSINGER).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![obj(bears)],
        Payment::from_pool(),
    ));
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 20));
    let s = settle(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![obj(cub)],
        Payment::from_pool(),
    ));
    assert_eq!((s.player(P0).life, s.player(P1).life), (21, 19));
    let s = settle(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![obj(singer)],
        Payment::from_pool(),
    ));
    assert_eq!((s.player(P0).life, s.player(P1).life), (22, 18));
}

// ----- Wail of War --------------------------------------------------------------

/// Mode 1: creatures target opponent controls get -1/-1; only the ones
/// there as it resolves, and not yours.
#[test]
fn wail_of_war_shrinks_the_opponents_creatures() {
    let s = Scenario::new()
        .hand(P0, &[WAIL_OF_WAR])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[LLANOWAR_ELVES, GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 3)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &WAIL_OF_WAR,
        vec![Target::Player(P1)],
        Payment::from_pool(),
        Some(0),
    ));
    assert!(s.find_in_graveyard(P1, &LLANOWAR_ELVES).is_some());
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(1), Some(1)));
    assert_eq!((s.power(cub), s.toughness(cub)), (Some(2), Some(2)));
}

/// Mode 2: return up to two target creature cards from your graveyard to
/// your hand (not noncreature cards, not the opponent's).
#[test]
fn wail_of_war_returns_up_to_two_creature_cards() {
    let s = Scenario::new()
        .hand(P0, &[WAIL_OF_WAR])
        .graveyard(P0, &[BEAR_CUB, HILL_GIANT, FOREST, GRIZZLY_BEARS])
        .graveyard(P1, &[LLANOWAR_ELVES])
        .mana(P0, ManaType::Black, 3)
        .build();
    let cub = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let giant = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let elves = s.find_in_graveyard(P1, &LLANOWAR_ELVES).unwrap();
    for bad in [forest, elves] {
        assert!(
            try_cast_mode(&s, vec![obj(bad)]).is_err(),
            "must be a creature card in your graveyard"
        );
    }
    assert!(try_cast_mode(&s, vec![obj(cub), obj(giant), obj(forest)]).is_err());
    let s = resolve_top(&try_cast_mode(&s, vec![obj(cub), obj(giant)]).unwrap());
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_hand(P0, &HILL_GIANT).is_some());
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

fn try_cast_mode(s: &GameState, targets: Vec<Target>) -> Result<GameState, InvalidAction> {
    let card = s.find_in_hand(P0, &WAIL_OF_WAR).unwrap();
    apply(
        s,
        GameAction::cast(P0, card)
            .targets(targets)
            .payment(Payment::from_pool())
            .mode(1)
            .build(),
        &ApplyFlags::NONE,
    )
}

// ----- Worthy Cost --------------------------------------------------------------

/// Sacrifice a creature as you cast it: exile target creature or
/// planeswalker.
#[test]
fn worthy_cost_sacrifices_a_creature_to_exile_one() {
    let s = Scenario::new()
        .hand(P0, &[WORTHY_COST])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Black, 1)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    assert!(
        try_cast(&s, P0, &WORTHY_COST, vec![obj(giant)], Payment::from_pool()).is_err(),
        "the sacrifice is a cost"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &WORTHY_COST,
        vec![obj(giant)],
        sacrificing(cub),
    ));
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert!(exiled_named(&s, P1, "Hill Giant"));
}

// ----- Yathan Tombguard ---------------------------------------------------------

fn tombguard_attack(counter_on: OracleId) -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[YATHAN_TOMBGUARD, BEAR_CUB])
        .counters(P0, &counter_on, CounterKind::PlusOnePlusOne, 1)
        .unknown_library(P0, 5)
        .step(Step::DeclareAttackers)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let tombguard = s.find_on_battlefield(P0, &YATHAN_TOMBGUARD).unwrap();
    assert!(s.has_keyword(tombguard, Keyword::Menace));
    let s = attack(&s, P0, &[cub], P1);
    advance_until(&s, |s| s.turn.step == Step::End)
}

/// A creature with a counter on it connecting draws a card and costs 1 life.
#[test]
fn yathan_tombguard_draws_when_a_creature_with_a_counter_connects() {
    let s = settle(&tombguard_attack(BEAR_CUB));
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P0).life, 19);
}

/// A creature without a counter doesn't count.
#[test]
fn yathan_tombguard_ignores_creatures_without_counters() {
    let s = settle(&tombguard_attack(YATHAN_TOMBGUARD));
    assert!(s.player(P0).hand.is_empty());
    assert_eq!(s.player(P0).life, 20);
}
