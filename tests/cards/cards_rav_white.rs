//! Behaviour tests for the white Ravnica: City of Guilds (RAV) cards: each test casts,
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

/// Auratouched Mage: "When this creature enters, search your library for
/// an Aura card that could enchant it. If this creature is still on the
/// battlefield, put that Aura card onto the battlefield attached to it."
/// Pacifism is found (Wild Growth couldn't enchant it) and enters on it.
#[test]
fn auratouched_mage_puts_an_aura_onto_itself() {
    let s = Scenario::new()
        .hand(P0, &[AURATOUCHED_MAGE])
        .library(P0, &[PACIFISM, WILD_GROWTH])
        // Another creature Pacifism could enchant: it's put onto the Mage.
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 6)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &AURATOUCHED_MAGE,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_prompt_readable("Auratouched Mage", &s);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected the search, got {:?}", s.pending);
    };
    assert_eq!(candidates.len(), 1, "only Pacifism");
    let s = choose(&s, P0, candidates);
    let s = settle(&s);
    let mage = s.find_on_battlefield(P0, &AURATOUCHED_MAGE).unwrap();
    let pacifism = s
        .find_on_battlefield(P0, &PACIFISM)
        .expect("Pacifism entered");
    assert_eq!(s.object(pacifism).unwrap().attached_to, Some(mage));
    assert_eq!(s.player(P0).library.len(), 1);
}

/// Auratouched Mage: "Otherwise, reveal the Aura card and put it into your
/// hand." With the Mage gone before its trigger resolves, Pacifism (which
/// could have enchanted it) goes to the hand.
#[test]
fn auratouched_mage_gone_puts_the_aura_into_the_hand() {
    let s = Scenario::new()
        .hand(P0, &[AURATOUCHED_MAGE])
        .hand(P1, &[MURDER])
        .library(P0, &[PACIFISM])
        .mana(P0, ManaType::White, 6)
        .mana(P1, ManaType::Black, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &AURATOUCHED_MAGE,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 1, "the trigger");
    let mage = s.find_on_battlefield(P0, &AURATOUCHED_MAGE).unwrap();
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_top(&cast(
        &s,
        P1,
        &MURDER,
        vec![Target::Object(mage)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &AURATOUCHED_MAGE).is_none());
    let s = resolve_top(&s);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected the search, got {:?}", s.pending);
    };
    let s = settle(&choose(&s, P0, candidates));
    assert!(s.find_in_hand(P0, &PACIFISM).is_some());
}

/// Ghosts of the Innocent: "If a source would deal damage to a permanent or
/// player, it deals half that damage, rounded down, to that permanent or
/// player instead."
#[test]
fn ghosts_of_the_innocent_halves_damage_rounded_down() {
    let s = Scenario::new()
        .battlefield(P1, &[GHOSTS_OF_THE_INNOCENT])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 19, "3 becomes 1");
}

/// Ghosts of the Innocent ruling: "Multiple Ghosts of the Innocent effects
/// are cumulative": 3 becomes 1, then 0.
#[test]
fn ghosts_of_the_innocent_two_halve_twice() {
    let s = Scenario::new()
        .battlefield(P1, &[GHOSTS_OF_THE_INNOCENT, GHOSTS_OF_THE_INNOCENT])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 20);
}

/// Ghosts of the Innocent: damage to a permanent is halved too.
#[test]
fn ghosts_of_the_innocent_halves_damage_to_permanents() {
    let s = Scenario::new()
        .battlefield(P0, &[GHOSTS_OF_THE_INNOCENT])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(giant).unwrap().damage, 1);
}

/// Concerted Effort: "At the beginning of each upkeep, creatures you
/// control gain flying until end of turn if a creature you control has
/// flying. The same is true for ... first strike, ... protection, ...
/// and vigilance." Each upkeep, the opponent's too.
#[test]
fn concerted_effort_shares_keywords_each_upkeep() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[CONCERTED_EFFORT, SERRA_ANGEL, WHITE_KNIGHT, GRIZZLY_BEARS],
        )
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    assert!(!s.has_keyword(bears, Keyword::Flying));
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::Draw
    });
    for k in [Keyword::Flying, Keyword::Vigilance, Keyword::FirstStrike] {
        assert!(s.has_keyword(bears, k), "{k:?}");
    }
    assert!(
        !s.has_keyword(bears, Keyword::Trample),
        "no creature has it"
    );
    let knight = s.find_on_battlefield(P0, &WHITE_KNIGHT).unwrap();
    let protection = s
        .characteristics(knight)
        .unwrap()
        .abilities
        .into_iter()
        .find(|a| matches!(a, Ability::ProtectionFrom(_)))
        .unwrap();
    assert!(
        s.characteristics(bears)
            .unwrap()
            .abilities
            .contains(&protection)
    );
    assert!(s.has_keyword(angel, Keyword::FirstStrike));
}

