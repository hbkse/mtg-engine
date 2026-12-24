//! Guilds of Ravnica (GRN): multicolored, hybrid and split cards.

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

fn is_exiled(s: &GameState, name: &str) -> bool {
    s.exile
        .iter()
        .any(|id| s.object(*id).is_some_and(|o| o.card.name == name))
}

fn in_graveyard(s: &GameState, p: PlayerId, card: &OracleId) -> bool {
    s.find_in_graveyard(p, card).is_some()
}

fn counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn surveilling(s: &GameState, p: PlayerId) -> bool {
    matches!(
        &s.pending,
        Some(Decision::EffectChoice {
            player,
            choice: EffectChoice::Surveil { .. },
            ..
        }) if *player == p
    )
}

fn refused(s: &GameState, p: PlayerId, targets: Vec<Target>) -> bool {
    apply(
        s,
        GameAction::ChooseTargets { player: p, targets },
        &ApplyFlags::NONE,
    )
    .is_err()
}

/// Answers a pending trigger-target choice, if there is one.
fn target_object(s: &GameState, p: PlayerId, target: ObjectId) -> GameState {
    if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(s, p, vec![Target::Object(target)])
    } else {
        s.clone()
    }
}

/// A free instant: "Destroy target creature."
fn kill_spell() -> CardDefinition {
    CardDefinition::instant(OracleId::new("test-kill"), "Test Kill", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::Destroy(Objects::Target(0)),
    )
}

fn kill_card(s: &GameState, p: PlayerId) -> ObjectId {
    s.find_in_hand_named(p, "Test Kill").unwrap()
}

/// Casts a half of the split card in P0's hand from the pool.
fn half(
    s: &GameState,
    card: &OracleId,
    half: SplitHalf,
    targets: Vec<Target>,
    x: u32,
) -> Result<GameState, InvalidAction> {
    let id = s.find_in_hand(P0, card).unwrap();
    apply(
        s,
        GameAction::cast(P0, id)
            .half(half)
            .targets(targets)
            .x(x)
            .payment(Payment::from_pool())
            .build(),
        &ApplyFlags::NONE,
    )
}

/// Casts the jump-start card in P0's graveyard, discarding the Bears in hand.
fn jump(card: &OracleId, s: &GameState, targets: Vec<Target>) -> GameState {
    let id = s.find_in_graveyard(P0, card).unwrap();
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    assert!(cast_from(s, P0, id, targets.clone(), Payment::from_pool()).is_err());
    let pay = Payment {
        additional: vec![AdditionalCost::Discard(bears)],
        ..Payment::from_pool()
    };
    settle(&cast_from(s, P0, id, targets, pay).unwrap())
}

// ----- Artful Takedown ---------------------------------------------------------------------

fn takedown_position() -> GameState {
    Scenario::new()
        .hand(P0, &[ARTFUL_TAKEDOWN])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build()
}

fn takedown(
    s: &GameState,
    modes: Vec<usize>,
    targets: Vec<Target>,
) -> Result<GameState, InvalidAction> {
    let card = s.find_in_hand(P0, &ARTFUL_TAKEDOWN).unwrap();
    apply(
        s,
        GameAction::cast(P0, card)
            .modes(modes)
            .targets(targets)
            .payment(Payment::from_pool())
            .build(),
        &ApplyFlags::NONE,
    )
}

/// Artful Takedown: "Choose one or both — Tap target creature. Target creature gets -2/-4 until end
/// of turn."
#[test]
fn artful_takedown_taps_and_shrinks_with_both_modes() {
    let s = takedown_position();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = resolve_top(
        &takedown(
            &s,
            vec![0, 1],
            vec![Target::Object(bears), Target::Object(giant)],
        )
        .unwrap(),
    );
    assert!(s.object(bears).unwrap().tapped);
    assert!(
        s.find_on_battlefield(P1, &HILL_GIANT).is_none(),
        "3/3 gets -2/-4"
    );
}

#[test]
fn artful_takedown_modes_may_target_the_same_creature() {
    let s = takedown_position();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = resolve_top(
        &takedown(
            &s,
            vec![0, 1],
            vec![Target::Object(bears), Target::Object(bears)],
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
}

#[test]
fn artful_takedown_needs_a_mode_and_can_use_just_one() {
    let s = takedown_position();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    assert!(takedown(&s, vec![], vec![]).is_err());
    let tapped = resolve_top(&takedown(&s, vec![0], vec![Target::Object(bears)]).unwrap());
    assert!(tapped.object(bears).unwrap().tapped);
    assert_eq!(pt(&tapped, bears), (2, 2));
}

// ----- Assure // Assemble ------------------------------------------------------------------

/// Assure: "Put a +1/+1 counter on target creature. That creature gains indestructible until end
/// of turn." Assemble: "Create three 2/2 green and white Elf Knight creature tokens with
/// vigilance."
#[test]
fn assure_adds_a_counter_and_indestructible() {
    let s = Scenario::new()
        .hand(P0, &[ASSURE_ASSEMBLE])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::White, 1)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(
        &half(
            &s,
            &ASSURE_ASSEMBLE,
            SplitHalf::Left,
            vec![Target::Object(bears)],
            0,
        )
        .unwrap(),
    );
    assert_eq!(counters(&s, bears), 1);
    assert!(s.has_keyword(bears, Keyword::Indestructible));
}

#[test]
fn assemble_makes_three_elf_knights() {
    let s = Scenario::new()
        .hand(P0, &[ASSURE_ASSEMBLE])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = resolve_top(&half(&s, &ASSURE_ASSEMBLE, SplitHalf::Right, vec![], 0).unwrap());
    let knights = named(&s, P0, "Elf Knight Token");
    assert_eq!(knights.len(), 3);
    assert_eq!(pt(&s, knights[0]), (2, 2));
    assert!(s.has_keyword(knights[0], Keyword::Vigilance));
}

// ----- Attendant of Vraska -----------------------------------------------------------------

fn test_vraska() -> CardDefinition {
    CardDefinition::planeswalker(
        OracleId::new("test-vraska"),
        "Test Vraska",
        "{3}",
        "Vraska",
        5,
    )
}

/// Attendant of Vraska: "When this creature dies, if you control a Vraska planeswalker, you gain
/// life equal to this creature's power."
#[test]
fn attendant_of_vraska_gains_life_equal_to_its_power_with_a_vraska() {
    for (vraska, gained) in [(true, 4), (false, 0)] {
        let mut sc = Scenario::new()
            .battlefield(P0, &[ATTENDANT_OF_VRASKA])
            .counters(P0, &ATTENDANT_OF_VRASKA, CounterKind::PlusOnePlusOne, 1)
            .card_in_hand(P1, kill_spell())
            .active_player(P1);
        if vraska {
            sc = sc.permanent(P0, test_vraska());
        }
        let s = sc.build();
        let attendant = bf(&s, P0, &ATTENDANT_OF_VRASKA);
        let kill = kill_card(&s, P1);
        let s = cast_from(
            &s,
            P1,
            kill,
            vec![Target::Object(attendant)],
            Payment::from_pool(),
        )
        .unwrap();
        let s = settle(&s);
        assert!(in_graveyard(&s, P0, &ATTENDANT_OF_VRASKA));
        // Its power as it last existed: 3 plus the counter.
        assert_eq!(s.player(P0).life, 20 + gained, "vraska: {vraska}");
    }
}

// ----- Aurelia, Exemplar of Justice --------------------------------------------------------

fn aurelia_position(others: &[OracleId]) -> GameState {
    Scenario::new()
        .battlefield(P0, &[AURELIA_EXEMPLAR_OF_JUSTICE])
        .battlefield(P0, others)
        .build()
}

fn to_combat_trigger(s: &GameState) -> GameState {
    advance_until(s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
            || (s.turn.step == Step::BeginningOfCombat && !s.stack.is_empty())
    })
}

/// Aurelia: "At the beginning of combat on your turn, choose up to one target creature you
/// control. Until end of turn, that creature gets +2/+0, gains trample if it's red, and gains
/// vigilance if it's white."
#[test]
fn aurelia_gives_plus_two_and_trample_to_a_red_creature() {
    let s = aurelia_position(&[GOBLIN_BANNERET, GRIZZLY_BEARS, HUNTED_WITNESS]);
    let banneret = bf(&s, P0, &GOBLIN_BANNERET);
    let s = to_combat_trigger(&s);
    let s = choose_targets(&s, P0, vec![Target::Object(banneret)]);
    let s = settle(&s);
    assert_eq!(pt(&s, banneret), (3, 1));
    assert!(s.has_keyword(banneret, Keyword::Trample));
    assert!(!s.has_keyword(banneret, Keyword::Vigilance));
}

#[test]
fn aurelia_gives_vigilance_to_a_white_creature_and_both_to_a_red_white_one() {
    let s = aurelia_position(&[HUNTED_WITNESS, BOROS_CHALLENGER]);
    let witness = bf(&s, P0, &HUNTED_WITNESS);
    let challenger = bf(&s, P0, &BOROS_CHALLENGER);
    let on_witness = settle(&choose_targets(
        &to_combat_trigger(&s),
        P0,
        vec![Target::Object(witness)],
    ));
    assert!(on_witness.has_keyword(witness, Keyword::Vigilance));
    assert!(!on_witness.has_keyword(witness, Keyword::Trample));
    let on_both = settle(&choose_targets(
        &to_combat_trigger(&s),
        P0,
        vec![Target::Object(challenger)],
    ));
    assert!(on_both.has_keyword(challenger, Keyword::Trample));
    assert!(on_both.has_keyword(challenger, Keyword::Vigilance));
    // Plus two power once, though it is both colours.
    assert_eq!(pt(&on_both, challenger), (4, 3));
}

#[test]
fn aurelia_gives_only_plus_two_to_a_creature_of_neither_colour_and_may_choose_nothing() {
    let s = aurelia_position(&[GRIZZLY_BEARS]);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let on_bears = settle(&choose_targets(
        &to_combat_trigger(&s),
        P0,
        vec![Target::Object(bears)],
    ));
    assert_eq!(pt(&on_bears, bears), (4, 2));
    assert!(!on_bears.has_keyword(bears, Keyword::Trample));
    assert!(!on_bears.has_keyword(bears, Keyword::Vigilance));
    let none = settle(&choose_targets(&to_combat_trigger(&s), P0, vec![]));
    assert_eq!(pt(&none, bears), (2, 2));
}

// ----- Beacon Bolt -------------------------------------------------------------------------

/// Beacon Bolt: "deals damage to target creature equal to the total number of instant and sorcery
/// cards you own in exile and in your graveyard. Jump-start."
#[test]
fn beacon_bolt_counts_instants_and_sorceries_in_graveyard_and_exile() {
    let s = Scenario::new()
        .hand(P0, &[BEACON_BOLT])
        .graveyard(P0, &[SHOCK, PRECISION_BOLT, GRIZZLY_BEARS])
        .exile(P0, &[SHOCK])
        .exile(P1, &[SHOCK])
        .graveyard(P1, &[SHOCK])
        .battlefield(P1, &[GIANT_SPIDER])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let spider = bf(&s, P1, &GIANT_SPIDER);
    let s = resolve_top(&cast(
        &s,
        P0,
        &BEACON_BOLT,
        vec![Target::Object(spider)],
        Payment::from_pool(),
    ));
    // Only your own: two in the graveyard, one in exile (Beacon Bolt doesn't count itself).
    assert_eq!(s.object(spider).unwrap().damage, 3);
}

#[test]
fn beacon_bolt_jump_starts() {
    let s = Scenario::new()
        .graveyard(P0, &[BEACON_BOLT, SHOCK])
        .hand(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[GIANT_SPIDER])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let spider = bf(&s, P1, &GIANT_SPIDER);
    let s = jump(&BEACON_BOLT, &s, vec![Target::Object(spider)]);
    // Shock in the graveyard; the discarded Bears and the Beacon Bolt itself don't count.
    assert_eq!(s.object(spider).unwrap().damage, 1);
    assert!(is_exiled(&s, "Beacon Bolt"));
}

// ----- Boros Challenger, Hammer Dropper ----------------------------------------------------

/// Boros Challenger: "Mentor. {2}{R}{W}: This creature gets +1/+1 until end of turn."
#[test]
fn boros_challenger_pumps() {
    let s = Scenario::new()
        .battlefield(P0, &[BOROS_CHALLENGER])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let challenger = bf(&s, P0, &BOROS_CHALLENGER);
    let i = ability_index(&s, challenger, "gets +1/+1");
    let s = resolve_top(&activate(&s, P0, challenger, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(pt(&s, challenger), (3, 4));
}

#[test]
fn boros_challenger_mentors_a_weaker_attacker() {
    let s = Scenario::new()
        .battlefield(P0, &[BOROS_CHALLENGER, GOBLIN_BANNERET])
        .step(Step::DeclareAttackers)
        .build();
    let challenger = bf(&s, P0, &BOROS_CHALLENGER);
    let banneret = bf(&s, P0, &GOBLIN_BANNERET);
    let s = attack(&s, P0, &[challenger, banneret], P1);
    let s = target_object(&s, P0, banneret);
    let s = settle(&s);
    assert_eq!(counters(&s, banneret), 1);
}

/// Hammer Dropper: "Mentor."
#[test]
fn hammer_dropper_mentors_a_weaker_attacker() {
    let s = Scenario::new()
        .battlefield(P0, &[HAMMER_DROPPER, GRIZZLY_BEARS])
        .step(Step::DeclareAttackers)
        .build();
    let dropper = bf(&s, P0, &HAMMER_DROPPER);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert_eq!(pt(&s, dropper), (5, 2));
    let s = attack(&s, P0, &[dropper, bears], P1);
    let s = target_object(&s, P0, bears);
    let s = settle(&s);
    assert_eq!(counters(&s, bears), 1);
}

// ----- Camaraderie, Centaur Peacemaker -----------------------------------------------------

/// Camaraderie: "You gain X life and draw X cards, where X is the number of creatures you control.
/// Creatures you control get +1/+1 until end of turn."
#[test]
fn camaraderie_gains_draws_and_pumps_by_the_number_of_creatures() {
    let s = Scenario::new()
        .hand(P0, &[CAMARADERIE])
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT, SERRA_ANGEL])
        .battlefield(P1, &[GIANT_SPIDER])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let spider = bf(&s, P1, &GIANT_SPIDER);
    let s = resolve_top(&cast(&s, P0, &CAMARADERIE, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).life, 23);
    assert_eq!(s.player(P0).hand.len(), 3);
    assert_eq!(pt(&s, bears), (3, 3));
    assert_eq!(
        pt(&s, spider),
        (2, 4),
        "the opponent's creature isn't pumped"
    );
}

/// Centaur Peacemaker: "When this creature enters, each player gains 4 life."
#[test]
fn centaur_peacemaker_gains_four_for_each_player() {
    let s = Scenario::new()
        .hand(P0, &[CENTAUR_PEACEMAKER])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &CENTAUR_PEACEMAKER,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 24);
    assert_eq!(s.player(P1).life, 24);
}

