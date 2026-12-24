//! Behaviour tests for the white Dissension (DIS) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Steeling Stance: "Forecast — {W}, Reveal this card from your hand:
/// Target creature gets +1/+1 until end of turn": only during its owner's
/// upkeep, once each turn; the card stays in hand.
#[test]
fn steeling_stance_forecasts_in_upkeep() {
    let s = Scenario::new()
        .hand(P0, &[STEELING_STANCE])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 2)
        .build();
    let card = s.find_in_hand(P0, &STEELING_STANCE).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let index = ability_index(&s, card, "Forecast");
    let targets = vec![Target::Object(bears)];
    assert!(activate(&s, P0, card, index, targets.clone(), Payment::from_pool()).is_err());
    let s = Scenario::new()
        .hand(P0, &[STEELING_STANCE])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 2)
        .step(Step::Upkeep)
        .build();
    let card = s.find_in_hand(P0, &STEELING_STANCE).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let targets = vec![Target::Object(bears)];
    let s =
        resolve_top(&activate(&s, P0, card, index, targets.clone(), Payment::from_pool()).unwrap());
    assert_eq!(s.power(bears), Some(3));
    assert!(s.player(P0).hand.contains(&card));
    assert!(activate(&s, P0, card, index, targets, Payment::from_pool()).is_err());
}

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on the battlefield"))
}

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    for _ in 0..40 {
        if s.stack.is_empty() || s.pending.is_some() {
            break;
        }
        s = resolve_top(&s);
    }
    s
}

/// Aurora Eidolon: "{W}, Sacrifice this creature: Prevent the next 3 damage
/// that would be dealt to any target this turn. Whenever you cast a
/// multicolored spell, you may return this card from your graveyard to your
/// hand."
#[test]
fn aurora_eidolon_prevents_three_and_comes_back_on_a_multicolored_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[AURORA_EIDOLON])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::White, 1)
        .mana(P1, ManaType::Red, 1)
        .build();
    let e = bf(&s, P0, &AURORA_EIDOLON);
    let i = ability_index(&s, e, "Prevent the next 3");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            e,
            i,
            vec![Target::Player(P0)],
            Payment {
                additional: vec![],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_top(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 20);

    let s = Scenario::new()
        .graveyard(P0, &[AURORA_EIDOLON])
        .hand(P0, &[BOROS_CHARM])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::White, 2)
        .build();
    let s = cast_mode(
        &s,
        P0,
        &BOROS_CHARM,
        vec![Target::Player(P1)],
        Payment::from_pool(),
        Some(0),
    );
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert!(s.find_in_hand(P0, &AURORA_EIDOLON).is_some());
}

/// Azorius Herald: "This creature can't be blocked. When this creature
/// enters, you gain 4 life. When this creature enters, sacrifice it unless
/// {U} was spent to cast it."
#[test]
fn azorius_herald_stays_only_with_blue_mana() {
    let s = Scenario::new()
        .hand(P0, &[AZORIUS_HERALD])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &AZORIUS_HERALD,
        vec![],
        Payment::from_pool(),
    )));
    assert!(s.find_on_battlefield(P0, &AZORIUS_HERALD).is_some());
    assert_eq!(s.player(P0).life, 24);

    let s = Scenario::new()
        .hand(P0, &[AZORIUS_HERALD])
        .mana(P0, ManaType::White, 3)
        .build();
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &AZORIUS_HERALD,
        vec![],
        Payment::from_pool(),
    )));
    assert!(s.find_on_battlefield(P0, &AZORIUS_HERALD).is_none());
    assert!(s.find_in_graveyard(P0, &AZORIUS_HERALD).is_some());
    assert_eq!(s.player(P0).life, 24, "the life is gained either way");
}

