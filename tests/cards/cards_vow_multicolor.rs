//! Behaviour tests for the multicolored Innistrad: Crimson Vow (VOW) cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

// ---------------------------------------------------------------------------
// Helpers

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn cast_and_settle(s: &GameState, card: &OracleId, targets: Vec<Target>) -> GameState {
    settle(&cast(s, P0, card, targets, Payment::from_pool()))
}

fn targets(s: &GameState, targets: Vec<Target>) -> GameState {
    assert!(
        matches!(s.pending, Some(Decision::TriggerTargets { .. })),
        "expected trigger targets, got {:?}",
        s.pending
    );
    settle(&choose_targets(s, P0, targets))
}

fn named(s: &GameState, player: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == player && o.card.name == name)
        .count()
}

fn in_exile(s: &GameState, name: &str) -> bool {
    s.exile
        .iter()
        .any(|id| s.object(*id).unwrap().card.name == name)
}

fn attackers(s: &GameState) -> Vec<ObjectId> {
    s.objects_matching(&ObjectFilter::creature().attacking(), P0, None)
}

fn disturb(targets: Vec<Target>) -> (Vec<Target>, Payment) {
    (
        targets,
        Payment {
            alternative: Some(AlternativeCost::Disturb),
            ..Payment::from_pool()
        },
    )
}

// ---------------------------------------------------------------------------
// Cards

/// Ancient Lumberknot: creatures with toughness greater than power assign
/// combat damage equal to their toughness.
#[test]
fn ancient_lumberknot_assigns_damage_by_toughness() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ANCIENT_LUMBERKNOT, HILL_GIANT])
        .build();
    let knot = s.find_on_battlefield(P0, &ANCIENT_LUMBERKNOT).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let s = attack(&s, P0, &[knot, giant], P1);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    // 4 (toughness of the 1/4) + 3 (the Giant's power).
    assert_eq!(s.player(P1).life, 13);
}

/// Anje: a Blood token when she or another Vampire enters (once each turn);
/// {2}, sacrifice another creature or a Blood token: drain 2.
#[test]
fn anje_makes_blood_once_each_turn_and_drains() {
    let s = Scenario::new()
        .hand(P0, &[ANJE_MAID_OF_DISHONOR, VAMPIRE_INTERLOPER])
        .mana(P0, ManaType::Black, 5)
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = cast_and_settle(&s, &ANJE_MAID_OF_DISHONOR, vec![]);
    assert_eq!(named(&s, P0, "Blood Token"), 1);
    let s = cast_and_settle(&s, &VAMPIRE_INTERLOPER, vec![]);
    assert_eq!(named(&s, P0, "Blood Token"), 1, "only once each turn");

    let s = Scenario::new()
        .battlefield(P0, &[ANJE_MAID_OF_DISHONOR, GRIZZLY_BEARS])
        .permanent(P0, cards::token(&cards::token_ids::BLOOD).unwrap())
        .mana(P0, ManaType::Red, 4)
        .build();
    let anje = s.find_on_battlefield(P0, &ANJE_MAID_OF_DISHONOR).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let blood = s.find_on_battlefield_named(P0, "Blood Token").unwrap();
    let i = ability_index(&s, anje, "Each opponent loses 2 life");
    let pay_with = |id| Payment {
        additional: vec![AdditionalCost::Sacrifice(id)],
        ..Payment::from_pool()
    };
    assert!(activate(&s, P0, anje, i, vec![], pay_with(anje)).is_err());
    let a = settle(&activate(&s, P0, anje, i, vec![], pay_with(blood)).unwrap());
    assert_eq!((a.player(P1).life, a.player(P0).life), (18, 22));
    let b = settle(&activate(&s, P0, anje, i, vec![], pay_with(bears)).unwrap());
    assert_eq!((b.player(P1).life, b.player(P0).life), (18, 22));
}

