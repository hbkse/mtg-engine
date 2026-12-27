//! Adventurer cards (rule 716): casting a card as its Adventure, the
//! spell's characteristics on the stack, going on an adventure in exile and
//! casting the card from there. The Hobbit's Bilbo Baggins, Burglar // Take
//! a Glance and Smaug, the Great Calamity // Spew Flame are the vehicles,
//! with a test adventurer whose Adventure is an instant.

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

/// A 3/3 for {3}{G} whose Adventure is an instant: "Test Outing {G}: You
/// gain 3 life."
fn test_adventurer() -> CardDefinition {
    let id = OracleId::new("test-adventurer");
    CardDefinition::creature(
        id.clone(),
        "Test Adventurer",
        "{3}{G}",
        &["Human", "Peasant"],
        3,
        3,
    )
    .with_adventure(
        CardDefinition::instant(id, "Test Outing", "{G}")
            .with_subtypes(&["Adventure"])
            .spell(vec![], Effect::gain_life(3)),
    )
}

fn in_exile(s: &GameState, name: &str) -> Vec<ObjectId> {
    s.exile
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().card.name == name)
        .collect()
}

/// Rules 716.2 / 716.3 / 716.3a / 716.3b: the inset frame's alternative
/// characteristics are the spell's: cast as an Adventure, the spell has only
/// the Adventure's characteristics: its name, mana cost, color and types,
/// and only that cost is paid. Cast normally, it's the creature.
#[test]
fn an_adventure_spell_has_only_the_adventures_characteristics() {
    let s = Scenario::new()
        .hand(P0, &[BILBO_BAGGINS_BURGLAR_TAKE_A_GLANCE])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let bilbo = s
        .find_in_hand(P0, &BILBO_BAGGINS_BURGLAR_TAKE_A_GLANCE)
        .unwrap();
    // Rule 716.3: cast normally, it costs {2}{U}.
    assert!(matches!(
        cast_from(&s, P0, bilbo, vec![], Payment::from_pool()),
        Err(InvalidAction::CannotPayCost { .. })
    ));
    let s = cast_adventure(&s, P0, bilbo, vec![], Payment::from_pool()).unwrap();
    assert!(s.player(P0).mana_pool.is_empty(), "{{U}} paid");
    let spell = spell_at(&s, 0);
    let card = &s.object(spell).unwrap().card;
    assert_eq!(card.name, "Take a Glance");
    assert_eq!(card.types, vec![CardType::Sorcery]);
    assert_eq!(card.subtypes, vec!["Adventure".to_string()]);
    assert!(card.is_adventure());
    assert!(!card.is_legendary());
    assert_eq!(card.mana_value(), 1);
    assert_eq!(card.power, None);
    assert!(!s.is_creature(spell));
    assert_eq!(card.colors, vec![Color::Blue]);
}

