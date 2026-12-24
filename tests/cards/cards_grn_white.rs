//! Guilds of Ravnica (GRN): white cards.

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

fn on_battlefield(s: &GameState, id: ObjectId) -> bool {
    s.object(id).is_some_and(|o| o.zone == Zone::Battlefield)
}

fn cast_refused(s: &GameState, card: &OracleId, targets: Vec<Target>, payment: Payment) -> bool {
    try_cast(s, P0, card, targets, payment).is_err()
}

fn legend(name: &str, types: &[CardType]) -> CardDefinition {
    let id = OracleId::new(format!("test-{name}"));
    let mut card = if types.contains(&CardType::Creature) {
        CardDefinition::creature(id, name, "{1}", &["Human"], 1, 1)
    } else if types.contains(&CardType::Enchantment) {
        CardDefinition::enchantment(id, name, "{1}")
    } else if types.contains(&CardType::Land) {
        CardDefinition::land(id, name)
    } else {
        CardDefinition::artifact(id, name, "{1}")
    };
    card = card.legendary();
    card
}

/// Casts with the mana pool and the creatures `convokers` tapped for convoke.
fn convoke(convokers: &[ObjectId]) -> Payment {
    Payment {
        additional: vec![AdditionalCost::Convoke(convokers.to_vec())],
        ..Payment::from_pool()
    }
}

// ----- Bounty Agent ------------------------------------------------------------------------

/// Bounty Agent: "{T}, Sacrifice this creature: Destroy target legendary permanent that's an
/// artifact, creature, or enchantment."
#[test]
fn bounty_agent_destroys_a_legendary_creature_artifact_or_enchantment() {
    for types in [
        vec![CardType::Creature],
        vec![CardType::Artifact],
        vec![CardType::Enchantment],
    ] {
        let s = Scenario::new()
            .battlefield(P0, &[BOUNTY_AGENT])
            .permanent(P1, legend("Test Legend", &types))
            .build();
        let agent = bf(&s, P0, &BOUNTY_AGENT);
        let legend = named(&s, P1, "Test Legend")[0];
        let i = ability_index(&s, agent, "Destroy target legendary");
        let s = resolve_top(
            &activate(
                &s,
                P0,
                agent,
                i,
                vec![Target::Object(legend)],
                Payment::from_pool(),
            )
            .unwrap(),
        );
        assert!(!on_battlefield(&s, legend), "{types:?} is destroyed");
        // The Agent was tapped and sacrificed as the cost.
        assert!(s.find_on_battlefield(P0, &BOUNTY_AGENT).is_none());
    }
}

#[test]
fn bounty_agent_refuses_nonlegendary_permanents_and_legendary_lands() {
    let s = Scenario::new()
        .battlefield(P0, &[BOUNTY_AGENT])
        .battlefield(P1, &[GRIZZLY_BEARS, SOL_RING])
        .permanent(P1, legend("Test Legend", &[CardType::Land]))
        .build();
    let agent = bf(&s, P0, &BOUNTY_AGENT);
    let i = ability_index(&s, agent, "Destroy target legendary");
    for target in [
        bf(&s, P1, &GRIZZLY_BEARS),
        bf(&s, P1, &SOL_RING),
        named(&s, P1, "Test Legend")[0],
    ] {
        assert!(
            activate(
                &s,
                P0,
                agent,
                i,
                vec![Target::Object(target)],
                Payment::from_pool()
            )
            .is_err()
        );
    }
}

#[test]
fn bounty_agent_has_vigilance() {
    let s = Scenario::new().battlefield(P0, &[BOUNTY_AGENT]).build();
    assert!(s.has_keyword(bf(&s, P0, &BOUNTY_AGENT), Keyword::Vigilance));
}

// ----- Candlelight Vigil -------------------------------------------------------------------

/// Candlelight Vigil: "Enchanted creature gets +3/+2 and has vigilance."
#[test]
fn candlelight_vigil_gives_plus_three_plus_two_and_vigilance() {
    let s = Scenario::new()
        .hand(P0, &[CANDLELIGHT_VIGIL])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &CANDLELIGHT_VIGIL,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(pt(&s, bears), (5, 4));
    assert!(s.has_keyword(bears, Keyword::Vigilance));
}

#[test]
fn candlelight_vigil_enchants_only_creatures() {
    let s = Scenario::new()
        .hand(P0, &[CANDLELIGHT_VIGIL])
        .battlefield(P0, &[SOL_RING])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let ring = bf(&s, P0, &SOL_RING);
    assert!(cast_refused(
        &s,
        &CANDLELIGHT_VIGIL,
        vec![Target::Object(ring)],
        Payment::from_pool()
    ));
}

// ----- Citywide Bust -----------------------------------------------------------------------

/// Citywide Bust: "Destroy all creatures with toughness 4 or greater."
#[test]
fn citywide_bust_destroys_only_creatures_with_toughness_four_or_more() {
    let s = Scenario::new()
        .hand(P0, &[CITYWIDE_BUST])
        .battlefield(P0, &[GIANT_SPIDER, GRIZZLY_BEARS])
        .battlefield(P1, &[AIR_ELEMENTAL, HILL_GIANT])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = resolve_top(&cast(&s, P0, &CITYWIDE_BUST, vec![], Payment::from_pool()));
    // Giant Spider (2/4) and Air Elemental (4/4) of both players die.
    assert!(s.find_on_battlefield(P0, &GIANT_SPIDER).is_none());
    assert!(s.find_on_battlefield(P1, &AIR_ELEMENTAL).is_none());
    // 2/2 and 3/3 creatures survive.
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
}

