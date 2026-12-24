//! Control-changing effects (layer 2, rules 613.1b, 611.2, 613.7-613.8):
//! the latest one that still applies says who controls a permanent, else
//! its default controller (110.2), and what follows from control changing
//! (302.6, 506.4).

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

fn instant(name: &str, targets: Vec<TargetSpec>, effect: Effect) -> CardDefinition {
    CardDefinition::instant(
        OracleId::new(format!("test-{}", name.to_lowercase())),
        name,
        "{0}",
    )
    .spell(targets, effect)
}

fn gain(player: PlayerRef, until_end_of_turn: bool) -> Effect {
    Effect::GainControl {
        what: Objects::Target(0),
        player,
        until_end_of_turn,
    }
}

/// "Gain control of target permanent until end of turn."
fn borrow() -> CardDefinition {
    instant(
        "Borrow",
        vec![TargetSpec::permanent()],
        gain(PlayerRef::Controller, true),
    )
}

/// "Gain control of target permanent."
fn steal() -> CardDefinition {
    instant(
        "Steal",
        vec![TargetSpec::permanent()],
        gain(PlayerRef::Controller, false),
    )
}

/// "Gain control of target permanent until the end of your next turn."
fn lease() -> CardDefinition {
    instant(
        "Lease",
        vec![TargetSpec::permanent()],
        Effect::UntilEndOfYourNextTurn(Box::new(gain(PlayerRef::Controller, true))),
    )
}

/// "Destroy target permanent."
fn wreck() -> CardDefinition {
    instant(
        "Wreck",
        vec![TargetSpec::permanent()],
        Effect::Destroy(Objects::Target(0)),
    )
}

/// "Exchange control of two target permanents."
fn swap() -> CardDefinition {
    instant(
        "Swap",
        vec![TargetSpec::permanent(), TargetSpec::permanent()],
        Effect::ExchangeControl {
            a: Objects::Target(0),
            b: Objects::Target(1),
        },
    )
}

/// "Flash. Enchant permanent. You control enchanted permanent." {0}
fn thrall(name: &str) -> CardDefinition {
    CardDefinition::aura(
        OracleId::new(format!("test-{}", name.to_lowercase())),
        name,
        "{0}",
        ObjectFilter::permanent(),
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(Ability::Static(StaticAbility::GainControlOfAttached))
}

/// "{0}: Gain control of target permanent for as long as [condition]."
fn captor(name: &str, condition: ForAsLongAs) -> CardDefinition {
    CardDefinition::creature(
        OracleId::new(format!("test-{}", name.to_lowercase())),
        name,
        "{1}",
        &[],
        1,
        1,
    )
    .with_ability(Ability::activated(
        vec![Cost::Mana(ManaCost::parse("{0}").unwrap())],
        vec![TargetSpec::permanent()],
        Effect::ForAsLongAs {
            condition,
            effect: Box::new(gain(PlayerRef::Controller, false)),
        },
    ))
}

/// Player 0's main phase; each player has these cards in hand; a Bear Cub
/// of player 1's.
fn table(p0: Vec<CardDefinition>, p1: Vec<CardDefinition>) -> Scenario {
    let mut s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB])
        .unknown_library(P0, 9)
        .unknown_library(P1, 9);
    for c in p0 {
        s = s.card_in_hand(P0, c);
    }
    for c in p1 {
        s = s.card_in_hand(P1, c);
    }
    s
}

fn bear(s: &GameState) -> ObjectId {
    s.find_on_battlefield(P1, &BEAR_CUB).unwrap()
}

fn controller(s: &GameState, id: ObjectId) -> PlayerId {
    s.object(id).unwrap().controller
}

fn with_priority(s: &GameState, player: PlayerId) -> GameState {
    if s.priority == Some(player) {
        s.clone()
    } else {
        act(s, GameAction::pass(s.priority.unwrap()))
    }
}

/// `player` casts their card named `name` and it resolves.
fn play(s: &GameState, player: PlayerId, name: &str, targets: &[ObjectId]) -> GameState {
    let s = with_priority(s, player);
    let card = s.find_in_hand_named(player, name).unwrap();
    let targets = targets.iter().map(|t| Target::Object(*t)).collect();
    resolve_top(&cast_from(&s, player, card, targets, Payment::from_pool()).unwrap())
}

