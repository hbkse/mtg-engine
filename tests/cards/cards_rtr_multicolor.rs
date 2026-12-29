//! Behaviour tests for the multicolour and hybrid Return to Ravnica (RTR)
//! cards: each test casts, activates, triggers or attacks with the card and
//! checks the result against its oracle text.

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

fn pt(s: &GameState, id: ObjectId) -> (Option<i32>, Option<i32>) {
    (s.power(id), s.toughness(id))
}

fn life(s: &GameState, p: PlayerId) -> i32 {
    s.player(p).life
}

fn cast_settled(
    s: &GameState,
    player: PlayerId,
    card: &OracleId,
    targets: Vec<Target>,
) -> GameState {
    settle(&cast(s, player, card, targets, Payment::from_pool()))
}

/// Casts the mode `mode` of a modal spell and resolves it.
fn cast_mode_settled(
    s: &GameState,
    card: &OracleId,
    targets: Vec<Target>,
    mode: usize,
) -> GameState {
    settle(&cast_mode(
        s,
        P0,
        card,
        targets,
        Payment::from_pool(),
        Some(mode),
    ))
}

fn use_ability(s: &GameState, card: &OracleId, text: &str, targets: Vec<Target>) -> GameState {
    let id = s.find_on_battlefield(P0, card).unwrap();
    let i = ability_index(s, id, text);
    settle(&activate(s, P0, id, i, targets, Payment::from_pool()).unwrap())
}

fn on_bf(s: &GameState, p: PlayerId, card: &OracleId) -> bool {
    s.find_on_battlefield(p, card).is_some()
}

/// `P1` casts `card` at `targets` on their own turn, and passes priority so
/// `P0` may respond.
fn p1_casts_and_passes(s: &GameState, card: &OracleId, targets: Vec<Target>) -> GameState {
    let s = cast(s, P1, card, targets, Payment::from_pool());
    act(&s, GameAction::pass(P1))
}

// ----- Instants and sorceries -----------------------------------------------------

/// Abrupt Decay: can't be countered; destroys a nonland permanent with mana
/// value 3 or less.
#[test]
fn abrupt_decay_destroys_cheap_nonland_permanents() {
    let s = Scenario::new()
        .hand(P0, &[ABRUPT_DECAY])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT, FOREST])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    for illegal in [giant, forest] {
        assert!(
            try_cast(
                &s,
                P0,
                &ABRUPT_DECAY,
                vec![Target::Object(illegal)],
                Payment::from_pool()
            )
            .is_err(),
            "mana value 4 and lands are illegal targets"
        );
    }
    let s = cast_settled(&s, P0, &ABRUPT_DECAY, vec![Target::Object(bears)]);
    assert!(!on_bf(&s, P1, &GRIZZLY_BEARS));
    assert!(on_bf(&s, P1, &HILL_GIANT));
}