// ----- Collar the Culprit ------------------------------------------------------------------

/// Collar the Culprit: "Destroy target creature with toughness 4 or greater."
#[test]
fn collar_the_culprit_destroys_a_creature_with_toughness_four_or_more() {
    let s = Scenario::new()
        .hand(P0, &[COLLAR_THE_CULPRIT])
        .battlefield(P1, &[GIANT_SPIDER, GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let spider = bf(&s, P1, &GIANT_SPIDER);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    // A creature with toughness 3 or less is not a legal target.
    assert!(cast_refused(
        &s,
        &COLLAR_THE_CULPRIT,
        vec![Target::Object(bears)],
        Payment::from_pool()
    ));
    let s = resolve_top(&cast(
        &s,
        P0,
        &COLLAR_THE_CULPRIT,
        vec![Target::Object(spider)],
        Payment::from_pool(),
    ));
    assert!(!on_battlefield(&s, spider));
    assert!(on_battlefield(&s, bears));
}

// ----- Conclave Tribunal -------------------------------------------------------------------

/// Conclave Tribunal: "Convoke. When this enchantment enters, exile target nonland permanent an
/// opponent controls until this enchantment leaves the battlefield."
#[test]
fn conclave_tribunal_exiles_a_permanent_until_it_leaves() {
    let s = Scenario::new()
        .hand(P0, &[CONCLAVE_TRIBUNAL])
        .battlefield(P1, &[AIR_ELEMENTAL])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let angel = bf(&s, P1, &AIR_ELEMENTAL);
    let s = resolve_top(&cast(
        &s,
        P0,
        &CONCLAVE_TRIBUNAL,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Object(angel)]);
    let s = settle(&s);
    assert!(s.find_on_battlefield(P1, &AIR_ELEMENTAL).is_none());
    assert!(exiled(&s, "Air Elemental"));
}

#[test]
fn conclave_tribunal_returns_the_permanent_when_it_leaves() {
    let s = Scenario::new()
        .hand(P0, &[CONCLAVE_TRIBUNAL, DISENCHANT])
        .battlefield(P1, &[AIR_ELEMENTAL])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let angel = bf(&s, P1, &AIR_ELEMENTAL);
    let s = resolve_top(&cast(
        &s,
        P0,
        &CONCLAVE_TRIBUNAL,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Object(angel)]);
    let s = settle(&s);
    let tribunal = bf(&s, P0, &CONCLAVE_TRIBUNAL);
    let s = resolve_top(&cast(
        &s,
        P0,
        &DISENCHANT,
        vec![Target::Object(tribunal)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &AIR_ELEMENTAL).is_some());
}

/// Ruling: if Conclave Tribunal leaves the battlefield before its triggered ability resolves,
/// the target permanent won't be exiled.
#[test]
fn conclave_tribunal_leaving_before_the_trigger_resolves_exiles_nothing() {
    let s = Scenario::new()
        .hand(P0, &[CONCLAVE_TRIBUNAL, DISENCHANT])
        .battlefield(P1, &[AIR_ELEMENTAL])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let angel = bf(&s, P1, &AIR_ELEMENTAL);
    let s = resolve_top(&cast(
        &s,
        P0,
        &CONCLAVE_TRIBUNAL,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Object(angel)]);
    // The trigger is on the stack: destroy the Tribunal in response.
    let tribunal = bf(&s, P0, &CONCLAVE_TRIBUNAL);
    let s = cast(
        &s,
        P0,
        &DISENCHANT,
        vec![Target::Object(tribunal)],
        Payment::from_pool(),
    );
    let s = settle(&s);
    assert!(s.find_on_battlefield(P0, &CONCLAVE_TRIBUNAL).is_none());
    assert!(s.find_on_battlefield(P1, &AIR_ELEMENTAL).is_some());
    assert!(!exiled(&s, "Air Elemental"));
}

#[test]
fn conclave_tribunal_cannot_target_lands_or_your_own_permanents() {
    let s = Scenario::new()
        .hand(P0, &[CONCLAVE_TRIBUNAL])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[PLAINS])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let plains = bf(&s, P1, &PLAINS);
    // No legal target: the trigger is removed from the stack and nothing is exiled.
    let s = resolve_top(&cast(
        &s,
        P0,
        &CONCLAVE_TRIBUNAL,
        vec![],
        Payment::from_pool(),
    ));
    assert!(
        s.pending.is_none() || {
            let r = apply(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![Target::Object(bears)],
                },
                &ApplyFlags::NONE,
            );
            let r2 = apply(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![Target::Object(plains)],
                },
                &ApplyFlags::NONE,
            );
            r.is_err() && r2.is_err()
        }
    );
    assert!(on_battlefield(&s, bears));
    assert!(on_battlefield(&s, plains));
}

#[test]
fn conclave_tribunal_can_be_cast_with_convoke() {
    let s = Scenario::new()
        .hand(P0, &[CONCLAVE_TRIBUNAL])
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P1, &[AIR_ELEMENTAL])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P0, &HILL_GIANT);
    let s = resolve_top(&cast(
        &s,
        P0,
        &CONCLAVE_TRIBUNAL,
        vec![],
        convoke(&[bears, giant]),
    ));
    assert!(s.object(bears).unwrap().tapped && s.object(giant).unwrap().tapped);
    assert!(s.find_on_battlefield(P0, &CONCLAVE_TRIBUNAL).is_some());
}

// ----- Crush Contraband --------------------------------------------------------------------