/// Into the next turn's upkeep.
fn next_turn(s: &GameState) -> GameState {
    let now = s.turn.number;
    advance_until(s, |s| s.turn.number > now)
}

/// Rules 611.2a / 613.7: an Aura put on a creature already borrowed keeps
/// it when the temporary effect ends; without the Aura it goes home.
#[test]
fn an_aura_on_a_borrowed_creature_keeps_it() {
    let s = table(vec![borrow(), thrall("Thrall"), wreck()], vec![]).build();
    let bear = bear(&s);
    let s = play(&s, P0, "Borrow", &[bear]);
    let s = play(&s, P0, "Thrall", &[bear]);
    let s = next_turn(&s);
    assert_eq!(controller(&s, bear), P0);
    let aura = s.find_on_battlefield_named(P0, "Thrall").unwrap();
    let s = play(&s, P0, "Wreck", &[aura]);
    assert_eq!(controller(&s, bear), P1);
}

/// The other order: the Aura leaves while the later, temporary effect
/// applies; then that one ends too.
#[test]
fn effects_ending_in_either_order_leave_it_with_its_owner_last() {
    let s = table(vec![borrow(), thrall("Thrall"), wreck()], vec![]).build();
    let bear = bear(&s);
    let s = play(&s, P0, "Thrall", &[bear]);
    let s = play(&s, P0, "Borrow", &[bear]);
    let aura = s.find_on_battlefield_named(P0, "Thrall").unwrap();
    let s = play(&s, P0, "Wreck", &[aura]);
    assert_eq!(controller(&s, bear), P0, "until end of turn");
    assert_eq!(controller(&next_turn(&s), bear), P1);
}

/// Rule 611.2a: with no duration stated it lasts, whatever ends before.
#[test]
fn a_lasting_effect_after_a_temporary_one_stays() {
    let s = table(vec![borrow(), steal()], vec![]).build();
    let bear = bear(&s);
    let s = play(&s, P0, "Borrow", &[bear]);
    let s = play(&s, P0, "Steal", &[bear]);
    assert_eq!(controller(&next_turn(&s), bear), P0);
}

/// Two temporary effects: each ends in its own time.
#[test]
fn two_temporary_effects_end_on_their_own() {
    for order in [["Borrow", "Lease"], ["Lease", "Borrow"]] {
        let s = table(vec![borrow(), lease()], vec![]).build();
        let bear = bear(&s);
        let s = play(&s, P0, order[0], &[bear]);
        let s = play(&s, P0, order[1], &[bear]);
        let s = next_turn(&s);
        assert_eq!(controller(&s, bear), P0, "{order:?}: through turn 2");
        let s = next_turn(&s);
        assert_eq!(controller(&s, bear), P0, "{order:?}: through turn 3");
        let s = next_turn(&s);
        assert_eq!(controller(&s, bear), P1, "{order:?}: over");
    }
}

/// Rules 613.7 / 302.6: the owner borrows it back from an Aura: theirs, and
/// summoning sick, until end of turn, then the Aura's again.
#[test]
fn the_owner_borrows_it_back() {
    let s = table(vec![thrall("Thrall")], vec![borrow(), steal()]).build();
    let bear = bear(&s);
    let s = play(&s, P0, "Thrall", &[bear]);
    let s = next_turn(&s);
    let s = play(&s, P1, "Borrow", &[bear]);
    assert_eq!(controller(&s, bear), P1);
    assert!(s.object(bear).unwrap().summoning_sick);
    let s = next_turn(&s);
    assert_eq!(controller(&s, bear), P0);
    // For good this time: a later effect with no duration.
    let s = play(&s, P1, "Steal", &[bear]);
    assert_eq!(controller(&next_turn(&s), bear), P1);
}

/// Rules 613.7 / 611.2a: gaining control of what you already control is an
/// effect of its own, and changes nothing now (it stays able to attack).
#[test]
fn gaining_control_of_ones_own_creature_lasts_past_a_later_loan() {
    let s = table(vec![borrow()], vec![steal()]).build();
    let bear = bear(&s);
    let s = play(&s, P1, "Steal", &[bear]);
    assert_eq!(controller(&s, bear), P1);
    assert!(!s.object(bear).unwrap().summoning_sick);
    let s = play(&s, P0, "Borrow", &[bear]);
    assert_eq!(controller(&s, bear), P0);
    assert_eq!(controller(&next_turn(&s), bear), P1);
}

