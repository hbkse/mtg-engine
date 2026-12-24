//! Behaviour tests for the white Eldritch Moon (EMN) cards: each test
//! casts, activates, triggers or attacks with the card and checks the result
//! against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn cast_modes(
    s: &GameState,
    card: &OracleId,
    modes: Vec<usize>,
    targets: Vec<Target>,
    additional: Vec<AdditionalCost>,
) -> Result<GameState, InvalidAction> {
    let id = s.find_in_hand(P0, card).unwrap();
    apply(
        s,
        GameAction::cast(P0, id)
            .targets(targets)
            .modes(modes)
            .payment(Payment {
                additional,
                ..Payment::from_pool()
            })
            .build(),
        &ApplyFlags::NONE,
    )
}

/// Blessed Alliance: all three modes cost {1}{W} plus {2} twice: 4 life,
/// an untap, and the opponent sacrifices its attacking creature.
#[test]
fn blessed_alliance_all_three_modes() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield_tapped(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SAVANNAH_LIONS, HILL_GIANT])
        .hand(P0, &[BLESSED_ALLIANCE])
        .mana(P0, ManaType::White, 6)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let s = attack(&s, P1, &[lions], P0);
    let s = act(&s, GameAction::pass(P1));
    let targets = vec![
        Target::Player(P0),
        Target::Object(bears),
        Target::Player(P1),
    ];
    let s = cast_modes(&s, &BLESSED_ALLIANCE, vec![0, 1, 2], targets, vec![]).unwrap();
    assert!(
        s.player(P0).mana_pool.is_empty(),
        "{{1}}{{W}}{{2}}{{2}} paid"
    );
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 24);
    assert!(!s.object(bears).unwrap().tapped);
    assert!(s.find_in_graveyard(P1, &SAVANNAH_LIONS).is_some());
    assert!(
        s.find_on_battlefield(P1, &HILL_GIANT).is_some(),
        "not attacking"
    );
}

/// Borrowed Grace: one mode is {2}{W}; both add {1}{W}.
#[test]
fn borrowed_grace_one_or_both() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[BORROWED_GRACE])
        .mana(P0, ManaType::White, 5)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let one = resolve_top(&cast_modes(&s, &BORROWED_GRACE, vec![0], vec![], vec![]).unwrap());
    assert_eq!((one.power(bears), one.toughness(bears)), (Some(4), Some(2)));
    assert_eq!(one.player(P0).mana_pool.total(), 2);
    let both = cast_modes(&s, &BORROWED_GRACE, vec![0, 1], vec![], vec![]).unwrap();
    assert!(both.player(P0).mana_pool.is_empty());
    let both = resolve_top(&both);
    assert_eq!(
        (both.power(bears), both.toughness(bears)),
        (Some(4), Some(4))
    );
}

/// Collective Effort: escalate by tapping an untapped creature you
/// control; destroys a power-4 creature and an enchantment, and puts a
/// counter on each creature of the target player.
#[test]
fn collective_effort_escalates_by_tapping() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
        .battlefield(P1, &[SIEGE_WURM, CREEPING_DREAD])
        .hand(P0, &[COLLECTIVE_EFFORT])
        .mana(P0, ManaType::White, 3)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let lions = bf(&s, P0, &SAVANNAH_LIONS);
    let giant = bf(&s, P1, &SIEGE_WURM);
    let dread = bf(&s, P1, &CREEPING_DREAD);
    let targets = vec![
        Target::Object(giant),
        Target::Object(dread),
        Target::Player(P0),
    ];
    assert!(
        cast_modes(
            &s,
            &COLLECTIVE_EFFORT,
            vec![0, 1, 2],
            targets.clone(),
            vec![]
        )
        .is_err(),
        "two creatures to tap"
    );
    let s = cast_modes(
        &s,
        &COLLECTIVE_EFFORT,
        vec![0, 1, 2],
        targets,
        vec![AdditionalCost::Tap(vec![bears, lions])],
    )
    .unwrap();
    assert!(s.object(bears).unwrap().tapped && s.object(lions).unwrap().tapped);
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &SIEGE_WURM).is_some());
    assert!(s.find_in_graveyard(P1, &CREEPING_DREAD).is_some());
    assert_eq!(s.power(bears), Some(3));
    assert_eq!(s.power(lions), Some(3));
}

fn targets_if_asked(s: &GameState, targets: Vec<Target>) -> GameState {
    if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(s, P0, targets)
    } else {
        s.clone()
    }
}

/// Answers every "order these cards" decision as offered.
fn order_all(s: &GameState) -> GameState {
    let mut s = s.clone();
    while let Some(Decision::EffectChoice {
        player,
        choice: EffectChoice::OrderCards { cards, .. },
        ..
    }) = s.pending.clone()
    {
        s = choose(&s, player, cards);
    }
    s
}

fn counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn tokens_named(s: &GameState, p: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents_controlled_by(p)
        .into_iter()
        .filter(|id| s.object(*id).unwrap().card.name == name)
        .collect()
}

/// Casts `card` from P0's hand from the pool and resolves the spell.
fn cast_resolved(s: &GameState, card: &OracleId, targets: Vec<Target>) -> GameState {
    resolve_top(&cast(s, P0, card, targets, Payment::from_pool()))
}