fn contraband_scenario() -> GameState {
    Scenario::new()
        .hand(P0, &[CRUSH_CONTRABAND, DISENCHANT])
        .battlefield(P1, &[SOL_RING, GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Colorless, 4)
        .build()
}

fn pacified() -> GameState {
    Scenario::new()
        .hand(P0, &[CRUSH_CONTRABAND, DISENCHANT])
        .battlefield(P1, &[SOL_RING, GRIZZLY_BEARS])
        .attached(P1, &PACIFISM, P1, &GRIZZLY_BEARS)
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Colorless, 4)
        .build()
}

fn cast_contraband(s: &GameState, modes: Vec<usize>, targets: Vec<Target>) -> GameState {
    let card = s.find_in_hand(P0, &CRUSH_CONTRABAND).unwrap();
    act(
        s,
        GameAction::cast(P0, card)
            .modes(modes)
            .targets(targets)
            .payment(Payment::from_pool())
            .build(),
    )
}

/// Crush Contraband: "Choose one or both — Exile target artifact. Exile target enchantment."
#[test]
fn crush_contraband_exiles_an_artifact() {
    let s = contraband_scenario();
    let ring = bf(&s, P1, &SOL_RING);
    let s = resolve_top(&cast_contraband(&s, vec![0], vec![Target::Object(ring)]));
    assert!(!on_battlefield(&s, ring));
    assert!(exiled(&s, "Sol Ring"));
}

#[test]
fn crush_contraband_exiles_an_enchantment() {
    let s = pacified();
    let pacifism = bf(&s, P1, &PACIFISM);
    let s = resolve_top(&cast_contraband(
        &s,
        vec![1],
        vec![Target::Object(pacifism)],
    ));
    assert!(!on_battlefield(&s, pacifism));
    assert!(bf(&s, P1, &SOL_RING) != pacifism);
    assert!(s.find_on_battlefield(P1, &SOL_RING).is_some());
}

#[test]
fn crush_contraband_exiles_both_with_both_modes() {
    let s = pacified();
    let ring = bf(&s, P1, &SOL_RING);
    let pacifism = bf(&s, P1, &PACIFISM);
    let s = resolve_top(&cast_contraband(
        &s,
        vec![0, 1],
        vec![Target::Object(ring), Target::Object(pacifism)],
    ));
    assert!(!on_battlefield(&s, ring));
    assert!(!on_battlefield(&s, pacifism));
}

#[test]
fn crush_contraband_refuses_a_creature_and_needs_a_mode() {
    let s = contraband_scenario();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let card = s.find_in_hand(P0, &CRUSH_CONTRABAND).unwrap();
    for modes in [vec![0], vec![1]] {
        assert!(
            apply(
                &s,
                GameAction::cast(P0, card)
                    .modes(modes)
                    .targets(vec![Target::Object(bears)])
                    .payment(Payment::from_pool())
                    .build(),
                &ApplyFlags::NONE
            )
            .is_err()
        );
    }
    assert!(
        apply(
            &s,
            GameAction::cast(P0, card)
                .modes(vec![])
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

/// Ruling: if you've chosen both modes and one of Crush Contraband's targets becomes an illegal
/// target, the other is still exiled.
#[test]
fn crush_contraband_still_exiles_the_other_target_when_one_becomes_illegal() {
    let s = pacified();
    let ring = bf(&s, P1, &SOL_RING);
    let pacifism = bf(&s, P1, &PACIFISM);
    let s = cast_contraband(
        &s,
        vec![0, 1],
        vec![Target::Object(ring), Target::Object(pacifism)],
    );
    // In response, destroy the Pacifism.
    let s = cast(
        &s,
        P0,
        &DISENCHANT,
        vec![Target::Object(pacifism)],
        Payment::from_pool(),
    );
    let s = settle(&s);
    assert!(!on_battlefield(&s, pacifism));
    assert!(!on_battlefield(&s, ring));
    assert!(exiled(&s, "Sol Ring"));
}

// ----- Dawn of Hope ------------------------------------------------------------------------

fn heal_spell() -> CardDefinition {
    CardDefinition::instant(OracleId::new("test-heal"), "Test Heal", "{0}")
        .spell(vec![], Effect::gain_life(3))
}

fn dawn_scenario() -> GameState {
    Scenario::new()
        .battlefield(P0, &[DAWN_OF_HOPE])
        .card_in_hand(P0, heal_spell())
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Colorless, 2)
        .build()
}

/// Dawn of Hope: "Whenever you gain life, you may pay {2}. If you do, draw a card."
#[test]
fn dawn_of_hope_draws_when_you_pay_two() {
    let s = dawn_scenario();
    let card = s.find_in_hand(P0, &OracleId::new("test-heal")).unwrap();
    let s = cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    // The life gain triggers Dawn of Hope once, even though it was 3 life at once.
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let s = pay(&s, P0, Some(Payment::from_pool()));
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P0).life, 23);
}

#[test]
fn dawn_of_hope_does_not_draw_when_you_decline() {
    let s = dawn_scenario();
    let card = s.find_in_hand(P0, &OracleId::new("test-heal")).unwrap();
    let s = cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    let s = resolve_top(&s);
    let s = pay(&s, P0, None);
    assert_eq!(s.player(P0).hand.len(), 0);
    assert_eq!(s.player(P0).library.len(), 3);
}

#[test]
fn dawn_of_hope_ignores_an_opponents_life_gain() {
    let s = Scenario::new()
        .battlefield(P0, &[DAWN_OF_HOPE])
        .card_in_hand(P1, heal_spell())
        .active_player(P1)
        .mana(P1, ManaType::Colorless, 2)
        .build();
    let card = s.find_in_hand(P1, &OracleId::new("test-heal")).unwrap();
    let s = cast_from(&s, P1, card, vec![], Payment::from_pool()).unwrap();
    let s = settle(&s);
    assert_eq!(s.player(P1).life, 23);
    assert!(s.pending.is_none());
}

