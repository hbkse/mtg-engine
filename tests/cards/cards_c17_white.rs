//! Commander 2017 (C17): white cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn creature(name: &str, types: &[&str], power: i32, toughness: i32) -> CardDefinition {
    let id = OracleId::new(format!("test-{name}"));
    CardDefinition::creature(id, name, "{1}", types, power, toughness)
}

fn blade(name: &str) -> CardDefinition {
    let id = OracleId::new(format!("test-{name}"));
    CardDefinition::equipment(id, name, "{1}", "{1}")
}

/// A free instant with this effect.
fn trick(name: &str, targets: Vec<TargetSpec>, effect: Effect) -> CardDefinition {
    let id = OracleId::new(format!("test-{name}"));
    CardDefinition::instant(id, name, "{0}").spell(targets, effect)
}

fn named(s: &GameState, player: PlayerId, name: &str) -> ObjectId {
    s.find_on_battlefield_named(player, name)
        .unwrap_or_else(|| panic!("{name} isn't on {player:?}'s battlefield"))
}

fn cast_named(
    s: &GameState,
    player: PlayerId,
    name: &str,
    targets: Vec<Target>,
) -> Result<GameState, InvalidAction> {
    let id = s.find_in_hand_named(player, name).unwrap();
    cast_from(s, player, id, targets, Payment::default())
}

fn to_attack_of(s: &GameState, player: PlayerId) -> GameState {
    advance_until(s, |s| {
        s.pending == Some(Decision::DeclareAttackers { player })
    })
}

fn has(s: &GameState, id: ObjectId, keyword: Keyword) -> bool {
    s.has_keyword(id, keyword)
}