// ----- Chance for Glory --------------------------------------------------------------------

/// Chance for Glory: "Creatures you control gain indestructible. Take an extra turn after this
/// one. At the beginning of that turn's end step, you lose the game."
#[test]
fn chance_for_glory_makes_creatures_indestructible_and_loses_at_the_extra_turns_end() {
    let s = Scenario::new()
        .hand(P0, &[CHANCE_FOR_GLORY])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .unknown_library(P0, 8)
        .unknown_library(P1, 8)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = resolve_top(&cast(
        &s,
        P0,
        &CHANCE_FOR_GLORY,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.has_keyword(bears, Keyword::Indestructible));
    assert!(!s.has_keyword(giant, Keyword::Indestructible));
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::End);
    assert_eq!(s.turn.active_player, P0, "the extra turn");
    assert!(
        s.has_keyword(bears, Keyword::Indestructible),
        "indefinitely"
    );
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert!(!s.player(P0).in_game());
}

// ----- Charnel Troll -----------------------------------------------------------------------

fn troll_position(graveyard: &[OracleId]) -> GameState {
    Scenario::new()
        .battlefield(P1, &[CHARNEL_TROLL])
        .graveyard(P1, graveyard)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .step(Step::End)
        .build()
}

/// Charnel Troll: "At the beginning of your upkeep, exile a creature card from your graveyard. If
/// you do, put a +1/+1 counter on this creature. Otherwise, sacrifice it."
#[test]
fn charnel_troll_exiles_a_creature_card_each_upkeep_and_grows() {
    let s = troll_position(&[GRIZZLY_BEARS, SHOCK]);
    let troll = bf(&s, P1, &CHARNEL_TROLL);
    let s = advance_until(&s, |s| s.turn.step == Step::Upkeep && !s.stack.is_empty());
    let s = settle(&s);
    assert_eq!(counters(&s, troll), 1);
    assert!(is_exiled(&s, "Grizzly Bears"));
    assert!(in_graveyard(&s, P1, &SHOCK), "only creature cards");
}

#[test]
fn charnel_troll_is_sacrificed_without_a_creature_card() {
    let s = troll_position(&[SHOCK]);
    let s = advance_until(&s, |s| s.turn.step == Step::Upkeep && !s.stack.is_empty());
    let s = settle(&s);
    assert!(s.find_on_battlefield(P1, &CHARNEL_TROLL).is_none());
}

/// Charnel Troll: "{B}{G}, Discard a creature card: Put a +1/+1 counter on this creature."
#[test]
fn charnel_troll_discards_a_creature_card_for_a_counter() {
    let s = Scenario::new()
        .battlefield(P0, &[CHARNEL_TROLL])
        .hand(P0, &[GRIZZLY_BEARS, SHOCK])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .build();
    let troll = bf(&s, P0, &CHARNEL_TROLL);
    let i = ability_index(&s, troll, "Discard a creature card");
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let pay = Payment {
        additional: vec![AdditionalCost::Discard(bears)],
        ..Payment::from_pool()
    };
    let s = resolve_top(&activate(&s, P0, troll, i, vec![], pay).unwrap());
    assert_eq!(counters(&s, troll), 1);
    assert!(in_graveyard(&s, P0, &GRIZZLY_BEARS));
    assert!(s.has_keyword(troll, Keyword::Trample));
}

// ----- Conclave Cavalier, Conclave Guildmage -----------------------------------------------

/// Conclave Cavalier: "Vigilance. When this creature dies, create two 2/2 green and white Elf
/// Knight creature tokens with vigilance."
#[test]
fn conclave_cavalier_leaves_two_elf_knights() {
    let s = Scenario::new()
        .battlefield(P0, &[CONCLAVE_CAVALIER])
        .card_in_hand(P1, kill_spell())
        .active_player(P1)
        .build();
    let cavalier = bf(&s, P0, &CONCLAVE_CAVALIER);
    let kill = kill_card(&s, P1);
    let s = settle(
        &cast_from(
            &s,
            P1,
            kill,
            vec![Target::Object(cavalier)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(named(&s, P0, "Elf Knight Token").len(), 2);
}

/// Conclave Guildmage: "{G}, {T}: Creatures you control gain trample until end of turn. {5}{W},
/// {T}: Create a 2/2 green and white Elf Knight creature token with vigilance."
#[test]
fn conclave_guildmage_grants_trample_and_makes_a_token() {
    let s = Scenario::new()
        .battlefield(P0, &[CONCLAVE_GUILDMAGE, GRIZZLY_BEARS, CONCLAVE_GUILDMAGE])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Green, 1)
        .build();
    let mages = s.find_all_on_battlefield(P0, &CONCLAVE_GUILDMAGE);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, mages[0], "gain trample");
    let s = resolve_top(&activate(&s, P0, mages[0], i, vec![], Payment::from_pool()).unwrap());
    assert!(s.has_keyword(bears, Keyword::Trample));
    assert!(!s.has_keyword(bf(&s, P1, &HILL_GIANT), Keyword::Trample));

    let s = Scenario::new()
        .battlefield(P0, &[CONCLAVE_GUILDMAGE])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let mage = bf(&s, P0, &CONCLAVE_GUILDMAGE);
    let i = ability_index(&s, mage, "Create a 2/2");
    let s = resolve_top(&activate(&s, P0, mage, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(named(&s, P0, "Elf Knight Token").len(), 1);
}

// ----- Connive // Concoct ------------------------------------------------------------------

#[test]
fn connive_steals_a_creature_with_power_two_or_less_for_good() {
    let s = Scenario::new()
        .hand(P0, &[CONNIVE_CONCOCT])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    assert!(
        half(
            &s,
            &CONNIVE_CONCOCT,
            SplitHalf::Left,
            vec![Target::Object(giant)],
            0
        )
        .is_err(),
        "power 3"
    );
    let s = resolve_top(
        &half(
            &s,
            &CONNIVE_CONCOCT,
            SplitHalf::Left,
            vec![Target::Object(bears)],
            0,
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    // The effect lasts past the end of turn.
    let s = advance_until(&s, |s| s.turn.number == 3 && s.turn.step == Step::Upkeep);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

#[test]
fn concoct_surveils_then_returns_a_creature_card_even_one_just_surveilled() {
    let s = Scenario::new()
        .hand(P0, &[CONNIVE_CONCOCT])
        .library(P0, &[SERRA_ANGEL, HILL_GIANT, FOREST, FOREST])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = half(&s, &CONNIVE_CONCOCT, SplitHalf::Right, vec![], 0).unwrap();
    let s = settle(&s);
    assert!(surveilling(&s, P0));
    let top = s.player(P0).library[0];
    let s = choose(&s, P0, vec![top]);
    // The Serra Angel is the only creature card in the graveyard: returned.
    let s = if s.pending.is_some() {
        let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
        choose(&s, P0, vec![angel])
    } else {
        s
    };
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
}

// ----- Crackling Drake ---------------------------------------------------------------------

/// Crackling Drake: "Flying. Its power is equal to the total number of instant and sorcery cards
/// you own in exile and in your graveyard. When this creature enters, draw a card."
#[test]
fn crackling_drake_counts_instants_and_sorceries_and_draws() {
    let s = Scenario::new()
        .hand(P0, &[CRACKLING_DRAKE])
        .graveyard(P0, &[SHOCK, PRECISION_BOLT, GRIZZLY_BEARS])
        .exile(P0, &[SHOCK])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &CRACKLING_DRAKE,
        vec![],
        Payment::from_pool(),
    ));
    let drake = bf(&s, P0, &CRACKLING_DRAKE);
    assert_eq!(pt(&s, drake), (3, 4));
    assert_eq!(s.player(P0).hand.len(), 1);
    assert!(s.has_keyword(drake, Keyword::Flying));
}

// ----- Darkblade Agent ---------------------------------------------------------------------

/// Darkblade Agent: "As long as you've surveilled this turn, this creature has deathtouch and
/// 'Whenever this creature deals combat damage to a player, you draw a card.'"
#[test]
fn darkblade_agent_gains_deathtouch_and_draws_after_you_surveil() {
    let s = Scenario::new()
        .battlefield(P0, &[DARKBLADE_AGENT, DOOM_WHISPERER])
        .library(P0, &[GRIZZLY_BEARS, HILL_GIANT, SERRA_ANGEL, FOREST])
        .unknown_library(P1, 5)
        .build();
    let agent = bf(&s, P0, &DARKBLADE_AGENT);
    let whisperer = bf(&s, P0, &DOOM_WHISPERER);
    assert!(!s.has_keyword(agent, Keyword::Deathtouch));
    let i = ability_index(&s, whisperer, "Surveil 2");
    let s = resolve_top(&activate(&s, P0, whisperer, i, vec![], Payment::from_pool()).unwrap());
    let s = keep_all(&s);
    assert!(s.has_keyword(agent, Keyword::Deathtouch));
    let before = s.player(P0).hand.len();
    let s = hit_unblocked(&s, agent);
    let s = settle(&s);
    assert_eq!(s.player(P0).hand.len(), before + 1);
}

// ----- Deafening Clarion -------------------------------------------------------------------

fn clarion(s: &GameState, modes: Vec<usize>) -> GameState {
    let card = s.find_in_hand(P0, &DEAFENING_CLARION).unwrap();
    resolve_top(&act(
        s,
        GameAction::cast(P0, card)
            .modes(modes)
            .payment(Payment::from_pool())
            .build(),
    ))
}

fn clarion_position() -> GameState {
    Scenario::new()
        .hand(P0, &[DEAFENING_CLARION])
        .battlefield(P0, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .battlefield(P1, &[HILL_GIANT, AIR_ELEMENTAL])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build()
}

/// Deafening Clarion: "Choose one or both — 3 damage to each creature; creatures you control gain
/// lifelink until end of turn."
#[test]
fn deafening_clarion_damages_each_creature() {
    let s = clarion(&clarion_position(), vec![0]);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
    assert!(!s.has_keyword(bf(&s, P0, &SERRA_ANGEL), Keyword::Lifelink));
}

#[test]
fn deafening_clarion_gives_lifelink_to_your_creatures_only() {
    let s = clarion(&clarion_position(), vec![1]);
    assert!(s.has_keyword(bf(&s, P0, &GRIZZLY_BEARS), Keyword::Lifelink));
    assert!(!s.has_keyword(bf(&s, P1, &HILL_GIANT), Keyword::Lifelink));
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
}

/// Ruling: a creature you control that is dealt lethal damage still has lifelink from the second
/// mode.
#[test]
fn deafening_clarion_both_modes_gain_lifelink_before_the_creatures_die() {
    let s = clarion(&clarion_position(), vec![0, 1]);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.has_keyword(bf(&s, P0, &SERRA_ANGEL), Keyword::Lifelink));
}

// ----- Discovery // Dispersal --------------------------------------------------------------

#[test]
fn discovery_surveils_two_then_draws() {
    let s = Scenario::new()
        .hand(P0, &[DISCOVERY_DISPERSAL])
        .library(P0, &[GRIZZLY_BEARS, HILL_GIANT, SERRA_ANGEL])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = half(&s, &DISCOVERY_DISPERSAL, SplitHalf::Left, vec![], 0).unwrap();
    let s = settle(&s);
    assert!(surveilling(&s, P0));
    let top = s.player(P0).library[0];
    let s = choose(&s, P0, vec![top]);
    let s = settle(&s);
    assert!(in_graveyard(&s, P0, &GRIZZLY_BEARS));
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Dispersal: "Each opponent returns a nonland permanent they control with the greatest mana
/// value among permanents they control to its owner's hand, then discards a card."
#[test]
fn dispersal_returns_the_highest_mana_value_nonland_permanent_then_discards() {
    let s = Scenario::new()
        .hand(P0, &[DISCOVERY_DISPERSAL])
        .battlefield(P1, &[GRIZZLY_BEARS, SERRA_ANGEL, PLAINS])
        .hand(P1, &[SHOCK])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = half(&s, &DISCOVERY_DISPERSAL, SplitHalf::Right, vec![], 0).unwrap();
    let s = settle(&s);
    // Serra Angel (5) is the only choice; it returns, then the opponent has two cards and
    // discards one of their choice.
    let s = if s.pending.is_some() {
        let shock = s.find_in_hand(P1, &SHOCK).unwrap();
        choose(&s, P1, vec![shock])
    } else {
        s
    };
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.player(P1).hand.len() + s.player(P1).graveyard.len(), 2);
}

#[test]
fn dispersal_with_only_lands_still_discards() {
    let s = Scenario::new()
        .hand(P0, &[DISCOVERY_DISPERSAL])
        .battlefield(P1, &[PLAINS])
        .hand(P1, &[SHOCK])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = half(&s, &DISCOVERY_DISPERSAL, SplitHalf::Right, vec![], 0).unwrap();
    let s = settle(&s);
    assert!(s.find_on_battlefield(P1, &PLAINS).is_some());
    assert!(in_graveyard(&s, P1, &SHOCK));
}

// ----- Disinformation Campaign -------------------------------------------------------------

/// Disinformation Campaign: "When this enchantment enters, you draw a card and each opponent
/// discards a card. Whenever you surveil, return this enchantment to its owner's hand."
#[test]
fn disinformation_campaign_draws_discards_and_bounces_on_surveil() {
    let s = Scenario::new()
        .hand(P0, &[DISINFORMATION_CAMPAIGN])
        .hand(P1, &[SHOCK])
        .battlefield(P0, &[DOOM_WHISPERER])
        .library(P0, &[GRIZZLY_BEARS, HILL_GIANT, SERRA_ANGEL, FOREST])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &DISINFORMATION_CAMPAIGN,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), 1);
    assert!(in_graveyard(&s, P1, &SHOCK));
    let whisperer = bf(&s, P0, &DOOM_WHISPERER);
    let i = ability_index(&s, whisperer, "Surveil 2");
    let s = resolve_top(&activate(&s, P0, whisperer, i, vec![], Payment::from_pool()).unwrap());
    let s = keep_all(&s);
    let s = settle(&s);
    assert!(
        s.find_on_battlefield(P0, &DISINFORMATION_CAMPAIGN)
            .is_none()
    );
    assert!(s.find_in_hand(P0, &DISINFORMATION_CAMPAIGN).is_some());
}

// ----- Emmara, Soul of the Accord ----------------------------------------------------------

/// Emmara: "Whenever Emmara becomes tapped, create a 1/1 white Soldier creature token with
/// lifelink."
#[test]
fn emmara_makes_a_lifelink_soldier_when_it_becomes_tapped() {
    let s = Scenario::new()
        .battlefield(P0, &[EMMARA_SOUL_OF_THE_ACCORD])
        .step(Step::DeclareAttackers)
        .build();
    let emmara = bf(&s, P0, &EMMARA_SOUL_OF_THE_ACCORD);
    let s = settle(&attack(&s, P0, &[emmara], P1));
    let soldiers = named(&s, P0, "Soldier Token");
    assert_eq!(soldiers.len(), 1);
    assert!(s.has_keyword(soldiers[0], Keyword::Lifelink));
}

// ----- Erstwhile Trooper -------------------------------------------------------------------

/// Erstwhile Trooper: "Discard a creature card: This creature gets +2/+2 and gains trample until
/// end of turn. Activate only once each turn."
#[test]
fn erstwhile_trooper_discards_a_creature_card_once_each_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[ERSTWHILE_TROOPER])
        .hand(P0, &[GRIZZLY_BEARS, HILL_GIANT, SHOCK])
        .build();
    let trooper = bf(&s, P0, &ERSTWHILE_TROOPER);
    let i = ability_index(&s, trooper, "Discard a creature card");
    let discard = |s: &GameState, card: &OracleId| Payment {
        additional: vec![AdditionalCost::Discard(s.find_in_hand(P0, card).unwrap())],
        ..Payment::from_pool()
    };
    // A noncreature card can't pay.
    assert!(activate(&s, P0, trooper, i, vec![], discard(&s, &SHOCK)).is_err());
    let s =
        resolve_top(&activate(&s, P0, trooper, i, vec![], discard(&s, &GRIZZLY_BEARS)).unwrap());
    assert_eq!(pt(&s, trooper), (4, 4));
    assert!(s.has_keyword(trooper, Keyword::Trample));
    // Once each turn.
    assert!(activate(&s, P0, trooper, i, vec![], discard(&s, &HILL_GIANT)).is_err());
}