/// Dawn Gryff: a 2/2 flier.
#[test]
fn dawn_gryff_is_a_flier() {
    let s = Scenario::new()
        .hand(P0, &[DAWN_GRYFF])
        .mana(P0, ManaType::White, 3)
        .build();
    let s = cast_resolved(&s, &DAWN_GRYFF, vec![]);
    let gryff = bf(&s, P0, &DAWN_GRYFF);
    assert!(s.has_keyword(gryff, Keyword::Flying));
    assert_eq!((s.power(gryff), s.toughness(gryff)), (Some(2), Some(2)));
}

/// Faithbearer Paladin: lifelink.
#[test]
fn faithbearer_paladin_gains_life_from_its_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[FAITHBEARER_PALADIN])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let paladin = bf(&s, P0, &FAITHBEARER_PALADIN);
    let s = hit_unblocked(&s, paladin);
    assert_eq!((s.player(P0).life, s.player(P1).life), (23, 17));
}

/// Drogskol Shieldmate: when it enters, the other creatures you control
/// (not itself, not the opponent's) get +0/+1 until end of turn.
#[test]
fn drogskol_shieldmate_pumps_the_others() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[DROGSKOL_SHIELDMATE])
        .mana(P0, ManaType::White, 3)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let s = resolve_top(&cast_resolved(&s, &DROGSKOL_SHIELDMATE, vec![]));
    let mate = bf(&s, P0, &DROGSKOL_SHIELDMATE);
    assert_eq!(s.toughness(bears), Some(3));
    assert_eq!(s.toughness(mate), Some(3), "itself isn't pumped");
    assert_eq!(s.toughness(lions), Some(1));
}

/// Drogskol Shieldmate has flash: cast on the opponent's turn.
#[test]
fn drogskol_shieldmate_has_flash() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P0, &[DROGSKOL_SHIELDMATE])
        .mana(P0, ManaType::White, 3)
        .build();
    let s = act(&s, GameAction::pass(P1));
    let s = cast_resolved(&s, &DROGSKOL_SHIELDMATE, vec![]);
    assert!(s.find_on_battlefield(P0, &DROGSKOL_SHIELDMATE).is_some());
}

/// Guardian of Pilgrims: target creature gets +1/+1 until end of turn.
#[test]
fn guardian_of_pilgrims_pumps_a_target() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[GUARDIAN_OF_PILGRIMS])
        .mana(P0, ManaType::White, 2)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = cast_resolved(&s, &GUARDIAN_OF_PILGRIMS, vec![]);
    let s = resolve_top(&targets_if_asked(&s, vec![Target::Object(bears)]));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(3), Some(3)));
}

/// Ironwright's Cleansing: exiles an artifact or an enchantment, not a
/// creature.
#[test]
fn ironwrights_cleansing_exiles_artifacts_and_enchantments() {
    let s = Scenario::new()
        .battlefield(P1, &[SLAYERS_CLEAVER, GRIZZLY_BEARS, SIEGE_WURM])
        .hand(P0, &[IRONWRIGHTS_CLEANSING])
        .mana(P0, ManaType::White, 3)
        .build();
    let cleaver = bf(&s, P1, &SLAYERS_CLEAVER);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    assert!(
        try_cast(
            &s,
            P0,
            &IRONWRIGHTS_CLEANSING,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err(),
        "a creature isn't an artifact or enchantment"
    );
    let s = cast_resolved(&s, &IRONWRIGHTS_CLEANSING, vec![Target::Object(cleaver)]);
    assert!(s.find_on_battlefield(P1, &SLAYERS_CLEAVER).is_none());
    assert!(s.exile.iter().any(|o| {
        s.object(*o)
            .is_some_and(|o| o.card.name == "Slayer's Cleaver")
    }));
}

/// Give No Ground: +2/+6 until end of turn, and it can block any number of
/// creatures; without it a creature blocks one.
#[test]
fn give_no_ground_blocks_any_number_of_creatures() {
    let base = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SAVANNAH_LIONS, HILL_GIANT])
        .hand(P0, &[GIVE_NO_GROUND])
        .mana(P0, ManaType::White, 4)
        .build();
    let bears = bf(&base, P0, &GRIZZLY_BEARS);
    let lions = bf(&base, P1, &SAVANNAH_LIONS);
    let giant = bf(&base, P1, &HILL_GIANT);
    let s = attack(&base, P1, &[lions, giant], P0);
    let s = act(&s, GameAction::pass(P1));
    // Declined: the first branch can block only one.
    let declined = to_declare_blockers(&act(&s, GameAction::pass(P0)));
    assert!(try_declare_blocks(&declined, P0, &[(bears, lions), (bears, giant)]).is_err());
    let s = cast_resolved(&s, &GIVE_NO_GROUND, vec![Target::Object(bears)]);
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(4), Some(8)));
    let s = to_declare_blockers(&s);
    let s = try_declare_blocks(&s, P0, &[(bears, lions), (bears, giant)]).unwrap();
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert!(
        s.find_in_graveyard(P1, &SAVANNAH_LIONS).is_some()
            || s.find_in_graveyard(P1, &HILL_GIANT).is_some(),
        "the blocker dealt damage to both"
    );
}

/// Spectral Reserves: two 1/1 Spirit fliers and 2 life.
#[test]
fn spectral_reserves_makes_two_spirits_and_gains_life() {
    let s = Scenario::new()
        .hand(P0, &[SPECTRAL_RESERVES])
        .mana(P0, ManaType::White, 4)
        .build();
    let s = cast_resolved(&s, &SPECTRAL_RESERVES, vec![]);
    let spirits = tokens_named(&s, P0, "Spirit Token");
    assert_eq!(spirits.len(), 2);
    assert!(s.has_keyword(spirits[0], Keyword::Flying));
    assert_eq!(s.player(P0).life, 22);
}