/// Bloodtithe Harvester: a Blood token; sacrifice for -X/-X, X twice the
/// Blood tokens you control.
#[test]
fn bloodtithe_harvester_shrinks_by_blood_tokens() {
    let s = Scenario::new()
        .hand(P0, &[BLOODTITHE_HARVESTER])
        .battlefield(P1, &[HILL_GIANT, SERRA_ANGEL])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = cast_and_settle(&s, &BLOODTITHE_HARVESTER, vec![]);
    assert_eq!(named(&s, P0, "Blood Token"), 1);
    let h = s.find_on_battlefield(P0, &BLOODTITHE_HARVESTER).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    // Summoning sick: it can't {T} yet.
    let i = ability_index(&s, h, "Target creature gets -X/-X");
    assert!(
        activate(
            &s,
            P0,
            h,
            i,
            vec![Target::Object(giant)],
            Payment::from_pool()
        )
        .is_err()
    );

    let s = Scenario::new()
        .battlefield(P0, &[BLOODTITHE_HARVESTER])
        .permanent(P0, cards::token(&cards::token_ids::BLOOD).unwrap())
        .permanent(P0, cards::token(&cards::token_ids::BLOOD).unwrap())
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let h = s.find_on_battlefield(P0, &BLOODTITHE_HARVESTER).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = settle(
        &activate(
            &s,
            P0,
            h,
            i,
            vec![Target::Object(giant)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none(), "-4/-4");
    assert!(s.find_on_battlefield(P0, &BLOODTITHE_HARVESTER).is_none());
}

/// Edgar, Charmed Groom: other Vampires get +1/+1; dying, it returns
/// transformed; the Coffin makes Vampires and transforms back.
#[test]
fn edgar_returns_as_a_coffin_and_transforms_back() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[EDGAR_CHARMED_GROOM_EDGAR_MARKOVS_COFFIN, VAMPIRE_INTERLOPER],
        )
        .hand(P0, &[SUNGOLD_BARRAGE])
        .mana(P0, ManaType::White, 3)
        .build();
    let edgar = s
        .find_on_battlefield(P0, &EDGAR_CHARMED_GROOM_EDGAR_MARKOVS_COFFIN)
        .unwrap();
    let vampire = s.find_on_battlefield(P0, &VAMPIRE_INTERLOPER).unwrap();
    assert_eq!(s.power(vampire), Some(3));
    assert_eq!(s.power(edgar), Some(4), "not itself");
    let s = cast_and_settle(&s, &SUNGOLD_BARRAGE, vec![Target::Object(edgar)]);
    let coffin = s
        .find_on_battlefield(P0, &EDGAR_CHARMED_GROOM_EDGAR_MARKOVS_COFFIN)
        .unwrap();
    assert_eq!(face_name(&s, coffin), "Edgar Markov's Coffin");

    // The third bloodline counter flips it back.
    let s = Scenario::new()
        .battlefield_transformed(P0, &[EDGAR_CHARMED_GROOM_EDGAR_MARKOVS_COFFIN])
        .counters(
            P0,
            &EDGAR_CHARMED_GROOM_EDGAR_MARKOVS_COFFIN,
            CounterKind::Named("bloodline".into()),
            2,
        )
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    let s = settle(&s);
    assert_eq!(named(&s, P0, "Vampire Token"), 1);
    let coffin = s
        .find_on_battlefield(P0, &EDGAR_CHARMED_GROOM_EDGAR_MARKOVS_COFFIN)
        .unwrap();
    assert_eq!(face_name(&s, coffin), "Edgar, Charmed Groom");
    assert!(s.object(coffin).unwrap().counters.is_empty());
}

/// Eruth: drawing exiles the top two cards instead; you may play them this
/// turn.
#[test]
fn eruth_exiles_instead_of_drawing() {
    let s = Scenario::new()
        .battlefield(P0, &[ERUTH_TORMENTED_PROPHET])
        .hand(P0, &[WEDDING_INVITATION])
        .library(P0, &[FOREST, GRIZZLY_BEARS, SWAMP])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = cast_and_settle(&s, &WEDDING_INVITATION, vec![]);
    assert_eq!(s.player(P0).hand.len(), 0, "nothing was drawn");
    assert!(in_exile(&s, "Forest") && in_exile(&s, "Grizzly Bears"));
    let forest = exiled(&s, &FOREST);
    let s = act(&s, GameAction::play_land(P0, forest).build());
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
}