// ----- Expansion // Explosion --------------------------------------------------------------

/// Expansion: "Copy target instant or sorcery spell with mana value 4 or less. You may choose new
/// targets for the copy."
#[test]
fn expansion_copies_a_cheap_instant_or_sorcery() {
    for (new_target, p1_life, p0_life) in [(P1, 16, 20), (P0, 18, 18)] {
        let s = Scenario::new()
            .hand(P0, &[EXPANSION_EXPLOSION, SHOCK])
            .mana(P0, ManaType::Red, 3)
            .build();
        let s = cast(
            &s,
            P0,
            &SHOCK,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        );
        let shock = spell_at(&s, 0);
        let s = half(
            &s,
            &EXPANSION_EXPLOSION,
            SplitHalf::Left,
            vec![Target::Object(shock)],
            0,
        )
        .unwrap();
        let s = settle(&s);
        // The copy may get new targets.
        assert!(matches!(
            &s.pending,
            Some(Decision::EffectChoice {
                choice: EffectChoice::NewTargets { copy: true, .. },
                ..
            })
        ));
        let s = choose_targets(&s, P0, vec![Target::Player(new_target)]);
        let s = settle(&s);
        assert_eq!(s.player(P1).life, p1_life);
        assert_eq!(s.player(P0).life, p0_life);
    }
}

#[test]
fn expansion_cannot_copy_a_spell_with_mana_value_five_or_more() {
    let s = Scenario::new()
        .hand(P0, &[EXPANSION_EXPLOSION, INESCAPABLE_BLAZE])
        .mana(P0, ManaType::Red, 8)
        .build();
    let s = cast(
        &s,
        P0,
        &INESCAPABLE_BLAZE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let blaze = spell_at(&s, 0);
    assert!(
        half(
            &s,
            &EXPANSION_EXPLOSION,
            SplitHalf::Left,
            vec![Target::Object(blaze)],
            0
        )
        .is_err()
    );
}

/// Explosion: "deals X damage to any target. Target player draws X cards."
#[test]
fn explosion_deals_x_damage_and_draws_x_cards() {
    let s = Scenario::new()
        .hand(P0, &[EXPANSION_EXPLOSION])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(
        &half(
            &s,
            &EXPANSION_EXPLOSION,
            SplitHalf::Right,
            vec![Target::Player(P1), Target::Player(P0)],
            3,
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(s.player(P0).hand.len(), 3);
}

// ----- Find // Finality --------------------------------------------------------------------

#[test]
fn find_returns_up_to_two_creature_cards() {
    let s = Scenario::new()
        .hand(P0, &[FIND_FINALITY])
        .graveyard(P0, &[GRIZZLY_BEARS, HILL_GIANT, SHOCK])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .build();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    let shock = s.find_in_graveyard(P0, &SHOCK).unwrap();
    assert!(
        half(
            &s,
            &FIND_FINALITY,
            SplitHalf::Left,
            vec![Target::Object(shock)],
            0
        )
        .is_err(),
        "creature cards only"
    );
    let s = resolve_top(
        &half(
            &s,
            &FIND_FINALITY,
            SplitHalf::Left,
            vec![Target::Object(bears), Target::Object(giant)],
            0,
        )
        .unwrap(),
    );
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_hand(P0, &HILL_GIANT).is_some());
}

/// Finality: "You may put two +1/+1 counters on a creature you control. Then all creatures get
/// -4/-4 until end of turn."
#[test]
fn finality_may_pump_a_creature_then_shrinks_everything() {
    let s = Scenario::new()
        .hand(P0, &[FIND_FINALITY])
        .battlefield(P0, &[SERRA_ANGEL, GRIZZLY_BEARS])
        .battlefield(P1, &[AIR_ELEMENTAL, GIANT_SPIDER])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let angel = bf(&s, P0, &SERRA_ANGEL);
    let s = half(&s, &FIND_FINALITY, SplitHalf::Right, vec![], 0).unwrap();
    let s = settle(&s);
    // Yes to the counters, then the Angel (2 counters make it 6/6; -4/-4 leaves 2/2).
    let s = if s.pending.is_some() {
        option(&s, P0, 1)
    } else {
        s
    };
    let s = if s.pending.is_some() {
        choose(&s, P0, vec![angel])
    } else {
        s
    };
    let s = settle(&s);
    assert_eq!(pt(&s, angel), (2, 2));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P1, &AIR_ELEMENTAL).is_none());
    assert!(s.find_on_battlefield(P1, &GIANT_SPIDER).is_none());
}

#[test]
fn finality_can_be_cast_with_no_creatures() {
    let s = Scenario::new()
        .hand(P0, &[FIND_FINALITY])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = settle(&half(&s, &FIND_FINALITY, SplitHalf::Right, vec![], 0).unwrap());
    assert!(s.pending.is_none());
}

// ----- Firemind's Research -----------------------------------------------------------------

/// Firemind's Research: charge counters from instants and sorceries, spent to draw or deal 5.
#[test]
fn fireminds_research_collects_counters_and_spends_them() {
    let s = Scenario::new()
        .battlefield(P0, &[FIREMINDS_RESEARCH])
        .hand(P0, &[SHOCK, SHOCK, GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let research = bf(&s, P0, &FIREMINDS_RESEARCH);
    let charge = CounterKind::Named("charge".into());
    // A creature spell adds none.
    let s = settle(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert_eq!(s.object(research).unwrap().counter(&charge), 0);
    let s = settle(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = settle(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(research).unwrap().counter(&charge), 2);
}

#[test]
fn fireminds_research_draws_for_two_counters_and_deals_five_for_five() {
    for (counters, ability, mana_colors) in [
        (2u32, "Draw a card", (ManaType::Blue, ManaType::Colorless)),
        (5, "5 damage", (ManaType::Red, ManaType::Colorless)),
    ] {
        let s = Scenario::new()
            .battlefield(P0, &[FIREMINDS_RESEARCH])
            .counters(
                P0,
                &FIREMINDS_RESEARCH,
                CounterKind::Named("charge".into()),
                counters,
            )
            .unknown_library(P0, 3)
            .mana(P0, mana_colors.0, 1)
            .mana(P0, mana_colors.1, 1)
            .build();
        let research = bf(&s, P0, &FIREMINDS_RESEARCH);
        let i = ability_index(&s, research, ability);
        let targets = if counters == 5 {
            vec![Target::Player(P1)]
        } else {
            vec![]
        };
        let after =
            resolve_top(&activate(&s, P0, research, i, targets, Payment::from_pool()).unwrap());
        if counters == 2 {
            assert_eq!(after.player(P0).hand.len(), 1);
        } else {
            assert_eq!(after.player(P1).life, 15);
        }
        assert_eq!(
            after
                .object(research)
                .unwrap()
                .counter(&CounterKind::Named("charge".into())),
            0
        );
    }
}

#[test]
fn fireminds_research_cannot_spend_counters_it_does_not_have() {
    let s = Scenario::new()
        .battlefield(P0, &[FIREMINDS_RESEARCH])
        .counters(
            P0,
            &FIREMINDS_RESEARCH,
            CounterKind::Named("charge".into()),
            4,
        )
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let research = bf(&s, P0, &FIREMINDS_RESEARCH);
    let i = ability_index(&s, research, "5 damage");
    assert!(
        activate(
            &s,
            P0,
            research,
            i,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err()
    );
}

// ----- Flower // Flourish ------------------------------------------------------------------

#[test]
fn flower_searches_for_a_basic_forest_or_plains() {
    let s = Scenario::new()
        .hand(P0, &[FLOWER_FLOURISH])
        .library(P0, &[MOUNTAIN, BOROS_GUILDGATE, FOREST, PLAINS])
        .mana(P0, ManaType::Green, 1)
        .build();
    let s = settle(&half(&s, &FLOWER_FLOURISH, SplitHalf::Left, vec![], 0).unwrap());
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected the search, got {:?}", s.pending);
    };
    // Only the Forest and the Plains.
    assert_eq!(candidates.len(), 2);
    let forest = candidates
        .into_iter()
        .find(|id| s.object(*id).unwrap().card.oracle_id.as_ref() == Some(&FOREST))
        .unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

#[test]
fn flourish_pumps_your_creatures() {
    let s = Scenario::new()
        .hand(P0, &[FLOWER_FLOURISH])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = resolve_top(&half(&s, &FLOWER_FLOURISH, SplitHalf::Right, vec![], 0).unwrap());
    assert_eq!(pt(&s, bears), (4, 4));
    assert_eq!(pt(&s, giant), (3, 3));
}

// ----- Fresh-Faced Recruit, Garrison Sergeant ----------------------------------------------

/// Fresh-Faced Recruit: "During your turn, this creature has first strike."
#[test]
fn fresh_faced_recruit_has_first_strike_only_on_your_turn() {
    for (active, first_strike) in [(P0, true), (P1, false)] {
        let s = Scenario::new()
            .battlefield(P0, &[FRESH_FACED_RECRUIT])
            .active_player(active)
            .build();
        assert_eq!(
            s.has_keyword(bf(&s, P0, &FRESH_FACED_RECRUIT), Keyword::FirstStrike),
            first_strike
        );
    }
}

/// Garrison Sergeant: "This creature has double strike as long as you control a Gate."
#[test]
fn garrison_sergeant_has_double_strike_with_a_gate() {
    for (gate, double) in [(true, true), (false, false)] {
        let mut sc = Scenario::new().battlefield(P0, &[GARRISON_SERGEANT]);
        if gate {
            sc = sc.battlefield(P0, &[BOROS_GUILDGATE]);
        }
        let s = sc.battlefield(P1, &[DIMIR_GUILDGATE]).build();
        assert_eq!(
            s.has_keyword(bf(&s, P0, &GARRISON_SERGEANT), Keyword::DoubleStrike),
            double
        );
    }
}

// ----- Glowspore Shaman --------------------------------------------------------------------

/// Glowspore Shaman: "When this creature enters, mill three cards. You may put a land card from
/// your graveyard on top of your library."
#[test]
fn glowspore_shaman_mills_three_and_may_put_a_land_on_top() {
    let s = Scenario::new()
        .hand(P0, &[GLOWSPORE_SHAMAN])
        .library(P0, &[GRIZZLY_BEARS, FOREST, HILL_GIANT, SERRA_ANGEL])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &GLOWSPORE_SHAMAN,
        vec![],
        Payment::from_pool(),
    ));
    // The Forest milled just now is a candidate (and the only land).
    let s = if s.pending.is_some() {
        let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
        choose(&s, P0, vec![forest])
    } else {
        s
    };
    assert!(in_graveyard(&s, P0, &GRIZZLY_BEARS));
    assert!(!in_graveyard(&s, P0, &FOREST));
    let top = s.player(P0).library[0];
    assert_eq!(s.object(top).unwrap().card.name, "Forest");
}

#[test]
fn glowspore_shaman_may_decline_to_put_the_land_back() {
    let s = Scenario::new()
        .hand(P0, &[GLOWSPORE_SHAMAN])
        .library(P0, &[GRIZZLY_BEARS, FOREST, HILL_GIANT, SERRA_ANGEL])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &GLOWSPORE_SHAMAN,
        vec![],
        Payment::from_pool(),
    ));
    let s = if s.pending.is_some() {
        choose(&s, P0, vec![])
    } else {
        s
    };
    assert!(in_graveyard(&s, P0, &FOREST));
    assert_eq!(s.player(P0).library.len(), 1);
}

// ----- Goblin Electromancer ----------------------------------------------------------------

/// Goblin Electromancer: "Instant and sorcery spells you cast cost {1} less to cast."
#[test]
fn goblin_electromancer_reduces_only_your_instants_and_sorceries() {
    let s = Scenario::new()
        .battlefield(P0, &[GOBLIN_ELECTROMANCER])
        .hand(P0, &[PRECISION_BOLT, HILL_GIANT])
        .mana(P0, ManaType::Red, 2)
        .build();
    // Precision Bolt ({2}{R}) costs {1}{R}.
    assert!(
        try_cast(
            &s,
            P0,
            &PRECISION_BOLT,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_ok()
    );
    // A creature spell isn't reduced.
    assert!(try_cast(&s, P0, &HILL_GIANT, vec![], Payment::from_pool()).is_err());
    // Without it the bolt needs three mana.
    let plain = Scenario::new()
        .hand(P0, &[PRECISION_BOLT])
        .mana(P0, ManaType::Red, 2)
        .build();
    assert!(
        try_cast(
            &plain,
            P0,
            &PRECISION_BOLT,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err()
    );
}

// ----- Golgari Findbroker ------------------------------------------------------------------

/// Golgari Findbroker: "When this creature enters, return target permanent card from your
/// graveyard to your hand."
#[test]
fn golgari_findbroker_returns_a_permanent_card_only() {
    let s = Scenario::new()
        .hand(P0, &[GOLGARI_FINDBROKER])
        .graveyard(P0, &[GRIZZLY_BEARS, SHOCK, FOREST])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Green, 2)
        .build();
    let shock = s.find_in_graveyard(P0, &SHOCK).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &GOLGARI_FINDBROKER,
        vec![],
        Payment::from_pool(),
    ));
    assert!(refused(&s, P0, vec![Target::Object(shock)]));
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    let s = settle(&s);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
}

// ----- House Guildmage ---------------------------------------------------------------------

