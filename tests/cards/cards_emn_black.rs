//! Behaviour tests for the black Eldritch Moon (EMN) cards: each test
//! casts, activates, triggers or attacks with the card and checks the result
//! against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

/// Answers a pending trigger-target choice with `targets`, if one is asked.
fn targets_if_asked(s: &GameState, targets: Vec<Target>) -> GameState {
    if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(s, P0, targets)
    } else {
        s.clone()
    }
}

/// Casts `card` from P0's hand for its emerge cost, sacrificing `sacrificed`.
fn emerge(s: &GameState, card: &OracleId, sacrificed: ObjectId) -> GameState {
    let id = s.find_in_hand(P0, card).unwrap();
    cast_from(
        s,
        P0,
        id,
        vec![],
        Payment {
            alternative: Some(AlternativeCost::Emerge),
            additional: vec![AdditionalCost::Emerge(sacrificed)],
            ..Payment::from_pool()
        },
    )
    .unwrap()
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

/// Abundant Maw: emerge sacrificing Hill Giant (mana value 4) costs
/// {2}{B}; casting it drains the opponent for 3.
#[test]
fn abundant_maw_emerges_and_drains_three() {
    let s = Scenario::new()
        .battlefield(P0, &[HILL_GIANT])
        .hand(P0, &[ABUNDANT_MAW])
        .mana(P0, ManaType::Black, 3)
        .build();
    let giant = bf(&s, P0, &HILL_GIANT);
    let s = emerge(&s, &ABUNDANT_MAW, giant);
    assert!(s.find_in_graveyard(P0, &HILL_GIANT).is_some());
    assert!(s.player(P0).mana_pool.is_empty(), "{{2}}{{B}} paid");
    let s = resolve_top(&targets_if_asked(&s, vec![Target::Player(P1)]));
    assert_eq!((s.player(P0).life, s.player(P1).life), (23, 17));
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &ABUNDANT_MAW).is_some());
}

/// Distended Mindbender: the opponent discards a nonland card with mana
/// value 3 or less and a card with mana value 4 or greater, chosen by its
/// caster; a land stays.
#[test]
fn distended_mindbender_takes_a_cheap_and_an_expensive_card() {
    let s = Scenario::new()
        .battlefield(P0, &[HILL_GIANT])
        .hand(P0, &[DISTENDED_MINDBENDER])
        .hand(P1, &[GRIZZLY_BEARS, SIEGE_WURM, FOREST])
        .mana(P0, ManaType::Black, 3)
        .build();
    let giant = bf(&s, P0, &HILL_GIANT);
    let s = emerge(&s, &DISTENDED_MINDBENDER, giant);
    let s = resolve_top(&targets_if_asked(&s, vec![Target::Player(P1)]));
    let bears = s.find_in_hand(P1, &GRIZZLY_BEARS).unwrap();
    let wurm = s.find_in_hand(P1, &SIEGE_WURM).unwrap();
    let forest = s.find_in_hand(P1, &FOREST).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![forest, wurm]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "a land isn't a nonland card"
    );
    let s = choose(&s, P0, vec![bears, wurm]);
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P1, &SIEGE_WURM).is_some());
    assert!(s.find_in_hand(P1, &FOREST).is_some());
}

/// Distended Mindbender (rule 609.3): with only a cheap nonland card and a
/// land in the opponent's hand, its caster chooses the one card that meets
/// a description; with only lands, nothing is discarded.
#[test]
fn distended_mindbender_takes_what_meets_the_descriptions() {
    let cast_against = |hand: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, &[HILL_GIANT])
            .hand(P0, &[DISTENDED_MINDBENDER])
            .hand(P1, hand)
            .mana(P0, ManaType::Black, 3)
            .build();
        let giant = bf(&s, P0, &HILL_GIANT);
        let s = emerge(&s, &DISTENDED_MINDBENDER, giant);
        resolve_top(&targets_if_asked(&s, vec![Target::Player(P1)]))
    };
    let s = cast_against(&[OPT, FOREST]);
    let opt = s.find_in_hand(P1, &OPT).unwrap();
    let forest = s.find_in_hand(P1, &FOREST).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![opt, forest]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "a land meets neither description"
    );
    let s = choose(&s, P0, vec![opt]);
    assert!(s.find_in_graveyard(P1, &OPT).is_some());
    assert!(s.find_in_hand(P1, &FOREST).is_some());

    let s = cast_against(&[FOREST, ISLAND]);
    let s = if s.pending.is_some() {
        choose(&s, P0, vec![])
    } else {
        s
    };
    assert_eq!(s.player(P1).hand.len(), 2, "nothing is discarded");
}

/// Borrowed Malevolence: both modes cost {B} plus escalate {2}.
#[test]
fn borrowed_malevolence_escalates() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[BORROWED_MALEVOLENCE])
        .mana(P0, ManaType::Black, 3)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let s = cast_modes(
        &s,
        &BORROWED_MALEVOLENCE,
        vec![0, 1],
        vec![Target::Object(bears), Target::Object(lions)],
        vec![],
    )
    .unwrap();
    assert!(s.player(P0).mana_pool.is_empty(), "{{B}}{{2}} paid");
    let s = resolve_top(&s);
    assert_eq!(s.power(bears), Some(3));
    assert!(s.find_in_graveyard(P1, &SAVANNAH_LIONS).is_some());
}

