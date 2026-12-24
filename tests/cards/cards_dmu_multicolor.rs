//! Behaviour tests for the multicolored Dominaria United (DMU) cards: each
//! test casts, activates, triggers or attacks with the card and checks the
//! result against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::cards::{token, token_ids};
use mtg_engine::*;

/// Ivy, Gleeful Spellthief: "Flying. Whenever a player casts a spell that
/// targets only a single creature other than Ivy, you may copy that spell.
/// The copy targets Ivy."
#[test]
fn ivy_steals_a_copy_of_single_creature_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[IVY_GLEEFUL_SPELLTHIEF])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let ivy = s.find_on_battlefield(P0, &IVY_GLEEFUL_SPELLTHIEF).unwrap();
    assert!(s.has_keyword(ivy, Keyword::Flying));
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    // "You may": yes.
    let yes = option(&s, P0, 1);
    assert_eq!(yes.stack.len(), 2, "the copy above the original");
    assert_eq!(yes.stack[1].targets, vec![Target::Object(ivy)]);
    let yes = resolve_top(&yes);
    assert!(
        yes.find_in_graveyard(P0, &IVY_GLEEFUL_SPELLTHIEF).is_some(),
        "the copy hit Ivy"
    );
    let no = option(&s, P0, 0);
    assert_eq!(no.stack.len(), 1);

    // A spell targeting a player doesn't trigger it.
    let s = Scenario::new()
        .battlefield(P0, &[IVY_GLEEFUL_SPELLTHIEF])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 1);
}

/// Ivy (ruling; rule 707.10e): if Ivy isn't a legal target for the copy, no
/// copy is created — "target creature an opponent controls" copied by
/// Ivy's controller can't target Ivy.
#[test]
fn ivy_makes_no_copy_when_it_isnt_a_legal_target() {
    let strike = CardDefinition::instant(OracleId::new("test-strike"), "Test Strike", "{0}").spell(
        vec![TargetSpec::object(
            ObjectFilter::creature().opponent_controls(),
        )],
        Effect::damage(2, 0),
    );
    let s = Scenario::new()
        .battlefield(P0, &[IVY_GLEEFUL_SPELLTHIEF])
        .battlefield(P1, &[HILL_GIANT])
        .card_in_hand(P0, strike)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let card = s.find_in_hand_named(P0, "Test Strike").unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            card,
            vec![Target::Object(giant)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let s = option(&s, P0, 1);
    assert_eq!(s.stack.len(), 1, "no copy");
    assert_eq!(s.stack[0].targets, vec![Target::Object(giant)]);
}

// ----- Helpers ---------------------------------------------------------------

fn on_bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn plus_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn loyalty_of(s: &GameState, card: &OracleId) -> u32 {
    s.object(on_bf(s, P0, card))
        .unwrap()
        .counter(&CounterKind::Loyalty)
}

/// Activates the loyalty ability of P0's planeswalker whose text contains
/// `fragment` and puts it on the stack.
fn walker(s: &GameState, card: &OracleId, fragment: &str, targets: Vec<Target>) -> GameState {
    let id = on_bf(s, P0, card);
    let i = ability_index(s, id, fragment);
    activate(s, P0, id, i, targets, Payment::from_pool()).unwrap()
}

/// The permanents `p` controls with this name (tokens).
fn named(s: &GameState, p: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == p && o.card.name == name)
        .map(|o| o.id)
        .collect()
}

/// Whether P0's hand holds `card`.
fn in_hand(s: &GameState, card: &OracleId) -> bool {
    s.find_in_hand(P0, card).is_some()
}

// ----- Ajani, Sleeper Agent --------------------------------------------------

/// Ajani, Sleeper Agent +1: "Reveal the top card of your library. If it's a
/// creature or planeswalker card, put it into your hand."
#[test]
fn ajani_sleeper_agent_plus_one_takes_a_creature_or_planeswalker() {
    let creature = Scenario::new()
        .battlefield(P0, &[AJANI_SLEEPER_AGENT])
        .library(P0, &[BEAR_CUB, FOREST])
        .build();
    let s = resolve_top(&walker(&creature, &AJANI_SLEEPER_AGENT, "+1:", vec![]));
    assert!(in_hand(&s, &BEAR_CUB));
    assert_eq!(loyalty_of(&s, &AJANI_SLEEPER_AGENT), 5);
    assert!(s.pending.is_none(), "no choice: {:?}", s.pending);

    let walker_on_top = Scenario::new()
        .battlefield(P0, &[AJANI_SLEEPER_AGENT])
        .library(P0, &[AJANI_STEADFAST, FOREST])
        .build();
    let s = resolve_top(&walker(&walker_on_top, &AJANI_SLEEPER_AGENT, "+1:", vec![]));
    assert!(in_hand(&s, &AJANI_STEADFAST));
}

/// Ajani, Sleeper Agent +1: "Otherwise, you may put it on the bottom of your
/// library."
#[test]
fn ajani_sleeper_agent_plus_one_may_bottom_a_noncreature() {
    let s = Scenario::new()
        .battlefield(P0, &[AJANI_SLEEPER_AGENT])
        .library(P0, &[FOREST, BEAR_CUB])
        .build();
    let s = resolve_top(&walker(&s, &AJANI_SLEEPER_AGENT, "+1:", vec![]));
    assert!(s.pending.is_some(), "asks whether to bottom it");
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let bottom = option(&s, P0, 1);
    assert_eq!(bottom.player(P0).library.last(), Some(&forest));
    assert!(!in_hand(&bottom, &FOREST));
    let keep = option(&s, P0, 0);
    assert_eq!(keep.player(P0).library.first(), Some(&forest));
}

/// Ajani, Sleeper Agent −3: "Distribute three +1/+1 counters among up to
/// three target creatures. They gain vigilance until end of turn."
#[test]
fn ajani_sleeper_agent_minus_three_distributes_counters_and_vigilance() {
    let s = Scenario::new()
        .battlefield(P0, &[AJANI_SLEEPER_AGENT, BEAR_CUB, SAVANNAH_LIONS])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let cub = on_bf(&s, P0, &BEAR_CUB);
    let lions = on_bf(&s, P0, &SAVANNAH_LIONS);
    let giant = on_bf(&s, P1, &HILL_GIANT);
    let split = resolve_top(&walker(
        &s,
        &AJANI_SLEEPER_AGENT,
        "−3:",
        vec![
            Target::Object(cub),
            Target::Object(cub),
            Target::Object(lions),
        ],
    ));
    assert_eq!(
        (plus_counters(&split, cub), plus_counters(&split, lions)),
        (2, 1)
    );
    assert!(split.has_keyword(cub, Keyword::Vigilance));
    assert!(split.has_keyword(lions, Keyword::Vigilance));
    assert_eq!(loyalty_of(&split, &AJANI_SLEEPER_AGENT), 1);
    // Any creature, an opponent's too.
    let theirs = resolve_top(&walker(
        &s,
        &AJANI_SLEEPER_AGENT,
        "−3:",
        vec![
            Target::Object(giant),
            Target::Object(giant),
            Target::Object(giant),
        ],
    ));
    assert_eq!(plus_counters(&theirs, giant), 3);
    // Up to three: none is legal.
    let none = resolve_top(&walker(&s, &AJANI_SLEEPER_AGENT, "−3:", vec![]));
    assert_eq!(plus_counters(&none, cub), 0);
}

/// Ajani, Sleeper Agent −6: "You get an emblem with 'Whenever you cast a
/// creature or planeswalker spell, target opponent gets two poison
/// counters.'"
#[test]
fn ajani_sleeper_agent_emblem_poisons_on_creature_and_planeswalker_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[AJANI_SLEEPER_AGENT])
        .counters(P0, &AJANI_SLEEPER_AGENT, CounterKind::Loyalty, 2)
        .hand(P0, &[BEAR_CUB, SHOCK])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_top(&walker(&s, &AJANI_SLEEPER_AGENT, "−6:", vec![]));
    assert!(
        s.find_on_battlefield(P0, &AJANI_SLEEPER_AGENT).is_none(),
        "0 loyalty"
    );
    assert_eq!(s.player(P1).poison(), 0);
    // A noncreature spell doesn't trigger it.
    let shock = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(shock.stack.len(), 1);
    // A creature spell does: the opponent is the only legal target.
    let cast_cub = cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool());
    let cast_cub = if matches!(cast_cub.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&cast_cub, P0, vec![Target::Player(P1)])
    } else {
        cast_cub
    };
    let done = resolve_top(&cast_cub);
    assert_eq!(done.player(P1).poison(), 2);
    assert_eq!(done.player(P0).poison(), 0);
}

/// Ajani, Sleeper Agent: Compleated — the {G/W/P} symbol paid with life
/// enters it with two fewer loyalty counters.
#[test]
fn ajani_sleeper_agent_compleated_enters_with_two_fewer_loyalty() {
    let cast_ajani = |life: u32, green: u32| {
        let s = Scenario::new()
            .hand(P0, &[AJANI_SLEEPER_AGENT])
            .mana(P0, ManaType::Green, green)
            .mana(P0, ManaType::White, 1)
            .build();
        let paid = Payment {
            phyrexian_life: life,
            ..Payment::from_pool()
        };
        resolve_top(&cast(&s, P0, &AJANI_SLEEPER_AGENT, vec![], paid))
    };
    let mana = cast_ajani(0, 3);
    assert_eq!(loyalty_of(&mana, &AJANI_SLEEPER_AGENT), 4);
    // {1}{G}{W} from mana and 2 life for the hybrid symbol.
    let life = cast_ajani(1, 2);
    assert_eq!(life.player(P0).life, 18);
    assert_eq!(loyalty_of(&life, &AJANI_SLEEPER_AGENT), 2);
}

// ----- Aron, Benalia's Ruin --------------------------------------------------

/// Aron, Benalia's Ruin: "Menace" and "{W}{B}, {T}, Sacrifice another
/// creature: Put a +1/+1 counter on each creature you control."
#[test]
fn aron_benalias_ruin_sacrifices_another_creature_for_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[ARON_BENALIAS_RUIN, BEAR_CUB, SAVANNAH_LIONS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Black, 1)
        .build();
    let aron = on_bf(&s, P0, &ARON_BENALIAS_RUIN);
    let cub = on_bf(&s, P0, &BEAR_CUB);
    let lions = on_bf(&s, P0, &SAVANNAH_LIONS);
    assert!(s.has_keyword(aron, Keyword::Menace));
    let i = ability_index(&s, aron, "Sacrifice another creature");
    let paid = |victim: ObjectId| Payment {
        additional: vec![AdditionalCost::Sacrifice(victim)],
        ..Payment::from_pool()
    };
    // It can't sacrifice itself.
    assert!(activate(&s, P0, aron, i, vec![], paid(aron)).is_err());
    let after = resolve_top(&activate(&s, P0, aron, i, vec![], paid(cub)).unwrap());
    assert!(after.object(cub).is_none(), "sacrificed");
    assert_eq!(plus_counters(&after, aron), 1);
    assert_eq!(plus_counters(&after, lions), 1);
    assert_eq!(
        plus_counters(&after, on_bf(&after, P1, &HILL_GIANT)),
        0,
        "only your creatures"
    );
    assert!(after.object(aron).unwrap().tapped);
}

// ----- Astor, Bearer of Blades -----------------------------------------------

/// Astor, Bearer of Blades: "When Astor enters, look at the top seven cards
/// of your library. You may reveal an Equipment or Vehicle card from among
/// them and put it into your hand. Put the rest on the bottom of your
/// library in a random order."
#[test]
fn astor_bearer_of_blades_finds_an_equipment_or_vehicle() {
    let build = || {
        Scenario::new()
            .hand(P0, &[ASTOR_BEARER_OF_BLADES])
            .library(
                P0,
                &[
                    FOREST,
                    BEAR_CUB,
                    ADVENTURERS_AIRSHIP,
                    FOREST,
                    FOREST,
                    FOREST,
                    FOREST,
                    DWARVEN_MATTOCK,
                ],
            )
            .mana(P0, ManaType::Red, 2)
            .mana(P0, ManaType::White, 2)
            .build()
    };
    let s = build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ASTOR_BEARER_OF_BLADES,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let airship = find_in_library(&s, P0, &ADVENTURERS_AIRSHIP).unwrap();
    // The eighth card isn't among the top seven.
    let s = choose(&s, P0, vec![airship]);
    assert!(in_hand(&s, &ADVENTURERS_AIRSHIP));
    assert_eq!(s.player(P0).library.len(), 7);
    assert!(
        find_in_library(&s, P0, &DWARVEN_MATTOCK).is_some(),
        "outside the top seven"
    );
    // Declining puts all seven on the bottom.
    let s = build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ASTOR_BEARER_OF_BLADES,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![]);
    assert!(!in_hand(&s, &ADVENTURERS_AIRSHIP));
    assert_eq!(s.player(P0).library.len(), 8);
}

