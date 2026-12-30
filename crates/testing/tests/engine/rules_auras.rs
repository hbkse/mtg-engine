//! What an Aura may enchant beyond its enchant ability (rules 303.4a-c,
//! 303.4f, 701.3a-b, 704.5m): "can't be enchanted by other Auras", a
//! restriction on an Aura spell's target as it's cast (601.2c), and
//! attaching an Aura to another permanent it can enchant.

use crate::cards::ids::*;

use crate::common::*;

use mtg_engine::*;

#[test]
fn an_aura_spell_cant_target_a_permanent_that_cant_be_enchanted_by_it() {
    // Rule 303.4a: Consecrate Land's land can't be enchanted by other
    // Auras, so New Horizons can't target it.
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 3)
        .battlefield(P0, &[FOREST])
        .attached(P0, &CONSECRATE_LAND, P0, &FOREST)
        .hand(P0, &[NEW_HORIZONS])
        .build();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &NEW_HORIZONS,
            vec![Target::Object(forest)],
            Payment::from_pool()
        )
        .is_err()
    );
}

#[test]
fn an_aura_already_attached_goes_when_the_permanent_cant_be_enchanted_by_it() {
    // Rules 303.4c / 704.5m: Consecrate Land joins New Horizons on a land;
    // the older Aura goes to its owner's graveyard, Consecrate Land stays.
    let s = Scenario::new()
        .mana(P0, ManaType::White, 1)
        .battlefield(P0, &[FOREST])
        .attached(P0, &NEW_HORIZONS, P0, &FOREST)
        .hand(P0, &[CONSECRATE_LAND])
        .build();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let s = cast(
        &s,
        P0,
        &CONSECRATE_LAND,
        vec![Target::Object(forest)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);

    assert!(s.find_on_battlefield(P0, &NEW_HORIZONS).is_none());
    assert!(s.find_on_battlefield(P0, &CONSECRATE_LAND).is_some());
    assert!(s.has_keyword(forest, Keyword::Indestructible));
}

#[test]
fn an_enchanted_creature_that_cant_be_the_target_of_spells() {
    // Anti-Magic Aura: no spell targets the creature (Auras included);
    // abilities still do.
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &ANTI_MAGIC_AURA, P0, &BEAR_CUB)
        .battlefield(P1, &[FANATICAL_FIREBRAND])
        .hand(P1, &[SHOCK, PACIFISM])
        .build();
    let bear = Target::Object(s.find_on_battlefield(P0, &BEAR_CUB).unwrap());
    let legal = |card: &OracleId| {
        let spell = s.find_in_hand(P1, card).unwrap();
        s.legal_targets(&TargetSpec::creature(), P1, Some(spell))
            .contains(&bear)
    };
    assert!(!legal(&SHOCK));
    assert!(!legal(&PACIFISM));
    let firebrand = s.find_on_battlefield(P1, &FANATICAL_FIREBRAND).unwrap();
    assert!(
        s.legal_targets(&TargetSpec::any_target(), P1, Some(firebrand))
            .contains(&bear)
    );
}

#[test]
fn a_restriction_on_the_target_as_the_aura_is_cast() {
    // Rule 601.2c: Enthralling Hold can't be cast on an untapped creature,
    // only on a tapped one.
    let s = Scenario::new()
        .mana(P0, ManaType::Blue, 5)
        .battlefield(P1, &[BEAR_CUB])
        .battlefield_tapped(P1, &[LLANOWAR_ELVES])
        .hand(P0, &[ENTHRALLING_HOLD])
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let elves = s.find_on_battlefield(P1, &LLANOWAR_ELVES).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &ENTHRALLING_HOLD,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = cast(
        &s,
        P0,
        &ENTHRALLING_HOLD,
        vec![Target::Object(elves)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);

    assert_eq!(s.object(elves).unwrap().controller, P0);
}

#[test]
fn an_aura_moves_to_another_permanent_it_can_enchant() {
    // Rules 701.3a-b: Aura Graft takes Pacifism from its creature and
    // attaches it to another creature, chosen as it resolves.
    let s = Scenario::new()
        .mana(P0, ManaType::Blue, 2)
        .battlefield(P0, &[BEAR_CUB, FOREST])
        .battlefield(P1, &[LLANOWAR_ELVES, FANATICAL_FIREBRAND])
        .attached(P1, &PACIFISM, P0, &BEAR_CUB)
        .hand(P0, &[AURA_GRAFT])
        .build();
    let pacifism = s.find_on_battlefield(P1, &PACIFISM).unwrap();
    let elves = s.find_on_battlefield(P1, &LLANOWAR_ELVES).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let s = cast(
        &s,
        P0,
        &AURA_GRAFT,
        vec![Target::Object(pacifism)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    // Only a creature other than the Bear Cub can be chosen.
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![forest]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose(&s, P0, vec![elves]);

    let aura = s.object(pacifism).unwrap();
    assert_eq!(aura.controller, P0);
    assert_eq!(aura.attached_to, Some(elves));
}

#[test]
fn an_aura_becoming_attached_is_an_event() {
    // Rules 701.3a / 603.2e: Brood Keeper triggers when an Aura spell
    // resolves onto it, and again when Aura Graft moves one onto it.
    let s = Scenario::new()
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Blue, 2)
        .battlefield(P0, &[BROOD_KEEPER, BEAR_CUB])
        .battlefield(P1, &[LLANOWAR_ELVES])
        .attached(P0, &PACIFISM, P1, &LLANOWAR_ELVES)
        .hand(P0, &[PACIFISM, AURA_GRAFT])
        .build();
    let keeper = s.find_on_battlefield(P0, &BROOD_KEEPER).unwrap();
    let dragons = |s: &GameState| {
        s.permanents()
            .filter(|o| o.card.is_token && o.card.name == "Dragon Token")
            .count()
    };
    let s = cast(
        &s,
        P0,
        &PACIFISM,
        vec![Target::Object(keeper)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert_eq!(s.stack.len(), 1, "Brood Keeper triggered");
    let s = resolve_top(&s);
    assert_eq!(dragons(&s), 1);

    let other = s
        .permanents()
        .find(|o| o.card.name == "Pacifism" && o.attached_to != Some(keeper))
        .unwrap()
        .id;
    let s = cast(
        &s,
        P0,
        &AURA_GRAFT,
        vec![Target::Object(other)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = if s.pending.is_some() {
        choose(&s, P0, vec![keeper])
    } else {
        s
    };
    let s = resolve_top(&s);
    assert_eq!(dragons(&s), 2);
}

/// Rules 603.10a / 608.2h: "Whenever an enchanted creature dies, draw a
/// card for each Aura you controlled that was attached to it": the Auras
/// counted as the creature last existed, with who controlled each then
/// (the Auras are new objects in a graveyard by the time it resolves).
#[test]
fn auras_attached_to_a_creature_as_it_last_existed_are_counted() {
    let eidolon = CardDefinition::creature(OracleId::new("test-eidolon"), "Test Eidolon", "{0}", &["Spirit"], 1, 3)
        .with_ability(
            Ability::triggered(
                Trigger::dies(ObjectFilter::creature().enchanted(true)),
                vec![],
                Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: Amount::Quantity {
                        of: Objects::Triggering,
                        what: Quantity::AttachedWhenItLeft(
                            ObjectFilter::permanent().subtype("Aura").you_control(),
                        ),
                    },
                },
            )
            .with_text("Whenever an enchanted creature dies, draw a card for each Aura you controlled that was attached to it."),
        );
    let s = Scenario::new()
        .permanent(P0, eidolon)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .attached(P0, &PACIFISM, P1, &GRIZZLY_BEARS)
        .attached(P0, &PACIFISM, P1, &GRIZZLY_BEARS)
        .attached(P1, &PACIFISM, P1, &GRIZZLY_BEARS)
        .library(P0, &[FOREST, FOREST, FOREST, FOREST])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let mut s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.player(P0).hand.len(), 2, "the two Auras P0 controlled");
}

/// Rule 303.4f: "Return any number of Aura cards from your graveyard to the
/// battlefield attached to creatures you control": each Aura, entering with
/// the others, is attached to a creature its controller chooses among those
/// they control (`attached_to: Matching(..)` for an Aura).
#[test]
fn auras_put_onto_the_battlefield_attached_to_a_chosen_creature_among_a_filter() {
    let herald = CardDefinition::sorcery(OracleId::new("test-herald"), "Test Herald", "{0}").spell(
        vec![],
        Effect::seq(vec![
            Effect::choose_any_number(
                PlayerRef::Controller,
                ObjectFilter::card_in_graveyard().you_own().subtype("Aura"),
            )
            .named("chosen"),
            Effect::PutOntoBattlefield {
                what: Objects::named("chosen"),
                owner_controls: false,
                tapped: false,
                counters: vec![],
                under: None,
                attached_to: Some(Objects::Matching(ObjectFilter::creature().you_control())),
            },
        ]),
    );
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, BEAR_CUB])
        .battlefield(P1, &[LLANOWAR_ELVES])
        .graveyard(P0, &[PACIFISM, PACIFISM])
        .card_in_hand(P0, herald)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let elves = s.find_on_battlefield(P1, &LLANOWAR_ELVES).unwrap();
    let card = s.find_in_hand_named(P0, "Test Herald").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    let auras = s.player(P0).graveyard.clone();
    let mut s = choose(&s, P0, auras);
    let mut hosts = vec![bears, cub];
    while let Some(Decision::ChooseEnchanted { candidates, .. }) = s.pending.clone() {
        assert!(!candidates.contains(&elves), "only creatures you control");
        assert!(candidates.contains(&bears) && candidates.contains(&cub));
        s = choose(&s, P0, vec![hosts.remove(0)]);
    }
    assert!(hosts.is_empty(), "asked for each Aura");
    let attached: Vec<Option<ObjectId>> = s
        .permanents()
        .filter(|o| o.card.name == "Pacifism")
        .map(|o| o.attached_to)
        .collect();
    assert_eq!(attached.len(), 2);
    assert!(attached.contains(&Some(bears)) && attached.contains(&Some(cub)));
}

/// Rule 303.4g: with no creature of the filter to enchant, the Aura stays
/// in the graveyard.
#[test]
fn an_aura_with_nothing_of_the_filter_to_enchant_stays() {
    let herald = CardDefinition::sorcery(OracleId::new("test-herald"), "Test Herald", "{0}").spell(
        vec![],
        Effect::PutOntoBattlefield {
            what: Objects::Matching(ObjectFilter::card_in_graveyard().you_own().subtype("Aura")),
            owner_controls: false,
            tapped: false,
            counters: vec![],
            under: None,
            attached_to: Some(Objects::Matching(ObjectFilter::creature().you_control())),
        },
    );
    let s = Scenario::new()
        .battlefield(P1, &[LLANOWAR_ELVES])
        .graveyard(P0, &[PACIFISM])
        .card_in_hand(P0, herald)
        .build();
    let card = s.find_in_hand_named(P0, "Test Herald").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    assert!(s.pending.is_none());
    assert!(s.find_in_graveyard(P0, &PACIFISM).is_some());
}

/// Rules 400.7f / 603.6e: an Aura's "when enchanted creature dies, return
/// this card to its owner's hand" finds the Aura card only in its owner's
/// graveyard: exiled instead (Leyline of the Void), it stays in exile
/// (Angelic Destiny's ruling).
#[test]
fn an_aura_ability_finds_the_aura_only_in_its_owners_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, LEYLINE_OF_THE_VOID])
        .attached(P1, &ANGELIC_DESTINY, P0, &BEAR_CUB)
        .counters(P0, &BEAR_CUB, CounterKind::MinusOneMinusOne, 6)
        .build();
    let s = apply(&s, GameAction::pass(P0), &ApplyFlags::NONE).unwrap();
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert!(
        s.exile
            .iter()
            .any(|o| s.object(*o).unwrap().card.name == "Angelic Destiny")
    );
    assert_eq!(s.stack.len(), 1, "Angelic Destiny's dies trigger");
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P1, &ANGELIC_DESTINY).is_none());
    assert!(
        s.exile
            .iter()
            .any(|o| s.object(*o).unwrap().card.name == "Angelic Destiny")
    );
}