/// Flickerform with Flickerform and an opponent's Blessing on a Grizzly
/// Bears, activated: the creature and every Aura on it are exiled.
fn flickerform_activated(host: Option<CardDefinition>) -> GameState {
    let mut b = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, FLICKERFORM])
        .battlefield(P1, &[BLESSING])
        .mana(P0, ManaType::White, 4);
    if let Some(token) = host.clone() {
        b = b.permanent(P0, token);
    }
    let mut s = b.build();
    let host = match host {
        Some(_) => s.find_on_battlefield_named(P0, "Test Spirit").unwrap(),
        None => s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap(),
    };
    let flickerform = s.find_on_battlefield(P0, &FLICKERFORM).unwrap();
    let blessing = s.find_on_battlefield(P1, &BLESSING).unwrap();
    s.object_mut(flickerform).unwrap().attached_to = Some(host);
    s.object_mut(blessing).unwrap().attached_to = Some(host);
    resolve_top(&activate(&s, P0, flickerform, 1, vec![], Payment::from_pool()).unwrap())
}

/// Flickerform: "Exile enchanted creature and all Auras attached to it. At
/// the beginning of the next end step, return that card ... If you do,
/// return the other cards exiled this way ... under their owners' control
/// attached to that creature."
#[test]
fn flickerform_returns_the_creature_then_its_auras() {
    let s = flickerform_activated(None);
    assert_eq!(s.exile.len(), 3);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    let s = advance_until(&s, |s| s.battlefield.len() == 3 || s.turn.number == 2);
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let flickerform = s.find_on_battlefield(P0, &FLICKERFORM).unwrap();
    let blessing = s.find_on_battlefield(P1, &BLESSING).unwrap();
    assert_eq!(s.object(flickerform).unwrap().attached_to, Some(bears));
    assert_eq!(s.object(blessing).unwrap().attached_to, Some(bears));
    assert!(s.exile.is_empty());
}

/// Flickerform ruling: "If the enchanted creature was a token, it ceased to
/// exist when it was exiled. Any Auras that were attached to it (including
/// Flickerform) remain exiled."
#[test]
fn flickerform_on_a_token_leaves_the_auras_exiled() {
    let token = CardDefinition::creature_token("Test Spirit", &[], &["Spirit"], 1, 1);
    let s = flickerform_activated(Some(token));
    assert_eq!(s.exile.len(), 2);
    let s = advance_until(&s, |s| s.turn.number == 2);
    assert_eq!(s.exile.len(), 2, "both Auras stay exiled");
    assert_eq!(s.battlefield.len(), 1, "only the Grizzly Bears");
}

// ----- Radiance, Signets, bouncelands, "if {X} was spent" -----

/// P1 tries to Shock `target` (P1 has priority, one red mana).
fn shock_legal(s: &GameState, target: ObjectId) -> bool {
    let s = act(s, GameAction::pass(P0));
    try_cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Object(target)],
        Payment::from_pool(),
    )
    .is_ok()
}

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on the battlefield"))
}

/// Bathe in Light: "Radiance - Choose a color. Target creature and each
/// other creature that shares a color with it gain protection from the
/// chosen color until end of turn." Serra Angel (white) shares white with
/// the Boros Reckoner (red-white) but not with Grizzly Bears (green); the
/// chosen color (red) has nothing to do with it (ruling).
#[test]
fn bathe_in_light_covers_creatures_sharing_a_color() {
    let s = Scenario::new()
        .battlefield(P0, &[SERRA_ANGEL, BOROS_RECKONER, GRIZZLY_BEARS])
        .hand(P0, &[BATHE_IN_LIGHT])
        .hand(P1, &[SHOCK])
        .mana(P0, ManaType::White, 2)
        .mana(P1, ManaType::Red, 3)
        .build();
    let serra = bf(&s, P0, &SERRA_ANGEL);
    let s = resolve_top(&cast(
        &s,
        P0,
        &BATHE_IN_LIGHT,
        vec![Target::Object(serra)],
        Payment::from_pool(),
    ));
    let red = Color::ALL.iter().position(|c| *c == Color::Red).unwrap();
    let s = option(&s, P0, red);
    assert!(!shock_legal(&s, serra));
    assert!(!shock_legal(&s, bf(&s, P0, &BOROS_RECKONER)));
    assert!(shock_legal(&s, bf(&s, P0, &GRIZZLY_BEARS)));
}

/// Bathe in Light ruling: "If it targets a colorless creature, it doesn't
/// affect any other creatures."
#[test]
fn bathe_in_light_on_a_colorless_creature_affects_only_it() {
    let s = Scenario::new()
        .battlefield(P0, &[ORNITHOPTER, SERRA_ANGEL])
        .battlefield(P1, &[ORNITHOPTER])
        .hand(P0, &[BATHE_IN_LIGHT])
        .hand(P1, &[SHOCK])
        .mana(P0, ManaType::White, 2)
        .mana(P1, ManaType::Red, 3)
        .build();
    let mine = bf(&s, P0, &ORNITHOPTER);
    let theirs = bf(&s, P1, &ORNITHOPTER);
    let s = resolve_top(&cast(
        &s,
        P0,
        &BATHE_IN_LIGHT,
        vec![Target::Object(mine)],
        Payment::from_pool(),
    ));
    let red = Color::ALL.iter().position(|c| *c == Color::Red).unwrap();
    let s = option(&s, P0, red);
    assert!(!shock_legal(&s, mine));
    assert!(shock_legal(&s, theirs), "colorless shares nothing");
    assert!(shock_legal(&s, bf(&s, P0, &SERRA_ANGEL)));
}