/// Grolnok: a Frog attacking mills three; permanent cards milled are exiled
/// with croak counters and playable.
#[test]
fn grolnok_exiles_milled_permanents_with_croak_counters() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GROLNOK_THE_OMNIVORE])
        .library(P0, &[FOREST, LIGHTNING_BOLT, GRIZZLY_BEARS, SWAMP])
        .build();
    let grolnok = s.find_on_battlefield(P0, &GROLNOK_THE_OMNIVORE).unwrap();
    let s = settle(&attack(&s, P0, &[grolnok], P1));
    let s = settle(&s);
    // The Bolt stays in the graveyard; the Forest and the Bears are exiled.
    assert!(s.find_in_graveyard(P0, &LIGHTNING_BOLT).is_some());
    assert!(in_exile(&s, "Forest") && in_exile(&s, "Grizzly Bears"));
    let forest = exiled(&s, &FOREST);
    assert_eq!(
        s.object(forest)
            .unwrap()
            .counters
            .get(&CounterKind::Named("croak".into())),
        Some(&1)
    );
}

/// Markov Purifier: lifelink; at your end step, if you gained life, pay {2} to
/// draw.
#[test]
fn markov_purifier_draws_after_gaining_life() {
    let build = || {
        Scenario::new()
            .battlefield(P0, &[MARKOV_PURIFIER, PLAINS, PLAINS])
            .hand(P0, &[SACRED_FIRE])
            .unknown_library(P0, 3)
            .mana(P0, ManaType::Red, 1)
            .mana(P0, ManaType::White, 1)
            .build()
    };
    let to_prompt = |s: &GameState| {
        let s = cast_and_settle(s, &SACRED_FIRE, vec![Target::Player(P1)]);
        advance_until(&s, |s| {
            matches!(
                s.pending,
                Some(Decision::EffectChoice {
                    choice: EffectChoice::PayCost { .. },
                    ..
                })
            )
        })
    };
    let s = to_prompt(&build());
    let lands = s.find_all_on_battlefield(P0, &PLAINS);
    let paid = pay(&s, P0, Some(Payment::tap(&lands)));
    assert_eq!(paid.player(P0).hand.len(), 1);
    let declined = pay(&s, P0, None);
    assert_eq!(declined.player(P0).hand.len(), 0);

    // No life gained: no prompt at all.
    let s = Scenario::new().battlefield(P0, &[MARKOV_PURIFIER]).build();
    let s = through_end_step(&s);
    assert!(s.pending.is_none());
}

/// Markov Waltzer: up to two creatures get +1/+0 at the beginning of combat.
#[test]
fn markov_waltzer_pumps_up_to_two_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[MARKOV_WALTZER, GRIZZLY_BEARS, SAVANNAH_LIONS])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(giant)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = targets(&s, vec![Target::Object(bears), Target::Object(lions)]);
    assert_eq!(s.power(bears), Some(3));
    assert_eq!(s.power(lions), Some(3));
}

/// Old Rutstein: mill a card; a land makes a Treasure, a creature an Insect,
/// anything else a Blood token.
#[test]
fn old_rutstein_rewards_the_milled_card() {
    for (top, name) in [
        (FOREST, "Treasure Token"),
        (GRIZZLY_BEARS, "Insect Token"),
        (LIGHTNING_BOLT, "Blood Token"),
    ] {
        let s = Scenario::new()
            .hand(P0, &[OLD_RUTSTEIN])
            .library(P0, &[top.clone(), ISLAND])
            .mana(P0, ManaType::Black, 1)
            .mana(P0, ManaType::Green, 1)
            .mana(P0, ManaType::Red, 1)
            .build();
        let s = cast_and_settle(&s, &OLD_RUTSTEIN, vec![]);
        for other in ["Treasure Token", "Insect Token", "Blood Token"] {
            let expect = usize::from(other == name);
            assert_eq!(named(&s, P0, other), expect, "{top:?}: {other}");
        }
    }
}

