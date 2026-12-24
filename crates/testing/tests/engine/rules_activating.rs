//! Activating activated abilities (rule 602): cost increases (602.2b /
//! 601.2f), prohibitions that include mana abilities (602.5, 101.2), who
//! may activate an ability (602.2, 602.1b), modal activated abilities
//! (700.2) and X in a mana ability's cost or defined by its text (107.3).

use crate::cards::ids::*;

use crate::common::*;

use mtg_engine::*;

fn gadget(name: &str, cost: &str) -> CardDefinition {
    CardDefinition::artifact(OracleId::new(format!("test-{name}")), name, "{0}").with_ability(
        Ability::activated(
            vec![Cost::Mana(ManaCost::parse(cost).unwrap())],
            vec![],
            Effect::gain_life(1),
        ),
    )
}

fn pricey(mana: &str) -> CardDefinition {
    CardDefinition::enchantment(OracleId::new("test-tax"), "Test Tax", "{0}").with_ability(
        Ability::Static(StaticAbility::activation_cost_increase(
            ObjectFilter::permanent().with_type(CardType::Artifact),
            mana,
        )),
    )
}

/// Rules 602.2b / 601.2f: "activated abilities of [filter] cost {N} more to
/// activate": the increase is part of the activation cost, colored
/// symbols included, and applies to mana abilities too.
#[test]
fn an_activation_cost_increase_adds_to_the_cost() {
    let s = Scenario::new()
        .permanent(P0, pricey("{1}{W}"))
        .permanent(P0, gadget("Gadget", "{1}"))
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let id = s.find_on_battlefield_named(P0, "Gadget").unwrap();
    assert!(
        activate(&s, P0, id, 0, vec![], Payment::from_pool()).is_err(),
        "{{1}} + {{1}}{{W}} can't be paid with two colorless"
    );
    let s = Scenario::new()
        .permanent(P0, pricey("{1}{W}"))
        .permanent(P0, gadget("Gadget", "{1}"))
        .mana(P0, ManaType::Colorless, 2)
        .mana(P0, ManaType::White, 1)
        .build();
    let id = s.find_on_battlefield_named(P0, "Gadget").unwrap();
    let s = activate(&s, P0, id, 0, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.player(P0).mana_pool.total(), 0);
    assert_eq!(resolve_top(&s).player(P0).life, 21);
}

/// "Test Warden": "Spells your opponents cast that target a Merfolk you
/// control cost {2} more to cast. Abilities your opponents activate that
/// target a Merfolk you control cost {2} more to activate."
fn warden() -> CardDefinition {
    let merfolk = ObjectFilter::creature().subtype("Merfolk").you_control();
    CardDefinition::creature(
        OracleId::new("test-warden"),
        "Test Warden",
        "{0}",
        &["Merfolk"],
        2,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::CostIncrease {
        spells: ObjectFilter::spell()
            .controlled_by(ControllerFilter::Opponent)
            .targeting(merfolk.clone()),
        amount: 2,
    }))
    .with_ability(Ability::Static(
        StaticAbility::activation_cost_increase(ObjectFilter::in_zone(FilterZone::Any), "{2}")
            .activated_by(Who::Opponent)
            .that_target(merfolk),
    ))
}

/// "{N}: tap target creature and up to one other target creature" for the
/// cost `cost`.
fn tapper(cost: &str) -> CardDefinition {
    CardDefinition::artifact(OracleId::new("test-tapper"), "Test Tapper", "{0}").with_ability(
        Ability::activated(
            vec![Cost::Mana(ManaCost::parse(cost).unwrap())],
            vec![
                TargetSpec::object(ObjectFilter::creature()),
                TargetSpec::object(ObjectFilter::creature()).optional(),
            ],
            Effect::Tap(Objects::EachTarget),
        ),
    )
}

/// Rules 602.2b / 601.2f / 602.2 (Kopala, Warden of Waves's rulings): an
/// ability an opponent activates that targets a Merfolk its controller
/// controls costs {2} more, once however many Merfolk it targets; one that
/// targets something else doesn't.
#[test]
fn rule_602_2b_an_activation_cost_increase_for_abilities_targeting_a_filter() {
    let board = |mana: u32| {
        Scenario::new()
            .permanent(P0, warden())
            .battlefield(P0, &[GRIZZLY_BEARS])
            .permanent(P1, tapper("{1}"))
            .battlefield(P1, &[LLANOWAR_ELVES])
            .mana(P1, ManaType::Colorless, mana)
            .active_player(P1)
            .build()
    };
    let s = board(3);
    let warden = s.find_on_battlefield_named(P0, "Test Warden").unwrap();
    let elves = s.find_on_battlefield(P1, &LLANOWAR_ELVES).unwrap();
    let theirs = s.find_on_battlefield_named(P1, "Test Tapper").unwrap();
    // The Warden and the Bears (not a Merfolk): {1} + {2}, once.
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let both = vec![Target::Object(warden), Target::Object(bears)];
    let after = activate(&s, P1, theirs, 0, both.clone(), Payment::from_pool()).unwrap();
    assert_eq!(after.player(P1).mana_pool.total(), 0);
    assert!(
        activate(&board(2), P1, theirs, 0, both, Payment::from_pool()).is_err(),
        "{{1}} + {{2}} needs three"
    );
    // Not a Merfolk: {1}.
    let after = activate(
        &s,
        P1,
        theirs,
        0,
        vec![Target::Object(elves), Target::Unchosen],
        Payment::from_pool(),
    )
    .unwrap();
    assert_eq!(after.player(P1).mana_pool.total(), 2);
}

/// Rules 602.2b / 601.2f (Kopala, Warden of Waves's ruling): an ability
/// targeting two Merfolk its controller controls costs {2} more, not {4}.
#[test]
fn rule_601_2f_a_targeting_cost_increase_applies_once() {
    let merman = CardDefinition::creature(
        OracleId::new("test-merman"),
        "Test Merman",
        "{0}",
        &["Merfolk"],
        1,
        1,
    );
    let s = Scenario::new()
        .permanent(P0, warden())
        .permanent(P0, merman)
        .permanent(P1, tapper("{1}"))
        .mana(P1, ManaType::Colorless, 3)
        .active_player(P1)
        .build();
    let warden = s.find_on_battlefield_named(P0, "Test Warden").unwrap();
    let merman = s.find_on_battlefield_named(P0, "Test Merman").unwrap();
    let theirs = s.find_on_battlefield_named(P1, "Test Tapper").unwrap();
    let after = activate(
        &s,
        P1,
        theirs,
        0,
        vec![Target::Object(warden), Target::Object(merman)],
        Payment::from_pool(),
    )
    .unwrap();
    assert_eq!(after.player(P1).mana_pool.total(), 0);
}

