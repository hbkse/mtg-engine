//! Behaviour tests for the multicolored Theros Beyond Death (THB) cards, each
//! checked against its oracle text.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// Pays an escape cost from the pool, exiling `exiled` (rule 702.138a).
fn escape_paying(exiled: &[ObjectId]) -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Escape),
        additional: exiled.iter().map(|id| AdditionalCost::Exile(*id)).collect(),
        ..Payment::from_pool()
    }
}

/// The cards in P0's graveyard other than `but`, the first `n` of them.
fn escape_others(s: &GameState, but: ObjectId, n: usize) -> Vec<ObjectId> {
    let others: Vec<ObjectId> = s
        .player(P0)
        .graveyard
        .iter()
        .copied()
        .filter(|id| *id != but)
        .collect();
    others[..n].to_vec()
}

/// Escapes `card` from P0's graveyard with `n` other cards exiled, then
/// resolves the stack while nothing is asked.
fn escape_and_resolve(s: &GameState, card: &OracleId, n: usize, targets: Vec<Target>) -> GameState {
    let id = s.find_in_graveyard(P0, card).expect("in the graveyard");
    let exiled = escape_others(s, id, n);
    let mut s =
        cast_from(s, P0, id, targets, escape_paying(&exiled)).unwrap_or_else(|e| panic!("{e}"));
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

const ESCAPE_FILLER: [OracleId; 8] = [
    FOREST, ISLAND, SWAMP, MOUNTAIN, FOREST, ISLAND, SWAMP, MOUNTAIN,
];

/// Kroxa, Titan of Death's Hunger: sacrificed unless it escaped; "each
/// opponent discards a card, then each opponent who didn't discard a
/// nonland card this way loses 3 life."
#[test]
fn kroxa_is_sacrificed_unless_it_escaped() {
    let s = Scenario::new()
        .hand(P0, &[KROXA_TITAN_OF_DEATHS_HUNGER])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let mut s = cast(
        &s,
        P0,
        &KROXA_TITAN_OF_DEATHS_HUNGER,
        vec![],
        Payment::from_pool(),
    );
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    assert!(
        s.find_on_battlefield(P0, &KROXA_TITAN_OF_DEATHS_HUNGER)
            .is_none()
    );
    assert!(
        s.find_in_graveyard(P0, &KROXA_TITAN_OF_DEATHS_HUNGER)
            .is_some()
    );
}

#[test]
fn kroxa_escaped_stays_and_punishes_a_land_discard() {
    let s = Scenario::new()
        .hand(P1, &[FOREST])
        .graveyard(P0, &[KROXA_TITAN_OF_DEATHS_HUNGER])
        .graveyard(P0, &ESCAPE_FILLER[..5])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Red, 2)
        .build();
    let life = s.player(P1).life;
    let mut s = escape_and_resolve(&s, &KROXA_TITAN_OF_DEATHS_HUNGER, 5, vec![]);
    if s.pending.is_some() {
        let forest = s.find_in_hand(P1, &FOREST).unwrap();
        s = choose(&s, P1, vec![forest]);
        while !s.stack.is_empty() && s.pending.is_none() {
            s = resolve_top(&s);
        }
    }
    assert!(
        s.find_on_battlefield(P0, &KROXA_TITAN_OF_DEATHS_HUNGER)
            .is_some()
    );
    assert!(s.find_in_graveyard(P1, &FOREST).is_some(), "discarded");
    assert_eq!(s.player(P1).life, life - 3, "a land: loses 3");
}

/// Uro, Titan of Nature's Wrath: escaped, it stays; you gain 3, draw, and
/// may put a land from your hand onto the battlefield.
#[test]
fn uro_escaped_gains_draws_and_ramps() {
    let s = Scenario::new()
        .hand(P0, &[FOREST])
        .library(P0, &[ISLAND])
        .graveyard(P0, &[URO_TITAN_OF_NATURES_WRATH])
        .graveyard(P0, &ESCAPE_FILLER[..5])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let life = s.player(P0).life;
    let mut s = escape_and_resolve(&s, &URO_TITAN_OF_NATURES_WRATH, 5, vec![]);
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    s = choose(&s, P0, vec![forest]);
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    assert!(
        s.find_on_battlefield(P0, &URO_TITAN_OF_NATURES_WRATH)
            .is_some()
    );
    assert_eq!(s.player(P0).life, life + 3);
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
    assert!(s.find_in_hand(P0, &ISLAND).is_some(), "drew");
}

