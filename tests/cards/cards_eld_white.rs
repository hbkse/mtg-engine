//! Throne of Eldraine (ELD): white cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn in_exile(s: &GameState, card: &OracleId) -> bool {
    s.exile.iter().any(|e| {
        s.object(*e)
            .is_some_and(|o| o.card.oracle_id == Some(card.clone()))
    })
}

fn library_of(s: &GameState, p: PlayerId) -> Vec<String> {
    s.player(p)
        .library
        .iter()
        .map(|id| s.object(*id).unwrap().card.name.clone())
        .collect()
}

fn count_named(s: &GameState, p: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == p && o.card.name == name)
        .count()
}

/// Acclaimed Contender: "When this creature enters, if you control another
/// Knight, look at the top five cards of your library. You may reveal a
/// Knight, Aura, Equipment, or legendary artifact card from among them and
/// put it into your hand. Put the rest on the bottom of your library in a
/// random order."
fn contender_trigger(battlefield: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .hand(P0, &[ACCLAIMED_CONTENDER])
        .battlefield(P0, battlefield)
        .library(
            P0,
            &[
                GRIZZLY_BEARS,
                YOUTHFUL_KNIGHT,
                ARMOR_OF_FAITH,
                SOL_RING,
                THRONE_OF_THE_GRIM_CAPTAIN_THE_GRIM_CAPTAIN,
                ISLAND,
                FOREST,
            ],
        )
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    resolve_top(&cast(
        &s,
        P0,
        &ACCLAIMED_CONTENDER,
        vec![],
        Payment::from_pool(),
    ))
}

#[test]
fn acclaimed_contender_takes_a_knight_and_bottoms_the_rest() {
    let s = contender_trigger(&[YOUTHFUL_KNIGHT]);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards {
            candidates, looked, ..
        },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected a card choice, got {:?}", s.pending);
    };
    // Only the Knight, the Aura and the legendary artifact qualify: not a
    // Bear, not a nonlegendary artifact, and not the sixth card.
    let names: Vec<_> = candidates
        .iter()
        .map(|id| s.object(*id).unwrap().card.name.clone())
        .collect();
    assert_eq!(looked.len(), 5);
    assert_eq!(candidates.len(), 3, "{names:?}");
    for n in [
        "Youthful Knight",
        "Armor of Faith",
        "Throne of the Grim Captain",
    ] {
        assert!(names.iter().any(|x| x == n), "{n} in {names:?}");
    }
    let knight = *candidates
        .iter()
        .find(|id| s.object(**id).unwrap().card.name == "Youthful Knight")
        .unwrap();
    let s = choose(&s, P0, vec![knight]);
    assert!(s.find_in_hand(P0, &YOUTHFUL_KNIGHT).is_some());
    // Island and Forest stay on top; the four others went to the bottom.
    let lib = library_of(&s, P0);
    assert_eq!(lib.len(), 6);
    assert_eq!(&lib[..2], ["Island", "Forest"]);
}

#[test]
fn acclaimed_contender_may_decline_to_take_a_card() {
    let s = resolve_top(&contender_trigger(&[YOUTHFUL_KNIGHT]));
    let s = choose(&s, P0, vec![]);
    assert!(s.player(P0).hand.is_empty());
    assert_eq!(library_of(&s, P0).len(), 7);
}

#[test]
fn acclaimed_contender_needs_another_knight() {
    // It is a Knight itself, but "another" excludes it; an Aura or a Bear
    // isn't a Knight either.
    for others in [vec![], vec![GRIZZLY_BEARS]] {
        let s = contender_trigger(&others);
        assert!(s.stack.is_empty(), "no trigger without another Knight");
        assert!(s.pending.is_none());
        assert_eq!(library_of(&s, P0).len(), 7);
    }
}

/// All That Glitters: "Enchanted creature gets +1/+1 for each artifact
/// and/or enchantment you control."
#[test]
fn all_that_glitters_counts_your_artifacts_and_enchantments() {
    let s = Scenario::new()
        .hand(P0, &[ALL_THAT_GLITTERS])
        .battlefield(P0, &[GRIZZLY_BEARS, SOL_RING, RULE_OF_LAW, FOREST])
        .battlefield(P1, &[SOL_RING])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ALL_THAT_GLITTERS,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    // Sol Ring, Rule of Law and the Aura itself: +3/+3; the opponent's
    // Sol Ring and the Forest don't count.
    assert_eq!(
        (s.power(bears), s.toughness(bears)),
        (Some(2 + 3), Some(2 + 3))
    );
}

#[test]
fn all_that_glitters_enchants_only_creatures() {
    let s = Scenario::new()
        .hand(P0, &[ALL_THAT_GLITTERS])
        .battlefield(P0, &[SOL_RING])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &ALL_THAT_GLITTERS,
            vec![Target::Object(ring)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Archon of Absolution: "Flying. Protection from white. Creatures can't
/// attack you or planeswalkers you control unless their controller pays {1}
/// for each of those creatures."
#[test]
fn archon_of_absolution_has_flying_and_protection_from_white() {
    let s = Scenario::new()
        .hand(P1, &[ARMOR_OF_FAITH, GIANT_GROWTH])
        .battlefield(P0, &[ARCHON_OF_ABSOLUTION])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .active_player(P1)
        .mana(P1, ManaType::White, 1)
        .mana(P1, ManaType::Green, 1)
        .build();
    let archon = s.find_on_battlefield(P0, &ARCHON_OF_ABSOLUTION).unwrap();
    assert!(s.has_keyword(archon, Keyword::Flying));
    // A white Aura can't enchant it; a green spell can target it.
    assert!(
        try_cast(
            &s,
            P1,
            &ARMOR_OF_FAITH,
            vec![Target::Object(archon)],
            Payment::from_pool()
        )
        .is_err()
    );
    assert!(
        try_cast(
            &s,
            P1,
            &GIANT_GROWTH,
            vec![Target::Object(archon)],
            Payment::from_pool()
        )
        .is_ok()
    );
}

fn declare_at(
    s: &GameState,
    player: PlayerId,
    attackers: &[ObjectId],
    defender: PlayerId,
    payment: Payment,
) -> Result<GameState, InvalidAction> {
    apply(
        s,
        GameAction::declare_attackers(
            player,
            attackers
                .iter()
                .map(|a| AttackDeclaration {
                    attacker: *a,
                    target: AttackTarget::Player(defender),
                })
                .collect(),
        )
        .payment(payment)
        .build(),
        &ApplyFlags::NONE,
    )
}

#[test]
fn archon_of_absolution_taxes_attacks_against_you() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB, BEAR_CUB, FOREST, FOREST])
        .battlefield(P1, &[ARCHON_OF_ABSOLUTION])
        .build();
    let bears = s.find_all_on_battlefield(P0, &BEAR_CUB);
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    assert!(declare_at(&s, P0, &bears[..1], P1, Payment::default()).is_err());
    // {1} per attacking creature.
    assert!(declare_at(&s, P0, &bears, P1, Payment::tap(&forests[..1])).is_err());
    let next = declare_at(&s, P0, &bears, P1, Payment::tap(&forests)).unwrap();
    assert!(next.object(bears[0]).unwrap().is_attacking());
    let next = declare_at(&s, P0, &bears[..1], P1, Payment::tap(&forests[..1])).unwrap();
    assert!(next.object(forests[0]).unwrap().tapped);
    assert!(!next.object(forests[1]).unwrap().tapped);
}

#[test]
fn archon_of_absolution_doesn_t_tax_attacks_against_its_opponent() {
    // "You": the Archon's controller attacks free.
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB, ARCHON_OF_ABSOLUTION])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(declare_at(&s, P0, &[bear], P1, Payment::default()).is_ok());
}