/// Rule 601.2f (Kopala, Warden of Waves's rulings): a spell an opponent
/// casts that targets a Merfolk its controller controls costs {2} more, a
/// spell targeting something else doesn't; the controller's own spells
/// aren't affected.
#[test]
fn rule_601_2f_a_spell_cost_increase_for_spells_targeting_a_filter() {
    let zap = CardDefinition::instant(OracleId::new("test-zap"), "Test Zap", "{R}").spell(
        vec![TargetSpec::object(ObjectFilter::creature())],
        Effect::damage(1, 0),
    );
    let board = |caster: PlayerId, mana: u32| {
        Scenario::new()
            .permanent(P0, warden())
            .battlefield(P1, &[LLANOWAR_ELVES])
            .card_in_hand(caster, zap.clone())
            .mana(caster, ManaType::Red, mana)
            .active_player(caster)
            .build()
    };
    let cast_at = |s: &GameState, caster: PlayerId, target: ObjectId| {
        let card = s.find_in_hand_named(caster, "Test Zap").unwrap();
        cast_from(
            s,
            caster,
            card,
            vec![Target::Object(target)],
            Payment::from_pool(),
        )
    };
    let s = board(P1, 1);
    let warden = s.find_on_battlefield_named(P0, "Test Warden").unwrap();
    let elves = s.find_on_battlefield(P1, &LLANOWAR_ELVES).unwrap();
    assert!(cast_at(&s, P1, warden).is_err(), "{{R}} + {{2}}");
    assert!(cast_at(&s, P1, elves).is_ok());
    let s3 = board(P1, 3);
    let warden3 = s3.find_on_battlefield_named(P0, "Test Warden").unwrap();
    assert!(cast_at(&s3, P1, warden3).is_ok());
    let s = board(P0, 1);
    let warden = s.find_on_battlefield_named(P0, "Test Warden").unwrap();
    assert!(
        cast_at(&s, P0, warden).is_ok(),
        "its controller's own spell"
    );
}

/// Rules 602.2b / 602.2 / 605.1a (Tithe Taker): "during your turn,
/// abilities your opponents activate cost {1} more to activate unless
/// they're mana abilities": not its controller's, not on another turn.
#[test]
fn rule_602_2_an_activation_cost_increase_for_some_activators() {
    let taker =
        CardDefinition::creature(OracleId::new("test-taker"), "Test Taker", "{0}", &[], 2, 1)
            .with_ability(Ability::as_long_as(
                Condition::YourTurn,
                StaticAbility::activation_cost_increase(
                    ObjectFilter::in_zone(FilterZone::Any),
                    "{1}",
                )
                .unless_mana_abilities()
                .activated_by(Who::Opponent),
            ));
    let board = |active: PlayerId| {
        Scenario::new()
            .permanent(P0, taker.clone())
            .permanent(P0, gadget("Mine", "{1}"))
            .permanent(P1, gadget("Theirs", "{1}"))
            .mana(P0, ManaType::Colorless, 1)
            .mana(P1, ManaType::Colorless, 1)
            .active_player(active)
            .build()
    };
    let s = board(P0);
    let mine = s.find_on_battlefield_named(P0, "Mine").unwrap();
    assert!(activate(&s, P0, mine, 0, vec![], Payment::from_pool()).is_ok());
    let s = act(&s, GameAction::pass(P0));
    let theirs = s.find_on_battlefield_named(P1, "Theirs").unwrap();
    assert!(
        activate(&s, P1, theirs, 0, vec![], Payment::from_pool()).is_err(),
        "{{1}} more"
    );
    let s = board(P1);
    let theirs = s.find_on_battlefield_named(P1, "Theirs").unwrap();
    assert!(
        activate(&s, P1, theirs, 0, vec![], Payment::from_pool()).is_ok(),
        "not your turn"
    );
}

/// Rule 602.2b: an increase on a mana ability's source makes the mana
/// ability cost mana it didn't before.
#[test]
fn an_activation_cost_increase_applies_to_mana_abilities() {
    let mut rock = CardDefinition::artifact(OracleId::new("test-rock"), "Test Rock", "{0}");
    rock.abilities.push(Ability::tap_for_mana(ManaType::Green));
    let s = Scenario::new()
        .permanent(P0, pricey("{1}"))
        .permanent(P0, rock)
        .build();
    let rock = s.find_on_battlefield_named(P0, "Test Rock").unwrap();
    assert!(activate(&s, P0, rock, 0, vec![], Payment::from_pool()).is_err());
}

fn rock_with_gadget() -> CardDefinition {
    let mut rock = CardDefinition::artifact(OracleId::new("test-rock"), "Test Rock", "{0}");
    rock.abilities.push(Ability::tap_for_mana(ManaType::Green));
    rock.with_ability(
        Ability::activated(
            vec![Cost::Mana(ManaCost::parse("{1}").unwrap())],
            vec![],
            Effect::gain_life(1),
        )
        .with_text("{1}: You gain 1 life."),
    )
}

/// Rules 602.2b / 605.1a: "activated abilities of [filter] cost {2} more to
/// activate unless they're mana abilities": the mana ability is untouched,
/// the other one costs more.
#[test]
fn an_activation_cost_increase_can_skip_mana_abilities() {
    let tax = CardDefinition::enchantment(OracleId::new("test-tax"), "Test Tax", "{0}")
        .with_ability(Ability::Static(
            StaticAbility::activation_cost_increase(
                ObjectFilter::permanent().with_type(CardType::Artifact),
                "{2}",
            )
            .unless_mana_abilities(),
        ));
    let s = Scenario::new()
        .permanent(P0, tax.clone())
        .permanent(P0, rock_with_gadget())
        .build();
    let rock = s.find_on_battlefield_named(P0, "Test Rock").unwrap();
    let tapped = activate(&s, P0, rock, 0, vec![], Payment::from_pool()).unwrap();
    assert_eq!(
        tapped.player(P0).mana_pool.total(),
        1,
        "the mana ability costs no more"
    );

    let board = |mana| {
        Scenario::new()
            .permanent(P0, tax.clone())
            .permanent(P0, rock_with_gadget())
            .mana(P0, ManaType::Colorless, mana)
            .build()
    };
    let s = board(2);
    let rock = s.find_on_battlefield_named(P0, "Test Rock").unwrap();
    assert!(
        activate(&s, P0, rock, 1, vec![], Payment::from_pool()).is_err(),
        "{{1}} + {{2}} needs three"
    );
    let s = board(3);
    let rock = s.find_on_battlefield_named(P0, "Test Rock").unwrap();
    let s = activate(&s, P0, rock, 1, vec![], Payment::from_pool()).unwrap();
    assert_eq!(resolve_top(&s).player(P0).life, 21);
}

/// Rules 602.2b / 605.1a / 119.4: "mana abilities of this land cost an
/// additional 1 life to activate": the life is paid as the mana ability is
/// activated; its other abilities don't cost it, and with no life to pay
/// the mana ability can't be activated.
#[test]
fn mana_abilities_only_with_an_additional_life_cost() {
    let rock = rock_with_gadget().with_ability(Ability::Static(
        StaticAbility::activation_cost_increase(ObjectFilter::attached_self(), "{0}")
            .mana_abilities_only()
            .plus_life(1),
    ));
    let s = Scenario::new()
        .permanent(P0, rock.clone())
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let id = s.find_on_battlefield_named(P0, "Test Rock").unwrap();
    let tapped = activate(&s, P0, id, 0, vec![], Payment::from_pool()).unwrap();
    assert_eq!(tapped.player(P0).life, 19, "1 life for the mana");
    assert_eq!(tapped.player(P0).mana_pool.total(), 2);
    let gained = resolve_top(&activate(&s, P0, id, 1, vec![], Payment::from_pool()).unwrap());
    assert_eq!(
        gained.player(P0).life,
        21,
        "the other ability costs no life"
    );

    let s = Scenario::new().permanent(P0, rock).life(P0, 0).build();
    let id = s.find_on_battlefield_named(P0, "Test Rock").unwrap();
    assert!(activate(&s, P0, id, 0, vec![], Payment::from_pool()).is_err());
}