/// "Return all creature and Aura cards from your graveyard to the
/// battlefield" (Open the Vaults' shape).
fn vaults() -> CardDefinition {
    CardDefinition::sorcery(OracleId::new("test-vaults"), "Test Vaults", "{0}").spell(
        vec![],
        Effect::PutOntoBattlefield {
            what: Objects::Matching(
                ObjectFilter::card_in_graveyard()
                    .you_own()
                    .any_type(&[CardType::Creature, CardType::Enchantment]),
            ),
            owner_controls: true,
            tapped: false,
            counters: vec![],
            under: None,
            attached_to: None,
        },
    )
}

/// Rule 303.4f: an Aura put onto the battlefield chooses what it enchants
/// as it enters, so not a creature entering at the same time (Open the
/// Vaults' ruling): the creature already there is the only choice.
#[test]
fn an_aura_cant_enchant_a_creature_entering_with_it() {
    for order in [[GRIZZLY_BEARS, PACIFISM], [PACIFISM, GRIZZLY_BEARS]] {
        let s = Scenario::new()
            .battlefield(P0, &[BEAR_CUB])
            .graveyard(P0, &order)
            .card_in_hand(P0, vaults())
            .build();
        let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
        let card = s.find_in_hand_named(P0, "Test Vaults").unwrap();
        let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
        assert!(s.pending.is_none(), "one choice: {:?}", s.pending);
        let pacifism = s.find_on_battlefield(P0, &PACIFISM).unwrap();
        assert_eq!(s.object(pacifism).unwrap().attached_to, Some(cub));
    }
}

/// Rules 303.4f / 303.4g: with only a creature entering at the same time to
/// enchant, the Aura has nothing to enchant and stays in the graveyard.
#[test]
fn an_aura_whose_only_choice_enters_with_it_stays() {
    for order in [[GRIZZLY_BEARS, PACIFISM], [PACIFISM, GRIZZLY_BEARS]] {
        let s = Scenario::new()
            .graveyard(P0, &order)
            .card_in_hand(P0, vaults())
            .build();
        let card = s.find_in_hand_named(P0, "Test Vaults").unwrap();
        let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
        assert!(s.pending.is_none(), "{:?}", s.pending);
        assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
        assert!(s.find_in_graveyard(P0, &PACIFISM).is_some());
    }
}

/// "Each player chooses one of the exiled cards and puts it onto the
/// battlefield ... until all have been chosen", choosing only cards that
/// could legally be put onto the battlefield (rule 303.4g; Thieves'
/// Auction's ruling): an Aura with nothing to enchant can't be chosen and
/// stays exiled, and the process ends.
fn auction() -> CardDefinition {
    let left = |p: ControllerFilter| ObjectFilter::card_in_exile().could_enter_battlefield(p);
    CardDefinition::sorcery(OracleId::new("test-auction"), "Test Auction", "{0}").spell(
        vec![],
        Effect::RepeatWhile {
            effect: Box::new(Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::seq(vec![
                    Effect::ChooseObjects {
                        chooser: PlayerRef::ThatPlayer,
                        filter: left(ControllerFilter::ThatPlayer),
                        count: Amount::Fixed(1),
                        add_to_chosen: false,
                        per_type: false,
                        up_to: false,
                        together: vec![],
                    }
                    .named("chosen"),
                    Effect::PutOntoBattlefield {
                        what: Objects::named("chosen"),
                        owner_controls: false,
                        under: Some(PlayerRef::ThatPlayer),
                        attached_to: None,
                        tapped: true,
                        counters: vec![],
                    },
                ])),
            }),
            condition: Condition::AmountAtLeast {
                amount: Amount::Aggregate {
                    over: Objects::Matching(left(ControllerFilter::Any)),
                    what: Aggregate::Count,
                },
                n: 1,
            },
        },
    )
}

#[test]
fn an_aura_with_nothing_to_enchant_cant_be_chosen_to_enter() {
    let s = Scenario::new()
        .exile(P0, &[PACIFISM, FOREST])
        .card_in_hand(P0, auction())
        .build();
    let card = s.find_in_hand_named(P0, "Test Auction").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    assert!(s.pending.is_none(), "{:?}", s.pending);
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
    assert!(
        s.exile
            .iter()
            .any(|id| s.object(*id).unwrap().card.name == "Pacifism")
    );
}

/// The Aura becomes choosable once a creature it could enchant is on the
/// battlefield.
#[test]
fn an_aura_is_chosen_once_it_has_something_to_enchant() {
    let s = Scenario::new()
        .exile(P0, &[PACIFISM, GRIZZLY_BEARS])
        .card_in_hand(P0, auction())
        .build();
    let card = s.find_in_hand_named(P0, "Test Auction").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    assert!(s.pending.is_none(), "{:?}", s.pending);
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let pacifism = s
        .permanents()
        .find(|o| o.card.name == "Pacifism")
        .expect("Pacifism entered");
    assert_eq!(pacifism.controller, P1);
    assert_eq!(pacifism.attached_to, Some(bears));
    assert!(s.exile.is_empty());
}