/// Collective Brutality: escalate by discarding a card; -2/-2 and a drain.
#[test]
fn collective_brutality_escalates_by_discarding() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[COLLECTIVE_BRUTALITY, FOREST])
        .hand(P1, &[LIGHTNING_BOLT, FOREST])
        .mana(P0, ManaType::Black, 2)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let targets = vec![Target::Object(bears), Target::Player(P1)];
    assert!(
        cast_modes(
            &s,
            &COLLECTIVE_BRUTALITY,
            vec![1, 2],
            targets.clone(),
            vec![]
        )
        .is_err(),
        "a discard is due"
    );
    let s = cast_modes(
        &s,
        &COLLECTIVE_BRUTALITY,
        vec![1, 2],
        targets,
        vec![AdditionalCost::Discard(forest)],
    )
    .unwrap();
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert_eq!((s.player(P0).life, s.player(P1).life), (22, 18));
}

/// Collective Brutality's first mode: an instant or sorcery card from the
/// opponent's hand is discarded.
#[test]
fn collective_brutality_takes_an_instant() {
    let s = Scenario::new()
        .hand(P0, &[COLLECTIVE_BRUTALITY])
        .hand(P1, &[LIGHTNING_BOLT, GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = cast_modes(
        &s,
        &COLLECTIVE_BRUTALITY,
        vec![0],
        vec![Target::Player(P1)],
        vec![],
    )
    .unwrap();
    let s = resolve_top(&s);
    let bolt = s.find_in_hand(P1, &LIGHTNING_BOLT).unwrap();
    let s = choose(&s, P0, vec![bolt]);
    assert!(s.find_in_graveyard(P1, &LIGHTNING_BOLT).is_some());
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
}

/// Resolves the stack until it's empty or a decision is pending.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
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

/// A creature, a land, an instant and an artifact: four card types.
fn four_types() -> [OracleId; 4] {
    [GRIZZLY_BEARS, FOREST, LIGHTNING_BOLT, SLAYERS_CLEAVER]
}

/// Discards `card` (from P0's hand) with the test discarder; it lands in
/// exile with its madness trigger on the stack.
fn discard_to_madness(s: &GameState, card: &OracleId) -> GameState {
    let c = s.find_in_hand(P0, card).unwrap();
    let d = s.find_on_battlefield_named(P0, "Discarder").unwrap();
    activate(
        s,
        P0,
        d,
        0,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Discard(c)],
            ..Payment::default()
        },
    )
    .unwrap()
}

/// Boon of Emrakul: enchanted creature gets +3/-3.
#[test]
fn boon_of_emrakul_gives_plus_three_minus_three() {
    let s = Scenario::new()
        .battlefield(P0, &[SIEGE_WURM])
        .attached(P0, &BOON_OF_EMRAKUL, P0, &SIEGE_WURM)
        .build();
    let wurm = bf(&s, P0, &SIEGE_WURM);
    assert_eq!((s.power(wurm), s.toughness(wurm)), (Some(8), Some(2)));
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[BOON_OF_EMRAKUL])
        .mana(P0, ManaType::Black, 3)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = cast_resolved(&s, &BOON_OF_EMRAKUL, vec![Target::Object(bears)]);
    let s = act(&s, GameAction::pass(P0));
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
}

/// Certain Death: destroys, then its controller loses 2 and you gain 2.
#[test]
fn certain_death_destroys_and_drains() {
    let s = Scenario::new()
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[CERTAIN_DEATH])
        .mana(P0, ManaType::Black, 6)
        .build();
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let s = cast_resolved(&s, &CERTAIN_DEATH, vec![Target::Object(lions)]);
    assert!(s.find_in_graveyard(P1, &SAVANNAH_LIONS).is_some());
    assert_eq!((s.player(P0).life, s.player(P1).life), (22, 18));
}

/// Certain Death: a creature that survives (indestructible) still costs its
/// controller 2 life; an illegal target means no life changes.
#[test]
fn certain_death_rulings() {
    let s = Scenario::new()
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[CERTAIN_DEATH])
        .hand(P1, &[ADAMANT_WILL, LONG_ROAD_HOME])
        .mana(P0, ManaType::Black, 6)
        .mana(P1, ManaType::White, 4)
        .build();
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let s = cast(
        &s,
        P0,
        &CERTAIN_DEATH,
        vec![Target::Object(lions)],
        Payment::from_pool(),
    );
    let s = act(&s, GameAction::pass(P0));
    let saved = cast(
        &s,
        P1,
        &ADAMANT_WILL,
        vec![Target::Object(lions)],
        Payment::from_pool(),
    );
    let saved = settle(&saved);
    assert!(saved.find_on_battlefield(P1, &SAVANNAH_LIONS).is_some());
    assert_eq!((saved.player(P0).life, saved.player(P1).life), (22, 18));
    // The target leaves: the spell is countered on resolution, no life changes.
    let gone = cast(
        &s,
        P1,
        &LONG_ROAD_HOME,
        vec![Target::Object(lions)],
        Payment::from_pool(),
    );
    let gone = settle(&gone);
    assert_eq!((gone.player(P0).life, gone.player(P1).life), (20, 20));
}