/// Ardenvale Paladin: "Adamant — If at least three white mana was spent to
/// cast this spell, this creature enters with a +1/+1 counter on it."
fn paladin(white: u32, other: u32) -> (GameState, ObjectId) {
    let s = Scenario::new()
        .hand(P0, &[ARDENVALE_PALADIN])
        .mana(P0, ManaType::White, white)
        .mana(P0, ManaType::Colorless, other)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ARDENVALE_PALADIN,
        vec![],
        Payment::from_pool(),
    ));
    let paladin = s.find_on_battlefield(P0, &ARDENVALE_PALADIN).unwrap();
    (s, paladin)
}

#[test]
fn ardenvale_paladin_adamant_enters_with_a_counter() {
    for (white, other) in [(4, 0), (3, 1)] {
        let (s, paladin) = paladin(white, other);
        assert_eq!(
            s.object(paladin)
                .unwrap()
                .counter(&CounterKind::PlusOnePlusOne),
            1
        );
        assert_eq!((s.power(paladin), s.toughness(paladin)), (Some(3), Some(6)));
    }
}

#[test]
fn ardenvale_paladin_without_adamant_has_no_counter() {
    for (white, other) in [(2, 2), (1, 3)] {
        let (s, paladin) = paladin(white, other);
        assert_eq!(
            s.object(paladin)
                .unwrap()
                .counter(&CounterKind::PlusOnePlusOne),
            0
        );
        assert_eq!((s.power(paladin), s.toughness(paladin)), (Some(2), Some(5)));
    }
}

/// Ardenvale Tactician // Dizzying Swoop: "Tap up to two target creatures."
#[test]
fn dizzying_swoop_taps_up_to_two_creatures_then_the_tactician_is_castable() {
    let s = Scenario::new()
        .hand(P0, &[ARDENVALE_TACTICIAN_DIZZYING_SWOOP])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .mana(P0, ManaType::White, 3)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let card = s
        .find_in_hand(P0, &ARDENVALE_TACTICIAN_DIZZYING_SWOOP)
        .unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(
        &cast_adventure(
            &s,
            P0,
            card,
            vec![Target::Object(bears), Target::Object(giant)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.object(bears).unwrap().tapped);
    assert!(s.object(giant).unwrap().tapped);
    assert!(in_exile(&s, &ARDENVALE_TACTICIAN_DIZZYING_SWOOP));
    let exiled = exiled(&s, &ARDENVALE_TACTICIAN_DIZZYING_SWOOP);
    let s = resolve_top(&cast_from(&s, P0, exiled, vec![], Payment::from_pool()).unwrap());
    let tactician = s
        .find_on_battlefield(P0, &ARDENVALE_TACTICIAN_DIZZYING_SWOOP)
        .unwrap();
    assert!(s.has_keyword(tactician, Keyword::Flying));
    assert_eq!(
        (s.power(tactician), s.toughness(tactician)),
        (Some(2), Some(3))
    );
}

#[test]
fn dizzying_swoop_may_tap_just_one_creature() {
    let s = Scenario::new()
        .hand(P0, &[ARDENVALE_TACTICIAN_DIZZYING_SWOOP])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .mana(P0, ManaType::White, 2)
        .build();
    let card = s
        .find_in_hand(P0, &ARDENVALE_TACTICIAN_DIZZYING_SWOOP)
        .unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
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
    assert!(s.object(bears).unwrap().tapped);
    assert!(!s.object(giant).unwrap().tapped);
}

#[test]
fn dizzying_swoop_refuses_three_targets() {
    let s = Scenario::new()
        .hand(P0, &[ARDENVALE_TACTICIAN_DIZZYING_SWOOP])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT, SERRA_ANGEL])
        .mana(P0, ManaType::White, 2)
        .build();
    let card = s
        .find_in_hand(P0, &ARDENVALE_TACTICIAN_DIZZYING_SWOOP)
        .unwrap();
    let targets = [GRIZZLY_BEARS, HILL_GIANT, SERRA_ANGEL]
        .iter()
        .map(|c| Target::Object(s.find_on_battlefield(P1, c).unwrap()))
        .collect();
    assert!(cast_adventure(&s, P0, card, targets, Payment::from_pool()).is_err());
}

/// Bartered Cow: "When this creature dies and when you discard this card,
/// create a Food token."
#[test]
fn bartered_cow_makes_food_when_it_dies() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT])
        .battlefield(P0, &[BARTERED_COW])
        .mana(P0, ManaType::Red, 1)
        .build();
    let cow = s.find_on_battlefield(P0, &BARTERED_COW).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(cow)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &BARTERED_COW).is_some());
    let s = resolve_top(&s);
    assert_eq!(count_named(&s, P0, "Food Token"), 1);
}

#[test]
fn bartered_cow_makes_food_when_discarded() {
    let s = Scenario::new()
        .permanent(P0, discarder())
        .hand(P0, &[BARTERED_COW, GRIZZLY_BEARS])
        .build();
    let cow = s.find_in_hand(P0, &BARTERED_COW).unwrap();
    let s = discard_for_life(&s, cow);
    // The trigger was put on the stack by the discard.
    let s = if s.stack.is_empty() {
        s
    } else {
        resolve_top(&s)
    };
    assert_eq!(count_named(&s, P0, "Food Token"), 1);
    // Discarding another card makes none.
    let s2 = Scenario::new()
        .permanent(P0, discarder())
        .hand(P0, &[BARTERED_COW, GRIZZLY_BEARS])
        .build();
    let bears = s2.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let s2 = discard_for_life(&s2, bears);
    assert!(s2.stack.is_empty());
    assert_eq!(count_named(&s2, P0, "Food Token"), 0);
}

/// Beloved Princess: "Lifelink. This creature can't be blocked by creatures
/// with power 3 or greater."
#[test]
fn beloved_princess_can_be_blocked_only_by_power_two_or_less() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BELOVED_PRINCESS])
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS])
        .build();
    let princess = s.find_on_battlefield(P0, &BELOVED_PRINCESS).unwrap();
    assert!(s.has_keyword(princess, Keyword::Lifelink));
    let s = attack(&s, P0, &[princess], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let blocked_by = |blocker| {
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker,
                    attacker: princess,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(blocked_by(giant).is_err());
    assert!(blocked_by(bears).is_ok());
}

/// The Circle of Loyalty.
#[test]
fn the_circle_of_loyalty_costs_one_less_per_knight_you_control() {
    for (knights, mana, castable) in [(2, 4, true), (2, 3, false), (0, 4, false), (0, 6, true)] {
        let mut field = vec![FOREST];
        field.extend(std::iter::repeat_n(YOUTHFUL_KNIGHT, knights));
        let s = Scenario::new()
            .hand(P0, &[THE_CIRCLE_OF_LOYALTY])
            .battlefield(P0, &field)
            .battlefield(P1, &[YOUTHFUL_KNIGHT])
            .mana(P0, ManaType::White, 2)
            .mana(P0, ManaType::Colorless, mana - 2)
            .build();
        let r = try_cast(&s, P0, &THE_CIRCLE_OF_LOYALTY, vec![], Payment::from_pool());
        assert_eq!(r.is_ok(), castable, "{knights} Knights, {mana} mana");
    }
}

#[test]
fn the_circle_of_loyalty_pumps_your_creatures_only() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_CIRCLE_OF_LOYALTY, GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert_eq!(s.power(mine), Some(3));
    assert_eq!(s.power(theirs), Some(2));
}