/// Rule 601.2f: "[filter] spells cost {B} more to cast": a colored cost
/// increase.
#[test]
fn a_colored_spell_cost_increase() {
    let derelor = CardDefinition::enchantment(OracleId::new("test-derelor"), "Derel", "{0}")
        .with_ability(Ability::Static(StaticAbility::CostIncreaseMana {
            spells: ObjectFilter::spell().color(Color::Black).you_control(),
            mana: ManaCost::parse("{B}").unwrap(),
        }));
    let spell = CardDefinition::sorcery(OracleId::new("test-dark"), "Dark", "{B}")
        .spell(vec![], Effect::gain_life(1));
    let board = |black| {
        Scenario::new()
            .permanent(P0, derelor.clone())
            .card_in_hand(P0, spell.clone())
            .mana(P0, ManaType::Black, black)
            .build()
    };
    let s = board(1);
    let card = s.find_in_hand_named(P0, "Dark").unwrap();
    assert!(cast_from(&s, P0, card, vec![], Payment::from_pool()).is_err());
    let s = board(2);
    let card = s.find_in_hand_named(P0, "Dark").unwrap();
    assert!(cast_from(&s, P0, card, vec![], Payment::from_pool()).is_ok());
}

fn ban(tap_cost_only: bool, activators: Who) -> CardDefinition {
    CardDefinition::enchantment(OracleId::new("test-ban"), "Test Ban", "{0}").with_ability(
        Ability::Static(
            {
                let a = StaticAbility::cant_be_activated(ObjectFilter::creature());
                if tap_cost_only {
                    a.only_tap_abilities()
                } else {
                    a
                }
            }
            .only_by(activators),
        ),
    )
}

fn pinger() -> CardDefinition {
    CardDefinition::creature(OracleId::new("test-pinger"), "Pinger", "{0}", &[], 1, 1)
        .with_ability(Ability::tap_for_mana(ManaType::Green))
        .with_ability(Ability::activated(
            vec![Cost::Mana(ManaCost::parse("{0}").unwrap())],
            vec![],
            Effect::gain_life(1),
        ))
}

/// Rules 602.5 / 101.2: "activated abilities of creatures can't be
/// activated" includes mana abilities, on their own and while paying a
/// cost.
#[test]
fn a_ban_on_activated_abilities_includes_mana_abilities() {
    let s = Scenario::new()
        .permanent(P0, ban(false, Who::Any))
        .permanent(P0, pinger())
        .permanent(P0, gadget("Gadget", "{1}"))
        .build();
    let pinger = s.find_on_battlefield_named(P0, "Pinger").unwrap();
    assert!(activate(&s, P0, pinger, 0, vec![], Payment::from_pool()).is_err());
    assert!(activate(&s, P0, pinger, 1, vec![], Payment::from_pool()).is_err());
    let gadget = s.find_on_battlefield_named(P0, "Gadget").unwrap();
    assert!(
        activate(&s, P0, gadget, 0, vec![], Payment::tap(&[pinger])).is_err(),
        "the creature's mana ability can't pay for another ability"
    );
}

/// Rules 602.5 / 113.6 (Ashes of the Abhorrent): "players can't activate
/// abilities of cards in graveyards" names a zone: it stops an ability
/// that works from the graveyard, not a permanent's.
#[test]
fn rule_602_5_a_ban_on_abilities_of_cards_in_graveyards_judges_the_zone() {
    let ashes = CardDefinition::enchantment(OracleId::new("test-ashes"), "Test Ashes", "{0}")
        .with_ability(Ability::Static(StaticAbility::cant_be_activated(
            ObjectFilter::card_in_graveyard(),
        )));
    let mut back = ActivatedAbility::new(
        vec![Cost::Mana(ManaCost::parse("{0}").unwrap())],
        vec![],
        Effect::ReturnToHand(Objects::This),
    );
    back.from_graveyard = true;
    let ghoul =
        CardDefinition::creature(OracleId::new("test-ghoul"), "Test Ghoul", "{0}", &[], 1, 1)
            .with_ability(
                Ability::Activated(back)
                    .with_text("{0}: Return this card from your graveyard to your hand."),
            );
    let board = |with_ashes: bool| {
        let mut sc = Scenario::new()
            .permanent(P0, pinger())
            .card_in_graveyard(P0, ghoul.clone());
        if with_ashes {
            sc = sc.permanent(P1, ashes.clone());
        }
        sc.build()
    };
    let s = board(true);
    let pinger = s.find_on_battlefield_named(P0, "Pinger").unwrap();
    assert!(
        activate(&s, P0, pinger, 1, vec![], Payment::from_pool()).is_ok(),
        "a permanent's ability isn't a graveyard card's"
    );
    let ghoul = s.find_in_graveyard_named(P0, "Test Ghoul").unwrap();
    assert!(activate(&s, P0, ghoul, 0, vec![], Payment::from_pool()).is_err());
    let s = board(false);
    let ghoul = s.find_in_graveyard_named(P0, "Test Ghoul").unwrap();
    assert!(activate(&s, P0, ghoul, 0, vec![], Payment::from_pool()).is_ok());
}

/// Rule 602.5: "its activated abilities with {T} in their costs can't be
/// activated" leaves the others alone.
#[test]
fn a_ban_on_abilities_with_the_tap_symbol() {
    let s = Scenario::new()
        .permanent(P0, ban(true, Who::Any))
        .permanent(P0, pinger())
        .build();
    let pinger = s.find_on_battlefield_named(P0, "Pinger").unwrap();
    assert!(activate(&s, P0, pinger, 0, vec![], Payment::from_pool()).is_err());
    assert!(activate(&s, P0, pinger, 1, vec![], Payment::from_pool()).is_ok());
}

/// Rule 602.5: "your opponents can't activate abilities of creatures": the
/// ban's controller still can.
#[test]
fn a_ban_for_opponents_only() {
    let s = Scenario::new()
        .permanent(P0, ban(false, Who::Opponent))
        .permanent(P0, pinger())
        .build();
    let mine = s.find_on_battlefield_named(P0, "Pinger").unwrap();
    assert!(activate(&s, P0, mine, 1, vec![], Payment::from_pool()).is_ok());
    let s = Scenario::new()
        .active_player(P1)
        .permanent(P0, ban(false, Who::Opponent))
        .permanent(P1, pinger())
        .build();
    let theirs = s.find_on_battlefield_named(P1, "Pinger").unwrap();
    assert!(activate(&s, P1, theirs, 1, vec![], Payment::from_pool()).is_err());
}

/// Rules 602.5 / 611.2: "its activated abilities can't be activated" from
/// a resolved effect: a quality of the permanent that lasts.
#[test]
fn a_resolved_effect_bans_a_permanents_activated_abilities() {
    let stare = CardDefinition::sorcery(OracleId::new("test-stare"), "Stare", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::for_the_rest_of_the_game(Effect::restrict(
            Objects::Target(0),
            Restriction::abilities_cant_be_activated(),
        )),
    );
    let s = Scenario::new()
        .card_in_hand(P0, stare)
        .permanent(P1, pinger())
        .permanent(P1, gadget("Gadget", "{0}"))
        .library(P0, &[FOREST; 3])
        .library(P1, &[FOREST; 3])
        .build();
    let pinger = s.find_on_battlefield_named(P1, "Pinger").unwrap();
    let gadget = s.find_on_battlefield_named(P1, "Gadget").unwrap();
    let card = s.find_in_hand_named(P0, "Stare").unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            card,
            vec![Target::Object(pinger)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::PrecombatMain && s.priority.is_some()
    });
    assert!(activate(&s, P1, pinger, 0, vec![], Payment::from_pool()).is_err());
    assert!(activate(&s, P1, pinger, 1, vec![], Payment::from_pool()).is_err());
    assert!(activate(&s, P1, gadget, 0, vec![], Payment::from_pool()).is_ok());
}

