//! Equipment keywords and Equipment-moving triggers: For Mirrodin!
//! (702.163), attaching (701.3).

use crate::cards::ids::*;

use crate::common::*;

use mtg_engine::*;

fn rebels(s: &GameState) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == P0 && s.characteristics(o.id).unwrap().name == "Rebel Token")
        .map(|o| o.id)
        .collect()
}

// ----- For Mirrodin! (rule 702.163) -------------------------------------------

/// Rules 702.163 / 702.163a: when the Equipment enters, a 2/2 red Rebel is created and
/// the Equipment is attached to it.
#[test]
fn for_mirrodin_creates_a_rebel_and_attaches_to_it() {
    let s = Scenario::new()
        .hand(P0, &[GOLDWARDENS_HELM])
        .mana(P0, ManaType::White, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GOLDWARDENS_HELM,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 1, "For Mirrodin! triggers");
    let s = resolve_top(&s);
    let helm = s.find_on_battlefield(P0, &GOLDWARDENS_HELM).unwrap();
    let rebel = rebels(&s);
    assert_eq!(rebel.len(), 1);
    assert_eq!(s.object(helm).unwrap().attached_to, Some(rebel[0]));
    let c = s.characteristics(rebel[0]).unwrap();
    assert_eq!(c.colors, vec![Color::Red]);
    assert_eq!(
        (s.power(rebel[0]), s.toughness(rebel[0])),
        (Some(2), Some(3))
    );
}

/// Rules 702.163a / 701.3b: with the Equipment gone, the Rebel is still
/// created, and nothing is attached.
#[test]
fn for_mirrodin_still_creates_the_rebel_if_the_equipment_left() {
    let s = Scenario::new()
        .hand(P0, &[GOLDWARDENS_HELM])
        .hand(P1, &[SHATTER])
        .mana(P0, ManaType::White, 3)
        .mana(P1, ManaType::Red, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GOLDWARDENS_HELM,
        vec![],
        Payment::from_pool(),
    ));
    let helm = s.find_on_battlefield(P0, &GOLDWARDENS_HELM).unwrap();
    let s = act(&s, GameAction::pass(P0));
    let s = cast(
        &s,
        P1,
        &SHATTER,
        vec![Target::Object(helm)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &GOLDWARDENS_HELM).is_none());
    let s = resolve_top(&s);
    assert_eq!(rebels(&s).len(), 1);
}

/// Rule 701.3a: when a replacement effect creates two Rebels, the
/// Equipment's controller chooses the one it's attached to.
#[test]
fn for_mirrodin_with_two_rebels_attaches_to_the_chosen_one() {
    let s = Scenario::new()
        .battlefield(P0, &[DOUBLING_SEASON])
        .hand(P0, &[GOLDWARDENS_HELM])
        .mana(P0, ManaType::White, 3)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &GOLDWARDENS_HELM,
        vec![],
        Payment::from_pool(),
    )));
    let two = rebels(&s);
    assert_eq!(two.len(), 2);
    let s = choose(&s, P0, vec![two[1]]);
    let helm = s.find_on_battlefield(P0, &GOLDWARDENS_HELM).unwrap();
    assert_eq!(s.object(helm).unwrap().attached_to, Some(two[1]));
}

// ----- Equipment attached to a creature as it last existed (rule 603.10a) -----

/// Rule 701.3a: when an equipped creature attacks, "attach all Equipment
/// attached to that creature to [this]" moves what's attached to it now.
#[test]
fn equipment_attached_to_an_attacker_moves_over() {
    let s = Scenario::new()
        .battlefield(P0, &[RHUK_HEXGOLD_NABBER, BEAR_CUB])
        .attached(P0, &SHORT_SWORD, P0, &BEAR_CUB)
        .build();
    let rhuk = s.find_on_battlefield(P0, &RHUK_HEXGOLD_NABBER).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let sword = s.find_on_battlefield(P0, &SHORT_SWORD).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bear], P1);
    assert_eq!(s.stack.len(), 1);
    let s = option(&resolve_top(&s), P0, 1);
    assert_eq!(s.object(sword).unwrap().attached_to, Some(rhuk));
}

