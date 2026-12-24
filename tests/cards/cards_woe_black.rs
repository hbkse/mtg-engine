//! Behaviour tests for the black Wilds of Eldraine (WOE) cards, each checked
//! against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Tangled Colony: "When this creature dies, create X 1/1 black Rat creature
/// tokens with 'This token can't block,' where X is the amount of damage
/// dealt to it this turn." Rulings: all the damage counts, excess included;
/// damage dealt to another creature doesn't.
#[test]
fn tangled_colony_makes_a_rat_for_each_damage_dealt_to_it() {
    let s = Scenario::new()
        .battlefield(P0, &[TANGLED_COLONY])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[LIGHTNING_BOLT, SHOCK])
        .mana(P0, ManaType::Red, 2)
        .build();
    let colony = s.find_on_battlefield(P0, &TANGLED_COLONY).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(colony)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &TANGLED_COLONY).is_none());
    let s = resolve_top(&s);
    assert_eq!(permanents_named(&s, P0, "Rat Token").len(), 3);
}

/// Ashiok, Wicked Manipulator: "If you would pay life while your library has
/// at least that many cards in it, exile that many cards from the top of
/// your library instead." Rulings: not optional; with too few cards the life
/// is paid; no more life than you have can be paid.
#[test]
fn ashiok_exiles_cards_instead_of_paying_life() {
    let position = |library: usize| {
        Scenario::new()
            .battlefield(P0, &[ASHIOK_WICKED_MANIPULATOR, GREED])
            .unknown_library(P0, library)
            .mana(P0, ManaType::Black, 1)
            .build()
    };
    let pay = |s: &GameState| {
        let greed = s.find_on_battlefield(P0, &GREED).unwrap();
        let index = ability_index(s, greed, "Draw a card");
        resolve_top(&activate(s, P0, greed, index, vec![], Payment::from_pool()).unwrap())
    };
    let s = pay(&position(4));
    assert_eq!(s.player(P0).life, 20);
    assert_eq!(s.exile.len(), 2);
    assert_eq!(s.player(P0).library.len(), 1);
    let s = pay(&position(1));
    assert_eq!(s.player(P0).life, 18);
    assert!(s.exile.is_empty());
}

/// Ashiok's +1: "Look at the top two cards of your library. Exile one of
/// them and put the other into your hand." −2: two Nightmares that grow at
/// the beginning of combat on your turn if a card was put into exile this
/// turn.
#[test]
fn ashiok_plus_one_exiles_one_and_takes_the_other_then_nightmares_grow() {
    let s = Scenario::new()
        .battlefield(P0, &[ASHIOK_WICKED_MANIPULATOR])
        .library(P0, &[ISLAND, GRIZZLY_BEARS, PLAINS])
        .build();
    let ashiok = s
        .find_on_battlefield(P0, &ASHIOK_WICKED_MANIPULATOR)
        .unwrap();
    let index = ability_index(&s, ashiok, "+1:");
    let s = resolve_top(&activate(&s, P0, ashiok, index, vec![], Payment::from_pool()).unwrap());
    let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
    let s = choose(&s, P0, vec![bears]);
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    assert_eq!(s.exile.len(), 1);
    assert_eq!(s.player(P0).library.len(), 1, "Plains stays");

    // −2: two Nightmares; at the beginning of combat on your turn each gets
    // a counter only if a card was put into exile this turn (here by Greed's
    // life payment, replaced by Ashiok).
    for exiled in [false, true] {
        let s = Scenario::new()
            .battlefield(P0, &[ASHIOK_WICKED_MANIPULATOR, GREED])
            .unknown_library(P0, 5)
            .mana(P0, ManaType::Black, 1)
            .build();
        let s = if exiled {
            let greed = s.find_on_battlefield(P0, &GREED).unwrap();
            let index = ability_index(&s, greed, "Draw a card");
            resolve_top(&activate(&s, P0, greed, index, vec![], Payment::from_pool()).unwrap())
        } else {
            s
        };
        let ashiok = s
            .find_on_battlefield(P0, &ASHIOK_WICKED_MANIPULATOR)
            .unwrap();
        let index = ability_index(&s, ashiok, "−2:");
        let s =
            resolve_top(&activate(&s, P0, ashiok, index, vec![], Payment::from_pool()).unwrap());
        let nightmares = permanents_named(&s, P0, "Nightmare Token");
        assert_eq!(nightmares.len(), 2);
        let s = advance_until(&s, |s| s.turn.step == Step::BeginningOfCombat);
        let s = advance_until(&s, |s| s.stack.is_empty());
        for n in &nightmares {
            assert_eq!(
                s.power(*n),
                Some(if exiled { 2 } else { 1 }),
                "exiled: {exiled}"
            );
        }
    }
}

/// Ashiok's −7: "Target player exiles the top X cards of their library,
/// where X is the total mana value of cards you own in exile."
#[test]
fn ashiok_minus_seven_exiles_by_the_mana_value_you_own_in_exile() {
    let s = Scenario::new()
        .battlefield(P0, &[ASHIOK_WICKED_MANIPULATOR])
        .counters(P0, &ASHIOK_WICKED_MANIPULATOR, CounterKind::Loyalty, 2)
        .exile(P0, &[SERRA_ANGEL])
        .exile(P1, &[HILL_GIANT])
        .unknown_library(P1, 10)
        .build();
    let ashiok = s
        .find_on_battlefield(P0, &ASHIOK_WICKED_MANIPULATOR)
        .unwrap();
    let index = ability_index(&s, ashiok, "−7:");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            ashiok,
            index,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(
        s.player(P1).library.len(),
        5,
        "Serra Angel's 5; not the opponent's Giant"
    );
}

/// Twisted Sewer-Witch: "When this creature enters, create a 1/1 black Rat
/// creature token with 'This creature can't block.' Then for each Rat you
/// control, create a Wicked Role token attached to that Rat." An
/// opponent's Rat gets none.
#[test]
fn twisted_sewer_witch_puts_a_wicked_role_on_each_of_your_rats() {
    let rat = || CardDefinition::creature_token("Rat", &[Color::Black], &["Rat"], 1, 1);
    let s = Scenario::new()
        .mana(P0, ManaType::Black, 5)
        .permanent(P0, rat())
        .permanent(P1, rat())
        .hand(P0, &[TWISTED_SEWER_WITCH])
        .build();
    let theirs = s.find_on_battlefield_named(P1, "Rat Token").unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TWISTED_SEWER_WITCH,
        vec![],
        Payment::from_pool(),
    ));

    let s = resolve_top(&s);

    let rats: Vec<ObjectId> = s
        .battlefield
        .iter()
        .copied()
        .filter(|id| {
            let o = s.object(*id).unwrap();
            o.controller == P0 && o.card.name == "Rat Token"
        })
        .collect();
    assert_eq!(rats.len(), 2);
    for r in rats {
        assert_eq!(s.power(r), Some(2), "Wicked: +1/+1");
    }
    assert_eq!(s.power(theirs), Some(1));
    let wicked = s
        .battlefield
        .iter()
        .filter(|id| s.object(**id).unwrap().card.name == "Wicked")
        .count();
    assert_eq!(wicked, 2);
}

/// A target choice for a trigger put on the stack: answered when the engine
/// asks for it.
fn targets_if_asked(s: &GameState, player: PlayerId, targets: Vec<Target>) -> GameState {
    if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(s, player, targets)
    } else {
        s.clone()
    }
}

fn permanents_named(s: &GameState, player: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == player && o.card.name == name)
        .map(|o| o.id)
        .collect()
}

/// Bargain (702.166): sacrificing `permanent` as an optional additional cost.
fn bargain_with(permanent: ObjectId) -> Payment {
    Payment {
        additional: vec![
            AdditionalCost::OptionalCost,
            AdditionalCost::Sacrifice(permanent),
        ],
        ..Payment::from_pool()
    }
}

/// Ashiok's Reaper: "Whenever an enchantment you control is put into a
/// graveyard from the battlefield, draw a card."
#[test]
fn ashioks_reaper_draws_when_your_enchantment_goes_to_the_graveyard() {
    let s = Scenario::new()
        .mana(P0, ManaType::White, 4)
        .battlefield(P0, &[ASHIOKS_REAPER, GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .attached(P0, &PACIFISM, P0, &GRIZZLY_BEARS)
        .attached(P1, &PACIFISM, P1, &GRIZZLY_BEARS)
        .hand(P0, &[DISENCHANT, DISENCHANT])
        .library(P0, &[ISLAND, ISLAND])
        .build();
    let mine = s.find_on_battlefield(P0, &PACIFISM).unwrap();
    let theirs = s.find_on_battlefield(P1, &PACIFISM).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DISENCHANT,
        vec![Target::Object(theirs)],
        Payment::from_pool(),
    ));
    assert!(
        s.stack.is_empty(),
        "an opponent's enchantment doesn't count"
    );
    let hand = s.player(P0).hand.len();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DISENCHANT,
        vec![Target::Object(mine)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), hand, "cast one, drew one");
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
}