/// Azorius Herald can't be blocked.
#[test]
fn azorius_herald_cannot_be_blocked() {
    let s = Scenario::new()
        .battlefield(P0, &[AZORIUS_HERALD])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let herald = bf(&s, P0, &AZORIUS_HERALD);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[herald], P1);
    let s = to_declare_blockers(&s);
    assert!(try_declare_blocks(&s, P1, &[(bears, herald)]).is_err());
}

/// Beacon Hawk: "Flying. Whenever this creature deals combat damage to a
/// player, you may untap target creature. {W}: +0/+1 until end of turn."
#[test]
fn beacon_hawk_untaps_a_creature_and_pumps_toughness() {
    let s = Scenario::new()
        .battlefield(P0, &[BEACON_HAWK])
        .battlefield_tapped(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 1)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let hawk = bf(&s, P0, &BEACON_HAWK);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, hawk, "+0/+1");
    let s = resolve_top(&activate(&s, P0, hawk, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.toughness(hawk), Some(2));
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[hawk], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert!(!s.object(bears).unwrap().tapped);
}

/// Blessing of the Nephilim: "Enchanted creature gets +1/+1 for each of its
/// colors."
#[test]
fn blessing_of_the_nephilim_counts_colors() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, BOROS_RECKONER, ORNITHOPTER])
        .hand(P0, &[BLESSING_OF_THE_NEPHILIM])
        .mana(P0, ManaType::White, 1)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &BLESSING_OF_THE_NEPHILIM,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(bears), Some(3));
    let s = Scenario::new()
        .battlefield(P0, &[BOROS_RECKONER, ORNITHOPTER])
        .attached(P0, &BLESSING_OF_THE_NEPHILIM, P0, &BOROS_RECKONER)
        .build();
    assert_eq!(s.power(bf(&s, P0, &BOROS_RECKONER)), Some(5), "two colors");
    // Colorless: no colors, no bonus (Aura stays until state-based actions).
    let s = Scenario::new()
        .battlefield(P0, &[ORNITHOPTER])
        .attached(P0, &BLESSING_OF_THE_NEPHILIM, P0, &ORNITHOPTER)
        .build();
    assert_eq!(s.power(bf(&s, P0, &ORNITHOPTER)), Some(0));
}

/// Brace for Impact: "Prevent all damage that would be dealt to target
/// multicolored creature this turn. For each 1 damage prevented this way,
/// put a +1/+1 counter on that creature."
#[test]
fn brace_for_impact_prevents_and_adds_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[BOROS_RECKONER, GRIZZLY_BEARS])
        .hand(P0, &[BRACE_FOR_IMPACT])
        .hand(P1, &[SHOCK])
        .mana(P0, ManaType::White, 5)
        .mana(P1, ManaType::Red, 1)
        .build();
    let reckoner = bf(&s, P0, &BOROS_RECKONER);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert!(
        try_cast(
            &s,
            P0,
            &BRACE_FOR_IMPACT,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err(),
        "monocolored"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &BRACE_FOR_IMPACT,
        vec![Target::Object(reckoner)],
        Payment::from_pool(),
    ));
    let s = act(&s, GameAction::pass(P0));
    let s = settle(&resolve_top(&cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Object(reckoner)],
        Payment::from_pool(),
    )));
    let s = if s.pending.is_some() {
        choose_targets(&s, P0, vec![Target::Player(P1)])
    } else {
        s
    };
    let s = settle(&s);
    assert_eq!(s.object(reckoner).unwrap().damage, 0);
    assert_eq!(
        s.object(reckoner)
            .unwrap()
            .counters
            .get(&CounterKind::PlusOnePlusOne)
            .copied(),
        Some(2)
    );
}

/// Carom: "The next 1 damage that would be dealt to target creature this
/// turn is dealt to another target creature instead. Draw a card."
#[test]
fn carom_redirects_one_damage_and_draws() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[CAROM, SHOCK])
        .library(P0, &[PLAINS])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = resolve_top(&cast(
        &s,
        P0,
        &CAROM,
        vec![Target::Object(bears), Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P0, &PLAINS).is_some(), "drawn on resolution");
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(bears).unwrap().damage, 1);
    assert_eq!(s.object(giant).unwrap().damage, 1);
}