/// Polukranos, Unchained: six counters, twelve when it escaped; damage to
/// it removes counters instead.
#[test]
fn polukranos_enters_with_six_or_escapes_with_twelve() {
    let s = Scenario::new()
        .hand(P0, &[POLUKRANOS_UNCHAINED])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = cast(&s, P0, &POLUKRANOS_UNCHAINED, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let p = s.find_on_battlefield(P0, &POLUKRANOS_UNCHAINED).unwrap();
    assert_eq!(s.power(p), Some(6));

    let s = Scenario::new()
        .graveyard(P0, &[POLUKRANOS_UNCHAINED])
        .graveyard(P0, &ESCAPE_FILLER[..6])
        .mana(P0, ManaType::Black, 3)
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = escape_and_resolve(&s, &POLUKRANOS_UNCHAINED, 6, vec![]);
    let p = s.find_on_battlefield(P0, &POLUKRANOS_UNCHAINED).unwrap();
    assert_eq!(s.power(p), Some(12));
}

#[test]
fn kroxa_spares_a_nonland_discard_but_not_an_empty_hand() {
    for (hand, loses) in [(vec![GRIZZLY_BEARS], 0), (vec![], 3)] {
        let s = Scenario::new()
            .hand(P1, &hand)
            .graveyard(P0, &[KROXA_TITAN_OF_DEATHS_HUNGER])
            .graveyard(P0, &ESCAPE_FILLER[..5])
            .mana(P0, ManaType::Black, 2)
            .mana(P0, ManaType::Red, 2)
            .build();
        let life = s.player(P1).life;
        let mut s = escape_and_resolve(&s, &KROXA_TITAN_OF_DEATHS_HUNGER, 5, vec![]);
        if s.pending.is_some() {
            let card = s.player(P1).hand[0];
            s = choose(&s, P1, vec![card]);
            while !s.stack.is_empty() && s.pending.is_none() {
                s = resolve_top(&s);
            }
        }
        assert_eq!(s.player(P1).life, life - loses, "hand {hand:?}");
    }
}

#[test]
fn polukranos_loses_counters_instead_of_taking_damage() {
    let s = Scenario::new()
        .hand(P0, &[POLUKRANOS_UNCHAINED])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 4)
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = cast(&s, P0, &POLUKRANOS_UNCHAINED, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let p = s.find_on_battlefield(P0, &POLUKRANOS_UNCHAINED).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let fight = ability_index(&s, p, "fights");
    let s = activate(
        &s,
        P0,
        p,
        fight,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(s.power(p), Some(4), "two counters removed, no damage");
    assert_eq!(s.object(p).unwrap().damage, 0);
}

/// Calix, Destiny's Hand: "−3: Exile target creature or enchantment you
/// don't control until target enchantment you control leaves the
/// battlefield."
#[test]
fn calix_exiles_until_your_enchantment_leaves() {
    let s = Scenario::new()
        .battlefield(P0, &[CALIX_DESTINYS_HAND, GRIZZLY_BEARS])
        .attached(P0, &MOGISS_FAVOR, P0, &GRIZZLY_BEARS)
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let calix = s.find_on_battlefield(P0, &CALIX_DESTINYS_HAND).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let favor = s.find_on_battlefield(P0, &MOGISS_FAVOR).unwrap();
    let minus_three = ability_index(&s, calix, "−3");
    let s = activate(
        &s,
        P0,
        calix,
        minus_three,
        vec![Target::Object(cub), Target::Object(favor)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none(), "exiled");
    let calix = s.find_on_battlefield(P0, &CALIX_DESTINYS_HAND).unwrap();
    assert_eq!(s.object(calix).unwrap().counter(&CounterKind::Loyalty), 1);
}

/// Allure of the Unknown: "An opponent exiles a nonland card from among
/// them, then you put the rest into your hand. That opponent may cast the
/// exiled card without paying its mana cost."
#[test]
fn allure_of_the_unknown_gives_the_rest_to_you_and_one_to_the_opponent() {
    let s = Scenario::new()
        .library(
            P0,
            &[
                GRIZZLY_BEARS,
                BEAR_CUB,
                FOREST,
                FOREST,
                FOREST,
                FOREST,
                ISLAND,
            ],
        )
        .hand(P0, &[ALLURE_OF_THE_UNKNOWN])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ALLURE_OF_THE_UNKNOWN,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(
        s.pending.as_ref().map(|d| d.player()),
        Some(P1),
        "the opponent chooses"
    );
    let bears = s
        .player(P0)
        .library
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.name == "Grizzly Bears")
        .unwrap();
    let mut s = choose(&s, P1, vec![bears]);
    assert_eq!(s.player(P0).hand.len(), 5, "the five other cards");
    assert_eq!(s.player(P0).library.len(), 1);
    // The opponent may cast it for free.
    if let Some(Decision::EffectChoice {
        choice: EffectChoice::CastIfAble { card, .. },
        ..
    }) = s.pending.clone()
    {
        s = cast_from(&s, P1, card, vec![], free()).unwrap();
    }
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

/// Bronzehide Lion: "When this creature dies, return it to the battlefield.
/// It's an Aura enchantment with enchant creature you control ..." (rules
/// 611.2e, 303.4f-g): it enters attached to a creature you control, as an
/// Aura, and goes to the graveyard when that creature leaves (704.5m).
#[test]
fn bronzehide_lion_returns_as_an_aura() {
    let s = Scenario::new()
        .battlefield(P0, &[BRONZEHIDE_LION, GRIZZLY_BEARS])
        .battlefield(P1, &[LLANOWAR_ELVES])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let lion = s.find_on_battlefield(P0, &BRONZEHIDE_LION).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let mut s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(lion)],
        Payment::from_pool(),
    );
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    let aura = s
        .find_on_battlefield(P0, &BRONZEHIDE_LION)
        .expect("returned");
    assert_eq!(
        s.object(aura).unwrap().attached_to,
        Some(bears),
        "only creature P0 controls"
    );
    assert!(!s.is_creature(aura));
    assert!(
        s.characteristics(aura)
            .unwrap()
            .has_type(CardType::Enchantment)
    );
    // Its new ability, and not its old one.
    let abilities = s.abilities_of(aura);
    assert_eq!(
        abilities
            .iter()
            .filter(|a| matches!(a, Ability::Activated(_)))
            .count(),
        1
    );
    // The creature it enchants leaves: the Aura goes to the graveyard.
    let mut s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    assert!(s.find_on_battlefield(P0, &BRONZEHIDE_LION).is_none());
    assert!(s.find_in_graveyard(P0, &BRONZEHIDE_LION).is_some());
}

/// Rule 303.4g: with no creature it could enchant, it stays in the
/// graveyard.
#[test]
fn bronzehide_lion_with_nothing_to_enchant_stays_in_the_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[BRONZEHIDE_LION])
        .battlefield(P1, &[LLANOWAR_ELVES])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let lion = s.find_on_battlefield(P0, &BRONZEHIDE_LION).unwrap();
    let mut s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(lion)],
        Payment::from_pool(),
    );
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    assert!(s.pending.is_none());
    assert!(s.find_in_graveyard(P0, &BRONZEHIDE_LION).is_some());
}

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