/// Leave No Trace: "Radiance - Destroy target enchantment and each other
/// enchantment that shares a color with it." Pacifism (white) and Crusade
/// (white) go; the green Wild Growth stays.
#[test]
fn leave_no_trace_destroys_enchantments_sharing_a_color() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, FOREST])
        .attached(P0, &WILD_GROWTH, P0, &FOREST)
        .battlefield(P1, &[CRUSADE])
        .attached(P1, &PACIFISM, P0, &GRIZZLY_BEARS)
        .hand(P0, &[LEAVE_NO_TRACE])
        .mana(P0, ManaType::White, 2)
        .build();
    let crusade = bf(&s, P1, &CRUSADE);
    let s = resolve_top(&cast(
        &s,
        P0,
        &LEAVE_NO_TRACE,
        vec![Target::Object(crusade)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &CRUSADE).is_none());
    assert!(s.find_on_battlefield(P1, &PACIFISM).is_none());
    assert!(s.find_on_battlefield(P0, &WILD_GROWTH).is_some());
}

/// Boros Signet: "{1}, {T}: Add {R}{W}."
#[test]
fn boros_signet_adds_red_and_white_for_one() {
    let s = Scenario::new()
        .battlefield(P0, &[BOROS_SIGNET])
        .mana(P0, ManaType::Green, 1)
        .build();
    let signet = bf(&s, P0, &BOROS_SIGNET);
    let s = activate(&s, P0, signet, 0, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 1);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::White), 1);
    assert_eq!(s.player(P0).mana_pool.total(), 2);
    assert!(s.object(signet).unwrap().tapped);
    // Without the {1} it can't be activated.
    let s = Scenario::new().battlefield(P0, &[BOROS_SIGNET]).build();
    let signet = bf(&s, P0, &BOROS_SIGNET);
    assert!(activate(&s, P0, signet, 0, vec![], Payment::from_pool()).is_err());
}

/// Boros Garrison: "This land enters tapped. When this land enters, return
/// a land you control to its owner's hand. {T}: Add {R}{W}." Returning
/// another land.
#[test]
fn boros_garrison_returns_another_land() {
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS])
        .hand(P0, &[BOROS_GARRISON])
        .build();
    let s = play_land(&s, P0, &BOROS_GARRISON);
    let s = resolve_top(&s);
    let plains = bf(&s, P0, &PLAINS);
    let s = choose(&s, P0, vec![plains]);
    assert!(s.find_on_battlefield(P0, &PLAINS).is_none());
    assert!(s.find_in_hand(P0, &PLAINS).is_some());
    let garrison = bf(&s, P0, &BOROS_GARRISON);
    assert!(s.object(garrison).unwrap().tapped, "enters tapped");
}

/// Boros Garrison ruling: "If this land enters and you control no other
/// lands, its ability will force you to return it to your hand."
#[test]
fn boros_garrison_with_no_other_land_returns_itself() {
    let s = Scenario::new().hand(P0, &[BOROS_GARRISON]).build();
    let s = play_land(&s, P0, &BOROS_GARRISON);
    let s = settle(&s);
    assert!(s.find_on_battlefield(P0, &BOROS_GARRISON).is_none());
    assert!(s.find_in_hand(P0, &BOROS_GARRISON).is_some());
}

/// Boros Garrison's mana ability: "{T}: Add {R}{W}."
#[test]
fn boros_garrison_taps_for_red_and_white() {
    let s = Scenario::new().battlefield(P0, &[BOROS_GARRISON]).build();
    let garrison = bf(&s, P0, &BOROS_GARRISON);
    let i = s
        .abilities_of(garrison)
        .iter()
        .position(|a| matches!(a, Ability::Activated(_)))
        .unwrap();
    let s = activate(&s, P0, garrison, i, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 1);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::White), 1);
}

/// Boros Fury-Shield: "Prevent all combat damage that would be dealt by
/// target attacking or blocking creature this turn." Without red mana,
/// the controller takes nothing and the spell deals nothing.
#[test]
fn boros_fury_shield_prevents_the_combat_damage() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[BOROS_FURY_SHIELD])
        .mana(P0, ManaType::White, 3)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = attack(&s, P1, &[giant], P0);
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&cast(
        &s,
        P0,
        &BOROS_FURY_SHIELD,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P0).life, 20);
    assert_eq!(s.player(P1).life, 20, "no red mana was spent");
}