/// Dawn of Hope: "{3}{W}: Create a 1/1 white Soldier creature token with lifelink."
#[test]
fn dawn_of_hope_makes_a_lifelink_soldier() {
    let s = Scenario::new()
        .battlefield(P0, &[DAWN_OF_HOPE])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let dawn = bf(&s, P0, &DAWN_OF_HOPE);
    let i = ability_index(&s, dawn, "Create a 1/1");
    let s = resolve_top(&activate(&s, P0, dawn, i, vec![], Payment::from_pool()).unwrap());
    let soldiers = named(&s, P0, "Soldier Token");
    assert_eq!(soldiers.len(), 1);
    assert_eq!(pt(&s, soldiers[0]), (1, 1));
    assert!(s.has_keyword(soldiers[0], Keyword::Lifelink));
}

// ----- Demotion ----------------------------------------------------------------------------

fn demotion_position(with_aura: bool) -> GameState {
    let mut sc = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[LLANOWAR_ELVES])
        .step(Step::DeclareAttackers);
    if with_aura {
        sc = sc.attached(P0, &DEMOTION, P1, &LLANOWAR_ELVES);
    }
    sc.build()
}

/// Demotion: "Enchanted creature can't block, and its activated abilities can't be activated."
#[test]
fn demotion_enchanted_creature_cannot_block() {
    for (with_aura, can_block) in [(true, false), (false, true)] {
        let s = demotion_position(with_aura);
        let bears = bf(&s, P0, &GRIZZLY_BEARS);
        let elves = bf(&s, P1, &LLANOWAR_ELVES);
        let s = attack(&s, P0, &[bears], P1);
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
        });
        let r = apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: elves,
                    attacker: bears,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        );
        assert_eq!(r.is_ok(), can_block, "with aura: {with_aura}");
    }
}

#[test]
fn demotion_enchanted_creature_cannot_activate_abilities_even_mana_abilities() {
    for (with_aura, can_activate) in [(true, false), (false, true)] {
        let s = Scenario::new()
            .battlefield(P1, &[LLANOWAR_ELVES])
            .active_player(P1);
        let s = if with_aura {
            s.attached(P0, &DEMOTION, P1, &LLANOWAR_ELVES)
        } else {
            s
        }
        .build();
        let elves = bf(&s, P1, &LLANOWAR_ELVES);
        let i = s
            .characteristics(elves)
            .unwrap()
            .abilities
            .iter()
            .position(|a| matches!(a, Ability::Activated(_)))
            .expect("a mana ability");
        let r = activate(&s, P1, elves, i, vec![], Payment::from_pool());
        assert_eq!(r.is_ok(), can_activate, "with aura: {with_aura}");
    }
}

#[test]
fn demotion_can_be_cast_on_a_creature() {
    let s = Scenario::new()
        .hand(P0, &[DEMOTION])
        .battlefield(P1, &[LLANOWAR_ELVES])
        .mana(P0, ManaType::White, 1)
        .build();
    let elves = bf(&s, P1, &LLANOWAR_ELVES);
    let s = resolve_top(&cast(
        &s,
        P0,
        &DEMOTION,
        vec![Target::Object(elves)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &DEMOTION).is_some());
}

// ----- Divine Visitation -------------------------------------------------------------------

/// Divine Visitation: "If one or more creature tokens would be created under your control, that
/// many 4/4 white Angel creature tokens with flying and vigilance are created instead."
#[test]
fn divine_visitation_makes_angels_instead_of_creature_tokens() {
    let s = Scenario::new()
        .battlefield(P0, &[DIVINE_VISITATION])
        .hand(P0, &[SWORN_COMPANIONS])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SWORN_COMPANIONS,
        vec![],
        Payment::from_pool(),
    ));
    let angels = named(&s, P0, "Angel Token");
    assert_eq!(angels.len(), 2);
    assert!(named(&s, P0, "Soldier Token").is_empty());
    for a in angels {
        assert_eq!(pt(&s, a), (4, 4));
        assert!(s.has_keyword(a, Keyword::Flying) && s.has_keyword(a, Keyword::Vigilance));
    }
}

#[test]
fn divine_visitation_ignores_noncreature_tokens_and_opponents_tokens() {
    let treasure = OracleId::new("test-treasure-maker");
    let maker = CardDefinition::sorcery(treasure.clone(), "Test Treasure Maker", "{0}").spell(
        vec![],
        Effect::create_tokens(
            mtg_engine::cards::token(&mtg_engine::cards::token_ids::TREASURE).unwrap(),
            1,
        ),
    );
    let s = Scenario::new()
        .battlefield(P0, &[DIVINE_VISITATION])
        .card_in_hand(P0, maker)
        .build();
    let s = resolve_top(&cast(&s, P0, &treasure, vec![], Payment::from_pool()));
    assert_eq!(named(&s, P0, "Treasure Token").len(), 1);
    assert!(named(&s, P0, "Angel Token").is_empty());

    // The opponent's creature tokens are unaffected.
    let s = Scenario::new()
        .battlefield(P0, &[DIVINE_VISITATION])
        .hand(P1, &[SWORN_COMPANIONS])
        .active_player(P1)
        .mana(P1, ManaType::White, 1)
        .mana(P1, ManaType::Colorless, 2)
        .build();
    let card = s.find_in_hand(P1, &SWORN_COMPANIONS).unwrap();
    let s = resolve_top(&cast_from(&s, P1, card, vec![], Payment::from_pool()).unwrap());
    assert_eq!(named(&s, P1, "Soldier Token").len(), 2);
    assert!(named(&s, P1, "Angel Token").is_empty());
}

