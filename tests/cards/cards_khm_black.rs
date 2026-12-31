//! Behaviour tests for the black Kaldheim (KHM) cards, each checked against
//! its oracle text.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

// ---------------------------------------------------------------------------
// helpers

/// Resolves the stack until it is empty or a decision is pending.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn cast_settle(s: &GameState, card: &OracleId, targets: Vec<Target>) -> GameState {
    settle(&cast(s, P0, card, targets, Payment::from_pool()))
}

fn count_named(s: &GameState, player: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == player && o.card.name == name)
        .count()
}

fn plus_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id)
        .unwrap()
        .counters
        .get(&CounterKind::PlusOnePlusOne)
        .copied()
        .unwrap_or(0)
}

fn declare_step() -> Scenario {
    Scenario::new().step(Step::DeclareAttackers)
}

fn attack_from_step(s: &GameState, attackers: &[ObjectId]) -> GameState {
    settle(&attack(s, P0, attackers, P1))
}

fn sac_payment(ids: &[ObjectId]) -> Payment {
    Payment {
        additional: ids.iter().map(|i| AdditionalCost::Sacrifice(*i)).collect(),
        ..Payment::from_pool()
    }
}

fn exile_payment(ids: &[ObjectId]) -> Payment {
    Payment {
        additional: ids.iter().map(|i| AdditionalCost::Exile(*i)).collect(),
        ..Payment::from_pool()
    }
}

/// Runs to P0's next upkeep with its trigger on the stack.
fn to_my_upkeep(s: &GameState) -> GameState {
    advance_until(s, |s| {
        s.turn.step == Step::Upkeep && s.turn.active_player == P0 && s.priority.is_some()
    })
}

// ---------------------------------------------------------------------------
// Bloodsky Berserker, Infernal Pet: the second spell each turn

/// "Whenever you cast your second spell each turn, put two +1/+1 counters on
/// this creature. It gains menace until end of turn."
#[test]
fn bloodsky_berserker_grows_on_the_second_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[BLOODSKY_BERSERKER])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let berserker = s.find_on_battlefield(P0, &BLOODSKY_BERSERKER).unwrap();
    let s = cast_settle(&s, &LIGHTNING_BOLT, vec![Target::Player(P1)]);
    assert_eq!(plus_counters(&s, berserker), 0);
    let s = cast_settle(&s, &LIGHTNING_BOLT, vec![Target::Player(P1)]);
    assert_eq!(plus_counters(&s, berserker), 2);
    assert!(s.has_keyword(berserker, Keyword::Menace));
}

/// "Whenever you cast your second spell each turn, put a +1/+1 counter on
/// this creature and it gains flying until end of turn."
#[test]
fn infernal_pet_grows_and_flies_on_the_second_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[INFERNAL_PET])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let pet = s.find_on_battlefield(P0, &INFERNAL_PET).unwrap();
    let s = cast_settle(&s, &LIGHTNING_BOLT, vec![Target::Player(P1)]);
    assert!(!s.has_keyword(pet, Keyword::Flying));
    let s = cast_settle(&s, &LIGHTNING_BOLT, vec![Target::Player(P1)]);
    assert_eq!(plus_counters(&s, pet), 1);
    assert!(s.has_keyword(pet, Keyword::Flying));
}

// ---------------------------------------------------------------------------
// Burning-Rune Demon

fn demon_position() -> GameState {
    Scenario::new()
        .hand(P0, &[BURNING_RUNE_DEMON])
        .library(
            P0,
            &[
                LIGHTNING_BOLT,
                LIGHTNING_BOLT,
                BURNING_RUNE_DEMON,
                ISLAND,
                GRIZZLY_BEARS,
            ],
        )
        .mana(P0, ManaType::Black, 6)
        .build()
}

/// "You may search your library for exactly two cards not named
/// Burning-Rune Demon that have different names. If you do, reveal those
/// cards. An opponent chooses one of them. Put the chosen card into your
/// hand and the other into your graveyard, then shuffle."
#[test]
fn burning_rune_demon_tutors_two_and_the_opponent_picks_one() {
    let s = demon_position();
    let bolt = find_in_library(&s, P0, &LIGHTNING_BOLT).unwrap();
    let island = find_in_library(&s, P0, &ISLAND).unwrap();
    let demon_copy = find_in_library(&s, P0, &BURNING_RUNE_DEMON).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BURNING_RUNE_DEMON,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    // Same names aren't allowed, nor is another Burning-Rune Demon.
    let bolts: Vec<ObjectId> = s
        .player(P0)
        .library
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().card.name == "Lightning Bolt")
        .collect();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: bolts.clone()
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "two Lightning Bolts share a name"
    );
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![bolt, demon_copy]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "not named Burning-Rune Demon"
    );
    let s = choose(&s, P0, vec![bolt, island]);
    // The opponent chooses the one that goes to the hand.
    let s = settle(&choose(&s, P1, vec![island]));
    assert!(s.pending.is_none(), "{:?}", s.pending);
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    assert!(s.find_in_graveyard(P0, &LIGHTNING_BOLT).is_some());
    assert!(s.find_in_hand(P0, &LIGHTNING_BOLT).is_none());
}

#[test]
fn burning_rune_demon_may_decline_to_search() {
    let s = demon_position();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BURNING_RUNE_DEMON,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let s = settle(&option(&s, P0, 0));
    assert!(s.pending.is_none(), "{:?}", s.pending);
    assert!(s.player(P0).hand.is_empty());
    assert_eq!(s.player(P0).library.len(), 5);
}

// ---------------------------------------------------------------------------
// Crippling Fear

/// "Choose a creature type. Creatures that aren't of the chosen type get
/// -3/-3 until end of turn."
#[test]
fn crippling_fear_spares_the_chosen_type() {
    let s = Scenario::new()
        .hand(P0, &[CRIPPLING_FEAR])
        .battlefield(P0, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .battlefield(P1, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
        .mana(P0, ManaType::Black, 4)
        .build();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(&s, P0, &CRIPPLING_FEAR, vec![], Payment::from_pool()));
    let s = settle(&name(&s, P0, "Bear"));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P1, &SAVANNAH_LIONS).is_none());
    assert_eq!(s.power(angel), Some(1));
}

// ---------------------------------------------------------------------------
// Deathknell Berserker

/// "When this creature dies, if its power was 3 or greater, create a 2/2
/// black Zombie Berserker creature token."
#[test]
fn deathknell_berserker_leaves_a_zombie_only_if_its_power_was_three() {
    let build = |counters: u32| {
        let mut sc = Scenario::new()
            .battlefield(P0, &[DEATHKNELL_BERSERKER])
            .hand(P0, &[LIGHTNING_BOLT])
            .mana(P0, ManaType::Red, 1);
        if counters > 0 {
            sc = sc.counters(
                P0,
                &DEATHKNELL_BERSERKER,
                CounterKind::PlusOnePlusOne,
                counters,
            );
        }
        sc.build()
    };
    let s = build(1);
    let berserker = s.find_on_battlefield(P0, &DEATHKNELL_BERSERKER).unwrap();
    let s = cast_settle(&s, &LIGHTNING_BOLT, vec![Target::Object(berserker)]);
    assert_eq!(count_named(&s, P0, "Zombie Berserker Token"), 1);
    let s = build(0);
    let berserker = s.find_on_battlefield(P0, &DEATHKNELL_BERSERKER).unwrap();
    let s = cast_settle(&s, &LIGHTNING_BOLT, vec![Target::Object(berserker)]);
    assert_eq!(count_named(&s, P0, "Zombie Berserker Token"), 0);
}

// ---------------------------------------------------------------------------
// Demonic Gifts

/// "Until end of turn, target creature gets +2/+0 and gains 'When this
/// creature dies, return it to the battlefield under its owner's control.'"
#[test]
fn demonic_gifts_returns_the_creature_when_it_dies() {
    let s = Scenario::new()
        .hand(P0, &[DEMONIC_GIFTS, LIGHTNING_BOLT])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = cast_settle(&s, &DEMONIC_GIFTS, vec![Target::Object(bears)]);
    assert_eq!(s.power(bears), Some(4));
    let s = cast_settle(&s, &LIGHTNING_BOLT, vec![Target::Object(bears)]);
    let back = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_ne!(back, bears);
    assert_eq!(s.power(back), Some(2), "the new object has no bonus");
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_none());
}

