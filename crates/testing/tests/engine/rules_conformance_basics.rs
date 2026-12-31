//! Rules conformance: the game's basic concepts, the parts of a card and
//! the card types, written from the Comprehensive Rules text rather than
//! from cards: the golden rules, players, colors, mana, numbers and
//! symbols, cards, emblems, targets, costs, life, drawing and counters
//! (100-122, but 103/104 in `rules_conformance_game`, 109-113 in
//! `rules_conformance_objects`, 116/117 elsewhere, 120 in
//! `rules_conformance_damage`), the parts of a card (200-209) and the card
//! types (300-308, but Auras and planeswalkers in
//! `rules_conformance_objects`). Behaviour the topic suites already test
//! isn't repeated here.

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

fn id(name: &str) -> OracleId {
    OracleId::new(format!("test-basics-{name}"))
}

fn mana(cost: &str) -> Cost {
    Cost::Mana(ManaCost::parse(cost).unwrap())
}

/// A vanilla Beast creature.
fn creature(name: &str, cost: &str, power: i32, toughness: i32) -> CardDefinition {
    CardDefinition::creature(id(name), name, cost, &["Beast"], power, toughness)
}

/// A free instant: `targets`, `effect`.
fn instant(name: &str, targets: Vec<TargetSpec>, effect: Effect) -> CardDefinition {
    CardDefinition::instant(id(name), name, "{0}").spell(targets, effect)
}

/// A free sorcery: `targets`, `effect`.
fn sorcery(name: &str, targets: Vec<TargetSpec>, effect: Effect) -> CardDefinition {
    CardDefinition::sorcery(id(name), name, "{0}").spell(targets, effect)
}

/// A free activated ability with this text.
fn ability(text: &str, targets: Vec<TargetSpec>, effect: Effect) -> Ability {
    Ability::activated(vec![mana("{0}")], targets, effect).with_text(text)
}

/// An artifact with these abilities.
fn artifact(name: &str, abilities: Vec<Ability>) -> CardDefinition {
    abilities.into_iter().fold(
        CardDefinition::artifact(id(name), name, "{0}"),
        CardDefinition::with_ability,
    )
}

/// An enchantment with these static abilities.
fn enchantment(name: &str, statics: Vec<StaticAbility>) -> CardDefinition {
    statics.into_iter().fold(
        CardDefinition::enchantment(id(name), name, "{0}"),
        |c, a| c.with_ability(Ability::Static(a)),
    )
}

/// "Target creature [changes] until end of turn."
fn target_becomes(name: &str, changes: CharacteristicChanges) -> CardDefinition {
    instant(
        name,
        vec![TargetSpec::creature()],
        Effect::until_end_of_turn(
            Objects::Target(0),
            ContinuousEffectKind::Characteristics(changes),
        ),
    )
}

fn bf(s: &GameState, player: PlayerId, name: &str) -> ObjectId {
    s.find_on_battlefield_named(player, name)
        .unwrap_or_else(|| panic!("{name} not on the battlefield"))
}

fn hand(s: &GameState, player: PlayerId, name: &str) -> ObjectId {
    s.find_in_hand_named(player, name)
        .unwrap_or_else(|| panic!("{name} not in hand"))
}

fn resolve_all(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn try_cast_named(
    s: &GameState,
    player: PlayerId,
    name: &str,
    targets: Vec<Target>,
) -> Result<GameState, InvalidAction> {
    cast_from(
        s,
        player,
        hand(s, player, name),
        targets,
        Payment::from_pool(),
    )
}

/// Casts the card named `name` from `player`'s hand, paying from the pool.
fn cast_named(s: &GameState, player: PlayerId, name: &str, targets: Vec<Target>) -> GameState {
    try_cast_named(s, player, name, targets).unwrap_or_else(|e| panic!("{e}"))
}

/// Casts and resolves (with anything it triggers).
fn cast_resolve(s: &GameState, player: PlayerId, name: &str, targets: Vec<Target>) -> GameState {
    resolve_all(&cast_named(s, player, name, targets))
}

fn activate_named(
    s: &GameState,
    player: PlayerId,
    source: ObjectId,
    text: &str,
    targets: Vec<Target>,
) -> Result<GameState, InvalidAction> {
    let index = ability_index(s, source, text);
    activate(s, player, source, index, targets, Payment::from_pool())
}

fn matching(s: &GameState, filter: ObjectFilter) -> Vec<ObjectId> {
    s.objects_matching(&filter, P0, None)
}

fn draws(s: &GameState) -> Vec<PlayerId> {
    s.history
        .this_turn
        .iter()
        .filter_map(|e| match e {
            GameEvent::Drew { player, .. } => Some(*player),
            _ => None,
        })
        .collect()
}

// ----- 100-102: the game, the golden rules, players ----------------------

/// A distinct vanilla deck of `n` cards named `<prefix> 0` ...
fn deck(prefix: &str, n: usize) -> Vec<CardDefinition> {
    (0..n)
        .map(|i| creature(&format!("{prefix} {i}"), "{1}", 1, 1))
        .collect()
}

/// Rules 100.1 / 100.1a / 100.2 / 102.2 / 119.1: a two-player game begins
/// with two players, each with their own deck (their library and hand hold
/// only their own cards) and a starting life total of 20; each player's
/// opponent is the other player, so "target opponent" can only be them.
#[test]
fn a_two_player_game_each_player_with_their_own_deck() {
    let mut config = GameConfig::two_player(deck("Ours", 20), deck("Theirs", 20));
    config.mulligans = false;
    config.starting_player = Some(P0);
    let s = GameState::new(config).unwrap();
    assert_eq!(s.players_in_game().count(), 2);
    for (p, prefix) in [(P0, "Ours"), (P1, "Theirs")] {
        assert_eq!(s.player(p).life, 20, "rule 119.1");
        let player = s.player(p);
        let cards: Vec<ObjectId> = player.library.iter().chain(&player.hand).copied().collect();
        assert_eq!(cards.len(), 20);
        for c in cards {
            let o = s.object(c).unwrap();
            assert_eq!(o.owner, p);
            assert!(o.card.name.starts_with(prefix), "{}", o.card.name);
        }
    }
    assert_eq!(s.opponents(P0), vec![P1]);
    assert_eq!(s.opponents(P1), vec![P0]);

    let zap = instant(
        "Opponent Zap",
        vec![TargetSpec::opponent()],
        Effect::LoseLife {
            player: PlayerRef::Target(0),
            amount: Amount::Fixed(1),
        },
    );
    let s = Scenario::new().card_in_hand(P0, zap).build();
    assert!(try_cast_named(&s, P0, "Opponent Zap", vec![Target::Player(P0)]).is_err());
    let s = cast_resolve(&s, P0, "Opponent Zap", vec![Target::Player(P1)]);
    assert_eq!(s.player(P1).life, 19);
}

/// Rules 100.4 / 400.11: a player's sideboard is their own cards outside
/// the game: a wish finds a card in its caster's sideboard, never in the
/// opponent's.
#[test]
fn a_wish_finds_only_its_casters_sideboard() {
    let wish = sorcery(
        "Test Wish",
        vec![],
        Effect::from_outside_game_to_hand(
            ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Artifact),
        ),
    );
    let s = Scenario::new()
        .card_in_hand(P0, wish)
        .sideboard(P0, &[MIND_STONE])
        .sideboard(P1, &[SOL_RING])
        .build();
    let s = cast_resolve(&s, P0, "Test Wish", vec![]);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::FromOutsideGame { candidates, .. },
        ..
    }) = &s.pending
    else {
        panic!("a wish: {:?}", s.pending);
    };
    assert_eq!(candidates, &vec![0], "P0's Mind Stone only");
    let s = option(&s, P0, 0);
    assert!(s.find_in_hand(P0, &MIND_STONE).is_some());
    assert!(s.player(P0).sideboard.is_empty());
    assert_eq!(s.player(P1).sideboard.len(), 1);
}

/// Rule 101.2a: "can't beats can" doesn't cover adding and removing
/// abilities: those simply apply in timestamp order (613.7). A creature
/// that lost all its abilities and then gains flying has flying; one that
/// gained flying and then lost all its abilities hasn't.
#[test]
fn adding_and_removing_abilities_follow_timestamps_not_cant_beats_can() {
    let strip = || {
        target_becomes(
            "Strip",
            CharacteristicChanges {
                lose_all_abilities: true,
                ..Default::default()
            },
        )
    };
    let wings = || {
        instant(
            "Wings",
            vec![TargetSpec::creature()],
            Effect::gain_keyword(Objects::Target(0), Keyword::Flying),
        )
    };
    let s = Scenario::new()
        .permanent(P0, creature("Bird", "{0}", 1, 1))
        .card_in_hand(P0, strip())
        .card_in_hand(P0, wings())
        .build();
    let bird = bf(&s, P0, "Bird");
    let lost_then_gained = cast_resolve(&s, P0, "Strip", vec![Target::Object(bird)]);
    let lost_then_gained = cast_resolve(&lost_then_gained, P0, "Wings", vec![Target::Object(bird)]);
    assert!(lost_then_gained.has_keyword(bird, Keyword::Flying));
    let gained_then_lost = cast_resolve(&s, P0, "Wings", vec![Target::Object(bird)]);
    let gained_then_lost = cast_resolve(&gained_then_lost, P0, "Strip", vec![Target::Object(bird)]);
    assert!(!gained_then_lost.has_keyword(bird, Keyword::Flying));
}

/// Rules 101.4 / 101.4b: "each player sacrifices a creature": the active
/// player chooses first, then the other player, knowing that choice; the
/// sacrifices happen together once both have chosen.
#[test]
fn each_player_chooses_in_apnap_order_knowing_the_earlier_choices() {
    let edict = sorcery(
        "Edict",
        vec![],
        Effect::PlayerSacrifices {
            player: PlayerRef::EachPlayer,
            filter: ObjectFilter::creature().you_control(),
            count: Amount::Fixed(1),
        },
    );
    let s = Scenario::new()
        .permanent(P0, creature("Ours A", "{0}", 1, 1))
        .permanent(P0, creature("Ours B", "{0}", 1, 1))
        .permanent(P1, creature("Theirs A", "{0}", 1, 1))
        .permanent(P1, creature("Theirs B", "{0}", 1, 1))
        .card_in_hand(P0, edict)
        .build();
    let s = cast_resolve(&s, P0, "Edict", vec![]);
    let Some(Decision::EffectChoice { player, .. }) = &s.pending else {
        panic!("a choice: {:?}", s.pending);
    };
    assert_eq!(*player, P0, "the active player first");
    let ours = bf(&s, P0, "Ours A");
    let s = choose(&s, P0, vec![ours]);
    let Some(Decision::EffectChoice { player, .. }) = &s.pending else {
        panic!("a choice: {:?}", s.pending);
    };
    assert_eq!(*player, P1, "then the other player");
    assert!(
        s.find_on_battlefield_named(P0, "Ours A").is_some(),
        "chosen, not yet sacrificed"
    );
    let theirs = bf(&s, P1, "Theirs B");
    let s = resolve_all(&choose(&s, P1, vec![theirs]));
    assert!(s.find_in_graveyard_named(P0, "Ours A").is_some());
    assert!(s.find_in_graveyard_named(P1, "Theirs B").is_some());
    assert!(s.find_on_battlefield_named(P0, "Ours B").is_some());
    assert!(s.find_on_battlefield_named(P1, "Theirs A").is_some());
}