/// Rule 716.3d: a resolved Adventure is exiled instead of going to the
/// graveyard, and its controller may then cast the card from exile (not as
/// an Adventure again); its opponent may not.
#[test]
fn a_resolved_adventure_goes_on_an_adventure_and_is_cast_from_exile() {
    let s = Scenario::new()
        .hand(P0, &[SMAUG_THE_GREAT_CALAMITY_SPEW_FLAME])
        .battlefield(P1, &[BEAR_CUB, BEAR_CUB])
        .mana(P0, ManaType::Red, 12)
        .mana(P1, ManaType::Red, 7)
        .build();
    let smaug = s
        .find_in_hand(P0, &SMAUG_THE_GREAT_CALAMITY_SPEW_FLAME)
        .unwrap();
    let bears = s.find_all_on_battlefield(P1, &BEAR_CUB);
    let s = cast_adventure(
        &s,
        P0,
        smaug,
        vec![Target::Object(bears[0])],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&s);
    assert!(s.object(bears[0]).is_none(), "Spew Flame dealt 5 damage");
    assert!(s.player(P0).graveyard.is_empty());
    let exiled = in_exile(&s, "Smaug, the Great Calamity");
    assert_eq!(exiled.len(), 1, "exiled with its normal characteristics");
    let exiled = exiled[0];
    assert_eq!(s.object(exiled).unwrap().on_adventure, Some(P0));
    assert!(s.object(exiled).unwrap().original_card.is_none());

    // It can't be cast as an Adventure this way (716.3d).
    assert_eq!(
        cast_adventure(
            &s,
            P0,
            exiled,
            vec![Target::Object(bears[1])],
            Payment::from_pool(),
        )
        .unwrap_err(),
        InvalidAction::WrongZone { object: exiled }
    );
    // Only the Adventure's controller may play it.
    let theirs = apply(&s, GameAction::pass(P0), &ApplyFlags::NONE).unwrap();
    assert_eq!(theirs.priority, Some(P1));
    assert_eq!(
        cast_from(&theirs, P1, exiled, vec![], Payment::from_pool()).unwrap_err(),
        InvalidAction::WrongZone { object: exiled }
    );

    let s = resolve_top(&cast_from(&s, P0, exiled, vec![], Payment::from_pool()).unwrap());
    let smaug = s
        .find_on_battlefield(P0, &SMAUG_THE_GREAT_CALAMITY_SPEW_FLAME)
        .expect("Smaug entered");
    assert_eq!(s.power(smaug), Some(5));
    assert!(s.exile.is_empty());
}

/// Rule 716.3d: the card on an adventure is cast by its normal rules: a
/// creature waits for sorcery timing (rule 307.1 / 302.1). Scenario puts a
/// card on an adventure directly.
#[test]
fn a_card_on_an_adventure_is_cast_with_its_normal_timing() {
    let s = Scenario::new()
        .on_adventure(P0, &[SMAUG_THE_GREAT_CALAMITY_SPEW_FLAME])
        .mana(P0, ManaType::Red, 7)
        .step(Step::Upkeep)
        .build();
    let smaug = in_exile(&s, "Smaug, the Great Calamity")[0];
    assert_eq!(s.object(smaug).unwrap().on_adventure, Some(P0));
    assert_eq!(
        cast_from(&s, P0, smaug, vec![], Payment::from_pool()).unwrap_err(),
        InvalidAction::SorceryTiming
    );
    // A plain exiled card isn't on an adventure.
    let plain = Scenario::new()
        .exile(P0, &[SMAUG_THE_GREAT_CALAMITY_SPEW_FLAME])
        .mana(P0, ManaType::Red, 7)
        .build();
    let smaug = in_exile(&plain, "Smaug, the Great Calamity")[0];
    assert_eq!(
        cast_from(&plain, P0, smaug, vec![], Payment::from_pool()).unwrap_err(),
        InvalidAction::WrongZone { object: smaug }
    );
}

/// Rules 716.3a / 601.3e: whether it can be cast is judged by the
/// Adventure's characteristics: an instant Adventure may be cast in the
/// upkeep, when its creature card can't.
#[test]
fn an_instant_adventure_is_cast_any_time_you_have_priority() {
    let s = Scenario::new()
        .card_in_hand(P0, test_adventurer())
        .mana(P0, ManaType::Green, 4)
        .step(Step::Upkeep)
        .build();
    let card = s.find_in_hand_named(P0, "Test Adventurer").unwrap();
    assert_eq!(
        cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap_err(),
        InvalidAction::SorceryTiming
    );
    let s = resolve_top(&cast_adventure(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).life, 23);
    let exiled = in_exile(&s, "Test Adventurer");
    assert_eq!(exiled.len(), 1);
    assert_eq!(s.object(exiled[0]).unwrap().on_adventure, Some(P0));
}

