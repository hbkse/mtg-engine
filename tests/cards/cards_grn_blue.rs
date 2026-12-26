//! Guilds of Ravnica (GRN): blue cards.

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

fn exiled(s: &GameState, name: &str) -> bool {
    s.exile
        .iter()
        .any(|id| s.object(*id).is_some_and(|o| o.card.name == name))
}

fn in_graveyard(s: &GameState, p: PlayerId, card: &OracleId) -> bool {
    s.find_in_graveyard(p, card).is_some()
}

/// A surveil is pending for `p`.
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

/// Jump-start payment: the pool plus discarding `discard`.
fn jump(discard: ObjectId) -> Payment {
    Payment {
        additional: vec![AdditionalCost::Discard(discard)],
        ..Payment::from_pool()
    }
}

/// Casts the jump-start card in P0's graveyard, discarding the Bears in hand; the card is
/// exiled as it leaves the stack.
fn jump_start(card: &OracleId, extra: Vec<Target>, mana: &[(ManaType, u32)]) -> GameState {
    let mut sc = Scenario::new()
        .graveyard(P0, std::slice::from_ref(card))
        .hand(P0, &[GRIZZLY_BEARS])
        .battlefield(P0, &[HILL_GIANT])
        .unknown_library(P0, 5);
    for (m, n) in mana {
        sc = sc.mana(P0, *m, *n);
    }
    let s = sc.build();
    let id = s.find_in_graveyard(P0, card).unwrap();
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    // The discard is required.
    assert!(cast_from(&s, P0, id, extra.clone(), Payment::from_pool()).is_err());
    let s = cast_from(&s, P0, id, extra, jump(bears)).unwrap();
    assert!(in_graveyard(&s, P0, &GRIZZLY_BEARS));
    settle(&s)
}

// ----- Chemister's Insight -----------------------------------------------------------------

/// Chemister's Insight: "Draw two cards. Jump-start."
#[test]
fn chemisters_insight_draws_two() {
    let s = Scenario::new()
        .hand(P0, &[CHEMISTERS_INSIGHT])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CHEMISTERS_INSIGHT,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), 2);
    assert!(in_graveyard(&s, P0, &CHEMISTERS_INSIGHT));
}

#[test]
fn chemisters_insight_jump_start_draws_two_and_exiles() {
    let s = jump_start(
        &CHEMISTERS_INSIGHT,
        vec![],
        &[(ManaType::Blue, 1), (ManaType::Colorless, 3)],
    );
    assert_eq!(s.player(P0).hand.len(), 2);
    assert!(exiled(&s, "Chemister's Insight"));
    assert!(!in_graveyard(&s, P0, &CHEMISTERS_INSIGHT));
}

// ----- Citywatch Sphinx --------------------------------------------------------------------