fn battery() -> CardDefinition {
    let charge = CounterKind::Named("charge".into());
    CardDefinition::artifact(OracleId::new("test-battery"), "Battery", "{0}").with_ability(
        Ability::Activated(ActivatedAbility {
            mana_ability: true,
            ..ActivatedAbility::new(
                vec![Cost::RemoveXCounters(charge)],
                vec![],
                Effect::produce(ManaProduce::ChoiceCounted {
                    options: vec![ManaType::Colorless],
                    count: Amount::X,
                }),
            )
        }),
    )
}

/// Rules 107.3a / 605.3b: "remove any number of charge counters: add {C}
/// for each counter removed": X is chosen as the mana ability is
/// activated, on its own or while paying a cost.
#[test]
fn x_in_a_mana_abilitys_cost() {
    let s = Scenario::new()
        .permanent(P0, battery())
        .permanent(P0, gadget("Gadget", "{3}"))
        .build();
    let battery = s.find_on_battlefield_named(P0, "Battery").unwrap();
    let mut s = s;
    s.object_mut(battery)
        .unwrap()
        .counters
        .insert(CounterKind::Named("charge".into()), 4);
    let alone = activate_x(&s, P0, battery, 0, vec![], Payment::from_pool(), 2).unwrap();
    assert_eq!(alone.player(P0).mana_pool.total(), 2);
    assert_eq!(
        alone
            .object(battery)
            .unwrap()
            .counter(&CounterKind::Named("charge".into())),
        2
    );
    let gadget = s.find_on_battlefield_named(P0, "Gadget").unwrap();
    let payment = Payment {
        additional: vec![AdditionalCost::ManaAbilityX {
            source: battery,
            ability: 0,
            x: 3,
        }],
        ..Payment::tap(&[battery])
    };
    let paid = activate(&s, P0, gadget, 0, vec![], payment).unwrap();
    assert_eq!(
        paid.player(P0).mana_pool.total(),
        0,
        "three removed, {{3}} paid"
    );
}

/// Rule 107.3c: "X is [amount]": the text defines X; the player's choice
/// doesn't matter.
#[test]
fn x_defined_by_the_text() {
    let mut ability = ActivatedAbility::new(
        vec![Cost::Mana(ManaCost::parse("{X}").unwrap())],
        vec![],
        Effect::GainLife {
            player: PlayerRef::Controller,
            amount: Amount::X,
        },
    );
    ability.x_is = Some(Amount::Fixed(2));
    let card = CardDefinition::artifact(OracleId::new("test-defined"), "Defined", "{0}")
        .with_ability(Ability::Activated(ability));
    let s = Scenario::new()
        .permanent(P0, card)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let id = s.find_on_battlefield_named(P0, "Defined").unwrap();
    let s = activate_x(&s, P0, id, 0, vec![], Payment::from_pool(), 5).unwrap();
    assert_eq!(s.player(P0).mana_pool.total(), 0);
    assert_eq!(resolve_top(&s).player(P0).life, 22);
}

/// Rules 107.3 / 601.2h: "spend only black mana on X".
#[test]
fn spend_only_one_color_on_x() {
    let mut ability = ActivatedAbility::new(
        vec![Cost::Mana(ManaCost::parse("{X}").unwrap())],
        vec![],
        Effect::GainLife {
            player: PlayerRef::Controller,
            amount: Amount::X,
        },
    );
    ability.x_color = Some(Color::Black.into());
    let card = CardDefinition::artifact(OracleId::new("test-rats"), "Rats", "{0}")
        .with_ability(Ability::Activated(ability));
    let board = |black: u32| {
        Scenario::new()
            .permanent(P0, card.clone())
            .mana(P0, ManaType::Black, black)
            .mana(P0, ManaType::Red, 2)
            .build()
    };
    let s = board(1);
    let id = s.find_on_battlefield_named(P0, "Rats").unwrap();
    assert!(activate_x(&s, P0, id, 0, vec![], Payment::from_pool(), 2).is_err());
    let s = board(2);
    let id = s.find_on_battlefield_named(P0, "Rats").unwrap();
    assert!(activate_x(&s, P0, id, 0, vec![], Payment::from_pool(), 2).is_ok());
    // A spell's.
    let spell = CardDefinition::sorcery(OracleId::new("test-drain"), "Drain", "{X}{B}")
        .with_ability(Ability::SpendOnlyColorOnX(Color::Black.into()))
        .spell(
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::X,
            },
        );
    let s = Scenario::new()
        .card_in_hand(P0, spell.clone())
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Red, 2)
        .build();
    let card = s.find_in_hand_named(P0, "Drain").unwrap();
    assert!(
        apply(
            &s,
            GameAction::cast(P0, card).x(2).build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
    assert!(
        apply(
            &s,
            GameAction::cast(P0, card).x(1).build(),
            &ApplyFlags::NONE
        )
        .is_ok()
    );
}

fn modal() -> CardDefinition {
    let mut ability = ActivatedAbility::new(
        vec![Cost::Mana(ManaCost::parse("{0}").unwrap())],
        vec![],
        Effect::gain_life(0),
    );
    ability.modes = vec![
        SpellMode::new(vec![], Effect::gain_life(1)),
        SpellMode::new(
            vec![TargetSpec::player()],
            Effect::LoseLife {
                player: PlayerRef::Target(0),
                amount: Amount::Fixed(2),
            },
        ),
    ];
    CardDefinition::artifact(OracleId::new("test-modal"), "Modal", "{0}")
        .with_ability(Ability::Activated(ability))
}

/// Rules 700.2 / 700.2a: a modal activated ability's mode is chosen as it's
/// activated, with that mode's targets.
#[test]
fn a_modal_activated_ability() {
    let s = Scenario::new().permanent(P0, modal()).build();
    let id = s.find_on_battlefield_named(P0, "Modal").unwrap();
    let run = |action: GameAction| apply(&s, action, &ApplyFlags::NONE);
    assert!(
        run(GameAction::activate(P0, id, 0).build()).is_err(),
        "no mode"
    );
    assert!(run(GameAction::activate(P0, id, 0).mode(2).build()).is_err());
    let s1 = run(GameAction::activate(P0, id, 0).mode(0).build()).unwrap();
    assert_eq!(resolve_top(&s1).player(P0).life, 21);
    let s2 = run(GameAction::activate(P0, id, 0)
        .mode(1)
        .targets(vec![Target::Player(P1)])
        .build())
    .unwrap();
    assert_eq!(resolve_top(&s2).player(P1).life, 18);
}

fn clock(activator: Activator) -> CardDefinition {
    let mut ability = ActivatedAbility::new(
        vec![Cost::Mana(ManaCost::parse("{1}").unwrap())],
        vec![],
        Effect::gain_life(1),
    );
    ability.activator = activator;
    CardDefinition::artifact(OracleId::new("test-clock"), "Clock", "{0}")
        .with_ability(Ability::Activated(ability))
}

/// Rules 602.1a / 602.1b / 602.2a: "any player may activate this ability":
/// another player activates it, pays its activation cost (602.1a: the
/// player activating it pays) and controls it on the stack.
#[test]
fn any_player_may_activate() {
    let s = Scenario::new()
        .active_player(P1)
        .permanent(P0, clock(Activator::AnyPlayer))
        .mana(P1, ManaType::Colorless, 1)
        .build();
    let id = s.find_on_battlefield_named(P0, "Clock").unwrap();
    let s = activate(&s, P1, id, 0, vec![], Payment::from_pool()).unwrap();
    assert_eq!(
        s.player(P1).mana_pool.total(),
        0,
        "the activating player paid"
    );
    assert_eq!(s.stack.last().unwrap().controller, P1);
    assert_eq!(resolve_top(&s).player(P1).life, 21, "\"you\" is P1");
    let s = Scenario::new()
        .active_player(P1)
        .permanent(P0, clock(Activator::Controller))
        .mana(P1, ManaType::Colorless, 1)
        .build();
    let id = s.find_on_battlefield_named(P0, "Clock").unwrap();
    assert!(activate(&s, P1, id, 0, vec![], Payment::from_pool()).is_err());
}

/// Rule 602.1b: "only this creature's owner may activate this ability":
/// not its controller when that's another player.
#[test]
fn only_the_owner_may_activate() {
    let s = Scenario::new()
        .permanent(P0, clock(Activator::Owner))
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let id = s.find_on_battlefield_named(P0, "Clock").unwrap();
    assert!(activate(&s, P0, id, 0, vec![], Payment::from_pool()).is_ok());
    let mut stolen = s.clone();
    stolen.object_mut(id).unwrap().owner = P1;
    assert!(activate(&stolen, P0, id, 0, vec![], Payment::from_pool()).is_err());
}

/// Rules 602.1b / 602.2a: "only your opponents may activate this
/// ability": its controller can't; an opponent can, and controls it.
#[test]
fn only_opponents_may_activate() {
    let s = Scenario::new()
        .permanent(P0, clock(Activator::Opponents))
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let id = s.find_on_battlefield_named(P0, "Clock").unwrap();
    assert!(activate(&s, P0, id, 0, vec![], Payment::from_pool()).is_err());
    let s = Scenario::new()
        .active_player(P1)
        .permanent(P0, clock(Activator::Opponents))
        .mana(P1, ManaType::Colorless, 1)
        .build();
    let id = s.find_on_battlefield_named(P0, "Clock").unwrap();
    assert!(queries::can_activate(&s, P1, id, 0));
    let s = activate(&s, P1, id, 0, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.stack.last().unwrap().controller, P1);
}

/// "If this ability has been activated N or more times this turn" counts
/// only that ability of that object (`EventPredicate::ThisAbility`), not
/// the object's other abilities.
#[test]
fn this_ability_counts_only_its_own_activations() {
    let counted = Amount::CountEvents {
        event: EventFilter::new(EventKind::AbilityActivated).with(EventPredicate::ThisAbility),
        window: Window::ThisTurn,
    };
    let gain = |text: &str| {
        Ability::activated(
            vec![],
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: counted.clone(),
            },
        )
        .with_text(text)
    };
    let card = CardDefinition::artifact(OracleId::new("test-counter"), "Counter", "{0}")
        .with_ability(gain("First"))
        .with_ability(gain("Second"));
    let s = Scenario::new().permanent(P0, card).build();
    let id = s.find_on_battlefield_named(P0, "Counter").unwrap();
    let mut s = s;
    for _ in 0..2 {
        s = resolve_top(&activate(&s, P0, id, 0, vec![], Payment::default()).unwrap());
    }
    assert_eq!(s.player(P0).life, 23, "1 then 2");
    let s = resolve_top(&activate(&s, P0, id, 1, vec![], Payment::default()).unwrap());
    assert_eq!(
        s.player(P0).life,
        24,
        "the second ability's first activation"
    );
}