/// Steadfast Cathar: whenever it attacks, it gets +0/+2 until end of turn.
#[test]
fn steadfast_cathar_gets_tougher_attacking() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[STEADFAST_CATHAR])
        .build();
    let cathar = bf(&s, P0, &STEADFAST_CATHAR);
    let s = attack(&s, P0, &[cathar], P1);
    assert_eq!(s.toughness(cathar), Some(1));
    let s = resolve_top(&s);
    assert_eq!((s.power(cathar), s.toughness(cathar)), (Some(2), Some(3)));
}

/// Subjugator Angel: taps the opponent's creatures, not yours.
#[test]
fn subjugator_angel_taps_the_opponents_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SAVANNAH_LIONS, HILL_GIANT])
        .hand(P0, &[SUBJUGATOR_ANGEL])
        .mana(P0, ManaType::White, 6)
        .build();
    let s = resolve_top(&cast_resolved(&s, &SUBJUGATOR_ANGEL, vec![]));
    assert!(s.object(bf(&s, P1, &SAVANNAH_LIONS)).unwrap().tapped);
    assert!(s.object(bf(&s, P1, &HILL_GIANT)).unwrap().tapped);
    assert!(!s.object(bf(&s, P0, &GRIZZLY_BEARS)).unwrap().tapped);
}

/// Thalia's Lancers: may search for a legendary card; both branches.
#[test]
fn thalias_lancers_searches_for_a_legendary_card() {
    let s = Scenario::new()
        .hand(P0, &[THALIAS_LANCERS])
        .library(P0, &[FOREST, THALIA_HERETIC_CATHAR, GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 5)
        .build();
    let s = resolve_top(&cast_resolved(&s, &THALIAS_LANCERS, vec![]));
    let declined = option(&s, P0, 0);
    assert!(declined.find_in_hand(P0, &THALIA_HERETIC_CATHAR).is_none());
    let s = option(&s, P0, 1);
    let thalia = find_in_library(&s, P0, &THALIA_HERETIC_CATHAR).unwrap();
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    assert!(
        act_refused(&s, vec![forest]),
        "a nonlegendary card can't be found"
    );
    let s = choose(&s, P0, vec![thalia]);
    assert!(s.find_in_hand(P0, &THALIA_HERETIC_CATHAR).is_some());
}

fn act_refused(s: &GameState, objects: Vec<ObjectId>) -> bool {
    apply(
        s,
        GameAction::ChooseObjects {
            player: P0,
            objects,
        },
        &ApplyFlags::NONE,
    )
    .is_err()
}

/// Fiend Binder: whenever it attacks, tap target creature defending player
/// controls.
#[test]
fn fiend_binder_taps_a_defender() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[FIEND_BINDER, GRIZZLY_BEARS])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .build();
    let binder = bf(&s, P0, &FIEND_BINDER);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let s = attack(&s, P0, &[binder], P1);
    let s = targets_if_asked(&s, vec![Target::Object(lions)]);
    let s = resolve_top(&s);
    assert!(s.object(lions).unwrap().tapped);
    assert!(!s.object(bears).unwrap().tapped);
}

/// Selfless Spirit: sacrificing it gives the creatures you control
/// indestructible; creatures that arrive later don't get it (611.2c).
#[test]
fn selfless_spirit_makes_the_team_indestructible() {
    let s = Scenario::new()
        .battlefield(P0, &[SELFLESS_SPIRIT, GRIZZLY_BEARS])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[HILL_GIANT])
        .mana(P0, ManaType::Red, 4)
        .build();
    let spirit = bf(&s, P0, &SELFLESS_SPIRIT);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let i = ability_index(&s, spirit, "Sacrifice this creature");
    let s = resolve_top(&activate(&s, P0, spirit, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_graveyard(P0, &SELFLESS_SPIRIT).is_some());
    assert!(s.has_keyword(bears, Keyword::Indestructible));
    assert!(!s.has_keyword(lions, Keyword::Indestructible));
    let s = cast_resolved(&s, &HILL_GIANT, vec![]);
    let giant = bf(&s, P0, &HILL_GIANT);
    assert!(!s.has_keyword(giant, Keyword::Indestructible));
}