// ----- Flight of Equenauts -----------------------------------------------------------------

/// Flight of Equenauts: "Convoke. Flying."
#[test]
fn flight_of_equenauts_is_cast_with_convoke_and_flies() {
    let s = Scenario::new()
        .hand(P0, &[FLIGHT_OF_EQUENAUTS])
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT, SERRA_ANGEL])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let convokers = [
        bf(&s, P0, &GRIZZLY_BEARS),
        bf(&s, P0, &HILL_GIANT),
        bf(&s, P0, &SERRA_ANGEL),
    ];
    // Three creatures pay for three of the eight mana.
    let s = resolve_top(&cast(
        &s,
        P0,
        &FLIGHT_OF_EQUENAUTS,
        vec![],
        convoke(&convokers),
    ));
    let flight = bf(&s, P0, &FLIGHT_OF_EQUENAUTS);
    assert_eq!(pt(&s, flight), (4, 5));
    assert!(s.has_keyword(flight, Keyword::Flying));
    for c in convokers {
        assert!(s.object(c).unwrap().tapped);
    }
}

#[test]
fn flight_of_equenauts_cannot_be_cast_without_enough_mana_or_convoke() {
    let s = Scenario::new()
        .hand(P0, &[FLIGHT_OF_EQUENAUTS])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert!(cast_refused(
        &s,
        &FLIGHT_OF_EQUENAUTS,
        vec![],
        convoke(&[bears])
    ));
}

// ----- Gird for Battle ---------------------------------------------------------------------

fn counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// Gird for Battle: "Put a +1/+1 counter on each of up to two target creatures."
#[test]
fn gird_for_battle_puts_counters_on_up_to_two_creatures() {
    let s = Scenario::new()
        .hand(P0, &[GIRD_FOR_BATTLE])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::White, 1)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = resolve_top(&cast(
        &s,
        P0,
        &GIRD_FOR_BATTLE,
        vec![Target::Object(bears), Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert_eq!(counters(&s, bears), 1);
    assert_eq!(counters(&s, giant), 1);
}

#[test]
fn gird_for_battle_takes_one_or_no_target_but_not_the_same_creature_twice() {
    let s = Scenario::new()
        .hand(P0, &[GIRD_FOR_BATTLE])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 1)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    // Ruling: you can't target the same creature twice.
    assert!(cast_refused(
        &s,
        &GIRD_FOR_BATTLE,
        vec![Target::Object(bears), Target::Object(bears)],
        Payment::from_pool()
    ));
    let one = resolve_top(&cast(
        &s,
        P0,
        &GIRD_FOR_BATTLE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(counters(&one, bears), 1);
    let none = resolve_top(&cast(
        &s,
        P0,
        &GIRD_FOR_BATTLE,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(counters(&none, bears), 0);
}

// ----- Haazda Marshal ----------------------------------------------------------------------

fn attack_with(s: &GameState, attackers: &[ObjectId]) -> GameState {
    settle(&attack(s, P0, attackers, P1))
}

/// Haazda Marshal: "Whenever this creature and at least two other creatures attack, create a 1/1
/// white Soldier creature token with lifelink."
#[test]
fn haazda_marshal_makes_a_soldier_when_attacking_with_two_other_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[HAAZDA_MARSHAL, GRIZZLY_BEARS, HILL_GIANT])
        .step(Step::DeclareAttackers)
        .build();
    let ids = [
        bf(&s, P0, &HAAZDA_MARSHAL),
        bf(&s, P0, &GRIZZLY_BEARS),
        bf(&s, P0, &HILL_GIANT),
    ];
    let s = attack_with(&s, &ids);
    let soldiers = named(&s, P0, "Soldier Token");
    assert_eq!(soldiers.len(), 1);
    assert!(s.has_keyword(soldiers[0], Keyword::Lifelink));
}

#[test]
fn haazda_marshal_needs_two_other_attackers_and_itself_attacking() {
    let s = Scenario::new()
        .battlefield(P0, &[HAAZDA_MARSHAL, GRIZZLY_BEARS, HILL_GIANT])
        .step(Step::DeclareAttackers)
        .build();
    let marshal = bf(&s, P0, &HAAZDA_MARSHAL);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P0, &HILL_GIANT);
    let one_other = attack_with(&s, &[marshal, bears]);
    assert!(named(&one_other, P0, "Soldier Token").is_empty());
    let without_marshal = attack_with(&s, &[bears, giant]);
    assert!(named(&without_marshal, P0, "Soldier Token").is_empty());
}

// ----- Hunted Witness ----------------------------------------------------------------------

/// Hunted Witness: "When this creature dies, create a 1/1 white Soldier creature token with
/// lifelink."
#[test]
fn hunted_witness_leaves_a_lifelink_soldier_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[HUNTED_WITNESS])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let witness = bf(&s, P0, &HUNTED_WITNESS);
    let s = settle(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(witness)],
        Payment::from_pool(),
    ));
    assert!(!on_battlefield(&s, witness));
    let soldiers = named(&s, P0, "Soldier Token");
    assert_eq!(soldiers.len(), 1);
    assert!(s.has_keyword(soldiers[0], Keyword::Lifelink));
}

// ----- Inspiring Unicorn -------------------------------------------------------------------