/// Balan, Wandering Knight: its ability attaches every Equipment you
/// control, and no other; double strike takes two or more, whoever controls
/// them.
#[test]
fn balan_wandering_knight_gathers_your_equipment() {
    let s = Scenario::new()
        .battlefield(P0, &[BALAN_WANDERING_KNIGHT])
        .permanent(P0, blade("Sword"))
        .permanent(P0, blade("Axe"))
        .permanent(P1, blade("Pike"))
        .mana(P0, ManaType::White, 2)
        .build();
    let balan = bf(&s, P0, &BALAN_WANDERING_KNIGHT);
    assert!(has(&s, balan, Keyword::FirstStrike) && !has(&s, balan, Keyword::DoubleStrike));
    let sword = named(&s, P0, "Sword");
    let equip = ability_index(&s, sword, "Equip");
    let one = Scenario::new().mana(P0, ManaType::White, 1).add_to(&s);
    let one = resolve_top(
        &activate(
            &one,
            P0,
            sword,
            equip,
            vec![Target::Object(balan)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(one.object(sword).unwrap().attached_to, Some(balan));
    assert!(!has(&one, balan, Keyword::DoubleStrike), "one Equipment");
    let s = use_ability(&s, P0, &BALAN_WANDERING_KNIGHT, "Attach all", vec![]).unwrap();
    let s = resolve_top(&s);
    for (player, name, on) in [
        (P0, "Sword", Some(balan)),
        (P0, "Axe", Some(balan)),
        (P1, "Pike", None),
    ] {
        assert_eq!(s.object(named(&s, player, name)).unwrap().attached_to, on);
    }
    assert!(has(&s, balan, Keyword::DoubleStrike));
}

/// `curse` cast by P0 on `enchanted`, its trigger to come.
fn cursed(curse: &OracleId, enchanted: PlayerId, scenario: Scenario) -> GameState {
    let s = scenario
        .hand(P0, std::slice::from_ref(curse))
        .mana(P0, ManaType::White, 3)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    play(&s, P0, curse, vec![Target::Player(enchanted)])
}

/// Curse of Vitality: once for all the attackers; a planeswalker attacked
/// isn't the player attacked.
#[test]
fn curse_of_vitality_triggers_once_an_attack() {
    let s = cursed(
        &CURSE_OF_VITALITY,
        P1,
        Scenario::new()
            .permanent(P0, creature("Ox", &["Ox"], 0, 4))
            .permanent(P0, creature("Elk", &["Elk"], 0, 4))
            .permanent(P1, test_jace()),
    );
    let s = to_attack_of(&s, P0);
    let (ox, elk) = (named(&s, P0, "Ox"), named(&s, P0, "Elk"));
    let both = attack(&s, P0, &[ox, elk], P1);
    assert_eq!(both.stack.len(), 1);
    let both = resolve_top(&both);
    assert_eq!((both.player(P0).life, both.player(P1).life), (22, 20));
    let jace = named(&s, P1, "Test Jace");
    let s = act(
        &s,
        GameAction::declare_attackers(
            P0,
            vec![AttackDeclaration {
                attacker: ox,
                target: AttackTarget::Planeswalker(jace),
            }],
        )
        .build(),
    );
    assert!(s.stack.is_empty());
}

/// Ruling: enchanting yourself, you get the effect when you're attacked,
/// and so does the opponent, if a creature of theirs is still attacking
/// you as the ability resolves.
#[test]
fn curse_of_vitality_on_yourself() {
    let s = cursed(
        &CURSE_OF_VITALITY,
        P0,
        Scenario::new()
            .permanent(P1, creature("Ox", &["Ox"], 0, 4))
            .card_in_hand(
                P0,
                trick(
                    "Away",
                    vec![TargetSpec::creature()],
                    Effect::exile(Objects::Target(0)),
                ),
            ),
    );
    let s = to_attack_of(&s, P1);
    let ox = named(&s, P1, "Ox");
    let s = attack(&s, P1, &[ox], P0);
    let both = resolve_top(&s);
    assert_eq!((both.player(P0).life, both.player(P1).life), (22, 22));
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&cast_named(&s, P0, "Away", vec![Target::Object(ox)]).unwrap());
    let s = resolve_top(&s);
    assert_eq!((s.player(P0).life, s.player(P1).life), (22, 20));
}

/// Fortunate Few: you choose one you don't control, then the opponent one
/// they don't control; every other nonland permanent is destroyed.
#[test]
fn fortunate_few_spares_one_of_each() {
    let s = Scenario::new()
        .hand(P0, &[FORTUNATE_FEW])
        .mana(P0, ManaType::White, 5)
        .permanent(P0, creature("Ox", &["Ox"], 1, 1))
        .permanent(P0, blade("Sword"))
        .permanent(P1, creature("Elk", &["Elk"], 1, 1))
        .permanent(P1, blade("Axe"))
        .battlefield(P0, &[FOREST])
        .battlefield(P1, &[FOREST])
        .build();
    let (ox, sword) = (named(&s, P0, "Ox"), named(&s, P0, "Sword"));
    let (elk, axe) = (named(&s, P1, "Elk"), named(&s, P1, "Axe"));
    let s = play(&s, P0, &FORTUNATE_FEW, vec![]);
    let refused = |s: &GameState, player, object| {
        let objects = vec![object];
        apply(
            s,
            GameAction::ChooseObjects { player, objects },
            &ApplyFlags::NONE,
        )
        .is_err()
    };
    assert!(refused(&s, P0, ox), "you control it");
    assert!(refused(&s, P0, bf(&s, P1, &FOREST)), "a land");
    let s = choose(&s, P0, vec![elk]);
    assert!(refused(&s, P1, axe), "they control it");
    let s = choose(&s, P1, vec![sword]);
    let left: Vec<ObjectId> = [ox, sword, elk, axe]
        .into_iter()
        .filter(|id| s.object(*id).is_some_and(|o| o.is_on_battlefield()))
        .collect();
    assert_eq!(left, [sword, elk]);
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
    assert!(s.find_on_battlefield(P1, &FOREST).is_some());
}

/// Fortunate Few with nothing for the opponent to choose from: everything
/// but your choice is destroyed.
#[test]
fn fortunate_few_when_you_control_nothing() {
    let s = Scenario::new()
        .hand(P0, &[FORTUNATE_FEW])
        .mana(P0, ManaType::White, 5)
        .permanent(P1, creature("Elk", &["Elk"], 1, 1))
        .permanent(P1, blade("Axe"))
        .build();
    let axe = named(&s, P1, "Axe");
    let s = choose(&play(&s, P0, &FORTUNATE_FEW, vec![]), P0, vec![axe]);
    assert!(s.pending.is_none() && s.stack.is_empty());
    assert!(s.find_on_battlefield_named(P1, "Axe").is_some());
    assert!(s.find_on_battlefield_named(P1, "Elk").is_none());
}

/// Kindred Boon: the counter goes on your creatures of the chosen type
/// only; any creature of yours with one is indestructible.
#[test]
fn kindred_boon_protects_the_chosen_type() {
    let s = Scenario::new()
        .hand(P0, &[KINDRED_BOON])
        .mana(P0, ManaType::White, 6)
        .permanent(P0, creature("Ox", &["Ox"], 1, 1))
        .permanent(P0, creature("Elk", &["Elk"], 1, 1))
        .permanent(P1, creature("Yak", &["Ox"], 1, 1))
        .card_in_hand(
            P0,
            trick(
                "End",
                vec![],
                Effect::Destroy(Objects::Matching(ObjectFilter::creature())),
            ),
        )
        .build();
    let s = name(&play(&s, P0, &KINDRED_BOON, vec![]), P0, "Ox");
    let boon = |target| {
        use_ability(
            &s,
            P0,
            &KINDRED_BOON,
            "divinity counter on target",
            vec![Target::Object(target)],
        )
    };
    let (ox, elk) = (named(&s, P0, "Ox"), named(&s, P0, "Elk"));
    assert!(boon(elk).is_err() && boon(named(&s, P1, "Yak")).is_err());
    let s = resolve_top(&boon(ox).unwrap());
    assert!(has(&s, ox, Keyword::Indestructible) && !has(&s, elk, Keyword::Indestructible));
    let s = resolve_top(&cast_named(&s, P0, "End", vec![]).unwrap());
    let left: Vec<&str> = s
        .permanents()
        .filter(|o| s.characteristics(o.id).unwrap().is_creature())
        .map(|o| o.card.name.as_str())
        .collect();
    assert_eq!(left, ["Ox"]);
    // Ruling: any creature of yours with the counter, whatever its type.
    let stray = CounterKind::Named("divinity".into());
    let s = Scenario::new()
        .battlefield(P0, &[KINDRED_BOON])
        .permanent(P0, creature("Elk", &["Elk"], 1, 1))
        .card_in_hand(
            P0,
            trick(
                "Bless",
                vec![TargetSpec::creature()],
                Effect::PutCounters {
                    on: Objects::Target(0),
                    counter: stray,
                    count: Amount::Fixed(1),
                },
            ),
        )
        .build();
    let elk = named(&s, P0, "Elk");
    let s = resolve_top(&cast_named(&s, P0, "Bless", vec![Target::Object(elk)]).unwrap());
    assert!(has(&s, elk, Keyword::Indestructible));
}

/// Scalelord Reckoner: for each of your Dragons an opponent targets, a
/// nonland permanent of that player's; your own spells don't count.
#[test]
fn scalelord_reckoner_answers_an_opponents_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[SCALELORD_RECKONER])
        .permanent(P0, blade("Sword"))
        .permanent(P0, creature("Ox", &["Ox"], 1, 1))
        .permanent(P1, blade("Axe"))
        .permanent(P1, blade("Pike"))
        .battlefield(P1, &[FOREST])
        .hand(P0, &[LIGHTNING_BOLT])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .mana(P1, ManaType::Red, 1)
        .build();
    let dragon = bf(&s, P0, &SCALELORD_RECKONER);
    let bolt = |s: &GameState, player, target| {
        cast(
            s,
            player,
            &LIGHTNING_BOLT,
            vec![Target::Object(target)],
            Payment::from_pool(),
        )
    };
    assert!(bolt(&s, P0, dragon).pending.is_none(), "your own spell");
    let s = act(&s, GameAction::pass(P0));
    let ox = bolt(&s, P1, named(&s, P0, "Ox"));
    assert!(ox.pending.is_none(), "not a Dragon");
    let s = bolt(&s, P1, dragon);
    assert!(matches!(
        s.pending,
        Some(Decision::TriggerTargets { player: P0, .. })
    ));
    for wrong in [bf(&s, P1, &FOREST), named(&s, P0, "Sword")] {
        let targets = vec![Target::Object(wrong)];
        let action = GameAction::ChooseTargets {
            player: P0,
            targets,
        };
        assert!(apply(&s, action, &ApplyFlags::NONE).is_err());
    }
    let axe = named(&s, P1, "Axe");
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(axe)]));
    assert_eq!(s.stack.len(), 1, "before the spell");
    assert!(s.find_on_battlefield_named(P1, "Axe").is_none());
    assert!(s.find_on_battlefield_named(P1, "Pike").is_some());
}

