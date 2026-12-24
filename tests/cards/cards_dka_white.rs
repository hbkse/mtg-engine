//! Behaviour tests for the white Dark Ascension (DKA) cards: each test
//! casts, activates, triggers or attacks with the card and checks the result
//! against its oracle text and rulings.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn flashback() -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Flashback),
        ..Payment::from_pool()
    }
}

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn target_if_asked(s: &GameState, target: Target) -> GameState {
    if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(s, P0, vec![target])
    } else {
        s.clone()
    }
}

fn stats(s: &GameState, id: ObjectId) -> (Option<i32>, Option<i32>) {
    (s.power(id), s.toughness(id))
}

fn count_named(s: &GameState, p: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == p && o.card.name == name)
        .count()
}

/// Murder (from the store) on `target`, paid from the pool, with its dies
/// triggers settled up to a decision.
fn murder(s: &GameState, caster: PlayerId, target: ObjectId) -> GameState {
    settle(&cast(
        s,
        caster,
        &MURDER,
        vec![Target::Object(target)],
        Payment::from_pool(),
    ))
}

/// Archangel's Light: gain 2 life per card in your graveyard, then shuffle
/// the graveyard into the library; the spell itself isn't counted or
/// shuffled (it is still on the stack).
#[test]
fn archangels_light_counts_and_shuffles_the_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[ARCHANGELS_LIGHT])
        .graveyard(P0, &[GRIZZLY_BEARS, GRIZZLY_BEARS, BEAR_CUB])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::White, 8)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &ARCHANGELS_LIGHT,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 26);
    assert_eq!(s.player(P0).library.len(), 8);
    assert_eq!(s.player(P0).graveyard.len(), 1, "only the spell itself");
    assert!(s.find_in_graveyard(P0, &ARCHANGELS_LIGHT).is_some());
}

/// Archangel's Light with an empty graveyard: no life, but the library is
/// still shuffled (nothing to shuffle in).
#[test]
fn archangels_light_with_an_empty_graveyard_gains_nothing() {
    let s = Scenario::new()
        .hand(P0, &[ARCHANGELS_LIGHT])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::White, 8)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &ARCHANGELS_LIGHT,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 20);
    assert_eq!(s.player(P0).library.len(), 5);
}

/// Bar the Door: your creatures get +0/+4 until end of turn; theirs don't.
#[test]
fn bar_the_door_gives_plus_four_toughness_to_your_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[BAR_THE_DOOR])
        .mana(P0, ManaType::White, 3)
        .build();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast(&s, P0, &BAR_THE_DOOR, vec![], Payment::from_pool()));
    assert_eq!(stats(&s, mine), (Some(2), Some(6)));
    assert_eq!(stats(&s, theirs), (Some(2), Some(2)));
}

/// Burden of Guilt: {1}: tap enchanted creature; only its controller (the
/// Aura's controller) may activate it.
#[test]
fn burden_of_guilt_taps_the_enchanted_creature() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .attached(P0, &BURDEN_OF_GUILT, P1, &GRIZZLY_BEARS)
        .mana(P0, ManaType::White, 2)
        .mana(P1, ManaType::White, 1)
        .build();
    let aura = s.find_on_battlefield(P0, &BURDEN_OF_GUILT).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, aura, "Tap enchanted creature");
    assert!(
        activate(&s, P1, aura, i, vec![], Payment::from_pool()).is_err(),
        "only the Aura's controller activates it"
    );
    let s = settle(&activate(&s, P0, aura, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.object(bears).unwrap().tapped);
}

