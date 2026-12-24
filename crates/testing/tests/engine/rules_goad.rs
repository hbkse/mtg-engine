//! Goad (rule 701.15): until the goading player's next turn, the creature
//! attacks each combat if able and attacks a player other than them if able.

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

const P2: PlayerId = PlayerId(2);

/// "{0}: [effect]" as an instant with one target creature.
fn instant(name: &str, effect: Effect) -> CardDefinition {
    CardDefinition::instant(OracleId::new(format!("test-{name}")), name, "{0}")
        .spell(vec![TargetSpec::creature()], effect)
}

fn goad() -> CardDefinition {
    instant("Provocation", Effect::goad(Objects::Target(0)))
}

fn cast_at(s: &GameState, player: PlayerId, name: &str, at: ObjectId) -> GameState {
    let card = s.find_in_hand_named(player, name).unwrap();
    let targets = vec![Target::Object(at)];
    resolve_top(&cast_from(s, player, card, targets, Payment::from_pool()).unwrap())
}

fn attack_with(
    s: &GameState,
    player: PlayerId,
    attacks: &[(ObjectId, AttackTarget)],
) -> Result<GameState, InvalidAction> {
    let attacks = attacks
        .iter()
        .map(|(attacker, target)| AttackDeclaration {
            attacker: *attacker,
            target: *target,
        })
        .collect();
    let action = GameAction::declare_attackers(player, attacks).build();
    apply(s, action, &ApplyFlags::NONE)
}

fn to_attackers(s: &GameState, player: PlayerId) -> GameState {
    advance_until(s, |s| {
        s.turn.active_player == player
            && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    })
}

fn to_main(s: &GameState, player: PlayerId) -> GameState {
    advance_until(s, |s| {
        s.turn.active_player == player
            && s.turn.step == Step::PrecombatMain
            && s.priority == Some(player)
    })
}

fn game() -> Scenario {
    Scenario::new()
        .turn(2)
        .unknown_library(P0, 20)
        .unknown_library(P1, 20)
}

/// Rules 701.15a-b: with no other player to attack, the goaded creature
/// attacks the goading player; it ends as that player's next turn begins.
#[test]
fn rule_701_15a_goaded_until_your_next_turn() {
    let s = game()
        .card_in_hand(P0, goad())
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = cast_at(&s, P0, "Provocation", bear);
    assert_eq!(s.goaders(bear), vec![P0]);
    let s = to_attackers(&s, P1);
    assert!(attack_with(&s, P1, &[]).is_err(), "it attacks if able");
    let s = attack_with(&s, P1, &[(bear, AttackTarget::Player(P0))]).unwrap();
    let s = to_main(&s, P0);
    assert!(s.goaders(bear).is_empty(), "their next turn began");
    let s = to_attackers(&s, P1);
    assert!(attack_with(&s, P1, &[]).is_ok());
}

/// Rule 701.15b: a creature you goad yourself attacks a player other than
/// you: the opponent, not a planeswalker they control (one requirement
/// obeyed against two). One an opponent goaded may attack that player's
/// planeswalker: no other player could be attacked.
#[test]
fn rule_701_15b_a_player_not_a_planeswalker() {
    let walker =
        CardDefinition::planeswalker(OracleId::new("test-w"), "Walker", "{3}", "Walker", 3);
    let s = game()
        .card_in_hand(P0, goad())
        .battlefield(P0, &[BEAR_CUB])
        .permanent(P1, walker.clone())
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let pw = s.find_on_battlefield_named(P1, "Walker").unwrap();
    let s = to_attackers(&cast_at(&s, P0, "Provocation", bear), P0);
    assert!(attack_with(&s, P0, &[(bear, AttackTarget::Planeswalker(pw))]).is_err());
    assert!(attack_with(&s, P0, &[]).is_err());
    assert!(attack_with(&s, P0, &[(bear, AttackTarget::Player(P1))]).is_ok());

    let s = game()
        .card_in_hand(P0, goad())
        .battlefield(P1, &[BEAR_CUB])
        .permanent(P0, walker)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let pw = s.find_on_battlefield_named(P0, "Walker").unwrap();
    let s = to_attackers(&cast_at(&s, P0, "Provocation", bear), P1);
    assert!(attack_with(&s, P1, &[(bear, AttackTarget::Planeswalker(pw))]).is_ok());
}

/// Rules 701.15c-d: each player who goaded it adds requirements, the same
/// player only once. "Each combat if able" and "a player other than P0" in
/// a three-player game, then goaded by P2 too: attacking either obeys as
/// many.
#[test]
fn rule_701_15c_goaded_by_several_players() {
    let s = Scenario::new()
        .players(3)
        .turn(2)
        .card_in_hand(P0, goad())
        .card_in_hand(P0, goad())
        .card_in_hand(P2, goad())
        .battlefield(P1, &[BEAR_CUB])
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .unknown_library(P2, 9)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = cast_at(&s, P0, "Provocation", bear);
    let s = cast_at(&s, P0, "Provocation", bear);
    assert_eq!(s.goaders(bear), vec![P0], "again has no effect");
    let now = to_attackers(&s, P1);
    assert!(attack_with(&now, P1, &[(bear, AttackTarget::Player(P0))]).is_err());
    assert!(attack_with(&now, P1, &[(bear, AttackTarget::Player(P2))]).is_ok());

    let s = to_main(&s, P1);
    let s = apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap();
    let s = cast_at(&s, P2, "Provocation", bear);
    assert_eq!(s.goaders(bear), vec![P0, P2]);
    let s = to_attackers(&s, P1);
    assert!(attack_with(&s, P1, &[]).is_err());
    assert!(attack_with(&s, P1, &[(bear, AttackTarget::Player(P0))]).is_ok());
    assert!(attack_with(&s, P1, &[(bear, AttackTarget::Player(P2))]).is_ok());
}