#[test]
fn the_circle_of_loyalty_makes_a_knight_per_legendary_spell() {
    let s = Scenario::new()
        .hand(P0, &[SYR_ALIN_THE_LIONS_CLAW, GRIZZLY_BEARS])
        .battlefield(P0, &[THE_CIRCLE_OF_LOYALTY])
        .mana(P0, ManaType::White, 3)
        .mana(P0, ManaType::Colorless, 3)
        .mana(P0, ManaType::Green, 2)
        .build();
    // A nonlegendary spell makes no Knight.
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(count_named(&s, P0, "Knight Token"), 0);
    // A legendary one does: the trigger sits above the spell.
    let s = cast(
        &s,
        P0,
        &SYR_ALIN_THE_LIONS_CLAW,
        vec![],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    let knight = s
        .find_on_battlefield_named(P0, "Knight Token")
        .expect("a Knight");
    assert_eq!((s.power(knight), s.toughness(knight)), (Some(3), Some(3)));
    assert!(s.has_keyword(knight, Keyword::Vigilance));
}

#[test]
fn the_circle_of_loyalty_makes_a_knight_for_four_and_a_tap() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_CIRCLE_OF_LOYALTY])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let circle = s.find_on_battlefield(P0, &THE_CIRCLE_OF_LOYALTY).unwrap();
    let i = ability_index(&s, circle, "Create a 2/2");
    let s = resolve_top(&activate(&s, P0, circle, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(count_named(&s, P0, "Knight Token"), 1);
    assert!(s.object(circle).unwrap().tapped);
}

/// Deafening Silence: "Each player can't cast more than one noncreature
/// spell each turn."
#[test]
fn deafening_silence_allows_one_noncreature_spell_per_turn() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT, GRIZZLY_BEARS])
        .battlefield(P0, &[DEAFENING_SILENCE])
        .mana(P0, ManaType::Red, 3)
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    // A second noncreature spell is refused, a creature spell isn't.
    assert!(
        try_cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&s);
    assert!(try_cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()).is_ok());
}

#[test]
fn deafening_silence_applies_to_the_opponent_too() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .battlefield(P0, &[DEAFENING_SILENCE])
        .mana(P1, ManaType::Red, 2)
        .build();
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    assert!(
        try_cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Player(P0)],
            Payment::from_pool()
        )
        .is_err()
    );
}

#[test]
fn without_deafening_silence_two_noncreature_spells_are_fine() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert!(
        try_cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_ok()
    );
}

/// Faerie Guidemother // Gift of the Fae: "Target creature gets +2/+1 and
/// gains flying until end of turn."
#[test]
fn gift_of_the_fae_pumps_and_grants_flying_until_end_of_turn() {
    let s = Scenario::new()
        .hand(P0, &[FAERIE_GUIDEMOTHER_GIFT_OF_THE_FAE])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 3)
        .build();
    let card = s
        .find_in_hand(P0, &FAERIE_GUIDEMOTHER_GIFT_OF_THE_FAE)
        .unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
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
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(4), Some(3)));
    assert!(s.has_keyword(bears, Keyword::Flying));
    // Then the Faerie can be cast from exile.
    let exiled = exiled(&s, &FAERIE_GUIDEMOTHER_GIFT_OF_THE_FAE);
    let s = resolve_top(&cast_from(&s, P0, exiled, vec![], Payment::from_pool()).unwrap());
    let faerie = s
        .find_on_battlefield(P0, &FAERIE_GUIDEMOTHER_GIFT_OF_THE_FAE)
        .unwrap();
    assert!(s.has_keyword(faerie, Keyword::Flying));
}

#[test]
fn gift_of_the_fae_wears_off_at_end_of_turn() {
    let s = Scenario::new()
        .hand(P0, &[FAERIE_GUIDEMOTHER_GIFT_OF_THE_FAE])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .mana(P0, ManaType::White, 2)
        .build();
    let card = s
        .find_in_hand(P0, &FAERIE_GUIDEMOTHER_GIFT_OF_THE_FAE)
        .unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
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
    let s = advance_until(&s, |s| s.turn.number == 2);
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(2), Some(2)));
    assert!(!s.has_keyword(bears, Keyword::Flying));
}

/// Flutterfox: "As long as you control an artifact or enchantment, this
/// creature has flying."
#[test]
fn flutterfox_flies_only_with_an_artifact_or_enchantment() {
    for (mine, theirs, flies) in [
        (vec![], vec![], false),
        (vec![SOL_RING], vec![], true),
        (vec![RULE_OF_LAW], vec![], true),
        (vec![FOREST], vec![SOL_RING], false),
    ] {
        let mut field = vec![FLUTTERFOX];
        field.extend(mine);
        let s = Scenario::new()
            .battlefield(P0, &field)
            .battlefield(P1, &theirs)
            .build();
        let fox = s.find_on_battlefield(P0, &FLUTTERFOX).unwrap();
        assert_eq!(s.has_keyword(fox, Keyword::Flying), flies);
        assert_eq!((s.power(fox), s.toughness(fox)), (Some(2), Some(2)));
    }
}

/// Fortifying Provisions: "Creatures you control get +0/+1. When this
/// enchantment enters, create a Food token."
#[test]
fn fortifying_provisions_toughens_your_creatures_and_makes_food() {
    let s = Scenario::new()
        .hand(P0, &[FORTIFYING_PROVISIONS])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FORTIFYING_PROVISIONS,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!((s.power(mine), s.toughness(mine)), (Some(2), Some(3)));
    assert_eq!((s.power(theirs), s.toughness(theirs)), (Some(2), Some(2)));
    assert_eq!(count_named(&s, P0, "Food Token"), 1);
}

/// Giant Killer // Chop Down.
#[test]
fn giant_killer_taps_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[GIANT_KILLER_CHOP_DOWN])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 2)
        .build();
    let killer = s.find_on_battlefield(P0, &GIANT_KILLER_CHOP_DOWN).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, killer, "Tap target creature");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            killer,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.object(bears).unwrap().tapped);
    assert!(s.object(killer).unwrap().tapped);
}