// ---------------------------------------------------------------------------
// Dogged Pursuit

#[test]
fn dogged_pursuit_drains_at_your_end_step_only() {
    let s = Scenario::new()
        .battlefield(P0, &[DOGGED_PURSUIT])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::End && s.priority.is_some());
    let s = settle(&s);
    assert_eq!(s.player(P0).life, 21);
    assert_eq!(s.player(P1).life, 19);
    // The opponent's end step doesn't trigger it.
    let s = advance_until(&s, |s| {
        s.turn.step == Step::End && s.turn.active_player == P1 && s.priority.is_some()
    });
    let s = settle(&s);
    assert_eq!(s.player(P0).life, 21);
    assert_eq!(s.player(P1).life, 19);
}

// ---------------------------------------------------------------------------
// Draugr Recruiter

#[test]
fn draugr_recruiter_boast_returns_a_creature_card() {
    let s = declare_step()
        .battlefield(P0, &[DRAUGR_RECRUITER])
        .graveyard(P0, &[GRIZZLY_BEARS, LIGHTNING_BOLT])
        .mana(P0, ManaType::Black, 4)
        .build();
    let recruiter = s.find_on_battlefield(P0, &DRAUGR_RECRUITER).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let index = ability_index(&s, recruiter, "Boast");
    assert!(
        activate(
            &s,
            P0,
            recruiter,
            index,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err(),
        "hasn't attacked"
    );
    let s = attack_from_step(&s, &[recruiter]);
    assert!(
        activate(
            &s,
            P0,
            recruiter,
            index,
            vec![Target::Object(bolt)],
            Payment::from_pool()
        )
        .is_err(),
        "not a creature card"
    );
    let s = settle(
        &activate(
            &s,
            P0,
            recruiter,
            index,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
}

// ---------------------------------------------------------------------------
// Draugr's Helm

fn helm_position() -> GameState {
    Scenario::new()
        .hand(P0, &[DRAUGRS_HELM])
        .mana(P0, ManaType::Black, 5)
        .build()
}

/// "When this Equipment enters, you may pay {2}{B}. If you do, create a 2/2
/// black Zombie Berserker creature token, then attach this Equipment to it.
/// Equipped creature gets +2/+2 and has menace."
#[test]
fn draugrs_helm_makes_an_equipped_zombie_when_you_pay() {
    let s = helm_position();
    let s = resolve_top(&cast(&s, P0, &DRAUGRS_HELM, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    let s = pay(&s, P0, Some(Payment::from_pool()));
    let s = settle(&s);
    let zombie = s
        .permanents()
        .find(|o| o.card.name == "Zombie Berserker Token")
        .map(|o| o.id)
        .unwrap();
    assert_eq!(s.power(zombie), Some(4));
    assert_eq!(s.toughness(zombie), Some(4));
    assert!(s.has_keyword(zombie, Keyword::Menace));
}

#[test]
fn draugrs_helm_does_nothing_if_you_do_not_pay() {
    let s = helm_position();
    let s = resolve_top(&cast(&s, P0, &DRAUGRS_HELM, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    let s = settle(&pay(&s, P0, None));
    assert_eq!(count_named(&s, P0, "Zombie Berserker Token"), 0);
    assert!(s.find_on_battlefield(P0, &DRAUGRS_HELM).is_some());
}

// ---------------------------------------------------------------------------
// Dread Rider

/// "{1}{B}, {T}, Exile a creature card from your graveyard: Target opponent
/// loses 3 life."
#[test]
fn dread_rider_exiles_a_creature_card_to_drain_three() {
    let s = Scenario::new()
        .battlefield(P0, &[DREAD_RIDER])
        .graveyard(P0, &[GRIZZLY_BEARS, LIGHTNING_BOLT])
        .mana(P0, ManaType::Black, 2)
        .build();
    let rider = s.find_on_battlefield(P0, &DREAD_RIDER).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let index = ability_index(&s, rider, "Target opponent loses 3");
    assert!(
        activate(
            &s,
            P0,
            rider,
            index,
            vec![Target::Player(P1)],
            exile_payment(&[bolt])
        )
        .is_err()
    );
    let s = settle(
        &activate(
            &s,
            P0,
            rider,
            index,
            vec![Target::Player(P1)],
            exile_payment(&[bears]),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 17);
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_none());
}

// ---------------------------------------------------------------------------
// Duskwielder

#[test]
fn duskwielder_boast_drains_one() {
    let s = declare_step()
        .battlefield(P0, &[DUSKWIELDER])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let duskwielder = s.find_on_battlefield(P0, &DUSKWIELDER).unwrap();
    let index = ability_index(&s, duskwielder, "Boast");
    let s = attack_from_step(&s, &[duskwielder]);
    let s = settle(
        &activate(
            &s,
            P0,
            duskwielder,
            index,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P0).life, 21);
}

// ---------------------------------------------------------------------------
// Egon, God of Death // Throne of Death

fn egon_position(graveyard: &[OracleId]) -> GameState {
    Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[EGON_GOD_OF_DEATH_THRONE_OF_DEATH])
        .graveyard(P0, graveyard)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build()
}

/// "At the beginning of your upkeep, exile two cards from your graveyard. If
/// you can't, sacrifice Egon and draw a card."
#[test]
fn egon_exiles_two_cards_from_the_graveyard_each_upkeep() {
    let s = egon_position(&[GRIZZLY_BEARS, ISLAND, LIGHTNING_BOLT]);
    let s = to_my_upkeep(&s);
    let s = settle(&s);
    let s = if s.pending.is_some() {
        let ids: Vec<ObjectId> = s.player(P0).graveyard.iter().copied().take(2).collect();
        settle(&choose(&s, P0, ids))
    } else {
        s
    };
    assert!(
        s.find_on_battlefield(P0, &EGON_GOD_OF_DEATH_THRONE_OF_DEATH)
            .is_some()
    );
    assert_eq!(s.player(P0).graveyard.len(), 1);
    assert_eq!(s.exile.len(), 2);
}

#[test]
fn egon_is_sacrificed_when_it_cannot_exile_two() {
    let s = egon_position(&[GRIZZLY_BEARS]);
    let s = to_my_upkeep(&s);
    let s = settle(&s);
    assert!(
        s.find_on_battlefield(P0, &EGON_GOD_OF_DEATH_THRONE_OF_DEATH)
            .is_none()
    );
    assert!(s.exile.is_empty(), "nothing is exiled when it can't");
    assert_eq!(s.player(P0).hand.len(), 1);
}

#[test]
fn egon_is_a_six_six_deathtouch() {
    let s = Scenario::new()
        .battlefield(P0, &[EGON_GOD_OF_DEATH_THRONE_OF_DEATH])
        .build();
    let egon = s
        .find_on_battlefield(P0, &EGON_GOD_OF_DEATH_THRONE_OF_DEATH)
        .unwrap();
    assert_eq!(s.power(egon), Some(6));
    assert!(s.has_keyword(egon, Keyword::Deathtouch));
}

/// Throne of Death: "{2}{B}, {T}, Exile a creature card from your graveyard:
/// Draw a card."
#[test]
fn throne_of_death_draws_by_exiling_a_creature_card() {
    let s = Scenario::new()
        .hand(P0, &[EGON_GOD_OF_DEATH_THRONE_OF_DEATH])
        .graveyard(P0, &[GRIZZLY_BEARS, LIGHTNING_BOLT])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Black, 4)
        .build();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = settle(
        &try_cast_back_face(
            &s,
            P0,
            &EGON_GOD_OF_DEATH_THRONE_OF_DEATH,
            vec![],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let throne = s
        .find_on_battlefield(P0, &EGON_GOD_OF_DEATH_THRONE_OF_DEATH)
        .unwrap();
    let index = ability_index(&s, throne, "Draw a card");
    let s = settle(&activate(&s, P0, throne, index, vec![], exile_payment(&[bears])).unwrap());
    assert_eq!(s.player(P0).hand.len(), 1);
}

// ---------------------------------------------------------------------------
// Elderfang Disciple

#[test]
fn elderfang_disciple_makes_the_opponent_discard() {
    let s = Scenario::new()
        .hand(P0, &[ELDERFANG_DISCIPLE])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = cast_settle(&s, &ELDERFANG_DISCIPLE, vec![]);
    assert!(s.player(P1).hand.is_empty());
    assert!(s.find_in_graveyard(P1, &LIGHTNING_BOLT).is_some());
}

// ---------------------------------------------------------------------------
// Eradicator Valkyrie

#[test]
fn eradicator_valkyrie_has_its_keywords() {
    let s = Scenario::new()
        .battlefield(P0, &[ERADICATOR_VALKYRIE])
        .build();
    let valkyrie = s.find_on_battlefield(P0, &ERADICATOR_VALKYRIE).unwrap();
    assert!(s.has_keyword(valkyrie, Keyword::Flying));
    assert!(s.has_keyword(valkyrie, Keyword::Lifelink));
}

/// "Boast — {1}{B}, Sacrifice a creature: Each opponent sacrifices a
/// creature or planeswalker."
#[test]
fn eradicator_valkyrie_boast_makes_the_opponent_sacrifice() {
    let s = declare_step()
        .battlefield(P0, &[ERADICATOR_VALKYRIE, GRIZZLY_BEARS])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::Black, 2)
        .build();
    let valkyrie = s.find_on_battlefield(P0, &ERADICATOR_VALKYRIE).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let index = ability_index(&s, valkyrie, "Boast");
    let s = attack_from_step(&s, &[valkyrie]);
    let s = settle(&activate(&s, P0, valkyrie, index, vec![], sac_payment(&[bears])).unwrap());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P1, &SAVANNAH_LIONS).is_none());
}

// ---------------------------------------------------------------------------
// Feed the Serpent

#[test]
fn feed_the_serpent_exiles_a_creature_or_planeswalker() {
    let s = Scenario::new()
        .hand(P0, &[FEED_THE_SERPENT])
        .battlefield(P1, &[SAVANNAH_LIONS, HERALDIC_BANNER])
        .mana(P0, ManaType::Black, 4)
        .build();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let banner = s.find_on_battlefield(P1, &HERALDIC_BANNER).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &FEED_THE_SERPENT,
            vec![Target::Object(banner)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = cast_settle(&s, &FEED_THE_SERPENT, vec![Target::Object(lions)]);
    assert!(s.find_on_battlefield(P1, &SAVANNAH_LIONS).is_none());
    assert!(s.find_in_graveyard(P1, &SAVANNAH_LIONS).is_none());
    assert_eq!(s.exile.len(), 1);
}

// ---------------------------------------------------------------------------
// Jarl of the Forsaken

/// "Flash. When this creature enters, destroy target creature or planeswalker
/// an opponent controls that was dealt damage this turn."
#[test]
fn jarl_of_the_forsaken_destroys_a_damaged_creature() {
    let s = Scenario::new()
        .hand(P0, &[JARL_OF_THE_FORSAKEN, LIGHTNING_BOLT])
        .battlefield(P1, &[SERRA_ANGEL, SAVANNAH_LIONS])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 4)
        .mana(P0, ManaType::Red, 1)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = cast_settle(&s, &LIGHTNING_BOLT, vec![Target::Object(angel)]);
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
    let s = resolve_top(&cast(
        &s,
        P0,
        &JARL_OF_THE_FORSAKEN,
        vec![],
        Payment::from_pool(),
    ));
    for bad in [lions, s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap()] {
        assert!(
            apply(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![Target::Object(bad)]
                },
                &ApplyFlags::NONE
            )
            .is_err()
        );
    }
    let s = settle(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
}

// ---------------------------------------------------------------------------
// Karfell Kennel-Master

#[test]
fn karfell_kennel_master_pumps_up_to_two_creatures() {
    let s = Scenario::new()
        .hand(P0, &[KARFELL_KENNEL_MASTER])
        .battlefield(P0, &[GRIZZLY_BEARS, SAVANNAH_LIONS, HILL_GIANT])
        .mana(P0, ManaType::Black, 5)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &KARFELL_KENNEL_MASTER,
        vec![],
        Payment::from_pool(),
    ));
    let s = settle(&choose_targets(
        &s,
        P0,
        vec![Target::Object(bears), Target::Object(lions)],
    ));
    assert_eq!(s.power(bears), Some(3));
    assert!(s.has_keyword(bears, Keyword::Indestructible));
    assert_eq!(s.power(lions), Some(3));
    assert!(s.has_keyword(lions, Keyword::Indestructible));
    assert_eq!(s.power(giant), Some(3));
    assert!(!s.has_keyword(giant, Keyword::Indestructible));
}

// ---------------------------------------------------------------------------
// Koma's Faithful

/// "Lifelink. When this creature dies, each player mills three cards."
#[test]
fn komas_faithful_mills_each_player_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[KOMAS_FAITHFUL])
        .hand(P0, &[LIGHTNING_BOLT])
        .unknown_library(P0, 6)
        .unknown_library(P1, 6)
        .mana(P0, ManaType::Red, 1)
        .build();
    let faithful = s.find_on_battlefield(P0, &KOMAS_FAITHFUL).unwrap();
    assert!(s.has_keyword(faithful, Keyword::Lifelink));
    let s = cast_settle(&s, &LIGHTNING_BOLT, vec![Target::Object(faithful)]);
    assert_eq!(s.player(P0).library.len(), 3);
    assert_eq!(s.player(P1).library.len(), 3);
}

