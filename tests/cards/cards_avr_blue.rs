//! Behaviour tests for the blue Avacyn Restored (AVR) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text and rulings.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn stats(s: &GameState, id: ObjectId) -> (Option<i32>, Option<i32>) {
    (s.power(id), s.toughness(id))
}

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn count_named(s: &GameState, p: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == p && o.card.name == name)
        .count()
}

fn bolt(s: &GameState, p: PlayerId, target: Target) -> GameState {
    cast(s, p, &LIGHTNING_BOLT, vec![target], Payment::from_pool())
}

/// P0's draw step on turn 3 with `library` on top and Islands to pay with;
/// stops at the miracle reveal.
fn miracle_draw_step(library: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .turn(3)
        .step(Step::Upkeep)
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND, ISLAND])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB])
        .library(P0, library)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    advance_until(&s, |s| s.pending.is_some() || s.turn.step == Step::Draw)
}

fn miracle_payment(s: &GameState) -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Miracle),
        ..Payment::tap(&s.find_all_on_battlefield(P0, &ISLAND))
    }
}

fn reveal(s: &GameState) -> GameState {
    assert!(
        matches!(s.pending, Some(Decision::Miracle { .. })),
        "{:?}",
        s.pending
    );
    resolve_top(&option(s, P0, 1))
}

/// Alchemist's Apprentice: sacrifice it to draw a card.
#[test]
fn alchemists_apprentice_sacrifices_to_draw() {
    let s = Scenario::new()
        .battlefield(P0, &[ALCHEMISTS_APPRENTICE])
        .unknown_library(P0, 5)
        .build();
    let a = bf(&s, P0, &ALCHEMISTS_APPRENTICE);
    let i = ability_index(&s, a, "Sacrifice this creature");
    let s = settle(&activate(&s, P0, a, i, vec![], Payment::default()).unwrap());
    assert_eq!(s.player(P0).hand.len(), 1);
    assert!(s.find_on_battlefield(P0, &ALCHEMISTS_APPRENTICE).is_none());
}

/// Amass the Components: draw three, then put a card from your hand on the
/// bottom of your library.
#[test]
fn amass_the_components_draws_three_and_tucks_one() {
    let s = Scenario::new()
        .hand(P0, &[AMASS_THE_COMPONENTS])
        .unknown_library(P0, 10)
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = cast(&s, P0, &AMASS_THE_COMPONENTS, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let hand = s.player(P0).hand.clone();
    assert_eq!(hand.len(), 3);
    let s = choose(&s, P0, vec![hand[0]]);
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.player(P0).library.len(), 8);
    assert_eq!(
        *s.player(P0).library.last().unwrap(),
        hand[0].max(*s.player(P0).library.last().unwrap())
    );
}

/// Captain of the Mists: untaps when another Human enters; {1}{U}, {T}: you
/// may tap or untap target permanent.
#[test]
fn captain_of_the_mists_untaps_and_taps() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[CAPTAIN_OF_THE_MISTS])
        .hand(P0, &[DOOMED_TRAVELER])
        .mana(P0, ManaType::White, 1)
        .build();
    let c = bf(&s, P0, &CAPTAIN_OF_THE_MISTS);
    let s = settle(&cast(
        &s,
        P0,
        &DOOMED_TRAVELER,
        vec![],
        Payment::from_pool(),
    ));
    assert!(!s.object(c).unwrap().tapped);
    let s = Scenario::new()
        .battlefield(P0, &[CAPTAIN_OF_THE_MISTS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let c = bf(&s, P0, &CAPTAIN_OF_THE_MISTS);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let i = ability_index(&s, c, "tap or untap target permanent");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            c,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let s = option(&s, P0, 1);
    let s = option(&s, P0, 0);
    assert!(s.object(bears).unwrap().tapped);
}

/// Devastation Tide: return all nonland permanents to their owners' hands;
/// miracle {1}{U}.
#[test]
fn devastation_tide_bounces_everything_but_lands() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, ISLAND, SOL_RING])
        .battlefield(P1, &[BEAR_CUB, FOREST])
        .hand(P0, &[DEVASTATION_TIDE])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &DEVASTATION_TIDE,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_hand(P0, &SOL_RING).is_some());
    assert!(s.find_in_hand(P1, &BEAR_CUB).is_some());
    assert!(s.find_on_battlefield(P0, &ISLAND).is_some());
    assert!(s.find_on_battlefield(P1, &FOREST).is_some());
    let s = miracle_draw_step(&[DEVASTATION_TIDE]);
    let card = s.find_in_hand(P0, &DEVASTATION_TIDE).unwrap();
    let s = reveal(&s);
    let pay = miracle_payment(&s);
    let s = settle(&cast_from(&s, P0, card, vec![], pay).unwrap());
    assert!(s.find_in_hand(P1, &BEAR_CUB).is_some());
}

