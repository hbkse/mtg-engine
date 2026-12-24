//! Behaviour tests for the colorless March of the Machine (MOM) cards (the
//! artifacts and the colorless Siege), each checked against its oracle text.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// Invasion of Ravnica: "When this Siege enters, exile target nonland
/// permanent an opponent controls that isn't exactly two colors."
#[test]
fn invasion_of_ravnica_exiles_a_permanent_that_isnt_exactly_two_colors() {
    let gold = CardDefinition::creature(
        OracleId::from_static("test-mom-m-gold"),
        "Test Gold",
        "{W}{U}",
        &["Soldier"],
        2,
        2,
    );
    let s = Scenario::new()
        .hand(P0, &[INVASION_OF_RAVNICA_GUILDPACT_PARAGON])
        .battlefield(P1, &[GRIZZLY_BEARS, FOREST])
        .permanent(P1, gold)
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let gold = s.find_on_battlefield_named(P1, "Test Gold").unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &INVASION_OF_RAVNICA_GUILDPACT_PARAGON,
        vec![],
        Payment::from_pool(),
    ));
    for illegal in [gold, forest] {
        assert!(
            apply(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![Target::Object(illegal)]
                },
                &ApplyFlags::NONE
            )
            .is_err(),
            "exactly two colors / a land"
        );
    }
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
}

/// Guildpact Paragon: "Whenever you cast a spell that's exactly two colors,
/// look at the top six cards of your library. You may reveal a card that's
/// exactly two colors from among them and put it into your hand."
#[test]
fn guildpact_paragon_finds_a_two_color_card_when_you_cast_one() {
    let gold = CardDefinition::instant(
        OracleId::from_static("test-mom-m-gold-instant"),
        "Test Gold Instant",
        "{W}{U}",
    )
    .spell(vec![], Effect::gain_life(1));
    let s = Scenario::new()
        .battlefield_transformed(P0, &[INVASION_OF_RAVNICA_GUILDPACT_PARAGON])
        .card_in_hand(P0, gold)
        .library(
            P0,
            &[
                GRIZZLY_BEARS,
                RIKU_OF_MANY_PATHS,
                TAII_WAKEEN_PERFECT_SHOT,
                FOREST,
            ],
        )
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let paragon = s
        .find_on_battlefield(P0, &INVASION_OF_RAVNICA_GUILDPACT_PARAGON)
        .unwrap();
    let c = s.characteristics(paragon).unwrap();
    assert!(c.types.contains(&CardType::Artifact) && c.is_creature());
    let s = cast(
        &s,
        P0,
        &OracleId::from_static("test-mom-m-gold-instant"),
        vec![],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let baral = find_in_library(&s, P0, &RIKU_OF_MANY_PATHS).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![baral]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "three colors"
    );
    let helix = find_in_library(&s, P0, &TAII_WAKEEN_PERFECT_SHOT).unwrap();
    let s = choose(&s, P0, vec![helix]);
    assert!(s.find_in_hand(P0, &TAII_WAKEEN_PERFECT_SHOT).is_some());
}

/// Flywheel Racer: "Vigilance. {T}: Add one mana of any color. Activate only
/// if this permanent is a creature. Crew 1"
#[test]
fn flywheel_racer_taps_for_mana_only_while_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[FLYWHEEL_RACER, GRIZZLY_BEARS])
        .build();
    let racer = s.find_on_battlefield(P0, &FLYWHEEL_RACER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let mana_i = s
        .abilities_of(racer)
        .iter()
        .position(|a| matches!(a, Ability::Activated(a) if a.mana_ability))
        .unwrap();
    assert!(activate_for_mana(&s, P0, racer, mana_i, Payment::default(), ManaType::Red).is_err());
    let i = ability_index(&s, racer, "Crew");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            racer,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Tap(vec![bears])],
                ..Payment::default()
            },
        )
        .unwrap(),
    );
    assert_eq!(s.characteristics(racer).unwrap().power, Some(3));
    let s = activate_for_mana(&s, P0, racer, mana_i, Payment::default(), ManaType::Red).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 1);
}

/// Halo Hopper: "Convoke"
#[test]
fn halo_hopper_is_cast_by_tapping_creatures() {
    let s = Scenario::new()
        .hand(P0, &[HALO_HOPPER])
        .battlefield(P0, &[GRIZZLY_BEARS, BEAR_CUB])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let tapped = s.creatures_controlled_by(P0);
    let s = resolve_top(&cast(
        &s,
        P0,
        &HALO_HOPPER,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Convoke(tapped)],
            ..Payment::from_pool()
        },
    ));
    assert!(s.find_on_battlefield(P0, &HALO_HOPPER).is_some());
}

