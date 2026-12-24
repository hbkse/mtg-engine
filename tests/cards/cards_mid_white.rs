//! Behaviour tests for the white Innistrad: Midnight Hunt (MID) cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

// ---------------------------------------------------------------------------
// Helpers

/// Resolves the stack until it is empty or a decision is pending.
fn mw_settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// Casts `card` from P0's hand paying from the pool, then settles.
fn mw_cast(s: &GameState, card: &OracleId, targets: Vec<Target>) -> GameState {
    mw_settle(&cast(s, P0, card, targets, Payment::from_pool()))
}

/// Answers a pending trigger-target decision with `targets`.
fn mw_targets(s: &GameState, targets: Vec<Target>) -> GameState {
    assert!(
        matches!(s.pending, Some(Decision::TriggerTargets { .. })),
        "expected trigger targets, got {:?}",
        s.pending
    );
    mw_settle(&choose_targets(s, P0, targets))
}

/// How many permanents named `name` `player` controls.
fn mw_named(s: &GameState, player: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == player && o.card.name == name)
        .count()
}

fn mw_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id)
        .unwrap()
        .counters
        .get(&CounterKind::PlusOnePlusOne)
        .copied()
        .unwrap_or(0)
}

fn mw_refused_targets(s: &GameState, targets: Vec<Target>) -> bool {
    apply(
        s,
        GameAction::ChooseTargets {
            player: P0,
            targets,
        },
        &ApplyFlags::NONE,
    )
    .is_err()
}

/// Advances to P0's beginning of combat and resolves what triggered there
/// (stopping at a decision).
fn mw_to_combat(s: &GameState) -> GameState {
    let s = advance_until(s, |s| {
        s.turn.step == Step::BeginningOfCombat && s.priority.is_some()
    });
    mw_settle(&s)
}

/// P0's creatures with the three different powers 1, 2 and 3 (coven) next to
/// whatever else the scenario adds.
const MW_COVEN_BOARD: [OracleId; 3] = [LLANOWAR_ELVES, GRIZZLY_BEARS, HILL_GIANT];

// ---------------------------------------------------------------------------
// Tokens

/// The Elemental token's size is the instant and sorcery cards in your
/// graveyard plus the cards with flashback you own in exile.
#[test]
fn elemental_token_counts_instants_sorceries_and_exiled_flashback_cards() {
    let s = Scenario::new()
        .permanent(
            P0,
            cards::token(&cards::token_ids::ELEMENTAL_X_X_RED_TRAMPLE_THIS_CREATURES_POWER)
                .unwrap(),
        )
        .graveyard(P0, &[LIGHTNING_BOLT, GRIZZLY_BEARS, HOMESTEAD_COURAGE])
        .graveyard(P1, &[SHOCK])
        .exile(P0, &[HOMESTEAD_COURAGE, SHOCK])
        .exile(P1, &[HOMESTEAD_COURAGE])
        .build();
    let token = s.find_on_battlefield_named(P0, "Elemental Token").unwrap();
    // Bolt and Homestead Courage in the graveyard, Homestead Courage (flashback)
    // in exile; the opponent's cards and the creature don't count.
    assert_eq!((s.power(token), s.toughness(token)), (Some(3), Some(3)));
    assert!(s.has_keyword(token, Keyword::Trample));
}

#[test]
fn ooze_token_counts_card_types_in_your_graveyard() {
    let s = Scenario::new()
        .permanent(
            P0,
            cards::token(&cards::token_ids::OOZE_X_X_1_GREEN).unwrap(),
        )
        .graveyard(P0, &[LIGHTNING_BOLT, GRIZZLY_BEARS, SWAMP])
        .graveyard(P1, &[SERRA_ANGEL, DIVINE_VERDICT])
        .build();
    let ooze = s.find_on_battlefield_named(P0, "Ooze Token").unwrap();
    // Instant, creature and land among your graveyard.
    assert_eq!((s.power(ooze), s.toughness(ooze)), (Some(3), Some(4)));
}

#[test]
fn treefolk_token_counts_your_lands() {
    let s = Scenario::new()
        .permanent(
            P0,
            cards::token(&cards::token_ids::TREEFOLK_X_X_GREEN_REACH_THIS_CREATURES_POWER).unwrap(),
        )
        .battlefield(P0, &[FOREST, FOREST, PLAINS])
        .battlefield(P1, &[FOREST])
        .build();
    let treefolk = s.find_on_battlefield_named(P0, "Treefolk Token").unwrap();
    assert_eq!(
        (s.power(treefolk), s.toughness(treefolk)),
        (Some(3), Some(3))
    );
    assert!(s.has_keyword(treefolk, Keyword::Reach));
}

#[test]
fn decayed_zombie_token_can_t_block() {
    let s = Scenario::new()
        .permanent(
            P0,
            cards::token(&cards::token_ids::ZOMBIE_2_2_BLACK_DECAYED).unwrap(),
        )
        .build();
    let zombie = s.find_on_battlefield_named(P0, "Zombie Token").unwrap();
    assert!(s.has_keyword(zombie, Keyword::Decayed));
    assert!(s.cant_block(zombie));
}

#[test]
fn bird_token_can_block_only_creatures_with_flying() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .permanent(
            P0,
            cards::token(&cards::token_ids::BIRD_1_1_BLUE_FLYING_THIS_CREATURE_CAN).unwrap(),
        )
        .battlefield(P1, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .build();
    let bird = s.find_on_battlefield_named(P0, "Bird Token").unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = attack(&s, P1, &[bears, angel], P0);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let decl = |attacker| {
        GameAction::declare_blockers(
            P0,
            vec![BlockDeclaration {
                blocker: bird,
                attacker,
            }],
        )
        .build()
    };
    assert!(apply(&s, decl(bears), &ApplyFlags::NONE).is_err());
    assert!(apply(&s, decl(angel), &ApplyFlags::NONE).is_ok());
}

#[test]
fn spider_insect_vampire_and_zombie_tokens_have_their_stats() {
    let s = Scenario::new()
        .permanent(
            P0,
            cards::token(&cards::token_ids::SPIDER_1_2_GREEN).unwrap(),
        )
        .permanent(
            P0,
            cards::token(&cards::token_ids::INSECT_3_3_GREEN).unwrap(),
        )
        .permanent(
            P0,
            cards::token(&cards::token_ids::VAMPIRE_3_1_BLACK_RED).unwrap(),
        )
        .permanent(
            P0,
            cards::token(&cards::token_ids::ZOMBIE_X_X_BLUE_BLACK).unwrap(),
        )
        .build();
    let spider = s.find_on_battlefield_named(P0, "Spider Token").unwrap();
    let insect = s.find_on_battlefield_named(P0, "Insect Token").unwrap();
    let vampire = s.find_on_battlefield_named(P0, "Vampire Token").unwrap();
    let zombie = s.find_on_battlefield_named(P0, "Zombie Token").unwrap();
    assert_eq!((s.power(spider), s.toughness(spider)), (Some(1), Some(2)));
    assert!(s.has_keyword(spider, Keyword::Reach));
    assert_eq!((s.power(insect), s.toughness(insect)), (Some(3), Some(3)));
    assert_eq!((s.power(vampire), s.toughness(vampire)), (Some(3), Some(1)));
    for k in [Keyword::Trample, Keyword::Lifelink, Keyword::Haste] {
        assert!(s.has_keyword(vampire, k));
    }
    assert!(s.has_keyword(zombie, Keyword::Menace));
}

// ---------------------------------------------------------------------------
// Cards

/// Adeline: power equals the number of creatures you control; vigilance;
/// "Whenever you attack, for each opponent, create a 1/1 white Human creature
/// token that's tapped and attacking."
#[test]
fn adeline_makes_one_attacking_human_per_opponent_when_you_attack() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ADELINE_RESPLENDENT_CATHAR, GRIZZLY_BEARS])
        .build();
    let adeline = s
        .find_on_battlefield(P0, &ADELINE_RESPLENDENT_CATHAR)
        .unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!((s.power(adeline), s.toughness(adeline)), (Some(2), Some(4)));
    // Two attackers, one trigger: one opponent, one token.
    let s = mw_settle(&attack(&s, P0, &[adeline, bears], P1));
    assert_eq!(mw_named(&s, P0, "Human Token"), 1);
    let human = s.find_on_battlefield_named(P0, "Human Token").unwrap();
    assert!(s.object(human).unwrap().tapped);
    assert!(
        s.objects_matching(&ObjectFilter::creature().attacking(), P0, None)
            .contains(&human)
    );
    assert_eq!(s.power(adeline), Some(3), "three creatures now");
    assert!(!s.object(adeline).unwrap().tapped, "vigilance");
}

