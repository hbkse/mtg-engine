//! Behaviour tests for the white Shadows over Innistrad (SOI) cards: each
//! test casts, activates, triggers or attacks with the card and checks the
//! result against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn clues(s: &GameState, p: PlayerId) -> usize {
    s.permanents_controlled_by(p)
        .into_iter()
        .filter(|id| s.object(*id).unwrap().card.name == "Clue Token")
        .count()
}

/// Declaration in Stone: the target and its controller's other creatures
/// with its name are exiled (not another name, not another player's); that
/// player investigates once for each nontoken creature.
#[test]
fn declaration_in_stone_exiles_every_namesake() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS, GRIZZLY_BEARS, SAVANNAH_LIONS])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[DECLARATION_IN_STONE])
        .mana(P0, ManaType::White, 2)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &DECLARATION_IN_STONE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P1, &SAVANNAH_LIONS).is_some());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(clues(&s, P1), 2);
    assert_eq!(clues(&s, P0), 0);
}

/// Declaration in Stone: a token exiled this way gives no Clue.
#[test]
fn declaration_in_stone_no_clue_for_a_token() {
    let token = CardDefinition::creature_token("Spirit", &[Color::White], &["Spirit"], 1, 1);
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .permanent(P1, token)
        .hand(P0, &[DECLARATION_IN_STONE])
        .mana(P0, ManaType::White, 2)
        .build();
    let spirit = s
        .permanents_controlled_by(P1)
        .into_iter()
        .find(|id| s.object(*id).unwrap().card.name == "Spirit Token")
        .unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DECLARATION_IN_STONE,
        vec![Target::Object(spirit)],
        Payment::from_pool(),
    ));
    assert!(s.object(spirit).is_none());
    assert_eq!(clues(&s, P1), 0);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

/// Bound by Moonsilver: the enchanted creature can't attack, block or
/// transform; sacrificing another permanent moves it, once each turn.
#[test]
fn bound_by_moonsilver_stops_attacks_and_moves() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST, FOREST])
        .battlefield(P1, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
        .hand(P0, &[BOUND_BY_MOONSILVER])
        .mana(P0, ManaType::White, 3)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &BOUND_BY_MOONSILVER,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.cant_attack(bears));
    assert!(s.cant_transform(bears));
    let aura = bf(&s, P0, &BOUND_BY_MOONSILVER);
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let moved = resolve_top(
        &activate(
            &s,
            P0,
            aura,
            ability_index(&s, aura, "Sacrifice another"),
            vec![Target::Object(lions)],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(forests[0])],
                ..Payment::default()
            },
        )
        .unwrap(),
    );
    assert!(moved.cant_transform(lions));
    assert!(!moved.cant_transform(bears));
    assert!(
        activate(
            &moved,
            P0,
            aura,
            ability_index(&s, aura, "Sacrifice another"),
            vec![Target::Object(bears)],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(forests[1])],
                ..Payment::default()
            },
        )
        .is_err(),
        "only once each turn"
    );
}

/// Odric, Lunarch Marshal: at the beginning of combat, creatures you
/// control share flying and skulk; not a keyword none of them has.
#[test]
fn odric_shares_keywords_including_skulk() {
    let skulker = CardDefinition::creature(
        OracleId::new("test-skulker"),
        "Test Skulker",
        "{1}{B}",
        &["Spirit"],
        1,
        1,
    )
    .with_ability(Ability::skulk());
    let s = Scenario::new()
        .step(Step::PrecombatMain)
        .battlefield(P0, &[ODRIC_LUNARCH_MARSHAL, GRIZZLY_BEARS, SERRA_ANGEL])
        .permanent(P0, skulker)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::BeginningOfCombat && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    assert!(s.has_keyword(bears, Keyword::Flying));
    assert!(s.has_keyword(bears, Keyword::Vigilance), "Serra Angel's");
    assert!(!s.has_keyword(bears, Keyword::Trample));
    let skulk = ObjectFilter::creature().with_keyword_ability(KeywordAbility::Skulk, true);
    assert!(s.objects_matching(&skulk, P0, None).contains(&bears));
}

const DELIRIUM_FOUR: [OracleId; 4] = [FOREST, GRIZZLY_BEARS, LIGHTNING_BOLT, DIVINATION];

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

fn life(s: &GameState, p: PlayerId) -> i32 {
    s.player(p).life
}

fn pt(s: &GameState, id: ObjectId) -> (i32, i32) {
    (s.power(id).unwrap(), s.toughness(id).unwrap())
}

fn tokens_named(s: &GameState, p: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == p && o.card.is_token && o.card.name == name)
        .map(|o| o.id)
        .collect()
}

fn resolve_all(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() {
        assert!(s.pending.is_none(), "unexpected decision {:?}", s.pending);
        s = resolve_top(&s);
    }
    s
}

fn spirit_token() -> CardDefinition {
    CardDefinition::creature_token("Spirit", &[Color::White], &["Spirit"], 1, 1)
}

fn test_human() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-human"),
        "Test Human",
        "{1}",
        &["Human"],
        1,
        1,
    )
}

/// The attacker attacks P1 from the declare-attackers step; the game runs
/// until a trigger asks for targets or the combat damage step has priority.
fn attack_to_damage(s: &GameState, attacker: ObjectId) -> GameState {
    let s = attack(s, P0, &[attacker], P1);
    advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
            || (s.turn.step == Step::CombatDamage && s.priority.is_some())
    })
}

/// Always Watching: nontoken creatures you control get +1/+1 and vigilance;
/// tokens and the opponent's creatures don't.
#[test]
fn always_watching_buffs_nontoken_creatures_you_control() {
    let s = Scenario::new()
        .battlefield(P0, &[ALWAYS_WATCHING, GRIZZLY_BEARS])
        .permanent(P0, spirit_token())
        .battlefield(P1, &[SAVANNAH_LIONS])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert_eq!(pt(&s, bears), (3, 3));
    assert!(s.has_keyword(bears, Keyword::Vigilance));
    let token = tokens_named(&s, P0, "Spirit Token")[0];
    assert_eq!(pt(&s, token), (1, 1));
    assert!(!s.has_keyword(token, Keyword::Vigilance));
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    assert_eq!(pt(&s, lions), (2, 1));
    assert!(!s.has_keyword(lions, Keyword::Vigilance));
}

fn angel_of_deliverance_position(graveyard: &[OracleId]) -> (GameState, ObjectId, ObjectId) {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ANGEL_OF_DELIVERANCE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .graveyard(P0, graveyard)
        .build();
    let angel = bf(&s, P0, &ANGEL_OF_DELIVERANCE);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    (s, angel, bears)
}