/// Rule 101.4c: a player making several choices at once makes them in the
/// order the rules give: a modal triggered ability's mode is chosen before
/// its targets (603.3c), so only the chosen mode's target is asked for.
#[test]
fn several_choices_at_once_are_made_in_the_order_given() {
    let watcher = creature("Watcher", "{0}", 1, 1).with_ability(
        Ability::triggered_modal(
            Trigger::this_enters(),
            None,
            vec![
                (
                    vec![TargetSpec::player()],
                    Effect::LoseLife {
                        player: PlayerRef::Target(0),
                        amount: Amount::Fixed(2),
                    },
                ),
                (vec![TargetSpec::creature()], Effect::damage(1, 0)),
            ],
            false,
        )
        .with_text("When this creature enters, choose one —"),
    );
    let s = Scenario::new()
        .card_in_hand(P0, watcher)
        .permanent(P1, creature("Victim", "{0}", 1, 1))
        .build();
    let s = resolve_top(&cast_named(&s, P0, "Watcher", vec![]));
    assert!(
        matches!(s.pending, Some(Decision::TriggerMode { .. })),
        "the mode first: {:?}",
        s.pending
    );
    let s = option(&s, P0, 1);
    assert!(
        matches!(s.pending, Some(Decision::TriggerTargets { .. })),
        "then the chosen mode's targets: {:?}",
        s.pending
    );
    let victim = bf(&s, P1, "Victim");
    let s = resolve_all(&choose_targets(&s, P0, vec![Target::Object(victim)]));
    assert!(s.find_in_graveyard_named(P1, "Victim").is_some());
    assert_eq!(s.player(P1).life, 20);
}

// ----- 105 / 202.2: colors -------------------------------------------------

/// Rules 105.2a / 202.2 / 202.2a / 202.2b / 202.2c: an object is the colors
/// of the mana symbols in its mana cost: {1}{R} and {R}{R} are red (one
/// color, monocolored), {W}{U} is white and blue (multicolored), {3} is
/// colorless.
#[test]
fn an_objects_colors_come_from_its_mana_cost() {
    let s = Scenario::new()
        .permanent(P0, creature("Red One", "{1}{R}", 1, 1))
        .permanent(P0, creature("Red Two", "{R}{R}", 1, 1))
        .permanent(P0, creature("Gold", "{W}{U}", 1, 1))
        .permanent(P0, creature("Grey", "{3}", 1, 1))
        .build();
    let colors = |name: &str| s.characteristics(bf(&s, P0, name)).unwrap().colors;
    assert_eq!(colors("Red One"), vec![Color::Red]);
    assert_eq!(colors("Red Two"), vec![Color::Red]);
    let mut gold = colors("Gold");
    gold.sort();
    let mut white_blue = vec![Color::White, Color::Blue];
    white_blue.sort();
    assert_eq!(gold, white_blue);
    assert!(colors("Grey").is_empty());
    let mut mono = matching(&s, ObjectFilter::creature().monocolored());
    mono.sort();
    let mut reds = vec![bf(&s, P0, "Red One"), bf(&s, P0, "Red Two")];
    reds.sort();
    assert_eq!(mono, reds);
    assert_eq!(
        matching(&s, ObjectFilter::creature().multicolored()),
        vec![bf(&s, P0, "Gold")]
    );
}

/// Rule 105.4: a player asked to choose a color chooses one of the five:
/// "multicolored" and "colorless" aren't colors, so there are five options.
#[test]
fn a_chosen_color_is_one_of_the_five_colors() {
    let relic = artifact(
        "Relic",
        vec![Ability::as_enters_choose(EnterChoiceKind::Color)],
    );
    let s = Scenario::new().card_in_hand(P0, relic).build();
    let s = resolve_top(&cast_named(&s, P0, "Relic", vec![]));
    assert!(
        matches!(s.pending, Some(Decision::EnterChoice { .. })),
        "a color choice: {:?}",
        s.pending
    );
    assert_eq!(
        queries::choice_labels(&s),
        vec!["White", "Blue", "Black", "Red", "Green"]
    );
    assert!(
        apply(
            &s,
            GameAction::ChooseOption {
                player: P0,
                option: 5
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = option(&s, P0, 2);
    let relic = bf(&s, P0, "Relic");
    assert_eq!(s.object(relic).unwrap().chosen_color, Some(Color::ALL[2]));
}

// ----- 106 / 107.4 / 202.1a: mana and mana symbols -----------------------

/// A sorcery costing `cost`: "You gain 1 life."
fn costing(name: &str, cost: &str) -> CardDefinition {
    CardDefinition::sorcery(id(name), name, cost).spell(vec![], Effect::gain_life(1))
}

/// One mana of each of these types in P0's pool.
fn pool(s: Scenario, mana: &[ManaType]) -> Scenario {
    mana.iter().fold(s, |s, m| s.mana(P0, *m, 1))
}

/// Rules 106.1 / 106.1b / 106.2 / 107.4a / 107.4c / 202.1a: mana pays
/// costs; there are six types of mana, and a colored or {C} symbol in a
/// cost is paid only with mana of its own type: {W}{U}{B}{R}{G}{C} is
/// paid with one of each, but not with red mana in place of the colorless.
#[test]
fn each_colored_and_colorless_symbol_is_paid_with_its_own_type() {
    use ManaType::*;
    let six = || costing("Six", "{W}{U}{B}{R}{G}{C}");
    let s = pool(
        Scenario::new().card_in_hand(P0, six()),
        &[White, Blue, Black, Red, Green, Colorless],
    )
    .build();
    let s = cast_resolve(&s, P0, "Six", vec![]);
    assert_eq!(s.player(P0).life, 21);
    let s = pool(
        Scenario::new().card_in_hand(P0, six()),
        &[White, Blue, Black, Red, Green, Red],
    )
    .build();
    assert!(
        try_cast_named(&s, P0, "Six", vec![]).is_err(),
        "{{C}} needs colorless mana"
    );
    let s = pool(
        Scenario::new().card_in_hand(P0, costing("Red", "{R}")),
        &[Green, Colorless],
    )
    .build();
    assert!(
        try_cast_named(&s, P0, "Red", vec![]).is_err(),
        "{{R}} needs red mana"
    );
}

/// Rule 107.4b: generic mana in a cost, a number or {X}, is paid with any
/// type of mana, colorless included.
#[test]
fn generic_mana_is_paid_with_any_type() {
    use ManaType::*;
    let s = pool(
        Scenario::new().card_in_hand(P0, costing("Two", "{2}")),
        &[Colorless, Green],
    )
    .build();
    assert_eq!(cast_resolve(&s, P0, "Two", vec![]).player(P0).life, 21);
    let s = pool(
        Scenario::new().card_in_hand(P0, costing("Ex", "{X}")),
        &[Black, Colorless],
    )
    .build();
    let s = act(
        &s,
        GameAction::cast(P0, hand(&s, P0, "Ex"))
            .x(2)
            .payment(Payment::from_pool())
            .build(),
    );
    assert_eq!(resolve_top(&s).player(P0).life, 21);
}

/// Rule 107.4d: {0} is a cost paid with no resources: a {0} spell and a {0}
/// ability need no mana at all.
#[test]
fn a_zero_cost_is_paid_with_nothing() {
    let s = Scenario::new()
        .card_in_hand(P0, costing("Nothing", "{0}"))
        .permanent(
            P0,
            artifact(
                "Fountain",
                vec![ability(
                    "{0}: You gain 1 life.",
                    vec![],
                    Effect::gain_life(1),
                )],
            ),
        )
        .build();
    let s = cast_resolve(&s, P0, "Nothing", vec![]);
    let fountain = bf(&s, P0, "Fountain");
    let s = resolve_top(&activate_named(&s, P0, fountain, "You gain", vec![]).unwrap());
    assert_eq!(s.player(P0).life, 22);
}

// ----- 107: numbers ----------------------------------------------------------

/// Rule 107.1b: a game value can be negative, and a calculation uses the
/// negative value, but an effect never deals negative damage or gains
/// negative life: a 1/1 given -3/-0 has power -2; "gain life equal to its
/// power" and "it deals damage equal to its power" do nothing; +2/+0 more
/// leaves it at 0 power (1 - 3 + 2), not 2.
#[test]
fn negative_values_are_used_in_calculations_but_results_are_zero() {
    let power = || Amount::Quantity {
        of: Objects::Target(0),
        what: Quantity::Power,
    };
    let feast = instant(
        "Feast",
        vec![TargetSpec::creature()],
        Effect::GainLife {
            player: PlayerRef::Controller,
            amount: power(),
        },
    );
    let lash = instant(
        "Lash",
        vec![TargetSpec::creature()],
        Effect::DealDamage {
            from: Objects::Target(0),
            to: DamageTo::Players(PlayerRef::Controller),
            amount: power(),
        },
    );
    let s = Scenario::new()
        .permanent(P0, creature("Shrimp", "{0}", 1, 1))
        .card_in_hand(
            P0,
            instant(
                "Shrink",
                vec![TargetSpec::creature()],
                Effect::pump(0, -3, 0),
            ),
        )
        .card_in_hand(
            P0,
            instant("Grow", vec![TargetSpec::creature()], Effect::pump(0, 2, 0)),
        )
        .card_in_hand(P0, feast)
        .card_in_hand(P0, lash)
        .build();
    let shrimp = bf(&s, P0, "Shrimp");
    let s = cast_resolve(&s, P0, "Shrink", vec![Target::Object(shrimp)]);
    assert_eq!(s.power(shrimp), Some(-2));
    let s = cast_resolve(&s, P0, "Feast", vec![Target::Object(shrimp)]);
    let s = cast_resolve(&s, P0, "Lash", vec![Target::Object(shrimp)]);
    assert_eq!(s.player(P0).life, 20);
    assert!(
        !s.history
            .this_turn
            .iter()
            .any(|e| matches!(e, GameEvent::LifeGained { .. } | GameEvent::LifeLost { .. })),
        "no life gained or lost"
    );
    let s = cast_resolve(&s, P0, "Grow", vec![Target::Object(shrimp)]);
    assert_eq!(s.power(shrimp), Some(0));
}

/// Rule 107.2: a number that can't be determined is 0: "sacrifice a
/// creature, then gain life equal to its power plus 1" with no creature to
/// sacrifice gains 1.
#[test]
fn a_number_that_cant_be_determined_is_zero() {
    let offering = sorcery(
        "Offering",
        vec![],
        Effect::seq(vec![
            Effect::PlayerSacrifices {
                player: PlayerRef::Controller,
                filter: ObjectFilter::creature().you_control(),
                count: Amount::Fixed(1),
            }
            .named("sacrificed"),
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Plus(
                    Box::new(Amount::Quantity {
                        of: Objects::named("sacrificed"),
                        what: Quantity::Power,
                    }),
                    1,
                ),
            },
        ]),
    );
    let s = Scenario::new().card_in_hand(P0, offering).build();
    let s = cast_resolve(&s, P0, "Offering", vec![]);
    assert_eq!(s.player(P0).life, 21);
}

/// Rules 608.2c / 608.2h: "that creature" is the one its own instruction
/// sacrificed: an earlier sacrifice (a cost's, another instruction's) isn't
/// it when this one found nothing to sacrifice.
#[test]
fn that_creature_isnt_one_sacrificed_before_the_instruction() {
    let sacrifice = || Effect::PlayerSacrifices {
        player: PlayerRef::Controller,
        filter: ObjectFilter::creature(),
        count: Amount::Fixed(1),
    };
    let twice = sorcery(
        "Twice",
        vec![],
        Effect::seq(vec![
            sacrifice(),
            sacrifice().named("sacrificed"),
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Quantity {
                    of: Objects::named("sacrificed"),
                    what: Quantity::Power,
                },
            },
        ]),
    );
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .card_in_hand(P0, twice)
        .build();
    let s = cast_resolve(&s, P0, "Twice", vec![]);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert_eq!(s.player(P0).life, 20);
}

/// Rule 107.3i: every X of a spell has the same value: "deals X damage to
/// target player and you gain X life" with X = 3.
#[test]
fn every_x_of_a_spell_has_the_same_value() {
    let drain = CardDefinition::sorcery(id("Drain"), "Drain", "{X}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::X,
            },
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::X,
            },
        ]),
    );
    let s = Scenario::new()
        .card_in_hand(P0, drain)
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = act(
        &s,
        GameAction::cast(P0, hand(&s, P0, "Drain"))
            .targets(vec![Target::Player(P1)])
            .x(3)
            .payment(Payment::from_pool())
            .build(),
    );
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(s.player(P0).life, 23);
}