/// Rule 701.12b: an exchange is two effects that last, under a temporary
/// one as well as over it.
#[test]
fn an_exchange_and_a_loan() {
    let table = || table(vec![borrow(), swap()], vec![borrow()]).battlefield(P0, &[GRIZZLY_BEARS]);
    let s = table().build();
    let (theirs, mine) = (bear(&s), s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap());
    let s = play(&s, P0, "Swap", &[theirs, mine]);
    assert_eq!(
        (controller(&s, theirs), controller(&s, mine)),
        (P0, P1),
        "exchanged"
    );
    // The other player borrows back what they gave.
    let s = play(&s, P1, "Borrow", &[theirs]);
    assert_eq!(controller(&s, theirs), P1);
    let s = next_turn(&s);
    assert_eq!((controller(&s, theirs), controller(&s, mine)), (P0, P1));

    // Rule 701.12b: both under one player's control: nothing happens, then
    // or as the loan ends.
    let s = table().build();
    let (theirs, mine) = (bear(&s), s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap());
    let s = play(&s, P0, "Borrow", &[theirs]);
    let s = play(&s, P0, "Swap", &[theirs, mine]);
    let s = next_turn(&s);
    assert_eq!((controller(&s, theirs), controller(&s, mine)), (P1, P0));
}

/// Rule 611.2b: "for as long as you control [this]": it ends as the source
/// is itself taken, leaving an earlier effect in force.
#[test]
fn for_as_long_as_you_control_the_source() {
    let s = table(vec![], vec![borrow()])
        .permanent(P0, captor("Captor", ForAsLongAs::YouControlSource))
        .build();
    let bear = bear(&s);
    let captor = s.find_on_battlefield_named(P0, "Captor").unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            captor,
            0,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(controller(&s, bear), P0);
    let s = play(&s, P1, "Borrow", &[captor]);
    assert_eq!(controller(&s, bear), P1, "the duration ended");
    let s = next_turn(&s);
    assert_eq!(controller(&s, captor), P0);
    assert_eq!(controller(&s, bear), P1, "and doesn't start again");
}