/// Cryptbreaker: discard for a Zombie; tap three Zombies (itself counts) to
/// draw and lose 1 life.
#[test]
fn cryptbreaker_makes_zombies_and_draws() {
    let s = Scenario::new()
        .battlefield(P0, &[CRYPTBREAKER])
        .hand(P0, &[FOREST])
        .mana(P0, ManaType::Black, 2)
        .build();
    let c = bf(&s, P0, &CRYPTBREAKER);
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let i = ability_index(&s, c, "Discard a card");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            c,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Discard(forest)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert_eq!(tokens_named(&s, P0, "Zombie Token").len(), 1);

    let s = Scenario::new()
        .battlefield(P0, &[CRYPTBREAKER, WAILING_GHOUL, GAVONY_UNHALLOWED])
        .unknown_library(P0, 5)
        .build();
    let c = bf(&s, P0, &CRYPTBREAKER);
    let ghoul = bf(&s, P0, &WAILING_GHOUL);
    let gavony = bf(&s, P0, &GAVONY_UNHALLOWED);
    let i = ability_index(&s, c, "Tap three untapped Zombies");
    let tap = |ids: Vec<ObjectId>| Payment {
        additional: vec![AdditionalCost::Tap(ids)],
        ..Payment::from_pool()
    };
    assert!(activate(&s, P0, c, i, vec![], tap(vec![c, ghoul])).is_err());
    let s = resolve_top(&activate(&s, P0, c, i, vec![], tap(vec![c, ghoul, gavony])).unwrap());
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P0).life, 19);
    assert!(s.object(c).unwrap().tapped);
}

/// Dark Salvation: X Zombies for the target player, then the creature gets
/// -1/-1 for each Zombie that player controls; either target is optional.
#[test]
fn dark_salvation_makes_zombies_and_shrinks() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[DARK_SALVATION])
        .mana(P0, ManaType::Black, 5)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &DARK_SALVATION,
        vec![Target::Player(P0), Target::Object(giant)],
        2,
        Payment::from_pool(),
    ));
    assert_eq!(tokens_named(&s, P0, "Zombie Token").len(), 2);
    assert_eq!((s.power(giant), s.toughness(giant)), (Some(1), Some(1)));
}

/// Dark Salvation: the opponent can be the recipient; counts that player's
/// existing Zombies; no creature target just makes tokens.
#[test]
fn dark_salvation_counts_the_targeted_players_zombies() {
    let s = Scenario::new()
        .battlefield(P1, &[WAILING_GHOUL, SIEGE_WURM])
        .hand(P0, &[DARK_SALVATION])
        .mana(P0, ManaType::Black, 3)
        .build();
    let wurm = bf(&s, P1, &SIEGE_WURM);
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &DARK_SALVATION,
        vec![Target::Player(P1), Target::Object(wurm)],
        1,
        Payment::from_pool(),
    ));
    assert_eq!(tokens_named(&s, P1, "Zombie Token").len(), 1);
    assert_eq!(
        s.power(wurm),
        Some(3),
        "two Zombies: the Ghoul and the token"
    );
    let s = Scenario::new()
        .hand(P0, &[DARK_SALVATION])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &DARK_SALVATION,
        vec![Target::Player(P0), Target::Unchosen],
        1,
        Payment::from_pool(),
    ));
    assert_eq!(tokens_named(&s, P0, "Zombie Token").len(), 1);
}

/// Dusk Feaster: costs {2} less with delirium.
#[test]
fn dusk_feaster_costs_two_less_with_delirium() {
    let build = |gy: &[OracleId]| {
        Scenario::new()
            .hand(P0, &[DUSK_FEASTER])
            .graveyard(P0, gy)
            .mana(P0, ManaType::Black, 5)
            .build()
    };
    let s = build(&four_types());
    let s = cast_resolved(&s, &DUSK_FEASTER, vec![]);
    let feaster = bf(&s, P0, &DUSK_FEASTER);
    assert!(s.has_keyword(feaster, Keyword::Flying));
    assert_eq!((s.power(feaster), s.toughness(feaster)), (Some(4), Some(5)));
    let s = build(&four_types()[..3]);
    assert!(try_cast(&s, P0, &DUSK_FEASTER, vec![], Payment::from_pool()).is_err());
}

/// Gavony Unhallowed: another creature of yours dying gives it a counter; an
/// opponent's creature or itself doesn't.
#[test]
fn gavony_unhallowed_grows_when_your_creatures_die() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[GAVONY_UNHALLOWED, GRIZZLY_BEARS])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P1, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 2)
        .build();
    let gavony = bf(&s, P0, &GAVONY_UNHALLOWED);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let s = settle(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(lions)],
        Payment::from_pool(),
    ));
    assert_eq!(counters(&s, gavony), 0);
    let s = settle(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(counters(&s, gavony), 1);
    assert_eq!(s.power(gavony), Some(3));
}

/// Graf Harvest: Zombies you control have menace; {3}{B}, exile a creature
/// card from your graveyard: a Zombie token.
#[test]
fn graf_harvest_gives_menace_and_makes_zombies() {
    let s = Scenario::new()
        .battlefield(P0, &[GRAF_HARVEST, WAILING_GHOUL, GRIZZLY_BEARS])
        .battlefield(P1, &[HAUNTED_DEAD])
        .graveyard(P0, &[SAVANNAH_LIONS, FOREST])
        .mana(P0, ManaType::Black, 4)
        .build();
    assert!(s.has_keyword(bf(&s, P0, &WAILING_GHOUL), Keyword::Menace));
    assert!(!s.has_keyword(bf(&s, P0, &GRIZZLY_BEARS), Keyword::Menace));
    assert!(!s.has_keyword(bf(&s, P1, &HAUNTED_DEAD), Keyword::Menace));
    let harvest = bf(&s, P0, &GRAF_HARVEST);
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let lions = s.find_in_graveyard(P0, &SAVANNAH_LIONS).unwrap();
    let i = ability_index(&s, harvest, "Exile a creature card");
    let pay = |o| Payment {
        additional: vec![AdditionalCost::Exile(o)],
        ..Payment::from_pool()
    };
    assert!(activate(&s, P0, harvest, i, vec![], pay(forest)).is_err());
    let s = resolve_top(&activate(&s, P0, harvest, i, vec![], pay(lions)).unwrap());
    let zombies = tokens_named(&s, P0, "Zombie Token");
    assert_eq!(zombies.len(), 1);
    assert!(s.has_keyword(zombies[0], Keyword::Menace));
}