fn test_form() -> CardDefinition {
    CardDefinition::enchantment(OracleId::new("test-form"), "Test Form", "{1}{W}")
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![],
                Effect::seq(vec![
                    Effect::Continuous {
                        what: Objects::This,
                        kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                            add_subtypes: vec!["Aura".into()],
                            add_abilities: vec![Ability::Enchant(ObjectFilter::creature())],
                            ..Default::default()
                        }),
                        until_end_of_turn: false,
                    },
                    Effect::manifest_top(1).named("manifested"),
                    Effect::Attach {
                        what: Objects::This,
                        to: Objects::named("manifested"),
                    },
                ]),
            )
            .with_text("When this enchantment enters, it becomes an Aura with enchant creature."),
        )
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(Ability::Keyword(Keyword::Flying)),
        }))
}

/// Rules 205.1a, 303.4, 701.3a: an enchantment that "becomes an Aura with
/// enchant creature" is attached to the creature it manifests and grants it
/// its ability; with no card to manifest it isn't attached, and as an Aura
/// attached to nothing it's put into its owner's graveyard (704.5m).
#[test]
fn rule_303_4_an_enchantment_that_becomes_an_aura() {
    let s = Scenario::new()
        .card_in_hand(P0, test_form())
        .library(P0, &[FOREST])
        .mana(P0, ManaType::White, 2)
        .build();
    let card = s.find_in_hand_named(P0, "Test Form").unwrap();
    let s = resolve_top(&resolve_top(
        &cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap(),
    ));
    let form = s.find_on_battlefield_named(P0, "Test Form").unwrap();
    let creature = s.object(form).unwrap().attached_to.expect("attached");
    assert!(s.object(creature).unwrap().face_down, "the manifested card");
    assert!(s.has_keyword(creature, Keyword::Flying));
    assert!(
        s.characteristics(form)
            .unwrap()
            .subtypes
            .iter()
            .any(|t| t == "Aura")
    );
    // An empty library: nothing to attach to.
    let s = Scenario::new()
        .card_in_hand(P0, test_form())
        .mana(P0, ManaType::White, 2)
        .build();
    let card = s.find_in_hand_named(P0, "Test Form").unwrap();
    let s = resolve_top(&resolve_top(
        &cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap(),
    ));
    assert!(s.find_in_graveyard_named(P0, "Test Form").is_some());
}

/// "Search your library for a Curse card, put it onto the battlefield
/// attached to target player, then shuffle" (Bitterheart Witch).
fn curse_call() -> CardDefinition {
    CardDefinition::sorcery(OracleId::new("test-curse-call"), "Curse Call", "{B}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            Effect::Search {
                shuffle: true,
                filter: ObjectFilter::card_in_library().subtype("Curse"),
                max: Amount::Fixed(1),
                together: vec![],
                destination: mtg_engine::effect::CardDestination::Stay,
            }
            .named("found"),
            Effect::put_onto_battlefield_attached_to_player(
                Objects::named("found"),
                PlayerRef::Target(0),
            ),
        ]),
    )
}

/// Rules 303.4f / 702.5d: an Aura with "enchant player" put onto the
/// battlefield attached to a player enchants that player; nothing targets
/// it and it isn't cast.
#[test]
fn rule_303_4f_aura_put_onto_the_battlefield_attached_to_a_player() {
    let s = Scenario::new()
        .card_in_hand(P0, curse_call())
        .library(P0, &[TRESPASSERS_CURSE, GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 1)
        .build();
    let card = s.find_in_hand_named(P0, "Curse Call").unwrap();
    let s = resolve_top(
        &cast_from(&s, P0, card, vec![Target::Player(P1)], Payment::from_pool()).unwrap(),
    );
    let curse = s.player(P0).library[0];
    let s = choose(&s, P0, vec![curse]);
    let curse = s.find_on_battlefield(P0, &TRESPASSERS_CURSE).unwrap();
    let o = s.object(curse).unwrap();
    assert_eq!(o.attached_to_player, Some(P1));
    assert_eq!(o.controller, P0);
    assert_eq!(s.player(P0).library.len(), 1);
}

fn test_umbra(name: &str, umbra: bool) -> CardDefinition {
    let aura = CardDefinition::aura(
        OracleId::new(format!("test-{name}")),
        name,
        "{0}",
        ObjectFilter::creature(),
    );
    if umbra {
        aura.with_ability(Ability::umbra_armor())
    } else {
        aura
    }
}

fn test_doom() -> CardDefinition {
    CardDefinition::instant(OracleId::new("test-doom"), "Test Doom", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::Destroy(Objects::Target(0)),
    )
}

fn test_giant() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-giant"),
        "Test Giant",
        "{0}",
        &["Giant"],
        4,
        4,
    )
}

/// Casts the named runtime card from P0's hand with `targets`, and
/// resolves it.
fn cast_named(s: &GameState, name: &str, targets: Vec<Target>) -> GameState {
    let card = s.find_in_hand_named(P0, name).unwrap();
    resolve_top(&cast_from(s, P0, card, targets, Payment::from_pool()).unwrap())
}

/// Rule 702.89a: "If enchanted permanent would be destroyed, instead
/// remove all damage marked on it and destroy this Aura": the creature
/// stays with no damage marked; the Aura is destroyed instead.
#[test]
fn rule_702_89a_umbra_armor_destroys_the_aura_instead() {
    let s = Scenario::new()
        .permanent(P0, test_giant())
        .card_in_hand(P0, test_umbra("Umbra", true))
        .card_in_hand(P0, test_doom())
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let giant = s.find_on_battlefield_named(P0, "Test Giant").unwrap();
    let s = cast_named(&s, "Umbra", vec![Target::Object(giant)]);
    let umbra = s.find_on_battlefield_named(P0, "Umbra").unwrap();
    let bolt = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            bolt,
            vec![Target::Object(giant)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.object(giant).unwrap().damage, 3);
    let s = cast_named(&s, "Test Doom", vec![Target::Object(giant)]);
    assert!(s.object(giant).is_some_and(|o| o.is_on_battlefield()));
    assert_eq!(s.object(giant).unwrap().damage, 0, "its damage is removed");
    assert!(s.object(umbra).is_none(), "the Aura is destroyed");
    assert!(s.find_in_graveyard_named(P0, "Umbra").is_some());
}

/// Rules 704.3 / 702.89a: an umbra destroyed instead of a creature with
/// lethal damage is something state-based actions did, so they're checked
/// again: a token umbra ceases to exist (704.5d), and a creature with no
/// toughness but the umbra's goes to the graveyard (704.5f).
#[test]
fn rule_704_3_state_based_actions_are_checked_again_after_an_umbra() {
    for (toughness, token) in [(1, true), (0, false)] {
        let mut umbra =
            test_umbra("Umbra", true).with_ability(Ability::anthem(ObjectFilter::attached(), 0, 2));
        umbra.is_token = token;
        let body = CardDefinition::creature(
            OracleId::new("test-body"),
            "Test Body",
            "{0}",
            &["Spirit"],
            1,
            toughness,
        );
        let s = Scenario::new()
            .permanent(P0, body)
            .permanent(P0, umbra)
            .hand(P0, &[LIGHTNING_BOLT])
            .mana(P0, ManaType::Red, 1)
            .build();
        let (body, umbra) = (s.battlefield[0], s.battlefield[1]);
        let mut s = s;
        s.object_mut(umbra).unwrap().attached_to = Some(body);
        let bolt = vec![Target::Object(body)];
        let s = resolve_top(&cast(&s, P0, &LIGHTNING_BOLT, bolt, Payment::from_pool()));
        let left = |name: &str| s.find_in_graveyard_named(P0, name).is_some();
        assert_eq!(left("Umbra"), !token);
        assert_eq!(left("Test Body"), toughness == 0);
        assert_eq!(s.object(body).is_some(), toughness > 0);
    }
}

