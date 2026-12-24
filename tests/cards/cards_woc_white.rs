//! Behaviour tests for the white Wilds of Eldraine Commander (WOC) cards, each
//! checked against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// The cards offered by a "choose cards" decision.
fn offered(s: &GameState) -> Vec<ObjectId> {
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => candidates.clone(),
        other => panic!("expected a choice of cards, got {other:?}"),
    }
}

/// The player's creature of this subtype.
fn token_of(s: &GameState, player: PlayerId, subtype: &str) -> ObjectId {
    s.permanents_controlled_by(player)
        .into_iter()
        .find(|id| s.characteristics(*id).unwrap().has_subtype(subtype))
        .unwrap_or_else(|| panic!("no {subtype}"))
}

/// Liberated Livestock: "When this creature dies, create a 1/1 white Cat
/// creature token with lifelink, a 1/1 white Bird creature token with flying,
/// and a 2/4 white Ox creature token. For each of those tokens, you may put an
/// Aura card from your hand and/or graveyard onto the battlefield attached to
/// it."
#[test]
fn liberated_livestock_dresses_its_tokens() {
    let s = Scenario::new()
        .battlefield(P0, &[LIBERATED_LIVESTOCK, FOREST])
        .hand(P0, &[MURDER, HOLY_STRENGTH, WILD_GROWTH, SHOCK])
        .graveyard(P0, &[UNHOLY_STRENGTH])
        .mana(P0, ManaType::Black, 3)
        .build();
    let livestock = bf(&s, P0, &LIBERATED_LIVESTOCK);
    let s = resolve_top(&play(&s, P0, &MURDER, vec![Target::Object(livestock)]));
    let cat = token_of(&s, P0, "Cat");
    let bird = token_of(&s, P0, "Bird");
    let ox = token_of(&s, P0, "Ox");
    assert!(s.has_keyword(cat, Keyword::Lifelink));
    assert!(s.has_keyword(bird, Keyword::Flying));
    assert_eq!(
        (pt(&s, cat), pt(&s, bird), pt(&s, ox)),
        ((1, 1), (1, 1), (2, 4))
    );
    let holy = s.find_in_hand(P0, &HOLY_STRENGTH).unwrap();
    let unholy = s.find_in_graveyard(P0, &UNHOLY_STRENGTH).unwrap();
    // Wild Growth enchants lands: it can't be attached to the token.
    let mut cards = offered(&s);
    cards.sort();
    let mut expected = vec![holy, unholy];
    expected.sort();
    assert_eq!(cards, expected);
    // The Cat from hand, the Bird nothing, the Ox from the graveyard.
    let s = choose(&s, P0, vec![holy]);
    assert_eq!(pt(&s, cat), (2, 3));
    let s = choose(&s, P0, vec![]);
    let s = choose(&s, P0, vec![unholy]);
    assert_eq!(pt(&s, bird), (1, 1));
    assert_eq!(pt(&s, ox), (4, 5));
    assert!(s.pending.is_none() && s.stack.is_empty());
    assert!(s.find_in_hand(P0, &WILD_GROWTH).is_some());
}

/// Ox Drover: "Whenever this creature enters or attacks, target opponent
/// creates a 2/4 white Ox creature token and you draw a card." "This creature
/// can't be blocked by Oxen."
#[test]
fn ox_drover_gives_an_ox_that_cant_block_it() {
    let s = Scenario::new()
        .turn(2)
        .hand(P0, &[OX_DROVER])
        .mana(P0, ManaType::White, 4)
        .unknown_library(P0, 5)
        .build();
    let s = play(&s, P0, &OX_DROVER, vec![]);
    let s = if s.pending.is_some() {
        choose_targets(&s, P0, vec![Target::Player(P1)])
    } else {
        s
    };
    let s = resolve_top(&s);
    assert_eq!(pt(&s, token_of(&s, P1, "Ox")), (2, 4));
    assert_eq!(s.player(P0).hand.len(), 1);

    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[OX_DROVER])
        .battlefield(P1, &[GRIZZLY_BEARS, YOKED_OX])
        .unknown_library(P0, 5)
        .build();
    let drover = bf(&s, P0, &OX_DROVER);
    let s = attack(&s, P0, &[drover], P1);
    let s = if s.pending.is_some() {
        choose_targets(&s, P0, vec![Target::Player(P1)])
    } else {
        s
    };
    assert!(!s.object(drover).unwrap().tapped, "vigilance");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 1);
    let s = to_declare_blockers(&s);
    for ox in s
        .permanents_controlled_by(P1)
        .into_iter()
        .filter(|id| s.characteristics(*id).unwrap().has_subtype("Ox"))
    {
        assert!(try_declare_blocks(&s, P1, &[(ox, drover)]).is_err());
    }
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    assert!(try_declare_blocks(&s, P1, &[(bears, drover)]).is_ok());
}