fn pt(s: &GameState, id: ObjectId) -> (Option<i32>, Option<i32>) {
    (s.power(id), s.toughness(id))
}

fn named(s: &GameState, player: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == player && o.card.name == name)
        .count()
}

fn is_creature(s: &GameState, id: ObjectId) -> bool {
    s.characteristics(id).unwrap().has_type(CardType::Creature)
}

fn refused_choice(s: &GameState, objects: Vec<ObjectId>) -> bool {
    apply(
        s,
        GameAction::ChooseObjects {
            player: P0,
            objects,
        },
        &ApplyFlags::NONE,
    )
    .is_err()
}

// ---------------------------------------------------------------------------
// Cards

/// Acolyte of Affliction: mill two, then may return a permanent card.
#[test]
fn acolyte_of_affliction_mills_and_returns_a_permanent() {
    let s = Scenario::new()
        .hand(P0, &[ACOLYTE_OF_AFFLICTION])
        .library(P0, &[LIGHTNING_BOLT, FOREST, ISLAND])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = cast_and_settle(&s, &ACOLYTE_OF_AFFLICTION, vec![]);
    assert_eq!(s.player(P0).graveyard.len(), 3);
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    assert!(refused_choice(&s, vec![bolt]), "a permanent card");
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Ashiok, Nightmare Muse: Nightmare token; bounce and exile; free spells.
#[test]
fn ashiok_nightmare_muse_runs_its_abilities() {
    let build = || {
        Scenario::new()
            .battlefield(P0, &[ASHIOK_NIGHTMARE_MUSE])
            .battlefield(P1, &[GRIZZLY_BEARS, FOREST])
            .hand(P1, &[SAVANNAH_LIONS, ISLAND])
            .build()
    };
    let s = build();
    let ashiok = s.find_on_battlefield(P0, &ASHIOK_NIGHTMARE_MUSE).unwrap();
    assert_eq!(s.object(ashiok).unwrap().counter(&CounterKind::Loyalty), 5);
    let i = ability_index(&s, ashiok, "Create a 2/3");
    let plus = settle(&activate(&s, P0, ashiok, i, vec![], Payment::default()).unwrap());
    let token = plus
        .find_on_battlefield_named(P0, "Nightmare Token")
        .unwrap();
    assert_eq!(pt(&plus, token), (Some(2), Some(3)));
    assert_eq!(
        plus.object(ashiok).unwrap().counter(&CounterKind::Loyalty),
        6
    );
    // -3: bounce a nonland permanent; its owner exiles a card from hand.
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let i = ability_index(&s, ashiok, "Return target nonland permanent");
    let refused = activate(
        &s,
        P0,
        ashiok,
        i,
        vec![Target::Object(forest)],
        Payment::default(),
    );
    assert!(refused.is_err(), "nonland");
    let minus = settle(
        &activate(
            &s,
            P0,
            ashiok,
            i,
            vec![Target::Object(bears)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(minus.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
    let hand = minus.player(P1).hand.clone();
    let exiled = hand[0];
    let minus = act(
        &minus,
        GameAction::ChooseObjects {
            player: P1,
            objects: vec![exiled],
        },
    );
    assert_eq!(minus.player(P1).hand.len(), 2);
    assert_eq!(minus.exile.len(), 1);
}

/// Ashiok, Nightmare Muse's ultimate casts up to three of their face-up exiled cards.
#[test]
fn ashiok_nightmare_muse_casts_their_exiled_cards() {
    let s = Scenario::new()
        .battlefield(P0, &[ASHIOK_NIGHTMARE_MUSE])
        .counters(P0, &ASHIOK_NIGHTMARE_MUSE, CounterKind::Loyalty, 2)
        .exile(P1, &[LIGHTNING_BOLT, GRIZZLY_BEARS])
        .exile(P0, &[SAVANNAH_LIONS])
        .build();
    let ashiok = s.find_on_battlefield(P0, &ASHIOK_NIGHTMARE_MUSE).unwrap();
    let i = ability_index(&s, ashiok, "cast up to three spells");
    let s = activate(&s, P0, ashiok, i, vec![], Payment::default()).unwrap();
    let s = resolve_top(&s);
    let cards = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::CastAnyOf { cards, free, .. },
            ..
        }) => {
            assert!(*free);
            cards.clone()
        }
        other => panic!("expected the cast choice, got {other:?}"),
    };
    assert_eq!(cards.len(), 2, "only their face-up exiled cards");
    let bears = cards
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.name == "Grizzly Bears")
        .unwrap();
    let s = cast_from(&s, P0, bears, vec![], free()).unwrap();
    let s = if matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::CastAnyOf { .. },
            ..
        })
    ) {
        option(&s, P0, 0)
    } else {
        s
    };
    let s = settle(&s);
    assert!(
        s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some(),
        "cast for free, under your control"
    );
}