/// Rules 702.89a / 613.1f: umbra armor granted ("Auras attached to
/// permanents you control have umbra armor") works like printed umbra armor;
/// `KeywordAbility::UmbraArmor` finds it.
#[test]
fn rule_702_89a_granted_umbra_armor() {
    let mystic = CardDefinition::creature(
        OracleId::new("test-mystic"),
        "Test Mystic",
        "{0}",
        &["Human"],
        1,
        1,
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::permanent()
            .subtype("Aura")
            .attached_to(ObjectFilter::permanent().you_control()),
        ability: Box::new(Ability::umbra_armor()),
    }));
    let s = Scenario::new()
        .permanent(P0, test_giant())
        .permanent(P0, mystic)
        .card_in_hand(P0, test_umbra("Plain Aura", false))
        .card_in_hand(P0, test_doom())
        .build();
    let giant = s.find_on_battlefield_named(P0, "Test Giant").unwrap();
    let s = cast_named(&s, "Plain Aura", vec![Target::Object(giant)]);
    let aura = s.find_on_battlefield_named(P0, "Plain Aura").unwrap();
    assert!(
        s.characteristics(aura)
            .unwrap()
            .abilities
            .iter()
            .any(|a| KeywordAbility::UmbraArmor.is(a))
    );
    let s = cast_named(&s, "Test Doom", vec![Target::Object(giant)]);
    assert!(s.object(giant).is_some_and(|o| o.is_on_battlefield()));
    assert!(s.object(aura).is_none());
}

/// Rule 108.3: "enchanted creature deals 1 damage to its owner" (Enslave):
/// the owner of the enchanted creature, not its controller, once the Aura
/// has taken control of it.
#[test]
fn rule_108_3_the_owner_of_the_enchanted_creature() {
    let aura = CardDefinition::aura(
        OracleId::new("test-thrall"),
        "Test Thrall",
        "{0}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::GainControlOfAttached))
    .with_ability(
        Ability::activated(
            vec![Cost::Mana(ManaCost::parse("{0}").unwrap())],
            vec![],
            Effect::DealDamage {
                from: Objects::Attached,
                to: DamageTo::Players(PlayerRef::OwnerOfAttached),
                amount: Amount::Fixed(1),
            },
        )
        .with_text("{0}: Enchanted creature deals 1 damage to its owner."),
    );
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .card_in_hand(P0, aura)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let card = s.find_in_hand_named(P0, "Test Thrall").unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            card,
            vec![Target::Object(bears)],
            Payment::default(),
        )
        .unwrap(),
    );
    let bears = s
        .find_on_battlefield(P0, &GRIZZLY_BEARS)
        .expect("controlled by the Aura's controller");
    let thrall = s.find_on_battlefield_named(P0, "Test Thrall").unwrap();
    let index = ability_index(&s, thrall, "{0}: Enchanted");
    let s = resolve_top(&activate(&s, P0, thrall, index, vec![], Payment::default()).unwrap());
    assert_eq!(s.player(P1).life, 19, "its owner");
    assert_eq!(s.player(P0).life, 20);
    let _ = bears;
}

/// Rules 702.5a / 303.4a / 608.2h: "an Aura card that could enchant it"
/// (Auratouched Mage): Pacifism (enchant creature) could enchant a
/// creature, Wild Growth (enchant land) couldn't, and a creature card is no
/// Aura; once the creature has left the battlefield, it's judged as it last
/// existed there.
#[test]
fn rule_702_5a_an_aura_card_that_could_enchant_an_object() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .library(P0, &[PACIFISM, WILD_GROWTH, HILL_GIANT])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let pacifism = s
        .player(P0)
        .library
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.oracle_id.as_ref() == Some(&PACIFISM));
    let filter = ObjectFilter::card_in_library().could_enchant(ObjectFilter::attached_self());
    assert_eq!(
        s.objects_matching(&filter, P0, Some(bears)),
        vec![pacifism.unwrap()]
    );
    let lands = ObjectFilter::card_in_library()
        .could_enchant(ObjectFilter::permanent().with_type(CardType::Land));
    assert!(
        s.objects_matching(&lands, P0, Some(bears)).is_empty(),
        "no land to enchant"
    );
    let gone = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(gone.object(bears).is_none());
    assert_eq!(
        gone.objects_matching(&filter, P0, Some(bears)),
        vec![pacifism.unwrap()],
        "as it last existed"
    );
}

/// "Attach all Auras enchanting target permanent to another permanent with
/// the same controller" (Glamer Spinners), as an instant.
fn spinners() -> CardDefinition {
    let auras_on_target = || {
        ObjectFilter::permanent()
            .subtype("Aura")
            .attached_to(ObjectFilter::permanent().with(Predicate::IsTarget(0)))
    };
    CardDefinition::instant(OracleId::new("test-spinners"), "Test Spinners", "{0}").spell(
        vec![TargetSpec::permanent()],
        Effect::seq(vec![
            Effect::choose_objects(
                PlayerRef::Controller,
                ObjectFilter::permanent()
                    .controlled_by_target_or_its_controller(0)
                    .other_than_target(0)
                    .attachable_by_all(Objects::Matching(auras_on_target())),
                1,
            )
            .named("chosen"),
            Effect::Attach {
                what: Objects::Matching(auras_on_target()),
                to: Objects::named("chosen"),
            },
        ]),
    )
}

/// Rules 701.3a-b / 303.4: "another permanent" the Auras move to must be
/// one every one of them can enchant: with Pacifism (enchant creature) and
/// Elemental Resonance (enchant permanent) on Grizzly Bears, Hill Giant or
/// Bear Cub can be chosen, the Forest can't; both Auras move.
#[test]
fn rule_701_3a_a_permanent_every_aura_can_enchant() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT, BEAR_CUB, FOREST])
        .attached(P1, &PACIFISM, P1, &GRIZZLY_BEARS)
        .attached(P1, &ELEMENTAL_RESONANCE, P1, &GRIZZLY_BEARS)
        .card_in_hand(P0, spinners())
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let card = s.find_in_hand_named(P0, "Test Spinners").unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            card,
            vec![Target::Object(bears)],
            Payment::default(),
        )
        .unwrap(),
    );
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseObjects { candidates, .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected the choice, got {:?}", s.pending);
    };
    assert_eq!(
        candidates,
        vec![giant, cub],
        "the creatures, not the Forest"
    );
    let s = choose(&s, P0, vec![giant]);
    for aura in [&PACIFISM, &ELEMENTAL_RESONANCE] {
        let aura = s.find_on_battlefield(P1, aura).unwrap();
        assert_eq!(s.object(aura).unwrap().attached_to, Some(giant));
    }
}

/// Rule 702.16n: protection that "doesn't remove this Aura" keeps the Aura
/// that grants it, not the other Auras of that quality.
#[test]
fn rule_702_16n_protection_keeps_only_the_aura_granting_it() {
    let white = || ObjectFilter::in_zone(FilterZone::Any).color(Color::White);
    let blessing = |keeps: ObjectFilter| {
        CardDefinition::aura(
            OracleId::new("test-blessing"),
            "Blessing",
            "{W}",
            ObjectFilter::creature(),
        )
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(Ability::ProtectionKeepingAuras {
                from: white(),
                keeps,
            }),
        }))
    };
    let plain = CardDefinition::aura(
        OracleId::new("test-plain-aura"),
        "Plain Aura",
        "{W}",
        ObjectFilter::creature(),
    );
    for (keeps, others_stay) in [
        (ObjectFilter::attached_self(), false),
        (ObjectFilter::in_zone(FilterZone::Any).subtype("Aura"), true),
    ] {
        let s = Scenario::new()
            .battlefield(P0, &[BEAR_CUB])
            .card_in_hand(P0, plain.clone())
            .card_in_hand(P0, blessing(keeps))
            .mana(P0, ManaType::White, 2)
            .build();
        let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
        let cast = |s: &GameState, name: &str| {
            let card = s.find_in_hand_named(P0, name).unwrap();
            resolve_top(
                &cast_from(
                    s,
                    P0,
                    card,
                    vec![Target::Object(bear)],
                    Payment::from_pool(),
                )
                .unwrap(),
            )
        };
        let s = cast(&cast(&s, "Plain Aura"), "Blessing");
        assert!(s.find_on_battlefield_named(P0, "Blessing").is_some());
        assert_eq!(
            s.find_on_battlefield_named(P0, "Plain Aura").is_some(),
            others_stay
        );
    }
}

