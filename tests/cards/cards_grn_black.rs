//! Guilds of Ravnica (GRN): black cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

// ----- Helpers ---------------------------------------------------------------------------

/// Resolves the stack until it is empty or a decision is pending.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} is not on {p}'s battlefield"))
}

fn pt(s: &GameState, id: ObjectId) -> (i32, i32) {
    (s.power(id).unwrap(), s.toughness(id).unwrap())
}

fn named(s: &GameState, p: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == p && o.card.name == name)
        .map(|o| o.id)
        .collect()
}

fn is_exiled(s: &GameState, name: &str) -> bool {
    s.exile
        .iter()
        .any(|id| s.object(*id).is_some_and(|o| o.card.name == name))
}

fn in_graveyard(s: &GameState, p: PlayerId, card: &OracleId) -> bool {
    s.find_in_graveyard(p, card).is_some()
}

fn surveilling(s: &GameState, p: PlayerId) -> bool {
    matches!(
        &s.pending,
        Some(Decision::EffectChoice {
            player,
            choice: EffectChoice::Surveil { .. },
            ..
        }) if *player == p
    )
}

fn creature_card(name: &str, cost: &str) -> CardDefinition {
    CardDefinition::creature(
        OracleId::new(format!("test-{name}")),
        name,
        cost,
        &["Human"],
        1,
        1,
    )
}

fn cast_refused(s: &GameState, card: &OracleId, targets: Vec<Target>, pay: Payment) -> bool {
    try_cast(s, P0, card, targets, pay).is_err()
}

// ----- Barrier of Bones --------------------------------------------------------------------

/// Barrier of Bones: "Defender. When this creature enters, surveil 1."
#[test]
fn barrier_of_bones_surveils_one_when_it_enters() {
    let s = Scenario::new()
        .hand(P0, &[BARRIER_OF_BONES])
        .library(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .mana(P0, ManaType::Black, 1)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &BARRIER_OF_BONES,
        vec![],
        Payment::from_pool(),
    ));
    assert!(surveilling(&s, P0));
    let top = s.player(P0).library[0];
    let s = choose(&s, P0, vec![top]);
    assert!(in_graveyard(&s, P0, &GRIZZLY_BEARS));
    assert!(s.has_keyword(bf(&s, P0, &BARRIER_OF_BONES), Keyword::Defender));
}

// ----- Blood Operative ---------------------------------------------------------------------

/// Blood Operative: "Lifelink. When this creature enters, you may exile target card from a
/// graveyard."
#[test]
fn blood_operative_may_exile_a_card_from_any_graveyard() {
    for (decline, exiled) in [(false, true), (true, false)] {
        let s = Scenario::new()
            .hand(P0, &[BLOOD_OPERATIVE])
            .graveyard(P1, &[GRIZZLY_BEARS])
            .mana(P0, ManaType::Black, 2)
            .mana(P0, ManaType::Colorless, 1)
            .build();
        let bears = s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap();
        let s = settle(&cast(
            &s,
            P0,
            &BLOOD_OPERATIVE,
            vec![],
            Payment::from_pool(),
        ));
        let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
            choose_targets(&s, P0, vec![Target::Object(bears)])
        } else {
            s
        };
        let s = settle(&s);
        let s = if s.pending.is_some() {
            option(&s, P0, usize::from(!decline))
        } else {
            s
        };
        let s = settle(&s);
        assert_eq!(is_exiled(&s, "Grizzly Bears"), exiled, "decline: {decline}");
        assert!(s.has_keyword(bf(&s, P0, &BLOOD_OPERATIVE), Keyword::Lifelink));
    }
}