/// Astor, Bearer of Blades: "Equipment you control have equip {1}." and
/// "Vehicles you control have crew 1."
#[test]
fn astor_bearer_of_blades_grants_equip_one_and_crew_one() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                ASTOR_BEARER_OF_BLADES,
                DWARVEN_MATTOCK,
                ADVENTURERS_AIRSHIP,
                BEAR_CUB,
            ],
        )
        .battlefield(P1, &[SOL_RING])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let mattock = on_bf(&s, P0, &DWARVEN_MATTOCK);
    let astor = on_bf(&s, P0, &ASTOR_BEARER_OF_BLADES);
    let equip_one = s
        .abilities_of(mattock)
        .iter()
        .position(|a| matches!(a, Ability::Equip(c) if c.mana_value() == 1))
        .expect("equip {1}");
    let s2 = resolve_top(
        &activate(
            &s,
            P0,
            mattock,
            equip_one,
            vec![Target::Object(astor)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s2.object(mattock).unwrap().attached_to, Some(astor));
    // Only your Equipment.
    let theirs = Scenario::new()
        .battlefield(P0, &[ASTOR_BEARER_OF_BLADES])
        .battlefield(P1, &[DWARVEN_MATTOCK])
        .build();
    let mattock = on_bf(&theirs, P1, &DWARVEN_MATTOCK);
    assert!(
        !theirs
            .abilities_of(mattock)
            .iter()
            .any(|a| matches!(a, Ability::Equip(c) if c.mana_value() == 1)),
        "not an opponent's Equipment"
    );
    // Crew 1: a creature with power 1 crews the Airship (crew 2 alone
    // would need power 2).
    let crew = Scenario::new()
        .battlefield(
            P0,
            &[
                ASTOR_BEARER_OF_BLADES,
                ADVENTURERS_AIRSHIP,
                RAFF_WEATHERLIGHT_STALWART,
            ],
        )
        .build();
    let airship = on_bf(&crew, P0, &ADVENTURERS_AIRSHIP);
    let raff = on_bf(&crew, P0, &RAFF_WEATHERLIGHT_STALWART);
    let i = ability_index(&crew, airship, "Crew 1");
    let paid = Payment {
        additional: vec![AdditionalCost::Tap(vec![raff])],
        ..Payment::from_pool()
    };
    let crewed = resolve_top(&activate(&crew, P0, airship, i, vec![], paid).unwrap());
    assert!(
        crewed
            .characteristics(airship)
            .unwrap()
            .types
            .contains(&CardType::Creature)
    );
    // Without Astor a power-1 creature can't crew it.
    let alone = Scenario::new()
        .battlefield(P0, &[ADVENTURERS_AIRSHIP, RAFF_WEATHERLIGHT_STALWART])
        .build();
    let airship = on_bf(&alone, P0, &ADVENTURERS_AIRSHIP);
    let raff = on_bf(&alone, P0, &RAFF_WEATHERLIGHT_STALWART);
    let i = ability_index(&alone, airship, "Crew");
    let paid = Payment {
        additional: vec![AdditionalCost::Tap(vec![raff])],
        ..Payment::from_pool()
    };
    assert!(activate(&alone, P0, airship, i, vec![], paid).is_err());
}

// ----- Bortuk Bonerattle -----------------------------------------------------

/// Bortuk Bonerattle: "Domain — When Bortuk Bonerattle enters, if you cast
/// it, choose target creature card in your graveyard. Return that card to the
/// battlefield if its mana value is less than or equal to the number of basic
/// land types among lands you control. Otherwise, put it into your hand."
#[test]
fn bortuk_bonerattle_returns_cheap_creatures_and_hands_back_expensive_ones() {
    let run = |lands: &[OracleId], victim: OracleId| {
        let s = Scenario::new()
            .hand(P0, &[BORTUK_BONERATTLE])
            .battlefield(P0, lands)
            .graveyard(P0, std::slice::from_ref(&victim))
            .mana(P0, ManaType::Black, 1)
            .mana(P0, ManaType::Green, 1)
            .mana(P0, ManaType::Colorless, 4)
            .build();
        let target = s.find_in_graveyard(P0, &victim).unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &BORTUK_BONERATTLE,
            vec![],
            Payment::from_pool(),
        ));
        let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
            choose_targets(&s, P0, vec![Target::Object(target)])
        } else {
            s
        };
        resolve_top(&s)
    };
    // Bear Cub (mana value 2) with two basic land types: returned.
    let back = run(&[FOREST, SWAMP], BEAR_CUB);
    assert!(back.find_on_battlefield(P0, &BEAR_CUB).is_some());
    // One basic land type: it goes to hand instead.
    let hand = run(&[FOREST, FOREST], BEAR_CUB);
    assert!(in_hand(&hand, &BEAR_CUB));
    assert!(hand.find_on_battlefield(P0, &BEAR_CUB).is_none());
}

/// Bortuk Bonerattle: "if you cast it": put onto the battlefield by another
/// effect (Garruk, Caller of Beasts' -3) it does nothing.
#[test]
fn bortuk_bonerattle_does_nothing_unless_cast() {
    let s = Scenario::new()
        .battlefield(P0, &[GARRUK_CALLER_OF_BEASTS, FOREST, SWAMP])
        .hand(P0, &[BORTUK_BONERATTLE])
        .graveyard(P0, &[BEAR_CUB])
        .build();
    let s = resolve_top(&walker(&s, &GARRUK_CALLER_OF_BEASTS, "−3:", vec![]));
    let bortuk = s.find_in_hand(P0, &BORTUK_BONERATTLE).unwrap();
    let s = choose(&s, P0, vec![bortuk]);
    assert!(s.find_on_battlefield(P0, &BORTUK_BONERATTLE).is_some());
    assert!(s.stack.is_empty(), "no trigger: {:?}", s.stack);
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
}

// ----- Elas il-Kor, Sadistic Pilgrim -----------------------------------------

/// Elas il-Kor: "Whenever another creature you control enters, you gain 1
/// life."
#[test]
fn elas_il_kor_gains_life_when_another_creature_you_control_enters() {
    let s = Scenario::new()
        .battlefield(P0, &[ELAS_IL_KOR_SADISTIC_PILGRIM])
        .hand(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 21);
    // Another player's creature, or Elas itself, doesn't trigger it.
    let s = Scenario::new()
        .battlefield(P0, &[ELAS_IL_KOR_SADISTIC_PILGRIM])
        .active_player(P1)
        .hand(P1, &[BEAR_CUB])
        .battlefield(P1, &[FOREST, FOREST])
        .build();
    let s = resolve_top(&cast(
        &s,
        P1,
        &BEAR_CUB,
        vec![],
        Payment::tap(&[
            s.find_on_battlefield(P1, &FOREST).unwrap(),
            s.find_all_on_battlefield(P1, &FOREST)[1],
        ]),
    ));
    assert_eq!(s.player(P0).life, 20);
    assert_eq!(s.player(P1).life, 20);
}

/// Elas il-Kor: "Whenever another creature you control dies, each opponent
/// loses 1 life."
#[test]
fn elas_il_kor_drains_when_another_creature_you_control_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[ELAS_IL_KOR_SADISTIC_PILGRIM, BEAR_CUB])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[LIGHTNING_BOLT, SHOCK])
        .mana(P0, ManaType::Red, 2)
        .build();
    let cub = on_bf(&s, P0, &BEAR_CUB);
    let elas = on_bf(&s, P0, &ELAS_IL_KOR_SADISTIC_PILGRIM);
    let giant = on_bf(&s, P1, &HILL_GIANT);
    assert!(s.has_keyword(elas, Keyword::Deathtouch));
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(s.object(cub).is_none());
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P0).life, 20);
    // An opponent's creature dying doesn't, nor does Elas itself.
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert!(s.object(giant).is_none());
    assert_eq!(s.player(P1).life, 19);
}

// ----- Ertai Resurrected -----------------------------------------------------

/// Ertai Resurrected: "Flash. When Ertai Resurrected enters, choose up to one
/// — • Destroy another target creature or planeswalker. Its controller draws
/// a card."
#[test]
fn ertai_resurrected_destroys_and_the_controller_draws() {
    let s = Scenario::new()
        .hand(P0, &[ERTAI_RESURRECTED])
        .battlefield(P1, &[HILL_GIANT])
        .unknown_library(P1, 3)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let giant = on_bf(&s, P1, &HILL_GIANT);
    let s = resolve_top(&cast(
        &s,
        P0,
        &ERTAI_RESURRECTED,
        vec![],
        Payment::from_pool(),
    ));
    assert!(
        matches!(s.pending, Some(Decision::TriggerMode { .. })),
        "{:?}",
        s.pending
    );
    let s = option(&s, P0, 1);
    let s = choose_targets(&s, P0, vec![Target::Object(giant)]);
    let hand_before = s.player(P1).hand.len();
    let s = resolve_top(&s);
    assert!(s.object(giant).is_none(), "destroyed");
    assert_eq!(s.player(P1).hand.len(), hand_before + 1);
    assert_eq!(s.player(P0).hand.len(), 0);
}

/// Ertai Resurrected: "Counter target spell, activated ability, or triggered
/// ability. Its controller draws a card." — a spell.
#[test]
fn ertai_resurrected_counters_a_spell() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[SHOCK])
        .mana(P1, ManaType::Red, 1)
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[ERTAI_RESURRECTED])
        .unknown_library(P1, 3)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let cub = on_bf(&s, P0, &BEAR_CUB);
    let s = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    );
    let shock = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P1));
    let s = cast(&s, P0, &ERTAI_RESURRECTED, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let s = option(&s, P0, 0);
    let s = choose_targets(&s, P0, vec![Target::Object(shock)]);
    let hand_before = s.player(P1).hand.len();
    let s = resolve_top(&s);
    assert!(s.object(cub).is_some(), "the Shock was countered");
    assert!(s.stack.is_empty());
    assert_eq!(
        s.player(P1).hand.len(),
        hand_before + 1,
        "its controller draws"
    );
}

/// Ertai Resurrected: countering a triggered ability — its controller (the
/// ability's, rule 113.8) draws a card.
#[test]
fn ertai_resurrected_counters_an_ability_and_its_controller_draws() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[FIEND_HUNTER])
        .mana(P1, ManaType::White, 3)
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[ERTAI_RESURRECTED])
        .unknown_library(P1, 3)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let cub = on_bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast(&s, P1, &FIEND_HUNTER, vec![], Payment::from_pool()));
    let s = choose_targets(&s, P1, vec![Target::Object(cub)]);
    let ability = s.stack[0].ability_id.unwrap();
    let s = act(&s, GameAction::pass(P1));
    let s = cast(&s, P0, &ERTAI_RESURRECTED, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let s = option(&s, P0, 0);
    let s = choose_targets(&s, P0, vec![Target::Object(ability)]);
    let hand_before = s.player(P1).hand.len();
    let s = resolve_top(&s);
    assert!(s.stack.is_empty(), "the ability was countered");
    assert!(s.object(cub).is_some());
    assert_eq!(
        s.player(P1).hand.len(),
        hand_before + 1,
        "the ability's controller draws"
    );
}

/// Ertai Resurrected: "choose up to one" — none is a legal choice.
#[test]
fn ertai_resurrected_may_choose_no_mode() {
    let s = Scenario::new()
        .hand(P0, &[ERTAI_RESURRECTED])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ERTAI_RESURRECTED,
        vec![],
        Payment::from_pool(),
    ));
    let Some(Decision::TriggerMode {
        choose_none: Some(none),
        ..
    }) = s.pending
    else {
        panic!("{:?}", s.pending);
    };
    let s = option(&s, P0, none);
    assert!(s.stack.is_empty(), "{:?}", s.stack);
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
}

// ----- Jhoira, Ageless Innovator ---------------------------------------------