/// Rule 701.15b: a designation given to the permanents there as it
/// resolves: "goad all creatures" doesn't goad one that enters later. It
/// isn't an ability: a creature that loses all abilities is still goaded.
#[test]
fn rule_701_15b_a_designation_not_a_rule_or_an_ability() {
    let all = instant(
        "Uproar",
        Effect::seq(vec![
            Effect::goad(Objects::Matching(ObjectFilter::creature())),
            Effect::draw(1),
        ]),
    );
    let humble = instant(
        "Humbling",
        Effect::until_end_of_turn(
            Objects::Target(0),
            ContinuousEffectKind::Characteristics(CharacteristicChanges {
                lose_all_abilities: true,
                ..Default::default()
            }),
        ),
    );
    let s = game()
        .card_in_hand(P0, all)
        .card_in_hand(P0, humble)
        .hand(P1, &[GRIZZLY_BEARS])
        .mana(P1, ManaType::Green, 0)
        .battlefield(P1, &[BEAR_CUB, FOREST, FOREST])
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = cast_at(&s, P0, "Uproar", bear);
    let s = cast_at(&s, P0, "Humbling", bear);
    assert_eq!(s.goaders(bear), vec![P0]);
    let s = to_main(&s, P1);
    let grizzly = s.find_in_hand(P1, &GRIZZLY_BEARS).unwrap();
    let lands: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.name == "Forest")
        .map(|o| o.id)
        .collect();
    let s = resolve_top(&cast_from(&s, P1, grizzly, vec![], Payment::tap(&lands)).unwrap());
    let grizzly = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(s.goaders(grizzly).is_empty(), "entered later");
    assert_eq!(s.goaders(bear), vec![P0]);
}

/// Rules 701.15b, 603.10a: "enchanted creature is goaded" by the Aura's
/// controller while it's attached, and "whenever a goaded creature dies"
/// looks back at how it was, the Aura leaving at the same time included.
#[test]
fn goaded_by_an_aura_and_looking_back() {
    let impetus = CardDefinition::aura(
        OracleId::new("test-impetus"),
        "Impetus",
        "{0}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::Goaded,
    }));
    let watcher = CardDefinition::artifact(OracleId::new("test-watch"), "Watch", "{0}")
        .with_ability(
            Ability::triggered(
                Trigger::dies(ObjectFilter::creature().goaded(true)),
                vec![],
                Effect::gain_life(1),
            )
            .with_text("Whenever a goaded creature dies, you gain 1 life."),
        );
    let creature = ObjectFilter::creature;
    let both = creature().with_type(CardType::Enchantment);
    // The Aura leaves by itself afterwards, or at the same time.
    for destroyed in [creature(), both] {
        let ruin = instant("Ruin", Effect::Destroy(Objects::Matching(destroyed)));
        let s = game()
            .card_in_hand(P0, impetus.clone())
            .card_in_hand(P0, ruin)
            .permanent(P0, watcher.clone())
            .battlefield(P1, &[BEAR_CUB, GRIZZLY_BEARS])
            .build();
        let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
        let s = cast_at(&s, P0, "Impetus", bear);
        assert_eq!(s.goaders(bear), vec![P0]);
        assert!(attack_with(&to_attackers(&s, P1), P1, &[]).is_err());
        let life = s.player(P0).life;
        let s = resolve_top(&cast_at(&s, P0, "Ruin", bear));
        assert!(s.stack.is_empty(), "only the goaded one triggered it");
        assert_eq!(s.player(P0).life, life + 1);
    }
}

/// Rule 701.15b: goaded is a designation; "each creature you control is no
/// longer goaded" ends it for those, by whichever effect gave it, and for
/// no others the same effect goaded.
#[test]
fn no_longer_goaded() {
    let goad_all = CardDefinition::instant(OracleId::new("test-incite"), "Test Incite", "{0}")
        .spell(
            vec![],
            Effect::goad(Objects::Matching(ObjectFilter::creature())),
        );
    let calm = CardDefinition::instant(OracleId::new("test-calm"), "Calm", "{0}").spell(
        vec![],
        Effect::NoLongerGoaded(Objects::Matching(ObjectFilter::creature().you_control())),
    );
    let s = game()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .card_in_hand(P0, goad_all)
        .card_in_hand(P0, goad())
        .card_in_hand(P0, calm)
        .build();
    let mine = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let cast = |s: &GameState, name| {
        let card = s.find_in_hand_named(P0, name).unwrap();
        resolve_top(&cast_from(s, P0, card, vec![], Payment::default()).unwrap())
    };
    let s = cast_at(&cast(&s, "Test Incite"), P0, "Provocation", mine);
    assert_eq!((s.goaders(mine), s.goaders(theirs)), (vec![P0], vec![P0]));
    let s = cast(&s, "Calm");
    assert_eq!((s.goaders(mine), s.goaders(theirs)), (vec![], vec![P0]));
}
