//! Behaviour tests for the red Tarkir: Dragonstorm (TDM) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn beholding(id: ObjectId) -> Payment {
    Payment {
        additional: vec![AdditionalCost::OptionalCost, AdditionalCost::Behold(id)],
        ..Payment::from_pool()
    }
}

/// Molten Exhale: 4 damage to a creature at sorcery speed; beholding a
/// Dragon (a card in hand) lets it be cast as though it had flash.
#[test]
fn molten_exhale_has_flash_when_a_dragon_is_beheld() {
    let s = Scenario::new()
        .hand(P0, &[MOLTEN_EXHALE, SHIVAN_DRAGON])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Red, 2)
        .step(Step::Upkeep)
        .build();
    let exhale = s.find_in_hand(P0, &MOLTEN_EXHALE).unwrap();
    let dragon = s.find_in_hand(P0, &SHIVAN_DRAGON).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let target = vec![Target::Object(giant)];
    assert_eq!(
        cast_from(&s, P0, exhale, target.clone(), Payment::from_pool()).unwrap_err(),
        InvalidAction::SorceryTiming
    );
    let s = resolve_top(&cast_from(&s, P0, exhale, target, beholding(dragon)).unwrap());
    assert!(s.object(giant).is_none(), "4 damage killed the 3/3");
    assert!(
        s.find_in_hand(P0, &SHIVAN_DRAGON).is_some(),
        "only revealed"
    );
}

/// Molten Exhale in a main phase needs no Dragon.
#[test]
fn molten_exhale_is_a_sorcery_without_beholding() {
    let s = Scenario::new()
        .hand(P0, &[MOLTEN_EXHALE])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MOLTEN_EXHALE,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert!(s.object(giant).is_none());
}

// ----- Helpers ---------------------------------------------------------------

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

/// A free 1/1 creature spell, for casting several spells in one turn.
fn test_turtle() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-tdm-red-turtle"),
        "Test Turtle",
        "{0}",
        &["Turtle"],
        1,
        1,
    )
}

fn turtle() -> OracleId {
    OracleId::new("test-tdm-red-turtle")
}

/// A noncreature artifact and an artifact creature, for "noncreature
/// artifact" targets.
fn test_rock() -> CardDefinition {
    CardDefinition::artifact(OracleId::new("test-tdm-red-rock"), "Test Rock", "{0}")
}

fn test_artifact_creature() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-tdm-red-golem"),
        "Test Golem",
        "{0}",
        &["Golem"],
        1,
        1,
    )
    .also_type(CardType::Artifact)
}

/// Resolves the stack until something needs an answer.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// The Warrior tokens P0 controls.
fn warrior_tokens(s: &GameState) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.card.name == "Warrior Token" && o.card.is_token && o.controller == P0)
        .map(|o| o.id)
        .collect()
}

/// Casts two free turtles in a row: the state right after the second cast
/// (its flurry trigger on top of the stack).
fn after_second_spell(s: &GameState) -> GameState {
    let s = resolve_top(&cast(s, P0, &turtle(), vec![], Payment::default()));
    cast(&s, P0, &turtle(), vec![], Payment::default())
}

// ----- Devoted Duelist ---------------------------------------------------------

/// Devoted Duelist: "Flurry — Whenever you cast your second spell each turn,
/// this creature deals 1 damage to each opponent." Haste.
#[test]
fn devoted_duelist_pings_on_the_second_spell_only() {
    let s = Scenario::new()
        .battlefield(P0, &[DEVOTED_DUELIST])
        .card_in_hand(P0, test_turtle())
        .card_in_hand(P0, test_turtle())
        .card_in_hand(P0, test_turtle())
        .build();
    let duelist = s.find_on_battlefield(P0, &DEVOTED_DUELIST).unwrap();
    assert!(s.has_keyword(duelist, Keyword::Haste));
    let first = cast(&s, P0, &turtle(), vec![], Payment::default());
    assert_eq!(first.stack.len(), 1, "no trigger for the first spell");
    let second = after_second_spell(&s);
    assert_eq!(second.stack.len(), 2, "the second spell and the trigger");
    let pinged = resolve_top(&second);
    assert_eq!(pinged.player(P1).life, 19);
    assert_eq!(pinged.player(P0).life, 20);
    let third = cast(
        &resolve_top(&pinged),
        P0,
        &turtle(),
        vec![],
        Payment::default(),
    );
    assert_eq!(third.stack.len(), 1, "no trigger for the third spell");
}

// ----- Jeskai Devotee ----------------------------------------------------------

/// Jeskai Devotee: "Flurry — … this creature gets +1/+1 until end of turn."
#[test]
fn jeskai_devotee_grows_on_the_second_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[JESKAI_DEVOTEE])
        .card_in_hand(P0, test_turtle())
        .card_in_hand(P0, test_turtle())
        .build();
    let devotee = s.find_on_battlefield(P0, &JESKAI_DEVOTEE).unwrap();
    let s = resolve_top(&after_second_spell(&s));
    assert_eq!((s.power(devotee), s.toughness(devotee)), (Some(3), Some(3)));
}

/// Jeskai Devotee: "{1}: Add {U}, {R}, or {W}. Activate only once each
/// turn."
#[test]
fn jeskai_devotee_adds_mana_once_each_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[JESKAI_DEVOTEE])
        .mana(P0, ManaType::Green, 2)
        .build();
    let devotee = s.find_on_battlefield(P0, &JESKAI_DEVOTEE).unwrap();
    // The flurry trigger is index 0, the mana ability index 1.
    let s = activate_for_mana(&s, P0, devotee, 1, Payment::from_pool(), ManaType::White).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::White), 1);
    assert!(activate_for_mana(&s, P0, devotee, 1, Payment::from_pool(), ManaType::Blue).is_err());
    // Green isn't one of its colours.
    let s = Scenario::new()
        .battlefield(P0, &[JESKAI_DEVOTEE])
        .mana(P0, ManaType::Green, 1)
        .build();
    let devotee = s.find_on_battlefield(P0, &JESKAI_DEVOTEE).unwrap();
    assert!(activate_for_mana(&s, P0, devotee, 1, Payment::from_pool(), ManaType::Green).is_err());
}

// ----- Equilibrium Adept -------------------------------------------------------

/// Equilibrium Adept: "When this creature enters, exile the top card of
/// your library. Until the end of your next turn, you may play that card."
#[test]
fn equilibrium_adept_exiles_the_top_card_and_lets_you_play_it() {
    let s = Scenario::new()
        .hand(P0, &[EQUILIBRIUM_ADEPT])
        .library(P0, &[FOREST, SHOCK])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &EQUILIBRIUM_ADEPT,
        vec![],
        Payment::from_pool(),
    ));
    let forest = exiled(&s, &FOREST);
    assert_eq!(s.player(P0).library.len(), 1);
    let played = act(&s, GameAction::play_land(P0, forest).build());
    assert!(played.find_on_battlefield(P0, &FOREST).is_some());
}

/// Equilibrium Adept: "Flurry — … this creature gains double strike until
/// end of turn."
#[test]
fn equilibrium_adept_gains_double_strike_on_the_second_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[EQUILIBRIUM_ADEPT])
        .card_in_hand(P0, test_turtle())
        .card_in_hand(P0, test_turtle())
        .build();
    let adept = s.find_on_battlefield(P0, &EQUILIBRIUM_ADEPT).unwrap();
    assert!(!s.has_keyword(adept, Keyword::DoubleStrike));
    let s = resolve_top(&after_second_spell(&s));
    assert!(s.has_keyword(adept, Keyword::DoubleStrike));
}

// ----- Fire-Rim Form -------------------------------------------------------------

/// Fire-Rim Form: "Flash. Enchant creature. When this Aura enters,
/// enchanted creature gains first strike until end of turn. Enchanted
/// creature gets +2/+0."
#[test]
fn fire_rim_form_has_flash_and_gives_plus_two_and_first_strike() {
    let s = Scenario::new()
        .hand(P0, &[FIRE_RIM_FORM])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Red, 2)
        .step(Step::Upkeep)
        .build();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &FIRE_RIM_FORM,
        vec![obj(cub)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(cub), s.toughness(cub)), (Some(4), Some(2)));
    assert!(s.has_keyword(cub, Keyword::FirstStrike));
}