/// Atris: menace; an opponent separates the top three, you choose a pile.
#[test]
fn atris_splits_the_top_three_cards() {
    let s = Scenario::new()
        .hand(P0, &[ATRIS_ORACLE_OF_HALF_TRUTHS])
        .library(P0, &[GRIZZLY_BEARS, FOREST, ISLAND, MOUNTAIN])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &ATRIS_ORACLE_OF_HALF_TRUTHS,
        vec![],
        Payment::from_pool(),
    ));
    let atris = s
        .find_on_battlefield(P0, &ATRIS_ORACLE_OF_HALF_TRUTHS)
        .unwrap();
    assert!(s.has_keyword(atris, Keyword::Menace));
    let s = targets(&s, vec![Target::Player(P1)]);
    let cards = match &s.pending {
        Some(Decision::EffectChoice {
            player,
            choice: EffectChoice::SeparatePiles { cards, .. },
            ..
        }) => {
            assert_eq!(*player, P1, "the opponent separates");
            cards.clone()
        }
        other => panic!("expected the pile separation, got {other:?}"),
    };
    assert_eq!(cards.len(), 3);
    let s = act(
        &s,
        GameAction::ChooseObjects {
            player: P1,
            objects: vec![cards[0]],
        },
    );
    // The chooser takes the pile of two.
    let s = act(
        &s,
        GameAction::ChooseOption {
            player: P0,
            option: 1,
        },
    );
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.player(P0).graveyard.len(), 1);
}

/// Dalakos: {C}{C} for artifacts; equipped creatures fly and have haste.
#[test]
fn dalakos_makes_artifact_mana_and_grants_flying_and_haste() {
    let s = Scenario::new()
        .battlefield(P0, &[DALAKOS_CRAFTER_OF_WONDERS, GRIZZLY_BEARS])
        .hand(P0, &[RAUGRIN_CRYSTAL])
        .attached(P0, &BRONZE_SWORD, P0, &GRIZZLY_BEARS)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let dalakos = s
        .find_on_battlefield(P0, &DALAKOS_CRAFTER_OF_WONDERS)
        .unwrap();
    assert!(s.has_keyword(bears, Keyword::Flying));
    assert!(s.has_keyword(bears, Keyword::Haste));
    assert!(!s.has_keyword(dalakos, Keyword::Flying), "not equipped");
    let s = activate(&s, P0, dalakos, 0, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).mana_pool.total(), 2);
    // Ruling: not for abilities of artifact cards that aren't on the battlefield.
    let crystal = s.find_in_hand(P0, &RAUGRIN_CRYSTAL).unwrap();
    let cycling = ability_index(&s, crystal, "ycling");
    assert!(
        activate(&s, P0, crystal, cycling, vec![], Payment::from_pool()).is_err(),
        "an artifact card in hand isn't an artifact"
    );
}

/// Devourer of Memory: milled cards pump it and make it unblockable.
#[test]
fn devourer_of_memory_grows_when_cards_are_milled() {
    let s = Scenario::new()
        .battlefield(P0, &[DEVOURER_OF_MEMORY])
        .unknown_library(P0, 4)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let devourer = s.find_on_battlefield(P0, &DEVOURER_OF_MEMORY).unwrap();
    let i = ability_index(&s, devourer, "Mill a card");
    let s = settle(&activate(&s, P0, devourer, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(pt(&s, devourer), (Some(3), Some(2)));
    assert_eq!(s.player(P0).graveyard.len(), 1);
}

/// Dream Trawler: pumps on draws, draws on attacking, hexproof for a discard.
#[test]
fn dream_trawler_draws_pumps_and_dodges() {
    let build = |step: Step| {
        Scenario::new()
            .step(step)
            .battlefield(P0, &[DREAM_TRAWLER])
            .hand(P0, &[FOREST])
            .unknown_library(P0, 5)
            .build()
    };
    let s = build(Step::PrecombatMain);
    let trawler = s.find_on_battlefield(P0, &DREAM_TRAWLER).unwrap();
    assert!(s.has_keyword(trawler, Keyword::Flying));
    assert!(s.has_keyword(trawler, Keyword::Lifelink));
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let i = ability_index(&s, trawler, "Discard a card");
    let dodge = settle(
        &activate(
            &s,
            P0,
            trawler,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Discard(forest)],
                ..Payment::default()
            },
        )
        .unwrap(),
    );
    assert!(dodge.has_keyword(trawler, Keyword::Hexproof));
    assert!(dodge.object(trawler).unwrap().tapped);
    let s = build(Step::DeclareAttackers);
    let trawler = s.find_on_battlefield(P0, &DREAM_TRAWLER).unwrap();
    let s = attack(&s, P0, &[trawler], P1);
    let s = settle(&s);
    assert_eq!(s.player(P0).hand.len(), 2, "drew for attacking");
    assert_eq!(pt(&s, trawler), (Some(4), Some(5)), "+1/+0 for the draw");
}