fn pt(s: &GameState, id: ObjectId) -> (Option<i32>, Option<i32>) {
    (s.power(id), s.toughness(id))
}

fn in_exile(s: &GameState, card: &OracleId) -> bool {
    s.exile.iter().any(|e| {
        s.object(*e)
            .is_some_and(|o| o.card.oracle_id == Some(card.clone()))
    })
}

fn settle_targets(mut s: GameState, targets: Vec<Target>) -> GameState {
    if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        s = choose_targets(&s, P0, targets);
    }
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// Priest of the Haunted Edge.
#[test]
fn priest_of_the_haunted_edge_shrinks_by_the_snow_lands_you_control() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                PRIEST_OF_THE_HAUNTED_EDGE,
                SNOW_COVERED_FOREST,
                SNOW_COVERED_FOREST,
                FOREST,
            ],
        )
        .battlefield(P1, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .build();
    let priest = s
        .find_on_battlefield(P0, &PRIEST_OF_THE_HAUNTED_EDGE)
        .unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let i = ability_index(&s, priest, "Target creature gets");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            priest,
            i,
            vec![Target::Object(bears)],
            Payment::default(),
        )
        .unwrap(),
    );
    // Two snow lands: -2/-2 kills the Bears; the Priest was sacrificed.
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert!(
        s.find_in_graveyard(P0, &PRIEST_OF_THE_HAUNTED_EDGE)
            .is_some()
    );
    assert_eq!(pt(&s, angel), (Some(4), Some(4)));
}

#[test]
fn priest_of_the_haunted_edge_works_only_as_a_sorcery() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[PRIEST_OF_THE_HAUNTED_EDGE, SNOW_COVERED_FOREST])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let s = act(&s, GameAction::pass(P1));
    let priest = s
        .find_on_battlefield(P0, &PRIEST_OF_THE_HAUNTED_EDGE)
        .unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, priest, "Target creature gets");
    assert!(
        activate(
            &s,
            P0,
            priest,
            i,
            vec![Target::Object(bears)],
            Payment::default()
        )
        .is_err()
    );
}