// ----- Fleeting Effigy -----------------------------------------------------------

/// Fleeting Effigy: "At the beginning of your end step, return this
/// creature to its owner's hand." Only at your own end step.
#[test]
fn fleeting_effigy_returns_to_hand_at_your_end_step() {
    let s = Scenario::new()
        .battlefield(P0, &[FLEETING_EFFIGY])
        .step(Step::PostcombatMain)
        .build();
    let effigy = s.find_on_battlefield(P0, &FLEETING_EFFIGY).unwrap();
    assert!(s.has_keyword(effigy, Keyword::Haste));
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &FLEETING_EFFIGY).is_none());
    assert!(s.find_in_hand(P0, &FLEETING_EFFIGY).is_some());
}

/// Fleeting Effigy stays on the battlefield through the opponent's end step.
#[test]
fn fleeting_effigy_stays_through_the_opponents_end_step() {
    let s = Scenario::new()
        .battlefield(P0, &[FLEETING_EFFIGY])
        .active_player(P1)
        .unknown_library(P1, 3)
        .step(Step::PostcombatMain)
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert!(s.stack.is_empty());
    assert!(s.find_on_battlefield(P0, &FLEETING_EFFIGY).is_some());
}

/// Fleeting Effigy: "{2}{R}: This creature gets +2/+0 until end of turn."
#[test]
fn fleeting_effigy_pumps_for_two_red() {
    let s = Scenario::new()
        .battlefield(P0, &[FLEETING_EFFIGY])
        .mana(P0, ManaType::Red, 3)
        .build();
    let effigy = s.find_on_battlefield(P0, &FLEETING_EFFIGY).unwrap();
    let index = ability_index(&s, effigy, "+2/+0");
    let s = resolve_top(&activate(&s, P0, effigy, index, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(effigy), s.toughness(effigy)), (Some(4), Some(2)));
}

// ----- Iridescent Tiger ------------------------------------------------------------

/// Iridescent Tiger: "When this creature enters, if you cast it, add
/// {W}{U}{B}{R}{G}."
#[test]
fn iridescent_tiger_adds_five_colours_when_cast() {
    let s = Scenario::new()
        .hand(P0, &[IRIDESCENT_TIGER])
        .mana(P0, ManaType::Red, 5)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &IRIDESCENT_TIGER,
        vec![],
        Payment::from_pool(),
    ));
    for color in [
        ManaType::White,
        ManaType::Blue,
        ManaType::Black,
        ManaType::Red,
        ManaType::Green,
    ] {
        assert_eq!(s.player(P0).mana_pool.get(color), 1, "{color:?}");
    }
}

/// Iridescent Tiger put onto the battlefield without being cast adds nothing.
#[test]
fn iridescent_tiger_adds_nothing_when_it_was_not_cast() {
    let s = Scenario::new()
        .hand(P0, &[ZOMBIFY])
        .graveyard(P0, &[IRIDESCENT_TIGER])
        .mana(P0, ManaType::Black, 4)
        .build();
    let tiger = s.find_in_graveyard(P0, &IRIDESCENT_TIGER).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &ZOMBIFY,
        vec![obj(tiger)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &IRIDESCENT_TIGER).is_some());
    assert_eq!(s.player(P0).mana_pool.total(), 0);
}

// ----- Meticulous Artisan ------------------------------------------------------------

/// Meticulous Artisan: prowess, and "When this creature enters, create a
/// Treasure token."
#[test]
fn meticulous_artisan_makes_a_treasure_and_has_prowess() {
    let s = Scenario::new()
        .hand(P0, &[METICULOUS_ARTISAN, SHOCK])
        .mana(P0, ManaType::Red, 5)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &METICULOUS_ARTISAN,
        vec![],
        Payment::from_pool(),
    ));
    let artisan = s.find_on_battlefield(P0, &METICULOUS_ARTISAN).unwrap();
    assert!(
        s.permanents()
            .any(|o| o.card.name == "Treasure Token" && o.controller == P0)
    );
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert_eq!((s.power(artisan), s.toughness(artisan)), (Some(4), Some(4)));
}

// ----- Narset's Rebuke ------------------------------------------------------------------

/// Narset's Rebuke: 5 damage to target creature, add {U}{R}{W}; a creature
/// that would die this turn is exiled instead.
#[test]
fn narsets_rebuke_damages_adds_mana_and_exiles_what_dies() {
    let s = Scenario::new()
        .hand(P0, &[NARSETS_REBUKE])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Red, 5)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &NARSETS_REBUKE,
        vec![obj(giant)],
        Payment::from_pool(),
    ));
    assert!(s.object(giant).is_none());
    assert!(
        s.find_in_graveyard(P1, &HILL_GIANT).is_none(),
        "exiled instead"
    );
    exiled(&s, &HILL_GIANT);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Blue), 1);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 1);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::White), 1);
}

/// A creature that survives the 5 damage stays and isn't exiled.
#[test]
fn narsets_rebuke_leaves_a_survivor_alone() {
    let big = CardDefinition::creature(OracleId::new("test-tdm-red-big"), "Big", "{0}", &[], 6, 6);
    let s = Scenario::new()
        .hand(P0, &[NARSETS_REBUKE])
        .permanent(P1, big)
        .mana(P0, ManaType::Red, 5)
        .build();
    let big = s.find_on_battlefield_named(P1, "Big").unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &NARSETS_REBUKE,
        vec![obj(big)],
        Payment::from_pool(),
    ));
    assert!(s.object(big).is_some());
    assert!(s.exile.is_empty());
}

// ----- Overwhelming Surge --------------------------------------------------------------------

fn surge_position() -> (GameState, ObjectId) {
    let s = Scenario::new()
        .hand(P0, &[OVERWHELMING_SURGE])
        .battlefield(P1, &[HILL_GIANT])
        .permanent(P1, test_rock())
        .permanent(P1, test_artifact_creature())
        .mana(P0, ManaType::Red, 3)
        .build();
    let card = s.find_in_hand(P0, &OVERWHELMING_SURGE).unwrap();
    (s, card)
}

fn cast_surge(
    s: &GameState,
    card: ObjectId,
    targets: Vec<Target>,
    modes: Vec<usize>,
) -> Result<GameState, InvalidAction> {
    apply(
        s,
        GameAction::cast(P0, card)
            .targets(targets)
            .modes(modes)
            .payment(Payment::from_pool())
            .build(),
        &ApplyFlags::NONE,
    )
}

/// Overwhelming Surge, both modes: 3 damage to a creature and destroy a
/// noncreature artifact.
#[test]
fn overwhelming_surge_can_do_both() {
    let (s, card) = surge_position();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let rock = s.find_on_battlefield_named(P1, "Test Rock").unwrap();
    let s = resolve_top(&cast_surge(&s, card, vec![obj(giant), obj(rock)], vec![0, 1]).unwrap());
    assert!(s.object(giant).is_none());
    assert!(s.object(rock).is_none());
}

/// Each mode alone works, and the artifact mode refuses an artifact creature
/// and the damage mode a non-creature.
#[test]
fn overwhelming_surge_modes_work_alone_and_refuse_illegal_targets() {
    let (s, card) = surge_position();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let rock = s.find_on_battlefield_named(P1, "Test Rock").unwrap();
    let golem = s.find_on_battlefield_named(P1, "Test Golem").unwrap();
    let damage = resolve_top(&cast_surge(&s, card, vec![obj(giant)], vec![0]).unwrap());
    assert!(damage.object(giant).is_none());
    assert!(damage.object(rock).is_some());
    let destroy = resolve_top(&cast_surge(&s, card, vec![obj(rock)], vec![1]).unwrap());
    assert!(destroy.object(rock).is_none());
    assert!(destroy.object(giant).is_some());
    assert!(
        cast_surge(&s, card, vec![obj(golem)], vec![1]).is_err(),
        "an artifact creature"
    );
    assert!(
        cast_surge(&s, card, vec![obj(rock)], vec![0]).is_err(),
        "a noncreature"
    );
    assert!(
        cast_surge(&s, card, vec![], vec![]).is_err(),
        "at least one mode"
    );
}