/// Sigardian Priest: {1}, {T}: tap target non-Human creature.
#[test]
fn sigardian_priest_taps_only_non_humans() {
    let s = Scenario::new()
        .battlefield(P0, &[SIGARDIAN_PRIEST])
        .battlefield(P1, &[SAVANNAH_LIONS, STEADFAST_CATHAR])
        .mana(P0, ManaType::White, 2)
        .build();
    let priest = bf(&s, P0, &SIGARDIAN_PRIEST);
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let cathar = bf(&s, P1, &STEADFAST_CATHAR);
    let i = ability_index(&s, priest, "Tap target non-Human creature");
    assert!(
        activate(
            &s,
            P0,
            priest,
            i,
            vec![Target::Object(cathar)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            priest,
            i,
            vec![Target::Object(lions)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.object(lions).unwrap().tapped && s.object(priest).unwrap().tapped);
}

/// Thraben Standard Bearer: discarding a card makes a 1/1 Human Soldier.
#[test]
fn thraben_standard_bearer_discards_for_a_soldier() {
    let s = Scenario::new()
        .battlefield(P0, &[THRABEN_STANDARD_BEARER])
        .hand(P0, &[FOREST])
        .mana(P0, ManaType::White, 2)
        .build();
    let bearer = bf(&s, P0, &THRABEN_STANDARD_BEARER);
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let i = ability_index(&s, bearer, "Discard a card");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            bearer,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Discard(forest)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    let soldiers = tokens_named(&s, P0, "Human Soldier Token");
    assert_eq!(soldiers.len(), 1);
    assert_eq!(
        (s.power(soldiers[0]), s.toughness(soldiers[0])),
        (Some(1), Some(1))
    );
}

/// Thalia, Heretic Cathar: creatures and nonbasic lands your opponents
/// control enter tapped; yours and basic lands don't.
#[test]
fn thalia_heretic_cathar_taps_what_the_opponent_plays() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[THALIA_HERETIC_CATHAR])
        .hand(P1, &[GRIZZLY_BEARS, COMMAND_TOWER, FOREST])
        .mana(P1, ManaType::Green, 2)
        .build();
    let s = play_land(&s, P1, &COMMAND_TOWER);
    assert!(s.object(bf(&s, P1, &COMMAND_TOWER)).unwrap().tapped);
    let bears = s.find_in_hand(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast_from(&s, P1, bears, vec![], Payment::from_pool()).unwrap());
    assert!(s.object(bf(&s, P1, &GRIZZLY_BEARS)).unwrap().tapped);
    let s2 = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[THALIA_HERETIC_CATHAR])
        .hand(P1, &[FOREST])
        .build();
    let s2 = play_land(&s2, P1, &FOREST);
    assert!(!s2.object(bf(&s2, P1, &FOREST)).unwrap().tapped);
}

/// Sanctifier of Souls: another creature entering gives +1/+1; the token
/// ability exiles a creature card from your graveyard.
#[test]
fn sanctifier_of_souls_grows_and_makes_spirits() {
    let s = Scenario::new()
        .battlefield(P0, &[SANCTIFIER_OF_SOULS])
        .hand(P0, &[GRIZZLY_BEARS])
        .graveyard(P0, &[SAVANNAH_LIONS, FOREST])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::White, 3)
        .build();
    let sanctifier = bf(&s, P0, &SANCTIFIER_OF_SOULS);
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let i = ability_index(&s, sanctifier, "Exile a creature card");
    assert!(
        activate(
            &s,
            P0,
            sanctifier,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Exile(forest)],
                ..Payment::from_pool()
            }
        )
        .is_err()
    );
    let lions = s.find_in_graveyard(P0, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            sanctifier,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Exile(lions)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert_eq!(tokens_named(&s, P0, "Spirit Token").len(), 1);
    // The token entering is another creature entering: +1/+1.
    let s = resolve_top(&s);
    assert_eq!(s.power(sanctifier), Some(3));
    let s = resolve_top(&cast_resolved(&s, &GRIZZLY_BEARS, vec![]));
    assert_eq!(s.power(sanctifier), Some(4));
}

/// Repel the Abominable: damage from non-Human sources is prevented, from
/// Human sources isn't.
#[test]
fn repel_the_abominable_prevents_damage_from_non_humans() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P1, &[SAVANNAH_LIONS, THRABEN_STANDARD_BEARER])
        .hand(P0, &[REPEL_THE_ABOMINABLE])
        .mana(P0, ManaType::White, 2)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let human = bf(&s, P1, &THRABEN_STANDARD_BEARER);
    let s = attack(&s, P1, &[lions, human], P0);
    let s = act(&s, GameAction::pass(P1));
    let s = cast_resolved(&s, &REPEL_THE_ABOMINABLE, vec![]);
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert_eq!(s.player(P0).life, 19, "only the Human's 1 damage");
}

fn types_of_four() -> [OracleId; 4] {
    // A creature, a land, an instant and an artifact: four card types.
    [GRIZZLY_BEARS, FOREST, LIGHTNING_BOLT, SLAYERS_CLEAVER]
}

/// Bruna, the Fading Light: casting it may return an Angel or Human creature
/// card from your graveyard to the battlefield; both branches.
#[test]
fn bruna_cast_trigger_returns_a_human() {
    let s = Scenario::new()
        .hand(P0, &[BRUNA_THE_FADING_LIGHT])
        .graveyard(P0, &[STEADFAST_CATHAR, GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 7)
        .build();
    let cathar = s.find_in_graveyard(P0, &STEADFAST_CATHAR).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = cast(
        &s,
        P0,
        &BRUNA_THE_FADING_LIGHT,
        vec![],
        Payment::from_pool(),
    );
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(bears)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "a Bear is neither an Angel nor a Human"
    );
    let s = choose_targets(&s, P0, vec![Target::Object(cathar)]);
    // The trigger resolves first (it's above the spell).
    let s = resolve_top(&s);
    let declined = option(&s, P0, 0);
    assert!(
        declined
            .find_on_battlefield(P0, &STEADFAST_CATHAR)
            .is_none()
    );
    let s = option(&s, P0, 1);
    assert!(s.find_on_battlefield(P0, &STEADFAST_CATHAR).is_some());
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &BRUNA_THE_FADING_LIGHT).is_some());
}