/// Inspiring Unicorn: "Whenever this creature attacks, creatures you control get +1/+1 until end
/// of turn."
#[test]
fn inspiring_unicorn_pumps_your_creatures_but_not_the_opponents() {
    let s = Scenario::new()
        .battlefield(P0, &[INSPIRING_UNICORN, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .step(Step::DeclareAttackers)
        .build();
    let unicorn = bf(&s, P0, &INSPIRING_UNICORN);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = attack_with(&s, &[unicorn]);
    assert_eq!(pt(&s, unicorn), (3, 3));
    // Not only the attackers.
    assert_eq!(pt(&s, bears), (3, 3));
    assert_eq!(pt(&s, giant), (3, 3));
}

// ----- Intrusive Packbeast -----------------------------------------------------------------

fn packbeast_position() -> GameState {
    Scenario::new()
        .hand(P0, &[INTRUSIVE_PACKBEAST])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, AIR_ELEMENTAL, GIANT_SPIDER])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build()
}

/// Intrusive Packbeast: "Vigilance. When this creature enters, tap up to two target creatures
/// your opponents control."
#[test]
fn intrusive_packbeast_taps_up_to_two_opposing_creatures() {
    let s = packbeast_position();
    let giant = bf(&s, P1, &HILL_GIANT);
    let air = bf(&s, P1, &AIR_ELEMENTAL);
    let spider = bf(&s, P1, &GIANT_SPIDER);
    let s = resolve_top(&cast(
        &s,
        P0,
        &INTRUSIVE_PACKBEAST,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Object(giant), Target::Object(air)]);
    let s = settle(&s);
    assert!(s.object(giant).unwrap().tapped && s.object(air).unwrap().tapped);
    assert!(!s.object(spider).unwrap().tapped);
    assert!(s.has_keyword(bf(&s, P0, &INTRUSIVE_PACKBEAST), Keyword::Vigilance));
}

#[test]
fn intrusive_packbeast_cannot_tap_your_own_or_three_creatures() {
    let s = packbeast_position();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let air = bf(&s, P1, &AIR_ELEMENTAL);
    let spider = bf(&s, P1, &GIANT_SPIDER);
    let s = resolve_top(&cast(
        &s,
        P0,
        &INTRUSIVE_PACKBEAST,
        vec![],
        Payment::from_pool(),
    ));
    let refused = |targets: Vec<Target>| {
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets,
            },
            &ApplyFlags::NONE,
        )
        .is_err()
    };
    assert!(refused(vec![Target::Object(bears)]));
    assert!(refused(vec![
        Target::Object(giant),
        Target::Object(air),
        Target::Object(spider)
    ]));
    // One target, or none, is fine.
    let s = choose_targets(&s, P0, vec![Target::Object(spider)]);
    let s = settle(&s);
    assert!(s.object(spider).unwrap().tapped);
    assert!(!s.object(giant).unwrap().tapped);
}

// ----- Ledev Guardian ----------------------------------------------------------------------

/// Ledev Guardian: "Convoke."
#[test]
fn ledev_guardian_can_be_cast_with_convoke() {
    let s = Scenario::new()
        .hand(P0, &[LEDEV_GUARDIAN])
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let convokers = [bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P0, &HILL_GIANT)];
    let s = resolve_top(&cast(&s, P0, &LEDEV_GUARDIAN, vec![], convoke(&convokers)));
    assert_eq!(pt(&s, bf(&s, P0, &LEDEV_GUARDIAN)), (2, 4));
    assert!(s.object(convokers[0]).unwrap().tapped);
}

#[test]
fn ledev_guardian_cannot_be_cast_for_too_little() {
    let s = Scenario::new()
        .hand(P0, &[LEDEV_GUARDIAN])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    assert!(cast_refused(
        &s,
        &LEDEV_GUARDIAN,
        vec![],
        convoke(&[bf(&s, P0, &GRIZZLY_BEARS)])
    ));
}

// ----- Loxodon Restorer --------------------------------------------------------------------

/// Loxodon Restorer: "Convoke. When this creature enters, you gain 4 life."
#[test]
fn loxodon_restorer_gains_four_life() {
    let s = Scenario::new()
        .hand(P0, &[LOXODON_RESTORER])
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let convokers = [bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P0, &HILL_GIANT)];
    let s = resolve_top(&cast(
        &s,
        P0,
        &LOXODON_RESTORER,
        vec![],
        convoke(&convokers),
    ));
    let s = settle(&s);
    assert_eq!(s.player(P0).life, 24);
    assert_eq!(pt(&s, bf(&s, P0, &LOXODON_RESTORER)), (3, 4));
}

// ----- Righteous Blow ----------------------------------------------------------------------

/// Righteous Blow: "deals 2 damage to target attacking or blocking creature."
#[test]
fn righteous_blow_damages_an_attacking_creature() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .hand(P0, &[RIGHTEOUS_BLOW])
        .mana(P0, ManaType::White, 1)
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = attack(&s, P1, &[bears], P0);
    // The active player passes first.
    let s = act(&s, GameAction::pass(P1));
    // A creature that isn't attacking is not a legal target.
    assert!(cast_refused(
        &s,
        &RIGHTEOUS_BLOW,
        vec![Target::Object(giant)],
        Payment::from_pool()
    ));
    let s = settle(&cast(
        &s,
        P0,
        &RIGHTEOUS_BLOW,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(!on_battlefield(&s, bears));
}

#[test]
fn righteous_blow_damages_a_blocking_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, GIANT_SPIDER, PLAINS])
        .hand(P1, &[RIGHTEOUS_BLOW])
        .step(Step::DeclareAttackers)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let spider = bf(&s, P1, &GIANT_SPIDER);
    let plains = bf(&s, P1, &PLAINS);
    let s = attack(&s, P0, &[bears], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P1, giant, bears);
    // Once blockers are declared, the attacker's controller gets priority first.
    let s = act(&s, GameAction::pass(P0));
    assert_eq!(s.priority, Some(P1));
    assert!(
        try_cast(
            &s,
            P1,
            &RIGHTEOUS_BLOW,
            vec![Target::Object(spider)],
            Payment::tap(&[plains])
        )
        .is_err()
    );
    let s = settle(&cast(
        &s,
        P1,
        &RIGHTEOUS_BLOW,
        vec![Target::Object(giant)],
        Payment::tap(&[plains]),
    ));
    assert_eq!(s.object(giant).unwrap().damage, 2);
}