/// Answers a pending trigger-target choice, if there is one.
fn answer_targets(s: &GameState, targets: Vec<Target>) -> GameState {
    match &s.pending {
        Some(Decision::TriggerTargets { .. }) => choose_targets(s, P0, targets),
        _ => s.clone(),
    }
}

fn try_choose_targets(s: &GameState, targets: Vec<Target>) -> Result<GameState, InvalidAction> {
    apply(
        s,
        GameAction::ChooseTargets {
            player: P0,
            targets,
        },
        &ApplyFlags::NONE,
    )
}

// ----- Rescue Leopard ------------------------------------------------------------------

/// Rescue Leopard: "Whenever this creature becomes tapped, you may discard a
/// card. If you do, draw a card."
#[test]
fn rescue_leopard_may_rummage_when_it_becomes_tapped() {
    let s = Scenario::new()
        .battlefield(P0, &[RESCUE_LEOPARD])
        .hand(P0, &[FOREST])
        .library(P0, &[ISLAND])
        .step(Step::DeclareAttackers)
        .build();
    let leopard = s.find_on_battlefield(P0, &RESCUE_LEOPARD).unwrap();
    let s = settle(&attack(&s, P0, &[leopard], P1));
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let yes = choose(&s, P0, vec![forest]);
    assert!(yes.find_in_graveyard(P0, &FOREST).is_some());
    assert!(yes.find_in_hand(P0, &ISLAND).is_some());
    let no = choose(&s, P0, vec![]);
    assert!(no.find_in_hand(P0, &FOREST).is_some());
    assert!(no.find_in_hand(P0, &ISLAND).is_none());
}

// ----- Reverberating Summons ---------------------------------------------------------------

/// Reverberating Summons: with two spells cast, at the beginning of combat
/// it becomes a 3/3 Monk creature with haste until end of turn.
#[test]
fn reverberating_summons_becomes_a_monk_after_two_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[REVERBERATING_SUMMONS])
        .card_in_hand(P0, test_turtle())
        .card_in_hand(P0, test_turtle())
        .build();
    let summons = s.find_on_battlefield(P0, &REVERBERATING_SUMMONS).unwrap();
    assert_eq!(s.power(summons), None, "an enchantment");
    let s = settle(&after_second_spell(&s));
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = resolve_top(&s);
    assert_eq!((s.power(summons), s.toughness(summons)), (Some(3), Some(3)));
    assert!(s.has_keyword(summons, Keyword::Haste));
    let c = s.characteristics(summons).unwrap();
    assert!(c.has_subtype("Monk"));
    assert!(
        c.types.contains(&CardType::Enchantment),
        "in addition to its other types"
    );
}

/// With only one spell cast it stays an enchantment.
#[test]
fn reverberating_summons_needs_two_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[REVERBERATING_SUMMONS])
        .card_in_hand(P0, test_turtle())
        .build();
    let summons = s.find_on_battlefield(P0, &REVERBERATING_SUMMONS).unwrap();
    let s = settle(&cast(&s, P0, &turtle(), vec![], Payment::default()));
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(s.power(summons), None);
}

/// Reverberating Summons: "{1}{R}, Discard your hand, Sacrifice this
/// enchantment: Draw two cards."
#[test]
fn reverberating_summons_discards_the_hand_and_draws_two() {
    let s = Scenario::new()
        .battlefield(P0, &[REVERBERATING_SUMMONS])
        .hand(P0, &[FOREST, ISLAND, SWAMP])
        .library(P0, &[MOUNTAIN, PLAINS])
        .mana(P0, ManaType::Red, 2)
        .build();
    let summons = s.find_on_battlefield(P0, &REVERBERATING_SUMMONS).unwrap();
    let index = ability_index(&s, summons, "Draw two cards");
    let s = resolve_top(&activate(&s, P0, summons, index, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P0, &REVERBERATING_SUMMONS).is_none());
    assert_eq!(s.player(P0).hand.len(), 2);
    assert!(s.find_in_hand(P0, &MOUNTAIN).is_some());
    assert!(s.find_in_hand(P0, &PLAINS).is_some());
    assert_eq!(
        s.player(P0).graveyard.len(),
        4,
        "three discarded plus the enchantment"
    );
}

// ----- Sarkhan, Dragon Ascendant ------------------------------------------------------------

/// Sarkhan: "When Sarkhan enters, you may behold a Dragon. If you do, create
/// a Treasure token." Beholding a Dragon card in hand.
#[test]
fn sarkhan_makes_a_treasure_when_a_dragon_is_beheld() {
    let s = Scenario::new()
        .hand(P0, &[SARKHAN_DRAGON_ASCENDANT, SHIVAN_DRAGON])
        .mana(P0, ManaType::Red, 2)
        .build();
    let dragon = s.find_in_hand(P0, &SHIVAN_DRAGON).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &SARKHAN_DRAGON_ASCENDANT,
        vec![],
        Payment::from_pool(),
    ));
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Behold { .. },
            ..
        })
    ));
    let s = choose(&s, P0, vec![dragon]);
    assert!(
        s.permanents()
            .any(|o| o.card.name == "Treasure Token" && o.controller == P0)
    );
    assert!(
        s.find_in_hand(P0, &SHIVAN_DRAGON).is_some(),
        "only revealed"
    );
}

/// Declining to behold (or having no Dragon) makes no Treasure.
#[test]
fn sarkhan_makes_no_treasure_without_beholding() {
    let s = Scenario::new()
        .hand(P0, &[SARKHAN_DRAGON_ASCENDANT, SHIVAN_DRAGON])
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &SARKHAN_DRAGON_ASCENDANT,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose(&s, P0, vec![]);
    assert!(!s.permanents().any(|o| o.card.name == "Treasure Token"));
    let bare = Scenario::new()
        .hand(P0, &[SARKHAN_DRAGON_ASCENDANT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let bare = settle(&cast(
        &bare,
        P0,
        &SARKHAN_DRAGON_ASCENDANT,
        vec![],
        Payment::from_pool(),
    ));
    assert!(!bare.permanents().any(|o| o.card.name == "Treasure Token"));
}

/// Sarkhan: "Whenever a Dragon you control enters, put a +1/+1 counter on
/// Sarkhan. Until end of turn, Sarkhan becomes a Dragon in addition to his
/// other types and gains flying."
#[test]
fn sarkhan_grows_and_flies_when_a_dragon_enters() {
    let s = Scenario::new()
        .battlefield(P0, &[SARKHAN_DRAGON_ASCENDANT])
        .hand(P0, &[SHIVAN_DRAGON])
        .mana(P0, ManaType::Red, 6)
        .build();
    let sarkhan = s
        .find_on_battlefield(P0, &SARKHAN_DRAGON_ASCENDANT)
        .unwrap();
    assert!(!s.characteristics(sarkhan).unwrap().has_subtype("Dragon"));
    let s = settle(&cast(&s, P0, &SHIVAN_DRAGON, vec![], Payment::from_pool()));
    assert_eq!((s.power(sarkhan), s.toughness(sarkhan)), (Some(3), Some(3)));
    assert!(s.has_keyword(sarkhan, Keyword::Flying));
    assert!(s.characteristics(sarkhan).unwrap().has_subtype("Dragon"));
    assert!(s.characteristics(sarkhan).unwrap().has_subtype("Human"));
}

/// A non-Dragon entering does nothing.
#[test]
fn sarkhan_ignores_non_dragons_and_opposing_dragons() {
    let s = Scenario::new()
        .battlefield(P0, &[SARKHAN_DRAGON_ASCENDANT])
        .hand(P0, &[BEAR_CUB])
        .hand(P1, &[SHIVAN_DRAGON])
        .mana(P0, ManaType::Green, 2)
        .build();
    let sarkhan = s
        .find_on_battlefield(P0, &SARKHAN_DRAGON_ASCENDANT)
        .unwrap();
    let s = settle(&cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()));
    assert_eq!((s.power(sarkhan), s.toughness(sarkhan)), (Some(2), Some(2)));
    assert!(!s.has_keyword(sarkhan, Keyword::Flying));
}

// ----- Seize Opportunity -----------------------------------------------------------------------

/// Seize Opportunity, first mode: exile the top two cards; until the end of
/// your next turn you may play those cards.
#[test]
fn seize_opportunity_exiles_two_cards_you_may_play() {
    let s = Scenario::new()
        .hand(P0, &[SEIZE_OPPORTUNITY])
        .library(P0, &[FOREST, SHOCK, ISLAND])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &SEIZE_OPPORTUNITY,
        vec![],
        Payment::from_pool(),
        Some(0),
    ));
    assert_eq!(s.player(P0).library.len(), 1);
    let forest = exiled(&s, &FOREST);
    let shock = exiled(&s, &SHOCK);
    let s = act(&s, GameAction::play_land(P0, forest).build());
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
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
}