/// Rules 303.4a / 704.5m: an Aura with "enchant creature card in a
/// graveyard" enters attached to that card and stays, protection from it
/// notwithstanding (113.6), until the card leaves the graveyard.
#[test]
fn rule_303_4a_an_aura_enchants_a_card_in_a_graveyard() {
    let cards = || ObjectFilter::card_in_graveyard().with_type(CardType::Creature);
    let grave = CardDefinition::aura(OracleId::new("grave-aura"), "Grave Aura", "{0}", cards());
    let knight = CardDefinition::creature(OracleId::new("kn"), "Kn", "{1}", &["Knight"], 2, 2)
        .with_ability(Ability::ProtectionFrom(ObjectFilter::permanent()));
    let fetch = CardDefinition::sorcery(OracleId::new("fetch"), "Fetch", "{0}").spell(
        vec![TargetSpec::object(cards())],
        Effect::ReturnToHand(Objects::Target(0)),
    );
    let s = Scenario::new()
        .card_in_hand(P0, grave)
        .card_in_hand(P0, fetch)
        .card_in_graveyard(P1, knight)
        .build();
    let card = s.player(P1).graveyard[0];
    let cast = |s: &GameState, name: &str| {
        let spell = s.find_in_hand_named(P0, name).unwrap();
        let on = vec![Target::Object(card)];
        resolve_top(&cast_from(s, P0, spell, on, Payment::default()).unwrap())
    };
    let s = cast(&s, "Grave Aura");
    let aura = s.find_on_battlefield_named(P0, "Grave Aura").unwrap();
    assert_eq!(s.object(aura).unwrap().attached_to, Some(card));
    let s = cast(&s, "Fetch");
    assert!(s.object(aura).is_none());
}

/// Rules 603.7a / 608.2k: "at the beginning of the upkeep of enchanted
/// creature's controller, destroy that creature" is about the creature
/// enchanted as it triggers, wherever the Aura is by the time it resolves.
#[test]
fn that_creature_is_the_one_enchanted_as_the_step_began() {
    let doom = CardDefinition::aura(
        OracleId::new("test-doom"),
        "Test Doom",
        "{0}",
        ObjectFilter::creature(),
    )
    .with_ability(
        Ability::triggered(
            Trigger::step_begins_of(Step::Upkeep, PlayerRef::ControllerOfAttached),
            vec![],
            Effect::Destroy(Objects::Triggering),
        )
        .with_text("At the beginning of the upkeep of enchanted creature's controller, destroy that creature."),
    );
    let doom_id = OracleId::new("test-doom");
    let mover = CardDefinition::instant(OracleId::new("test-mover"), "Mover", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::Attach {
            what: Objects::Matching(ObjectFilter::permanent().subtype("Aura")),
            to: Objects::Target(0),
        },
    );
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .card_in_hand(P0, doom)
        .card_in_hand(P1, mover)
        .unknown_library(P1, 5)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let doom = s.player(P0).hand[0];
    let at = vec![Target::Object(bears)];
    let s = resolve_top(&cast_from(&s, P0, doom, at, Payment::default()).unwrap());
    let s = advance_until(&s, |s| s.turn.number == 2 && !s.stack.is_empty());
    let mover = s.player(P1).hand[0];
    let at = vec![Target::Object(giant)];
    let s = resolve_top(&cast_from(&s, P1, mover, at, Payment::default()).unwrap());
    let aura = s.find_on_battlefield(P0, &doom_id).unwrap();
    assert_eq!(s.object(aura).unwrap().attached_to, Some(giant));
    let s = resolve_top(&s);
    assert!(
        s.object(bears).is_none(),
        "it was enchanted as it triggered"
    );
    assert!(s.object(giant).is_some());
}

/// Rules 303.4e / 613.10: "enchanted creature's controller can't cast
/// creature spells" stops that player, and nobody else.
#[test]
fn the_enchanted_creatures_controller_cant_cast_creatures() {
    let brand = CardDefinition::aura(
        OracleId::new("test-brand"),
        "Test Brand",
        "{0}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::ForPlayers {
        players: ControllerFilter::ControllerOfAttached,
        ability: Box::new(StaticAbility::CantCast {
            spells: ObjectFilter::spell().with_type(CardType::Creature),
            casters: Who::You,
        }),
    }));
    for (enchanted, allowed) in [(P0, false), (P1, true)] {
        let mut s = Scenario::new()
            .permanent(P1, brand.clone())
            .battlefield(enchanted, &[HILL_GIANT])
            .hand(P0, &[BEAR_CUB])
            .mana(P0, ManaType::Green, 2)
            .build();
        let host = s.find_on_battlefield(enchanted, &HILL_GIANT).unwrap();
        let aura = s.find_on_battlefield_named(P1, "Test Brand").unwrap();
        s.object_mut(aura).unwrap().attached_to = Some(host);
        let cub = try_cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool());
        assert_eq!(cub.is_ok(), allowed);
    }
}

/// Rules 303.4c / 704.5m: "can't be enchanted. This effect doesn't remove
/// Auras already attached": one attached stays, no other can come.
#[test]
fn an_effect_can_keep_new_auras_off_without_removing_those_there() {
    let wards = |keeps_attached| {
        CardDefinition::enchantment(OracleId::new("test-wards"), "Wards", "{0}").with_ability(
            Ability::Static(StaticAbility::CantBeEnchanted {
                filter: ObjectFilter::permanent().with_type(CardType::Land),
                by: ObjectFilter::in_zone(FilterZone::Any),
                keeps_attached,
            }),
        )
    };
    for keeps in [true, false] {
        let s = Scenario::new()
            .mana(P0, ManaType::Green, 3)
            .battlefield(P0, &[FOREST])
            .attached(P0, &CONSECRATE_LAND, P0, &FOREST)
            .permanent(P1, wards(keeps))
            .hand(P0, &[NEW_HORIZONS])
            .build();
        let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
        assert!(
            try_cast(
                &s,
                P0,
                &NEW_HORIZONS,
                vec![Target::Object(forest)],
                Payment::from_pool()
            )
            .is_err()
        );
        let s = act(&s, GameAction::pass(P0));
        assert_eq!(s.find_on_battlefield(P0, &CONSECRATE_LAND).is_some(), keeps);
    }
}

/// Rules 303.4f-g: an Aura returned "as a non-Aura enchantment" that loses
/// its enchant ability needs nothing to enchant.
#[test]
fn an_aura_returned_as_a_plain_enchantment_enters() {
    let aura = CardDefinition::aura(
        OracleId::new("test-aura"),
        "Drifter",
        "{1}",
        ObjectFilter::creature(),
    );
    let back = CardDefinition::sorcery(OracleId::new("test-back"), "Back", "{0}").spell(
        vec![TargetSpec::object(
            ObjectFilter::card_in_graveyard().subtype("Aura"),
        )],
        Effect::seq(vec![
            Effect::EntersWith {
                what: Objects::Target(0),
                changes: CharacteristicChanges {
                    lose_subtypes: vec!["Aura".into()],
                    lose_abilities: vec![Ability::Enchant(ObjectFilter::creature())],
                    ..Default::default()
                },
            },
            Effect::put_onto_battlefield(Objects::Target(0)),
        ]),
    );
    let s = Scenario::new()
        .card_in_graveyard(P0, aura)
        .card_in_hand(P0, back)
        .build();
    let card = Target::Object(s.player(P0).graveyard[0]);
    let back = OracleId::new("test-back");
    let s = resolve_stack(&cast(&s, P0, &back, vec![card], Payment::default()));
    let log: Vec<String> = s.log.iter().map(|l| l.render()).collect();
    assert!(
        s.find_on_battlefield_named(P0, "Drifter").is_some(),
        "{log:#?}"
    );
}

/// A Curse: "Enchant player".
fn test_curse(name: &str, enchant: ControllerFilter) -> CardDefinition {
    CardDefinition::aura_enchanting_player(
        OracleId::new(format!("test-{name}")),
        name,
        "{0}",
        enchant,
    )
}

fn curse_sorcery(targets: Vec<TargetSpec>, effect: Effect) -> CardDefinition {
    CardDefinition::sorcery(OracleId::new("test-hex"), "Test Hex", "{0}").spell(targets, effect)
}

fn enchanted_player(s: &GameState, name: &str) -> Option<PlayerId> {
    let id = s.find_on_battlefield_named(P0, name)?;
    s.object(id).unwrap().attached_to_player
}

/// Rules 303.4f / 303.7 / 702.5d: "create a ... Curse token attached to
/// target opponent": nobody chooses, and one that can't enchant that player
/// isn't created (303.4i).
#[test]
fn a_token_is_created_attached_to_a_player() {
    let created = |enchant, target| {
        let token = CardDefinition {
            is_token: true,
            ..test_curse("Hexed", enchant)
        };
        let make = Effect::create_tokens(token, 1).attached_to_player(PlayerRef::Target(0));
        let s = Scenario::new()
            .card_in_hand(P0, curse_sorcery(vec![TargetSpec::player()], make))
            .build();
        let s = cast_named(&s, "Test Hex", vec![Target::Player(target)]);
        assert!(s.pending.is_none());
        enchanted_player(&s, "Hexed")
    };
    let all = [
        created(ControllerFilter::Any, P1),
        created(ControllerFilter::Any, P0),
        created(ControllerFilter::Opponent, P0),
    ];
    assert_eq!(all, [Some(P1), Some(P0), None]);
}