/// Jhoira, Ageless Innovator: "{T}: Put two ingenuity counters on Jhoira,
/// then you may put an artifact card with mana value X or less from your hand
/// onto the battlefield, where X is the number of ingenuity counters on
/// Jhoira."
#[test]
fn jhoira_ageless_innovator_puts_in_artifacts_up_to_her_counters() {
    let build = |counters: u32| {
        let mut b = Scenario::new()
            .battlefield(P0, &[JHOIRA_AGELESS_INNOVATOR])
            .hand(P0, &[MIND_STONE, ADVENTURERS_AIRSHIP, BEAR_CUB]);
        if counters > 0 {
            b = b.counters(
                P0,
                &JHOIRA_AGELESS_INNOVATOR,
                CounterKind::Named("ingenuity".into()),
                counters,
            );
        }
        b.build()
    };
    let ingenuity = |s: &GameState| {
        s.object(on_bf(s, P0, &JHOIRA_AGELESS_INNOVATOR))
            .unwrap()
            .counter(&CounterKind::Named("ingenuity".into()))
    };
    let s = build(0);
    let jhoira = on_bf(&s, P0, &JHOIRA_AGELESS_INNOVATOR);
    let i = ability_index(&s, jhoira, "ingenuity");
    let s = resolve_top(&activate(&s, P0, jhoira, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(ingenuity(&s), 2);
    // X is 2: the Mind Stone (mana value 2) qualifies; the Airship (3) and
    // the creature don't.
    let stone = s.find_in_hand(P0, &MIND_STONE).unwrap();
    let s = choose(&s, P0, vec![stone]);
    assert!(s.find_on_battlefield(P0, &MIND_STONE).is_some());
    assert!(in_hand(&s, &ADVENTURERS_AIRSHIP));
    assert!(in_hand(&s, &BEAR_CUB));
    // With two ingenuity counters already, X is 4 and the Airship fits.
    let s = build(2);
    let jhoira = on_bf(&s, P0, &JHOIRA_AGELESS_INNOVATOR);
    let i = ability_index(&s, jhoira, "ingenuity");
    let s = resolve_top(&activate(&s, P0, jhoira, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(ingenuity(&s), 4);
    let airship = s.find_in_hand(P0, &ADVENTURERS_AIRSHIP).unwrap();
    let s = choose(&s, P0, vec![airship]);
    assert!(s.find_on_battlefield(P0, &ADVENTURERS_AIRSHIP).is_some());
    // "May": none is a legal choice.
    let s = build(0);
    let jhoira = on_bf(&s, P0, &JHOIRA_AGELESS_INNOVATOR);
    let i = ability_index(&s, jhoira, "ingenuity");
    let s = resolve_top(&activate(&s, P0, jhoira, i, vec![], Payment::from_pool()).unwrap());
    let s = choose(&s, P0, vec![]);
    assert!(s.find_on_battlefield(P0, &MIND_STONE).is_none());
}

// ----- Jodah, the Unifier ----------------------------------------------------

/// Jodah, the Unifier: "Legendary creatures you control get +X/+X, where X is
/// the number of legendary creatures you control."
#[test]
fn jodah_the_unifier_pumps_legendary_creatures_by_their_count() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[JODAH_THE_UNIFIER, ELAS_IL_KOR_SADISTIC_PILGRIM, BEAR_CUB],
        )
        .battlefield(P1, &[RAFF_WEATHERLIGHT_STALWART])
        .build();
    let jodah = on_bf(&s, P0, &JODAH_THE_UNIFIER);
    let elas = on_bf(&s, P0, &ELAS_IL_KOR_SADISTIC_PILGRIM);
    let cub = on_bf(&s, P0, &BEAR_CUB);
    let raff = on_bf(&s, P1, &RAFF_WEATHERLIGHT_STALWART);
    // Two legendary creatures: +2/+2 each; the opponent's legend and the
    // Bear aren't pumped.
    assert_eq!(s.power(jodah), Some(7));
    assert_eq!(s.power(elas), Some(4));
    assert_eq!(s.toughness(elas), Some(4));
    assert_eq!(s.power(cub), Some(2));
    assert_eq!(s.power(raff), Some(1));
}

/// Jodah, the Unifier: "Whenever you cast a legendary spell from your hand,
/// exile cards from the top of your library until you exile a legendary
/// nonland card with lesser mana value. You may cast that card without paying
/// its mana cost. Put the rest on the bottom of your library in a random
/// order."
#[test]
fn jodah_the_unifier_casts_a_cheaper_legend_off_the_top() {
    let build = || {
        Scenario::new()
            .battlefield(P0, &[JODAH_THE_UNIFIER])
            .hand(P0, &[NAJAL_THE_STORM_RUNNER])
            .library(
                P0,
                &[FOREST, BEAR_CUB, ELAS_IL_KOR_SADISTIC_PILGRIM, HILL_GIANT],
            )
            .mana(P0, ManaType::Blue, 2)
            .mana(P0, ManaType::Red, 1)
            .mana(P0, ManaType::Colorless, 2)
            .build()
    };
    let s = build();
    let s = cast(
        &s,
        P0,
        &NAJAL_THE_STORM_RUNNER,
        vec![],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2, "the Jodah trigger above Najal");
    let s = resolve_top(&s);
    let elas = exiled(&s, &ELAS_IL_KOR_SADISTIC_PILGRIM);
    let s = cast_from(&s, P0, elas, vec![], free()).unwrap();
    assert_eq!(s.stack.len(), 2, "Najal and the free Elas");
    // The Forest and Bear Cub went to the bottom; the Hill Giant stayed on top.
    assert_eq!(s.player(P0).library.len(), 3);
    let giant = find_in_library(&s, P0, &HILL_GIANT).unwrap();
    assert_eq!(s.player(P0).library.first(), Some(&giant));
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let cub = find_in_library(&s, P0, &BEAR_CUB).unwrap();
    assert!(s.player(P0).library[1..].contains(&forest));
    assert!(s.player(P0).library[1..].contains(&cub));
    // Declining the free cast bottoms the legend too.
    let s = build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &NAJAL_THE_STORM_RUNNER,
        vec![],
        Payment::from_pool(),
    ));
    let s = option(&s, P0, 0);
    assert_eq!(s.stack.len(), 1, "just Najal");
    assert_eq!(s.player(P0).library.len(), 4);
    assert!(
        s.player(P0).library[1..]
            .contains(&find_in_library(&s, P0, &ELAS_IL_KOR_SADISTIC_PILGRIM).unwrap())
    );
}

/// Jodah, the Unifier: a nonlegendary spell, or a legendary one cast from
/// another zone, doesn't trigger it.
#[test]
fn jodah_the_unifier_ignores_nonlegendary_and_non_hand_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[JODAH_THE_UNIFIER])
        .hand(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1, "no trigger for a Bear Cub");
    // Rona, Sheoldred's Faithful cast from the graveyard (legendary).
    let s = Scenario::new()
        .battlefield(P0, &[JODAH_THE_UNIFIER])
        .graveyard(P0, &[RONA_SHEOLDREDS_FAITHFUL])
        .hand(P0, &[FOREST, FOREST])
        .library(P0, &[ELAS_IL_KOR_SADISTIC_PILGRIM])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let rona = s.find_in_graveyard(P0, &RONA_SHEOLDREDS_FAITHFUL).unwrap();
    let discards: Vec<_> = s
        .player(P0)
        .hand
        .iter()
        .map(|c| AdditionalCost::Discard(*c))
        .collect();
    let s = cast_from(
        &s,
        P0,
        rona,
        vec![],
        Payment {
            additional: discards,
            ..Payment::from_pool()
        },
    )
    .unwrap();
    assert_eq!(s.stack.len(), 1, "cast from the graveyard: no trigger");
}

// ----- King Darien XLVIII ----------------------------------------------------

/// King Darien XLVIII: "Other creatures you control get +1/+1."
#[test]
fn king_darien_pumps_other_creatures_you_control() {
    let s = Scenario::new()
        .battlefield(P0, &[KING_DARIEN_XLVIII, BEAR_CUB])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let darien = on_bf(&s, P0, &KING_DARIEN_XLVIII);
    assert_eq!(s.power(darien), Some(2), "not itself");
    assert_eq!(s.power(on_bf(&s, P0, &BEAR_CUB)), Some(3));
    assert_eq!(
        s.power(on_bf(&s, P1, &HILL_GIANT)),
        Some(3),
        "Hill Giant is a 3/3"
    );
}

/// King Darien XLVIII: "{3}{G}{W}: Put a +1/+1 counter on King Darien and
/// create a 1/1 white Soldier creature token."
#[test]
fn king_darien_grows_and_makes_a_soldier() {
    let s = Scenario::new()
        .battlefield(P0, &[KING_DARIEN_XLVIII])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let darien = on_bf(&s, P0, &KING_DARIEN_XLVIII);
    let i = ability_index(&s, darien, "Put a +1/+1 counter");
    let s = resolve_top(&activate(&s, P0, darien, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(plus_counters(&s, darien), 1);
    let soldier = s
        .find_on_battlefield_named(P0, "Soldier Token")
        .expect("a Soldier token");
    // 1/1 token +1/+1 from Darien.
    assert_eq!((s.power(soldier), s.toughness(soldier)), (Some(2), Some(2)));
}

/// King Darien XLVIII: "Sacrifice King Darien: Creature tokens you control
/// gain hexproof and indestructible until end of turn."
#[test]
fn king_darien_sacrifice_protects_creature_tokens() {
    let s = Scenario::new()
        .battlefield(P0, &[KING_DARIEN_XLVIII, BEAR_CUB])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let darien = on_bf(&s, P0, &KING_DARIEN_XLVIII);
    let i = ability_index(&s, darien, "Put a +1/+1 counter");
    let s = resolve_top(&activate(&s, P0, darien, i, vec![], Payment::from_pool()).unwrap());
    let soldier = s.find_on_battlefield_named(P0, "Soldier Token").unwrap();
    let cub = on_bf(&s, P0, &BEAR_CUB);
    let darien = on_bf(&s, P0, &KING_DARIEN_XLVIII);
    let i = ability_index(&s, darien, "Sacrifice King Darien");
    let s = resolve_top(&activate(&s, P0, darien, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.object(darien).is_none(), "sacrificed");
    assert!(s.has_keyword(soldier, Keyword::Hexproof));
    assert!(s.has_keyword(soldier, Keyword::Indestructible));
    assert!(!s.has_keyword(cub, Keyword::Hexproof), "not a token");
    assert!(!s.has_keyword(cub, Keyword::Indestructible));
}

// ----- Lagomos, Hand of Hatred -----------------------------------------------

/// Lagomos, Hand of Hatred: "At the beginning of combat on your turn, create
/// a 2/1 red Elemental creature token with trample and haste. Sacrifice it at
/// the beginning of the next end step."
#[test]
fn lagomos_makes_a_hasty_elemental_each_combat_and_sacrifices_it() {
    let s = Scenario::new()
        .battlefield(P0, &[LAGOMOS_HAND_OF_HATRED])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = resolve_top(&s);
    let elemental = s
        .find_on_battlefield_named(P0, "Elemental Token")
        .expect("an Elemental token");
    assert_eq!(
        (s.power(elemental), s.toughness(elemental)),
        (Some(2), Some(1))
    );
    assert!(s.has_keyword(elemental, Keyword::Trample));
    assert!(s.has_keyword(elemental, Keyword::Haste));
    let s = through_end_step(&s);
    assert!(s.object(elemental).is_none(), "sacrificed at the end step");
}

/// Lagomos, Hand of Hatred: "{T}: Search your library for a card, put it into
/// your hand, then shuffle. Activate only if five or more creatures died this
/// turn."
#[test]
fn lagomos_tutors_only_after_five_creatures_died() {
    let build = |died: u32| {
        Scenario::new()
            .battlefield(P0, &[LAGOMOS_HAND_OF_HATRED])
            .library(P0, &[FOREST, SOL_RING])
            .creatures_died_this_turn(died)
            .build()
    };
    let s = build(4);
    let lagomos = on_bf(&s, P0, &LAGOMOS_HAND_OF_HATRED);
    let i = ability_index(&s, lagomos, "Search your library");
    assert!(activate(&s, P0, lagomos, i, vec![], Payment::from_pool()).is_err());
    let s = build(5);
    let lagomos = on_bf(&s, P0, &LAGOMOS_HAND_OF_HATRED);
    let s = resolve_top(&activate(&s, P0, lagomos, i, vec![], Payment::from_pool()).unwrap());
    let ring = find_in_library(&s, P0, &SOL_RING).unwrap();
    let s = choose(&s, P0, vec![ring]);
    assert!(in_hand(&s, &SOL_RING));
}

// ----- Meria, Scholar of Antiquity -------------------------------------------

/// Meria, Scholar of Antiquity: "Tap an untapped nontoken artifact you
/// control: Add {G}."
#[test]
fn meria_taps_a_nontoken_artifact_for_green() {
    let s = Scenario::new()
        .battlefield(P0, &[MERIA_SCHOLAR_OF_ANTIQUITY, MIND_STONE])
        .build();
    let meria = on_bf(&s, P0, &MERIA_SCHOLAR_OF_ANTIQUITY);
    let stone = on_bf(&s, P0, &MIND_STONE);
    let i = s
        .abilities_of(meria)
        .iter()
        .position(|a| matches!(a, Ability::Activated(x) if x.mana_ability))
        .expect("a mana ability");
    let paid = Payment {
        additional: vec![AdditionalCost::Tap(vec![stone])],
        ..Payment::from_pool()
    };
    let s = activate(&s, P0, meria, i, vec![], paid).unwrap();
    assert!(s.object(stone).unwrap().tapped);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 1);
}

/// Meria, Scholar of Antiquity: "Tap two untapped nontoken artifacts you
/// control: Exile the top card of your library. You may play it this turn."
#[test]
fn meria_exiles_the_top_card_and_lets_you_play_it() {
    let s = Scenario::new()
        .battlefield(P0, &[MERIA_SCHOLAR_OF_ANTIQUITY, MIND_STONE, SOL_RING])
        .library(P0, &[BEAR_CUB, FOREST])
        .mana(P0, ManaType::Green, 2)
        .build();
    let meria = on_bf(&s, P0, &MERIA_SCHOLAR_OF_ANTIQUITY);
    let stone = on_bf(&s, P0, &MIND_STONE);
    let ring = on_bf(&s, P0, &SOL_RING);
    let i = ability_index(&s, meria, "Exile the top card");
    // One artifact isn't enough.
    let one = Payment {
        additional: vec![AdditionalCost::Tap(vec![stone])],
        ..Payment::from_pool()
    };
    assert!(activate(&s, P0, meria, i, vec![], one).is_err());
    let two = Payment {
        additional: vec![AdditionalCost::Tap(vec![stone, ring])],
        ..Payment::from_pool()
    };
    let s = resolve_top(&activate(&s, P0, meria, i, vec![], two).unwrap());
    let cub = exiled(&s, &BEAR_CUB);
    let s = resolve_top(&cast_from(&s, P0, cub, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
}

// ----- Nael, Avizoa Aeronaut -------------------------------------------------

/// Nael, Avizoa Aeronaut: "Domain — Whenever Nael deals combat damage to a
/// player, look at the top X cards of your library, where X is the number of
/// basic land types among lands you control. Put up to one of them on top of
/// your library and the rest on the bottom in a random order. Then if there
/// are five basic land types among lands you control, draw a card."
#[test]
fn nael_looks_at_domain_cards_and_keeps_one_on_top() {
    let s = Scenario::new()
        .battlefield(P0, &[NAEL_AVIZOA_AERONAUT, FOREST, ISLAND, FOREST])
        .library(P0, &[BEAR_CUB, HILL_GIANT, SOL_RING, MIND_STONE])
        .unknown_library(P1, 3)
        .build();
    let nael = on_bf(&s, P0, &NAEL_AVIZOA_AERONAUT);
    let s = hit_unblocked(&s, nael);
    assert_eq!(s.player(P1).life, 18);
    let s = resolve_top(&s);
    // Two basic land types: the top two cards, Bear Cub and Hill Giant.
    let giant = find_in_library(&s, P0, &HILL_GIANT).unwrap();
    let s = choose(&s, P0, vec![giant]);
    assert_eq!(s.player(P0).library.first(), Some(&giant));
    let cub = find_in_library(&s, P0, &BEAR_CUB).unwrap();
    assert_eq!(
        s.player(P0).library.last(),
        Some(&cub),
        "the rest is bottomed"
    );
    assert_eq!(s.player(P0).hand.len(), 0, "only two basic land types");
}

/// Nael, Avizoa Aeronaut: five basic land types draw a card.
#[test]
fn nael_draws_with_five_basic_land_types() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                NAEL_AVIZOA_AERONAUT,
                FOREST,
                ISLAND,
                SWAMP,
                MOUNTAIN,
                PLAINS,
            ],
        )
        .library(
            P0,
            &[
                BEAR_CUB,
                HILL_GIANT,
                SOL_RING,
                MIND_STONE,
                GRIZZLY_BEARS,
                FOREST,
            ],
        )
        .unknown_library(P1, 3)
        .build();
    let nael = on_bf(&s, P0, &NAEL_AVIZOA_AERONAUT);
    let s = hit_unblocked(&s, nael);
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![]);
    assert_eq!(s.player(P0).hand.len(), 1, "drew a card");
}