/// House Guildmage: "{1}{U}, {T}: Target creature doesn't untap during its controller's next untap
/// step. {2}{B}, {T}: Surveil 2."
#[test]
fn house_guildmage_keeps_a_creature_tapped_and_surveils() {
    let s = Scenario::new()
        .battlefield(P0, &[HOUSE_GUILDMAGE])
        .battlefield_tapped(P1, &[GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let mage = bf(&s, P0, &HOUSE_GUILDMAGE);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let i = ability_index(&s, mage, "doesn't untap");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            mage,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Upkeep);
    assert!(s.object(bears).unwrap().tapped, "stays tapped");

    let s = Scenario::new()
        .battlefield(P0, &[HOUSE_GUILDMAGE])
        .library(P0, &[GRIZZLY_BEARS, HILL_GIANT, FOREST])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let mage = bf(&s, P0, &HOUSE_GUILDMAGE);
    let i = ability_index(&s, mage, "Surveil 2");
    let s = resolve_top(&activate(&s, P0, mage, i, vec![], Payment::from_pool()).unwrap());
    assert!(surveilling(&s, P0));
}

// ----- Hypothesizzle -----------------------------------------------------------------------

fn hypothesizzle_position(hand: &[OracleId]) -> GameState {
    Scenario::new()
        .hand(P0, &[&[HYPOTHESIZZLE][..], hand].concat())
        .battlefield(P1, &[HILL_GIANT])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build()
}

/// Hypothesizzle: "Draw two cards. Then you may discard a nonland card. When you do, Hypothesizzle
/// deals 4 damage to target creature."
#[test]
fn hypothesizzle_discards_a_nonland_card_for_four_damage() {
    let s = hypothesizzle_position(&[SHOCK]);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = settle(&cast(&s, P0, &HYPOTHESIZZLE, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).hand.len(), 3);
    // Discard the Shock: a list pays.
    let shock = s.find_in_hand(P0, &SHOCK).unwrap();
    let s = choose(&s, P0, vec![shock]);
    // The reflexive trigger's target is chosen as it triggers (after the discard).
    let s = target_object(&s, P0, giant);
    let s = settle(&s);
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
}

#[test]
fn hypothesizzle_may_decline_to_discard() {
    let s = hypothesizzle_position(&[SHOCK]);
    let s = settle(&cast(&s, P0, &HYPOTHESIZZLE, vec![], Payment::from_pool()));
    // An empty list declines.
    let s = choose(&s, P0, vec![]);
    assert!(s.pending.is_none(), "{:?}", s.pending);
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
}

// ----- Integrity // Intervention -----------------------------------------------------------

#[test]
fn integrity_pumps_a_creature() {
    let s = Scenario::new()
        .hand(P0, &[INTEGRITY_INTERVENTION])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(
        &half(
            &s,
            &INTEGRITY_INTERVENTION,
            SplitHalf::Left,
            vec![Target::Object(bears)],
            0,
        )
        .unwrap(),
    );
    assert_eq!(pt(&s, bears), (4, 4));
}

/// Intervention: "deals 3 damage to any target and you gain 3 life."
#[test]
fn intervention_deals_three_and_gains_three() {
    let s = Scenario::new()
        .hand(P0, &[INTEGRITY_INTERVENTION])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_top(
        &half(
            &s,
            &INTEGRITY_INTERVENTION,
            SplitHalf::Right,
            vec![Target::Player(P1)],
            0,
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(s.player(P0).life, 23);
}

// ----- Invert // Invent --------------------------------------------------------------------

/// Invert: "Switch the power and toughness of each of up to two target creatures until end of
/// turn."
#[test]
fn invert_switches_power_and_toughness_of_up_to_two_creatures() {
    let s = Scenario::new()
        .hand(P0, &[INVERT_INVENT])
        .battlefield(P0, &[GIANT_SPIDER])
        .battlefield(P1, &[AIR_ELEMENTAL])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let spider = bf(&s, P0, &GIANT_SPIDER);
    let air = bf(&s, P1, &AIR_ELEMENTAL);
    let s = resolve_top(
        &half(
            &s,
            &INVERT_INVENT,
            SplitHalf::Left,
            vec![Target::Object(spider), Target::Object(air)],
            0,
        )
        .unwrap(),
    );
    assert_eq!(pt(&s, spider), (4, 2));
    assert_eq!(pt(&s, air), (4, 4));
}

/// Invent: "Search your library for an instant card and/or a sorcery card, reveal them, put them
/// into your hand, then shuffle."
#[test]
fn invent_finds_an_instant_and_a_sorcery() {
    let s = Scenario::new()
        .hand(P0, &[INVERT_INVENT])
        .library(P0, &[GRIZZLY_BEARS, SHOCK, PRECISION_BOLT, FOREST])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = settle(&half(&s, &INVERT_INVENT, SplitHalf::Right, vec![], 0).unwrap());
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected the search, got {:?}", s.pending);
    };
    assert_eq!(candidates.len(), 2);
    let s = choose(&s, P0, candidates);
    assert!(s.find_in_hand(P0, &SHOCK).is_some());
    assert!(s.find_in_hand(P0, &PRECISION_BOLT).is_some());
}

// ----- Ionize ------------------------------------------------------------------------------

/// Ionize: "Counter target spell. Ionize deals 2 damage to that spell's controller."
#[test]
fn ionize_counters_a_spell_and_damages_its_controller() {
    let s = Scenario::new()
        .hand(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[IONIZE])
        .active_player(P1)
        .mana(P1, ManaType::Green, 2)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = cast(&s, P1, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let s = act(&s, GameAction::pass(P1));
    let spell = spell_at(&s, 0);
    let s = settle(&cast(
        &s,
        P0,
        &IONIZE,
        vec![Target::Object(spell)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 18);
    assert!(in_graveyard(&s, P1, &GRIZZLY_BEARS));
}

/// Ruling: a spell that can't be countered is a legal target; Ionize still deals the damage.
#[test]
fn ionize_still_damages_the_controller_of_an_uncounterable_spell() {
    let s = Scenario::new()
        .hand(P1, &[INESCAPABLE_BLAZE])
        .hand(P0, &[IONIZE])
        .active_player(P1)
        .mana(P1, ManaType::Red, 2)
        .mana(P1, ManaType::Colorless, 4)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = cast(
        &s,
        P1,
        &INESCAPABLE_BLAZE,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let s = act(&s, GameAction::pass(P1));
    let blaze = spell_at(&s, 0);
    let s = settle(&cast(
        &s,
        P0,
        &IONIZE,
        vec![Target::Object(blaze)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).life, 14, "the Blaze still resolved");
}

// ----- Join Shields ------------------------------------------------------------------------

/// Join Shields: "Untap all creatures you control. They gain hexproof and indestructible until end
/// of turn."
#[test]
fn join_shields_untaps_and_protects_your_creatures() {
    let s = Scenario::new()
        .hand(P0, &[JOIN_SHIELDS])
        .battlefield_tapped(P0, &[GRIZZLY_BEARS])
        .battlefield_tapped(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = resolve_top(&cast(&s, P0, &JOIN_SHIELDS, vec![], Payment::from_pool()));
    assert!(!s.object(bears).unwrap().tapped);
    assert!(
        s.object(giant).unwrap().tapped,
        "the opponent's stays tapped"
    );
    assert!(
        s.has_keyword(bears, Keyword::Hexproof) && s.has_keyword(bears, Keyword::Indestructible)
    );
    assert!(!s.has_keyword(giant, Keyword::Hexproof));
}

// ----- Justice Strike ----------------------------------------------------------------------

/// Justice Strike: "Target creature deals damage to itself equal to its power."
#[test]
fn justice_strike_makes_a_creature_hurt_itself() {
    let s = Scenario::new()
        .hand(P0, &[JUSTICE_STRIKE])
        .battlefield(P1, &[GRIZZLY_BEARS, GIANT_SPIDER])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::White, 1)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let spider = bf(&s, P1, &GIANT_SPIDER);
    let dies = resolve_top(&cast(
        &s,
        P0,
        &JUSTICE_STRIKE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(dies.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    // A 2/4 survives its own 2 damage.
    let lives = resolve_top(&cast(
        &s,
        P0,
        &JUSTICE_STRIKE,
        vec![Target::Object(spider)],
        Payment::from_pool(),
    ));
    assert_eq!(lives.object(spider).unwrap().damage, 2);
}

// ----- Knight of Autumn --------------------------------------------------------------------

fn knight_position() -> GameState {
    Scenario::new()
        .hand(P0, &[KNIGHT_OF_AUTUMN])
        .battlefield(P1, &[SOL_RING, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build()
}

/// Knight of Autumn: "When this creature enters, choose one — two +1/+1 counters on it; destroy
/// target artifact or enchantment; you gain 4 life."
#[test]
fn knight_of_autumn_modes() {
    // Counters.
    let s = settle(&cast(
        &knight_position(),
        P0,
        &KNIGHT_OF_AUTUMN,
        vec![],
        Payment::from_pool(),
    ));
    let s = if matches!(s.pending, Some(Decision::TriggerMode { .. })) {
        option(&s, P0, 0)
    } else {
        s
    };
    let s = settle(&s);
    assert_eq!(pt(&s, bf(&s, P0, &KNIGHT_OF_AUTUMN)), (4, 3));

    // Destroy an artifact: a creature isn't legal.
    let s = settle(&cast(
        &knight_position(),
        P0,
        &KNIGHT_OF_AUTUMN,
        vec![],
        Payment::from_pool(),
    ));
    let ring = bf(&s, P1, &SOL_RING);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = if matches!(s.pending, Some(Decision::TriggerMode { .. })) {
        option(&s, P0, 1)
    } else {
        s
    };
    assert!(refused(&s, P0, vec![Target::Object(bears)]));
    let s = choose_targets(&s, P0, vec![Target::Object(ring)]);
    let s = settle(&s);
    assert!(s.find_on_battlefield(P1, &SOL_RING).is_none());

    // Life.
    let s = settle(&cast(
        &knight_position(),
        P0,
        &KNIGHT_OF_AUTUMN,
        vec![],
        Payment::from_pool(),
    ));
    let s = if matches!(s.pending, Some(Decision::TriggerMode { .. })) {
        option(&s, P0, 2)
    } else {
        s
    };
    let s = settle(&s);
    assert_eq!(s.player(P0).life, 24);
}

// ----- Ledev Champion ----------------------------------------------------------------------

/// Ledev Champion: "Whenever this creature attacks, you may tap any number of untapped creatures
/// you control. This creature gets +1/+1 until end of turn for each creature tapped this way."
#[test]
fn ledev_champion_taps_creatures_for_a_bonus() {
    let s = Scenario::new()
        .battlefield(P0, &[LEDEV_CHAMPION, GRIZZLY_BEARS, HILL_GIANT])
        .step(Step::DeclareAttackers)
        .build();
    let champion = bf(&s, P0, &LEDEV_CHAMPION);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P0, &HILL_GIANT);
    let s = attack(&s, P0, &[champion], P1);
    let s = settle(&s);
    let s = choose(&s, P0, vec![bears, giant]);
    let s = settle(&s);
    assert_eq!(pt(&s, champion), (4, 4));
    assert!(s.object(bears).unwrap().tapped && s.object(giant).unwrap().tapped);
}

#[test]
fn ledev_champion_makes_a_lifelink_soldier() {
    let s = Scenario::new()
        .battlefield(P0, &[LEDEV_CHAMPION])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let champion = bf(&s, P0, &LEDEV_CHAMPION);
    let i = ability_index(&s, champion, "Create a 1/1");
    let s = resolve_top(&activate(&s, P0, champion, i, vec![], Payment::from_pool()).unwrap());
    let soldiers = named(&s, P0, "Soldier Token");
    assert_eq!(soldiers.len(), 1);
    assert!(s.has_keyword(soldiers[0], Keyword::Lifelink));
}

// ----- Legion Guildmage --------------------------------------------------------------------

/// Legion Guildmage: "{5}{R}, {T}: This creature deals 3 damage to each opponent. {2}{W}, {T}: Tap
/// another target creature."
#[test]
fn legion_guildmage_pings_and_taps_another_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[LEGION_GUILDMAGE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let mage = bf(&s, P0, &LEGION_GUILDMAGE);
    let i = ability_index(&s, mage, "3 damage to each opponent");
    let after = resolve_top(&activate(&s, P0, mage, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(after.player(P1).life, 17);

    let s = Scenario::new()
        .battlefield(P0, &[LEGION_GUILDMAGE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let mage = bf(&s, P0, &LEGION_GUILDMAGE);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let i = ability_index(&s, mage, "Tap another target creature");
    assert!(
        activate(
            &s,
            P0,
            mage,
            i,
            vec![Target::Object(mage)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            mage,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.object(bears).unwrap().tapped);
}

// ----- March of the Multitudes -------------------------------------------------------------

/// March of the Multitudes: "Convoke. Create X 1/1 white Soldier creature tokens with lifelink."
#[test]
fn march_of_the_multitudes_makes_x_lifelink_soldiers() {
    let s = Scenario::new()
        .hand(P0, &[MARCH_OF_THE_MULTITUDES])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    // X = 3: five mana from the pool plus the Bears for the sixth.
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &MARCH_OF_THE_MULTITUDES,
        vec![],
        3,
        Payment {
            additional: vec![AdditionalCost::Convoke(vec![bears])],
            ..Payment::from_pool()
        },
    ));
    let soldiers = named(&s, P0, "Soldier Token");
    assert_eq!(soldiers.len(), 3);
    assert!(s.has_keyword(soldiers[0], Keyword::Lifelink));
}

// ----- Keyword creatures -------------------------------------------------------

#[test]
fn keyword_creatures_have_their_stats_and_keywords() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                NIGHTVEIL_PREDATOR,
                PITILESS_GORGON,
                SKYKNIGHT_LEGIONNAIRE,
                ROSEMANE_CENTAUR,
                VERNADI_SHIELDMATE,
                PARHELION_PATROL,
            ],
        )
        .build();
    let check = |card: &OracleId, size: (i32, i32), kws: &[Keyword]| {
        let id = bf(&s, P0, card);
        assert_eq!(pt(&s, id), size);
        for k in kws {
            assert!(s.has_keyword(id, *k), "{k:?}");
        }
    };
    check(
        &NIGHTVEIL_PREDATOR,
        (3, 3),
        &[Keyword::Flying, Keyword::Deathtouch, Keyword::Hexproof],
    );
    check(&PITILESS_GORGON, (2, 2), &[Keyword::Deathtouch]);
    check(
        &SKYKNIGHT_LEGIONNAIRE,
        (2, 2),
        &[Keyword::Flying, Keyword::Haste],
    );
    check(&ROSEMANE_CENTAUR, (4, 4), &[Keyword::Vigilance]);
    check(&VERNADI_SHIELDMATE, (2, 2), &[Keyword::Vigilance]);
    check(
        &PARHELION_PATROL,
        (2, 3),
        &[Keyword::Flying, Keyword::Vigilance],
    );
}

// ----- Notion Rain -------------------------------------------------------------------------

/// Notion Rain: "Surveil 2, then draw two cards. Notion Rain deals 2 damage to you."
#[test]
fn notion_rain_surveils_draws_and_hurts_you() {
    let s = Scenario::new()
        .hand(P0, &[NOTION_RAIN])
        .library(P0, &[GRIZZLY_BEARS, HILL_GIANT, SERRA_ANGEL, FOREST])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = settle(&cast(&s, P0, &NOTION_RAIN, vec![], Payment::from_pool()));
    assert!(surveilling(&s, P0));
    let top = s.player(P0).library[0];
    let s = choose(&s, P0, vec![top]);
    let s = settle(&s);
    assert!(in_graveyard(&s, P0, &GRIZZLY_BEARS));
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.player(P0).life, 18);
}

// ----- Ochran Assassin ---------------------------------------------------------------------

/// Ochran Assassin: "Deathtouch. All creatures able to block this creature do so."
#[test]
fn ochran_assassin_forces_every_able_creature_to_block() {
    let s = Scenario::new()
        .battlefield(P0, &[OCHRAN_ASSASSIN])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .step(Step::DeclareAttackers)
        .build();
    let assassin = bf(&s, P0, &OCHRAN_ASSASSIN);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = attack(&s, P0, &[assassin], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let blocks = |blockers: &[ObjectId]| {
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                blockers
                    .iter()
                    .map(|b| BlockDeclaration {
                        blocker: *b,
                        attacker: assassin,
                    })
                    .collect(),
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(blocks(&[]).is_err());
    assert!(blocks(&[bears]).is_err());
    assert!(blocks(&[bears, giant]).is_ok());
}

// ----- Piston-Fist Cyclops -----------------------------------------------------------------

/// Piston-Fist Cyclops: "Defender. As long as you've cast an instant or sorcery spell this turn,
/// this creature can attack as though it didn't have defender."
#[test]
fn piston_fist_cyclops_attacks_only_after_an_instant_or_sorcery() {
    for (cast_first, can_attack) in [(true, true), (false, false)] {
        let mut s = Scenario::new()
            .battlefield(P0, &[PISTON_FIST_CYCLOPS])
            .hand(P0, &[SHOCK])
            .mana(P0, ManaType::Red, 1)
            .build();
        let cyclops = bf(&s, P0, &PISTON_FIST_CYCLOPS);
        if cast_first {
            s = settle(&cast(
                &s,
                P0,
                &SHOCK,
                vec![Target::Player(P1)],
                Payment::from_pool(),
            ));
        }
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
        });
        let r = apply(
            &s,
            GameAction::declare_attackers(
                P0,
                vec![AttackDeclaration {
                    attacker: cyclops,
                    target: AttackTarget::Player(P1),
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        );
        assert_eq!(r.is_ok(), can_attack, "cast first: {cast_first}");
    }
}

// ----- Sonic Assault -----------------------------------------------------------------------

/// Sonic Assault: "Tap target creature. Sonic Assault deals 2 damage to that creature's
/// controller. Jump-start."
#[test]
fn sonic_assault_taps_and_damages_the_controller() {
    let s = Scenario::new()
        .hand(P0, &[SONIC_ASSAULT])
        .battlefield_tapped(P1, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let after = resolve_top(&cast(
        &s,
        P0,
        &SONIC_ASSAULT,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert!(after.object(giant).unwrap().tapped);
    assert_eq!(after.player(P1).life, 18);
    // Ruling: a tapped creature is a legal target; the damage still happens.
    let after = resolve_top(&cast(
        &s,
        P0,
        &SONIC_ASSAULT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(after.player(P1).life, 18);
}

#[test]
fn sonic_assault_jump_starts() {
    let s = Scenario::new()
        .graveyard(P0, &[SONIC_ASSAULT])
        .hand(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = jump(&SONIC_ASSAULT, &s, vec![Target::Object(giant)]);
    assert_eq!(s.player(P1).life, 18);
    assert!(is_exiled(&s, "Sonic Assault"));
}

// ----- Swarm Guildmage ---------------------------------------------------------------------

/// Swarm Guildmage: "{4}{B}, {T}: Creatures you control get +1/+0 and gain menace until end of
/// turn. {1}{G}, {T}: You gain 2 life."
#[test]
fn swarm_guildmage_pumps_the_team_and_gains_life() {
    let s = Scenario::new()
        .battlefield(P0, &[SWARM_GUILDMAGE, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let mage = bf(&s, P0, &SWARM_GUILDMAGE);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let i = ability_index(&s, mage, "gain menace");
    let s = resolve_top(&activate(&s, P0, mage, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(pt(&s, bears), (3, 2));
    assert!(s.has_keyword(bears, Keyword::Menace));
    assert_eq!(pt(&s, giant), (3, 3));

    let s = Scenario::new()
        .battlefield(P0, &[SWARM_GUILDMAGE])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let mage = bf(&s, P0, &SWARM_GUILDMAGE);
    let i = ability_index(&s, mage, "You gain 2 life");
    let s = resolve_top(&activate(&s, P0, mage, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).life, 22);
}

// ----- Swathcutter Giant -------------------------------------------------------------------

/// Swathcutter Giant: "Vigilance. Whenever this creature attacks, it deals 1 damage to each
/// creature defending player controls."
#[test]
fn swathcutter_giant_damages_each_defending_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[SWATHCUTTER_GIANT, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, GIANT_SPIDER])
        .step(Step::DeclareAttackers)
        .build();
    let giant = bf(&s, P0, &SWATHCUTTER_GIANT);
    let mine = bf(&s, P0, &GRIZZLY_BEARS);
    let theirs = bf(&s, P1, &HILL_GIANT);
    let spider = bf(&s, P1, &GIANT_SPIDER);
    let s = settle(&attack(&s, P0, &[giant], P1));
    assert_eq!(s.object(theirs).unwrap().damage, 1);
    assert_eq!(s.object(spider).unwrap().damage, 1);
    assert_eq!(s.object(mine).unwrap().damage, 0);
    assert!(!s.object(giant).unwrap().tapped, "vigilance");
}

// ----- Thought Erasure ---------------------------------------------------------------------

/// Thought Erasure: "Target opponent reveals their hand. You choose a nonland card from it. That
/// player discards that card. Surveil 1."
#[test]
fn thought_erasure_discards_a_nonland_card_then_surveils() {
    let s = Scenario::new()
        .hand(P0, &[THOUGHT_ERASURE])
        .hand(P1, &[SHOCK, FOREST])
        .library(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &THOUGHT_ERASURE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = if matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { .. },
            ..
        })
    ) {
        let shock = s.find_in_hand(P1, &SHOCK).unwrap();
        choose(&s, P0, vec![shock])
    } else {
        s
    };
    assert!(in_graveyard(&s, P1, &SHOCK));
    assert!(s.find_in_hand(P1, &FOREST).is_some());
    assert!(surveilling(&s, P0));
}

/// Ruling: you surveil even if the opponent has no cards in hand.
#[test]
fn thought_erasure_surveils_against_an_empty_hand() {
    let s = Scenario::new()
        .hand(P0, &[THOUGHT_ERASURE])
        .library(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &THOUGHT_ERASURE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert!(surveilling(&s, P0));
}

// ----- Wee Dragonauts ----------------------------------------------------------------------

/// Wee Dragonauts: "Flying. Whenever you cast an instant or sorcery spell, this creature gets
/// +2/+0 until end of turn."
#[test]
fn wee_dragonauts_gets_plus_two_power_per_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[WEE_DRAGONAUTS])
        .hand(P0, &[SHOCK, SHOCK])
        .mana(P0, ManaType::Red, 2)
        .build();
    let dragonauts = bf(&s, P0, &WEE_DRAGONAUTS);
    let s = settle(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = settle(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(pt(&s, dragonauts), (5, 3));
}

// ----- Whisper Agent -----------------------------------------------------------------------

/// Whisper Agent: "Flash. When this creature enters, surveil 1."
#[test]
fn whisper_agent_has_flash_and_surveils() {
    let s = Scenario::new()
        .hand(P0, &[WHISPER_AGENT])
        .library(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .active_player(P1)
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let card = s.find_in_hand(P0, &WHISPER_AGENT).unwrap();
    // Cast during the opponent's turn: flash.
    let s = act(&s, GameAction::pass(P1));
    let s = settle(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    assert!(surveilling(&s, P0));
}

// ----- Worldsoul Colossus ------------------------------------------------------------------

/// Worldsoul Colossus: "Convoke. This creature enters with X +1/+1 counters on it."
#[test]
fn worldsoul_colossus_enters_with_x_counters() {
    let s = Scenario::new()
        .hand(P0, &[WORLDSOUL_COLOSSUS])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &WORLDSOUL_COLOSSUS,
        vec![],
        3,
        Payment {
            additional: vec![AdditionalCost::Convoke(vec![bears])],
            ..Payment::from_pool()
        },
    ));
    let colossus = bf(&s, P0, &WORLDSOUL_COLOSSUS);
    assert_eq!(counters(&s, colossus), 3);
    assert_eq!(pt(&s, colossus), (3, 3));
}

// ----- Undercity Uprising ------------------------------------------------------------------

/// Undercity Uprising: "Creatures you control gain deathtouch until end of turn. Then target
/// creature you control fights target creature you don't control."
#[test]
fn undercity_uprising_grants_deathtouch_then_fights() {
    let s = Scenario::new()
        .hand(P0, &[UNDERCITY_UPRISING])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    // Not your own creature as the second target.
    assert!(
        try_cast(
            &s,
            P0,
            &UNDERCITY_UPRISING,
            vec![Target::Object(bears), Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &UNDERCITY_UPRISING,
        vec![Target::Object(bears), Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(
        s.find_on_battlefield(P1, &SERRA_ANGEL).is_none(),
        "deathtouch"
    );
    assert!(
        s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none(),
        "the Angel hit back"
    );
}

/// Ruling: if one target is illegal, no creature deals damage, but creatures still gain deathtouch.
#[test]
fn undercity_uprising_with_one_illegal_target_only_grants_deathtouch() {
    let s = Scenario::new()
        .hand(P0, &[UNDERCITY_UPRISING])
        .card_in_hand(P0, kill_spell())
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P0, &HILL_GIANT);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = cast(
        &s,
        P0,
        &UNDERCITY_UPRISING,
        vec![Target::Object(bears), Target::Object(angel)],
        Payment::from_pool(),
    );
    let kill = kill_card(&s, P0);
    let s = cast_from(
        &s,
        P0,
        kill,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = settle(&s);
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert_eq!(s.object(bears).unwrap().damage, 0);
    assert!(s.has_keyword(giant, Keyword::Deathtouch));
}

// ----- Rhizome Lurcher ---------------------------------------------------------------------

/// Rhizome Lurcher: "Undergrowth — This creature enters with a number of +1/+1 counters on it
/// equal to the number of creature cards in your graveyard."
#[test]
fn rhizome_lurcher_enters_with_counters_per_creature_card() {
    let s = Scenario::new()
        .hand(P0, &[RHIZOME_LURCHER])
        .graveyard(P0, &[GRIZZLY_BEARS, HILL_GIANT, SHOCK])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &RHIZOME_LURCHER,
        vec![],
        Payment::from_pool(),
    ));
    let lurcher = bf(&s, P0, &RHIZOME_LURCHER);
    assert_eq!(counters(&s, lurcher), 2);
    assert_eq!(pt(&s, lurcher), (4, 4));
}

// ----- Sumala Woodshaper -------------------------------------------------------------------

/// Sumala Woodshaper: "When this creature enters, look at the top four cards of your library. You
/// may reveal a creature or enchantment card from among them and put it into your hand. Put the
/// rest on the bottom of your library in a random order."
#[test]
fn sumala_woodshaper_takes_a_creature_or_enchantment_from_the_top_four() {
    let s = Scenario::new()
        .hand(P0, &[SUMALA_WOODSHAPER])
        .library(
            P0,
            &[
                SHOCK,
                FOREST,
                GRIZZLY_BEARS,
                DEMOTION,
                HILL_GIANT,
                SERRA_ANGEL,
            ],
        )
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &SUMALA_WOODSHAPER,
        vec![],
        Payment::from_pool(),
    ));
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected the choice, got {:?}", s.pending);
    };
    // The Bears and the Demotion are among the top four; the Giant is below.
    assert_eq!(candidates.len(), 2);
    let bears = candidates
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.name == "Grizzly Bears")
        .unwrap();
    let s = choose(&s, P0, vec![bears]);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    // The other three of the four went to the bottom.
    assert_eq!(s.player(P0).library.len(), 5);
    let top = s.player(P0).library[0];
    assert_eq!(s.object(top).unwrap().card.name, "Hill Giant");
}

// ----- Molderhulk --------------------------------------------------------------------------

/// Molderhulk: "Undergrowth — This spell costs {1} less to cast for each creature card in your
/// graveyard. When this creature enters, return target land card from your graveyard to the
/// battlefield."
#[test]
fn molderhulk_costs_less_and_returns_a_land() {
    let s = Scenario::new()
        .hand(P0, &[MOLDERHULK])
        .graveyard(P0, &[GRIZZLY_BEARS, HILL_GIANT, SERRA_ANGEL, FOREST])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    // {7}{B}{G} minus three is {4}{B}{G}.
    let s = settle(&cast(&s, P0, &MOLDERHULK, vec![], Payment::from_pool()));
    let s = choose_targets(&s, P0, vec![Target::Object(forest)]);
    let s = settle(&s);
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
    assert_eq!(pt(&s, bf(&s, P0, &MOLDERHULK)), (6, 6));
}

// ----- Izoni, Thousand-Eyed ----------------------------------------------------------------

/// Izoni: "Undergrowth — When Izoni enters, create a 1/1 black and green Insect creature token for
/// each creature card in your graveyard. {B}{G}, Sacrifice another creature: You gain 1 life and
/// draw a card."
#[test]
fn izoni_makes_an_insect_per_creature_card_and_sacrifices_for_cards() {
    let s = Scenario::new()
        .hand(P0, &[IZONI_THOUSAND_EYED])
        .graveyard(P0, &[GRIZZLY_BEARS, HILL_GIANT, SHOCK])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &IZONI_THOUSAND_EYED,
        vec![],
        Payment::from_pool(),
    ));
    let insects = named(&s, P0, "Insect Token");
    assert_eq!(insects.len(), 2);
    assert_eq!(pt(&s, insects[0]), (1, 1));
}

#[test]
fn izoni_sacrifices_another_creature_to_gain_and_draw() {
    let s = Scenario::new()
        .battlefield(P0, &[IZONI_THOUSAND_EYED, GRIZZLY_BEARS])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .build();
    let izoni = bf(&s, P0, &IZONI_THOUSAND_EYED);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, izoni, "Sacrifice another creature");
    let pay = Payment {
        additional: vec![AdditionalCost::Sacrifice(bears)],
        ..Payment::from_pool()
    };
    let s = resolve_top(&activate(&s, P0, izoni, i, vec![], pay).unwrap());
    assert_eq!(s.player(P0).life, 21);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
}

// ----- Lazav, the Multifarious -------------------------------------------------------------

/// Lazav: "When Lazav enters, surveil 1. {X}: Lazav becomes a copy of target creature card in your
/// graveyard with mana value X, except its name is Lazav, the Multifarious, it's legendary in
/// addition to its other types, and it has this ability."
#[test]
fn lazav_surveils_and_becomes_a_copy_of_a_creature_card() {
    let s = Scenario::new()
        .hand(P0, &[LAZAV_THE_MULTIFARIOUS])
        .library(P0, &[SHOCK, FOREST])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &LAZAV_THE_MULTIFARIOUS,
        vec![],
        Payment::from_pool(),
    ));
    assert!(surveilling(&s, P0));

    let s = Scenario::new()
        .battlefield(P0, &[LAZAV_THE_MULTIFARIOUS])
        .graveyard(P0, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let lazav = bf(&s, P0, &LAZAV_THE_MULTIFARIOUS);
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let i = ability_index(&s, lazav, "becomes a copy");
    // X = 2 matches only the Bears.
    assert!(
        activate_x(
            &s,
            P0,
            lazav,
            i,
            vec![Target::Object(angel)],
            Payment::from_pool(),
            2
        )
        .is_err()
    );
    let s = resolve_top(
        &activate_x(
            &s,
            P0,
            lazav,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
            2,
        )
        .unwrap(),
    );
    assert_eq!(pt(&s, lazav), (2, 2));
    let c = s.characteristics(lazav).unwrap();
    assert_eq!(c.name, "Lazav, the Multifarious");
    assert!(c.supertypes.contains(&Supertype::Legendary));
    assert!(c.has_subtype("Bear"));
    // It kept the ability.
    assert!(
        c.abilities
            .iter()
            .any(|a| matches!(a, Ability::Activated(_)))
    );
}

// ----- League Guildmage --------------------------------------------------------------------

/// League Guildmage: "{3}{U}, {T}: Draw a card. {X}{R}, {T}: Copy target instant or sorcery spell
/// you control with mana value X."
#[test]
fn league_guildmage_draws_and_copies_your_instant() {
    let s = Scenario::new()
        .battlefield(P0, &[LEAGUE_GUILDMAGE])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let mage = bf(&s, P0, &LEAGUE_GUILDMAGE);
    let i = ability_index(&s, mage, "Draw a card");
    let s = resolve_top(&activate(&s, P0, mage, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).hand.len(), 1);

    let s = Scenario::new()
        .battlefield(P0, &[LEAGUE_GUILDMAGE])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let mage = bf(&s, P0, &LEAGUE_GUILDMAGE);
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let shock = spell_at(&s, 0);
    let i = ability_index(&s, mage, "Copy target instant or sorcery");
    // X must equal the spell's mana value (1): X = 2 is refused.
    assert!(
        activate_x(
            &s,
            P0,
            mage,
            i,
            vec![Target::Object(shock)],
            Payment::from_pool(),
            2
        )
        .is_err()
    );
    let s = resolve_top(
        &activate_x(
            &s,
            P0,
            mage,
            i,
            vec![Target::Object(shock)],
            Payment::from_pool(),
            1,
        )
        .unwrap(),
    );
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = settle(&s);
    assert_eq!(s.player(P1).life, 16);
}

#[test]
fn league_guildmage_cannot_copy_the_opponents_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[LEAGUE_GUILDMAGE])
        .hand(P1, &[SHOCK])
        .active_player(P1)
        .mana(P1, ManaType::Red, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let mage = bf(&s, P0, &LEAGUE_GUILDMAGE);
    let card = s.find_in_hand(P1, &SHOCK).unwrap();
    let s = cast_from(&s, P1, card, vec![Target::Player(P0)], Payment::from_pool()).unwrap();
    let s = act(&s, GameAction::pass(P1));
    let shock = spell_at(&s, 0);
    let i = ability_index(&s, mage, "Copy target instant or sorcery");
    assert!(
        activate_x(
            &s,
            P0,
            mage,
            i,
            vec![Target::Object(shock)],
            Payment::from_pool(),
            1
        )
        .is_err()
    );
}

// ----- Mnemonic Betrayal -------------------------------------------------------------------

/// Mnemonic Betrayal: "Exile all opponents' graveyards. You may cast spells from among those cards
/// this turn, and mana of any type can be spent to cast them. At the beginning of the next end
/// step, if any of those cards remain exiled, return them to their owners' graveyards. Exile
/// Mnemonic Betrayal."
#[test]
fn mnemonic_betrayal_lets_you_cast_their_graveyard_and_returns_the_rest() {
    let s = Scenario::new()
        .hand(P0, &[MNEMONIC_BETRAYAL])
        .graveyard(P1, &[HILL_GIANT, GRIZZLY_BEARS, PLAINS])
        .graveyard(P0, &[SHOCK])
        .mana(P0, ManaType::Blue, 7)
        .mana(P0, ManaType::Black, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MNEMONIC_BETRAYAL,
        vec![],
        Payment::from_pool(),
    ));
    assert!(is_exiled(&s, "Hill Giant") && is_exiled(&s, "Plains"));
    assert!(is_exiled(&s, "Mnemonic Betrayal"), "it exiles itself");
    assert!(in_graveyard(&s, P0, &SHOCK), "only opponents' graveyards");
    // Cast the Hill Giant ({3}{R}) with blue mana from the pool.
    let giant = exiled(&s, &HILL_GIANT);
    let plains = exiled(&s, &PLAINS);
    // Lands can't be played this way.
    assert!(
        apply(
            &s,
            GameAction::play_land(P0, plains).build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
    // Pay {3}{R} with the four mana in the pool.
    let s = resolve_top(&cast_from(&s, P0, giant, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some());
    // At the end step the cards still exiled go back.
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = settle(&s);
    assert!(in_graveyard(&s, P1, &PLAINS));
    assert!(in_graveyard(&s, P1, &GRIZZLY_BEARS));
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some(), "stays");
}

// ----- Niv-Mizzet, Parun -------------------------------------------------------------------

/// Niv-Mizzet, Parun: "This spell can't be countered. Flying. Whenever you draw a card, Niv-Mizzet
/// deals 1 damage to any target. Whenever a player casts an instant or sorcery spell, you draw a
/// card."
#[test]
fn niv_mizzet_parun_cannot_be_countered() {
    let s = Scenario::new()
        .hand(P0, &[NIV_MIZZET_PARUN])
        .hand(P1, &[COUNTERSPELL])
        .mana(P0, ManaType::Blue, 3)
        .mana(P0, ManaType::Red, 3)
        .mana(P1, ManaType::Blue, 2)
        .build();
    let s = cast(&s, P0, &NIV_MIZZET_PARUN, vec![], Payment::from_pool());
    let s = act(&s, GameAction::pass(P0));
    let niv = spell_at(&s, 0);
    let s = cast(
        &s,
        P1,
        &COUNTERSPELL,
        vec![Target::Object(niv)],
        Payment::from_pool(),
    );
    let s = settle(&s);
    assert!(s.find_on_battlefield(P0, &NIV_MIZZET_PARUN).is_some());
}

#[test]
fn niv_mizzet_parun_draws_for_spells_and_pings_for_each_draw() {
    let s = Scenario::new()
        .battlefield(P0, &[NIV_MIZZET_PARUN])
        .hand(P0, &[RADICAL_IDEA])
        .unknown_library(P0, 6)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = cast(&s, P0, &RADICAL_IDEA, vec![], Payment::from_pool());
    // The cast trigger: draw; its draw triggers the ping; then the spell's own draw pings too.
    let mut s = s;
    let mut guard = 0;
    while (!s.stack.is_empty() || s.pending.is_some()) && guard < 12 {
        guard += 1;
        s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
            choose_targets(&s, P0, vec![Target::Player(P1)])
        } else {
            resolve_top(&s)
        };
    }
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.player(P1).life, 18);
}

#[test]
fn niv_mizzet_parun_draws_for_the_opponents_instants_too() {
    let s = Scenario::new()
        .battlefield(P0, &[NIV_MIZZET_PARUN])
        .hand(P1, &[SHOCK])
        .active_player(P1)
        .unknown_library(P0, 4)
        .mana(P1, ManaType::Red, 1)
        .build();
    let card = s.find_in_hand(P1, &SHOCK).unwrap();
    let s = cast_from(&s, P1, card, vec![Target::Player(P0)], Payment::from_pool()).unwrap();
    let mut s = s;
    let mut guard = 0;
    while (!s.stack.is_empty() || s.pending.is_some()) && guard < 8 {
        guard += 1;
        s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
            choose_targets(&s, P0, vec![Target::Player(P1)])
        } else {
            resolve_top(&s)
        };
    }
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P1).life, 19);
}

// ----- Planeswalkers: Ral ------------------------------------------------------------------

fn walk(s: &GameState, walker: ObjectId, ability: &str, targets: Vec<Target>) -> GameState {
    let i = ability_index(s, walker, ability);
    activate(s, P0, walker, i, targets, Payment::from_pool()).unwrap()
}

/// Ral, Caller of Storms: "+1: Draw a card. −2: 3 damage divided among one, two or three targets.
/// −7: Draw seven cards. Ral deals 7 damage to each creature your opponents control."
#[test]
fn ral_caller_of_storms_draws_and_divides_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[RAL_CALLER_OF_STORMS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .unknown_library(P0, 10)
        .build();
    let ral = bf(&s, P0, &RAL_CALLER_OF_STORMS);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let drawn = resolve_top(&walk(&s, ral, "Draw a card", vec![]));
    assert_eq!(drawn.player(P0).hand.len(), 1);
    assert_eq!(drawn.object(ral).unwrap().counter(&CounterKind::Loyalty), 5);

    let divided = resolve_top(&walk(
        &s,
        ral,
        "divided as you choose",
        vec![
            Target::Player(P1),
            Target::Player(P1),
            Target::Object(bears),
        ],
    ));
    assert_eq!(divided.player(P1).life, 18);
    assert_eq!(divided.object(bears).unwrap().damage, 1);
    assert_eq!(
        divided.object(ral).unwrap().counter(&CounterKind::Loyalty),
        2
    );
}

#[test]
fn ral_caller_of_storms_ultimate_draws_seven_and_clears_their_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[RAL_CALLER_OF_STORMS, GRIZZLY_BEARS])
        .battlefield(P1, &[SERRA_ANGEL, HILL_GIANT])
        .counters(P0, &RAL_CALLER_OF_STORMS, CounterKind::Loyalty, 3)
        .unknown_library(P0, 10)
        .build();
    let ral = bf(&s, P0, &RAL_CALLER_OF_STORMS);
    let s = resolve_top(&walk(&s, ral, "Draw seven cards", vec![]));
    assert_eq!(s.player(P0).hand.len(), 7);
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// Ral, Izzet Viceroy.
#[test]
fn ral_izzet_viceroy_plus_one_takes_one_of_the_top_two() {
    let s = Scenario::new()
        .battlefield(P0, &[RAL_IZZET_VICEROY])
        .library(P0, &[GRIZZLY_BEARS, HILL_GIANT, SERRA_ANGEL])
        .build();
    let ral = bf(&s, P0, &RAL_IZZET_VICEROY);
    let s = settle(&walk(&s, ral, "Look at the top two", vec![]));
    let top = s.player(P0).library[1];
    let s = choose(&s, P0, vec![top]);
    assert!(s.find_in_hand(P0, &HILL_GIANT).is_some());
    assert!(in_graveyard(&s, P0, &GRIZZLY_BEARS));
}

#[test]
fn ral_izzet_viceroy_minus_three_deals_damage_per_instant_and_sorcery() {
    let s = Scenario::new()
        .battlefield(P0, &[RAL_IZZET_VICEROY])
        .battlefield(P1, &[GIANT_SPIDER])
        .graveyard(P0, &[SHOCK, PRECISION_BOLT, GRIZZLY_BEARS])
        .exile(P0, &[SHOCK])
        .build();
    let ral = bf(&s, P0, &RAL_IZZET_VICEROY);
    let spider = bf(&s, P1, &GIANT_SPIDER);
    let s = resolve_top(&walk(
        &s,
        ral,
        "deals damage to target creature",
        vec![Target::Object(spider)],
    ));
    assert_eq!(s.object(spider).unwrap().damage, 3);
}

#[test]
fn ral_izzet_viceroy_ultimate_emblem_burns_and_draws_on_each_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[RAL_IZZET_VICEROY])
        .counters(P0, &RAL_IZZET_VICEROY, CounterKind::Loyalty, 3)
        .hand(P0, &[SHOCK])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Red, 1)
        .build();
    let ral = bf(&s, P0, &RAL_IZZET_VICEROY);
    let s = resolve_top(&walk(&s, ral, "emblem", vec![]));
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = settle(&s);
    // 4 from the emblem, 2 from the Shock; two cards drawn.
    assert_eq!(s.player(P1).life, 14);
    assert_eq!(s.player(P0).hand.len(), 2);
}

/// Ral's Staticaster: "Trample. Whenever this creature attacks, if you control a Ral planeswalker,
/// this creature gets +1/+0 for each card in your hand until end of turn."
#[test]
fn rals_staticaster_gets_power_per_card_in_hand_with_a_ral() {
    for (ral, power) in [(true, 6), (false, 3)] {
        let mut sc = Scenario::new()
            .battlefield(P0, &[RALS_STATICASTER])
            .hand(P0, &[SHOCK, SHOCK, SHOCK])
            .step(Step::DeclareAttackers);
        if ral {
            sc = sc.battlefield(P0, &[RAL_CALLER_OF_STORMS]);
        }
        let s = sc.build();
        let caster = bf(&s, P0, &RALS_STATICASTER);
        let s = settle(&attack(&s, P0, &[caster], P1));
        assert_eq!(pt(&s, caster), (power, 3), "ral: {ral}");
    }
}

// ----- Tajic, Legion's Edge ----------------------------------------------------------------

/// Tajic: "Haste. Mentor. Prevent all noncombat damage that would be dealt to other creatures you
/// control. {R}{W}: Tajic gains first strike until end of turn."
#[test]
fn tajic_protects_other_creatures_from_noncombat_damage_and_gains_first_strike() {
    let s = Scenario::new()
        .battlefield(P0, &[TAJIC_LEGIONS_EDGE, GRIZZLY_BEARS])
        .hand(P1, &[SHOCK, SHOCK])
        .active_player(P1)
        .mana(P1, ManaType::Red, 2)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::White, 1)
        .build();
    let tajic = bf(&s, P0, &TAJIC_LEGIONS_EDGE);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert!(s.has_keyword(tajic, Keyword::Haste));
    let card = s.find_in_hand(P1, &SHOCK).unwrap();
    let after_bears = settle(
        &cast_from(
            &s,
            P1,
            card,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(bf(&after_bears, P0, &GRIZZLY_BEARS) == bears);
    assert_eq!(after_bears.object(bears).unwrap().damage, 0);
    // Tajic itself isn't protected.
    let after_tajic = settle(
        &cast_from(
            &s,
            P1,
            card,
            vec![Target::Object(tajic)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(
        after_tajic
            .find_on_battlefield(P0, &TAJIC_LEGIONS_EDGE)
            .is_none()
    );
    // First strike.
    let i = ability_index(&s, tajic, "first strike");
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&activate(&s, P0, tajic, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.has_keyword(tajic, Keyword::FirstStrike));
}

// ----- Thief of Sanity ---------------------------------------------------------------------

/// Thief of Sanity: "Flying. Whenever this creature deals combat damage to a player, look at the
/// top three cards of that player's library, exile one of them face down, then put the rest into
/// their graveyard. You may cast that card for as long as it remains exiled, and mana of any type
/// can be spent to cast that spell."
#[test]
fn thief_of_sanity_steals_one_of_the_top_three_cards() {
    let s = Scenario::new()
        .battlefield(P0, &[THIEF_OF_SANITY, PLAINS, PLAINS, PLAINS, PLAINS])
        .library(P1, &[GRIZZLY_BEARS, HILL_GIANT, SERRA_ANGEL, FOREST])
        .build();
    let thief = bf(&s, P0, &THIEF_OF_SANITY);
    let s = hit_unblocked(&s, thief);
    let s = resolve_top(&s);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected the choice, got {:?}", s.pending);
    };
    assert_eq!(candidates.len(), 3);
    let giant = candidates
        .into_iter()
        .find(|id| s.object(*id).unwrap().card.name == "Hill Giant")
        .unwrap();
    let s = choose(&s, P0, vec![giant]);
    let s = settle(&s);
    assert!(in_graveyard(&s, P1, &GRIZZLY_BEARS));
    assert!(in_graveyard(&s, P1, &SERRA_ANGEL));
    assert_eq!(s.player(P1).library.len(), 1);
    // Cast it in the second main phase with white mana ("any type").
    let s = advance_until(&s, |s| {
        s.turn.step == Step::PostcombatMain && s.priority.is_some()
    });
    let giant = exiled(&s, &HILL_GIANT);
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let s = resolve_top(&cast_from(&s, P0, giant, vec![], Payment::tap(&plains)).unwrap());
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some());
}

// ----- Trostani Discordant -----------------------------------------------------------------

/// Trostani Discordant: "Other creatures you control get +1/+1. When Trostani enters, create two
/// 1/1 white Soldier creature tokens with lifelink. At the beginning of your end step, each player
/// gains control of all creatures they own."
#[test]
fn trostani_discordant_pumps_others_and_makes_soldiers() {
    let s = Scenario::new()
        .hand(P0, &[TROSTANI_DISCORDANT])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = settle(&cast(
        &s,
        P0,
        &TROSTANI_DISCORDANT,
        vec![],
        Payment::from_pool(),
    ));
    let trostani = bf(&s, P0, &TROSTANI_DISCORDANT);
    assert_eq!(pt(&s, trostani), (1, 4));
    assert_eq!(pt(&s, bears), (3, 3));
    let soldiers = named(&s, P0, "Soldier Token");
    assert_eq!(soldiers.len(), 2);
    assert_eq!(pt(&s, soldiers[0]), (2, 2));
}

#[test]
fn trostani_discordant_returns_stolen_creatures_at_your_end_step() {
    let s = Scenario::new()
        .battlefield(P0, &[TROSTANI_DISCORDANT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[CONNIVE_CONCOCT])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = resolve_top(
        &half(
            &s,
            &CONNIVE_CONCOCT,
            SplitHalf::Left,
            vec![Target::Object(bears)],
            0,
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = settle(&s);
    assert!(
        s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some(),
        "back to its owner"
    );
}

// ----- Truefire Captain --------------------------------------------------------------------

/// Truefire Captain: "Mentor. Whenever this creature is dealt damage, it deals that much damage to
/// target player."
#[test]
fn truefire_captain_reflects_damage_to_a_player() {
    let s = Scenario::new()
        .battlefield(P0, &[TRUEFIRE_CAPTAIN])
        .hand(P1, &[SHOCK])
        .active_player(P1)
        .mana(P1, ManaType::Red, 1)
        .build();
    let captain = bf(&s, P0, &TRUEFIRE_CAPTAIN);
    let card = s.find_in_hand(P1, &SHOCK).unwrap();
    let s = cast_from(
        &s,
        P1,
        card,
        vec![Target::Object(captain)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = settle(&s);
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = settle(&s);
    assert_eq!(s.player(P1).life, 18);
}

// ----- Underrealm Lich ---------------------------------------------------------------------

/// Underrealm Lich: "If you would draw a card, instead look at the top three cards of your library,
/// then put one into your hand and the rest into your graveyard. Pay 4 life: This creature gains
/// indestructible until end of turn. Tap it."
#[test]
fn underrealm_lich_replaces_draws_with_a_dig() {
    let s = Scenario::new()
        .battlefield(P0, &[UNDERREALM_LICH])
        .hand(P0, &[RADICAL_IDEA])
        .library(P0, &[GRIZZLY_BEARS, HILL_GIANT, SERRA_ANGEL, FOREST])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = settle(&cast(&s, P0, &RADICAL_IDEA, vec![], Payment::from_pool()));
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected the choice, got {:?}", s.pending);
    };
    assert_eq!(candidates.len(), 3);
    let giant = candidates
        .into_iter()
        .find(|id| s.object(*id).unwrap().card.name == "Hill Giant")
        .unwrap();
    let s = choose(&s, P0, vec![giant]);
    assert!(s.find_in_hand(P0, &HILL_GIANT).is_some());
    assert!(in_graveyard(&s, P0, &GRIZZLY_BEARS));
    assert!(in_graveyard(&s, P0, &SERRA_ANGEL));
    assert_eq!(s.player(P0).library.len(), 1);
}

#[test]
fn underrealm_lich_pays_life_for_indestructible_and_taps() {
    let s = Scenario::new().battlefield(P0, &[UNDERREALM_LICH]).build();
    let lich = bf(&s, P0, &UNDERREALM_LICH);
    let i = ability_index(&s, lich, "gains indestructible");
    let s = resolve_top(&activate(&s, P0, lich, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).life, 16);
    assert!(s.has_keyword(lich, Keyword::Indestructible));
    assert!(s.object(lich).unwrap().tapped);
}

// ----- Unmoored Ego ------------------------------------------------------------------------

/// Unmoored Ego: "Choose a card name. Search target opponent's graveyard, hand, and library for up
/// to four cards with that name and exile them. That player shuffles, then draws a card for each
/// card exiled from their hand this way."
#[test]
fn unmoored_ego_exiles_up_to_four_copies_and_refunds_the_hand_ones() {
    let s = Scenario::new()
        .hand(P0, &[UNMOORED_EGO])
        .hand(P1, &[SHOCK, SHOCK, GRIZZLY_BEARS])
        .graveyard(P1, &[SHOCK])
        .library(P1, &[SHOCK, HILL_GIANT, SHOCK, SERRA_ANGEL, FOREST])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &UNMOORED_EGO,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = name(&s, P0, "Shock");
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards {
            candidates, max, ..
        },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected the choice, got {:?}", s.pending);
    };
    assert_eq!(max, 4);
    assert_eq!(candidates.len(), 5);
    // Take four: both from the hand, the graveyard one and one library copy.
    let hand_ones: Vec<ObjectId> = candidates
        .iter()
        .copied()
        .filter(|id| s.player(P1).hand.contains(id))
        .collect();
    assert_eq!(hand_ones.len(), 2);
    let mut chosen = hand_ones;
    chosen.extend(
        candidates
            .iter()
            .copied()
            .filter(|id| !s.player(P1).hand.contains(id))
            .take(2),
    );
    let s = choose(&s, P0, chosen);
    let s = settle(&s);
    assert_eq!(
        s.exile
            .iter()
            .filter(|id| s.object(**id).unwrap().card.name == "Shock")
            .count(),
        4
    );
    // They drew two for the two exiled from their hand.
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.player(P1).hand.len(), 3);
}

// ----- Vraska, Golgari Queen ---------------------------------------------------------------

/// Vraska, Golgari Queen: +2: You may sacrifice another permanent. If you do, you gain 1 life and
/// draw a card. −3: Destroy target nonland permanent with mana value 3 or less. −9: emblem.
#[test]
fn vraska_golgari_queen_plus_two_sacrifices_for_a_card() {
    for (sacrifice, drew) in [(true, 1), (false, 0)] {
        let s = Scenario::new()
            .battlefield(P0, &[VRASKA_GOLGARI_QUEEN, GRIZZLY_BEARS])
            .unknown_library(P0, 3)
            .build();
        let vraska = bf(&s, P0, &VRASKA_GOLGARI_QUEEN);
        let bears = bf(&s, P0, &GRIZZLY_BEARS);
        let s = settle(&walk(
            &s,
            vraska,
            "You may sacrifice another permanent",
            vec![],
        ));
        let s = choose(&s, P0, if sacrifice { vec![bears] } else { vec![] });
        let s = settle(&s);
        assert_eq!(s.player(P0).hand.len(), drew);
        assert_eq!(s.player(P0).life, 20 + drew as i32);
        assert_eq!(
            s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none(),
            sacrifice
        );
        assert_eq!(s.object(vraska).unwrap().counter(&CounterKind::Loyalty), 6);
    }
}

#[test]
fn vraska_golgari_queen_minus_three_destroys_a_cheap_nonland_permanent() {
    let s = Scenario::new()
        .battlefield(P0, &[VRASKA_GOLGARI_QUEEN])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT, PLAINS])
        .build();
    let vraska = bf(&s, P0, &VRASKA_GOLGARI_QUEEN);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let plains = bf(&s, P1, &PLAINS);
    let i = ability_index(&s, vraska, "Destroy target nonland permanent");
    for bad in [giant, plains] {
        assert!(
            activate(
                &s,
                P0,
                vraska,
                i,
                vec![Target::Object(bad)],
                Payment::from_pool()
            )
            .is_err()
        );
    }
    let s = resolve_top(&walk(
        &s,
        vraska,
        "Destroy target nonland permanent",
        vec![Target::Object(bears)],
    ));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
}

#[test]
fn vraska_golgari_queen_emblem_makes_the_damaged_player_lose() {
    let s = Scenario::new()
        .battlefield(P0, &[VRASKA_GOLGARI_QUEEN, GRIZZLY_BEARS])
        .counters(P0, &VRASKA_GOLGARI_QUEEN, CounterKind::Loyalty, 5)
        .unknown_library(P1, 4)
        .build();
    let vraska = bf(&s, P0, &VRASKA_GOLGARI_QUEEN);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&walk(&s, vraska, "emblem", vec![]));
    let s = hit_unblocked(&s, bears);
    let s = settle(&s);
    assert!(!s.player(P1).in_game());
}

// ----- Vraska, Regal Gorgon ----------------------------------------------------------------

#[test]
fn vraska_regal_gorgon_abilities() {
    // +2: a counter and menace on up to one creature.
    let s = Scenario::new()
        .battlefield(P0, &[VRASKA_REGAL_GORGON, GRIZZLY_BEARS])
        .build();
    let vraska = bf(&s, P0, &VRASKA_REGAL_GORGON);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let after = resolve_top(&walk(
        &s,
        vraska,
        "menace until end of turn",
        vec![Target::Object(bears)],
    ));
    assert_eq!(counters(&after, bears), 1);
    assert!(after.has_keyword(bears, Keyword::Menace));
    // Up to one: no target is fine.
    let none = resolve_top(&walk(&s, vraska, "menace until end of turn", vec![]));
    assert_eq!(counters(&none, bears), 0);

    // −3: destroy target creature.
    let s = Scenario::new()
        .battlefield(P0, &[VRASKA_REGAL_GORGON])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let vraska = bf(&s, P0, &VRASKA_REGAL_GORGON);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_top(&walk(
        &s,
        vraska,
        "Destroy target creature",
        vec![Target::Object(angel)],
    ));
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
}

#[test]
fn vraska_regal_gorgon_ultimate_counts_the_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[VRASKA_REGAL_GORGON, GRIZZLY_BEARS, HILL_GIANT])
        .counters(P0, &VRASKA_REGAL_GORGON, CounterKind::Loyalty, 5)
        .graveyard(P0, &[SERRA_ANGEL, AIR_ELEMENTAL, SHOCK])
        .build();
    let vraska = bf(&s, P0, &VRASKA_REGAL_GORGON);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P0, &HILL_GIANT);
    let s = resolve_top(&walk(&s, vraska, "For each creature card", vec![]));
    assert_eq!(counters(&s, bears), 2);
    assert_eq!(counters(&s, giant), 2);
}

// ----- Vraska's Stoneglare -----------------------------------------------------------------

/// Vraska's Stoneglare: "Destroy target creature. You gain life equal to its toughness. You may
/// search your library and/or graveyard for a card named Vraska, Regal Gorgon, ..."
#[test]
fn vraskas_stoneglare_destroys_gains_life_and_may_find_vraska() {
    let s = Scenario::new()
        .hand(P0, &[VRASKAS_STONEGLARE])
        .battlefield(P1, &[SERRA_ANGEL])
        .counters(P1, &SERRA_ANGEL, CounterKind::PlusOnePlusOne, 1)
        .library(P0, &[FOREST, VRASKA_REGAL_GORGON])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_top(&cast(
        &s,
        P0,
        &VRASKAS_STONEGLARE,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    // Its toughness as it last existed: 4 plus the counter.
    assert_eq!(s.player(P0).life, 25);
    let s = option(&s, P0, 1);
    let s = option(&s, P0, 0);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected the search, got {:?}", s.pending);
    };
    let s = choose(&s, P0, candidates);
    assert!(s.find_in_hand(P0, &VRASKA_REGAL_GORGON).is_some());
}

// ----- Response // Resurgence --------------------------------------------------------------

/// Response: "deals 5 damage to target attacking or blocking creature."
#[test]
fn response_hits_only_attacking_or_blocking_creatures() {
    let s = Scenario::new()
        .hand(P0, &[RESPONSE_RESURGENCE])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Red, 2)
        .step(Step::DeclareAttackers)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = attack(&s, P0, &[bears], P1);
    // The Angel isn't in combat.
    assert!(
        half(
            &s,
            &RESPONSE_RESURGENCE,
            SplitHalf::Left,
            vec![Target::Object(angel)],
            0
        )
        .is_err()
    );
    let s = settle(
        &half(
            &s,
            &RESPONSE_RESURGENCE,
            SplitHalf::Left,
            vec![Target::Object(bears)],
            0,
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
}

/// Resurgence: "Creatures you control gain first strike and vigilance until end of turn. After this
/// main phase, there is an additional combat phase followed by an additional main phase."
#[test]
fn resurgence_grants_keywords_and_adds_a_combat_phase() {
    let s = Scenario::new()
        .hand(P0, &[RESPONSE_RESURGENCE])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = resolve_top(&half(&s, &RESPONSE_RESURGENCE, SplitHalf::Right, vec![], 0).unwrap());
    assert!(s.has_keyword(bears, Keyword::FirstStrike) && s.has_keyword(bears, Keyword::Vigilance));
    assert!(!s.has_keyword(giant, Keyword::FirstStrike));
    // Two declare-attackers steps this turn.
    let attackers = |s: &GameState| matches!(s.pending, Some(Decision::DeclareAttackers { .. }));
    let s = advance_until(&s, attackers);
    let s = act(&s, GameAction::declare_attackers(P0, vec![]).build());
    let s = advance_until(&s, |s| attackers(s) || s.turn.step == Step::End);
    assert!(attackers(&s), "the normal combat");
    let _ = act(&s, GameAction::declare_attackers(P0, vec![]).build());
}

// ----- Status // Statue --------------------------------------------------------------------

#[test]
fn status_pumps_and_grants_deathtouch() {
    let s = Scenario::new()
        .hand(P0, &[STATUS_STATUE])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 1)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(
        &half(
            &s,
            &STATUS_STATUE,
            SplitHalf::Left,
            vec![Target::Object(bears)],
            0,
        )
        .unwrap(),
    );
    assert_eq!(pt(&s, bears), (3, 3));
    assert!(s.has_keyword(bears, Keyword::Deathtouch));
}

/// Statue: "Destroy target artifact, creature, or enchantment."
#[test]
fn statue_destroys_an_artifact_creature_or_enchantment_but_not_a_land() {
    let s = Scenario::new()
        .hand(P0, &[STATUS_STATUE])
        .battlefield(P1, &[SOL_RING, GRIZZLY_BEARS, PLAINS])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let plains = bf(&s, P1, &PLAINS);
    assert!(
        half(
            &s,
            &STATUS_STATUE,
            SplitHalf::Right,
            vec![Target::Object(plains)],
            0
        )
        .is_err()
    );
    for card in [SOL_RING, GRIZZLY_BEARS] {
        let target = bf(&s, P1, &card);
        let after = resolve_top(
            &half(
                &s,
                &STATUS_STATUE,
                SplitHalf::Right,
                vec![Target::Object(target)],
                0,
            )
            .unwrap(),
        );
        assert!(after.find_on_battlefield(P1, &card).is_none());
    }
}

/// Etrata, the Silencer: can't be blocked; on combat damage to a player it
/// exiles a creature of theirs with a hit counter and goes back into its
/// owner's library; the third such card exiled makes them lose.
#[test]
fn etrata_the_silencer_exiles_with_hit_counters_and_shuffles_away() {
    let hit = CounterKind::Named("hit".to_string());
    let board = |prior_hits: bool| {
        let mut sc = Scenario::new()
            .battlefield(P0, &[ETRATA_THE_SILENCER])
            .battlefield(P1, &[BIRDS_OF_PARADISE])
            .unknown_library(P0, 3);
        if prior_hits {
            sc = sc
                .exile(P1, &[GRIZZLY_BEARS, LLANOWAR_ELVES])
                .counters(P1, &GRIZZLY_BEARS, hit.clone(), 1)
                .counters(P1, &LLANOWAR_ELVES, hit.clone(), 1);
        }
        sc.build()
    };
    let connect = |s: &GameState| {
        let etrata = bf(s, P0, &ETRATA_THE_SILENCER);
        let birds = bf(s, P1, &BIRDS_OF_PARADISE);
        let s = advance_until(s, |s| {
            matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
        });
        let s = attack(&s, P0, &[etrata], P1);
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::TriggerTargets { .. }))
                || (s.turn.step == Step::CombatDamage && !s.stack.is_empty())
        });
        let s = if s.pending.is_some() {
            choose_targets(&s, P0, vec![Target::Object(birds)])
        } else {
            s
        };
        settle(&s)
    };
    let s = connect(&board(false));
    assert_eq!(s.player(P1).life, 17);
    let birds = exiled(&s, &BIRDS_OF_PARADISE);
    assert_eq!(s.object(birds).unwrap().counter(&hit), 1);
    assert!(s.find_on_battlefield(P0, &ETRATA_THE_SILENCER).is_none());
    assert!(find_in_library(&s, P0, &ETRATA_THE_SILENCER).is_some());
    assert!(s.player(P1).in_game());

    let s = connect(&board(true));
    assert!(
        !s.player(P1).in_game(),
        "a third exiled card with a hit counter"
    );
}

/// Beamsplitter Mage: an instant targeting only it is copied onto another
/// creature its controller controls that the spell could target.
#[test]
fn beamsplitter_mage_copies_a_spell_onto_another_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAMSPLITTER_MAGE, GRIZZLY_BEARS])
        .hand(P0, &[GIANT_GROWTH])
        .mana(P0, ManaType::Green, 1)
        .build();
    let mage = bf(&s, P0, &BEAMSPLITTER_MAGE);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = cast(
        &s,
        P0,
        &GIANT_GROWTH,
        vec![Target::Object(mage)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2, "the trigger");
    let mut s = resolve_top(&s);
    if s.pending.is_some() {
        s = choose(&s, P0, vec![bears]);
    }
    let s = settle(&s);
    assert_eq!(pt(&s, mage), (5, 5));
    assert_eq!(pt(&s, bears), (5, 5));
}