/// Graf Rats and Midnight Scavengers meld into Chittering Host at the
/// beginning of combat on your turn; its enters trigger pumps the others.
#[test]
fn graf_rats_and_midnight_scavengers_meld() {
    let s = Scenario::new()
        .battlefield(P0, &[GRAF_RATS, MIDNIGHT_SCAVENGERS, GRIZZLY_BEARS])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::BeginningOfCombat && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    let host = bf(&s, P0, &CHITTERING_HOST);
    assert!(s.find_on_battlefield(P0, &GRAF_RATS).is_none());
    assert!(s.find_on_battlefield(P0, &MIDNIGHT_SCAVENGERS).is_none());
    assert_eq!((s.power(host), s.toughness(host)), (Some(5), Some(6)));
    assert!(s.has_keyword(host, Keyword::Haste) && s.has_keyword(host, Keyword::Menace));
    let s = resolve_top(&s);
    assert_eq!(s.power(bears), Some(3));
    assert!(s.has_keyword(bears, Keyword::Menace));
    assert!(!s.has_keyword(host, Keyword::Haste) || s.power(host) == Some(5));
    // Someone else's Scavengers: no meld.
    let o = Scenario::new()
        .battlefield(P0, &[GRAF_RATS])
        .battlefield(P1, &[MIDNIGHT_SCAVENGERS])
        .build();
    let o = advance_until(&o, |s| s.turn.step == Step::BeginningOfCombat);
    assert!(o.stack.is_empty());
}

/// Midnight Scavengers: may return a creature card with mana value 3 or
/// less from your graveyard to your hand.
#[test]
fn midnight_scavengers_returns_a_cheap_creature() {
    let s = Scenario::new()
        .hand(P0, &[MIDNIGHT_SCAVENGERS])
        .graveyard(P0, &[GRIZZLY_BEARS, SIEGE_WURM, FOREST])
        .mana(P0, ManaType::Black, 5)
        .build();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let wurm = s.find_in_graveyard(P0, &SIEGE_WURM).unwrap();
    let s = cast_resolved(&s, &MIDNIGHT_SCAVENGERS, vec![]);
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(wurm)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    let declined = option(&s, P0, 0);
    assert!(declined.find_in_hand(P0, &GRIZZLY_BEARS).is_none());
    let s = option(&s, P0, 1);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
}

/// Haunted Dead: a Spirit when it enters; from the graveyard, discarding
/// two cards returns it tapped.
#[test]
fn haunted_dead_makes_a_spirit_and_comes_back() {
    let s = Scenario::new()
        .hand(P0, &[HAUNTED_DEAD])
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = resolve_top(&cast_resolved(&s, &HAUNTED_DEAD, vec![]));
    assert_eq!(tokens_named(&s, P0, "Spirit Token").len(), 1);
    let s = Scenario::new()
        .graveyard(P0, &[HAUNTED_DEAD])
        .hand(P0, &[FOREST, PLAINS, ISLAND])
        .mana(P0, ManaType::Black, 2)
        .build();
    let dead = s.find_in_graveyard(P0, &HAUNTED_DEAD).unwrap();
    let i = ability_index(&s, dead, "Return this card");
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let plains = s.find_in_hand(P0, &PLAINS).unwrap();
    let pay = |cards: Vec<ObjectId>| Payment {
        additional: cards.into_iter().map(AdditionalCost::Discard).collect(),
        ..Payment::from_pool()
    };
    assert!(activate(&s, P0, dead, i, vec![], pay(vec![forest])).is_err());
    let s = resolve_top(&activate(&s, P0, dead, i, vec![], pay(vec![forest, plains])).unwrap());
    let back = bf(&s, P0, &HAUNTED_DEAD);
    assert!(s.object(back).unwrap().tapped);
    assert_eq!(s.player(P0).hand.len(), 1);
    // Its enters trigger fires again.
    let s = resolve_top(&s);
    assert_eq!(tokens_named(&s, P0, "Spirit Token").len(), 1);
}

/// Liliana, the Last Hope: +1 shrinks a creature until your next turn (it
/// can be used without a target); -2 mills two and returns a creature card.
#[test]
fn liliana_the_last_hope_plus_and_minus() {
    let s = Scenario::new()
        .battlefield(P0, &[LILIANA_THE_LAST_HOPE])
        .battlefield(P1, &[HILL_GIANT])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let lili = bf(&s, P0, &LILIANA_THE_LAST_HOPE);
    let giant = bf(&s, P1, &HILL_GIANT);
    let i = ability_index(&s, lili, "Up to one target creature");
    let none = resolve_top(
        &activate(
            &s,
            P0,
            lili,
            i,
            vec![Target::Unchosen],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(none.object(lili).unwrap().counter(&CounterKind::Loyalty), 4);
    let s = resolve_top(
        &activate(
            &s,
            P0,
            lili,
            i,
            vec![Target::Object(giant)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!((s.power(giant), s.toughness(giant)), (Some(1), Some(2)));
}

/// Liliana's +1 lasts until your next turn, not end of turn.
#[test]
fn liliana_the_last_hope_lasts_until_your_next_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[LILIANA_THE_LAST_HOPE])
        .battlefield(P1, &[HILL_GIANT])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let lili = bf(&s, P0, &LILIANA_THE_LAST_HOPE);
    let giant = bf(&s, P1, &HILL_GIANT);
    let i = ability_index(&s, lili, "Up to one target creature");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            lili,
            i,
            vec![Target::Object(giant)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::End
    });
    assert_eq!((s.power(giant), s.toughness(giant)), (Some(1), Some(2)));
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Upkeep
    });
    assert_eq!((s.power(giant), s.toughness(giant)), (Some(3), Some(3)));
}