/// Olivia, Crimson Bride: returns a creature tapped and attacking that's
/// exiled if you control no legendary Vampire.
#[test]
fn olivia_reanimates_attackers_that_depend_on_a_legendary_vampire() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[OLIVIA_CRIMSON_BRIDE])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[SUNGOLD_BARRAGE])
        .mana(P0, ManaType::White, 3)
        .build();
    let olivia = s.find_on_battlefield(P0, &OLIVIA_CRIMSON_BRIDE).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = attack(&s, P0, &[olivia], P1);
    let s = targets(&s, vec![Target::Object(bears)]);
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(s.object(bears).unwrap().tapped);
    assert!(attackers(&s).contains(&bears));
    // Olivia dies: the Bears are exiled.
    let s = cast_and_settle(&s, &SUNGOLD_BARRAGE, vec![Target::Object(olivia)]);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(in_exile(&s, "Grizzly Bears"));
}

/// Runo Stromkirk: puts a creature card from your graveyard on top; at upkeep
/// reveals the top card and transforms for a mana value 6 or greater creature.
#[test]
fn runo_transforms_on_a_big_creature_and_krothuss_copies_attackers() {
    let s = Scenario::new()
        .hand(P0, &[RUNO_STROMKIRK_KROTHUSS_LORD_OF_THE_DEEP])
        .graveyard(P0, &[SHIVAN_DRAGON, FOREST])
        .unknown_library(P0, 4)
        .unknown_library(P1, 4)
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Black, 1)
        .build();
    let dragon = s.find_in_graveyard(P0, &SHIVAN_DRAGON).unwrap();
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let s = cast_and_settle(&s, &RUNO_STROMKIRK_KROTHUSS_LORD_OF_THE_DEEP, vec![]);
    // Only a creature card is a target.
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(forest)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = targets(&s, vec![Target::Object(dragon)]);
    let top = *s.player(P0).library.first().unwrap();
    assert_eq!(s.object(top).unwrap().card.name, "Shivan Dragon");
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    let s = settle(&s);
    // They look at the card before saying whether they reveal it.
    let top = s.player(P0).library[0];
    assert!(s.visible_to(top, P0) && !s.visible_to(top, P1));
    let s = option(&s, P0, 1);
    let runo = s
        .find_on_battlefield(P0, &RUNO_STROMKIRK_KROTHUSS_LORD_OF_THE_DEEP)
        .unwrap();
    assert_eq!(face_name(&s, runo), "Krothuss, Lord of the Deep");

    // Krothuss: a tapped and attacking copy of another attacker.
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield_transformed(P0, &[RUNO_STROMKIRK_KROTHUSS_LORD_OF_THE_DEEP])
        .battlefield(P0, &[HILL_GIANT])
        .build();
    let krothuss = s
        .find_on_battlefield(P0, &RUNO_STROMKIRK_KROTHUSS_LORD_OF_THE_DEEP)
        .unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let s = attack(&s, P0, &[krothuss, giant], P1);
    let s = targets(&s, vec![Target::Object(giant)]);
    assert_eq!(named(&s, P0, "Hill Giant"), 2);
    let token = s
        .find_all_on_battlefield(P0, &HILL_GIANT)
        .into_iter()
        .find(|id| *id != giant)
        .unwrap();
    assert!(s.object(token).unwrap().tapped);
    assert!(attackers(&s).contains(&token));
}

/// Krothuss: two copies when the target is a Kraken, Leviathan, Octopus or
/// Serpent.
#[test]
fn krothuss_makes_two_copies_of_a_kraken() {
    let kraken = CardDefinition::creature(
        OracleId::new("test-kraken"),
        "Test Kraken",
        "{1}",
        &["Kraken"],
        2,
        2,
    );
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield_transformed(P0, &[RUNO_STROMKIRK_KROTHUSS_LORD_OF_THE_DEEP])
        .permanent(P0, kraken)
        .build();
    let krothuss = s
        .find_on_battlefield(P0, &RUNO_STROMKIRK_KROTHUSS_LORD_OF_THE_DEEP)
        .unwrap();
    let k = s.find_on_battlefield_named(P0, "Test Kraken").unwrap();
    let s = attack(&s, P0, &[krothuss, k], P1);
    let s = targets(&s, vec![Target::Object(k)]);
    assert_eq!(named(&s, P0, "Test Kraken"), 3);
}