// ----- Najal, the Storm Runner -----------------------------------------------

/// Najal, the Storm Runner: "You may cast sorcery spells as though they had
/// flash."
#[test]
fn najal_lets_you_cast_sorceries_at_instant_speed() {
    let build = |najal: bool| {
        let mut b = Scenario::new()
            .active_player(P1)
            .hand(P1, &[SHOCK])
            .mana(P1, ManaType::Red, 1)
            .hand(P0, &[DIVINATION])
            .library(P0, &[BEAR_CUB, FOREST])
            .mana(P0, ManaType::Blue, 1)
            .mana(P0, ManaType::Colorless, 2);
        if najal {
            b = b.battlefield(P0, &[NAJAL_THE_STORM_RUNNER]);
        }
        let s = b.build();
        let s = cast(
            &s,
            P1,
            &SHOCK,
            vec![Target::Player(P0)],
            Payment::from_pool(),
        );
        act(&s, GameAction::pass(P1))
    };
    let without = build(false);
    assert!(try_cast(&without, P0, &DIVINATION, vec![], Payment::from_pool()).is_err());
    let with = build(true);
    let with = cast(&with, P0, &DIVINATION, vec![], Payment::from_pool());
    assert_eq!(with.stack.len(), 2, "Divination on top of the Shock");
}

/// Najal, the Storm Runner: "Whenever Najal attacks, you may pay {2}. If you
/// do, when you next cast an instant or sorcery spell this turn, copy it. You
/// may choose new targets for the copy."
#[test]
fn najal_copies_the_next_instant_or_sorcery_after_paying() {
    let build = || {
        Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[NAJAL_THE_STORM_RUNNER])
            .hand(P0, &[SHOCK, SHOCK])
            .mana(P0, ManaType::Red, 2)
            .mana(P0, ManaType::Colorless, 2)
            .build()
    };
    let s = build();
    let najal = on_bf(&s, P0, &NAJAL_THE_STORM_RUNNER);
    let s = attack(&s, P0, &[najal], P1);
    let s = resolve_top(&s);
    // The trigger resolved far enough to ask for {2}.
    let paid = pay(&s, P0, Some(Payment::from_pool()));
    assert_eq!(paid.player(P0).mana_pool.total(), 2, "paid {{2}}");
    let paid = cast(
        &paid,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    // Shock plus the delayed copy trigger.
    assert_eq!(paid.stack.len(), 2, "{:?}", paid.stack);
    // The delayed trigger copies it; the copy may get new targets.
    let paid = resolve_top(&paid);
    let paid = choose_targets(&paid, P0, vec![Target::Player(P1)]);
    let paid = resolve_top(&resolve_top(&paid));
    assert!(paid.stack.is_empty());
    assert_eq!(paid.player(P1).life, 16, "two Shocks");
    // Declining the payment gives no copy.
    let s = build();
    let najal = on_bf(&s, P0, &NAJAL_THE_STORM_RUNNER);
    let s = attack(&s, P0, &[najal], P1);
    let s = resolve_top(&s);
    let declined = pay(&s, P0, None);
    let declined = cast(
        &declined,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(declined.stack.len(), 1, "no copy trigger");
}

// ----- Nemata, Primeval Warden -----------------------------------------------

/// Nemata, Primeval Warden: "Reach. If a creature an opponent controls would
/// die, exile it instead. When you do, create a 1/1 green Saproling creature
/// token."
#[test]
fn nemata_exiles_opponents_dying_creatures_and_makes_a_saproling() {
    let s = Scenario::new()
        .battlefield(P0, &[NEMATA_PRIMEVAL_WARDEN, BEAR_CUB])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[LIGHTNING_BOLT, SHOCK])
        .mana(P0, ManaType::Red, 2)
        .build();
    let nemata = on_bf(&s, P0, &NEMATA_PRIMEVAL_WARDEN);
    assert!(s.has_keyword(nemata, Keyword::Reach));
    let giant = on_bf(&s, P1, &HILL_GIANT);
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    let s = if s.pending.is_some() {
        resolve_top(&s)
    } else {
        s
    };
    let s = if s.stack.is_empty() {
        s
    } else {
        resolve_top(&s)
    };
    assert!(
        s.find_in_graveyard(P1, &HILL_GIANT).is_none(),
        "exiled instead"
    );
    assert!(
        s.exile
            .iter()
            .any(|id| s.object(*id).is_some_and(|o| o.card.name == "Hill Giant"))
    );
    assert!(s.find_on_battlefield_named(P0, "Saproling Token").is_some());
    // Your own creature dies normally and makes no token.
    let cub = on_bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert_eq!(named(&s, P0, "Saproling Token").len(), 1);
}

/// Nemata, Primeval Warden: "{G}, Sacrifice a Saproling: Nemata gets +2/+2
/// until end of turn."
#[test]
fn nemata_sacrifices_a_saproling_for_a_pump() {
    let s = Scenario::new()
        .battlefield(P0, &[NEMATA_PRIMEVAL_WARDEN])
        .permanent(P0, token(&token_ids::SAPROLING).unwrap())
        .mana(P0, ManaType::Green, 1)
        .build();
    let nemata = on_bf(&s, P0, &NEMATA_PRIMEVAL_WARDEN);
    let sap = s.find_on_battlefield_named(P0, "Saproling Token").unwrap();
    let i = ability_index(&s, nemata, "gets +2/+2");
    let paid = Payment {
        additional: vec![AdditionalCost::Sacrifice(sap)],
        ..Payment::from_pool()
    };
    let s = resolve_top(&activate(&s, P0, nemata, i, vec![], paid).unwrap());
    assert!(s.object(sap).is_none());
    assert_eq!((s.power(nemata), s.toughness(nemata)), (Some(5), Some(6)));
}