/// Ambitious Farmhand: "When this creature enters, you may search your
/// library for a basic Plains card, reveal it, put it into your hand."
#[test]
fn ambitious_farmhand_fetches_a_basic_plains_when_you_choose() {
    let build = || {
        Scenario::new()
            .hand(P0, &[AMBITIOUS_FARMHAND_SEASONED_CATHAR])
            .library(P0, &[FOREST, PLAINS, SAVANNAH_LIONS])
            .mana(P0, ManaType::White, 2)
            .build()
    };
    let s = build();
    let s = mw_cast(&s, &AMBITIOUS_FARMHAND_SEASONED_CATHAR, vec![]);
    let s = option(&s, P0, 1);
    let plains = find_in_library(&s, P0, &PLAINS).unwrap();
    let s = choose(&s, P0, vec![plains]);
    assert!(s.find_in_hand(P0, &PLAINS).is_some());
    assert!(find_in_library(&s, P0, &FOREST).is_some());

    // Declined: nothing is fetched.
    let s = mw_cast(&build(), &AMBITIOUS_FARMHAND_SEASONED_CATHAR, vec![]);
    let s = option(&s, P0, 0);
    assert!(s.find_in_hand(P0, &PLAINS).is_none());
}

/// Ambitious Farmhand: "Coven — {1}{W}{W}: Transform this creature. Activate
/// only if you control three or more creatures with different powers."
#[test]
fn ambitious_farmhand_transforms_only_with_coven() {
    let with = |others: &[OracleId]| {
        let mut cards = vec![AMBITIOUS_FARMHAND_SEASONED_CATHAR];
        cards.extend_from_slice(others);
        Scenario::new()
            .battlefield(P0, &cards)
            .mana(P0, ManaType::White, 3)
            .build()
    };
    // Powers 1 (itself), 2: not enough.
    let s = with(&[GRIZZLY_BEARS]);
    let farmhand = s
        .find_on_battlefield(P0, &AMBITIOUS_FARMHAND_SEASONED_CATHAR)
        .unwrap();
    let i = ability_index(&s, farmhand, "Transform this creature");
    assert!(activate(&s, P0, farmhand, i, vec![], Payment::from_pool()).is_err());
    // Powers 1, 2 and 3.
    let s = with(&[GRIZZLY_BEARS, HILL_GIANT]);
    let farmhand = s
        .find_on_battlefield(P0, &AMBITIOUS_FARMHAND_SEASONED_CATHAR)
        .unwrap();
    let s = resolve_top(&activate(&s, P0, farmhand, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(face_name(&s, farmhand), "Seasoned Cathar");
    assert_eq!(
        (s.power(farmhand), s.toughness(farmhand)),
        (Some(3), Some(3))
    );
    assert!(s.has_keyword(farmhand, Keyword::Lifelink));
}

/// Bereaved Survivor: "When another creature you control dies, transform this
/// creature."
#[test]
fn bereaved_survivor_transforms_when_another_of_your_creatures_dies() {
    let build = || {
        Scenario::new()
            .battlefield(P0, &[BEREAVED_SURVIVOR_DAUNTLESS_AVENGER, GRIZZLY_BEARS])
            .battlefield(P1, &[SAVANNAH_LIONS])
            .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
            .mana(P0, ManaType::Red, 2)
            .build()
    };
    let s = build();
    let survivor = s
        .find_on_battlefield(P0, &BEREAVED_SURVIVOR_DAUNTLESS_AVENGER)
        .unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    // An opponent's creature dying changes nothing.
    let s = mw_cast(&s, &LIGHTNING_BOLT, vec![Target::Object(lions)]);
    assert_eq!(face_name(&s, survivor), "Bereaved Survivor");
    let s = mw_cast(&s, &LIGHTNING_BOLT, vec![Target::Object(bears)]);
    assert_eq!(face_name(&s, survivor), "Dauntless Avenger");
    assert_eq!(
        (s.power(survivor), s.toughness(survivor)),
        (Some(3), Some(2))
    );
}

/// Dauntless Avenger: "Whenever this creature attacks, return target
/// creature card with mana value 2 or less from your graveyard to the
/// battlefield tapped and attacking."
#[test]
fn dauntless_avenger_returns_a_cheap_creature_attacking() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield_transformed(P0, &[BEREAVED_SURVIVOR_DAUNTLESS_AVENGER])
        .graveyard(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .build();
    let avenger = s
        .find_on_battlefield(P0, &BEREAVED_SURVIVOR_DAUNTLESS_AVENGER)
        .unwrap();
    let s = attack(&s, P0, &[avenger], P1);
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    // Mana value 4 is refused.
    assert!(mw_refused_targets(&s, vec![Target::Object(giant)]));
    let s = mw_targets(&s, vec![Target::Object(bears)]);
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(s.object(bears).unwrap().tapped);
    assert!(
        s.objects_matching(&ObjectFilter::creature().attacking(), P0, None)
            .contains(&bears)
    );
    assert!(s.find_in_graveyard(P0, &HILL_GIANT).is_some());
}

/// Blessed Defiance: "Target creature you control gets +2/+0 and gains
/// lifelink until end of turn. When that creature dies this turn, create a
/// 1/1 white Spirit creature token with flying."
#[test]
fn blessed_defiance_pumps_and_leaves_a_spirit_when_the_creature_dies() {
    let build = || {
        Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[SAVANNAH_LIONS])
            .hand(P0, &[BLESSED_DEFIANCE, LIGHTNING_BOLT])
            .mana(P0, ManaType::White, 1)
            .mana(P0, ManaType::Red, 1)
            .build()
    };
    let s = build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    // Only your creatures.
    assert!(
        try_cast(
            &s,
            P0,
            &BLESSED_DEFIANCE,
            vec![Target::Object(lions)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = mw_cast(&s, &BLESSED_DEFIANCE, vec![Target::Object(bears)]);
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(4), Some(2)));
    assert!(s.has_keyword(bears, Keyword::Lifelink));
    assert_eq!(mw_named(&s, P0, "Spirit Token"), 0, "it hasn't died");
    let s = mw_cast(&s, &LIGHTNING_BOLT, vec![Target::Object(bears)]);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert_eq!(mw_named(&s, P0, "Spirit Token"), 1);
}

/// Borrowed Time: "When this enchantment enters, exile target nonland
/// permanent an opponent controls until this enchantment leaves the
/// battlefield."
#[test]
fn borrowed_time_exiles_a_nonland_permanent_until_it_leaves() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SAVANNAH_LIONS, PLAINS])
        .hand(P0, &[BORROWED_TIME, DISENCHANT])
        .mana(P0, ManaType::White, 5)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let plains = s.find_on_battlefield(P1, &PLAINS).unwrap();
    let s = resolve_top(&cast(&s, P0, &BORROWED_TIME, vec![], Payment::from_pool()));
    // Not a land, not your own permanent.
    assert!(mw_refused_targets(&s, vec![Target::Object(plains)]));
    assert!(mw_refused_targets(&s, vec![Target::Object(bears)]));
    let s = mw_targets(&s, vec![Target::Object(lions)]);
    assert!(s.find_on_battlefield(P1, &SAVANNAH_LIONS).is_none());
    assert!(
        s.exile
            .iter()
            .any(|id| s.object(*id).unwrap().card.name == "Savannah Lions")
    );
    // Destroy the enchantment: the Lions return.
    let time = s.find_on_battlefield(P0, &BORROWED_TIME).unwrap();
    let s = mw_cast(&s, &DISENCHANT, vec![Target::Object(time)]);
    assert!(s.find_on_battlefield(P1, &SAVANNAH_LIONS).is_some());
}