#[test]
fn chop_down_destroys_only_power_four_or_greater() {
    let s = Scenario::new()
        .hand(P0, &[GIANT_KILLER_CHOP_DOWN])
        .battlefield(P1, &[SHIVAN_DRAGON, GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 3)
        .build();
    let card = s.find_in_hand(P0, &GIANT_KILLER_CHOP_DOWN).unwrap();
    let dragon = s.find_on_battlefield(P1, &SHIVAN_DRAGON).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        cast_adventure(
            &s,
            P0,
            card,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(
        &cast_adventure(
            &s,
            P0,
            card,
            vec![Target::Object(dragon)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P1, &SHIVAN_DRAGON).is_some());
    assert!(in_exile(&s, &GIANT_KILLER_CHOP_DOWN));
}

/// Happily Ever After.
#[test]
fn happily_ever_after_gives_each_player_five_life_and_a_card() {
    let s = Scenario::new()
        .hand(P0, &[HAPPILY_EVER_AFTER])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &HAPPILY_EVER_AFTER,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!((s.player(P0).life, s.player(P1).life), (25, 25));
    assert_eq!((s.player(P0).hand.len(), s.player(P1).hand.len()), (1, 1));
}

/// A board for Happily Ever After's win condition: `permanents` with the
/// enchantment, `graveyard` cards, `life` for its controller, and the
/// turn ended just before P0's upkeep.
fn happily_board(permanents: &[OracleId], graveyard: &[OracleId], life: i32) -> GameState {
    let mut field = vec![HAPPILY_EVER_AFTER];
    field.extend_from_slice(permanents);
    Scenario::new()
        .turn(2)
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &field)
        .graveyard(P0, graveyard)
        .life(P0, life)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build()
}

fn at_upkeep_trigger(s: &GameState) -> GameState {
    advance_until(s, |s| !s.stack.is_empty() || s.pending.is_some())
}

#[test]
fn happily_ever_after_wins_with_everything() {
    // White (the enchantment), blue, black, red and green permanents; types
    // enchantment, creature, artifact, land, instant and sorcery.
    let s = happily_board(
        &[
            AIR_ELEMENTAL,
            DRUDGE_SKELETONS,
            HILL_GIANT,
            GRIZZLY_BEARS,
            SOL_RING,
            FOREST,
        ],
        &[LIGHTNING_BOLT, DIVINATION],
        20,
    );
    let s = at_upkeep_trigger(&s);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(s.status, GameStatus::Finished { winner: Some(P0) });
}

#[test]
fn happily_ever_after_needs_every_condition() {
    let all = [
        AIR_ELEMENTAL,
        DRUDGE_SKELETONS,
        HILL_GIANT,
        GRIZZLY_BEARS,
        SOL_RING,
        FOREST,
    ];
    // Only four colors (no green permanent).
    let mut four = all.to_vec();
    four.retain(|c| *c != GRIZZLY_BEARS);
    four.push(SERRA_ANGEL);
    let s = at_upkeep_trigger(&happily_board(&four, &[LIGHTNING_BOLT, DIVINATION], 20));
    assert!(s.stack.is_empty(), "four colors: no trigger");
    // Five card types only.
    let s = at_upkeep_trigger(&happily_board(&all, &[LIGHTNING_BOLT], 20));
    assert!(s.stack.is_empty(), "five types: no trigger");
    // Life below the starting total.
    let s = at_upkeep_trigger(&happily_board(&all, &[LIGHTNING_BOLT, DIVINATION], 19));
    assert!(s.stack.is_empty(), "19 life: no trigger");
    assert_eq!(s.status, GameStatus::InProgress);
}

/// Harmonious Archon: "Non-Archon creatures have base power and toughness
/// 3/3. When this creature enters, create two 1/1 white Human creature
/// tokens."
#[test]
fn harmonious_archon_makes_other_creatures_three_three() {
    let s = Scenario::new()
        .hand(P0, &[HARMONIOUS_ARCHON])
        .battlefield(P0, &[GRIZZLY_BEARS, ARCHON_OF_ABSOLUTION])
        .battlefield(P1, &[SHIVAN_DRAGON])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &HARMONIOUS_ARCHON,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let pt = |id| (s.power(id), s.toughness(id));
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let dragon = s.find_on_battlefield(P1, &SHIVAN_DRAGON).unwrap();
    let archon = s.find_on_battlefield(P0, &HARMONIOUS_ARCHON).unwrap();
    let other_archon = s.find_on_battlefield(P0, &ARCHON_OF_ABSOLUTION).unwrap();
    assert_eq!(pt(bears), (Some(3), Some(3)));
    assert_eq!(pt(dragon), (Some(3), Some(3)));
    assert_eq!(pt(archon), (Some(4), Some(5)));
    assert_eq!(pt(other_archon), (Some(3), Some(2)));
    // The two Humans are 3/3 too.
    let humans: Vec<_> = s
        .permanents()
        .filter(|o| o.card.name == "Human Token")
        .map(|o| o.id)
        .collect();
    assert_eq!(humans.len(), 2);
    for h in humans {
        assert_eq!(pt(h), (Some(3), Some(3)));
    }
}

/// Knight of the Keep: a 3/2 Human Knight.
#[test]
fn knight_of_the_keep_is_a_vanilla_three_two() {
    let s = Scenario::new()
        .battlefield(P0, &[KNIGHT_OF_THE_KEEP])
        .build();
    let knight = s.find_on_battlefield(P0, &KNIGHT_OF_THE_KEEP).unwrap();
    assert_eq!((s.power(knight), s.toughness(knight)), (Some(3), Some(2)));
    assert!(s.characteristics(knight).unwrap().has_subtype("Knight"));
    assert!(s.characteristics(knight).unwrap().has_subtype("Human"));
}

/// Lonesome Unicorn // Rider in Need: "Create a 2/2 white Knight creature
/// token with vigilance."
#[test]
fn rider_in_need_makes_a_knight_then_the_unicorn_is_castable() {
    let s = Scenario::new()
        .hand(P0, &[LONESOME_UNICORN_RIDER_IN_NEED])
        .mana(P0, ManaType::White, 3)
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let card = s.find_in_hand(P0, &LONESOME_UNICORN_RIDER_IN_NEED).unwrap();
    let s = resolve_top(&cast_adventure(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    let knight = s
        .find_on_battlefield_named(P0, "Knight Token")
        .expect("a Knight");
    assert_eq!((s.power(knight), s.toughness(knight)), (Some(2), Some(2)));
    assert!(s.has_keyword(knight, Keyword::Vigilance));
    let exiled = exiled(&s, &LONESOME_UNICORN_RIDER_IN_NEED);
    let s = resolve_top(&cast_from(&s, P0, exiled, vec![], Payment::from_pool()).unwrap());
    let unicorn = s
        .find_on_battlefield(P0, &LONESOME_UNICORN_RIDER_IN_NEED)
        .unwrap();
    assert!(s.has_keyword(unicorn, Keyword::Vigilance));
    assert_eq!((s.power(unicorn), s.toughness(unicorn)), (Some(3), Some(3)));
}

/// Mysterious Pathlighter: "Each creature you control that has an Adventure
/// enters with an additional +1/+1 counter on it."
#[test]
fn mysterious_pathlighter_adds_a_counter_to_adventure_creatures_you_cast() {
    let s = Scenario::new()
        .hand(P0, &[GIANT_KILLER_CHOP_DOWN, GRIZZLY_BEARS])
        .battlefield(P0, &[MYSTERIOUS_PATHLIGHTER])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Green, 2)
        .build();
    let plus = CounterKind::PlusOnePlusOne;
    let s = resolve_top(&cast(
        &s,
        P0,
        &GIANT_KILLER_CHOP_DOWN,
        vec![],
        Payment::from_pool(),
    ));
    let killer = s.find_on_battlefield(P0, &GIANT_KILLER_CHOP_DOWN).unwrap();
    assert_eq!(s.object(killer).unwrap().counter(&plus), 1);
    assert_eq!((s.power(killer), s.toughness(killer)), (Some(2), Some(3)));
    // No Adventure: no counter. The Pathlighter itself has none either.
    let s = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(s.object(bears).unwrap().counter(&plus), 0);
    let lighter = s.find_on_battlefield(P0, &MYSTERIOUS_PATHLIGHTER).unwrap();
    assert!(s.has_keyword(lighter, Keyword::Flying));
    assert_eq!(s.object(lighter).unwrap().counter(&plus), 0);
}

#[test]
fn mysterious_pathlighter_ignores_the_opponent_s_adventure_creatures() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[GIANT_KILLER_CHOP_DOWN])
        .battlefield(P0, &[MYSTERIOUS_PATHLIGHTER])
        .mana(P1, ManaType::White, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P1,
        &GIANT_KILLER_CHOP_DOWN,
        vec![],
        Payment::from_pool(),
    ));
    let killer = s.find_on_battlefield(P1, &GIANT_KILLER_CHOP_DOWN).unwrap();
    assert_eq!(
        s.object(killer)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        0
    );
}