/// Phyrexian Archivist: "Reach. {2}, {T}: Put target card from a graveyard on
/// the bottom of its owner's library."
#[test]
fn phyrexian_archivist_sinks_a_graveyard_card() {
    let s = Scenario::new()
        .battlefield(P0, &[PHYREXIAN_ARCHIVIST])
        .graveyard(P1, &[GRIZZLY_BEARS])
        .library(P1, &[FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let archivist = s.find_on_battlefield(P0, &PHYREXIAN_ARCHIVIST).unwrap();
    let bears = s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, archivist, "bottom of its owner");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            archivist,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_none());
    let last = *s.player(P1).library.last().unwrap();
    assert_eq!(s.object(last).unwrap().card.oracle_id, Some(GRIZZLY_BEARS));
}

/// Realmbreaker, the Invasion Tree: "{2}, {T}: Target opponent mills three
/// cards. Put a land card from their graveyard onto the battlefield tapped
/// under your control. It gains 'If this land would leave the battlefield,
/// exile it instead of putting it anywhere else.'"
#[test]
fn realmbreaker_steals_a_land_from_the_milled_cards() {
    let s = Scenario::new()
        .battlefield(P0, &[REALMBREAKER_THE_INVASION_TREE])
        .library(P1, &[GRIZZLY_BEARS, MOUNTAIN, ISLAND, SWAMP])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let tree = s
        .find_on_battlefield(P0, &REALMBREAKER_THE_INVASION_TREE)
        .unwrap();
    let i = ability_index(&s, tree, "mills three");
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
    let mountain = s.find_in_graveyard(P1, &MOUNTAIN).unwrap();
    let s = if matches!(s.pending, Some(Decision::EffectChoice { .. })) {
        choose(&s, P0, vec![mountain])
    } else {
        s
    };
    let stolen = s
        .permanents()
        .find(|o| o.controller == P0 && o.card.name == "Mountain")
        .expect("a Mountain under P0's control");
    assert!(stolen.tapped);
}

/// Skittering Surveyor: "When this creature enters, you may search your
/// library for a basic land card, reveal it, put it into your hand, then
/// shuffle."
#[test]
fn skittering_surveyor_fetches_a_basic_land() {
    let s = Scenario::new()
        .hand(P0, &[SKITTERING_SURVEYOR])
        .library(P0, &[GRIZZLY_BEARS, FOREST])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SKITTERING_SURVEYOR,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let s = if matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Optional { .. },
            ..
        })
    ) {
        option(&s, P0, 1)
    } else {
        s
    };
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Sword of Once and Future: "Equipped creature gets +2/+2 and has
/// protection from blue and from black. Whenever equipped creature deals
/// combat damage to a player, surveil 2. Then you may cast an instant or
/// sorcery spell with mana value 2 or less from your graveyard without paying
/// its mana cost. If that spell would be put into your graveyard, exile it
/// instead."
#[test]
fn sword_of_once_and_future_recasts_a_cheap_spell_from_the_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &SWORD_OF_ONCE_AND_FUTURE, P0, &GRIZZLY_BEARS)
        .graveyard(P0, &[LIGHTNING_BOLT, SERRA_ANGEL])
        .library(P0, &[FOREST, MOUNTAIN])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(4), Some(4)));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bears], P1);
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = resolve_top(&s);
    let s = keep_all(&s);
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let s = cast_from(&s, P0, bolt, vec![Target::Player(P1)], free()).unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 20 - 4 - 3);
    assert!(s.find_in_graveyard(P0, &LIGHTNING_BOLT).is_none());
    assert!(
        s.exile
            .iter()
            .any(|id| s.object(*id).unwrap().card.name == "Lightning Bolt")
    );
}

/// Urn of Godfire: "{2}: Add one mana of any color. {6}, {T}, Sacrifice this
/// artifact: Destroy target creature or enchantment."
#[test]
fn urn_of_godfire_makes_mana_and_destroys_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[URN_OF_GODFIRE])
        .battlefield(P1, &[SERRA_ANGEL, SOL_RING])
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let urn = s.find_on_battlefield(P0, &URN_OF_GODFIRE).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let thopter = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    let i = ability_index(&s, urn, "Destroy target creature or enchantment");
    assert!(
        activate(
            &s,
            P0,
            urn,
            i,
            vec![Target::Object(thopter)],
            Payment::from_pool()
        )
        .is_err(),
        "a noncreature artifact"
    );
    let s2 = resolve_top(
        &activate(
            &s,
            P0,
            urn,
            i,
            vec![Target::Object(angel)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s2.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert!(s2.find_on_battlefield(P0, &URN_OF_GODFIRE).is_none());
    let mana_i = s
        .abilities_of(urn)
        .iter()
        .position(|a| matches!(a, Ability::Activated(a) if a.mana_ability))
        .unwrap();
    let s3 = activate_for_mana(&s, P0, urn, mana_i, Payment::default(), ManaType::Blue).unwrap();
    assert_eq!(s3.player(P0).mana_pool.get(ManaType::Blue), 1);
}