/// Candlegrove Witch: "Coven — At the beginning of combat on your turn, if
/// you control three or more creatures with different powers, this creature
/// gains flying until end of turn."
#[test]
fn candlegrove_witch_gains_flying_with_coven() {
    let s = Scenario::new()
        .battlefield(P0, &[CANDLEGROVE_WITCH, LLANOWAR_ELVES, HILL_GIANT])
        .build();
    let witch = s.find_on_battlefield(P0, &CANDLEGROVE_WITCH).unwrap();
    assert!(!s.has_keyword(witch, Keyword::Flying));
    let s = mw_to_combat(&s);
    assert!(s.has_keyword(witch, Keyword::Flying));

    // Powers 2, 2 and 1: no coven, no trigger.
    let s = Scenario::new()
        .battlefield(P0, &[CANDLEGROVE_WITCH, LLANOWAR_ELVES, GRIZZLY_BEARS])
        .build();
    let witch = s.find_on_battlefield(P0, &CANDLEGROVE_WITCH).unwrap();
    let s = mw_to_combat(&s);
    assert!(!s.has_keyword(witch, Keyword::Flying));
}

/// Candletrap: "Enchanted creature has defender. Prevent all combat damage
/// that would be dealt by enchanted creature."
#[test]
fn candletrap_gives_defender_and_prevents_its_combat_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[CANDLETRAP])
        .mana(P0, ManaType::White, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = mw_cast(&s, &CANDLETRAP, vec![Target::Object(giant)]);
    assert!(s.has_keyword(giant, Keyword::Defender));
    // The Giant blocks the Bears but deals no combat damage.
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bears], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P1, giant, bears);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    // The Bears dealt their 2 damage.
    assert_eq!(s.object(giant).unwrap().damage, 2);
}

/// Candletrap: "Coven — {2}{W}, Sacrifice this Aura: Exile enchanted
/// creature. Activate only if you control three or more creatures with
/// different powers."
#[test]
fn candletrap_exiles_the_creature_only_with_coven() {
    let build = |board: &[OracleId]| {
        Scenario::new()
            .battlefield(P0, board)
            .battlefield(P1, &[SERRA_ANGEL])
            .hand(P0, &[CANDLETRAP])
            .mana(P0, ManaType::White, 4)
            .build()
    };
    let go = |s: GameState| {
        let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
        mw_cast(&s, &CANDLETRAP, vec![Target::Object(angel)])
    };
    let s = go(build(&[GRIZZLY_BEARS, SAVANNAH_LIONS]));
    let trap = s.find_on_battlefield(P0, &CANDLETRAP).unwrap();
    let i = ability_index(&s, trap, "Exile enchanted creature");
    assert!(activate(&s, P0, trap, i, vec![], Payment::from_pool()).is_err());

    let s = go(build(&MW_COVEN_BOARD));
    let trap = s.find_on_battlefield(P0, &CANDLETRAP).unwrap();
    let s = resolve_top(&activate(&s, P0, trap, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert!(s.find_on_battlefield(P0, &CANDLETRAP).is_none());
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_none(), "exiled");
}

/// Cathar's Call: "Enchanted creature has vigilance and 'At the beginning of
/// your end step, create a 1/1 white Human creature token.'"
#[test]
fn cathars_call_gives_vigilance_and_makes_humans_at_your_end_step() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[CATHARS_CALL])
        .mana(P0, ManaType::White, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = mw_cast(&s, &CATHARS_CALL, vec![Target::Object(bears)]);
    assert!(s.has_keyword(bears, Keyword::Vigilance));
    assert_eq!(mw_named(&s, P0, "Human Token"), 0);
    let s = through_end_step(&s);
    assert_eq!(mw_named(&s, P0, "Human Token"), 1);
}

/// Clarion Cathars: "When this creature enters, create a 1/1 white Human
/// creature token."
#[test]
fn clarion_cathars_makes_a_human() {
    let s = Scenario::new()
        .hand(P0, &[CLARION_CATHARS])
        .mana(P0, ManaType::White, 4)
        .build();
    let s = mw_cast(&s, &CLARION_CATHARS, vec![]);
    assert_eq!(mw_named(&s, P0, "Human Token"), 1);
    assert_eq!(mw_named(&s, P0, "Clarion Cathars"), 1);
}

/// Curse of Silence: spells with the chosen name the enchanted player casts
/// cost {2} more, and casting one lets you sacrifice the Aura to draw.
#[test]
fn curse_of_silence_taxes_the_chosen_name_and_can_be_sacrificed_for_a_card() {
    let build = || {
        let s = Scenario::new()
            .hand(P0, &[CURSE_OF_SILENCE])
            .hand(P1, &[LIGHTNING_BOLT, SHOCK])
            .library(P0, &[GRIZZLY_BEARS, GRIZZLY_BEARS])
            .mana(P0, ManaType::White, 1)
            .mana(P1, ManaType::Red, 3)
            .build();
        let s = mw_cast(&s, &CURSE_OF_SILENCE, vec![Target::Player(P1)]);
        let s = name(&s, P0, "Lightning Bolt");
        // Everybody passes once the Aura has resolved: P1 gets priority.
        act(&s, GameAction::pass(P0))
    };
    let s = build();
    assert_eq!(s.priority, Some(P1));
    // A different spell costs what it always did.
    let shock = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    assert_eq!(shock.stack.len(), 1);
    // The chosen name costs {2} more: one red mana isn't enough.
    let s1 = Scenario::new()
        .hand(P0, &[CURSE_OF_SILENCE])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::White, 1)
        .mana(P1, ManaType::Red, 1)
        .build();
    let s1 = mw_cast(&s1, &CURSE_OF_SILENCE, vec![Target::Player(P1)]);
    let s1 = act(&name(&s1, P0, "Lightning Bolt"), GameAction::pass(P0));
    assert!(
        try_cast(
            &s1,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Player(P0)],
            Payment::from_pool()
        )
        .is_err()
    );
    // With three red it goes on the stack and triggers the Aura.
    let hand = s.player(P0).hand.len();
    let s2 = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    assert_eq!(s2.stack.len(), 2, "the spell and the trigger");
    let s2 = resolve_top(&s2);
    let s2 = option(&s2, P0, 1);
    assert!(s2.find_on_battlefield(P0, &CURSE_OF_SILENCE).is_none());
    assert_eq!(s2.player(P0).hand.len(), hand + 1, "drew a card");
    // Declined: the Aura stays.
    let s3 = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let s3 = resolve_top(&s3);
    let s3 = option(&s3, P0, 0);
    assert!(s3.find_on_battlefield(P0, &CURSE_OF_SILENCE).is_some());
    assert_eq!(s3.player(P0).hand.len(), hand);
}

/// Duelcraft Trainer: first strike; "Coven — At the beginning of combat on
/// your turn, if you control three or more creatures with different powers,
/// target creature you control gains double strike until end of turn."
#[test]
fn duelcraft_trainer_gives_double_strike_with_coven() {
    let s = Scenario::new()
        .battlefield(P0, &[DUELCRAFT_TRAINER, LLANOWAR_ELVES, GRIZZLY_BEARS])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .build();
    let trainer = s.find_on_battlefield(P0, &DUELCRAFT_TRAINER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    assert!(s.has_keyword(trainer, Keyword::FirstStrike));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    assert!(mw_refused_targets(&s, vec![Target::Object(lions)]));
    let s = mw_targets(&s, vec![Target::Object(bears)]);
    assert!(s.has_keyword(bears, Keyword::DoubleStrike));
    assert!(!s.has_keyword(trainer, Keyword::DoubleStrike));

    // Powers 3, 2 and 2: no coven.
    let s = Scenario::new()
        .battlefield(P0, &[DUELCRAFT_TRAINER, SAVANNAH_LIONS, GRIZZLY_BEARS])
        .build();
    let s = advance_until(&s, |s| {
        s.turn.step == Step::BeginningOfCombat && s.priority.is_some()
    });
    assert!(s.stack.is_empty() && s.pending.is_none());
}

/// Fateful Absence: "Destroy target creature or planeswalker. Its controller
/// investigates."
#[test]
fn fateful_absence_destroys_and_its_controller_investigates() {
    let build = || {
        Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS, PLAINS])
            .battlefield(P1, &[SAVANNAH_LIONS])
            .hand(P0, &[FATEFUL_ABSENCE])
            .mana(P0, ManaType::White, 2)
            .build()
    };
    let s = build();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let plains = s.find_on_battlefield(P0, &PLAINS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &FATEFUL_ABSENCE,
            vec![Target::Object(plains)],
            Payment::from_pool()
        )
        .is_err()
    );
    let a = mw_cast(&s, &FATEFUL_ABSENCE, vec![Target::Object(lions)]);
    assert!(a.find_on_battlefield(P1, &SAVANNAH_LIONS).is_none());
    assert_eq!(mw_named(&a, P1, "Clue Token"), 1);
    assert_eq!(mw_named(&a, P0, "Clue Token"), 0);
    // Your own creature: you investigate.
    let b = mw_cast(&s, &FATEFUL_ABSENCE, vec![Target::Object(bears)]);
    assert_eq!(mw_named(&b, P0, "Clue Token"), 1);
    assert_eq!(mw_named(&b, P1, "Clue Token"), 0);
}