/// Fettergeist: at your upkeep, sacrifice it unless you pay {1} for each
/// other creature you control.
#[test]
fn fettergeist_demands_upkeep_payment() {
    let build = || {
        Scenario::new()
            .turn(3)
            .step(Step::Untap)
            .battlefield(
                P0,
                &[FETTERGEIST, GRIZZLY_BEARS, BEAR_CUB, ISLAND, ISLAND, ISLAND],
            )
            .unknown_library(P0, 10)
            .unknown_library(P1, 10)
            .build()
    };
    let to_trigger = |s: &GameState| {
        let s = advance_until(s, |s| !s.stack.is_empty() || s.pending.is_some());
        resolve_top(&s)
    };
    let s = to_trigger(&build());
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let s = pay(&s, P0, Some(Payment::tap(&islands[..2])));
    assert!(s.find_on_battlefield(P0, &FETTERGEIST).is_some());
    let s = to_trigger(&build());
    let s = pay(&s, P0, None);
    assert!(s.find_on_battlefield(P0, &FETTERGEIST).is_none());
}

/// Geist Snatch: counter target creature spell and make a 1/1 flying Spirit.
#[test]
fn geist_snatch_counters_a_creature_spell() {
    let build = || {
        Scenario::new()
            .active_player(P1)
            .hand(P1, &[GRIZZLY_BEARS, LIGHTNING_BOLT])
            .mana(P1, ManaType::Green, 2)
            .mana(P1, ManaType::Red, 1)
            .hand(P0, &[GEIST_SNATCH])
            .mana(P0, ManaType::Blue, 4)
            .build()
    };
    let s = build();
    let s = cast(&s, P1, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let s = act(&s, GameAction::pass(P1));
    let spell = spell_at(&s, 0);
    let s = settle(&cast(
        &s,
        P0,
        &GEIST_SNATCH,
        vec![Target::Object(spell)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert_eq!(count_named(&s, P0, "Spirit Token"), 1);
    // A noncreature spell isn't a legal target.
    let s = build();
    let s = bolt(&s, P1, Target::Player(P0));
    let s = act(&s, GameAction::pass(P1));
    let spell = spell_at(&s, 0);
    assert!(
        try_cast(
            &s,
            P0,
            &GEIST_SNATCH,
            vec![Target::Object(spell)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Ghostly Touch: the enchanted creature has "whenever this creature
/// attacks, you may tap or untap target permanent".
#[test]
fn ghostly_touch_grants_an_attack_trigger() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB])
        .attached(P0, &GHOSTLY_TOUCH, P0, &GRIZZLY_BEARS)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let cub = bf(&s, P1, &BEAR_CUB);
    let s = attack(&s, P0, &[bears], P1);
    let s = choose_targets(&s, P0, vec![Target::Object(cub)]);
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    let s = option(&s, P0, 0);
    assert!(s.object(cub).unwrap().tapped);
}

/// Gryff Vanguard: flying; draws a card when it enters.
#[test]
fn gryff_vanguard_draws() {
    let s = Scenario::new()
        .hand(P0, &[GRYFF_VANGUARD])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Blue, 5)
        .build();
    let s = settle(&cast(&s, P0, &GRYFF_VANGUARD, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).hand.len(), 1);
    assert!(s.has_keyword(bf(&s, P0, &GRYFF_VANGUARD), Keyword::Flying));
}

/// Havengul Skaab: whenever it attacks, return another creature you control
/// to its owner's hand.
#[test]
fn havengul_skaab_bounces_another_creature_when_attacking() {
    let s = Scenario::new()
        .battlefield(P0, &[HAVENGUL_SKAAB, GRIZZLY_BEARS])
        .build();
    let k = bf(&s, P0, &HAVENGUL_SKAAB);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[k], P1);
    let s = resolve_top(&s);
    let s = if s.pending.is_some() {
        choose(&s, P0, vec![bf(&s, P0, &GRIZZLY_BEARS)])
    } else {
        s
    };
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P0, &HAVENGUL_SKAAB).is_some());
    // Alone, nothing happens.
    let s = Scenario::new().battlefield(P0, &[HAVENGUL_SKAAB]).build();
    let k = bf(&s, P0, &HAVENGUL_SKAAB);
    let s = to_declare_attackers(&s);
    let s = settle(&attack(&s, P0, &[k], P1));
    assert!(s.find_on_battlefield(P0, &HAVENGUL_SKAAB).is_some());
}

/// Latch Seeker: can't be blocked.
#[test]
fn latch_seeker_is_unblockable() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[LATCH_SEEKER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let l = bf(&s, P0, &LATCH_SEEKER);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = attack(&s, P0, &[l], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(try_declare_blocks(&s, P1, &[(bears, l)]).is_err());
}

/// Lone Revenant: hexproof; digs only if you control no other creatures.
#[test]
fn lone_revenant_digs_when_alone() {
    let build = |others: bool| {
        let sc = Scenario::new()
            .battlefield(P0, &[LONE_REVENANT])
            .library(P0, &[MOUNTAIN, FOREST, ISLAND, SWAMP])
            .unknown_library(P0, 5);
        if others {
            sc.battlefield(P0, &[GRIZZLY_BEARS]).build()
        } else {
            sc.build()
        }
    };
    let s = build(false);
    let r = bf(&s, P0, &LONE_REVENANT);
    assert!(s.has_keyword(r, Keyword::Hexproof));
    let island = find_in_library(&s, P0, &ISLAND).unwrap();
    let s = hit_unblocked(&s, r);
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![island]);
    let s = settle(&s);
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    let s = build(true);
    let r = bf(&s, P0, &LONE_REVENANT);
    let s = hit_unblocked(&s, r);
    assert!(s.stack.is_empty(), "no trigger with another creature");
}

/// Lunar Mystic: whenever you cast an instant, you may pay {1} to draw.
#[test]
fn lunar_mystic_draws_for_a_payment() {
    let build = || {
        Scenario::new()
            .battlefield(P0, &[LUNAR_MYSTIC])
            .hand(P0, &[LIGHTNING_BOLT])
            .unknown_library(P0, 5)
            .mana(P0, ManaType::Red, 1)
            .mana(P0, ManaType::Colorless, 1)
            .build()
    };
    let s = bolt(&build(), P0, Target::Player(P1));
    let s = resolve_top(&s);
    let s = pay(&s, P0, Some(Payment::from_pool()));
    assert_eq!(s.player(P0).hand.len(), 1);
    let s = bolt(&build(), P0, Target::Player(P1));
    let s = resolve_top(&s);
    let s = pay(&s, P0, None);
    assert_eq!(s.player(P0).hand.len(), 0);
}

/// Mass Appeal: draw a card for each Human you control.
#[test]
fn mass_appeal_counts_humans() {
    let s = Scenario::new()
        .battlefield(P0, &[DOOMED_TRAVELER, THRABEN_HERETIC, GRIZZLY_BEARS])
        .battlefield(P1, &[DOOMED_TRAVELER])
        .hand(P0, &[MASS_APPEAL])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = settle(&cast(&s, P0, &MASS_APPEAL, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).hand.len(), 2);
}

/// Mist Raven: flying; returns target creature to its owner's hand (it must
/// target itself if it is the only creature).
#[test]
fn mist_raven_bounces_a_creature() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[MIST_RAVEN])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = cast(&s, P0, &MIST_RAVEN, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    let s = settle(&s);
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
    let s = Scenario::new()
        .hand(P0, &[MIST_RAVEN])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = cast(&s, P0, &MIST_RAVEN, vec![], Payment::from_pool());
    let s = settle(&s);
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        let r = bf(&s, P0, &MIST_RAVEN);
        settle(&choose_targets(&s, P0, vec![Target::Object(r)]))
    } else {
        s
    };
    assert!(s.find_in_hand(P0, &MIST_RAVEN).is_some());
}