/// Rule 107.3n: a delayed triggered ability a spell with X creates uses that
/// spell's X: "At the beginning of the next end step, draw X cards."
#[test]
fn a_delayed_trigger_uses_the_x_of_the_spell_that_created_it() {
    let later = CardDefinition::sorcery(id("Later"), "Later", "{X}").spell(
        vec![],
        Effect::delayed(
            mtg_engine::state::DelayedAt::NextEndStep,
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: Amount::X,
            },
        ),
    );
    let s = Scenario::new()
        .card_in_hand(P0, later)
        .mana(P0, ManaType::Colorless, 2)
        .library(P0, &[FOREST, FOREST, FOREST])
        .build();
    let s = act(
        &s,
        GameAction::cast(P0, hand(&s, P0, "Later"))
            .x(2)
            .payment(Payment::from_pool())
            .build(),
    );
    let s = resolve_top(&s);
    assert!(s.player(P0).hand.is_empty());
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 2);
}

/// Rules 107.3p / 107.1a: Y follows the same rules as X, and the text says
/// which way to round: Aspect of Wolf with three Forests gives +1/+2
/// (half of 3 rounded down, then up).
#[test]
fn y_follows_the_rules_of_x_and_halves_round_as_stated() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST, FOREST, FOREST, GRIZZLY_BEARS])
        .attached(P0, &ASPECT_OF_WOLF, P0, &GRIZZLY_BEARS)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(3), Some(4)));
}

/// "{T}: You gain 1 life."
fn tap_for_life() -> Ability {
    Ability::activated(vec![Cost::Tap], vec![], Effect::gain_life(1))
        .with_text("{T}: You gain 1 life.")
}

/// Rule 107.5: {T} in an activation cost means "tap this permanent": a
/// tapped permanent can't pay it again, and a creature's {T} ability can't
/// be activated before it has been under its controller's control since
/// their most recent turn began (302.6).
#[test]
fn the_tap_symbol_taps_the_permanent_once() {
    let s = Scenario::new()
        .permanent(P0, artifact("Rod", vec![tap_for_life()]))
        .card_in_hand(
            P0,
            creature("Tapper", "{0}", 1, 1).with_ability(tap_for_life()),
        )
        .build();
    let rod = bf(&s, P0, "Rod");
    let s = resolve_top(&activate_named(&s, P0, rod, "You gain", vec![]).unwrap());
    assert!(s.object(rod).unwrap().tapped);
    assert_eq!(s.player(P0).life, 21);
    assert!(
        activate_named(&s, P0, rod, "You gain", vec![]).is_err(),
        "already tapped"
    );
    let s = cast_resolve(&s, P0, "Tapper", vec![]);
    let tapper = bf(&s, P0, "Tapper");
    assert!(
        activate_named(&s, P0, tapper, "You gain", vec![]).is_err(),
        "summoning sick"
    );
}

// ----- 108: cards ----------------------------------------------------------

/// Rule 108.2b: tokens aren't cards: "whenever a creature card is put into
/// your graveyard from anywhere" triggers for a dying creature card, not
/// for a dying creature token (which does go to the graveyard, 111.7).
#[test]
fn a_token_isnt_a_card() {
    let mourner = enchantment("Mourner", vec![]).with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::ZoneChange)
                    .object(
                        ObjectFilter::in_zone(FilterZone::Any)
                            .with_type(CardType::Creature)
                            .token(false)
                            .you_own(),
                    )
                    .to(FilterZone::Graveyard),
            ),
            vec![],
            Effect::gain_life(1),
        )
        .with_text(
            "Whenever a creature card is put into your graveyard from anywhere, you gain 1 life.",
        ),
    );
    let wrath = sorcery(
        "Wrath",
        vec![],
        Effect::Destroy(Objects::Matching(ObjectFilter::creature())),
    );
    let token = sorcery(
        "Make Token",
        vec![],
        Effect::create_tokens(
            CardDefinition::creature_token("Spirit", &[Color::White], &["Spirit"], 1, 1),
            1,
        ),
    );
    let s = Scenario::new()
        .permanent(P0, mourner)
        .permanent(P0, creature("Real", "{0}", 1, 1))
        .card_in_hand(P0, wrath)
        .card_in_hand(P0, token)
        .build();
    let s = cast_resolve(&s, P0, "Make Token", vec![]);
    assert_eq!(s.creatures_controlled_by(P0).len(), 2);
    let s = cast_resolve(&s, P0, "Wrath", vec![]);
    assert!(s.creatures_controlled_by(P0).is_empty());
    assert_eq!(s.player(P0).life, 21, "once, for the card");
}

/// Rule 108.4a: a card that isn't a permanent or a spell has no controller;
/// its owner is used instead: only the owner of a card in a graveyard can
/// activate its "{0}: You gain 2 life." from there, and "you" is the owner.
#[test]
fn a_card_in_a_graveyard_is_controlled_by_its_owner() {
    let relic = CardDefinition::artifact(id("Bone Relic"), "Bone Relic", "{0}").with_ability(
        Ability::Activated(ActivatedAbility {
            from_graveyard: true,
            ..ActivatedAbility::new(vec![mana("{0}")], vec![], Effect::gain_life(2))
        })
        .with_text("{0}: You gain 2 life."),
    );
    let s = Scenario::new().card_in_graveyard(P0, relic).build();
    let card = s.find_in_graveyard_named(P0, "Bone Relic").unwrap();
    assert!(activate(&s, P1, card, 0, vec![], Payment::from_pool()).is_err());
    let s = resolve_top(&activate(&s, P0, card, 0, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).life, 22);
    assert_eq!(s.player(P1).life, 20);
}

// ----- 114: emblems ----------------------------------------------------------

/// Rule 114.5: an emblem is neither a card nor a permanent, and emblem
/// isn't a card type: it has no card type, nothing that counts permanents
/// sees it, and "destroy all permanents" leaves it (and its ability) be.
#[test]
fn an_emblem_is_neither_a_card_nor_a_permanent() {
    let oath = sorcery(
        "Oath",
        vec![],
        Effect::CreateEmblem {
            player: PlayerRef::Controller,
            abilities: vec![Ability::anthem(
                ObjectFilter::creature().you_control(),
                1,
                1,
            )],
        },
    );
    let ruin = sorcery(
        "Ruin",
        vec![],
        Effect::Destroy(Objects::Matching(
            ObjectFilter::permanent().you_control().other(),
        )),
    );
    let s = Scenario::new()
        .card_in_hand(P0, oath)
        .card_in_hand(P0, ruin)
        .card_in_hand(P0, creature("Later", "{0}", 1, 1))
        .build();
    let s = cast_resolve(&s, P0, "Oath", vec![]);
    let emblem = *s.command.last().expect("an emblem in the command zone");
    assert!(s.characteristics(emblem).unwrap().types.is_empty());
    assert!(!matching(&s, ObjectFilter::permanent()).contains(&emblem));
    let s = cast_resolve(&s, P0, "Ruin", vec![]);
    assert!(s.object(emblem).is_some());
    let s = cast_resolve(&s, P0, "Later", vec![]);
    let later = bf(&s, P0, "Later");
    assert_eq!(s.power(later), Some(2), "the emblem still applies");
}

// ----- 115: targets ----------------------------------------------------------

/// "Destroy target creature."
fn kill(name: &str) -> CardDefinition {
    instant(
        name,
        vec![TargetSpec::creature()],
        Effect::Destroy(Objects::Target(0)),
    )
}

/// A hexproof creature of P1's, and P0's "Kill", "Wrath" and an artifact
/// with "{0}: Destroy target creature."
fn hexproof_position() -> GameState {
    Scenario::new()
        .permanent(
            P1,
            creature("Shy", "{0}", 2, 2).with_keywords(&[Keyword::Hexproof]),
        )
        .permanent(P1, creature("Bold", "{0}", 2, 2))
        .card_in_hand(P0, kill("Kill"))
        .card_in_hand(
            P0,
            sorcery(
                "Wrath",
                vec![],
                Effect::Destroy(Objects::Matching(ObjectFilter::creature())),
            ),
        )
        .permanent(
            P0,
            artifact(
                "Rifle",
                vec![ability(
                    "{0}: Destroy target creature.",
                    vec![TargetSpec::creature()],
                    Effect::Destroy(Objects::Target(0)),
                )],
            ),
        )
        .build()
}

/// Rules 115.1a / 601.2c: an instant whose spell ability says "target" is
/// targeted, its targets chosen as it's cast: it can't be cast without
/// one, nor at a hexproof creature; a spell that says "all" isn't targeted
/// and destroys that creature too.
#[test]
fn an_instant_saying_target_is_targeted_and_one_saying_all_isnt() {
    let s = hexproof_position();
    let shy = bf(&s, P1, "Shy");
    let bold = bf(&s, P1, "Bold");
    assert!(try_cast_named(&s, P0, "Kill", vec![]).is_err(), "no target");
    assert!(try_cast_named(&s, P0, "Kill", vec![Target::Object(shy)]).is_err());
    let after = cast_resolve(&s, P0, "Kill", vec![Target::Object(bold)]);
    assert!(after.find_in_graveyard_named(P1, "Bold").is_some());
    let after = cast_resolve(&s, P0, "Wrath", vec![]);
    assert!(after.find_in_graveyard_named(P1, "Shy").is_some());
}

/// Rules 115.1c / 602.2b: an activated ability that says "target" is
/// targeted, its targets chosen as it's activated: not without one, nor
/// at a hexproof creature.
#[test]
fn an_activated_ability_saying_target_is_targeted() {
    let s = hexproof_position();
    let rifle = bf(&s, P0, "Rifle");
    let shy = bf(&s, P1, "Shy");
    let bold = bf(&s, P1, "Bold");
    assert!(activate_named(&s, P0, rifle, "Destroy", vec![]).is_err());
    assert!(activate_named(&s, P0, rifle, "Destroy", vec![Target::Object(shy)]).is_err());
    let s =
        resolve_top(&activate_named(&s, P0, rifle, "Destroy", vec![Target::Object(bold)]).unwrap());
    assert!(s.find_in_graveyard_named(P1, "Bold").is_some());
}