/// Sigardian Paladin: trample and lifelink after you put a +1/+1 counter on a
/// creature this turn; {1}{G}{W} grants them to a creature with a counter.
#[test]
fn sigardian_paladin_gains_keywords_after_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[SIGARDIAN_PALADIN, GRIZZLY_BEARS])
        .hand(P0, &[HOMESTEAD_COURAGE])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let paladin = s.find_on_battlefield(P0, &SIGARDIAN_PALADIN).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(!s.has_keyword(paladin, Keyword::Trample));
    let i = ability_index(&s, paladin, "gains trample and lifelink");
    // The Bears have no counter yet.
    assert!(
        activate(
            &s,
            P0,
            paladin,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = cast_and_settle(&s, &HOMESTEAD_COURAGE, vec![Target::Object(bears)]);
    assert!(s.has_keyword(paladin, Keyword::Trample));
    assert!(s.has_keyword(paladin, Keyword::Lifelink));
    let s = settle(
        &activate(
            &s,
            P0,
            paladin,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.has_keyword(bears, Keyword::Trample));
    assert!(s.has_keyword(bears, Keyword::Lifelink));
}

/// Vilespawn Spider: mills at upkeep; sacrifices for an Insect per creature
/// card in your graveyard.
#[test]
fn vilespawn_spider_makes_insects_from_the_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[VILESPAWN_SPIDER])
        .graveyard(P0, &[GRIZZLY_BEARS, SAVANNAH_LIONS, FOREST])
        .mana(P0, ManaType::Green, 3)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let spider = s.find_on_battlefield(P0, &VILESPAWN_SPIDER).unwrap();
    let i = ability_index(&s, spider, "Create a 1/1 green Insect");
    let s = settle(&activate(&s, P0, spider, i, vec![], Payment::from_pool()).unwrap());
    // The sacrificed Spider is in the graveyard by then (601.2h).
    assert_eq!(named(&s, P0, "Insect Token"), 3);
    assert!(s.find_on_battlefield(P0, &VILESPAWN_SPIDER).is_none());

    let s = Scenario::new()
        .battlefield(P0, &[VILESPAWN_SPIDER])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    let s = settle(&s);
    assert_eq!(s.player(P0).graveyard.len(), 1);
}

/// Wandering Mind: take a noncreature, nonland card from the top six.
#[test]
fn wandering_mind_finds_a_noncreature_nonland_card() {
    let s = Scenario::new()
        .hand(P0, &[WANDERING_MIND])
        .library(
            P0,
            &[
                FOREST,
                GRIZZLY_BEARS,
                LIGHTNING_BOLT,
                ISLAND,
                SHOCK,
                SWAMP,
                MOUNTAIN,
            ],
        )
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bolt = find_in_library(&s, P0, &LIGHTNING_BOLT).unwrap();
    let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
    let s = cast_and_settle(&s, &WANDERING_MIND, vec![]);
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![bears]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "a creature"
    );
    let s = choose(&s, P0, vec![bolt]);
    assert!(s.find_in_hand(P0, &LIGHTNING_BOLT).is_some());
    assert_eq!(s.player(P0).library.len(), 6);
    let top = *s.player(P0).library.first().unwrap();
    assert_eq!(
        s.object(top).unwrap().card.name,
        "Mountain",
        "the seventh stays on top"
    );
}

/// Brine Comber: a Spirit when it enters or is targeted by an Aura spell;
/// disturb for Brinebound Gift.
#[test]
fn brine_comber_makes_spirits() {
    let s = Scenario::new()
        .hand(P0, &[BRINE_COMBER_BRINEBOUND_GIFT, CRADLE_OF_SAFETY])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = cast_and_settle(&s, &BRINE_COMBER_BRINEBOUND_GIFT, vec![]);
    assert_eq!(named(&s, P0, "Spirit Token"), 1);
    let comber = s
        .find_on_battlefield(P0, &BRINE_COMBER_BRINEBOUND_GIFT)
        .unwrap();
    let s = cast_and_settle(&s, &CRADLE_OF_SAFETY, vec![Target::Object(comber)]);
    assert_eq!(named(&s, P0, "Spirit Token"), 2);

    let s = Scenario::new()
        .graveyard(P0, &[BRINE_COMBER_BRINEBOUND_GIFT])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let card = s
        .find_in_graveyard(P0, &BRINE_COMBER_BRINEBOUND_GIFT)
        .unwrap();
    let (targets, payment) = disturb(vec![Target::Object(bears)]);
    let s = settle(&cast_from(&s, P0, card, targets, payment).unwrap());
    assert_eq!(named(&s, P0, "Spirit Token"), 1, "when the Aura enters");
}