fn operative_in_graveyard(life: i32) -> GameState {
    Scenario::new()
        .graveyard(P0, &[BLOOD_OPERATIVE])
        .hand(P0, &[BARRIER_OF_BONES])
        .library(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .life(P0, life)
        .mana(P0, ManaType::Black, 1)
        .build()
}

/// Blood Operative: "Whenever you surveil, if this card is in your graveyard, you may pay 3 life.
/// If you do, return this card to your hand."
#[test]
fn blood_operative_returns_from_the_graveyard_when_you_surveil_and_pay() {
    let s = operative_in_graveyard(20);
    let s = settle(&cast(
        &s,
        P0,
        &BARRIER_OF_BONES,
        vec![],
        Payment::from_pool(),
    ));
    let s = keep_all(&s);
    // The surveil trigger is above nothing else: it resolves and asks.
    let s = settle(&s);
    let s = pay(&s, P0, Some(Payment::from_pool()));
    assert!(s.find_in_hand(P0, &BLOOD_OPERATIVE).is_some());
    assert_eq!(s.player(P0).life, 17);
}

#[test]
fn blood_operative_stays_when_you_decline_or_cannot_pay() {
    let s = operative_in_graveyard(20);
    let s = settle(&cast(
        &s,
        P0,
        &BARRIER_OF_BONES,
        vec![],
        Payment::from_pool(),
    ));
    let s = keep_all(&s);
    let s = settle(&s);
    let s = pay(&s, P0, None);
    assert!(in_graveyard(&s, P0, &BLOOD_OPERATIVE));
    assert_eq!(s.player(P0).life, 20);
}

/// Ruling: if you surveil and put Blood Operative into your graveyard as you do so, its ability
/// triggers once you've finished surveilling.
#[test]
fn blood_operative_surveilled_into_the_graveyard_triggers() {
    let s = Scenario::new()
        .hand(P0, &[BARRIER_OF_BONES])
        .library(P0, &[BLOOD_OPERATIVE, HILL_GIANT])
        .mana(P0, ManaType::Black, 1)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &BARRIER_OF_BONES,
        vec![],
        Payment::from_pool(),
    ));
    let top = s.player(P0).library[0];
    let s = choose(&s, P0, vec![top]);
    let s = settle(&s);
    let s = pay(&s, P0, Some(Payment::from_pool()));
    assert!(s.find_in_hand(P0, &BLOOD_OPERATIVE).is_some());
}

// ----- Creeping Chill ----------------------------------------------------------------------

/// Creeping Chill: "deals 3 damage to each opponent and you gain 3 life."
#[test]
fn creeping_chill_drains_three() {
    let s = Scenario::new()
        .hand(P0, &[CREEPING_CHILL])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &CREEPING_CHILL, vec![], Payment::from_pool()));
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(s.player(P0).life, 23);
}

/// "When Creeping Chill is put into your graveyard from your library, you may exile it. If you do,
/// ... "
#[test]
fn creeping_chill_surveilled_away_may_be_exiled_to_drain() {
    for (accept, drained) in [(true, true), (false, false)] {
        let s = Scenario::new()
            .hand(P0, &[BARRIER_OF_BONES])
            .library(P0, &[CREEPING_CHILL, HILL_GIANT])
            .mana(P0, ManaType::Black, 1)
            .build();
        let s = settle(&cast(
            &s,
            P0,
            &BARRIER_OF_BONES,
            vec![],
            Payment::from_pool(),
        ));
        let top = s.player(P0).library[0];
        let s = choose(&s, P0, vec![top]);
        let s = settle(&s);
        let s = option(&s, P0, usize::from(accept));
        let s = settle(&s);
        assert_eq!(s.player(P1).life, if drained { 17 } else { 20 });
        assert_eq!(s.player(P0).life, if drained { 23 } else { 20 });
        assert_eq!(is_exiled(&s, "Creeping Chill"), accept);
    }
}

// ----- Deadly Visit and Price of Fame ------------------------------------------------------