#[test]
fn liliana_the_last_hope_minus_two_mills_and_returns_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[LILIANA_THE_LAST_HOPE])
        .library(P0, &[GRIZZLY_BEARS, FOREST, FOREST])
        .build();
    let lili = bf(&s, P0, &LILIANA_THE_LAST_HOPE);
    let i = ability_index(&s, lili, "Mill two cards");
    let s = resolve_top(&activate(&s, P0, lili, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.object(lili).unwrap().counter(&CounterKind::Loyalty), 1);
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![forest]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "not a creature card"
    );
    let s = choose(&s, P0, vec![bears]);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
}

/// Liliana's emblem: at your end step, X Zombies where X is two plus the
/// Zombies you control (two with none).
#[test]
fn liliana_the_last_hope_emblem_makes_zombies() {
    let build = |zombie: bool| {
        let sc = Scenario::new()
            .battlefield(P0, &[LILIANA_THE_LAST_HOPE])
            .counters(P0, &LILIANA_THE_LAST_HOPE, CounterKind::Loyalty, 4)
            .unknown_library(P0, 10)
            .unknown_library(P1, 10);
        if zombie {
            sc.battlefield(P0, &[WAILING_GHOUL]).build()
        } else {
            sc.build()
        }
    };
    for (zombie, expected) in [(false, 2), (true, 3)] {
        let s = build(zombie);
        let lili = bf(&s, P0, &LILIANA_THE_LAST_HOPE);
        let i = ability_index(&s, lili, "You get an emblem");
        let s = resolve_top(&activate(&s, P0, lili, i, vec![], Payment::from_pool()).unwrap());
        assert!(s.find_on_battlefield(P0, &LILIANA_THE_LAST_HOPE).is_none());
        let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
        let s = resolve_top(&s);
        assert_eq!(
            tokens_named(&s, P0, "Zombie Token").len(),
            expected,
            "zombie: {zombie}"
        );
    }
}

/// Liliana's Elite: +1/+1 for each creature card in your graveyard.
#[test]
fn lilianas_elite_counts_creature_cards_in_your_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[LILIANAS_ELITE])
        .graveyard(P0, &[GRIZZLY_BEARS, SAVANNAH_LIONS, FOREST])
        .graveyard(P1, &[HILL_GIANT])
        .build();
    let elite = bf(&s, P0, &LILIANAS_ELITE);
    assert_eq!((s.power(elite), s.toughness(elite)), (Some(3), Some(3)));
}

/// Markov Crusader: lifelink, and haste while you control another Vampire.
#[test]
fn markov_crusader_has_haste_with_another_vampire() {
    let alone = Scenario::new().battlefield(P0, &[MARKOV_CRUSADER]).build();
    let c = bf(&alone, P0, &MARKOV_CRUSADER);
    assert!(alone.has_keyword(c, Keyword::Lifelink));
    assert!(!alone.has_keyword(c, Keyword::Haste));
    let s = Scenario::new()
        .battlefield(P0, &[MARKOV_CRUSADER, VAMPIRE_CUTTHROAT])
        .build();
    assert!(s.has_keyword(bf(&s, P0, &MARKOV_CRUSADER), Keyword::Haste));
    let opp = Scenario::new()
        .battlefield(P0, &[MARKOV_CRUSADER])
        .battlefield(P1, &[VAMPIRE_CUTTHROAT])
        .build();
    assert!(!opp.has_keyword(bf(&opp, P0, &MARKOV_CRUSADER), Keyword::Haste));
}

/// Noosegraf Mob: enters with five counters; each spell any player casts
/// removes one and makes a Zombie for you.
#[test]
fn noosegraf_mob_makes_zombies_as_spells_are_cast() {
    let s = Scenario::new()
        .hand(P0, &[NOOSEGRAF_MOB])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Black, 6)
        .mana(P1, ManaType::Red, 1)
        .build();
    let s = cast_resolved(&s, &NOOSEGRAF_MOB, vec![]);
    let mob = bf(&s, P0, &NOOSEGRAF_MOB);
    assert_eq!(counters(&s, mob), 5);
    assert_eq!((s.power(mob), s.toughness(mob)), (Some(5), Some(5)));
    let s = act(&s, GameAction::pass(P0));
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    // The trigger resolves before the spell.
    let s = resolve_top(&s);
    assert_eq!(counters(&s, mob), 4);
    assert_eq!(tokens_named(&s, P0, "Zombie Token").len(), 1);
    assert_eq!(s.player(P0).life, 20, "the Bolt hasn't resolved");
}

/// Noosegraf Mob with no counters left does nothing.
#[test]
fn noosegraf_mob_without_counters_does_nothing() {
    let s = Scenario::new()
        .battlefield(P0, &[NOOSEGRAF_MOB, WAILING_GHOUL])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = settle(&s);
    assert!(tokens_named(&s, P0, "Zombie Token").is_empty());
}

/// Oath of Liliana: each opponent sacrifices a creature; at each end step a
/// Zombie if a planeswalker entered under your control this turn.
#[test]
fn oath_of_liliana_edicts_and_makes_zombies() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
        .hand(P0, &[OATH_OF_LILIANA, LILIANA_THE_LAST_HOPE])
        .mana(P0, ManaType::Black, 6)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let s = resolve_top(&cast_resolved(&s, &OATH_OF_LILIANA, vec![]));
    let s = choose(&s, P1, vec![lions]);
    assert!(s.find_in_graveyard(P1, &SAVANNAH_LIONS).is_some());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
    let s = cast_resolved(&s, &LILIANA_THE_LAST_HOPE, vec![]);
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert_eq!(tokens_named(&s, P0, "Zombie Token").len(), 1);
    // No planeswalker this turn: no Zombie at the next end step (P1's).
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::End
    });
    assert!(s.stack.is_empty());
}