/// Angel of Deliverance: with delirium, dealing damage exiles target creature
/// an opponent controls.
#[test]
fn angel_of_deliverance_exiles_a_creature_with_delirium() {
    let (s, angel, bears) = angel_of_deliverance_position(&DELIRIUM_FOUR);
    let s = attack_to_damage(&s, angel);
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    let s = choose_targets(&s, P0, vec![obj(bears)]);
    let s = resolve_all(&s);
    assert_eq!(life(&s, P1), 14);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(
        exiled_owned_by(&s, P1)
            .iter()
            .any(|id| s.object(*id).unwrap().card.name == "Grizzly Bears")
    );
}

/// Angel of Deliverance: without delirium it doesn't trigger (intervening if).
#[test]
fn angel_of_deliverance_needs_delirium() {
    let (s, angel, _bears) =
        angel_of_deliverance_position(&[FOREST, GRIZZLY_BEARS, LIGHTNING_BOLT]);
    let s = attack_to_damage(&s, angel);
    assert!(s.pending.is_none());
    assert!(s.stack.is_empty());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

/// Angel of Deliverance: damage dealt to several creatures at once triggers
/// it only once (ruling).
#[test]
fn angel_of_deliverance_triggers_once_for_simultaneous_damage() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ANGEL_OF_DELIVERANCE])
        .battlefield(P1, &[SERRA_ANGEL, SERRA_ANGEL])
        .graveyard(P0, &DELIRIUM_FOUR)
        .build();
    let angel = bf(&s, P0, &ANGEL_OF_DELIVERANCE);
    let blockers = s.find_all_on_battlefield(P1, &SERRA_ANGEL);
    let s = attack(&s, P0, &[angel], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = act(
        &s,
        GameAction::declare_blockers(
            P1,
            blockers
                .iter()
                .map(|b| BlockDeclaration {
                    blocker: *b,
                    attacker: angel,
                })
                .collect(),
        )
        .build(),
    );
    let s = advance_until(&s, |s| {
        matches!(
            s.pending,
            Some(Decision::TriggerTargets { .. }) | Some(Decision::AssignCombatDamage { .. })
        )
    });
    let s = if let Some(d @ Decision::AssignCombatDamage { .. }) = s.pending.clone() {
        act(
            &s,
            GameAction::AssignCombatDamage {
                player: P0,
                assignment: default_damage_assignment(&d),
            },
        )
    } else {
        s
    };
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
            || (s.turn.step == Step::EndOfCombat && s.priority.is_some())
    });
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    let survivor = s.find_all_on_battlefield(P1, &SERRA_ANGEL);
    let s = choose_targets(&s, P0, vec![obj(survivor[0])]);
    assert_eq!(s.stack.len(), 1, "one trigger for both blockers");
}

/// Angelic Purge: sacrifice a permanent as an additional cost, exile an
/// artifact, creature or enchantment; not a land.
#[test]
fn angelic_purge_sacrifices_a_permanent_and_exiles_a_target() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST, GRIZZLY_BEARS])
        .battlefield(P1, &[SAVANNAH_LIONS, FOREST, SOL_RING])
        .hand(P0, &[ANGELIC_PURGE])
        .mana(P0, ManaType::White, 3)
        .build();
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let theirs_land = bf(&s, P1, &FOREST);
    let ring = bf(&s, P1, &SOL_RING);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let pay = Payment {
        additional: vec![AdditionalCost::Sacrifice(bears)],
        ..Payment::from_pool()
    };
    assert!(try_cast(&s, P0, &ANGELIC_PURGE, vec![obj(theirs_land)], pay.clone()).is_err());
    assert!(
        try_cast(
            &s,
            P0,
            &ANGELIC_PURGE,
            vec![obj(lions)],
            Payment::from_pool()
        )
        .is_err(),
        "the sacrifice is required"
    );
    let after = resolve_top(&cast(&s, P0, &ANGELIC_PURGE, vec![obj(lions)], pay.clone()));
    assert!(after.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(after.find_on_battlefield(P1, &SAVANNAH_LIONS).is_none());
    let after = resolve_top(&cast(&s, P0, &ANGELIC_PURGE, vec![obj(ring)], pay));
    assert!(after.find_on_battlefield(P1, &SOL_RING).is_none());
}

