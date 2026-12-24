//! Crime (rule 700.13): a player commits a crime as they cast a spell,
//! activate an ability or put a triggered ability on the stack that targets
//! an opponent, a permanent, spell or ability an opponent controls, or a
//! card in an opponent's graveyard; "whenever you commit a crime" and "if
//! you've committed a crime this turn".

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

/// The crimes recorded this turn, as (player, spell or ability).
fn crimes(s: &GameState) -> Vec<(PlayerId, ObjectId)> {
    s.history
        .this_turn
        .iter()
        .filter_map(|e| match e {
            GameEvent::CommittedCrime { player, by } => Some((*player, *by)),
            _ => None,
        })
        .collect()
}

/// "Whenever you commit a crime, you gain 1 life."
fn crime_watcher() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("Crime Watcher"),
        "Crime Watcher",
        "{1}",
        &["Rogue"],
        1,
        1,
    )
    .with_ability(Ability::triggered(
        Trigger::commits_crime(Who::You),
        vec![],
        Effect::gain_life(1),
    ))
}

/// "Whenever you commit a crime, you gain 1 life. This ability triggers
/// only once each turn."
fn once_watcher() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("Once Watcher"),
        "Once Watcher",
        "{1}",
        &["Rogue"],
        1,
        1,
    )
    .with_ability(Ability::triggered_once_per_turn(
        Trigger::commits_crime(Who::You),
        vec![],
        Effect::gain_life(1),
    ))
}

/// "{0}: Exile target card from a graveyard."
fn grave_robber() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("Grave Robber"),
        "Grave Robber",
        "{1}",
        &["Rogue"],
        1,
        1,
    )
    .with_ability(Ability::activated(
        vec![],
        vec![TargetSpec::object(ObjectFilter::card_in_graveyard())],
        Effect::exile(Objects::Target(0)),
    ))
}

/// "Twin Shot deals 1 damage to target creature and 1 damage to target
/// player."
fn twin_shot() -> CardDefinition {
    CardDefinition::instant(OracleId::new("Twin Shot"), "Twin Shot", "{R}").spell(
        vec![TargetSpec::creature(), TargetSpec::player()],
        Effect::seq(vec![Effect::damage(1, 0), Effect::damage(1, 1)]),
    )
}

/// "This creature gets +2/+0 as long as you've committed a crime this
/// turn."
fn crime_brute() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("Crime Brute"),
        "Crime Brute",
        "{1}",
        &["Rogue"],
        1,
        1,
    )
    .with_ability(Ability::as_long_as(
        Condition::committed_crime_this_turn(),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(2),
            toughness: Amount::Fixed(0),
        },
    ))
}

/// "When this creature enters, it deals 1 damage to any target."
fn pinger() -> CardDefinition {
    CardDefinition::creature(OracleId::new("Pinger"), "Pinger", "{R}", &["Goblin"], 1, 1)
        .with_ability(Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::any_target()],
            Effect::damage(1, 0),
        ))
}

/// Rule 700.13: casting a spell that targets an opponent, or a permanent an
/// opponent controls, is a crime; targeting your own permanent isn't.
#[test]
fn a_spell_targeting_an_opponent_or_their_permanent_is_a_crime() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 3)
        .build();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let bolt = |s: &GameState, t| cast(s, P0, &LIGHTNING_BOLT, vec![t], Payment::from_pool());

    let own = bolt(&s, Target::Object(mine));
    assert!(crimes(&own).is_empty(), "your own creature: no crime");
    let face = bolt(&s, Target::Player(P1));
    assert_eq!(crimes(&face), vec![(P0, spell_at(&face, 0))]);
    let creature = bolt(&s, Target::Object(theirs));
    assert_eq!(crimes(&creature).len(), 1);
    let yourself = bolt(&s, Target::Player(P0));
    assert!(crimes(&yourself).is_empty(), "targeting yourself: no crime");
}

/// Rule 700.13: "whenever you commit a crime" triggers once per spell, not
/// once per target, and again for the next crime; the crime happens as the
/// spell is cast, not as it resolves.
#[test]
fn whenever_you_commit_a_crime_triggers_once_per_spell_or_ability() {
    let s = Scenario::new()
        .permanent(P0, crime_watcher())
        .battlefield(P1, &[GRIZZLY_BEARS])
        .card_in_hand(P0, twin_shot())
        .mana(P0, ManaType::Red, 1)
        .build();
    let bear = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = act(
        &s,
        GameAction::cast(P0, s.find_in_hand_named(P0, "Twin Shot").unwrap())
            .targets(vec![Target::Object(bear), Target::Player(P1)])
            .build(),
    );
    assert_eq!(crimes(&s).len(), 1, "one crime for the spell");
    // The watcher's trigger is above the spell.
    assert_eq!(s.stack.len(), 2);
    let s = advance_until(&s, |s| s.stack.is_empty());
    assert_eq!(s.player(P0).life, 21);
    assert_eq!(crimes(&s).len(), 1, "resolving commits nothing more");
}