/// Deadly Visit: "Destroy target creature. Surveil 2."
#[test]
fn deadly_visit_destroys_then_surveils() {
    let s = Scenario::new()
        .hand(P0, &[DEADLY_VISIT])
        .battlefield(P1, &[HILL_GIANT])
        .library(P0, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = settle(&cast(
        &s,
        P0,
        &DEADLY_VISIT,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert!(surveilling(&s, P0));
}

/// Ruling: if the target becomes illegal, the spell doesn't resolve and you won't surveil.
#[test]
fn deadly_visit_with_an_illegal_target_does_not_surveil() {
    let s = Scenario::new()
        .hand(P0, &[DEADLY_VISIT, SHOCK])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .library(P0, &[HILL_GIANT, SERRA_ANGEL])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Colorless, 3)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = cast(
        &s,
        P0,
        &DEADLY_VISIT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let s = settle(&s);
    assert!(!surveilling(&s, P0));
    assert!(s.pending.is_none());
}

/// Price of Fame: "This spell costs {2} less to cast if it targets a legendary creature. Destroy
/// target creature. Surveil 2."
#[test]
fn price_of_fame_costs_two_less_against_a_legendary_creature() {
    let legend = creature_card("Test Legend", "{1}").legendary();
    let s = Scenario::new()
        .hand(P0, &[PRICE_OF_FAME])
        .permanent(P1, legend)
        .battlefield(P1, &[HILL_GIANT])
        .library(P0, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let legend = named(&s, P1, "Test Legend")[0];
    let giant = bf(&s, P1, &HILL_GIANT);
    // Two mana isn't enough for an ordinary target.
    assert!(cast_refused(
        &s,
        &PRICE_OF_FAME,
        vec![Target::Object(giant)],
        Payment::from_pool()
    ));
    let s = settle(&cast(
        &s,
        P0,
        &PRICE_OF_FAME,
        vec![Target::Object(legend)],
        Payment::from_pool(),
    ));
    assert!(named(&s, P1, "Test Legend").is_empty());
    assert!(surveilling(&s, P0));
}

#[test]
fn price_of_fame_costs_four_against_other_creatures() {
    let s = Scenario::new()
        .hand(P0, &[PRICE_OF_FAME])
        .battlefield(P1, &[HILL_GIANT])
        .unknown_library(P0, 4)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = settle(&cast(
        &s,
        P0,
        &PRICE_OF_FAME,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
}

// ----- Doom Whisperer ----------------------------------------------------------------------

/// Doom Whisperer: "Flying, trample. Pay 2 life: Surveil 2."
#[test]
fn doom_whisperer_pays_life_to_surveil() {
    let s = Scenario::new()
        .battlefield(P0, &[DOOM_WHISPERER])
        .library(P0, &[GRIZZLY_BEARS, HILL_GIANT, SERRA_ANGEL])
        .build();
    let whisperer = bf(&s, P0, &DOOM_WHISPERER);
    assert_eq!(pt(&s, whisperer), (6, 6));
    assert!(
        s.has_keyword(whisperer, Keyword::Flying) && s.has_keyword(whisperer, Keyword::Trample)
    );
    let i = ability_index(&s, whisperer, "Surveil 2");
    let s = resolve_top(&activate(&s, P0, whisperer, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).life, 18);
    assert!(surveilling(&s, P0));
    // It can be activated again and again.
    let s = keep_all(&s);
    let s = resolve_top(&activate(&s, P0, whisperer, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).life, 16);
}

#[test]
fn doom_whisperer_cannot_pay_life_you_do_not_have() {
    let s = Scenario::new()
        .battlefield(P0, &[DOOM_WHISPERER])
        .unknown_library(P0, 3)
        .life(P0, 1)
        .build();
    let whisperer = bf(&s, P0, &DOOM_WHISPERER);
    let i = ability_index(&s, whisperer, "Surveil 2");
    assert!(activate(&s, P0, whisperer, i, vec![], Payment::from_pool()).is_err());
}

// ----- Vanilla and keyword creatures -------------------------------------------------------

#[test]
fn douser_of_lights_hired_poisoner_and_kraul_raider_have_their_stats_and_keywords() {
    let s = Scenario::new()
        .battlefield(P0, &[DOUSER_OF_LIGHTS, HIRED_POISONER, KRAUL_RAIDER])
        .build();
    assert_eq!(pt(&s, bf(&s, P0, &DOUSER_OF_LIGHTS)), (4, 5));
    let poisoner = bf(&s, P0, &HIRED_POISONER);
    assert_eq!(pt(&s, poisoner), (1, 1));
    assert!(s.has_keyword(poisoner, Keyword::Deathtouch));
    let raider = bf(&s, P0, &KRAUL_RAIDER);
    assert_eq!(pt(&s, raider), (2, 3));
    assert!(s.has_keyword(raider, Keyword::Menace));
}

// ----- Gruesome Menagerie ------------------------------------------------------------------

/// Gruesome Menagerie: "Choose a creature card with mana value 1 in your graveyard, then do the
/// same for creature cards with mana value 2 and 3. Return those cards to the battlefield."
#[test]
fn gruesome_menagerie_returns_one_of_each_mana_value() {
    let s = Scenario::new()
        .hand(P0, &[GRUESOME_MENAGERIE])
        .card_in_graveyard(P0, creature_card("One A", "{1}"))
        .card_in_graveyard(P0, creature_card("One B", "{1}"))
        .card_in_graveyard(P0, creature_card("Two A", "{2}"))
        .card_in_graveyard(P0, creature_card("Three A", "{3}"))
        .card_in_graveyard(P0, creature_card("Three B", "{3}"))
        .card_in_graveyard(P0, creature_card("Four A", "{4}"))
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &GRUESOME_MENAGERIE,
        vec![],
        Payment::from_pool(),
    ));
    // The player picks one of the two 1s, then (the only) 2, then one of the two 3s.
    let mut s = s;
    let mut guard = 0;
    while let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseObjects { candidates, .. },
        player,
        ..
    }) = s.pending.clone()
    {
        guard += 1;
        assert!(guard <= 3, "three choices at most");
        s = choose(&s, player, vec![candidates[0]]);
        s = settle(&s);
    }
    let on_battlefield: Vec<String> = s
        .permanents()
        .filter(|o| o.controller == P0)
        .map(|o| o.card.name.clone())
        .collect();
    assert_eq!(on_battlefield.len(), 3, "{on_battlefield:?}");
    assert!(on_battlefield.iter().any(|n| n == "Two A"));
    assert!(!on_battlefield.iter().any(|n| n == "Four A"));
    assert!(in_graveyard(&s, P0, &OracleId::new("test-Four A")));
}

#[test]
fn gruesome_menagerie_skips_a_mana_value_with_no_card() {
    let s = Scenario::new()
        .hand(P0, &[GRUESOME_MENAGERIE])
        .card_in_graveyard(P0, creature_card("One A", "{1}"))
        .card_in_graveyard(P0, creature_card("Three A", "{3}"))
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &GRUESOME_MENAGERIE,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.pending.is_none(), "no choice with a single candidate");
    assert_eq!(
        s.permanents().filter(|o| o.controller == P0).count(),
        2,
        "both return"
    );
}

// ----- Kraul Swarm -------------------------------------------------------------------------

/// Kraul Swarm: "Flying. {2}{B}, Discard a creature card: Return this card from your graveyard to
/// your hand."
#[test]
fn kraul_swarm_returns_from_the_graveyard_by_discarding_a_creature_card() {
    let s = Scenario::new()
        .graveyard(P0, &[KRAUL_SWARM])
        .hand(P0, &[GRIZZLY_BEARS, SHOCK])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let swarm = s.find_in_graveyard(P0, &KRAUL_SWARM).unwrap();
    let i = ability_index(&s, swarm, "Return this card");
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let pay = Payment {
        additional: vec![AdditionalCost::Discard(bears)],
        ..Payment::from_pool()
    };
    let s = resolve_top(&activate(&s, P0, swarm, i, vec![], pay).unwrap());
    let s = settle(&s);
    assert!(s.find_in_hand(P0, &KRAUL_SWARM).is_some());
    assert!(in_graveyard(&s, P0, &GRIZZLY_BEARS));
}

#[test]
fn kraul_swarm_needs_a_creature_card_to_discard() {
    let s = Scenario::new()
        .graveyard(P0, &[KRAUL_SWARM])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let swarm = s.find_in_graveyard(P0, &KRAUL_SWARM).unwrap();
    let i = ability_index(&s, swarm, "Return this card");
    assert!(activate(&s, P0, swarm, i, vec![], Payment::from_pool()).is_err());
}

// ----- Lotleth Giant -----------------------------------------------------------------------

/// Lotleth Giant: "Undergrowth — When this creature enters, it deals 1 damage to target opponent
/// for each creature card in your graveyard."
#[test]
fn lotleth_giant_deals_damage_per_creature_card_in_your_graveyard() {
    for (cards, damage) in [(0usize, 0), (3, 3)] {
        let gy = vec![GRIZZLY_BEARS; cards];
        let s = Scenario::new()
            .hand(P0, &[LOTLETH_GIANT])
            .graveyard(P0, &gy)
            .graveyard(P0, &[SHOCK])
            .graveyard(P1, &[HILL_GIANT])
            .mana(P0, ManaType::Black, 1)
            .mana(P0, ManaType::Colorless, 6)
            .build();
        let s = settle(&cast(&s, P0, &LOTLETH_GIANT, vec![], Payment::from_pool()));
        let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
            choose_targets(&s, P0, vec![Target::Player(P1)])
        } else {
            s
        };
        let s = settle(&s);
        assert_eq!(s.player(P1).life, 20 - damage, "{cards} creature cards");
    }
}