/// P0's Grizzly Bears, enchanted by Songbirds' Blessing, have attacked with
/// this library, and the ability has begun to resolve.
fn blessing(library: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &SONGBIRDS_BLESSING, P0, &GRIZZLY_BEARS)
        .library(P0, library)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    resolve_top(&attack(&s, P0, &[bears], P1))
}

/// Songbirds' Blessing: "Whenever enchanted creature attacks, reveal cards
/// from the top of your library until you reveal an Aura card. You may put
/// that card onto the battlefield. If you don't, put it into your hand. Put
/// the rest on the bottom of your library in a random order."
#[test]
fn songbirds_blessing_finds_an_aura() {
    let s = blessing(&[FOREST, SHOCK, HOLY_STRENGTH, OPT, PLAINS]);
    let aura = offered(&s);
    assert_eq!(aura.len(), 1);
    let bottom = |s: &GameState| {
        let library = s.player(P0).library.clone();
        assert_eq!(library.len(), 4);
        assert_eq!(s.object(library[0]).unwrap().card.name, "Opt");
        assert_eq!(s.object(library[1]).unwrap().card.name, "Plains");
    };

    let hand = choose(&s, P0, vec![]);
    assert!(hand.find_in_hand(P0, &HOLY_STRENGTH).is_some());
    bottom(&hand);

    let mut s = choose(&s, P0, aura);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    if s.pending.is_some() {
        s = choose(&s, P0, vec![bears]);
    }
    assert_eq!(pt(&s, bears), (3, 4));
    bottom(&s);
}

/// Ruling: an Aura that can't be attached to anything goes to the hand.
#[test]
fn songbirds_blessing_aura_with_nothing_to_enchant() {
    let s = blessing(&[SHOCK, WILD_GROWTH, OPT]);
    assert!(s.pending.is_none(), "it isn't offered");
    assert!(s.find_in_hand(P0, &WILD_GROWTH).is_some());
    assert_eq!(s.player(P0).library.len(), 2);
}

/// No Aura in the library: every card is revealed and put on the bottom.
#[test]
fn songbirds_blessing_without_an_aura() {
    let s = blessing(&[SHOCK, OPT]);
    assert!(s.pending.is_none() && s.stack.is_empty());
    assert_eq!(s.player(P0).library.len(), 2);
    assert!(s.player(P0).hand.is_empty());
}

/// P0 casting Unfinished Business with these cards in the graveyard, the
/// first being the creature.
fn unfinished_business(graveyard: &[OracleId]) -> (GameState, Vec<Target>) {
    let s = Scenario::new()
        .hand(P0, &[UNFINISHED_BUSINESS])
        .mana(P0, ManaType::White, 5)
        .graveyard(P0, graveyard)
        .card_in_hand(
            P1,
            CardDefinition::instant(OracleId::new("test-erase"), "Erase It", "{0}").spell(
                vec![TargetSpec::object(ObjectFilter::card_in_graveyard())],
                Effect::exile(Objects::Target(0)),
            ),
        )
        .build();
    let targets = graveyard
        .iter()
        .map(|c| Target::Object(s.find_in_graveyard(P0, c).unwrap()))
        .collect();
    (s, targets)
}