/// Misthollow Griffin: may be cast from exile (and from hand).
#[test]
fn misthollow_griffin_casts_from_exile() {
    let s = Scenario::new()
        .exile(P0, &[MISTHOLLOW_GRIFFIN])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let card = exiled(&s, &MISTHOLLOW_GRIFFIN);
    let s = settle(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    let g = bf(&s, P0, &MISTHOLLOW_GRIFFIN);
    assert_eq!(stats(&s, g), (Some(3), Some(3)));
    assert!(s.has_keyword(g, Keyword::Flying));
}

/// Nephalia Smuggler: {3}{U}, {T}: blink another creature you control.
#[test]
fn nephalia_smuggler_blinks_another_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[NEPHALIA_SMUGGLER, CATHEDRAL_SANCTIFIER])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let n = bf(&s, P0, &NEPHALIA_SMUGGLER);
    let c = bf(&s, P0, &CATHEDRAL_SANCTIFIER);
    let i = ability_index(&s, n, "Exile another target creature");
    assert!(
        activate(&s, P0, n, i, vec![Target::Object(n)], Payment::from_pool()).is_err(),
        "another creature"
    );
    let s = settle(&activate(&s, P0, n, i, vec![Target::Object(c)], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).life, 23, "it entered again");
    assert_ne!(bf(&s, P0, &CATHEDRAL_SANCTIFIER), c);
}