/// Back for Seconds: "Return up to two target creature cards from your
/// graveyard to your hand. If this spell was bargained, you may put one of
/// those cards with mana value 4 or less onto the battlefield instead."
#[test]
fn back_for_seconds_returns_two_creatures_to_hand() {
    let s = Scenario::new()
        .mana(P0, ManaType::Black, 3)
        .graveyard(P0, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .hand(P0, &[BACK_FOR_SECONDS])
        .build();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BACK_FOR_SECONDS,
        vec![Target::Object(bears), Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_hand(P0, &SERRA_ANGEL).is_some());
}

/// Back for Seconds, bargained: one card with mana value 4 or less may go onto
/// the battlefield; the other still goes to hand.
#[test]
fn back_for_seconds_bargained_puts_a_cheap_creature_onto_the_battlefield() {
    let s = Scenario::new()
        .mana(P0, ManaType::Black, 3)
        .battlefield(P0, &[FOUNTAINPORT_BELL])
        .graveyard(P0, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .hand(P0, &[BACK_FOR_SECONDS])
        .build();
    let bell = s.find_on_battlefield(P0, &FOUNTAINPORT_BELL).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BACK_FOR_SECONDS,
        vec![Target::Object(bears), Target::Object(angel)],
        bargain_with(bell),
    ));
    // Only the Bears have mana value 4 or less.
    let s = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseObjects { candidates, .. },
            ..
        }) => {
            assert_eq!(candidates.len(), 1);
            choose(&s, P0, candidates.clone())
        }
        other => panic!("expected a choice, got {other:?}"),
    };
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_hand(P0, &SERRA_ANGEL).is_some());
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_none());
}

/// Barrow Naughty: "Flying. This creature has lifelink as long as you control
/// another Faerie. {2}{B}: This creature gets +1/+0 until end of turn."
#[test]
fn barrow_naughty_has_lifelink_with_another_faerie() {
    let s = Scenario::new()
        .mana(P0, ManaType::Black, 3)
        .battlefield(P0, &[BARROW_NAUGHTY])
        .build();
    let naughty = s.find_on_battlefield(P0, &BARROW_NAUGHTY).unwrap();
    assert!(!s.has_keyword(naughty, Keyword::Lifelink));
    let index = ability_index(&s, naughty, "+1/+0");
    let s = resolve_top(&activate(&s, P0, naughty, index, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(naughty), Some(2));

    let s = Scenario::new()
        .battlefield(P0, &[BARROW_NAUGHTY, SNAREMASTER_SPRITE])
        .build();
    let naughty = s.find_on_battlefield(P0, &BARROW_NAUGHTY).unwrap();
    assert!(s.has_keyword(naughty, Keyword::Lifelink));
    // The opponent's Faerie doesn't count.
    let s = Scenario::new()
        .battlefield(P0, &[BARROW_NAUGHTY])
        .battlefield(P1, &[SNAREMASTER_SPRITE])
        .build();
    let naughty = s.find_on_battlefield(P0, &BARROW_NAUGHTY).unwrap();
    assert!(!s.has_keyword(naughty, Keyword::Lifelink));
}

/// Beseech the Mirror: "Search your library for a card, exile it face down,
/// then shuffle. If this spell was bargained, you may cast the exiled card
/// without paying its mana cost if that spell's mana value is 4 or less. Put
/// the exiled card into your hand if it wasn't cast this way."
#[test]
fn beseech_the_mirror_puts_the_card_in_hand_when_not_bargained() {
    let s = Scenario::new()
        .mana(P0, ManaType::Black, 4)
        .hand(P0, &[BESEECH_THE_MIRROR])
        .library(P0, &[ISLAND, GRIZZLY_BEARS, PLAINS])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BESEECH_THE_MIRROR,
        vec![],
        Payment::from_pool(),
    ));
    let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
    let s = choose(&s, P0, vec![bears]);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
}

/// Bargained: a card with mana value 4 or less may be cast free; otherwise it
/// goes to the hand (also when you decline).
#[test]
fn beseech_the_mirror_bargained_casts_cheap_cards_free() {
    let setup = || {
        Scenario::new()
            .mana(P0, ManaType::Black, 4)
            .battlefield(P0, &[FOUNTAINPORT_BELL])
            .hand(P0, &[BESEECH_THE_MIRROR])
            .library(P0, &[ISLAND, GRIZZLY_BEARS, SERRA_ANGEL])
            .build()
    };
    // Mana value 2: cast for free.
    let s = setup();
    let bell = s.find_on_battlefield(P0, &FOUNTAINPORT_BELL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BESEECH_THE_MIRROR,
        vec![],
        bargain_with(bell),
    ));
    let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
    let s = choose(&s, P0, vec![bears]);
    let card = s
        .exile
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.name == "Grizzly Bears")
        .unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], free()).unwrap());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_none());

    // Mana value 5: not cast, into the hand.
    let s = setup();
    let bell = s.find_on_battlefield(P0, &FOUNTAINPORT_BELL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BESEECH_THE_MIRROR,
        vec![],
        bargain_with(bell),
    ));
    let angel = find_in_library(&s, P0, &SERRA_ANGEL).unwrap();
    let s = choose(&s, P0, vec![angel]);
    // It couldn't be cast as a spell with mana value 4 or less, so it isn't
    // offered (rule 601.3): it goes straight into the hand.
    assert!(s.pending.is_none(), "{:?}", s.pending);
    assert!(s.find_in_hand(P0, &SERRA_ANGEL).is_some());
}

/// "If that spell's mana value is 4 or less": the spell as proposed (rules
/// 601.2b-c, 716.3): an Adventurer card whose own mana value is 7 may be
/// cast as its two-mana Adventure, but not as itself.
#[test]
fn beseech_the_mirror_judges_the_spell_cast_not_the_card() {
    let s = Scenario::new()
        .mana(P0, ManaType::Black, 4)
        .battlefield(P0, &[FOUNTAINPORT_BELL])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[BESEECH_THE_MIRROR])
        .library(P0, &[ISLAND, VIRTUE_OF_PERSISTENCE_LOCTHWAIN_SCORN])
        .build();
    let bell = s.find_on_battlefield(P0, &FOUNTAINPORT_BELL).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BESEECH_THE_MIRROR,
        vec![],
        bargain_with(bell),
    ));
    let virtue = find_in_library(&s, P0, &VIRTUE_OF_PERSISTENCE_LOCTHWAIN_SCORN).unwrap();
    let s = choose(&s, P0, vec![virtue]);
    let card = s
        .exile
        .iter()
        .copied()
        .find(|id| {
            s.object(*id).unwrap().card.oracle_id == Some(VIRTUE_OF_PERSISTENCE_LOCTHWAIN_SCORN)
        })
        .unwrap();
    assert!(
        cast_from(&s, P0, card, vec![], free()).is_err(),
        "mana value 7"
    );
    let s =
        resolve_top(&cast_adventure(&s, P0, card, vec![Target::Object(giant)], free()).unwrap());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert_eq!(s.player(P0).life, 22);
    assert!(
        s.find_in_hand(P0, &VIRTUE_OF_PERSISTENCE_LOCTHWAIN_SCORN)
            .is_none()
    );
}