/// Abrupt Decay: a counterspell targeting it resolves but doesn't counter it.
#[test]
fn abrupt_decay_cant_be_countered() {
    let s = Scenario::new()
        .hand(P0, &[ABRUPT_DECAY, FALL_OF_THE_GAVEL])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = cast(
        &s,
        P0,
        &ABRUPT_DECAY,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let decay = spell_at(&s, 0);
    let s = cast(
        &s,
        P0,
        &FALL_OF_THE_GAVEL,
        vec![Target::Object(decay)],
        Payment::from_pool(),
    );
    let s = settle(&s);
    assert!(!on_bf(&s, P1, &GRIZZLY_BEARS), "the Decay still resolved");
    assert_eq!(life(&s, P0), 25, "the counterspell's other effects happen");
}

/// Auger Spree: +4/-4 until end of turn: it kills a creature with toughness
/// 4 or less and only shrinks a bigger one.
#[test]
fn auger_spree_gives_plus_four_minus_four() {
    let s = Scenario::new()
        .hand(P0, &[AUGER_SPREE, AUGER_SPREE])
        .battlefield(P1, &[RISEN_SANCTUARY, GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let big = s.find_on_battlefield(P1, &RISEN_SANCTUARY).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = cast_settled(&s, P0, &AUGER_SPREE, vec![Target::Object(big)]);
    assert_eq!(pt(&s, big), (Some(12), Some(4)));
    let s = cast_settled(&s, P0, &AUGER_SPREE, vec![Target::Object(bears)]);
    assert!(!on_bf(&s, P1, &GRIZZLY_BEARS), "toughness 0 or less dies");
}

/// Azorius Charm: each of its three modes.
#[test]
fn azorius_charm_modes() {
    let base = Scenario::new()
        .hand(P0, &[AZORIUS_CHARM])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let bears = base.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = base.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    // Lifelink to creatures you control.
    let s = cast_mode_settled(&base, &AZORIUS_CHARM, vec![], 0);
    assert!(s.has_keyword(bears, Keyword::Lifelink));
    assert!(!s.has_keyword(giant, Keyword::Lifelink));
    // Draw a card.
    let s = cast_mode_settled(&base, &AZORIUS_CHARM, vec![], 1);
    assert_eq!(s.player(P0).hand.len(), 1);
    // A creature that isn't attacking or blocking is an illegal target.
    assert!(
        cast_mode_attempt(&base, vec![Target::Object(giant)]).is_err(),
        "only attacking or blocking creatures"
    );
    // Put an attacking creature on top of its owner's library.
    let s = Scenario::new()
        .hand(P0, &[AZORIUS_CHARM])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .unknown_library(P0, 3)
        .step(Step::DeclareAttackers)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = attack(&s, P0, &[bears], P1);
    let s = Scenario::new()
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .add_to(&s);
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = cast_mode_settled(&s, &AZORIUS_CHARM, vec![Target::Object(bears)], 2);
    assert!(!on_bf(&s, P0, &GRIZZLY_BEARS));
    let top = s.player(P0).library[0];
    assert_eq!(s.object(top).unwrap().card.name, "Grizzly Bears");
}

fn cast_mode_attempt(s: &GameState, targets: Vec<Target>) -> Result<GameState, InvalidAction> {
    let card = s.find_in_hand(P0, &AZORIUS_CHARM).unwrap();
    apply(
        s,
        GameAction::cast(P0, card)
            .targets(targets)
            .payment(Payment::from_pool())
            .mode(Some(2))
            .build(),
        &ApplyFlags::NONE,
    )
}

/// Call of the Conclave: a 3/3 green Centaur token.
#[test]
fn call_of_the_conclave_makes_a_centaur() {
    let s = Scenario::new()
        .hand(P0, &[CALL_OF_THE_CONCLAVE])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::White, 1)
        .build();
    let s = cast_settled(&s, P0, &CALL_OF_THE_CONCLAVE, vec![]);
    let centaur = s.permanents_controlled_by(P0)[0];
    assert_eq!(pt(&s, centaur), (Some(3), Some(3)));
    assert_eq!(s.object(centaur).unwrap().card.name, "Centaur Token");
}

/// Armada Wurm: enters with another 5/5 Wurm token with trample.
#[test]
fn armada_wurm_makes_a_wurm_token() {
    let s = Scenario::new()
        .hand(P0, &[ARMADA_WURM])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = cast_settled(&s, P0, &ARMADA_WURM, vec![]);
    let wurm = s.find_on_battlefield(P0, &ARMADA_WURM).unwrap();
    assert!(s.has_keyword(wurm, Keyword::Trample));
    let tokens: Vec<_> = s
        .permanents_controlled_by(P0)
        .into_iter()
        .filter(|id| *id != wurm)
        .collect();
    assert_eq!(tokens.len(), 1);
    assert_eq!(pt(&s, tokens[0]), (Some(5), Some(5)));
    assert!(s.has_keyword(tokens[0], Keyword::Trample));
}

/// Centaur Healer: gain 3 life when it enters.
#[test]
fn centaur_healer_gains_three_life() {
    let s = Scenario::new()
        .hand(P0, &[CENTAUR_HEALER])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = cast_settled(&s, P0, &CENTAUR_HEALER, vec![]);
    assert_eq!(life(&s, P0), 23);
}

/// Collective Blessing: creatures you control get +3/+3, the opponent's don't.
#[test]
fn collective_blessing_is_an_anthem() {
    let s = Scenario::new()
        .battlefield(P0, &[COLLECTIVE_BLESSING, GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert_eq!(pt(&s, mine), (Some(5), Some(5)));
    assert_eq!(pt(&s, theirs), (Some(2), Some(2)));
}

/// Common Bond: a +1/+1 counter on each of two targets, which may be the
/// same creature.
#[test]
fn common_bond_puts_two_counters() {
    let s = Scenario::new()
        .hand(P0, &[COMMON_BOND, COMMON_BOND])
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let s = cast_settled(
        &s,
        P0,
        &COMMON_BOND,
        vec![Target::Object(bears), Target::Object(giant)],
    );
    assert_eq!(pt(&s, bears), (Some(3), Some(3)));
    assert_eq!(pt(&s, giant), (Some(4), Some(4)));
    let s = cast_settled(
        &s,
        P0,
        &COMMON_BOND,
        vec![Target::Object(bears), Target::Object(bears)],
    );
    assert_eq!(pt(&s, bears), (Some(5), Some(5)));
}

/// Dramatic Rescue: return a creature to its owner's hand and gain 2 life;
/// with an illegal target it does nothing.
#[test]
fn dramatic_rescue_bounces_and_gains_life() {
    let s = Scenario::new()
        .hand(P0, &[DRAMATIC_RESCUE])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = cast_settled(&s, P0, &DRAMATIC_RESCUE, vec![Target::Object(giant)]);
    assert!(s.find_in_hand(P1, &HILL_GIANT).is_some());
    assert_eq!(life(&s, P0), 22);
}

/// Dramatic Rescue: if the target is gone, no life is gained (608.2b).
#[test]
fn dramatic_rescue_fizzles_without_its_target() {
    let s = Scenario::new()
        .hand(P0, &[DRAMATIC_RESCUE])
        .hand(P1, &[LIGHTNING_BOLT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .active_player(P1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P1, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let s = act(&s, GameAction::pass(P1));
    let s = cast(
        &s,
        P0,
        &DRAMATIC_RESCUE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    // Rescue resolves first and bounces the bears; Bolt then fizzles.
    let s = settle(&s);
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
    assert_eq!(life(&s, P0), 22);
    // Reverse: the target dies to Bolt before Rescue resolves.
    let s = Scenario::new()
        .hand(P0, &[DRAMATIC_RESCUE, LIGHTNING_BOLT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = cast(
        &s,
        P0,
        &DRAMATIC_RESCUE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let s = settle(&s);
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert_eq!(life(&s, P0), 20, "no life gained");
}

/// Dreadbore: destroy target creature or planeswalker, nothing else.
#[test]
fn dreadbore_destroys_creatures_and_planeswalkers() {
    let s = Scenario::new()
        .hand(P0, &[DREADBORE, DREADBORE, DREADBORE])
        .battlefield(P1, &[GRIZZLY_BEARS, VRASKA_THE_UNSEEN, SOL_RING])
        .mana(P0, ManaType::Black, 3)
        .mana(P0, ManaType::Red, 3)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let vraska = s.find_on_battlefield(P1, &VRASKA_THE_UNSEEN).unwrap();
    let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &DREADBORE,
            vec![Target::Object(ring)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = cast_settled(&s, P0, &DREADBORE, vec![Target::Object(bears)]);
    assert!(!on_bf(&s, P1, &GRIZZLY_BEARS));
    let s = cast_settled(&s, P0, &DREADBORE, vec![Target::Object(vraska)]);
    assert!(!on_bf(&s, P1, &VRASKA_THE_UNSEEN));
}

/// Fall of the Gavel: counter target spell, gain 5 life.
#[test]
fn fall_of_the_gavel_counters_and_gains_life() {
    let s = Scenario::new()
        .hand(P0, &[FALL_OF_THE_GAVEL])
        .hand(P1, &[LIGHTNING_BOLT])
        .active_player(P1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 3)
        .mana(P1, ManaType::Red, 1)
        .build();
    let s = p1_casts_and_passes(&s, &LIGHTNING_BOLT, vec![Target::Player(P0)]);
    let bolt = spell_at(&s, 0);
    let s = cast_settled(&s, P0, &FALL_OF_THE_GAVEL, vec![Target::Object(bolt)]);
    assert_eq!(life(&s, P0), 25, "Bolt was countered; 5 life gained");
    assert!(s.find_in_graveyard(P1, &LIGHTNING_BOLT).is_some());
}

/// Heroes' Reunion: target player gains 7 life.
#[test]
fn heroes_reunion_gains_seven_life() {
    let s = Scenario::new()
        .hand(P0, &[HEROES_REUNION])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::White, 1)
        .build();
    let s = cast_settled(&s, P0, &HEROES_REUNION, vec![Target::Player(P1)]);
    assert_eq!(life(&s, P1), 27);
    assert_eq!(life(&s, P0), 20);
}

/// Hussar Patrol: flash and vigilance.
#[test]
fn hussar_patrol_has_flash_and_vigilance() {
    let s = Scenario::new().battlefield(P0, &[HUSSAR_PATROL]).build();
    let patrol = s.find_on_battlefield(P0, &HUSSAR_PATROL).unwrap();
    assert!(s.has_keyword(patrol, Keyword::Flash));
    assert!(s.has_keyword(patrol, Keyword::Vigilance));
    assert_eq!(pt(&s, patrol), (Some(2), Some(4)));
}

/// Thoughtflare: draw four, then discard two.
#[test]
fn thoughtflare_draws_four_and_discards_two() {
    let s = Scenario::new()
        .hand(P0, &[THOUGHTFLARE])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = cast_settled(&s, P0, &THOUGHTFLARE, vec![]);
    let hand = s.player(P0).hand.clone();
    assert_eq!(hand.len(), 4);
    let s = choose(&s, P0, hand[..2].to_vec());
    assert_eq!(s.player(P0).hand.len(), 2);
}

/// Supreme Verdict: can't be countered; destroys every creature.
#[test]
fn supreme_verdict_destroys_all_creatures() {
    let s = Scenario::new()
        .hand(P0, &[SUPREME_VERDICT])
        .battlefield(P0, &[GRIZZLY_BEARS, SOL_RING])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = cast_settled(&s, P0, &SUPREME_VERDICT, vec![]);
    assert!(!on_bf(&s, P0, &GRIZZLY_BEARS));
    assert!(!on_bf(&s, P1, &HILL_GIANT));
    assert!(on_bf(&s, P0, &SOL_RING));
}

/// Supreme Verdict can't be countered.
#[test]
fn supreme_verdict_cant_be_countered() {
    let s = Scenario::new()
        .hand(P1, &[SUPREME_VERDICT])
        .hand(P0, &[FALL_OF_THE_GAVEL])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .active_player(P1)
        .mana(P1, ManaType::White, 2)
        .mana(P1, ManaType::Blue, 1)
        .mana(P1, ManaType::Colorless, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = cast(&s, P1, &SUPREME_VERDICT, vec![], Payment::from_pool());
    let s = act(&s, GameAction::pass(P1));
    let verdict = spell_at(&s, 0);
    let s = cast(
        &s,
        P0,
        &FALL_OF_THE_GAVEL,
        vec![Target::Object(verdict)],
        Payment::from_pool(),
    );
    let s = settle(&s);
    assert!(!on_bf(&s, P1, &GRIZZLY_BEARS), "Verdict still resolved");
}

/// Sphinx's Revelation: gain X life and draw X cards.
#[test]
fn sphinxs_revelation_gains_and_draws_x() {
    let s = Scenario::new()
        .hand(P0, &[SPHINXS_REVELATION])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = settle(&cast_x(
        &s,
        P0,
        &SPHINXS_REVELATION,
        vec![],
        3,
        Payment::from_pool(),
    ));
    assert_eq!(life(&s, P0), 23);
    assert_eq!(s.player(P0).hand.len(), 3);
}

/// Treasured Find: return a card from your graveyard to hand; the spell is
/// exiled instead of going to the graveyard.
#[test]
fn treasured_find_returns_a_card_and_exiles_itself() {
    let s = Scenario::new()
        .hand(P0, &[TREASURED_FIND])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .graveyard(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .build();
    let theirs = s.find_in_graveyard(P1, &HILL_GIANT).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &TREASURED_FIND,
            vec![Target::Object(theirs)],
            Payment::from_pool()
        )
        .is_err(),
        "only your own graveyard"
    );
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = cast_settled(&s, P0, &TREASURED_FIND, vec![Target::Object(bears)]);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P0, &TREASURED_FIND).is_none());
    assert_eq!(exiled_owned_by(&s, P0).len(), 1);
}

/// Treasured Find fizzles into the graveyard when its target is gone.
#[test]
fn treasured_find_goes_to_the_graveyard_when_it_fizzles() {
    let s = Scenario::new()
        .hand(P0, &[TREASURED_FIND])
        .hand(P1, &[CREMATE])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .unknown_library(P1, 3)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P1, ManaType::Black, 1)
        .build();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = cast(
        &s,
        P0,
        &TREASURED_FIND,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let s = act(&s, GameAction::pass(P0));
    let s = cast(
        &s,
        P1,
        &CREMATE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let s = settle(&s);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.find_in_graveyard(P0, &TREASURED_FIND).is_some());
}

/// Epic Experiment: exile the top X cards, cast instants and sorceries with
/// mana value X or less from among them for free; the rest go to the
/// graveyard.
#[test]
fn epic_experiment_casts_cheap_spells_and_graveyards_the_rest() {
    let s = Scenario::new()
        .hand(P0, &[EPIC_EXPERIMENT])
        .library(
            P0,
            &[LIGHTNING_BOLT, FIREMINDS_FORESIGHT, GRIZZLY_BEARS, FOREST],
        )
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = cast_x(&s, P0, &EPIC_EXPERIMENT, vec![], 3, Payment::from_pool());
    let s = resolve_top(&s);
    let bolt = exiled(&s, &LIGHTNING_BOLT);
    // Only the Bolt (mana value 1) can be cast; Foresight costs seven.
    let foresight = exiled(&s, &FIREMINDS_FORESIGHT);
    assert!(
        cast_from(&s, P0, foresight, vec![], free()).is_err(),
        "mana value 7 is more than X"
    );
    let s = cast_from(&s, P0, bolt, vec![Target::Player(P1)], free()).unwrap();
    // None of the others could be cast as an instant or sorcery with mana
    // value 3 or less (rule 601.3): nothing more is offered.
    let s = settle(&s);
    assert_eq!(life(&s, P1), 17);
    assert!(s.find_in_graveyard(P0, &FIREMINDS_FORESIGHT).is_some());
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P0, &LIGHTNING_BOLT).is_some());
    assert_eq!(s.player(P0).library.len(), 1, "only three were exiled");
}

/// Epic Experiment: cards you choose not to cast go to the graveyard; X = 0
/// exiles nothing.
#[test]
fn epic_experiment_graveyards_cards_not_cast() {
    let s = Scenario::new()
        .hand(P0, &[EPIC_EXPERIMENT])
        .library(P0, &[LIGHTNING_BOLT, FOREST])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = cast_x(&s, P0, &EPIC_EXPERIMENT, vec![], 0, Payment::from_pool());
    let s = settle(&s);
    assert!(s.find_in_graveyard(P0, &LIGHTNING_BOLT).is_none());
    assert_eq!(s.player(P0).library.len(), 2, "X = 0 exiles nothing");
    let s = Scenario::new()
        .hand(P0, &[EPIC_EXPERIMENT])
        .library(P0, &[LIGHTNING_BOLT, FOREST, ISLAND])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = cast_x(&s, P0, &EPIC_EXPERIMENT, vec![], 2, Payment::from_pool());
    let s = resolve_top(&s);
    // Decline to cast the Bolt.
    let s = option(&s, P0, 0);
    let s = settle(&s);
    assert!(s.find_in_graveyard(P0, &LIGHTNING_BOLT).is_some());
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert_eq!(s.player(P0).library.len(), 1);
    assert_eq!(life(&s, P1), 20);
}

/// Essence Backlash: counter target creature spell and deal damage equal to
/// its power to its controller.
#[test]
fn essence_backlash_counters_and_deals_its_power() {
    let s = Scenario::new()
        .hand(P0, &[ESSENCE_BACKLASH])
        .hand(P1, &[HILL_GIANT])
        .active_player(P1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 2)
        .mana(P1, ManaType::Red, 1)
        .mana(P1, ManaType::Colorless, 3)
        .build();
    let s = p1_casts_and_passes(&s, &HILL_GIANT, vec![]);
    let giant = spell_at(&s, 0);
    let s = cast_settled(&s, P0, &ESSENCE_BACKLASH, vec![Target::Object(giant)]);
    assert_eq!(life(&s, P1), 17, "the Giant's power is 3");
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
}

/// Essence Backlash: only creature spells; against one that can't be
/// countered it still deals the damage.
#[test]
fn essence_backlash_damages_an_uncounterable_creature_spell() {
    let s = Scenario::new()
        .hand(P0, &[ESSENCE_BACKLASH, LIGHTNING_BOLT])
        .hand(P1, &[LOXODON_SMITER])
        .active_player(P1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Colorless, 2)
        .mana(P1, ManaType::Green, 1)
        .mana(P1, ManaType::White, 1)
        .mana(P1, ManaType::Colorless, 1)
        .build();
    let s = p1_casts_and_passes(&s, &LOXODON_SMITER, vec![]);
    let smiter = spell_at(&s, 0);
    assert!(
        try_cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Object(smiter)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = cast(
        &s,
        P0,
        &ESSENCE_BACKLASH,
        vec![Target::Object(smiter)],
        Payment::from_pool(),
    );
    let s = settle(&s);
    assert_eq!(life(&s, P1), 16, "four damage");
    assert!(on_bf(&s, P1, &LOXODON_SMITER), "it wasn't countered");
}

/// Firemind's Foresight: an instant card of mana value 3, then 2, then 1,
/// each into your hand; you needn't find any.
#[test]
fn fireminds_foresight_finds_three_instants() {
    let base = Scenario::new()
        .hand(P0, &[FIREMINDS_FORESIGHT])
        .library(
            P0,
            &[
                GRIZZLY_BEARS,
                LIGHTNING_BOLT,
                AUGER_SPREE,
                DRAMATIC_RESCUE,
                COUNTERSPELL,
                SOL_RING,
            ],
        )
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let s = cast_settled(&base, P0, &FIREMINDS_FORESIGHT, vec![]);
    // Mana value 3: only Auger Spree (Bolt is 1, the others 2).
    let spree = find_in_library(&s, P0, &AUGER_SPREE).unwrap();
    let s = choose(&s, P0, vec![spree]);
    // Mana value 2: Dramatic Rescue or Counterspell.
    let rescue = find_in_library(&s, P0, &DRAMATIC_RESCUE).unwrap();
    let s = choose(&s, P0, vec![rescue]);
    let bolt = find_in_library(&s, P0, &LIGHTNING_BOLT).unwrap();
    let s = choose(&s, P0, vec![bolt]);
    assert!(s.pending.is_none());
    assert!(s.find_in_hand(P0, &AUGER_SPREE).is_some());
    assert!(s.find_in_hand(P0, &DRAMATIC_RESCUE).is_some());
    assert!(s.find_in_hand(P0, &LIGHTNING_BOLT).is_some());
    assert!(find_in_library(&s, P0, &COUNTERSPELL).is_some());
    assert!(
        s.find_in_hand(P0, &GRIZZLY_BEARS).is_none(),
        "instants only"
    );
    // Finding none is allowed.
    let s = cast_settled(&base, P0, &FIREMINDS_FORESIGHT, vec![]);
    let s = choose(&s, P0, vec![]);
    let s = choose(&s, P0, vec![]);
    let s = choose(&s, P0, vec![]);
    assert!(s.player(P0).hand.is_empty());
}

/// Golgari Charm: all creatures get -1/-1.
#[test]
fn golgari_charm_shrinks_every_creature() {
    let s = Scenario::new()
        .hand(P0, &[GOLGARI_CHARM])
        .battlefield(P0, &[GRIZZLY_BEARS, JUDGES_FAMILIAR])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = cast_mode_settled(&s, &GOLGARI_CHARM, vec![], 0);
    assert_eq!(pt(&s, bears), (Some(1), Some(1)));
    assert_eq!(pt(&s, giant), (Some(2), Some(2)));
    assert!(!on_bf(&s, P0, &JUDGES_FAMILIAR), "the 1/1 died");
}

/// Golgari Charm: destroy target enchantment (only enchantments).
#[test]
fn golgari_charm_destroys_an_enchantment() {
    let s = Scenario::new()
        .hand(P0, &[GOLGARI_CHARM])
        .battlefield(P1, &[GRIZZLY_BEARS, COLLECTIVE_BLESSING])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let blessing = s.find_on_battlefield(P1, &COLLECTIVE_BLESSING).unwrap();
    let card = s.find_in_hand(P0, &GOLGARI_CHARM).unwrap();
    assert!(
        cast_from_mode(&s, card, vec![Target::Object(bears)], 1).is_err(),
        "a creature isn't an enchantment"
    );
    let s = cast_mode_settled(&s, &GOLGARI_CHARM, vec![Target::Object(blessing)], 1);
    assert!(!on_bf(&s, P1, &COLLECTIVE_BLESSING));
}

fn cast_from_mode(
    s: &GameState,
    card: ObjectId,
    targets: Vec<Target>,
    mode: usize,
) -> Result<GameState, InvalidAction> {
    apply(
        s,
        GameAction::cast(P0, card)
            .targets(targets)
            .payment(Payment::from_pool())
            .mode(Some(mode))
            .build(),
        &ApplyFlags::NONE,
    )
}

/// Golgari Charm: regenerate each creature you control (not theirs).
#[test]
fn golgari_charm_regenerates_your_creatures() {
    let s = Scenario::new()
        .hand(P0, &[GOLGARI_CHARM, LIGHTNING_BOLT, LIGHTNING_BOLT])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Red, 2)
        .build();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = cast_mode_settled(&s, &GOLGARI_CHARM, vec![], 2);
    let s = cast_settled(&s, P0, &LIGHTNING_BOLT, vec![Target::Object(mine)]);
    assert!(on_bf(&s, P0, &GRIZZLY_BEARS), "regenerated");
    let s = cast_settled(&s, P0, &LIGHTNING_BOLT, vec![Target::Object(theirs)]);
    assert!(!on_bf(&s, P1, &GRIZZLY_BEARS), "no shield on theirs");
}

/// Grisly Salvage: reveal the top five, you may put a creature or land card
/// among them in your hand, the rest go to the graveyard.
#[test]
fn grisly_salvage_takes_a_creature_or_land() {
    let base = Scenario::new()
        .hand(P0, &[GRISLY_SALVAGE])
        .library(
            P0,
            &[
                LIGHTNING_BOLT,
                GRIZZLY_BEARS,
                FOREST,
                SOL_RING,
                AUGER_SPREE,
                HILL_GIANT,
            ],
        )
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .build();
    let s = cast_settled(&base, P0, &GRISLY_SALVAGE, vec![]);
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P0, &LIGHTNING_BOLT).is_some());
    assert_eq!(
        s.player(P0).library.len(),
        1,
        "the sixth card isn't touched"
    );
    // Taking nothing puts all five into the graveyard.
    let s = cast_settled(&base, P0, &GRISLY_SALVAGE, vec![]);
    let s = choose(&s, P0, vec![]);
    assert_eq!(s.player(P0).graveyard.len(), 6, "five cards and the Charm");
    assert!(s.player(P0).hand.is_empty());
}

/// Izzet Charm: counter a noncreature spell unless its controller pays {2}.
#[test]
fn izzet_charm_counters_unless_they_pay() {
    let s = Scenario::new()
        .hand(P0, &[IZZET_CHARM])
        .hand(P1, &[LIGHTNING_BOLT])
        .active_player(P1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P1, ManaType::Red, 1)
        .mana(P1, ManaType::Colorless, 2)
        .build();
    let s = p1_casts_and_passes(&s, &LIGHTNING_BOLT, vec![Target::Player(P0)]);
    let bolt = spell_at(&s, 0);
    let paid = cast_mode_settled_by(&s, vec![Target::Object(bolt)], 0);
    let paid = pay(&paid, P1, Some(Payment::from_pool()));
    let paid = settle(&paid);
    assert_eq!(life(&paid, P0), 17, "they paid, the Bolt resolved");
    let declined = cast_mode_settled_by(&s, vec![Target::Object(bolt)], 0);
    let declined = settle(&pay(&declined, P1, None));
    assert_eq!(life(&declined, P0), 20, "the Bolt was countered");
}

fn cast_mode_settled_by(s: &GameState, targets: Vec<Target>, mode: usize) -> GameState {
    let s = cast_mode(
        s,
        P0,
        &IZZET_CHARM,
        targets,
        Payment::from_pool(),
        Some(mode),
    );
    // Resolve the Charm only (the Bolt is below it on the stack).
    resolve_top(&s)
}

/// Izzet Charm: 2 damage to a creature, and draw two then discard two.
#[test]
fn izzet_charm_damages_and_loots() {
    let s = Scenario::new()
        .hand(P0, &[IZZET_CHARM])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .unknown_library(P0, 4)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let hit = cast_mode_settled(&s, &IZZET_CHARM, vec![Target::Object(bears)], 1);
    assert!(!on_bf(&hit, P1, &GRIZZLY_BEARS));
    let s = Scenario::new()
        .hand(P0, &[IZZET_CHARM, FOREST])
        .unknown_library(P0, 4)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = cast_mode_settled(&s, &IZZET_CHARM, vec![], 2);
    let hand = s.player(P0).hand.clone();
    assert_eq!(hand.len(), 3, "the Forest and two drawn cards");
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let other = *hand.iter().find(|c| **c != forest).unwrap();
    let s = choose(&s, P0, vec![forest, other]);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(
        s.player(P0).graveyard.len(),
        3,
        "the Charm and two discards"
    );
}

/// Jarad's Orders: up to two creature cards; one to hand, the other to the
/// graveyard.
#[test]
fn jarads_orders_splits_two_creatures() {
    let s = Scenario::new()
        .hand(P0, &[JARADS_ORDERS])
        .library(P0, &[LIGHTNING_BOLT, GRIZZLY_BEARS, HILL_GIANT, FOREST])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = cast_settled(&s, P0, &JARADS_ORDERS, vec![]);
    let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
    let giant = find_in_library(&s, P0, &HILL_GIANT).unwrap();
    let s = choose(&s, P0, vec![bears, giant]);
    let s = if s.pending.is_some() {
        choose(&s, P0, vec![giant])
    } else {
        s
    };
    assert!(s.find_in_hand(P0, &HILL_GIANT).is_some());
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

/// Jarad's Orders can find just one creature, which goes to your hand.
#[test]
fn jarads_orders_with_one_creature_puts_it_in_hand() {
    let s = Scenario::new()
        .hand(P0, &[JARADS_ORDERS])
        .library(P0, &[LIGHTNING_BOLT, GRIZZLY_BEARS, FOREST])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = cast_settled(&s, P0, &JARADS_ORDERS, vec![]);
    let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
    let s = choose(&s, P0, vec![bears]);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.player(P0).graveyard.len() == 1, "only the Orders");
}

/// Rakdos's Return: X damage to an opponent, who discards X cards.
#[test]
fn rakdoss_return_damages_and_discards() {
    let s = Scenario::new()
        .hand(P0, &[RAKDOSS_RETURN])
        .hand(P1, &[ISLAND, FOREST, GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    assert!(
        try_cast(
            &s,
            P0,
            &RAKDOSS_RETURN,
            vec![Target::Player(P0)],
            Payment::from_pool()
        )
        .is_err(),
        "an opponent, not yourself"
    );
    let s = settle(&cast_x(
        &s,
        P0,
        &RAKDOSS_RETURN,
        vec![Target::Player(P1)],
        2,
        Payment::from_pool(),
    ));
    assert_eq!(life(&s, P1), 18);
    let hand = s.player(P1).hand.clone();
    let s = choose(&s, P1, hand[..2].to_vec());
    assert_eq!(s.player(P1).hand.len(), 1);
}

/// Rakdos's Return at a planeswalker: its controller discards.
#[test]
fn rakdoss_return_at_a_planeswalker() {
    let s = Scenario::new()
        .hand(P0, &[RAKDOSS_RETURN])
        .hand(P1, &[ISLAND, FOREST])
        .battlefield(P1, &[VRASKA_THE_UNSEEN])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let vraska = s.find_on_battlefield(P1, &VRASKA_THE_UNSEEN).unwrap();
    let s = settle(&cast_x(
        &s,
        P0,
        &RAKDOSS_RETURN,
        vec![Target::Object(vraska)],
        2,
        Payment::from_pool(),
    ));
    assert_eq!(life(&s, P1), 20, "the planeswalker took the damage");
    assert!(s.pending.is_some() || s.player(P1).hand.is_empty());
    let s = if s.pending.is_some() {
        let hand = s.player(P1).hand.clone();
        choose(&s, P1, hand)
    } else {
        s
    };
    assert!(s.player(P1).hand.is_empty());
}

/// Rites of Reaping: +3/+3 to one creature, -3/-3 to another.
#[test]
fn rites_of_reaping_pumps_one_and_shrinks_another() {
    let s = Scenario::new()
        .hand(P0, &[RITES_OF_REAPING])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &RITES_OF_REAPING,
            vec![Target::Object(bears), Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err(),
        "another target creature"
    );
    let s = cast_settled(
        &s,
        P0,
        &RITES_OF_REAPING,
        vec![Target::Object(bears), Target::Object(giant)],
    );
    assert_eq!(pt(&s, bears), (Some(5), Some(5)));
    assert!(!on_bf(&s, P1, &HILL_GIANT), "3/3 gets -3/-3");
}

/// Search Warrant: reveal target player's hand, gain life equal to its size.
#[test]
fn search_warrant_gains_life_for_each_card() {
    let s = Scenario::new()
        .hand(P0, &[SEARCH_WARRANT])
        .hand(P1, &[ISLAND, FOREST, GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let s = cast_settled(&s, P0, &SEARCH_WARRANT, vec![Target::Player(P1)]);
    assert_eq!(life(&s, P0), 23);
    assert_eq!(life(&s, P1), 20);
}

/// Selesnya Charm: +2/+2 and trample, exile power 5 or greater, or a Knight.
#[test]
fn selesnya_charm_modes() {
    let base = Scenario::new()
        .hand(P0, &[SELESNYA_CHARM])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[RISEN_SANCTUARY])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::White, 1)
        .build();
    let bears = base.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let big = base.find_on_battlefield(P1, &RISEN_SANCTUARY).unwrap();
    let s = cast_mode_settled(&base, &SELESNYA_CHARM, vec![Target::Object(bears)], 0);
    assert_eq!(pt(&s, bears), (Some(4), Some(4)));
    assert!(s.has_keyword(bears, Keyword::Trample));
    let card = base.find_in_hand(P0, &SELESNYA_CHARM).unwrap();
    assert!(
        cast_from_mode_for(&base, card, vec![Target::Object(bears)], 1).is_err(),
        "power 4 or less isn't a legal target"
    );
    let s = cast_mode_settled(&base, &SELESNYA_CHARM, vec![Target::Object(big)], 1);
    assert!(!on_bf(&s, P1, &RISEN_SANCTUARY));
    assert_eq!(exiled_owned_by(&s, P1).len(), 1);
    let s = cast_mode_settled(&base, &SELESNYA_CHARM, vec![], 2);
    let knight = s
        .permanents_controlled_by(P0)
        .into_iter()
        .find(|id| s.object(*id).unwrap().card.name == "Knight Token")
        .unwrap();
    assert_eq!(pt(&s, knight), (Some(2), Some(2)));
    assert!(s.has_keyword(knight, Keyword::Vigilance));
}

fn cast_from_mode_for(
    s: &GameState,
    card: ObjectId,
    targets: Vec<Target>,
    mode: usize,
) -> Result<GameState, InvalidAction> {
    cast_from_mode(s, card, targets, mode)
}

/// Skull Rend: 2 damage to each opponent, who discards two at random.
#[test]
fn skull_rend_damages_and_discards_at_random() {
    let s = Scenario::new()
        .hand(P0, &[SKULL_REND])
        .hand(P1, &[ISLAND, FOREST, GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = cast_settled(&s, P0, &SKULL_REND, vec![]);
    assert_eq!(life(&s, P1), 18);
    assert_eq!(s.player(P1).hand.len(), 1);
    assert_eq!(s.player(P1).graveyard.len(), 2);
}

/// Slaughter Games: can't be countered; exile all cards with the chosen
/// name from the opponent's graveyard, hand and library.
#[test]
fn slaughter_games_exiles_every_copy_of_a_name() {
    let s = Scenario::new()
        .hand(P0, &[SLAUGHTER_GAMES])
        .hand(P1, &[GRIZZLY_BEARS, FOREST])
        .graveyard(P1, &[GRIZZLY_BEARS])
        .library(P1, &[GRIZZLY_BEARS, FOREST, ISLAND])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = cast(
        &s,
        P0,
        &SLAUGHTER_GAMES,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = name(&s, P0, "Grizzly Bears");
    // Any number of the matching cards: all of them.
    let candidates = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => candidates.clone(),
        other => panic!("unexpected {other:?}"),
    };
    assert_eq!(candidates.len(), 3, "hand, graveyard and library");
    let s = choose(&s, P0, candidates);
    assert_eq!(exiled_owned_by(&s, P1).len(), 3);
    assert!(on_bf(&s, P1, &GRIZZLY_BEARS), "the permanent stays");
    assert!(s.find_in_hand(P1, &FOREST).is_some());
}

/// Slaughter Games can't be countered.
#[test]
fn slaughter_games_cant_be_countered() {
    let s = Scenario::new()
        .hand(P1, &[SLAUGHTER_GAMES])
        .hand(P0, &[FALL_OF_THE_GAVEL])
        .hand(P0, &[GRIZZLY_BEARS])
        .active_player(P1)
        .mana(P1, ManaType::Black, 1)
        .mana(P1, ManaType::Red, 1)
        .mana(P1, ManaType::Colorless, 2)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = cast(
        &s,
        P1,
        &SLAUGHTER_GAMES,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let s = act(&s, GameAction::pass(P1));
    let games = spell_at(&s, 0);
    let s = cast(
        &s,
        P0,
        &FALL_OF_THE_GAVEL,
        vec![Target::Object(games)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = resolve_top(&s);
    assert!(
        matches!(
            s.pending,
            Some(Decision::EnterChoice { .. } | Decision::EffectChoice { .. })
        ),
        "Slaughter Games resolved and asks for a name"
    );
}

/// Havoc Festival: players can't gain life and lose half their life,
/// rounded up, at the beginning of their upkeep.
#[test]
fn havoc_festival_halves_life_and_stops_gains() {
    let s = Scenario::new()
        .battlefield(P0, &[HAVOC_FESTIVAL])
        .hand(P0, &[HEROES_REUNION])
        .life(P0, 15)
        .life(P1, 21)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::White, 1)
        .build();
    let s = cast_settled(&s, P0, &HEROES_REUNION, vec![Target::Player(P0)]);
    assert_eq!(life(&s, P0), 15, "no life is gained");
    let s = Scenario::new()
        .battlefield(P0, &[HAVOC_FESTIVAL])
        .life(P0, 15)
        .life(P1, 21)
        .turn(2)
        .step(Step::Untap)
        .active_player(P1)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::Draw);
    assert_eq!(life(&s, P1), 10, "21 loses half rounded up (11)");
    assert_eq!(life(&s, P0), 15);
}

// ----- Detain, unleash and populate ---------------------------------------------

/// Whether `creature` is refused an attack declaration on P1's next turn
/// (both libraries must be set up).
fn cant_attack_next_turn(s: &GameState, creature: ObjectId) -> bool {
    let s = advance_until(s, |s| {
        s.turn.active_player == P1 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    apply(
        &s,
        GameAction::declare_attackers(
            P1,
            vec![AttackDeclaration {
                attacker: creature,
                target: AttackTarget::Player(P0),
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    )
    .is_err()
}

/// Casts `card` with `mana` and answers its unleash choice.
fn unleash_cast(card: &OracleId, mana: &[(ManaType, u32)], yes: bool) -> (GameState, ObjectId) {
    let mut sc = Scenario::new().hand(P0, std::slice::from_ref(card));
    for (kind, n) in mana {
        sc = sc.mana(P0, *kind, *n);
    }
    let s = resolve_top(&cast(&sc.build(), P0, card, vec![], Payment::from_pool()));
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

fn plus_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn with_libraries(sc: Scenario) -> Scenario {
    sc.library(P0, &[PLAINS; 6]).library(P1, &[PLAINS; 6])
}

/// Archon of the Triumvirate: flying; attacking detains up to two target
/// nonland permanents your opponents control.
#[test]
fn archon_of_the_triumvirate_detains_two_permanents() {
    let s = with_libraries(
        Scenario::new()
            .battlefield(P0, &[ARCHON_OF_THE_TRIUMVIRATE, GRIZZLY_BEARS])
            .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT, SOL_RING, FOREST])
            .step(Step::DeclareAttackers),
    )
    .build();
    let archon = s
        .find_on_battlefield(P0, &ARCHON_OF_THE_TRIUMVIRATE)
        .unwrap();
    assert!(s.has_keyword(archon, Keyword::Flying));
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = attack(&s, P0, &[archon], P1);
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    for illegal in [forest, mine] {
        assert!(
            apply(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![Target::Object(illegal)]
                },
                &ApplyFlags::NONE
            )
            .is_err(),
            "nonland permanents your opponents control only"
        );
    }
    let s = target_trigger(&s, vec![Target::Object(bears), Target::Object(giant)]);
    assert!(cant_attack_next_turn(&s, bears));
    assert!(cant_attack_next_turn(&s, giant));
}

/// Lyev Skyknight: flying; detains a nonland permanent an opponent controls.
#[test]
fn lyev_skyknight_detains_a_permanent() {
    let s = with_libraries(
        Scenario::new()
            .hand(P0, &[LYEV_SKYKNIGHT])
            .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT, FOREST])
            .mana(P0, ManaType::White, 1)
            .mana(P0, ManaType::Blue, 1)
            .mana(P0, ManaType::Colorless, 1),
    )
    .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let s = resolve_top(&cast(&s, P0, &LYEV_SKYKNIGHT, vec![], Payment::from_pool()));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(forest)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "not a land"
    );
    let s = target_trigger(&s, vec![Target::Object(bears)]);
    let knight = s.find_on_battlefield(P0, &LYEV_SKYKNIGHT).unwrap();
    assert!(s.has_keyword(knight, Keyword::Flying));
    assert!(cant_attack_next_turn(&s, bears));
    assert!(!cant_attack_next_turn(&s, giant));
}

/// New Prahv Guildmage: {W}{U}: target creature gains flying; {3}{W}{U}:
/// detain target nonland permanent an opponent controls.
#[test]
fn new_prahv_guildmage_grants_flying_and_detains() {
    let s = with_libraries(
        Scenario::new()
            .battlefield(P0, &[NEW_PRAHV_GUILDMAGE, GRIZZLY_BEARS])
            .battlefield(P1, &[HILL_GIANT])
            .mana(P0, ManaType::White, 2)
            .mana(P0, ManaType::Blue, 2)
            .mana(P0, ManaType::Colorless, 3),
    )
    .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = use_ability(
        &s,
        &NEW_PRAHV_GUILDMAGE,
        "gains flying",
        vec![Target::Object(bears)],
    );
    assert!(s.has_keyword(bears, Keyword::Flying));
    let s = use_ability(
        &s,
        &NEW_PRAHV_GUILDMAGE,
        "Detain",
        vec![Target::Object(giant)],
    );
    assert!(cant_attack_next_turn(&s, giant));
}

/// The unleash creatures: with the counter they're bigger and can't block;
/// without it they're the printed size.
#[test]
fn carnival_hellsteed_unleashed_and_not() {
    let mana = [
        (ManaType::Black, 1),
        (ManaType::Red, 1),
        (ManaType::Colorless, 4),
    ];
    let (s, id) = unleash_cast(&CARNIVAL_HELLSTEED, &mana, true);
    assert_eq!(pt(&s, id), (Some(6), Some(5)));
    assert!(s.has_keyword(id, Keyword::FirstStrike) && s.has_keyword(id, Keyword::Haste));
    assert_eq!(plus_counters(&s, id), 1);
    let (s, id) = unleash_cast(&CARNIVAL_HELLSTEED, &mana, false);
    assert_eq!(pt(&s, id), (Some(5), Some(4)));
    assert_eq!(plus_counters(&s, id), 0);
}

#[test]
fn spawn_of_rix_maadi_unleashed_and_not() {
    let mana = [
        (ManaType::Black, 1),
        (ManaType::Red, 1),
        (ManaType::Colorless, 3),
    ];
    let (s, id) = unleash_cast(&SPAWN_OF_RIX_MAADI, &mana, true);
    assert_eq!(pt(&s, id), (Some(6), Some(4)));
    let (s, id) = unleash_cast(&SPAWN_OF_RIX_MAADI, &mana, false);
    assert_eq!(pt(&s, id), (Some(5), Some(3)));
}

#[test]
fn rakdos_cackler_unleashed_and_not() {
    let (s, id) = unleash_cast(&RAKDOS_CACKLER, &[(ManaType::Red, 1)], true);
    assert_eq!(pt(&s, id), (Some(2), Some(2)));
    let (s, id) = unleash_cast(&RAKDOS_CACKLER, &[(ManaType::Black, 1)], false);
    assert_eq!(pt(&s, id), (Some(1), Some(1)));
}

/// A creature with a +1/+1 counter can't block (702.98a), however the
/// counter got there; without one it can.
#[test]
fn unleashed_creature_cant_block() {
    let blocks = |counter: bool| {
        let mut sc = Scenario::new()
            .battlefield(P0, &[RAKDOS_CACKLER])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .active_player(P1)
            .step(Step::DeclareAttackers);
        if counter {
            sc = sc.counters(P0, &RAKDOS_CACKLER, CounterKind::PlusOnePlusOne, 1);
        }
        let s = sc.build();
        let cackler = s.find_on_battlefield(P0, &RAKDOS_CACKLER).unwrap();
        let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
        let s = attack(&s, P1, &[bears], P0);
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
        });
        apply(
            &s,
            GameAction::declare_blockers(
                P0,
                vec![BlockDeclaration {
                    blocker: cackler,
                    attacker: bears,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
        .is_ok()
    };
    assert!(!blocks(true));
    assert!(blocks(false));
}

/// Hellhole Flailer: sacrifice it to deal damage equal to its power to a
/// player or planeswalker (as it last existed, with the counter).
#[test]
fn hellhole_flailer_sacrifices_to_deal_its_power() {
    let s = Scenario::new()
        .battlefield(P0, &[HELLHOLE_FLAILER])
        .battlefield(P1, &[GRIZZLY_BEARS, VRASKA_THE_UNSEEN])
        .counters(P0, &HELLHOLE_FLAILER, CounterKind::PlusOnePlusOne, 1)
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let flailer = s.find_on_battlefield(P0, &HELLHOLE_FLAILER).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let vraska = s.find_on_battlefield(P1, &VRASKA_THE_UNSEEN).unwrap();
    let i = ability_index(&s, flailer, "Sacrifice this creature");
    assert!(
        activate(
            &s,
            P0,
            flailer,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err(),
        "a creature isn't a player or planeswalker"
    );
    let at_player = settle(
        &activate(
            &s,
            P0,
            flailer,
            i,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(life(&at_player, P1), 16, "4 power with the counter");
    assert!(!on_bf(&at_player, P0, &HELLHOLE_FLAILER));
    let at_walker = settle(
        &activate(
            &s,
            P0,
            flailer,
            i,
            vec![Target::Object(vraska)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(
        at_walker
            .object(vraska)
            .unwrap()
            .counter(&CounterKind::Loyalty),
        1
    );
}

/// Coursers' Accord: a 3/3 Centaur, then populate copies a creature token.
#[test]
fn coursers_accord_makes_a_centaur_and_populates() {
    let s = Scenario::new()
        .hand(P0, &[COURSERS_ACCORD])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = cast_settled(&s, P0, &COURSERS_ACCORD, vec![]);
    let centaurs: Vec<_> = s
        .permanents_controlled_by(P0)
        .into_iter()
        .filter(|id| s.object(*id).unwrap().card.name == "Centaur Token")
        .collect();
    assert_eq!(centaurs.len(), 2);
    assert!(centaurs.iter().all(|c| pt(&s, *c) == (Some(3), Some(3))));
}

/// Populate with no creature token does nothing: Sundering Growth destroys
/// an artifact and then copies a token if there is one.
#[test]
fn sundering_growth_destroys_and_populates() {
    let base = Scenario::new()
        .hand(P0, &[SUNDERING_GROWTH])
        .battlefield(P1, &[SOL_RING, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2);
    let s = base.build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &SUNDERING_GROWTH,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err(),
        "an artifact or enchantment"
    );
    let s = cast_settled(&s, P0, &SUNDERING_GROWTH, vec![Target::Object(ring)]);
    assert!(!on_bf(&s, P1, &SOL_RING));
    assert_eq!(s.permanents_controlled_by(P0).len(), 0, "no token to copy");
    let s = Scenario::new()
        .hand(P0, &[SUNDERING_GROWTH])
        .battlefield(P1, &[SOL_RING])
        .permanent(
            P0,
            cards::token(&cards::token_ids::CENTAUR_3_3_GREEN).unwrap(),
        )
        .mana(P0, ManaType::Green, 2)
        .build();
    let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    let s = cast_settled(&s, P0, &SUNDERING_GROWTH, vec![Target::Object(ring)]);
    assert_eq!(s.permanents_controlled_by(P0).len(), 2);
}

/// Growing Ranks: populate at the beginning of your upkeep.
#[test]
fn growing_ranks_populates_each_upkeep() {
    let s = Scenario::new()
        .battlefield(P0, &[GROWING_RANKS])
        .permanent(
            P0,
            cards::token(&cards::token_ids::CENTAUR_3_3_GREEN).unwrap(),
        )
        .turn(3)
        .step(Step::Untap)
        .library(P0, &[PLAINS; 6])
        .library(P1, &[PLAINS; 6])
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::Upkeep && !s.stack.is_empty());
    let s = settle(&s);
    assert_eq!(
        s.permanents_controlled_by(P0).len(),
        3,
        "Ranks and two Centaurs"
    );
}

/// Trostani, Selesnya's Voice: gain life equal to another entering creature's
/// toughness, and "{1}{G}{W}, {T}: Populate".
#[test]
fn trostani_gains_life_and_populates() {
    let s = Scenario::new()
        .hand(P0, &[GRIZZLY_BEARS, CENTAUR_HEALER])
        .battlefield(P0, &[TROSTANI_SELESNYAS_VOICE])
        .permanent(
            P0,
            cards::token(&cards::token_ids::CENTAUR_3_3_GREEN).unwrap(),
        )
        .mana(P0, ManaType::Green, 3)
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = cast_settled(&s, P0, &GRIZZLY_BEARS, vec![]);
    assert_eq!(life(&s, P0), 22, "Bears have toughness 2");
    let s = use_ability(&s, &TROSTANI_SELESNYAS_VOICE, "Populate", vec![]);
    assert_eq!(life(&s, P0), 25, "the new 3/3 Centaur token entered");
    let centaurs = s
        .permanents_controlled_by(P0)
        .into_iter()
        .filter(|id| s.object(*id).unwrap().card.name == "Centaur Token")
        .count();
    assert_eq!(centaurs, 2);
}

/// Trostani gains no life for herself entering, only for another creature.
#[test]
fn trostani_ignores_herself() {
    let s = Scenario::new()
        .hand(P0, &[TROSTANI_SELESNYAS_VOICE])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::White, 2)
        .build();
    let s = cast_settled(&s, P0, &TROSTANI_SELESNYAS_VOICE, vec![]);
    assert_eq!(life(&s, P0), 20);
}

/// Vitu-Ghazi Guildmage: {4}{G}{W}: a Centaur; {2}{G}{W}: populate.
#[test]
fn vitu_ghazi_guildmage_makes_centaurs() {
    let s = Scenario::new()
        .battlefield(P0, &[VITU_GHAZI_GUILDMAGE])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let s = use_ability(&s, &VITU_GHAZI_GUILDMAGE, "Create a 3/3", vec![]);
    let s = use_ability(&s, &VITU_GHAZI_GUILDMAGE, "Populate", vec![]);
    let centaurs = s
        .permanents_controlled_by(P0)
        .into_iter()
        .filter(|id| s.object(*id).unwrap().card.name == "Centaur Token")
        .count();
    assert_eq!(centaurs, 2);
}

/// Wayfaring Temple: its P/T are the number of creatures you control, and
/// combat damage to a player populates.
#[test]
fn wayfaring_temple_counts_creatures_and_populates() {
    let s = Scenario::new()
        .battlefield(P0, &[WAYFARING_TEMPLE, GRIZZLY_BEARS])
        .permanent(
            P0,
            cards::token(&cards::token_ids::CENTAUR_3_3_GREEN).unwrap(),
        )
        .library(P0, &[PLAINS; 6])
        .library(P1, &[PLAINS; 6])
        .build();
    let temple = s.find_on_battlefield(P0, &WAYFARING_TEMPLE).unwrap();
    assert_eq!(pt(&s, temple), (Some(3), Some(3)));
    let s = settle(&hit_unblocked(&s, temple));
    let centaurs = s
        .permanents_controlled_by(P0)
        .into_iter()
        .filter(|id| s.object(*id).unwrap().card.name == "Centaur Token")
        .count();
    assert_eq!(centaurs, 2);
    assert_eq!(life(&s, P1), 17);
}

// ----- Creatures and permanents ---------------------------------------------------

fn named_count(s: &GameState, p: PlayerId, name: &str) -> usize {
    s.permanents_controlled_by(p)
        .into_iter()
        .filter(|id| s.object(*id).unwrap().card.name == name)
        .count()
}

/// Answers a pending optional ("you may") with yes and resolves the stack.
fn accept(s: &GameState) -> GameState {
    let s = &settle(s);
    assert!(
        matches!(
            s.pending,
            Some(Decision::EffectChoice {
                choice: EffectChoice::Optional { .. },
                ..
            })
        ),
        "expected a \"you may\", got {:?}",
        s.pending
    );
    settle(&option(s, P0, 1))
}

/// The vanilla and keyword bodies.
#[test]
fn multicolour_bodies() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                RAKDOS_RAGEMUTT,
                RAKDOS_SHRED_FREAK,
                RISEN_SANCTUARY,
                VASSAL_SOUL,
                GOLGARI_LONGLEGS,
                HYPERSONIC_DRAGON,
            ],
        )
        .build();
    let id = |c: &OracleId| s.find_on_battlefield(P0, c).unwrap();
    let mutt = id(&RAKDOS_RAGEMUTT);
    assert!(s.has_keyword(mutt, Keyword::Lifelink) && s.has_keyword(mutt, Keyword::Haste));
    assert_eq!(pt(&s, mutt), (Some(3), Some(3)));
    let freak = id(&RAKDOS_SHRED_FREAK);
    assert!(s.has_keyword(freak, Keyword::Haste));
    assert_eq!(pt(&s, freak), (Some(2), Some(1)));
    let sanctuary = id(&RISEN_SANCTUARY);
    assert!(s.has_keyword(sanctuary, Keyword::Vigilance));
    assert_eq!(pt(&s, sanctuary), (Some(8), Some(8)));
    let soul = id(&VASSAL_SOUL);
    assert!(s.has_keyword(soul, Keyword::Flying));
    assert_eq!(pt(&s, soul), (Some(2), Some(2)));
    assert_eq!(pt(&s, id(&GOLGARI_LONGLEGS)), (Some(5), Some(4)));
    let dragon = id(&HYPERSONIC_DRAGON);
    assert!(s.has_keyword(dragon, Keyword::Flying) && s.has_keyword(dragon, Keyword::Haste));
    assert_eq!(pt(&s, dragon), (Some(4), Some(4)));
}

/// The hybrid cards can be paid with either colour of each symbol.
#[test]
fn hybrid_costs_take_either_colour() {
    let s = Scenario::new()
        .hand(P0, &[RAKDOS_SHRED_FREAK, VASSAL_SOUL])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = cast_settled(&s, P0, &RAKDOS_SHRED_FREAK, vec![]);
    let s = cast_settled(&s, P0, &VASSAL_SOUL, vec![]);
    assert!(on_bf(&s, P0, &RAKDOS_SHRED_FREAK));
    assert!(on_bf(&s, P0, &VASSAL_SOUL));
}

/// Hypersonic Dragon: you may cast sorcery spells as though they had flash.
#[test]
fn hypersonic_dragon_gives_sorceries_flash() {
    let s = Scenario::new()
        .hand(P0, &[DREADBORE])
        .battlefield(P0, &[HYPERSONIC_DRAGON])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .active_player(P1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = act(&s, GameAction::pass(P1));
    let s = cast_settled(&s, P0, &DREADBORE, vec![Target::Object(bears)]);
    assert!(!on_bf(&s, P1, &GRIZZLY_BEARS));
    // Without the Dragon a sorcery can't be cast on the opponent's turn.
    let s = Scenario::new()
        .hand(P0, &[DREADBORE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .active_player(P1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = act(&s, GameAction::pass(P1));
    assert!(
        try_cast(
            &s,
            P0,
            &DREADBORE,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Corpsejack Menace: +1/+1 counters on your creatures are doubled, not on
/// the opponent's.
#[test]
fn corpsejack_menace_doubles_your_counters() {
    let s = Scenario::new()
        .hand(P0, &[COMMON_BOND])
        .battlefield(P0, &[CORPSEJACK_MENACE, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = cast_settled(
        &s,
        P0,
        &COMMON_BOND,
        vec![Target::Object(bears), Target::Object(giant)],
    );
    assert_eq!(
        pt(&s, bears),
        (Some(4), Some(4)),
        "two counters instead of one"
    );
    assert_eq!(pt(&s, giant), (Some(4), Some(4)), "theirs got only one");
}

/// Two Corpsejack Menaces quadruple the counters.
#[test]
fn two_corpsejack_menaces_multiply() {
    let s = Scenario::new()
        .hand(P0, &[COMMON_BOND])
        .battlefield(P0, &[CORPSEJACK_MENACE, CORPSEJACK_MENACE, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = cast_settled(
        &s,
        P0,
        &COMMON_BOND,
        vec![Target::Object(bears), Target::Object(bears)],
    );
    // Two targets, one counter each, times four: eight counters.
    assert_eq!(pt(&s, bears), (Some(10), Some(10)));
}

/// Cryptborn Horror: enters with a +1/+1 counter for each life your
/// opponents lost this turn; with none it dies as a 0/0.
#[test]
fn cryptborn_horror_counts_life_lost() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT, CRYPTBORN_HORROR])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = cast_settled(&s, P0, &LIGHTNING_BOLT, vec![Target::Player(P1)]);
    let s = cast_settled(&s, P0, &CRYPTBORN_HORROR, vec![]);
    let horror = s.find_on_battlefield(P0, &CRYPTBORN_HORROR).unwrap();
    assert!(s.has_keyword(horror, Keyword::Trample));
    assert_eq!(pt(&s, horror), (Some(3), Some(3)));
    let s = Scenario::new()
        .hand(P0, &[CRYPTBORN_HORROR])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = cast_settled(&s, P0, &CRYPTBORN_HORROR, vec![]);
    let s = act(&s, GameAction::pass(P0));
    assert!(!on_bf(&s, P0, &CRYPTBORN_HORROR), "0/0 dies");
    assert!(s.find_in_graveyard(P0, &CRYPTBORN_HORROR).is_some());
}

/// Cryptborn Horror counts only opponents' life loss, not yours.
#[test]
fn cryptborn_horror_ignores_your_own_life_loss() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT, CRYPTBORN_HORROR])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = cast_settled(&s, P0, &LIGHTNING_BOLT, vec![Target::Player(P0)]);
    let s = cast_settled(&s, P0, &CRYPTBORN_HORROR, vec![]);
    let s = act(&s, GameAction::pass(P0));
    assert!(!on_bf(&s, P0, &CRYPTBORN_HORROR));
}

/// Deathrite Shaman: exile a land card for one mana of any colour.
#[test]
fn deathrite_shaman_exiles_a_land_for_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[DEATHRITE_SHAMAN])
        .graveyard(P1, &[FOREST, LIGHTNING_BOLT, GRIZZLY_BEARS])
        .build();
    let forest = s.find_in_graveyard(P1, &FOREST).unwrap();
    let bolt = s.find_in_graveyard(P1, &LIGHTNING_BOLT).unwrap();
    let shaman = s.find_on_battlefield(P0, &DEATHRITE_SHAMAN).unwrap();
    let i = ability_index(&s, shaman, "Exile target land");
    assert!(
        activate(
            &s,
            P0,
            shaman,
            i,
            vec![Target::Object(bolt)],
            Payment::from_pool()
        )
        .is_err(),
        "only a land card"
    );
    let s = activate(
        &s,
        P0,
        shaman,
        i,
        vec![Target::Object(forest)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = settle(&s);
    let s = if s.pending.is_some() {
        option(&s, P0, 0)
    } else {
        s
    };
    assert!(s.find_in_graveyard(P1, &FOREST).is_none());
    assert_eq!(s.player(P0).mana_pool.total(), 1);
}

/// Deathrite Shaman: exile an instant or sorcery card, each opponent loses
/// 2 life; exile a creature card, gain 2 life.
#[test]
fn deathrite_shaman_drains_and_gains() {
    let s = Scenario::new()
        .battlefield(P0, &[DEATHRITE_SHAMAN])
        .graveyard(P1, &[FOREST, LIGHTNING_BOLT, GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 1)
        .build();
    let forest = s.find_in_graveyard(P1, &FOREST).unwrap();
    let bolt = s.find_in_graveyard(P1, &LIGHTNING_BOLT).unwrap();
    let bears = s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap();
    let shaman = s.find_on_battlefield(P0, &DEATHRITE_SHAMAN).unwrap();
    let i = ability_index(&s, shaman, "instant or sorcery");
    for illegal in [forest, bears] {
        assert!(
            activate(
                &s,
                P0,
                shaman,
                i,
                vec![Target::Object(illegal)],
                Payment::from_pool()
            )
            .is_err()
        );
    }
    let drained = settle(
        &activate(
            &s,
            P0,
            shaman,
            i,
            vec![Target::Object(bolt)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(life(&drained, P1), 18);
    assert!(drained.find_in_graveyard(P1, &LIGHTNING_BOLT).is_none());
    let s = Scenario::new()
        .battlefield(P0, &[DEATHRITE_SHAMAN])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 1)
        .build();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = use_ability(
        &s,
        &DEATHRITE_SHAMAN,
        "creature card",
        vec![Target::Object(bears)],
    );
    assert_eq!(life(&s, P0), 22);
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_none());
}

/// Detention Sphere: exile the target and every permanent with its name;
/// they return when it leaves the battlefield.
#[test]
fn detention_sphere_exiles_all_permanents_with_the_name() {
    let s = Scenario::new()
        .hand(P0, &[DETENTION_SPHERE, DISENCHANT])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS, GRIZZLY_BEARS, FOREST, HILL_GIANT])
        .mana(P0, ManaType::White, 3)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let theirs = s.find_all_on_battlefield(P1, &GRIZZLY_BEARS)[0];
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DETENTION_SPHERE,
        vec![],
        Payment::from_pool(),
    ));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(forest)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "a land isn't a legal target"
    );
    let s = target_trigger(&s, vec![Target::Object(theirs)]);
    let s = accept(&s);
    assert_eq!(s.find_all_on_battlefield(P1, &GRIZZLY_BEARS).len(), 0);
    assert_eq!(s.find_all_on_battlefield(P0, &GRIZZLY_BEARS).len(), 0);
    assert!(on_bf(&s, P1, &FOREST));
    assert!(on_bf(&s, P1, &HILL_GIANT));
    let sphere = s.find_on_battlefield(P0, &DETENTION_SPHERE).unwrap();
    let s = cast_settled(&s, P0, &DISENCHANT, vec![Target::Object(sphere)]);
    assert_eq!(s.find_all_on_battlefield(P1, &GRIZZLY_BEARS).len(), 2);
    assert_eq!(
        s.find_all_on_battlefield(P0, &GRIZZLY_BEARS).len(),
        1,
        "each returns under its owner's control"
    );
}

/// Detention Sphere's "you may": declining exiles nothing; and it can't
/// target another permanent named Detention Sphere.
#[test]
fn detention_sphere_may_decline_and_skips_other_spheres() {
    let s = Scenario::new()
        .hand(P0, &[DETENTION_SPHERE])
        .battlefield(P1, &[GRIZZLY_BEARS, DETENTION_SPHERE])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let other = s.find_on_battlefield(P1, &DETENTION_SPHERE).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DETENTION_SPHERE,
        vec![],
        Payment::from_pool(),
    ));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(other)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "not named Detention Sphere"
    );
    let s = target_trigger(&s, vec![Target::Object(bears)]);
    let s = settle(&option(&s, P0, 0));
    assert!(on_bf(&s, P1, &GRIZZLY_BEARS));
}

/// Frostburn Weird: {U/R}: +1/-1 until end of turn.
#[test]
fn frostburn_weird_trades_toughness_for_power() {
    let s = Scenario::new()
        .battlefield(P0, &[FROSTBURN_WEIRD])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let weird = s.find_on_battlefield(P0, &FROSTBURN_WEIRD).unwrap();
    assert_eq!(pt(&s, weird), (Some(1), Some(4)));
    let s = use_ability(&s, &FROSTBURN_WEIRD, "+1/-1", vec![]);
    let s = use_ability(&s, &FROSTBURN_WEIRD, "+1/-1", vec![]);
    let s = use_ability(&s, &FROSTBURN_WEIRD, "+1/-1", vec![]);
    assert_eq!(pt(&s, weird), (Some(4), Some(1)));
}

/// Isperia, Supreme Judge: draw when a creature attacks you; not when you
/// attack.
#[test]
fn isperia_draws_when_you_are_attacked() {
    let s = Scenario::new()
        .battlefield(P0, &[ISPERIA_SUPREME_JUDGE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .unknown_library(P0, 3)
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .build();
    let isperia = s.find_on_battlefield(P0, &ISPERIA_SUPREME_JUDGE).unwrap();
    assert!(s.has_keyword(isperia, Keyword::Flying));
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let attacked = attack(&s, P1, &[bears], P0);
    let drew = accept(&attacked);
    assert_eq!(drew.player(P0).hand.len(), 1);
    let declined = settle(&option(&settle(&attacked), P0, 0));
    assert_eq!(declined.player(P0).hand.len(), 0);
    // Attacking with your own creature doesn't trigger it.
    let s = Scenario::new()
        .battlefield(P0, &[ISPERIA_SUPREME_JUDGE, GRIZZLY_BEARS])
        .unknown_library(P0, 3)
        .step(Step::DeclareAttackers)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = attack(&s, P0, &[bears], P1);
    assert!(s.stack.is_empty());
}

/// Isperia also triggers when a creature attacks a planeswalker you control.
#[test]
fn isperia_draws_when_a_planeswalker_is_attacked() {
    let s = Scenario::new()
        .battlefield(P0, &[ISPERIA_SUPREME_JUDGE, VRASKA_THE_UNSEEN])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .unknown_library(P0, 3)
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let vraska = s.find_on_battlefield(P0, &VRASKA_THE_UNSEEN).unwrap();
    let s = act(
        &s,
        GameAction::declare_attackers(
            P1,
            vec![AttackDeclaration {
                attacker: bears,
                target: AttackTarget::Planeswalker(vraska),
            }],
        )
        .build(),
    );
    let s = accept(&s);
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Izzet Staticaster: flash, haste; deals 1 damage to the target creature
/// and to each other creature with the same name.
#[test]
fn izzet_staticaster_hits_every_creature_with_the_name() {
    let s = Scenario::new()
        .battlefield(P0, &[IZZET_STATICASTER, JUDGES_FAMILIAR])
        .battlefield(P1, &[JUDGES_FAMILIAR, GRIZZLY_BEARS])
        .build();
    let caster = s.find_on_battlefield(P0, &IZZET_STATICASTER).unwrap();
    assert!(s.has_keyword(caster, Keyword::Flash) && s.has_keyword(caster, Keyword::Haste));
    assert_eq!(pt(&s, caster), (Some(0), Some(3)));
    let theirs = s.find_on_battlefield(P1, &JUDGES_FAMILIAR).unwrap();
    let s = use_ability(
        &s,
        &IZZET_STATICASTER,
        "deals 1 damage",
        vec![Target::Object(theirs)],
    );
    assert!(!on_bf(&s, P1, &JUDGES_FAMILIAR));
    assert!(!on_bf(&s, P0, &JUDGES_FAMILIAR), "the same name, yours too");
    assert!(on_bf(&s, P1, &GRIZZLY_BEARS));
}

/// Jarad, Golgari Lich Lord: +1/+1 per creature card in your graveyard,
/// and the sacrifice drain.
#[test]
fn jarad_grows_and_drains() {
    let s = Scenario::new()
        .battlefield(P0, &[JARAD_GOLGARI_LICH_LORD, GRIZZLY_BEARS])
        .graveyard(P0, &[HILL_GIANT, SERRA_ANGEL, LIGHTNING_BOLT])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let jarad = s.find_on_battlefield(P0, &JARAD_GOLGARI_LICH_LORD).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(pt(&s, jarad), (Some(4), Some(4)), "two creature cards");
    let i = ability_index(&s, jarad, "Each opponent loses life");
    let paid = Payment {
        additional: vec![AdditionalCost::Sacrifice(bears)],
        ..Payment::from_pool()
    };
    assert!(
        activate(
            &s,
            P0,
            jarad,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(jarad)],
                ..Payment::from_pool()
            }
        )
        .is_err(),
        "another creature"
    );
    let s = settle(&activate(&s, P0, jarad, i, vec![], paid).unwrap());
    assert_eq!(life(&s, P1), 18, "the sacrificed Bears had power 2");
    assert_eq!(
        pt(&s, jarad),
        (Some(5), Some(5)),
        "the Bears joined the graveyard"
    );
}

/// Jarad returns from the graveyard to your hand by sacrificing a Swamp and
/// a Forest (two other lands won't do).
#[test]
fn jarad_returns_from_the_graveyard() {
    let s = Scenario::new()
        .graveyard(P0, &[JARAD_GOLGARI_LICH_LORD])
        .battlefield(P0, &[SWAMP, FOREST, FOREST])
        .build();
    let jarad = s.find_in_graveyard(P0, &JARAD_GOLGARI_LICH_LORD).unwrap();
    let swamp = s.find_on_battlefield(P0, &SWAMP).unwrap();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let i = ability_index(&s, jarad, "Return this card");
    let asked = &queries::abilities(&s, jarad, None)[i].costs[0];
    assert_eq!(asked.prompt, "Sacrifice a Swamp and a Forest");
    assert_eq!(asked.not_beside[&forests[0]], [forests[1]]);
    let sac = |ids: Vec<ObjectId>| Payment {
        additional: ids.into_iter().map(AdditionalCost::Sacrifice).collect(),
        ..Payment::from_pool()
    };
    assert!(
        activate(&s, P0, jarad, i, vec![], sac(vec![forests[0], forests[1]])).is_err(),
        "a Swamp and a Forest"
    );
    let s = settle(&activate(&s, P0, jarad, i, vec![], sac(vec![swamp, forests[0]])).unwrap());
    assert!(s.find_in_hand(P0, &JARAD_GOLGARI_LICH_LORD).is_some());
    assert_eq!(s.permanents_controlled_by(P0).len(), 1);
}

/// Judge's Familiar: flying; sacrifice it to counter an instant or sorcery
/// unless its controller pays {1}.
#[test]
fn judges_familiar_counters_unless_they_pay() {
    let setup = |p1_mana: u32| {
        Scenario::new()
            .battlefield(P0, &[JUDGES_FAMILIAR])
            .hand(P1, &[LIGHTNING_BOLT])
            .active_player(P1)
            .mana(P1, ManaType::Red, 1)
            .mana(P1, ManaType::Colorless, p1_mana)
            .build()
    };
    let s = setup(1);
    let familiar = s.find_on_battlefield(P0, &JUDGES_FAMILIAR).unwrap();
    assert!(s.has_keyword(familiar, Keyword::Flying));
    let s = p1_casts_and_passes(&s, &LIGHTNING_BOLT, vec![Target::Player(P0)]);
    let bolt = spell_at(&s, 0);
    let i = ability_index(&s, familiar, "Counter target");
    let activated = activate(
        &s,
        P0,
        familiar,
        i,
        vec![Target::Object(bolt)],
        Payment::from_pool(),
    )
    .unwrap();
    assert!(
        !on_bf(&activated, P0, &JUDGES_FAMILIAR),
        "sacrificed as a cost"
    );
    let resolved = resolve_top(&activated);
    let paid = settle(&pay(&resolved, P1, Some(Payment::from_pool())));
    assert_eq!(life(&paid, P0), 17, "they paid {{1}}; the Bolt resolved");
    let declined = settle(&pay(&resolved, P1, None));
    assert_eq!(life(&declined, P0), 20);
    // Can't target a creature spell.
    let s = Scenario::new()
        .battlefield(P0, &[JUDGES_FAMILIAR])
        .hand(P1, &[GRIZZLY_BEARS])
        .active_player(P1)
        .mana(P1, ManaType::Green, 1)
        .mana(P1, ManaType::Colorless, 1)
        .build();
    let familiar = s.find_on_battlefield(P0, &JUDGES_FAMILIAR).unwrap();
    let s = p1_casts_and_passes(&s, &GRIZZLY_BEARS, vec![]);
    let spell = spell_at(&s, 0);
    let i = ability_index(&s, familiar, "Counter target");
    assert!(
        activate(
            &s,
            P0,
            familiar,
            i,
            vec![Target::Object(spell)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Korozda Guildmage: {1}{B}{G}: +1/+1 and intimidate.
#[test]
fn korozda_guildmage_pumps_and_grants_intimidate() {
    let s = Scenario::new()
        .battlefield(P0, &[KOROZDA_GUILDMAGE, GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = use_ability(
        &s,
        &KOROZDA_GUILDMAGE,
        "gains intimidate",
        vec![Target::Object(bears)],
    );
    assert_eq!(pt(&s, bears), (Some(3), Some(3)));
    assert!(s.has_keyword(bears, Keyword::Intimidate));
}

/// Korozda Guildmage: sacrifice a nontoken creature for X Saprolings, X its
/// toughness.
#[test]
fn korozda_guildmage_sacrifices_for_saprolings() {
    let s = Scenario::new()
        .battlefield(P0, &[KOROZDA_GUILDMAGE, HILL_GIANT])
        .permanent(
            P0,
            cards::token(&cards::token_ids::CENTAUR_3_3_GREEN).unwrap(),
        )
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let centaur = s.find_on_battlefield_named(P0, "Centaur Token").unwrap();
    let guildmage = s.find_on_battlefield(P0, &KOROZDA_GUILDMAGE).unwrap();
    let i = ability_index(&s, guildmage, "Create X");
    let paid = |c: ObjectId| Payment {
        additional: vec![AdditionalCost::Sacrifice(c)],
        ..Payment::from_pool()
    };
    assert!(
        activate(&s, P0, guildmage, i, vec![], paid(centaur)).is_err(),
        "a token isn't allowed"
    );
    let s = settle(&activate(&s, P0, guildmage, i, vec![], paid(giant)).unwrap());
    assert_eq!(named_count(&s, P0, "Saproling Token"), 3);
}

/// Lotleth Troll: trample; discard a creature card for a +1/+1 counter;
/// {B}: regenerate.
#[test]
fn lotleth_troll_discards_creatures_and_regenerates() {
    let s = Scenario::new()
        .hand(P0, &[GRIZZLY_BEARS, FOREST, LIGHTNING_BOLT])
        .battlefield(P0, &[LOTLETH_TROLL])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let troll = s.find_on_battlefield(P0, &LOTLETH_TROLL).unwrap();
    assert!(s.has_keyword(troll, Keyword::Trample));
    let i = ability_index(&s, troll, "Discard a creature card");
    let discard_of = |c: ObjectId| Payment {
        additional: vec![AdditionalCost::Discard(c)],
        ..Payment::from_pool()
    };
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    assert!(
        activate(&s, P0, troll, i, vec![], discard_of(forest)).is_err(),
        "a creature card"
    );
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let s = settle(&activate(&s, P0, troll, i, vec![], discard_of(bears)).unwrap());
    assert_eq!(pt(&s, troll), (Some(3), Some(2)));
    let s = use_ability(&s, &LOTLETH_TROLL, "Regenerate", vec![]);
    let s = cast_settled(&s, P0, &LIGHTNING_BOLT, vec![Target::Object(troll)]);
    assert!(on_bf(&s, P0, &LOTLETH_TROLL), "regenerated from 3 damage");
}

/// Loxodon Smiter: can't be countered; an opponent's discard puts it onto
/// the battlefield instead, but your own discard doesn't.
#[test]
fn loxodon_smiter_is_put_onto_the_battlefield_when_an_opponent_discards_it() {
    let s = Scenario::new()
        .hand(P0, &[LOXODON_SMITER])
        .hand(P1, &[DISTRESS])
        .active_player(P1)
        .mana(P1, ManaType::Black, 2)
        .build();
    let s = cast(
        &s,
        P1,
        &DISTRESS,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let smiter = s.find_in_hand(P0, &LOXODON_SMITER).unwrap();
    let s = if s.pending.is_some() {
        choose(&s, P1, vec![smiter])
    } else {
        s
    };
    let s = settle(&s);
    assert!(on_bf(&s, P0, &LOXODON_SMITER));
    assert!(s.find_in_graveyard(P0, &LOXODON_SMITER).is_none());
    // Discarding it to your own Thoughtflare puts it in the graveyard.
    let s = Scenario::new()
        .hand(P0, &[LOXODON_SMITER, THOUGHTFLARE])
        .unknown_library(P0, 6)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = cast_settled(&s, P0, &THOUGHTFLARE, vec![]);
    let smiter = s.find_in_hand(P0, &LOXODON_SMITER).unwrap();
    let other = *s.player(P0).hand.iter().find(|c| **c != smiter).unwrap();
    let s = choose(&s, P0, vec![smiter, other]);
    assert!(s.find_in_graveyard(P0, &LOXODON_SMITER).is_some());
    assert!(!on_bf(&s, P0, &LOXODON_SMITER));
}

/// Mercurial Chemister: draw two; discard a card for damage equal to its
/// mana value.
#[test]
fn mercurial_chemister_draws_and_discards_for_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[MERCURIAL_CHEMISTER])
        .unknown_library(P0, 4)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let s = use_ability(&s, &MERCURIAL_CHEMISTER, "Draw two", vec![]);
    assert_eq!(s.player(P0).hand.len(), 2);
    let s = Scenario::new()
        .battlefield(P0, &[MERCURIAL_CHEMISTER])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[HILL_GIANT, FOREST])
        .mana(P0, ManaType::Red, 2)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let chemister = s.find_on_battlefield(P0, &MERCURIAL_CHEMISTER).unwrap();
    let i = ability_index(&s, chemister, "Discard a card");
    let giant = s.find_in_hand(P0, &HILL_GIANT).unwrap();
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let paid = |c: ObjectId| Payment {
        additional: vec![AdditionalCost::Discard(c)],
        ..Payment::from_pool()
    };
    let land = settle(
        &activate(
            &s,
            P0,
            chemister,
            i,
            vec![Target::Object(angel)],
            paid(forest),
        )
        .unwrap(),
    );
    assert!(on_bf(&land, P1, &SERRA_ANGEL), "a land has mana value 0");
    let s = settle(
        &activate(
            &s,
            P0,
            chemister,
            i,
            vec![Target::Object(angel)],
            paid(giant),
        )
        .unwrap(),
    );
    assert!(!on_bf(&s, P1, &SERRA_ANGEL), "4 damage kills the 4/4");
}

/// Nivix Guildmage: loot, and copy an instant or sorcery spell you control.
#[test]
fn nivix_guildmage_loots_and_copies_a_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[NIVIX_GUILDMAGE])
        .hand(P0, &[FOREST])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = use_ability(&s, &NIVIX_GUILDMAGE, "Draw a card", vec![]);
    let hand = s.player(P0).hand.clone();
    assert_eq!(hand.len(), 2);
    let s = choose(&s, P0, vec![hand[0]]);
    assert_eq!(s.player(P0).hand.len(), 1);
    let s = Scenario::new()
        .battlefield(P0, &[NIVIX_GUILDMAGE])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let guildmage = s.find_on_battlefield(P0, &NIVIX_GUILDMAGE).unwrap();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let bolt = spell_at(&s, 0);
    let i = ability_index(&s, guildmage, "Copy target");
    let s = activate(
        &s,
        P0,
        guildmage,
        i,
        vec![Target::Object(bolt)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = settle(&s);
    // "You may choose new targets": keep them.
    let s = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::NewTargets { current, .. },
            ..
        }) => settle(&choose_targets(&s, P0, current.clone())),
        _ => s,
    };
    assert_eq!(life(&s, P1), 14, "the Bolt and its copy");
}

/// Niv-Mizzet, Dracogenius: flying; {U}{R}: 1 damage to any target; draw
/// when it deals damage to a player.
#[test]
fn niv_mizzet_pings_and_draws() {
    let s = Scenario::new()
        .battlefield(P0, &[NIV_MIZZET_DRACOGENIUS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Red, 2)
        .build();
    let niv = s.find_on_battlefield(P0, &NIV_MIZZET_DRACOGENIUS).unwrap();
    assert!(s.has_keyword(niv, Keyword::Flying));
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    // Damage to a creature doesn't draw.
    let s = use_ability(
        &s,
        &NIV_MIZZET_DRACOGENIUS,
        "1 damage to any target",
        vec![Target::Object(bears)],
    );
    assert!(s.pending.is_none());
    assert_eq!(s.player(P0).hand.len(), 0);
    // Damage to a player may draw a card.
    let s = use_ability(
        &s,
        &NIV_MIZZET_DRACOGENIUS,
        "1 damage to any target",
        vec![Target::Player(P1)],
    );
    let s = accept(&s);
    assert_eq!(life(&s, P1), 19);
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Rakdos Ringleader: first strike; combat damage to a player makes them
/// discard a card at random; {B}: regenerate.
#[test]
fn rakdos_ringleader_discards_at_random_and_regenerates() {
    let s = Scenario::new()
        .battlefield(P0, &[RAKDOS_RINGLEADER])
        .hand(P1, &[ISLAND, FOREST])
        .library(P0, &[PLAINS; 6])
        .library(P1, &[PLAINS; 6])
        .mana(P0, ManaType::Black, 1)
        .build();
    let leader = s.find_on_battlefield(P0, &RAKDOS_RINGLEADER).unwrap();
    assert!(s.has_keyword(leader, Keyword::FirstStrike));
    let hit = settle(&hit_unblocked(&s, leader));
    assert_eq!(life(&hit, P1), 17);
    assert_eq!(hit.player(P1).hand.len(), 1);
    assert_eq!(hit.player(P1).graveyard.len(), 1);
    let s = use_ability(&s, &RAKDOS_RINGLEADER, "Regenerate", vec![]);
    assert!(on_bf(&s, P0, &RAKDOS_RINGLEADER));
}

/// Rakdos, Lord of Riots: can't be cast unless an opponent lost life this
/// turn.
#[test]
fn rakdos_lord_of_riots_needs_an_opponent_to_have_lost_life() {
    let s = Scenario::new()
        .hand(P0, &[RAKDOS_LORD_OF_RIOTS, LIGHTNING_BOLT])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Red, 3)
        .build();
    assert!(
        try_cast(&s, P0, &RAKDOS_LORD_OF_RIOTS, vec![], Payment::from_pool()).is_err(),
        "no opponent lost life yet"
    );
    let s = cast_settled(&s, P0, &LIGHTNING_BOLT, vec![Target::Player(P1)]);
    let s = cast_settled(&s, P0, &RAKDOS_LORD_OF_RIOTS, vec![]);
    let lord = s.find_on_battlefield(P0, &RAKDOS_LORD_OF_RIOTS).unwrap();
    assert!(s.has_keyword(lord, Keyword::Flying) && s.has_keyword(lord, Keyword::Trample));
    assert_eq!(pt(&s, lord), (Some(6), Some(6)));
}

/// Rakdos's own life-loss clause doesn't count your own life loss.
#[test]
fn rakdos_lord_of_riots_ignores_your_life_loss() {
    let s = Scenario::new()
        .hand(P0, &[RAKDOS_LORD_OF_RIOTS, LIGHTNING_BOLT])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = cast_settled(&s, P0, &LIGHTNING_BOLT, vec![Target::Player(P0)]);
    assert!(try_cast(&s, P0, &RAKDOS_LORD_OF_RIOTS, vec![], Payment::from_pool()).is_err());
}

/// Rakdos, Lord of Riots: creature spells you cast cost {1} less for each
/// life your opponents lost this turn (generic mana only).
#[test]
fn rakdos_lord_of_riots_reduces_creature_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[RAKDOS_LORD_OF_RIOTS])
        .hand(P0, &[LIGHTNING_BOLT, GRIZZLY_BEARS, HILL_GIANT])
        .mana(P0, ManaType::Red, 3)
        .mana(P0, ManaType::Green, 1)
        .build();
    let s = cast_settled(&s, P0, &LIGHTNING_BOLT, vec![Target::Player(P1)]);
    // Bears {1}{G}: only {G} with 3 life lost.
    let s = cast_settled(&s, P0, &GRIZZLY_BEARS, vec![]);
    assert!(on_bf(&s, P0, &GRIZZLY_BEARS));
    // Hill Giant {3}{R} costs {R} only.
    let s = cast_settled(&s, P0, &HILL_GIANT, vec![]);
    assert!(on_bf(&s, P0, &HILL_GIANT));
}

/// Righteous Authority: +1/+1 for each card in the enchanted creature's
/// controller's hand, and that player draws an additional card in their
/// draw step.
#[test]
fn righteous_authority_scales_with_hand_and_draws() {
    let s = Scenario::new()
        .attached(P0, &RIGHTEOUS_AUTHORITY, P1, &GRIZZLY_BEARS)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P1, &[ISLAND, FOREST, ISLAND])
        .turn(2)
        .active_player(P1)
        .step(Step::Untap)
        .library(P0, &[PLAINS; 6])
        .library(P1, &[PLAINS; 6])
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert_eq!(pt(&s, bears), (Some(5), Some(5)), "three cards in hand");
    let s = advance_until(&s, |s| s.turn.step == Step::Draw && !s.stack.is_empty());
    let s = settle(&s);
    assert_eq!(
        s.player(P1).hand.len(),
        5,
        "three, the turn's draw and one more"
    );
}

/// Righteous Authority: it's an Aura that enchants a creature, from the
/// hand (cast on your own creature counts your hand).
#[test]
fn righteous_authority_enchants_your_own_creature() {
    let s = Scenario::new()
        .hand(P0, &[RIGHTEOUS_AUTHORITY, ISLAND, FOREST])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = cast_settled(&s, P0, &RIGHTEOUS_AUTHORITY, vec![Target::Object(bears)]);
    assert_eq!(pt(&s, bears), (Some(4), Some(4)), "two cards in hand");
}

/// Skymark Roc: when it attacks, you may return target creature defending
/// player controls with toughness 2 or less to its owner's hand.
#[test]
fn skymark_roc_bounces_a_small_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[SKYMARK_ROC])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .step(Step::DeclareAttackers)
        .build();
    let roc = s.find_on_battlefield(P0, &SKYMARK_ROC).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = attack(&s, P0, &[roc], P1);
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(giant)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "toughness 3 is too big"
    );
    let s = target_trigger(&s, vec![Target::Object(bears)]);
    let declined = settle(&option(&s, P0, 0));
    assert!(on_bf(&declined, P1, &GRIZZLY_BEARS));
    let s = accept(&s);
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
}

/// Trestle Troll: defender, reach, regenerate.
#[test]
fn trestle_troll_regenerates() {
    let s = Scenario::new()
        .battlefield(P0, &[TRESTLE_TROLL])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let troll = s.find_on_battlefield(P0, &TRESTLE_TROLL).unwrap();
    assert!(s.has_keyword(troll, Keyword::Defender) && s.has_keyword(troll, Keyword::Reach));
    assert_eq!(pt(&s, troll), (Some(1), Some(4)));
    let s = use_ability(&s, &TRESTLE_TROLL, "Regenerate", vec![]);
    let s = cast_settled(&s, P0, &LIGHTNING_BOLT, vec![Target::Object(troll)]);
    assert!(on_bf(&s, P0, &TRESTLE_TROLL));
}

/// Vraska the Unseen: -3 destroys a nonland permanent.
#[test]
fn vraska_destroys_a_nonland_permanent() {
    let s = Scenario::new()
        .battlefield(P0, &[VRASKA_THE_UNSEEN])
        .battlefield(P1, &[HILL_GIANT, FOREST])
        .build();
    let vraska = s.find_on_battlefield(P0, &VRASKA_THE_UNSEEN).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    assert_eq!(s.object(vraska).unwrap().counter(&CounterKind::Loyalty), 5);
    let i = ability_index(&s, vraska, "Destroy target nonland");
    assert!(
        activate(
            &s,
            P0,
            vraska,
            i,
            vec![Target::Object(forest)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = settle(
        &activate(
            &s,
            P0,
            vraska,
            i,
            vec![Target::Object(giant)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(!on_bf(&s, P1, &HILL_GIANT));
    assert_eq!(s.object(vraska).unwrap().counter(&CounterKind::Loyalty), 2);
}

/// Vraska the Unseen: +1, until your next turn a creature that deals
/// combat damage to her is destroyed.
#[test]
fn vraska_destroys_creatures_that_damage_her() {
    let s = Scenario::new()
        .battlefield(P0, &[VRASKA_THE_UNSEEN])
        .battlefield(P1, &[HILL_GIANT])
        .library(P0, &[PLAINS; 6])
        .library(P1, &[PLAINS; 6])
        .build();
    let vraska = s.find_on_battlefield(P0, &VRASKA_THE_UNSEEN).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let i = ability_index(&s, vraska, "Until your next turn");
    let s = settle(&activate(&s, P0, vraska, i, vec![], Payment::from_pool()).unwrap());
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = act(
        &s,
        GameAction::declare_attackers(
            P1,
            vec![AttackDeclaration {
                attacker: giant,
                target: AttackTarget::Planeswalker(vraska),
            }],
        )
        .build(),
    );
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    });
    let s = settle(&s);
    assert!(!on_bf(&s, P1, &HILL_GIANT), "destroyed by Vraska");
    assert_eq!(s.object(vraska).unwrap().counter(&CounterKind::Loyalty), 3);
}

/// Vraska the Unseen: -7 creates three Assassin tokens that make a player
/// lose when they deal combat damage to them.
#[test]
fn vraska_creates_assassins() {
    let s = Scenario::new()
        .battlefield(P0, &[VRASKA_THE_UNSEEN])
        .counters(P0, &VRASKA_THE_UNSEEN, CounterKind::Loyalty, 2)
        .build();
    let vraska = s.find_on_battlefield(P0, &VRASKA_THE_UNSEEN).unwrap();
    let i = ability_index(&s, vraska, "Create three");
    let s = settle(&activate(&s, P0, vraska, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(named_count(&s, P0, "Assassin Token"), 3);
    assert!(!on_bf(&s, P0, &VRASKA_THE_UNSEEN), "no loyalty left");
}

/// Blistercoil Weird: whenever you cast an instant or sorcery, +1/+1 until
/// end of turn and untap it.
#[test]
fn blistercoil_weird_grows_and_untaps() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[BLISTERCOIL_WEIRD])
        .hand(P0, &[LIGHTNING_BOLT, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 2)
        .build();
    let weird = s.find_on_battlefield(P0, &BLISTERCOIL_WEIRD).unwrap();
    let s = cast_settled(&s, P0, &GRIZZLY_BEARS, vec![]);
    assert_eq!(pt(&s, weird), (Some(1), Some(1)), "a creature spell");
    assert!(s.object(weird).unwrap().tapped);
    let s = cast_settled(&s, P0, &LIGHTNING_BOLT, vec![Target::Player(P1)]);
    assert_eq!(pt(&s, weird), (Some(2), Some(2)));
    assert!(!s.object(weird).unwrap().tapped);
}

/// Blistercoil Weird, Judge's Familiar and the other single hybrid cards are
/// cast with either colour.
#[test]
fn single_hybrid_cards_take_either_colour() {
    let s = Scenario::new()
        .hand(P0, &[BLISTERCOIL_WEIRD, FROSTBURN_WEIRD, JUDGES_FAMILIAR])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::White, 1)
        .build();
    let s = cast_settled(&s, P0, &BLISTERCOIL_WEIRD, vec![]);
    let s = cast_settled(&s, P0, &FROSTBURN_WEIRD, vec![]);
    let s = cast_settled(&s, P0, &JUDGES_FAMILIAR, vec![]);
    assert_eq!(s.permanents_controlled_by(P0).len(), 3);
}

/// Paid from the pool for the spell's overload cost (rule 702.96a).
fn overload_payment() -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Overload),
        ..Payment::from_pool()
    }
}

#[test]
fn counterflux_overloaded_counters_each_spell_you_dont_control() {
    let s = Scenario::new()
        .hand(P0, &[COUNTERFLUX])
        .hand(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 3)
        .mana(P0, ManaType::Red, 2)
        .mana(P1, ManaType::Green, 2)
        .active_player(P1)
        .build();
    let s = cast(&s, P1, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let s = act(&s, GameAction::pass(P1));
    let s = cast(&s, P0, &COUNTERFLUX, vec![], overload_payment());
    let s = resolve_top(&s);
    assert!(s.stack.is_empty());
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
}

#[test]
fn teleportal_makes_your_creature_unblockable() {
    let s = Scenario::new()
        .hand(P0, &[TELEPORTAL])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TELEPORTAL,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(bears), Some(3));
}

/// Teleportal, overloaded (its ruling): creatures you get later in the turn
/// get no +1/+0, but can't be blocked (611.2c).
#[test]
fn teleportal_overloaded_later_creatures_cant_be_blocked() {
    let s = Scenario::new()
        .hand(P0, &[TELEPORTAL, ORNITHOPTER])
        .battlefield(P0, &[SERRA_ANGEL])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = resolve_top(&cast(&s, P0, &TELEPORTAL, vec![], overload_payment()));
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    assert_eq!(s.power(angel), Some(5));
    let s = resolve_top(&cast(&s, P0, &ORNITHOPTER, vec![], Payment::from_pool()));
    let late = s.find_on_battlefield(P0, &ORNITHOPTER).unwrap();
    assert_eq!(s.power(late), Some(0));
    assert!(s.cant_be_blocked(angel) && s.cant_be_blocked(late));
}

#[test]
fn chemisters_trick_shrinks_each_creature_you_dont_control() {
    let s = Scenario::new()
        .hand(P0, &[CHEMISTERS_TRICK])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &CHEMISTERS_TRICK, vec![], overload_payment()));
    assert_eq!(
        s.power(s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap()),
        Some(2)
    );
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
fn carnival_hellsteed_has_first_strike_haste_and_unleashes() {
    let (s, me) = unleash_card(&CARNIVAL_HELLSTEED, true);
    assert!(s.has_keyword(me, Keyword::FirstStrike));
    assert!(s.has_keyword(me, Keyword::Haste));
    assert_eq!((s.power(me), s.toughness(me)), (Some(6), Some(5)));
}

#[test]
fn hellhole_flailer_sacrifices_for_damage_equal_to_its_power() {
    for counter in [false, true] {
        let (s, me) = unleash_card(&HELLHOLE_FLAILER, counter);
        let s = {
            // Four mana for the ability: the pool still has plenty.
            let i = ability_index(&s, me, "Sacrifice this creature");
            resolve_top(
                &activate(
                    &s,
                    P0,
                    me,
                    i,
                    vec![Target::Player(P1)],
                    Payment::from_pool(),
                )
                .unwrap(),
            )
        };
        assert_eq!(s.player(P1).life, if counter { 16 } else { 17 });
        assert!(s.find_in_graveyard(P0, &HELLHOLE_FLAILER).is_some());
    }
}

#[test]
fn spawn_of_rix_maadi_unleashes() {
    let (s, me) = unleash_card(&SPAWN_OF_RIX_MAADI, true);
    assert_eq!((s.power(me), s.toughness(me)), (Some(6), Some(4)));
    assert!(!unleashed_can_block(&s, me));
}

#[test]
fn rakdos_cackler_unleashes() {
    let (s, me) = unleash_card(&RAKDOS_CACKLER, true);
    assert_eq!((s.power(me), s.toughness(me)), (Some(2), Some(2)));
    assert!(!unleashed_can_block(&s, me));
    let (s, me) = unleash_card(&RAKDOS_CACKLER, false);
    assert!(unleashed_can_block(&s, me));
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
fn dreg_mangler_has_haste_and_scavenges_three_counters() {
    let (s, bears) =
        scavenge_onto_bears(&DREG_MANGLER, &[(ManaType::Black, 1), (ManaType::Green, 4)]);
    assert_eq!(scavenged_counters(&s, bears), 3);
    let me = Scenario::new().battlefield(P0, &[DREG_MANGLER]).build();
    let id = me.find_on_battlefield(P0, &DREG_MANGLER).unwrap();
    assert!(me.has_keyword(id, Keyword::Haste));
}

#[test]
fn sluiceway_scorpion_has_deathtouch_and_scavenges_two_counters() {
    let (s, bears) = scavenge_onto_bears(
        &SLUICEWAY_SCORPION,
        &[(ManaType::Black, 1), (ManaType::Green, 2)],
    );
    assert_eq!(scavenged_counters(&s, bears), 2);
    let me = Scenario::new()
        .battlefield(P0, &[SLUICEWAY_SCORPION])
        .build();
    let id = me.find_on_battlefield(P0, &SLUICEWAY_SCORPION).unwrap();
    assert!(me.has_keyword(id, Keyword::Deathtouch));
}

#[test]
fn slitherhead_scavenges_for_free() {
    let (s, bears) = scavenge_onto_bears(&SLITHERHEAD, &[]);
    assert_eq!(scavenged_counters(&s, bears), 1);
}

// ----- Populate (rule 701.36) -----

/// A 2/2 green Bear creature token.
fn bear_token() -> CardDefinition {
    CardDefinition::creature_token("Bear", &[Color::Green], &["Bear"], 2, 2)
}

/// The creature tokens `p` controls, by name.
fn tokens_named(s: &GameState, p: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == p && o.card.is_token && o.card.name == name)
        .count()
}

/// Answers a pending populate choice by picking the token named `name`.
fn populate_choice(s: &GameState, name: &str) -> GameState {
    if let Some(Decision::EffectChoice {
        player,
        choice: EffectChoice::ChooseObjects { candidates, .. },
        ..
    }) = &s.pending
    {
        let pick = candidates
            .iter()
            .copied()
            .find(|id| s.object(*id).is_some_and(|o| o.card.name == name))
            .expect("the token is a candidate");
        return choose(s, *player, vec![pick]);
    }
    s.clone()
}

#[test]
fn coursers_accord_makes_a_centaur_then_populates() {
    let s = Scenario::new()
        .hand(P0, &[COURSERS_ACCORD])
        .mana(P0, ManaType::Green, 5)
        .mana(P0, ManaType::White, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &COURSERS_ACCORD,
        vec![],
        Payment::from_pool(),
    ));
    let s = populate_choice(&s, "Centaur Token");
    assert_eq!(tokens_named(&s, P0, "Centaur Token"), 2);
}

#[test]
fn vitu_ghazi_guildmage_makes_centaurs_and_populates() {
    let s = Scenario::new()
        .battlefield(P0, &[VITU_GHAZI_GUILDMAGE])
        .permanent(P0, bear_token())
        .mana(P0, ManaType::Green, 6)
        .mana(P0, ManaType::White, 4)
        .build();
    let me = s.find_on_battlefield(P0, &VITU_GHAZI_GUILDMAGE).unwrap();
    let i = ability_index(&s, me, "Create a 3/3");
    let s = resolve_top(&activate(&s, P0, me, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(tokens_named(&s, P0, "Centaur Token"), 1);
    let i = ability_index(&s, me, "Populate");
    let s = resolve_top(&activate(&s, P0, me, i, vec![], Payment::from_pool()).unwrap());
    let s = populate_choice(&s, "Centaur Token");
    assert_eq!(tokens_named(&s, P0, "Centaur Token"), 2);
    assert_eq!(tokens_named(&s, P0, "Bear Token"), 1);
}

#[test]
fn wayfaring_temple_is_as_big_as_your_creatures_and_populates_on_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[WAYFARING_TEMPLE])
        .permanent(P0, bear_token())
        .build();
    let me = s.find_on_battlefield(P0, &WAYFARING_TEMPLE).unwrap();
    assert_eq!((s.power(me), s.toughness(me)), (Some(2), Some(2)));
    let s = hit_unblocked(&s, me);
    let s = resolve_top(&s);
    let s = populate_choice(&s, "Bear Token");
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(tokens_named(&s, P0, "Bear Token"), 2);
    assert_eq!((s.power(me), s.toughness(me)), (Some(3), Some(3)));
}

#[test]
fn growing_ranks_populates_at_your_upkeep() {
    let s = Scenario::new()
        .battlefield(P0, &[GROWING_RANKS])
        .permanent(P0, bear_token())
        .library(P0, &[FOREST; 8])
        .library(P1, &[FOREST; 8])
        .build();
    // Not at the opponent's upkeep.
    let theirs = advance_until(&s, |s| {
        s.turn.step == Step::Upkeep && s.turn.active_player == P1
    });
    assert!(theirs.stack.is_empty());
    let mine = advance_until(&s, |s| {
        s.turn.step == Step::Upkeep && s.turn.active_player == P0 && !s.stack.is_empty()
    });
    let s = resolve_top(&mine);
    assert_eq!(tokens_named(&s, P0, "Bear Token"), 2);
}

#[test]
fn sundering_growth_destroys_an_artifact_or_enchantment_then_populates() {
    let s = Scenario::new()
        .hand(P0, &[SUNDERING_GROWTH])
        .permanent(P0, bear_token())
        .battlefield(P1, &[SOL_RING, GLORIOUS_ANTHEM, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    let pacifism = s.find_on_battlefield(P1, &GLORIOUS_ANTHEM).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &SUNDERING_GROWTH,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    for target in [ring, pacifism] {
        let after = resolve_top(&cast(
            &s,
            P0,
            &SUNDERING_GROWTH,
            vec![Target::Object(target)],
            Payment::from_pool(),
        ));
        let after = populate_choice(&after, "Bear Token");
        assert!(after.object(target).is_none_or(|o| !o.is_on_battlefield()));
        assert_eq!(tokens_named(&after, P0, "Bear Token"), 2);
    }
}

/// Whether `who` (one of P1's creatures) is refused as an attacker on P1's
/// next turn.
fn cant_attack(s: &GameState, who: ObjectId) -> bool {
    let s = advance_until(s, |s| {
        s.turn.active_player == P1 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    apply(
        &s,
        GameAction::declare_attackers(
            P1,
            vec![AttackDeclaration {
                attacker: who,
                target: AttackTarget::Player(P0),
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    )
    .is_err()
}

#[test]
fn archon_of_the_triumvirate_detains_up_to_two_nonland_permanents_when_attacking() {
    let s = Scenario::new()
        .battlefield(P0, &[ARCHON_OF_THE_TRIUMVIRATE])
        .battlefield(P1, &[GRIZZLY_BEARS, SOL_RING, LLANOWAR_ELVES, FOREST])
        .library(P0, &[FOREST; 8])
        .library(P1, &[FOREST; 8])
        .build();
    let archon = s
        .find_on_battlefield(P0, &ARCHON_OF_THE_TRIUMVIRATE)
        .unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    let elves = s.find_on_battlefield(P1, &LLANOWAR_ELVES).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[archon], P1);
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    // A land can't be targeted.
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(forest)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = target_trigger(&s, vec![Target::Object(bears), Target::Object(ring)]);
    assert!(cant_attack(&s, bears));
    assert!(!cant_attack(&s, elves));
    let upkeep = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::Upkeep
    });
    assert!(activate(&upkeep, P1, ring, 0, vec![], Payment::from_pool()).is_err());
    assert!(activate(&upkeep, P1, elves, 0, vec![], Payment::from_pool()).is_ok());
}

#[test]
fn lyev_skyknight_detains_a_nonland_permanent() {
    let s = Scenario::new()
        .hand(P0, &[LYEV_SKYKNIGHT])
        .battlefield(P1, &[SOL_RING, LLANOWAR_ELVES, FOREST])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Blue, 1)
        .library(P0, &[FOREST; 8])
        .library(P1, &[FOREST; 8])
        .build();
    let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let elves = s.find_on_battlefield(P1, &LLANOWAR_ELVES).unwrap();
    let s = resolve_top(&cast(&s, P0, &LYEV_SKYKNIGHT, vec![], Payment::from_pool()));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(forest)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = target_trigger(&s, vec![Target::Object(ring)]);
    let upkeep = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::Upkeep
    });
    assert!(activate(&upkeep, P1, ring, 0, vec![], Payment::from_pool()).is_err());
    assert!(activate(&upkeep, P1, elves, 0, vec![], Payment::from_pool()).is_ok());
}

#[test]
fn rix_maadi_guildmage_shrinks_a_blocker_and_drains_who_lost_life() {
    // First ability: P0 attacks with Grizzly Bears, P1 blocks with
    // Llanowar Elves; the Guildmage shrinks the blocker.
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                RIX_MAADI_GUILDMAGE,
                GRIZZLY_BEARS,
                SWAMP,
                MOUNTAIN,
                SWAMP,
                MOUNTAIN,
            ],
        )
        .battlefield(P1, &[LLANOWAR_ELVES, SERRA_ANGEL])
        .build();
    let me = s.find_on_battlefield(P0, &RIX_MAADI_GUILDMAGE).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let elves = s.find_on_battlefield(P1, &LLANOWAR_ELVES).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bears], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P1, elves, bears);
    let mut s = s;
    // Tap a Swamp and a Mountain for the {B}{R}.
    let lands: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.controller == P0 && (o.card.name == "Swamp" || o.card.name == "Mountain"))
        .map(|o| o.id)
        .collect();
    for land in &lands[..2] {
        s = act(&s, GameAction::activate(P0, *land, 0).build());
    }
    let i = ability_index(&s, me, "blocking creature");
    // An unblocked creature isn't a blocking creature.
    assert!(
        activate(
            &s,
            P0,
            me,
            i,
            vec![Target::Object(angel)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            me,
            i,
            vec![Target::Object(elves)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(
        s.find_in_graveyard(P1, &LLANOWAR_ELVES).is_some(),
        "a 1/1 blocker shrinks to 0/0"
    );
}

#[test]
fn rix_maadi_guildmage_second_ability_needs_a_player_who_lost_life() {
    let s = Scenario::new()
        .battlefield(P0, &[RIX_MAADI_GUILDMAGE])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 2)
        .build();
    let me = s.find_on_battlefield(P0, &RIX_MAADI_GUILDMAGE).unwrap();
    let i = ability_index(&s, me, "who lost life");
    // Nobody has lost life yet.
    assert!(
        activate(
            &s,
            P0,
            me,
            i,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert!(
        activate(
            &s,
            P0,
            me,
            i,
            vec![Target::Player(P0)],
            Payment::from_pool()
        )
        .is_err(),
        "you haven't lost life"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            me,
            i,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 16);
}

/// Azor's Elocutors: a filibuster counter each upkeep, and the fifth wins
/// the game.
#[test]
fn azors_elocutors_wins_on_its_fifth_filibuster_counter() {
    let filibuster = || CounterKind::Named("filibuster".into());
    for (counters, wins) in [(3, false), (4, true)] {
        let s = Scenario::new()
            .turn(2)
            .active_player(P1)
            .step(Step::End)
            .unknown_library(P0, 8)
            .unknown_library(P1, 8)
            .battlefield(P0, &[AZORS_ELOCUTORS])
            .counters(P0, &AZORS_ELOCUTORS, filibuster(), counters)
            .build();
        let me = s.find_on_battlefield(P0, &AZORS_ELOCUTORS).unwrap();
        let s = advance_until(&s, |s| {
            s.turn.number == 3 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
        });
        let s = resolve_top(&s);
        assert_eq!(s.is_finished(), wins, "{counters} counters");
        assert_eq!(s.object(me).unwrap().counter(&filibuster()), counters + 1);
    }
}

/// Azor's Elocutors (ruling): if several sources deal damage to you at the
/// same time, the last ability triggers once for each of them.
#[test]
fn azors_elocutors_loses_a_counter_for_each_source_that_damages_you() {
    let filibuster = || CounterKind::Named("filibuster".into());
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[AZORS_ELOCUTORS])
        .counters(P0, &AZORS_ELOCUTORS, filibuster(), 4)
        .battlefield(P1, &[GRIZZLY_BEARS, BEAR_CUB])
        .build();
    let me = s.find_on_battlefield(P0, &AZORS_ELOCUTORS).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P1, &[bears, cub], P0);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && !s.stack.is_empty()
    });
    assert_eq!(s.stack.len(), 2);
    let s = settle(&s);
    assert_eq!(s.player(P0).life, 16);
    assert_eq!(s.object(me).unwrap().counter(&filibuster()), 2);
}

/// Rakdos Charm, first mode: exile target player's graveyard.
#[test]
fn rakdos_charm_exiles_a_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[RAKDOS_CHARM])
        .graveyard(P1, &[GRIZZLY_BEARS, LIGHTNING_BOLT])
        .graveyard(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = cast_mode_settled(&s, &RAKDOS_CHARM, vec![Target::Player(P1)], 0);
    assert!(s.player(P1).graveyard.is_empty());
    assert_eq!(s.player(P0).graveyard.len(), 2, "its own and the charm");
}

/// Rakdos Charm, second mode: destroy target artifact.
#[test]
fn rakdos_charm_destroys_an_artifact() {
    let s = Scenario::new()
        .hand(P0, &[RAKDOS_CHARM])
        .battlefield(P1, &[ORNITHOPTER])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let thopter = s.find_on_battlefield(P1, &ORNITHOPTER).unwrap();
    let s = cast_mode_settled(&s, &RAKDOS_CHARM, vec![Target::Object(thopter)], 1);
    assert!(s.find_in_graveyard(P1, &ORNITHOPTER).is_some());
}

/// Rakdos Charm, third mode (rulings): each creature deals 1 damage to its
/// controller, all at once; a creature an opponent controls damages them,
/// and the creatures aren't dealt any.
#[test]
fn rakdos_charm_makes_each_creature_damage_its_controller() {
    let s = Scenario::new()
        .hand(P0, &[RAKDOS_CHARM])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS, BEAR_CUB, HILL_GIANT])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = cast_mode_settled(&s, &RAKDOS_CHARM, vec![], 2);
    assert_eq!(life(&s, P0), 19);
    assert_eq!(life(&s, P1), 17);
    assert!(s.permanents().all(|o| o.damage == 0));
}

// ----- Nivmagus Elemental -----

fn nivmagus_with_bolt_cast() -> (GameState, ObjectId, ObjectId, ObjectId) {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[NIVMAGUS_ELEMENTAL])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .hand(P0, &[LIGHTNING_BOLT]),
        P0,
        "{R}",
    )
    .build();
    let niv = s.find_on_battlefield(P0, &NIVMAGUS_ELEMENTAL).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let bolt = match s.stack.last().unwrap().source {
        mtg_engine::stack::StackSource::Spell(id) => id,
        _ => panic!("Lightning Bolt on the stack"),
    };
    (s, niv, bears, bolt)
}