/// With no other creature, nothing is copied.
#[test]
fn beamsplitter_mage_needs_another_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAMSPLITTER_MAGE])
        .hand(P0, &[GIANT_GROWTH])
        .mana(P0, ManaType::Green, 1)
        .build();
    let mage = bf(&s, P0, &BEAMSPLITTER_MAGE);
    let s = cast(
        &s,
        P0,
        &GIANT_GROWTH,
        vec![Target::Object(mage)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 1);
}

// ----- Rulings ------------------------------------------------------------------------------

/// Ruling: an illegal target means Etrata's ability doesn't resolve: no exile, no shuffle.
#[test]
fn etrata_the_silencer_with_an_illegal_target_neither_exiles_nor_shuffles() {
    let s = Scenario::new()
        .battlefield(P0, &[ETRATA_THE_SILENCER])
        .battlefield(P1, &[BIRDS_OF_PARADISE])
        .hand(P0, &[LIGHTNING_BOLT])
        .unknown_library(P0, 3)
        .build();
    let etrata = bf(&s, P0, &ETRATA_THE_SILENCER);
    let birds = bf(&s, P1, &BIRDS_OF_PARADISE);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[etrata], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let mut s = choose_targets(&s, P0, vec![Target::Object(birds)]);
    s.players[0].mana_pool.add(ManaType::Red, 1);
    let s = settle(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(birds)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &BIRDS_OF_PARADISE).is_none());
    assert!(
        s.find_on_battlefield(P0, &ETRATA_THE_SILENCER).is_some(),
        "no shuffle"
    );
    assert!(find_in_library(&s, P0, &ETRATA_THE_SILENCER).is_none());
    assert!(s.exile.is_empty());
}