/// Candy Grapple: "Target creature gets -3/-3 until end of turn. If this
/// spell was bargained, that creature gets -5/-5 until end of turn instead."
#[test]
fn candy_grapple_shrinks_by_three_or_five_when_bargained() {
    let s = Scenario::new()
        .mana(P0, ManaType::Black, 2)
        .battlefield(P0, &[FOUNTAINPORT_BELL])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[CANDY_GRAPPLE])
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let bell = s.find_on_battlefield(P0, &FOUNTAINPORT_BELL).unwrap();
    let plain = resolve_top(&cast(
        &s,
        P0,
        &CANDY_GRAPPLE,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert_eq!(plain.power(angel), Some(1));
    let bargained = resolve_top(&cast(
        &s,
        P0,
        &CANDY_GRAPPLE,
        vec![Target::Object(angel)],
        bargain_with(bell),
    ));
    assert!(bargained.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
}

/// Price of Beauty: "Create a Wicked Role token attached to target creature
/// you control."
#[test]
fn price_of_beauty_gives_a_wicked_role_then_the_witch_has_menace() {
    let s = Scenario::new()
        .mana(P0, ManaType::Black, 4)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[CONCEITED_WITCH_PRICE_OF_BEAUTY])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let card = s
        .find_in_hand(P0, &CONCEITED_WITCH_PRICE_OF_BEAUTY)
        .unwrap();
    assert!(
        cast_adventure(
            &s,
            P0,
            card,
            vec![Target::Object(theirs)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(
        &cast_adventure(
            &s,
            P0,
            card,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let role = s.find_on_battlefield_named(P0, "Wicked").unwrap();
    assert_eq!(s.object(role).unwrap().attached_to, Some(bears));
    let witch = exiled(&s, &CONCEITED_WITCH_PRICE_OF_BEAUTY);
    let s = resolve_top(&cast_from(&s, P0, witch, vec![], Payment::from_pool()).unwrap());
    let witch = s
        .find_on_battlefield(P0, &CONCEITED_WITCH_PRICE_OF_BEAUTY)
        .unwrap();
    assert!(s.has_keyword(witch, Keyword::Menace));
}

/// Dream Spoilers: "Whenever you cast a spell during an opponent's turn, up
/// to one target creature an opponent controls gets -1/-1 until end of turn."
#[test]
fn dream_spoilers_triggers_only_during_an_opponents_turn() {
    let on_their_turn = Scenario::new()
        .active_player(P1)
        .mana(P0, ManaType::Red, 1)
        .battlefield(P0, &[DREAM_SPOILERS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[LIGHTNING_BOLT])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bears = on_their_turn
        .find_on_battlefield(P1, &GRIZZLY_BEARS)
        .unwrap();
    let s = act(&on_their_turn, GameAction::pass(P1));
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&targets_if_asked(&s, P0, vec![Target::Object(bears)]));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(1), Some(1)));

    let on_my_turn = Scenario::new()
        .mana(P0, ManaType::Red, 1)
        .battlefield(P0, &[DREAM_SPOILERS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[LIGHTNING_BOLT])
        .build();
    let s = cast(
        &on_my_turn,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 1, "no trigger on my own turn");
}

/// Ego Drain: "Target opponent reveals their hand. You choose a nonland card
/// from it. That player discards that card. If you don't control a Faerie,
/// exile a card from your hand."
#[test]
fn ego_drain_discards_a_nonland_card_and_exiles_one_of_yours_without_a_faerie() {
    let setup = |faerie: bool| {
        let mut sc = Scenario::new()
            .mana(P0, ManaType::Black, 1)
            .hand(P0, &[EGO_DRAIN, PLAINS])
            .hand(P1, &[GRIZZLY_BEARS, FOREST]);
        if faerie {
            sc = sc.battlefield(P0, &[SNAREMASTER_SPRITE]);
        }
        sc.build()
    };
    let s = setup(false);
    let bears = s.find_in_hand(P1, &GRIZZLY_BEARS).unwrap();
    let mut s = resolve_top(&cast(
        &s,
        P0,
        &EGO_DRAIN,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    for _ in 0..3 {
        s = match s.pending.clone() {
            Some(Decision::EffectChoice {
                choice: EffectChoice::ChooseCards { candidates, .. },
                ..
            }) => choose(&s, P0, vec![candidates[0]]),
            _ => break,
        };
    }
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_hand(P1, &FOREST).is_some());
    assert!(
        s.object(bears).is_none() || s.find_in_hand(P1, &GRIZZLY_BEARS).is_none(),
        "discarded"
    );
    assert_eq!(s.exile.len(), 1, "I exiled a card from my hand");
    assert!(s.player(P0).hand.is_empty());

    // With a Faerie nothing is exiled.
    let s = setup(true);
    let mut s = resolve_top(&cast(
        &s,
        P0,
        &EGO_DRAIN,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    for _ in 0..3 {
        s = match s.pending.clone() {
            Some(Decision::EffectChoice {
                choice: EffectChoice::ChooseCards { candidates, .. },
                ..
            }) => choose(&s, P0, vec![candidates[0]]),
            _ => break,
        };
    }
    assert!(s.exile.is_empty());
    assert!(s.find_in_hand(P0, &PLAINS).is_some());
}

/// The End: "This spell costs {2} less to cast if your life total is 5 or
/// less. Exile target creature or planeswalker. Search its controller's
/// graveyard, hand, and library for any number of cards with the same name as
/// that permanent and exile them. That player shuffles, then draws a card for
/// each card exiled from their hand this way."
#[test]
fn the_end_exiles_every_copy_and_the_player_draws_for_cards_from_hand() {
    let s = Scenario::new()
        .mana(P0, ManaType::Black, 4)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P1, &[GRIZZLY_BEARS, FOREST])
        .graveyard(P1, &[GRIZZLY_BEARS])
        .library(P1, &[GRIZZLY_BEARS, ISLAND, PLAINS])
        .hand(P0, &[THE_END])
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let mut s = resolve_top(&cast(
        &s,
        P0,
        &THE_END,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(
        matches!(
            s.pending,
            Some(Decision::EffectChoice {
                choice: EffectChoice::ChooseCards { .. },
                ..
            })
        ),
        "got {:?}",
        s.pending
    );
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = s.pending.clone()
    else {
        unreachable!()
    };
    assert_eq!(candidates.len(), 3, "graveyard, hand and library copies");
    s = choose(&s, P0, candidates);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_none());
    assert!(find_in_library(&s, P1, &GRIZZLY_BEARS).is_none());
    // Four copies exiled (battlefield, graveyard, hand, library); the hand
    // card gives one draw (the Forest stays, plus one drawn card).
    assert_eq!(s.exile.len(), 4);
    assert_eq!(s.player(P1).hand.len(), 2);
}

/// The End costs {2} less with 5 or less life.
#[test]
fn the_end_costs_two_less_at_five_life_or_less() {
    let setup = |life: i32| {
        Scenario::new()
            .mana(P0, ManaType::Black, 2)
            .life(P0, life)
            .battlefield(P1, &[GRIZZLY_BEARS])
            .hand(P0, &[THE_END])
            .build()
    };
    let target = |s: &GameState| {
        vec![Target::Object(
            s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap(),
        )]
    };
    let s = setup(6);
    assert!(try_cast(&s, P0, &THE_END, target(&s), Payment::from_pool()).is_err());
    let s = setup(5);
    assert!(try_cast(&s, P0, &THE_END, target(&s), Payment::from_pool()).is_ok());
}

/// Eriette's Whisper: "Target opponent discards two cards. Create a Wicked
/// Role token attached to up to one target creature you control."
#[test]
fn eriettes_whisper_discards_two_and_gives_a_wicked_role() {
    let s = Scenario::new()
        .mana(P0, ManaType::Black, 4)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P1, &[FOREST, ISLAND, PLAINS])
        .hand(P0, &[ERIETTES_WHISPER])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ERIETTES_WHISPER,
        vec![Target::Player(P1), Target::Object(bears)],
        Payment::from_pool(),
    ));
    let hand = s.player(P1).hand.clone();
    let s = choose(&s, P1, hand[..2].to_vec());
    assert_eq!(s.player(P1).hand.len(), 1);
    assert_eq!(s.player(P1).graveyard.len(), 2);
    let role = s.find_on_battlefield_named(P0, "Wicked").unwrap();
    assert_eq!(s.object(role).unwrap().attached_to, Some(bears));
    assert_eq!(s.power(bears), Some(3));
}

/// Faerie Dreamthief: "Flying. When this creature enters, surveil 1.
/// {2}{B}, Exile this card from your graveyard: You draw a card and you lose
/// 1 life."
#[test]
fn faerie_dreamthief_surveils_and_cycles_from_the_graveyard() {
    let s = Scenario::new()
        .mana(P0, ManaType::Black, 1)
        .hand(P0, &[FAERIE_DREAMTHIEF])
        .library(P0, &[ISLAND, ISLAND])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FAERIE_DREAMTHIEF,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Surveil { .. },
            ..
        })
    ));

    let s = Scenario::new()
        .mana(P0, ManaType::Black, 3)
        .graveyard(P0, &[FAERIE_DREAMTHIEF])
        .library(P0, &[ISLAND])
        .build();
    let card = s.find_in_graveyard(P0, &FAERIE_DREAMTHIEF).unwrap();
    let index = ability_index(&s, card, "Exile this card");
    let s = resolve_top(&activate(&s, P0, card, index, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    assert_eq!(s.player(P0).life, 19);
    assert_eq!(s.exile.len(), 1);
}

/// Faerie Fencing: "Target creature gets -X/-X until end of turn. That
/// creature gets an additional -3/-3 until end of turn if you controlled a
/// Faerie as you cast this spell."
#[test]
fn faerie_fencing_gets_an_additional_three_with_a_faerie() {
    let setup = |faerie: bool| {
        let mut sc = Scenario::new()
            .mana(P0, ManaType::Black, 3)
            .battlefield(P1, &[SERRA_ANGEL])
            .hand(P0, &[FAERIE_FENCING]);
        if faerie {
            sc = sc.battlefield(P0, &[SNAREMASTER_SPRITE]);
        }
        sc.build()
    };
    let s = setup(false);
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &FAERIE_FENCING,
        vec![Target::Object(angel)],
        2,
        Payment::from_pool(),
    ));
    assert_eq!((s.power(angel), s.toughness(angel)), (Some(2), Some(2)));

    let s = setup(true);
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &FAERIE_FENCING,
        vec![Target::Object(angel)],
        2,
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none(), "-5/-5");
}