#[test]
fn activate_no_more_than_twice_each_turn() {
    // Rule 602.5b: a restriction on activating counts this ability's own
    // activations this turn (not the source's other abilities).
    let twice = |effect: Effect, text: &str| {
        let Ability::Activated(mut a) = Ability::activated(vec![], vec![], effect) else {
            unreachable!()
        };
        a.condition = Some(Condition::Not(Box::new(Condition::AmountAtLeast {
            amount: Amount::CountEvents {
                event: EventFilter::new(EventKind::AbilityActivated)
                    .with(EventPredicate::ThisAbility),
                window: Window::ThisTurn,
            },
            n: 2,
        })));
        Ability::Activated(a).with_text(text)
    };
    let card = CardDefinition::artifact(OracleId::new("test-twice"), "Test Twice", "{0}")
        .with_ability(twice(Effect::gain_life(1), "{0}: Gain 1."))
        .with_ability(twice(Effect::gain_life(10), "{0}: Gain 10."));
    let s = Scenario::new().permanent(P0, card).build();
    let id = s.find_on_battlefield_named(P0, "Test Twice").unwrap();
    let go = |s: &GameState, i: usize| activate(s, P0, id, i, vec![], Payment::default());
    let s = resolve_top(&go(&s, 0).unwrap());
    let s = resolve_top(&go(&s, 0).unwrap());
    assert!(go(&s, 0).is_err(), "a third time");
    let s = resolve_top(&go(&s, 1).unwrap());
    assert_eq!(s.player(P0).life, 32);
}

/// Rules 602.5 / 605.1a / 606.3 / 702.5d: "enchanted player can't activate
/// abilities that aren't mana abilities or loyalty abilities": the
/// enchanted player's planeswalker keeps its loyalty ability and mana
/// ability, loses its other one (and cycling from hand); the other player
/// is unaffected.
#[test]
fn enchanted_player_cant_activate_but_mana_and_loyalty_abilities() {
    let walker = || {
        CardDefinition::planeswalker(
            OracleId::new("test-walker"),
            "Test Walker",
            "{0}",
            "Test",
            3,
        )
        .with_ability(Ability::loyalty(1, vec![], Effect::gain_life(1)))
        .with_ability(Ability::activated(
            vec![Cost::Mana(ManaCost::parse("{0}").unwrap())],
            vec![],
            Effect::gain_life(10),
        ))
        .with_ability(Ability::tap_for_mana(ManaType::Green))
    };
    let splendor = CardDefinition::aura_enchanting_player(
        OracleId::new("test-splendor"),
        "Test Splendor",
        "{0}",
        ControllerFilter::Any,
    )
    .with_ability(Ability::Static(StaticAbility::ForPlayers {
        players: ControllerFilter::EnchantedPlayer,
        ability: Box::new(
            StaticAbility::cant_be_activated(ObjectFilter::in_zone(FilterZone::Any))
                .except_mana_and_loyalty_abilities(),
        ),
    }));
    let s = Scenario::new()
        .card_in_hand(P0, splendor)
        .permanent(P0, walker())
        .permanent(P1, walker())
        .hand(P1, &[LONELY_SANDBAR])
        .battlefield(P1, &[ISLAND])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let card = s.find_in_hand_named(P0, "Test Splendor").unwrap();
    let s = resolve_top(
        &cast_from(&s, P0, card, vec![Target::Player(P1)], Payment::default()).unwrap(),
    );
    let theirs = s.find_on_battlefield_named(P1, "Test Walker").unwrap();
    let mine = s.find_on_battlefield_named(P0, "Test Walker").unwrap();
    let go = |s: &GameState, p, id, i| activate(s, p, id, i, vec![], Payment::default());
    assert!(
        go(&s, P0, mine, 1).is_ok(),
        "the other player is unaffected"
    );
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::PrecombatMain && s.pending.is_none()
    });
    assert_eq!(s.priority, Some(P1));
    assert!(go(&s, P1, theirs, 0).is_ok(), "loyalty");
    assert!(go(&s, P1, theirs, 1).is_err(), "neither mana nor loyalty");
    assert!(go(&s, P1, theirs, 2).is_ok(), "mana");
    let sandbar = s.find_in_hand(P1, &LONELY_SANDBAR).unwrap();
    let i = ability_index(&s, sandbar, "cycling");
    let island = s.find_on_battlefield(P1, &ISLAND).unwrap();
    let pay = Payment::tap(&[island]);
    assert!(
        activate(&s, P1, sandbar, i, vec![], pay).is_err(),
        "cycling"
    );
}