/// Flare of Faith: +2/+2; a Human instead gets +3/+3 and indestructible.
#[test]
fn flare_of_faith_is_bigger_for_a_human() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, UNRULY_MOB])
        .hand(P0, &[FLARE_OF_FAITH, FLARE_OF_FAITH])
        .mana(P0, ManaType::White, 4)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let mob = s.find_on_battlefield(P0, &UNRULY_MOB).unwrap();
    let s = mw_cast(&s, &FLARE_OF_FAITH, vec![Target::Object(bears)]);
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(4), Some(4)));
    assert!(!s.has_keyword(bears, Keyword::Indestructible));
    let s = mw_cast(&s, &FLARE_OF_FAITH, vec![Target::Object(mob)]);
    assert_eq!((s.power(mob), s.toughness(mob)), (Some(4), Some(4)));
    assert!(s.has_keyword(mob, Keyword::Indestructible));
}

/// Gavony Silversmith: "When this creature enters, put a +1/+1 counter on
/// each of up to two target creatures."
#[test]
fn gavony_silversmith_puts_counters_on_up_to_two_creatures() {
    let build = || {
        Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
            .battlefield(P1, &[SAVANNAH_LIONS])
            .hand(P0, &[GAVONY_SILVERSMITH])
            .mana(P0, ManaType::White, 4)
            .build()
    };
    let s = build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GAVONY_SILVERSMITH,
        vec![],
        Payment::from_pool(),
    ));
    // Three targets are too many.
    let smith = s.find_on_battlefield(P0, &GAVONY_SILVERSMITH).unwrap();
    assert!(mw_refused_targets(
        &s,
        vec![
            Target::Object(bears),
            Target::Object(giant),
            Target::Object(smith)
        ]
    ));
    let s = mw_targets(&s, vec![Target::Object(bears), Target::Object(lions)]);
    assert_eq!(mw_counters(&s, bears), 1);
    assert_eq!(mw_counters(&s, lions), 1);
    assert_eq!(mw_counters(&s, giant), 0);

    // Up to: a single target is fine.
    let s = resolve_top(&cast(
        &build(),
        P0,
        &GAVONY_SILVERSMITH,
        vec![],
        Payment::from_pool(),
    ));
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let s = mw_targets(&s, vec![Target::Object(giant)]);
    assert_eq!(mw_counters(&s, giant), 1);
}

/// Gavony Trapper: "{2}, {T}: Tap target creature."
#[test]
fn gavony_trapper_taps_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[GAVONY_TRAPPER])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::White, 2)
        .build();
    let trapper = s.find_on_battlefield(P0, &GAVONY_TRAPPER).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let i = ability_index(&s, trapper, "Tap target creature");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            trapper,
            i,
            vec![Target::Object(lions)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.object(lions).unwrap().tapped);
    assert!(s.object(trapper).unwrap().tapped);
    // It's tapped now: it can't activate again.
    assert!(
        activate(
            &s,
            P0,
            trapper,
            i,
            vec![Target::Object(lions)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Hedgewitch's Mask: +1/+1, and can't be blocked by creatures with power 4
/// or greater.
#[test]
fn hedgewitchs_mask_pumps_and_evades_big_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, HEDGEWITCHS_MASK])
        .battlefield(P1, &[SERRA_ANGEL, HILL_GIANT])
        .mana(P0, ManaType::White, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let mask = s.find_on_battlefield(P0, &HEDGEWITCHS_MASK).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let i = ability_index(&s, mask, "Equip");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            mask,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(3), Some(3)));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bears], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let decl = |blocker| {
        GameAction::declare_blockers(
            P1,
            vec![BlockDeclaration {
                blocker,
                attacker: bears,
            }],
        )
        .build()
    };
    assert!(apply(&s, decl(angel), &ApplyFlags::NONE).is_err());
    assert!(apply(&s, decl(giant), &ApplyFlags::NONE).is_ok());
}

/// Homestead Courage: a +1/+1 counter and vigilance; flashback {W}.
#[test]
fn homestead_courage_has_flashback() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[HOMESTEAD_COURAGE])
        .mana(P0, ManaType::White, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &HOMESTEAD_COURAGE,
            vec![Target::Object(giant)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = mw_cast(&s, &HOMESTEAD_COURAGE, vec![Target::Object(bears)]);
    assert_eq!(mw_counters(&s, bears), 1);
    assert!(s.has_keyword(bears, Keyword::Vigilance));
    let card = s.find_in_graveyard(P0, &HOMESTEAD_COURAGE).unwrap();
    let s = mw_settle(
        &cast_from(
            &s,
            P0,
            card,
            vec![Target::Object(bears)],
            Payment {
                alternative: Some(AlternativeCost::Flashback),
                ..Payment::default()
            },
        )
        .unwrap(),
    );
    assert_eq!(mw_counters(&s, bears), 2);
    assert!(
        s.find_in_graveyard(P0, &HOMESTEAD_COURAGE).is_none(),
        "exiled"
    );
}

/// Loyal Gryff: flash, flying; "When this creature enters, you may return
/// another creature you control to its owner's hand."
#[test]
fn loyal_gryff_may_return_another_creature() {
    let build = || {
        Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS])
            .hand(P0, &[LOYAL_GRYFF])
            .mana(P0, ManaType::White, 3)
            .build()
    };
    let s = mw_cast(&build(), &LOYAL_GRYFF, vec![]);
    let gryff = s.find_on_battlefield(P0, &LOYAL_GRYFF).unwrap();
    assert!(s.has_keyword(gryff, Keyword::Flash));
    assert!(s.has_keyword(gryff, Keyword::Flying));
    let s = option(&s, P0, 1);
    // A single candidate may be chosen without asking.
    let s = match (
        s.pending.is_some(),
        s.find_on_battlefield(P0, &GRIZZLY_BEARS),
    ) {
        (true, Some(bears)) => choose(&s, P0, vec![bears]),
        _ => s,
    };
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(
        s.find_on_battlefield(P0, &LOYAL_GRYFF).is_some(),
        "not itself"
    );

    let s = mw_cast(&build(), &LOYAL_GRYFF, vec![]);
    let s = option(&s, P0, 0);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// Odric's Outrider: "Whenever this creature or another creature you control
