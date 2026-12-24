//! Behaviour tests for the colourless and land Dark Ascension (DKA) cards:
//! each test casts, activates, triggers or attacks with the card and checks
//! the result against its oracle text and rulings.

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

fn stats(s: &GameState, id: ObjectId) -> (Option<i32>, Option<i32>) {
    (s.power(id), s.toughness(id))
}

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn murder(s: &GameState, caster: PlayerId, target: ObjectId) -> GameState {
    settle(&cast(
        s,
        caster,
        &MURDER,
        vec![Target::Object(target)],
        Payment::from_pool(),
    ))
}

/// Altar of the Lost: its mana can be spent only on spells with flashback
/// cast from a graveyard.
#[test]
fn altar_of_the_lost_pays_only_for_flashback_from_a_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[ALTAR_OF_THE_LOST])
        .graveyard(P0, &[ARTFUL_DODGE])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[CHANT_OF_THE_SKIFSANG])
        .build();
    let altar = bf(&s, P0, &ALTAR_OF_THE_LOST);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let chant = s.find_in_hand(P0, &CHANT_OF_THE_SKIFSANG).unwrap();
    assert!(
        cast_from(
            &s,
            P0,
            chant,
            vec![Target::Object(bears)],
            Payment {
                mana_sources: vec![ManaSource::new(altar, 1, None)],
                additional: vec![AdditionalCost::ManaCombination {
                    source: altar,
                    ability: 1,
                    mana: vec![ManaType::Blue, ManaType::Colorless],
                }],
                ..Payment::default()
            }
        )
        .is_err(),
        "not a flashback spell from a graveyard"
    );
    let dodge = s.find_in_graveyard(P0, &ARTFUL_DODGE).unwrap();
    let pay = Payment {
        mana_sources: vec![ManaSource::new(altar, 1, None)],
        additional: vec![AdditionalCost::ManaCombination {
            source: altar,
            ability: 1,
            mana: vec![ManaType::Blue, ManaType::Blue],
        }],
        alternative: Some(AlternativeCost::Flashback),
        ..Payment::default()
    };
    let r = cast_from(&s, P0, dodge, vec![Target::Object(bears)], pay);
    assert!(r.is_ok(), "{:?}", r.err());
}

/// Avacyn's Collar: +1/+0 and vigilance; a Spirit when a Human dies.
#[test]
fn avacyns_collar_makes_a_spirit_when_a_human_dies() {
    let build = |card: &OracleId| {
        Scenario::new()
            .active_player(P1)
            .battlefield(P0, std::slice::from_ref(card))
            .attached(P0, &AVACYNS_COLLAR, P0, card)
            .hand(P1, &[MURDER])
            .mana(P1, ManaType::Black, 3)
            .build()
    };
    let s = build(&THRABEN_HERETIC);
    let h = bf(&s, P0, &THRABEN_HERETIC);
    assert_eq!(stats(&s, h), (Some(3), Some(2)));
    assert!(s.has_keyword(h, Keyword::Vigilance));
    let s = murder(&s, P1, h);
    assert_eq!(
        s.permanents()
            .filter(|o| o.card.name == "Spirit Token")
            .count(),
        1
    );
    let s = build(&GRIZZLY_BEARS);
    let b = bf(&s, P0, &GRIZZLY_BEARS);
    let s = murder(&s, P1, b);
    assert_eq!(
        s.permanents()
            .filter(|o| o.card.name == "Spirit Token")
            .count(),
        0
    );
}

/// Chalice of Life: gain 1; transforms with 10 more than the starting life;
/// Chalice of Death makes a player lose 5.
#[test]
fn chalice_of_life_transforms_into_chalice_of_death() {
    let build = |life| {
        Scenario::new()
            .battlefield(P0, &[CHALICE_OF_LIFE_CHALICE_OF_DEATH])
            .life(P0, life)
            .build()
    };
    let s = build(28);
    let c = bf(&s, P0, &CHALICE_OF_LIFE_CHALICE_OF_DEATH);
    let i = ability_index(&s, c, "You gain 1 life");
    let s = settle(&activate(&s, P0, c, i, vec![], Payment::default()).unwrap());
    assert_eq!(s.player(P0).life, 29);
    assert_eq!(face_name(&s, c), "Chalice of Life");
    let s = build(29);
    let c = bf(&s, P0, &CHALICE_OF_LIFE_CHALICE_OF_DEATH);
    let s = settle(&activate(&s, P0, c, i, vec![], Payment::default()).unwrap());
    assert_eq!(s.player(P0).life, 30);
    assert_eq!(face_name(&s, c), "Chalice of Death");
    let j = ability_index(&s, c, "loses 5 life");
    let s = Scenario::new()
        .battlefield_transformed(P0, &[CHALICE_OF_LIFE_CHALICE_OF_DEATH])
        .build();
    let c = bf(&s, P0, &CHALICE_OF_LIFE_CHALICE_OF_DEATH);
    let s = settle(&activate(&s, P0, c, j, vec![Target::Player(P1)], Payment::default()).unwrap());
    assert_eq!(s.player(P1).life, 15);
}