/// Olivia's Dragoon: discard a card for flying until end of turn.
#[test]
fn olivias_dragoon_discards_for_flying() {
    let s = Scenario::new()
        .battlefield(P0, &[OLIVIAS_DRAGOON])
        .hand(P0, &[FOREST])
        .build();
    let d = bf(&s, P0, &OLIVIAS_DRAGOON);
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let i = ability_index(&s, d, "Discard a card");
    assert!(!s.has_keyword(d, Keyword::Flying));
    let s = resolve_top(
        &activate(
            &s,
            P0,
            d,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Discard(forest)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert!(s.has_keyword(d, Keyword::Flying));
}

/// Prying Questions: the opponent loses 3 life and puts a card from their
/// hand on top of their library (of their choice); an empty hand just loses
/// life.
#[test]
fn prying_questions_drains_and_tops() {
    let s = Scenario::new()
        .hand(P0, &[PRYING_QUESTIONS])
        .hand(P1, &[FOREST, GRIZZLY_BEARS])
        .library(P1, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::Black, 3)
        .build();
    let forest = s.find_in_hand(P1, &FOREST).unwrap();
    let s = cast_resolved(&s, &PRYING_QUESTIONS, vec![Target::Player(P1)]);
    assert_eq!(s.player(P1).life, 17);
    let s = choose(&s, P1, vec![forest]);
    assert_eq!(s.player(P1).hand.len(), 1);
    assert!(find_in_library(&s, P1, &FOREST).is_some());
    let top = s.player(P1).library.first().copied().unwrap();
    assert_eq!(s.object(top).unwrap().card.name, "Forest");
    let empty = Scenario::new()
        .hand(P0, &[PRYING_QUESTIONS])
        .mana(P0, ManaType::Black, 3)
        .build();
    let empty = cast_resolved(&empty, &PRYING_QUESTIONS, vec![Target::Player(P1)]);
    assert_eq!(empty.player(P1).life, 17);
}

/// Ruthless Disposal: discard a card and sacrifice a creature as costs; two
/// target creatures get -13/-13; one of the targets can be the sacrificed
/// creature.
#[test]
fn ruthless_disposal_kills_two_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SIEGE_WURM, HILL_GIANT])
        .hand(P0, &[RUTHLESS_DISPOSAL, FOREST])
        .mana(P0, ManaType::Black, 5)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let wurm = bf(&s, P1, &SIEGE_WURM);
    let giant = bf(&s, P1, &HILL_GIANT);
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let pay = |extra: Vec<AdditionalCost>| Payment {
        additional: extra,
        ..Payment::from_pool()
    };
    assert!(
        try_cast(
            &s,
            P0,
            &RUTHLESS_DISPOSAL,
            vec![Target::Object(wurm), Target::Object(giant)],
            pay(vec![AdditionalCost::Discard(forest)])
        )
        .is_err()
    );
    assert!(
        try_cast(
            &s,
            P0,
            &RUTHLESS_DISPOSAL,
            vec![Target::Object(wurm)],
            pay(vec![
                AdditionalCost::Discard(forest),
                AdditionalCost::Sacrifice(bears)
            ])
        )
        .is_err()
    );
    let s = resolve_top(
        &try_cast(
            &s,
            P0,
            &RUTHLESS_DISPOSAL,
            vec![Target::Object(wurm), Target::Object(giant)],
            pay(vec![
                AdditionalCost::Discard(forest),
                AdditionalCost::Sacrifice(bears),
            ]),
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P1, &SIEGE_WURM).is_some());
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

/// Ruthless Disposal: the sacrificed creature may be one of the targets.
#[test]
fn ruthless_disposal_can_target_the_sacrificed_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SIEGE_WURM])
        .hand(P0, &[RUTHLESS_DISPOSAL, FOREST])
        .mana(P0, ManaType::Black, 5)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let wurm = bf(&s, P1, &SIEGE_WURM);
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RUTHLESS_DISPOSAL,
        vec![Target::Object(bears), Target::Object(wurm)],
        Payment {
            additional: vec![
                AdditionalCost::Discard(forest),
                AdditionalCost::Sacrifice(bears),
            ],
            ..Payment::from_pool()
        },
    ));
    assert!(
        s.find_in_graveyard(P1, &SIEGE_WURM).is_some(),
        "the other still shrinks"
    );
}

/// Skirsdag Supplicant: each player loses 2 life; both at 2 life is a draw.
#[test]
fn skirsdag_supplicant_drains_everyone() {
    let s = Scenario::new()
        .battlefield(P0, &[SKIRSDAG_SUPPLICANT])
        .hand(P0, &[FOREST])
        .mana(P0, ManaType::Black, 1)
        .build();
    let c = bf(&s, P0, &SKIRSDAG_SUPPLICANT);
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let i = ability_index(&s, c, "Each player loses 2 life");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            c,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Discard(forest)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert_eq!((s.player(P0).life, s.player(P1).life), (18, 18));
}