/// Boros Fury-Shield ruling: "If red mana was spent, Boros Fury-Shield, not
/// the target creature, deals the damage to the creature's controller."
#[test]
fn boros_fury_shield_with_red_deals_the_power_to_the_controller() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[BOROS_FURY_SHIELD])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = attack(&s, P1, &[giant], P0);
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&cast(
        &s,
        P0,
        &BOROS_FURY_SHIELD,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 17, "3 damage from the spell");
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(
        s.player(P0).life,
        20,
        "the Giant's combat damage is prevented"
    );
}

/// Boros Fury-Shield: only an attacking or blocking creature is a legal target.
#[test]
fn boros_fury_shield_refuses_a_creature_not_in_combat() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[BOROS_FURY_SHIELD])
        .mana(P0, ManaType::White, 3)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    assert!(
        try_cast(
            &s,
            P0,
            &BOROS_FURY_SHIELD,
            vec![Target::Object(giant)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Seed Spark: "Destroy target artifact or enchantment. If {G} was spent to
/// cast this spell, create two 1/1 green Saproling creature tokens."
#[test]
fn seed_spark_makes_saprolings_only_with_green() {
    let s = Scenario::new()
        .battlefield(P1, &[ORNITHOPTER])
        .hand(P0, &[SEED_SPARK])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Green, 3)
        .build();
    let ornithopter = bf(&s, P1, &ORNITHOPTER);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SEED_SPARK,
        vec![Target::Object(ornithopter)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &ORNITHOPTER).is_none());
    let saprolings = s
        .battlefield
        .iter()
        .filter(|id| s.object(**id).unwrap().card.is_token)
        .count();
    assert_eq!(saprolings, 2);

    let s = Scenario::new()
        .battlefield(P1, &[ORNITHOPTER])
        .hand(P0, &[SEED_SPARK])
        .mana(P0, ManaType::White, 4)
        .build();
    let ornithopter = bf(&s, P1, &ORNITHOPTER);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SEED_SPARK,
        vec![Target::Object(ornithopter)],
        Payment::from_pool(),
    ));
    assert!(s.battlefield.is_empty(), "no green mana, no tokens");
}

/// Seed Spark: it can destroy an enchantment, and a creature isn't a legal target.
#[test]
fn seed_spark_targets_artifacts_and_enchantments_only() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .battlefield(P0, &[CRUSADE])
        .hand(P0, &[SEED_SPARK])
        .mana(P0, ManaType::White, 4)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    assert!(
        try_cast(
            &s,
            P0,
            &SEED_SPARK,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let crusade = bf(&s, P0, &CRUSADE);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SEED_SPARK,
        vec![Target::Object(crusade)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &CRUSADE).is_none());
}

/// Benevolent Ancestor: "Defender. {T}: Prevent the next 1 damage that
/// would be dealt to any target this turn."
#[test]
fn benevolent_ancestor_prevents_one_damage_and_cannot_attack() {
    let s = Scenario::new()
        .battlefield(P0, &[BENEVOLENT_ANCESTOR, GRIZZLY_BEARS])
        .hand(P1, &[SHOCK])
        .mana(P1, ManaType::Red, 1)
        .build();
    let ancestor = bf(&s, P0, &BENEVOLENT_ANCESTOR);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, ancestor, "Prevent the next 1");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            ancestor,
            i,
            vec![Target::Object(bears)],
            Payment::default(),
        )
        .unwrap(),
    );
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_top(&cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let s = act(&s, GameAction::pass(P0));
    assert!(
        s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some(),
        "2 - 1 = 1 damage"
    );

    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BENEVOLENT_ANCESTOR])
        .build();
    let ancestor = bf(&s, P0, &BENEVOLENT_ANCESTOR);
    assert!(try_declare_attack(&s, P0, &[ancestor], P1).is_err());
}

/// Blazing Archon: "Flying. Creatures can't attack you."
#[test]
fn blazing_archon_stops_creatures_attacking_its_controller() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BLAZING_ARCHON])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    assert!(try_declare_attack(&s, P1, &[bears], P0).is_err());
    let archon = bf(&s, P0, &BLAZING_ARCHON);
    assert!(s.has_keyword(archon, Keyword::Flying));
    // It protects only its controller: P0's creatures can attack P1.
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[BLAZING_ARCHON])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert!(try_declare_attack(&s, P0, &[bears], P1).is_err());
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS, BLAZING_ARCHON])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert!(try_declare_attack(&s, P0, &[bears], P1).is_ok());
}

/// Caregiver: "{W}, Sacrifice a creature: Prevent the next 1 damage that
/// would be dealt to any target this turn."
#[test]
fn caregiver_sacrifices_a_creature_to_prevent_one_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[CAREGIVER, GRIZZLY_BEARS])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::White, 1)
        .mana(P1, ManaType::Red, 1)
        .build();
    let caregiver = bf(&s, P0, &CAREGIVER);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, caregiver, "Prevent the next 1");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            caregiver,
            i,
            vec![Target::Player(P0)],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(bears)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_top(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 18, "3 - 1 = 2 damage");
}

