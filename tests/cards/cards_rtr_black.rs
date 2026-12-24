//! Behaviour tests for the black Return to Ravnica (RTR) cards: each test
//! casts, activates, triggers or attacks with the card and checks the result
//! against its oracle text.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

// ----- Helpers ---------------------------------------------------------------

/// Resolves the stack until it is empty or a decision is pending.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// Answers a pending trigger-target prompt (when the engine asks one) and
/// resolves the stack.
fn target_trigger(s: &GameState, targets: Vec<Target>) -> GameState {
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(s, P0, targets)
    } else {
        s.clone()
    };
    settle(&s)
}

fn named(s: &GameState, player: PlayerId, name: &str) -> usize {
    s.permanents_controlled_by(player)
        .into_iter()
        .filter(|id| s.object(*id).is_some_and(|o| o.card.name == name))
        .count()
}

fn pt(s: &GameState, id: ObjectId) -> (Option<i32>, Option<i32>) {
    (s.power(id), s.toughness(id))
}

fn cast_settled(
    s: &GameState,
    player: PlayerId,
    card: &OracleId,
    targets: Vec<Target>,
) -> GameState {
    settle(&cast(s, player, card, targets, Payment::from_pool()))
}

fn use_ability(s: &GameState, card: &OracleId, text: &str, targets: Vec<Target>) -> GameState {
    let id = s.find_on_battlefield(P0, card).unwrap();
    let i = ability_index(s, id, text);
    settle(&activate(s, P0, id, i, targets, Payment::from_pool()).unwrap())
}

// ----- Spells ----------------------------------------------------------------------

/// Assassin's Strike: destroy target creature; its controller discards.
#[test]
fn assassins_strike_destroys_and_discards() {
    let s = Scenario::new()
        .hand(P0, &[ASSASSINS_STRIKE])
        .hand(P1, &[ISLAND, FOREST])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Black, 6)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = cast_settled(&s, P0, &ASSASSINS_STRIKE, vec![Target::Object(giant)]);
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    let s = if s.pending.is_some() {
        choose(&s, P1, vec![s.find_in_hand(P1, &ISLAND).unwrap()])
    } else {
        s
    };
    assert_eq!(s.player(P1).hand.len(), 1);
}

/// Cremate: exile target card from a graveyard, then draw.
#[test]
fn cremate_exiles_and_draws() {
    let s = Scenario::new()
        .hand(P0, &[CREMATE])
        .graveyard(P1, &[GRIZZLY_BEARS])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Black, 1)
        .build();
    let bears = s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap();
    let s = cast_settled(&s, P0, &CREMATE, vec![Target::Object(bears)]);
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Destroy the Evidence: destroy a land; its controller reveals until a land
/// and puts those cards into their graveyard.
#[test]
fn destroy_the_evidence_mills_until_a_land() {
    let s = Scenario::new()
        .hand(P0, &[DESTROY_THE_EVIDENCE])
        .battlefield(P1, &[ISLAND])
        .library(P1, &[GRIZZLY_BEARS, SOL_RING, FOREST, HILL_GIANT])
        .mana(P0, ManaType::Black, 5)
        .build();
    let island = s.find_on_battlefield(P1, &ISLAND).unwrap();
    let s = cast_settled(&s, P0, &DESTROY_THE_EVIDENCE, vec![Target::Object(island)]);
    assert!(s.find_on_battlefield(P1, &ISLAND).is_none());
    // The Island, then Bears, Sol Ring and the Forest.
    assert_eq!(s.player(P1).graveyard.len(), 4);
    assert_eq!(s.player(P1).library.len(), 1);
}