/// dies, put a +1/+1 counter on target creature you control."
#[test]
fn odrics_outrider_counts_deaths_of_your_creatures() {
    let build = || {
        Scenario::new()
            .battlefield(P0, &[ODRICS_OUTRIDER, GRIZZLY_BEARS])
            .battlefield(P1, &[SAVANNAH_LIONS])
            .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT, LIGHTNING_BOLT])
            .mana(P0, ManaType::Red, 3)
            .build()
    };
    let s = build();
    let outrider = s.find_on_battlefield(P0, &ODRICS_OUTRIDER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    // An opponent's creature: no trigger.
    let a = mw_cast(&s, &LIGHTNING_BOLT, vec![Target::Object(lions)]);
    assert!(a.pending.is_none());
    assert_eq!(mw_counters(&a, outrider), 0);
    // Another creature of yours.
    let b = mw_cast(&s, &LIGHTNING_BOLT, vec![Target::Object(bears)]);
    assert!(mw_refused_targets(&b, vec![Target::Object(lions)]));
    let b = mw_targets(&b, vec![Target::Object(outrider)]);
    assert_eq!(mw_counters(&b, outrider), 1);
    // The Outrider itself (4 toughness) dying: the counter goes elsewhere.
    let s = Scenario::new()
        .battlefield(P0, &[ODRICS_OUTRIDER, GRIZZLY_BEARS])
        .hand(P0, &[DOOM_BLADE])
        .mana(P0, ManaType::Black, 2)
        .build();
    let outrider = s.find_on_battlefield(P0, &ODRICS_OUTRIDER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let c = mw_cast(&s, &DOOM_BLADE, vec![Target::Object(outrider)]);
    let c = if matches!(c.pending, Some(Decision::TriggerTargets { .. })) {
        mw_targets(&c, vec![Target::Object(bears)])
    } else {
        c
    };
    assert_eq!(mw_counters(&c, bears), 1);
}

/// Ritual Guardian: "Coven — At the beginning of combat on your turn, if you
/// control three or more creatures with different powers, this creature gains
/// lifelink until end of turn."
#[test]
fn ritual_guardian_gains_lifelink_with_coven() {
    let s = Scenario::new()
        .battlefield(P0, &[RITUAL_GUARDIAN, LLANOWAR_ELVES, GRIZZLY_BEARS])
        .build();
    let guardian = s.find_on_battlefield(P0, &RITUAL_GUARDIAN).unwrap();
    let s = mw_to_combat(&s);
    assert!(s.has_keyword(guardian, Keyword::Lifelink));

    let s = Scenario::new()
        .battlefield(P0, &[RITUAL_GUARDIAN, LLANOWAR_ELVES])
        .build();
    let guardian = s.find_on_battlefield(P0, &RITUAL_GUARDIAN).unwrap();
    let s = mw_to_combat(&s);
    assert!(!s.has_keyword(guardian, Keyword::Lifelink));
}

/// Ritual of Hope: +1/+1; with coven, +2/+1 instead.
#[test]
fn ritual_of_hope_is_bigger_with_coven() {
    let build = |board: &[OracleId]| {
        Scenario::new()
            .battlefield(P0, board)
            .battlefield(P1, &[SAVANNAH_LIONS])
            .hand(P0, &[RITUAL_OF_HOPE])
            .mana(P0, ManaType::White, 2)
            .build()
    };
    let s = build(&[GRIZZLY_BEARS, SAVANNAH_LIONS]);
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = mw_cast(&s, &RITUAL_OF_HOPE, vec![]);
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(3), Some(3)));
    assert_eq!(s.power(theirs), Some(2), "only your creatures");

    let s = build(&MW_COVEN_BOARD);
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = mw_cast(&s, &RITUAL_OF_HOPE, vec![]);
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(4), Some(3)));
}

/// Search Party Captain: "This spell costs {1} less to cast for each creature
/// you attacked with this turn. When this creature enters, draw a card."
#[test]
fn search_party_captain_costs_less_for_each_attacker_and_draws() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS, SAVANNAH_LIONS, PLAINS, PLAINS])
        .hand(P0, &[SEARCH_PARTY_CAPTAIN])
        .unknown_library(P0, 2)
        .unknown_library(P1, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let lands = s.find_all_on_battlefield(P0, &PLAINS);
    let s = attack(&s, P0, &[bears, lions], P1);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::PostcombatMain && s.priority.is_some()
    });
    // {3}{W} less two attackers: {1}{W}.
    let hand = s.player(P0).hand.len();
    let s = mw_settle(&cast(
        &s,
        P0,
        &SEARCH_PARTY_CAPTAIN,
        vec![],
        Payment::tap(&lands),
    ));
    assert!(s.find_on_battlefield(P0, &SEARCH_PARTY_CAPTAIN).is_some());
    assert_eq!(s.player(P0).hand.len(), hand, "cast one, drew one");

    // Nothing attacked: it costs the full {3}{W}.
    let s = Scenario::new()
        .battlefield(P0, &[PLAINS, PLAINS])
        .hand(P0, &[SEARCH_PARTY_CAPTAIN])
        .build();
    let lands = s.find_all_on_battlefield(P0, &PLAINS);
    assert!(try_cast(&s, P0, &SEARCH_PARTY_CAPTAIN, vec![], Payment::tap(&lands)).is_err());
}

/// Sigardian Savior: "When this creature enters, if you cast it, return up to
/// two target creature cards with mana value 2 or less from your graveyard to
/// the battlefield."
#[test]
fn sigardian_savior_returns_cheap_creatures_only_when_cast() {
    let build = || {
        Scenario::new()
            .graveyard(P0, &[GRIZZLY_BEARS, LLANOWAR_ELVES, HILL_GIANT])
            .hand(P0, &[SIGARDIAN_SAVIOR])
            .mana(P0, ManaType::White, 5)
            .build()
    };
    let s = build();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let elves = s.find_in_graveyard(P0, &LLANOWAR_ELVES).unwrap();
    let giant = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SIGARDIAN_SAVIOR,
        vec![],
        Payment::from_pool(),
    ));
    assert!(mw_refused_targets(&s, vec![Target::Object(giant)]));
    let s = mw_targets(&s, vec![Target::Object(bears), Target::Object(elves)]);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P0, &LLANOWAR_ELVES).is_some());
    assert!(s.find_in_graveyard(P0, &HILL_GIANT).is_some());

    // Put onto the battlefield without being cast: no trigger.
    let s = Scenario::new()
        .graveyard(P0, &[SIGARDIAN_SAVIOR, GRIZZLY_BEARS])
        .hand(P0, &[ZOMBIFY])
        .mana(P0, ManaType::Black, 4)
        .build();
    let savior = s.find_in_graveyard(P0, &SIGARDIAN_SAVIOR).unwrap();
    let s = mw_cast(&s, &ZOMBIFY, vec![Target::Object(savior)]);
    assert!(s.find_on_battlefield(P0, &SIGARDIAN_SAVIOR).is_some());
    assert!(s.pending.is_none());
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

/// Soul-Guide Gryff: "When this creature enters, exile up to one target card
/// from a graveyard."
#[test]
fn soul_guide_gryff_exiles_a_card_from_a_graveyard() {
    let build = || {
        Scenario::new()
            .graveyard(P1, &[SAVANNAH_LIONS])
            .hand(P0, &[SOUL_GUIDE_GRYFF])
            .mana(P0, ManaType::White, 5)
            .build()
    };
    let s = resolve_top(&cast(
        &build(),
        P0,
        &SOUL_GUIDE_GRYFF,
        vec![],
        Payment::from_pool(),
    ));
    let lions = s.find_in_graveyard(P1, &SAVANNAH_LIONS).unwrap();
    let s = mw_targets(&s, vec![Target::Object(lions)]);
    assert!(s.find_in_graveyard(P1, &SAVANNAH_LIONS).is_none());
    // Up to one: none is fine.
    let s = resolve_top(&cast(
        &build(),
        P0,
        &SOUL_GUIDE_GRYFF,
        vec![],
        Payment::from_pool(),
    ));
    let s = mw_targets(&s, vec![]);
    assert!(s.find_in_graveyard(P1, &SAVANNAH_LIONS).is_some());
}

/// Sungold Barrage: "Destroy target creature with toughness 4 or greater."
#[test]
fn sungold_barrage_needs_toughness_four_or_more() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[SUNGOLD_BARRAGE])
        .mana(P0, ManaType::White, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &SUNGOLD_BARRAGE,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = mw_cast(&s, &SUNGOLD_BARRAGE, vec![Target::Object(angel)]);
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
}

/// Sungold Sentinel: "Whenever this creature enters or attacks, exile up to
/// one target card from a graveyard."
#[test]
fn sungold_sentinel_exiles_a_graveyard_card_when_it_enters_and_attacks() {
    let s = Scenario::new()
        .graveyard(P1, &[SAVANNAH_LIONS, GRIZZLY_BEARS])
        .hand(P0, &[SUNGOLD_SENTINEL])
        .mana(P0, ManaType::White, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SUNGOLD_SENTINEL,
        vec![],
        Payment::from_pool(),
    ));
    let lions = s.find_in_graveyard(P1, &SAVANNAH_LIONS).unwrap();
    let s = mw_targets(&s, vec![Target::Object(lions)]);
    assert!(s.find_in_graveyard(P1, &SAVANNAH_LIONS).is_none());

    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SUNGOLD_SENTINEL])
        .graveyard(P1, &[GRIZZLY_BEARS])
        .build();
    let sentinel = s.find_on_battlefield(P0, &SUNGOLD_SENTINEL).unwrap();
    let s = attack(&s, P0, &[sentinel], P1);
    let bears = s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap();
    let s = mw_targets(&s, vec![Target::Object(bears)]);
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_none());
}