/// Citywatch Sphinx: "Flying. When this creature dies, surveil 2."
#[test]
fn citywatch_sphinx_surveils_two_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[CITYWATCH_SPHINX])
        .library(P0, &[GRIZZLY_BEARS, HILL_GIANT, SERRA_ANGEL])
        .hand(P1, &[COLLAR_THE_CULPRIT])
        .active_player(P1)
        .mana(P1, ManaType::White, 1)
        .mana(P1, ManaType::Colorless, 3)
        .build();
    let sphinx = bf(&s, P0, &CITYWATCH_SPHINX);
    assert!(s.has_keyword(sphinx, Keyword::Flying));
    let s = cast_from(
        &s,
        P1,
        s.find_in_hand(P1, &COLLAR_THE_CULPRIT).unwrap(),
        vec![Target::Object(sphinx)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = settle(&s);
    assert!(surveilling(&s, P0));
    let top = s.player(P0).library[0];
    let s = choose(&s, P0, vec![top]);
    assert!(in_graveyard(&s, P0, &GRIZZLY_BEARS));
    assert_eq!(s.player(P0).library.len(), 2);
}

// ----- Dazzling Lights ---------------------------------------------------------------------

/// Dazzling Lights: "Target creature gets -3/-0 until end of turn. Surveil 2."
#[test]
fn dazzling_lights_shrinks_power_then_surveils() {
    let s = Scenario::new()
        .hand(P0, &[DAZZLING_LIGHTS])
        .battlefield(P1, &[HILL_GIANT])
        .library(P0, &[GRIZZLY_BEARS, SERRA_ANGEL, HILL_GIANT])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = resolve_top(&cast(
        &s,
        P0,
        &DAZZLING_LIGHTS,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert_eq!(pt(&s, giant), (0, 3));
    assert!(surveilling(&s, P0));
    let s = keep_all(&s);
    assert_eq!(s.player(P0).library.len(), 3);
}

/// Ruling: if the target becomes illegal the spell doesn't resolve and you won't surveil.
#[test]
fn dazzling_lights_with_an_illegal_target_does_not_surveil() {
    let s = Scenario::new()
        .hand(P0, &[DAZZLING_LIGHTS, SHOCK])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .library(P0, &[HILL_GIANT, SERRA_ANGEL, HILL_GIANT])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = cast(
        &s,
        P0,
        &DAZZLING_LIGHTS,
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

// ----- Dimir Informant ---------------------------------------------------------------------

/// Dimir Informant: "When this creature enters, surveil 2."
#[test]
fn dimir_informant_surveils_two_on_entering() {
    let s = Scenario::new()
        .hand(P0, &[DIMIR_INFORMANT])
        .library(P0, &[GRIZZLY_BEARS, HILL_GIANT, SERRA_ANGEL])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &DIMIR_INFORMANT,
        vec![],
        Payment::from_pool(),
    ));
    assert!(surveilling(&s, P0));
    let top = s.player(P0).library[..2].to_vec();
    let s = choose(&s, P0, top);
    assert!(in_graveyard(&s, P0, &GRIZZLY_BEARS));
    assert!(in_graveyard(&s, P0, &HILL_GIANT));
    assert_eq!(s.player(P0).library.len(), 1);
}

// ----- Dream Eater -------------------------------------------------------------------------

fn dream_eater_position(library: usize) -> GameState {
    Scenario::new()
        .hand(P0, &[DREAM_EATER])
        .battlefield(P1, &[HILL_GIANT, PLAINS])
        .unknown_library(P0, library)
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Colorless, 4)
        .build()
}

/// Dream Eater: "Flash, flying. When this creature enters, surveil 4. When you do, you may return
/// target nonland permanent an opponent controls to its owner's hand."
#[test]
fn dream_eater_surveils_then_bounces_a_nonland_permanent() {
    let s = dream_eater_position(6);
    let giant = bf(&s, P1, &HILL_GIANT);
    let plains = bf(&s, P1, &PLAINS);
    let s = settle(&cast(&s, P0, &DREAM_EATER, vec![], Payment::from_pool()));
    assert!(surveilling(&s, P0));
    // The target is chosen only after the surveil.
    let s = keep_all(&s);
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    // A land isn't a legal target.
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(plains)],
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose_targets(&s, P0, vec![Target::Object(giant)]);
    let s = settle(&s);
    let s = if s.pending.is_some() {
        option(&s, P0, 1)
    } else {
        s
    };
    let s = settle(&s);
    assert!(s.find_in_hand(P1, &HILL_GIANT).is_some());
}

#[test]
fn dream_eater_may_decline_the_bounce() {
    let s = dream_eater_position(6);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = settle(&cast(&s, P0, &DREAM_EATER, vec![], Payment::from_pool()));
    let s = keep_all(&s);
    let s = choose_targets(&s, P0, vec![Target::Object(giant)]);
    let s = settle(&s);
    let s = if s.pending.is_some() {
        option(&s, P0, 0)
    } else {
        s
    };
    let s = settle(&s);
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
}

/// Ruling: the reflexive trigger happens even with fewer than four cards in the library.
#[test]
fn dream_eater_still_gets_its_reflexive_trigger_with_a_short_library() {
    let s = dream_eater_position(2);
    let s = settle(&cast(&s, P0, &DREAM_EATER, vec![], Payment::from_pool()));
    let s = keep_all(&s);
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
}

// ----- Drowned Secrets ---------------------------------------------------------------------

/// Drowned Secrets: "Whenever you cast a blue spell, target player mills two cards."
#[test]
fn drowned_secrets_mills_on_blue_spells_only() {
    let position = || {
        Scenario::new()
            .battlefield(P0, &[DROWNED_SECRETS])
            .hand(P0, &[RADICAL_IDEA, SWORN_COMPANIONS])
            .unknown_library(P0, 6)
            .unknown_library(P1, 6)
            .mana(P0, ManaType::Blue, 2)
            .mana(P0, ManaType::White, 1)
            .mana(P0, ManaType::Colorless, 2)
            .build()
    };
    let s = position();
    let s = cast(&s, P0, &RADICAL_IDEA, vec![], Payment::from_pool());
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    // The trigger resolves before the spell that caused it.
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).library.len(), 4);

    let s = position();
    let s = cast(&s, P0, &SWORN_COMPANIONS, vec![], Payment::from_pool());
    assert!(s.pending.is_none());
    assert_eq!(s.stack.len(), 1, "no trigger for a white spell");
}