/// Launch Party: sacrifice a creature as an additional cost; destroy target
/// creature, its controller loses 2 life.
#[test]
fn launch_party_costs_a_creature() {
    let s = Scenario::new()
        .hand(P0, &[LAUNCH_PARTY])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Black, 4)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let no_sacrifice = apply(
        &s,
        GameAction::cast(P0, s.find_in_hand(P0, &LAUNCH_PARTY).unwrap())
            .targets(vec![Target::Object(giant)])
            .payment(Payment::from_pool())
            .build(),
        &ApplyFlags::NONE,
    );
    assert!(no_sacrifice.is_err(), "the sacrifice is required");
    let paid = Payment {
        additional: vec![AdditionalCost::Sacrifice(bears)],
        ..Payment::from_pool()
    };
    let s = settle(&cast(
        &s,
        P0,
        &LAUNCH_PARTY,
        vec![Target::Object(giant)],
        paid,
    ));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert_eq!(s.player(P1).life, 18);
}

// ----- Creatures ----------------------------------------------------------------------

#[test]
fn daggerdrome_imp_flies_with_lifelink() {
    let s = Scenario::new().battlefield(P0, &[DAGGERDROME_IMP]).build();
    let imp = s.find_on_battlefield(P0, &DAGGERDROME_IMP).unwrap();
    assert!(s.has_keyword(imp, Keyword::Flying) && s.has_keyword(imp, Keyword::Lifelink));
    let s = settle(&hit_unblocked(&s, imp));
    assert_eq!(s.player(P0).life, 21);
}

/// Dark Revenant: flying; when it dies, put it on top of its owner's library.
#[test]
fn dark_revenant_returns_to_the_library() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .battlefield(P0, &[DARK_REVENANT])
        .library(P0, &[ISLAND, FOREST])
        .mana(P0, ManaType::Red, 2)
        .build();
    let revenant = s.find_on_battlefield(P0, &DARK_REVENANT).unwrap();
    assert!(s.has_keyword(revenant, Keyword::Flying));
    let s = cast_settled(&s, P0, &LIGHTNING_BOLT, vec![Target::Object(revenant)]);
    assert!(s.find_on_battlefield(P0, &DARK_REVENANT).is_none());
    let top = s.object(s.player(P0).library[0]).unwrap();
    assert_eq!(top.card.name, "Dark Revenant");
}

/// Drainpipe Vermin: when it dies, you may pay {B}; then target player
/// discards.
#[test]
fn drainpipe_vermin_makes_a_player_discard() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT])
        .hand(P1, &[ISLAND])
        .battlefield(P0, &[DRAINPIPE_VERMIN])
        .mana(P0, ManaType::Red, 1)
        .build();
    let vermin = s.find_on_battlefield(P0, &DRAINPIPE_VERMIN).unwrap();
    let s = cast_settled(&s, P0, &LIGHTNING_BOLT, vec![Target::Object(vermin)]);
    let s = target_trigger(&s, vec![Target::Player(P1)]);
    assert!(s.pending.is_some(), "may pay {{B}}");
    let s = Scenario::new().mana(P0, ManaType::Black, 1).add_to(&s);
    let paid = settle(&pay(&s, P0, Some(Payment::from_pool())));
    let paid = if paid.pending.is_some() {
        choose(&paid, P1, vec![paid.find_in_hand(P1, &ISLAND).unwrap()])
    } else {
        paid
    };
    assert!(paid.player(P1).hand.is_empty());
    let declined = settle(&pay(&s, P0, None));
    assert_eq!(declined.player(P1).hand.len(), 1);
}

/// Necropolis Regent: flying; combat damage to a player puts that many
/// counters on the creature that dealt it.
#[test]
fn necropolis_regent_grows_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[NECROPOLIS_REGENT, GRIZZLY_BEARS])
        .build();
    let regent = s.find_on_battlefield(P0, &NECROPOLIS_REGENT).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(s.has_keyword(regent, Keyword::Flying));
    let s = settle(&hit_unblocked(&s, bears));
    assert_eq!(
        s.object(bears)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        2
    );
    assert_eq!(pt(&s, bears), (Some(4), Some(4)));
}