/// Rules 603.10a / 704.5n: once the equipped creature has died, its
/// Equipment are unattached, and "all Equipment attached to that creature"
/// are the ones attached to it as it last existed.
#[test]
fn equipment_attached_to_a_creature_as_it_last_existed_moves_over() {
    let s = Scenario::new()
        .battlefield(P0, &[RHUK_HEXGOLD_NABBER, BEAR_CUB])
        .attached(P0, &SHORT_SWORD, P0, &BEAR_CUB)
        .attached(P0, &VULSHOK_SPLITTER, P0, &BEAR_CUB)
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let rhuk = s.find_on_battlefield(P0, &RHUK_HEXGOLD_NABBER).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let sword = s.find_on_battlefield(P0, &SHORT_SWORD).unwrap();
    let splitter = s.find_on_battlefield(P0, &VULSHOK_SPLITTER).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
    assert_eq!(s.object(sword).unwrap().attached_to, None);
    assert_eq!(s.stack.len(), 1, "it died equipped");
    let s = option(&resolve_top(&s), P0, 1);
    assert_eq!(s.object(sword).unwrap().attached_to, Some(rhuk));
    assert_eq!(s.object(splitter).unwrap().attached_to, Some(rhuk));
}

// ----- Equip planeswalker (rule 702.6e) --------------------------------------

/// Rule 702.6e: "equip planeswalker" targets a planeswalker you control
/// (never a creature) and attaches as though it were a creature; plain
/// equip can't target the planeswalker. Rule 301.5c: once Luxior makes it a
/// creature, it stays attached.
#[test]
fn equip_planeswalker_attaches_to_a_planeswalker_as_though_it_were_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[LUXIOR_GIADAS_GIFT, GARRUK_WILDSPEAKER, BEAR_CUB])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let luxior = s.find_on_battlefield(P0, &LUXIOR_GIADAS_GIFT).unwrap();
    let garruk = s.find_on_battlefield(P0, &GARRUK_WILDSPEAKER).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let walker = ability_index(&s, luxior, "Equip planeswalker");
    let equip = s
        .abilities_of(luxior)
        .iter()
        .position(|a| matches!(a, Ability::Equip(_)))
        .unwrap();
    // Each kind of equip ability targets only its own kind of permanent.
    assert!(
        activate(
            &s,
            P0,
            luxior,
            walker,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err()
    );
    assert!(
        activate(
            &s,
            P0,
            luxior,
            equip,
            vec![Target::Object(garruk)],
            Payment::from_pool()
        )
        .is_err()
    );

    let s = activate(
        &s,
        P0,
        luxior,
        walker,
        vec![Target::Object(garruk)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.object(luxior).unwrap().attached_to, Some(garruk));
    // It stays attached to what is now a creature (rules 301.5c, 704.5n).
    let c = s.characteristics(garruk).unwrap();
    assert!(c.is_creature());
    assert!(!c.has_type(CardType::Planeswalker));
}

/// Rules 701.3d / 201.5a / 602.2b: an Equipment grants "{T}, Unattach
/// [this Equipment]: ...": unattaching the Equipment that granted it is
/// part of the cost (it's unattached even before the ability resolves),
/// and "return [it] to its owner's hand" finds that Equipment.
#[test]
fn unattaching_the_granting_equipment_is_a_cost() {
    let hammer = CardDefinition::equipment(OracleId::new("test-hammer"), "Test Hammer", "{0}", "{0}")
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(
                Ability::activated(
                    vec![
                        Cost::Tap,
                        Cost::Unattach(ObjectFilter::permanent().granting_source()),
                    ],
                    vec![],
                    Effect::seq(vec![
                        Effect::gain_life(3),
                        Effect::ReturnToHand(Objects::Matching(
                            ObjectFilter::permanent().granting_source(),
                        )),
                    ]),
                )
                .with_text("{T}, Unattach Test Hammer: You gain 3 life. Return Test Hammer to its owner's hand."),
            ),
        }));
    let s = Scenario::new()
        .permanent(P0, hammer)
        .battlefield(P0, &[BEAR_CUB])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let hammer = s.find_on_battlefield_named(P0, "Test Hammer").unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            hammer,
            0,
            vec![Target::Object(bear)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(s.object(hammer).unwrap().attached_to, Some(bear));
    let i = ability_index(&s, bear, "Unattach Test Hammer");
    let s = activate(&s, P0, bear, i, vec![], Payment::default()).unwrap();
    assert_eq!(
        s.object(hammer).unwrap().attached_to,
        None,
        "unattached as a cost"
    );
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 23);
    assert!(s.find_in_hand(P0, &OracleId::new("test-hammer")).is_some());
    // Unattached, the creature no longer has the ability.
    assert!(activate(&s, P0, bear, i, vec![], Payment::default()).is_err());
}