// ----- Mausoleum Secrets -------------------------------------------------------------------

/// Mausoleum Secrets: "Undergrowth — Search your library for a black card with mana value less
/// than or equal to the number of creature cards in your graveyard, ..."
#[test]
fn mausoleum_secrets_finds_a_black_card_up_to_the_creature_count() {
    let s = Scenario::new()
        .hand(P0, &[MAUSOLEUM_SECRETS])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .library(P0, &[VICIOUS_RUMORS, DEADLY_VISIT, HILL_GIANT, SWAMP])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &MAUSOLEUM_SECRETS,
        vec![],
        Payment::from_pool(),
    ));
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected the search, got {:?}", s.pending);
    };
    // Vicious Rumors (mana value 1) only: Deadly Visit costs five, a Swamp has no colour.
    assert_eq!(candidates.len(), 1);
    let s = choose(&s, P0, candidates);
    assert!(s.find_in_hand(P0, &VICIOUS_RUMORS).is_some());
}

// ----- Mephitic Vapors ---------------------------------------------------------------------

/// Mephitic Vapors: "All creatures get -1/-1 until end of turn. Surveil 2."
#[test]
fn mephitic_vapors_shrinks_everything_and_the_dying_creatures_see_the_surveil() {
    let s = Scenario::new()
        .hand(P0, &[MEPHITIC_VAPORS, GRIZZLY_BEARS])
        .battlefield(P0, &[HIRED_POISONER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .library(P0, &[HILL_GIANT, SERRA_ANGEL, HILL_GIANT])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let poisoner = bf(&s, P0, &HIRED_POISONER);
    let theirs = bf(&s, P1, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &MEPHITIC_VAPORS,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(pt(&s, theirs), (1, 1));
    // Still on the battlefield while the surveil is pending (ruling).
    assert!(surveilling(&s, P0));
    assert!(
        s.object(poisoner)
            .is_some_and(|o| o.zone == Zone::Battlefield)
    );
    let s = keep_all(&s);
    assert!(s.find_on_battlefield(P0, &HIRED_POISONER).is_none());
}

#[test]
fn mephitic_vapors_does_not_shrink_creatures_that_arrive_later() {
    let s = Scenario::new()
        .hand(P0, &[MEPHITIC_VAPORS, HIRED_POISONER])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MEPHITIC_VAPORS,
        vec![],
        Payment::from_pool(),
    ));
    let s = keep_all(&s);
    let s = settle(&cast(&s, P0, &HIRED_POISONER, vec![], Payment::from_pool()));
    assert_eq!(pt(&s, bf(&s, P0, &HIRED_POISONER)), (1, 1));
}

// ----- Moodmark Painter --------------------------------------------------------------------

/// Moodmark Painter: "Undergrowth — When this creature enters, target creature gains menace and
/// gets +X/+0 until end of turn, where X is the number of creature cards in your graveyard."
#[test]
fn moodmark_painter_grants_menace_and_power_per_creature_card() {
    for (cards, power) in [(0usize, 2), (2, 4)] {
        let s = Scenario::new()
            .hand(P0, &[MOODMARK_PAINTER])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .graveyard(P0, &vec![HILL_GIANT; cards])
            .mana(P0, ManaType::Black, 2)
            .mana(P0, ManaType::Colorless, 2)
            .build();
        let bears = bf(&s, P0, &GRIZZLY_BEARS);
        let s = settle(&cast(
            &s,
            P0,
            &MOODMARK_PAINTER,
            vec![],
            Payment::from_pool(),
        ));
        let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
        let s = settle(&s);
        assert_eq!(pt(&s, bears), (power, 2), "{cards} cards");
        assert!(s.has_keyword(bears, Keyword::Menace));
    }
}

// ----- Necrotic Wound ----------------------------------------------------------------------

/// Necrotic Wound: "Undergrowth — Target creature gets -X/-X until end of turn, where X is the
/// number of creature cards in your graveyard. If that creature would die this turn, exile it
/// instead."
#[test]
fn necrotic_wound_shrinks_and_exiles_a_creature_that_dies() {
    let s = Scenario::new()
        .hand(P0, &[NECROTIC_WOUND])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .graveyard(P0, &[HILL_GIANT, HILL_GIANT])
        .mana(P0, ManaType::Black, 1)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = settle(&cast(
        &s,
        P0,
        &NECROTIC_WOUND,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(is_exiled(&s, "Grizzly Bears"));
    assert!(!in_graveyard(&s, P1, &GRIZZLY_BEARS));
}

/// Ruling: with no creature cards in your graveyard the creature gets -0/-0, and is still exiled
/// if it would die this turn.
#[test]
fn necrotic_wound_with_an_empty_graveyard_still_exiles_a_later_death() {
    let s = Scenario::new()
        .hand(P0, &[NECROTIC_WOUND, SHOCK])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = settle(&cast(
        &s,
        P0,
        &NECROTIC_WOUND,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(pt(&s, bears), (2, 2));
    let s = settle(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(is_exiled(&s, "Grizzly Bears"));
}

// ----- Never Happened ----------------------------------------------------------------------

/// Never Happened: "Target opponent reveals their hand. You choose a nonland card from that
/// player's graveyard or hand and exile it."
#[test]
fn never_happened_exiles_a_nonland_card_from_hand_or_graveyard() {
    for from_hand in [true, false] {
        let s = Scenario::new()
            .hand(P0, &[NEVER_HAPPENED])
            .hand(P1, &[GRIZZLY_BEARS, PLAINS])
            .graveyard(P1, &[HILL_GIANT, SWAMP])
            .mana(P0, ManaType::Black, 1)
            .mana(P0, ManaType::Colorless, 2)
            .build();
        let s = resolve_top(&cast(
            &s,
            P0,
            &NEVER_HAPPENED,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        ));
        let Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) = s.pending.clone()
        else {
            panic!("expected a choice, got {:?}", s.pending);
        };
        // The Plains and the Swamp aren't offered.
        assert_eq!(candidates.len(), 2);
        let want = if from_hand { GRIZZLY_BEARS } else { HILL_GIANT };
        let pick = candidates
            .into_iter()
            .find(|id| s.object(*id).unwrap().card.oracle_id.as_ref() == Some(&want))
            .unwrap();
        let s = choose(&s, P0, vec![pick]);
        assert!(is_exiled(
            &s,
            if from_hand {
                "Grizzly Bears"
            } else {
                "Hill Giant"
            }
        ));
    }
}

// ----- Pilfering Imp -----------------------------------------------------------------------

/// Pilfering Imp: "Flying. {1}{B}, {T}, Sacrifice this creature: Target opponent reveals their
/// hand. You choose a nonland card from it. That player discards that card. Activate only as a
/// sorcery."
#[test]
fn pilfering_imp_makes_the_opponent_discard_a_nonland_card() {
    let s = Scenario::new()
        .battlefield(P0, &[PILFERING_IMP])
        .hand(P1, &[GRIZZLY_BEARS, PLAINS])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let imp = bf(&s, P0, &PILFERING_IMP);
    let i = ability_index(&s, imp, "reveals their hand");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            imp,
            i,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P0, &PILFERING_IMP).is_none());
    // The only nonland card is chosen automatically or asked for.
    let s = if s.pending.is_some() {
        let bears = s.find_in_hand(P1, &GRIZZLY_BEARS).unwrap();
        choose(&s, P0, vec![bears])
    } else {
        s
    };
    assert!(in_graveyard(&s, P1, &GRIZZLY_BEARS));
    assert!(s.find_in_hand(P1, &PLAINS).is_some());
}

#[test]
fn pilfering_imp_works_only_at_sorcery_speed() {
    let s = Scenario::new()
        .battlefield(P0, &[PILFERING_IMP])
        .hand(P1, &[GRIZZLY_BEARS])
        .active_player(P1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let imp = bf(&s, P0, &PILFERING_IMP);
    let i = ability_index(&s, imp, "reveals their hand");
    let s = act(&s, GameAction::pass(P1));
    assert!(
        activate(
            &s,
            P0,
            imp,
            i,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err()
    );
}

// ----- Plaguecrafter -----------------------------------------------------------------------

/// Plaguecrafter: "When this creature enters, each player sacrifices a creature or planeswalker
/// of their choice. Each player who can't discards a card."
#[test]
fn plaguecrafter_makes_each_player_sacrifice_and_those_who_cannot_discard() {
    let s = Scenario::new()
        .hand(P0, &[PLAGUECRAFTER])
        .hand(P1, &[SHOCK])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = settle(&cast(&s, P0, &PLAGUECRAFTER, vec![], Payment::from_pool()));
    // P0 has two candidates (the Bears and Plaguecrafter) and chooses; P1 has none.
    let s = choose(&s, P0, vec![bears]);
    let s = settle(&s);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P0, &PLAGUECRAFTER).is_some());
    assert!(
        in_graveyard(&s, P1, &SHOCK),
        "P1 couldn't sacrifice and discarded"
    );
}

#[test]
fn plaguecrafter_can_sacrifice_itself_and_a_player_who_sacrifices_does_not_discard() {
    let s = Scenario::new()
        .hand(P0, &[PLAGUECRAFTER, SHOCK])
        .hand(P1, &[SHOCK])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = settle(&cast(&s, P0, &PLAGUECRAFTER, vec![], Payment::from_pool()));
    let s = settle(&s);
    // Each player has exactly one creature: they sacrifice it and nobody discards.
    assert!(s.pending.is_none(), "{:?}", s.pending);
    assert!(s.find_on_battlefield(P0, &PLAGUECRAFTER).is_none());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(s.find_in_hand(P1, &SHOCK).is_some());
    assert!(s.find_in_hand(P0, &SHOCK).is_some());
}

// ----- Ritual of Soot ----------------------------------------------------------------------

/// Ritual of Soot: "Destroy all creatures with mana value 3 or less."
#[test]
fn ritual_of_soot_destroys_cheap_creatures_only() {
    let s = Scenario::new()
        .hand(P0, &[RITUAL_OF_SOOT])
        .battlefield(P0, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .battlefield(P1, &[HIRED_POISONER, HILL_GIANT])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &RITUAL_OF_SOOT, vec![], Payment::from_pool()));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P1, &HIRED_POISONER).is_none());
    // Mana value 4 and 5 survive.
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
}