/// Enigmatic Incarnation: sacrifice an enchantment for a creature of mana value +1.
#[test]
fn enigmatic_incarnation_fetches_a_bigger_creature() {
    let build = || {
        Scenario::new()
            .battlefield(P0, &[ENIGMATIC_INCARNATION, RULE_OF_LAW])
            .library(P0, &[GRIZZLY_BEARS, SERRA_ANGEL, HILL_GIANT])
            .unknown_library(P1, 4)
            .build()
    };
    let s = build();
    let rule = s.find_on_battlefield(P0, &RULE_OF_LAW).unwrap();
    let s = advance_until(&s, |s| {
        s.turn.step == Step::End && (!s.stack.is_empty() || s.pending.is_some())
    });
    let s = settle(&s);
    let s = choose(&s, P0, vec![rule]);
    // Rule of Law has mana value 2: a mana value 3 creature (Hill Giant).
    let giant = find_in_library(&s, P0, &HILL_GIANT).unwrap();
    let angel = find_in_library(&s, P0, &SERRA_ANGEL).unwrap();
    assert!(refused_choice(&s, vec![angel]), "mana value 5");
    let s = settle(&choose(&s, P0, vec![giant]));
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some());
    assert!(s.find_on_battlefield(P0, &RULE_OF_LAW).is_none());
    // Declining the sacrifice does nothing.
    let s = advance_until(&build(), |s| {
        s.turn.step == Step::End && (!s.stack.is_empty() || s.pending.is_some())
    });
    let s = settle(&s);
    let s = choose(&s, P0, vec![]);
    assert!(s.find_on_battlefield(P0, &RULE_OF_LAW).is_some());
}

/// Eutropia the Twice-Favored: constellation, a counter and flying.
#[test]
fn eutropia_the_twice_favored_grows_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[EUTROPIA_THE_TWICE_FAVORED, GRIZZLY_BEARS])
        .hand(P0, &[RULE_OF_LAW])
        .mana(P0, ManaType::White, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast(&s, P0, &RULE_OF_LAW, vec![], Payment::from_pool()));
    let s = targets(&s, vec![Target::Object(bears)]);
    assert_eq!(pt(&s, bears), (Some(3), Some(3)));
    assert!(s.has_keyword(bears, Keyword::Flying));
}

/// Gallia of the Endless Dance: Satyr lord; attack with three for a loot.
#[test]
fn gallia_of_the_endless_dance_pumps_satyrs_and_draws() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(
            P0,
            &[
                GALLIA_OF_THE_ENDLESS_DANCE,
                NESSIAN_WANDERER,
                GRIZZLY_BEARS,
                SAVANNAH_LIONS,
            ],
        )
        .hand(P0, &[FOREST])
        .unknown_library(P0, 4)
        .build();
    let gallia = s
        .find_on_battlefield(P0, &GALLIA_OF_THE_ENDLESS_DANCE)
        .unwrap();
    let wanderer = s.find_on_battlefield(P0, &NESSIAN_WANDERER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    assert_eq!(pt(&s, wanderer), (Some(2), Some(4)), "another Satyr");
    assert!(s.has_keyword(wanderer, Keyword::Haste));
    assert_eq!(pt(&s, gallia), (Some(2), Some(2)), "not herself");
    assert!(!s.has_keyword(bears, Keyword::Haste));
    let two = attack(&s, P0, &[bears, lions], P1);
    assert!(
        two.stack.is_empty() && two.pending.is_none(),
        "two attackers"
    );
    let three = attack(&s, P0, &[bears, lions, wanderer], P1);
    assert!(
        matches!(three.pending, Some(Decision::EffectChoice { .. })) || !three.stack.is_empty()
    );
    let three = settle(&three);
    let three = if three.pending.is_some() {
        option(&three, P0, 1)
    } else {
        three
    };
    assert_eq!(
        three.player(P0).hand.len(),
        2,
        "discarded the Forest, drew two"
    );
}

/// Hero of the Nyxborn: a Human Soldier; pumps the team when targeted.
#[test]
fn hero_of_the_nyxborn_makes_a_token_and_pumps_when_targeted() {
    let s = Scenario::new()
        .hand(P0, &[HERO_OF_THE_NYXBORN, LIGHTNING_BOLT])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 3)
        .mana(P0, ManaType::White, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = cast_and_settle(&s, &HERO_OF_THE_NYXBORN, vec![]);
    assert_eq!(named(&s, P0, "Human Soldier Token"), 1);
    let hero = s.find_on_battlefield(P0, &HERO_OF_THE_NYXBORN).unwrap();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(hero)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert_eq!(s.power(bears), Some(3));
}