fn exiling(id: ObjectId) -> Payment {
    Payment {
        additional: vec![AdditionalCost::Exile(id)],
        ..Payment::default()
    }
}

// Exile an instant spell you control: two +1/+1 counters, and the spell
// never resolves (ruling: exiled from the stack; not countered).
#[test]
fn nivmagus_elemental_exiles_a_spell_for_two_counters() {
    let (s, niv, bears, bolt) = nivmagus_with_bolt_cast();
    let s = activate(&s, P0, niv, 0, vec![], exiling(bolt)).unwrap();
    assert_eq!(s.stack.len(), 1, "only the ability is left");
    assert_eq!(s.exile.len(), 1, "Lightning Bolt in exile");
    let s = resolve_stack(&s);
    assert_eq!(s.power(niv), Some(3));
    assert_eq!(s.toughness(niv), Some(4));
    assert!(s.object(bears).is_some(), "the Bolt never resolved");
    assert!(s.player(P0).graveyard.is_empty());
}

// Ruling: an instant or sorcery card in another zone isn't a spell.
#[test]
fn nivmagus_elemental_cant_exile_a_card_in_the_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[NIVMAGUS_ELEMENTAL])
        .graveyard(P0, &[LIGHTNING_BOLT])
        .build();
    let niv = s.find_on_battlefield(P0, &NIVMAGUS_ELEMENTAL).unwrap();
    let card = s.player(P0).graveyard[0];
    assert!(activate(&s, P0, niv, 0, vec![], exiling(card)).is_err());
}

// A creature spell isn't an instant or sorcery spell.
#[test]
fn nivmagus_elemental_cant_exile_a_creature_spell() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[NIVMAGUS_ELEMENTAL])
            .hand(P0, &[GRIZZLY_BEARS]),
        P0,
        "{1}{G}",
    )
    .build();
    let niv = s.find_on_battlefield(P0, &NIVMAGUS_ELEMENTAL).unwrap();
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let bears = match s.stack.last().unwrap().source {
        mtg_engine::stack::StackSource::Spell(id) => id,
        _ => panic!("a spell"),
    };
    assert!(activate(&s, P0, niv, 0, vec![], exiling(bears)).is_err());
}