// ----- Roc Charger -------------------------------------------------------------------------

/// Roc Charger: "Flying. Whenever this creature attacks, target attacking creature without flying
/// gains flying until end of turn."
#[test]
fn roc_charger_gives_an_attacker_flying() {
    let s = Scenario::new()
        .battlefield(P0, &[ROC_CHARGER, GRIZZLY_BEARS])
        .step(Step::DeclareAttackers)
        .build();
    let charger = bf(&s, P0, &ROC_CHARGER);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = attack(&s, P0, &[charger, bears], P1);
    // Only the Bears are a legal target (the Charger itself already flies).
    let refused = apply(
        &s,
        GameAction::ChooseTargets {
            player: P0,
            targets: vec![Target::Object(charger)],
        },
        &ApplyFlags::NONE,
    );
    assert!(refused.is_err() || s.pending.is_none());
    let s = if s.pending.is_some() {
        choose_targets(&s, P0, vec![Target::Object(bears)])
    } else {
        s
    };
    let s = settle(&s);
    assert!(s.has_keyword(bears, Keyword::Flying));
}

#[test]
fn roc_charger_cannot_target_a_nonattacking_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[ROC_CHARGER, GRIZZLY_BEARS, HILL_GIANT])
        .step(Step::DeclareAttackers)
        .build();
    let charger = bf(&s, P0, &ROC_CHARGER);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P0, &HILL_GIANT);
    let s = attack(&s, P0, &[charger, bears], P1);
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(giant)],
            },
            &ApplyFlags::NONE,
        )
        .is_err()
    );
}

// ----- Skyline Scout -----------------------------------------------------------------------

/// Skyline Scout: "Whenever this creature attacks, you may pay {1}{W}. If you do, it gains flying
/// until end of turn."
#[test]
fn skyline_scout_gains_flying_when_you_pay() {
    for (pay_it, flies) in [(true, true), (false, false)] {
        let s = Scenario::new()
            .battlefield(P0, &[SKYLINE_SCOUT])
            .mana(P0, ManaType::White, 1)
            .mana(P0, ManaType::Colorless, 1)
            .step(Step::DeclareAttackers)
            .build();
        let scout = bf(&s, P0, &SKYLINE_SCOUT);
        let s = attack(&s, P0, &[scout], P1);
        let s = resolve_top(&s);
        let s = pay(&s, P0, pay_it.then(Payment::from_pool));
        assert_eq!(s.has_keyword(scout, Keyword::Flying), flies);
    }
}

// ----- Sworn Companions --------------------------------------------------------------------

/// Sworn Companions: "Create two 1/1 white Soldier creature tokens with lifelink."
#[test]
fn sworn_companions_makes_two_lifelink_soldiers() {
    let s = Scenario::new()
        .hand(P0, &[SWORN_COMPANIONS])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SWORN_COMPANIONS,
        vec![],
        Payment::from_pool(),
    ));
    let soldiers = named(&s, P0, "Soldier Token");
    assert_eq!(soldiers.len(), 2);
    for t in soldiers {
        assert_eq!(pt(&s, t), (1, 1));
        assert!(s.has_keyword(t, Keyword::Lifelink));
    }
}

// ----- Take Heart --------------------------------------------------------------------------

/// Take Heart: "Target creature gets +2/+2 until end of turn. You gain 1 life for each attacking
/// creature you control."
#[test]
fn take_heart_pumps_and_gains_life_per_attacker() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT, SERRA_ANGEL])
        .hand(P0, &[TAKE_HEART])
        .mana(P0, ManaType::White, 1)
        .step(Step::DeclareAttackers)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P0, &HILL_GIANT);
    let s = attack(&s, P0, &[bears, giant], P1);
    let s = resolve_top(&cast(
        &s,
        P0,
        &TAKE_HEART,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(pt(&s, bears), (4, 4));
    assert_eq!(s.player(P0).life, 22);
}

/// Ruling: you can cast Take Heart with no attacking creatures; the target still gets +2/+2.
#[test]
fn take_heart_with_no_attackers_only_pumps() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[TAKE_HEART])
        .mana(P0, ManaType::White, 1)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &TAKE_HEART,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(pt(&s, bears), (4, 4));
    assert_eq!(s.player(P0).life, 20);
}

/// Ruling: if the target becomes illegal, Take Heart doesn't resolve and you don't gain life.
#[test]
fn take_heart_with_an_illegal_target_gains_no_life() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .hand(P0, &[TAKE_HEART, SHOCK])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Red, 1)
        .step(Step::DeclareAttackers)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P0, &HILL_GIANT);
    let s = attack(&s, P0, &[bears, giant], P1);
    let s = cast(
        &s,
        P0,
        &TAKE_HEART,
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
    assert!(!on_battlefield(&s, bears));
    assert_eq!(s.player(P0).life, 20);
}

// ----- Tenth District Guard ----------------------------------------------------------------