// ----- Equipment by an effect (rules 704.5n, 704.5p, 301.5c) ----------------

/// "Each noncreature artifact is an Equipment" (as Bludgeon Brawl, without
/// the equip ability: the test attaches it directly).
fn test_brawl() -> CardDefinition {
    CardDefinition::enchantment(OracleId::new("test-brawl"), "Test Brawl", "{0}").with_ability(
        Ability::Static(StaticAbility::SetCharacteristics {
            filter: ObjectFilter::permanent()
                .with_type(CardType::Artifact)
                .not_type(CardType::Creature),
            changes: CharacteristicChanges {
                add_subtypes: vec!["Equipment".into()],
                ..Default::default()
            },
        }),
    )
}

/// "Target artifact becomes an artifact creature with base power and
/// toughness 5/5."
fn test_animate() -> CardDefinition {
    CardDefinition::sorcery(OracleId::new("test-animate"), "Test Animate", "{0}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().with_type(CardType::Artifact),
        )],
        Effect::Continuous {
            what: Objects::Target(0),
            kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                add_types: vec![CardType::Creature],
                set_base_pt: Some((5, 5)),
                ..Default::default()
            }),
            until_end_of_turn: false,
        },
    )
}

/// Rules 704.5n / 301.5c / 704.5p: the state-based action judges an
/// Equipment by its current characteristics. An artifact an effect makes
/// an Equipment stays attached while it is one; animated, it stops being
/// one (and is a creature) and becomes unattached, staying on the
/// battlefield.
#[test]
fn rule_704_5p_an_equipment_by_an_effect_that_becomes_a_creature_is_unattached() {
    let s = Scenario::new()
        .permanent(P0, test_brawl())
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &SOL_RING, P0, &GRIZZLY_BEARS)
        .card_in_hand(P0, test_animate())
        .build();
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let spell = s.find_in_hand_named(P0, "Test Animate").unwrap();
    let s = apply(
        &s,
        GameAction::cast(P0, spell)
            .targets(vec![Target::Object(ring)])
            .payment(Payment::from_pool())
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    // Still attached once state-based actions are checked.
    assert_eq!(s.object(ring).unwrap().attached_to, Some(bears));
    let s = resolve_top(&s);
    let ring = s.object(ring).expect("still on the battlefield");
    assert_eq!(ring.attached_to, None);
    assert_eq!(s.power(ring.id), Some(5));
}