/// Stalking Leonin: exiles a creature attacking you, once, whether or not
/// it's still there; not one attacking a planeswalker of yours.
#[test]
fn stalking_leonin_exiles_an_attacker_once() {
    let s = Scenario::new()
        .hand(P0, &[STALKING_LEONIN])
        .mana(P0, ManaType::White, 3)
        .permanent(P0, test_jace())
        .permanent(P1, creature("Ox", &["Ox"], 1, 1))
        .permanent(P1, creature("Elk", &["Elk"], 1, 1))
        .permanent(P1, creature("Yak", &["Ox"], 1, 1))
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = resolve_top(&play(&s, P0, &STALKING_LEONIN, vec![]));
    let leonin = bf(&s, P0, &STALKING_LEONIN);
    assert_eq!(s.object(leonin).unwrap().chosen_player, Some(P1));
    let s = to_attack_of(&s, P1);
    let [ox, elk, yak] = ["Ox", "Elk", "Yak"].map(|n| named(&s, P1, n));
    let jace = named(&s, P0, "Test Jace");
    let s = act(
        &s,
        GameAction::declare_attackers(
            P1,
            vec![
                AttackDeclaration {
                    attacker: ox,
                    target: AttackTarget::Player(P0),
                },
                AttackDeclaration {
                    attacker: elk,
                    target: AttackTarget::Player(P0),
                },
                AttackDeclaration {
                    attacker: yak,
                    target: AttackTarget::Planeswalker(jace),
                },
            ],
        )
        .build(),
    );
    let s = act(&s, GameAction::pass(P1));
    let reveal = |s: &GameState, target| {
        use_ability(
            s,
            P0,
            &STALKING_LEONIN,
            "Reveal the player",
            vec![Target::Object(target)],
        )
    };
    assert!(reveal(&s, yak).is_err(), "attacking a planeswalker");
    assert!(reveal(&s, leonin).is_err(), "not attacking");
    let s = resolve_top(&reveal(&s, ox).unwrap());
    assert_eq!(exiled_owned_by(&s, P1).len(), 1);
    let s = act(&s, GameAction::pass(P1));
    assert!(reveal(&s, elk).is_err(), "only once");
}