/// Gisela, the Broken Blade and Bruna meld into Brisela at the beginning of
/// your end step if you own and control both; one the opponent owns doesn't.
#[test]
fn gisela_and_bruna_meld_into_brisela() {
    let s = Scenario::new()
        .battlefield(P0, &[GISELA_THE_BROKEN_BLADE, BRUNA_THE_FADING_LIGHT])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::End && s.priority.is_some());
    let s = resolve_top(&s);
    assert!(
        s.find_on_battlefield(P0, &BRISELA_VOICE_OF_NIGHTMARES)
            .is_some()
    );
    assert!(
        s.find_on_battlefield(P0, &GISELA_THE_BROKEN_BLADE)
            .is_none()
    );
    assert!(s.find_on_battlefield(P0, &BRUNA_THE_FADING_LIGHT).is_none());
    let brisela = bf(&s, P0, &BRISELA_VOICE_OF_NIGHTMARES);
    assert_eq!(
        (s.power(brisela), s.toughness(brisela)),
        (Some(9), Some(10))
    );
    for k in [
        Keyword::Flying,
        Keyword::FirstStrike,
        Keyword::Vigilance,
        Keyword::Lifelink,
    ] {
        assert!(s.has_keyword(brisela, k));
    }
    // Someone else's Bruna doesn't count.
    let other = Scenario::new()
        .battlefield(P0, &[GISELA_THE_BROKEN_BLADE])
        .battlefield(P1, &[BRUNA_THE_FADING_LIGHT])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let other = advance_until(&other, |s| s.turn.step == Step::End && s.priority.is_some());
    assert!(other.stack.is_empty(), "the intervening if fails");
    assert!(
        other
            .find_on_battlefield(P0, &GISELA_THE_BROKEN_BLADE)
            .is_some()
    );
}

/// Brisela: your opponents can't cast spells with mana value 3 or less.
#[test]
fn brisela_stops_cheap_spells_by_opponents_only() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[BRISELA_VOICE_OF_NIGHTMARES])
        .hand(P1, &[LIGHTNING_BOLT, HILL_GIANT])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 5)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bolt = s.find_in_hand(P1, &LIGHTNING_BOLT).unwrap();
    assert!(cast_from(&s, P1, bolt, vec![Target::Player(P0)], Payment::from_pool()).is_err());
    let giant = s.find_in_hand(P1, &HILL_GIANT).unwrap();
    assert!(cast_from(&s, P1, giant, vec![], Payment::from_pool()).is_ok());
    let s = act(&s, GameAction::pass(P1));
    assert!(
        try_cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_ok()
    );
}

/// Choking Restraints: enchanted creature can't attack or block; its
/// activated ability exiles the creature.
#[test]
fn choking_restraints_stops_combat_and_can_exile() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P1, &[SAVANNAH_LIONS])
        .attached(P0, &CHOKING_RESTRAINTS, P1, &SAVANNAH_LIONS)
        .build();
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    assert!(try_declare_attack(&s, P1, &[lions], P0).is_err());
    let blocking = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .attached(P0, &CHOKING_RESTRAINTS, P1, &SAVANNAH_LIONS)
        .build();
    let bears = bf(&blocking, P0, &GRIZZLY_BEARS);
    let lions = bf(&blocking, P1, &SAVANNAH_LIONS);
    let blocking = attack(&to_declare_attackers(&blocking), P0, &[bears], P1);
    let blocking = to_declare_blockers(&blocking);
    assert!(try_declare_blocks(&blocking, P1, &[(lions, bears)]).is_err());
    let s = Scenario::new()
        .battlefield(P1, &[SAVANNAH_LIONS])
        .attached(P0, &CHOKING_RESTRAINTS, P1, &SAVANNAH_LIONS)
        .mana(P0, ManaType::White, 5)
        .build();
    let aura = bf(&s, P0, &CHOKING_RESTRAINTS);
    let i = ability_index(&s, aura, "Exile enchanted creature");
    let s = resolve_top(&activate(&s, P0, aura, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P0, &CHOKING_RESTRAINTS).is_none());
    assert!(s.find_on_battlefield(P1, &SAVANNAH_LIONS).is_none());
    assert!(s.find_in_graveyard(P1, &SAVANNAH_LIONS).is_none(), "exiled");
}

/// Courageous Outrider: look at four, may take a Human, the rest go to the
/// bottom.
#[test]
fn courageous_outrider_finds_a_human() {
    let s = Scenario::new()
        .hand(P0, &[COURAGEOUS_OUTRIDER])
        .library(
            P0,
            &[
                FOREST,
                GRIZZLY_BEARS,
                STEADFAST_CATHAR,
                FOREST,
                SIGARDIAN_PRIEST,
            ],
        )
        .mana(P0, ManaType::White, 4)
        .build();
    let s = resolve_top(&cast_resolved(&s, &COURAGEOUS_OUTRIDER, vec![]));
    let cathar = find_in_library(&s, P0, &STEADFAST_CATHAR).unwrap();
    let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
    let priest = find_in_library(&s, P0, &SIGARDIAN_PRIEST).unwrap();
    assert!(act_refused(&s, vec![bears]), "not a Human");
    assert!(act_refused(&s, vec![priest]), "not among the top four");
    let s = choose(&s, P0, vec![cathar]);
    let s = order_all(&s);
    assert!(s.find_in_hand(P0, &STEADFAST_CATHAR).is_some());
    assert_eq!(
        s.player(P0).library.len(),
        4,
        "the rest of the four stay in the library"
    );
}