/// Ogre Jailbreaker: a defender that attacks as though it didn't have
/// defender while you control a Gate.
#[test]
fn ogre_jailbreaker_attacks_with_a_gate() {
    let setup = |gate: bool| {
        let mut cards = vec![OGRE_JAILBREAKER];
        if gate {
            cards.push(AZORIUS_GUILDGATE);
        }
        let s = Scenario::new().battlefield(P0, &cards).build();
        advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
        })
    };
    let try_attack = |s: &GameState| {
        let ogre = s.find_on_battlefield(P0, &OGRE_JAILBREAKER).unwrap();
        apply(
            s,
            GameAction::declare_attackers(
                P0,
                vec![AttackDeclaration {
                    attacker: ogre,
                    target: AttackTarget::Player(P1),
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(try_attack(&setup(false)).is_err());
    assert!(try_attack(&setup(true)).is_ok());
}

/// Pack Rat: its size is the number of Rats you control; discard a card to
/// copy it.
#[test]
fn pack_rat_multiplies() {
    let s = Scenario::new()
        .battlefield(P0, &[PACK_RAT])
        .hand(P0, &[ISLAND, FOREST])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let rat = s.find_on_battlefield(P0, &PACK_RAT).unwrap();
    assert_eq!(pt(&s, rat), (Some(1), Some(1)));
    let id = rat;
    let i = ability_index(&s, id, "Create a token");
    let paid = Payment {
        additional: vec![AdditionalCost::Discard(
            s.find_in_hand(P0, &ISLAND).unwrap(),
        )],
        ..Payment::from_pool()
    };
    let s = settle(&activate(&s, P0, id, i, vec![], paid).unwrap());
    assert_eq!(s.find_all_on_battlefield(P0, &PACK_RAT).len(), 2);
    assert_eq!(pt(&s, rat), (Some(2), Some(2)));
}

/// Perilous Shadow: {1}{B}: +2/+2.
#[test]
fn perilous_shadow_pumps() {
    let s = Scenario::new()
        .battlefield(P0, &[PERILOUS_SHADOW])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let shadow = s.find_on_battlefield(P0, &PERILOUS_SHADOW).unwrap();
    let s = use_ability(&s, &PERILOUS_SHADOW, "+2/+2", vec![]);
    assert_eq!(pt(&s, shadow), (Some(2), Some(6)));
}

/// Slum Reaper: each player sacrifices a creature of their choice.
#[test]
fn slum_reaper_makes_everyone_sacrifice() {
    let s = Scenario::new()
        .hand(P0, &[SLUM_REAPER])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = resolve_top(&cast(&s, P0, &SLUM_REAPER, vec![], Payment::from_pool()));
    let s = settle(&s);
    // Each player chooses; only one candidate for the opponent.
    let s = if s.pending.is_some() {
        let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
        choose(&s, P0, vec![bears])
    } else {
        s
    };
    let s = settle(&s);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert!(s.find_on_battlefield(P0, &SLUM_REAPER).is_some());
}

// ----- Enchantments ------------------------------------------------------------------------

/// Deviant Glee: +2/+1 and {R}: trample.
#[test]
fn deviant_glee_pumps_and_grants_trample() {
    let s = Scenario::new()
        .hand(P0, &[DEVIANT_GLEE])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = cast_settled(&s, P0, &DEVIANT_GLEE, vec![Target::Object(bears)]);
    assert_eq!(pt(&s, bears), (Some(4), Some(3)));
    let i = ability_index(&s, bears, "trample");
    let s = settle(&activate(&s, P0, bears, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.has_keyword(bears, Keyword::Trample));
}

/// Shrieking Affliction: an opponent with one or fewer cards in hand loses 3
/// life at their upkeep.
#[test]
fn shrieking_affliction_punishes_small_hands() {
    let setup = |hand: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, &[SHRIEKING_AFFLICTION])
            .hand(P1, hand)
            .library(P0, &[ISLAND; 5])
            .library(P1, &[ISLAND; 5])
            .build();
        advance_until(&s, |s| s.turn.number >= 2 && s.turn.step == Step::Draw)
    };
    assert_eq!(setup(&[ISLAND]).player(P1).life, 17, "one card");
    assert_eq!(setup(&[]).player(P1).life, 17, "no cards");
    assert_eq!(setup(&[ISLAND, FOREST]).player(P1).life, 20, "two cards");
}

/// Underworld Connections: the enchanted land has "{T}, Pay 1 life: Draw a
/// card."
#[test]
fn underworld_connections_draws_for_life() {
    let s = Scenario::new()
        .hand(P0, &[UNDERWORLD_CONNECTIONS])
        .battlefield(P0, &[SWAMP])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Black, 3)
        .build();
    let swamp = s.find_on_battlefield(P0, &SWAMP).unwrap();
    let s = cast_settled(&s, P0, &UNDERWORLD_CONNECTIONS, vec![Target::Object(swamp)]);
    let i = ability_index(&s, swamp, "Draw a card");
    let s = settle(&activate(&s, P0, swamp, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.player(P0).hand.len(), s.player(P0).life), (1, 19));
}

// ----- Unleash and the rest ---------------------------------------------------------

/// Casts `card` for `mana` colourless/black and answers its unleash choice.
fn unleash_cast(
    card: &OracleId,
    colour: ManaType,
    coloured: u32,
    generic: u32,
    yes: bool,
) -> (GameState, ObjectId) {
    let s = Scenario::new()
        .hand(P0, std::slice::from_ref(card))
        .mana(P0, colour, coloured)
        .mana(P0, ManaType::Colorless, generic)
        .build();
    let s = resolve_top(&cast(&s, P0, card, vec![], Payment::from_pool()));
    assert!(matches!(
        s.pending,
        Some(Decision::EnterChoice {
            kind: EnterChoiceKind::Unleash,
            ..
        })
    ));
    let s = option(&s, P0, usize::from(yes));
    let id = s.find_on_battlefield(P0, card).unwrap();
    (s, id)
}

fn counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// Dead Reveler: unleashed it is a 3/4 that can't block.
#[test]
fn dead_reveler_unleashed_and_not() {
    let (s, id) = unleash_cast(&DEAD_REVELER, ManaType::Black, 1, 2, true);
    assert_eq!(pt(&s, id), (Some(3), Some(4)));
    assert_eq!(counters(&s, id), 1);
    let (s, id) = unleash_cast(&DEAD_REVELER, ManaType::Black, 1, 2, false);
    assert_eq!(pt(&s, id), (Some(2), Some(3)));
    assert_eq!(counters(&s, id), 0);
}

/// Thrill-Kill Assassin: deathtouch, unleash.
#[test]
fn thrill_kill_assassin_has_deathtouch_and_unleash() {
    let (s, id) = unleash_cast(&THRILL_KILL_ASSASSIN, ManaType::Black, 1, 1, true);
    assert!(s.has_keyword(id, Keyword::Deathtouch));
    assert_eq!(pt(&s, id), (Some(2), Some(3)));
}

/// Grim Roustabout: unleash and "{1}{B}: Regenerate this creature."
#[test]
fn grim_roustabout_regenerates() {
    let (s, id) = unleash_cast(&GRIM_ROUSTABOUT, ManaType::Black, 1, 1, false);
    assert_eq!(pt(&s, id), (Some(1), Some(1)));
    let s = Scenario::new()
        .battlefield(P0, &[GRIM_ROUSTABOUT])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let id = s.find_on_battlefield(P0, &GRIM_ROUSTABOUT).unwrap();
    let i = ability_index(&s, id, "Regenerate");
    let s = settle(&activate(&s, P0, id, i, vec![], Payment::from_pool()).unwrap());
    let s = cast_settled(&s, P0, &LIGHTNING_BOLT, vec![Target::Object(id)]);
    assert!(s.find_on_battlefield(P0, &GRIM_ROUSTABOUT).is_some());
}

/// Grave Betrayal: a creature an opponent controls that dies returns under
/// your control at the next end step with a +1/+1 counter, as a black Zombie
/// in addition; your own creatures that die don't.
#[test]
fn grave_betrayal_steals_dying_opposing_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[GRAVE_BETRAYAL, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .library(P0, &[SWAMP; 5])
        .library(P1, &[SWAMP; 5])
        .mana(P0, ManaType::Red, 2)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = cast_settled(&s, P0, &LIGHTNING_BOLT, vec![Target::Object(giant)]);
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    let s = cast_settled(&s, P0, &LIGHTNING_BOLT, vec![Target::Object(bears)]);
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    let s = settle(&s);
    let back = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    assert_eq!(counters(&s, back), 1);
    assert_eq!(pt(&s, back), (Some(4), Some(4)));
    assert!(s.characteristics(back).unwrap().has_subtype("Zombie"));
    assert!(
        s.characteristics(back)
            .unwrap()
            .colors
            .contains(&Color::Black)
    );
    assert!(
        s.characteristics(back)
            .unwrap()
            .colors
            .contains(&Color::Red)
    );
    assert!(
        s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none(),
        "my own creature stays dead"
    );
    assert_eq!(named(&s, P0, "Grizzly Bears"), 0);
}

/// Grave Betrayal: if the creature card leaves the graveyard before the
/// delayed trigger resolves, it doesn't return.
#[test]
fn grave_betrayal_does_not_return_a_card_that_left_the_graveyard() {
    let exile = CardDefinition::instant(OracleId::new("test-grave-exile"), "Test Exile", "{0}")
        .spell(
            vec![TargetSpec::object(ObjectFilter::card_in_graveyard())],
            Effect::exile(Objects::Target(0)),
        );
    let s = Scenario::new()
        .battlefield(P0, &[GRAVE_BETRAYAL])
        .battlefield(P1, &[HILL_GIANT])
        .card_in_hand(P0, exile)
        .hand(P0, &[LIGHTNING_BOLT])
        .library(P0, &[SWAMP; 5])
        .library(P1, &[SWAMP; 5])
        .mana(P0, ManaType::Red, 1)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = cast_settled(&s, P0, &LIGHTNING_BOLT, vec![Target::Object(giant)]);
    let card = s.find_in_graveyard(P1, &HILL_GIANT).unwrap();
    let id = s.find_in_hand_named(P0, "Test Exile").unwrap();
    let s = settle(&act(
        &s,
        GameAction::cast(P0, id)
            .targets(vec![Target::Object(card)])
            .build(),
    ));
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    let s = settle(&s);
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_none());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
}

// ----- Unleash (rule 702.98) -----

/// Casts `card` from P0's hand (ample black and red mana) and answers its
/// unleash choice: `true` has it enter with a +1/+1 counter. P1 has a
/// Grizzly Bears, and both libraries are full for the turn change.
fn unleash_card(card: &OracleId, counter: bool) -> (GameState, ObjectId) {
    let s = Scenario::new()
        .hand(P0, std::slice::from_ref(card))
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 6)
        .mana(P0, ManaType::Red, 6)
        .library(P0, &[MOUNTAIN; 8])
        .library(P1, &[FOREST; 8])
        .build();
    let s = resolve_top(&cast(&s, P0, card, vec![], Payment::from_pool()));
    assert!(
        matches!(
            s.pending,
            Some(Decision::EnterChoice {
                kind: EnterChoiceKind::Unleash,
                ..
            })
        ),
        "{:?}",
        s.pending
    );
    let s = option(&s, P0, counter as usize);
    let me = s.permanents().find(|o| o.controller == P0).unwrap().id;
    (s, me)
}