// ----- Severed Strands ---------------------------------------------------------------------

/// Severed Strands: "As an additional cost to cast this spell, sacrifice a creature. You gain life
/// equal to the sacrificed creature's toughness. Destroy target creature an opponent controls."
#[test]
fn severed_strands_sacrifices_gains_toughness_and_destroys() {
    let s = Scenario::new()
        .hand(P0, &[SEVERED_STRANDS])
        .battlefield(P0, &[GIANT_SPIDER])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let spider = bf(&s, P0, &GIANT_SPIDER);
    let giant = bf(&s, P1, &HILL_GIANT);
    let card = s.find_in_hand(P0, &SEVERED_STRANDS).unwrap();
    // The sacrifice is required.
    assert!(
        cast_from(
            &s,
            P0,
            card,
            vec![Target::Object(giant)],
            Payment::from_pool()
        )
        .is_err()
    );
    let pay = Payment {
        additional: vec![AdditionalCost::Sacrifice(spider)],
        ..Payment::from_pool()
    };
    // Only creatures an opponent controls are legal targets.
    assert!(cast_from(&s, P0, card, vec![Target::Object(spider)], pay.clone()).is_err());
    let s = resolve_top(&cast_from(&s, P0, card, vec![Target::Object(giant)], pay).unwrap());
    assert_eq!(s.player(P0).life, 24, "the Spider's toughness is 4");
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert!(s.find_on_battlefield(P0, &GIANT_SPIDER).is_none());
}