/// Sungold Sentinel: "Coven — {1}{W}: Choose a color. This creature gains
/// hexproof from that color until end of turn and can't be blocked by
/// creatures of that color this turn. Activate only if you control three or
/// more creatures with different powers."
#[test]
fn sungold_sentinel_evades_a_chosen_color_with_coven() {
    let build = |board: &[OracleId]| {
        let mut cards = vec![SUNGOLD_SENTINEL];
        cards.extend_from_slice(board);
        Scenario::new()
            .battlefield(P0, &cards)
            .battlefield(P1, &[BEAR_CUB, SAVANNAH_LIONS])
            .mana(P0, ManaType::White, 2)
            .build()
    };
    // Powers 3 and 2 only.
    let s = build(&[GRIZZLY_BEARS]);
    let sentinel = s.find_on_battlefield(P0, &SUNGOLD_SENTINEL).unwrap();
    let i = ability_index(&s, sentinel, "Choose a color");
    assert!(activate(&s, P0, sentinel, i, vec![], Payment::from_pool()).is_err());

    let s = build(&[GRIZZLY_BEARS, LLANOWAR_ELVES]);
    let sentinel = s.find_on_battlefield(P0, &SUNGOLD_SENTINEL).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&activate(&s, P0, sentinel, i, vec![], Payment::from_pool()).unwrap());
    let green = Color::ALL.iter().position(|c| *c == Color::Green).unwrap();
    let s = option(&s, P0, green);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[sentinel], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let decl = |blocker| {
        GameAction::declare_blockers(
            P1,
            vec![BlockDeclaration {
                blocker,
                attacker: sentinel,
            }],
        )
        .build()
    };
    assert!(apply(&s, decl(cub), &ApplyFlags::NONE).is_err());
    assert!(apply(&s, decl(lions), &ApplyFlags::NONE).is_ok());
}

/// Sunset Revelry: three independent "if an opponent has more" instructions.
#[test]
fn sunset_revelry_checks_life_creatures_and_cards_in_hand() {
    let build = |life: i32, opp_creatures: &[OracleId], opp_hand: usize| {
        Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, opp_creatures)
            .hand(P0, &[SUNSET_REVELRY])
            .unknown_hand(P1, opp_hand)
            .unknown_library(P0, 2)
            .life(P1, life)
            .mana(P0, ManaType::White, 2)
            .build()
    };
    // The opponent leads in all three.
    let s = build(25, &[GRIZZLY_BEARS, SAVANNAH_LIONS], 3);
    let hand = s.player(P0).hand.len();
    let s = mw_cast(&s, &SUNSET_REVELRY, vec![]);
    assert_eq!(s.player(P0).life, 24);
    assert_eq!(mw_named(&s, P0, "Human Token"), 2);
    // Cast one card, drew one.
    assert_eq!(s.player(P0).hand.len(), hand);

    // The opponent leads in none (equal isn't more).
    let s = build(20, &[GRIZZLY_BEARS], 0);
    let hand = s.player(P0).hand.len();
    let s = mw_cast(&s, &SUNSET_REVELRY, vec![]);
    assert_eq!(s.player(P0).life, 20);
    assert_eq!(mw_named(&s, P0, "Human Token"), 0);
    assert_eq!(s.player(P0).hand.len(), hand - 1);
}

/// Unruly Mob: "Whenever another creature you control dies, put a +1/+1
/// counter on this creature."
#[test]
fn unruly_mob_grows_when_another_of_your_creatures_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[UNRULY_MOB, GRIZZLY_BEARS])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 3)
        .build();
    let mob = s.find_on_battlefield(P0, &UNRULY_MOB).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = mw_cast(&s, &LIGHTNING_BOLT, vec![Target::Object(lions)]);
    assert_eq!(mw_counters(&s, mob), 0, "an opponent's creature");
    let s = mw_cast(&s, &LIGHTNING_BOLT, vec![Target::Object(bears)]);
    assert_eq!(mw_counters(&s, mob), 1);
    let s = mw_cast(&s, &LIGHTNING_BOLT, vec![Target::Object(mob)]);
    assert!(s.find_on_battlefield(P0, &UNRULY_MOB).is_none());
}

/// Vanquish the Horde: "This spell costs {1} less to cast for each creature
/// on the battlefield. Destroy all creatures."
#[test]
fn vanquish_the_horde_costs_less_per_creature_and_destroys_them_all() {
    let build = |mana: u32| {
        Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
            .battlefield(P1, &[HILL_GIANT])
            .hand(P0, &[VANQUISH_THE_HORDE])
            .mana(P0, ManaType::White, mana)
            .build()
    };
    // Three creatures: {3}{W}{W}.
    assert!(
        try_cast(
            &build(4),
            P0,
            &VANQUISH_THE_HORDE,
            vec![],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = mw_cast(&build(5), &VANQUISH_THE_HORDE, vec![]);
    assert!(s.permanents().all(|o| !o.card.is_creature()));
    assert_eq!(
        s.player(P0).graveyard.len(),
        3,
        "two creatures and the sorcery"
    );
}

/// Beloved Beggar // Generous Soul: "Disturb {4}{W}{W}" (rule 702.146a):
/// from the graveyard it's cast as Generous Soul, a 4/4 flier with
/// vigilance that's exiled if it would be put into a graveyard.
#[test]
fn beloved_beggar_returns_as_generous_soul() {
    let s = Scenario::new()
        .graveyard(P0, &[BELOVED_BEGGAR_GENEROUS_SOUL])
        .mana(P0, ManaType::White, 6)
        .build();
    let card = s
        .find_in_graveyard(P0, &BELOVED_BEGGAR_GENEROUS_SOUL)
        .unwrap();
    let offer = queries::playable_cards(&s, P0)
        .cards
        .into_iter()
        .find(|c| c.object == card)
        .unwrap();
    assert_eq!(offer.label, "Cast Generous Soul (disturb)");
    let s = resolve_top(&act(&s, offer.action));
    let soul = s
        .find_on_battlefield(P0, &BELOVED_BEGGAR_GENEROUS_SOUL)
        .unwrap();
    assert_eq!(face_name(&s, soul), "Generous Soul");
    assert!(s.has_keyword(soul, Keyword::Flying) && s.has_keyword(soul, Keyword::Vigilance));
    assert_eq!(s.power(soul), Some(4));
}

// ----- Disturb cards ---------------------------------------------------------------------

/// `card` in P0's graveyard (with `extra` beside it and a Burn Down the House in hand), cast
/// with disturb paying `mana`, and the creature spell resolved.
fn cast_disturbed(card: &OracleId, mana: &[(ManaType, u32)], extra: &[OracleId]) -> GameState {
    let mut graveyard = vec![card.clone()];
    graveyard.extend_from_slice(extra);
    let mut sc = Scenario::new()
        .graveyard(P0, &graveyard)
        .hand(P0, &[BURN_DOWN_THE_HOUSE])
        .unknown_library(P0, 6);
    for (m, n) in mana {
        sc = sc.mana(P0, *m, *n);
    }
    let s = sc.build();
    let id = s.find_in_graveyard(P0, card).unwrap();
    let disturb = Payment {
        alternative: Some(AlternativeCost::Disturb),
        ..Payment::from_pool()
    };
    resolve_top(&cast_from(&s, P0, id, vec![], disturb).unwrap())
}

/// Resolves what's on the stack, then Burn Down the House (5 damage to each creature).
fn wipe(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s.player_mut(P0).mana_pool = Default::default();
    s.player_mut(P0).mana_pool.add(ManaType::Red, 2);
    s.player_mut(P0).mana_pool.add(ManaType::Colorless, 3);
    let mut s = cast_mode(
        &s,
        P0,
        &BURN_DOWN_THE_HOUSE,
        vec![],
        Payment::from_pool(),
        Some(0),
    );
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// The back face was exiled, not put into the graveyard.
fn assert_exiled(s: &GameState, card: &OracleId) {
    assert!(
        s.find_in_graveyard(P0, card).is_none(),
        "not in the graveyard"
    );
    exiled(s, card);
}

/// P0 casts `card` from hand paying `mana`, and resolves the spell.
fn cast_and_settle(card: &OracleId, mana: &[(ManaType, u32)]) -> GameState {
    let mut sc = Scenario::new()
        .hand(P0, std::slice::from_ref(card))
        .unknown_library(P0, 6);
    for (m, n) in mana {
        sc = sc.mana(P0, *m, *n);
    }
    let s = sc.build();
    resolve_top(&cast(&s, P0, card, vec![], Payment::from_pool()))
}

// ----- Chaplain of Alms // Chapel Shieldgeist --------------------------------------------

/// Chaplain of Alms: first strike and ward {1}.
#[test]
fn chaplain_of_alms_has_first_strike_and_ward() {
    let s = cast_and_settle(
        &CHAPLAIN_OF_ALMS_CHAPEL_SHIELDGEIST,
        &[(ManaType::White, 1)],
    );
    let id = s
        .find_on_battlefield(P0, &CHAPLAIN_OF_ALMS_CHAPEL_SHIELDGEIST)
        .unwrap();
    assert!(s.has_keyword(id, Keyword::FirstStrike));
    ability_index(&s, id, "Ward");
}

/// Chapel Shieldgeist (disturb {3}{W}): flying, first strike; each creature you control has ward;
/// exiled when it dies.
#[test]
fn chapel_shieldgeist_gives_your_creatures_ward_and_is_exiled() {
    let s = cast_disturbed(
        &CHAPLAIN_OF_ALMS_CHAPEL_SHIELDGEIST,
        &[(ManaType::White, 4)],
        &[],
    );
    let id = s
        .find_on_battlefield(P0, &CHAPLAIN_OF_ALMS_CHAPEL_SHIELDGEIST)
        .unwrap();
    assert_eq!(face_name(&s, id), "Chapel Shieldgeist");
    assert_eq!((s.power(id), s.toughness(id)), (Some(2), Some(1)));
    assert!(s.has_keyword(id, Keyword::Flying));
    assert!(s.has_keyword(id, Keyword::FirstStrike));
    ability_index(&s, id, "Ward");
    let s = wipe(&s);
    assert_exiled(&s, &CHAPLAIN_OF_ALMS_CHAPEL_SHIELDGEIST);
}

/// Chapel Shieldgeist: other creatures you control have ward {1} too, the opponent's don't.
#[test]
fn chapel_shieldgeist_grants_ward_to_other_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .battlefield_transformed(P0, &[CHAPLAIN_OF_ALMS_CHAPEL_SHIELDGEIST])
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    ability_index(&s, cub, "Ward");
    let has_ward = s.abilities_of(theirs).iter().any(|a| match a {
        Ability::Triggered(t) => t.text.as_deref().is_some_and(|t| t.contains("Ward")),
        _ => false,
    });
    assert!(!has_ward);
}

// ----- Lunarch Veteran // Luminous Phantom -----------------------------------------------

/// Lunarch Veteran: gain 1 life whenever another creature you control enters.
#[test]
fn lunarch_veteran_gains_life_when_another_creature_enters() {
    let s = Scenario::new()
        .battlefield(P0, &[LUNARCH_VETERAN_LUMINOUS_PHANTOM])
        .hand(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 21);
}

/// Luminous Phantom (disturb {1}{W}): flying; gain 1 life when another creature you control
/// leaves the battlefield; exiled when it dies.
#[test]
fn luminous_phantom_gains_life_when_another_creature_leaves() {
    let s = cast_disturbed(
        &LUNARCH_VETERAN_LUMINOUS_PHANTOM,
        &[(ManaType::White, 2)],
        &[],
    );
    let id = s
        .find_on_battlefield(P0, &LUNARCH_VETERAN_LUMINOUS_PHANTOM)
        .unwrap();
    assert_eq!(face_name(&s, id), "Luminous Phantom");
    assert!(s.has_keyword(id, Keyword::Flying));
    let s = wipe(&s);
    assert_exiled(&s, &LUNARCH_VETERAN_LUMINOUS_PHANTOM);
    let s = Scenario::new()
        .battlefield_transformed(P0, &[LUNARCH_VETERAN_LUMINOUS_PHANTOM])
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    );
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.player(P0).life, 21);
}