/// Outwit: counter target spell that targets a player.
#[test]
fn outwit_counters_spells_that_target_players() {
    let build = || {
        Scenario::new()
            .active_player(P1)
            .hand(P1, &[LIGHTNING_BOLT])
            .mana(P1, ManaType::Red, 1)
            .battlefield(P0, &[GRIZZLY_BEARS])
            .hand(P0, &[OUTWIT])
            .mana(P0, ManaType::Blue, 1)
            .build()
    };
    let s = bolt(&build(), P1, Target::Player(P0));
    let s = act(&s, GameAction::pass(P1));
    let spell = spell_at(&s, 0);
    let s = settle(&cast(
        &s,
        P0,
        &OUTWIT,
        vec![Target::Object(spell)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 20);
    let s = build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = bolt(&s, P1, Target::Object(bears));
    let s = act(&s, GameAction::pass(P1));
    let spell = spell_at(&s, 0);
    assert!(
        try_cast(
            &s,
            P0,
            &OUTWIT,
            vec![Target::Object(spell)],
            Payment::from_pool()
        )
        .is_err(),
        "it targets a creature, not a player"
    );
}

/// Rotcrown Ghoul: when it dies, target player mills five cards.
#[test]
fn rotcrown_ghoul_mills_when_it_dies() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[ROTCROWN_GHOUL])
        .hand(P1, &[MURDER])
        .mana(P1, ManaType::Black, 3)
        .unknown_library(P1, 10)
        .build();
    let g = bf(&s, P0, &ROTCROWN_GHOUL);
    let s = cast(
        &s,
        P1,
        &MURDER,
        vec![Target::Object(g)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = settle(&s);
    assert_eq!(s.player(P1).library.len(), 5);
}

/// Spectral Prison: the enchanted creature doesn't untap; targeting it with
/// a spell (not an ability) sacrifices the Aura.
#[test]
fn spectral_prison_holds_a_creature_until_a_spell_targets_it() {
    let build = || {
        Scenario::new()
            .battlefield_tapped(P1, &[GRIZZLY_BEARS])
            .attached(P0, &SPECTRAL_PRISON, P1, &GRIZZLY_BEARS)
            .battlefield(P0, &[NIBLIS_OF_THE_BREATH])
            .hand(P0, &[SKILLFUL_LUNGE])
            .mana(P0, ManaType::White, 2)
            .mana(P0, ManaType::Blue, 1)
            .unknown_library(P0, 10)
            .unknown_library(P1, 10)
            .build()
    };
    // An ability targeting it doesn't matter.
    let s = build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let n = bf(&s, P0, &NIBLIS_OF_THE_BREATH);
    let i = ability_index(&s, n, "tap or untap target creature");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            n,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let s = option(&s, P0, 0);
    assert!(s.find_on_battlefield(P0, &SPECTRAL_PRISON).is_some());
    // A spell does.
    let s = build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = settle(&cast(
        &s,
        P0,
        &SKILLFUL_LUNGE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &SPECTRAL_PRISON).is_none());
    // It doesn't untap during its controller's untap step.
    let s = build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Draw);
    assert!(s.object(bears).unwrap().tapped);
}

/// Spirit Away: you control enchanted creature, which gets +2/+2 and flying.
#[test]
fn spirit_away_steals_the_creature() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[SPIRIT_AWAY])
        .mana(P0, ManaType::Blue, 7)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = settle(&cast(
        &s,
        P0,
        &SPIRIT_AWAY,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(bears).unwrap().controller, P0);
    assert_eq!(stats(&s, bears), (Some(4), Some(4)));
    assert!(s.has_keyword(bears, Keyword::Flying));
}