/// Hushbringer: "Creatures entering or dying don't cause abilities to
/// trigger." A creature entering causes no enters trigger, and creatures
/// dying at the same time as it (itself included) cause no dies trigger.
#[test]
fn hushbringer_stops_entering_and_dying_triggers() {
    let s = Scenario::new()
        .battlefield(P0, &[HUSHBRINGER])
        .hand(P0, &[THRABEN_INSPECTOR])
        .mana(P0, ManaType::White, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &THRABEN_INSPECTOR,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &THRABEN_INSPECTOR).is_some());
    assert!(s.stack.is_empty(), "no Clue trigger");

    let s = Scenario::new()
        .battlefield(P0, &[HUSHBRINGER, DOOMED_DISSENTER])
        .hand(P0, &[WRATH_OF_GOD])
        .mana(P0, ManaType::White, 4)
        .build();
    let s = resolve_top(&cast(&s, P0, &WRATH_OF_GOD, vec![], Payment::from_pool()));
    assert!(s.stack.is_empty(), "no Zombie trigger");
    assert!(s.battlefield.is_empty());
}

/// Settles the stack, answering trigger targets with `targets` if asked.
fn settle_targets(mut s: GameState, targets: Vec<Target>) -> GameState {
    if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        s = choose_targets(&s, P0, targets);
    }
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// Outflank: "deals damage to target attacking or blocking creature equal
/// to the number of creatures you control."
#[test]
fn outflank_deals_damage_equal_to_your_creature_count() {
    for (field, dies) in [
        (vec![HILL_GIANT, GRIZZLY_BEARS, BEAR_CUB], true),
        (vec![HILL_GIANT, GRIZZLY_BEARS], false),
    ] {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &field)
            .battlefield(P1, &[BEAR_CUB])
            .hand(P0, &[OUTFLANK])
            .mana(P0, ManaType::White, 1)
            .build();
        let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
        let s = attack(&s, P0, &[giant], P1);
        let s = resolve_top(&cast(
            &s,
            P0,
            &OUTFLANK,
            vec![Target::Object(giant)],
            Payment::from_pool(),
        ));
        assert_eq!(s.find_on_battlefield(P0, &HILL_GIANT).is_none(), dies);
        if !dies {
            assert_eq!(s.object(giant).unwrap().damage, 2);
        }
    }
}

#[test]
fn outflank_needs_an_attacking_or_blocking_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[HILL_GIANT])
        .hand(P0, &[OUTFLANK])
        .mana(P0, ManaType::White, 1)
        .build();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &OUTFLANK,
            vec![Target::Object(giant)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Prized Griffin: a 3/4 flyer.
#[test]
fn prized_griffin_is_a_three_four_flyer() {
    let s = Scenario::new().battlefield(P0, &[PRIZED_GRIFFIN]).build();
    let g = s.find_on_battlefield(P0, &PRIZED_GRIFFIN).unwrap();
    assert!(s.has_keyword(g, Keyword::Flying));
    assert_eq!((s.power(g), s.toughness(g)), (Some(3), Some(4)));
}

/// Rally for the Throne: two Humans; adamant gains life per creature.
#[test]
fn rally_for_the_throne_adamant_gains_life_for_each_creature() {
    for (white, other, gained) in [(3, 0, 3), (2, 1, 0), (1, 2, 0)] {
        let s = Scenario::new()
            .hand(P0, &[RALLY_FOR_THE_THRONE])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .mana(P0, ManaType::White, white)
            .mana(P0, ManaType::Colorless, other)
            .build();
        let s = resolve_top(&cast(
            &s,
            P0,
            &RALLY_FOR_THE_THRONE,
            vec![],
            Payment::from_pool(),
        ));
        assert_eq!(count_named(&s, P0, "Human Token"), 2);
        assert_eq!(s.player(P0).life, 20 + gained);
    }
}

/// Realm-Cloaked Giant // Cast Off: "Destroy all non-Giant creatures."
#[test]
fn cast_off_destroys_all_non_giants() {
    let s = Scenario::new()
        .hand(P0, &[REALM_CLOAKED_GIANT_CAST_OFF])
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P1, &[SERRA_ANGEL, HILL_GIANT])
        .mana(P0, ManaType::White, 4)
        .mana(P0, ManaType::Colorless, 8)
        .build();
    let card = s.find_in_hand(P0, &REALM_CLOAKED_GIANT_CAST_OFF).unwrap();
    let s = resolve_top(&cast_adventure(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
    // The 7/7 can then be cast from exile.
    let exiled = exiled(&s, &REALM_CLOAKED_GIANT_CAST_OFF);
    let s = resolve_top(&cast_from(&s, P0, exiled, vec![], Payment::from_pool()).unwrap());
    let giant = s
        .find_on_battlefield(P0, &REALM_CLOAKED_GIANT_CAST_OFF)
        .unwrap();
    assert!(s.has_keyword(giant, Keyword::Vigilance));
    assert_eq!((s.power(giant), s.toughness(giant)), (Some(7), Some(7)));
}

/// Shepherd of the Flock // Usher to Safety: "Return target permanent you
/// control to its owner's hand."
#[test]
fn usher_to_safety_returns_only_your_permanent() {
    let s = Scenario::new()
        .hand(P0, &[SHEPHERD_OF_THE_FLOCK_USHER_TO_SAFETY])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::White, 3)
        .build();
    let card = s
        .find_in_hand(P0, &SHEPHERD_OF_THE_FLOCK_USHER_TO_SAFETY)
        .unwrap();
    let theirs = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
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
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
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
    let exiled = exiled(&s, &SHEPHERD_OF_THE_FLOCK_USHER_TO_SAFETY);
    let s = resolve_top(&cast_from(&s, P0, exiled, vec![], Payment::from_pool()).unwrap());
    let shepherd = s
        .find_on_battlefield(P0, &SHEPHERD_OF_THE_FLOCK_USHER_TO_SAFETY)
        .unwrap();
    assert_eq!(
        (s.power(shepherd), s.toughness(shepherd)),
        (Some(3), Some(1))
    );
}

/// Shining Armor: flash; attaches to a target Knight when it enters.
#[test]
fn shining_armor_attaches_to_a_knight_on_entering() {
    let s = Scenario::new()
        .hand(P0, &[SHINING_ARMOR])
        .battlefield(P0, &[YOUTHFUL_KNIGHT, GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 2)
        .build();
    let knight = s.find_on_battlefield(P0, &YOUTHFUL_KNIGHT).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let base = s.toughness(knight).unwrap();
    let s = resolve_top(&cast(&s, P0, &SHINING_ARMOR, vec![], Payment::from_pool()));
    // The Bear isn't a Knight: the only choice is the Knight.
    let s = settle_targets(s, vec![Target::Object(knight)]);
    assert_eq!(s.toughness(knight), Some(base + 2));
    assert!(s.has_keyword(knight, Keyword::Vigilance));
    assert_eq!(s.toughness(bears), Some(2));
}

#[test]
fn shining_armor_without_a_knight_stays_unattached_and_equips_for_three() {
    let s = Scenario::new()
        .hand(P0, &[SHINING_ARMOR])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(&s, P0, &SHINING_ARMOR, vec![], Payment::from_pool()));
    assert!(s.stack.is_empty(), "no Knight, no trigger");
    let armor = s.find_on_battlefield(P0, &SHINING_ARMOR).unwrap();
    assert_eq!(s.toughness(bears), Some(2));
    let i = ability_index(&s, armor, "Equip");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            armor,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.toughness(bears), Some(4));
    assert!(s.has_keyword(bears, Keyword::Vigilance));
}