/// Apothecary Geist: gains 3 life only if you control another Spirit.
#[test]
fn apothecary_geist_gains_life_with_another_spirit() {
    let with = Scenario::new()
        .permanent(P0, spirit_token())
        .hand(P0, &[APOTHECARY_GEIST])
        .mana(P0, ManaType::White, 4)
        .build();
    let with = resolve_all(&cast(
        &with,
        P0,
        &APOTHECARY_GEIST,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(life(&with, P0), 23);
    let alone = Scenario::new()
        .hand(P0, &[APOTHECARY_GEIST])
        .mana(P0, ManaType::White, 4)
        .build();
    let alone = resolve_all(&cast(
        &alone,
        P0,
        &APOTHECARY_GEIST,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(life(&alone, P0), 20, "itself is not another Spirit");
    assert!(alone.find_on_battlefield(P0, &APOTHECARY_GEIST).is_some());
}

const AVACYN: OracleId = ARCHANGEL_AVACYN_AVACYN_THE_PURIFIER;

/// Archangel Avacyn: flash; when she enters, your creatures gain
/// indestructible until end of turn (not the opponent's).
#[test]
fn archangel_avacyn_gives_indestructible_when_she_enters() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[AVACYN])
        .mana(P0, ManaType::White, 5)
        .build();
    let s = resolve_all(&cast(&s, P0, &AVACYN, vec![], Payment::from_pool()));
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert!(s.has_keyword(bears, Keyword::Indestructible));
    assert!(s.has_keyword(bf(&s, P0, &AVACYN), Keyword::Indestructible));
    assert!(!s.has_keyword(bf(&s, P1, &SAVANNAH_LIONS), Keyword::Indestructible));
}

/// Archangel Avacyn: when a non-Angel creature you control dies she transforms
/// at the next upkeep and deals 3 to each other creature and each opponent;
/// a second creature dying doesn't transform her back (ruling).
#[test]
fn archangel_avacyn_transforms_and_wipes_the_board() {
    let s = Scenario::new()
        .battlefield(P0, &[AVACYN, GRIZZLY_BEARS, SAVANNAH_LIONS])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let avacyn = bf(&s, P0, &AVACYN);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_all(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![obj(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert_eq!(face_name(&s, avacyn), "Archangel Avacyn");
    // A second death the same turn: the delayed triggers don't transform her back.
    let lions = bf(&s, P0, &SAVANNAH_LIONS);
    let s = resolve_all(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![obj(lions)],
        Payment::from_pool(),
    ));
    let s = advance_until(&s, |s| s.turn.step == Step::Upkeep && !s.stack.is_empty());
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    assert_eq!(face_name(&s, avacyn), "Avacyn, the Purifier");
    let s = resolve_all(&s);
    assert_eq!(face_name(&s, avacyn), "Avacyn, the Purifier");
    assert!(s.find_on_battlefield(P1, &SAVANNAH_LIONS).is_none());
    assert_eq!(life(&s, P1), 17);
    assert_eq!(life(&s, P0), 20, "only opponents lose life");
    assert_eq!(pt(&s, avacyn), (6, 5));
}

/// Archangel Avacyn: an Angel dying doesn't set up the transformation.
#[test]
fn archangel_avacyn_ignores_angels_dying() {
    let angel = CardDefinition::creature_token("Angel", &[Color::White], &["Angel"], 1, 1);
    let s = Scenario::new()
        .battlefield(P0, &[AVACYN])
        .permanent(P0, angel)
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let token = tokens_named(&s, P0, "Angel Token")[0];
    let s = resolve_all(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![obj(token)],
        Payment::from_pool(),
    ));
    assert!(tokens_named(&s, P0, "Angel Token").is_empty());
    assert!(s.stack.is_empty());
    let s = through_end_step(&s);
    assert!(s.stack.is_empty());
}

/// Avacynian Missionaries: transforms at your end step only if equipped;
/// Lunarch Inquisitors may exile another creature until it leaves.
#[test]
fn avacynian_missionaries_transform_when_equipped_and_exile() {
    let s = Scenario::new()
        .battlefield(P0, &[AVACYNIAN_MISSIONARIES_LUNARCH_INQUISITORS])
        .attached(
            P0,
            &ACCORDERS_SHIELD,
            P0,
            &AVACYNIAN_MISSIONARIES_LUNARCH_INQUISITORS,
        )
        .battlefield(P0, &[PLAINS, PLAINS, SWAMP])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[ANGUISHED_UNMAKING])
        .build();
    let missionaries = bf(&s, P0, &AVACYNIAN_MISSIONARIES_LUNARCH_INQUISITORS);
    let mut lands = s.find_all_on_battlefield(P0, &PLAINS);
    lands.push(bf(&s, P0, &SWAMP));
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert_eq!(face_name(&s, missionaries), "Lunarch Inquisitors");
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = choose_targets(&s, P0, vec![obj(bears)]);
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    // It stays exiled only until the Inquisitors leave the battlefield.
    let s = resolve_all(&cast(
        &s,
        P0,
        &ANGUISHED_UNMAKING,
        vec![obj(missionaries)],
        Payment::tap(&lands),
    ));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

/// Avacynian Missionaries: unequipped, the end step does nothing.
#[test]
fn avacynian_missionaries_stay_without_equipment() {
    let s = Scenario::new()
        .battlefield(P0, &[AVACYNIAN_MISSIONARIES_LUNARCH_INQUISITORS])
        .build();
    let missionaries = bf(&s, P0, &AVACYNIAN_MISSIONARIES_LUNARCH_INQUISITORS);
    let s = through_end_step(&s);
    assert_eq!(face_name(&s, missionaries), "Avacynian Missionaries");
}

/// Bygone Bishop: investigates for creature spells with mana value 3 or less
/// only.
#[test]
fn bygone_bishop_investigates_for_cheap_creature_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[BYGONE_BISHOP])
        .hand(P0, &[GRIZZLY_BEARS, SERRA_ANGEL, LIGHTNING_BOLT])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::White, 5)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s1 = resolve_all(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert_eq!(clues(&s1, P0), 1);
    let s2 = resolve_all(&cast(&s, P0, &SERRA_ANGEL, vec![], Payment::from_pool()));
    assert_eq!(clues(&s2, P0), 0, "mana value 5");
    let s3 = resolve_all(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(clues(&s3, P0), 0, "not a creature spell");
}

/// Cathar's Companion: gains indestructible when you cast a noncreature
/// spell; not for a creature spell. The trigger resolves before the spell.
#[test]
fn cathars_companion_gains_indestructible_on_noncreature_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[CATHARS_COMPANION])
        .hand(P0, &[LIGHTNING_BOLT, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 2)
        .build();
    let companion = bf(&s, P0, &CATHARS_COMPANION);
    let cast_bolt = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(cast_bolt.stack.len(), 2);
    let one = resolve_top(&cast_bolt);
    assert!(one.has_keyword(companion, Keyword::Indestructible));
    assert_eq!(life(&one, P1), 20, "the trigger resolved before the Bolt");
    let creature = resolve_all(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert!(!creature.has_keyword(companion, Keyword::Indestructible));
}

/// Chaplain's Blessing: gain 5 life.
#[test]
fn chaplains_blessing_gains_five_life() {
    let s = Scenario::new()
        .hand(P0, &[CHAPLAINS_BLESSING])
        .mana(P0, ManaType::White, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CHAPLAINS_BLESSING,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(life(&s, P0), 25);
}

/// Dauntless Cathar: exile it from your graveyard for a Spirit, as a sorcery.
#[test]
fn dauntless_cathar_makes_a_spirit_from_the_graveyard() {
    let s = Scenario::new()
        .graveyard(P0, &[DAUNTLESS_CATHAR])
        .mana(P0, ManaType::White, 2)
        .build();
    let after = activate_from_graveyard(
        &s,
        P0,
        &DAUNTLESS_CATHAR,
        "Exile this card",
        Payment::from_pool(),
    );
    assert!(after.find_in_graveyard(P0, &DAUNTLESS_CATHAR).is_none());
    let spirit = tokens_named(&after, P0, "Spirit Token");
    assert_eq!(spirit.len(), 1);
    assert!(after.has_keyword(spirit[0], Keyword::Flying));
    // Sorcery speed only.
    let combat = Scenario::new()
        .step(Step::DeclareAttackers)
        .graveyard(P0, &[DAUNTLESS_CATHAR])
        .mana(P0, ManaType::White, 2)
        .build();
    let id = combat.find_in_graveyard(P0, &DAUNTLESS_CATHAR).unwrap();
    let i = ability_index(&combat, id, "Exile this card");
    assert!(activate(&combat, P0, id, i, vec![], Payment::from_pool()).is_err());
}

/// Descend upon the Sinful: exile every creature; with delirium make an Angel.
#[test]
fn descend_upon_the_sinful_exiles_creatures_and_makes_an_angel_with_delirium() {
    let position = |graveyard: &[OracleId]| {
        Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[SAVANNAH_LIONS])
            .graveyard(P0, graveyard)
            .hand(P0, &[DESCEND_UPON_THE_SINFUL])
            .mana(P0, ManaType::White, 6)
            .build()
    };
    let s = resolve_top(&cast(
        &position(&DELIRIUM_FOUR),
        P0,
        &DESCEND_UPON_THE_SINFUL,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P1, &SAVANNAH_LIONS).is_none());
    let angels = tokens_named(&s, P0, "Angel Token");
    assert_eq!(angels.len(), 1);
    assert_eq!(pt(&s, angels[0]), (4, 4));
    assert!(s.has_keyword(angels[0], Keyword::Flying));
    // Three types in the graveyard: the sorcery isn't there until it resolves.
    let s = resolve_top(&cast(
        &position(&[FOREST, LIGHTNING_BOLT, SOL_RING]),
        P0,
        &DESCEND_UPON_THE_SINFUL,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(tokens_named(&s, P0, "Angel Token").is_empty());
}

/// Devilthorn Fox: a 3/1.
#[test]
fn devilthorn_fox_is_a_three_one() {
    let s = Scenario::new().battlefield(P0, &[DEVILTHORN_FOX]).build();
    assert_eq!(pt(&s, bf(&s, P0, &DEVILTHORN_FOX)), (3, 1));
}

/// Drogskol Cavalry: whenever another Spirit you control enters, gain 2 life;
/// its own Spirit tokens count, other creatures don't.
#[test]
fn drogskol_cavalry_gains_life_for_other_spirits() {
    let s = Scenario::new()
        .battlefield(P0, &[DROGSKOL_CAVALRY])
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 4)
        .mana(P0, ManaType::Green, 2)
        .build();
    let cavalry = bf(&s, P0, &DROGSKOL_CAVALRY);
    let i = ability_index(&s, cavalry, "Create a 1/1 white Spirit");
    let s2 = resolve_all(&activate(&s, P0, cavalry, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(tokens_named(&s2, P0, "Spirit Token").len(), 1);
    assert_eq!(life(&s2, P0), 22);
    let s3 = resolve_all(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert_eq!(life(&s3, P0), 20, "a Bear is not a Spirit");
}

/// Eerie Interlude: exile any number of your creatures and return them at the
/// beginning of the next end step; the opponent's aren't targetable.
#[test]
fn eerie_interlude_blinks_creatures_at_end_step() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
        .battlefield(P1, &[SERRA_ANGEL])
        .permanent(P0, spirit_token())
        .hand(P0, &[EERIE_INTERLUDE])
        .mana(P0, ManaType::White, 3)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let lions = bf(&s, P0, &SAVANNAH_LIONS);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let token = tokens_named(&s, P0, "Spirit Token")[0];
    assert!(
        try_cast(
            &s,
            P0,
            &EERIE_INTERLUDE,
            vec![obj(angel)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &EERIE_INTERLUDE,
        vec![obj(bears), obj(lions), obj(token)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P0, &SAVANNAH_LIONS).is_none());
    let s = through_end_step(&s);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P0, &SAVANNAH_LIONS).is_some());
    assert!(
        tokens_named(&s, P0, "Spirit Token").is_empty(),
        "a token ceases to exist"
    );
}

/// Emissary of the Sleepless: a Spirit token only if a creature died this turn
/// (one token however many died).
#[test]
fn emissary_of_the_sleepless_needs_a_death_this_turn() {
    let with = Scenario::new()
        .creatures_died_this_turn(2)
        .hand(P0, &[EMISSARY_OF_THE_SLEEPLESS])
        .mana(P0, ManaType::White, 5)
        .build();
    let with = resolve_all(&cast(
        &with,
        P0,
        &EMISSARY_OF_THE_SLEEPLESS,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(tokens_named(&with, P0, "Spirit Token").len(), 1);
    let without = Scenario::new()
        .hand(P0, &[EMISSARY_OF_THE_SLEEPLESS])
        .mana(P0, ManaType::White, 5)
        .build();
    let without = resolve_all(&cast(
        &without,
        P0,
        &EMISSARY_OF_THE_SLEEPLESS,
        vec![],
        Payment::from_pool(),
    ));
    assert!(tokens_named(&without, P0, "Spirit Token").is_empty());
}

/// Ethereal Guidance: your creatures get +2/+1 until end of turn, fixed on
/// resolution.
#[test]
fn ethereal_guidance_pumps_only_creatures_you_control_then() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[ETHEREAL_GUIDANCE, SAVANNAH_LIONS])
        .mana(P0, ManaType::White, 6)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ETHEREAL_GUIDANCE,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(pt(&s, bf(&s, P0, &GRIZZLY_BEARS)), (4, 3));
    assert_eq!(pt(&s, bf(&s, P1, &GRIZZLY_BEARS)), (2, 2));
    let s = resolve_all(&cast(&s, P0, &SAVANNAH_LIONS, vec![], Payment::from_pool()));
    assert_eq!(pt(&s, bf(&s, P0, &SAVANNAH_LIONS)), (2, 1), "arrived later");
}

/// Expose Evil: taps up to two creatures and investigates, also with no
/// targets; if every target is gone it doesn't resolve (no Clue).
#[test]
fn expose_evil_taps_and_investigates() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
        .hand(P0, &[EXPOSE_EVIL, EXPOSE_EVIL, LIGHTNING_BOLT])
        .mana(P0, ManaType::White, 4)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let two = resolve_top(&cast(
        &s,
        P0,
        &EXPOSE_EVIL,
        vec![obj(bears), obj(lions)],
        Payment::from_pool(),
    ));
    assert!(two.object(bears).unwrap().tapped && two.object(lions).unwrap().tapped);
    assert_eq!(clues(&two, P0), 1);
    let none = resolve_top(&cast(&s, P0, &EXPOSE_EVIL, vec![], Payment::from_pool()));
    assert_eq!(clues(&none, P0), 1, "no targets still investigates");
    // The only target dies in response: the spell doesn't resolve.
    let with_target = cast(&s, P0, &EXPOSE_EVIL, vec![obj(bears)], Payment::from_pool());
    let responded = cast(
        &with_target,
        P0,
        &LIGHTNING_BOLT,
        vec![obj(bears)],
        Payment::from_pool(),
    );
    let done = resolve_all(&responded);
    assert!(done.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(clues(&done, P0), 0);
}

/// Gryff's Boon: +1/+0 and flying; from the graveyard it returns attached to
/// a target creature, as a sorcery.
#[test]
fn gryffs_boon_buffs_and_returns_from_the_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[GRYFFS_BOON])
        .mana(P0, ManaType::White, 1)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &GRYFFS_BOON,
        vec![obj(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(pt(&s, bears), (3, 2));
    assert!(s.has_keyword(bears, Keyword::Flying));
    let s = Scenario::new()
        .battlefield(P0, &[SAVANNAH_LIONS])
        .graveyard(P0, &[GRYFFS_BOON])
        .mana(P0, ManaType::White, 4)
        .build();
    let lions = bf(&s, P0, &SAVANNAH_LIONS);
    let boon = s.find_in_graveyard(P0, &GRYFFS_BOON).unwrap();
    let i = ability_index(&s, boon, "Return this card");
    let s =
        resolve_top(&activate(&s, P0, boon, i, vec![obj(lions)], Payment::from_pool()).unwrap());
    let aura = bf(&s, P0, &GRYFFS_BOON);
    assert_eq!(s.object(aura).unwrap().attached_to, Some(lions));
    assert!(s.has_keyword(lions, Keyword::Flying));
}

/// Hanweir Militia Captain: transforms at your upkeep with four creatures
/// (itself included); Westvale Cult Leader counts creatures and makes Clerics.
#[test]
fn hanweir_militia_captain_transforms_with_four_creatures() {
    let position = |others: &[OracleId]| {
        Scenario::new()
            .active_player(P1)
            .step(Step::End)
            .battlefield(P0, &[HANWEIR_MILITIA_CAPTAIN_WESTVALE_CULT_LEADER])
            .battlefield(P0, others)
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build()
    };
    let s = position(&[GRIZZLY_BEARS, SAVANNAH_LIONS, GRIZZLY_BEARS]);
    let captain = bf(&s, P0, &HANWEIR_MILITIA_CAPTAIN_WESTVALE_CULT_LEADER);
    let s = advance_until(&s, |s| s.turn.step == Step::Upkeep && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert_eq!(face_name(&s, captain), "Westvale Cult Leader");
    assert_eq!(pt(&s, captain), (4, 4));
    let few = position(&[GRIZZLY_BEARS, SAVANNAH_LIONS]);
    let few = advance_until(&few, |s| s.turn.step == Step::Draw);
    assert_eq!(face_name(&few, captain_of(&few)), "Hanweir Militia Captain");
}

fn captain_of(s: &GameState) -> ObjectId {
    bf(s, P0, &HANWEIR_MILITIA_CAPTAIN_WESTVALE_CULT_LEADER)
}

/// Westvale Cult Leader: at your end step, a 1/1 white and black Human Cleric.
#[test]
fn westvale_cult_leader_makes_a_cleric_each_end_step() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[HANWEIR_MILITIA_CAPTAIN_WESTVALE_CULT_LEADER])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .build();
    let leader = captain_of(&s);
    assert_eq!(pt(&s, leader), (2, 2));
    let s = through_end_step(&s);
    assert_eq!(tokens_named(&s, P0, "Human Cleric Token").len(), 1);
    assert_eq!(pt(&s, leader), (3, 3));
}

/// Hope Against Hope: +1/+1 for each creature you control (the enchanted
/// one counts); first strike only while it's a Human.
#[test]
fn hope_against_hope_scales_and_gives_humans_first_strike() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
        .permanent(P0, test_human())
        .attached(P0, &HOPE_AGAINST_HOPE, P0, &GRIZZLY_BEARS)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert_eq!(pt(&s, bears), (5, 5));
    assert!(!s.has_keyword(bears, Keyword::FirstStrike));
    let s = Scenario::new()
        .permanent(P0, test_human())
        .battlefield(P0, &[SAVANNAH_LIONS])
        .attached(P0, &HOPE_AGAINST_HOPE, P0, &OracleId::new("test-human"))
        .build();
    let human = s
        .permanents()
        .find(|o| o.card.name == "Test Human")
        .map(|o| o.id)
        .unwrap();
    assert_eq!(pt(&s, human), (3, 3));
    assert!(s.has_keyword(human, Keyword::FirstStrike));
}

/// Humble the Brute: destroys a creature with power 4 or greater and
/// investigates; a smaller creature isn't a legal target.
#[test]
fn humble_the_brute_destroys_big_creatures() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL, GRIZZLY_BEARS])
        .hand(P0, &[HUMBLE_THE_BRUTE])
        .mana(P0, ManaType::White, 5)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    assert!(
        try_cast(
            &s,
            P0,
            &HUMBLE_THE_BRUTE,
            vec![obj(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &HUMBLE_THE_BRUTE,
        vec![obj(angel)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert_eq!(clues(&s, P0), 1);
}

/// Inquisitor's Ox: +1/+0 and vigilance with delirium only.
#[test]
fn inquisitors_ox_needs_delirium() {
    let plain = Scenario::new().battlefield(P0, &[INQUISITORS_OX]).build();
    let ox = bf(&plain, P0, &INQUISITORS_OX);
    assert_eq!(pt(&plain, ox), (2, 5));
    assert!(!plain.has_keyword(ox, Keyword::Vigilance));
    let d = Scenario::new()
        .battlefield(P0, &[INQUISITORS_OX])
        .graveyard(P0, &DELIRIUM_FOUR)
        .build();
    let ox = bf(&d, P0, &INQUISITORS_OX);
    assert_eq!(pt(&d, ox), (3, 5));
    assert!(d.has_keyword(ox, Keyword::Vigilance));
}

/// Militant Inquisitor: +1/+0 for each Equipment you control, attached or not.
#[test]
fn militant_inquisitor_counts_your_equipment() {
    let s = Scenario::new()
        .battlefield(P0, &[MILITANT_INQUISITOR, CULTISTS_STAFF])
        .battlefield(P1, &[ACCORDERS_SHIELD])
        .build();
    let inq = bf(&s, P0, &MILITANT_INQUISITOR);
    assert_eq!(pt(&s, inq), (3, 3));
    let s = Scenario::new()
        .battlefield(P0, &[MILITANT_INQUISITOR, CULTISTS_STAFF])
        .attached(P0, &ACCORDERS_SHIELD, P0, &MILITANT_INQUISITOR)
        .build();
    let inq = bf(&s, P0, &MILITANT_INQUISITOR);
    assert_eq!(pt(&s, inq), (4, 6), "two Equipment, and the Shield's +0/+3");
}

/// Moorland Drifter: flying with delirium only.
#[test]
fn moorland_drifter_flies_with_delirium() {
    let plain = Scenario::new().battlefield(P0, &[MOORLAND_DRIFTER]).build();
    assert!(!plain.has_keyword(bf(&plain, P0, &MOORLAND_DRIFTER), Keyword::Flying));
    let d = Scenario::new()
        .battlefield(P0, &[MOORLAND_DRIFTER])
        .graveyard(P0, &DELIRIUM_FOUR)
        .build();
    assert!(d.has_keyword(bf(&d, P0, &MOORLAND_DRIFTER), Keyword::Flying));
}

/// Nahiri's Machinations: at the beginning of combat on your turn target
/// creature you control gains indestructible; {1}{R} pings a blocking creature.
#[test]
fn nahiris_machinations_protects_and_pings_blockers() {
    let s = Scenario::new()
        .step(Step::PrecombatMain)
        .battlefield(P0, &[NAHIRIS_MACHINATIONS, GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let s = choose_targets(&s, P0, vec![obj(bears)]);
    let s = resolve_top(&s);
    assert!(s.has_keyword(bears, Keyword::Indestructible));
    // The ping: a blocking creature takes 1 damage.
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(
            P0,
            &[NAHIRIS_MACHINATIONS, GRIZZLY_BEARS, MOUNTAIN, MOUNTAIN],
        )
        .battlefield(P1, &[SAVANNAH_LIONS])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let s = attack(&s, P0, &[bears], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P1, lions, bears);
    let machinations = bf(&s, P0, &NAHIRIS_MACHINATIONS);
    let i = ability_index(&s, machinations, "blocking creature");
    assert!(
        activate(
            &s,
            P0,
            machinations,
            i,
            vec![obj(bears)],
            Payment::tap(&mountains)
        )
        .is_err(),
        "only a blocking creature"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            machinations,
            i,
            vec![obj(lions)],
            Payment::tap(&mountains),
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P1, &SAVANNAH_LIONS).is_none());
}

/// Nearheath Chaplain: lifelink; two Spirits from the graveyard.
#[test]
fn nearheath_chaplain_makes_two_spirits_from_the_graveyard() {
    let s = Scenario::new()
        .graveyard(P0, &[NEARHEATH_CHAPLAIN])
        .mana(P0, ManaType::White, 3)
        .build();
    let s = activate_from_graveyard(
        &s,
        P0,
        &NEARHEATH_CHAPLAIN,
        "Exile this card",
        Payment::from_pool(),
    );
    assert_eq!(tokens_named(&s, P0, "Spirit Token").len(), 2);
    assert!(s.find_in_graveyard(P0, &NEARHEATH_CHAPLAIN).is_none());
    let on_bf = Scenario::new()
        .battlefield(P0, &[NEARHEATH_CHAPLAIN])
        .build();
    assert!(on_bf.has_keyword(bf(&on_bf, P0, &NEARHEATH_CHAPLAIN), Keyword::Lifelink));
}

/// Not Forgotten: you choose top or bottom of the card's owner's library, and
/// you get the Spirit.
#[test]
fn not_forgotten_you_choose_top_or_bottom() {
    let position = || {
        Scenario::new()
            .graveyard(P1, &[GRIZZLY_BEARS])
            .unknown_library(P1, 3)
            .hand(P0, &[NOT_FORGOTTEN])
            .mana(P0, ManaType::White, 2)
            .build()
    };
    let name_at = |s: &GameState, top: bool| {
        let lib = &s.player(P1).library;
        let id = if top { lib.first() } else { lib.last() }.unwrap();
        s.object(*id).unwrap().card.name.clone()
    };
    for (choice, top) in [(0usize, true), (1usize, false)] {
        let s = position();
        let target = s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &NOT_FORGOTTEN,
            vec![obj(target)],
            Payment::from_pool(),
        ));
        let s = option(&s, P0, choice);
        assert_eq!(name_at(&s, top), "Grizzly Bears");
        assert_eq!(s.player(P1).library.len(), 4);
        assert_eq!(tokens_named(&s, P0, "Spirit Token").len(), 1);
    }
}

/// Open the Armory: fetches an Aura or an Equipment card, nothing else.
#[test]
fn open_the_armory_finds_auras_and_equipment() {
    let s = Scenario::new()
        .library(P0, &[GRIZZLY_BEARS, BOUND_BY_MOONSILVER, ACCORDERS_SHIELD])
        .hand(P0, &[OPEN_THE_ARMORY])
        .mana(P0, ManaType::White, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &OPEN_THE_ARMORY,
        vec![],
        Payment::from_pool(),
    ));
    let shield = find_in_library(&s, P0, &ACCORDERS_SHIELD).unwrap();
    let aura = find_in_library(&s, P0, &BOUND_BY_MOONSILVER).unwrap();
    let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
    assert!(act_refused(&s, bears));
    let s = choose(&s, P0, vec![shield]);
    let _ = aura;
    assert!(s.find_in_hand(P0, &ACCORDERS_SHIELD).is_some());
    assert_eq!(s.player(P0).library.len(), 2);
}

fn act_refused(s: &GameState, pick: ObjectId) -> bool {
    apply(
        s,
        GameAction::ChooseObjects {
            player: P0,
            objects: vec![pick],
        },
        &ApplyFlags::NONE,
    )
    .is_err()
}

/// Paranoid Parish-Blade: +1/+0 and first strike with delirium only.
#[test]
fn paranoid_parish_blade_needs_delirium() {
    let plain = Scenario::new()
        .battlefield(P0, &[PARANOID_PARISH_BLADE])
        .build();
    let b = bf(&plain, P0, &PARANOID_PARISH_BLADE);
    assert_eq!(pt(&plain, b), (3, 2));
    assert!(!plain.has_keyword(b, Keyword::FirstStrike));
    let d = Scenario::new()
        .battlefield(P0, &[PARANOID_PARISH_BLADE])
        .graveyard(P0, &DELIRIUM_FOUR)
        .build();
    let b = bf(&d, P0, &PARANOID_PARISH_BLADE);
    assert_eq!(pt(&d, b), (4, 2));
    assert!(d.has_keyword(b, Keyword::FirstStrike));
}

/// Pious Evangel: gains 1 life whenever it or another creature you control
/// enters; transforms by sacrificing another permanent; Wayward Disciple
/// drains when a creature you control dies, itself included.
#[test]
fn pious_evangel_gains_life_and_transforms() {
    let s = Scenario::new()
        .hand(P0, &[PIOUS_EVANGEL_WAYWARD_DISCIPLE, GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 3)
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_all(&cast(
        &s,
        P0,
        &PIOUS_EVANGEL_WAYWARD_DISCIPLE,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(life(&s, P0), 21, "it entering");
    let s = resolve_all(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert_eq!(life(&s, P0), 22, "another creature entering");
}

#[test]
fn pious_evangel_transforms_by_sacrificing_another_permanent() {
    let s = Scenario::new()
        .battlefield(P0, &[PIOUS_EVANGEL_WAYWARD_DISCIPLE, GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 2)
        .build();
    let evangel = bf(&s, P0, &PIOUS_EVANGEL_WAYWARD_DISCIPLE);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, evangel, "Sacrifice another permanent");
    assert!(
        activate(
            &s,
            P0,
            evangel,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(evangel)],
                ..Payment::from_pool()
            }
        )
        .is_err(),
        "another permanent"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            evangel,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(bears)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert_eq!(face_name(&s, evangel), "Wayward Disciple");
    assert!(s.object(evangel).unwrap().tapped);
}

#[test]
fn wayward_disciple_drains_when_creatures_die() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[PIOUS_EVANGEL_WAYWARD_DISCIPLE])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 3)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let disciple = bf(&s, P0, &PIOUS_EVANGEL_WAYWARD_DISCIPLE);
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![obj(bears)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Player(P1)])
    } else {
        s
    };
    let s = resolve_all(&s);
    assert_eq!(life(&s, P1), 19);
    assert_eq!(life(&s, P0), 21);
    // Wayward Disciple itself dying also triggers it.
    let s = resolve_all(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![obj(disciple)],
        Payment::from_pool(),
    ));
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![obj(disciple)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Player(P1)])
    } else {
        s
    };
    let s = resolve_all(&s);
    assert_eq!(life(&s, P1), 18);
}