/// Unfinished Business: "Return target creature card from your graveyard to
/// the battlefield, then return up to two target Aura and/or Equipment cards
/// from your graveyard to the battlefield attached to that creature."
#[test]
fn unfinished_business_returns_a_creature_with_its_gear() {
    let (s, targets) = unfinished_business(&[GRIZZLY_BEARS, HOLY_STRENGTH, BONESPLITTER]);
    let s = play(&s, P0, &UNFINISHED_BUSINESS, targets.clone());
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert_eq!(pt(&s, bears), (5, 4));
    for card in [&HOLY_STRENGTH, &BONESPLITTER] {
        assert_eq!(s.object(bf(&s, P0, card)).unwrap().attached_to, Some(bears));
    }

    // "Up to two": none is fine.
    let (s, targets) = unfinished_business(&[GRIZZLY_BEARS, HOLY_STRENGTH]);
    let s = play(&s, P0, &UNFINISHED_BUSINESS, targets[..1].to_vec());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P0, &HOLY_STRENGTH).is_some());

    // The second targets are Auras and Equipment only.
    let (s, targets) = unfinished_business(&[GRIZZLY_BEARS, SERRA_ANGEL]);
    assert!(try_cast(&s, P0, &UNFINISHED_BUSINESS, targets, Payment::from_pool()).is_err());
}

/// "(If the Auras can't enchant that creature, they remain in your
/// graveyard.)"
#[test]
fn unfinished_business_leaves_an_aura_that_cant_enchant_it() {
    let (s, targets) = unfinished_business(&[GRIZZLY_BEARS, WILD_GROWTH, BONESPLITTER]);
    let s = play(&s, P0, &UNFINISHED_BUSINESS, targets);
    assert!(s.find_in_graveyard(P0, &WILD_GROWTH).is_some());
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert_eq!(pt(&s, bears), (4, 2));
}

/// Ruling: Equipment that can't be attached to the creature enters
/// unattached. With the creature card gone, the Aura has nothing to enchant.
#[test]
fn unfinished_business_with_the_creature_gone() {
    let (s, targets) = unfinished_business(&[GRIZZLY_BEARS, HOLY_STRENGTH, BONESPLITTER]);
    let s = cast(
        &s,
        P0,
        &UNFINISHED_BUSINESS,
        targets.clone(),
        Payment::from_pool(),
    );
    let s = act(&s, GameAction::pass(P0));
    let erase = s.player(P1).hand[0];
    let s = cast_from(&s, P1, erase, vec![targets[0]], Payment::default()).unwrap();
    let s = resolve_stack(&s);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.find_in_graveyard(P0, &HOLY_STRENGTH).is_some());
    let axe = bf(&s, P0, &BONESPLITTER);
    assert_eq!(s.object(axe).unwrap().attached_to, None);
}

/// Court of Ardenvale: "At the beginning of your upkeep, return target
/// permanent card with mana value 3 or less from your graveyard to your hand.
/// If you're the monarch, return that permanent card to the battlefield
/// instead."
#[test]
fn court_of_ardenvale_returns_a_cheap_permanent_card() {
    let upkeep = |monarch: PlayerId| {
        let s = Scenario::new()
            .turn(2)
            .active_player(P1)
            .monarch(monarch)
            .battlefield(P0, &[COURT_OF_ARDENVALE])
            .graveyard(P0, &[GRIZZLY_BEARS, SERRA_ANGEL, OPT])
            .unknown_library(P0, 8)
            .unknown_library(P1, 8)
            .build();
        let s = advance_until(&s, |s| s.turn.active_player == P0 && s.pending.is_some());
        let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
        // Neither the Angel nor the instant can be the target.
        for card in [SERRA_ANGEL, OPT] {
            let id = s.find_in_graveyard(P0, &card).unwrap();
            let action = GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(id)],
            };
            assert!(apply(&s, action, &ApplyFlags::NONE).is_err());
        }
        resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]))
    };
    let s = upkeep(P1);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    let s = upkeep(P0);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// "When this enchantment enters, you become the monarch."
#[test]
fn court_of_ardenvale_makes_you_the_monarch() {
    let s = Scenario::new()
        .monarch(P1)
        .hand(P0, &[COURT_OF_ARDENVALE])
        .mana(P0, ManaType::White, 4)
        .build();
    let s = play(&s, P0, &COURT_OF_ARDENVALE, vec![]);
    assert_eq!(resolve_stack(&s).monarch, Some(P0));
}