/// Ruling: an exiled token creature with a hit counter doesn't count toward three.
#[test]
fn etrata_the_silencer_does_not_count_an_exiled_token() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P1, &[ETRATA_THE_SILENCER])
        .hand(P0, &[RAISE_THE_ALARM])
        .exile(P0, &[GRIZZLY_BEARS, LLANOWAR_ELVES])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::Named("hit".to_string()), 1)
        .counters(
            P0,
            &LLANOWAR_ELVES,
            CounterKind::Named("hit".to_string()),
            1,
        )
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .mana(P0, ManaType::White, 2)
        .build();
    let etrata = bf(&s, P1, &ETRATA_THE_SILENCER);
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&cast(
        &s,
        P0,
        &RAISE_THE_ALARM,
        vec![],
        Payment::from_pool(),
    ));
    let tokens = named(&s, P0, "Soldier Token");
    assert_eq!(tokens.len(), 2);
    let mut s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    // Skip any other decision on the way; attack with Etrata.
    s = attack(&s, P1, &[etrata], P0);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let s = settle(&choose_targets(&s, P1, vec![Target::Object(tokens[0])]));
    assert!(s.player(P0).in_game(), "a token isn't a card exiled");
    assert!(find_in_library(&s, P1, &ETRATA_THE_SILENCER).is_some());
}