/// Raise the Draugr.
#[test]
fn raise_the_draugr_returns_one_or_two_creature_cards() {
    let s = Scenario::new()
        .hand(P0, &[RAISE_THE_DRAUGR])
        .graveyard(P0, &[ELVISH_MYSTIC, LLANOWAR_ELVES, HILL_GIANT])
        .mana(P0, ManaType::Black, 2)
        .build();
    let gy = |c: &OracleId| s.find_in_graveyard(P0, c).unwrap();
    let one = resolve_top(&cast_mode(
        &s,
        P0,
        &RAISE_THE_DRAUGR,
        vec![Target::Object(gy(&HILL_GIANT))],
        Payment::from_pool(),
        Some(0),
    ));
    assert!(one.find_in_hand(P0, &HILL_GIANT).is_some());
    // Two Elves share a creature type.
    let two = resolve_top(&cast_mode(
        &s,
        P0,
        &RAISE_THE_DRAUGR,
        vec![
            Target::Object(gy(&ELVISH_MYSTIC)),
            Target::Object(gy(&LLANOWAR_ELVES)),
        ],
        Payment::from_pool(),
        Some(1),
    ));
    assert!(two.find_in_hand(P0, &ELVISH_MYSTIC).is_some());
    assert!(two.find_in_hand(P0, &LLANOWAR_ELVES).is_some());
    // An Elf and a Giant don't.
    let card = s.find_in_hand(P0, &RAISE_THE_DRAUGR).unwrap();
    let bad = apply(
        &s,
        GameAction::cast(P0, card)
            .targets(vec![
                Target::Object(gy(&ELVISH_MYSTIC)),
                Target::Object(gy(&HILL_GIANT)),
            ])
            .payment(Payment::from_pool())
            .mode(Some(1))
            .build(),
        &ApplyFlags::NONE,
    );
    assert!(bad.is_err());
}

/// Return Upon the Tide.
#[test]
fn return_upon_the_tide_makes_elf_warriors_for_an_elf() {
    for (card, tokens) in [(ELVISH_MYSTIC, 2), (HILL_GIANT, 0)] {
        let s = Scenario::new()
            .hand(P0, &[RETURN_UPON_THE_TIDE])
            .graveyard(P0, std::slice::from_ref(&card))
            .mana(P0, ManaType::Black, 5)
            .build();
        let t = s.find_in_graveyard(P0, &card).unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &RETURN_UPON_THE_TIDE,
            vec![Target::Object(t)],
            Payment::from_pool(),
        ));
        assert!(s.find_on_battlefield(P0, &card).is_some());
        assert_eq!(count_named(&s, P0, "Elf Warrior Token"), tokens);
    }
}

/// Rise of the Dread Marn.
#[test]
fn rise_of_the_dread_marn_counts_creatures_that_died_this_turn() {
    let s = Scenario::new()
        .hand(
            P0,
            &[LIGHTNING_BOLT, LIGHTNING_BOLT, RISE_OF_THE_DREAD_MARN],
        )
        .battlefield(P1, &[GRIZZLY_BEARS, BEAR_CUB])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let none = resolve_top(&cast(
        &s,
        P0,
        &RISE_OF_THE_DREAD_MARN,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(count_named(&none, P0, "Zombie Berserker Token"), 0);
    let mut s = s;
    for c in [GRIZZLY_BEARS, BEAR_CUB] {
        let t = s.find_on_battlefield(P1, &c).unwrap();
        s = resolve_top(&cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Object(t)],
            Payment::from_pool(),
        ));
    }
    let s = resolve_top(&cast(
        &s,
        P0,
        &RISE_OF_THE_DREAD_MARN,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(count_named(&s, P0, "Zombie Berserker Token"), 2);
    let z = s
        .find_on_battlefield_named(P0, "Zombie Berserker Token")
        .unwrap();
    assert_eq!(pt(&s, z), (Some(2), Some(2)));
}

/// Rune of Mortality.
#[test]
fn rune_of_mortality_gives_deathtouch_and_draws() {
    let s = Scenario::new()
        .hand(P0, &[RUNE_OF_MORTALITY])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Black, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RUNE_OF_MORTALITY,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(s.has_keyword(bears, Keyword::Deathtouch));
    assert_eq!(s.player(P0).hand.len(), 1);
    // On an Equipment: the equipped creature has it.
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &SHINING_ARMOR, P0, &GRIZZLY_BEARS)
        .attached(P0, &RUNE_OF_MORTALITY, P0, &SHINING_ARMOR)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(s.has_keyword(bears, Keyword::Deathtouch));
}

/// Skemfar Avenger.
#[test]
fn skemfar_avenger_draws_when_another_nontoken_elf_or_berserker_dies() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .battlefield(P0, &[SKEMFAR_AVENGER, ELVISH_MYSTIC, GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Red, 2)
        .build();
    let mystic = s.find_on_battlefield(P0, &ELVISH_MYSTIC).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    // A Bear: nothing.
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.stack.is_empty());
    assert_eq!(s.player(P0).hand.len(), 1);
    // An Elf: a card and a life.
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(mystic)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P0).life, 19);
}

/// Skemfar Shadowsage.
fn shadowsage(mode: usize) -> GameState {
    let s = Scenario::new()
        .hand(P0, &[SKEMFAR_SHADOWSAGE])
        .battlefield(P0, &[ELVISH_MYSTIC, LLANOWAR_ELVES, GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SKEMFAR_SHADOWSAGE,
        vec![],
        Payment::from_pool(),
    ));
    let s = if matches!(s.pending, Some(Decision::TriggerMode { .. })) {
        option(&s, P0, mode)
    } else {
        s
    };
    settle_targets(s, vec![])
}

#[test]
fn skemfar_shadowsage_drains_or_gains_for_the_biggest_tribe() {
    // Three Elves (the Shadowsage included).
    assert_eq!(shadowsage(0).player(P1).life, 17);
    assert_eq!(shadowsage(1).player(P0).life, 23);
}

/// Skull Raid.
#[test]
fn skull_raid_draws_for_each_card_short_of_two() {
    for (hand, draws) in [(0usize, 2usize), (1, 1), (2, 0)] {
        let cards: Vec<OracleId> = vec![GRIZZLY_BEARS; hand];
        let s = Scenario::new()
            .hand(P0, &[SKULL_RAID])
            .hand(P1, &cards)
            .unknown_library(P0, 5)
            .mana(P0, ManaType::Black, 4)
            .build();
        let s = resolve_top(&cast(
            &s,
            P0,
            &SKULL_RAID,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        ));
        assert!(s.player(P1).hand.is_empty());
        assert_eq!(s.player(P0).hand.len(), draws, "{hand} cards in hand");
    }
}

/// Tergrid, God of Fright.
#[test]
fn tergrid_takes_a_permanent_card_the_opponent_discards() {
    let s = Scenario::new()
        .hand(P0, &[SKULL_RAID])
        .hand(P1, &[GRIZZLY_BEARS, LIGHTNING_BOLT])
        .battlefield(P0, &[TERGRID_GOD_OF_FRIGHT_TERGRIDS_LANTERN])
        .mana(P0, ManaType::Black, 4)
        .build();
    let tergrid = s
        .find_on_battlefield(P0, &TERGRID_GOD_OF_FRIGHT_TERGRIDS_LANTERN)
        .unwrap();
    assert!(s.has_keyword(tergrid, Keyword::Menace));
    let s = resolve_top(&cast(
        &s,
        P0,
        &SKULL_RAID,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    // Both cards were discarded: the Bears (a permanent card) trigger it,
    // the Bolt doesn't.
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let s = if s.pending.is_some() {
        option(&s, P0, 1)
    } else {
        s
    };
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P1, &LIGHTNING_BOLT).is_some());
}

#[test]
fn tergrid_may_decline() {
    let s = Scenario::new()
        .hand(P0, &[SKULL_RAID])
        .hand(P1, &[GRIZZLY_BEARS])
        .battlefield(P0, &[TERGRID_GOD_OF_FRIGHT_TERGRIDS_LANTERN])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SKULL_RAID,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let s = if s.pending.is_some() {
        option(&s, P0, 0)
    } else {
        s
    };
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
}