/// Feed the Cauldron: "Destroy target creature with mana value 3 or less. If
/// it's your turn, create a Food token."
#[test]
fn feed_the_cauldron_makes_a_food_only_on_your_turn() {
    let setup = |my_turn: bool| {
        let mut sc = Scenario::new()
            .mana(P0, ManaType::Black, 3)
            .hand(P0, &[FEED_THE_CAULDRON])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5);
        if !my_turn {
            sc = sc.active_player(P1);
        }
        let sc = sc.battlefield(P1, &[GRIZZLY_BEARS, SERRA_ANGEL]);
        let s = sc.build();
        if my_turn {
            s
        } else {
            act(&s, GameAction::pass(P1))
        }
    };
    let s = setup(true);
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &FEED_THE_CAULDRON,
            vec![Target::Object(angel)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &FEED_THE_CAULDRON,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield_named(P0, "Food Token").is_some());

    let s = setup(false);
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FEED_THE_CAULDRON,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield_named(P0, "Food Token").is_none());
}

/// Fell Horseman: "When this creature dies, put it on the bottom of its
/// owner's library."
#[test]
fn fell_horseman_goes_to_the_bottom_of_the_library_when_it_dies() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 1)
        .battlefield(P0, &[FELL_HORSEMAN_DEATHLY_RIDE])
        .hand(P0, &[LIGHTNING_BOLT])
        .library(P0, &[ISLAND, PLAINS])
        .build();
    let horseman = s
        .find_on_battlefield(P0, &FELL_HORSEMAN_DEATHLY_RIDE)
        .unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(horseman)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(
        s.player(P0)
            .graveyard
            .iter()
            .all(|id| s.object(*id).unwrap().card.name != "Fell Horseman")
    );
    let bottom = *s.player(P0).library.last().unwrap();
    assert_eq!(s.object(bottom).unwrap().card.name, "Fell Horseman");
}

/// Deathly Ride: "Return target creature card from your graveyard to your
/// hand."
#[test]
fn deathly_ride_returns_a_creature_card_to_hand() {
    let s = Scenario::new()
        .mana(P0, ManaType::Black, 2)
        .graveyard(P0, &[GRIZZLY_BEARS, LIGHTNING_BOLT])
        .hand(P0, &[FELL_HORSEMAN_DEATHLY_RIDE])
        .build();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let card = s.find_in_hand(P0, &FELL_HORSEMAN_DEATHLY_RIDE).unwrap();
    assert!(
        cast_adventure(
            &s,
            P0,
            card,
            vec![Target::Object(bolt)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(
        &cast_adventure(
            &s,
            P0,
            card,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
}

/// Gumdrop Poisoner: "Lifelink. When this creature enters, up to one target
/// creature gets -X/-X until end of turn, where X is the amount of life you
/// gained this turn."
#[test]
fn gumdrop_poisoner_shrinks_a_creature_by_the_life_you_gained() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Black, 3)
        .battlefield(P0, &[HEARTFLAME_DUELIST_HEARTFLAME_SLASH])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[LIGHTNING_BOLT, GUMDROP_POISONER_TEMPT_WITH_TREATS])
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    // Lifelink Bolt to the face: gain 3.
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&cast(
        &s,
        P0,
        &GUMDROP_POISONER_TEMPT_WITH_TREATS,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&targets_if_asked(&s, P0, vec![Target::Object(giant)]));
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none(), "-3/-3");
}

/// Tempt with Treats: "Create a Food token."
#[test]
fn tempt_with_treats_makes_a_food() {
    let s = Scenario::new()
        .mana(P0, ManaType::Black, 1)
        .hand(P0, &[GUMDROP_POISONER_TEMPT_WITH_TREATS])
        .build();
    let card = s
        .find_in_hand(P0, &GUMDROP_POISONER_TEMPT_WITH_TREATS)
        .unwrap();
    let s = resolve_top(&cast_adventure(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield_named(P0, "Food Token").is_some());
}

/// High Fae Negotiator: "When this creature enters, if it was bargained, each
/// opponent loses 3 life and you gain 3 life."
#[test]
fn high_fae_negotiator_drains_three_only_when_bargained() {
    let setup = || {
        Scenario::new()
            .mana(P0, ManaType::Black, 5)
            .battlefield(P0, &[FOUNTAINPORT_BELL])
            .hand(P0, &[HIGH_FAE_NEGOTIATOR])
            .build()
    };
    let s = setup();
    let bell = s.find_on_battlefield(P0, &FOUNTAINPORT_BELL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &HIGH_FAE_NEGOTIATOR,
        vec![],
        bargain_with(bell),
    ));
    let s = resolve_top(&s);
    assert_eq!((s.player(P0).life, s.player(P1).life), (23, 17));

    let s = resolve_top(&cast(
        &setup(),
        P0,
        &HIGH_FAE_NEGOTIATOR,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.stack.is_empty());
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 20));
}

/// Hopeless Nightmare: "When this enchantment enters, each opponent discards
/// a card and loses 2 life. When it's put into a graveyard from the
/// battlefield, scry 2. {2}{B}: Sacrifice this enchantment."
#[test]
fn hopeless_nightmare_drains_the_opponent_and_scries_when_sacrificed() {
    let s = Scenario::new()
        .mana(P0, ManaType::Black, 4)
        .hand(P0, &[HOPELESS_NIGHTMARE])
        .hand(P1, &[FOREST])
        .library(P0, &[ISLAND, ISLAND])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &HOPELESS_NIGHTMARE,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 18);
    assert!(s.player(P1).hand.is_empty());
    let nightmare = s.find_on_battlefield(P0, &HOPELESS_NIGHTMARE).unwrap();
    let index = ability_index(&s, nightmare, "Sacrifice this enchantment");
    let s = resolve_top(&activate(&s, P0, nightmare, index, vec![], Payment::from_pool()).unwrap());
    let s = resolve_top(&s);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ));
}

/// Lich-Knights' Conquest: "Sacrifice any number of artifacts, enchantments,
/// and/or tokens. Return that many creature cards from your graveyard to the
/// battlefield."
#[test]
fn lich_knights_conquest_returns_as_many_creatures_as_you_sacrificed() {
    let s = Scenario::new()
        .mana(P0, ManaType::Black, 5)
        .battlefield(P0, &[FOUNTAINPORT_BELL, GRIZZLY_BEARS])
        .permanent(
            P0,
            cards::token(&cards::token_ids::KNIGHT_2_2_WHITE_VIGILANCE).unwrap(),
        )
        .graveyard(P0, &[SERRA_ANGEL, LLANOWAR_ELVES, HILL_GIANT])
        .hand(P0, &[LICH_KNIGHTS_CONQUEST])
        .build();
    let bell = s.find_on_battlefield(P0, &FOUNTAINPORT_BELL).unwrap();
    let knight = permanents_named(&s, P0, "Knight Token")[0];
    let s = resolve_top(&cast(
        &s,
        P0,
        &LICH_KNIGHTS_CONQUEST,
        vec![],
        Payment::from_pool(),
    ));
    // Not the Bears: only artifacts, enchantments and tokens.
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseObjects { candidates, .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected a choice, got {:?}", s.pending);
    };
    assert_eq!(candidates.len(), 2);
    let s = choose(&s, P0, vec![bell, knight]);
    // Two creature cards come back.
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseObjects { candidates, .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected a choice, got {:?}", s.pending);
    };
    assert_eq!(candidates.len(), 3);
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let giant = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    let s = choose(&s, P0, vec![angel, giant]);
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some());
    assert!(s.find_in_graveyard(P0, &LLANOWAR_ELVES).is_some());
    assert!(s.find_on_battlefield(P0, &FOUNTAINPORT_BELL).is_none());
}