#[test]
fn drowned_secrets_does_not_trigger_from_its_own_cast() {
    let s = Scenario::new()
        .hand(P0, &[DROWNED_SECRETS])
        .unknown_library(P1, 6)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = cast(&s, P0, &DROWNED_SECRETS, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1);
    assert!(s.pending.is_none());
}

// ----- Guild Summit ------------------------------------------------------------------------

/// Guild Summit: "When this enchantment enters, you may tap any number of untapped Gates you
/// control. Draw a card for each Gate tapped this way."
#[test]
fn guild_summit_draws_for_each_gate_tapped() {
    let s = Scenario::new()
        .hand(P0, &[GUILD_SUMMIT])
        .battlefield(P0, &[BOROS_GUILDGATE, DIMIR_GUILDGATE])
        .battlefield_tapped(P0, &[GOLGARI_GUILDGATE])
        .unknown_library(P0, 6)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let g1 = bf(&s, P0, &BOROS_GUILDGATE);
    let g2 = bf(&s, P0, &DIMIR_GUILDGATE);
    let s = settle(&cast(&s, P0, &GUILD_SUMMIT, vec![], Payment::from_pool()));
    let s = choose(&s, P0, vec![g1, g2]);
    let s = settle(&s);
    assert_eq!(s.player(P0).hand.len(), 2);
    assert!(s.object(g1).unwrap().tapped && s.object(g2).unwrap().tapped);
}

#[test]
fn guild_summit_may_tap_none() {
    let s = Scenario::new()
        .hand(P0, &[GUILD_SUMMIT])
        .battlefield(P0, &[BOROS_GUILDGATE])
        .unknown_library(P0, 6)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = settle(&cast(&s, P0, &GUILD_SUMMIT, vec![], Payment::from_pool()));
    let s = choose(&s, P0, vec![]);
    let s = settle(&s);
    assert_eq!(s.player(P0).hand.len(), 0);
}

/// Guild Summit: "Whenever a Gate you control enters, draw a card."
#[test]
fn guild_summit_draws_when_a_gate_enters_but_not_another_land() {
    let s = Scenario::new()
        .battlefield(P0, &[GUILD_SUMMIT])
        .hand(P0, &[BOROS_GUILDGATE, PLAINS])
        .unknown_library(P0, 6)
        .build();
    let with_plains = settle(&play_land(&s, P0, &PLAINS));
    assert_eq!(with_plains.player(P0).hand.len(), 1);
    let s = settle(&play_land(&s, P0, &BOROS_GUILDGATE));
    // The Gate left the hand (-1), the draw added a card (+1), the Plains is still there.
    assert_eq!(s.player(P0).hand.len(), 2);
}

// ----- Leapfrog ----------------------------------------------------------------------------

/// Leapfrog: "This creature has flying as long as you've cast an instant or sorcery spell this
/// turn."
#[test]
fn leapfrog_flies_after_you_cast_an_instant_or_sorcery() {
    let s = Scenario::new()
        .battlefield(P0, &[LEAPFROG])
        .hand(P0, &[RADICAL_IDEA, MUSE_DRAKE])
        .unknown_library(P0, 6)
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let frog = bf(&s, P0, &LEAPFROG);
    assert!(!s.has_keyword(frog, Keyword::Flying));
    // A creature spell doesn't count.
    let s = settle(&cast(&s, P0, &MUSE_DRAKE, vec![], Payment::from_pool()));
    assert!(!s.has_keyword(frog, Keyword::Flying));
    let s = cast(&s, P0, &RADICAL_IDEA, vec![], Payment::from_pool());
    assert!(s.has_keyword(frog, Keyword::Flying));
}

#[test]
fn leapfrog_ignores_the_opponents_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[LEAPFROG])
        .hand(P1, &[RADICAL_IDEA])
        .unknown_library(P1, 6)
        .active_player(P1)
        .mana(P1, ManaType::Blue, 1)
        .mana(P1, ManaType::Colorless, 1)
        .build();
    let card = s.find_in_hand(P1, &RADICAL_IDEA).unwrap();
    let s = cast_from(&s, P1, card, vec![], Payment::from_pool()).unwrap();
    assert!(!s.has_keyword(bf(&s, P0, &LEAPFROG), Keyword::Flying));
}

// ----- Maximize Altitude -------------------------------------------------------------------

/// Maximize Altitude: "Target creature gets +1/+1 and gains flying until end of turn. Jump-start."
#[test]
fn maximize_altitude_pumps_and_grants_flying() {
    let s = Scenario::new()
        .hand(P0, &[MAXIMIZE_ALTITUDE])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &MAXIMIZE_ALTITUDE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(pt(&s, bears), (3, 3));
    assert!(s.has_keyword(bears, Keyword::Flying));
}