/// Executioner's Hood and Heavy Mattock: equipped bonuses.
#[test]
fn hood_and_mattock_equip_bonuses() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, DOOMED_TRAVELER])
        .attached(P0, &EXECUTIONERS_HOOD, P0, &GRIZZLY_BEARS)
        .attached(P0, &HEAVY_MATTOCK, P0, &GRIZZLY_BEARS)
        .build();
    let b = bf(&s, P0, &GRIZZLY_BEARS);
    assert!(s.has_keyword(b, Keyword::Intimidate));
    assert_eq!(stats(&s, b), (Some(3), Some(3)), "+1/+1 on a non-Human");
    let s = Scenario::new()
        .battlefield(P0, &[DOOMED_TRAVELER])
        .attached(P0, &HEAVY_MATTOCK, P0, &DOOMED_TRAVELER)
        .build();
    let h = bf(&s, P0, &DOOMED_TRAVELER);
    assert_eq!(stats(&s, h), (Some(3), Some(3)), "+2/+2 on a Human");
}

/// Helvault: exile your creature or (for {7}) theirs; when it goes to a
/// graveyard, everything exiled with it returns under its owner's control.
#[test]
fn helvault_exiles_and_returns_cards() {
    let s = Scenario::new()
        .battlefield(P0, &[HELVAULT, GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P1, &[CRUSHING_VINES])
        .mana(P0, ManaType::Colorless, 8)
        .mana(P1, ManaType::Green, 3)
        .build();
    let h = bf(&s, P0, &HELVAULT);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let cub = bf(&s, P1, &BEAR_CUB);
    let i = ability_index(&s, h, "Exile target creature you control");
    let j = ability_index(&s, h, "Exile target creature you don't control");
    assert!(
        activate(
            &s,
            P0,
            h,
            i,
            vec![Target::Object(cub)],
            Payment::from_pool()
        )
        .is_err(),
        "not yours"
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
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    // Untap and exile theirs too.
    let mut s = s;
    s.object_mut(h).unwrap().tapped = false;
    let s = settle(
        &activate(
            &s,
            P0,
            h,
            j,
            vec![Target::Object(cub)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    // The opponent destroys Helvault with Crushing Vines (artifact mode).
    let s = act(&s, GameAction::pass(P0));
    let s = settle(&cast_mode(
        &s,
        P1,
        &CRUSHING_VINES,
        vec![Target::Object(h)],
        Payment::from_pool(),
        Some(1),
    ));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
}

/// Warden of the Wall: enters tapped; taps for {C}; a 2/3 flying Gargoyle
/// artifact creature during turns other than yours.
#[test]
fn warden_of_the_wall_is_a_creature_on_other_turns() {
    let s = Scenario::new()
        .battlefield(P0, &[WARDEN_OF_THE_WALL])
        .build();
    let w = bf(&s, P0, &WARDEN_OF_THE_WALL);
    assert_eq!(s.power(w), None, "not a creature on your turn");
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[WARDEN_OF_THE_WALL])
        .build();
    let w = bf(&s, P0, &WARDEN_OF_THE_WALL);
    assert_eq!(stats(&s, w), (Some(2), Some(3)));
    assert!(s.has_keyword(w, Keyword::Flying));
    assert!(s.characteristics(w).unwrap().has_subtype("Gargoyle"));
    let s = Scenario::new()
        .hand(P0, &[WARDEN_OF_THE_WALL])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &WARDEN_OF_THE_WALL,
        vec![],
        Payment::from_pool(),
    ));
    let w = bf(&s, P0, &WARDEN_OF_THE_WALL);
    assert!(s.object(w).unwrap().tapped, "enters tapped");
}

/// Wolfhunter's Quiver: equipped creature has two tap abilities.
#[test]
fn wolfhunters_quiver_grants_two_pingers() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, BEAR_CUB])
        .battlefield(P1, &[HINTERLAND_HERMIT_HINTERLAND_SCOURGE, GRIZZLY_BEARS])
        .attached(P0, &WOLFHUNTERS_QUIVER, P0, &GRIZZLY_BEARS)
        .attached(P0, &WOLFHUNTERS_QUIVER, P0, &BEAR_CUB)
        .build();
    let b = bf(&s, P0, &GRIZZLY_BEARS);
    let hermit = bf(&s, P1, &HINTERLAND_HERMIT_HINTERLAND_SCOURGE);
    let theirs = bf(&s, P1, &GRIZZLY_BEARS);
    let i = ability_index(&s, b, "deals 1 damage to any target");
    let j = ability_index(&s, b, "deals 3 damage to target Werewolf");
    assert!(
        activate(
            &s,
            P0,
            b,
            j,
            vec![Target::Object(theirs)],
            Payment::default()
        )
        .is_err(),
        "not a Werewolf"
    );
    let s2 = settle(&activate(&s, P0, b, i, vec![Target::Player(P1)], Payment::default()).unwrap());
    assert_eq!(s2.player(P1).life, 19);
    let s3 = settle(
        &activate(
            &s,
            P0,
            b,
            j,
            vec![Target::Object(hermit)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(
        s3.find_on_battlefield(P1, &HINTERLAND_HERMIT_HINTERLAND_SCOURGE)
            .is_none()
    );
}

/// Grim Backwoods: {2}{B}{G}, {T}, sacrifice a creature: draw a card.
#[test]
fn grim_backwoods_sacrifices_a_creature_to_draw() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIM_BACKWOODS, GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let l = bf(&s, P0, &GRIM_BACKWOODS);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, l, "Sacrifice a creature");
    let s = settle(
        &activate(
            &s,
            P0,
            l,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(bears)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert_eq!(s.player(P0).hand.len(), 1);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
}

/// Haunted Fengraf: sacrifice it to return a creature card at random.
#[test]
fn haunted_fengraf_returns_a_creature_card() {
    let s = Scenario::new()
        .battlefield(P0, &[HAUNTED_FENGRAF])
        .graveyard(P0, &[GRIZZLY_BEARS, MURDER])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let l = bf(&s, P0, &HAUNTED_FENGRAF);
    let i = ability_index(&s, l, "Return a creature card at random");
    let s = settle(&activate(&s, P0, l, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P0, &MURDER).is_some(), "not a creature");
    assert!(s.find_on_battlefield(P0, &HAUNTED_FENGRAF).is_none());
}

/// Vault of the Archangel: creatures you control gain deathtouch and
/// lifelink until end of turn.
#[test]
fn vault_of_the_archangel_grants_deathtouch_and_lifelink() {
    let s = Scenario::new()
        .battlefield(P0, &[VAULT_OF_THE_ARCHANGEL, GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let v = bf(&s, P0, &VAULT_OF_THE_ARCHANGEL);
    let b = bf(&s, P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, v, "deathtouch and lifelink");
    let s = settle(&activate(&s, P0, v, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.has_keyword(b, Keyword::Deathtouch) && s.has_keyword(b, Keyword::Lifelink));
    let _ = flashback();
}

/// Elbrus, the Binding Blade: +1/+0; when the equipped creature deals
/// combat damage to a player, Elbrus becomes unattached and transforms
/// into Withengar Unbound, a 13/13 flying, intimidate, trample Demon.
#[test]
fn elbrus_unattaches_and_transforms() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(
            P0,
            &ELBRUS_THE_BINDING_BLADE_WITHENGAR_UNBOUND,
            P0,
            &GRIZZLY_BEARS,
        )
        .unknown_library(P1, 5)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let elbrus = s
        .find_on_battlefield(P0, &ELBRUS_THE_BINDING_BLADE_WITHENGAR_UNBOUND)
        .unwrap();
    assert_eq!(s.power(bears), Some(3));
    let s = advance_until(&s, |s| s.turn.step == Step::DeclareAttackers);
    let s = attack(&s, P0, &[bears], P1);
    let s = advance_until(&s, |s| s.player(P1).life < 20 && s.stack.is_empty());
    assert_eq!(s.player(P1).life, 17);
    let o = s.object(elbrus).unwrap();
    assert_eq!(o.attached_to, None);
    assert_eq!(o.card.name, "Withengar Unbound");
    assert!(s.is_creature(elbrus));
    assert_eq!(s.power(elbrus), Some(13));
    assert!(s.has_keyword(elbrus, Keyword::Intimidate));
    assert_eq!(s.power(bears), Some(2));
}

/// Withengar Unbound: "Whenever a player loses the game" triggers (in a
/// two-player game the game is then over, so it never resolves).
#[test]
fn withengar_unbound_triggers_when_a_player_loses() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[ELBRUS_THE_BINDING_BLADE_WITHENGAR_UNBOUND])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .life(P1, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert!(s.is_finished());
    assert_eq!(s.pending_triggers.len(), 1, "it triggered");
}

// ----- Jar of Eyeballs -----

fn eyeball() -> CounterKind {
    CounterKind::Named("eyeball".into())
}

// Whenever a creature you control dies, two eyeball counters; an
// opponent's creature dying adds none.
#[test]
fn jar_of_eyeballs_counts_creatures_you_control_dying() {
    let board = || {
        pool_for(
            Scenario::new()
                .battlefield(P0, &[JAR_OF_EYEBALLS, BEAR_CUB])
                .battlefield(P1, &[GRIZZLY_BEARS])
                .hand(P0, &[LIGHTNING_BOLT]),
            P0,
            "{R}",
        )
        .build()
    };
    let s = board();
    let jar = s.find_on_battlefield(P0, &JAR_OF_EYEBALLS).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let bolt = |s: &GameState, at: ObjectId| {
        resolve_stack(&cast(
            s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Object(at)],
            Payment::from_pool(),
        ))
    };
    let mine = bolt(&s, cub);
    assert_eq!(mine.object(jar).unwrap().counter(&eyeball()), 2);
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let theirs = bolt(&s, bears);
    assert_eq!(theirs.object(jar).unwrap().counter(&eyeball()), 0);
}

// "{3}, {T}, Remove all eyeball counters": look at that many cards, put
// one into your hand and the rest on the bottom in any order.
#[test]
fn jar_of_eyeballs_looks_at_as_many_cards_as_counters_removed() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[JAR_OF_EYEBALLS])
            .counters(P0, &JAR_OF_EYEBALLS, eyeball(), 2)
            .library(P0, &[BEAR_CUB, FOREST, SWAMP]),
        P0,
        "{3}",
    )
    .build();
    let jar = s.find_on_battlefield(P0, &JAR_OF_EYEBALLS).unwrap();
    let s = activate(&s, P0, jar, 1, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.object(jar).unwrap().counter(&eyeball()), 0, "all removed");
    let s = resolve_top(&s);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = &s.pending
    else {
        panic!("{:?}", s.pending)
    };
    assert_eq!(candidates.len(), 2, "two counters, the top two cards");
    let swamp = find_in_library(&s, P0, &SWAMP).unwrap();
    let bear = find_in_library(&s, P0, &BEAR_CUB).unwrap();
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    assert!(!candidates.contains(&swamp));
    let s = choose(&s, P0, vec![bear]);
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    let s = resolve_stack(&s);
    assert_eq!(s.player(P0).library, vec![swamp, forest]);
}