/// Ruling: if the Mage is an illegal target (or gone) when its ability resolves, the spell is
/// still copied.
#[test]
fn beamsplitter_mage_still_copies_when_the_mage_is_gone() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAMSPLITTER_MAGE, GRIZZLY_BEARS])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[GIANT_GROWTH, RECKLESS_RAGE])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let mage = bf(&s, P0, &BEAMSPLITTER_MAGE);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let s = cast(
        &s,
        P0,
        &GIANT_GROWTH,
        vec![Target::Object(mage)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2, "the trigger");
    let s = cast(
        &s,
        P0,
        &RECKLESS_RAGE,
        vec![Target::Object(lions), Target::Object(mage)],
        Payment::from_pool(),
    );
    let mut s = settle(&s);
    if s.pending.is_some() {
        s = settle(&choose(&s, P0, vec![bears]));
    }
    assert!(s.find_on_battlefield(P0, &BEAMSPLITTER_MAGE).is_none());
    assert_eq!(pt(&s, bears), (5, 5), "the copy resolved on the Bears");
}

/// Ruling: each draw is replaced one at a time, so drawing two digs twice.
#[test]
fn underrealm_lich_digs_twice_for_two_cards() {
    let s = Scenario::new()
        .battlefield(P0, &[UNDERREALM_LICH])
        .hand(P0, &[DIVINATION])
        .library(
            P0,
            &[
                GRIZZLY_BEARS,
                HILL_GIANT,
                SERRA_ANGEL,
                FOREST,
                ISLAND,
                MOUNTAIN,
                PLAINS,
            ],
        )
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = settle(&cast(&s, P0, &DIVINATION, vec![], Payment::from_pool()));
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected the first dig, got {:?}", s.pending);
    };
    assert_eq!(candidates.len(), 3);
    let s = choose(&s, P0, vec![candidates[0]]);
    // Not drawn yet: the second draw looks at the next three.
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected the second dig, got {:?}", s.pending);
    };
    assert_eq!(candidates.len(), 3);
    let s = settle(&choose(&s, P0, vec![candidates[0]]));
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(
        s.player(P0).graveyard.len(),
        4 + 1,
        "four dug, plus Divination"
    );
    assert_eq!(s.player(P0).library.len(), 1);
}