#[test]
fn maximize_altitude_jump_start_exiles_afterwards() {
    let s = Scenario::new()
        .graveyard(P0, &[MAXIMIZE_ALTITUDE])
        .hand(P0, &[GRIZZLY_BEARS])
        .battlefield(P0, &[HILL_GIANT])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let card = s.find_in_graveyard(P0, &MAXIMIZE_ALTITUDE).unwrap();
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let giant = bf(&s, P0, &HILL_GIANT);
    let s =
        resolve_top(&cast_from(&s, P0, card, vec![Target::Object(giant)], jump(bears)).unwrap());
    assert_eq!(pt(&s, giant), (4, 4));
    assert!(exiled(&s, "Maximize Altitude"));
}

// ----- Mission Briefing --------------------------------------------------------------------

/// Mission Briefing: "Surveil 2, then choose an instant or sorcery card in your graveyard. You may
/// cast it this turn. If that spell would be put into your graveyard, exile it instead."
#[test]
fn mission_briefing_lets_you_cast_a_graveyard_spell_and_exiles_it() {
    let s = Scenario::new()
        .hand(P0, &[MISSION_BRIEFING])
        .graveyard(P0, &[SHOCK])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .library(P0, &[HILL_GIANT, SERRA_ANGEL, HILL_GIANT])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = settle(&cast(
        &s,
        P0,
        &MISSION_BRIEFING,
        vec![],
        Payment::from_pool(),
    ));
    let s = keep_all(&s);
    // The Briefing itself is on the stack, not in the graveyard; the Shock is the only choice
    // (it may be chosen automatically).
    let s = if s.pending.is_some() {
        let shock = s.find_in_graveyard(P0, &SHOCK).unwrap();
        choose(&s, P0, vec![shock])
    } else {
        s
    };
    let s = settle(&s);
    let shock = s
        .find_in_graveyard(P0, &SHOCK)
        .expect("still castable from there");
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            shock,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(!in_graveyard(&s, P0, &SHOCK));
    assert!(exiled(&s, "Shock"));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
}

/// Ruling: the card chosen may be one you just surveilled into your graveyard.
#[test]
fn mission_briefing_can_choose_a_card_just_surveilled() {
    let s = Scenario::new()
        .hand(P0, &[MISSION_BRIEFING])
        .library(P0, &[SHOCK, HILL_GIANT, SERRA_ANGEL])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &MISSION_BRIEFING,
        vec![],
        Payment::from_pool(),
    ));
    let top = s.player(P0).library[0];
    let s = choose(&s, P0, vec![top]);
    let s = if s.pending.is_some() {
        let shock = s.find_in_graveyard(P0, &SHOCK).unwrap();
        choose(&s, P0, vec![shock])
    } else {
        s
    };
    let s = settle(&s);
    let shock = s.find_in_graveyard(P0, &SHOCK).unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            shock,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 18);
    assert!(exiled(&s, "Shock"));
}

// ----- Murmuring Mystic --------------------------------------------------------------------