/// Rule 611.2b: "for as long as [this] remains tapped", over a loan that
/// ends first: the creature stays until the source untaps.
#[test]
fn for_as_long_as_the_source_remains_tapped() {
    let tapped = ForAsLongAs::Matches {
        what: Objects::This,
        filter: ObjectFilter::permanent().tapped(true),
    };
    let s = table(vec![borrow()], vec![])
        .permanent_tapped(P0, captor("Captor", tapped))
        .build();
    let bear = bear(&s);
    let captor = s.find_on_battlefield_named(P0, "Captor").unwrap();
    let s = play(&s, P0, "Borrow", &[bear]);
    let s = resolve_top(
        &activate(
            &s,
            P0,
            captor,
            0,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let s = next_turn(&s);
    assert_eq!(controller(&s, bear), P0);
    // Player 0's untap step.
    let s = next_turn(&s);
    assert!(!s.object(captor).unwrap().tapped);
    assert_eq!(controller(&s, bear), P1);
}

/// Rule 613.8a: "you control enchanted permanent" depends on an effect that
/// changes who "you" are, whatever the timestamps: taking the Aura takes
/// what it holds, and giving it back gives that back.
#[test]
fn taking_the_aura_takes_what_it_enchants() {
    // By another Aura, that lasts.
    let s = table(vec![thrall("Thrall"), wreck()], vec![thrall("Shackle")]).build();
    let bear = bear(&s);
    let s = play(&s, P0, "Thrall", &[bear]);
    let thrall = s.find_on_battlefield_named(P0, "Thrall").unwrap();
    let s = play(&s, P1, "Shackle", &[thrall]);
    assert_eq!((controller(&s, thrall), controller(&s, bear)), (P1, P1));
    let shackle = s.find_on_battlefield_named(P1, "Shackle").unwrap();
    let s = play(&s, P0, "Wreck", &[shackle]);
    assert_eq!((controller(&s, thrall), controller(&s, bear)), (P0, P0));
    // By a loan.
    let s = table(vec![super::rules_control::thrall("Thrall")], vec![borrow()]).build();
    let bear = self::bear(&s);
    let s = play(&s, P0, "Thrall", &[bear]);
    let thrall = s.find_on_battlefield_named(P0, "Thrall").unwrap();
    let s = play(&s, P1, "Borrow", &[thrall]);
    assert_eq!((controller(&s, thrall), controller(&s, bear)), (P1, P1));
    let s = next_turn(&s);
    assert_eq!((controller(&s, thrall), controller(&s, bear)), (P0, P0));
}

/// Rule 613.6: an Aura that loses all abilities (layer 6) still gives
/// control, which was applied in layer 2.
#[test]
fn an_aura_without_abilities_still_gives_control() {
    let blank = instant(
        "Blank",
        vec![TargetSpec::permanent()],
        Effect::until_end_of_turn(
            Objects::Target(0),
            ContinuousEffectKind::Characteristics(CharacteristicChanges {
                lose_all_abilities: true,
                ..Default::default()
            }),
        ),
    );
    let s = table(vec![thrall("Thrall"), blank], vec![]).build();
    let bear = bear(&s);
    let s = play(&s, P0, "Thrall", &[bear]);
    let thrall = s.find_on_battlefield_named(P0, "Thrall").unwrap();
    let s = play(&s, P0, "Blank", &[thrall]);
    // 303.4d / 704.5m: with no enchant ability it still is attached until
    // it can't legally be.
    assert_eq!(s.object(thrall).map(|_| controller(&s, bear)), Some(P0));
}

/// Rules 110.2b / 400.7a: a creature spell taken for good becomes its
/// taker's permanent; a loan of it ends back with the taker, not with the
/// player who cast it.
#[test]
fn a_taken_spell_stays_taken_as_a_permanent() {
    let hijack = instant(
        "Hijack",
        vec![TargetSpec::spell()],
        gain(PlayerRef::Controller, false),
    );
    let s = table(vec![borrow()], vec![hijack])
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let spell = s.stack[0].source_object();
    let s = play(&s, P1, "Hijack", &[spell]);
    let s = resolve_top(&s);
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = play(&s, P0, "Borrow", &[bears]);
    assert_eq!(controller(&s, bears), P0);
    assert_eq!(controller(&next_turn(&s), bears), P1);
}

/// Rule 506.4: an attacking or blocking creature whose controller changes
/// is removed from combat; an attacker it blocked stays blocked (509.1h).
#[test]
fn changing_control_removes_from_combat() {
    let table = || {
        table(vec![borrow()], vec![borrow()])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .step(Step::DeclareAttackers)
            .build()
    };
    let s = table();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = bear(&s);
    let attacking = attack(&s, P0, &[mine], P1);
    let s = play(&attacking, P1, "Borrow", &[mine]);
    assert!(!s.object(mine).unwrap().in_combat());
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(s.player(P1).life, 20);

    let s = to_declare_blockers(&attacking);
    let s = block(&s, P1, theirs, mine);
    let s = play(&s, P0, "Borrow", &[theirs]);
    assert!(!s.object(theirs).unwrap().in_combat());
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(s.player(P1).life, 20, "still blocked");
    assert_eq!(s.object(theirs).unwrap().damage, 0);
    assert_eq!(s.object(mine).unwrap().damage, 0);
}

/// Rules 506.4 / 506.4c: a planeswalker taken by the attacking player stops
/// being attacked; the creature goes on attacking nothing, may be blocked,
/// and deals no combat damage unblocked, even once the planeswalker is its
/// first controller's again.
#[test]
fn a_taken_planeswalker_is_no_longer_attacked() {
    let s = table(vec![borrow()], vec![borrow()])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .permanent(P1, test_jace())
        .step(Step::DeclareAttackers)
        .build();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = bear(&s);
    let jace = s
        .permanents()
        .find(|o| o.card.types.contains(&CardType::Planeswalker))
        .unwrap()
        .id;
    let loyalty = s.object(jace).unwrap().counter(&CounterKind::Loyalty);
    let s = act(
        &s,
        GameAction::declare_attackers(
            P0,
            vec![AttackDeclaration {
                attacker: mine,
                target: AttackTarget::Planeswalker(jace),
            }],
        )
        .build(),
    );
    let s = play(&s, P0, "Borrow", &[jace]);
    assert_eq!(
        s.object(mine).unwrap().attacking,
        Some(AttackTarget::Nothing {
            defending: P1,
            was_planeswalker: true
        })
    );
    let blocking = to_declare_blockers(&s);
    let blocked = block(&blocking, P1, theirs, mine);
    assert!(blocked.object(mine).unwrap().blocked);
    let s = play(&s, P1, "Borrow", &[jace]);
    assert_eq!(controller(&s, jace), P1);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(
        s.object(jace).unwrap().counter(&CounterKind::Loyalty),
        loyalty
    );
    assert_eq!(s.player(P1).life, 20);
}

/// Rule 508.5: once an attacker has been removed from combat, its defending
/// player is still the one it attacked.
#[test]
fn a_taken_attackers_defending_player_is_the_one_it_attacked() {
    let raider = CardDefinition::creature(OracleId::new("test-raider"), "Raider", "{1}", &[], 1, 1)
        .with_ability(Ability::triggered(
            Trigger::attacks(ObjectFilter::attached_self()),
            vec![],
            Effect::LoseLife {
                player: PlayerRef::DefendingPlayer,
                amount: Amount::Fixed(3),
            },
        ));
    let s = table(vec![], vec![borrow()])
        .permanent(P0, raider)
        .step(Step::DeclareAttackers)
        .build();
    let raider = s.find_on_battlefield_named(P0, "Raider").unwrap();
    let s = attack(&s, P0, &[raider], P1);
    let s = play(&s, P1, "Borrow", &[raider]);
    let s = resolve_top(&s);
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 17));
}