/// Ruling: with no player chosen for it (you gained control of it, or it
/// didn't enter with the ability), the cost can't be paid.
#[test]
fn stalking_leonin_with_nobody_chosen() {
    let s = Scenario::new()
        .battlefield(P0, &[STALKING_LEONIN])
        .permanent(P1, creature("Ox", &["Ox"], 1, 1))
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let ox = named(&s, P1, "Ox");
    let s = act(
        &attack(&to_attack_of(&s, P1), P1, &[ox], P0),
        GameAction::pass(P1),
    );
    let reveal = use_ability(
        &s,
        P0,
        &STALKING_LEONIN,
        "Reveal the player",
        vec![Target::Object(ox)],
    );
    assert!(matches!(reveal, Err(InvalidAction::CannotPayCost { .. })));
}

/// Teferi's Protection, cast in the opponent's turn: your permanents phase
/// out with what's attached, and until your turn you can't be targeted or
/// damaged, and your life total can't change.
#[test]
fn teferis_protection_until_your_next_turn() {
    let drain = || {
        trick(
            "Drain",
            vec![],
            Effect::LoseLife {
                player: PlayerRef::EachOpponent,
                amount: Amount::Fixed(3),
            },
        )
    };
    let s = Scenario::new()
        .turn(2)
        .active_player(P1)
        .hand(P0, &[TEFERIS_PROTECTION])
        .mana(P0, ManaType::White, 3)
        .battlefield_tapped(P0, &[FOREST])
        .permanent(P0, creature("Ox", &["Ox"], 1, 1))
        .permanent(
            P0,
            CardDefinition::creature_token("Bird", &[], &["Bird"], 1, 1),
        )
        .permanent(P1, creature("Elk", &["Elk"], 3, 3))
        .card_in_hand(P1, drain())
        .card_in_hand(P1, drain())
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .card_in_hand(P0, trick("Rest", vec![], Effect::gain_life(4)))
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bolt_at = |s: &GameState, player| {
        try_cast(
            s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Player(player)],
            Payment::from_pool(),
        )
    };
    let bolted = bolt_at(&s, P0).unwrap();
    // In response to a spell targeting you, too: it doesn't resolve.
    let s = act(&bolted, GameAction::pass(P1));
    let s = resolve_top(&cast(
        &s,
        P0,
        &TEFERIS_PROTECTION,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.permanents_controlled_by(P0).len(), 0, "all phased out");
    assert!(s.find_on_battlefield_named(P1, "Elk").is_some());
    assert!(
        s.exile
            .iter()
            .any(|id| { s.object(*id).unwrap().card.oracle_id == Some(TEFERIS_PROTECTION) })
    );
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 20, "the Bolt has an illegal target");
    let s = resolve_top(&cast_named(&s, P1, "Drain", vec![]).unwrap());
    assert_eq!(s.player(P0).life, 20);
    let s = resolve_top(&cast_named(&act(&s, GameAction::pass(P1)), P0, "Rest", vec![]).unwrap());
    assert_eq!(s.player(P0).life, 20, "nor gained");
    let elk = named(&s, P1, "Elk");
    let s = attack(&to_attack_of(&s, P1), P1, &[elk], P0);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(s.player(P0).life, 20, "combat damage is prevented");
    // Your next turn: everything is back before the untap, tokens too, and
    // your life total changes again.
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Upkeep
    });
    assert_eq!(s.permanents_controlled_by(P0).len(), 3);
    assert!(!s.object(bf(&s, P0, &FOREST)).unwrap().tapped);
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_top(&cast_named(&s, P1, "Drain", vec![]).unwrap());
    assert_eq!(s.player(P0).life, 17);
}