/// "You may activate equip abilities any time you could cast an instant"
/// (rules 702.6a, 602.5d): equip abilities only, and the player's own.
#[test]
fn equip_at_instant_speed() {
    let shikari = CardDefinition::creature(OracleId::new("test-cat"), "Cat", "{0}", &[], 2, 2)
        .with_ability(Ability::Static(StaticAbility::EquipAtInstantSpeed));
    let sword = CardDefinition::artifact(OracleId::new("test-sword"), "Sword", "{0}")
        .with_subtypes(&["Equipment"])
        .with_ability(Ability::equip("{0}"));
    let slow = CardDefinition::artifact(OracleId::new("test-slow"), "Slow", "{0}").with_ability(
        Ability::Activated(ActivatedAbility {
            sorcery_speed: true,
            ..ActivatedAbility::new(vec![], vec![], Effect::draw(1))
        }),
    );
    let on_their_turn = |cat_of: PlayerId| {
        Scenario::new()
            .active_player(P1)
            .permanent(cat_of, shikari.clone())
            .battlefield(P0, &[GRIZZLY_BEARS])
            .permanent(P0, sword.clone())
            .permanent(P0, slow.clone())
            .build()
    };
    let equip = |s: &GameState| {
        let s = act(s, GameAction::pass(P1));
        let sword = s.find_on_battlefield_named(P0, "Sword").unwrap();
        let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
        activate(
            &s,
            P0,
            sword,
            0,
            vec![Target::Object(bears)],
            Payment::default(),
        )
    };
    let s = resolve_top(&equip(&on_their_turn(P0)).unwrap());
    let sword = s.find_on_battlefield_named(P0, "Sword").unwrap();
    assert_eq!(
        s.object(sword).unwrap().attached_to,
        s.find_on_battlefield(P0, &GRIZZLY_BEARS)
    );
    assert!(equip(&on_their_turn(P1)).is_err());
    let s = act(&on_their_turn(P0), GameAction::pass(P1));
    let slow = s.find_on_battlefield_named(P0, "Slow").unwrap();
    assert!(activate(&s, P0, slow, 0, vec![], Payment::default()).is_err());
}

/// "This creature can't be equipped" (rule 301.5): it isn't, by an equip
/// ability or an effect; what's attached to it already falls off (704.5n).
#[test]
fn a_creature_that_cant_be_equipped() {
    let brawler =
        CardDefinition::creature(OracleId::new("test-brawler"), "Brawler", "{0}", &[], 2, 2)
            .with_ability(Ability::Static(StaticAbility::Restriction {
                filter: ObjectFilter::attached_self(),
                restriction: Restriction::CantBeEquipped,
            }));
    let sword = CardDefinition::artifact(OracleId::new("test-sword"), "Sword", "{0}")
        .with_subtypes(&["Equipment"])
        .with_ability(Ability::equip("{0}"));
    let s = Scenario::new()
        .permanent(P0, brawler)
        .permanent(P0, sword)
        .build();
    let sword = s.find_on_battlefield_named(P0, "Sword").unwrap();
    let brawler = s.find_on_battlefield_named(P0, "Brawler").unwrap();
    let s = activate(
        &s,
        P0,
        sword,
        0,
        vec![Target::Object(brawler)],
        Payment::default(),
    );
    if let Ok(s) = s {
        assert_eq!(resolve_top(&s).object(sword).unwrap().attached_to, None);
    }
}