/// Chant of Vitu-Ghazi: "Prevent all damage that would be dealt by
/// creatures this turn. You gain life equal to the damage prevented this
/// way." Noncreature sources (Shock) still deal damage.
#[test]
fn chant_of_vitu_ghazi_prevents_creature_damage_and_gains_life() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[CHANT_OF_VITU_GHAZI])
        .mana(P0, ManaType::White, 8)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = attack(&s, P1, &[giant], P0);
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&cast(
        &s,
        P0,
        &CHANT_OF_VITU_GHAZI,
        vec![],
        Payment::from_pool(),
    ));
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P0).life, 23, "no damage, 3 life gained");
}

/// Chant of Vitu-Ghazi: damage from a noncreature source isn't prevented,
/// and no life is gained for it.
#[test]
fn chant_of_vitu_ghazi_does_not_stop_a_spell() {
    let s = Scenario::new()
        .hand(P0, &[CHANT_OF_VITU_GHAZI, LIGHTNING_BOLT])
        .mana(P0, ManaType::White, 8)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CHANT_OF_VITU_GHAZI,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(s.player(P0).life, 20);
}

/// Conclave Equenaut: "Convoke. Flying."
#[test]
fn conclave_equenaut_can_be_convoked() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .hand(P0, &[CONCLAVE_EQUENAUT])
        .mana(P0, ManaType::White, 4)
        .build();
    let convoked = Payment {
        additional: vec![AdditionalCost::Convoke(vec![
            bf(&s, P0, &GRIZZLY_BEARS),
            bf(&s, P0, &SERRA_ANGEL),
        ])],
        ..Payment::from_pool()
    };
    let s = resolve_top(&cast(&s, P0, &CONCLAVE_EQUENAUT, vec![], convoked));
    let equenaut = bf(&s, P0, &CONCLAVE_EQUENAUT);
    assert!(s.has_keyword(equenaut, Keyword::Flying));
    assert!(s.object(bf(&s, P0, &GRIZZLY_BEARS)).unwrap().tapped);
}

/// Conclave Phalanx: "Convoke. When this creature enters, you gain 1 life
/// for each creature you control." It counts itself and the convoked
/// (tapped) creatures, not the opponent's.
#[test]
fn conclave_phalanx_gains_life_for_each_creature_you_control() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[CONCLAVE_PHALANX])
        .mana(P0, ManaType::White, 3)
        .build();
    let convoked = Payment {
        additional: vec![AdditionalCost::Convoke(vec![
            bf(&s, P0, &GRIZZLY_BEARS),
            bf(&s, P0, &SERRA_ANGEL),
        ])],
        ..Payment::from_pool()
    };
    let s = resolve_top(&cast(&s, P0, &CONCLAVE_PHALANX, vec![], convoked));
    let s = settle(&s);
    assert_eq!(s.player(P0).life, 23);
}

/// Conclave's Blessing: "Convoke. Enchant creature. Enchanted creature gets
/// +0/+2 for each other creature you control." Other than the enchanted
/// creature; the opponent's creatures don't count.
#[test]
fn conclaves_blessing_counts_other_creatures_you_control() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, SERRA_ANGEL, ORNITHOPTER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[CONCLAVES_BLESSING])
        .mana(P0, ManaType::White, 4)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &CONCLAVES_BLESSING,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(bears), Some(2));
    assert_eq!(s.toughness(bears), Some(6), "2 + 2 others x 2");
}

/// Courier Hawk: "Flying, vigilance"; Nightguard Patrol: "First strike,
/// vigilance".
#[test]
fn courier_hawk_and_nightguard_patrol_have_their_keywords() {
    let s = Scenario::new()
        .battlefield(P0, &[COURIER_HAWK, NIGHTGUARD_PATROL])
        .build();
    let hawk = bf(&s, P0, &COURIER_HAWK);
    let patrol = bf(&s, P0, &NIGHTGUARD_PATROL);
    assert!(s.has_keyword(hawk, Keyword::Flying));
    assert!(s.has_keyword(hawk, Keyword::Vigilance));
    assert!(!s.has_keyword(hawk, Keyword::FirstStrike));
    assert!(s.has_keyword(patrol, Keyword::FirstStrike));
    assert!(s.has_keyword(patrol, Keyword::Vigilance));
    assert!(!s.has_keyword(patrol, Keyword::Flying));
}