/// Silverflame Ritual: counters on each creature you control; adamant gives
/// vigilance until end of turn.
#[test]
fn silverflame_ritual_counters_and_adamant_vigilance() {
    for (white, other, vigilance) in [(3, 1, true), (2, 2, false)] {
        let s = Scenario::new()
            .hand(P0, &[SILVERFLAME_RITUAL])
            .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
            .battlefield(P1, &[BEAR_CUB])
            .mana(P0, ManaType::White, white)
            .mana(P0, ManaType::Colorless, other)
            .build();
        let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
        let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
        let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &SILVERFLAME_RITUAL,
            vec![],
            Payment::from_pool(),
        ));
        assert_eq!(s.power(bears), Some(3));
        assert_eq!(s.power(giant), Some(4));
        assert_eq!(s.power(theirs), Some(2));
        assert_eq!(s.has_keyword(bears, Keyword::Vigilance), vigilance);
        assert!(!s.has_keyword(theirs, Keyword::Vigilance));
    }
}

/// Silverflame Squire // On Alert: "Target creature gets +2/+2 until end of
/// turn. Untap it."
#[test]
fn on_alert_pumps_and_untaps() {
    let s = Scenario::new()
        .hand(P0, &[SILVERFLAME_SQUIRE_ON_ALERT])
        .battlefield_tapped(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 3)
        .build();
    let card = s.find_in_hand(P0, &SILVERFLAME_SQUIRE_ON_ALERT).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(s.object(bears).unwrap().tapped);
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
    assert!(!s.object(bears).unwrap().tapped);
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(4), Some(4)));
    assert!(in_exile(&s, &SILVERFLAME_SQUIRE_ON_ALERT));
}

/// Trapped in the Tower: "Enchant creature without flying. Enchanted
/// creature can't attack or block, and its activated abilities can't be
/// activated."
#[test]
fn trapped_in_the_tower_shuts_down_a_creature() {
    let s = Scenario::new()
        .hand(P0, &[TRAPPED_IN_THE_TOWER])
        .battlefield(P0, &[LLANOWAR_ELVES])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::White, 2)
        .build();
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    // A flyer is an illegal choice.
    assert!(
        try_cast(
            &s,
            P0,
            &TRAPPED_IN_THE_TOWER,
            vec![Target::Object(angel)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &TRAPPED_IN_THE_TOWER,
        vec![Target::Object(elves)],
        Payment::from_pool(),
    ));
    // Its mana ability can't be activated either.
    assert!(
        activate(&s, P0, elves, 0, vec![], Payment::default()).is_err(),
        "mana ability refused"
    );
}

#[test]
fn trapped_in_the_tower_stops_attacking() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &TRAPPED_IN_THE_TOWER, P0, &GRIZZLY_BEARS)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let r = apply(
        &s,
        GameAction::declare_attackers(
            P0,
            vec![AttackDeclaration {
                attacker: bears,
                target: AttackTarget::Player(P1),
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    );
    assert!(r.is_err());
}

/// True Love's Kiss: "Exile target artifact or enchantment. Draw a card."
#[test]
fn true_loves_kiss_exiles_an_artifact_or_enchantment_and_draws() {
    for target in [SOL_RING, RULE_OF_LAW] {
        let s = Scenario::new()
            .hand(P0, &[TRUE_LOVES_KISS])
            .battlefield(P1, std::slice::from_ref(&target))
            .unknown_library(P0, 3)
            .mana(P0, ManaType::White, 2)
            .mana(P0, ManaType::Colorless, 2)
            .build();
        let t = s.find_on_battlefield(P1, &target).unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &TRUE_LOVES_KISS,
            vec![Target::Object(t)],
            Payment::from_pool(),
        ));
        assert!(in_exile(&s, &target));
        assert_eq!(s.player(P0).hand.len(), 1);
    }
}

#[test]
fn true_loves_kiss_refuses_a_creature() {
    let s = Scenario::new()
        .hand(P0, &[TRUE_LOVES_KISS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let t = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &TRUE_LOVES_KISS,
            vec![Target::Object(t)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Venerable Knight: "When this creature dies, put a +1/+1 counter on
/// target Knight you control."
#[test]
fn venerable_knight_passes_a_counter_to_another_knight() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT])
        .battlefield(P0, &[VENERABLE_KNIGHT, YOUTHFUL_KNIGHT, GRIZZLY_BEARS])
        .battlefield(P1, &[KNIGHT_OF_THE_KEEP])
        .mana(P0, ManaType::Red, 1)
        .build();
    let venerable = s.find_on_battlefield(P0, &VENERABLE_KNIGHT).unwrap();
    let knight = s.find_on_battlefield(P0, &YOUTHFUL_KNIGHT).unwrap();
    let base = s.power(knight).unwrap();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(venerable)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    // Only your own Knights are legal: not the Bear, not their Knight.
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    let theirs = s.find_on_battlefield(P1, &KNIGHT_OF_THE_KEEP).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    for bad in [theirs, bears] {
        assert!(
            apply(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![Target::Object(bad)],
                },
                &ApplyFlags::NONE
            )
            .is_err()
        );
    }
    let s = settle_targets(s, vec![Target::Object(knight)]);
    assert_eq!(s.power(knight), Some(base + 1));
}

/// Worthy Knight: "Whenever you cast a Knight spell, create a 1/1 white
/// Human creature token."
#[test]
fn worthy_knight_makes_a_human_per_knight_spell() {
    let s = Scenario::new()
        .hand(P0, &[YOUTHFUL_KNIGHT, GRIZZLY_BEARS])
        .battlefield(P0, &[WORTHY_KNIGHT])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1, "a Bear isn't a Knight");
    let s = resolve_top(&s);
    let s = cast(&s, P0, &YOUTHFUL_KNIGHT, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    assert_eq!(count_named(&s, P0, "Human Token"), 1);
}

/// Kenrith, the Returned King.
fn kenrith_board() -> GameState {
    Scenario::new()
        .battlefield(P0, &[KENRITH_THE_RETURNED_KING, GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB])
        .graveyard(P0, &[SERRA_ANGEL])
        .graveyard(P1, &[HILL_GIANT])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::White, 3)
        .mana(P0, ManaType::Blue, 4)
        .mana(P0, ManaType::Black, 5)
        .build()
}

fn kenrith_activate(
    s: &GameState,
    fragment: &str,
    targets: Vec<Target>,
    pay: Payment,
) -> GameState {
    let k = s
        .find_on_battlefield(P0, &KENRITH_THE_RETURNED_KING)
        .unwrap();
    let i = ability_index(s, k, fragment);
    resolve_top(&activate(s, P0, k, i, targets, pay).unwrap())
}

#[test]
fn kenrith_gives_every_creature_trample_and_haste() {
    let s = kenrith_board();
    let s = kenrith_activate(&s, "gain trample and haste", vec![], Payment::from_pool());
    for (p, c) in [(P0, GRIZZLY_BEARS), (P1, BEAR_CUB)] {
        let id = s.find_on_battlefield(p, &c).unwrap();
        assert!(s.has_keyword(id, Keyword::Trample));
        assert!(s.has_keyword(id, Keyword::Haste));
    }
}