/// Klothys, God of Destiny: exile a graveyard card for mana or drain.
#[test]
fn klothys_god_of_destiny_exiles_for_mana_or_drains() {
    let build = |gy: OracleId| {
        Scenario::new()
            .battlefield(P0, &[KLOTHYS_GOD_OF_DESTINY])
            .graveyard(P1, &[gy])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build()
    };
    let at_main = |s: &GameState| {
        advance_until(s, |s| {
            s.turn.step == Step::PrecombatMain && (!s.stack.is_empty() || s.pending.is_some())
        })
    };
    let s = build(FOREST);
    let klothys = s.find_on_battlefield(P0, &KLOTHYS_GOD_OF_DESTINY).unwrap();
    assert!(!is_creature(&s, klothys));
    let land = s.find_in_graveyard(P1, &FOREST).unwrap();
    let s = at_main(&s);
    let s = settle(&choose_targets(&s, P0, vec![Target::Object(land)]));
    let s = if s.pending.is_some() {
        option(&s, P0, 0)
    } else {
        s
    };
    let s = settle(&s);
    assert_eq!(s.exile.len(), 1);
    assert_eq!(s.player(P0).mana_pool.total(), 1, "{{R}} or {{G}}");
    assert_eq!(s.player(P1).life, 20);

    let s = build(GRIZZLY_BEARS);
    let bears = s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap();
    let s = at_main(&s);
    let s = settle(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert_eq!(s.exile.len(), 1);
    assert_eq!(s.player(P0).life, 22);
    assert_eq!(s.player(P1).life, 18);
}

/// Klothys is a creature with devotion to red and green of seven or more.
#[test]
fn klothys_is_a_creature_with_enough_devotion() {
    let build = |others: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, &[KLOTHYS_GOD_OF_DESTINY])
            .battlefield(P0, others)
            .build();
        let klothys = s.find_on_battlefield(P0, &KLOTHYS_GOD_OF_DESTINY).unwrap();
        is_creature(&s, klothys)
    };
    // Klothys {1}{R}{G} (2), Nyxbloom Ancient {4}{G}{G}{G} (3), Nyxborn Brute {3}{R}{R} (2).
    assert!(!build(&[NYXBLOOM_ANCIENT]));
    assert!(build(&[NYXBLOOM_ANCIENT, NYXBORN_BRUTE]));
}

/// Kunoros, Hound of Athreos: graveyard creature cards can't enter; no casting from graveyards.
#[test]
fn kunoros_stops_graveyard_creatures_and_casting() {
    let s = Scenario::new()
        .battlefield(P0, &[KUNOROS_HOUND_OF_ATHREOS])
        .graveyard(P0, &[GRIZZLY_BEARS, FAITHFUL_MENDING])
        .hand(P0, &[HERO_OF_THE_GAMES])
        .mana(P0, ManaType::White, 3)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let kunoros = s
        .find_on_battlefield(P0, &KUNOROS_HOUND_OF_ATHREOS)
        .unwrap();
    for k in [Keyword::Vigilance, Keyword::Menace, Keyword::Lifelink] {
        assert!(s.has_keyword(kunoros, k));
    }
    let mending = s.find_in_graveyard(P0, &FAITHFUL_MENDING).unwrap();
    let flashback = cast_from(
        &s,
        P0,
        mending,
        vec![Target::Player(P0)],
        Payment {
            alternative: Some(AlternativeCost::Flashback),
            ..Payment::default()
        },
    );
    assert!(flashback.is_err(), "no casting from graveyards");
}

/// Mischievous Chimera: flying; pings and scries for the first spell on their turn.
#[test]
fn mischievous_chimera_pings_on_the_first_spell_on_their_turn() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[MISCHIEVOUS_CHIMERA])
        .hand(P0, &[LIGHTNING_BOLT])
        .hand(P1, &[LIGHTNING_BOLT])
        .unknown_library(P0, 4)
        .unknown_library(P1, 4)
        .mana(P0, ManaType::Red, 1)
        .mana(P1, ManaType::Red, 1)
        .build();
    let chimera = s.find_on_battlefield(P0, &MISCHIEVOUS_CHIMERA).unwrap();
    assert!(s.has_keyword(chimera, Keyword::Flying));
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let s = act(&s, GameAction::pass(P1));
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = settle(&s);
    assert_eq!(s.player(P1).life, 19, "one damage first");
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ));
    let s = settle(&keep_all(&s));
    assert_eq!(s.player(P1).life, 16, "then the Bolt");
}