#[test]
fn tergrid_s_lantern_makes_them_pay_or_lose_three() {
    let s = Scenario::new()
        .hand(P0, &[TERGRID_GOD_OF_FRIGHT_TERGRIDS_LANTERN])
        .mana(P0, ManaType::Black, 4)
        .build();
    let card = s
        .find_in_hand(P0, &TERGRID_GOD_OF_FRIGHT_TERGRIDS_LANTERN)
        .unwrap();
    let s = resolve_top(
        &apply(
            &s,
            GameAction::cast(P0, card)
                .payment(Payment::from_pool())
                .back_face(true)
                .build(),
            &ApplyFlags::NONE,
        )
        .unwrap(),
    );
    let lantern = s
        .find_on_battlefield(P0, &TERGRID_GOD_OF_FRIGHT_TERGRIDS_LANTERN)
        .unwrap();
    let i = ability_index(&s, lantern, "loses 3 life");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            lantern,
            i,
            vec![Target::Player(P1)],
            Payment::default(),
        )
        .unwrap(),
    );
    // P1 has nothing to sacrifice or discard.
    assert_eq!(s.player(P1).life, 17);
    assert!(s.object(lantern).unwrap().tapped);
}

/// Tergrid's Shadow.
#[test]
fn tergrid_s_shadow_makes_each_player_sacrifice_two_creatures() {
    let s = Scenario::new()
        .hand(P0, &[TERGRIDS_SHADOW])
        .battlefield(P0, &[GRIZZLY_BEARS, BEAR_CUB, HILL_GIANT])
        .battlefield(P1, &[SERRA_ANGEL, SHIVAN_DRAGON])
        .mana(P0, ManaType::Black, 5)
        .build();
    let mut s = resolve_top(&cast(
        &s,
        P0,
        &TERGRIDS_SHADOW,
        vec![],
        Payment::from_pool(),
    ));
    // P0 chooses two of three; P1 has exactly two.
    for _ in 0..3 {
        if let Some(Decision::EffectChoice { player, .. }) = s.pending.clone() {
            let keep = s.find_on_battlefield(player, &HILL_GIANT);
            let pick: Vec<ObjectId> = s
                .permanents()
                .filter(|o| o.controller == player && Some(o.id) != keep)
                .map(|o| o.id)
                .take(2)
                .collect();
            s = choose(&s, player, pick);
        }
    }
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some());
    assert_eq!(s.permanents().filter(|o| o.controller == P0).count(), 1);
    assert_eq!(s.permanents().filter(|o| o.controller == P1).count(), 0);
}

/// Varragoth, Bloodsky Sire.
#[test]
fn varragoth_boast_puts_a_searched_card_on_top() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[VARRAGOTH_BLOODSKY_SIRE])
        .library(P0, &[FOREST, ISLAND, SWAMP, MOUNTAIN])
        .mana(P0, ManaType::Black, 2)
        .build();
    let v = s.find_on_battlefield(P0, &VARRAGOTH_BLOODSKY_SIRE).unwrap();
    assert!(s.has_keyword(v, Keyword::Deathtouch));
    let i = ability_index(&s, v, "Boast");
    let s = attack(&s, P0, &[v], P1);
    let s = resolve_top(
        &activate(&s, P0, v, i, vec![Target::Player(P0)], Payment::from_pool()).unwrap(),
    );
    let mountain = find_in_library(&s, P0, &MOUNTAIN).unwrap();
    let s = choose(&s, P0, vec![mountain]);
    let top = s.player(P0).library[0];
    assert_eq!(s.object(top).unwrap().card.name, "Mountain");
    assert_eq!(s.player(P0).library.len(), 4);
}

/// Vengeful Reaper.
#[test]
fn vengeful_reaper_has_its_keywords() {
    let s = Scenario::new().battlefield(P0, &[VENGEFUL_REAPER]).build();
    let r = s.find_on_battlefield(P0, &VENGEFUL_REAPER).unwrap();
    for k in [Keyword::Flying, Keyword::Deathtouch, Keyword::Haste] {
        assert!(s.has_keyword(r, k));
    }
}

/// Weigh Down.
#[test]
fn weigh_down_exiles_a_graveyard_creature_to_shrink_a_creature() {
    let s = Scenario::new()
        .hand(P0, &[WEIGH_DOWN])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SERRA_ANGEL, BEAR_CUB])
        .mana(P0, ManaType::Black, 1)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let paid = Payment {
        additional: vec![AdditionalCost::Exile(bears)],
        ..Payment::from_pool()
    };
    let s = resolve_top(&cast(
        &s,
        P0,
        &WEIGH_DOWN,
        vec![Target::Object(angel)],
        paid,
    ));
    assert_eq!(pt(&s, angel), (Some(1), Some(1)));
    assert!(in_exile(&s, &GRIZZLY_BEARS));
    // Without a creature card to exile, it can't be cast.
    let none = Scenario::new()
        .hand(P0, &[WEIGH_DOWN])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Black, 1)
        .build();
    let angel = none.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    assert!(
        try_cast(
            &none,
            P0,
            &WEIGH_DOWN,
            vec![Target::Object(angel)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Withercrown.
#[test]
fn withercrown_zeroes_power_and_taxes_the_upkeep() {
    let s = Scenario::new()
        .turn(2)
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &WITHERCROWN, P0, &GRIZZLY_BEARS)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(pt(&s, bears), (Some(0), Some(2)));
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = resolve_top(&s);
    // Decline to sacrifice: lose 1 life.
    let s = if s.pending.is_some() {
        choose(&s, P0, vec![])
    } else {
        s
    };
    assert_eq!(s.player(P0).life, 19);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

#[test]
fn withercrown_creature_can_be_sacrificed_instead() {
    let s = Scenario::new()
        .turn(2)
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &WITHERCROWN, P0, &GRIZZLY_BEARS)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = resolve_top(&s);
    let s = if s.pending.is_some() {
        choose(&s, P0, vec![bears])
    } else {
        s
    };
    assert_eq!(s.player(P0).life, 20);
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

/// Cleaving Reaper.
#[test]
fn cleaving_reaper_returns_if_an_angel_or_berserker_entered() {
    let s = Scenario::new()
        .hand(P0, &[YOUTHFUL_VALKYRIE])
        .graveyard(P0, &[CLEAVING_REAPER])
        .mana(P0, ManaType::White, 2)
        .build();
    let reaper = s.find_in_graveyard(P0, &CLEAVING_REAPER).unwrap();
    let i = ability_index(&s, reaper, "Return this card");
    // Nothing has entered yet.
    assert!(activate(&s, P0, reaper, i, vec![], Payment::default()).is_err());
    let s = resolve_top(&cast(
        &s,
        P0,
        &YOUTHFUL_VALKYRIE,
        vec![],
        Payment::from_pool(),
    ));
    let reaper = s.find_in_graveyard(P0, &CLEAVING_REAPER).unwrap();
    let s = resolve_top(&activate(&s, P0, reaper, i, vec![], Payment::default()).unwrap());
    assert!(s.find_in_hand(P0, &CLEAVING_REAPER).is_some());
    assert_eq!(s.player(P0).life, 17);
}

/// Elderfang Ritualist.
#[test]
fn elderfang_ritualist_returns_another_elf_when_it_dies() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT])
        .battlefield(P0, &[ELDERFANG_RITUALIST])
        .graveyard(P0, &[ELVISH_MYSTIC, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 1)
        .build();
    let ritualist = s.find_on_battlefield(P0, &ELDERFANG_RITUALIST).unwrap();
    let mystic = s.find_in_graveyard(P0, &ELVISH_MYSTIC).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(ritualist)],
        Payment::from_pool(),
    ));
    let s = settle_targets(s, vec![Target::Object(mystic)]);
    assert!(s.find_in_hand(P0, &ELVISH_MYSTIC).is_some());
    assert!(s.find_in_graveyard(P0, &ELDERFANG_RITUALIST).is_some());
}

/// Renegade Reaper.
#[test]
fn renegade_reaper_gains_life_if_an_angel_is_milled() {
    for (library, gain) in [
        (vec![GRIZZLY_BEARS, SERRA_ANGEL, FOREST, ISLAND, SWAMP], 24),
        (vec![GRIZZLY_BEARS, HILL_GIANT, FOREST, ISLAND, SWAMP], 20),
    ] {
        let s = Scenario::new()
            .hand(P0, &[RENEGADE_REAPER])
            .library(P0, &library)
            .mana(P0, ManaType::Black, 3)
            .build();
        let s = resolve_top(&cast(
            &s,
            P0,
            &RENEGADE_REAPER,
            vec![],
            Payment::from_pool(),
        ));
        let s = resolve_top(&s);
        assert_eq!(s.player(P0).graveyard.len(), 4);
        assert_eq!(s.player(P0).life, gain);
    }
}