/// Ruling: negative power gains no life (and loses none).
#[test]
fn attendant_of_vraska_with_negative_power_gains_no_life() {
    let s = Scenario::new()
        .battlefield(P0, &[ATTENDANT_OF_VRASKA])
        .attached(P0, &DEAD_WEIGHT, P0, &ATTENDANT_OF_VRASKA)
        .attached(P0, &DEAD_WEIGHT, P0, &ATTENDANT_OF_VRASKA)
        .permanent(P0, test_vraska())
        .build();
    let s = settle(&act(&s, GameAction::pass(P0)));
    assert!(in_graveyard(&s, P0, &ATTENDANT_OF_VRASKA));
    assert_eq!(s.player(P0).life, 20);
}

/// Ruling: an indestructible target survives, but you still gain life equal to its toughness.
#[test]
fn vraskas_stoneglare_on_an_indestructible_creature_still_gains_life() {
    let s = Scenario::new()
        .hand(P0, &[VRASKAS_STONEGLARE])
        .battlefield(P1, &[DARKSTEEL_COLOSSUS])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let colossus = bf(&s, P1, &DARKSTEEL_COLOSSUS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &VRASKAS_STONEGLARE,
        vec![Target::Object(colossus)],
        Payment::from_pool(),
    ));
    let s = if s.pending.is_some() {
        option(&s, P0, 0)
    } else {
        s
    };
    assert!(s.find_on_battlefield(P1, &DARKSTEEL_COLOSSUS).is_some());
    assert_eq!(s.player(P0).life, 31);
}

/// Ruling: the exiled card is castable after Thief of Sanity leaves, but only once.
#[test]
fn thief_of_sanity_card_is_castable_once_after_the_thief_is_gone() {
    let s = Scenario::new()
        .battlefield(P0, &[THIEF_OF_SANITY, PLAINS, PLAINS, PLAINS, PLAINS])
        .hand(P0, &[SHOCK])
        .library(P1, &[GRIZZLY_BEARS, HILL_GIANT, SERRA_ANGEL, FOREST])
        .build();
    let thief = bf(&s, P0, &THIEF_OF_SANITY);
    let s = hit_unblocked(&s, thief);
    let s = resolve_top(&s);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected the choice, got {:?}", s.pending);
    };
    let giant = candidates
        .into_iter()
        .find(|id| s.object(*id).unwrap().card.name == "Hill Giant")
        .unwrap();
    let s = settle(&choose(&s, P0, vec![giant]));
    let mut s = advance_until(&s, |s| {
        s.turn.step == Step::PostcombatMain && s.priority.is_some()
    });
    // The Thief dies; the card stays castable.
    s.players[0].mana_pool.add(ManaType::Red, 1);
    let thief = bf(&s, P0, &THIEF_OF_SANITY);
    let s = settle(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(thief)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &THIEF_OF_SANITY).is_none());
    let giant = exiled(&s, &HILL_GIANT);
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let s = settle(&cast_from(&s, P0, giant, vec![], Payment::tap(&plains)).unwrap());
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some());
    assert!(
        !s.exile
            .iter()
            .any(|id| s.object(*id).is_some_and(|o| o.card.name == "Hill Giant")),
        "it left exile when cast: only once"
    );
}

/// Ruling: a card cast with Mnemonic Betrayal and exiled again is a new object and stays exiled.
#[test]
fn mnemonic_betrayal_leaves_a_recast_card_that_was_exiled_again_in_exile() {
    let s = Scenario::new()
        .hand(P0, &[MNEMONIC_BETRAYAL])
        .graveyard(P1, &[MNEMONIC_BETRAYAL, PLAINS])
        .mana(P0, ManaType::Blue, 3)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 2)
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MNEMONIC_BETRAYAL,
        vec![],
        Payment::from_pool(),
    ));
    let other = exiled(&s, &MNEMONIC_BETRAYAL);
    // Cast the exiled copy ({1}{U}{B}, any type of mana): it exiles itself.
    let s = settle(&cast_from(&s, P0, other, vec![], Payment::from_pool()).unwrap());
    assert!(is_exiled(&s, "Mnemonic Betrayal"));
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = settle(&s);
    assert!(is_exiled(&s, "Mnemonic Betrayal"), "still exiled");
    assert!(in_graveyard(&s, P1, &PLAINS), "the rest went back");
    assert!(!in_graveyard(&s, P1, &MNEMONIC_BETRAYAL));
}

/// Ruling: whether you control a Ral is checked again as the ability resolves.
#[test]
fn rals_staticaster_gets_nothing_if_the_ral_left_before_the_trigger_resolves() {
    let s = Scenario::new()
        .battlefield(P0, &[RALS_STATICASTER, RAL_CALLER_OF_STORMS])
        .hand(P0, &[SHOCK, LIGHTNING_BOLT, LIGHTNING_BOLT])
        .step(Step::DeclareAttackers)
        .mana(P0, ManaType::Red, 2)
        .build();
    let caster = bf(&s, P0, &RALS_STATICASTER);
    let ral = bf(&s, P0, &RAL_CALLER_OF_STORMS);
    let mut s = attack(&s, P0, &[caster], P1);
    assert_eq!(s.stack.len(), 1, "the attack trigger");
    for _ in 0..2 {
        s = cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Object(ral)],
            Payment::from_pool(),
        );
    }
    let s = settle(&s);
    assert!(s.find_on_battlefield(P0, &RAL_CALLER_OF_STORMS).is_none());
    assert_eq!(pt(&s, caster), (3, 3));
}