/// Rise to Glory: a creature card, an Aura card, or both.
#[test]
fn rise_to_glory_returns_creatures_and_auras() {
    let build = || {
        Scenario::new()
            .hand(P0, &[RISE_TO_GLORY])
            .graveyard(P0, &[GRIZZLY_BEARS, MIRES_GRASP])
            .battlefield(P1, &[SAVANNAH_LIONS])
            .mana(P0, ManaType::White, 3)
            .mana(P0, ManaType::Black, 2)
            .build()
    };
    let s = build();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let grasp = s.find_in_graveyard(P0, &MIRES_GRASP).unwrap();
    let card = s.find_in_hand(P0, &RISE_TO_GLORY).unwrap();
    let cast_modes = |modes: Vec<usize>, targets: Vec<Target>| {
        let s = build();
        settle(&act(
            &s,
            GameAction::cast(P0, card)
                .targets(targets)
                .modes(modes)
                .payment(Payment::from_pool())
                .build(),
        ))
    };
    let creature = cast_modes(vec![0], vec![Target::Object(bears)]);
    assert!(creature.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(creature.find_in_graveyard(P0, &MIRES_GRASP).is_some());
    let both = cast_modes(
        vec![0, 1],
        vec![Target::Object(bears), Target::Object(grasp)],
    );
    assert!(both.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    let _ = grasp;
}

/// Siona: finds an Aura; a Human Soldier whenever an Aura attaches to your creature.
#[test]
fn siona_finds_an_aura_and_makes_soldiers() {
    let s = Scenario::new()
        .hand(P0, &[SIONA_CAPTAIN_OF_THE_PYLEAS])
        .library(P0, &[GRIZZLY_BEARS, MIRES_GRASP, FOREST])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::White, 1)
        .build();
    let grasp = find_in_library(&s, P0, &MIRES_GRASP).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &SIONA_CAPTAIN_OF_THE_PYLEAS,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose(&s, P0, vec![grasp]);
    assert!(s.find_in_hand(P0, &MIRES_GRASP).is_some());
    assert_eq!(s.player(P0).library.len(), 2);

    let s = Scenario::new()
        .battlefield(P0, &[SIONA_CAPTAIN_OF_THE_PYLEAS, GRIZZLY_BEARS])
        .hand(P0, &[ASPECT_OF_MANTICORE])
        .mana(P0, ManaType::Red, 4)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &ASPECT_OF_MANTICORE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(named(&s, P0, "Human Soldier Token"), 1);
}

/// Slaughter-Priest of Mogis: grows when you sacrifice; sacrifices for first strike.
#[test]
fn slaughter_priest_of_mogis_grows_on_sacrifices() {
    let s = Scenario::new()
        .battlefield(P0, &[SLAUGHTER_PRIEST_OF_MOGIS, GRIZZLY_BEARS, FOREST])
        .mana(P0, ManaType::Black, 2)
        .build();
    let priest = s
        .find_on_battlefield(P0, &SLAUGHTER_PRIEST_OF_MOGIS)
        .unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let i = ability_index(&s, priest, "first strike");
    let pay = |id: ObjectId| Payment {
        additional: vec![AdditionalCost::Sacrifice(id)],
        ..Payment::from_pool()
    };
    assert!(
        activate(&s, P0, priest, i, vec![], pay(priest)).is_err(),
        "another"
    );
    assert!(
        activate(&s, P0, priest, i, vec![], pay(forest)).is_err(),
        "a creature or enchantment"
    );
    let s = settle(&activate(&s, P0, priest, i, vec![], pay(bears)).unwrap());
    assert!(s.has_keyword(priest, Keyword::FirstStrike));
    assert_eq!(pt(&s, priest), (Some(4), Some(2)));
}

/// Staggering Insight: +1/+1, lifelink, and draws on combat damage to a player.
#[test]
fn staggering_insight_grants_lifelink_and_a_card() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[STAGGERING_INSIGHT])
        .unknown_library(P0, 4)
        .unknown_library(P1, 4)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &STAGGERING_INSIGHT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(pt(&s, bears), (Some(3), Some(3)));
    assert!(s.has_keyword(bears, Keyword::Lifelink));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bears], P1);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    let s = settle(&s);
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(s.player(P0).life, 23);
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Warden of the Chained: can't attack without another creature with power 4 or more.
#[test]
fn warden_of_the_chained_needs_a_big_friend_to_attack() {
    let build = |others: &[OracleId]| {
        Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[WARDEN_OF_THE_CHAINED])
            .battlefield(P0, others)
            .build()
    };
    let s = build(&[GRIZZLY_BEARS]);
    let warden = s.find_on_battlefield(P0, &WARDEN_OF_THE_CHAINED).unwrap();
    let alone = apply(
        &s,
        GameAction::declare_attackers(
            P0,
            vec![AttackDeclaration {
                attacker: warden,
                target: AttackTarget::Player(P1),
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    );
    assert!(alone.is_err(), "no power 4 creature besides it");
    let s = build(&[SERRA_ANGEL]);
    let warden = s.find_on_battlefield(P0, &WARDEN_OF_THE_CHAINED).unwrap();
    let s = attack(&s, P0, &[warden], P1);
    assert!(s.object(warden).unwrap().tapped);
}

/// Athreos, Shroud-Veiled: coin counters, and a returned creature.
#[test]
fn athreos_shroud_veiled_returns_creatures_with_coin_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[ATHREOS_SHROUD_VEILED, MOUNTAIN])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[LIGHTNING_BOLT])
        .unknown_library(P0, 4)
        .unknown_library(P1, 4)
        .build();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let athreos = s.find_on_battlefield(P0, &ATHREOS_SHROUD_VEILED).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(!is_creature(&s, athreos));
    let s = advance_until(&s, |s| {
        s.turn.step == Step::End && matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let s = targets(&s, vec![Target::Object(bears)]);
    assert_eq!(
        s.object(bears)
            .unwrap()
            .counter(&CounterKind::Named("coin".into())),
        1
    );
    let s = settle(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::tap(&[mountain]),
    ));
    assert!(
        s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some(),
        "returned under your control"
    );
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
}

/// Athreos is a creature with devotion to white and black of seven or more.
#[test]
fn athreos_is_a_creature_with_enough_devotion() {
    let build = |others: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, &[ATHREOS_SHROUD_VEILED])
            .battlefield(P0, others)
            .build();
        let athreos = s.find_on_battlefield(P0, &ATHREOS_SHROUD_VEILED).unwrap();
        is_creature(&s, athreos)
    };
    // Athreos {4}{W}{B} (2), Demon of Loathing {5}{B}{B} (2), Tymaret {B}{B} (2).
    assert!(!build(&[DEMON_OF_LOATHING, TYMARET_CHOSEN_FROM_DEATH]));
    assert!(build(&[
        DEMON_OF_LOATHING,
        TYMARET_CHOSEN_FROM_DEATH,
        KUNOROS_HOUND_OF_ATHREOS
    ]));
}