/// Celestial Ancient: "Flying. Whenever you cast an enchantment spell, put a
/// +1/+1 counter on each creature you control."
#[test]
fn celestial_ancient_pumps_on_an_enchantment_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[CELESTIAL_ANCIENT, GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[BLESSING_OF_THE_NEPHILIM, SHOCK])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 1, "a non-enchantment doesn't trigger it");
    let s = resolve_top(&s);
    let s = cast(
        &s,
        P0,
        &BLESSING_OF_THE_NEPHILIM,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let s = settle(&s);
    assert_eq!(s.power(bears), Some(4), "2 + counter + Blessing");
    assert_eq!(s.power(bf(&s, P1, &GRIZZLY_BEARS)), Some(2));
    assert!(s.has_keyword(bf(&s, P0, &CELESTIAL_ANCIENT), Keyword::Flying));
}

/// Freewind Equenaut: "Flying. As long as this creature is enchanted, it has
/// '{T}: This creature deals 2 damage to target attacking or blocking
/// creature.'"
#[test]
fn freewind_equenaut_shoots_only_while_enchanted() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[FREEWIND_EQUENAUT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .attached(P1, &PACIFISM, P0, &FREEWIND_EQUENAUT)
        .build();
    let e = bf(&s, P0, &FREEWIND_EQUENAUT);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = attack(&s, P1, &[bears], P0);
    let s = act(&s, GameAction::pass(P1));
    let i = ability_index(&s, e, "2 damage");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            e,
            i,
            vec![Target::Object(bears)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());

    let s = Scenario::new()
        .battlefield(P0, &[FREEWIND_EQUENAUT])
        .build();
    let e = bf(&s, P0, &FREEWIND_EQUENAUT);
    assert!(
        !s.abilities_of(e)
            .iter()
            .any(|a| matches!(a, Ability::Activated(_)))
    );
}

/// Guardian of the Guildpact: "Protection from monocolored." Red Shock and a
/// white Aura can't target it.
#[test]
fn guardian_of_the_guildpact_has_protection_from_monocolored() {
    let s = Scenario::new()
        .battlefield(P0, &[GUARDIAN_OF_THE_GUILDPACT])
        .hand(P1, &[SHOCK, PACIFISM])
        .mana(P1, ManaType::Red, 1)
        .mana(P1, ManaType::White, 2)
        .build();
    let g = bf(&s, P0, &GUARDIAN_OF_THE_GUILDPACT);
    let s = act(&s, GameAction::pass(P0));
    assert!(
        try_cast(
            &s,
            P1,
            &SHOCK,
            vec![Target::Object(g)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Haazda Exonerator: "{T}, Sacrifice this creature: Destroy target Aura."
#[test]
fn haazda_exonerator_destroys_an_aura() {
    let s = Scenario::new()
        .battlefield(P0, &[HAAZDA_EXONERATOR, GRIZZLY_BEARS])
        .attached(P1, &PACIFISM, P0, &GRIZZLY_BEARS)
        .build();
    let h = bf(&s, P0, &HAAZDA_EXONERATOR);
    let pacifism = bf(&s, P1, &PACIFISM);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, h, "Destroy target Aura");
    assert!(
        activate(
            &s,
            P0,
            h,
            i,
            vec![Target::Object(bears)],
            Payment::default()
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            h,
            i,
            vec![Target::Object(pacifism)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P1, &PACIFISM).is_some());
    assert!(s.find_in_graveyard(P0, &HAAZDA_EXONERATOR).is_some());
}

/// Haazda Shield Mate: "At the beginning of your upkeep, sacrifice this
/// creature unless you pay {W}{W}."
#[test]
fn haazda_shield_mate_needs_ww_each_upkeep() {
    let build = || {
        Scenario::new()
            .battlefield(P0, &[HAAZDA_SHIELD_MATE])
            .unknown_library(P0, 10)
            .unknown_library(P1, 10)
            .build()
    };
    let s = advance_until(&build(), |s| {
        s.turn.number == 3 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    let s = settle(&s);
    let s = pay(&s, P0, None);
    let s = settle(&s);
    assert!(s.find_on_battlefield(P0, &HAAZDA_SHIELD_MATE).is_none());
}

/// Mistral Charger: "Flying".
#[test]
fn mistral_charger_flies() {
    let s = Scenario::new().battlefield(P0, &[MISTRAL_CHARGER]).build();
    assert!(s.has_keyword(bf(&s, P0, &MISTRAL_CHARGER), Keyword::Flying));
}

/// Paladin of Prahv: "Whenever this creature deals damage, you gain that much
/// life. Forecast — {1}{W}, Reveal this card from your hand: Whenever target
/// creature deals damage this turn, you gain that much life."
#[test]
fn paladin_of_prahv_gains_life_and_forecasts() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[PALADIN_OF_PRAHV])
        .build();
    let p = bf(&s, P0, &PALADIN_OF_PRAHV);
    let s = attack(&s, P0, &[p], P1);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && !s.stack.is_empty()
    });
    let s = settle(&s);
    assert_eq!(s.player(P0).life, 23);

    let s = Scenario::new()
        .step(Step::Upkeep)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[PALADIN_OF_PRAHV, SHOCK])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let card = s.find_in_hand(P0, &PALADIN_OF_PRAHV).unwrap();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, card, "Forecast");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            card,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.player(P0).hand.contains(&card), "stays in hand");
}