/// Rule 303.4f: an Aura that enchants players entering without being cast,
/// a token copy of one included, enchants the player its controller chooses;
/// with one it can enchant, nobody is asked.
#[test]
fn an_aura_that_enchants_players_entering_uncast_enchants_a_chosen_player() {
    let raise = Effect::put_onto_battlefield(Objects::Target(0));
    let in_graveyard = TargetSpec::object(ObjectFilter::card_in_graveyard());
    let raised = |enchant| {
        let s = Scenario::new()
            .card_in_hand(P0, curse_sorcery(vec![in_graveyard.clone()], raise.clone()))
            .card_in_graveyard(P0, test_curse("Hexed", enchant))
            .build();
        let curse = s.find_in_graveyard_named(P0, "Hexed").unwrap();
        cast_named(&s, "Test Hex", vec![Target::Object(curse)])
    };
    let only = raised(ControllerFilter::Opponent);
    assert_eq!(enchanted_player(&only, "Hexed"), Some(P1));
    let asked = raised(ControllerFilter::Any);
    for (i, p) in [P0, P1].into_iter().enumerate() {
        assert_eq!(enchanted_player(&option(&asked, P0, i), "Hexed"), Some(p));
    }

    let copy = Effect::CreateTokenCopies {
        tapped: false,
        attached_to: None,
        of: Objects::Target(0),
        count: 1.into(),
        extra: vec![],
        extra_subtypes: vec![],
        player: None,
        except: Default::default(),
    };
    let s = Scenario::new()
        .card_in_hand(
            P0,
            curse_sorcery(vec![TargetSpec::object(ObjectFilter::permanent())], copy),
        )
        .permanent(P0, test_curse("Hexed", ControllerFilter::Any))
        .build();
    let curse = s.find_on_battlefield_named(P0, "Hexed").unwrap();
    let mut s = s;
    s.object_mut(curse).unwrap().attached_to_player = Some(P1);
    let s = option(
        &cast_named(&s, "Test Hex", vec![Target::Object(curse)]),
        P0,
        0,
    );
    let copy = s.permanents().find(|o| o.card.is_token).unwrap();
    assert_eq!(copy.attached_to_player, Some(P0));
}

/// Rules 701.3a / 303.4j: "for each Aura attached to you, attach it to an
/// opponent": each that can enchant them; the others stay.
#[test]
fn auras_attached_to_a_player_are_attached_to_another() {
    let away = Effect::AttachToThatPlayer {
        what: Objects::Matching(
            ObjectFilter::permanent()
                .subtype("Aura")
                .with(Predicate::AttachedToPlayer(ControllerFilter::You)),
        ),
        player: PlayerRef::EachOpponent,
    };
    let mut s = Scenario::new()
        .card_in_hand(P0, curse_sorcery(vec![], away))
        .permanent(P0, test_curse("Loose", ControllerFilter::Any))
        .permanent(P0, test_curse("Mine", ControllerFilter::You))
        .permanent(P1, test_curse("Theirs", ControllerFilter::Opponent))
        .build();
    let ids: Vec<ObjectId> = s.permanents().map(|o| o.id).collect();
    for id in &ids {
        s.object_mut(*id).unwrap().attached_to_player = Some(P0);
    }
    let s = cast_named(&s, "Test Hex", vec![]);
    let on: Vec<Option<PlayerId>> = ids
        .iter()
        .map(|id| s.object(*id).unwrap().attached_to_player)
        .collect();
    assert_eq!(on, [Some(P1), Some(P0), Some(P0)]);
}

/// "You may have this enchantment enter as a copy of an enchantment"
/// (Copy Enchantment's shape).
fn mirage() -> CardDefinition {
    CardDefinition::enchantment(OracleId::new("test-mirage"), "Test Mirage", "{0}").with_ability(
        Ability::Static(StaticAbility::EntersAsCopy {
            of: ObjectFilter::permanent().with_type(CardType::Enchantment),
            except: CopyExceptions::default(),
            then: None,
        }),
    )
}

/// "Put all [enchantment] cards from [the zone] onto the battlefield."
fn put_all(what: ObjectFilter) -> CardDefinition {
    CardDefinition::sorcery(OracleId::new("test-put-all"), "Test Put All", "{0}").spell(
        vec![],
        Effect::put_onto_battlefield(Objects::Matching(
            what.with_type(CardType::Enchantment).you_own(),
        )),
    )
}

/// Rules 303.4f / 707.6: a permanent entering as a copy of an Aura (its
/// spell had no target) enchants what its controller chooses as it enters.
#[test]
fn a_copy_of_an_aura_enchants_what_its_controller_chooses() {
    let s = Scenario::new()
        .battlefield(P0, &[SERRA_ANGEL])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .attached(P0, &PACIFISM, P1, &GRIZZLY_BEARS)
        .card_in_hand(P0, mirage())
        .build();
    let pacifism = s.find_on_battlefield(P0, &PACIFISM).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let card = s.find_in_hand_named(P0, "Test Mirage").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    let s = choose(&s, P0, vec![pacifism]);
    assert!(
        matches!(&s.pending, Some(Decision::ChooseEnchanted { candidates, .. })
            if candidates.len() == 3),
        "{:?}",
        s.pending
    );
    let s = choose(&s, P0, vec![giant]);
    assert!(s.pending.is_none());
    let copy = s
        .permanents()
        .find(|o| o.card.name == "Pacifism" && o.id != pacifism)
        .unwrap();
    assert_eq!(copy.attached_to, Some(giant));
}

/// The state, with an Aura that P1's creature wears and only a creature its
/// controller controls can.
fn with_an_aura_p0_cant_use(sc: Scenario) -> GameState {
    let charm = CardDefinition::aura(
        OracleId::new("test-own-charm"),
        "Own Charm",
        "{0}",
        ObjectFilter::creature().you_control(),
    );
    let mut s = sc
        .battlefield(P1, &[GRIZZLY_BEARS])
        .permanent(P1, charm)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS);
    let charm = s.find_on_battlefield_named(P1, "Own Charm").unwrap();
    s.object_mut(charm).unwrap().attached_to = bears;
    s
}

/// Rule 303.4g: what would enter as a copy of an Aura with nothing legal to
/// enchant goes from the stack to its owner's graveyard.
#[test]
fn a_spell_becoming_a_copy_of_an_aura_with_nothing_to_enchant_goes_to_the_graveyard() {
    let s = with_an_aura_p0_cant_use(Scenario::new().card_in_hand(P0, mirage()));
    let charm = s.find_on_battlefield_named(P1, "Own Charm").unwrap();
    let card = s.find_in_hand_named(P0, "Test Mirage").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    let s = choose(&s, P0, vec![charm]);
    assert!(s.pending.is_none(), "{:?}", s.pending);
    assert!(s.find_in_graveyard_named(P0, "Test Mirage").is_some());
    assert_eq!(s.permanents().count(), 2);
    assert!(!s.history.this_turn.iter().any(|e| matches!(
        e,
        GameEvent::ZoneChange {
            to: Zone::Battlefield,
            ..
        }
    )));
}

/// Rules 303.4g / 400.7: from anywhere but the stack it stays where it was:
/// the same object, in its place in a graveyard.
#[test]
fn a_card_becoming_a_copy_of_an_aura_with_nothing_to_enchant_stays() {
    let hand = |s: Scenario| s.card_in_hand(P0, mirage());
    let graveyard = |s: Scenario| {
        s.graveyard(P0, &[BEAR_CUB])
            .card_in_graveyard(P0, mirage())
            .graveyard(P0, &[GRIZZLY_BEARS])
    };
    let exile = |s: Scenario| s.card_in_exile(P0, mirage());
    let from: [(ObjectFilter, &dyn Fn(Scenario) -> Scenario); 3] = [
        (ObjectFilter::card_in_hand(), &hand),
        (ObjectFilter::card_in_graveyard(), &graveyard),
        (ObjectFilter::in_zone(FilterZone::Exile), &exile),
    ];
    for (filter, place) in from {
        let s = place(Scenario::new()).card_in_hand(P0, put_all(filter));
        let s = with_an_aura_p0_cant_use(s);
        let charm = s.find_on_battlefield_named(P1, "Own Charm").unwrap();
        let mirage = s
            .objects
            .values()
            .find(|o| o.card.name == "Test Mirage")
            .unwrap()
            .clone();
        let graveyard = s.player(P0).graveyard.clone();
        let card = s.find_in_hand_named(P0, "Test Put All").unwrap();
        let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
        let s = choose(&s, P0, vec![charm]);
        assert!(s.pending.is_none(), "{:?}", s.pending);
        assert_eq!(s.object(mirage.id), Some(&*mirage));
        assert_eq!(s.permanents().count(), 2);
        assert!(s.player(P0).graveyard.starts_with(&graveyard));
        if mirage.zone == Zone::Hand(P0) {
            assert_eq!(s.player(P0).hand, vec![mirage.id]);
        }
        if mirage.zone == Zone::Exile {
            assert_eq!(s.exile, vec![mirage.id]);
        }
    }
}