/// Nemata, Primeval Warden: "{1}{B}, Sacrifice two Saprolings: Draw a card."
#[test]
fn nemata_sacrifices_two_saprolings_to_draw() {
    let s = Scenario::new()
        .battlefield(P0, &[NEMATA_PRIMEVAL_WARDEN])
        .permanent(P0, token(&token_ids::SAPROLING).unwrap())
        .permanent(P0, token(&token_ids::SAPROLING).unwrap())
        .library(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let nemata = on_bf(&s, P0, &NEMATA_PRIMEVAL_WARDEN);
    let saps = named(&s, P0, "Saproling Token");
    assert_eq!(saps.len(), 2);
    let i = ability_index(&s, nemata, "Sacrifice two Saprolings");
    let one = Payment {
        additional: vec![AdditionalCost::Sacrifice(saps[0])],
        ..Payment::from_pool()
    };
    assert!(
        activate(&s, P0, nemata, i, vec![], one).is_err(),
        "two are needed"
    );
    let both = Payment {
        additional: saps
            .iter()
            .map(|id| AdditionalCost::Sacrifice(*id))
            .collect(),
        ..Payment::from_pool()
    };
    let s = resolve_top(&activate(&s, P0, nemata, i, vec![], both).unwrap());
    assert!(in_hand(&s, &BEAR_CUB));
    assert!(s.find_on_battlefield_named(P0, "Saproling Token").is_none());
}

// ----- Queen Allenal of Ruadach ----------------------------------------------

/// Queen Allenal of Ruadach: "Queen Allenal of Ruadach's power and toughness
/// are each equal to the number of creatures you control."
#[test]
fn queen_allenal_is_as_big_as_your_creature_count() {
    let s = Scenario::new()
        .battlefield(P0, &[QUEEN_ALLENAL_OF_RUADACH, BEAR_CUB, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let queen = on_bf(&s, P0, &QUEEN_ALLENAL_OF_RUADACH);
    assert_eq!((s.power(queen), s.toughness(queen)), (Some(3), Some(3)));
}

/// Queen Allenal of Ruadach: "If one or more creature tokens would be created
/// under your control, those tokens plus a 1/1 white Soldier creature token
/// are created instead."
#[test]
fn queen_allenal_adds_a_soldier_to_creature_tokens_you_make() {
    let s = Scenario::new()
        .battlefield(P0, &[QUEEN_ALLENAL_OF_RUADACH, KING_DARIEN_XLVIII])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let darien = on_bf(&s, P0, &KING_DARIEN_XLVIII);
    let i = ability_index(&s, darien, "Put a +1/+1 counter");
    let s = resolve_top(&activate(&s, P0, darien, i, vec![], Payment::from_pool()).unwrap());
    // Darien's Soldier plus Allenal's.
    assert_eq!(named(&s, P0, "Soldier Token").len(), 2);
}

/// Queen Allenal of Ruadach: only creature tokens, and only under your control.
#[test]
fn queen_allenal_ignores_noncreature_tokens_and_opponents() {
    let s = Scenario::new()
        .battlefield(P0, &[QUEEN_ALLENAL_OF_RUADACH, REDROCK_SENTINEL, FOREST])
        .library(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let sentinel = on_bf(&s, P0, &REDROCK_SENTINEL);
    let forest = on_bf(&s, P0, &FOREST);
    let i = ability_index(&s, sentinel, "Draw a card and create a Treasure");
    let paid = Payment {
        additional: vec![AdditionalCost::Sacrifice(forest)],
        ..Payment::from_pool()
    };
    let s = resolve_top(&activate(&s, P0, sentinel, i, vec![], paid).unwrap());
    assert!(s.find_on_battlefield_named(P0, "Treasure Token").is_some());
    assert!(s.find_on_battlefield_named(P0, "Soldier Token").is_none());

    // An opponent's creature tokens aren't changed.
    let s = Scenario::new()
        .battlefield(P0, &[QUEEN_ALLENAL_OF_RUADACH])
        .active_player(P1)
        .battlefield(P1, &[KING_DARIEN_XLVIII])
        .mana(P1, ManaType::Green, 1)
        .mana(P1, ManaType::White, 1)
        .mana(P1, ManaType::Colorless, 3)
        .build();
    let darien = on_bf(&s, P1, &KING_DARIEN_XLVIII);
    let i = ability_index(&s, darien, "Put a +1/+1 counter");
    let s = resolve_top(&activate(&s, P1, darien, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(named(&s, P1, "Soldier Token").len(), 1);
    assert!(s.find_on_battlefield_named(P0, "Soldier Token").is_none());
}

// ----- Radha, Coalition Warlord ----------------------------------------------

/// Radha, Coalition Warlord: "Domain — Whenever Radha becomes tapped, another
/// target creature you control gets +X/+X until end of turn, where X is the
/// number of basic land types among lands you control."
#[test]
fn radha_coalition_warlord_pumps_another_creature_when_tapped() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(
            P0,
            &[RADHA_COALITION_WARLORD, BEAR_CUB, FOREST, MOUNTAIN, FOREST],
        )
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let radha = on_bf(&s, P0, &RADHA_COALITION_WARLORD);
    let cub = on_bf(&s, P0, &BEAR_CUB);
    let giant = on_bf(&s, P1, &HILL_GIANT);
    let s = attack(&s, P0, &[radha], P1);
    assert!(
        matches!(s.pending, Some(Decision::TriggerTargets { .. })),
        "{:?}",
        s.pending
    );
    // "Another" creature you control: not Radha, not an opponent's.
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(radha)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(giant)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose_targets(&s, P0, vec![Target::Object(cub)]);
    let s = resolve_top(&s);
    // Two basic land types: +2/+2.
    assert_eq!((s.power(cub), s.toughness(cub)), (Some(4), Some(4)));
}

// ----- Raff, Weatherlight Stalwart -------------------------------------------

/// Raff, Weatherlight Stalwart: "Whenever you cast an instant or sorcery
/// spell, you may tap two untapped creatures you control. If you do, draw a
/// card."
#[test]
fn raff_taps_two_creatures_to_draw_when_you_cast_an_instant() {
    let build = |creatures: &[OracleId]| {
        Scenario::new()
            .battlefield(P0, creatures)
            .hand(P0, &[SHOCK])
            .library(P0, &[BEAR_CUB])
            .mana(P0, ManaType::Red, 1)
            .build()
    };
    let s = build(&[RAFF_WEATHERLIGHT_STALWART, BEAR_CUB, GRIZZLY_BEARS]);
    let cub = on_bf(&s, P0, &BEAR_CUB);
    let bears = on_bf(&s, P0, &GRIZZLY_BEARS);
    let cast_shock = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let cast_shock = resolve_top(&cast_shock);
    // "You may": yes, then choose two creatures.
    let yes = option(&cast_shock, P0, 1);
    let yes = choose(&yes, P0, vec![cub, bears]);
    assert!(yes.object(cub).unwrap().tapped);
    assert!(yes.object(bears).unwrap().tapped);
    assert_eq!(yes.player(P0).hand.len(), 1, "drew a card");
    // No: nothing is tapped, nothing drawn.
    let no = option(&cast_shock, P0, 0);
    assert!(!no.object(cub).unwrap().tapped);
    assert_eq!(no.player(P0).hand.len(), 0);
    // With fewer than two untapped creatures it can't be done.
    let s = build(&[RAFF_WEATHERLIGHT_STALWART, BEAR_CUB]);
    let cub = on_bf(&s, P0, &BEAR_CUB);
    let s = Scenario::new()
        .battlefield(P0, &[RAFF_WEATHERLIGHT_STALWART])
        .battlefield_tapped(P0, &[BEAR_CUB])
        .hand(P0, &[SHOCK])
        .library(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Red, 1)
        .build();
    let _ = cub;
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert!(s.pending.is_none(), "{:?}", s.pending);
    assert_eq!(s.player(P0).hand.len(), 0);
}

/// Raff, Weatherlight Stalwart: "{3}{W}{W}: Creatures you control get +1/+1
/// and gain vigilance until end of turn."
#[test]
fn raff_pumps_the_team_and_gives_vigilance() {
    let s = Scenario::new()
        .battlefield(P0, &[RAFF_WEATHERLIGHT_STALWART, BEAR_CUB])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let raff = on_bf(&s, P0, &RAFF_WEATHERLIGHT_STALWART);
    let cub = on_bf(&s, P0, &BEAR_CUB);
    let giant = on_bf(&s, P1, &HILL_GIANT);
    let i = ability_index(&s, raff, "vigilance");
    let s = resolve_top(&activate(&s, P0, raff, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(cub), s.toughness(cub)), (Some(3), Some(3)));
    assert!(s.has_keyword(cub, Keyword::Vigilance));
    assert!(s.has_keyword(raff, Keyword::Vigilance));
    assert_eq!(s.power(giant), Some(3), "not the opponent's");
    assert!(!s.has_keyword(giant, Keyword::Vigilance));
}

// ----- Ratadrabik of Urborg --------------------------------------------------

/// Ratadrabik of Urborg: "Vigilance, ward {2}" and "Other Zombies you control
/// have vigilance."
#[test]
fn ratadrabik_gives_other_zombies_vigilance() {
    let s = Scenario::new()
        .battlefield(P0, &[RATADRABIK_OF_URBORG, BLACK_CAT])
        .battlefield(P1, &[BLESSED_GHOUL])
        .build();
    let rata = on_bf(&s, P0, &RATADRABIK_OF_URBORG);
    let cat = on_bf(&s, P0, &BLACK_CAT);
    assert!(s.has_keyword(rata, Keyword::Vigilance));
    assert!(s.characteristics(cat).unwrap().has_subtype("Zombie"));
    assert!(s.has_keyword(cat, Keyword::Vigilance));
    let ghoul = on_bf(&s, P1, &BLESSED_GHOUL);
    assert!(
        !s.has_keyword(ghoul, Keyword::Vigilance),
        "not an opponent's"
    );
}

/// Ratadrabik of Urborg: "Whenever another legendary creature you control
/// dies, create a token that's a copy of that creature, except it's not
/// legendary and it's a 2/2 black Zombie in addition to its other colors and
/// types."
#[test]
fn ratadrabik_copies_a_dying_legendary_creature_as_a_black_zombie() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[RATADRABIK_OF_URBORG, RADHA_COALITION_WARLORD, BEAR_CUB],
        )
        .hand(P0, &[LIGHTNING_BOLT, SHOCK])
        .mana(P0, ManaType::Red, 2)
        .build();
    let radha = on_bf(&s, P0, &RADHA_COALITION_WARLORD);
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(radha)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &RADHA_COALITION_WARLORD).is_some());
    let copy = on_bf(&s, P0, &RADHA_COALITION_WARLORD);
    let c = s.characteristics(copy).unwrap();
    assert!(s.object(copy).unwrap().card.is_token);
    assert!(!c.supertypes.contains(&Supertype::Legendary));
    assert_eq!((s.power(copy), s.toughness(copy)), (Some(2), Some(2)));
    assert!(c.has_subtype("Zombie"));
    assert!(c.has_subtype("Elf"), "keeps its other types");
    assert!(c.colors.contains(&Color::Black));
    assert!(c.colors.contains(&Color::Red), "keeps its other colors");
    // A nonlegendary creature dying makes no copy.
    let cub = on_bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
    assert_eq!(
        s.permanents().filter(|o| o.card.name == "Bear Cub").count(),
        0
    );
}

// ----- Rith, Liberated Primeval ----------------------------------------------

/// Rith, Liberated Primeval: "Flying, ward {2}" and "Other Dragons you
/// control have ward {2}."
#[test]
fn rith_gives_other_dragons_ward() {
    let s = Scenario::new()
        .battlefield(P0, &[RITH_LIBERATED_PRIMEVAL, DRAGON_WHELP])
        .battlefield(P1, &[DRAGON_WHELP])
        .build();
    let rith = on_bf(&s, P0, &RITH_LIBERATED_PRIMEVAL);
    let has_ward = |id: ObjectId| {
        s.abilities_of(id).iter().any(|a| {
            matches!(a, Ability::Triggered(t) if t.text.as_deref().is_some_and(|t| t.starts_with("Ward {2}")))
        })
    };
    assert!(s.has_keyword(rith, Keyword::Flying));
    assert!(has_ward(rith));
    assert!(has_ward(on_bf(&s, P0, &DRAGON_WHELP)));
    assert!(
        !has_ward(on_bf(&s, P1, &DRAGON_WHELP)),
        "not an opponent's Dragon"
    );
}

/// Rith, Liberated Primeval: "At the beginning of your end step, if a
/// creature or planeswalker an opponent controlled was dealt excess damage
/// this turn, create a 4/4 red Dragon creature token with flying."
#[test]
fn rith_makes_a_dragon_after_excess_damage_to_an_opponents_creature() {
    let run = |victim: OracleId, owner: PlayerId, spell: OracleId| {
        let s = Scenario::new()
            .battlefield(P0, &[RITH_LIBERATED_PRIMEVAL])
            .battlefield(owner, std::slice::from_ref(&victim))
            .hand(P0, std::slice::from_ref(&spell))
            .mana(P0, ManaType::Red, 1)
            .unknown_library(P0, 3)
            .unknown_library(P1, 3)
            .build();
        let target = on_bf(&s, owner, &victim);
        let s = resolve_top(&cast(
            &s,
            P0,
            &spell,
            vec![Target::Object(target)],
            Payment::from_pool(),
        ));
        let s = through_end_step(&s);
        named(&s, P0, "Dragon Token").len()
    };
    // 3 damage to a 2/1: excess damage.
    assert_eq!(run(SAVANNAH_LIONS, P1, LIGHTNING_BOLT), 1);
    // 2 damage to a 3/3: not excess.
    assert_eq!(run(HILL_GIANT, P1, SHOCK), 0);
    // Excess damage to your own creature doesn't count.
    assert_eq!(run(SAVANNAH_LIONS, P0, LIGHTNING_BOLT), 0);
}

/// The token is a 4/4 flyer.
#[test]
fn rith_dragon_token_is_a_4_4_flyer() {
    let s = Scenario::new()
        .battlefield(P0, &[RITH_LIBERATED_PRIMEVAL])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let lions = on_bf(&s, P1, &SAVANNAH_LIONS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(lions)],
        Payment::from_pool(),
    ));
    let s = through_end_step(&s);
    let dragon = named(&s, P0, "Dragon Token")[0];
    assert_eq!((s.power(dragon), s.toughness(dragon)), (Some(4), Some(4)));
    assert!(s.has_keyword(dragon, Keyword::Flying));
}

// ----- Rivaz of the Claw -----------------------------------------------------