/// Thornmantle Striker.
fn striker(mode: usize, extra: &[OracleId]) -> GameState {
    let mut field = vec![ELVISH_MYSTIC];
    field.extend_from_slice(extra);
    let s = Scenario::new()
        .hand(P0, &[THORNMANTLE_STRIKER])
        .battlefield(P0, &field)
        .battlefield(P1, &[SERRA_ANGEL])
        .counters(P1, &SERRA_ANGEL, CounterKind::PlusOnePlusOne, 3)
        .mana(P0, ManaType::Black, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &THORNMANTLE_STRIKER,
        vec![],
        Payment::from_pool(),
    ));
    let s = if matches!(s.pending, Some(Decision::TriggerMode { .. })) {
        option(&s, P0, mode)
    } else {
        s
    };
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    settle_targets(s, vec![Target::Object(angel)])
}

#[test]
fn thornmantle_striker_shrinks_an_opposing_creature_by_the_elves() {
    let s = striker(1, &[]);
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    assert_eq!(pt(&s, angel), (Some(5), Some(5)));
}

#[test]
fn thornmantle_striker_removes_counters_by_the_elves() {
    let s = striker(0, &[LLANOWAR_ELVES]);
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    // Three Elves remove all three counters.
    assert_eq!(
        s.object(angel)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        0
    );
}

#[test]
fn tergrid_takes_a_nontoken_permanent_the_opponent_sacrifices() {
    let s = Scenario::new()
        .hand(P0, &[TERGRIDS_SHADOW])
        .battlefield(
            P0,
            &[
                TERGRID_GOD_OF_FRIGHT_TERGRIDS_LANTERN,
                GRIZZLY_BEARS,
                BEAR_CUB,
            ],
        )
        .battlefield(P1, &[SERRA_ANGEL, SHIVAN_DRAGON])
        .mana(P0, ManaType::Black, 5)
        .build();
    let tergrid = s
        .find_on_battlefield(P0, &TERGRID_GOD_OF_FRIGHT_TERGRIDS_LANTERN)
        .unwrap();
    let mut s = resolve_top(&cast(
        &s,
        P0,
        &TERGRIDS_SHADOW,
        vec![],
        Payment::from_pool(),
    ));
    for _ in 0..20 {
        match s.pending.clone() {
            Some(Decision::EffectChoice {
                choice: EffectChoice::Optional { .. },
                ..
            }) => s = option(&s, P0, 1),
            Some(Decision::EffectChoice { player, .. })
                if player == P0 && s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some() =>
            {
                let pick: Vec<ObjectId> = s
                    .permanents()
                    .filter(|o| o.controller == P0 && o.id != tergrid)
                    .map(|o| o.id)
                    .collect();
                s = choose(&s, P0, pick);
            }
            Some(_) => break,
            None if !s.stack.is_empty() => s = resolve_top(&s),
            None => break,
        }
    }
    // The two sacrificed creatures of P1 came over to P0.
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
    assert!(s.find_on_battlefield(P0, &SHIVAN_DRAGON).is_some());
    assert!(
        s.find_on_battlefield(P0, &TERGRID_GOD_OF_FRIGHT_TERGRIDS_LANTERN)
            .is_some()
    );
}

/// Foretells `card` (in P0's hand) paying with two of P0's lands, then
/// advances to P0's next main phase: the card is castable from exile.
fn foretold_next_turn_black(s: &GameState, card: &OracleId) -> (GameState, ObjectId) {
    let lands: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.controller == P0 && !o.tapped && o.card.is_land())
        .map(|o| o.id)
        .take(2)
        .collect();
    let id = s.find_in_hand(P0, card).unwrap();
    let s = apply(
        s,
        GameAction::Foretell {
            player: P0,
            card: id,
            payment: Payment::tap(&lands),
        },
        &ApplyFlags::NONE,
    )
    .unwrap();
    let exiled = *s.exile.last().unwrap();
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain && s.pending.is_none()
    });
    (s, exiled)
}

/// Poison the Cup: destroys; scry 2 only if it was foretold.
#[test]
fn poison_the_cup_scries_when_foretold() {
    let s = Scenario::new()
        .hand(P0, &[POISON_THE_CUP])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 3)
        .library(P0, &[SWAMP; 3])
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &POISON_THE_CUP,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.object(bears).is_none());
    assert!(s.pending.is_none(), "no scry");

    let s = Scenario::new()
        .hand(P0, &[POISON_THE_CUP])
        .battlefield(P0, &[SWAMP; 4])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .library(P0, &[SWAMP; 5])
        .library(P1, &[SWAMP; 5])
        .build();
    let (s, exiled) = foretold_next_turn_black(&s, &POISON_THE_CUP);
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let s = apply(
        &s,
        GameAction::cast(P0, exiled)
            .targets(vec![Target::Object(bears)])
            .payment(Payment {
                alternative: Some(AlternativeCost::Foretell),
                ..Payment::tap(&swamps[..2])
            })
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    let s = resolve_top(&s);
    assert!(s.object(bears).is_none());
    assert!(s.pending.is_some(), "scry 2");
}

/// Haunting Voyage: up to two creature cards of the chosen type from hand;
/// all of them if it was foretold.
#[test]
fn haunting_voyage_returns_all_when_foretold() {
    let returned = |s: &GameState| {
        s.permanents()
            .filter(|o| o.card.name == "Grizzly Bears")
            .count()
    };
    let s = Scenario::new()
        .hand(P0, &[HAUNTING_VOYAGE])
        .graveyard(P0, &[GRIZZLY_BEARS, GRIZZLY_BEARS, GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 6)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &HAUNTING_VOYAGE,
        vec![],
        Payment::from_pool(),
    ));
    let s = name(&s, P0, "Bear");
    let ids = s.player(P0).graveyard.clone();
    let s = choose(
        &s,
        P0,
        ids.into_iter()
            .filter(|id| s.object(*id).unwrap().card.name == "Grizzly Bears")
            .take(2)
            .collect(),
    );
    assert_eq!(returned(&s), 2);

    let s = Scenario::new()
        .hand(P0, &[HAUNTING_VOYAGE])
        .battlefield(P0, &[SWAMP; 9])
        .graveyard(P0, &[GRIZZLY_BEARS, GRIZZLY_BEARS, GRIZZLY_BEARS])
        .library(P0, &[SWAMP; 5])
        .library(P1, &[SWAMP; 5])
        .build();
    let (s, exiled) = foretold_next_turn_black(&s, &HAUNTING_VOYAGE);
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let s = apply(
        &s,
        GameAction::cast(P0, exiled)
            .payment(Payment {
                alternative: Some(AlternativeCost::Foretell),
                ..Payment::tap(&swamps[..7])
            })
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    let s = resolve_top(&s);
    let s = name(&s, P0, "Bear");
    let s = advance_until(&s, |s| s.pending.is_none() && s.stack.is_empty());
    assert_eq!(returned(&s), 3);
}

/// Dream Devourer and Cosmos Charger: with both, a card without foretell
/// can be foretold on the opponent's turn for {1}, and the Devourer gets
/// +2/+0.
#[test]
fn dream_devourer_and_cosmos_charger_foretell() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[DREAM_DEVOURER, COSMOS_CHARGER, ISLAND])
        .hand(P0, &[GRIZZLY_BEARS])
        .build();
    let s = apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap();
    let devourer = s.find_on_battlefield(P0, &DREAM_DEVOURER).unwrap();
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let island = s.find_on_battlefield(P0, &ISLAND).unwrap();
    let s = apply(
        &s,
        GameAction::Foretell {
            player: P0,
            card: bears,
            payment: Payment::tap(&[island]),
        },
        &ApplyFlags::NONE,
    )
    .expect("{1}, on any turn");
    let s = resolve_top(&s);
    assert_eq!(s.power(devourer), Some(2));
}