/// Rules 303.4f / 702.5d: an Aura that enchants players, put onto the
/// battlefield, or entering as a copy of one, enchants the player its
/// controller chooses.
#[test]
fn an_aura_that_enchants_players_put_onto_the_battlefield_chooses_one() {
    let s = Scenario::new()
        .graveyard(P0, &[TRESPASSERS_CURSE])
        .card_in_hand(P0, put_all(ObjectFilter::card_in_graveyard()))
        .card_in_hand(P0, mirage())
        .build();
    let card = s.find_in_hand_named(P0, "Test Put All").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    assert!(
        matches!(&s.pending, Some(Decision::ChoosePlayer { candidates, .. })
            if candidates == &vec![P0, P1]),
        "{:?}",
        s.pending
    );
    let s = option(&s, P0, 1);
    let curse = s.find_on_battlefield(P0, &TRESPASSERS_CURSE).unwrap();
    assert_eq!(s.object(curse).unwrap().attached_to_player, Some(P1));
    let card = s.find_in_hand_named(P0, "Test Mirage").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    let s = option(&choose(&s, P0, vec![curse]), P0, 0);
    assert!(s.permanents().any(|o| o.id != curse
        && o.card.name == "Trespasser's Curse"
        && o.attached_to_player == Some(P0)));
}

/// Rules 303.4f / 702.16c: a permanent with protection from the Aura isn't
/// among what it can enchant as it enters.
#[test]
fn an_aura_put_onto_the_battlefield_cant_choose_what_is_protected_from_it() {
    let paladin = CardDefinition::creature(
        OracleId::new("test-paladin"),
        "Test Paladin",
        "{B}",
        &["Knight"],
        2,
        2,
    )
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).color(Color::White),
    ));
    let s = Scenario::new()
        .permanent(P1, paladin)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .graveyard(P0, &[PACIFISM])
        .card_in_hand(P0, put_all(ObjectFilter::card_in_graveyard()))
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let card = s.find_in_hand_named(P0, "Test Put All").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    let pacifism = s.find_on_battlefield(P0, &PACIFISM).unwrap();
    assert_eq!(s.object(pacifism).unwrap().attached_to, Some(bears));
}

/// Rule 401.2: while a card from a library is asked what it enters as a copy
/// of (it might stay there, 303.4g), no view tells that library's order.
#[test]
fn a_card_entering_from_a_library_doesnt_show_its_order() {
    let s = Scenario::new()
        .library(P0, &[FOREST, ISLAND])
        .card_in_library(P0, mirage())
        .card_in_hand(P0, put_all(ObjectFilter::card_in_library()));
    let s = with_an_aura_p0_cant_use(s);
    let card = s.find_in_hand_named(P0, "Test Put All").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.entering[0].zone_was.len(), 3);
    for viewer in [P0, P1] {
        assert!(s.view_for(viewer).entering[0].zone_was.is_empty());
    }
}

/// Rules 303.4g / 303.4i / 301.5e / 702.16c-d: a creature with protection
/// from an Aura isn't one it could enchant, or could enter attached to: the
/// Aura stays where it is, whether an effect names the creature or leaves
/// the choice. An Equipment enters unattached.
#[test]
fn rule_303_4i_an_aura_stays_when_the_creature_has_protection_from_it() {
    let from = |f: ObjectFilter| Ability::ProtectionFrom(f);
    let any = || ObjectFilter::in_zone(FilterZone::Any);
    let knight = CardDefinition::creature(OracleId::new("kn"), "Kn", "{1}", &["Knight"], 2, 2)
        .with_ability(from(any().color(Color::White)))
        .with_ability(from(any().subtype("Equipment")));
    let sword = CardDefinition::equipment(OracleId::new("sword"), "Sword", "{0}", "{0}");
    let put = |name: &str, attached_to: Option<Objects>| {
        CardDefinition::sorcery(OracleId::new(name), name, "{0}").spell(
            vec![TargetSpec::creature()],
            Effect::PutOntoBattlefield {
                what: Objects::Matching(ObjectFilter::card_in_graveyard().you_own()),
                owner_controls: false,
                tapped: false,
                counters: vec![],
                under: None,
                attached_to,
            },
        )
    };
    let s = Scenario::new()
        .permanent(P1, knight)
        .graveyard(P0, &[PACIFISM])
        .card_in_hand(P0, put("Named", Some(Objects::Target(0))))
        .card_in_hand(P0, put("Free", None))
        .build();
    let knight = s.find_on_battlefield_named(P1, "Kn").unwrap();
    let cast = |s: &GameState, name: &str| {
        let spell = s.find_in_hand_named(P0, name).unwrap();
        let on = vec![Target::Object(knight)];
        resolve_top(&cast_from(s, P0, spell, on, Payment::default()).unwrap())
    };
    let could = ObjectFilter::card_in_graveyard().could_enchant(ObjectFilter::creature());
    assert!(s.objects_matching(&could, P0, None).is_empty());
    let pacifism = s.find_in_graveyard(P0, &PACIFISM);
    for name in ["Named", "Free"] {
        let s = cast(&s, name);
        assert!(s.pending.is_none(), "{name}: nothing to enchant");
        assert_eq!(
            s.find_in_graveyard(P0, &PACIFISM),
            pacifism,
            "{name}: it never moved"
        );
    }
    let s = Scenario::new()
        .permanent(P1, s.object(knight).unwrap().card.as_ref().clone())
        .card_in_graveyard(P0, sword)
        .card_in_hand(P0, put("Named", Some(Objects::Target(0))))
        .build();
    let knight = s.find_on_battlefield_named(P1, "Kn").unwrap();
    let spell = s.find_in_hand_named(P0, "Named").unwrap();
    let on = vec![Target::Object(knight)];
    let s = resolve_top(&cast_from(&s, P0, spell, on, Payment::default()).unwrap());
    let sword = s.find_on_battlefield_named(P0, "Sword").unwrap();
    assert_eq!(s.object(sword).unwrap().attached_to, None);
}

/// Rule 702.16p: protection whose effect "doesn't remove Auras and Equipment
/// you control that are already attached" keeps the ones the granting Aura's
/// controller controls that were attached as it started to apply, that Aura
/// included: not an opponent's, nor one attached later.
#[test]
fn rule_702_16p_protection_keeps_what_was_already_attached() {
    let any = || ObjectFilter::in_zone(FilterZone::Any);
    let aura = |id: &str, name: &str| {
        CardDefinition::aura(OracleId::new(id), name, "{W}", ObjectFilter::creature())
    };
    let blessing = aura("test-kindness", "Kindness").with_ability(Ability::Static(
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(Ability::ProtectionKeepingAttached {
                from: any().color(Color::White),
                keeps: ObjectFilter::permanent()
                    .subtype("Aura")
                    .subtype("Equipment")
                    .you_control(),
                granter: None,
            }),
        },
    ));
    // The creature is an opponent's: "you" is still the Aura's controller.
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB])
        .card_in_hand(P0, aura("test-mine", "Mine"))
        .card_in_hand(
            P1,
            aura("test-theirs", "Theirs").with_keywords(&[Keyword::Flash]),
        )
        .card_in_hand(
            P0,
            CardDefinition::equipment(OracleId::new("test-blade"), "Blade", "{W}", "{0}"),
        )
        .card_in_hand(P0, blessing)
        .card_in_hand(P0, aura("test-late", "Late"))
        .mana(P0, ManaType::White, 4)
        .mana(P1, ManaType::White, 1)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let cast = |s: &GameState, p: PlayerId, name: &str, targets: Vec<Target>| {
        let card = s.find_in_hand_named(p, name).unwrap();
        cast_from(s, p, card, targets, Payment::from_pool())
    };
    let on_bear = || vec![Target::Object(bear)];
    let attached = |s: &GameState, name: &str| {
        s.permanents()
            .any(|o| o.card.name == name && o.attached_to == Some(bear))
    };
    let s = resolve_top(&cast(&s, P0, "Mine", on_bear()).unwrap());
    let s = apply(&s, GameAction::pass(P0), &ApplyFlags::NONE).unwrap();
    let s = resolve_top(&cast(&s, P1, "Theirs", on_bear()).unwrap());
    let s = resolve_top(&cast(&s, P0, "Blade", vec![]).unwrap());
    let blade = s.find_on_battlefield_named(P0, "Blade").unwrap();
    let mut s = s;
    // Equipped to it (as an effect would, whoever controls the creature).
    s.objects.get_mut(&blade).unwrap().attached_to = Some(bear);
    let s = resolve_top(&cast(&s, P0, "Kindness", on_bear()).unwrap());
    for (name, stays) in [
        ("Mine", true),
        ("Blade", true),
        ("Kindness", true),
        ("Theirs", false),
    ] {
        assert_eq!(attached(&s, name), stays, "{name}");
    }
    // Nothing else of that quality can become attached.
    assert!(cast(&s, P0, "Late", on_bear()).is_err());
    // One that has left it isn't among them any more.
    let saved: GameState = serde_json::from_str(&serde_json::to_string(&s).unwrap()).unwrap();
    assert_eq!(saved, s);
}