/// Rivaz of the Claw: "{T}: Add two mana in any combination of colors. Spend
/// this mana only to cast Dragon creature spells."
#[test]
fn rivaz_mana_pays_only_for_dragon_creature_spells() {
    let build = || {
        Scenario::new()
            .battlefield(P0, &[RIVAZ_OF_THE_CLAW])
            .hand(P0, &[DRAGON_WHELP, BEAR_CUB])
            .mana(P0, ManaType::Red, 2)
            .build()
    };
    let s = build();
    let rivaz = on_bf(&s, P0, &RIVAZ_OF_THE_CLAW);
    assert!(s.has_keyword(rivaz, Keyword::Menace));
    let i = s
        .abilities_of(rivaz)
        .iter()
        .position(|a| matches!(a, Ability::Activated(x) if x.mana_ability))
        .expect("a mana ability");
    let combination = |source: ObjectId, colors: Vec<ManaType>| Payment {
        additional: vec![AdditionalCost::ManaCombination {
            source,
            ability: i,
            mana: colors,
        }],
        ..Payment::from_pool()
    };
    let s = activate(
        &s,
        P0,
        rivaz,
        i,
        vec![],
        combination(rivaz, vec![ManaType::Red, ManaType::Blue]),
    )
    .unwrap();
    assert_eq!(
        s.player(P0).mana_pool.total(),
        4,
        "two floating plus two more"
    );
    assert!(s.object(rivaz).unwrap().tapped);
    // The Dragon can use it all; the Bear can't use the restricted mana.
    let whelp = cast(&s, P0, &DRAGON_WHELP, vec![], Payment::from_pool());
    assert_eq!(whelp.stack.len(), 1);
    let only_restricted = Scenario::new()
        .battlefield(P0, &[RIVAZ_OF_THE_CLAW])
        .hand(P0, &[BEAR_CUB])
        .build();
    let rivaz = on_bf(&only_restricted, P0, &RIVAZ_OF_THE_CLAW);
    let s = activate(
        &only_restricted,
        P0,
        rivaz,
        i,
        vec![],
        combination(rivaz, vec![ManaType::Green, ManaType::Green]),
    )
    .unwrap();
    assert!(try_cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()).is_err());
}

/// Rivaz of the Claw: "Once during each of your turns, you may cast a Dragon
/// creature spell from your graveyard." and "Whenever you cast a Dragon
/// creature spell from your graveyard, it gains 'When this creature dies,
/// exile it.'"
#[test]
fn rivaz_recasts_a_dragon_once_per_turn_and_exiles_it_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[RIVAZ_OF_THE_CLAW])
        .graveyard(P0, &[DRAGON_WHELP, DRAGON_WHELP, BEAR_CUB])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 9)
        .build();
    let whelps: Vec<ObjectId> = s
        .player(P0)
        .graveyard
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().card.name == "Dragon Whelp")
        .collect();
    let cub = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    // Only a Dragon creature spell.
    assert!(cast_from(&s, P0, cub, vec![], Payment::from_pool()).is_err());
    let s = cast_from(&s, P0, whelps[0], vec![], Payment::from_pool()).unwrap();
    // The trigger, above the spell.
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    let s = resolve_top(&s);
    let whelp = on_bf(&s, P0, &DRAGON_WHELP);
    // Once during each of your turns.
    let again = s
        .player(P0)
        .graveyard
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.name == "Dragon Whelp");
    assert!(cast_from(&s, P0, again.unwrap(), vec![], Payment::from_pool()).is_err());
    // It dies: exiled instead of staying in the graveyard.
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(whelp)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &DRAGON_WHELP).is_none());
    let whelps_in_graveyard = s
        .player(P0)
        .graveyard
        .iter()
        .filter(|id| s.object(**id).unwrap().card.name == "Dragon Whelp")
        .count();
    assert_eq!(whelps_in_graveyard, 1, "the recast one was exiled");
}

/// Rivaz of the Claw: the gained "When this creature dies, exile it." has no
/// duration, so it lasts (rule 611.2a; ruling): the Dragon dying on a later
/// turn is still exiled.
#[test]
fn rivaz_gained_exile_ability_lasts_past_the_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[RIVAZ_OF_THE_CLAW])
        .graveyard(P0, &[SHIVAN_DRAGON])
        .battlefield(P1, &[SWAMP, SWAMP])
        .hand(P1, &[DOOM_BLADE])
        .mana(P0, ManaType::Red, 6)
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let dragon = s.find_in_graveyard(P0, &SHIVAN_DRAGON).unwrap();
    let s = cast_from(&s, P0, dragon, vec![], Payment::from_pool()).unwrap();
    let s = resolve_top(&resolve_top(&s));
    let dragon = on_bf(&s, P0, &SHIVAN_DRAGON);
    let turn = s.turn.number;
    let s = advance_until(&s, |s| {
        s.turn.number == turn + 1 && s.turn.step == Step::PrecombatMain
    });
    let swamps: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.controller == P1 && o.card.name == "Swamp")
        .map(|o| o.id)
        .collect();
    let s = resolve_top(&cast(
        &s,
        P1,
        &DOOM_BLADE,
        vec![Target::Object(dragon)],
        Payment::tap(&swamps),
    ));
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &SHIVAN_DRAGON).is_none());
    assert!(
        s.exile.iter().any(|id| s
            .object(*id)
            .is_some_and(|o| o.card.name == "Shivan Dragon")),
        "exiled when it died a turn later"
    );
}

// ----- Rona, Sheoldred's Faithful --------------------------------------------

/// Rona, Sheoldred's Faithful: "Whenever you cast an instant or sorcery
/// spell, each opponent loses 1 life."
#[test]
fn rona_sheoldreds_faithful_drains_on_instants_and_sorceries() {
    let s = Scenario::new()
        .battlefield(P0, &[RONA_SHEOLDREDS_FAITHFUL])
        .hand(P0, &[SHOCK, BEAR_CUB])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 2)
        .build();
    let cub = cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool());
    assert_eq!(cub.stack.len(), 1, "a creature spell doesn't trigger it");
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    )));
    assert_eq!(s.player(P1).life, 17, "Shock plus the trigger");
}

/// Rona, Sheoldred's Faithful: "You may cast this card from your graveyard by
/// discarding two cards in addition to paying its other costs."
#[test]
fn rona_sheoldreds_faithful_is_cast_from_the_graveyard_for_two_cards() {
    let s = Scenario::new()
        .graveyard(P0, &[RONA_SHEOLDREDS_FAITHFUL])
        .hand(P0, &[FOREST, SHOCK, BEAR_CUB])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let rona = s.find_in_graveyard(P0, &RONA_SHEOLDREDS_FAITHFUL).unwrap();
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let shock = s.find_in_hand(P0, &SHOCK).unwrap();
    assert!(cast_from(&s, P0, rona, vec![], Payment::from_pool()).is_err());
    let one = Payment {
        additional: vec![AdditionalCost::Discard(forest)],
        ..Payment::from_pool()
    };
    assert!(cast_from(&s, P0, rona, vec![], one).is_err(), "two cards");
    let two = Payment {
        additional: vec![
            AdditionalCost::Discard(forest),
            AdditionalCost::Discard(shock),
        ],
        ..Payment::from_pool()
    };
    let s = resolve_top(&cast_from(&s, P0, rona, vec![], two).unwrap());
    assert!(
        s.find_on_battlefield(P0, &RONA_SHEOLDREDS_FAITHFUL)
            .is_some()
    );
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert!(s.find_in_graveyard(P0, &SHOCK).is_some());
}

// ----- Rulik Mons, Warren Chief ----------------------------------------------

/// Rulik Mons, Warren Chief: "Whenever Rulik Mons attacks, look at the top
/// card of your library. If it's a land card, you may put it onto the
/// battlefield tapped. If you didn't put a card onto the battlefield this
/// way, create a 1/1 red Goblin creature token."
#[test]
fn rulik_mons_puts_a_land_onto_the_battlefield_or_makes_a_goblin() {
    let build = |top: OracleId| {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[RULIK_MONS_WARREN_CHIEF])
            .library(P0, &[top, BEAR_CUB])
            .build();
        let rulik = on_bf(&s, P0, &RULIK_MONS_WARREN_CHIEF);
        assert!(s.has_keyword(rulik, Keyword::Menace));
        resolve_top(&attack(&s, P0, &[rulik], P1))
    };
    // A land: put it onto the battlefield tapped, no Goblin.
    let s = build(FOREST);
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let yes = choose(&s, P0, vec![forest]);
    let land = on_bf(&yes, P0, &FOREST);
    assert!(yes.object(land).unwrap().tapped);
    assert!(named(&yes, P0, "Goblin Token").is_empty());
    // A land, but you decline: a Goblin.
    let no = choose(&s, P0, vec![]);
    assert!(no.find_on_battlefield(P0, &FOREST).is_none());
    assert_eq!(named(&no, P0, "Goblin Token").len(), 1);
    // Not a land: a Goblin.
    let s = build(HILL_GIANT);
    assert!(s.pending.is_none(), "{:?}", s.pending);
    assert_eq!(named(&s, P0, "Goblin Token").len(), 1);
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_none());
}

// ----- Shanna, Purifying Blade -----------------------------------------------

/// Shanna, Purifying Blade: "Lifelink. At the beginning of your end step, you
/// may pay {X}. If you do, draw X cards. X can't be greater than the amount
/// of life you gained this turn."
#[test]
fn shanna_draws_up_to_the_life_you_gained_this_turn() {
    let build = || {
        Scenario::new()
            .battlefield(P0, &[SHANNA_PURIFYING_BLADE, FOREST, FOREST, FOREST])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build()
    };
    let s = build();
    let shanna = on_bf(&s, P0, &SHANNA_PURIFYING_BLADE);
    assert!(s.has_keyword(shanna, Keyword::Lifelink));
    // Gain 3 life with a lifelink hit, then pay {2} at the end step.
    let s = hit_unblocked(&s, shanna);
    let s = resolve_top(&s);
    let s = through_end_step(&s);
    assert_eq!(s.player(P0).life, 23);
    assert!(s.pending.is_some(), "asks how much to pay: {:?}", s.pending);
    let s = option(&s, P0, 2);
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let hand_before = s.player(P0).hand.len();
    let s = pay(&s, P0, Some(Payment::tap(&forests[..2])));
    assert_eq!(s.player(P0).hand.len(), hand_before + 2, "drew two cards");

    // Having gained no life, X can only be 0.
    let s = build();
    let s = through_end_step(&s);
    let hand = s.player(P0).hand.len();
    if s.pending.is_some() {
        let s = option(&s, P0, 0);
        assert_eq!(s.player(P0).hand.len(), hand);
    }
}

// ----- Sol'Kanar the Tainted -------------------------------------------------

/// Sol'Kanar the Tainted: "At the beginning of your end step, choose one that
/// hasn't been chosen — • Draw a card."
#[test]
fn solkanar_draws_a_card() {
    let s = Scenario::new()
        .battlefield(P0, &[SOLKANAR_THE_TAINTED])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::End && s.pending.is_some());
    assert!(
        matches!(s.pending, Some(Decision::TriggerMode { .. })),
        "{:?}",
        s.pending
    );
    let s = option(&s, P0, 0);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Sol'Kanar the Tainted: "• Each opponent loses 2 life and you gain 2 life."
#[test]
fn solkanar_drains_two() {
    let s = Scenario::new()
        .battlefield(P0, &[SOLKANAR_THE_TAINTED])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::End && s.pending.is_some());
    let s = option(&s, P0, 1);
    let s = resolve_top(&s);
    assert_eq!((s.player(P0).life, s.player(P1).life), (22, 18));
}

/// Sol'Kanar the Tainted: "• Sol'Kanar deals 3 damage to up to one other
/// target creature or planeswalker."
#[test]
fn solkanar_deals_three_damage_to_another_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[SOLKANAR_THE_TAINTED])
        .battlefield(P1, &[HILL_GIANT])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let giant = on_bf(&s, P1, &HILL_GIANT);
    let sol = on_bf(&s, P0, &SOLKANAR_THE_TAINTED);
    let s = advance_until(&s, |s| s.turn.step == Step::End && s.pending.is_some());
    let s = option(&s, P0, 2);
    // "Other": not Sol'Kanar itself.
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(sol)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose_targets(&s, P0, vec![Target::Object(giant)]);
    let s = resolve_top(&s);
    assert!(s.object(giant).is_none());
}

/// Sol'Kanar the Tainted: "• Exile Sol'Kanar, then return it to the
/// battlefield under an opponent's control."
#[test]
fn solkanar_gives_itself_to_an_opponent() {
    let s = Scenario::new()
        .battlefield(P0, &[SOLKANAR_THE_TAINTED])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::End && s.pending.is_some());
    let s = option(&s, P0, 3);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &SOLKANAR_THE_TAINTED).is_none());
    assert!(s.find_on_battlefield(P1, &SOLKANAR_THE_TAINTED).is_some());
}