/// Rules 115.9 / 115.9b: "counter target spell that targets a creature you
/// control" checks what the spell targets: P1's Kill aimed at P0's creature
/// can be its target, P1's Kill aimed at P1's own creature can't.
#[test]
fn checking_what_another_spell_targets() {
    let shield = instant(
        "Shield",
        vec![TargetSpec::object(
            ObjectFilter::spell().targeting(ObjectFilter::creature().you_control()),
        )],
        Effect::counter(0),
    );
    let s = Scenario::new()
        .active_player(P1)
        .permanent(P0, creature("Mine", "{0}", 2, 2))
        .permanent(P1, creature("Theirs", "{0}", 2, 2))
        .card_in_hand(P1, kill("Kill Mine"))
        .card_in_hand(P1, kill("Kill Theirs"))
        .card_in_hand(P0, shield)
        .build();
    let mine = bf(&s, P0, "Mine");
    let theirs = bf(&s, P1, "Theirs");
    let at_theirs = act(
        &cast_named(&s, P1, "Kill Theirs", vec![Target::Object(theirs)]),
        GameAction::pass(P1),
    );
    let spell = spell_at(&at_theirs, 0);
    assert!(try_cast_named(&at_theirs, P0, "Shield", vec![Target::Object(spell)]).is_err());
    let at_mine = act(
        &cast_named(&s, P1, "Kill Mine", vec![Target::Object(mine)]),
        GameAction::pass(P1),
    );
    let spell = spell_at(&at_mine, 0);
    let s = resolve_all(&cast_named(
        &at_mine,
        P0,
        "Shield",
        vec![Target::Object(spell)],
    ));
    assert!(s.find_on_battlefield_named(P0, "Mine").is_some());
    assert!(s.find_in_graveyard_named(P1, "Kill Mine").is_some());
}

// ----- 118: costs ------------------------------------------------------------

/// Rules 118.1 / 118.12 / 118.13b: a cost can stop an action: "counter
/// target spell unless its controller pays {G/P}" is paid as the counter
/// resolves, the payer choosing then how to pay the Phyrexian symbol (2
/// life here), and the spell isn't countered; unpaid, it is.
#[test]
fn a_cost_paid_while_resolving_chooses_how_to_pay_its_symbols_then() {
    let tax = instant(
        "Tax",
        vec![TargetSpec::spell()],
        Effect::PayOrElse {
            payer: PlayerRef::ControllerOfTarget(0),
            cost: ResolutionCost::Mana {
                mana: ManaCost::parse("{G/P}").unwrap(),
                life: 0,
            },
            then: None,
            otherwise: Some(Box::new(Effect::counter(0))),
        },
    );
    let s = Scenario::new()
        .card_in_hand(P0, costing("Growth", "{0}"))
        .card_in_hand(P1, tax)
        .build();
    let s = act(&cast_named(&s, P0, "Growth", vec![]), GameAction::pass(P0));
    let spell = spell_at(&s, 0);
    let s = resolve_top(&cast_named(&s, P1, "Tax", vec![Target::Object(spell)]));
    let paid = pay(
        &s,
        P0,
        Some(Payment {
            phyrexian_life: 1,
            ..Payment::from_pool()
        }),
    );
    assert_eq!(paid.player(P0).life, 18, "2 life for {{G/P}}");
    let paid = resolve_top(&paid);
    assert_eq!(paid.player(P0).life, 19, "Growth resolved");
    let unpaid = resolve_all(&pay(&s, P0, None));
    assert_eq!(unpaid.player(P0).life, 20);
    assert!(unpaid.find_in_graveyard_named(P0, "Growth").is_some());
}

/// Rule 118.13c: a special action's cost with a symbol payable several
/// ways is paid as the player chooses when taking it: plotting a card
/// whose plot cost is {R/P} with 2 life.
#[test]
fn a_special_actions_cost_chooses_how_to_pay_its_symbols_then() {
    let plotter = creature("Plotter", "{3}{R}", 2, 2).with_ability(Ability::plot("{R/P}"));
    let s = Scenario::new().card_in_hand(P0, plotter).build();
    let card = hand(&s, P0, "Plotter");
    let s = act(
        &s,
        GameAction::plot(P0, card)
            .payment(Payment {
                phyrexian_life: 1,
                ..Payment::from_pool()
            })
            .build(),
    );
    assert_eq!(s.player(P0).life, 18);
    let exiled = *s.exile.last().unwrap();
    assert!(s.object(exiled).unwrap().plotted_turn.is_some());
}

/// Rules 118.4 / 107.3 / 118.3b / 119.4b / 119.8: "Pay X life: target
/// opponent loses X life": X is chosen as it's activated and that much
/// life paid; a player whose life total can't change can't pay life (2),
/// but can always pay 0 life.
#[test]
fn paying_x_life_and_paying_zero_life() {
    let siphon = || {
        artifact(
            "Siphon",
            vec![
                Ability::activated(
                    vec![Cost::PayXLife],
                    vec![TargetSpec::opponent()],
                    Effect::LoseLife {
                        player: PlayerRef::Target(0),
                        amount: Amount::X,
                    },
                )
                .with_text("Pay X life: Target opponent loses X life."),
            ],
        )
    };
    let s = Scenario::new().permanent(P0, siphon()).build();
    let source = bf(&s, P0, "Siphon");
    let s = resolve_top(
        &activate_x(
            &s,
            P0,
            source,
            0,
            vec![Target::Player(P1)],
            Payment::from_pool(),
            2,
        )
        .unwrap(),
    );
    assert_eq!((s.player(P0).life, s.player(P1).life), (18, 18));

    let steady = enchantment(
        "Steady",
        vec![StaticAbility::life_total_cant_change(Who::You)],
    );
    let s = Scenario::new()
        .permanent(P0, siphon())
        .permanent(P0, steady)
        .build();
    let source = bf(&s, P0, "Siphon");
    assert!(
        activate_x(
            &s,
            P0,
            source,
            0,
            vec![Target::Player(P1)],
            Payment::from_pool(),
            2
        )
        .is_err(),
        "119.8: no life can be paid"
    );
    let s = resolve_top(
        &activate_x(
            &s,
            P0,
            source,
            0,
            vec![Target::Player(P1)],
            Payment::from_pool(),
            0,
        )
        .unwrap(),
    );
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 20));
}

/// Rule 118.14: "mana of any type can be spent to cast creature spells":
/// red mana pays a {G} creature spell's cost, but not a {G} sorcery's.
#[test]
fn mana_of_any_type_can_be_spent() {
    let s = Scenario::new()
        .permanent(
            P0,
            enchantment(
                "Any",
                vec![StaticAbility::AnyManaForSpells {
                    spells: ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Creature),
                }],
            ),
        )
        .card_in_hand(P0, creature("Elf", "{G}", 1, 1))
        .card_in_hand(P0, costing("Grow", "{G}"))
        .mana(P0, ManaType::Red, 1)
        .build();
    assert!(try_cast_named(&s, P0, "Grow", vec![]).is_err());
    let s = cast_resolve(&s, P0, "Elf", vec![]);
    assert!(s.find_on_battlefield_named(P0, "Elf").is_some());
}

// ----- 119: life -------------------------------------------------------------

/// Rule 119.2: damage dealt to a player makes them lose that much life:
/// "whenever an opponent loses life" triggers on it.
#[test]
fn damage_to_a_player_is_life_loss() {
    let leech = enchantment("Leech", vec![]).with_ability(
        Ability::triggered(
            Trigger::loses_life(Who::Opponent),
            vec![],
            Effect::gain_life(1),
        )
        .with_text("Whenever an opponent loses life, you gain 1 life."),
    );
    let s = Scenario::new()
        .permanent(P0, leech)
        .card_in_hand(
            P0,
            instant("Zap", vec![TargetSpec::any_target()], Effect::damage(3, 0)),
        )
        .build();
    let s = cast_resolve(&s, P0, "Zap", vec![Target::Player(P1)]);
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(s.player(P0).life, 21);
}

/// Rule 119.8: a player who can't lose life (their life total can't change)
/// can't exchange life totals for a lower one: the exchange doesn't happen.
#[test]
fn a_player_who_cant_lose_life_cant_exchange_for_less() {
    let swap = sorcery(
        "Swap",
        vec![TargetSpec::opponent()],
        Effect::ExchangeLifeTotals {
            a: PlayerRef::Controller,
            b: PlayerRef::Target(0),
        },
    );
    let s = Scenario::new()
        .permanent(
            P0,
            enchantment(
                "Steady",
                vec![StaticAbility::life_total_cant_change(Who::You)],
            ),
        )
        .card_in_hand(P0, swap)
        .life(P1, 10)
        .build();
    let s = cast_resolve(&s, P0, "Swap", vec![Target::Player(P1)]);
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 10));
}

/// Rule 119.10: "if you would gain life" applies to a life gain event; a
/// player gaining 0 life has none, so neither the replacement ("draw that
/// many cards instead") nor "whenever you gain life" applies.
#[test]
fn gaining_zero_life_is_no_life_gain_event() {
    let study = enchantment(
        "Study",
        vec![StaticAbility::Replace {
            event: ProposedEvent::life_gained(Who::You),
            instead: Instead::Effect(Box::new(Effect::DrawCards {
                player: PlayerRef::Controller,
                count: Amount::Plus(Box::new(Amount::EventAmount), 1),
            })),
        }],
    );
    let glad = enchantment("Glad", vec![]).with_ability(
        Ability::triggered(
            Trigger::gains_life(Who::You, false),
            vec![],
            Effect::LoseLife {
                player: PlayerRef::EachOpponent,
                amount: Amount::Fixed(1),
            },
        )
        .with_text("Whenever you gain life, each opponent loses 1 life."),
    );
    let none = sorcery(
        "None",
        vec![],
        Effect::GainLife {
            player: PlayerRef::Controller,
            amount: Amount::Fixed(0),
        },
    );
    let s = Scenario::new()
        .permanent(P0, study)
        .permanent(P0, glad)
        .card_in_hand(P0, none)
        .library(P0, &[FOREST, FOREST])
        .build();
    let s = cast_resolve(&s, P0, "None", vec![]);
    assert!(s.player(P0).hand.is_empty(), "nothing replaced");
    assert_eq!(s.player(P1).life, 20, "nothing triggered");
}

// ----- 121: drawing ----------------------------------------------------------

/// "Whenever you draw a card, you gain 1 life."
fn scholar() -> CardDefinition {
    enchantment("Scholar", vec![]).with_ability(
        Ability::triggered(Trigger::draws(Who::You, None), vec![], Effect::gain_life(1))
            .with_text("Whenever you draw a card, you gain 1 life."),
    )
}

/// Rule 121.2: "draw two cards" is two individual draws: "whenever you
/// draw a card" triggers twice.
#[test]
fn drawing_two_cards_is_two_draws() {
    let s = Scenario::new()
        .permanent(P0, scholar())
        .card_in_hand(P0, sorcery("Study", vec![], Effect::draw(2)))
        .library(P0, &[FOREST, FOREST, FOREST])
        .build();
    let s = cast_resolve(&s, P0, "Study", vec![]);
    assert_eq!(draws(&s), vec![P0, P0]);
    assert_eq!(s.player(P0).life, 22);
}

/// Rule 121.2c: when several players are told to draw, the active player
/// makes all their draws first, then the other player: during P1's turn,
/// "each player draws two cards" is P1, P1, P0, P0.
#[test]
fn the_active_player_draws_first() {
    let all_draw = instant(
        "All Draw",
        vec![],
        Effect::DrawCards {
            player: PlayerRef::EachPlayer,
            count: Amount::Fixed(2),
        },
    );
    let s = Scenario::new()
        .active_player(P1)
        .card_in_hand(P0, all_draw)
        .library(P0, &[FOREST, FOREST])
        .library(P1, &[FOREST, FOREST])
        .build();
    let s = act(&s, GameAction::pass(P1));
    let s = cast_resolve(&s, P0, "All Draw", vec![]);
    assert_eq!(draws(&s), vec![P1, P1, P0, P0]);
}