fn unleash_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// Whether `me` can block P1's attacking Grizzly Bears on P1's turn.
fn unleashed_can_block(s: &GameState, me: ObjectId) -> bool {
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = advance_until(s, |s| {
        s.turn.active_player == P1 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P1, &[bears], P0);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    apply(
        &s,
        GameAction::declare_blockers(
            P0,
            vec![BlockDeclaration {
                blocker: me,
                attacker: bears,
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    )
    .is_ok()
}

#[test]
fn dead_reveler_unleashed_is_bigger_and_cant_block() {
    let (s, me) = unleash_card(&DEAD_REVELER, true);
    assert_eq!(unleash_counters(&s, me), 1);
    assert_eq!((s.power(me), s.toughness(me)), (Some(3), Some(4)));
    assert!(!unleashed_can_block(&s, me));
    let (s, me) = unleash_card(&DEAD_REVELER, false);
    assert_eq!(unleash_counters(&s, me), 0);
    assert_eq!((s.power(me), s.toughness(me)), (Some(2), Some(3)));
    assert!(unleashed_can_block(&s, me));
}

#[test]
fn grim_roustabout_regenerates_for_two_and_unleashes() {
    let (s, me) = unleash_card(&GRIM_ROUSTABOUT, true);
    assert_eq!((s.power(me), s.toughness(me)), (Some(2), Some(2)));
    let s = Scenario::new()
        .battlefield(P0, &[GRIM_ROUSTABOUT])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let me = s.find_on_battlefield(P0, &GRIM_ROUSTABOUT).unwrap();
    let i = ability_index(&s, me, "Regenerate");
    let s = resolve_top(&activate(&s, P0, me, i, vec![], Payment::from_pool()).unwrap());
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(me)],
        Payment::from_pool(),
    ));
    let o = s.object(me).expect("regenerated");
    assert!(o.is_on_battlefield() && o.tapped);
}

#[test]
fn thrill_kill_assassin_has_deathtouch_and_unleashes() {
    let (s, me) = unleash_card(&THRILL_KILL_ASSASSIN, true);
    assert!(s.has_keyword(me, Keyword::Deathtouch));
    assert_eq!((s.power(me), s.toughness(me)), (Some(2), Some(3)));
    assert!(!unleashed_can_block(&s, me));
}

// ----- Scavenge (rule 702.97) -----

/// `card` in P0's graveyard scavenges onto P0's Grizzly Bears with exactly
/// `mana`; unpaid, the ability is refused. The card is exiled as a cost.
fn scavenge_onto_bears(card: &OracleId, mana: &[(ManaType, u32)]) -> (GameState, ObjectId) {
    let mut sc = Scenario::new()
        .graveyard(P0, std::slice::from_ref(card))
        .battlefield(P0, &[GRIZZLY_BEARS]);
    for (kind, n) in mana {
        sc = sc.mana(P0, *kind, *n);
    }
    let s = sc.build();
    let id = s.find_in_graveyard(P0, card).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, id, "Scavenge");
    let unpaid = Scenario::new()
        .graveyard(P0, std::slice::from_ref(card))
        .battlefield(P0, &[GRIZZLY_BEARS])
        .build();
    let id2 = unpaid.find_in_graveyard(P0, card).unwrap();
    let bears2 = unpaid.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(
        *card == SLITHERHEAD
            || activate(
                &unpaid,
                P0,
                id2,
                i,
                vec![Target::Object(bears2)],
                Payment::from_pool()
            )
            .is_err(),
        "the cost isn't paid"
    );
    let s = activate(
        &s,
        P0,
        id,
        i,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    )
    .unwrap();
    assert!(s.find_in_graveyard(P0, card).is_none(), "exiled as a cost");
    (resolve_top(&s), bears)
}