/// Lord Skitter, Sewer King: "Whenever another Rat you control enters, exile
/// up to one target card from an opponent's graveyard. At the beginning of
/// combat on your turn, create a 1/1 black Rat creature token with 'This
/// token can't block.'"
#[test]
fn lord_skitter_makes_a_rat_each_combat_and_exiles_a_card() {
    let s = Scenario::new()
        .battlefield(P0, &[LORD_SKITTER_SEWER_KING])
        .graveyard(P1, &[GRIZZLY_BEARS])
        .build();
    let bears = s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap();
    let s = advance_until(&s, |s| {
        s.turn.step == Step::BeginningOfCombat && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    assert_eq!(permanents_named(&s, P0, "Rat Token").len(), 1);
    let s = resolve_top(&targets_if_asked(&s, P0, vec![Target::Object(bears)]));
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(s.exile.len(), 1);
}

/// Lord Skitter's Blessing: "When this enchantment enters, create a Wicked
/// Role token attached to target creature you control. At the beginning of
/// your draw step, if you control an enchanted creature, you lose 1 life and
/// you draw an additional card."
#[test]
fn lord_skitters_blessing_gives_a_wicked_role_and_draws_extra() {
    let s = Scenario::new()
        .mana(P0, ManaType::Black, 2)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[LORD_SKITTERS_BLESSING])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LORD_SKITTERS_BLESSING,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&targets_if_asked(&s, P0, vec![Target::Object(bears)]));
    let role = s.find_on_battlefield_named(P0, "Wicked").unwrap();
    assert_eq!(s.object(role).unwrap().attached_to, Some(bears));
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Draw && !s.stack.is_empty()
    });
    let hand = s.player(P0).hand.len();
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), hand + 1);
    assert_eq!(s.player(P0).life, 19);
}

/// Lord Skitter's Butcher: "When this creature enters, choose one — Create a
/// 1/1 black Rat creature token / You may sacrifice another creature. If you
/// do, scry 2, then draw a card. / Creatures you control gain menace until end
/// of turn."
#[test]
fn lord_skitters_butcher_modes() {
    let setup = || {
        Scenario::new()
            .mana(P0, ManaType::Black, 3)
            .battlefield(P0, &[GRIZZLY_BEARS])
            .hand(P0, &[LORD_SKITTERS_BUTCHER])
            .library(P0, &[ISLAND, PLAINS])
            .build()
    };
    let enter = |s: &GameState, mode: usize| {
        let s = resolve_top(&cast(
            s,
            P0,
            &LORD_SKITTERS_BUTCHER,
            vec![],
            Payment::from_pool(),
        ));
        let s = match &s.pending {
            Some(Decision::TriggerMode { .. }) => option(&s, P0, mode),
            other => panic!("expected a mode choice, got {other:?}"),
        };
        resolve_top(&s)
    };
    let s = enter(&setup(), 0);
    assert_eq!(permanents_named(&s, P0, "Rat Token").len(), 1);

    let s = enter(&setup(), 2);
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(s.has_keyword(bears, Keyword::Menace));

    let s = enter(&setup(), 1);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::Sacrifice { .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected a sacrifice choice, got {:?}", s.pending);
    };
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = choose(&s, P0, vec![bears]);
    let s = keep_all(&s);
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
}

/// Mintstrosity: "When this creature dies, create a Food token."
#[test]
fn mintstrosity_makes_a_food_when_it_dies() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 1)
        .battlefield(P0, &[MINTSTROSITY])
        .hand(P0, &[LIGHTNING_BOLT])
        .build();
    let mint = s.find_on_battlefield(P0, &MINTSTROSITY).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(mint)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield_named(P0, "Food Token").is_some());
}

/// Not Dead After All: "Until end of turn, target creature you control gains
/// 'When this creature dies, return it to the battlefield tapped under its
/// owner's control, then create a Wicked Role token attached to it.'"
#[test]
fn not_dead_after_all_returns_the_creature_tapped_with_a_wicked_role() {
    let s = Scenario::new()
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[NOT_DEAD_AFTER_ALL, LIGHTNING_BOLT])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &NOT_DEAD_AFTER_ALL,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let back = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(s.object(back).unwrap().tapped);
    let role = s.find_on_battlefield_named(P0, "Wicked").unwrap();
    assert_eq!(s.object(role).unwrap().attached_to, Some(back));
    assert_eq!(s.power(back), Some(3));
}

/// Rankle's Prank: "Choose one or more — Each player discards two cards. /
/// Each player loses 4 life. / Each player sacrifices two creatures of their
/// choice."
#[test]
fn rankles_prank_runs_every_chosen_mode_for_each_player() {
    let s = Scenario::new()
        .mana(P0, ManaType::Black, 4)
        .battlefield(P0, &[GRIZZLY_BEARS, LLANOWAR_ELVES, SERRA_ANGEL])
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS])
        .hand(P0, &[RANKLES_PRANK, PLAINS, ISLAND])
        .hand(P1, &[FOREST, FOREST])
        .build();
    let card = s.find_in_hand(P0, &RANKLES_PRANK).unwrap();
    let s = act(
        &s,
        GameAction::cast(P0, card)
            .modes(vec![0, 1, 2])
            .payment(Payment::from_pool())
            .build(),
    );
    let mut s = resolve_top(&s);
    // A choice of creatures may be asked of each player.
    for _ in 0..4 {
        s = match s.pending.clone() {
            Some(Decision::EffectChoice {
                player,
                choice: EffectChoice::Sacrifice { candidates, .. },
                ..
            }) => choose(&s, player, candidates[..2].to_vec()),
            Some(Decision::EffectChoice {
                player,
                choice: EffectChoice::Discard { .. },
                ..
            }) => {
                let hand = s.player(player).hand.clone();
                choose(&s, player, hand[..2].to_vec())
            }
            _ => break,
        };
    }
    assert!(s.player(P0).hand.is_empty());
    assert!(s.player(P1).hand.is_empty());
    assert_eq!((s.player(P0).life, s.player(P1).life), (16, 16));
    assert_eq!(s.permanents().filter(|o| o.controller == P0).count(), 1);
    assert_eq!(s.permanents().filter(|o| o.controller == P1).count(), 0);
}

/// Rankle's Prank with one mode only.
#[test]
fn rankles_prank_may_choose_just_one_mode() {
    let s = Scenario::new()
        .mana(P0, ManaType::Black, 4)
        .hand(P0, &[RANKLES_PRANK])
        .build();
    let card = s.find_in_hand(P0, &RANKLES_PRANK).unwrap();
    let s = resolve_top(&act(
        &s,
        GameAction::cast(P0, card)
            .modes(vec![1])
            .payment(Payment::from_pool())
            .build(),
    ));
    assert_eq!((s.player(P0).life, s.player(P1).life), (16, 16));
}

/// Rat Out: "Up to one target creature gets -1/-1 until end of turn. You
/// create a 1/1 black Rat creature token with 'This token can't block.'"
#[test]
fn rat_out_shrinks_a_creature_and_makes_a_rat() {
    let s = Scenario::new()
        .mana(P0, ManaType::Black, 2)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[RAT_OUT, RAT_OUT])
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let hit = resolve_top(&cast(
        &s,
        P0,
        &RAT_OUT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(hit.power(bears), Some(1));
    assert_eq!(permanents_named(&hit, P0, "Rat Token").len(), 1);
    // With no target it still makes the Rat.
    let none = resolve_top(&cast(&s, P0, &RAT_OUT, vec![], Payment::from_pool()));
    assert_eq!(none.power(bears), Some(2));
    assert_eq!(permanents_named(&none, P0, "Rat Token").len(), 1);
}

/// Rowan's Grim Search: "If this spell was bargained, look at the top four
/// cards of your library, then put up to two of them back on top of your
/// library in any order and the rest into your graveyard. You draw two cards
/// and you lose 2 life."
#[test]
fn rowans_grim_search_draws_two_and_loses_two() {
    let s = Scenario::new()
        .mana(P0, ManaType::Black, 3)
        .hand(P0, &[ROWANS_GRIM_SEARCH])
        .library(P0, &[ISLAND, PLAINS, SWAMP])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ROWANS_GRIM_SEARCH,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.pending.is_none(), "no look when not bargained");
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.player(P0).life, 18);
}