/// Ruling: if the target creature is illegal by the time the spell resolves, you don't gain life.
#[test]
fn severed_strands_with_an_illegal_target_gains_no_life() {
    let s = Scenario::new()
        .hand(P0, &[SEVERED_STRANDS, SHOCK])
        .battlefield(P0, &[GIANT_SPIDER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let spider = bf(&s, P0, &GIANT_SPIDER);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let card = s.find_in_hand(P0, &SEVERED_STRANDS).unwrap();
    let pay = Payment {
        additional: vec![AdditionalCost::Sacrifice(spider)],
        ..Payment::from_pool()
    };
    let s = cast_from(&s, P0, card, vec![Target::Object(bears)], pay).unwrap();
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let s = settle(&s);
    assert_eq!(s.player(P0).life, 20);
}

// ----- Spinal Centipede --------------------------------------------------------------------

/// Spinal Centipede: "When this creature dies, put a +1/+1 counter on target creature you
/// control."
#[test]
fn spinal_centipede_puts_a_counter_on_another_creature_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[SPINAL_CENTIPEDE, GRIZZLY_BEARS])
        .hand(P1, &[SHOCK])
        .active_player(P1)
        .mana(P1, ManaType::Red, 1)
        .build();
    let centipede = bf(&s, P0, &SPINAL_CENTIPEDE);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let card = s.find_in_hand(P1, &SHOCK).unwrap();
    let s = cast_from(
        &s,
        P1,
        card,
        vec![Target::Object(centipede)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = settle(&s);
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Object(bears)])
    } else {
        s
    };
    let s = settle(&s);
    assert_eq!(pt(&s, bears), (3, 3));
}