/// Deploy the Gatewatch: up to two planeswalkers from the top seven enter.
#[test]
fn deploy_the_gatewatch_puts_up_to_two_planeswalkers_onto_the_battlefield() {
    let s = Scenario::new()
        .hand(P0, &[DEPLOY_THE_GATEWATCH])
        .library(
            P0,
            &[
                FOREST,
                LILIANA_THE_LAST_HOPE,
                AJANI_STEADFAST,
                FOREST,
                AJANI_MENTOR_OF_HEROES,
                FOREST,
                FOREST,
                FOREST,
            ],
        )
        .mana(P0, ManaType::White, 6)
        .build();
    let s = cast_resolved(&s, &DEPLOY_THE_GATEWATCH, vec![]);
    let lili = find_in_library(&s, P0, &LILIANA_THE_LAST_HOPE).unwrap();
    let ajani = find_in_library(&s, P0, &AJANI_STEADFAST).unwrap();
    let mentor = find_in_library(&s, P0, &AJANI_MENTOR_OF_HEROES).unwrap();
    assert!(act_refused(&s, vec![lili, ajani, mentor]), "at most two");
    let s = choose(&s, P0, vec![lili, ajani]);
    let s = order_all(&s);
    assert!(s.find_on_battlefield(P0, &LILIANA_THE_LAST_HOPE).is_some());
    assert!(s.find_on_battlefield(P0, &AJANI_STEADFAST).is_some());
    assert!(find_in_library(&s, P0, &AJANI_MENTOR_OF_HEROES).is_some());
}

/// Desperate Sentry: dies into a 3/2 Eldrazi Horror; delirium gives +3/+0.
#[test]
fn desperate_sentry_leaves_a_horror_and_has_delirium() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[DESPERATE_SENTRY])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .build();
    let sentry = bf(&s, P0, &DESPERATE_SENTRY);
    assert_eq!(s.power(sentry), Some(1));
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(sentry)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = resolve_top(&s);
    let horrors = tokens_named(&s, P0, "Eldrazi Horror Token");
    assert_eq!(horrors.len(), 1);
    assert_eq!(
        (s.power(horrors[0]), s.toughness(horrors[0])),
        (Some(3), Some(2))
    );
    let d = Scenario::new()
        .battlefield(P0, &[DESPERATE_SENTRY])
        .graveyard(P0, &types_of_four())
        .build();
    let sentry = bf(&d, P0, &DESPERATE_SENTRY);
    assert_eq!(d.power(sentry), Some(4));
    let three = Scenario::new()
        .battlefield(P0, &[DESPERATE_SENTRY])
        .graveyard(P0, &types_of_four()[..3])
        .build();
    assert_eq!(three.power(bf(&three, P0, &DESPERATE_SENTRY)), Some(1));
}

/// Extricator of Sin: may sacrifice another permanent for a 3/2 Horror;
/// declining or sacrificing nothing gives none.
#[test]
fn extricator_of_sin_sacrifices_for_a_horror() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[EXTRICATOR_OF_SIN_EXTRICATOR_OF_FLESH])
        .mana(P0, ManaType::White, 3)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&cast_resolved(
        &s,
        &EXTRICATOR_OF_SIN_EXTRICATOR_OF_FLESH,
        vec![],
    ));
    let declined = choose(&s, P0, vec![]);
    assert!(tokens_named(&declined, P0, "Eldrazi Horror Token").is_empty());
    assert!(declined.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    let s = choose(&s, P0, vec![bears]);
    let s = resolve_stack(&s);
    assert_eq!(tokens_named(&s, P0, "Eldrazi Horror Token").len(), 1);
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

/// Extricator of Sin: it can sacrifice itself ("another" excludes it) only
/// among others; it transforms at upkeep with delirium and not without.
#[test]
fn extricator_of_sin_transforms_with_delirium() {
    let setup = |gy: &[OracleId]| {
        Scenario::new()
            .active_player(P1)
            .step(Step::End)
            .battlefield(P0, &[EXTRICATOR_OF_SIN_EXTRICATOR_OF_FLESH])
            .graveyard(P0, gy)
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build()
    };
    let s = setup(&types_of_four());
    let id = bf(&s, P0, &EXTRICATOR_OF_SIN_EXTRICATOR_OF_FLESH);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    assert_eq!(face_name(&s, id), "Extricator of Flesh");
    assert_eq!((s.power(id), s.toughness(id)), (Some(3), Some(5)));
    assert!(s.has_keyword(id, Keyword::Vigilance), "it's an Eldrazi");
    let none = setup(&types_of_four()[..3]);
    let none = advance_until(&none, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Draw
    });
    assert_eq!(
        face_name(&none, bf(&none, P0, &EXTRICATOR_OF_SIN_EXTRICATOR_OF_FLESH)),
        "Extricator of Sin"
    );
}

/// Extricator of Flesh: {2}, {T}, sacrifice a non-Eldrazi creature makes a
/// Horror; an Eldrazi can't be sacrificed to it.
#[test]
fn extricator_of_flesh_sacrifices_non_eldrazi() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[EXTRICATOR_OF_SIN_EXTRICATOR_OF_FLESH])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 2)
        .build();
    let ext = bf(&s, P0, &EXTRICATOR_OF_SIN_EXTRICATOR_OF_FLESH);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, ext, "Sacrifice a non-Eldrazi creature");
    let pay = |o| Payment {
        additional: vec![AdditionalCost::Sacrifice(o)],
        ..Payment::from_pool()
    };
    assert!(activate(&s, P0, ext, i, vec![], pay(ext)).is_err());
    let s = resolve_top(&activate(&s, P0, ext, i, vec![], pay(bears)).unwrap());
    assert_eq!(tokens_named(&s, P0, "Eldrazi Horror Token").len(), 1);
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