/// Rules 702.26e-f: an effect that ends while the creature is phased out no
/// longer applies once it phases in; an Aura phased out with it goes on.
#[test]
fn a_loan_that_ends_while_phased_out() {
    let vanish = || {
        instant(
            "Vanish",
            vec![TargetSpec::permanent()],
            Effect::phase_out(Objects::Target(0)),
        )
    };
    let s = table(vec![borrow(), vanish()], vec![]).build();
    let bear = bear(&s);
    let s = play(&s, P0, "Borrow", &[bear]);
    let s = play(&s, P0, "Vanish", &[bear]);
    let s = next_turn(&s);
    assert_eq!(s.object(bear).unwrap().zone, Zone::PhasedOut);
    let s = next_turn(&s);
    assert_eq!(s.object(bear).unwrap().zone, Zone::Battlefield);
    assert_eq!(controller(&s, bear), P1);

    let s = table(vec![thrall("Thrall"), vanish()], vec![]).build();
    let bear = self::bear(&s);
    let s = play(&s, P0, "Thrall", &[bear]);
    // The Aura alone phases out: it does nothing meanwhile (702.26b).
    let thrall = s.find_on_battlefield_named(P0, "Thrall").unwrap();
    let alone = play(&s, P0, "Vanish", &[thrall]);
    assert_eq!(controller(&alone, bear), P1);
    let alone = next_turn(&next_turn(&alone));
    assert_eq!(controller(&alone, bear), P0);
    let s = play(&s, P0, "Vanish", &[bear]);
    let s = next_turn(&next_turn(&s));
    assert_eq!(s.object(bear).unwrap().zone, Zone::Battlefield);
    assert_eq!(controller(&s, bear), P0);
}