// With no eyeball counters, it can still be activated: it looks at no
// cards.
#[test]
fn jar_of_eyeballs_with_no_counters_looks_at_nothing() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[JAR_OF_EYEBALLS])
            .library(P0, &[BEAR_CUB, FOREST]),
        P0,
        "{3}",
    )
    .build();
    let jar = s.find_on_battlefield(P0, &JAR_OF_EYEBALLS).unwrap();
    let s = resolve_stack(&activate(&s, P0, jar, 1, vec![], Payment::from_pool()).unwrap());
    assert!(s.pending.is_none());
    assert!(s.player(P0).hand.is_empty());
    assert_eq!(s.player(P0).library.len(), 2);
}

/// Grafdigger's Cage keeps the creature Rise from the Grave names in the
/// graveyard, and "that creature is a black Zombie" ends with that spell
/// (rule 611.2e): another spell returning it later doesn't make it one.
#[test]
fn a_creature_the_cage_kept_out_isnt_changed_when_it_enters_later() {
    let s = Scenario::new()
        .battlefield(P0, &[GRAFDIGGERS_CAGE])
        .hand(P0, &[RISE_FROM_THE_GRAVE, SHATTER, REANIMATE])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 6)
        .mana(P0, ManaType::Red, 2)
        .build();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = settle(&play(
        &s,
        P0,
        &RISE_FROM_THE_GRAVE,
        vec![Target::Object(bears)],
    ));
    assert_eq!(s.find_in_graveyard(P0, &GRIZZLY_BEARS), Some(bears));
    let cage = bf(&s, P0, &GRAFDIGGERS_CAGE);
    let s = settle(&play(&s, P0, &SHATTER, vec![Target::Object(cage)]));
    let s = settle(&play(&s, P0, &REANIMATE, vec![Target::Object(bears)]));
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let now = s.characteristics(bears).unwrap();
    assert_eq!(now.subtypes, ["Bear"]);
}