/// Rule 121.5: cards put into the hand from the library without the word
/// "draw" aren't drawn: no draw trigger, and with an empty library the
/// player isn't marked as having drawn from it (104.3c).
#[test]
fn putting_a_card_into_the_hand_isnt_drawing() {
    let take = || {
        sorcery(
            "Take",
            vec![],
            Effect::ReturnToHand(Objects::TopOfLibrary {
                of: PlayerRef::Controller,
                count: Box::new(Amount::Fixed(1)),
            }),
        )
    };
    let s = Scenario::new()
        .permanent(P0, scholar())
        .card_in_hand(P0, take())
        .library(P0, &[FOREST])
        .build();
    let s = cast_resolve(&s, P0, "Take", vec![]);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert!(draws(&s).is_empty());
    assert_eq!(s.player(P0).life, 20);
    let s = Scenario::new().card_in_hand(P0, take()).build();
    let s = cast_resolve(&s, P0, "Take", vec![]);
    assert!(!s.player(P0).drew_from_empty_library);
    assert_eq!(s.status, GameStatus::InProgress);
}

/// Rules 121.7 / 614.1a: a replacement effect that results in card draws
/// draws them one at a time: "if you would gain life, draw that many cards
/// instead" turns gaining 2 life into two draws, each triggering "whenever
/// you draw a card".
#[test]
fn draws_a_replacement_makes_are_made_one_at_a_time() {
    let study = enchantment(
        "Study",
        vec![StaticAbility::Replace {
            event: ProposedEvent::life_gained(Who::You),
            instead: Instead::Effect(Box::new(Effect::DrawCards {
                player: PlayerRef::Controller,
                count: Amount::EventAmount,
            })),
        }],
    );
    let counter = enchantment("Counter", vec![]).with_ability(
        Ability::triggered(
            Trigger::draws(Who::You, None),
            vec![],
            Effect::LoseLife {
                player: PlayerRef::EachOpponent,
                amount: Amount::Fixed(1),
            },
        )
        .with_text("Whenever you draw a card, each opponent loses 1 life."),
    );
    let s = Scenario::new()
        .permanent(P0, study)
        .permanent(P0, counter)
        .card_in_hand(P0, sorcery("Bloom", vec![], Effect::gain_life(2)))
        .library(P0, &[FOREST, FOREST, FOREST])
        .build();
    let s = cast_resolve(&s, P0, "Bloom", vec![]);
    assert_eq!(s.player(P0).life, 20);
    assert_eq!(draws(&s), vec![P0, P0]);
    assert_eq!(s.player(P1).life, 18);
}

// ----- 122: counters ---------------------------------------------------------

/// Rule 122.1h: a finality counter makes a permanent that would be put into
/// a graveyard from the battlefield be exiled instead.
#[test]
fn a_finality_counter_exiles_instead_of_the_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::finality(), 1)
        .card_in_hand(P0, kill("Kill"))
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = cast_resolve(&s, P0, "Kill", vec![Target::Object(bears)]);
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_none());
    assert!(
        s.exile
            .iter()
            .any(|id| s.object(*id).unwrap().card.oracle_id == Some(GRIZZLY_BEARS))
    );
}

/// Rule 122.1e: a planeswalker's loyalty is its loyalty counters; at 0
/// loyalty it's put into its owner's graveyard as a state-based action.
#[test]
fn a_planeswalker_with_no_loyalty_is_put_into_the_graveyard() {
    let s = Scenario::new()
        .permanent(P1, test_jace())
        .card_in_hand(
            P0,
            instant(
                "Zap",
                vec![TargetSpec::creature_or_planeswalker()],
                Effect::damage(3, 0),
            ),
        )
        .build();
    let jace = bf(&s, P1, "Test Jace");
    assert_eq!(
        s.object(jace).unwrap().counters.get(&CounterKind::Loyalty),
        Some(&3)
    );
    let s = cast_resolve(&s, P0, "Zap", vec![Target::Object(jace)]);
    assert!(s.find_in_graveyard_named(P1, "Test Jace").is_some());
}

/// Rules 122.2 / 400.7: counters on an object leaving the battlefield
/// simply cease to exist; they aren't "removed", so "whenever a +1/+1
/// counter is removed from a creature" doesn't trigger when it dies.
#[test]
fn counters_on_an_object_that_moves_arent_removed() {
    let watcher = enchantment("Watcher", vec![]).with_ability(
        Ability::triggered(
            Trigger::a_counter_removed(ObjectFilter::creature(), CounterKind::PlusOnePlusOne),
            vec![],
            Effect::gain_life(1),
        )
        .with_text("Whenever a +1/+1 counter is removed from a creature, you gain 1 life."),
    );
    let s = Scenario::new()
        .permanent(P0, watcher)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 2)
        .card_in_hand(P0, kill("Kill"))
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = cast_resolve(&s, P0, "Kill", vec![Target::Object(bears)]);
    let card = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    assert!(s.object(card).unwrap().counters.is_empty());
    assert_eq!(s.player(P0).life, 20);
}

// ----- 200 / 201 / 202: parts of a card, names, mana cost ----------------

/// "Create a token that's a copy of target creature."
fn copier() -> CardDefinition {
    instant(
        "Copier",
        vec![TargetSpec::creature()],
        Effect::CreateTokenCopies {
            attached_to: None,
            of: Objects::Target(0),
            count: Amount::Fixed(1),
            extra: vec![],
            extra_subtypes: vec![],
            player: None,
            except: CopyExceptions::default(),
            tapped: false,
        },
    )
}

/// Rules 200.1 / 200.2 / 200.3: a token copy of a card has the parts of a
/// card that are characteristics: its name, mana cost (so its mana value),
/// color, type line, abilities and power and toughness.
#[test]
fn a_token_copy_has_the_parts_of_a_card_that_are_characteristics() {
    let model = CardDefinition::creature(id("Model"), "Model", "{2}{G}", &["Elf", "Druid"], 3, 2)
        .with_ability(ability(
            "{0}: You gain 1 life.",
            vec![],
            Effect::gain_life(1),
        ));
    let s = Scenario::new()
        .permanent(P0, model)
        .card_in_hand(P0, copier())
        .build();
    let model = bf(&s, P0, "Model");
    let s = cast_resolve(&s, P0, "Copier", vec![Target::Object(model)]);
    let copy = s
        .permanents()
        .find(|o| o.card.name == "Model" && o.id != model)
        .expect("a token copy")
        .id;
    let original = s.characteristics(model).unwrap();
    let chars = s.characteristics(copy).unwrap();
    assert!(s.object(copy).unwrap().card.is_token);
    assert_eq!(chars.name, original.name);
    assert_eq!(chars.mana_cost, original.mana_cost);
    assert_eq!(chars.mana_value(), 3);
    assert_eq!(chars.colors, vec![Color::Green]);
    assert_eq!(chars.types, original.types);
    assert_eq!(chars.subtypes, original.subtypes);
    assert_eq!((s.power(copy), s.toughness(copy)), (Some(3), Some(2)));
    assert!(activate_named(&s, P0, copy, "You gain", vec![]).is_ok());
}

/// "As this enters, choose a [kind of] card name."
fn namer(kind: EnterChoiceKind) -> CardDefinition {
    artifact("Namer", vec![Ability::as_enters_choose(kind)])
}

fn try_name(kind: EnterChoiceKind, chosen: &str) -> Result<GameState, InvalidAction> {
    let s = Scenario::new().card_in_hand(P0, namer(kind)).build();
    let s = resolve_top(&cast_named(&s, P0, "Namer", vec![]));
    // The named card may be any card in existence: its definition, which
    // the choice is judged by, is added to the game when it's missing.
    mtg_engine::apply_with_cards(
        &s,
        GameAction::ChooseName {
            player: P0,
            name: chosen.to_string(),
        },
        &ApplyFlags::NONE,
        &mtg_engine::card_table::Registry,
    )
}

/// Rules 201.4d / 712.16: the name of a double-faced card's back face may
/// be chosen, judged by the back face's characteristics alone: The Tomb of
/// Aclazotz (the land back face of Tarrian's Journal) is a land card name,
/// not a nonland one; Tarrian's Journal (an artifact front face) isn't a
/// land card name.
#[test]
fn a_back_faces_name_may_be_chosen_by_its_own_characteristics() {
    let _ = &TARRIANS_JOURNAL_THE_TOMB_OF_ACLAZOTZ;
    let s = try_name(EnterChoiceKind::LandCardName, "The Tomb of Aclazotz").unwrap();
    let namer = bf(&s, P0, "Namer");
    assert_eq!(
        s.object(namer).unwrap().chosen_name.as_deref(),
        Some("The Tomb of Aclazotz")
    );
    assert!(try_name(EnterChoiceKind::NonlandCardName, "The Tomb of Aclazotz").is_err());
    assert!(try_name(EnterChoiceKind::LandCardName, "Tarrian's Journal").is_err());
    assert!(try_name(EnterChoiceKind::NonlandCardName, "Tarrian's Journal").is_ok());
}

/// Rule 201.4a: "choose a nonartifact, nonland card name" takes the name of
/// a card that is neither an artifact nor a land: Tarrian's Journal (an
/// artifact) and The Tomb of Aclazotz (a land) are refused, Dread Whispers
/// (a sorcery) is taken.
#[test]
fn rule_201_4a_a_nonartifact_nonland_card_name() {
    let _ = (
        &TARRIANS_JOURNAL_THE_TOMB_OF_ACLAZOTZ,
        &MOSSWOOD_DREADKNIGHT_DREAD_WHISPERS,
    );
    let kind = || EnterChoiceKind::NonartifactNonlandCardName;
    assert!(try_name(kind(), "Tarrian's Journal").is_err());
    assert!(try_name(kind(), "The Tomb of Aclazotz").is_err());
    let s = try_name(kind(), "Dread Whispers").unwrap();
    let namer = bf(&s, P0, "Namer");
    assert_eq!(
        s.object(namer).unwrap().chosen_name.as_deref(),
        Some("Dread Whispers")
    );
}

/// Rule 201.4a: "choose a noncreature, nonland card name" takes the name
/// of a card that is neither a creature nor a land: Mosswood Dreadknight
/// (a creature) and The Tomb of Aclazotz (a land) are refused, Tarrian's
/// Journal (an artifact) and Dread Whispers (a sorcery) are taken.
#[test]
fn rule_201_4a_a_noncreature_nonland_card_name() {
    let kind = || EnterChoiceKind::NoncreatureNonlandCardName;
    assert!(try_name(kind(), "Mosswood Dreadknight").is_err());
    assert!(try_name(kind(), "The Tomb of Aclazotz").is_err());
    for name in ["Tarrian's Journal", "Dread Whispers"] {
        let s = try_name(kind(), name).unwrap();
        let namer = bf(&s, P0, "Namer");
        assert_eq!(s.object(namer).unwrap().chosen_name.as_deref(), Some(name));
    }
}

/// Rule 201.4a: "choose an artifact card name" takes the name of an
/// artifact card: Tarrian's Journal is taken, Dread Whispers (a sorcery)
/// and The Tomb of Aclazotz (a land) are refused.
#[test]
fn rule_201_4a_an_artifact_card_name() {
    let kind = || EnterChoiceKind::ArtifactCardName;
    assert!(try_name(kind(), "Dread Whispers").is_err());
    assert!(try_name(kind(), "The Tomb of Aclazotz").is_err());
    let s = try_name(kind(), "Tarrian's Journal").unwrap();
    let namer = bf(&s, P0, "Namer");
    assert_eq!(
        s.object(namer).unwrap().chosen_name.as_deref(),
        Some("Tarrian's Journal")
    );
}