/// Rules 601.3 / 716.3: `cast_info` says which of the two may be cast now:
/// the creature, its Adventure, or both, in a player's own time and as an
/// effect that allows one kind of spell resolves.
#[test]
fn cast_info_says_whether_an_adventurer_can_be_cast_normally() {
    let build = |step| {
        Scenario::new()
            .card_in_hand(P0, test_adventurer())
            .hand(P0, &[GRIZZLY_BEARS])
            .mana(P0, ManaType::Green, 4)
            .step(step)
            .build()
    };
    let ways = |s: &GameState| {
        let card = s.find_in_hand_named(P0, "Test Adventurer").unwrap();
        let info = queries::cast_info(s, card, false).unwrap();
        (info.normally, info.adventure.unwrap().castable)
    };
    let s = build(Step::PrecombatMain);
    assert_eq!(ways(&s), (Some(true), true));
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let info = queries::cast_info(&s, bears, false).unwrap();
    assert_eq!(info.normally, None, "one way only");
    assert_eq!(ways(&build(Step::Upkeep)), (Some(false), true));

    let offer = |kind| {
        let hand = Objects::Matching(ObjectFilter::card_in_hand().you_own());
        let spells = ObjectFilter::spell().any_type(&[kind]);
        let effect = Effect::may_cast(hand, true).casting_spells(spells);
        let sorcery = CardDefinition::sorcery(OracleId::new("test-offer"), "Test Offer", "{0}")
            .spell(vec![], effect);
        let s = Scenario::new()
            .card_in_hand(P0, sorcery)
            .add_to(&build(Step::PrecombatMain));
        let offer = s.find_in_hand_named(P0, "Test Offer").unwrap();
        resolve_top(&cast_from(&s, P0, offer, vec![], Payment::default()).unwrap())
    };
    let s = offer(CardType::Instant);
    let card = s.find_in_hand_named(P0, "Test Adventurer").unwrap();
    assert_eq!(castable_now(&s), [card]);
    assert_eq!(ways(&s), (Some(false), true));
    let paid = cast_from(&s, P0, card, vec![], Payment::from_pool());
    assert!(paid.is_err(), "not from the hand for its mana cost either");
    let s = offer(CardType::Creature);
    assert_eq!(castable_now(&s).len(), 2);
    assert_eq!(ways(&s), (Some(true), false));
}