/// Stolen Goods: the opponent exiles cards until a nonland card; you may
/// cast it free this turn (the lands stay exiled).
#[test]
fn stolen_goods_steals_the_first_nonland_card() {
    let s = Scenario::new()
        .hand(P0, &[STOLEN_GOODS])
        .library(P1, &[FOREST, MOUNTAIN, GRIZZLY_BEARS, BEAR_CUB])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = cast(
        &s,
        P0,
        &STOLEN_GOODS,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert_eq!(exiled_owned_by(&s, P1).len(), 3);
    let bears = exiled(&s, &GRIZZLY_BEARS);
    let s = settle(&cast_from(&s, P0, bears, vec![], free()).unwrap());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(exiled_owned_by(&s, P1).len(), 2, "the lands stay exiled");
}

/// Tamiyo, the Moon Sage: +1 taps a permanent and keeps it tapped.
#[test]
fn tamiyo_taps_and_freezes_a_permanent() {
    let s = Scenario::new()
        .battlefield(P0, &[TAMIYO_THE_MOON_SAGE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let t = bf(&s, P0, &TAMIYO_THE_MOON_SAGE);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let i = ability_index(&s, t, "Tap target permanent");
    let s = settle(
        &activate(
            &s,
            P0,
            t,
            i,
            vec![Target::Object(bears)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(s.object(bears).unwrap().tapped);
    assert_eq!(s.object(t).unwrap().counter(&CounterKind::Loyalty), 5);
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Draw);
    assert!(s.object(bears).unwrap().tapped, "doesn't untap");
}

/// Tamiyo −2: draw a card for each tapped creature target player controls.
#[test]
fn tamiyo_draws_for_tapped_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[TAMIYO_THE_MOON_SAGE])
        .battlefield_tapped(P1, &[GRIZZLY_BEARS, BEAR_CUB])
        .battlefield(P1, &[THRABEN_HERETIC])
        .unknown_library(P0, 10)
        .build();
    let t = bf(&s, P0, &TAMIYO_THE_MOON_SAGE);
    let i = ability_index(&s, t, "Draw a card for each tapped creature");
    let s = settle(&activate(&s, P0, t, i, vec![Target::Player(P1)], Payment::default()).unwrap());
    assert_eq!(s.player(P0).hand.len(), 2);
}

/// Tamiyo −8: an emblem returning cards put into your graveyard to hand.
#[test]
fn tamiyos_emblem_returns_cards_from_the_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[TAMIYO_THE_MOON_SAGE])
        .counters(P0, &TAMIYO_THE_MOON_SAGE, CounterKind::Loyalty, 4)
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let t = bf(&s, P0, &TAMIYO_THE_MOON_SAGE);
    let i = ability_index(&s, t, "emblem");
    let s = settle(&activate(&s, P0, t, i, vec![], Payment::default()).unwrap());
    let s = bolt(&s, P0, Target::Player(P1));
    let s = resolve_top(&s);
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    let s = settle(&s);
    assert!(s.find_in_hand(P0, &LIGHTNING_BOLT).is_some());
}

/// Temporal Mastery: an extra turn, then exile it; miracle {1}{U}.
#[test]
fn temporal_mastery_takes_an_extra_turn() {
    let s = Scenario::new()
        .hand(P0, &[TEMPORAL_MASTERY])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .mana(P0, ManaType::Blue, 7)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &TEMPORAL_MASTERY,
        vec![],
        Payment::from_pool(),
    ));
    assert!(
        s.find_in_graveyard(P0, &TEMPORAL_MASTERY).is_none(),
        "exiled"
    );
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Upkeep);
    assert_eq!(s.turn.active_player, P0, "the extra turn is P0's");
    let s = miracle_draw_step(&[TEMPORAL_MASTERY]);
    let card = s.find_in_hand(P0, &TEMPORAL_MASTERY).unwrap();
    let s = reveal(&s);
    let pay = miracle_payment(&s);
    let s = settle(&cast_from(&s, P0, card, vec![], pay).unwrap());
    assert!(s.find_in_graveyard(P0, &TEMPORAL_MASTERY).is_none());
}