/// Grim Draugr: {1}{S}: +1/+0 and menace until end of turn.
#[test]
fn grim_draugr_pumps_with_snow() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIM_DRAUGR, SWAMP, SNOW_COVERED_SWAMP])
        .build();
    let draugr = s.find_on_battlefield(P0, &GRIM_DRAUGR).unwrap();
    let lands = s
        .permanents()
        .filter(|o| o.card.is_land())
        .map(|o| o.id)
        .collect::<Vec<_>>();
    let s = resolve_top(&activate(&s, P0, draugr, 0, vec![], Payment::tap(&lands)).unwrap());
    assert_eq!(s.power(draugr), Some(4));
    assert!(s.has_keyword(draugr, Keyword::Menace));
}

/// Hailstorm Valkyrie: {S}{S}: +2/+2 until end of turn.
#[test]
fn hailstorm_valkyrie_pumps_with_snow() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[HAILSTORM_VALKYRIE, SNOW_COVERED_SWAMP, SNOW_COVERED_SWAMP],
        )
        .build();
    let valkyrie = s.find_on_battlefield(P0, &HAILSTORM_VALKYRIE).unwrap();
    let lands = s
        .permanents()
        .filter(|o| o.card.is_land())
        .map(|o| o.id)
        .collect::<Vec<_>>();
    let i = ability_index(&s, valkyrie, "+2/+2");
    let s = resolve_top(&activate(&s, P0, valkyrie, i, vec![], Payment::tap(&lands)).unwrap());
    assert_eq!(
        (s.power(valkyrie), s.toughness(valkyrie)),
        (Some(4), Some(4))
    );
}

/// Blood on the Snow: destroy all creatures, then return a creature card
/// with mana value at most the {S} spent.
#[test]
fn blood_on_the_snow_returns_by_snow() {
    let s = Scenario::new()
        .hand(P0, &[BLOOD_ON_THE_SNOW])
        .battlefield(
            P0,
            &[
                SNOW_COVERED_SWAMP,
                SNOW_COVERED_SWAMP,
                SWAMP,
                SWAMP,
                SWAMP,
                SWAMP,
            ],
        )
        .battlefield(P1, &[GRIZZLY_BEARS])
        .graveyard(P0, &[CRAW_WURM, BEAR_CUB])
        .build();
    let lands = s
        .permanents()
        .filter(|o| o.card.is_land())
        .map(|o| o.id)
        .collect::<Vec<_>>();
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &BLOOD_ON_THE_SNOW,
        vec![],
        Payment::tap(&lands),
        Some(0),
    ));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = &s.pending
    else {
        panic!("expected a card choice: {:?}", s.pending);
    };
    let names: Vec<String> = candidates
        .iter()
        .map(|id| s.object(*id).unwrap().card.name.clone())
        .collect();
    assert_eq!(names, vec!["Bear Cub".to_string()], "mana value 2 or less");
}

/// Draugr Necromancer: an opponent's creature that would die is exiled with
/// an ice counter; its controller's opponent may cast it, spending snow
/// mana as though it were any color.
#[test]
fn draugr_necromancer_casts_iced_cards() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[DRAUGR_NECROMANCER, SNOW_COVERED_SWAMP, SNOW_COVERED_SWAMP],
        )
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let iced = *s.exile.last().unwrap();
    assert_eq!(
        s.object(iced)
            .unwrap()
            .counter(&CounterKind::Named("ice".into())),
        1
    );
    let swamps = s.find_all_on_battlefield(P0, &SNOW_COVERED_SWAMP);
    let s = resolve_top(
        &cast_from(&s, P0, iced, vec![], Payment::tap(&swamps))
            .expect("snow black mana pays {1}{G}"),
    );
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

// ---------------------------------------------------------------------------
// Exact wording and rulings

/// Dream Devourer: a card it foretells costs its mana cost less {2} (generic
/// only), and stays castable for that after the Devourer is gone.
#[test]
fn dream_devourer_foretold_cost_survives_the_devourer() {
    let s = Scenario::new()
        .battlefield(P0, &[DREAM_DEVOURER, ISLAND, ISLAND, MOUNTAIN, FOREST])
        .hand(P0, &[GRIZZLY_BEARS, LIGHTNING_BOLT])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let devourer = s.find_on_battlefield(P0, &DREAM_DEVOURER).unwrap();
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let s = act(
        &s,
        GameAction::Foretell {
            player: P0,
            card: bears,
            payment: Payment::tap(&islands),
        },
    );
    let s = settle(&s);
    // Remove the Devourer.
    let s = cast_from(
        &s,
        P0,
        s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap(),
        vec![Target::Object(devourer)],
        Payment::tap(&[mountain]),
    )
    .unwrap();
    let s = settle(&s);
    assert!(s.find_on_battlefield(P0, &DREAM_DEVOURER).is_none());
    let foretold = exiled(&s, &GRIZZLY_BEARS);
    let mut g = Game { s };
    g.advance_to(3, Step::PrecombatMain);
    let s = g.s;
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let foretell = |land: ObjectId| Payment {
        alternative: Some(AlternativeCost::Foretell),
        ..Payment::tap(&[land])
    };
    // {1}{G} less {2} is {G}: the generic part only, so Red can't pay it.
    assert!(cast_from(&s, P0, foretold, vec![], foretell(mountain)).is_err());
    let s = settle(&cast_from(&s, P0, foretold, vec![], foretell(forest)).unwrap());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// Blood on the Snow: the second mode destroys planeswalkers only, and can
/// return a planeswalker card.
#[test]
fn blood_on_the_snow_destroys_planeswalkers_and_returns_one() {
    let s = Scenario::new()
        .hand(P0, &[BLOOD_ON_THE_SNOW])
        .battlefield(
            P0,
            &[
                SNOW_COVERED_SWAMP,
                SNOW_COVERED_SWAMP,
                SNOW_COVERED_SWAMP,
                SWAMP,
                SWAMP,
                SWAMP,
            ],
        )
        .battlefield(P0, &[JACE_BELEREN])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .graveyard(P0, &[JACE_MEMORY_ADEPT, CRAW_WURM])
        .build();
    let lands = s
        .permanents()
        .filter(|o| o.card.is_land())
        .map(|o| o.id)
        .collect::<Vec<_>>();
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &BLOOD_ON_THE_SNOW,
        vec![],
        Payment::tap(&lands),
        Some(1),
    ));
    assert!(s.find_on_battlefield(P0, &JACE_BELEREN).is_none());
    assert!(
        s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some(),
        "creatures stay"
    );
    // Three {S}: mana value 3 or less, so Jace, Memory Adept (4) is out;
    // use the Jace we just lost (mana value 3).
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = &s.pending
    else {
        panic!("expected a card choice: {:?}", s.pending);
    };
    let names: Vec<String> = candidates
        .iter()
        .map(|id| s.object(*id).unwrap().card.name.clone())
        .collect();
    assert!(names.contains(&"Jace Beleren".to_string()), "{names:?}");
    assert!(!names.contains(&"Craw Wurm".to_string()), "mana value 6");
    let jace = candidates
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.name == "Jace Beleren")
        .unwrap();
    let s = settle(&choose(&s, P0, vec![jace]));
    assert!(s.find_on_battlefield(P0, &JACE_BELEREN).is_some());
}

/// Draugr Necromancer: only an opponent's nontoken creatures are exiled
/// instead of dying.
#[test]
fn draugr_necromancer_ignores_your_creatures_and_tokens() {
    let s = Scenario::new()
        .battlefield(P0, &[DRAUGR_NECROMANCER, GRIZZLY_BEARS])
        .permanent(
            P1,
            cards::token(&cards::token_ids::BIRD_1_1_BLUE_FLYING).unwrap(),
        )
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let bird = s.find_on_battlefield_named(P1, "Bird Token").unwrap();
    let s = cast_settle(&s, &LIGHTNING_BOLT, vec![Target::Object(bears)]);
    assert!(
        s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some(),
        "your creature dies"
    );
    assert!(s.exile.is_empty());
    let s = cast_settle(&s, &LIGHTNING_BOLT, vec![Target::Object(bird)]);
    assert!(s.find_on_battlefield_named(P1, "Bird Token").is_none());
    assert!(s.exile.is_empty(), "a token isn't exiled with a counter");
}