/// Rules 613.2a / 613.7: copy effects end the same way: a later one that
/// lasts isn't undone as an earlier, temporary one ends.
#[test]
fn a_lasting_copy_effect_after_a_temporary_one_stays() {
    let mimic = |name: &str, until_end_of_turn| {
        instant(
            name,
            vec![TargetSpec::creature(), TargetSpec::creature()],
            Effect::BecomeCopy {
                what: Objects::Target(0),
                of: Objects::Target(1),
                except: CopyExceptions::default(),
                keep_this_ability: false,
                until_end_of_turn,
            },
        )
    };
    let s = table(vec![mimic("Mimic", true), mimic("Mold", false)], vec![])
        .battlefield(P0, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
        .build();
    let id = bear(&s);
    let grizzly = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let name = |s: &GameState| s.characteristics(id).unwrap().name;
    let own = name(&s);
    let lasting = play(&s, P0, "Mimic", &[id, lions]);
    let lasting = play(&lasting, P0, "Mold", &[id, grizzly]);
    assert_eq!(name(&next_turn(&lasting)), "Grizzly Bears");
    let under = play(&s, P0, "Mold", &[id, grizzly]);
    let under = play(&under, P0, "Mimic", &[id, lions]);
    assert_eq!(name(&under), "Savannah Lions");
    assert_eq!(name(&next_turn(&under)), "Grizzly Bears");
    let s = next_turn(&play(&s, P0, "Mimic", &[id, lions]));
    assert_eq!(name(&s), own);
}

/// Rule 701.12b: "those players exchange control of those creatures": each
/// player's change hands at once, however many there are; 701.12a: if they
/// aren't one player's and another's, none do.
#[test]
fn several_permanents_are_exchanged_at_once() {
    let swap = |b: ObjectFilter| {
        instant(
            "Swap",
            vec![],
            Effect::ExchangeControl {
                a: Objects::Matching(ObjectFilter::creature().you_control()),
                b: Objects::Matching(b),
            },
        )
    };
    let position = |b: ObjectFilter| {
        let creature = |name: &str| {
            CardDefinition::creature(
                OracleId::new(format!("test-{name}")),
                name,
                "{0}",
                &[],
                1,
                1,
            )
        };
        Scenario::new()
            .permanent(P0, creature("One"))
            .permanent(P0, creature("Two"))
            .permanent(P1, creature("Three"))
            .permanent(P1, creature("Four"))
            .card_in_hand(P0, swap(b))
            .build()
    };
    let names = ["One", "Two", "Three", "Four"];
    let s = position(ObjectFilter::creature().opponent_controls());
    let s = play(&s, P0, "Swap", &[]);
    let of = |s: &GameState, p| names.map(|n| s.find_on_battlefield_named(p, n).is_some());
    assert_eq!(of(&s, P0), [false, false, true, true]);
    assert_eq!(of(&s, P1), [true, true, false, false]);
    let s = play(&position(ObjectFilter::creature()), P0, "Swap", &[]);
    assert_eq!(of(&s, P0), [true, true, false, false], "not one player's");
}

/// Rule 101.2: "as long as this is untapped, other players can't gain
/// control of artifacts you control": an effect giving control does nothing,
/// and an exchange (701.12a) doesn't happen at all.
#[test]
fn a_permanent_others_cant_gain_control_of_stays_whose_it_is() {
    let guard = CardDefinition::creature(
        OracleId::new("test-guard"),
        "Guard",
        "{0}",
        &["Beast"],
        2,
        4,
    )
    .with_ability(Ability::as_long_as(
        Condition::Matches {
            what: Objects::This,
            filter: ObjectFilter::permanent().tapped(false),
        },
        StaticAbility::CantGainControl {
            what: ObjectFilter::creature().other().you_control(),
            who: Who::Opponent,
        },
    ));
    let position = |tapped: bool| {
        let s = Scenario::new()
            .active_player(P1)
            .battlefield(P0, &[BEAR_CUB])
            .card_in_hand(P1, steal());
        match tapped {
            true => s.permanent_tapped(P0, guard.clone()),
            false => s.permanent(P0, guard.clone()),
        }
        .build()
    };
    for tapped in [false, true] {
        let s = position(tapped);
        let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
        let card = s.find_in_hand_named(P1, "Steal").unwrap();
        let s = cast_from(
            &s,
            P1,
            card,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap();
        let s = resolve_top(&s);
        let controller = s.object(bear).unwrap().controller;
        assert_eq!(controller, if tapped { P1 } else { P0 });
    }
    // The guard itself can be taken.
    let s = position(false);
    let it = s.find_on_battlefield_named(P0, "Guard").unwrap();
    let card = s.find_in_hand_named(P1, "Steal").unwrap();
    let s = cast_from(&s, P1, card, vec![Target::Object(it)], Payment::from_pool()).unwrap();
    assert_eq!(resolve_top(&s).object(it).unwrap().controller, P1);
}

/// Rules 601.2a / 112.2: "if you cast it" is asked of the controller of
/// the ability. A player who gained control of the spell didn't cast it; it
/// was still cast (601.2i), though not from that player's hand.
#[test]
fn a_spell_taken_on_the_stack_wasnt_cast_by_its_new_controller() {
    let hijack = instant(
        "Hijack",
        vec![TargetSpec::spell()],
        gain(PlayerRef::Controller, false),
    );
    let conditions = || {
        [
            (Condition::YouCastIt, 1),
            (Condition::CastFromHand, 10),
            (Condition::WasCast, 100),
            (
                Condition::WhenCast(Box::new(Condition::DuringStep(Step::PrecombatMain))),
                1000,
            ),
        ]
    };
    let gains = |(c, n): (Condition, i32)| Effect::when(c, Effect::gain_life(n));
    let spell = instant(
        "Tally",
        vec![],
        Effect::seq(conditions().into_iter().map(gains).collect()),
    );
    // The intervening "if" of an enters ability, and "enters with" counters.
    let mut creature = CardDefinition::creature(
        OracleId::new("test-tallier"),
        "Tallier",
        "{0}",
        &["Bear"],
        2,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Fixed(1),
        condition: Some(Condition::CastFromHand),
    }));
    for (c, n) in conditions() {
        creature = creature.with_ability(Ability::triggered_if(
            Trigger::this_enters(),
            c,
            vec![],
            Effect::gain_life(n),
        ));
    }
    for card in [spell, creature] {
        let name = card.name.clone();
        for (taken, gained) in [(false, 1111), (true, 100)] {
            let s = table(vec![card.clone()], vec![hijack.clone()]).build();
            let id = s.find_in_hand_named(P0, &name).unwrap();
            let mut s = cast_from(&s, P0, id, vec![], Payment::default()).unwrap();
            if taken {
                let spell = s.stack[0].source_object();
                s = play(&s, P1, "Hijack", &[spell]);
            }
            while !s.stack.is_empty() {
                s = resolve_top(&s);
            }
            let who = if taken { P1 } else { P0 };
            assert_eq!(s.player(who).life, 20 + gained, "{name}, taken: {taken}");
            if let Some(id) = s.find_on_battlefield_named(who, &name) {
                let counters = s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne);
                assert_eq!(counters, u32::from(!taken));
            }
        }
    }
}