/// Rowan's Grim Search, bargained: look at four, keep up to two on top.
#[test]
fn rowans_grim_search_bargained_sorts_the_top_four() {
    let s = Scenario::new()
        .mana(P0, ManaType::Black, 3)
        .battlefield(P0, &[FOUNTAINPORT_BELL])
        .hand(P0, &[ROWANS_GRIM_SEARCH])
        .library(P0, &[ISLAND, PLAINS, SWAMP, MOUNTAIN, FOREST])
        .build();
    let bell = s.find_on_battlefield(P0, &FOUNTAINPORT_BELL).unwrap();
    let keep: Vec<ObjectId> = s.player(P0).library[..2].to_vec();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ROWANS_GRIM_SEARCH,
        vec![],
        bargain_with(bell),
    ));
    let s = choose(&s, P0, keep.clone());
    // The two kept cards go back on top and are drawn; the other two are
    // in the graveyard.
    assert_eq!(
        s.player(P0).graveyard.len(),
        4,
        "two milled, the spell and the sacrificed Bell"
    );
    assert_eq!(s.player(P0).hand.len(), 2);
    assert!(
        keep.iter()
            .all(|id| s.player(P0).hand.contains(id) || s.object(*id).is_none())
    );
    assert_eq!(s.player(P0).life, 18);
}

/// Scream Puff: "Deathtouch. Whenever this creature deals combat damage to a
/// player, create a Food token."
#[test]
fn scream_puff_makes_a_food_when_it_hits_a_player() {
    let s = Scenario::new().battlefield(P0, &[SCREAM_PUFF]).build();
    let puff = s.find_on_battlefield(P0, &SCREAM_PUFF).unwrap();
    let s = hit_unblocked(&s, puff);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 16);
    assert!(s.find_on_battlefield_named(P0, "Food Token").is_some());
}

/// Shatter the Oath: "Destroy target creature or enchantment. Create a Wicked
/// Role token attached to up to one target creature you control."
#[test]
fn shatter_the_oath_destroys_and_gives_a_wicked_role() {
    let s = Scenario::new()
        .mana(P0, ManaType::Black, 5)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[SHATTER_THE_OATH])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHATTER_THE_OATH,
        vec![Target::Object(angel), Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    let role = s.find_on_battlefield_named(P0, "Wicked").unwrap();
    assert_eq!(s.object(role).unwrap().attached_to, Some(bears));
}

/// Shatter the Oath can destroy an enchantment and make no Role.
#[test]
fn shatter_the_oath_can_destroy_an_enchantment_alone() {
    let s = Scenario::new()
        .mana(P0, ManaType::Black, 5)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .attached(P1, &PACIFISM, P1, &GRIZZLY_BEARS)
        .hand(P0, &[SHATTER_THE_OATH])
        .build();
    let aura = s.find_on_battlefield(P1, &PACIFISM).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHATTER_THE_OATH,
        vec![Target::Object(aura)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &PACIFISM).is_none());
    assert!(s.find_on_battlefield_named(P0, "Wicked").is_none());
}

/// Specter of Mortality: "When this creature enters, you may exile one or
/// more creature cards from your graveyard. When you do, each other creature
/// gets -X/-X until end of turn, where X is the number of cards exiled this
/// way."
#[test]
fn specter_of_mortality_shrinks_other_creatures_by_the_cards_exiled() {
    let s = Scenario::new()
        .mana(P0, ManaType::Black, 5)
        .battlefield(P0, &[SERRA_ANGEL])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .graveyard(P0, &[GRIZZLY_BEARS, LLANOWAR_ELVES, LIGHTNING_BOLT])
        .hand(P0, &[SPECTER_OF_MORTALITY])
        .build();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SPECTER_OF_MORTALITY,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected a choice, got {:?}", s.pending);
    };
    assert_eq!(candidates.len(), 2, "creature cards only");
    let s = choose(&s, P0, candidates);
    let s = resolve_top(&s);
    // X = 2: the Bears die, the Giant is 1/1, the Angel 2/2, the Specter is
    // untouched.
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    assert_eq!(s.power(giant), Some(1));
    assert_eq!(s.power(angel), Some(2));
    let specter = s.find_on_battlefield(P0, &SPECTER_OF_MORTALITY).unwrap();
    assert_eq!(s.power(specter), Some(3));
}

/// Specter of Mortality: exiling none does nothing.
#[test]
fn specter_of_mortality_exiling_nothing_shrinks_nothing() {
    let s = Scenario::new()
        .mana(P0, ManaType::Black, 5)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .graveyard(P0, &[LLANOWAR_ELVES])
        .hand(P0, &[SPECTER_OF_MORTALITY])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SPECTER_OF_MORTALITY,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![]);
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert_eq!(s.power(bears), Some(2));
    assert!(s.stack.is_empty());
}

/// Spiteful Hexmage: "When this creature enters, create a Cursed Role token
/// attached to target creature you control."
#[test]
fn spiteful_hexmage_curses_a_creature_you_control() {
    let s = Scenario::new()
        .mana(P0, ManaType::Black, 1)
        .battlefield(P0, &[SERRA_ANGEL])
        .hand(P0, &[SPITEFUL_HEXMAGE])
        .build();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SPITEFUL_HEXMAGE,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&targets_if_asked(&s, P0, vec![Target::Object(angel)]));
    assert_eq!((s.power(angel), s.toughness(angel)), (Some(1), Some(1)));
    let role = s.find_on_battlefield_named(P0, "Cursed").unwrap();
    assert_eq!(s.object(role).unwrap().attached_to, Some(angel));
}

/// Stingblade Assassin: "Flash. Flying. When this creature enters, destroy
/// target creature an opponent controls that was dealt damage this turn."
#[test]
fn stingblade_assassin_destroys_a_creature_dealt_damage_this_turn() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Black, 4)
        .battlefield(P1, &[SERRA_ANGEL, HILL_GIANT])
        .hand(P0, &[LIGHTNING_BOLT, STINGBLADE_ASSASSIN])
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(angel).unwrap().damage, 3);
    let s = resolve_top(&cast(
        &s,
        P0,
        &STINGBLADE_ASSASSIN,
        vec![],
        Payment::from_pool(),
    ));
    // An undamaged creature isn't a legal target.
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(giant)],
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = resolve_top(&targets_if_asked(&s, P0, vec![Target::Object(angel)]));
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
}

/// Sugar Rush: "Target creature gets +3/+0 until end of turn. Draw a card."
#[test]
fn sugar_rush_pumps_and_draws() {
    let s = Scenario::new()
        .mana(P0, ManaType::Black, 2)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[SUGAR_RUSH])
        .library(P0, &[ISLAND])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SUGAR_RUSH,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(bears), Some(5));
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
}

/// Sweettooth Witch: "When this creature enters, create a Food token. {2},
/// Sacrifice a Food: Target player loses 2 life."
#[test]
fn sweettooth_witch_sacrifices_a_food_to_drain() {
    let s = Scenario::new()
        .mana(P0, ManaType::Black, 5)
        .hand(P0, &[SWEETTOOTH_WITCH])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SWEETTOOTH_WITCH,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let witch = s.find_on_battlefield(P0, &SWEETTOOTH_WITCH).unwrap();
    let food = s.find_on_battlefield_named(P0, "Food Token").unwrap();
    let index = ability_index(&s, witch, "Sacrifice a Food");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            witch,
            index,
            vec![Target::Player(P1)],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(food)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 18);
    assert!(s.find_on_battlefield_named(P0, "Food Token").is_none());
}

/// Taken by Nightmares: "Exile target creature. If you control an
/// enchantment, scry 2."
#[test]
fn taken_by_nightmares_scries_only_with_an_enchantment() {
    let setup = |enchantment: bool| {
        let mut sc = Scenario::new()
            .mana(P0, ManaType::Black, 4)
            .battlefield(P1, &[SERRA_ANGEL])
            .hand(P0, &[TAKEN_BY_NIGHTMARES])
            .library(P0, &[ISLAND, ISLAND]);
        if enchantment {
            sc = sc
                .battlefield(P0, &[GRIZZLY_BEARS])
                .attached(P0, &PACIFISM, P0, &GRIZZLY_BEARS);
        }
        sc.build()
    };
    for (enchantment, scries) in [(true, true), (false, false)] {
        let s = setup(enchantment);
        let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &TAKEN_BY_NIGHTMARES,
            vec![Target::Object(angel)],
            Payment::from_pool(),
        ));
        assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
        assert_eq!(
            matches!(
                s.pending,
                Some(Decision::EffectChoice {
                    choice: EffectChoice::Scry { .. },
                    ..
                })
            ),
            scries
        );
    }
}