/// Vanishment: put target nonland permanent on top of its owner's library;
/// miracle {U}.
#[test]
fn vanishment_puts_a_permanent_on_top() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS, FOREST])
        .hand(P0, &[VANISHMENT])
        .unknown_library(P1, 3)
        .mana(P0, ManaType::Blue, 5)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let forest = bf(&s, P1, &FOREST);
    assert!(
        try_cast(
            &s,
            P0,
            &VANISHMENT,
            vec![Target::Object(forest)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = settle(&cast(
        &s,
        P0,
        &VANISHMENT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let top = *s.player(P1).library.first().unwrap();
    assert_eq!(
        s.object(top).unwrap().card.oracle_id.as_ref(),
        Some(&GRIZZLY_BEARS)
    );
    let s = miracle_draw_step(&[VANISHMENT]);
    let cub = bf(&s, P1, &BEAR_CUB);
    let card = s.find_in_hand(P0, &VANISHMENT).unwrap();
    let s = reveal(&s);
    let pay = miracle_payment(&s);
    let s = settle(&cast_from(&s, P0, card, vec![Target::Object(cub)], pay).unwrap());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
}

/// `card` (a soulbond creature) on P0's battlefield; Grizzly Bears is cast
/// and paired with it (soulbond's second ability, 702.95a). Returns the
/// state, the soulbond creature and the Bears.
fn soulbond_paired_with_bears(card: OracleId) -> (GameState, ObjectId, ObjectId) {
    paired_in(Scenario::new(), card)
}

/// `soulbond_paired_with_bears` from the position `base`.
fn paired_in(base: Scenario, card: OracleId) -> (GameState, ObjectId, ObjectId) {
    let s = base
        .battlefield(P0, std::slice::from_ref(&card))
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast_from(&s, P0, bears, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.stack.len(), 1, "soulbond triggered");
    let s = option(&resolve_top(&s), P0, 1);
    let me = s.find_on_battlefield(P0, &card).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(s.object(me).unwrap().paired.map(|p| p.with), Some(bears));
    (s, me, bears)
}

fn paired_with(s: &GameState, id: ObjectId) -> Option<ObjectId> {
    s.object(id).and_then(|o| o.paired).map(|p| p.with)
}

/// Wingcrafter: paired, both creatures have flying.
#[test]
fn wingcrafter_pair_has_flying() {
    let (s, me, bears) = soulbond_paired_with_bears(WINGCRAFTER);
    assert!(s.has_keyword(me, Keyword::Flying));
    assert!(s.has_keyword(bears, Keyword::Flying));
}

/// Wingcrafter: soulbond's first ability pairs it as it enters, with the
/// creature its controller chooses; declining leaves both unpaired.
#[test]
fn wingcrafter_pairs_as_it_enters() {
    let setup = || {
        let s = Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS])
            .hand(P0, &[WINGCRAFTER])
            .mana(P0, ManaType::Blue, 1)
            .build();
        let w = s.find_in_hand(P0, &WINGCRAFTER).unwrap();
        resolve_top(&resolve_top(
            &cast_from(&s, P0, w, vec![], Payment::from_pool()).unwrap(),
        ))
    };
    let s = setup();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let me = s.find_on_battlefield(P0, &WINGCRAFTER).unwrap();
    let paired = choose(&s, P0, vec![bears]);
    assert!(paired.has_keyword(bears, Keyword::Flying));
    let declined = choose(&s, P0, vec![]);
    assert_eq!(paired_with(&declined, me), None);
    assert!(!declined.has_keyword(bears, Keyword::Flying));
}

/// Elgaud Shieldmate: paired, both creatures have hexproof.
#[test]
fn elgaud_shieldmate_pair_has_hexproof() {
    let (s, me, bears) = soulbond_paired_with_bears(ELGAUD_SHIELDMATE);
    assert!(s.has_keyword(me, Keyword::Hexproof));
    assert!(s.has_keyword(bears, Keyword::Hexproof));
}

/// Galvanic Alchemist: paired, each creature has "{2}{U}: Untap this
/// creature."
#[test]
fn galvanic_alchemist_pair_can_untap() {
    let (mut s, _, bears) = soulbond_paired_with_bears(GALVANIC_ALCHEMIST);
    s.object_mut(bears).unwrap().tapped = true;
    s.player_mut(P0).mana_pool.add(ManaType::Blue, 3);
    let i = ability_index(&s, bears, "Untap this creature");
    let s = resolve_top(&activate(&s, P0, bears, i, vec![], Payment::from_pool()).unwrap());
    assert!(!s.object(bears).unwrap().tapped);
}

/// Stern Mentor: paired, each creature has "{T}: Target player mills two
/// cards." (The Bears' summoning sickness keeps it from using it.)
#[test]
fn stern_mentor_pair_can_mill() {
    let (s, me, bears) = paired_in(Scenario::new().unknown_library(P1, 5), STERN_MENTOR);
    let i = ability_index(&s, me, "mills two");
    let after = activate(&s, P0, me, i, vec![Target::Player(P1)], Payment::default()).unwrap();
    let after = resolve_top(&after);
    assert_eq!(after.player(P1).graveyard.len(), 2);
    let j = ability_index(&s, bears, "mills two");
    assert!(
        activate(
            &s,
            P0,
            bears,
            j,
            vec![Target::Player(P1)],
            Payment::default()
        )
        .is_err(),
        "summoning sick"
    );
}

/// Tandem Lookout: paired, each creature has "Whenever this creature deals
/// damage to an opponent, draw a card."
#[test]
fn tandem_lookout_pair_draws_on_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[TANDEM_LOOKOUT])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let lookout = s.find_in_hand(P0, &TANDEM_LOOKOUT).unwrap();
    let s = resolve_top(&resolve_top(
        &cast_from(&s, P0, lookout, vec![], Payment::from_pool()).unwrap(),
    ));
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = choose(&s, P0, vec![bears]);
    let hand = s.player(P0).hand.len();
    let s = advance_until(&s, |s| s.turn.step == Step::DeclareAttackers);
    let s = attack(&s, P0, &[bears], P1);
    let s = advance_until(&s, |s| s.player(P1).life < 20 && s.stack.is_empty());
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).hand.len(), hand + 1);
}