/// Rule 716.4: an Adventure that doesn't resolve (countered) goes to its
/// owner's graveyard as the card with its normal characteristics, and
/// can't be cast from there.
#[test]
fn a_countered_adventure_goes_to_the_graveyard_as_the_card() {
    let s = Scenario::new()
        .hand(P0, &[BILBO_BAGGINS_BURGLAR_TAKE_A_GLANCE])
        .hand(P1, &[CANCEL])
        .mana(P0, ManaType::Blue, 4)
        .mana(P1, ManaType::Blue, 3)
        .build();
    let bilbo = s
        .find_in_hand(P0, &BILBO_BAGGINS_BURGLAR_TAKE_A_GLANCE)
        .unwrap();
    let s = cast_adventure(&s, P0, bilbo, vec![], Payment::from_pool()).unwrap();
    let spell = spell_at(&s, 0);
    let s = apply(&s, GameAction::pass(P0), &ApplyFlags::NONE).unwrap();
    let s = cast(
        &s,
        P1,
        &CANCEL,
        vec![Target::Object(spell)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert!(s.stack.is_empty());
    let card = s
        .find_in_graveyard(P0, &BILBO_BAGGINS_BURGLAR_TAKE_A_GLANCE)
        .expect("in the graveyard");
    let obj = s.object(card).unwrap();
    assert_eq!(obj.card.name, "Bilbo Baggins, Burglar");
    assert!(!obj.card.is_adventure() && obj.original_card.is_none());
    assert!(s.exile.is_empty());
    assert_eq!(s.priority, Some(P0));
    assert_eq!(
        cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap_err(),
        InvalidAction::WrongZone { object: card }
    );
}

/// Rule 716.3c: a copy of an Adventure spell is an Adventure too, with only
/// the Adventure's characteristics; it ceases to exist as it leaves the
/// stack (707.10a), while the original goes on an adventure.
#[test]
fn a_copy_of_an_adventure_is_an_adventure() {
    let s = Scenario::new()
        .battlefield(P0, &[LITHOFORM_ENGINE])
        .card_in_hand(P0, test_adventurer())
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let engine = s.find_on_battlefield(P0, &LITHOFORM_ENGINE).unwrap();
    let card = s.find_in_hand_named(P0, "Test Adventurer").unwrap();
    let s = cast_adventure(&s, P0, card, vec![], Payment::from_pool()).unwrap();
    let spell = spell_at(&s, 0);
    let s = activate(
        &s,
        P0,
        engine,
        1,
        vec![Target::Object(spell)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.stack.len(), 2, "the copy and the original");
    let copy = s.object(spell_at(&s, 1)).unwrap();
    assert!(copy.is_copy);
    assert!(copy.card.is_adventure());
    assert_eq!(copy.card.name, "Test Outing");
    assert!(!s.is_creature(copy.id));
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.player(P0).life, 26);
    assert_eq!(s.exile.len(), 1, "only the card went on an adventure");
    let exiled = in_exile(&s, "Test Adventurer");
    assert_eq!(s.object(exiled[0]).unwrap().on_adventure, Some(P0));
}

/// Rules 716.3a / 601.3e / 716.3b: an Adventure is an instant or sorcery
/// spell for what applies as it's cast (Mocking Sprite's reduction) and
/// for cast triggers (prowess); the creature cast normally is neither.
#[test]
fn an_adventure_is_a_noncreature_spell_for_reductions_and_triggers() {
    let s = Scenario::new()
        .battlefield(P0, &[MOCKING_SPRITE, MONASTERY_SWIFTSPEAR])
        .hand(P0, &[SMAUG_THE_GREAT_CALAMITY_SPEW_FLAME])
        .mana(P0, ManaType::Red, 4)
        .build();
    let smaug = s
        .find_in_hand(P0, &SMAUG_THE_GREAT_CALAMITY_SPEW_FLAME)
        .unwrap();
    let sprite = s.find_on_battlefield(P0, &MOCKING_SPRITE).unwrap();
    let swiftspear = s.find_on_battlefield(P0, &MONASTERY_SWIFTSPEAR).unwrap();
    let s = cast_adventure(
        &s,
        P0,
        smaug,
        vec![Target::Object(sprite)],
        Payment::from_pool(),
    )
    .unwrap();
    assert!(s.player(P0).mana_pool.is_empty(), "{{4}}{{R}} less {{1}}");
    assert_eq!(s.stack.len(), 2, "prowess triggered");
    let s = resolve_top(&s);
    assert_eq!(s.power(swiftspear), Some(2));

    // Cast normally, Smaug costs its full {5}{R}{R}.
    let s = Scenario::new()
        .battlefield(P0, &[MOCKING_SPRITE])
        .hand(P0, &[SMAUG_THE_GREAT_CALAMITY_SPEW_FLAME])
        .mana(P0, ManaType::Red, 6)
        .build();
    assert!(matches!(
        try_cast(
            &s,
            P0,
            &SMAUG_THE_GREAT_CALAMITY_SPEW_FLAME,
            vec![],
            Payment::from_pool()
        ),
        Err(InvalidAction::CannotPayCost { .. })
    ));
}

/// Rule 716.3: only an adventurer card can be cast as an Adventure.
#[test]
fn a_card_without_an_adventure_cant_be_cast_as_one() {
    let s = Scenario::new()
        .hand(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 2)
        .build();
    let bear = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    assert!(matches!(
        cast_adventure(&s, P0, bear, vec![], Payment::from_pool()),
        Err(InvalidAction::InvalidChoice { .. })
    ));
}

/// Rule 716.5: a player choosing a card name may choose an Adventure's.
#[test]
fn an_adventures_name_may_be_chosen() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST, FOREST])
        .hand(P0, &[SORCEROUS_SPYGLASS])
        .build();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SORCEROUS_SPYGLASS,
        vec![],
        Payment::tap(&forests),
    ));
    let spyglass = enter_choice_for(&s, &SORCEROUS_SPYGLASS);
    let s = name(&s, P0, "take a glance");
    assert_eq!(
        s.object(spyglass).unwrap().chosen_name.as_deref(),
        Some("Take a Glance")
    );
}