/// Sol'Kanar the Tainted: "choose one that hasn't been chosen": next turn the
/// chosen mode isn't offered.
#[test]
fn solkanar_never_repeats_a_mode() {
    let s = Scenario::new()
        .battlefield(P0, &[SOLKANAR_THE_TAINTED])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::End && s.pending.is_some());
    let Some(Decision::TriggerMode { available, .. }) = &s.pending else {
        panic!("{:?}", s.pending);
    };
    assert_eq!(available, &vec![0, 1, 2, 3]);
    let s = option(&s, P0, 0);
    let s = resolve_top(&s);
    // Through the opponent's turn to P0's next end step.
    let s = advance_until(&s, |s| {
        s.turn.step == Step::End
            && s.turn.active_player == P0
            && s.turn.number > 1
            && s.pending.is_some()
    });
    let Some(Decision::TriggerMode { available, .. }) = &s.pending else {
        panic!("{:?}", s.pending);
    };
    assert_eq!(available, &vec![1, 2, 3], "draw a card was already chosen");
}

// ----- Soul of Windgrace -----------------------------------------------------

/// Soul of Windgrace: "Whenever Soul of Windgrace enters or attacks, you may
/// put a land card from a graveyard onto the battlefield tapped under your
/// control."
#[test]
fn soul_of_windgrace_takes_a_land_from_any_graveyard_when_it_enters() {
    let build = || {
        Scenario::new()
            .hand(P0, &[SOUL_OF_WINDGRACE])
            .graveyard(P0, &[FOREST])
            .graveyard(P1, &[MOUNTAIN, BEAR_CUB])
            .mana(P0, ManaType::Black, 1)
            .mana(P0, ManaType::Red, 1)
            .mana(P0, ManaType::Green, 1)
            .mana(P0, ManaType::Colorless, 1)
            .build()
    };
    let s = build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SOUL_OF_WINDGRACE,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    // An opponent's graveyard's land, under your control, tapped.
    let mountain = s.find_in_graveyard(P1, &MOUNTAIN).unwrap();
    let taken = choose(&s, P0, vec![mountain]);
    let land = on_bf(&taken, P0, &MOUNTAIN);
    assert!(taken.object(land).unwrap().tapped);
    assert_eq!(taken.object(land).unwrap().controller, P0);
    // Your own graveyard's land works too.
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let own = choose(&s, P0, vec![forest]);
    assert!(own.find_on_battlefield(P0, &FOREST).is_some());
    // "May": none.
    let none = choose(&s, P0, vec![]);
    assert!(none.find_on_battlefield(P0, &FOREST).is_none());
    assert!(none.find_on_battlefield(P0, &MOUNTAIN).is_none());
}

/// Soul of Windgrace: it attacks too.
#[test]
fn soul_of_windgrace_takes_a_land_when_it_attacks() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SOUL_OF_WINDGRACE])
        .graveyard(P1, &[MOUNTAIN])
        .build();
    let soul = on_bf(&s, P0, &SOUL_OF_WINDGRACE);
    let s = attack(&s, P0, &[soul], P1);
    let s = resolve_top(&s);
    let mountain = s.find_in_graveyard(P1, &MOUNTAIN).unwrap();
    let s = choose(&s, P0, vec![mountain]);
    assert!(s.find_on_battlefield(P0, &MOUNTAIN).is_some());
}

/// Soul of Windgrace: "{G}, Discard a land card: You gain 3 life." "{1}{R},
/// Discard a land card: Draw a card." "{2}{B}, Discard a land card: Soul of
/// Windgrace gains indestructible until end of turn. Tap it."
#[test]
fn soul_of_windgrace_discards_lands_for_effects() {
    let build = || {
        Scenario::new()
            .battlefield(P0, &[SOUL_OF_WINDGRACE])
            .hand(P0, &[FOREST, BEAR_CUB])
            .library(P0, &[SHOCK])
            .mana(P0, ManaType::Green, 1)
            .mana(P0, ManaType::Red, 2)
            .mana(P0, ManaType::Black, 1)
            .mana(P0, ManaType::Colorless, 2)
            .build()
    };
    let discard = |s: &GameState, card: &OracleId| Payment {
        additional: vec![AdditionalCost::Discard(s.find_in_hand(P0, card).unwrap())],
        ..Payment::from_pool()
    };
    let s = build();
    let soul = on_bf(&s, P0, &SOUL_OF_WINDGRACE);
    // Only a land card can be discarded.
    let life = ability_index(&s, soul, "You gain 3 life");
    assert!(activate(&s, P0, soul, life, vec![], discard(&s, &BEAR_CUB)).is_err());
    let gained = resolve_top(&activate(&s, P0, soul, life, vec![], discard(&s, &FOREST)).unwrap());
    assert_eq!(gained.player(P0).life, 23);
    assert!(gained.find_in_graveyard(P0, &FOREST).is_some());

    let draw = ability_index(&s, soul, "Draw a card");
    let drew = resolve_top(&activate(&s, P0, soul, draw, vec![], discard(&s, &FOREST)).unwrap());
    assert!(in_hand(&drew, &SHOCK));

    let indestructible = ability_index(&s, soul, "indestructible");
    let safe =
        resolve_top(&activate(&s, P0, soul, indestructible, vec![], discard(&s, &FOREST)).unwrap());
    assert!(safe.has_keyword(soul, Keyword::Indestructible));
    assert!(safe.object(soul).unwrap().tapped);
}

// ----- Stenn, Paranoid Partisan ----------------------------------------------

/// Stenn, Paranoid Partisan: "As Stenn enters, choose a card type other than
/// creature or land. Spells you cast of the chosen type cost {1} less to
/// cast."
#[test]
fn stenn_reduces_the_cost_of_the_chosen_type() {
    let s = Scenario::new()
        .hand(P0, &[STENN_PARANOID_PARTISAN, MIND_STONE, BEAR_CUB])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &STENN_PARANOID_PARTISAN,
        vec![],
        Payment::from_pool(),
    ));
    // Creature and land aren't offered.
    assert!(
        apply(
            &s,
            GameAction::ChooseName {
                player: P0,
                name: "Creature".into()
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    assert!(
        apply(
            &s,
            GameAction::ChooseName {
                player: P0,
                name: "Land".into()
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = name(&s, P0, "Artifact");
    // One colorless is left: Mind Stone ({2}) costs {1}.
    let stone = cast(&s, P0, &MIND_STONE, vec![], Payment::from_pool());
    assert_eq!(stone.player(P0).mana_pool.total(), 0, "paid {{1}}");
    // A creature spell isn't reduced.
    assert!(try_cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()).is_err());
}

/// Stenn, Paranoid Partisan: "{1}{W}{U}: Exile Stenn. Return it to the
/// battlefield under its owner's control at the beginning of the next end
/// step."
#[test]
fn stenn_blinks_itself_at_end_of_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[STENN_PARANOID_PARTISAN])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 1)
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let stenn = on_bf(&s, P0, &STENN_PARANOID_PARTISAN);
    let i = ability_index(&s, stenn, "Exile Stenn");
    let s = resolve_top(&activate(&s, P0, stenn, i, vec![], Payment::from_pool()).unwrap());
    assert!(
        s.find_on_battlefield(P0, &STENN_PARANOID_PARTISAN)
            .is_none()
    );
    let s = through_end_step(&s);
    // It returns as a new object and asks for its type again.
    assert!(
        matches!(s.pending, Some(Decision::EnterChoice { .. })),
        "{:?}",
        s.pending
    );
    let s = name(&s, P0, "Instant");
    assert!(
        s.find_on_battlefield(P0, &STENN_PARANOID_PARTISAN)
            .is_some()
    );
}

// ----- Tatyova, Steward of Tides ---------------------------------------------

/// Tatyova, Steward of Tides: "Whenever a land you control enters, if you
/// control seven or more lands, up to one target land you control becomes a
/// 3/3 Elemental creature with haste. It's still a land." and "Land creatures
/// you control have flying."
#[test]
fn tatyova_animates_a_land_with_seven_lands_and_land_creatures_fly() {
    let build = |lands: usize| {
        Scenario::new()
            .battlefield(P0, &[TATYOVA_STEWARD_OF_TIDES])
            .battlefield(P0, &vec![FOREST; lands])
            .battlefield(P1, &[PLAINS])
            .hand(P0, &[FOREST])
            .build()
    };
    // Six lands plus the one played: seven.
    let s = build(6);
    let target = s.find_all_on_battlefield(P0, &FOREST)[0];
    let s = play_land(&s, P0, &FOREST);
    assert!(
        matches!(s.pending, Some(Decision::TriggerTargets { .. })),
        "{:?}",
        s.pending
    );
    let s = choose_targets(&s, P0, vec![Target::Object(target)]);
    let s = resolve_top(&s);
    let c = s.characteristics(target).unwrap();
    assert!(c.types.contains(&CardType::Creature));
    assert!(c.types.contains(&CardType::Land), "it's still a land");
    assert!(c.has_subtype("Elemental"));
    assert_eq!((s.power(target), s.toughness(target)), (Some(3), Some(3)));
    assert!(s.has_keyword(target, Keyword::Haste));
    assert!(
        s.has_keyword(target, Keyword::Flying),
        "a land creature you control"
    );
    // "Up to one": none.
    let s = build(6);
    let s = play_land(&s, P0, &FOREST);
    let s = choose_targets(&s, P0, vec![]);
    let s = resolve_top(&s);
    assert!(s.permanents().filter(|o| o.card.name == "Forest").all(|o| {
        !s.characteristics(o.id)
            .unwrap()
            .types
            .contains(&CardType::Creature)
    }));
    // Only six lands in all: no trigger.
    let s = build(5);
    let s = play_land(&s, P0, &FOREST);
    assert!(s.pending.is_none() && s.stack.is_empty(), "{:?}", s.pending);
}

// ----- Tori D'Avenant, Fury Rider --------------------------------------------

/// Tori D'Avenant, Fury Rider: "Vigilance, trample. Whenever Tori D'Avenant
/// attacks, all other attacking creatures you control get +1/+1 until end of
/// turn. Other red attacking creatures you control gain trample until end of
/// turn. Untap each other white attacking creature you control."
#[test]
fn tori_davenant_pumps_other_attackers_and_untaps_white_ones() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(
            P0,
            &[
                TORI_DAVENANT_FURY_RIDER,
                HILL_GIANT,
                SAVANNAH_LIONS,
                BEAR_CUB,
                GRIZZLY_BEARS,
            ],
        )
        .build();
    let tori = on_bf(&s, P0, &TORI_DAVENANT_FURY_RIDER);
    let giant = on_bf(&s, P0, &HILL_GIANT);
    let lions = on_bf(&s, P0, &SAVANNAH_LIONS);
    let cub = on_bf(&s, P0, &BEAR_CUB);
    let home = on_bf(&s, P0, &GRIZZLY_BEARS);
    assert!(s.has_keyword(tori, Keyword::Vigilance));
    assert!(s.has_keyword(tori, Keyword::Trample));
    let s = attack(&s, P0, &[tori, giant, lions, cub], P1);
    assert!(s.object(lions).unwrap().tapped);
    let s = resolve_top(&s);
    // +1/+1 for the others, not Tori, not the creature that stayed home.
    assert_eq!((s.power(giant), s.toughness(giant)), (Some(4), Some(4)));
    assert_eq!((s.power(lions), s.toughness(lions)), (Some(3), Some(2)));
    assert_eq!((s.power(cub), s.toughness(cub)), (Some(3), Some(3)));
    assert_eq!((s.power(tori), s.toughness(tori)), (Some(3), Some(3)));
    assert_eq!(s.power(home), Some(2));
    // Red attackers gain trample; others don't.
    assert!(s.has_keyword(giant, Keyword::Trample));
    assert!(!s.has_keyword(cub, Keyword::Trample));
    assert!(!s.has_keyword(lions, Keyword::Trample));
    // White attackers untap; green and red ones stay tapped.
    assert!(!s.object(lions).unwrap().tapped, "white attacker untapped");
    assert!(s.object(giant).unwrap().tapped);
    assert!(s.object(cub).unwrap().tapped);
}

// ----- Tura Kennerüd, Skyknight ----------------------------------------------