/// Curse of Exhaustion: the enchanted player can't cast a second spell in a
/// turn, counting spells cast before the Curse arrived.
#[test]
fn curse_of_exhaustion_counts_spells_cast_before_it_arrived() {
    let s = Scenario::new()
        .hand(P0, &[GRIZZLY_BEARS, GRIZZLY_BEARS, CURSE_OF_EXHAUSTION])
        .mana(P0, ManaType::Green, 4)
        .mana(P0, ManaType::White, 4)
        .build();
    let s = settle(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    // The Curse itself is the second spell, cast before it enchants anyone.
    let s = settle(&cast(
        &s,
        P0,
        &CURSE_OF_EXHAUSTION,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &CURSE_OF_EXHAUSTION).is_some());
    assert!(
        try_cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()).is_err(),
        "a third spell this turn can't be cast"
    );
}

/// Curse of Exhaustion on an opponent doesn't limit its controller.
#[test]
fn curse_of_exhaustion_leaves_other_players_alone() {
    let s = Scenario::new()
        .hand(P0, &[GRIZZLY_BEARS, BEAR_CUB, CURSE_OF_EXHAUSTION])
        .mana(P0, ManaType::Green, 4)
        .mana(P0, ManaType::White, 4)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &CURSE_OF_EXHAUSTION,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = settle(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert!(try_cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()).is_ok());
}

/// Elgaud Inquisitor: lifelink; a Spirit token when it dies.
#[test]
fn elgaud_inquisitor_leaves_a_spirit() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[ELGAUD_INQUISITOR])
        .hand(P1, &[MURDER])
        .mana(P1, ManaType::Black, 3)
        .build();
    let e = s.find_on_battlefield(P0, &ELGAUD_INQUISITOR).unwrap();
    assert!(s.has_keyword(e, Keyword::Lifelink));
    let s = murder(&s, P1, e);
    assert_eq!(count_named(&s, P0, "Spirit Token"), 1);
    let t = s
        .permanents()
        .find(|o| o.card.name == "Spirit Token")
        .map(|o| o.id)
        .unwrap();
    assert!(s.has_keyword(t, Keyword::Flying));
}

/// Hollowhenge Spirit: flash and flying; removes target attacking or
/// blocking creature from combat (it stays tapped).
#[test]
fn hollowhenge_spirit_removes_an_attacker_from_combat() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[HOLLOWHENGE_SPIRIT])
        .mana(P0, ManaType::White, 4)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = attack(&s, P0, &[bears], P1);
    let s = cast(&s, P0, &HOLLOWHENGE_SPIRIT, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let s = target_if_asked(&s, Target::Object(bears));
    let s = settle(&s);
    let spirit = s.find_on_battlefield(P0, &HOLLOWHENGE_SPIRIT).unwrap();
    assert!(s.has_keyword(spirit, Keyword::Flash) && s.has_keyword(spirit, Keyword::Flying));
    assert!(s.object(bears).unwrap().tapped, "removal doesn't untap");
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(
        s.player(P1).life,
        20,
        "the removed attacker deals no damage"
    );
}

/// Hollowhenge Spirit: a creature that was removed from combat can attack
/// again in a later combat phase (negative: the trigger can't target a
/// creature that isn't in combat).
#[test]
fn hollowhenge_spirit_needs_a_creature_in_combat() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[HOLLOWHENGE_SPIRIT])
        .mana(P0, ManaType::White, 4)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = cast(&s, P0, &HOLLOWHENGE_SPIRIT, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    // No creature is attacking or blocking: no legal target, so the
    // trigger isn't put on the stack.
    assert!(s.stack.is_empty());
    assert!(!s.object(bears).unwrap().tapped);
}

/// Increasing Devotion: five Humans; ten when cast from a graveyard.
#[test]
fn increasing_devotion_makes_five_then_ten_humans() {
    let s = Scenario::new()
        .hand(P0, &[INCREASING_DEVOTION])
        .mana(P0, ManaType::White, 14)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &INCREASING_DEVOTION,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(count_named(&s, P0, "Human Token"), 5);
    let card = s.find_in_graveyard(P0, &INCREASING_DEVOTION).unwrap();
    let s = settle(&cast_from(&s, P0, card, vec![], flashback()).unwrap());
    assert_eq!(count_named(&s, P0, "Human Token"), 15);
    assert!(s.find_in_graveyard(P0, &INCREASING_DEVOTION).is_none());
}