/// Rules 606.3 / 602.5 / 113.1b: "your opponents can't activate
/// planeswalkers' loyalty abilities this turn": an ability the opponent
/// has; their planeswalker's other abilities and the caster's own loyalty
/// abilities still work.
#[test]
fn opponents_cant_activate_loyalty_abilities_this_turn() {
    let walker = || {
        CardDefinition::planeswalker(
            OracleId::new("test-walker"),
            "Test Walker",
            "{0}",
            "Test",
            3,
        )
        .with_ability(Ability::loyalty(1, vec![], Effect::gain_life(1)))
        .with_ability(Ability::activated(
            vec![Cost::Mana(ManaCost::parse("{0}").unwrap())],
            vec![],
            Effect::gain_life(10),
        ))
    };
    let silence = CardDefinition::instant(OracleId::new("test-silence"), "Test Silence", "{0}")
        .spell(
            vec![],
            Effect::player_gets(
                PlayerRef::EachOpponent,
                StaticAbility::cant_be_activated(ObjectFilter::permanent())
                    .only_loyalty_abilities()
                    .only_by(Who::You),
            ),
        );
    let s = Scenario::new()
        .active_player(P1)
        .card_in_hand(P0, silence)
        .permanent(P1, walker())
        .build();
    let s = apply(&s, GameAction::pass(P1), &ApplyFlags::NONE).unwrap();
    let card = s.find_in_hand_named(P0, "Test Silence").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.priority, Some(P1));
    let walker = s.find_on_battlefield_named(P1, "Test Walker").unwrap();
    assert!(activate(&s, P1, walker, 0, vec![], Payment::from_pool()).is_err());
    assert!(activate(&s, P1, walker, 1, vec![], Payment::from_pool()).is_ok());
    // P0's own planeswalker is unaffected.
    let mine = Scenario::new()
        .card_in_hand(
            P0,
            CardDefinition::instant(OracleId::new("test-silence"), "Test Silence", "{0}").spell(
                vec![],
                Effect::player_gets(
                    PlayerRef::EachOpponent,
                    StaticAbility::cant_be_activated(ObjectFilter::permanent())
                        .only_loyalty_abilities()
                        .only_by(Who::You),
                ),
            ),
        )
        .permanent(P0, walker_def())
        .build();
    let card = mine.find_in_hand_named(P0, "Test Silence").unwrap();
    let mine = resolve_top(&cast_from(&mine, P0, card, vec![], Payment::from_pool()).unwrap());
    let walker = mine.find_on_battlefield_named(P0, "Test Walker").unwrap();
    assert!(activate(&mine, P0, walker, 0, vec![], Payment::from_pool()).is_ok());
}

fn walker_def() -> CardDefinition {
    CardDefinition::planeswalker(
        OracleId::new("test-walker"),
        "Test Walker",
        "{0}",
        "Test",
        3,
    )
    .with_ability(Ability::loyalty(1, vec![], Effect::gain_life(1)))
}

/// "Test Walker" planeswalker, loyalty 3: "+1: You gain 1 life." and
/// "{1}: You gain 1 life."
fn walker() -> CardDefinition {
    CardDefinition::planeswalker(
        OracleId::new("test-walker"),
        "Test Walker",
        "{2}",
        "Test",
        3,
    )
    .with_ability(
        Ability::loyalty(1, vec![], Effect::gain_life(1)).with_text("+1: You gain 1 life."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Mana(ManaCost::parse("{1}").unwrap())],
            vec![],
            Effect::gain_life(1),
        )
        .with_text("{1}: You gain 1 life."),
    )
}

/// Rules 606.3 / 602.2b: "Loyalty abilities of planeswalkers your opponents
/// control cost {1} more to activate": only loyalty abilities, of those
/// planeswalkers.
#[test]
fn a_cost_increase_on_loyalty_abilities_only() {
    let obstruction =
        CardDefinition::enchantment(OracleId::new("test-obstruction"), "Test Obstruction", "{0}")
            .with_ability(Ability::Static(
                StaticAbility::activation_cost_increase(
                    ObjectFilter::permanent()
                        .with_type(CardType::Planeswalker)
                        .opponent_controls(),
                    "{1}",
                )
                .loyalty_abilities_only(),
            ));
    let s = Scenario::new()
        .permanent(P1, obstruction.clone())
        .permanent(P0, walker())
        .build();
    let w = s.find_on_battlefield_named(P0, "Test Walker").unwrap();
    assert!(
        activate(&s, P0, w, 0, vec![], Payment::from_pool()).is_err(),
        "+1 now costs {{1}}"
    );
    let s = Scenario::new()
        .permanent(P1, obstruction)
        .permanent(P0, walker())
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let w = s.find_on_battlefield_named(P0, "Test Walker").unwrap();
    let after = activate(&s, P0, w, 0, vec![], Payment::from_pool()).unwrap();
    assert_eq!(after.player(P0).mana_pool.total(), 0);
    // The ability that isn't a loyalty ability costs {1} as printed.
    let after = activate(&s, P0, w, 1, vec![], Payment::from_pool()).unwrap();
    assert_eq!(after.player(P0).mana_pool.total(), 0);
}

/// "Abilities you activate that aren't mana abilities cost {2} less to
/// activate. This effect can't reduce the mana in that cost to less than
/// one mana" (rules 602.2b, 601.2f, 605.1a): any source, only its
/// controller's activations, never a mana ability; cycling from hand too.
fn zirda_like() -> CardDefinition {
    CardDefinition::enchantment(OracleId::new("test-dawn"), "Test Dawn", "{0}").with_ability(
        Ability::Static(
            StaticAbility::activation_cost_reduction(
                ObjectFilter::in_zone(FilterZone::Any),
                Amount::Fixed(2),
            )
            .unless_mana_abilities()
            .activated_by(Who::You)
            .leaving_at_least(1),
        ),
    )
}

#[test]
fn a_reduction_for_abilities_you_activate_that_arent_mana_abilities() {
    let s = Scenario::new()
        .permanent(P0, zirda_like())
        .permanent(P0, gadget("Gadget", "{3}"))
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let id = s.find_on_battlefield_named(P0, "Gadget").unwrap();
    let after = activate(&s, P0, id, 0, vec![], Payment::from_pool()).unwrap();
    assert_eq!(after.player(P0).mana_pool.total(), 0, "{{3}} costs {{1}}");
    // Not below one mana.
    let s = Scenario::new()
        .permanent(P0, zirda_like())
        .permanent(P0, gadget("Gadget", "{1}"))
        .build();
    let id = s.find_on_battlefield_named(P0, "Gadget").unwrap();
    assert!(activate(&s, P0, id, 0, vec![], Payment::from_pool()).is_err());
    // Another player's activations aren't reduced.
    let s = Scenario::new()
        .permanent(P1, zirda_like())
        .permanent(P0, gadget("Gadget", "{3}"))
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let id = s.find_on_battlefield_named(P0, "Gadget").unwrap();
    assert!(activate(&s, P0, id, 0, vec![], Payment::from_pool()).is_err());
}