#[test]
fn kenrith_puts_a_counter_gains_life_and_draws() {
    let s = kenrith_board();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = kenrith_activate(
        &s,
        "Put a +1/+1 counter",
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    assert_eq!(s.power(bears), Some(3));
    let s = kenrith_activate(
        &s,
        "gains 5 life",
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(s.player(P1).life, 25);
    let s = kenrith_activate(
        &s,
        "draws a card",
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(s.player(P1).hand.len(), 1);
}

#[test]
fn kenrith_reanimates_from_any_graveyard_under_its_owner() {
    let s = kenrith_board();
    let theirs = s.find_in_graveyard(P1, &HILL_GIANT).unwrap();
    let s = kenrith_activate(
        &s,
        "onto the battlefield",
        vec![Target::Object(theirs)],
        Payment::from_pool(),
    );
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_none());
    let mine = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let s = kenrith_activate(
        &s,
        "onto the battlefield",
        vec![Target::Object(mine)],
        Payment::from_pool(),
    );
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
}

/// Garrison Griffin: "Whenever this creature attacks, target Knight you
/// control gains flying until end of turn."
#[test]
fn garrison_griffin_gives_a_knight_flying_when_attacking() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GARRISON_GRIFFIN, YOUTHFUL_KNIGHT, GRIZZLY_BEARS])
        .build();
    let griffin = s.find_on_battlefield(P0, &GARRISON_GRIFFIN).unwrap();
    let knight = s.find_on_battlefield(P0, &YOUTHFUL_KNIGHT).unwrap();
    assert!(s.has_keyword(griffin, Keyword::Flying));
    assert!(!s.has_keyword(knight, Keyword::Flying));
    let s = attack(&s, P0, &[griffin], P1);
    let s = settle_targets(s, vec![Target::Object(knight)]);
    assert!(s.has_keyword(knight, Keyword::Flying));
}

/// Mace of the Valiant.
#[test]
fn mace_of_the_valiant_grows_as_creatures_enter() {
    let s = Scenario::new()
        .hand(P0, &[GRIZZLY_BEARS, BEAR_CUB])
        .battlefield(P0, &[MACE_OF_THE_VALIANT, HILL_GIANT])
        .mana(P0, ManaType::Green, 4)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let mace = s.find_on_battlefield(P0, &MACE_OF_THE_VALIANT).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let charge = CounterKind::Named("charge".to_string());
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let s = resolve_top(&s);
    assert_eq!(s.object(mace).unwrap().counter(&charge), 1);
    let s = cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let s = resolve_top(&s);
    assert_eq!(s.object(mace).unwrap().counter(&charge), 2);
    let i = ability_index(&s, mace, "Equip");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            mace,
            i,
            vec![Target::Object(giant)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!((s.power(giant), s.toughness(giant)), (Some(5), Some(5)));
    assert!(s.has_keyword(giant, Keyword::Vigilance));
}

#[test]
fn mace_of_the_valiant_ignores_the_opponent_s_creatures() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[GRIZZLY_BEARS])
        .battlefield(P0, &[MACE_OF_THE_VALIANT])
        .mana(P1, ManaType::Green, 2)
        .build();
    let mace = s.find_on_battlefield(P0, &MACE_OF_THE_VALIANT).unwrap();
    let s = cast(&s, P1, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    assert!(s.stack.is_empty());
    assert_eq!(
        s.object(mace)
            .unwrap()
            .counter(&CounterKind::Named("charge".to_string())),
        0
    );
}

/// Silverwing Squadron.
#[test]
fn silverwing_squadron_is_as_big_as_your_creature_count() {
    let s = Scenario::new()
        .battlefield(P0, &[SILVERWING_SQUADRON, GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let sq = s.find_on_battlefield(P0, &SILVERWING_SQUADRON).unwrap();
    assert_eq!((s.power(sq), s.toughness(sq)), (Some(3), Some(3)));
    assert!(s.has_keyword(sq, Keyword::Flying));
    assert!(s.has_keyword(sq, Keyword::Vigilance));
}

#[test]
fn silverwing_squadron_attacking_makes_a_knight_per_opponent() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SILVERWING_SQUADRON])
        .build();
    let sq = s.find_on_battlefield(P0, &SILVERWING_SQUADRON).unwrap();
    let s = attack(&s, P0, &[sq], P1);
    let s = settle_targets(s, vec![]);
    // One opponent: one Knight token.
    assert_eq!(count_named(&s, P0, "Knight Token"), 1);
}

// ----- Exact wording and rulings -------------------------------------------------------------

fn fx_settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn fx_contender(own: &[OracleId], theirs: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .hand(P0, &[ACCLAIMED_CONTENDER, LIGHTNING_BOLT])
        .battlefield(P0, own)
        .battlefield(P1, theirs)
        .library(
            P0,
            &[
                YOUTHFUL_KNIGHT,
                ARMOR_OF_FAITH,
                ISLAND,
                FOREST,
                ISLAND,
                FOREST,
            ],
        )
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    resolve_top(&cast(
        &s,
        P0,
        &ACCLAIMED_CONTENDER,
        vec![],
        Payment::from_pool(),
    ))
}

/// Acclaimed Contender: "if you control another Knight" — an opponent's
/// Knight doesn't count, and the condition is rechecked as it resolves.
#[test]
fn fx_acclaimed_contender_only_counts_your_own_other_knights() {
    let s = fx_contender(&[], &[YOUTHFUL_KNIGHT]);
    assert!(s.stack.is_empty(), "an opponent's Knight doesn't count");
    assert_eq!(library_of(&s, P0).len(), 6);

    let s = fx_contender(&[YOUTHFUL_KNIGHT], &[]);
    assert_eq!(s.stack.len(), 1);
    let knight = s.find_on_battlefield(P0, &YOUTHFUL_KNIGHT).unwrap();
    // In response the other Knight dies: the ability does nothing.
    let s = fx_settle(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(knight)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &YOUTHFUL_KNIGHT).is_some());
    assert!(s.pending.is_none());
    assert_eq!(library_of(&s, P0).len(), 6, "nothing was looked at");
}

fn fx_happily(
    own: &[OracleId],
    theirs: &[OracleId],
    graveyard: &[OracleId],
    life: i32,
) -> GameState {
    let mut field = vec![HAPPILY_EVER_AFTER];
    field.extend_from_slice(own);
    Scenario::new()
        .turn(2)
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &field)
        .battlefield(P1, theirs)
        .graveyard(P0, graveyard)
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .life(P0, life)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build()
}

const FX_WINNING_BOARD: [OracleId; 6] = [
    AIR_ELEMENTAL,
    DRUDGE_SKELETONS,
    HILL_GIANT,
    GRIZZLY_BEARS,
    SOL_RING,
    FOREST,
];

#[test]
fn fx_happily_ever_after_rechecks_its_condition_as_it_resolves() {
    let s = fx_happily(&FX_WINNING_BOARD, &[], &[LIGHTNING_BOLT, DIVINATION], 20);
    let s = at_upkeep_trigger(&s);
    assert_eq!(s.stack.len(), 1);
    // In response, P0 shocks themselves below their starting life total.
    let mut s = s;
    s.player_mut(P0).mana_pool.add(ManaType::Red, 1);
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let s = fx_settle(&s);
    assert_eq!(s.player(P0).life, 17);
    assert_eq!(s.status, GameStatus::InProgress);
}

#[test]
fn fx_happily_ever_after_ignores_an_opponents_colors_and_types() {
    // P0 has four colors and five types; the opponent's green creature and
    // land fill the gaps, but they don't count.
    let mut four = FX_WINNING_BOARD.to_vec();
    four.retain(|c| *c != GRIZZLY_BEARS && *c != FOREST);
    four.push(SERRA_ANGEL);
    let s = at_upkeep_trigger(&fx_happily(
        &four,
        &[GRIZZLY_BEARS, FOREST],
        &[LIGHTNING_BOLT],
        20,
    ));
    assert!(s.stack.is_empty(), "no trigger");
    assert_eq!(s.status, GameStatus::InProgress);
}