/// Lingering Souls: two Spirits; flashback {1}{B} for two more.
#[test]
fn lingering_souls_has_flashback() {
    let s = Scenario::new()
        .hand(P0, &[LINGERING_SOULS])
        .mana(P0, ManaType::White, 3)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &LINGERING_SOULS,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(count_named(&s, P0, "Spirit Token"), 2);
    let card = s.find_in_graveyard(P0, &LINGERING_SOULS).unwrap();
    let s = settle(&cast_from(&s, P0, card, vec![], flashback()).unwrap());
    assert_eq!(count_named(&s, P0, "Spirit Token"), 4);
    assert!(s.find_in_graveyard(P0, &LINGERING_SOULS).is_none());
}

/// Niblis of the Mist: flying; "you may tap target creature" on entering.
#[test]
fn niblis_of_the_mist_may_tap_a_creature() {
    let build = || {
        Scenario::new()
            .battlefield(P1, &[GRIZZLY_BEARS])
            .hand(P0, &[NIBLIS_OF_THE_MIST])
            .mana(P0, ManaType::White, 3)
            .build()
    };
    for (answer, tapped) in [(1, true), (0, false)] {
        let s = build();
        let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
        let s = cast(&s, P0, &NIBLIS_OF_THE_MIST, vec![], Payment::from_pool());
        let s = resolve_top(&s);
        let s = target_if_asked(&s, Target::Object(bears));
        let s = resolve_top(&s);
        let s = option(&s, P0, answer);
        assert_eq!(s.object(bears).unwrap().tapped, tapped);
    }
}

/// Niblis of the Urn: whenever it attacks, you may tap target creature.
#[test]
fn niblis_of_the_urn_may_tap_a_creature_when_attacking() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[NIBLIS_OF_THE_URN])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let n = s.find_on_battlefield(P0, &NIBLIS_OF_THE_URN).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = attack(&s, P0, &[n], P1);
    let s = target_if_asked(&s, Target::Object(bears));
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert!(s.object(bears).unwrap().tapped);
}

/// Ray of Revelation: destroys an enchantment; flashback {G}.
#[test]
fn ray_of_revelation_destroys_an_enchantment_and_flashes_back() {
    let s = Scenario::new()
        .battlefield(P1, &[BURDEN_OF_GUILT, SEANCE])
        .hand(P0, &[RAY_OF_REVELATION])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Green, 1)
        .build();
    let aura = s.find_on_battlefield(P1, &BURDEN_OF_GUILT).unwrap();
    let seance = s.find_on_battlefield(P1, &SEANCE).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &RAY_OF_REVELATION,
            vec![Target::Object(
                s.find_on_battlefield(P1, &BURDEN_OF_GUILT).unwrap()
            )],
            Payment::from_pool()
        )
        .is_ok()
    );
    let s = settle(&cast(
        &s,
        P0,
        &RAY_OF_REVELATION,
        vec![Target::Object(aura)],
        Payment::from_pool(),
    ));
    assert!(s.object(aura).is_none() || s.find_on_battlefield(P1, &BURDEN_OF_GUILT).is_none());
    let card = s.find_in_graveyard(P0, &RAY_OF_REVELATION).unwrap();
    let s = settle(&cast_from(&s, P0, card, vec![Target::Object(seance)], flashback()).unwrap());
    assert!(s.find_on_battlefield(P1, &SEANCE).is_none());
    assert!(s.find_in_graveyard(P0, &RAY_OF_REVELATION).is_none());
}