fn scavenged_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

#[test]
fn sewer_shambler_scavenges_two_counters_and_has_swampwalk() {
    let (s, bears) = scavenge_onto_bears(&SEWER_SHAMBLER, &[(ManaType::Black, 3)]);
    assert_eq!(scavenged_counters(&s, bears), 2);
    let me = Scenario::new().battlefield(P0, &[SEWER_SHAMBLER]).build();
    let id = me.find_on_battlefield(P0, &SEWER_SHAMBLER).unwrap();
    assert!(me.has_keyword(id, Keyword::Swampwalk));
}

#[test]
fn terrus_wurm_scavenges_five_counters() {
    let (s, bears) = scavenge_onto_bears(&TERRUS_WURM, &[(ManaType::Black, 7)]);
    assert_eq!(scavenged_counters(&s, bears), 5);
}

#[test]
fn zanikev_locust_scavenges_three_counters_and_flies() {
    let (s, bears) = scavenge_onto_bears(&ZANIKEV_LOCUST, &[(ManaType::Black, 4)]);
    assert_eq!(scavenged_counters(&s, bears), 3);
    let me = Scenario::new().battlefield(P0, &[ZANIKEV_LOCUST]).build();
    let id = me.find_on_battlefield(P0, &ZANIKEV_LOCUST).unwrap();
    assert!(me.has_keyword(id, Keyword::Flying));
}