/// Skemfar Avenger: neither the Avenger itself nor an Elf token dying draws.
#[test]
fn skemfar_avenger_ignores_itself_and_tokens() {
    let elf_token = CardDefinition::creature_token("Elf", &[Color::Green], &["Elf"], 1, 1);
    let s = Scenario::new()
        .battlefield(P0, &[SKEMFAR_AVENGER])
        .permanent(P0, elf_token)
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Red, 2)
        .build();
    let avenger = s.find_on_battlefield(P0, &SKEMFAR_AVENGER).unwrap();
    let token = s.find_on_battlefield_named(P0, "Elf Token").unwrap();
    let s = cast_settle(&s, &LIGHTNING_BOLT, vec![Target::Object(token)]);
    assert_eq!(s.player(P0).hand.len(), 1, "a token: no draw");
    assert_eq!(s.player(P0).life, 20);
    let s = cast_settle(&s, &LIGHTNING_BOLT, vec![Target::Object(avenger)]);
    assert_eq!(s.player(P0).hand.len(), 0, "itself: no draw");
    assert_eq!(s.player(P0).life, 20);
}

// ---------------------------------------------------------------------------
// Exact wording and rulings

/// Elderfang Ritualist: "another" Elf card: its own card is no target.
#[test]
fn elderfang_ritualist_cannot_return_itself() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT])
        .battlefield(P0, &[ELDERFANG_RITUALIST])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 1)
        .build();
    let ritualist = s.find_on_battlefield(P0, &ELDERFANG_RITUALIST).unwrap();
    let s = cast_settle(&s, &LIGHTNING_BOLT, vec![Target::Object(ritualist)]);
    assert!(s.stack.is_empty() && s.pending.is_none(), "no legal target");
    assert!(s.find_in_graveyard(P0, &ELDERFANG_RITUALIST).is_some());
    assert!(s.find_in_hand(P0, &ELDERFANG_RITUALIST).is_none());
}

/// Thornmantle Striker: with fewer Elves than counters only that many are
/// removed, and the controller picks the kinds.
#[test]
fn thornmantle_striker_removes_at_most_the_elf_count_of_the_chosen_kinds() {
    let s = Scenario::new()
        .hand(P0, &[THORNMANTLE_STRIKER])
        .battlefield(P1, &[SERRA_ANGEL])
        .counters(P1, &SERRA_ANGEL, CounterKind::PlusOnePlusOne, 2)
        .counters(P1, &SERRA_ANGEL, CounterKind::Named("ice".into()), 2)
        .mana(P0, ManaType::Black, 5)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &THORNMANTLE_STRIKER,
        vec![],
        Payment::from_pool(),
    ));
    let s = if matches!(s.pending, Some(Decision::TriggerMode { .. })) {
        option(&s, P0, 0)
    } else {
        s
    };
    // Only the Striker itself is an Elf: X = 1.
    let mut s = settle_targets(s, vec![Target::Object(angel)]);
    let mut guard = 0;
    while s.pending.is_some() && guard < 4 {
        s = option(&s, P0, 0);
        s = settle(&s);
        guard += 1;
    }
    let total: u32 = s.object(angel).unwrap().counters.values().sum();
    assert_eq!(total, 3, "one of four counters removed");
}

/// Skemfar Avenger: "another nontoken Elf or Berserker you control dies" is
/// any such permanent, a noncreature changeling artifact too.
#[test]
fn skemfar_avenger_draws_when_a_noncreature_elf_dies() {
    let shatter = CardDefinition::instant(OracleId::new("sweep-shatter"), "Sweep Shatter", "{0}")
        .spell(
            vec![TargetSpec::permanent()],
            Effect::Destroy(Objects::Target(0)),
        );
    let s = Scenario::new()
        .battlefield(P0, &[SKEMFAR_AVENGER, FIRDOCH_CORE])
        .card_in_hand(P0, shatter)
        .unknown_library(P0, 5)
        .build();
    let core = s.find_on_battlefield(P0, &FIRDOCH_CORE).unwrap();
    let s = cast(
        &s,
        P0,
        &OracleId::new("sweep-shatter"),
        vec![Target::Object(core)],
        Payment::default(),
    );
    let s = resolve_top(&s);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P0).life, 19);
}

/// Rule 701.17c: a milled card sent to exile instead still counts.
#[test]
fn renegade_reaper_finds_an_angel_milled_into_exile() {
    let s = Scenario::new()
        .hand(P0, &[RENEGADE_REAPER])
        .battlefield(P1, &[REST_IN_PEACE])
        .library(P0, &[SERRA_ANGEL, FOREST, ISLAND, SWAMP])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = cast(&s, P0, &RENEGADE_REAPER, vec![], Payment::from_pool());
    assert_eq!(resolve_top(&resolve_top(&s)).player(P0).life, 24);
}

/// Dream Devourer on a card with {X} in its cost: {X} less {2} is worked out
/// once X is chosen, so X is 2 for nothing and 3 for {1}.
#[test]
fn dream_devourer_reduces_an_x_cost_once_x_is_chosen() {
    let s = Scenario::new()
        .battlefield(P0, &[DREAM_DEVOURER, ISLAND, ISLAND])
        .hand(P0, &[STONECOIL_SERPENT])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let s = act(
        &s,
        GameAction::Foretell {
            player: P0,
            card: s.find_in_hand(P0, &STONECOIL_SERPENT).unwrap(),
            payment: Payment::tap(&islands),
        },
    );
    let mut g = Game { s: settle(&s) };
    g.advance_to(3, Step::PrecombatMain);
    let s = g.s;
    let serpent = exiled(&s, &STONECOIL_SERPENT);
    let foretell = |x: u32, lands: usize| {
        let payment = Payment {
            alternative: Some(AlternativeCost::Foretell),
            ..Payment::tap(&islands[..lands])
        };
        let cast = GameAction::cast(P0, serpent).x(x).payment(payment);
        apply(&s, cast.build(), &ApplyFlags::NONE).map(|s| {
            let s = resolve_top(&s);
            pt(&s, bf(&s, P0, &STONECOIL_SERPENT))
        })
    };
    assert_eq!(foretell(2, 0).unwrap(), (Some(2), Some(2)));
    assert!(foretell(3, 0).is_err());
    assert_eq!(foretell(3, 1).unwrap(), (Some(3), Some(3)));
    assert_eq!(foretell(4, 2).unwrap(), (Some(4), Some(4)));
}

/// Dream Devourer: a foretold split card costs, for the half cast, that
/// half's mana cost less {2}, its X too.
#[test]
fn dream_devourers_foretell_cost_is_the_half_cast() {
    let s = Scenario::new()
        .battlefield(P0, &[DREAM_DEVOURER, ISLAND, ISLAND, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[EXPANSION_EXPLOSION])
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .build();
    let card = s.find_in_hand(P0, &EXPANSION_EXPLOSION).unwrap();
    let lands = s.find_all_on_battlefield(P0, &ISLAND);
    let foretell = GameAction::Foretell {
        player: P0,
        card,
        payment: Payment::tap(&lands),
    };
    let mut g = Game {
        s: settle(&act(&s, foretell)),
    };
    g.advance_to(3, Step::PrecombatMain);
    let s = g.s;
    let card = exiled(&s, &EXPANSION_EXPLOSION);
    let lands: Vec<ObjectId> = [&ISLAND, &MOUNTAIN]
        .into_iter()
        .flat_map(|land| s.find_all_on_battlefield(P0, land))
        .collect();
    // {X}{U}{U}{R}{R} less {2}: X = 2 for the four lands, not 3.
    let cast = |x: u32| {
        let payment = Payment {
            alternative: Some(AlternativeCost::Foretell),
            ..Payment::tap(&lands)
        };
        let explosion = GameAction::cast(P0, card)
            .half(SplitHalf::Right)
            .targets(vec![Target::Player(P1), Target::Player(P0)])
            .x(x)
            .payment(payment);
        apply(&s, explosion.build(), &ApplyFlags::NONE)
    };
    assert!(cast(3).is_err());
    let s = resolve_stack(&cast(2).unwrap());
    assert_eq!(s.player(P1).life, 18);
}