/// Requiem Angel: a Spirit token whenever another non-Spirit creature you
/// control dies.
#[test]
fn requiem_angel_makes_spirits_for_non_spirits_only() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[REQUIEM_ANGEL, GRIZZLY_BEARS, CHAPEL_GEIST])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P1, &[MURDER, MURDER, MURDER])
        .mana(P1, ManaType::Black, 9)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let geist = s.find_on_battlefield(P0, &CHAPEL_GEIST).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let a = s.find_on_battlefield(P0, &REQUIEM_ANGEL).unwrap();
    assert_eq!(stats(&s, a), (Some(5), Some(5)));
    let s = murder(&s, P1, geist);
    assert_eq!(count_named(&s, P0, "Spirit Token"), 0, "a Spirit died");
    let s = murder(&s, P1, cub);
    assert_eq!(count_named(&s, P0, "Spirit Token"), 0, "not your creature");
    let s = murder(&s, P1, bears);
    assert_eq!(count_named(&s, P0, "Spirit Token"), 1);
}

/// Sanctuary Cat and Silverclaw Griffin: the printed statistics.
#[test]
fn sanctuary_cat_and_silverclaw_griffin() {
    let s = Scenario::new()
        .battlefield(P0, &[SANCTUARY_CAT, SILVERCLAW_GRIFFIN])
        .build();
    let c = s.find_on_battlefield(P0, &SANCTUARY_CAT).unwrap();
    let g = s.find_on_battlefield(P0, &SILVERCLAW_GRIFFIN).unwrap();
    assert_eq!(stats(&s, c), (Some(1), Some(2)));
    assert_eq!(stats(&s, g), (Some(3), Some(2)));
    assert!(s.has_keyword(g, Keyword::Flying) && s.has_keyword(g, Keyword::FirstStrike));
}

/// Séance: at each upkeep, you may exile a creature card from your
/// graveyard to make a Spirit copy token, exiled at the next end step.
#[test]
fn seance_copies_a_creature_card_as_a_spirit_until_end_step() {
    let s = Scenario::new()
        .battlefield(P0, &[SEANCE])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .unknown_library(P0, 20)
        .unknown_library(P1, 20)
        .build();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    // The opponent's upkeep (turn 2) counts too: "each upkeep".
    let s = advance_until(&s, |s| {
        s.turn.number == 2 && s.turn.step == Step::Upkeep && s.pending.is_some()
    });
    let s = target_if_asked(&s, Target::Object(bears));
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    let s = settle(&s);
    let token = s
        .permanents()
        .find(|o| o.card.name == "Grizzly Bears")
        .map(|o| o.id)
        .expect("a token copy of the card");
    assert!(s.characteristics(token).unwrap().has_subtype("Spirit"));
    assert!(s.characteristics(token).unwrap().has_subtype("Bear"));
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_none(), "exiled");
    let s = advance_until(&s, |s| s.turn.step == Step::End && s.priority.is_some());
    let s = settle(&s);
    assert!(
        s.permanents().all(|o| !(o.card.name == "Grizzly Bears")),
        "the token is exiled at the next end step"
    );
}

/// Séance declined: the card stays in the graveyard.
#[test]
fn seance_may_decline() {
    let s = Scenario::new()
        .battlefield(P0, &[SEANCE])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .unknown_library(P0, 20)
        .unknown_library(P1, 20)
        .build();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = advance_until(&s, |s| {
        s.turn.number == 2 && s.turn.step == Step::Upkeep && s.pending.is_some()
    });
    let s = target_if_asked(&s, Target::Object(bears));
    let s = resolve_top(&s);
    let s = option(&s, P0, 0);
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(count_named(&s, P0, "Grizzly Bears"), 0);
}

/// Skillful Lunge: +2/+0 and first strike until end of turn.
#[test]
fn skillful_lunge_pumps_and_gives_first_strike() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[SKILLFUL_LUNGE])
        .mana(P0, ManaType::White, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &SKILLFUL_LUNGE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(stats(&s, bears), (Some(4), Some(2)));
    assert!(s.has_keyword(bears, Keyword::FirstStrike));
}