/// Rules 201.4f / 716.5: an adventurer card's alternative name may be
/// chosen, judged by the card's characteristics as modified by its
/// alternative characteristics: Dread Whispers (Mosswood Dreadknight's
/// sorcery Adventure) is a nonland card name but not a creature card name;
/// Faith & Grief (a sorcery Adventure of the land Ishgard, the Holy See) is
/// a nonland card name, not a land card name.
#[test]
fn an_adventures_name_may_be_chosen_by_its_alternative_characteristics() {
    let _ = (
        &MOSSWOOD_DREADKNIGHT_DREAD_WHISPERS,
        &ISHGARD_THE_HOLY_SEE_FAITH_GRIEF,
    );
    let s = try_name(EnterChoiceKind::NonlandCardName, "Dread Whispers").unwrap();
    let namer = bf(&s, P0, "Namer");
    assert_eq!(
        s.object(namer).unwrap().chosen_name.as_deref(),
        Some("Dread Whispers")
    );
    assert!(try_name(EnterChoiceKind::CreatureCardName, "Dread Whispers").is_err());
    assert!(try_name(EnterChoiceKind::CreatureCardName, "Mosswood Dreadknight").is_ok());
    assert!(try_name(EnterChoiceKind::NonlandCardName, "Faith & Grief").is_ok());
    assert!(try_name(EnterChoiceKind::LandCardName, "Faith & Grief").is_err());
    assert!(try_name(EnterChoiceKind::LandCardName, "Ishgard, the Holy See").is_ok());
}

/// Rule 201.5b: an ability that refers to its object by name ("this"),
/// gained by an object with a different name, refers to the object that
/// gained it: Teacher's "{0}: Teacher gets +1/+1 until end of turn" given
/// to Pupil pumps Pupil.
#[test]
fn a_gained_ability_naming_its_object_means_the_object_that_gained_it() {
    let pump = || {
        ability(
            "{0}: Teacher gets +1/+1 until end of turn.",
            vec![],
            Effect::pump_self(1, 1),
        )
    };
    let lesson = instant(
        "Lesson",
        vec![TargetSpec::creature()],
        Effect::gain_ability(Objects::Target(0), pump()),
    );
    let s = Scenario::new()
        .permanent(P0, creature("Teacher", "{0}", 1, 1).with_ability(pump()))
        .permanent(P0, creature("Pupil", "{0}", 2, 2))
        .card_in_hand(P0, lesson)
        .build();
    let pupil = bf(&s, P0, "Pupil");
    let teacher = bf(&s, P0, "Teacher");
    let s = cast_resolve(&s, P0, "Lesson", vec![Target::Object(pupil)]);
    let s = resolve_top(&activate_named(&s, P0, pupil, "Teacher gets", vec![]).unwrap());
    assert_eq!(s.power(pupil), Some(3));
    assert_eq!(s.power(teacher), Some(1));
}

/// Rules 202.1b / 118.6: a card with no mana cost can't be cast by paying
/// it (an unpayable cost); its mana value is 0 (202.3a).
#[test]
fn a_card_without_a_mana_cost_cant_be_cast_normally() {
    let mut vision = sorcery("Vision", vec![], Effect::draw(1));
    vision.mana_cost = None;
    vision.colors = vec![Color::Blue];
    let s = Scenario::new()
        .card_in_hand(P0, vision)
        .mana(P0, ManaType::Blue, 5)
        .build();
    let card = hand(&s, P0, "Vision");
    assert_eq!(s.characteristics(card).unwrap().mana_value(), 0);
    assert!(try_cast_named(&s, P0, "Vision", vec![]).is_err());
}

/// Rule 202.2f (105.3): effects change colors: a red creature made blue is
/// blue only, a colorless one given green is green, and a colored one made
/// colorless has no color.
#[test]
fn effects_change_an_objects_colors() {
    let changes = |set: Option<Vec<Color>>, add: Vec<Color>| CharacteristicChanges {
        set_colors: set,
        add_colors: add,
        ..Default::default()
    };
    let s = Scenario::new()
        .permanent(P0, creature("Red", "{R}", 1, 1))
        .permanent(P0, creature("Grey", "{1}", 1, 1))
        .permanent(P0, creature("Green", "{G}", 1, 1))
        .card_in_hand(
            P0,
            target_becomes("Blue Paint", changes(Some(vec![Color::Blue]), vec![])),
        )
        .card_in_hand(
            P0,
            target_becomes("Green Paint", changes(None, vec![Color::Green])),
        )
        .card_in_hand(P0, target_becomes("Bleach", changes(Some(vec![]), vec![])))
        .build();
    let (red, grey, green) = (bf(&s, P0, "Red"), bf(&s, P0, "Grey"), bf(&s, P0, "Green"));
    let s = cast_resolve(&s, P0, "Blue Paint", vec![Target::Object(red)]);
    let s = cast_resolve(&s, P0, "Green Paint", vec![Target::Object(grey)]);
    let s = cast_resolve(&s, P0, "Bleach", vec![Target::Object(green)]);
    let colors = |id| s.characteristics(id).unwrap().colors;
    assert_eq!(colors(red), vec![Color::Blue]);
    assert_eq!(colors(grey), vec![Color::Green]);
    assert!(colors(green).is_empty());
}

/// Rules 202.3a / 202.3b: a transformed double-faced permanent's mana value
/// is its front face's mana value (The Tomb of Aclazotz, back of {1}{B}
/// Tarrian's Journal: 2), while a token copy of that back face has mana
/// value 0.
#[test]
fn a_back_faces_mana_value_is_its_front_faces() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[TARRIANS_JOURNAL_THE_TOMB_OF_ACLAZOTZ])
        .card_in_hand(P0, copier())
        .build();
    let tomb = s
        .find_on_battlefield(P0, &TARRIANS_JOURNAL_THE_TOMB_OF_ACLAZOTZ)
        .unwrap();
    let chars = s.characteristics(tomb).unwrap();
    assert_eq!(chars.name, "The Tomb of Aclazotz");
    assert_eq!(chars.mana_value(), 2);
    // Make it a creature for the copier to target.
    let s = Scenario::new()
        .card_in_hand(P0, target_becomes_land("Animate"))
        .add_to(&s);
    let s = cast_resolve(&s, P0, "Animate", vec![Target::Object(tomb)]);
    let s = cast_resolve(&s, P0, "Copier", vec![Target::Object(tomb)]);
    let copy = s
        .permanents()
        .find(|o| o.card.is_token && o.id != tomb)
        .expect("a token copy")
        .id;
    assert_eq!(
        s.characteristics(copy).unwrap().name,
        "The Tomb of Aclazotz"
    );
    assert_eq!(s.characteristics(copy).unwrap().mana_value(), 0);
}

/// "Target land becomes a 2/2 creature until end of turn."
fn target_becomes_land(name: &str) -> CardDefinition {
    instant(
        name,
        vec![TargetSpec::object(
            ObjectFilter::permanent().with_type(CardType::Land),
        )],
        Effect::until_end_of_turn(
            Objects::Target(0),
            ContinuousEffectKind::Characteristics(CharacteristicChanges {
                add_types: vec![CardType::Creature],
                set_base_pt: Some((2, 2)),
                ..Default::default()
            }),
        ),
    )
}

// ----- 205: type line ----------------------------------------------------

/// Rules 205.1 / 205.2 / 205.2b / 300.2: an object with two card types (an
/// artifact creature) satisfies what applies to either: "destroy target
/// artifact" and "destroy target creature" can both target it, and
/// "creatures you control get +1/+1" pumps it.
#[test]
fn an_artifact_creature_is_both_an_artifact_and_a_creature() {
    let golem = CardDefinition::creature(id("Golem"), "Golem", "{3}", &["Golem"], 3, 3)
        .also_type(CardType::Artifact);
    let shatter = instant(
        "Shatter",
        vec![TargetSpec::object(
            ObjectFilter::permanent().with_type(CardType::Artifact),
        )],
        Effect::Destroy(Objects::Target(0)),
    );
    let s = Scenario::new()
        .permanent(P0, golem)
        .permanent(
            P0,
            enchantment("Banner", vec![]).with_ability(Ability::anthem(
                ObjectFilter::creature().you_control(),
                1,
                1,
            )),
        )
        .card_in_hand(P0, shatter)
        .card_in_hand(P0, kill("Kill"))
        .build();
    let golem = bf(&s, P0, "Golem");
    assert_eq!(s.power(golem), Some(4));
    let shattered = cast_resolve(&s, P0, "Shatter", vec![Target::Object(golem)]);
    assert!(shattered.find_in_graveyard_named(P0, "Golem").is_some());
    let killed = cast_resolve(&s, P0, "Kill", vec![Target::Object(golem)]);
    assert!(killed.find_in_graveyard_named(P0, "Golem").is_some());
}

/// Rule 205.2c: tokens and copies of spells have card types: a creature
/// token can be the target of "destroy target creature", and a copy of an
/// instant spell is an instant.
#[test]
fn tokens_and_copies_of_spells_have_card_types() {
    let twin = instant("Twin", vec![TargetSpec::spell()], Effect::copy_spell(0));
    let s = Scenario::new()
        .card_in_hand(
            P0,
            sorcery(
                "Make Token",
                vec![],
                Effect::create_tokens(
                    CardDefinition::creature_token("Spirit", &[Color::White], &["Spirit"], 1, 1),
                    1,
                ),
            ),
        )
        .card_in_hand(P0, kill("Kill"))
        .card_in_hand(P0, twin)
        .card_in_hand(P0, costing("Boon", "{0}"))
        .build();
    let s = cast_resolve(&s, P0, "Make Token", vec![]);
    let token = s.creatures_controlled_by(P0)[0];
    let killed = cast_resolve(&s, P0, "Kill", vec![Target::Object(token)]);
    assert!(killed.creatures_controlled_by(P0).is_empty());

    let boon = instant("Quick Boon", vec![], Effect::gain_life(1));
    let s = Scenario::new().card_in_hand(P0, boon).add_to(&s);
    let s = cast_named(&s, P0, "Quick Boon", vec![]);
    let spell = spell_at(&s, 0);
    let s = resolve_top(&cast_named(&s, P0, "Twin", vec![Target::Object(spell)]));
    let copy_id = spell_at(&s, s.stack.len() - 1);
    assert_ne!(copy_id, spell, "the copy, on top");
    assert!(
        s.characteristics(copy_id)
            .unwrap()
            .types
            .contains(&CardType::Instant)
    );
}

/// Rules 205.3 / 205.3a / 205.3b / 302.3: each word after the dash is a
/// separate subtype ("Human Soldier": a Human and a Soldier); creature
/// types may be two words ("Time Lord" is one subtype, not a Lord).
#[test]
fn each_subtype_after_the_dash_is_separate() {
    let s = Scenario::new()
        .permanent(
            P0,
            CardDefinition::creature(id("Guard"), "Guard", "{0}", &["Human", "Soldier"], 1, 1),
        )
        .permanent(
            P0,
            CardDefinition::creature(id("Doctor"), "Doctor", "{0}", &["Time Lord"], 1, 1),
        )
        .build();
    let guard = bf(&s, P0, "Guard");
    let doctor = bf(&s, P0, "Doctor");
    for subtype in ["Human", "Soldier"] {
        assert_eq!(
            matching(&s, ObjectFilter::creature().subtype(subtype)),
            vec![guard]
        );
    }
    assert_eq!(
        matching(&s, ObjectFilter::creature().subtype("Time Lord")),
        vec![doctor]
    );
    assert!(matching(&s, ObjectFilter::creature().subtype("Lord")).is_empty());
}

/// Rules 205.4 / 205.4a: supertypes come before the card types: a
/// legendary snow creature is legendary and snow, and filters for either
/// supertype find it.
#[test]
fn supertypes_are_part_of_the_type_line() {
    let s = Scenario::new()
        .permanent(
            P0,
            creature("Yeti", "{0}", 2, 2)
                .legendary()
                .with_supertype(Supertype::Snow),
        )
        .permanent(P0, creature("Plain", "{0}", 2, 2))
        .build();
    let yeti = bf(&s, P0, "Yeti");
    assert_eq!(
        matching(&s, ObjectFilter::creature().supertype(Supertype::Legendary)),
        vec![yeti]
    );
    assert_eq!(
        matching(&s, ObjectFilter::creature().supertype(Supertype::Snow)),
        vec![yeti]
    );
}