/// Divebomber Griffin: "{T}, Sacrifice this creature: It deals 3 damage to
/// target attacking or blocking creature."
#[test]
fn divebomber_griffin_hits_an_attacker_and_not_an_idle_creature() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[DIVEBOMBER_GRIFFIN])
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS])
        .build();
    let griffin = bf(&s, P0, &DIVEBOMBER_GRIFFIN);
    let giant = bf(&s, P1, &HILL_GIANT);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = attack(&s, P1, &[giant], P0);
    let s = act(&s, GameAction::pass(P1));
    let i = ability_index(&s, griffin, "3 damage");
    assert!(
        activate(
            &s,
            P0,
            griffin,
            i,
            vec![Target::Object(bears)],
            Payment::default()
        )
        .is_err(),
        "a creature not in combat is no target"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            griffin,
            i,
            vec![Target::Object(giant)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert!(s.find_in_graveyard(P0, &DIVEBOMBER_GRIFFIN).is_some());
}

/// Dromad Purebred: "Whenever this creature is dealt damage, you gain 1
/// life." Once per damage event, whatever the amount (ruling).
#[test]
fn dromad_purebred_gains_one_life_per_damage_event() {
    let s = Scenario::new()
        .battlefield(P0, &[DROMAD_PUREBRED])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .build();
    let dromad = bf(&s, P0, &DROMAD_PUREBRED);
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_top(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(dromad)],
        Payment::from_pool(),
    ));
    let s = settle(&s);
    assert_eq!(s.player(P0).life, 21, "3 damage, 1 life");
}

/// Festival of the Guildpact: "Prevent the next X damage that would be
/// dealt to you this turn. Draw a card." The card is drawn on resolution.
#[test]
fn festival_of_the_guildpact_prevents_x_and_draws() {
    let s = Scenario::new()
        .hand(P0, &[FESTIVAL_OF_THE_GUILDPACT, LIGHTNING_BOLT])
        .library(P0, &[PLAINS])
        .mana(P0, ManaType::White, 3)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &FESTIVAL_OF_THE_GUILDPACT,
        vec![],
        2,
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P0, &PLAINS).is_some(), "drew a card");
    // 3 damage from P1's Bolt (cast by P0 on themselves for the test).
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 19, "3 - 2 prevented");
}

/// Gate Hound: "Creatures you control have vigilance as long as this
/// creature is enchanted."
#[test]
fn gate_hound_grants_vigilance_only_while_enchanted() {
    let s = Scenario::new()
        .battlefield(P0, &[GATE_HOUND, GRIZZLY_BEARS])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert!(!s.has_keyword(bears, Keyword::Vigilance));
    let s = Scenario::new()
        .battlefield(P0, &[GATE_HOUND, GRIZZLY_BEARS])
        .attached(P1, &PACIFISM, P0, &GATE_HOUND)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert!(s.has_keyword(bears, Keyword::Vigilance));
    assert!(s.has_keyword(bf(&s, P0, &GATE_HOUND), Keyword::Vigilance));
    assert!(!s.has_keyword(bf(&s, P1, &GRIZZLY_BEARS), Keyword::Vigilance));
}

/// Hunted Lammasu: "When this creature enters, target opponent creates a
/// 4/4 black Horror creature token." Hour of Reckoning: "Destroy all
/// nontoken creatures." The Horror token survives, the Lammasu doesn't.
#[test]
fn hunted_lammasu_gives_a_horror_and_hour_of_reckoning_spares_tokens() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[HUNTED_LAMMASU, HOUR_OF_RECKONING])
        .mana(P0, ManaType::White, 11)
        .build();
    let s = resolve_top(&cast(&s, P0, &HUNTED_LAMMASU, vec![], Payment::from_pool()));
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = settle(&s);
    let horror = s
        .battlefield
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.is_token)
        .expect("the Horror");
    assert_eq!(s.object(horror).unwrap().controller, P1);
    assert_eq!((s.power(horror), s.toughness(horror)), (Some(4), Some(4)));
    let s = resolve_top(&cast(
        &s,
        P0,
        &HOUR_OF_RECKONING,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &HUNTED_LAMMASU).is_none());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(s.battlefield.contains(&horror), "tokens aren't destroyed");
}