/// A land whose Adventure is a sorcery: "Test Town — Land — Town, {T}: Add
/// {W}" with "Test Errand {1}{W}: You gain 2 life."
fn test_land_adventurer() -> CardDefinition {
    let id = OracleId::new("test-land-adventurer");
    CardDefinition::land(id.clone(), "Test Town")
        .with_subtypes(&["Town"])
        .with_ability(Ability::tap_for_mana(ManaType::White))
        .with_adventure(
            CardDefinition::sorcery(id, "Test Errand", "{1}{W}")
                .with_subtypes(&["Adventure"])
                .spell(vec![], Effect::gain_life(2)),
        )
}

/// Rules 716.3a / 716.3d / 305.1: a land card's Adventure is cast from the
/// hand like any sorcery (only its characteristics are evaluated); once it
/// resolves the card is on an adventure, and its controller may play it as a
/// land from exile (lands aren't cast), which is the turn's land play. The
/// opponent may not.
#[test]
fn a_land_on_an_adventure_is_played_from_exile() {
    let s = Scenario::new()
        .card_in_hand(P0, test_land_adventurer())
        .hand(P0, &[FOREST])
        .mana(P0, ManaType::White, 2)
        .build();
    let card = s.find_in_hand_named(P0, "Test Town").unwrap();
    let s = cast_adventure(&s, P0, card, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.object(spell_at(&s, 0)).unwrap().card.name, "Test Errand");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 22);
    let town = in_exile(&s, "Test Town")[0];
    assert_eq!(s.object(town).unwrap().on_adventure, Some(P0));
    assert!(cast_from(&s, P0, town, vec![], Payment::from_pool()).is_err());
    let theirs = apply(&s, GameAction::pass(P0), &ApplyFlags::NONE).unwrap();
    assert_eq!(theirs.priority, Some(P1));
    assert_eq!(
        apply(
            &theirs,
            GameAction::play_land(P1, town).build(),
            &ApplyFlags::NONE
        )
        .unwrap_err(),
        InvalidAction::WrongZone { object: town }
    );
    // Rule 305.2: it's a land play like any other.
    let forest_first = play_land(&s, P0, &FOREST);
    assert_eq!(
        apply(
            &forest_first,
            GameAction::play_land(P0, town).build(),
            &ApplyFlags::NONE
        )
        .unwrap_err(),
        InvalidAction::LandLimitReached
    );
    let s = act(&s, GameAction::play_land(P0, town).build());
    assert!(s.find_on_battlefield_named(P0, "Test Town").is_some());
    assert!(s.exile.is_empty());
    assert_eq!(s.lands_played_this_turn(P0), 1);
}

/// Rule 716.2a: "has an Adventure" is about the card: an adventurer card
/// in a graveyard has one, other cards don't.
#[test]
fn a_card_in_a_graveyard_has_an_adventure() {
    let count = CardDefinition::instant(OracleId::new("test-count"), "Count", "{0}").spell(
        vec![],
        Effect::GainLife {
            player: PlayerRef::Controller,
            amount: Amount::Aggregate {
                over: Objects::Matching(
                    ObjectFilter::card_in_graveyard().you_own().with_adventure(),
                ),
                what: Aggregate::Count,
            },
        },
    );
    let s = Scenario::new()
        .card_in_graveyard(P0, test_adventurer())
        .graveyard(P0, &[LIGHTNING_BOLT, GRIZZLY_BEARS])
        .card_in_hand(P0, count)
        .build();
    let card = s.find_in_hand_named(P0, "Count").unwrap();

    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());

    assert_eq!(s.player(P0).life, 21);
}