/// "This ability triggers only once each turn" (rule 603.2h-style limit on
/// the trigger): a second crime the same turn doesn't trigger it again.
#[test]
fn a_crime_trigger_that_triggers_only_once_each_turn() {
    let s = Scenario::new()
        .permanent(P0, once_watcher())
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = advance_until(&s, |s| s.stack.is_empty());
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(crimes(&s).len(), 2);
    let s = advance_until(&s, |s| s.stack.is_empty());
    assert_eq!(s.player(P0).life, 21, "triggered once");
}

/// Rule 700.13: activating an ability that targets a card in an opponent's
/// graveyard is a crime; a card in your own graveyard isn't.
#[test]
fn targeting_a_card_in_an_opponents_graveyard_is_a_crime() {
    let s = Scenario::new()
        .permanent(P0, grave_robber())
        .graveyard(P0, &[GRIZZLY_BEARS])
        .graveyard(P1, &[GRIZZLY_BEARS])
        .build();
    let robber = s.find_on_battlefield_named(P0, "Grave Robber").unwrap();
    let card_of = |p| s.find_in_graveyard(p, &GRIZZLY_BEARS).unwrap();
    let own = activate(
        &s,
        P0,
        robber,
        0,
        vec![Target::Object(card_of(P0))],
        Payment::from_pool(),
    )
    .unwrap();
    assert!(crimes(&own).is_empty());
    let theirs = activate(
        &s,
        P0,
        robber,
        0,
        vec![Target::Object(card_of(P1))],
        Payment::from_pool(),
    )
    .unwrap();
    let ability = theirs.stack.last().unwrap().ability_id.unwrap();
    assert_eq!(crimes(&theirs), vec![(P0, ability)]);
}

/// Rule 700.13: targeting a spell or an ability on the stack an opponent
/// controls is a crime; targeting your own isn't.
#[test]
fn targeting_an_opponents_spell_or_ability_is_a_crime() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .hand(P0, &[COUNTERSPELL])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let bear = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    // P1 bolts their own bear: no crime for anyone.
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    );
    assert!(crimes(&s).is_empty());
    let bolt = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P1));
    let countered = cast(
        &s,
        P0,
        &COUNTERSPELL,
        vec![Target::Object(bolt)],
        Payment::from_pool(),
    );
    assert_eq!(crimes(&countered).len(), 1, "their spell");

    // P1's activated ability on the stack.
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P1, &[PRODIGAL_PYROMANCER])
        .hand(P0, &[STIFLE])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let pyro = s.find_on_battlefield(P1, &PRODIGAL_PYROMANCER).unwrap();
    let s = activate(
        &s,
        P1,
        pyro,
        0,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    )
    .unwrap();
    assert!(crimes(&s).is_empty(), "P1 targeted themself");
    let ability = s.stack.last().unwrap().ability_id.unwrap();
    let s = act(&s, GameAction::pass(P1));
    let s = cast(
        &s,
        P0,
        &STIFLE,
        vec![Target::Object(ability)],
        Payment::from_pool(),
    );
    assert_eq!(crimes(&s).len(), 1, "their ability");
    assert_eq!(crimes(&s)[0].0, P0);
}

/// Rule 700.13 (603.3d): putting a triggered ability on the stack with an
/// opponent as its target is a crime.
#[test]
fn a_triggered_ability_targeting_an_opponent_is_a_crime() {
    let s = Scenario::new()
        .card_in_hand(P0, pinger())
        .mana(P0, ManaType::Red, 1)
        .build();
    let card = s.find_in_hand_named(P0, "Pinger").unwrap();
    let s = resolve_top(&act(&s, GameAction::cast(P0, card).build()));
    assert!(crimes(&s).is_empty(), "the creature spell targets nothing");
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let ability = s.stack.last().unwrap().ability_id.unwrap();
    assert_eq!(crimes(&s), vec![(P0, ability)]);
}

/// Rule 707.10: a copy of a spell isn't cast, so a copy that targets an
/// opponent commits no crime; copying your own spell targets your own
/// spell, which isn't one either.
#[test]
fn a_copy_commits_no_crime() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT, TWINCAST])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(crimes(&s).len(), 1);
    let bolt = spell_at(&s, 0);
    let mut s = cast(
        &s,
        P0,
        &TWINCAST,
        vec![Target::Object(bolt)],
        Payment::from_pool(),
    );
    while !s.stack.is_empty() || s.pending.is_some() {
        s = if matches!(s.pending, Some(Decision::EffectChoice { .. })) {
            choose_targets(&s, P0, vec![Target::Player(P1)])
        } else {
            resolve_top(&s)
        };
    }
    assert_eq!(s.player(P1).life, 14);
    assert_eq!(crimes(&s).len(), 1, "only the bolt that was cast");
}

/// "As long as you've committed a crime this turn" / "if you've committed
/// a crime this turn": the condition reads this turn's crimes.
#[test]
fn committed_a_crime_this_turn() {
    let s = Scenario::new()
        .permanent(P0, crime_brute())
        .permanent(P1, crime_brute())
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let mine = s.find_on_battlefield_named(P0, "Crime Brute").unwrap();
    let theirs = s.find_on_battlefield_named(P1, "Crime Brute").unwrap();
    assert_eq!(s.power(mine), Some(1));
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(s.power(mine), Some(3));
    assert_eq!(s.power(theirs), Some(1), "P1 committed none");
}