/// Murmuring Mystic: "Whenever you cast an instant or sorcery spell, create a 1/1 blue Bird
/// Illusion creature token with flying."
#[test]
fn murmuring_mystic_makes_a_bird_for_each_instant_or_sorcery() {
    let s = Scenario::new()
        .battlefield(P0, &[MURMURING_MYSTIC])
        .hand(P0, &[RADICAL_IDEA, MUSE_DRAKE])
        .unknown_library(P0, 6)
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    // A creature spell makes nothing.
    let s = settle(&cast(&s, P0, &MUSE_DRAKE, vec![], Payment::from_pool()));
    assert!(named(&s, P0, "Bird Illusion Token").is_empty());
    // The token arrives before the spell resolves.
    let s = cast(&s, P0, &RADICAL_IDEA, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let birds = named(&s, P0, "Bird Illusion Token");
    assert_eq!(birds.len(), 1);
    assert_eq!(pt(&s, birds[0]), (1, 1));
    assert!(s.has_keyword(birds[0], Keyword::Flying));
}

// ----- Muse Drake --------------------------------------------------------------------------

/// Muse Drake: "Flying. When this creature enters, draw a card."
#[test]
fn muse_drake_draws_a_card() {
    let s = Scenario::new()
        .hand(P0, &[MUSE_DRAKE])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = settle(&cast(&s, P0, &MUSE_DRAKE, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).hand.len(), 1);
    assert!(s.has_keyword(bf(&s, P0, &MUSE_DRAKE), Keyword::Flying));
}

// ----- Nightveil Sprite --------------------------------------------------------------------

/// Nightveil Sprite: "Flying. Whenever this creature attacks, surveil 1."
#[test]
fn nightveil_sprite_surveils_when_it_attacks() {
    let s = Scenario::new()
        .battlefield(P0, &[NIGHTVEIL_SPRITE])
        .library(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .step(Step::DeclareAttackers)
        .build();
    let sprite = bf(&s, P0, &NIGHTVEIL_SPRITE);
    let s = settle(&attack(&s, P0, &[sprite], P1));
    assert!(surveilling(&s, P0));
    let top = s.player(P0).library[0];
    let s = choose(&s, P0, vec![top]);
    assert!(in_graveyard(&s, P0, &GRIZZLY_BEARS));
}

// ----- Omnispell Adept ---------------------------------------------------------------------

/// Omnispell Adept: "{2}{U}, {T}: You may cast an instant or sorcery spell from your hand without
/// paying its mana cost."
fn omnispell_position(active: PlayerId) -> GameState {
    Scenario::new()
        .battlefield(P0, &[OMNISPELL_ADEPT])
        .hand(P0, &[SHOCK, SWORN_COMPANIONS, GRIZZLY_BEARS])
        .active_player(active)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build()
}

fn omnispell_activate(s: &GameState) -> GameState {
    let adept = bf(s, P0, &OMNISPELL_ADEPT);
    let i = ability_index(s, adept, "without paying");
    resolve_top(&activate(s, P0, adept, i, vec![], Payment::from_pool()).unwrap())
}

/// Activates the Adept, which offers `card` among the instants and sorceries (the creature card in
/// hand isn't one of them).
fn omnispell_offers(s: &GameState, card: &OracleId) -> GameState {
    let s = omnispell_activate(s);
    let offered = castable_now(&s);
    assert_eq!(offered.len(), 2, "Shock and Sworn Companions only");
    assert!(offered.contains(&s.find_in_hand(P0, card).unwrap()));
    s
}

#[test]
fn omnispell_adept_casts_an_instant_from_hand_for_free() {
    let s = omnispell_offers(&omnispell_position(P0), &SHOCK);
    let shock = s.find_in_hand(P0, &SHOCK).unwrap();
    let s = cast_from(&s, P0, shock, vec![Target::Player(P1)], free()).unwrap();
    let s = settle(&s);
    assert_eq!(s.player(P1).life, 18);
    // Only the Adept's own cost was paid.
    assert_eq!(s.player(P0).mana_pool.total(), 0);
}

#[test]
fn omnispell_adept_may_decline() {
    let s = omnispell_offers(&omnispell_position(P0), &SHOCK);
    let s = option(&s, P0, 0);
    assert!(s.pending.is_none());
    assert!(s.find_in_hand(P0, &SHOCK).is_some());
    assert_eq!(s.player(P1).life, 20);
}

/// Ruling: you may cast a sorcery this way even if it's not your turn.
#[test]
fn omnispell_adept_casts_a_sorcery_on_the_opponents_turn() {
    let s = omnispell_position(P1);
    // P1 has priority first in their own turn.
    let s = act(&s, GameAction::pass(P1));
    let s = omnispell_offers(&s, &SWORN_COMPANIONS);
    let sworn = s.find_in_hand(P0, &SWORN_COMPANIONS).unwrap();
    let s = settle(&cast_from(&s, P0, sworn, vec![], free()).unwrap());
    assert_eq!(named(&s, P0, "Soldier Token").len(), 2);
}

/// Rule 716.3a: an Adventure is an instant or sorcery spell, though the card is a creature card.
#[test]
fn omnispell_adept_casts_an_adventure() {
    let s = Scenario::new()
        .hand(P0, &[BONECRUSHER_GIANT_STOMP])
        .add_to(&omnispell_position(P0));
    let giant = s.find_in_hand(P0, &BONECRUSHER_GIANT_STOMP).unwrap();
    let s = omnispell_activate(&s);
    assert!(castable_now(&s).contains(&giant));
    assert!(
        cast_from(&s, P0, giant, vec![], free()).is_err(),
        "a creature"
    );
    let s = cast_adventure(&s, P0, giant, vec![Target::Player(P1)], free()).unwrap();
    assert_eq!(settle(&s).player(P1).life, 18);
}

// ----- Passwall Adept ----------------------------------------------------------------------

/// Passwall Adept: "{2}{U}: Target creature can't be blocked this turn."
#[test]
fn passwall_adept_makes_a_creature_unblockable() {
    for (activate_it, can_block) in [(true, false), (false, true)] {
        let s = Scenario::new()
            .battlefield(P0, &[PASSWALL_ADEPT, HILL_GIANT])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .mana(P0, ManaType::Blue, 1)
            .mana(P0, ManaType::Colorless, 2)
            .build();
        let adept = bf(&s, P0, &PASSWALL_ADEPT);
        let giant = bf(&s, P0, &HILL_GIANT);
        let bears = bf(&s, P1, &GRIZZLY_BEARS);
        let s = if activate_it {
            let i = ability_index(&s, adept, "can't be blocked");
            resolve_top(
                &activate(
                    &s,
                    P0,
                    adept,
                    i,
                    vec![Target::Object(giant)],
                    Payment::from_pool(),
                )
                .unwrap(),
            )
        } else {
            s
        };
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
        });
        let s = attack(&s, P0, &[giant], P1);
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
        });
        let r = apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: bears,
                    attacker: giant,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        );
        assert_eq!(r.is_ok(), can_block, "activated: {activate_it}");
    }
}