/// Child of the Pack: makes Wolves; at night it's Savage Packmate with trample
/// and an anthem.
#[test]
fn child_of_the_pack_makes_wolves_and_turns_into_a_packmate() {
    let s = Scenario::new()
        .battlefield(P0, &[CHILD_OF_THE_PACK_SAVAGE_PACKMATE])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Green, 2)
        .build();
    let child = s
        .find_on_battlefield(P0, &CHILD_OF_THE_PACK_SAVAGE_PACKMATE)
        .unwrap();
    let i = ability_index(&s, child, "Create a 2/2 green Wolf");
    let s = settle(&activate(&s, P0, child, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(named(&s, P0, "Wolf Token"), 1);

    let s = Scenario::new()
        .day_night(DayNight::Night)
        .battlefield_transformed(P0, &[CHILD_OF_THE_PACK_SAVAGE_PACKMATE])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .build();
    let packmate = s
        .find_on_battlefield(P0, &CHILD_OF_THE_PACK_SAVAGE_PACKMATE)
        .unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(
        (s.power(packmate), s.toughness(packmate)),
        (Some(5), Some(5))
    );
    assert!(s.has_keyword(packmate, Keyword::Trample));
    assert_eq!(s.power(bears), Some(3));
    assert_eq!(s.power(packmate), Some(5), "not itself");
}

/// Dorothea: sacrificed at end of combat after attacking; Dorothea's
/// Retribution gives a creature a tapped and attacking Spirit.
#[test]
fn dorothea_is_sacrificed_and_her_aura_makes_spirits() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[DOROTHEA_VENGEFUL_VICTIM_DOROTHEAS_RETRIBUTION])
        .build();
    let d = s
        .find_on_battlefield(P0, &DOROTHEA_VENGEFUL_VICTIM_DOROTHEAS_RETRIBUTION)
        .unwrap();
    let s = attack(&s, P0, &[d], P1);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(s.player(P1).life, 16);
    assert!(
        s.find_on_battlefield(P0, &DOROTHEA_VENGEFUL_VICTIM_DOROTHEAS_RETRIBUTION)
            .is_none()
    );

    let s = Scenario::new()
        .graveyard(P0, &[DOROTHEA_VENGEFUL_VICTIM_DOROTHEAS_RETRIBUTION])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let card = s
        .find_in_graveyard(P0, &DOROTHEA_VENGEFUL_VICTIM_DOROTHEAS_RETRIBUTION)
        .unwrap();
    let (targets, payment) = disturb(vec![Target::Object(bears)]);
    let s = settle(&cast_from(&s, P0, card, targets, payment).unwrap());
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bears], P1);
    let s = settle(&s);
    let spirit = s.find_on_battlefield_named(P0, "Spirit Token").unwrap();
    assert!(s.object(spirit).unwrap().tapped);
    assert_eq!((s.power(spirit), s.toughness(spirit)), (Some(4), Some(4)));
    assert!(attackers(&s).contains(&spirit));
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(
        named(&s, P0, "Spirit Token"),
        0,
        "sacrificed at end of combat"
    );
    assert_eq!(s.player(P1).life, 14, "2 from the Bears, 4 from the Spirit");
}

/// Skull Skaab: exploit, and "Whenever a creature you control exploits a
/// nontoken creature, create a 2/2 black Zombie creature token." (rule
/// 702.110b; it may exploit itself)
#[test]
fn skull_skaab_makes_a_zombie_for_a_nontoken_exploit() {
    let s = Scenario::new()
        .hand(P0, &[SKULL_SKAAB])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .build();
    let s = resolve_top(&cast(&s, P0, &SKULL_SKAAB, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    let me = s.find_on_battlefield(P0, &SKULL_SKAAB).unwrap();
    let s = choose(&s, P0, vec![me]);
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &SKULL_SKAAB).is_some());
    let zombies = s
        .battlefield
        .iter()
        .filter(|id| s.object(**id).unwrap().card.name == "Zombie Token")
        .count();
    assert_eq!(zombies, 1);
}