/// Sudden Disappearance: exiles the player's nonland permanents and returns
/// them at the beginning of the next end step.
#[test]
fn sudden_disappearance_exiles_nonlands_until_the_end_step() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS, FOREST])
        .hand(P0, &[SUDDEN_DISAPPEARANCE])
        .mana(P0, ManaType::White, 6)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &SUDDEN_DISAPPEARANCE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P1, &FOREST).is_some());
    let s = advance_until(&s, |s| s.turn.step == Step::End && s.priority.is_some());
    let s = settle(&s);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

/// Thraben Heretic: {T}: exile target creature card from a graveyard (any
/// graveyard), but not another kind of card.
#[test]
fn thraben_heretic_exiles_creature_cards_from_any_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[THRABEN_HERETIC])
        .graveyard(P1, &[GRIZZLY_BEARS, MURDER])
        .build();
    let h = s.find_on_battlefield(P0, &THRABEN_HERETIC).unwrap();
    let bears = s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap();
    let murder = s.find_in_graveyard(P1, &MURDER).unwrap();
    let i = ability_index(&s, h, "Exile target creature card");
    assert!(
        activate(
            &s,
            P0,
            h,
            i,
            vec![Target::Object(murder)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = settle(
        &activate(
            &s,
            P0,
            h,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_none());
    assert!(s.object(h).unwrap().tapped);
}

/// Loyal Cathar: vigilance; when it dies, it returns transformed (an
/// Unhallowed Cathar that can't block) at the beginning of the next end
/// step, and stays dead the second time.
#[test]
fn loyal_cathar_returns_transformed() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[LOYAL_CATHAR_UNHALLOWED_CATHAR])
        .hand(P1, &[MURDER, MURDER])
        .mana(P1, ManaType::Black, 3)
        .battlefield(P1, &[SWAMP, SWAMP, SWAMP])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let c = s
        .find_on_battlefield(P0, &LOYAL_CATHAR_UNHALLOWED_CATHAR)
        .unwrap();
    assert!(s.has_keyword(c, Keyword::Vigilance));
    let s = murder(&s, P1, c);
    assert!(
        s.find_on_battlefield(P0, &LOYAL_CATHAR_UNHALLOWED_CATHAR)
            .is_none()
    );
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = settle(&s);
    let c = s
        .find_on_battlefield(P0, &LOYAL_CATHAR_UNHALLOWED_CATHAR)
        .unwrap();
    assert_eq!(face_name(&s, c), "Unhallowed Cathar");
    assert_eq!(stats(&s, c), (Some(2), Some(1)));
    assert!(s.characteristics(c).unwrap().has_subtype("Zombie"));
    // Dies again: nothing brings it back.
    let swamps = s.find_all_on_battlefield(P1, &SWAMP);
    let s = settle(&cast(
        &s,
        P1,
        &MURDER,
        vec![Target::Object(c)],
        Payment::tap(&swamps),
    ));
    assert!(
        s.find_on_battlefield(P0, &LOYAL_CATHAR_UNHALLOWED_CATHAR)
            .is_none()
    );
    assert!(s.stack.is_empty());
}

fn creatures(s: &GameState, p: PlayerId) -> usize {
    s.battlefield
        .iter()
        .filter(|id| s.object(**id).is_some_and(|o| o.controller == p) && s.is_creature(**id))
        .count()
}

/// Casts `card` from P0's hand (no targets) with `life` life and resolves it.
fn cast_at_life(card: OracleId, life: i32, setup: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .life(P0, life)
        .battlefield(P0, setup)
        .hand(P0, std::slice::from_ref(&card))
        .mana(P0, ManaType::White, 2)
        .build();
    let c = s.find_in_hand(P0, &card).unwrap();
    resolve_top(&cast_from(&s, P0, c, vec![], Payment::from_pool()).unwrap())
}

/// Break of Day: +1/+1 to your creatures; at 5 or less life they also gain
/// indestructible.
#[test]
fn break_of_day_fateful_hour() {
    let s = cast_at_life(BREAK_OF_DAY, 6, &[GRIZZLY_BEARS]);
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(s.power(bears), Some(3));
    assert!(!s.has_keyword(bears, Keyword::Indestructible), "6 life");
    let s = cast_at_life(BREAK_OF_DAY, 5, &[GRIZZLY_BEARS]);
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(s.power(bears), Some(3));
    assert!(s.has_keyword(bears, Keyword::Indestructible), "5 life");
}

/// Gather the Townsfolk: two Humans, or five at 5 or less life.
#[test]
fn gather_the_townsfolk_fateful_hour() {
    assert_eq!(
        creatures(&cast_at_life(GATHER_THE_TOWNSFOLK, 6, &[]), P0),
        2
    );
    assert_eq!(
        creatures(&cast_at_life(GATHER_THE_TOWNSFOLK, 5, &[]), P0),
        5
    );
}

/// Gavony Ironwright: other creatures you control get +1/+4 at 5 or less
/// life, not itself.
#[test]
fn gavony_ironwright_fateful_hour() {
    for (life, bonus) in [(6, 0), (5, 1)] {
        let s = Scenario::new()
            .life(P0, life)
            .battlefield(P0, &[GAVONY_IRONWRIGHT, GRIZZLY_BEARS])
            .build();
        let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
        let me = s.find_on_battlefield(P0, &GAVONY_IRONWRIGHT).unwrap();
        assert_eq!(s.power(bears), Some(2 + bonus));
        assert_eq!(s.toughness(bears), Some(2 + 4 * bonus));
        assert_eq!(s.power(me), Some(1));
    }
}

/// Thraben Doomsayer: {T} makes a Human; at 5 or less life other creatures
/// you control get +2/+2.
#[test]
fn thraben_doomsayer_token_and_fateful_hour() {
    for (life, bonus) in [(6, 0), (5, 2)] {
        let s = Scenario::new()
            .life(P0, life)
            .battlefield(P0, &[THRABEN_DOOMSAYER])
            .build();
        let me = s.find_on_battlefield(P0, &THRABEN_DOOMSAYER).unwrap();
        let i = ability_index(&s, me, "Create a 1/1");
        let s = resolve_top(&activate(&s, P0, me, i, vec![], Payment::default()).unwrap());
        assert_eq!(creatures(&s, P0), 2);
        let human = *s
            .battlefield
            .iter()
            .find(|id| **id != me && s.is_creature(**id))
            .unwrap();
        assert_eq!(s.power(human), Some(1 + bonus));
        assert_eq!(s.power(me), Some(2));
    }
}

/// Faith's Shield: the target gains protection from the chosen color; at 5
/// or less life, instead you and each permanent you control do, and the
/// color still holds after the spell has resolved.
#[test]
fn faiths_shield_fateful_hour() {
    let red = Color::ALL.iter().position(|c| *c == Color::Red).unwrap();
    for (life, fateful) in [(6, false), (5, true)] {
        let s = Scenario::new()
            .life(P0, life)
            .battlefield(P0, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
            .hand(P0, &[FAITHS_SHIELD, LIGHTNING_BOLT])
            .mana(P0, ManaType::White, 1)
            .mana(P0, ManaType::Red, 1)
            .build();
        let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
        let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
        let shield = s.find_in_hand(P0, &FAITHS_SHIELD).unwrap();
        let s = resolve_top(
            &cast_from(
                &s,
                P0,
                shield,
                vec![Target::Object(bears)],
                Payment::from_pool(),
            )
            .unwrap(),
        );
        let s = option(&s, P0, red);
        let bolt = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
        let bolt_at = |t: Target| cast_from(&s, P0, bolt, vec![t], Payment::from_pool()).is_ok();
        assert!(!bolt_at(Target::Object(bears)), "the target is protected");
        assert_eq!(bolt_at(Target::Object(lions)), !fateful, "{life} life");
        assert_eq!(bolt_at(Target::Player(P0)), !fateful, "{life} life");
    }
}