// ----- Quasiduplicate ----------------------------------------------------------------------

/// Quasiduplicate: "Create a token that's a copy of target creature you control. Jump-start."
#[test]
fn quasiduplicate_copies_a_creature_you_control() {
    let s = Scenario::new()
        .hand(P0, &[QUASIDUPLICATE])
        .battlefield(P0, &[SERRA_ANGEL])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let angel = bf(&s, P0, &SERRA_ANGEL);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    // Only your own creatures.
    assert!(
        try_cast(
            &s,
            P0,
            &QUASIDUPLICATE,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &QUASIDUPLICATE,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    let angels = named(&s, P0, "Serra Angel");
    assert_eq!(angels.len(), 2);
    assert!(angels.iter().any(|id| s.object(*id).unwrap().card.is_token));
}

#[test]
fn quasiduplicate_jump_start_exiles_afterwards() {
    let s = Scenario::new()
        .graveyard(P0, &[QUASIDUPLICATE])
        .hand(P0, &[GRIZZLY_BEARS])
        .battlefield(P0, &[HILL_GIANT])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let card = s.find_in_graveyard(P0, &QUASIDUPLICATE).unwrap();
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let giant = bf(&s, P0, &HILL_GIANT);
    let s =
        resolve_top(&cast_from(&s, P0, card, vec![Target::Object(giant)], jump(bears)).unwrap());
    assert_eq!(named(&s, P0, "Hill Giant").len(), 2);
    assert!(exiled(&s, "Quasiduplicate"));
}

// ----- Radical Idea ------------------------------------------------------------------------

/// Radical Idea: "Draw a card. Jump-start."
#[test]
fn radical_idea_draws_a_card_and_jump_starts() {
    let s = jump_start(
        &RADICAL_IDEA,
        vec![],
        &[(ManaType::Blue, 1), (ManaType::Colorless, 1)],
    );
    assert_eq!(s.player(P0).hand.len(), 1);
    assert!(exiled(&s, "Radical Idea"));
}

// ----- Ral's Dispersal ---------------------------------------------------------------------

fn test_ral() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-ral"),
        "Ral, Caller of Storms",
        "{4}{U}{R}",
        &["Human"],
        1,
        1,
    )
}

fn dispersal_position(ral_in_library: bool) -> GameState {
    let sc = Scenario::new()
        .hand(P0, &[RALS_DISPERSAL])
        .battlefield(P1, &[HILL_GIANT])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Colorless, 3);
    if ral_in_library {
        sc.card_in_library(P0, test_ral()).build()
    } else {
        sc.build()
    }
}

/// Ral's Dispersal: "Return target creature to its owner's hand. You may search your library
/// and/or graveyard for a card named Ral, Caller of Storms, ..."
#[test]
fn rals_dispersal_bounces_and_may_find_ral() {
    let s = dispersal_position(true);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = cast(
        &s,
        P0,
        &RALS_DISPERSAL,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P1, &HILL_GIANT).is_some());
    // "You may search": yes; then the library only (option 0); then the card.
    let s = option(&s, P0, 1);
    let s = option(&s, P0, 0);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected the choice of the card, got {:?}", s.pending);
    };
    let s = choose(&s, P0, candidates);
    let in_hand = s.player(P0).hand.iter().any(|id| {
        s.object(*id)
            .is_some_and(|o| o.card.name == "Ral, Caller of Storms")
    });
    assert!(in_hand, "Ral is in hand");
}

/// Ruling: if the target creature becomes illegal, you don't search.
#[test]
fn rals_dispersal_with_an_illegal_target_does_not_search() {
    let s = Scenario::new()
        .hand(P0, &[RALS_DISPERSAL, SHOCK])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .card_in_library(P0, test_ral())
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Colorless, 3)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = cast(
        &s,
        P0,
        &RALS_DISPERSAL,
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
    assert!(s.pending.is_none());
    assert_eq!(s.player(P0).library.len(), 1, "Ral stays in the library");
}