/// Kaya, Geist Hunter −2: "Until end of turn, if one or more tokens would
/// be created under your control, twice that many of those tokens are
/// created instead." (rules 614.1a, 611.2a): a token maker then makes twice
/// as many.
#[test]
fn kaya_doubles_tokens_until_end_of_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[KAYA_GEIST_HUNTER])
        .graveyard(P0, &[BEAR_CUB, FOREST])
        .counters(P0, &KAYA_GEIST_HUNTER, CounterKind::Loyalty, 10)
        .build();
    let kaya = s.find_on_battlefield(P0, &KAYA_GEIST_HUNTER).unwrap();
    let minus2 = ability_index(&s, kaya, "twice that many");
    let s = resolve_top(&activate(&s, P0, kaya, minus2, vec![], Payment::default()).unwrap());
    // Loyalty abilities once a turn: count the doubling with a token maker
    // instead of −6 this turn.
    let maker = CardDefinition::sorcery(OracleId::new("test-maker"), "Test Maker", "{0}").spell(
        vec![],
        Effect::create_tokens(
            CardDefinition::creature_token("Test Thopter", &[], &["Thopter"], 1, 1),
            3,
        ),
    );
    let s = Scenario::new().card_in_hand(P0, maker).add_to(&s);
    let card = s.find_in_hand_named(P0, "Test Maker").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    let thopters = s
        .battlefield
        .iter()
        .filter(|id| s.object(**id).unwrap().card.name == "Test Thopter")
        .count();
    assert_eq!(thopters, 6);
}

/// Odric, Blood-Cursed: "create X Blood tokens, where X is the number of
/// abilities from among flying, ... found among creatures you control"
/// (rule 702.1: each counted once). A Serra Angel (flying, vigilance) and
/// a Llanowar Elves: two.
#[test]
fn odric_counts_keyword_abilities_among_your_creatures() {
    let s = Scenario::new()
        .hand(P0, &[ODRIC_BLOOD_CURSED])
        .battlefield(P0, &[SERRA_ANGEL, LLANOWAR_ELVES])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::White, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ODRIC_BLOOD_CURSED,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let blood = s
        .battlefield
        .iter()
        .filter(|id| s.object(**id).unwrap().card.name == "Blood Token")
        .count();
    assert_eq!(blood, 2);
}

// ----- Torens, Fist of the Angels --------------------------------------------------------

#[test]
fn torens_makes_a_trained_human_soldier_for_each_creature_spell() {
    let s = Scenario::new()
        .hand(P0, &[GRIZZLY_BEARS, LIGHTNING_BOLT])
        .battlefield(P0, &[TORENS_FIST_OF_THE_ANGELS])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let noncreature = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert!(
        noncreature
            .find_on_battlefield_named(P0, "Human Soldier Token")
            .is_none()
    );
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let soldier = s
        .find_on_battlefield_named(P0, "Human Soldier Token")
        .unwrap();
    assert_eq!((s.power(soldier), s.toughness(soldier)), (Some(1), Some(1)));
    assert!(s.characteristics(soldier).unwrap().abilities.iter().any(|a| {
        matches!(a, Ability::Triggered(t) if t.text.as_deref().is_some_and(|x| x.starts_with("Training")))
    }));
}

/// Rules 701.17c-d: each milled card is looked at, in exile too when
/// something sends it there.
#[test]
fn old_rutstein_looks_at_every_milled_card_wherever_it_went() {
    let milled = |theirs: OracleId| {
        let s = Scenario::new()
            .hand(P0, &[OLD_RUTSTEIN])
            .battlefield(P1, &[theirs])
            .library(P0, &[FOREST, GRIZZLY_BEARS])
            .mana(P0, ManaType::Black, 1)
            .mana(P0, ManaType::Green, 1)
            .mana(P0, ManaType::Red, 1)
            .build();
        let s = cast_and_settle(&s, &OLD_RUTSTEIN, vec![]);
        ["Treasure Token", "Insect Token", "Blood Token"].map(|t| named(&s, P0, t))
    };
    assert_eq!(milled(BRUVAC_THE_GRANDILOQUENT), [1, 1, 0]);
    assert_eq!(milled(REST_IN_PEACE), [1, 0, 0]);
}