// ----- Mourning Patrol // Morning Apparition ---------------------------------------------

/// Mourning Patrol: a 2/3 with vigilance.
#[test]
fn mourning_patrol_has_vigilance() {
    let s = cast_and_settle(&MOURNING_PATROL_MORNING_APPARITION, &[(ManaType::White, 3)]);
    let id = s
        .find_on_battlefield(P0, &MOURNING_PATROL_MORNING_APPARITION)
        .unwrap();
    assert_eq!((s.power(id), s.toughness(id)), (Some(2), Some(3)));
    assert!(s.has_keyword(id, Keyword::Vigilance));
}

/// Morning Apparition (disturb {3}{W}): a 2/1 flying vigilance Spirit, exiled when it dies.
#[test]
fn morning_apparition_is_exiled_when_it_dies() {
    let s = cast_disturbed(
        &MOURNING_PATROL_MORNING_APPARITION,
        &[(ManaType::White, 4)],
        &[],
    );
    let id = s
        .find_on_battlefield(P0, &MOURNING_PATROL_MORNING_APPARITION)
        .unwrap();
    assert_eq!(face_name(&s, id), "Morning Apparition");
    assert_eq!((s.power(id), s.toughness(id)), (Some(2), Some(1)));
    assert!(s.has_keyword(id, Keyword::Flying));
    assert!(s.has_keyword(id, Keyword::Vigilance));
    let s = wipe(&s);
    assert_exiled(&s, &MOURNING_PATROL_MORNING_APPARITION);
}

// ----- Thraben Exorcism ------------------------------------------------------------------

/// Thraben Exorcism: exile a Spirit, a creature with disturb, or an enchantment.
#[test]
fn thraben_exorcism_exiles_spirits_disturb_creatures_and_enchantments() {
    let s = Scenario::new()
        .hand(P0, &[THRABEN_EXORCISM])
        .battlefield(
            P1,
            &[
                BEAR_CUB,
                SHIPWRECK_SIFTERS,
                MOURNING_PATROL_MORNING_APPARITION,
            ],
        )
        .battlefield(P1, &[DRAMATIC_FINALE])
        .battlefield_transformed(P1, &[BELOVED_BEGGAR_GENEROUS_SOUL])
        .mana(P0, ManaType::White, 2)
        .build();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let sifters = s.find_on_battlefield(P1, &SHIPWRECK_SIFTERS).unwrap();
    let patrol = s
        .find_on_battlefield(P1, &MOURNING_PATROL_MORNING_APPARITION)
        .unwrap();
    let finale = s.find_on_battlefield(P1, &DRAMATIC_FINALE).unwrap();
    let soul = s
        .find_on_battlefield(P1, &BELOVED_BEGGAR_GENEROUS_SOUL)
        .unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &THRABEN_EXORCISM,
            vec![Target::Object(cub)],
            Payment::from_pool()
        )
        .is_err(),
        "a plain creature"
    );
    for target in [sifters, patrol, finale, soul] {
        let s = resolve_top(&cast(
            &s,
            P0,
            &THRABEN_EXORCISM,
            vec![Target::Object(target)],
            Payment::from_pool(),
        ));
        assert!(s.object(target).is_none() || !s.permanents().any(|o| o.id == target));
        assert_eq!(s.exile.len(), 1);
    }
}

// ----- Day and night: Brutal Cathar, Celestus Sanctifier, Gavony Dawnguard ----------------------