// ----- Selective Snare ---------------------------------------------------------------------

/// Selective Snare: "Return X target creatures of the creature type of your choice to their
/// owner's hand."
#[test]
fn selective_snare_returns_x_creatures_of_the_chosen_type() {
    let s = Scenario::new()
        .hand(P0, &[SELECTIVE_SNARE])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB, HILL_GIANT])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let cub = bf(&s, P1, &BEAR_CUB);
    let giant = bf(&s, P1, &HILL_GIANT);
    let card = s.find_in_hand(P0, &SELECTIVE_SNARE).unwrap();
    let snare = |targets: Vec<ObjectId>, ty: Option<&str>| {
        apply(
            &s,
            GameAction::cast(P0, card)
                .targets(targets.into_iter().map(Target::Object).collect())
                .x(2)
                .payment(Payment {
                    additional: ty
                        .map(|t| AdditionalCost::CreatureType(t.to_string()))
                        .into_iter()
                        .collect(),
                    ..Payment::from_pool()
                })
                .build(),
            &ApplyFlags::NONE,
        )
    };
    // The type is chosen as the spell is cast; every target must be of that type.
    assert!(snare(vec![bears, cub], None).is_err(), "no type chosen");
    assert!(
        snare(vec![bears, giant], Some("Bear")).is_err(),
        "a Giant isn't a Bear"
    );
    assert!(
        snare(vec![bears], Some("Bear")).is_err(),
        "X targets exactly"
    );
    let s = settle(&snare(vec![bears, cub], Some("Bear")).unwrap());
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_hand(P1, &BEAR_CUB).is_some());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
}

// ----- Sinister Sabotage -------------------------------------------------------------------