/// Proclamation of Rebirth: "Return up to three target creature cards with
/// mana value 1 or less from your graveyard to the battlefield."
#[test]
fn proclamation_of_rebirth_returns_cheap_creatures() {
    let s = Scenario::new()
        .graveyard(P0, &[SAVANNAH_LIONS, GRIZZLY_BEARS, WOJEK_SIREN])
        .hand(P0, &[PROCLAMATION_OF_REBIRTH])
        .mana(P0, ManaType::White, 3)
        .build();
    let lions = s.find_in_graveyard(P0, &SAVANNAH_LIONS).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &PROCLAMATION_OF_REBIRTH,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err(),
        "mana value 2"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &PROCLAMATION_OF_REBIRTH,
        vec![Target::Object(lions)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &SAVANNAH_LIONS).is_some());
}

/// Proper Burial: "Whenever a creature you control dies, you gain life equal
/// to that creature's toughness."
#[test]
fn proper_burial_gains_the_dead_creatures_toughness() {
    let s = Scenario::new()
        .battlefield(P0, &[PROPER_BURIAL, SERRA_ANGEL])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P1, &[SHOCK, LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 2)
        .build();
    let angel = bf(&s, P0, &SERRA_ANGEL);
    let s = act(&s, GameAction::pass(P0));
    let s = settle(&resolve_top(&cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    )));
    assert_eq!(s.player(P0).life, 20, "Serra survives 2 damage");
    let s = act(&s, GameAction::pass(P0));
    let s = settle(&resolve_top(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    )));
    assert_eq!(s.player(P0).life, 24, "toughness 4");
}