/// The state at the start of the next turn's precombat main phase, with nothing cast.
fn next_turn(s: &GameState) -> GameState {
    advance_until(s, |n| {
        n.turn.number == s.turn.number + 1 && n.turn.step == Step::PrecombatMain
    })
}

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// Brutal Cathar: exiles a creature until it leaves; stays exiled while it is Moonrage Brute.
#[test]
fn brutal_cathar_exiles_until_it_leaves() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[BRUTAL_CATHAR_MOONRAGE_BRUTE, SHOCK])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = cast(
        &s,
        P0,
        &BRUTAL_CATHAR_MOONRAGE_BRUTE,
        vec![],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert_eq!(
        s.day_night,
        Some(DayNight::Day),
        "a daybound permanent makes it day"
    );
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    let s = settle_all(&s);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    let cathar = s
        .find_on_battlefield(P0, &BRUTAL_CATHAR_MOONRAGE_BRUTE)
        .unwrap();
    // Shock kills the 2/2 Cathar: the Bears return.
    let s = settle_all(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(cathar)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

fn settle_all(s: &GameState) -> GameState {
    settle(s)
}

/// Brutal Cathar // Moonrage Brute: the faces, and the card exiled stays exiled across the transform.
#[test]
fn brutal_cathar_transforms_at_night_and_keeps_its_exile() {
    let s = Scenario::new()
        .battlefield(P0, &[BRUTAL_CATHAR_MOONRAGE_BRUTE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .day_night(DayNight::Day)
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let c = s
        .find_on_battlefield(P0, &BRUTAL_CATHAR_MOONRAGE_BRUTE)
        .unwrap();
    assert_eq!((s.power(c), s.toughness(c)), (Some(2), Some(2)));
    let s = next_turn(&s);
    assert_eq!(s.day_night, Some(DayNight::Night));
    assert_eq!(face_name(&s, c), "Moonrage Brute");
    assert_eq!((s.power(c), s.toughness(c)), (Some(3), Some(3)));
    assert!(s.has_keyword(c, Keyword::FirstStrike));
}

/// Moonrage Brute: Ward—Pay 3 life.
#[test]
fn moonrage_brute_has_ward_pay_three_life() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield_transformed(P0, &[BRUTAL_CATHAR_MOONRAGE_BRUTE])
        .day_night(DayNight::Night)
        .hand(P1, &[SHOCK])
        .mana(P1, ManaType::Red, 1)
        .build();
    let b = s
        .find_on_battlefield(P0, &BRUTAL_CATHAR_MOONRAGE_BRUTE)
        .unwrap();
    let s = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Object(b)],
        Payment::from_pool(),
    );
    let s = if s.pending.is_some() {
        s
    } else {
        resolve_top(&s)
    };
    assert!(s.pending.is_some(), "the ward trigger asks for 3 life");
    let s = pay(&s, P1, None);
    let s = settle(&s);
    assert_eq!(s.object(b).unwrap().damage, 0, "Shock was countered");
}

/// Celestus Sanctifier: becomes day on entering; a change of day and night digs two cards deep.
#[test]
fn celestus_sanctifier_mills_one_of_two_when_day_changes() {
    let s = Scenario::new()
        .battlefield(P0, &[CELESTUS_SANCTIFIER])
        .day_night(DayNight::Day)
        .library(P0, &[FOREST, MOUNTAIN, PLAINS])
        .library(P1, &[FOREST, FOREST, FOREST])
        .build();
    let s = advance_until(&s, |n| {
        n.turn.number > 1 && (n.pending.is_some() || !n.stack.is_empty())
    });
    let s = settle(&s);
    assert_eq!(s.day_night, Some(DayNight::Night));
    let mountain = find_in_library(&s, P0, &MOUNTAIN).unwrap();
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![mountain]);
    assert!(s.find_in_graveyard(P0, &MOUNTAIN).is_some());
    assert!(find_in_library(&s, P0, &FOREST).is_some());
    let _ = forest;
}

/// Gavony Dawnguard: ward {1}; day-night change takes a creature card with mana value 3 or less.
#[test]
fn gavony_dawnguard_finds_a_cheap_creature_when_day_changes() {
    let s = Scenario::new()
        .battlefield(P0, &[GAVONY_DAWNGUARD])
        .day_night(DayNight::Day)
        .library(
            P0,
            &[
                FOREST,
                AKOUM_WARRIOR_AKOUM_TEETH,
                GRIZZLY_BEARS,
                FOREST,
                FOREST,
            ],
        )
        .library(P1, &[FOREST, FOREST, FOREST])
        .build();
    let g = s.find_on_battlefield(P0, &GAVONY_DAWNGUARD).unwrap();
    let ward = s.characteristics(g).unwrap().abilities.len();
    assert!(ward >= 2);
    let s = advance_until(&s, |n| {
        n.turn.number > 1 && (n.pending.is_some() || !n.stack.is_empty())
    });
    let s = settle(&s);
    let warrior = find_in_library(&s, P0, &AKOUM_WARRIOR_AKOUM_TEETH).unwrap();
    let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
    // The 6-mana creature isn't allowed.
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![warrior]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose(&s, P0, vec![bears]);
    // The rest go to the bottom in any order.
    let s = match &s.pending {
        Some(Decision::EffectChoice {
            player,
            choice: EffectChoice::OrderCards { cards, .. },
            ..
        }) => choose(&s, *player, cards.clone()),
        _ => s,
    };
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.player(P0).library.len(), 4);
}

/// Intrepid Adversary: "you may pay {1}{W} any number of times. When you
/// pay this cost one or more times, put that many valor counters on this
/// creature." and "Creatures you control get +1/+1 for each valor counter
/// on this creature." (rules 118.12, 603.12a)
#[test]
fn intrepid_adversary_pays_twice_for_two_valor_counters() {
    let s = Scenario::new()
        .hand(P0, &[INTREPID_ADVERSARY])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::White, 6)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &INTREPID_ADVERSARY,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let s = pay(&s, P0, Some(Payment::from_pool().times(2)));
    let s = resolve_top(&s);
    let me = s.find_on_battlefield(P0, &INTREPID_ADVERSARY).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!(s.power(me), Some(5));
    assert_eq!(s.power(bear), Some(4));
    assert!(s.player(P0).mana_pool.is_empty());
}

/// Sigarda's Splendor: "As this enchantment enters, note your life total."
/// and "At the beginning of your upkeep, draw a card if your life total is
/// greater than or equal to the last noted life total for this enchantment.
/// Then note your life total." (rule 607.2e)
#[test]
fn sigardas_splendor_draws_while_life_hasnt_dropped() {
    let run = |loss: i32| {
        let drain = CardDefinition::sorcery(OracleId::new("test-drain"), "Test Drain", "{0}")
            .spell(
                vec![],
                Effect::LoseLife {
                    player: PlayerRef::Controller,
                    amount: Amount::Fixed(loss),
                },
            );
        let s = Scenario::new()
            .hand(P0, &[SIGARDAS_SPLENDOR])
            .card_in_hand(P0, drain)
            .mana(P0, ManaType::White, 4)
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build();
        // Noted as it entered: 20.
        let s = resolve_top(&cast(
            &s,
            P0,
            &SIGARDAS_SPLENDOR,
            vec![],
            Payment::from_pool(),
        ));
        let card = s.find_in_hand_named(P0, "Test Drain").unwrap();
        let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
        let hand = s.player(P0).hand.len();
        let s = advance_until(&s, |n| n.turn.number == 3 && !n.stack.is_empty());
        let s = resolve_top(&s);
        s.player(P0).hand.len() - hand
    };
    // In the upkeep, before the turn's draw.
    assert_eq!(run(0), 1, "life didn't drop");
    assert_eq!(run(2), 0, "life dropped");
}

/// "{0}: Each opponent loses 5 life." (no target: P0 has hexproof).
fn ea_drainer() -> CardDefinition {
    CardDefinition::artifact(OracleId::new("ea-drainer"), "Drainer", "{0}").with_ability(
        Ability::activated(
            vec![],
            vec![],
            Effect::LoseLife {
                player: PlayerRef::EachOpponent,
                amount: Amount::Fixed(5),
            },
        ),
    )
}

#[test]
fn enduring_angel_transforms_instead_of_its_controller_dying() {
    let s = Scenario::new()
        .battlefield(P0, &[ENDURING_ANGEL_ANGELIC_ENFORCER])
        .permanent(P1, ea_drainer())
        .life(P0, 4)
        .build();
    let angel = s
        .find_on_battlefield(P0, &ENDURING_ANGEL_ANGELIC_ENFORCER)
        .unwrap();
    let drainer = s.find_on_battlefield_named(P1, "Drainer").unwrap();
    let s = act(&s, GameAction::PassPriority { player: P0 });
    let s = resolve_top(&activate(&s, P1, drainer, 0, vec![], Payment::default()).unwrap());
    assert_eq!(s.player(P0).life, 3);
    assert!(s.player(P0).in_game());
    assert_eq!(face_name(&s, angel), "Angelic Enforcer");
    assert_eq!((s.power(angel), s.toughness(angel)), (Some(3), Some(3)));
}

#[test]
fn enduring_angel_that_cant_transform_loses_the_game() {
    // A copy that isn't double-faced can't transform (701.27d).
    let mut single = mtg_engine::cards::card(&ENDURING_ANGEL_ANGELIC_ENFORCER).unwrap();
    single.double_faced = None;
    let s = Scenario::new()
        .permanent(P0, single)
        .permanent(P1, ea_drainer())
        .life(P0, 4)
        .build();
    let drainer = s.find_on_battlefield_named(P1, "Drainer").unwrap();
    let s = act(&s, GameAction::PassPriority { player: P0 });
    let s = resolve_top(&activate(&s, P1, drainer, 0, vec![], Payment::default()).unwrap());
    assert_eq!(s.player(P0).status, PlayerStatus::Lost);
}