/// Rules 205.4c / 305.8: a land is basic only with the basic supertype; a
/// land with basic land types but no "basic" is nonbasic: "destroy target
/// nonbasic land" can target a Forest Island dual, not a basic Forest.
#[test]
fn a_land_with_basic_land_types_isnt_basic_without_the_supertype() {
    let dual = CardDefinition::land(id("Dual"), "Dual").with_subtypes(&["Forest", "Island"]);
    let raze = instant(
        "Raze",
        vec![TargetSpec::object(
            ObjectFilter::permanent()
                .with_type(CardType::Land)
                .not_supertype(Supertype::Basic),
        )],
        Effect::Destroy(Objects::Target(0)),
    );
    let s = Scenario::new()
        .permanent(P1, dual)
        .battlefield(P1, &[FOREST])
        .card_in_hand(P0, raze)
        .build();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let dual = bf(&s, P1, "Dual");
    assert!(try_cast_named(&s, P0, "Raze", vec![Target::Object(forest)]).is_err());
    let s = cast_resolve(&s, P0, "Raze", vec![Target::Object(dual)]);
    assert!(s.find_in_graveyard_named(P1, "Dual").is_some());
}

// ----- 208 / 302: power and toughness, creatures ----------------------

/// Rule 208.5: a creature with no value for its power or toughness has 0:
/// a noncreature artifact made a creature by an effect that sets no power
/// or toughness is a 0/0 and is put into its owner's graveyard.
#[test]
fn a_creature_without_power_or_toughness_has_zero() {
    let animate = instant(
        "Animate",
        vec![TargetSpec::object(
            ObjectFilter::permanent().with_type(CardType::Artifact),
        )],
        Effect::until_end_of_turn(
            Objects::Target(0),
            ContinuousEffectKind::Characteristics(CharacteristicChanges {
                add_types: vec![CardType::Creature],
                ..Default::default()
            }),
        ),
    );
    let s = Scenario::new()
        .permanent(P0, artifact("Statue", vec![]))
        .card_in_hand(P0, animate)
        .build();
    let statue = bf(&s, P0, "Statue");
    assert_eq!(s.power(statue), None, "302.4: not a creature, no power");
    let s = cast_resolve(&s, P0, "Animate", vec![Target::Object(statue)]);
    assert!(s.find_in_graveyard_named(P0, "Statue").is_some());
}

/// Rules 209.1 / 306.5b: a planeswalker card's printed loyalty is its
/// loyalty outside the battlefield, and it enters with that many loyalty
/// counters.
#[test]
fn a_planeswalkers_printed_loyalty() {
    let s = Scenario::new()
        .card_in_hand(P0, test_jace())
        .mana(P0, ManaType::Blue, 3)
        .build();
    let card = hand(&s, P0, "Test Jace");
    assert_eq!(s.characteristics(card).unwrap().loyalty, Some(3));
    let s = cast_resolve(&s, P0, "Test Jace", vec![]);
    let jace = bf(&s, P0, "Test Jace");
    assert_eq!(s.object(jace).unwrap().counter(&CounterKind::Loyalty), 3);
}

/// A planeswalker with "+1: You gain 1 life."
fn walker() -> CardDefinition {
    CardDefinition::planeswalker(id("Walker"), "Walker", "{0}", "Jace", 3).with_ability(
        Ability::loyalty(1, vec![], Effect::gain_life(1)).with_text("+1: You gain 1 life."),
    )
}

/// Rules 209.2 / 606.3: a loyalty ability can be activated only with an
/// empty stack in its controller's main phase, and only if none of that
/// permanent's loyalty abilities was activated this turn.
#[test]
fn a_loyalty_ability_once_each_turn_as_a_sorcery() {
    let s = Scenario::new()
        .permanent(P0, walker())
        .card_in_hand(P0, costing("Filler", "{0}"))
        .build();
    let walker = bf(&s, P0, "Walker");
    let busy = cast_named(&s, P0, "Filler", vec![]);
    assert!(
        activate_named(&busy, P0, walker, "You gain", vec![]).is_err(),
        "stack not empty"
    );
    let s = resolve_top(&activate_named(&s, P0, walker, "You gain", vec![]).unwrap());
    assert_eq!(s.object(walker).unwrap().counter(&CounterKind::Loyalty), 4);
    assert!(
        activate_named(&s, P0, walker, "You gain", vec![]).is_err(),
        "once each turn"
    );
    let theirs = Scenario::new()
        .active_player(P1)
        .permanent(P0, self::walker())
        .build();
    let theirs = act(&theirs, GameAction::pass(P1));
    let walker = bf(&theirs, P0, "Walker");
    assert!(
        activate_named(&theirs, P0, walker, "You gain", vec![]).is_err(),
        "not their turn"
    );
}

/// Rules 302.4 / 302.4a / 302.4b / 302.4c / 302.5 / 302.7: creatures attack
/// and block; a creature's power (printed, then continuous effects) is the
/// damage it deals in combat, its toughness the damage needed to destroy
/// it; damage is marked on it, lethal damage destroys it, and the rest is
/// removed in the cleanup step.
#[test]
fn creatures_deal_their_power_and_are_destroyed_by_their_toughness() {
    let s = Scenario::new()
        .permanent(P0, creature("Hitter", "{0}", 3, 3))
        .permanent(P0, creature("Runner", "{0}", 1, 1))
        .permanent(P1, creature("Wall", "{0}", 0, 5))
        .permanent(P1, creature("Chump", "{0}", 1, 2))
        .card_in_hand(
            P0,
            instant("Rally", vec![TargetSpec::creature()], Effect::pump(0, 1, 1)),
        )
        .build();
    let (hitter, runner) = (bf(&s, P0, "Hitter"), bf(&s, P0, "Runner"));
    let (wall, chump) = (bf(&s, P1, "Wall"), bf(&s, P1, "Chump"));
    let s = cast_resolve(&s, P0, "Rally", vec![Target::Object(runner)]);
    assert_eq!(
        (s.power(runner), s.toughness(runner)),
        (Some(2), Some(2)),
        "printed 1/1, +1/+1 from Rally"
    );
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[hitter, runner], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = act(
        &s,
        GameAction::declare_blockers(
            P1,
            vec![
                BlockDeclaration {
                    blocker: wall,
                    attacker: hitter,
                },
                BlockDeclaration {
                    blocker: chump,
                    attacker: runner,
                },
            ],
        )
        .build(),
    );
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.object(wall).unwrap().damage, 3, "3 marked, below 5");
    assert!(
        s.find_in_graveyard_named(P1, "Chump").is_some(),
        "2 is lethal to toughness 2"
    );
    assert_eq!(s.object(hitter).unwrap().damage, 0);
    assert_eq!(s.object(runner).unwrap().damage, 1);
    assert_eq!(s.player(P1).life, 20);
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    assert_eq!(
        s.object(wall).unwrap().damage,
        0,
        "removed in the cleanup step"
    );
    assert_eq!(s.object(runner).unwrap().damage, 0);
}

// ----- 301: artifacts --------------------------------------------------

/// Rules 301.1 / 301.2 / 302.2: an artifact (or creature) card is cast only
/// in its owner's main phase with an empty stack; it resolves onto the
/// battlefield under its controller's control.
#[test]
fn an_artifact_is_cast_as_a_sorcery_and_enters_under_its_controller() {
    let s = Scenario::new()
        .card_in_hand(P0, artifact("Trinket", vec![]))
        .card_in_hand(P0, creature("Pal", "{0}", 1, 1))
        .card_in_hand(P0, costing("Filler", "{0}"))
        .build();
    let busy = cast_named(&s, P0, "Filler", vec![]);
    assert!(try_cast_named(&busy, P0, "Trinket", vec![]).is_err());
    assert!(try_cast_named(&busy, P0, "Pal", vec![]).is_err());
    let s = cast_named(&s, P0, "Trinket", vec![]);
    assert!(s.stack.len() == 1, "cast as a spell, using the stack");
    let s = resolve_top(&s);
    let trinket = bf(&s, P0, "Trinket");
    assert_eq!(s.object(trinket).unwrap().controller, P0);
    let s = cast_resolve(&s, P0, "Pal", vec![]);
    assert_eq!(s.object(bf(&s, P0, "Pal")).unwrap().controller, P0);
    let theirs = Scenario::new()
        .active_player(P1)
        .card_in_hand(P0, artifact("Trinket", vec![]))
        .build();
    let theirs = act(&theirs, GameAction::pass(P1));
    assert!(
        try_cast_named(&theirs, P0, "Trinket", vec![]).is_err(),
        "not their turn"
    );
}

/// Rules 301.3 / 301.4 / 305.5: artifact and land subtypes are single
/// words after the dash, several allowed; an artifact may be colored: a
/// {R} Equipment Vehicle is a red artifact with both subtypes, and a Forest
/// Island land has both land types (and taps for {G} or {U}, 305.6).
#[test]
fn artifact_and_land_subtypes() {
    let rig =
        CardDefinition::artifact(id("Rig"), "Rig", "{R}").with_subtypes(&["Equipment", "Vehicle"]);
    let dual = CardDefinition::land(id("Dual"), "Dual").with_subtypes(&["Forest", "Island"]);
    let s = Scenario::new()
        .permanent(P0, rig)
        .permanent(P0, dual)
        .build();
    let rig = bf(&s, P0, "Rig");
    let dual = bf(&s, P0, "Dual");
    let chars = s.characteristics(rig).unwrap();
    assert_eq!(chars.colors, vec![Color::Red]);
    for subtype in ["Equipment", "Vehicle"] {
        assert!(matching(&s, ObjectFilter::permanent().subtype(subtype)).contains(&rig));
    }
    for subtype in ["Forest", "Island"] {
        assert!(matching(&s, ObjectFilter::permanent().subtype(subtype)).contains(&dual));
    }
    let mut produces = s.could_produce(dual);
    produces.sort();
    let mut green_blue = vec![ManaType::Green, ManaType::Blue];
    green_blue.sort();
    assert_eq!(produces, green_blue);
}

/// An Equipment: "Equipped creature gets +2/+2. Equip {0}."
fn sword() -> CardDefinition {
    CardDefinition::equipment(id("Sword"), "Sword", "{0}", "{0}").with_ability(Ability::anthem(
        ObjectFilter::attached(),
        2,
        2,
    ))
}

/// Rules 301.5b / 301.5f: an Equipment enters unattached; equip attaches it;
/// "equipped creature" is whatever it's attached to, so moving it by an
/// effect moves the bonus; an effect trying to attach it to something it
/// can't equip (a noncreature artifact) doesn't move it.
#[test]
fn an_equipment_enters_unattached_and_follows_what_it_is_attached_to() {
    let attach = |name: &str| {
        instant(
            name,
            vec![
                TargetSpec::object(ObjectFilter::permanent().subtype("Equipment")),
                TargetSpec::permanent(),
            ],
            Effect::Attach {
                what: Objects::Target(0),
                to: Objects::Target(1),
            },
        )
    };
    let s = Scenario::new()
        .card_in_hand(P0, sword())
        .permanent(P0, creature("First", "{0}", 1, 1))
        .permanent(P0, creature("Second", "{0}", 1, 1))
        .permanent(P0, artifact("Statue", vec![]))
        .card_in_hand(P0, attach("Move"))
        .card_in_hand(P0, attach("Misplace"))
        .build();
    let s = cast_resolve(&s, P0, "Sword", vec![]);
    let sword = bf(&s, P0, "Sword");
    assert_eq!(s.object(sword).unwrap().attached_to, None);
    let (first, second) = (bf(&s, P0, "First"), bf(&s, P0, "Second"));
    let s =
        resolve_top(&activate_named(&s, P0, sword, "Equip", vec![Target::Object(first)]).unwrap());
    assert_eq!(s.power(first), Some(3));
    let s = cast_resolve(
        &s,
        P0,
        "Move",
        vec![Target::Object(sword), Target::Object(second)],
    );
    assert_eq!((s.power(first), s.power(second)), (Some(1), Some(3)));
    let statue = bf(&s, P0, "Statue");
    let s = cast_resolve(
        &s,
        P0,
        "Misplace",
        vec![Target::Object(sword), Target::Object(statue)],
    );
    assert_eq!(s.object(sword).unwrap().attached_to, Some(second));
}