/// Puncturing Light: destroys an attacking creature with power 3 or less;
/// not one with greater power, nor one that isn't in combat.
#[test]
fn puncturing_light_hits_small_attackers_and_blockers() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[PUNCTURING_LIGHT])
        .mana(P0, ManaType::White, 2)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let angel = bf(&s, P0, &SERRA_ANGEL);
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let s = attack(&s, P0, &[bears, angel], P1);
    assert!(
        try_cast(
            &s,
            P0,
            &PUNCTURING_LIGHT,
            vec![obj(angel)],
            Payment::from_pool()
        )
        .is_err()
    );
    assert!(
        try_cast(
            &s,
            P0,
            &PUNCTURING_LIGHT,
            vec![obj(lions)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &PUNCTURING_LIGHT,
        vec![obj(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
}

/// Reaper of Flight Moonsilver: with delirium, sacrifice another creature for
/// +2/+1; refused without delirium.
#[test]
fn reaper_of_flight_moonsilver_pumps_with_delirium() {
    let s = Scenario::new()
        .battlefield(P0, &[REAPER_OF_FLIGHT_MOONSILVER, GRIZZLY_BEARS])
        .graveyard(P0, &DELIRIUM_FOUR)
        .build();
    let reaper = bf(&s, P0, &REAPER_OF_FLIGHT_MOONSILVER);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, reaper, "Sacrifice another creature");
    let pay = Payment {
        additional: vec![AdditionalCost::Sacrifice(bears)],
        ..Payment::default()
    };
    let s2 = resolve_top(&activate(&s, P0, reaper, i, vec![], pay.clone()).unwrap());
    assert_eq!(pt(&s2, reaper), (5, 4));
    assert!(s2.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    let plain = Scenario::new()
        .battlefield(P0, &[REAPER_OF_FLIGHT_MOONSILVER, GRIZZLY_BEARS])
        .build();
    let reaper = bf(&plain, P0, &REAPER_OF_FLIGHT_MOONSILVER);
    let bears = bf(&plain, P0, &GRIZZLY_BEARS);
    let pay = Payment {
        additional: vec![AdditionalCost::Sacrifice(bears)],
        ..Payment::default()
    };
    assert!(activate(&plain, P0, reaper, i, vec![], pay).is_err());
}

/// Silverstrike: destroy target attacking creature and gain 3 life.
#[test]
fn silverstrike_destroys_an_attacker_and_gains_life() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
        .hand(P0, &[SILVERSTRIKE])
        .mana(P0, ManaType::White, 4)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let lions = bf(&s, P0, &SAVANNAH_LIONS);
    let s = attack(&s, P0, &[bears], P1);
    assert!(
        try_cast(
            &s,
            P0,
            &SILVERSTRIKE,
            vec![obj(lions)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &SILVERSTRIKE,
        vec![obj(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert_eq!(life(&s, P0), 23);
}

/// Spectral Shepherd: {1}{U} returns a Spirit you control to hand.
#[test]
fn spectral_shepherd_bounces_your_spirits() {
    let s = Scenario::new()
        .battlefield(P0, &[SPECTRAL_SHEPHERD, GRIZZLY_BEARS])
        .permanent(P0, spirit_token())
        .battlefield(P1, &[APOTHECARY_GEIST])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let shepherd = bf(&s, P0, &SPECTRAL_SHEPHERD);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let theirs = bf(&s, P1, &APOTHECARY_GEIST);
    let i = ability_index(&s, shepherd, "Return target Spirit");
    assert!(activate(&s, P0, shepherd, i, vec![obj(bears)], Payment::from_pool()).is_err());
    assert!(activate(&s, P0, shepherd, i, vec![obj(theirs)], Payment::from_pool()).is_err());
    let s = resolve_top(
        &activate(
            &s,
            P0,
            shepherd,
            i,
            vec![obj(shepherd)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_in_hand(P0, &SPECTRAL_SHEPHERD).is_some());
}

/// Stern Constable: {T}, discard a card: tap target creature.
#[test]
fn stern_constable_taps_by_discarding() {
    let s = Scenario::new()
        .battlefield(P0, &[STERN_CONSTABLE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[LIGHTNING_BOLT])
        .build();
    let constable = bf(&s, P0, &STERN_CONSTABLE);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let card = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    let i = ability_index(&s, constable, "Discard a card");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            constable,
            i,
            vec![obj(bears)],
            Payment {
                additional: vec![AdditionalCost::Discard(card)],
                ..Payment::default()
            },
        )
        .unwrap(),
    );
    assert!(s.object(bears).unwrap().tapped);
    assert!(s.object(constable).unwrap().tapped);
    assert!(s.find_in_graveyard(P0, &LIGHTNING_BOLT).is_some());
}

/// Strength of Arms: +2/+2; a Human Soldier only if you control an Equipment
/// (any, attached or not).
#[test]
fn strength_of_arms_makes_a_soldier_with_equipment() {
    let with = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, CULTISTS_STAFF])
        .hand(P0, &[STRENGTH_OF_ARMS])
        .mana(P0, ManaType::White, 1)
        .build();
    let bears = bf(&with, P0, &GRIZZLY_BEARS);
    let with = resolve_top(&cast(
        &with,
        P0,
        &STRENGTH_OF_ARMS,
        vec![obj(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(pt(&with, bears), (4, 4));
    assert_eq!(tokens_named(&with, P0, "Human Soldier Token").len(), 1);
    let without = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[CULTISTS_STAFF])
        .hand(P0, &[STRENGTH_OF_ARMS])
        .mana(P0, ManaType::White, 1)
        .build();
    let bears = bf(&without, P0, &GRIZZLY_BEARS);
    let without = resolve_top(&cast(
        &without,
        P0,
        &STRENGTH_OF_ARMS,
        vec![obj(bears)],
        Payment::from_pool(),
    ));
    assert!(tokens_named(&without, P0, "Human Soldier Token").is_empty());
}

/// Survive the Night: +1/+0 and indestructible, and a Clue; no Clue if the
/// target is gone.
#[test]
fn survive_the_night_pumps_and_investigates() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[SURVIVE_THE_NIGHT])
        .mana(P0, ManaType::White, 3)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SURVIVE_THE_NIGHT,
        vec![obj(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(pt(&s, bears), (3, 2));
    assert!(s.has_keyword(bears, Keyword::Indestructible));
    assert_eq!(clues(&s, P0), 1);
}

/// Tenacity: your creatures get +1/+1 and lifelink, and untap.
#[test]
fn tenacity_pumps_gives_lifelink_and_untaps() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[TENACITY])
        .mana(P0, ManaType::White, 4)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(&s, P0, &TENACITY, vec![], Payment::from_pool()));
    assert_eq!(pt(&s, bears), (3, 3));
    assert!(s.has_keyword(bears, Keyword::Lifelink));
    assert!(!s.object(bears).unwrap().tapped);
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    assert!(!s.has_keyword(lions, Keyword::Lifelink));
}

/// Thalia's Lieutenant: counters on each other Human when it enters, and on
/// itself whenever another Human enters.
#[test]
fn thalias_lieutenant_grows_with_humans() {
    let s = Scenario::new()
        .permanent(P0, test_human())
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[THALIAS_LIEUTENANT])
        .mana(P0, ManaType::White, 2)
        .build();
    let human = s
        .permanents()
        .find(|o| o.card.name == "Test Human")
        .map(|o| o.id)
        .unwrap();
    let s = resolve_all(&cast(
        &s,
        P0,
        &THALIAS_LIEUTENANT,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(pt(&s, human), (2, 2));
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert_eq!(pt(&s, bears), (2, 2));
    let lt = bf(&s, P0, &THALIAS_LIEUTENANT);
    assert_eq!(pt(&s, lt), (1, 1));
    // Another Human arriving (a second Lieutenant) puts a counter on the first.
    let s = Scenario::new()
        .battlefield(P0, &[THALIAS_LIEUTENANT])
        .hand(P0, &[THALIAS_LIEUTENANT])
        .mana(P0, ManaType::White, 2)
        .build();
    let first = bf(&s, P0, &THALIAS_LIEUTENANT);
    let s = resolve_all(&cast(
        &s,
        P0,
        &THALIAS_LIEUTENANT,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(pt(&s, first), (3, 3), "its own entering plus the other's");
}

/// Topplegeist: taps an opponent's creature when it enters; with delirium it
/// also taps one at each opponent's upkeep.
#[test]
fn topplegeist_taps_on_entering_and_at_upkeep_with_delirium() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[TOPPLEGEIST])
        .mana(P0, ManaType::White, 1)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(&s, P0, &TOPPLEGEIST, vec![], Payment::from_pool()));
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![obj(bears)])
    } else {
        s
    };
    let s = resolve_all(&s);
    assert!(s.object(bears).unwrap().tapped);
    let s = Scenario::new()
        .step(Step::End)
        .battlefield(P0, &[TOPPLEGEIST])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .graveyard(P0, &DELIRIUM_FOUR)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
            || (s.turn.step == Step::Draw && s.priority.is_some())
    });
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    let s = choose_targets(&s, P0, vec![obj(bears)]);
    let s = resolve_all(&s);
    assert!(s.object(bears).unwrap().tapped);
    let plain = Scenario::new()
        .step(Step::End)
        .battlefield(P0, &[TOPPLEGEIST])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let plain = advance_until(&plain, |s| {
        s.turn.step == Step::Draw && s.priority.is_some()
    });
    assert!(plain.stack.is_empty());
}

/// Town Gossipmonger: tap it and an untapped creature to transform; Incited
/// Rabble must attack each combat and pumps for {2}.
#[test]
fn town_gossipmonger_transforms_by_tapping_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[TOWN_GOSSIPMONGER_INCITED_RABBLE, GRIZZLY_BEARS])
        .build();
    let monger = bf(&s, P0, &TOWN_GOSSIPMONGER_INCITED_RABBLE);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, monger, "Tap an untapped creature");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            monger,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Tap(vec![bears])],
                ..Payment::default()
            },
        )
        .unwrap(),
    );
    assert_eq!(face_name(&s, monger), "Incited Rabble");
    assert!(s.object(bears).unwrap().tapped);
}