/// Rules 601.2d / 602.2b / 701.3d: "Unattach an Equipment from this
/// creature: It deals damage equal to that Equipment's mana value divided as
/// you choose among one, two, or three targets": the payment names which
/// Equipment, the division is checked against its mana value, and a client
/// is told the total for each.
#[test]
fn an_ability_divides_damage_by_the_equipment_its_cost_unattaches() {
    let sword =
        |name: &str, cost: &str| CardDefinition::equipment(OracleId::new(name), name, cost, "{0}");
    let thrower =
        CardDefinition::creature(OracleId::new("test-thrower"), "Thrower", "{0}", &[], 2, 2)
            .with_ability(Ability::activated(
                vec![Cost::Unattach(
                    ObjectFilter::permanent()
                        .subtype("Equipment")
                        .attached_to_this(),
                )],
                vec![TargetSpec::any_target().divided_among_at_most(
                    Amount::Quantity {
                        of: Objects::PaidForCost,
                        what: Quantity::ManaValue,
                    },
                    3,
                )],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::EachTarget,
                    amount: Amount::Listings,
                },
            ));
    let mut s = Scenario::new()
        .permanent(P0, thrower)
        .permanent(P0, sword("Light", "{1}"))
        .permanent(P0, sword("Heavy", "{3}"))
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let named = |s: &GameState, n: &str| s.find_on_battlefield_named(P0, n).unwrap();
    let (thrower, light, heavy) = (named(&s, "Thrower"), named(&s, "Light"), named(&s, "Heavy"));
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    s.object_mut(light).unwrap().attached_to = Some(thrower);
    let asks = |s: &GameState, paid: Vec<ObjectId>| {
        let query = queries::TargetQuery::ability(thrower, 0).paid_with(paid);
        let o = queries::target_options(s, P0, &query).unwrap().remove(0);
        (o.divide_total, o.divide_paid_with)
    };
    assert_eq!(
        asks(&s, vec![]),
        (Some(1), vec![]),
        "only one can be thrown"
    );
    let choices = |s: &GameState| queries::abilities(s, thrower, None)[0].costs.clone();
    assert!(choices(&s).is_empty());

    s.object_mut(heavy).unwrap().attached_to = Some(thrower);
    assert_eq!(asks(&s, vec![]), (None, vec![light, heavy]));
    assert_eq!(asks(&s, vec![heavy]), (Some(3), vec![]));
    assert_eq!(choices(&s)[0].kind, queries::CostChoiceKind::Unattach);
    assert_eq!(choices(&s)[0].candidates, vec![light, heavy]);

    let throw = |which: Option<ObjectId>, targets: Vec<Target>| {
        let payment = Payment {
            additional: which.map(AdditionalCost::Unattach).into_iter().collect(),
            ..Payment::default()
        };
        activate(&s, P0, thrower, 0, targets, payment)
    };
    let (at_bear, at_player) = (Target::Object(bear), Target::Player(P1));
    let divided = vec![at_bear, at_bear, at_player];
    assert!(
        throw(None, divided.clone()).is_err(),
        "which one isn't said"
    );
    assert!(
        throw(Some(light), divided.clone()).is_err(),
        "it has only 1"
    );
    assert!(
        throw(Some(heavy), vec![at_bear]).is_err(),
        "all 3 are divided"
    );
    let s = throw(Some(heavy), divided).unwrap();
    assert_eq!(s.object(heavy).unwrap().attached_to, None);
    assert_eq!(s.object(light).unwrap().attached_to, Some(thrower));
    let s = resolve_top(&s);
    assert!(s.object(bear).is_none(), "2 damage");
    assert_eq!(s.player(P1).life, 19);
}

/// Rules 701.3a-b / 607.2d: "as this Equipment becomes attached to a
/// creature, choose a color" asks its controller each time it does, before
/// it's attached; "the last chosen color" is the newest. Equipping the
/// creature it's already attached to does nothing, so nothing is chosen.
#[test]
fn rule_701_3a_a_choice_as_an_equipment_becomes_attached() {
    let blade = CardDefinition::equipment(OracleId::new("test-blade"), "Test Blade", "{0}", "{0}")
        .with_ability(Ability::as_becomes_attached_choose(
            ObjectFilter::creature(),
            EnterChoiceKind::Color,
        ))
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(Ability::ProtectionFrom(
                ObjectFilter::in_zone(FilterZone::Any).chosen_color(),
            )),
        }));
    let s = Scenario::new()
        .battlefield(P0, &[SAVANNAH_LIONS, BEAR_CUB])
        .permanent(P0, blade)
        .hand(P1, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 2)
        .build();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let blade = s.find_on_battlefield_named(P0, "Test Blade").unwrap();
    let equip = |s: &GameState, to: ObjectId| {
        let i = s
            .abilities_of(blade)
            .iter()
            .position(|a| matches!(a, Ability::Equip(_)))
            .unwrap();
        let s = activate(
            s,
            P0,
            blade,
            i,
            vec![Target::Object(to)],
            Payment::default(),
        );
        resolve_top(&s.unwrap())
    };
    let bolt = |s: &GameState, at: ObjectId| {
        try_cast(
            &act(s, GameAction::pass(P0)),
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Object(at)],
            Payment::from_pool(),
        )
    };
    let s = equip(&s, lions);
    assert!(
        matches!(
            s.pending,
            Some(Decision::EnterChoice {
                player: P0,
                kind: EnterChoiceKind::Color,
                ..
            })
        ),
        "{:?}",
        s.pending
    );
    let red = Color::ALL.iter().position(|c| *c == Color::Red).unwrap();
    let blue = Color::ALL.iter().position(|c| *c == Color::Blue).unwrap();
    let s = option(&s, P0, red);
    assert_eq!(s.object(blade).unwrap().attached_to, Some(lions));
    assert!(bolt(&s, lions).is_err(), "protection from red");
    let again = equip(&s, lions);
    assert!(again.pending.is_none(), "it doesn't become attached");
    let s = option(&equip(&again, cub), P0, blue);
    assert_eq!(s.object(blade).unwrap().attached_to, Some(cub));
    assert!(bolt(&s, cub).is_ok(), "blue is the last chosen color");
    assert!(bolt(&s, lions).is_ok());
}