#[test]
fn a_reduction_for_abilities_you_activate_skips_mana_abilities_and_reaches_cycling() {
    // A mana ability costing {2} isn't reduced.
    let rock = CardDefinition::artifact(OracleId::new("test-rock"), "Test Rock", "{0}")
        .with_ability(Ability::mana_ability(
            vec![Cost::Mana(ManaCost::parse("{2}").unwrap())],
            Effect::produce(ManaProduce::Fixed(vec![ManaType::Green, ManaType::Green])),
        ));
    let s = Scenario::new()
        .permanent(P0, zirda_like())
        .permanent(P0, rock)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let rock = s.find_on_battlefield_named(P0, "Test Rock").unwrap();
    assert!(activate(&s, P0, rock, 0, vec![], Payment::from_pool()).is_err());
    // Cycling {3} from hand costs {1}.
    let cycler = CardDefinition::instant(OracleId::new("test-cycler"), "Test Cycler", "{5}")
        .spell(vec![], Effect::draw(1))
        .with_ability(Ability::cycling("{3}"));
    let s = Scenario::new()
        .permanent(P0, zirda_like())
        .card_in_hand(P0, cycler)
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let card = s.player(P0).hand[0];
    let index = ability_index(&s, card, "Cycling");
    let after = activate(&s, P0, card, index, vec![], Payment::from_pool()).unwrap();
    assert_eq!(after.player(P0).mana_pool.total(), 0);
}

/// Rules 113.6j / 701.20a (Tetzimoc, Primal Death): an ability whose cost
/// is "reveal this card from your hand" can't be paid on the battlefield,
/// so it functions from the hand, and only there.
#[test]
fn rule_113_6j_a_reveal_this_card_cost_works_from_the_hand() {
    let revealer = CardDefinition::creature(
        OracleId::new("test-revealer"),
        "Test Revealer",
        "{0}",
        &[],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![
                Cost::Mana(ManaCost::parse("{0}").unwrap()),
                Cost::RevealThis,
            ],
            vec![],
            Effect::gain_life(1),
        )
        .with_text("{0}, Reveal this card from your hand: You gain 1 life."),
    );
    let s = Scenario::new().card_in_hand(P0, revealer.clone()).build();
    let card = s.find_in_hand_named(P0, "Test Revealer").unwrap();
    let after = activate(&s, P0, card, 0, vec![], Payment::from_pool()).unwrap();
    assert!(
        after.find_in_hand_named(P0, "Test Revealer").is_some(),
        "it stays in hand"
    );
    assert_eq!(resolve_top(&after).player(P0).life, 21);
    assert!(
        queries::can_activate(&s, P0, card, 0),
        "offered for the card in hand"
    );
    assert!(queries::abilities(&s, card, None)[0].from_hand);
    let s = Scenario::new().permanent(P0, revealer).build();
    let me = s.find_on_battlefield_named(P0, "Test Revealer").unwrap();
    assert!(activate(&s, P0, me, 0, vec![], Payment::from_pool()).is_err());
}

/// Rule 702.29a, e-f: "players can't cycle cards" stops cycling and
/// typecycling, for each player, and nothing else.
#[test]
fn players_cant_cycle_cards() {
    let stabilizer = CardDefinition::artifact(OracleId::new("test-stable"), "Stable", "{0}")
        .with_ability(Ability::Static(
            StaticAbility::cant_be_activated(ObjectFilter::in_zone(FilterZone::Any))
                .only_cycling_abilities(),
        ));
    let cycler = CardDefinition::instant(OracleId::new("test-cycler"), "Cycler", "{9}")
        .with_ability(Ability::cycling("{0}"))
        .with_ability(Ability::typecycling("Plains", "{0}"));
    let position = |stable: bool| {
        let s = Scenario::new()
            .card_in_hand(P0, cycler.clone())
            .permanent(P0, gadget("Gadget", "{0}"))
            .library(P0, &[PLAINS]);
        if stable {
            s.permanent(P1, stabilizer.clone()).build()
        } else {
            s.build()
        }
    };
    let cycles = |s: &GameState, index| {
        let card = s.find_in_hand_named(P0, "Cycler").unwrap();
        activate(s, P0, card, index, vec![], Payment::default()).is_ok()
    };
    let free = position(false);
    assert!(cycles(&free, 0) && cycles(&free, 1));
    let s = position(true);
    assert!(!cycles(&s, 0) && !cycles(&s, 1));
    let gadget = s.find_on_battlefield_named(P0, "Gadget").unwrap();
    assert!(activate(&s, P0, gadget, 0, vec![], Payment::default()).is_ok());
}

/// Rules 602.1a / 107.3: "whenever you activate an ability with {X} in its
/// activation cost": the symbol in a mana cost, whatever X is and however
/// the cost is reduced; not another cost with an X.
#[test]
fn an_ability_with_x_in_its_activation_cost() {
    let watcher = CardDefinition::enchantment(OracleId::new("test-watcher"), "Watcher", "{0}")
        .with_ability(Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::AbilityActivated)
                    .by(Who::You)
                    .with(EventPredicate::XInCost),
            ),
            vec![],
            Effect::gain_life(1),
        ))
        .with_ability(Ability::Static(StaticAbility::activation_cost_reduction(
            ObjectFilter::permanent().with_type(CardType::Land),
            Amount::Fixed(3),
        )));
    let mana = |cost: &str| ManaCost::parse(cost).unwrap();
    let costs: Vec<Vec<Cost>> = vec![
        vec![Cost::Mana(mana("{X}"))],
        vec![Cost::Waterbend(mana("{X}"))],
        vec![Cost::PayXLife],
        vec![Cost::Mana(mana("{2}"))],
        vec![Cost::TapXMatching(ObjectFilter::creature().you_control())],
    ];
    let engine = costs.into_iter().fold(
        CardDefinition::artifact(OracleId::new("test-engine"), "Engine", "{0}"),
        |card, costs| card.with_ability(Ability::activated(costs, vec![], Effect::gain_life(0))),
    );
    let land = CardDefinition::land(OracleId::new("test-land"), "Land").with_ability(
        Ability::activated(vec![Cost::Mana(mana("{X}"))], vec![], Effect::gain_life(0)),
    );
    let s = Scenario::new()
        .permanent(P0, watcher)
        .permanent(P0, engine)
        .permanent(P0, land)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let engine = s.find_on_battlefield_named(P0, "Engine").unwrap();
    let land = s.find_on_battlefield_named(P0, "Land").unwrap();
    for (source, ability, x, triggers) in [
        (engine, 0, 2, true),
        (engine, 0, 0, true),
        (engine, 1, 1, true),
        (engine, 2, 1, false),
        (engine, 3, 0, false),
        (engine, 4, 0, false),
        (land, 0, 2, true),
    ] {
        let s = activate_x(&s, P0, source, ability, vec![], Payment::from_pool(), x).unwrap();
        assert_eq!(
            s.stack.len(),
            1 + usize::from(triggers),
            "{ability}, X = {x}"
        );
    }
}