/// "Attach any number of Auras and Equipment you control to target permanent
/// or player."
fn rearrange() -> CardDefinition {
    CardDefinition::instant(OracleId::new("test-rearrange"), "Rearrange", "{0}").spell(
        vec![TargetSpec::permanent_or_player()],
        Effect::seq(vec![
            Effect::ChooseObjects {
                chooser: PlayerRef::Controller,
                filter: ObjectFilter::permanent()
                    .subtype("Aura")
                    .subtype("Equipment")
                    .you_control(),
                count: Amount::Fixed(i32::MAX),
                add_to_chosen: false,
                per_type: false,
                up_to: true,
                together: vec![],
            }
            .named("chosen"),
            Effect::Attach {
                what: Objects::named("chosen"),
                to: Objects::Target(0),
            },
            Effect::AttachToThatPlayer {
                what: Objects::named("chosen"),
                player: PlayerRef::Target(0),
            },
        ]),
    )
}

/// Rules 701.3a / 702.5d: an effect attaching Auras to a player moves only
/// those that can enchant that player; one attaching them to a permanent,
/// only those that can enchant or equip it. The others stay where they are.
#[test]
fn rule_701_3a_auras_attached_to_a_permanent_or_player() {
    let curse = |id: &str, name: &str, who: ControllerFilter| {
        CardDefinition::aura_enchanting_player(OracleId::new(id), name, "{0}", who)
    };
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .attached(P0, &PACIFISM, P0, &GRIZZLY_BEARS)
        .attached(P0, &SHORT_SWORD, P0, &GRIZZLY_BEARS)
        .card_in_hand(P0, curse("test-hex", "Test Hex", ControllerFilter::Any))
        .card_in_hand(
            P0,
            curse("test-hoax", "Test Hoax", ControllerFilter::Opponent),
        )
        .card_in_hand(P0, rearrange())
        .card_in_hand(P0, rearrange())
        .build();
    let cast = |s: &GameState, name: &str, target: Target| {
        let card = s.find_in_hand_named(P0, name).unwrap();
        resolve_top(&cast_from(s, P0, card, vec![target], Payment::from_pool()).unwrap())
    };
    let s = cast(&s, "Test Hex", Target::Player(P1));
    let s = cast(&s, "Test Hoax", Target::Player(P1));
    let on = |s: &GameState, name: &str| {
        let o = s.object(s.find_on_battlefield_named(P0, name).unwrap());
        let o = o.unwrap();
        (o.attached_to, o.attached_to_player)
    };
    let all = ["Test Hex", "Test Hoax", "Pacifism", "Short Sword"];
    let ids = all.map(|name| s.find_on_battlefield_named(P0, name).unwrap());
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();

    let to_me = choose(&cast(&s, "Rearrange", Target::Player(P0)), P0, ids.to_vec());
    let places = all.map(|name| on(&to_me, name));
    let (mine, theirs, bear) = ((None, Some(P0)), (None, Some(P1)), (Some(bears), None));
    assert_eq!(places, [mine, theirs, bear, bear]);

    let s = choose(
        &cast(&s, "Rearrange", Target::Object(giant)),
        P0,
        ids.to_vec(),
    );
    let places = all.map(|name| on(&s, name));
    assert_eq!(
        places,
        [theirs, theirs, (Some(giant), None), (Some(giant), None)]
    );
}

/// Rules 701.3a / 702.16c-d: nor is an Aura or Equipment attached to what
/// has protection from it: it stays where it is.
#[test]
fn rule_701_3a_not_attached_to_a_creature_with_protection_from_it() {
    let warded = CardDefinition::creature(
        OracleId::new("test-warded"),
        "Warded",
        "{0}",
        &["Test"],
        2,
        2,
    )
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).any_of(vec![
            ObjectFilter::in_zone(FilterZone::Any).color(Color::White),
            ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Artifact),
        ]),
    ));
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .permanent(P0, warded)
        .attached(P0, &PACIFISM, P0, &GRIZZLY_BEARS)
        .attached(P0, &SHORT_SWORD, P0, &GRIZZLY_BEARS)
        .card_in_hand(P0, rearrange())
        .build();
    let [pacifism, splitter] =
        [&PACIFISM, &SHORT_SWORD].map(|c| s.find_on_battlefield(P0, c).unwrap());
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let warded = s.find_on_battlefield_named(P0, "Warded").unwrap();
    let card = s.find_in_hand_named(P0, "Rearrange").unwrap();
    let s = cast_from(
        &s,
        P0,
        card,
        vec![Target::Object(warded)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = choose(&resolve_top(&s), P0, vec![pacifism, splitter]);
    for id in [pacifism, splitter] {
        assert_eq!(s.object(id).unwrap().attached_to, Some(bears));
    }
}

/// Rules 303.4f / 303.4g: "put [an Aura card] onto the battlefield attached
/// to [this creature]" says what it enchants: nobody chooses, though it
/// could enchant another.
#[test]
fn an_aura_put_onto_the_battlefield_attached_to_what_the_effect_says() {
    let finder = CardDefinition::creature(
        OracleId::new("test-finder"),
        "Finder",
        "{0}",
        &["Wizard"],
        2,
        2,
    )
    .with_ability(Ability::triggered(
        Trigger::this_enters(),
        vec![TargetSpec::object(
            ObjectFilter::card_in_graveyard().subtype("Aura"),
        )],
        Effect::put_onto_battlefield(Objects::Target(0)).attached_to(Objects::This),
    ));
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB])
        .graveyard(P0, &[PACIFISM])
        .card_in_hand(P0, finder)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &OracleId::new("test-finder"),
        vec![],
        Payment::default(),
    ));
    let aura = Target::Object(s.player(P0).graveyard[0]);
    let s = match s.pending {
        Some(_) => choose_targets(&s, P0, vec![aura]),
        None => s,
    };
    let s = resolve_top(&s);
    assert_eq!(s.pending, None, "the effect says what it enchants");
    let finder = s.find_on_battlefield_named(P0, "Finder").unwrap();
    let aura = s.find_on_battlefield(P0, &PACIFISM).unwrap();
    assert_eq!(s.object(aura).unwrap().attached_to, Some(finder));
}

/// Rules 303.4g / 608.2d: an Aura with nothing it could enchant can't be
/// chosen to be put onto the battlefield, so it goes with the rest.
#[test]
fn rule_303_4g_an_aura_with_nothing_to_enchant_isnt_offered() {
    use mtg_engine::effect::{CardDestination, CardSource, RestDestination};
    let wave = CardDefinition::sorcery(OracleId::new("test-wave"), "Wave", "{0}").spell(
        vec![],
        Effect::ChooseCards {
            chooser: PlayerRef::Controller,
            from: CardSource::TopOfLibrary(2),
            filter: ObjectFilter::card_in_library().any_type(&CardType::PERMANENT_TYPES),
            min: 0,
            max: 2,
            destination: CardDestination::Battlefield,
            rest: RestDestination::Graveyard,
            together: vec![],
        },
    );
    let s = Scenario::new()
        .library(P0, &[WILD_GROWTH, BEAR_CUB])
        .card_in_hand(P0, wave)
        .build();
    let growth = find_in_library(&s, P0, &WILD_GROWTH).unwrap();
    let card = s.player(P0).hand[0];
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    let answer = GameAction::ChooseObjects {
        player: P0,
        objects: vec![growth],
    };
    assert!(apply(&s, answer, &ApplyFlags::NONE).is_err());
}