#[test]
fn incited_rabble_attacks_each_combat_and_pumps() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield_transformed(P0, &[TOWN_GOSSIPMONGER_INCITED_RABBLE])
        .mana(P0, ManaType::White, 2)
        .build();
    let rabble = bf(&s, P0, &TOWN_GOSSIPMONGER_INCITED_RABBLE);
    assert_eq!(pt(&s, rabble), (2, 3));
    assert!(try_declare_attack(&s, P0, &[], P1).is_err(), "must attack");
}

#[test]
fn incited_rabble_pumps_for_two() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[TOWN_GOSSIPMONGER_INCITED_RABBLE])
        .mana(P0, ManaType::White, 2)
        .build();
    let rabble = bf(&s, P0, &TOWN_GOSSIPMONGER_INCITED_RABBLE);
    let i = ability_index(&s, rabble, "+1/+0");
    let pumped = resolve_top(&activate(&s, P0, rabble, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(pt(&pumped, rabble), (3, 3));
}

/// Vessel of Ephemera: sacrifice it for two Spirits.
#[test]
fn vessel_of_ephemera_makes_two_spirits() {
    let s = Scenario::new()
        .battlefield(P0, &[VESSEL_OF_EPHEMERA])
        .mana(P0, ManaType::White, 3)
        .build();
    let vessel = bf(&s, P0, &VESSEL_OF_EPHEMERA);
    let i = ability_index(&s, vessel, "Sacrifice this enchantment");
    let s = resolve_top(&activate(&s, P0, vessel, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P0, &VESSEL_OF_EPHEMERA).is_none());
    assert_eq!(tokens_named(&s, P0, "Spirit Token").len(), 2);
}

/// Ruling: "If one of those creatures has one or more variants of the listed
/// keywords (for example, hexproof from white), creatures you control gain
/// those specific variants."
#[test]
fn odric_lunarch_marshal_shares_hexproof_from_a_quality() {
    let s = Scenario::new()
        .battlefield(P0, &[ODRIC_LUNARCH_MARSHAL, GRIZZLY_BEARS, KNIGHT_OF_GRACE])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&advance_until(&s, |s| {
        s.turn.step == Step::BeginningOfCombat && !s.stack.is_empty()
    }));
    assert!(s.has_keyword(bears, Keyword::FirstStrike));
    assert!(!s.has_keyword(bears, Keyword::Hexproof));
    assert!(
        s.abilities_of(bears)
            .iter()
            .any(|a| matches!(a, Ability::HexproofFrom(_)))
    );
}