/// Rule 606.1: "[−X]" is a loyalty symbol: an effect stopping loyalty
/// abilities stops that ability too.
#[test]
fn rule_606_1_minus_x_is_a_loyalty_ability() {
    let walker = walker_def().with_ability(Ability::activated(
        vec![Cost::LoyaltyMinusX],
        vec![],
        Effect::gain_life(5),
    ));
    let silence = CardDefinition::enchantment(OracleId::new("test-hush"), "Test Hush", "{0}")
        .with_ability(Ability::Static(
            StaticAbility::cant_be_activated(ObjectFilter::permanent()).only_loyalty_abilities(),
        ));
    let attempt = |s: Scenario| {
        let s = s.permanent(P0, walker.clone()).build();
        let id = s.find_on_battlefield_named(P0, "Test Walker").unwrap();
        apply(
            &s,
            GameAction::activate(P0, id, 1).x(2).build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(attempt(Scenario::new()).is_ok());
    assert!(attempt(Scenario::new().permanent(P1, silence)).is_err());
}

/// Rules 602.2b / 601.2h: "whenever you activate an ability by spending four
/// or more mana to activate it" counts the mana spent: what a cost reduction
/// took off wasn't.
#[test]
fn whether_enough_mana_was_spent_to_activate_an_ability() {
    let watcher = CardDefinition::enchantment(OracleId::new("test-watcher"), "Watcher", "{0}")
        .with_ability(Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::AbilityActivated)
                    .by(Who::You)
                    .with(EventPredicate::ManaSpentAtLeast(4)),
            ),
            vec![],
            Effect::gain_life(10),
        ));
    let life = |cost: &str, tax: Option<&str>| {
        let mut s = Scenario::new()
            .permanent(P0, watcher.clone())
            .permanent(P0, gadget("Gadget", cost))
            .mana(P0, ManaType::Green, 6);
        if let Some(tax) = tax {
            s = s.permanent(P1, pricey(tax));
        }
        let s = s.build();
        let id = s.find_on_battlefield_named(P0, "Gadget").unwrap();
        let s = activate(&s, P0, id, 0, vec![], Payment::from_pool()).unwrap();
        advance_until(&s, |s| s.stack.is_empty()).player(P0).life
    };
    assert_eq!(life("{3}", None), 21);
    assert_eq!(life("{4}", None), 31);
    assert_eq!(life("{3}", Some("{1}")), 31);
}

/// "Sacrifice this artifact: Add {C}."
fn chest() -> CardDefinition {
    CardDefinition::artifact(OracleId::new("test-chest"), "Chest", "{0}").with_ability(
        Ability::Activated(ActivatedAbility {
            mana_ability: true,
            ..ActivatedAbility::new(
                vec![Cost::SacrificeThis],
                vec![],
                Effect::add_mana(ManaType::Colorless),
            )
        }),
    )
}

/// Paid with the mana the Chest gives.
fn with_chest(s: &GameState) -> Payment {
    let chest = s.find_on_battlefield_named(P0, "Chest").unwrap();
    Payment {
        mana_sources: vec![ManaSource::new(chest, 0, None)],
        ..Payment::default()
    }
}

/// "[Cost]: You gain 1 life."
fn gains_one(name: &str, cost: Vec<Cost>) -> CardDefinition {
    CardDefinition::artifact(OracleId::new(name), name, "{0}").with_ability(
        Ability::activated(cost, vec![], Effect::gain_life(1)).with_text("You gain 1 life."),
    )
}

/// "Whenever you activate an ability that isn't a mana ability, if [what],
/// [effect]."
fn activation_watcher(what: EventPredicate, effect: Effect) -> CardDefinition {
    CardDefinition::enchantment(OracleId::new("test-watcher"), "Watcher", "{0}").with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::AbilityActivated)
                    .by(Who::You)
                    .with(what),
            ),
            vec![],
            effect,
        ),
    )
}

/// Rules 602.2b / 701.21a: "if one or more permanents were sacrificed to
/// activate it" looks at the ability's own costs: a permanent sacrificed for
/// the mana that paid them wasn't.
#[test]
fn an_ability_knows_what_was_sacrificed_to_activate_it() {
    let s = Scenario::new()
        .permanent(
            P0,
            activation_watcher(
                EventPredicate::SacrificedToActivate,
                Effect::CopyAbility {
                    target: Objects::TriggeringOther,
                },
            ),
        )
        .permanent(
            P0,
            gains_one(
                "Altar",
                vec![Cost::SacrificeMatching(
                    ObjectFilter::creature().you_control(),
                )],
            ),
        )
        .permanent(
            P0,
            gains_one("Meter", vec![Cost::Mana(ManaCost::parse("{1}").unwrap())]),
        )
        .permanent(P0, chest())
        .battlefield(P0, &[BEAR_CUB])
        .build();
    let on = |name: &str| s.find_on_battlefield_named(P0, name).unwrap();
    let paid = sacrificing(on("Bear Cub"));
    let s2 = activate(&s, P0, on("Altar"), 0, vec![], paid).unwrap();
    assert_eq!(s2.stack.len(), 2);
    assert_eq!(resolve_stack(&s2).player(P0).life, 22, "copied");
    let chest = with_chest(&s);
    let s2 = activate(&s, P0, on("Meter"), 0, vec![], chest).unwrap();
    assert_eq!(s2.stack.len(), 1);
}

/// Rules 118.3b / 119.4: "if life was paid to activate it, you may pay that
/// much life again".
#[test]
fn an_ability_knows_the_life_paid_to_activate_it() {
    let s = Scenario::new()
        .permanent(
            P0,
            activation_watcher(
                EventPredicate::LifePaidToActivate,
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Life {
                        amount: Amount::LifePaidToActivate,
                    },
                    then: Some(Box::new(Effect::CopyAbility {
                        target: Objects::TriggeringOther,
                    })),
                    otherwise: None,
                },
            ),
        )
        .permanent(P0, gains_one("Font", vec![Cost::PayLife(3)]))
        .permanent(P0, gains_one("Lamp", vec![Cost::Tap]))
        .build();
    let on = |name: &str| s.find_on_battlefield_named(P0, name).unwrap();
    let paid = activate(&s, P0, on("Font"), 0, vec![], Payment::default()).unwrap();
    assert_eq!((paid.player(P0).life, paid.stack.len()), (17, 2));
    let again = pay(&resolve_top(&paid), P0, Some(Payment::default()));
    assert_eq!(again.player(P0).life, 14);
    assert_eq!(resolve_stack(&again).player(P0).life, 16);
    let declined = pay(&resolve_top(&paid), P0, None);
    assert_eq!(resolve_stack(&declined).player(P0).life, 18);
    let lamp = activate(&s, P0, on("Lamp"), 0, vec![], Payment::default()).unwrap();
    assert_eq!(lamp.stack.len(), 1);
}

/// Rule 106.3: "if mana from a [permanent] was spent to activate it" looks at
/// the mana's source, one sacrificed for the mana as it last was; a mana
/// ability activated with such mana counts too.
#[test]
fn an_ability_knows_the_sources_of_the_mana_spent_on_it() {
    let filter = CardDefinition::artifact(OracleId::new("test-filter"), "Filter", "{0}")
        .with_ability(Ability::Activated(ActivatedAbility {
            mana_ability: true,
            ..ActivatedAbility::new(
                vec![Cost::Mana(ManaCost::parse("{1}").unwrap())],
                vec![],
                Effect::add_mana(ManaType::Green),
            )
        }));
    let watcher = CardDefinition::enchantment(OracleId::new("test-watcher"), "Watcher", "{0}")
        .with_ability(Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::AbilityActivated)
                    .by(Who::You)
                    .with(EventPredicate::IncludingManaAbilities)
                    .with(EventPredicate::ManaSpentFrom(
                        ObjectFilter::permanent().named("Chest"),
                    )),
            ),
            vec![],
            Effect::draw(1),
        ));
    let s = Scenario::new()
        .permanent(P0, watcher)
        .permanent(
            P0,
            gains_one("Meter", vec![Cost::Mana(ManaCost::parse("{1}").unwrap())]),
        )
        .permanent(P0, chest())
        .permanent(P0, filter)
        .battlefield(P0, &[FOREST])
        .build();
    let on = |name: &str| s.find_on_battlefield_named(P0, name).unwrap();
    let used = |name: &str, payment| activate(&s, P0, on(name), 0, vec![], payment).unwrap();
    assert_eq!(used("Meter", with_chest(&s)).stack.len(), 2);
    assert_eq!(used("Filter", with_chest(&s)).stack.len(), 1);
    let forest = Payment::tap(&[on("Forest")]);
    assert_eq!(used("Meter", forest).stack.len(), 1);
}