/// Tura Kennerüd, Skyknight: "Flying. Whenever you cast an instant or sorcery
/// spell, create a 1/1 white Soldier creature token."
#[test]
fn tura_kennerud_makes_a_soldier_for_each_instant_or_sorcery() {
    let s = Scenario::new()
        .battlefield(P0, &[TURA_KENNERUD_SKYKNIGHT])
        .hand(P0, &[SHOCK, BEAR_CUB])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 2)
        .build();
    let tura = on_bf(&s, P0, &TURA_KENNERUD_SKYKNIGHT);
    assert!(s.has_keyword(tura, Keyword::Flying));
    let cub = cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool());
    assert_eq!(cub.stack.len(), 1, "a creature spell doesn't trigger it");
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let soldiers = named(&s, P0, "Soldier Token");
    assert_eq!(soldiers.len(), 1);
    assert_eq!(
        (s.power(soldiers[0]), s.toughness(soldiers[0])),
        (Some(1), Some(1))
    );
}

// ----- Uurg, Spawn of Turg ---------------------------------------------------

/// Uurg, Spawn of Turg: "Uurg's power is equal to the number of land cards in
/// your graveyard."
#[test]
fn uurg_power_counts_land_cards_in_your_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[UURG_SPAWN_OF_TURG])
        .graveyard(P0, &[FOREST, SWAMP, BEAR_CUB])
        .graveyard(P1, &[ISLAND])
        .build();
    let uurg = on_bf(&s, P0, &UURG_SPAWN_OF_TURG);
    assert_eq!((s.power(uurg), s.toughness(uurg)), (Some(2), Some(5)));
}

/// Uurg, Spawn of Turg: "At the beginning of your upkeep, surveil 1."
#[test]
fn uurg_surveils_at_your_upkeep() {
    let s = Scenario::new()
        .battlefield(P0, &[UURG_SPAWN_OF_TURG])
        .library(P0, &[FOREST, BEAR_CUB])
        .unknown_library(P1, 3)
        .step(Step::End)
        .active_player(P1)
        .build();
    let s = advance_until(&s, |s| s.pending.is_some() || !s.stack.is_empty());
    let s = if s.pending.is_none() {
        resolve_top(&s)
    } else {
        s
    };
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert!(
        s.find_in_graveyard(P0, &FOREST).is_some(),
        "surveilled away"
    );
    let uurg = on_bf(&s, P0, &UURG_SPAWN_OF_TURG);
    assert_eq!(s.power(uurg), Some(1));
}

/// Uurg, Spawn of Turg: "{B}{G}, Sacrifice a land: You gain 2 life."
#[test]
fn uurg_sacrifices_a_land_to_gain_life() {
    let s = Scenario::new()
        .battlefield(P0, &[UURG_SPAWN_OF_TURG, FOREST])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .build();
    let uurg = on_bf(&s, P0, &UURG_SPAWN_OF_TURG);
    let forest = on_bf(&s, P0, &FOREST);
    let i = ability_index(&s, uurg, "You gain 2 life");
    let paid = Payment {
        additional: vec![AdditionalCost::Sacrifice(forest)],
        ..Payment::from_pool()
    };
    // Not a creature.
    let bad = Payment {
        additional: vec![AdditionalCost::Sacrifice(uurg)],
        ..Payment::from_pool()
    };
    assert!(activate(&s, P0, uurg, i, vec![], bad).is_err());
    let s = resolve_top(&activate(&s, P0, uurg, i, vec![], paid).unwrap());
    assert_eq!(s.player(P0).life, 22);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
}

// ----- Vohar, Vodalian Desecrator --------------------------------------------

/// Vohar, Vodalian Desecrator: "{T}: Draw a card, then discard a card. If you
/// discarded an instant or sorcery card this way, each opponent loses 1 life
/// and you gain 1 life."
#[test]
fn vohar_drains_when_it_loots_away_an_instant() {
    let build = || {
        Scenario::new()
            .battlefield(P0, &[VOHAR_VODALIAN_DESECRATOR])
            .hand(P0, &[SHOCK])
            .library(P0, &[BEAR_CUB])
            .build()
    };
    let s = build();
    let vohar = on_bf(&s, P0, &VOHAR_VODALIAN_DESECRATOR);
    let i = ability_index(&s, vohar, "Draw a card, then discard");
    let s = resolve_top(&activate(&s, P0, vohar, i, vec![], Payment::from_pool()).unwrap());
    let shock = s.find_in_hand(P0, &SHOCK).unwrap();
    let s = choose(&s, P0, vec![shock]);
    assert_eq!((s.player(P0).life, s.player(P1).life), (21, 19));
    // Discarding the creature instead: no drain.
    let s = build();
    let s = resolve_top(&activate(&s, P0, vohar_of(&s), i, vec![], Payment::from_pool()).unwrap());
    let cub = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    let s = choose(&s, P0, vec![cub]);
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 20));
}

fn vohar_of(s: &GameState) -> ObjectId {
    on_bf(s, P0, &VOHAR_VODALIAN_DESECRATOR)
}

/// Vohar, Vodalian Desecrator: "{2}, Sacrifice Vohar: You may cast target
/// instant or sorcery card from your graveyard this turn. If that spell would
/// be put into your graveyard, exile it instead. Activate only as a sorcery."
#[test]
fn vohar_sacrifices_to_recast_an_instant_which_is_then_exiled() {
    let s = Scenario::new()
        .battlefield(P0, &[VOHAR_VODALIAN_DESECRATOR])
        .graveyard(P0, &[SHOCK, BEAR_CUB])
        .mana(P0, ManaType::Colorless, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let vohar = on_bf(&s, P0, &VOHAR_VODALIAN_DESECRATOR);
    let shock = s.find_in_graveyard(P0, &SHOCK).unwrap();
    let cub = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let i = ability_index(&s, vohar, "Sacrifice Vohar");
    // Only an instant or sorcery card is a legal target.
    assert!(
        activate(
            &s,
            P0,
            vohar,
            i,
            vec![Target::Object(cub)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            vohar,
            i,
            vec![Target::Object(shock)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.object(vohar).is_none(), "sacrificed");
    let shock = s.find_in_graveyard(P0, &SHOCK).unwrap();
    let s = cast_from(
        &s,
        P0,
        shock,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 18);
    assert!(s.find_in_graveyard(P0, &SHOCK).is_none(), "exiled instead");
    assert!(
        s.exile
            .iter()
            .any(|id| s.object(*id).unwrap().card.name == "Shock")
    );
}

// ----- Zar Ojanen, Scion of Efrava -------------------------------------------

/// Zar Ojanen, Scion of Efrava: "Domain — Whenever Zar Ojanen becomes tapped,
/// put a +1/+1 counter on each creature you control with toughness less than
/// the number of basic land types among lands you control."
#[test]
fn zar_ojanen_puts_counters_on_small_creatures_when_it_taps() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(
            P0,
            &[
                ZAR_OJANEN_SCION_OF_EFRAVA,
                SAVANNAH_LIONS,
                BEAR_CUB,
                FOREST,
                PLAINS,
            ],
        )
        .battlefield(P1, &[RAFF_WEATHERLIGHT_STALWART, FOREST])
        .build();
    let zar = on_bf(&s, P0, &ZAR_OJANEN_SCION_OF_EFRAVA);
    let lions = on_bf(&s, P0, &SAVANNAH_LIONS);
    let cub = on_bf(&s, P0, &BEAR_CUB);
    let s = attack(&s, P0, &[zar], P1);
    let s = resolve_top(&s);
    // Two basic land types: toughness 1 only (Savannah Lions 2/1).
    assert_eq!(plus_counters(&s, lions), 1);
    assert_eq!(plus_counters(&s, cub), 0);
    assert_eq!(plus_counters(&s, zar), 0);
    assert_eq!(
        plus_counters(&s, on_bf(&s, P1, &RAFF_WEATHERLIGHT_STALWART)),
        0,
        "only your creatures"
    );
}

// ----- Zur, Eternal Schemer --------------------------------------------------

/// Zur, Eternal Schemer: "Flying. Enchantment creatures you control have
/// deathtouch, lifelink, and hexproof." and "{1}{W}: Target non-Aura
/// enchantment you control becomes a creature in addition to its other types
/// and has base power and base toughness each equal to its mana value."
#[test]
fn zur_animates_a_nonaura_enchantment_and_gives_it_keywords() {
    let s = Scenario::new()
        .battlefield(P0, &[ZUR_ETERNAL_SCHEMER, ABUNDANCE, BEAR_CUB])
        .battlefield(P1, &[HILL_GIANT])
        .attached(P0, &PACIFISM, P1, &HILL_GIANT)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let zur = on_bf(&s, P0, &ZUR_ETERNAL_SCHEMER);
    assert!(s.has_keyword(zur, Keyword::Flying));
    assert!(
        !s.has_keyword(zur, Keyword::Deathtouch),
        "Zur isn't an enchantment"
    );
    let abundance = on_bf(&s, P0, &ABUNDANCE);
    let i = ability_index(&s, zur, "base power and base toughness");
    // A creature, or an Aura, isn't a legal target.
    let bear = on_bf(&s, P0, &BEAR_CUB);
    assert!(
        activate(
            &s,
            P0,
            zur,
            i,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err()
    );
    let pacifism = on_bf(&s, P0, &PACIFISM);
    assert!(
        activate(
            &s,
            P0,
            zur,
            i,
            vec![Target::Object(pacifism)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            zur,
            i,
            vec![Target::Object(abundance)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let c = s.characteristics(abundance).unwrap();
    assert!(c.types.contains(&CardType::Creature));
    assert!(c.types.contains(&CardType::Enchantment));
    // Abundance's mana value is 4.
    assert_eq!(
        (s.power(abundance), s.toughness(abundance)),
        (Some(4), Some(4))
    );
    assert!(s.has_keyword(abundance, Keyword::Deathtouch));
    assert!(s.has_keyword(abundance, Keyword::Lifelink));
    assert!(s.has_keyword(abundance, Keyword::Hexproof));
    assert!(
        !s.has_keyword(bear, Keyword::Deathtouch),
        "not an enchantment creature"
    );
}

/// Meria, Scholar of Antiquity: the artifacts must be nontoken.
#[test]
fn meria_cannot_tap_artifact_tokens() {
    let s = Scenario::new()
        .battlefield(P0, &[MERIA_SCHOLAR_OF_ANTIQUITY, MIND_STONE])
        .permanent(P0, token(&token_ids::TREASURE).unwrap())
        .library(P0, &[BEAR_CUB])
        .build();
    let meria = on_bf(&s, P0, &MERIA_SCHOLAR_OF_ANTIQUITY);
    let stone = on_bf(&s, P0, &MIND_STONE);
    let treasure = s.find_on_battlefield_named(P0, "Treasure Token").unwrap();
    let i = ability_index(&s, meria, "Exile the top card");
    let with_token = Payment {
        additional: vec![AdditionalCost::Tap(vec![stone, treasure])],
        ..Payment::from_pool()
    };
    assert!(activate(&s, P0, meria, i, vec![], with_token).is_err());
    let mana = s
        .abilities_of(meria)
        .iter()
        .position(|a| matches!(a, Ability::Activated(x) if x.mana_ability))
        .unwrap();
    let token_only = Payment {
        additional: vec![AdditionalCost::Tap(vec![treasure])],
        ..Payment::from_pool()
    };
    assert!(activate(&s, P0, meria, mana, vec![], token_only).is_err());
}

/// Sol'Kanar the Tainted: returned under an opponent's control it's a new
/// object, so its modes start over.
#[test]
fn solkanar_returned_to_an_opponent_has_every_mode_again() {
    let s = Scenario::new()
        .battlefield(P0, &[SOLKANAR_THE_TAINTED])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::End && s.pending.is_some());
    let s = option(&s, P0, 3);
    let s = resolve_top(&s);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::End && s.turn.active_player == P1 && s.pending.is_some()
    });
    let Some(Decision::TriggerMode {
        player, available, ..
    }) = &s.pending
    else {
        panic!("{:?}", s.pending);
    };
    assert_eq!(*player, P1);
    assert_eq!(available, &vec![0, 1, 2, 3]);
}

/// Rith: "an opponent controlled" is judged as the damage was dealt (rule
/// 110.2): an opponent's indestructible creature dealt excess damage, then
/// stolen, still counts.
#[test]
fn rith_judges_the_controller_as_the_damage_was_dealt() {
    let s = Scenario::new()
        .battlefield(P0, &[RITH_LIBERATED_PRIMEVAL])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .attached(P1, &INDESTRUCTIBILITY, P1, &GRIZZLY_BEARS)
        .hand(P0, &[LIGHTNING_BOLT, ACT_OF_TREASON])
        .mana(P0, ManaType::Red, 4)
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let bears = on_bf(&s, P1, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&cast(
        &s,
        P0,
        &ACT_OF_TREASON,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(bears).unwrap().controller, P0);
    let s = through_end_step(&s);
    assert_eq!(named(&s, P0, "Dragon Token").len(), 1);
}