/// Faith Unbroken: exiles the opponent's creature until it leaves; the
/// enchanted creature gets +2/+2.
#[test]
fn faith_unbroken_exiles_until_it_leaves() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[FAITH_UNBROKEN])
        .hand(P1, &[DISENCHANT])
        .mana(P0, ManaType::White, 4)
        .mana(P1, ManaType::White, 2)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let s = cast(
        &s,
        P0,
        &FAITH_UNBROKEN,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = choose_targets(&s, P0, vec![Target::Object(lions)]);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P1, &SAVANNAH_LIONS).is_none());
    assert_eq!(s.power(bears), Some(4));
    let aura = bf(&s, P0, &FAITH_UNBROKEN);
    let s = act(&s, GameAction::pass(P0));
    // P1 exiles the Aura: the creature returns.
    let s = cast(
        &s,
        P1,
        &DISENCHANT,
        vec![Target::Object(aura)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &FAITH_UNBROKEN).is_none());
    assert!(s.find_on_battlefield(P1, &SAVANNAH_LIONS).is_some());
}

/// Faith Unbroken: if it leaves before its enters trigger resolves, the
/// creature isn't exiled.
#[test]
fn faith_unbroken_gone_before_the_trigger_resolves() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[FAITH_UNBROKEN])
        .hand(P1, &[DISENCHANT])
        .mana(P0, ManaType::White, 4)
        .mana(P1, ManaType::White, 2)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let s = cast(
        &s,
        P0,
        &FAITH_UNBROKEN,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = choose_targets(&s, P0, vec![Target::Object(lions)]);
    let aura = bf(&s, P0, &FAITH_UNBROKEN);
    // With the trigger on the stack, P0 passes and P1 responds.
    let s = act(&s, GameAction::pass(P0));
    let s = cast(
        &s,
        P1,
        &DISENCHANT,
        vec![Target::Object(aura)],
        Payment::from_pool(),
    );
    let s = resolve_stack(&s);
    assert!(s.find_on_battlefield(P1, &SAVANNAH_LIONS).is_some());
    assert!(s.find_on_battlefield(P0, &FAITH_UNBROKEN).is_none());
}

/// Geist of the Lonely Vigil: a defender that can attack with delirium.
#[test]
fn geist_of_the_lonely_vigil_attacks_with_delirium() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GEIST_OF_THE_LONELY_VIGIL])
        .build();
    let geist = bf(&s, P0, &GEIST_OF_THE_LONELY_VIGIL);
    assert!(try_declare_attack(&s, P0, &[geist], P1).is_err());
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GEIST_OF_THE_LONELY_VIGIL])
        .graveyard(P0, &types_of_four())
        .build();
    let geist = bf(&s, P0, &GEIST_OF_THE_LONELY_VIGIL);
    let s = attack(&s, P0, &[geist], P1);
    assert!(s.object(geist).unwrap().tapped, "it attacked");
}

/// Ironclad Slayer: may return an Aura or Equipment card from your
/// graveyard to your hand.
#[test]
fn ironclad_slayer_returns_an_aura_or_equipment() {
    let s = Scenario::new()
        .hand(P0, &[IRONCLAD_SLAYER])
        .graveyard(P0, &[PACIFISM, SLAYERS_CLEAVER, GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 3)
        .build();
    let aura = s.find_in_graveyard(P0, &PACIFISM).unwrap();
    let cleaver = s.find_in_graveyard(P0, &SLAYERS_CLEAVER).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = cast_resolved(&s, &IRONCLAD_SLAYER, vec![]);
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(bears)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let one = choose_targets(&s, P0, vec![Target::Object(aura)]);
    let declined = option(&resolve_top(&one), P0, 0);
    assert!(declined.find_in_hand(P0, &PACIFISM).is_none());
    let one = option(&resolve_top(&one), P0, 1);
    assert!(one.find_in_hand(P0, &PACIFISM).is_some());
    let two = resolve_top(&choose_targets(&s, P0, vec![Target::Object(cleaver)]));
    let two = option(&two, P0, 1);
    assert!(two.find_in_hand(P0, &SLAYERS_CLEAVER).is_some());
}

/// Lone Rider: transforms at the end step if you gained 3 or more life this
/// turn (here 1 from lifelink and 2 from Spectral Reserves), not with 2.
#[test]
fn lone_rider_transforms_after_gaining_three_life() {
    let setup = || {
        Scenario::new()
            .battlefield(P0, &[LONE_RIDER_IT_THAT_RIDES_AS_ONE])
            .hand(P0, &[SPECTRAL_RESERVES])
            .mana(P0, ManaType::White, 4)
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build()
    };
    let s = setup();
    let rider = bf(&s, P0, &LONE_RIDER_IT_THAT_RIDES_AS_ONE);
    let s = cast_resolved(&s, &SPECTRAL_RESERVES, vec![]);
    assert_eq!(s.player(P0).life, 22);
    let s = hit_unblocked(&s, rider);
    assert_eq!(s.player(P0).life, 23);
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert_eq!(face_name(&s, rider), "It That Rides as One");
    assert_eq!((s.power(rider), s.toughness(rider)), (Some(4), Some(4)));
    // Only 2 life: no transformation.
    let s = setup();
    let s = cast_resolved(&s, &SPECTRAL_RESERVES, vec![]);
    let s = advance_until(&s, |s| s.turn.step == Step::End && s.priority.is_some());
    assert!(s.stack.is_empty());
    assert_eq!(
        face_name(&s, bf(&s, P0, &LONE_RIDER_IT_THAT_RIDES_AS_ONE)),
        "Lone Rider"
    );
}

/// Long Road Home: the creature returns at the next end step with a +1/+1
/// counter; a token doesn't return.
#[test]
fn long_road_home_returns_with_a_counter_but_not_tokens() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[LONG_ROAD_HOME])
        .mana(P0, ManaType::White, 2)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = cast_resolved(&s, &LONG_ROAD_HOME, vec![Target::Object(bears)]);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    let back = bf(&s, P0, &GRIZZLY_BEARS);
    assert_eq!(counters(&s, back), 1);
    assert_eq!(s.power(back), Some(3));
    // A token is exiled for good.
    let t = Scenario::new()
        .hand(P0, &[SPECTRAL_RESERVES, LONG_ROAD_HOME])
        .mana(P0, ManaType::White, 6)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let t = cast_resolved(&t, &SPECTRAL_RESERVES, vec![]);
    let spirit = tokens_named(&t, P0, "Spirit Token")[0];
    let t = cast_resolved(&t, &LONG_ROAD_HOME, vec![Target::Object(spirit)]);
    let t = advance_until(&t, |s| s.turn.step == Step::End && s.priority.is_some());
    let t = resolve_stack(&t);
    assert_eq!(tokens_named(&t, P0, "Spirit Token").len(), 1);
}