/// Rule 608.2b, as Plasma Caster's rulings have it: "target creature that's
/// blocking equipped creature" is checked again against the creature that
/// was equipped as the ability was activated, wherever the Equipment is by
/// then; and a target that no longer blocks it is illegal.
#[test]
fn a_target_described_by_equipped_creature_keeps_to_the_one_equipped_then() {
    let caster = CardDefinition::equipment(OracleId::new("test-caster"), "Caster", "{1}", "{2}")
        .with_ability(Ability::activated(
            vec![],
            vec![TargetSpec::object(
                ObjectFilter::creature().blocking(ObjectFilter::attached()),
            )],
            Effect::exile(Objects::Target(0)),
        ));
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .battlefield(P1, &[HILL_GIANT])
        .permanent(P0, caster)
        .unknown_library(P1, 3)
        .build();
    let (bears, angel) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P0, &SERRA_ANGEL));
    let giant = bf(&s, P1, &HILL_GIANT);
    let caster = s.find_on_battlefield_named(P0, "Caster").unwrap();
    let does = |s: &GameState, effect: Effect| {
        let card =
            CardDefinition::instant(OracleId::new("test-now"), "Now", "{0}").spell(vec![], effect);
        let s = Scenario::new().card_in_hand(P0, card).add_to(s);
        let card = s.find_in_hand_named(P0, "Now").unwrap();
        resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap())
    };
    let equipment = || Objects::Matching(ObjectFilter::permanent().subtype("Equipment"));
    let onto = |s: &GameState, kind: &str| {
        does(
            s,
            Effect::Attach {
                what: equipment(),
                to: Objects::Matching(ObjectFilter::creature().subtype(kind)),
            },
        )
    };
    let s = to_declare_attackers(&onto(&s, "Bear"));
    let s = attack(&s, P0, &[bears], P1);
    let s = block(&to_declare_blockers(&s), P1, giant, bears);
    let index = ability_index_of(&s, caster);
    let s = activate(
        &s,
        P0,
        caster,
        index,
        vec![Target::Object(giant)],
        Payment::default(),
    )
    .unwrap();
    let left = |s: &GameState| {
        resolve_top(s)
            .find_on_battlefield(P1, &HILL_GIANT)
            .is_some()
    };
    assert!(!left(&s));
    let moved = onto(&s, "Angel");
    assert_eq!(moved.object(caster).unwrap().attached_to, Some(angel));
    assert!(!left(&moved), "still blocking the Bears");
    assert!(!left(&does(&s, Effect::Destroy(equipment()))));
    let unblocked = does(
        &s,
        Effect::exile(Objects::Matching(ObjectFilter::creature().subtype("Bear"))),
    );
    assert!(left(&unblocked), "blocking nothing");
}