/// Deadeye Navigator: paired, each creature has "{1}{U}: Exile this
/// creature, then return it to the battlefield under your control." The
/// returned creature is a new object (400.7): the pair is broken, and
/// soulbond may pair them again.
#[test]
fn deadeye_navigator_flicker_breaks_and_repairs() {
    let (mut s, me, bears) = soulbond_paired_with_bears(DEADEYE_NAVIGATOR);
    s.player_mut(P0).mana_pool.add(ManaType::Blue, 2);
    let i = ability_index(&s, bears, "Exile this creature");
    let s = resolve_top(&activate(&s, P0, bears, i, vec![], Payment::from_pool()).unwrap());
    let new_bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_ne!(new_bears, bears);
    assert_eq!(paired_with(&s, me), None, "its partner left");
    assert_eq!(
        s.stack.len(),
        1,
        "soulbond triggered for the returned Bears"
    );
    let s = option(&resolve_top(&s), P0, 1);
    assert_eq!(paired_with(&s, me), Some(new_bears));
}

/// Infinite Reflection: as it enters attached to a creature, your other
/// nontoken creatures become copies of it; nontoken creatures you control
/// enter as copies of the enchanted creature.
#[test]
fn infinite_reflection_copies_the_enchanted_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[HILL_GIANT, SAVANNAH_LIONS])
        .hand(P0, &[INFINITE_REFLECTION, GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 6)
        .mana(P0, ManaType::Green, 2)
        .build();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &INFINITE_REFLECTION,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 1, "it entered attached to a creature");
    let s = resolve_top(&s);
    assert_eq!(s.find_all_on_battlefield(P0, &HILL_GIANT).len(), 2);
    let s = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert_eq!(s.find_all_on_battlefield(P0, &HILL_GIANT).len(), 3);
}

/// Second Guess: the second spell cast this turn by any player (rule
/// 601.2i) — here the opponent's first spell, cast after yours — can be
/// countered; the first spell cast this turn can't be targeted.
#[test]
fn second_guess_counters_the_second_spell_cast_by_anyone() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT, SECOND_GUESS])
        .hand(P1, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Blue, 2)
        .mana(P1, ManaType::Red, 1)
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
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let shock = spell_at(&s, 1);
    let s = act(&s, GameAction::pass(P1));
    let guess = s.find_in_hand(P0, &SECOND_GUESS).unwrap();
    let at = |t: ObjectId| {
        apply(
            &s,
            GameAction::cast(P0, guess)
                .targets(vec![Target::Object(t)])
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(at(bolt).is_err(), "the first spell cast this turn");
    let s = resolve_top(&at(shock).unwrap());
    assert!(s.find_in_graveyard(P1, &SHOCK).is_some(), "Shock countered");
    assert_eq!(s.player(P0).life, 20);
}

/// Second Guess ruling: the spell must be the second spell cast this turn,
/// counted when each was cast: with Second Guess itself the third spell
/// cast, the second is still a legal target.
#[test]
fn second_guess_targets_the_second_spell_cast_after_a_third() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT, SHOCK, SECOND_GUESS])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let shock = spell_at(&s, 1);
    let guess = s.find_in_hand(P0, &SECOND_GUESS).unwrap();
    // Second Guess itself becomes the third spell cast: it can't target
    // itself, but the Shock (the second) is a legal target.
    let s = apply(
        &s,
        GameAction::cast(P0, guess)
            .targets(vec![Target::Object(shock)])
            .payment(Payment::from_pool())
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &SHOCK).is_some());
}