/// Strange Augmentation: +1/+1, +3/+3 with delirium.
#[test]
fn strange_augmentation_has_delirium() {
    let mk = |gy: &[OracleId]| {
        Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS])
            .attached(P0, &STRANGE_AUGMENTATION, P0, &GRIZZLY_BEARS)
            .graveyard(P0, gy)
            .build()
    };
    let s = mk(&[]);
    assert_eq!(s.power(bf(&s, P0, &GRIZZLY_BEARS)), Some(3));
    let s = mk(&four_types());
    assert_eq!(s.power(bf(&s, P0, &GRIZZLY_BEARS)), Some(5));
    assert_eq!(s.toughness(bf(&s, P0, &GRIZZLY_BEARS)), Some(5));
}

/// Stromkirk Condemned: discarding pumps your Vampires, once each turn.
#[test]
fn stromkirk_condemned_pumps_vampires_once_a_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[STROMKIRK_CONDEMNED, VAMPIRE_CUTTHROAT, GRIZZLY_BEARS])
        .battlefield(P1, &[WEIRDED_VAMPIRE])
        .hand(P0, &[FOREST, PLAINS])
        .build();
    let c = bf(&s, P0, &STROMKIRK_CONDEMNED);
    let cutthroat = bf(&s, P0, &VAMPIRE_CUTTHROAT);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let theirs = bf(&s, P1, &WEIRDED_VAMPIRE);
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let plains = s.find_in_hand(P0, &PLAINS).unwrap();
    let i = ability_index(&s, c, "Vampires you control get");
    let pay = |o| Payment {
        additional: vec![AdditionalCost::Discard(o)],
        ..Payment::from_pool()
    };
    let s = resolve_top(&activate(&s, P0, c, i, vec![], pay(forest)).unwrap());
    assert_eq!(s.power(c), Some(3));
    assert_eq!(s.power(cutthroat), Some(2));
    assert_eq!(s.power(bears), Some(2));
    assert_eq!(s.power(theirs), Some(3));
    assert!(activate(&s, P0, c, i, vec![], pay(plains)).is_err());
}

/// Succumb to Temptation: draw two cards and lose 2 life.
#[test]
fn succumb_to_temptation_draws_two_and_loses_two() {
    let s = Scenario::new()
        .hand(P0, &[SUCCUMB_TO_TEMPTATION])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = cast_resolved(&s, &SUCCUMB_TO_TEMPTATION, vec![]);
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.player(P0).life, 18);
}

/// Thraben Foulbloods: 3/2, 4/3 with menace under delirium.
#[test]
fn thraben_foulbloods_has_delirium() {
    let s = Scenario::new()
        .battlefield(P0, &[THRABEN_FOULBLOODS])
        .build();
    let f = bf(&s, P0, &THRABEN_FOULBLOODS);
    assert_eq!((s.power(f), s.toughness(f)), (Some(3), Some(2)));
    assert!(!s.has_keyword(f, Keyword::Menace));
    let s = Scenario::new()
        .battlefield(P0, &[THRABEN_FOULBLOODS])
        .graveyard(P0, &four_types())
        .build();
    let f = bf(&s, P0, &THRABEN_FOULBLOODS);
    assert_eq!((s.power(f), s.toughness(f)), (Some(4), Some(3)));
    assert!(s.has_keyword(f, Keyword::Menace));
}

/// Tree of Perdition: exchange target opponent's life total with its
/// toughness.
#[test]
fn tree_of_perdition_exchanges_life_with_toughness() {
    let s = Scenario::new()
        .battlefield(P0, &[TREE_OF_PERDITION])
        .life(P1, 7)
        .build();
    let tree = bf(&s, P0, &TREE_OF_PERDITION);
    let i = ability_index(&s, tree, "Exchange target opponent");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            tree,
            i,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 13);
    assert_eq!(s.toughness(tree), Some(7));
}

/// Tree of Perdition: if it left the battlefield, nothing is exchanged.
#[test]
fn tree_of_perdition_gone_does_nothing() {
    let s = Scenario::new()
        .battlefield(P0, &[TREE_OF_PERDITION])
        .hand(P0, &[LONG_ROAD_HOME])
        .mana(P0, ManaType::White, 2)
        .life(P1, 7)
        .build();
    let tree = bf(&s, P0, &TREE_OF_PERDITION);
    let i = ability_index(&s, tree, "Exchange target opponent");
    let s = activate(
        &s,
        P0,
        tree,
        i,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = cast(
        &s,
        P0,
        &LONG_ROAD_HOME,
        vec![Target::Object(tree)],
        Payment::from_pool(),
    );
    let s = settle(&s);
    assert_eq!(s.player(P1).life, 7);
}

/// Vampire Cutthroat: skulk and lifelink.
#[test]
fn vampire_cutthroat_skulks() {
    let s = Scenario::new()
        .battlefield(P0, &[VAMPIRE_CUTTHROAT])
        .battlefield(P1, &[SAVANNAH_LIONS, THRABEN_STANDARD_BEARER])
        .unknown_library(P1, 5)
        .build();
    let c = bf(&s, P0, &VAMPIRE_CUTTHROAT);
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let small = bf(&s, P1, &THRABEN_STANDARD_BEARER);
    let s = attack(&to_declare_attackers(&s), P0, &[c], P1);
    let s = to_declare_blockers(&s);
    assert!(try_declare_blocks(&s, P1, &[(lions, c)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(small, c)]).is_ok());
    assert!(s.has_keyword(c, Keyword::Lifelink));
}

/// Voldaren Pariah: sacrifice three other creatures to transform; Abolisher
/// makes the opponent sacrifice three creatures.
#[test]
fn voldaren_pariah_transforms_and_the_opponent_sacrifices() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                VOLDAREN_PARIAH_ABOLISHER_OF_BLOODLINES,
                GRIZZLY_BEARS,
                SAVANNAH_LIONS,
                HILL_GIANT,
            ],
        )
        .battlefield(
            P1,
            &[SIEGE_WURM, WAILING_GHOUL, HAUNTED_DEAD, GAVONY_UNHALLOWED],
        )
        .build();
    let pariah = bf(&s, P0, &VOLDAREN_PARIAH_ABOLISHER_OF_BLOODLINES);
    let others = [
        bf(&s, P0, &GRIZZLY_BEARS),
        bf(&s, P0, &SAVANNAH_LIONS),
        bf(&s, P0, &HILL_GIANT),
    ];
    let i = ability_index(&s, pariah, "Sacrifice three other creatures");
    let pay = |ids: &[ObjectId]| Payment {
        additional: ids.iter().map(|o| AdditionalCost::Sacrifice(*o)).collect(),
        ..Payment::from_pool()
    };
    assert!(activate(&s, P0, pariah, i, vec![], pay(&others[..2])).is_err());
    let s = resolve_top(&activate(&s, P0, pariah, i, vec![], pay(&others)).unwrap());
    assert_eq!(face_name(&s, pariah), "Abolisher of Bloodlines");
    assert_eq!((s.power(pariah), s.toughness(pariah)), (Some(6), Some(5)));
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    let theirs: Vec<_> = [SIEGE_WURM, WAILING_GHOUL, HAUNTED_DEAD]
        .iter()
        .map(|c| bf(&s, P1, c))
        .collect();
    let s = choose(&s, P1, theirs);
    assert_eq!(s.permanents_controlled_by(P1).len(), 1);
}