/// Soulsworn Jury: "Defender. {1}{U}, Sacrifice this creature: Counter
/// target creature spell."
#[test]
fn soulsworn_jury_counters_a_creature_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[SOULSWORN_JURY])
        .hand(P1, &[GRIZZLY_BEARS, SHOCK])
        .mana(P0, ManaType::Blue, 2)
        .mana(P1, ManaType::Green, 2)
        .active_player(P1)
        .build();
    let jury = bf(&s, P0, &SOULSWORN_JURY);
    let s = cast(&s, P1, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let spell = s.stack[0].source_object();
    let s = act(&s, GameAction::pass(P1));
    let i = ability_index(&s, jury, "Counter target creature spell");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            jury,
            i,
            vec![Target::Object(spell)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
}

/// Stoic Ephemera: "Defender. Flying. When this creature blocks, sacrifice it
/// at end of combat."
#[test]
fn stoic_ephemera_is_sacrificed_after_blocking() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[STOIC_EPHEMERA])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let e = bf(&s, P0, &STOIC_EPHEMERA);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = attack(&s, P1, &[angel], P0);
    let s = to_declare_blockers(&s);
    let s = settle(&block(&s, P0, e, angel));
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert!(s.find_in_graveyard(P0, &STOIC_EPHEMERA).is_some());
}

/// Valor Made Real: "Target creature can block any number of creatures this
/// turn."
#[test]
fn valor_made_real_lets_a_creature_block_two() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, SAVANNAH_LIONS])
        .hand(P0, &[VALOR_MADE_REAL])
        .mana(P0, ManaType::White, 1)
        .step(Step::DeclareAttackers)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let s = attack(&s, P1, &[giant, lions], P0);
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&cast(
        &s,
        P0,
        &VALOR_MADE_REAL,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let s = to_declare_blockers(&s);
    assert!(try_declare_blocks(&s, P0, &[(bears, giant), (bears, lions)]).is_ok());
}

/// Wakestone Gargoyle: "Defender, flying. {1}{W}: Creatures you control with
/// defender can attack this turn as though they didn't have defender." It
/// affects itself and other defenders.
#[test]
fn wakestone_gargoyle_lets_defenders_attack() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[WAKESTONE_GARGOYLE, BENEVOLENT_ANCESTOR, GRIZZLY_BEARS],
        )
        .mana(P0, ManaType::White, 2)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let g = bf(&s, P0, &WAKESTONE_GARGOYLE);
    let ancestor = bf(&s, P0, &BENEVOLENT_ANCESTOR);
    let i = ability_index(&s, g, "as though they didn't have defender");
    let s = resolve_top(&activate(&s, P0, g, i, vec![], Payment::from_pool()).unwrap());
    let s = to_declare_attackers(&s);
    assert!(try_declare_attack(&s, P0, &[g, ancestor], P1).is_ok());
}

/// Wakestone Gargoyle without the ability can't attack.
#[test]
fn wakestone_gargoyle_cannot_attack_by_default() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[WAKESTONE_GARGOYLE])
        .build();
    let g = bf(&s, P0, &WAKESTONE_GARGOYLE);
    assert!(try_declare_attack(&s, P0, &[g], P1).is_err());
}

/// Haazda Shield Mate: "{W}: The next time a source of your choice would deal
/// damage to you this turn, prevent that damage." The Shock (the chosen
/// source) is prevented; a later Bolt is not.
#[test]
fn haazda_shield_mate_prevents_damage_from_the_chosen_source() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[HAAZDA_SHIELD_MATE])
        .hand(P1, &[SHOCK, LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 2)
        .mana(P0, ManaType::White, 1)
        .build();
    let mate = bf(&s, P0, &HAAZDA_SHIELD_MATE);
    let s = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let shock = s.stack[0].source_object();
    let s = act(&s, GameAction::pass(P1));
    let i = ability_index(&s, mate, "prevent that damage");
    let s = activate(&s, P0, mate, i, vec![], Payment::from_pool()).unwrap();
    let mut s = s;
    for _ in 0..10 {
        s = match s.pending.clone() {
            Some(Decision::EffectChoice { player, .. }) => choose(&s, player, vec![shock]),
            Some(other) => panic!("unexpected {other:?}"),
            None if !s.stack.is_empty() => resolve_top(&s),
            None => break,
        };
    }
    assert_eq!(s.player(P0).life, 20, "the Shock was prevented");
}