/// Rule 716.2a: a creature spell cast normally still has an Adventure
/// ("permanent spells you cast that have an Adventure cost {1} less"),
/// and a spell cast as its Adventure has one too.
#[test]
fn a_spell_has_an_adventure_whether_or_not_it_uses_it() {
    let discount = |spells: ObjectFilter| {
        CardDefinition::enchantment(OracleId::new("test-discount"), "Discount", "{0}").with_ability(
            Ability::Static(StaticAbility::CostReduction {
                spells,
                amount: 1,
                per: None,
            }),
        )
    };
    let s = Scenario::new()
        .permanent(
            P0,
            discount(
                ObjectFilter::spell()
                    .any_type(&CardType::PERMANENT_TYPES)
                    .with_adventure(),
            ),
        )
        .card_in_hand(P0, test_adventurer())
        .mana(P0, ManaType::Green, 3)
        .build();
    let card = s.find_in_hand_named(P0, "Test Adventurer").unwrap();
    let s = cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap();
    assert!(s.player(P0).mana_pool.is_empty(), "{{3}}{{G}} less {{1}}");

    // Cast as its Adventure, it has one too.
    let watcher = CardDefinition::enchantment(OracleId::new("test-watcher"), "Watcher", "{0}")
        .with_ability(
            Ability::triggered(
                Trigger::you_cast(ObjectFilter::spell().with_adventure()),
                vec![],
                Effect::gain_life(1),
            )
            .with_text("Whenever you cast a spell that has an Adventure, you gain 1 life."),
        );
    let s = Scenario::new()
        .permanent(P0, watcher)
        .card_in_hand(P0, test_adventurer())
        .mana(P0, ManaType::Green, 1)
        .build();
    let card = s.find_in_hand_named(P0, "Test Adventurer").unwrap();
    let s = cast_adventure(&s, P0, card, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.stack.len(), 2, "the cast trigger");
    // A spell without one isn't reduced.
    let s = Scenario::new()
        .permanent(P0, discount(ObjectFilter::spell().with_adventure()))
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 1)
        .build();
    assert!(try_cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()).is_err());
}

/// Rules 716.3d / 305.1: a land card exiled without going on an adventure
/// isn't played from exile.
#[test]
fn a_land_merely_exiled_is_not_played() {
    let s = Scenario::new()
        .card_in_exile(P0, test_land_adventurer())
        .build();
    let town = in_exile(&s, "Test Town")[0];
    assert_eq!(
        apply(
            &s,
            GameAction::play_land(P0, town).build(),
            &ApplyFlags::NONE
        )
        .unwrap_err(),
        InvalidAction::WrongZone { object: town }
    );
}