/// Rules 707.10 / 707.10f: a copy of a spell, and the token a copy of a
/// permanent spell becomes, weren't cast, from a hand or anywhere.
#[test]
fn a_copy_of_a_spell_wasnt_cast() {
    let not = |c: Condition| Condition::Not(Box::new(c));
    let mut card = CardDefinition::creature(
        OracleId::new("test-tallier"),
        "Tallier",
        "{0}",
        &["Bear"],
        2,
        2,
    );
    for (c, n) in [
        (Condition::YouCastIt, 1),
        (Condition::CastFromHand, 10),
        (Condition::WasCast, 100),
        (not(Condition::YouCastIt), 1000),
        (not(Condition::CastFromHand), 10000),
        (not(Condition::WasCast), 100000),
    ] {
        card = card.with_ability(Ability::triggered_if(
            Trigger::this_enters(),
            c,
            vec![],
            Effect::gain_life(n),
        ));
    }
    let twin = instant(
        "Twin",
        vec![TargetSpec::spell()],
        Effect::copy_spell(Objects::Target(0)),
    );
    let s = table(vec![card, twin], vec![]).build();
    let id = s.find_in_hand_named(P0, "Tallier").unwrap();
    let s = cast_from(&s, P0, id, vec![], Payment::default()).unwrap();
    let spell = s.stack[0].source_object();
    let mut s = play(&s, P0, "Twin", &[spell]);
    assert_eq!(s.stack.len(), 2);
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    assert_eq!(s.player(P0).life, 20 + 111 + 111000);
}

/// Rule 608.2c: "you may have that player gain control of this. If you do":
/// what changed control has the name the instruction was given.
#[test]
fn gaining_control_names_what_was_gained() {
    let lend = CardDefinition::sorcery(OracleId::new("test-lend"), "Test Lend", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::Optional {
                effect: Box::new(
                    Effect::GainControl {
                        what: Objects::Target(0),
                        player: PlayerRef::EachOpponent,
                        until_end_of_turn: true,
                    }
                    .named("lent"),
                ),
            },
            Effect::when(
                Condition::Matches {
                    what: Objects::named("lent"),
                    filter: ObjectFilter::in_zone(FilterZone::Any),
                },
                Effect::gain_life(1),
            ),
        ]),
    );
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .card_in_hand(P0, lend)
        .build();
    let (card, cub) = (
        s.find_in_hand_named(P0, "Test Lend").unwrap(),
        bf(&s, P0, &BEAR_CUB),
    );
    let cast = cast_from(&s, P0, card, vec![Target::Object(cub)], Payment::default());
    let asked = resolve_top(&cast.unwrap());
    let after = |n| {
        let s = option(&asked, P0, n);
        (s.object(cub).unwrap().controller, s.player(P0).life)
    };
    assert_eq!(after(1), (P1, 21));
    assert_eq!(after(0), (P0, 20));
}