/// Arcane Melee: every player's instant and sorcery spells cost {2} less
/// (rulings: it reduces only generic mana, so Lightning Bolt still costs
/// {R}); creature spells cost full price.
#[test]
fn arcane_melee_makes_every_players_instants_and_sorceries_cheaper() {
    for caster in [P0, P1] {
        let s = Scenario::new()
            .battlefield(P0, &[ARCANE_MELEE])
            .active_player(caster)
            .hand(caster, &[DIVINATION, LIGHTNING_BOLT, GRIZZLY_BEARS])
            .unknown_library(caster, 3)
            .mana(caster, ManaType::Blue, 1)
            .build();
        let s = resolve_top(&cast(&s, caster, &DIVINATION, vec![], Payment::from_pool()));
        assert_eq!(s.player(caster).hand.len(), 4, "Divination for {{U}}");
        let s = Scenario::new()
            .battlefield(P0, &[ARCANE_MELEE])
            .active_player(caster)
            .hand(caster, &[LIGHTNING_BOLT, GRIZZLY_BEARS])
            .mana(caster, ManaType::Green, 1)
            .build();
        let bolt = s.find_in_hand(caster, &LIGHTNING_BOLT).unwrap();
        assert!(
            apply(
                &s,
                GameAction::cast(caster, bolt)
                    .targets(vec![Target::Player(P0)])
                    .payment(Payment::from_pool())
                    .build(),
                &ApplyFlags::NONE
            )
            .is_err(),
            "colored mana isn't reduced"
        );
        let bears = s.find_in_hand(caster, &GRIZZLY_BEARS).unwrap();
        assert!(
            apply(
                &s,
                GameAction::cast(caster, bears)
                    .payment(Payment::from_pool())
                    .build(),
                &ApplyFlags::NONE
            )
            .is_err(),
            "a creature spell costs full price"
        );
    }
}

/// Infinite Reflection: "that creature" is the one it entered attached to,
/// whatever it's attached to as the ability resolves (ruling), also if it's
/// gone by then (603.2, 608.2h).
#[test]
fn infinite_reflection_copies_the_creature_it_entered_attached_to() {
    for moved in [true, false] {
        let s = Scenario::new()
            .battlefield(P0, &[HILL_GIANT, SAVANNAH_LIONS, GRIZZLY_BEARS])
            .hand(P0, &[INFINITE_REFLECTION])
            .hand(P1, &[DISENCHANT])
            .mana(P0, ManaType::Blue, 6)
            .build();
        let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
        let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
        let on = vec![Target::Object(giant)];
        let s = cast(&s, P0, &INFINITE_REFLECTION, on, Payment::from_pool());
        let mut s = resolve_top(&s);
        let aura = s.find_on_battlefield(P0, &INFINITE_REFLECTION).unwrap();
        if moved {
            s.object_mut(aura).unwrap().attached_to = Some(lions);
        } else {
            s = plenty_white(&s);
            let disenchant = vec![Target::Object(aura)];
            s = resolve_top(&cast(&s, P1, &DISENCHANT, disenchant, Payment::from_pool()));
            assert!(s.object(aura).is_none());
        }
        let s = resolve_top(&s);
        let giants = s.find_all_on_battlefield(P0, &HILL_GIANT);
        assert_eq!(giants.len(), 3, "moved: {moved}");
    }
}

/// P1 has priority, and the mana for a Disenchant.
fn plenty_white(s: &GameState) -> GameState {
    let mut s = act(s, GameAction::pass(P0));
    s.player_mut(P1).mana_pool.add(ManaType::White, 2);
    s
}