/// Rules 601.3 / 716.3a / 716.3d: a permission to cast a card from a
/// graveyard only as its Adventure (Mosswood Dreadknight's) allows the
/// Adventure and not the creature; the Adventure is then exiled on an
/// adventure, and the creature may be cast from there. The queries agree.
#[test]
fn a_permission_to_cast_only_as_an_adventure_allows_only_the_adventure() {
    let s = Scenario::new()
        .battlefield(P0, &[MOSSWOOD_DREADKNIGHT_DREAD_WHISPERS])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .unknown_library(P0, 3)
        .build();
    let knight = s
        .find_on_battlefield(P0, &MOSSWOOD_DREADKNIGHT_DREAD_WHISPERS)
        .unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(knight)],
        Payment::from_pool(),
    ));
    // The dies trigger.
    let s = resolve_top(&s);
    let card = s
        .find_in_graveyard(P0, &MOSSWOOD_DREADKNIGHT_DREAD_WHISPERS)
        .unwrap();
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Black, 2)
        .add_to(&s);
    assert!(queries::can_cast_as_adventure(&s, card));
    assert!(
        cast_from(&s, P0, card, vec![], Payment::from_pool()).is_err(),
        "not as the creature"
    );
    let info = queries::cast_info(&s, card, false).unwrap();
    assert!(info.adventure.is_some_and(|a| a.castable));

    let s = resolve_top(&cast_adventure(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    let exiled = exiled(&s, &MOSSWOOD_DREADKNIGHT_DREAD_WHISPERS);
    assert!(
        s.find_in_graveyard(P0, &MOSSWOOD_DREADKNIGHT_DREAD_WHISPERS)
            .is_none()
    );
    let s = cast_from(&s, P0, exiled, vec![], Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    assert!(
        s.find_on_battlefield(P0, &MOSSWOOD_DREADKNIGHT_DREAD_WHISPERS)
            .is_some()
    );
}

/// Rules 601.3e / 716.3: a restriction on casting from a zone judges the
/// spell as it would be cast: an adventurer creature card cast from exile
/// as its instant Adventure is a noncreature spell, which Soulless Jailer
/// stops; cast as the creature, it isn't.
#[test]
fn a_cast_restriction_judges_the_adventure_spell_not_the_card() {
    let reach = CardDefinition::enchantment(OracleId::new("test-reach"), "Test Reach", "{0}")
        .with_ability(Ability::Static(StaticAbility::may_play(
            ObjectFilter::card_in_exile().you_own(),
        )));
    let s = Scenario::new()
        .permanent(P0, reach)
        .battlefield(P1, &[SOULLESS_JAILER])
        .card_in_exile(P0, test_adventurer())
        .mana(P0, ManaType::Green, 4)
        .build();
    let card = in_exile(&s, "Test Adventurer")[0];
    assert!(
        cast_adventure(&s, P0, card, vec![], Payment::from_pool()).is_err(),
        "a noncreature spell from exile"
    );
    assert!(cast_from(&s, P0, card, vec![], Payment::from_pool()).is_ok());
}

/// Rules 601.3 / 716.3a: "you may cast a spell with mana value 2 or less
/// from your hand" judges each spell a card could be cast as: the test
/// adventurer (a 4-mana creature card) is offered for its 1-mana Adventure
/// and may be cast only as it; a card no spell of which fits isn't offered.
#[test]
fn a_cast_by_mana_value_offers_a_card_whose_adventure_fits() {
    let id = OracleId::new("test-dig");
    let dig = CardDefinition::sorcery(id, "Test Dig", "{0}").spell(
        vec![],
        Effect::may_cast(
            Objects::Matching(ObjectFilter::card_in_hand().you_own()),
            true,
        )
        .cast_mana_value_at_most(Amount::Fixed(2)),
    );
    let big = CardDefinition::creature(
        OracleId::new("test-big"),
        "Test Big",
        "{4}{G}",
        &["Beast"],
        5,
        5,
    );
    let s = Scenario::new()
        .card_in_hand(P0, dig)
        .card_in_hand(P0, test_adventurer())
        .card_in_hand(P0, big)
        .build();
    let named = |s: &GameState, name: &str| {
        s.player(P0)
            .hand
            .iter()
            .copied()
            .find(|id| s.object(*id).unwrap().card.name == name)
            .unwrap()
    };
    let dig = named(&s, "Test Dig");
    let s = resolve_top(&cast_from(&s, P0, dig, vec![], Payment::default()).unwrap());
    let adventurer = s
        .player(P0)
        .hand
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.name == "Test Adventurer")
        .unwrap();
    // The only card offered, at once: the 5-mana Beast has no spell that fits.
    assert!(
        matches!(
            s.pending,
            Some(Decision::EffectChoice {
                choice: EffectChoice::CastIfAble { card, .. },
                ..
            }) if card == adventurer
        ),
        "{:?}",
        s.pending
    );
    assert!(
        cast_from(&s, P0, adventurer, vec![], free()).is_err(),
        "the creature spell's mana value is 4"
    );
    let s = resolve_top(&cast_adventure(&s, P0, adventurer, vec![], free()).unwrap());
    assert_eq!(s.player(P0).life, 23);
}