/// Sinister Sabotage: "Counter target spell. Surveil 1."
#[test]
fn sinister_sabotage_counters_and_surveils() {
    let s = Scenario::new()
        .hand(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[SINISTER_SABOTAGE])
        .library(P0, &[HILL_GIANT, SERRA_ANGEL])
        .active_player(P1)
        .mana(P1, ManaType::Green, 2)
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = cast(&s, P1, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    // The active player passes first.
    let s = act(&s, GameAction::pass(P1));
    let bears_spell = spell_at(&s, 0);
    let s = cast(
        &s,
        P0,
        &SINISTER_SABOTAGE,
        vec![Target::Object(bears_spell)],
        Payment::from_pool(),
    );
    let s = settle(&s);
    assert!(surveilling(&s, P0));
    let s = keep_all(&s);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(in_graveyard(&s, P1, &GRIZZLY_BEARS));
}

// ----- Thoughtbound Phantasm ---------------------------------------------------------------

/// Thoughtbound Phantasm: "Defender. Whenever you surveil, put a +1/+1 counter on this creature.
/// As long as it has three or more +1/+1 counters on it, it can attack as though it didn't have
/// defender."
#[test]
fn thoughtbound_phantasm_grows_when_you_surveil() {
    let s = Scenario::new()
        .battlefield(P0, &[THOUGHTBOUND_PHANTASM])
        .hand(P0, &[UNEXPLAINED_DISAPPEARANCE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let phantasm = bf(&s, P0, &THOUGHTBOUND_PHANTASM);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = settle(&cast(
        &s,
        P0,
        &UNEXPLAINED_DISAPPEARANCE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let s = keep_all(&s);
    let s = settle(&s);
    // One counter, however many cards were looked at.
    assert_eq!(pt(&s, phantasm), (3, 3));
}

#[test]
fn thoughtbound_phantasm_attacks_with_three_counters_only() {
    for (counters, can_attack) in [(2u32, false), (3, true)] {
        let s = Scenario::new()
            .battlefield(P0, &[THOUGHTBOUND_PHANTASM])
            .counters(
                P0,
                &THOUGHTBOUND_PHANTASM,
                CounterKind::PlusOnePlusOne,
                counters,
            )
            .step(Step::DeclareAttackers)
            .build();
        let phantasm = bf(&s, P0, &THOUGHTBOUND_PHANTASM);
        let r = apply(
            &s,
            GameAction::declare_attackers(
                P0,
                vec![AttackDeclaration {
                    attacker: phantasm,
                    target: AttackTarget::Player(P1),
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        );
        assert_eq!(r.is_ok(), can_attack, "{counters} counters");
    }
}

// ----- Unexplained Disappearance -----------------------------------------------------------

/// Unexplained Disappearance: "Return target creature to its owner's hand. Surveil 1."
#[test]
fn unexplained_disappearance_bounces_then_surveils() {
    let s = Scenario::new()
        .hand(P0, &[UNEXPLAINED_DISAPPEARANCE])
        .battlefield(P1, &[HILL_GIANT])
        .library(P0, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = settle(&cast(
        &s,
        P0,
        &UNEXPLAINED_DISAPPEARANCE,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P1, &HILL_GIANT).is_some());
    assert!(surveilling(&s, P0));
}

// ----- Vedalken Mesmerist ------------------------------------------------------------------

/// Vedalken Mesmerist: "Whenever this creature attacks, target creature an opponent controls gets
/// -2/-0 until end of turn."
#[test]
fn vedalken_mesmerist_shrinks_an_opposing_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[VEDALKEN_MESMERIST, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .step(Step::DeclareAttackers)
        .build();
    let mesmerist = bf(&s, P0, &VEDALKEN_MESMERIST);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = attack(&s, P0, &[mesmerist], P1);
    // Your own creatures aren't legal targets.
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(bears)],
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose_targets(&s, P0, vec![Target::Object(giant)]);
    let s = settle(&s);
    assert_eq!(pt(&s, giant), (1, 3));
}

// ----- Watcher in the Mist -----------------------------------------------------------------

/// Watcher in the Mist: "Flying. When this creature enters, surveil 2."
#[test]
fn watcher_in_the_mist_surveils_two_on_entering() {
    let s = Scenario::new()
        .hand(P0, &[WATCHER_IN_THE_MIST])
        .library(P0, &[GRIZZLY_BEARS, HILL_GIANT, SERRA_ANGEL])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &WATCHER_IN_THE_MIST,
        vec![],
        Payment::from_pool(),
    ));
    assert!(surveilling(&s, P0));
    let s = keep_all(&s);
    assert_eq!(s.player(P0).library.len(), 3);
    assert!(s.has_keyword(bf(&s, P0, &WATCHER_IN_THE_MIST), Keyword::Flying));
}

/// Enhanced Surveillance: surveil 2 looks at four cards; exiling it
/// shuffles your graveyard into your library.
#[test]
fn enhanced_surveillance_looks_at_two_more_and_shuffles_the_graveyard_back() {
    let s = Scenario::new()
        .battlefield(P0, &[ENHANCED_SURVEILLANCE])
        .hand(P0, &[NOTION_RAIN])
        .library(
            P0,
            &[SWAMP, ISLAND, MOUNTAIN, FOREST, PLAINS, SWAMP, ISLAND],
        )
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = resolve_top(&cast(&s, P0, &NOTION_RAIN, vec![], Payment::from_pool()));
    let Some(Decision::EffectChoice {
        choice: EffectChoice::Surveil { looked },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected a surveil, got {:?}", s.pending);
    };
    assert_eq!(looked.len(), 4);
    // The fourth card looked at goes to the graveyard.
    let s = choose(&s, P0, vec![looked[3]]);
    assert_eq!(s.player(P0).graveyard.len(), 2, "Notion Rain and the card");
    let library = s.player(P0).library.len();
    let es = bf(&s, P0, &ENHANCED_SURVEILLANCE);
    let i = ability_index(&s, es, "Shuffle your graveyard");
    let s = resolve_top(&activate(&s, P0, es, i, vec![], Payment::default()).unwrap());
    assert!(s.player(P0).graveyard.is_empty());
    assert_eq!(s.player(P0).library.len(), library + 2);
    assert!(exiled(&s, "Enhanced Surveillance"));
}

/// Ruling: if the target spell can't be countered, Sinister Sabotage still
/// resolves and you surveil.
#[test]
fn sinister_sabotage_against_an_uncounterable_spell_still_surveils() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[SERRA_ANGEL])
        .hand(P1, &[COMBUST])
        .hand(P0, &[SINISTER_SABOTAGE])
        .library(P0, &[HILL_GIANT, GRIZZLY_BEARS])
        .mana(P1, ManaType::Red, 2)
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let angel = bf(&s, P0, &SERRA_ANGEL);
    let s = cast(
        &s,
        P1,
        &COMBUST,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    );
    let s = act(&s, GameAction::pass(P1));
    let combust = spell_at(&s, 0);
    let s = cast(
        &s,
        P0,
        &SINISTER_SABOTAGE,
        vec![Target::Object(combust)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert!(matches!(
        &s.pending,
        Some(Decision::EffectChoice {
            player: P0,
            choice: EffectChoice::Surveil { .. },
            ..
        })
    ));
    let s = settle(&keep_all(&s));
    assert!(
        s.find_on_battlefield(P0, &SERRA_ANGEL).is_none(),
        "not countered"
    );
}