/// Tenth District Guard: "When this creature enters, target creature gets +0/+1 until end of
/// turn."
#[test]
fn tenth_district_guard_gives_plus_zero_plus_one() {
    let s = Scenario::new()
        .hand(P0, &[TENTH_DISTRICT_GUARD])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = resolve_top(&cast(
        &s,
        P0,
        &TENTH_DISTRICT_GUARD,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Object(giant)]);
    let s = settle(&s);
    assert_eq!(pt(&s, giant), (3, 4));
}

// ----- Venerated Loxodon -------------------------------------------------------------------

/// Venerated Loxodon: "Convoke. When this creature enters, put a +1/+1 counter on each creature
/// that convoked it."
#[test]
fn venerated_loxodon_puts_counters_on_the_creatures_that_convoked_it() {
    let s = Scenario::new()
        .hand(P0, &[VENERATED_LOXODON])
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT, SERRA_ANGEL])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P0, &HILL_GIANT);
    let angel = bf(&s, P0, &SERRA_ANGEL);
    let s = resolve_top(&cast(
        &s,
        P0,
        &VENERATED_LOXODON,
        vec![],
        convoke(&[bears, giant]),
    ));
    let s = settle(&s);
    assert_eq!(counters(&s, bears), 1);
    assert_eq!(counters(&s, giant), 1);
    // A creature that didn't convoke gets nothing, nor does the Loxodon itself.
    assert_eq!(counters(&s, angel), 0);
    assert_eq!(counters(&s, bf(&s, P0, &VENERATED_LOXODON)), 0);
}

/// Declares every creature P0 controls as attackers (none summoning sick).
fn grn_attack_all(s: &GameState) -> GameState {
    let attackers: Vec<ObjectId> = s.creatures_controlled_by(P0);
    let s = advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    attack(&s, P0, &attackers, P1)
}

#[test]
fn blade_instructor_mentors_a_smaller_attacker() {
    let s = Scenario::new()
        .battlefield(P0, &[BLADE_INSTRUCTOR, SUNHOME_STALWART])
        .build();
    let stalwart = s.find_on_battlefield(P0, &SUNHOME_STALWART).unwrap();
    let instructor = s.find_on_battlefield(P0, &BLADE_INSTRUCTOR).unwrap();
    let s = grn_attack_all(&s);
    // Blade Instructor (3) mentors Sunhome Stalwart (2); the Stalwart's own
    // mentor has no attacker with power less than 2: removed (603.3d).
    let s = choose_targets(&s, P0, vec![Target::Object(stalwart)]);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(s.power(stalwart), Some(3));
    assert_eq!(s.power(instructor), Some(3));
}

#[test]
fn sunhome_stalwart_mentors_with_first_strike() {
    let s = Scenario::new()
        .battlefield(P0, &[SUNHOME_STALWART])
        .permanent(
            P0,
            CardDefinition::creature(OracleId::new("grn-w-pupil"), "Test Pupil", "{0}", &[], 1, 1),
        )
        .build();
    let stalwart = s.find_on_battlefield(P0, &SUNHOME_STALWART).unwrap();
    let pupil = s.find_on_battlefield_named(P0, "Test Pupil").unwrap();
    assert!(s.has_keyword(stalwart, Keyword::FirstStrike));
    let s = grn_attack_all(&s);
    // Not itself: power 2 isn't less than 2.
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(stalwart)],
            },
            &ApplyFlags::NONE,
        )
        .is_err()
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(pupil)]));
    assert_eq!(s.power(pupil), Some(2));
}

// ----- Light of the Legion, Parhelion Patrol (mentor) --------------------------------------

/// Light of the Legion: "Flying. Mentor. When this creature dies, put a +1/+1 counter on each white
/// creature you control."
#[test]
fn light_of_the_legion_gives_counters_to_white_creatures_when_it_dies() {
    let kill = CardDefinition::instant(OracleId::new("test-kill"), "Test Kill", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::Destroy(Objects::Target(0)),
    );
    let s = Scenario::new()
        .battlefield(P0, &[LIGHT_OF_THE_LEGION, HUNTED_WITNESS, GRIZZLY_BEARS])
        .card_in_hand(P1, kill)
        .active_player(P1)
        .build();
    let light = bf(&s, P0, &LIGHT_OF_THE_LEGION);
    let witness = bf(&s, P0, &HUNTED_WITNESS);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let card = s.find_in_hand_named(P1, "Test Kill").unwrap();
    let s = settle(
        &cast_from(
            &s,
            P1,
            card,
            vec![Target::Object(light)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(counters(&s, witness), 1);
    assert_eq!(counters(&s, bears), 0, "not white");
}

#[test]
fn light_of_the_legion_and_parhelion_patrol_mentor_a_weaker_attacker() {
    for card in [LIGHT_OF_THE_LEGION, PARHELION_PATROL] {
        let s = Scenario::new()
            .battlefield(P0, &[card.clone(), HUNTED_WITNESS])
            .step(Step::DeclareAttackers)
            .build();
        let mentor = bf(&s, P0, &card);
        let witness = bf(&s, P0, &HUNTED_WITNESS);
        assert!(s.has_keyword(mentor, Keyword::Flying));
        let s = attack(&s, P0, &[mentor, witness], P1);
        let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
            choose_targets(&s, P0, vec![Target::Object(witness)])
        } else {
            s
        };
        let s = settle(&s);
        assert_eq!(counters(&s, witness), 1);
    }
    let s = Scenario::new().battlefield(P0, &[PARHELION_PATROL]).build();
    assert!(s.has_keyword(bf(&s, P0, &PARHELION_PATROL), Keyword::Vigilance));
}