// ----- 304 / 307: instants and sorceries ------------------------------------

/// Rules 304.1 / 304.2 / 307.2: an instant may be cast whenever its owner
/// has priority (the opponent's turn, a spell on the stack); a resolved
/// instant or sorcery goes to its owner's graveyard.
#[test]
fn an_instant_is_cast_with_priority_and_resolves_to_the_graveyard() {
    let s = Scenario::new()
        .active_player(P1)
        .card_in_hand(P1, costing("Their Spell", "{0}"))
        .card_in_hand(P0, instant("Quick", vec![], Effect::gain_life(1)))
        .card_in_hand(P0, costing("Slow", "{0}"))
        .build();
    let s = act(
        &cast_named(&s, P1, "Their Spell", vec![]),
        GameAction::pass(P1),
    );
    assert!(try_cast_named(&s, P0, "Slow", vec![]).is_err());
    let s = resolve_all(&cast_named(&s, P0, "Quick", vec![]));
    assert_eq!(s.player(P0).life, 21);
    assert!(s.find_in_graveyard_named(P0, "Quick").is_some());
    assert!(s.find_in_graveyard_named(P1, "Their Spell").is_some());
}

/// Rules 304.3 / 307.3: instant and sorcery subtypes ("Arcane") are spell
/// types: "whenever you cast an Arcane spell" sees an Arcane instant or
/// sorcery, not another.
#[test]
fn spell_types_are_instant_and_sorcery_subtypes() {
    let shrine = enchantment("Shrine", vec![]).with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell().subtype("Arcane")),
            vec![],
            Effect::gain_life(1),
        )
        .with_text("Whenever you cast an Arcane spell, you gain 1 life."),
    );
    let s = Scenario::new()
        .permanent(P0, shrine)
        .card_in_hand(
            P0,
            instant("Ritual", vec![], Effect::gain_life(0)).with_subtypes(&["Arcane"]),
        )
        .card_in_hand(
            P0,
            sorcery("Rite", vec![], Effect::gain_life(0)).with_subtypes(&["Arcane"]),
        )
        .card_in_hand(P0, sorcery("Plain Rite", vec![], Effect::gain_life(0)))
        .build();
    let s = cast_resolve(&s, P0, "Ritual", vec![]);
    let s = cast_resolve(&s, P0, "Rite", vec![]);
    let s = cast_resolve(&s, P0, "Plain Rite", vec![]);
    assert_eq!(s.player(P0).life, 22);
}

/// Rules 304.4 / 307.4: instants and sorceries can't enter the battlefield:
/// "put target card from your graveyard onto the battlefield" leaves an
/// instant or sorcery card where it was.
#[test]
fn instants_and_sorceries_cant_enter_the_battlefield() {
    let raise = || {
        sorcery(
            "Raise",
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard().you_own(),
            )],
            Effect::put_onto_battlefield(Objects::Target(0)),
        )
    };
    let s = Scenario::new()
        .card_in_hand(P0, raise())
        .card_in_graveyard(P0, instant("Dead Instant", vec![], Effect::gain_life(1)))
        .card_in_graveyard(P0, sorcery("Dead Sorcery", vec![], Effect::gain_life(1)))
        .build();
    for name in ["Dead Instant", "Dead Sorcery"] {
        let card = s.find_in_graveyard_named(P0, name).unwrap();
        let after = cast_resolve(&s, P0, "Raise", vec![Target::Object(card)]);
        assert!(after.find_in_graveyard_named(P0, name).is_some(), "{name}");
        assert!(
            after.find_on_battlefield_named(P0, name).is_none(),
            "{name}"
        );
    }
}

/// Rules 307.5 / 304.5: "activate only as a sorcery" needs priority in the
/// player's main phase with an empty stack, not a sorcery they could cast:
/// it's allowed while they can't cast sorceries; an ordinary ability
/// ("any time they could cast an instant") is allowed while they can't
/// cast instants, in the opponent's turn.
#[test]
fn only_as_a_sorcery_is_timing_not_casting() {
    let gadget = || {
        artifact(
            "Gadget",
            vec![
                ability("{0}: You gain 1 life.", vec![], Effect::gain_life(1))
                    .activate_only_as_sorcery(),
                ability("{0}: You gain 2 life.", vec![], Effect::gain_life(2)),
            ],
        )
    };
    let no_spells = || {
        enchantment(
            "Silence",
            vec![StaticAbility::CantCast {
                spells: ObjectFilter::in_zone(FilterZone::Any),
                casters: Who::You,
            }],
        )
    };
    let s = Scenario::new()
        .permanent(P0, gadget())
        .permanent(P0, no_spells())
        .card_in_hand(P0, costing("Filler", "{0}"))
        .build();
    assert!(
        try_cast_named(&s, P0, "Filler", vec![]).is_err(),
        "can't cast spells"
    );
    let source = bf(&s, P0, "Gadget");
    let s = resolve_top(&activate_named(&s, P0, source, "You gain 1", vec![]).unwrap());
    assert_eq!(s.player(P0).life, 21);
    let busy = activate_named(&s, P0, source, "You gain 2", vec![]).unwrap();
    assert!(
        activate_named(&busy, P0, source, "You gain 1", vec![]).is_err(),
        "stack not empty"
    );
    let theirs = Scenario::new()
        .active_player(P1)
        .permanent(P0, gadget())
        .permanent(P0, no_spells())
        .build();
    let theirs = act(&theirs, GameAction::pass(P1));
    let source = bf(&theirs, P0, "Gadget");
    assert!(activate_named(&theirs, P0, source, "You gain 1", vec![]).is_err());
    let theirs = resolve_top(&activate_named(&theirs, P0, source, "You gain 2", vec![]).unwrap());
    assert_eq!(theirs.player(P0).life, 22);
}

// ----- 305: lands ---------------------------------------------------------

/// Rule 305.3: a player can't play a land, for any reason, when it isn't
/// their turn: "you may play the top card of your library if it's a land"
/// during the opponent's turn does nothing.
#[test]
fn no_land_is_played_in_the_opponents_turn() {
    let dig = || {
        instant(
            "Dig",
            vec![],
            Effect::PlayLand(Objects::TopOfLibrary {
                of: PlayerRef::Controller,
                count: Box::new(Amount::Fixed(1)),
            }),
        )
    };
    let s = Scenario::new()
        .active_player(P1)
        .card_in_hand(P0, dig())
        .library(P0, &[FOREST])
        .build();
    let s = act(&s, GameAction::pass(P1));
    let s = cast_resolve(&s, P0, "Dig", vec![]);
    assert!(s.find_on_battlefield(P0, &FOREST).is_none());
    assert!(find_in_library(&s, P0, &FOREST).is_some());
    let s = Scenario::new()
        .card_in_hand(P0, dig())
        .library(P0, &[FOREST])
        .build();
    let s = cast_resolve(&s, P0, "Dig", vec![]);
    assert!(
        s.find_on_battlefield(P0, &FOREST).is_some(),
        "on their own turn"
    );
}

/// Rule 108.1: a card's wording is its Oracle text: Prodigal Pyromancer's
/// ability on the stack carries its words from the Oracle text.
#[test]
fn a_cards_wording_is_its_oracle_text() {
    let s = Scenario::new()
        .battlefield(P0, &[PRODIGAL_PYROMANCER])
        .build();
    let pyromancer = s.find_on_battlefield(P0, &PRODIGAL_PYROMANCER).unwrap();
    let s = activate_named(&s, P0, pyromancer, "damage", vec![Target::Player(P1)]).unwrap();
    let text = s.stack[0].text.clone().expect("the ability's text");
    let oracle = crate::cards::oracle_text(&PRODIGAL_PYROMANCER).expect("Oracle text");
    assert!(oracle.contains(&text), "{text:?} in {oracle:?}");
    assert_eq!(resolve_top(&s).player(P1).life, 19);
}

/// Rules 107.1b / 701.10c: "gets +X/+0 where X is its power" and "gets
/// -X/-0 where X is its power" change nothing when the power is negative,
/// nor does "gets -X/-0 where X is 1 minus 3", but doubling a negative power
/// lowers it further.
#[test]
fn a_pump_by_a_negative_power_is_zero_but_doubling_lowers_it() {
    let power = || Amount::Quantity {
        of: Objects::Target(0),
        what: Quantity::Power,
    };
    let pump = |power| Effect::Pump {
        what: Objects::Target(0),
        power,
        toughness: Amount::Fixed(0),
    };
    let target = || vec![TargetSpec::creature()];
    let s = Scenario::new()
        .permanent(P0, creature("Shrimp", "{0}", -2, 3))
        .card_in_hand(P0, instant("Add", target(), pump(power())))
        .card_in_hand(
            P0,
            instant(
                "Subtract",
                target(),
                pump(Amount::Scaled(Box::new(power()), -1)),
            ),
        )
        .card_in_hand(
            P0,
            instant(
                "Difference",
                target(),
                pump(Amount::Scaled(
                    Box::new(Amount::Minus(
                        Box::new(Amount::Fixed(1)),
                        Box::new(Amount::Fixed(3)),
                    )),
                    -1,
                )),
            ),
        )
        .card_in_hand(
            P0,
            instant("Double", target(), Effect::double_power(Objects::Target(0))),
        )
        .build();
    let shrimp = bf(&s, P0, "Shrimp");
    let after = |name| cast_resolve(&s, P0, name, vec![Target::Object(shrimp)]).power(shrimp);
    assert_eq!(after("Add"), Some(-2));
    assert_eq!(after("Subtract"), Some(-2));
    assert_eq!(after("Difference"), Some(-2));
    assert_eq!(after("Double"), Some(-4));
}

/// Rule 701.24d: "target player shuffles up to three target cards from their
/// graveyard into their library" shuffles that player's library, once, with
/// no cards chosen.
#[test]
fn the_target_player_shuffles_with_no_target_cards() {
    let recall = instant(
        "Recall",
        vec![
            TargetSpec::player(),
            TargetSpec::object(
                ObjectFilter::card_in_graveyard().owned_by(ControllerFilter::TargetPlayer(0)),
            )
            .up_to(Amount::Fixed(3)),
        ],
        Effect::PutIntoLibrary {
            what: Objects::EachTarget,
            position: LibraryPosition::Shuffled,
        },
    );
    let s = Scenario::new().card_in_hand(P0, recall).build();
    let s = cast_resolve(&s, P0, "Recall", vec![Target::Player(P1)]);
    let shuffled: Vec<PlayerId> = s
        .history
        .this_turn
        .iter()
        .filter_map(|e| match e {
            GameEvent::Shuffled { player, .. } => Some(*player),
            _ => None,
        })
        .collect();
    assert_eq!(shuffled, [P1]);
}