/// Rulings: a player whose life total can't change can't pay life, and an
/// Aura on a permanent of yours phases out with it, whoever controls it.
#[test]
fn teferis_protection_and_life_payments() {
    let bargain = CardDefinition::enchantment(OracleId::new("test-bargain"), "Bargain", "{1}");
    let pay = |life| {
        let mut c = trick("Pay", vec![], Effect::draw(1));
        c.abilities
            .push(Ability::AdditionalCost(Cost::PayLife(life)));
        c
    };
    let s = Scenario::new()
        .hand(P0, &[TEFERIS_PROTECTION])
        .mana(P0, ManaType::White, 3)
        .permanent(P0, bargain)
        .card_in_hand(P0, pay(2))
        .unknown_library(P0, 5)
        .build();
    assert!(cast_named(&s, P0, "Pay", vec![]).is_ok());
    let s = play(&s, P0, &TEFERIS_PROTECTION, vec![]);
    assert!(cast_named(&s, P0, "Pay", vec![]).is_err());
}

/// Rulings: with protection from everything, an opponent's Aura can't stay
/// attached to you; your own Curse on yourself phases out.
#[test]
fn teferis_protection_sheds_a_curse() {
    let s = Scenario::new()
        .turn(2)
        .active_player(P1)
        .hand(P1, &[CURSE_OF_VITALITY])
        .mana(P1, ManaType::White, 3)
        .hand(P0, &[TEFERIS_PROTECTION])
        .mana(P0, ManaType::White, 3)
        .build();
    let s = play(&s, P1, &CURSE_OF_VITALITY, vec![Target::Player(P0)]);
    assert!(s.find_on_battlefield(P1, &CURSE_OF_VITALITY).is_some());
    let s = play(
        &act(&s, GameAction::pass(P1)),
        P0,
        &TEFERIS_PROTECTION,
        vec![],
    );
    assert!(s.find_in_graveyard(P1, &CURSE_OF_VITALITY).is_some());
}

/// Rulings: an effect setting your life total or exchanging it does nothing
/// to it, and damage that can't be prevented is still dealt.
#[test]
fn teferis_protection_and_other_life_changes() {
    let set = trick(
        "Set",
        vec![],
        Effect::SetLifeTotal {
            player: PlayerRef::EachPlayer,
            amount: Amount::Fixed(5),
        },
    );
    let s = Scenario::new()
        .hand(P0, &[TEFERIS_PROTECTION])
        .mana(P0, ManaType::White, 3)
        .card_in_hand(P0, set)
        .build();
    let s = play(&s, P0, &TEFERIS_PROTECTION, vec![]);
    let s = resolve_top(&cast_named(&s, P0, "Set", vec![]).unwrap());
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 5));
}

/// "Exile Teferi's Protection" is an instruction (608.2c): countered, it's put into its
/// owner's graveyard (701.6a).
#[test]
fn teferis_protection_countered_goes_to_the_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[TEFERIS_PROTECTION])
        .mana(P0, ManaType::White, 3)
        .hand(P1, &[COUNTERSPELL])
        .mana(P1, ManaType::Blue, 2)
        .build();
    let s = cast(&s, P0, &TEFERIS_PROTECTION, vec![], Payment::from_pool());
    let spell = s.stack[0].source_object();
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_top(&cast(
        &s,
        P1,
        &COUNTERSPELL,
        vec![Target::Object(spell)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &TEFERIS_PROTECTION).is_some());
}