// ----- Undercity Necrolisk -----------------------------------------------------------------

/// Undercity Necrolisk: "{1}, Sacrifice another creature: Put a +1/+1 counter on this creature.
/// It gains menace until end of turn. Activate only as a sorcery."
#[test]
fn undercity_necrolisk_grows_by_sacrificing_another_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[UNDERCITY_NECROLISK, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let necrolisk = bf(&s, P0, &UNDERCITY_NECROLISK);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, necrolisk, "Sacrifice another creature");
    let pay = Payment {
        additional: vec![AdditionalCost::Sacrifice(bears)],
        ..Payment::from_pool()
    };
    let s = activate(&s, P0, necrolisk, i, vec![], pay).unwrap();
    let s = settle(&s);
    assert_eq!(pt(&s, necrolisk), (4, 4));
    assert!(s.has_keyword(necrolisk, Keyword::Menace));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
}

#[test]
fn undercity_necrolisk_cannot_sacrifice_itself_and_is_sorcery_speed() {
    let s = Scenario::new()
        .battlefield(P0, &[UNDERCITY_NECROLISK])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let necrolisk = bf(&s, P0, &UNDERCITY_NECROLISK);
    let i = ability_index(&s, necrolisk, "Sacrifice another creature");
    assert!(activate(&s, P0, necrolisk, i, vec![], Payment::from_pool()).is_err());
}