/// Ashiok, Sculptor of Fears: draws and mills; reanimates; steals a board.
#[test]
fn ashiok_sculptor_of_fears_runs_its_abilities() {
    let build = || {
        Scenario::new()
            .battlefield(P0, &[ASHIOK_SCULPTOR_OF_FEARS])
            .counters(P0, &ASHIOK_SCULPTOR_OF_FEARS, CounterKind::Loyalty, 7)
            .battlefield(P1, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
            .graveyard(P1, &[HILL_GIANT])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build()
    };
    let s = build();
    let ashiok = s
        .find_on_battlefield(P0, &ASHIOK_SCULPTOR_OF_FEARS)
        .unwrap();
    let i = ability_index(&s, ashiok, "Draw a card");
    let plus = settle(&activate(&s, P0, ashiok, i, vec![], Payment::default()).unwrap());
    assert_eq!(plus.player(P0).hand.len(), 1);
    assert_eq!(plus.player(P0).graveyard.len(), 2);
    assert_eq!(plus.player(P1).graveyard.len(), 3);

    let ashiok = s
        .find_on_battlefield(P0, &ASHIOK_SCULPTOR_OF_FEARS)
        .unwrap();
    let giant = s.find_in_graveyard(P1, &HILL_GIANT).unwrap();
    let i = ability_index(&s, ashiok, "Put target creature card");
    let minus = settle(
        &activate(
            &s,
            P0,
            ashiok,
            i,
            vec![Target::Object(giant)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(minus.find_on_battlefield(P0, &HILL_GIANT).is_some());
    let i = ability_index(&s, ashiok, "Gain control of all creatures");
    let steal = settle(
        &activate(
            &s,
            P0,
            ashiok,
            i,
            vec![Target::Player(P1)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(steal.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(steal.find_on_battlefield(P0, &SAVANNAH_LIONS).is_some());
}

/// Ashiok's Forerunner: flash; fetches Ashiok, Sculptor of Fears.
#[test]
fn ashioks_forerunner_finds_ashiok() {
    let s = Scenario::new()
        .hand(P0, &[ASHIOKS_FORERUNNER])
        .library(P0, &[GRIZZLY_BEARS, ASHIOK_SCULPTOR_OF_FEARS])
        .mana(P0, ManaType::Blue, 3)
        .mana(P0, ManaType::Black, 2)
        .build();
    let ashiok = find_in_library(&s, P0, &ASHIOK_SCULPTOR_OF_FEARS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &ASHIOKS_FORERUNNER,
        vec![],
        Payment::from_pool(),
    ));
    let s = if matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChoiceOf { .. },
            ..
        })
    ) {
        option(&s, P0, 0)
    } else {
        s
    };
    let s = settle(&choose(&s, P0, vec![ashiok]));
    assert!(s.find_in_hand(P0, &ASHIOK_SCULPTOR_OF_FEARS).is_some());
}

#[test]
fn haktos_chooses_2_3_or_4_at_random_and_has_protection_from_other_mana_values() {
    let s = Scenario::new()
        .hand(P0, &[HAKTOS_THE_UNSCARRED])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::White, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &HAKTOS_THE_UNSCARRED,
        vec![],
        Payment::from_pool(),
    ));
    let haktos = s.find_on_battlefield(P0, &HAKTOS_THE_UNSCARRED).unwrap();
    let n = s.object(haktos).unwrap().chosen_number.expect("a number");
    assert!((2..=4).contains(&n), "{n}");
    // Lightning Bolt has mana value 1: never the chosen number.
    let s = Scenario::new()
        .battlefield(P1, &[HAKTOS_THE_UNSCARRED])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let mut s = s;
    let haktos = s.find_on_battlefield(P1, &HAKTOS_THE_UNSCARRED).unwrap();
    s.objects.get_mut(&haktos).unwrap().chosen_number = Some(3);
    assert!(
        try_cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Object(haktos)],
            Payment::from_pool()
        )
        .is_err(),
        "protection from mana value 1"
    );
}

/// Atris: the opponent looks at the cards (only they see them) and makes a
/// face-down pile and a face-up pile; Atris's controller sees only the
/// face-up pile as they choose (rule 406.3).
#[test]
fn atris_hides_the_face_down_pile_from_its_controller() {
    let s = Scenario::new()
        .hand(P0, &[ATRIS_ORACLE_OF_HALF_TRUTHS])
        .library(P0, &[ISLAND, FOREST, MOUNTAIN, PLAINS])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ATRIS_ORACLE_OF_HALF_TRUTHS,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    let Some(Decision::EffectChoice {
        player,
        choice: EffectChoice::SeparatePiles { cards, .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("{:?}", s.pending)
    };
    assert_eq!(player, P1, "the opponent separates");
    for c in &cards {
        assert!(s.visible_to(*c, P1));
        assert!(!s.visible_to(*c, P0), "only the opponent looks");
    }
    let s = choose(&s, P1, vec![cards[0]]);
    assert!(!s.visible_to(cards[0], P0), "face down");
    for c in &cards[1..] {
        assert!(s.visible_to(*c, P0), "face up");
    }
}