/// Virtue of Persistence: "At the beginning of your upkeep, put target
/// creature card from a graveyard onto the battlefield under your control."
#[test]
fn virtue_of_persistence_reanimates_from_any_graveyard() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[VIRTUE_OF_PERSISTENCE_LOCTHWAIN_SCORN])
        .graveyard(P1, &[SERRA_ANGEL])
        .graveyard(P0, &[LIGHTNING_BOLT])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let angel = s.find_in_graveyard(P1, &SERRA_ANGEL).unwrap();
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Upkeep && s.pending.is_some()
    });
    let s = resolve_top(&targets_if_asked(&s, P0, vec![Target::Object(angel)]));
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    assert_eq!(s.object(angel).unwrap().controller, P0);
}

/// Locthwain Scorn: "Target creature gets -3/-3 until end of turn. You gain 2
/// life."
#[test]
fn locthwain_scorn_shrinks_a_creature_and_gains_life() {
    let s = Scenario::new()
        .mana(P0, ManaType::Black, 2)
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[VIRTUE_OF_PERSISTENCE_LOCTHWAIN_SCORN])
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let card = s
        .find_in_hand(P0, &VIRTUE_OF_PERSISTENCE_LOCTHWAIN_SCORN)
        .unwrap();
    let s = resolve_top(
        &cast_adventure(
            &s,
            P0,
            card,
            vec![Target::Object(giant)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert_eq!(s.player(P0).life, 22);
}

/// Voracious Vermin: "When this creature enters, create a 1/1 black Rat
/// creature token. Whenever another creature you control dies, put a +1/+1
/// counter on this creature."
#[test]
fn voracious_vermin_makes_a_rat_and_grows_when_your_creatures_die() {
    let s = Scenario::new()
        .mana(P0, ManaType::Black, 3)
        .mana(P0, ManaType::Red, 1)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[VORACIOUS_VERMIN, LIGHTNING_BOLT])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &VORACIOUS_VERMIN,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(permanents_named(&s, P0, "Rat Token").len(), 1);
    let vermin = s.find_on_battlefield(P0, &VORACIOUS_VERMIN).unwrap();
    // An opponent's creature dying doesn't count.
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(theirs)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(vermin), Some(2));
    assert!(bears_alive(&s, bears));
}

fn bears_alive(s: &GameState, id: ObjectId) -> bool {
    s.object(id).is_some_and(|o| o.zone == Zone::Battlefield)
}

/// Voracious Vermin grows when a creature you control dies.
#[test]
fn voracious_vermin_gets_a_counter_for_each_creature_of_yours_that_dies() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 1)
        .battlefield(P0, &[VORACIOUS_VERMIN, GRIZZLY_BEARS])
        .hand(P0, &[LIGHTNING_BOLT])
        .build();
    let vermin = s.find_on_battlefield(P0, &VORACIOUS_VERMIN).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(s.power(vermin), Some(3));
}

/// Warehouse Tabby: "Whenever an enchantment you control is put into a
/// graveyard from the battlefield, create a 1/1 black Rat creature token with
/// 'This token can't block.' {1}{B}: This creature gains deathtouch until end
/// of turn."
#[test]
fn warehouse_tabby_makes_a_rat_and_gains_deathtouch() {
    let s = Scenario::new()
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Black, 2)
        .battlefield(P0, &[WAREHOUSE_TABBY, GRIZZLY_BEARS])
        .attached(P0, &PACIFISM, P0, &GRIZZLY_BEARS)
        .hand(P0, &[DISENCHANT])
        .build();
    let tabby = s.find_on_battlefield(P0, &WAREHOUSE_TABBY).unwrap();
    let aura = s.find_on_battlefield(P0, &PACIFISM).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DISENCHANT,
        vec![Target::Object(aura)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(permanents_named(&s, P0, "Rat Token").len(), 1);
    assert!(!s.has_keyword(tabby, Keyword::Deathtouch));
    let index = ability_index(&s, tabby, "deathtouch");
    let s = resolve_top(&activate(&s, P0, tabby, index, vec![], Payment::from_pool()).unwrap());
    assert!(s.has_keyword(tabby, Keyword::Deathtouch));
}

/// Wicked Visitor: "Whenever an enchantment you control is put into a
/// graveyard from the battlefield, each opponent loses 1 life."
#[test]
fn wicked_visitor_drains_when_your_enchantment_goes_to_the_graveyard() {
    let s = Scenario::new()
        .mana(P0, ManaType::White, 2)
        .battlefield(P0, &[WICKED_VISITOR, GRIZZLY_BEARS])
        .attached(P0, &PACIFISM, P0, &GRIZZLY_BEARS)
        .hand(P0, &[DISENCHANT])
        .build();
    let aura = s.find_on_battlefield(P0, &PACIFISM).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DISENCHANT,
        vec![Target::Object(aura)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 19);
}

/// The Witch's Vanity: "I — Destroy target creature an opponent controls
/// with mana value 2 or less. II — Create a Food token. III — Create a
/// Wicked Role token attached to target creature you control."
#[test]
fn the_witchs_vanity_chapter_one_destroys_a_cheap_creature() {
    let s = Scenario::new()
        .mana(P0, ManaType::Black, 2)
        .battlefield(P1, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .hand(P0, &[THE_WITCHS_VANITY])
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &THE_WITCHS_VANITY,
        vec![],
        Payment::from_pool(),
    ));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(angel)],
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = resolve_top(&targets_if_asked(&s, P0, vec![Target::Object(bears)]));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
}

/// The Witch's Vanity chapters II and III.
#[test]
fn the_witchs_vanity_chapters_two_and_three_make_a_food_and_a_wicked_role() {
    let s = Scenario::new()
        .step(Step::Draw)
        .battlefield(P0, &[THE_WITCHS_VANITY, GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = advance_until(&s, |s| s.turn.step == Step::PrecombatMain);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield_named(P0, "Food Token").is_some());

    let s = Scenario::new()
        .step(Step::Draw)
        .battlefield(P0, &[THE_WITCHS_VANITY, GRIZZLY_BEARS])
        .counters(P0, &THE_WITCHS_VANITY, CounterKind::lore(), 1)
        .unknown_library(P0, 5)
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::PrecombatMain);
    let s = resolve_top(&targets_if_asked(&s, P0, vec![Target::Object(bears)]));
    let role = s.find_on_battlefield_named(P0, "Wicked").unwrap();
    assert_eq!(s.object(role).unwrap().attached_to, Some(bears));
}

/// Callous Sell-Sword: "This creature enters with a +1/+1 counter on it for
/// each creature that died under your control this turn."
#[test]
fn callous_sell_sword_counts_creatures_that_died_under_your_control() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Black, 2)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[LIGHTNING_BOLT, CALLOUS_SELL_SWORD_BURN_TOGETHER])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&cast(
        &s,
        P0,
        &CALLOUS_SELL_SWORD_BURN_TOGETHER,
        vec![],
        Payment::from_pool(),
    ));
    let sword = s
        .find_on_battlefield(P0, &CALLOUS_SELL_SWORD_BURN_TOGETHER)
        .unwrap();
    assert_eq!((s.power(sword), s.toughness(sword)), (Some(3), Some(3)));
}

/// Callous Sell-Sword doesn't count creatures that died under an opponent's
/// control.
#[test]
fn callous_sell_sword_ignores_opponents_creatures() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Black, 2)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[LIGHTNING_BOLT, CALLOUS_SELL_SWORD_BURN_TOGETHER])
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&cast(
        &s,
        P0,
        &CALLOUS_SELL_SWORD_BURN_TOGETHER,
        vec![],
        Payment::from_pool(),
    ));
    let sword = s
        .find_on_battlefield(P0, &CALLOUS_SELL_SWORD_BURN_TOGETHER)
        .unwrap();
    assert_eq!(s.power(sword), Some(2));
}