/// Seize Opportunity, second mode: up to two target creatures each get
/// +2/+1 until end of turn (one, two, or none; not three).
#[test]
fn seize_opportunity_pumps_up_to_two_creatures() {
    let s = Scenario::new()
        .hand(P0, &[SEIZE_OPPORTUNITY])
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS, HILL_GIANT])
        .mana(P0, ManaType::Red, 3)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let two = resolve_top(&cast_mode(
        &s,
        P0,
        &SEIZE_OPPORTUNITY,
        vec![obj(cub), obj(lions)],
        Payment::from_pool(),
        Some(1),
    ));
    assert_eq!((two.power(cub), two.toughness(cub)), (Some(4), Some(3)));
    assert_eq!((two.power(lions), two.toughness(lions)), (Some(4), Some(2)));
    assert_eq!((two.power(giant), two.toughness(giant)), (Some(3), Some(3)));
    let one = resolve_top(&cast_mode(
        &s,
        P0,
        &SEIZE_OPPORTUNITY,
        vec![obj(giant)],
        Payment::from_pool(),
        Some(1),
    ));
    assert_eq!((one.power(giant), one.toughness(giant)), (Some(5), Some(4)));
    let card = s.find_in_hand(P0, &SEIZE_OPPORTUNITY).unwrap();
    let three = apply(
        &s,
        GameAction::cast(P0, card)
            .targets(vec![obj(cub), obj(lions), obj(giant)])
            .mode(1)
            .payment(Payment::from_pool())
            .build(),
        &ApplyFlags::NONE,
    );
    assert!(three.is_err(), "three targets");
}

// ----- Cori-Steel Cutter ------------------------------------------------------------------------

/// Cori-Steel Cutter: "Equipped creature gets +1/+1 and has trample and
/// haste."
#[test]
fn cori_steel_cutter_gives_plus_one_trample_and_haste() {
    let s = Scenario::new()
        .attached(P0, &CORI_STEEL_CUTTER, P0, &BEAR_CUB)
        .battlefield(P0, &[BEAR_CUB])
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!((s.power(cub), s.toughness(cub)), (Some(3), Some(3)));
    assert!(s.has_keyword(cub, Keyword::Trample));
    assert!(s.has_keyword(cub, Keyword::Haste));
}

fn cutter_flurry() -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[CORI_STEEL_CUTTER])
        .card_in_hand(P0, test_turtle())
        .card_in_hand(P0, test_turtle())
        .build();
    resolve_top(&after_second_spell(&s))
}

/// Cori-Steel Cutter: "Flurry — … create a 1/1 white Monk creature token with
/// prowess. You may attach this Equipment to it." Attached.
#[test]
fn cori_steel_cutter_flurry_makes_a_monk_and_may_attach() {
    let s = cutter_flurry();
    assert!(s.pending.is_some(), "the optional attach");
    let s = option(&s, P0, 1);
    let monk = s.find_on_battlefield_named(P0, "Monk Token").unwrap();
    assert!(s.object(monk).unwrap().card.is_token);
    assert_eq!((s.power(monk), s.toughness(monk)), (Some(2), Some(2)));
    assert!(s.has_keyword(monk, Keyword::Trample));
    let cutter = s.find_on_battlefield(P0, &CORI_STEEL_CUTTER).unwrap();
    assert_eq!(s.object(cutter).unwrap().attached_to, Some(monk));
}

/// Declined: the Monk stays a plain 1/1 and the Equipment unattached.
#[test]
fn cori_steel_cutter_flurry_may_decline_to_attach() {
    let s = option(&cutter_flurry(), P0, 0);
    let monk = s.find_on_battlefield_named(P0, "Monk Token").unwrap();
    assert_eq!((s.power(monk), s.toughness(monk)), (Some(1), Some(1)));
    let cutter = s.find_on_battlefield(P0, &CORI_STEEL_CUTTER).unwrap();
    assert_eq!(s.object(cutter).unwrap().attached_to, None);
}

// ----- Breaching Dragonstorm -----------------------------------------------------------------------

fn breaching_position(library: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .hand(P0, &[BREACHING_DRAGONSTORM])
        .library(P0, library)
        .mana(P0, ManaType::Red, 5)
        .build();
    settle(&cast(
        &s,
        P0,
        &BREACHING_DRAGONSTORM,
        vec![],
        Payment::from_pool(),
    ))
}

/// Breaching Dragonstorm: exile until a nonland card; cast it free.
#[test]
fn breaching_dragonstorm_casts_the_nonland_card_for_free() {
    let s = breaching_position(&[FOREST, MOUNTAIN, BEAR_CUB, ISLAND]);
    let cub = exiled(&s, &BEAR_CUB);
    let s = cast_from(&s, P0, cub, vec![], free()).unwrap();
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_none());
    assert_eq!(s.player(P0).library.len(), 1, "the Island is untouched");
    assert_eq!(s.exile.len(), 2, "the exiled lands stay exiled");
}

/// Declining to cast puts that card into your hand (the lands stay exiled).
#[test]
fn breaching_dragonstorm_declined_puts_the_card_in_hand() {
    let s = breaching_position(&[FOREST, MOUNTAIN, BEAR_CUB, ISLAND]);
    let s = option(&s, P0, 0);
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert_eq!(s.exile.len(), 2);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
}

/// A card with mana value 8 can be cast free; one with mana value 10 can't, so
/// it goes to hand.
#[test]
fn breaching_dragonstorm_mana_value_limit_is_eight() {
    let eight = breaching_position(&[UGIN_THE_SPIRIT_DRAGON, ISLAND]);
    assert!(matches!(
        eight.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::CastIfAble { .. },
            ..
        })
    ));
    let ten = breaching_position(&[EMRAKUL_THE_EXIGENT_DOOM, ISLAND]);
    assert!(ten.pending.is_none());
    assert!(ten.find_in_hand(P0, &EMRAKUL_THE_EXIGENT_DOOM).is_some());
    assert!(ten.stack.is_empty());
}

/// "When a Dragon you control enters, return this enchantment to its owner's
/// hand."
#[test]
fn breaching_dragonstorm_returns_when_a_dragon_enters() {
    let s = Scenario::new()
        .battlefield(P0, &[BREACHING_DRAGONSTORM])
        .hand(P0, &[SHIVAN_DRAGON])
        .mana(P0, ManaType::Red, 6)
        .build();
    let s = settle(&cast(&s, P0, &SHIVAN_DRAGON, vec![], Payment::from_pool()));
    assert!(s.find_in_hand(P0, &BREACHING_DRAGONSTORM).is_some());
}

// ----- Dracogenesis ---------------------------------------------------------------------------------------

/// Dracogenesis: "You may cast Dragon spells without paying their mana
/// costs."
#[test]
fn dracogenesis_casts_dragons_for_free_only() {
    let s = Scenario::new()
        .battlefield(P0, &[DRACOGENESIS])
        .hand(P0, &[SHIVAN_DRAGON, BEAR_CUB])
        .build();
    let dragon = s.find_in_hand(P0, &SHIVAN_DRAGON).unwrap();
    let cub = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    let s2 = resolve_top(&cast_from(&s, P0, dragon, vec![], free()).unwrap());
    assert!(s2.find_on_battlefield(P0, &SHIVAN_DRAGON).is_some());
    assert!(
        cast_from(&s, P0, cub, vec![], free()).is_err(),
        "not a Dragon"
    );
    let without = Scenario::new().hand(P0, &[SHIVAN_DRAGON]).build();
    let dragon = without.find_in_hand(P0, &SHIVAN_DRAGON).unwrap();
    assert!(
        cast_from(&without, P0, dragon, vec![], free()).is_err(),
        "no Dracogenesis"
    );
}

// ----- Magmatic Hellkite -------------------------------------------------------------------------------------