/// Archon of Absolution: "Creatures can't attack you or planeswalkers you
/// control unless their controller pays {1} for each of those creatures."
#[test]
fn fx_archon_of_absolution_taxes_attacks_on_your_planeswalkers() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ARCHON_OF_ABSOLUTION, AJANI_SLEEPER_AGENT])
        .battlefield(P1, &[BEAR_CUB, FOREST])
        .build();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let ajani = s.find_on_battlefield(P0, &AJANI_SLEEPER_AGENT).unwrap();
    let attack_ajani = |payment: Payment| {
        apply(
            &s,
            GameAction::declare_attackers(
                P1,
                vec![AttackDeclaration {
                    attacker: cub,
                    target: AttackTarget::Planeswalker(ajani),
                }],
            )
            .payment(payment)
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(attack_ajani(Payment::default()).is_err(), "unpaid");
    assert!(attack_ajani(Payment::tap(&[forest])).is_ok(), "paid {{1}}");
}

/// Trapped in the Tower: the enchanted creature can't block, and the Aura
/// goes to the graveyard if the creature gains flying.
#[test]
fn fx_trapped_in_the_tower_stops_blocking_and_falls_off_a_flier() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &TRAPPED_IN_THE_TOWER, P0, &GRIZZLY_BEARS)
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = attack(&s, P1, &[cub], P0);
    let s = advance_until(&s, |n| {
        matches!(n.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let block = apply(
        &s,
        GameAction::declare_blockers(
            P0,
            vec![BlockDeclaration {
                blocker: bears,
                attacker: cub,
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    );
    assert!(block.is_err(), "can't block");

    // Gaining flying: the Aura is put into its owner's graveyard.
    let fly = CardDefinition::instant(OracleId::new("fx-fly"), "Give Flying", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::gain_keyword(Objects::Target(0), Keyword::Flying),
    );
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &TRAPPED_IN_THE_TOWER, P0, &GRIZZLY_BEARS)
        .card_in_hand(P0, fly)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = fx_settle(&cast(
        &s,
        P0,
        &OracleId::new("fx-fly"),
        vec![Target::Object(bears)],
        Payment::default(),
    ));
    assert!(s.find_in_graveyard(P0, &TRAPPED_IN_THE_TOWER).is_some());
}

/// Outflank can target a blocking creature too.
#[test]
fn fx_outflank_hits_a_blocking_creature() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[HILL_GIANT, GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[OUTFLANK])
        .mana(P0, ManaType::White, 1)
        .build();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = attack(&s, P0, &[giant], P1);
    let s = advance_until(&s, |n| {
        matches!(n.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = act(
        &s,
        GameAction::declare_blockers(
            P1,
            vec![BlockDeclaration {
                blocker: cub,
                attacker: giant,
            }],
        )
        .build(),
    );
    let mut s = advance_until(&s, |n| n.priority.is_some());
    s.player_mut(P0).mana_pool.add(ManaType::White, 1);
    let s = resolve_top(&cast(
        &s,
        P0,
        &OUTFLANK,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some(), "2 damage");
}

/// Silverflame Ritual: the vigilance lasts until end of turn and only for
/// the creatures you controlled when it resolved.
#[test]
fn fx_silverflame_ritual_vigilance_is_for_this_turn_s_creatures_only() {
    let s = Scenario::new()
        .hand(P0, &[SILVERFLAME_RITUAL, YOUTHFUL_KNIGHT])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .mana(P0, ManaType::White, 6)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SILVERFLAME_RITUAL,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.has_keyword(bears, Keyword::Vigilance));
    let s = resolve_top(&cast(
        &s,
        P0,
        &YOUTHFUL_KNIGHT,
        vec![],
        Payment::from_pool(),
    ));
    let knight = s.find_on_battlefield(P0, &YOUTHFUL_KNIGHT).unwrap();
    assert!(!s.has_keyword(knight, Keyword::Vigilance), "arrived later");
    let s = advance_until(&s, |n| n.turn.number == 2 && n.turn.step == Step::Upkeep);
    assert!(
        !s.has_keyword(bears, Keyword::Vigilance),
        "until end of turn"
    );
}

/// The Circle of Loyalty and Worthy Knight care only about spells you cast.
#[test]
fn fx_circle_of_loyalty_and_worthy_knight_ignore_the_opponents_spells_and_adventures() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[THE_CIRCLE_OF_LOYALTY, WORTHY_KNIGHT])
        .hand(P1, &[SYR_ALIN_THE_LIONS_CLAW, YOUTHFUL_KNIGHT])
        .mana(P1, ManaType::White, 8)
        .build();
    let s = cast(
        &s,
        P1,
        &SYR_ALIN_THE_LIONS_CLAW,
        vec![],
        Payment::from_pool(),
    );
    assert_eq!(
        s.stack.len(),
        1,
        "no Circle trigger for their legendary spell"
    );
    let s = resolve_top(&s);
    let s = cast(&s, P1, &YOUTHFUL_KNIGHT, vec![], Payment::from_pool());
    assert_eq!(
        s.stack.len(),
        1,
        "no Worthy Knight trigger for their Knight"
    );

    // The Adventure half of a Knight isn't a Knight spell.
    let s = Scenario::new()
        .hand(P0, &[ARDENVALE_TACTICIAN_DIZZYING_SWOOP])
        .battlefield(P0, &[WORTHY_KNIGHT])
        .battlefield(P1, &[HILL_GIANT, BEAR_CUB])
        .mana(P0, ManaType::White, 4)
        .build();
    let card = s
        .find_in_hand(P0, &ARDENVALE_TACTICIAN_DIZZYING_SWOOP)
        .unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = cast_adventure(
        &s,
        P0,
        card,
        vec![Target::Object(giant), Target::Object(cub)],
        Payment::from_pool(),
    )
    .unwrap();
    assert_eq!(s.stack.len(), 1, "Dizzying Swoop isn't a Knight spell");
}

/// Deafening Silence counts the spell that was cast, even if it was
/// countered, and the Silence itself.
#[test]
fn fx_deafening_silence_counts_countered_spells_and_itself() {
    let s = Scenario::new()
        .hand(P0, &[DEAFENING_SILENCE, LIGHTNING_BOLT])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    // Casting Deafening Silence uses up the turn's noncreature spell.
    let s = resolve_top(&cast(
        &s,
        P0,
        &DEAFENING_SILENCE,
        vec![],
        Payment::from_pool(),
    ));
    assert!(
        try_cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err()
    );

    // A countered spell still counts.
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .hand(P1, &[COUNTERSPELL])
        .battlefield(P0, &[DEAFENING_SILENCE])
        .mana(P0, ManaType::Red, 2)
        .mana(P1, ManaType::Blue, 2)
        .build();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let bolt = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P0));
    let s = cast(
        &s,
        P1,
        &COUNTERSPELL,
        vec![Target::Object(bolt)],
        Payment::from_pool(),
    );
    let s = fx_settle(&s);
    assert_eq!(s.player(P1).life, 20, "countered");
    assert!(
        try_cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Garrison Griffin: "target Knight you control" — not an opponent's.
#[test]
fn fx_garrison_griffin_can_t_target_an_opponents_knight() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GARRISON_GRIFFIN, YOUTHFUL_KNIGHT])
        .battlefield(P1, &[KNIGHT_OF_THE_KEEP])
        .build();
    let griffin = s.find_on_battlefield(P0, &GARRISON_GRIFFIN).unwrap();
    let theirs = s.find_on_battlefield(P1, &KNIGHT_OF_THE_KEEP).unwrap();
    let s = attack(&s, P0, &[griffin], P1);
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(theirs)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
}