/// Light of Sanction: "Prevent all damage that would be dealt to creatures
/// you control by sources you control." Opponents' sources and damage to
/// players still count.
#[test]
fn light_of_sanction_protects_your_creatures_from_your_sources() {
    let s = Scenario::new()
        .battlefield(P0, &[LIGHT_OF_SANCTION, GRIZZLY_BEARS])
        .hand(P0, &[SHOCK])
        .hand(P1, &[SHOCK, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .mana(P1, ManaType::Red, 2)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(
        s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some(),
        "own Shock prevented"
    );
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_top(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 17, "damage to a player isn't prevented");
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_top(&cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(
        s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none(),
        "the opponent's Shock kills it"
    );
}

/// Loxodon Gatekeeper: "Artifacts, creatures, and lands your opponents
/// control enter tapped." Its controller's permanents enter untapped.
#[test]
fn loxodon_gatekeeper_taps_opponents_artifacts_creatures_and_lands() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[LOXODON_GATEKEEPER])
        .hand(P1, &[GRIZZLY_BEARS, ORNITHOPTER, PLAINS])
        .mana(P1, ManaType::Green, 2)
        .build();
    let s = play_land(&s, P1, &PLAINS);
    assert!(s.object(bf(&s, P1, &PLAINS)).unwrap().tapped);
    let s = resolve_top(&cast(&s, P1, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert!(s.object(bf(&s, P1, &GRIZZLY_BEARS)).unwrap().tapped);
    let s = resolve_top(&cast(&s, P1, &ORNITHOPTER, vec![], Payment::from_pool()));
    assert!(s.object(bf(&s, P1, &ORNITHOPTER)).unwrap().tapped);

    let s = Scenario::new()
        .battlefield(P0, &[LOXODON_GATEKEEPER])
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert!(!s.object(bf(&s, P0, &GRIZZLY_BEARS)).unwrap().tapped);
}

/// Oathsworn Giant: "Vigilance. Other creatures you control get +0/+2 and
/// have vigilance."
#[test]
fn oathsworn_giant_buffs_only_your_other_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[OATHSWORN_GIANT, GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let giant = bf(&s, P0, &OATHSWORN_GIANT);
    let mine = bf(&s, P0, &GRIZZLY_BEARS);
    let theirs = bf(&s, P1, &GRIZZLY_BEARS);
    assert_eq!(s.toughness(mine), Some(4));
    assert!(s.has_keyword(mine, Keyword::Vigilance));
    assert_eq!(s.toughness(giant), Some(4), "not itself");
    assert!(s.has_keyword(giant, Keyword::Vigilance));
    assert_eq!(s.toughness(theirs), Some(2));
    assert!(!s.has_keyword(theirs, Keyword::Vigilance));
}

/// Veteran Armorer: "Other creatures you control get +0/+1."
#[test]
fn veteran_armorer_buffs_only_your_other_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[VETERAN_ARMORER, GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    assert_eq!(s.toughness(bf(&s, P0, &VETERAN_ARMORER)), Some(2));
    assert_eq!(s.toughness(bf(&s, P0, &GRIZZLY_BEARS)), Some(3));
    assert_eq!(s.toughness(bf(&s, P1, &GRIZZLY_BEARS)), Some(2));
}

/// Sandsower: "Tap three untapped creatures you control: Tap target
/// creature." It may tap itself (no {T} in the cost, ruling), and needs
/// three.
#[test]
fn sandsower_taps_three_creatures_including_itself() {
    let s = Scenario::new()
        .battlefield(P0, &[SANDSOWER, GRIZZLY_BEARS, SERRA_ANGEL])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let sandsower = bf(&s, P0, &SANDSOWER);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let serra = bf(&s, P0, &SERRA_ANGEL);
    let giant = bf(&s, P1, &HILL_GIANT);
    let i = ability_index(&s, sandsower, "Tap three");
    assert!(
        activate(
            &s,
            P0,
            sandsower,
            i,
            vec![Target::Object(giant)],
            Payment {
                additional: vec![AdditionalCost::Tap(vec![sandsower, bears])],
                ..Payment::default()
            }
        )
        .is_err(),
        "two aren't enough"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            sandsower,
            i,
            vec![Target::Object(giant)],
            Payment {
                additional: vec![AdditionalCost::Tap(vec![sandsower, bears, serra])],
                ..Payment::default()
            },
        )
        .unwrap(),
    );
    assert!(s.object(giant).unwrap().tapped);
    assert!(s.object(sandsower).unwrap().tapped);
}

/// Screeching Griffin: "Flying. {R}: Target creature can't block this
/// creature this turn."
#[test]
fn screeching_griffin_stops_a_creature_blocking_it() {
    let build = || {
        Scenario::new()
            .battlefield(P0, &[SCREECHING_GRIFFIN])
            .battlefield(P1, &[SERRA_ANGEL])
            .mana(P0, ManaType::Red, 1)
            .unknown_library(P1, 5)
            .unknown_library(P0, 5)
            .build()
    };
    let to_blocks = |s: &GameState| {
        let griffin = bf(s, P0, &SCREECHING_GRIFFIN);
        let s = to_declare_attackers(s);
        let s = attack(&s, P0, &[griffin], P1);
        (to_declare_blockers(&s), griffin)
    };
    let s = build();
    let (s, griffin) = to_blocks(&s);
    let serra = bf(&s, P1, &SERRA_ANGEL);
    assert!(try_declare_blocks(&s, P1, &[(serra, griffin)]).is_ok());

    let s = build();
    let griffin = bf(&s, P0, &SCREECHING_GRIFFIN);
    let serra = bf(&s, P1, &SERRA_ANGEL);
    let i = ability_index(&s, griffin, "can't block");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            griffin,
            i,
            vec![Target::Object(serra)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let (s, griffin) = to_blocks(&s);
    assert!(try_declare_blocks(&s, P1, &[(serra, griffin)]).is_err());
}

/// Suppression Field: "Activated abilities cost {2} more to activate unless
/// they're mana abilities." Sandsower-style free abilities cost {2}; mana
/// abilities are untouched.
#[test]
fn suppression_field_taxes_activated_abilities_but_not_mana_abilities() {
    let s = Scenario::new()
        .battlefield(P0, &[SUPPRESSION_FIELD, BENEVOLENT_ANCESTOR, PLAINS])
        .build();
    let ancestor = bf(&s, P0, &BENEVOLENT_ANCESTOR);
    let i = ability_index(&s, ancestor, "Prevent the next 1");
    assert!(
        activate(
            &s,
            P0,
            ancestor,
            i,
            vec![Target::Player(P0)],
            Payment::default()
        )
        .is_err(),
        "needs {{2}} more"
    );
    let s = Scenario::new()
        .battlefield(P0, &[SUPPRESSION_FIELD, BENEVOLENT_ANCESTOR, PLAINS])
        .mana(P0, ManaType::White, 2)
        .build();
    let ancestor = bf(&s, P0, &BENEVOLENT_ANCESTOR);
    assert!(
        activate(
            &s,
            P0,
            ancestor,
            i,
            vec![Target::Player(P0)],
            Payment::from_pool()
        )
        .is_ok()
    );
    let plains = bf(&s, P0, &PLAINS);
    let j = s
        .abilities_of(plains)
        .iter()
        .position(|a| matches!(a, Ability::Activated(_)))
        .unwrap();
    assert!(activate(&s, P0, plains, j, vec![], Payment::default()).is_ok());
}

/// Three Dreams: "Search your library for up to three Aura cards with
/// different names, reveal them, put them into your hand, then shuffle."
#[test]
fn three_dreams_fetches_auras_with_different_names() {
    let s = Scenario::new()
        .hand(P0, &[THREE_DREAMS])
        .library(P0, &[PACIFISM, PACIFISM, WILD_GROWTH, GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 5)
        .build();
    let s = resolve_top(&cast(&s, P0, &THREE_DREAMS, vec![], Payment::from_pool()));
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected the search, got {:?}", s.pending);
    };
    assert_eq!(candidates.len(), 3, "three Auras, not the Bears");
    let first_pacifism = candidates
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.oracle_id == Some(PACIFISM.clone()))
        .unwrap();
    let both_pacifisms: Vec<ObjectId> = candidates
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().card.oracle_id == Some(PACIFISM.clone()))
        .collect();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: both_pacifisms
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "same name twice"
    );
    let wild = candidates
        .iter()
        .copied()
        .find(|id| {
            *id != first_pacifism
                && s.object(*id).unwrap().card.oracle_id == Some(WILD_GROWTH.clone())
        })
        .unwrap();
    let s = settle(&choose(&s, P0, vec![first_pacifism, wild]));
    assert!(s.find_in_hand(P0, &PACIFISM).is_some());
    assert!(s.find_in_hand(P0, &WILD_GROWTH).is_some());
    assert_eq!(s.player(P0).hand.len(), 2);
}