fn hellkite_position() -> GameState {
    Scenario::new()
        .hand(P0, &[MAGMATIC_HELLKITE])
        .battlefield(P0, &[EVOLVING_WILDS])
        .battlefield(P1, &[EVOLVING_WILDS, FOREST])
        .library(P1, &[MOUNTAIN, ISLAND])
        .mana(P0, ManaType::Red, 4)
        .build()
}

/// Magmatic Hellkite: destroys a nonbasic land; its controller fetches a
/// basic land tapped with a stun counter.
#[test]
fn magmatic_hellkite_replaces_a_nonbasic_land_with_a_stunned_basic() {
    let s = hellkite_position();
    let wilds = s.find_on_battlefield(P1, &EVOLVING_WILDS).unwrap();
    let hellkite = s.find_in_hand(P0, &MAGMATIC_HELLKITE).unwrap();
    let s = cast_from(&s, P0, hellkite, vec![], Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    let s = answer_targets(&s, vec![obj(wilds)]);
    let s = resolve_top(&s);
    assert!(s.object(wilds).is_none(), "destroyed");
    assert!(s.find_in_graveyard(P1, &EVOLVING_WILDS).is_some());
    let s = choose(&s, P1, vec![s.player(P1).library[0]]);
    let mountain = s.find_on_battlefield(P1, &MOUNTAIN).unwrap();
    let o = s.object(mountain).unwrap();
    assert!(o.tapped);
    assert_eq!(o.counter(&CounterKind::Named("stun".into())), 1);
    assert_eq!(s.player(P1).library.len(), 1);
    // Its controller is the opponent: P0 got nothing.
    assert!(s.find_on_battlefield(P0, &MOUNTAIN).is_none());
    assert!(s.has_keyword(
        s.find_on_battlefield(P0, &MAGMATIC_HELLKITE).unwrap(),
        Keyword::Flying
    ));
}

/// "Puts it onto the battlefield tapped with a stun counter on it": the land
/// enters with the counter (rule 122.6a), so an enters trigger sees it.
#[test]
fn magmatic_hellkite_land_enters_with_the_stun_counter() {
    // "Whenever a land with a counter on it enters under your control, you
    // gain 1 life."
    let watcher = CardDefinition::enchantment(
        OracleId::new("test-tdm-counter-watcher"),
        "Test Counter Watcher",
        "{0}",
    )
    .with_ability(
        Ability::triggered(
            Trigger::enters(
                ObjectFilter::permanent()
                    .with(Predicate::Type(vec![CardType::Land]))
                    .you_control()
                    .with_any_counter(),
            ),
            vec![],
            Effect::gain_life(1),
        )
        .with_text(
            "Whenever a land with a counter on it enters under your control, you gain 1 life.",
        ),
    );
    let s = Scenario::new()
        .hand(P0, &[MAGMATIC_HELLKITE])
        .battlefield(P1, &[EVOLVING_WILDS])
        .permanent(P1, watcher)
        .library(P1, &[MOUNTAIN, ISLAND])
        .mana(P0, ManaType::Red, 4)
        .build();
    let wilds = s.find_on_battlefield(P1, &EVOLVING_WILDS).unwrap();
    let hellkite = s.find_in_hand(P0, &MAGMATIC_HELLKITE).unwrap();
    let s = cast_from(&s, P0, hellkite, vec![], Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    let s = answer_targets(&s, vec![obj(wilds)]);
    let s = resolve_top(&s);
    let s = choose(&s, P1, vec![s.player(P1).library[0]]);
    let s = settle(&s);
    let mountain = s.find_on_battlefield(P1, &MOUNTAIN).unwrap();
    assert!(s.object(mountain).unwrap().tapped);
    assert_eq!(s.player(P1).life, 21, "the land entered with its counter");
}

/// If the search finds nothing, no counter lands anywhere (the destroyed land
/// isn't touched).
#[test]
fn magmatic_hellkite_with_no_basic_found_stuns_nothing() {
    let s = hellkite_position();
    let wilds = s.find_on_battlefield(P1, &EVOLVING_WILDS).unwrap();
    let hellkite = s.find_in_hand(P0, &MAGMATIC_HELLKITE).unwrap();
    let s = cast_from(&s, P0, hellkite, vec![], Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    let s = answer_targets(&s, vec![obj(wilds)]);
    let s = resolve_top(&s);
    let s = choose(&s, P1, vec![]);
    assert!(s.find_on_battlefield(P1, &MOUNTAIN).is_none());
    assert!(
        s.permanents()
            .all(|o| o.counter(&CounterKind::Named("stun".into())) == 0)
    );
}

/// Basic lands and your own lands aren't legal targets.
#[test]
fn magmatic_hellkite_only_targets_opposing_nonbasic_lands() {
    let s = hellkite_position();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let own = s.find_on_battlefield(P0, &EVOLVING_WILDS).unwrap();
    let hellkite = s.find_in_hand(P0, &MAGMATIC_HELLKITE).unwrap();
    let s = cast_from(&s, P0, hellkite, vec![], Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    match &s.pending {
        Some(Decision::TriggerTargets { .. }) => {
            assert!(try_choose_targets(&s, vec![obj(forest)]).is_err());
            assert!(try_choose_targets(&s, vec![obj(own)]).is_err());
        }
        // With one legal target it's chosen for you.
        other => assert!(other.is_none(), "{other:?}"),
    }
}

// ----- Mobilize creatures: Shock Brigade, Stadium Headliner, Zurgo's Vanguard -------------------------

/// Attacks with `attacker` from the declare-attackers step and settles.
fn attack_and_settle(s: &GameState, attacker: ObjectId) -> GameState {
    settle(&attack(s, P0, &[attacker], P1))
}

/// Shock Brigade: menace, and mobilize 1: a tapped and attacking Warrior,
/// sacrificed at the next end step.
#[test]
fn shock_brigade_has_menace_and_mobilizes_one_warrior() {
    let s = Scenario::new()
        .battlefield(P0, &[SHOCK_BRIGADE])
        .step(Step::DeclareAttackers)
        .build();
    let brigade = s.find_on_battlefield(P0, &SHOCK_BRIGADE).unwrap();
    assert!(s.has_keyword(brigade, Keyword::Menace));
    let s = attack_and_settle(&s, brigade);
    let tokens = warrior_tokens(&s);
    assert_eq!(tokens.len(), 1);
    let warrior = s.object(tokens[0]).unwrap();
    assert!(warrior.tapped);
    assert_eq!(warrior.attacking, Some(AttackTarget::Player(P1)));
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = settle(&s);
    assert!(warrior_tokens(&s).is_empty(), "sacrificed at the end step");
}

/// Stadium Headliner: mobilize 1.
#[test]
fn stadium_headliner_mobilizes_one_warrior() {
    let s = Scenario::new()
        .battlefield(P0, &[STADIUM_HEADLINER])
        .step(Step::DeclareAttackers)
        .build();
    let headliner = s.find_on_battlefield(P0, &STADIUM_HEADLINER).unwrap();
    let s = attack_and_settle(&s, headliner);
    assert_eq!(warrior_tokens(&s).len(), 1);
}

fn headliner_blast(others: &[OracleId]) -> (GameState, ObjectId) {
    let s = Scenario::new()
        .battlefield(P0, &[STADIUM_HEADLINER])
        .battlefield(P0, others)
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let headliner = s.find_on_battlefield(P0, &STADIUM_HEADLINER).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let index = ability_index(&s, headliner, "Sacrifice this creature");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            headliner,
            index,
            vec![obj(giant)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.object(headliner).is_none(), "sacrificed");
    (s, giant)
}

/// Stadium Headliner: "{1}{R}, Sacrifice this creature: It deals damage equal
/// to the number of creatures you control to target creature." Counted
/// after the sacrifice: three other creatures kill a 3/3.
#[test]
fn stadium_headliner_deals_damage_equal_to_creatures_you_control() {
    let (s, giant) = headliner_blast(&[BEAR_CUB, SAVANNAH_LIONS, LLANOWAR_ELVES]);
    assert!(s.object(giant).is_none(), "3 damage");
    let (s, giant) = headliner_blast(&[BEAR_CUB, SAVANNAH_LIONS]);
    assert_eq!(
        s.object(giant).unwrap().damage,
        2,
        "Headliner no longer counts"
    );
}

/// Zurgo's Vanguard: "power is equal to the number of creatures you control",
/// and mobilize 1 (the Warrior counts).
#[test]
fn zurgos_vanguard_power_counts_creatures_you_control() {
    let s = Scenario::new()
        .battlefield(P0, &[ZURGOS_VANGUARD])
        .battlefield(P1, &[HILL_GIANT])
        .step(Step::DeclareAttackers)
        .build();
    let vanguard = s.find_on_battlefield(P0, &ZURGOS_VANGUARD).unwrap();
    assert_eq!(
        (s.power(vanguard), s.toughness(vanguard)),
        (Some(1), Some(3))
    );
    let s = attack_and_settle(&s, vanguard);
    assert_eq!(warrior_tokens(&s).len(), 1);
    assert_eq!(s.power(vanguard), Some(2), "itself and the Warrior");
    let more = Scenario::new()
        .battlefield(P0, &[ZURGOS_VANGUARD, BEAR_CUB, SAVANNAH_LIONS])
        .build();
    let vanguard = more.find_on_battlefield(P0, &ZURGOS_VANGUARD).unwrap();
    assert_eq!(more.power(vanguard), Some(3));
}

// ----- War Effort ------------------------------------------------------------------------------------

/// War Effort: "Creatures you control get +1/+0. Whenever you attack, create
/// a 1/1 red Warrior creature token that's tapped and attacking. Sacrifice
/// it at the beginning of the next end step."
#[test]
fn war_effort_pumps_and_makes_a_warrior_when_you_attack() {
    let s = Scenario::new()
        .battlefield(P0, &[WAR_EFFORT, BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .step(Step::DeclareAttackers)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    assert_eq!(s.power(cub), Some(3));
    assert_eq!(s.power(lions), Some(2), "only your creatures");
    let s = attack_and_settle(&s, cub);
    let tokens = warrior_tokens(&s);
    assert_eq!(tokens.len(), 1);
    let warrior = s.object(tokens[0]).unwrap();
    assert!(warrior.tapped);
    assert_eq!(warrior.attacking, Some(AttackTarget::Player(P1)));
    assert_eq!(s.power(tokens[0]), Some(2), "1/1 plus the anthem");
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = settle(&s);
    assert!(warrior_tokens(&s).is_empty());
}

// ----- Shocking Sharpshooter -------------------------------------------------------------------------

/// Shocking Sharpshooter: "Whenever another creature you control enters,
/// this creature deals 1 damage to target opponent." Reach.
#[test]
fn shocking_sharpshooter_pings_when_another_creature_enters() {
    let s = Scenario::new()
        .battlefield(P0, &[SHOCKING_SHARPSHOOTER])
        .card_in_hand(P0, test_turtle())
        .build();
    let sharpshooter = s.find_on_battlefield(P0, &SHOCKING_SHARPSHOOTER).unwrap();
    assert!(s.has_keyword(sharpshooter, Keyword::Reach));
    let s = resolve_top(&cast(&s, P0, &turtle(), vec![], Payment::default()));
    let s = answer_targets(&s, vec![Target::Player(P1)]);
    let s = settle(&s);
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P0).life, 20);
}

/// It doesn't trigger for itself or for the opponent's creatures, and can't
/// target you.
#[test]
fn shocking_sharpshooter_ignores_itself_and_opposing_creatures() {
    let s = Scenario::new()
        .hand(P0, &[SHOCKING_SHARPSHOOTER])
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &SHOCKING_SHARPSHOOTER,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.pending.is_none());
    assert_eq!(s.player(P1).life, 20);
    let theirs = Scenario::new()
        .battlefield(P0, &[SHOCKING_SHARPSHOOTER])
        .card_in_hand(P1, test_turtle())
        .active_player(P1)
        .build();
    let theirs = settle(&cast_from_hand_of(&theirs, P1));
    assert_eq!(theirs.player(P1).life, 20);
    assert_eq!(theirs.player(P0).life, 20);
    // Target "opponent": you aren't one.
    let own = Scenario::new()
        .battlefield(P0, &[SHOCKING_SHARPSHOOTER])
        .card_in_hand(P0, test_turtle())
        .build();
    let own = resolve_top(&cast(&own, P0, &turtle(), vec![], Payment::default()));
    if matches!(own.pending, Some(Decision::TriggerTargets { .. })) {
        assert!(try_choose_targets(&own, vec![Target::Player(P0)]).is_err());
    }
}

fn cast_from_hand_of(s: &GameState, player: PlayerId) -> GameState {
    resolve_top(&cast(s, player, &turtle(), vec![], Payment::default()))
}

// ----- Stormscale Scion ----------------------------------------------------------------------------------

/// Stormscale Scion: "Other Dragons you control get +1/+1."
#[test]
fn stormscale_scion_buffs_only_your_other_dragons() {
    let s = Scenario::new()
        .battlefield(P0, &[STORMSCALE_SCION, SHIVAN_DRAGON, BEAR_CUB])
        .battlefield(P1, &[SHIVAN_DRAGON])
        .build();
    let scion = s.find_on_battlefield(P0, &STORMSCALE_SCION).unwrap();
    let mine = s.find_on_battlefield(P0, &SHIVAN_DRAGON).unwrap();
    let theirs = s.find_on_battlefield(P1, &SHIVAN_DRAGON).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(s.has_keyword(scion, Keyword::Flying));
    assert_eq!((s.power(scion), s.toughness(scion)), (Some(4), Some(4)));
    assert_eq!((s.power(mine), s.toughness(mine)), (Some(6), Some(6)));
    assert_eq!((s.power(theirs), s.toughness(theirs)), (Some(5), Some(5)));
    assert_eq!(s.power(cub), Some(2));
}

/// Stormscale Scion's storm: a copy for each spell cast before it (copies
/// become tokens).
#[test]
fn stormscale_scion_storm_copies_it_for_each_earlier_spell() {
    let s = Scenario::new()
        .hand(P0, &[STORMSCALE_SCION])
        .card_in_hand(P0, test_turtle())
        .card_in_hand(P0, test_turtle())
        .mana(P0, ManaType::Red, 6)
        .build();
    let s = settle(&after_second_spell(&s));
    let s = settle(&cast(
        &s,
        P0,
        &STORMSCALE_SCION,
        vec![],
        Payment::from_pool(),
    ));
    let scions: Vec<_> = s
        .permanents()
        .filter(|o| o.card.name == "Stormscale Scion" && o.controller == P0)
        .collect();
    assert_eq!(scions.len(), 3, "the card and two copies");
    assert_eq!(scions.iter().filter(|o| o.card.is_token).count(), 2);
    // With no earlier spell there are no copies.
    let alone = Scenario::new()
        .hand(P0, &[STORMSCALE_SCION])
        .mana(P0, ManaType::Red, 6)
        .build();
    let alone = settle(&cast(
        &alone,
        P0,
        &STORMSCALE_SCION,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(
        alone
            .permanents()
            .filter(|o| o.card.name == "Stormscale Scion")
            .count(),
        1
    );
}

// ----- Stormshriek Feral // Flush Out ---------------------------------------------------------------------------

/// Stormshriek Feral: a 3/3 flying haste Dragon with "{1}{R}: This creature
/// gets +1/+0 until end of turn."
#[test]
fn stormshriek_feral_is_a_hasty_flier_that_firebreathes() {
    let s = Scenario::new()
        .hand(P0, &[STORMSHRIEK_FERAL_FLUSH_OUT])
        .mana(P0, ManaType::Red, 7)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &STORMSHRIEK_FERAL_FLUSH_OUT,
        vec![],
        Payment::from_pool(),
    ));
    let feral = s
        .find_on_battlefield(P0, &STORMSHRIEK_FERAL_FLUSH_OUT)
        .unwrap();
    assert_eq!((s.power(feral), s.toughness(feral)), (Some(3), Some(3)));
    assert!(s.has_keyword(feral, Keyword::Flying));
    assert!(s.has_keyword(feral, Keyword::Haste));
    let index = ability_index(&s, feral, "+1/+0");
    let s = resolve_top(&activate(&s, P0, feral, index, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(feral), Some(4));
}

/// Flush Out (the Omen): discard a card, and if you do, draw two cards; then
/// it is shuffled into its owner's library.
#[test]
fn flush_out_discards_to_draw_two_and_shuffles_into_the_library() {
    let s = Scenario::new()
        .hand(P0, &[STORMSHRIEK_FERAL_FLUSH_OUT, FOREST])
        .library(P0, &[ISLAND, SWAMP, MOUNTAIN])
        .mana(P0, ManaType::Red, 2)
        .build();
    let card = s.find_in_hand(P0, &STORMSHRIEK_FERAL_FLUSH_OUT).unwrap();
    // The only card in hand is discarded without a choice.
    let s = resolve_top(&cast_omen(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert_eq!(s.player(P0).hand.len(), 2, "drew two");
    assert_eq!(
        s.player(P0).library.len(),
        2,
        "one left, the Omen card back in"
    );
    assert!(find_in_library(&s, P0, &STORMSHRIEK_FERAL_FLUSH_OUT).is_some());
}

/// Flush Out's discard is mandatory ("Discard a card. If you do"), not
/// "you may discard": with cards in hand, discarding none is refused.
#[test]
fn flush_out_must_discard_with_cards_in_hand() {
    let s = Scenario::new()
        .hand(P0, &[STORMSHRIEK_FERAL_FLUSH_OUT, FOREST, ISLAND])
        .library(P0, &[SWAMP, MOUNTAIN])
        .mana(P0, ManaType::Red, 2)
        .build();
    let card = s.find_in_hand(P0, &STORMSHRIEK_FERAL_FLUSH_OUT).unwrap();
    let s = resolve_top(&cast_omen(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "declining the discard is refused"
    );
}

/// With no card to discard, Flush Out draws nothing.
#[test]
fn flush_out_with_an_empty_hand_draws_nothing() {
    let s = Scenario::new()
        .hand(P0, &[STORMSHRIEK_FERAL_FLUSH_OUT])
        .library(P0, &[ISLAND, SWAMP])
        .mana(P0, ManaType::Red, 2)
        .build();
    let card = s.find_in_hand(P0, &STORMSHRIEK_FERAL_FLUSH_OUT).unwrap();
    let s = settle(&cast_omen(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    assert!(s.player(P0).hand.is_empty());
    assert_eq!(s.player(P0).library.len(), 3);
}

// ----- Summit Intimidator -------------------------------------------------------------------------------------------

/// Tries to block `attacker` with `blocker` in P0's attack this turn.
fn try_block_this_turn(
    s: &GameState,
    attacker: ObjectId,
    blocker: ObjectId,
) -> Result<GameState, InvalidAction> {
    let s = advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[attacker], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    apply(
        &s,
        GameAction::declare_blockers(P1, vec![BlockDeclaration { blocker, attacker }]).build(),
        &ApplyFlags::NONE,
    )
}

/// Summit Intimidator: "When this creature enters, target creature can't
/// block this turn." Reach.
#[test]
fn summit_intimidator_stops_a_creature_from_blocking() {
    let s = Scenario::new()
        .hand(P0, &[SUMMIT_INTIMIDATOR])
        .battlefield(P0, &[SAVANNAH_LIONS])
        .battlefield(P1, &[BEAR_CUB, HILL_GIANT])
        .mana(P0, ManaType::Red, 4)
        .build();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SUMMIT_INTIMIDATOR,
        vec![],
        Payment::from_pool(),
    ));
    let s = answer_targets(&s, vec![obj(cub)]);
    let s = resolve_top(&s);
    let intimidator = s.find_on_battlefield(P0, &SUMMIT_INTIMIDATOR).unwrap();
    assert!(s.has_keyword(intimidator, Keyword::Reach));
    assert!(
        try_block_this_turn(&s, lions, cub).is_err(),
        "the Cub can't block"
    );
    assert!(
        try_block_this_turn(&s, lions, giant).is_ok(),
        "the Giant still can"
    );
}

// ----- Sunset Strikemaster -------------------------------------------------------------------------------------------

/// Sunset Strikemaster: "{T}: Add {R}."
#[test]
fn sunset_strikemaster_taps_for_red() {
    let s = Scenario::new()
        .battlefield(P0, &[SUNSET_STRIKEMASTER])
        .build();
    let strikemaster = s.find_on_battlefield(P0, &SUNSET_STRIKEMASTER).unwrap();
    let s = activate(&s, P0, strikemaster, 0, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 1);
}

/// Sunset Strikemaster: "{2}{R}, {T}, Sacrifice this creature: It deals 6
/// damage to target creature with flying."
#[test]
fn sunset_strikemaster_kills_a_flier_only() {
    let s = Scenario::new()
        .battlefield(P0, &[SUNSET_STRIKEMASTER])
        .battlefield(P1, &[SERRA_ANGEL, BEAR_CUB])
        .mana(P0, ManaType::Red, 3)
        .build();
    let strikemaster = s.find_on_battlefield(P0, &SUNSET_STRIKEMASTER).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let index = ability_index(&s, strikemaster, "6 damage");
    assert!(
        activate(
            &s,
            P0,
            strikemaster,
            index,
            vec![obj(cub)],
            Payment::from_pool()
        )
        .is_err(),
        "no flying"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            strikemaster,
            index,
            vec![obj(angel)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.object(strikemaster).is_none());
    assert!(s.object(angel).is_none());
    assert!(s.object(cub).is_some());
}

// ----- Tersa Lightshatter ---------------------------------------------------------------------------------------------------

fn tersa_enters() -> GameState {
    let s = Scenario::new()
        .hand(P0, &[TERSA_LIGHTSHATTER, FOREST, ISLAND, SWAMP])
        .library(P0, &[MOUNTAIN, PLAINS, FOREST])
        .mana(P0, ManaType::Red, 3)
        .build();
    settle(&cast(
        &s,
        P0,
        &TERSA_LIGHTSHATTER,
        vec![],
        Payment::from_pool(),
    ))
}

/// Tersa: "When Tersa Lightshatter enters, discard up to two cards, then
/// draw that many cards." Discarding two draws two.
#[test]
fn tersa_discards_two_and_draws_two() {
    let s = tersa_enters();
    let hand = s.player(P0).hand.clone();
    let s = choose(&s, P0, vec![hand[0], hand[1]]);
    assert_eq!(s.player(P0).graveyard.len(), 2);
    assert_eq!(s.player(P0).hand.len(), 3, "one kept and two drawn");
    assert_eq!(s.player(P0).library.len(), 1);
}

/// Discarding fewer draws that many; none draws none; more than two is refused.
#[test]
fn tersa_draws_as_many_as_it_discarded() {
    let s = tersa_enters();
    let hand = s.player(P0).hand.clone();
    let one = choose(&s, P0, vec![hand[0]]);
    assert_eq!(one.player(P0).hand.len(), 3);
    assert_eq!(one.player(P0).library.len(), 2);
    let none = choose(&s, P0, vec![]);
    assert_eq!(none.player(P0).hand.len(), 3);
    assert_eq!(none.player(P0).library.len(), 3);
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: hand
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "three is more than two"
    );
}

/// Tersa: "Whenever Tersa Lightshatter attacks, if there are seven or more
/// cards in your graveyard, exile a card at random from your graveyard. You
/// may play that card this turn."
#[test]
fn tersa_exiles_a_graveyard_card_to_play_with_seven_cards() {
    let s = Scenario::new()
        .battlefield(P0, &[TERSA_LIGHTSHATTER])
        .graveyard(P0, &[SHOCK; 7])
        .mana(P0, ManaType::Red, 1)
        .step(Step::DeclareAttackers)
        .build();
    let tersa = s.find_on_battlefield(P0, &TERSA_LIGHTSHATTER).unwrap();
    assert!(s.has_keyword(tersa, Keyword::Haste));
    let s = attack_and_settle(&s, tersa);
    assert_eq!(s.player(P0).graveyard.len(), 6);
    // "You may play that card this turn": cast it from exile.
    let shock = exiled(&s, &SHOCK);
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
    assert_eq!(s.player(P1).life, 18, "2 from Shock");
}

/// Six cards in the graveyard: no trigger.
#[test]
fn tersa_needs_seven_cards_in_the_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[TERSA_LIGHTSHATTER])
        .graveyard(P0, &[FOREST; 6])
        .step(Step::DeclareAttackers)
        .build();
    let tersa = s.find_on_battlefield(P0, &TERSA_LIGHTSHATTER).unwrap();
    let s = attack_and_settle(&s, tersa);
    assert_eq!(s.player(P0).graveyard.len(), 6);
    assert!(s.exile.is_empty());
}

// ----- Twin Bolt ---------------------------------------------------------------------------------------------------------------

/// Twin Bolt: 2 damage divided as you choose among one or two targets.
#[test]
fn twin_bolt_divides_two_damage_among_one_or_two_targets() {
    let s = Scenario::new()
        .hand(P0, &[TWIN_BOLT])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let both = resolve_top(&cast(
        &s,
        P0,
        &TWIN_BOLT,
        vec![obj(giant), Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(both.object(giant).unwrap().damage, 1);
    assert_eq!(both.player(P1).life, 19);
    let one = resolve_top(&cast(
        &s,
        P0,
        &TWIN_BOLT,
        vec![Target::Player(P1), Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(one.player(P1).life, 18);
    let three = try_cast(
        &s,
        P0,
        &TWIN_BOLT,
        vec![obj(giant), Target::Player(P1), Target::Player(P0)],
        Payment::from_pool(),
    );
    assert!(three.is_err(), "more than two damage or targets");
}

// ----- Underfoot Underdogs -------------------------------------------------------------------------------------------------------

/// Underfoot Underdogs: "When this creature enters, create a 1/1 red Goblin
/// creature token."
#[test]
fn underfoot_underdogs_makes_a_goblin() {
    let s = Scenario::new()
        .hand(P0, &[UNDERFOOT_UNDERDOGS])
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &UNDERFOOT_UNDERDOGS,
        vec![],
        Payment::from_pool(),
    ));
    let goblin = s.find_on_battlefield_named(P0, "Goblin Token").unwrap();
    assert!(s.object(goblin).unwrap().card.is_token);
    assert_eq!((s.power(goblin), s.toughness(goblin)), (Some(1), Some(1)));
}

/// Underfoot Underdogs: "{1}, {T}: Target creature you control with power 2
/// or less can't be blocked this turn."
#[test]
fn underfoot_underdogs_makes_a_small_creature_unblockable() {
    let s = Scenario::new()
        .battlefield(P0, &[UNDERFOOT_UNDERDOGS, BEAR_CUB, HILL_GIANT])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::Red, 1)
        .build();
    let underdogs = s.find_on_battlefield(P0, &UNDERFOOT_UNDERDOGS).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let index = ability_index(&s, underdogs, "can't be blocked");
    assert!(
        activate(
            &s,
            P0,
            underdogs,
            index,
            vec![obj(giant)],
            Payment::from_pool()
        )
        .is_err(),
        "power 3"
    );
    assert!(
        activate(
            &s,
            P0,
            underdogs,
            index,
            vec![obj(lions)],
            Payment::from_pool()
        )
        .is_err(),
        "not yours"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            underdogs,
            index,
            vec![obj(cub)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(try_block_this_turn(&s, cub, lions).is_err(), "unblockable");
}

// ----- Unsparing Boltcaster ---------------------------------------------------------------------------------------------------------

/// Unsparing Boltcaster: "it deals 5 damage to target creature an opponent
/// controls that was dealt damage this turn."
#[test]
fn unsparing_boltcaster_hits_a_creature_dealt_damage_this_turn() {
    let s = Scenario::new()
        .hand(P0, &[SHOCK, UNSPARING_BOLTCASTER])
        .battlefield(P1, &[HILL_GIANT, BEAR_CUB])
        .mana(P0, ManaType::Red, 4)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![obj(giant)],
        Payment::from_pool(),
    ));
    assert!(s.object(giant).is_some(), "survived 2 damage");
    let s = resolve_top(&cast(
        &s,
        P0,
        &UNSPARING_BOLTCASTER,
        vec![],
        Payment::from_pool(),
    ));
    if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        assert!(
            try_choose_targets(&s, vec![obj(cub)]).is_err(),
            "the Cub wasn't dealt damage"
        );
    }
    let s = resolve_top(&answer_targets(&s, vec![obj(giant)]));
    assert!(s.object(giant).is_none());
    assert!(s.object(cub).is_some());
}

/// With nothing dealt damage this turn there is no target.
#[test]
fn unsparing_boltcaster_needs_a_damaged_creature_an_opponent_controls() {
    let s = Scenario::new()
        .hand(P0, &[UNSPARING_BOLTCASTER])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Red, 3)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &UNSPARING_BOLTCASTER,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.object(giant).is_some());
    assert_eq!(s.object(giant).unwrap().damage, 0);
    assert!(s.stack.is_empty());
}

// ----- Wild Ride and Channeled Dragonfire ----------------------------------------------------------------------------------------------

fn five_power() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-tdm-red-five"),
        "Five Power",
        "{5}",
        &[],
        5,
        5,
    )
}

/// Wild Ride: "Target creature gets +3/+0 and gains haste until end of turn."
#[test]
fn wild_ride_gives_plus_three_and_haste() {
    let s = Scenario::new()
        .hand(P0, &[WILD_RIDE])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Red, 1)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(!s.has_keyword(cub, Keyword::Haste));
    let s = resolve_top(&cast(
        &s,
        P0,
        &WILD_RIDE,
        vec![obj(cub)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(cub), s.toughness(cub)), (Some(5), Some(2)));
    assert!(s.has_keyword(cub, Keyword::Haste));
}

/// Wild Ride's harmonize {4}{R}: a 5-power creature tapped makes it {R}, and
/// it is exiled afterwards.
#[test]
fn wild_ride_harmonizes_from_the_graveyard() {
    let s = Scenario::new()
        .graveyard(P0, &[WILD_RIDE])
        .permanent(P0, five_power())
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Red, 1)
        .build();
    let ride = s.find_in_graveyard(P0, &WILD_RIDE).unwrap();
    let five = s.find_on_battlefield_named(P0, "Five Power").unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    // Without tapping a creature the full {4}{R} is due.
    assert!(
        cast_from(
            &s,
            P0,
            ride,
            vec![obj(cub)],
            Payment {
                alternative: Some(AlternativeCost::Harmonize),
                ..Payment::from_pool()
            }
        )
        .is_err()
    );
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            ride,
            vec![obj(cub)],
            Payment {
                alternative: Some(AlternativeCost::Harmonize),
                additional: vec![AdditionalCost::Harmonize(five)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert_eq!(s.power(cub), Some(5));
    assert!(s.object(five).unwrap().tapped);
    assert!(s.find_in_graveyard(P0, &WILD_RIDE).is_none());
    assert_eq!(s.exile.len(), 1, "exiled as it resolved");
}

/// Channeled Dragonfire: 2 damage to any target.
#[test]
fn channeled_dragonfire_deals_two_damage_to_any_target() {
    let s = Scenario::new()
        .hand(P0, &[CHANNELED_DRAGONFIRE])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Red, 2)
        .build();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let face = resolve_top(&cast(
        &s,
        P0,
        &CHANNELED_DRAGONFIRE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(face.player(P1).life, 18);
    let creature = resolve_top(&cast(
        &s,
        P0,
        &CHANNELED_DRAGONFIRE,
        vec![obj(cub)],
        Payment::from_pool(),
    ));
    assert!(creature.object(cub).is_none());
}

/// Channeled Dragonfire's harmonize {5}{R}{R}: tapping a 5-power creature
/// leaves {R}{R}.
#[test]
fn channeled_dragonfire_harmonizes_from_the_graveyard() {
    let s = Scenario::new()
        .graveyard(P0, &[CHANNELED_DRAGONFIRE])
        .permanent(P0, five_power())
        .mana(P0, ManaType::Red, 2)
        .build();
    let fire = s.find_in_graveyard(P0, &CHANNELED_DRAGONFIRE).unwrap();
    let five = s.find_on_battlefield_named(P0, "Five Power").unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            fire,
            vec![Target::Player(P1)],
            Payment {
                alternative: Some(AlternativeCost::Harmonize),
                additional: vec![AdditionalCost::Harmonize(five)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 18);
    assert!(s.object(five).unwrap().tapped);
    assert_eq!(s.exile.len(), 1);
}