/// Burn Together: "Target creature you control deals damage equal to its
/// power to any other target. Then sacrifice it."
#[test]
fn burn_together_deals_damage_equal_to_power_then_sacrifices() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 1)
        .battlefield(P0, &[SERRA_ANGEL])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[CALLOUS_SELL_SWORD_BURN_TOGETHER])
        .build();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let card = s
        .find_in_hand(P0, &CALLOUS_SELL_SWORD_BURN_TOGETHER)
        .unwrap();
    // The second target must be a different one.
    assert!(
        cast_adventure(
            &s,
            P0,
            card,
            vec![Target::Object(angel), Target::Object(angel)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(
        &cast_adventure(
            &s,
            P0,
            card,
            vec![Target::Object(angel), Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 16);
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_none());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
    let _ = bears;
}

/// Cruel Somnophage: "Cruel Somnophage's power and toughness are each equal
/// to the number of creature cards in all graveyards."
#[test]
fn cruel_somnophage_counts_creature_cards_in_all_graveyards() {
    let s = Scenario::new()
        .battlefield(P0, &[CRUEL_SOMNOPHAGE_CANT_WAKE_UP])
        .graveyard(P0, &[GRIZZLY_BEARS, LIGHTNING_BOLT])
        .graveyard(P1, &[LLANOWAR_ELVES, SERRA_ANGEL])
        .build();
    let sleeper = s
        .find_on_battlefield(P0, &CRUEL_SOMNOPHAGE_CANT_WAKE_UP)
        .unwrap();
    assert_eq!((s.power(sleeper), s.toughness(sleeper)), (Some(3), Some(3)));
}

/// Can't Wake Up: "Target player mills four cards."
#[test]
fn cant_wake_up_mills_four_cards() {
    let s = Scenario::new()
        .mana(P0, ManaType::Blue, 2)
        .hand(P0, &[CRUEL_SOMNOPHAGE_CANT_WAKE_UP])
        .unknown_library(P1, 10)
        .build();
    let card = s.find_in_hand(P0, &CRUEL_SOMNOPHAGE_CANT_WAKE_UP).unwrap();
    let s = resolve_top(
        &cast_adventure(&s, P0, card, vec![Target::Player(P1)], Payment::from_pool()).unwrap(),
    );
    assert_eq!(s.player(P1).graveyard.len(), 4);
}

/// Devouring Sugarmaw: "At the beginning of your upkeep, you may sacrifice an
/// artifact, enchantment, or token. If you don't, tap this creature."
#[test]
fn devouring_sugarmaw_taps_unless_you_sacrifice() {
    let setup = || {
        Scenario::new()
            .active_player(P1)
            .step(Step::End)
            .battlefield(P0, &[DEVOURING_SUGARMAW_HAVE_FOR_DINNER, FOUNTAINPORT_BELL])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build()
    };
    let upkeep = |s: &GameState| {
        resolve_top(&advance_until(s, |s| {
            s.turn.active_player == P0 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
        }))
    };
    let s = setup();
    let bell = s.find_on_battlefield(P0, &FOUNTAINPORT_BELL).unwrap();
    let s = upkeep(&s);
    let s = choose(&s, P0, vec![bell]);
    let sugarmaw = s
        .find_on_battlefield(P0, &DEVOURING_SUGARMAW_HAVE_FOR_DINNER)
        .unwrap();
    assert!(!s.object(sugarmaw).unwrap().tapped);
    assert!(s.find_on_battlefield(P0, &FOUNTAINPORT_BELL).is_none());

    let s = upkeep(&setup());
    let s = choose(&s, P0, vec![]);
    let sugarmaw = s
        .find_on_battlefield(P0, &DEVOURING_SUGARMAW_HAVE_FOR_DINNER)
        .unwrap();
    assert!(s.object(sugarmaw).unwrap().tapped);
    assert!(s.find_on_battlefield(P0, &FOUNTAINPORT_BELL).is_some());
}

/// Have for Dinner: "Create a 1/1 white Human creature token and a Food
/// token."
#[test]
fn have_for_dinner_makes_a_human_and_a_food() {
    let s = Scenario::new()
        .mana(P0, ManaType::White, 2)
        .hand(P0, &[DEVOURING_SUGARMAW_HAVE_FOR_DINNER])
        .build();
    let card = s
        .find_in_hand(P0, &DEVOURING_SUGARMAW_HAVE_FOR_DINNER)
        .unwrap();
    let s = resolve_top(&cast_adventure(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    assert_eq!(permanents_named(&s, P0, "Human Token").len(), 1);
    assert_eq!(permanents_named(&s, P0, "Food Token").len(), 1);
}

/// Spellscorn Coven: "Flying. When this creature enters, each opponent
/// discards a card."
#[test]
fn spellscorn_coven_makes_the_opponent_discard() {
    let s = Scenario::new()
        .mana(P0, ManaType::Black, 4)
        .hand(P0, &[SPELLSCORN_COVEN_TAKE_IT_BACK])
        .hand(P1, &[FOREST])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SPELLSCORN_COVEN_TAKE_IT_BACK,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(s.player(P1).hand.is_empty());
    assert_eq!(s.player(P1).graveyard.len(), 1);
}

/// Take It Back: "Return target spell to its owner's hand."
#[test]
fn take_it_back_returns_a_spell_to_its_owners_hand() {
    let s = Scenario::new()
        .active_player(P1)
        .mana(P1, ManaType::Green, 2)
        .mana(P0, ManaType::Blue, 3)
        .hand(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[SPELLSCORN_COVEN_TAKE_IT_BACK])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = cast(&s, P1, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let s = act(&s, GameAction::pass(P1));
    let spell = spell_at(&s, 0);
    let card = s.find_in_hand(P0, &SPELLSCORN_COVEN_TAKE_IT_BACK).unwrap();
    let s = resolve_top(
        &cast_adventure(
            &s,
            P0,
            card,
            vec![Target::Object(spell)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
}

/// Experimental Confectioner: "When this creature enters, create a Food
/// token. Whenever you sacrifice a Food, create a 1/1 black Rat creature
/// token with 'This token can't block.'"
#[test]
fn experimental_confectioner_makes_a_rat_when_you_sacrifice_a_food() {
    let s = Scenario::new()
        .mana(P0, ManaType::Black, 5)
        .hand(P0, &[EXPERIMENTAL_CONFECTIONER])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &EXPERIMENTAL_CONFECTIONER,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let food = s.find_on_battlefield_named(P0, "Food Token").unwrap();
    let index = ability_index(&s, food, "gain 3 life");
    let s = activate(&s, P0, food, index, vec![], Payment::from_pool()).unwrap();
    let mut s = s;
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    assert_eq!(s.player(P0).life, 23);
    assert_eq!(permanents_named(&s, P0, "Rat Token").len(), 1);
}

/// Malevolent Witchkite: "When this creature enters, sacrifice any number of
/// artifacts, enchantments, and/or tokens, then draw that many cards."
#[test]
fn malevolent_witchkite_sacrifices_then_draws_that_many() {
    let s = Scenario::new()
        .mana(P0, ManaType::Black, 6)
        .battlefield(P0, &[FOUNTAINPORT_BELL, GRIZZLY_BEARS])
        .permanent(
            P0,
            cards::token(&cards::token_ids::KNIGHT_2_2_WHITE_VIGILANCE).unwrap(),
        )
        .hand(P0, &[MALEVOLENT_WITCHKITE])
        .unknown_library(P0, 10)
        .build();
    let bell = s.find_on_battlefield(P0, &FOUNTAINPORT_BELL).unwrap();
    let knight = permanents_named(&s, P0, "Knight Token")[0];
    let s = resolve_top(&cast(
        &s,
        P0,
        &MALEVOLENT_WITCHKITE,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![bell, knight]);
    assert_eq!(s.player(P0).hand.len(), 2);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P0, &FOUNTAINPORT_BELL).is_none());
}

/// Old Flitterfang: "At the beginning of each end step, if a creature died
/// this turn, create a Food token. {2}{B}, Sacrifice another creature or
/// artifact: Old Flitterfang gets +2/+2 until end of turn."
#[test]
fn old_flitterfang_makes_a_food_at_the_end_step_if_a_creature_died() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 1)
        .battlefield(P0, &[OLD_FLITTERFANG])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[LIGHTNING_BOLT])
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield_named(P0, "Food Token").is_some());

    // No creature died: no trigger.
    let s = Scenario::new().battlefield(P0, &[OLD_FLITTERFANG]).build();
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert!(s.stack.is_empty());
}

/// Old Flitterfang's pump costs another creature or artifact.
#[test]
fn old_flitterfang_sacrifices_another_creature_for_a_pump() {
    let s = Scenario::new()
        .mana(P0, ManaType::Black, 3)
        .battlefield(P0, &[OLD_FLITTERFANG, GRIZZLY_BEARS])
        .build();
    let flitterfang = s.find_on_battlefield(P0, &OLD_FLITTERFANG).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let index = ability_index(&s, flitterfang, "Sacrifice another");
    let pay = |sac: ObjectId| Payment {
        additional: vec![AdditionalCost::Sacrifice(sac)],
        ..Payment::from_pool()
    };
    assert!(activate(&s, P0, flitterfang, index, vec![], pay(flitterfang)).is_err());
    let s = resolve_top(&activate(&s, P0, flitterfang, index, vec![], pay(bears)).unwrap());
    assert_eq!(
        (s.power(flitterfang), s.toughness(flitterfang)),
        (Some(5), Some(6))
    );
}