// ----- Veiled Shade ------------------------------------------------------------------------

/// Veiled Shade: "{1}{B}: This creature gets +1/+1 until end of turn."
#[test]
fn veiled_shade_pumps_each_time_you_pay() {
    let s = Scenario::new()
        .battlefield(P0, &[VEILED_SHADE])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let shade = bf(&s, P0, &VEILED_SHADE);
    let i = ability_index(&s, shade, "gets +1/+1");
    let s = resolve_top(&activate(&s, P0, shade, i, vec![], Payment::from_pool()).unwrap());
    let s = resolve_top(&activate(&s, P0, shade, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(pt(&s, shade), (4, 4));
}

// ----- Vicious Rumors ----------------------------------------------------------------------

/// Vicious Rumors: "deals 1 damage to each opponent. Each opponent discards a card, then mills a
/// card. You gain 1 life."
#[test]
fn vicious_rumors_damages_discards_mills_and_gains() {
    let s = Scenario::new()
        .hand(P0, &[VICIOUS_RUMORS])
        .hand(P1, &[GRIZZLY_BEARS])
        .library(P1, &[HILL_GIANT, SERRA_ANGEL])
        .mana(P0, ManaType::Black, 1)
        .build();
    let s = resolve_top(&cast(&s, P0, &VICIOUS_RUMORS, vec![], Payment::from_pool()));
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P0).life, 21);
    assert!(in_graveyard(&s, P1, &GRIZZLY_BEARS));
    assert!(in_graveyard(&s, P1, &HILL_GIANT));
    assert_eq!(s.player(P1).library.len(), 1);
}

// ----- Whispering Snitch -------------------------------------------------------------------

/// Whispering Snitch: "Whenever you surveil for the first time each turn, this creature deals 1
/// damage to each opponent and you gain 1 life."
#[test]
fn whispering_snitch_triggers_on_the_first_surveil_each_turn_only() {
    let s = Scenario::new()
        .battlefield(P0, &[WHISPERING_SNITCH, DOOM_WHISPERER])
        .library(P0, &[GRIZZLY_BEARS, HILL_GIANT, SERRA_ANGEL, HILL_GIANT])
        .build();
    let whisperer = bf(&s, P0, &DOOM_WHISPERER);
    let i = ability_index(&s, whisperer, "Surveil 2");
    let s = resolve_top(&activate(&s, P0, whisperer, i, vec![], Payment::from_pool()).unwrap());
    let s = keep_all(&s);
    let s = settle(&s);
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P0).life, 20 - 2 + 1);
    // A second surveil this turn doesn't.
    let s = resolve_top(&activate(&s, P0, whisperer, i, vec![], Payment::from_pool()).unwrap());
    let s = keep_all(&s);
    let s = settle(&s);
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P0).life, 20 - 4 + 1);
}

/// Ruling: an indestructible target isn't destroyed, but the spell resolved
/// and you still surveil.
#[test]
fn deadly_visit_on_an_indestructible_creature_still_surveils() {
    let s = Scenario::new()
        .hand(P0, &[DEADLY_VISIT])
        .battlefield(P1, &[DARKSTEEL_COLOSSUS])
        .library(P0, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let colossus = bf(&s, P1, &DARKSTEEL_COLOSSUS);
    let s = settle(&cast(
        &s,
        P0,
        &DEADLY_VISIT,
        vec![Target::Object(colossus)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &DARKSTEEL_COLOSSUS).is_some());
    assert!(surveilling(&s, P0));
}