/// The index of an Equipment's activated ability that isn't equip.
fn ability_index_of(s: &GameState, equipment: ObjectId) -> usize {
    s.ability_list(equipment)
        .iter()
        .position(|a| matches!(a, Ability::Activated(a) if a.costs.is_empty()))
        .unwrap()
}

/// Rules 701.3a / 612.8 / 205.1a: "As this Equipment becomes attached to a
/// creature, choose a creature card name and a creature type. ... its name
/// and creature type are the last chosen name and creature type" (Psychic
/// Paper): chosen as the attaching happens, without the stack, each time it
/// becomes attached to another creature, not when it stays where it is.
#[test]
fn choices_made_as_an_equipment_becomes_attached() {
    let paper = CardDefinition::artifact(OracleId::new("test-paper"), "Paper", "{0}")
        .with_subtypes(&["Equipment"])
        .with_ability(Ability::as_becomes_attached_choose(
            ObjectFilter::creature(),
            EnterChoiceKind::CreatureCardName,
        ))
        .with_ability(Ability::as_becomes_attached_choose(
            ObjectFilter::creature(),
            EnterChoiceKind::CreatureType,
        ))
        .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
            filter: ObjectFilter::attached(),
            changes: CharacteristicChanges {
                set_chosen_name: true,
                set_chosen_type: true,
                ..Default::default()
            },
        }))
        .with_ability(Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::BecameAttached)
                    .object(ObjectFilter::creature())
                    .source(ObjectFilter::attached_self()),
            ),
            vec![],
            Effect::gain_life(1),
        ))
        .with_ability(Ability::equip("{0}"));
    let s = Scenario::new()
        .permanent(P0, paper)
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .build();
    let paper = s.find_on_battlefield_named(P0, "Paper").unwrap();
    let (bears, giant) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P0, &HILL_GIANT));
    let equip = |s: &GameState, to: ObjectId| {
        let s = activate(
            s,
            P0,
            paper,
            4,
            vec![Target::Object(to)],
            Payment::default(),
        );
        resolve_top(&s.unwrap())
    };
    let is = |s: &GameState, id: ObjectId| {
        let c = s.characteristics(id).unwrap();
        (c.name.clone(), c.subtypes.clone())
    };
    let kind = |s: &GameState| match &s.pending {
        Some(Decision::EnterChoice {
            player: P0, kind, ..
        }) => *kind,
        other => panic!("a choice as it becomes attached: {other:?}"),
    };
    let s = equip(&s, bears);
    assert_eq!(kind(&s), EnterChoiceKind::CreatureCardName);
    assert_eq!(
        s.object(paper).unwrap().attached_to,
        None,
        "before it's attached"
    );
    assert_prompt_from_catalog("a name", &s);
    let refused = GameAction::ChooseName {
        player: P0,
        name: "Shock".into(),
    };
    assert!(
        apply(&s, refused, &ApplyFlags::NONE).is_err(),
        "a creature card's name (201.4a)"
    );
    let s = name(&s, P0, "Savannah Lions");
    assert_eq!(kind(&s), EnterChoiceKind::CreatureType);
    let s = name(&s, P0, "Vampire");
    assert!(s.pending.is_none());
    assert_eq!(s.object(paper).unwrap().attached_to, Some(bears));
    assert_eq!(
        is(&s, bears),
        ("Savannah Lions".into(), vec!["Vampire".into()])
    );
    let s = resolve_stack(&s);
    assert_eq!(s.player(P0).life, 21);

    let again = equip(&s, bears);
    assert!(again.pending.is_none(), "already attached to it (701.3b)");

    let s = equip(&s, giant);
    let s = name(&name(&s, P0, "Bear Cub"), P0, "Elf");
    assert_eq!(is(&s, giant), ("Bear Cub".into(), vec!["Elf".into()]));
    assert_eq!(is(&s, bears), ("Grizzly Bears".into(), vec!["Bear".into()]));
}