/// Voldaren Pariah: madness {B}{B}{B}.
#[test]
fn voldaren_pariah_has_madness() {
    let s = Scenario::new()
        .permanent(P0, discarder())
        .hand(P0, &[VOLDAREN_PARIAH_ABOLISHER_OF_BLOODLINES])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = discard_to_madness(&s, &VOLDAREN_PARIAH_ABOLISHER_OF_BLOODLINES);
    let card = exiled(&s, &VOLDAREN_PARIAH_ABOLISHER_OF_BLOODLINES);
    let s = resolve_top(&s);
    let s = settle(
        &cast_from(
            &s,
            P0,
            card,
            vec![],
            Payment {
                alternative: Some(AlternativeCost::Madness),
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert!(
        s.find_on_battlefield(P0, &VOLDAREN_PARIAH_ABOLISHER_OF_BLOODLINES)
            .is_some()
    );
}

/// Wailing Ghoul: mills two cards when it enters.
#[test]
fn wailing_ghoul_mills_two() {
    let s = Scenario::new()
        .hand(P0, &[WAILING_GHOUL])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = resolve_top(&cast_resolved(&s, &WAILING_GHOUL, vec![]));
    assert_eq!(s.player(P0).graveyard.len(), 2);
    assert_eq!(s.player(P0).library.len(), 3);
}

/// Weirded Vampire: madness {2}{B}.
#[test]
fn weirded_vampire_has_madness() {
    let s = Scenario::new()
        .permanent(P0, discarder())
        .hand(P0, &[WEIRDED_VAMPIRE])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = discard_to_madness(&s, &WEIRDED_VAMPIRE);
    let card = exiled(&s, &WEIRDED_VAMPIRE);
    let s = resolve_top(&s);
    let s = settle(
        &cast_from(
            &s,
            P0,
            card,
            vec![],
            Payment {
                alternative: Some(AlternativeCost::Madness),
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P0, &WEIRDED_VAMPIRE).is_some());
    assert!(s.player(P0).mana_pool.is_empty());
}

/// Whispers of Emrakul: one random discard, two with delirium.
#[test]
fn whispers_of_emrakul_discards_at_random() {
    let build = |gy: &[OracleId]| {
        Scenario::new()
            .hand(P0, &[WHISPERS_OF_EMRAKUL])
            .hand(P1, &[FOREST, PLAINS, ISLAND])
            .graveyard(P0, gy)
            .mana(P0, ManaType::Black, 2)
            .build()
    };
    let s = cast_resolved(&build(&[]), &WHISPERS_OF_EMRAKUL, vec![Target::Player(P1)]);
    assert_eq!(s.player(P1).hand.len(), 2);
    let s = cast_resolved(
        &build(&four_types()),
        &WHISPERS_OF_EMRAKUL,
        vec![Target::Player(P1)],
    );
    assert_eq!(s.player(P1).hand.len(), 1);
}

/// Abolisher of Bloodlines: with fewer than three creatures, the opponent
/// sacrifices as many as it can.
#[test]
fn abolisher_of_bloodlines_sacrifices_as_many_as_able() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                VOLDAREN_PARIAH_ABOLISHER_OF_BLOODLINES,
                GRIZZLY_BEARS,
                SAVANNAH_LIONS,
                HILL_GIANT,
            ],
        )
        .battlefield(P1, &[SIEGE_WURM, WAILING_GHOUL])
        .build();
    let pariah = bf(&s, P0, &VOLDAREN_PARIAH_ABOLISHER_OF_BLOODLINES);
    let i = ability_index(&s, pariah, "Sacrifice three other creatures");
    let ids = [
        bf(&s, P0, &GRIZZLY_BEARS),
        bf(&s, P0, &SAVANNAH_LIONS),
        bf(&s, P0, &HILL_GIANT),
    ];
    let s = resolve_top(
        &activate(
            &s,
            P0,
            pariah,
            i,
            vec![],
            Payment {
                additional: ids.iter().map(|o| AdditionalCost::Sacrifice(*o)).collect(),
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = settle(&s);
    assert!(s.permanents_controlled_by(P1).is_empty());
}