/// Twilight Drover: "Whenever a creature token leaves the battlefield, put
/// a +1/+1 counter on this creature. {2}{W}, Remove a +1/+1 counter from
/// this creature: Create two 1/1 white Spirit creature tokens with flying."
/// The Spirits leaving trigger it in turn.
#[test]
fn twilight_drover_grows_when_tokens_leave_and_makes_spirits() {
    let s = Scenario::new()
        .battlefield(P0, &[TWILIGHT_DROVER])
        .counters(P0, &TWILIGHT_DROVER, CounterKind::PlusOnePlusOne, 1)
        .hand(P1, &[MURDER])
        .mana(P0, ManaType::White, 3)
        .mana(P1, ManaType::Black, 3)
        .build();
    let drover = bf(&s, P0, &TWILIGHT_DROVER);
    let i = ability_index(&s, drover, "Create two");
    let s = resolve_top(&activate(&s, P0, drover, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(drover), Some(1), "the counter was removed");
    let spirits: Vec<ObjectId> = s
        .battlefield
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().card.is_token)
        .collect();
    assert_eq!(spirits.len(), 2);
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_top(&cast(
        &s,
        P1,
        &MURDER,
        vec![Target::Object(spirits[0])],
        Payment::from_pool(),
    ));
    let s = settle(&s);
    assert_eq!(s.power(drover), Some(2), "one token left");
}

/// Votary of the Conclave: "{2}{G}: Regenerate this creature."
#[test]
fn votary_of_the_conclave_regenerates() {
    let s = Scenario::new()
        .battlefield(P0, &[VOTARY_OF_THE_CONCLAVE])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Green, 3)
        .mana(P1, ManaType::Red, 1)
        .build();
    let votary = bf(&s, P0, &VOTARY_OF_THE_CONCLAVE);
    let i = ability_index(&s, votary, "Regenerate");
    let s = resolve_top(&activate(&s, P0, votary, i, vec![], Payment::from_pool()).unwrap());
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_top(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(votary)],
        Payment::from_pool(),
    ));
    let s = settle(&s);
    let votary = bf(&s, P0, &VOTARY_OF_THE_CONCLAVE);
    assert!(
        s.object(votary).unwrap().tapped,
        "regenerated: tapped, damage removed"
    );
}