/// Lunarch Mantle: +2/+2, and the creature may sacrifice a permanent for
/// flying; only its controller can.
#[test]
fn lunarch_mantle_grants_flying_for_a_sacrifice() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, FOREST])
        .attached(P0, &LUNARCH_MANTLE, P0, &GRIZZLY_BEARS)
        .mana(P0, ManaType::White, 1)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let mantle = bf(&s, P0, &LUNARCH_MANTLE);
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(4), Some(4)));
    let i = ability_index(&s, bears, "Sacrifice a permanent");
    // Sacrificing the Mantle itself still gives flying.
    let s = resolve_top(
        &activate(
            &s,
            P0,
            bears,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(mantle)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert!(s.has_keyword(bears, Keyword::Flying));
    assert_eq!(s.power(bears), Some(2));
}

#[test]
fn lunarch_mantle_only_the_creatures_controller_can_activate() {
    let s = Scenario::new()
        .battlefield(P1, &[SAVANNAH_LIONS])
        .battlefield(P0, &[FOREST])
        .attached(P0, &LUNARCH_MANTLE, P1, &SAVANNAH_LIONS)
        .mana(P0, ManaType::White, 1)
        .build();
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let forest = bf(&s, P0, &FOREST);
    let i = ability_index(&s, lions, "Sacrifice a permanent");
    assert!(
        activate(
            &s,
            P0,
            lions,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(forest)],
                ..Payment::from_pool()
            }
        )
        .is_err()
    );
}

/// Providence: casting it sets your life total to 26, up or down.
#[test]
fn providence_sets_your_life_total_to_26() {
    let s = Scenario::new()
        .hand(P0, &[PROVIDENCE])
        .mana(P0, ManaType::White, 7)
        .build();
    let s = cast_resolved(&s, &PROVIDENCE, vec![]);
    assert_eq!(s.player(P0).life, 26);
    let high = Scenario::new()
        .hand(P0, &[PROVIDENCE])
        .mana(P0, ManaType::White, 7)
        .life(P0, 40)
        .build();
    assert_eq!(
        cast_resolved(&high, &PROVIDENCE, vec![]).player(P0).life,
        26
    );
}

/// Providence: revealed from the opening hand, your life total becomes 26
/// at the first upkeep (the card stays in hand).
#[test]
fn providence_opening_hand_life_total() {
    let mut deck0: Vec<OracleId> = vec![PROVIDENCE];
    deck0.extend(vec![PLAINS; 20]);
    let g = Game::new(&deck0, &[FOREST; 20]);
    let card = g.hand(P0, &PROVIDENCE);
    let s = choose(&g.s, P0, vec![card]);
    assert!(s.find_in_hand(P0, &PROVIDENCE).is_some());
    let s = advance_until(&s, |s| s.turn.step == Step::Upkeep && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 26);
    assert_eq!(s.player(P1).life, 20);
}

/// Sigarda's Aid: Auras and Equipment can be cast as though they had flash,
/// and an entering Equipment may be attached to a creature you control.
#[test]
fn sigardas_aid_flashes_in_equipment_and_attaches_it() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[SIGARDAS_AID, GRIZZLY_BEARS])
        .hand(P0, &[SLAYERS_CLEAVER])
        .mana(P0, ManaType::White, 3)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = act(&s, GameAction::pass(P1));
    let s = cast_resolved(&s, &SLAYERS_CLEAVER, vec![]);
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    let cleaver = bf(&s, P0, &SLAYERS_CLEAVER);
    assert_eq!(s.object(cleaver).unwrap().attached_to, Some(bears));
}
