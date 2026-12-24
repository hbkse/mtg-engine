//! Behaviour tests for the blue Ravnica: City of Guilds (RAV) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Dizzy Spell: "Transmute {1}{U}{U}": discarded as a sorcery, it finds a
/// card with mana value 1 (the Lightning Bolt, not the Grizzly Bears).
#[test]
fn dizzy_spell_transmutes_for_a_one_drop() {
    let s = Scenario::new()
        .hand(P0, &[DIZZY_SPELL])
        .library(P0, &[GRIZZLY_BEARS, LIGHTNING_BOLT])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let card = s.find_in_hand(P0, &DIZZY_SPELL).unwrap();
    let index = ability_index(&s, card, "Transmute");
    let s = resolve_top(&activate(&s, P0, card, index, vec![], Payment::from_pool()).unwrap());
    let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![bears]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let bolt = find_in_library(&s, P0, &LIGHTNING_BOLT).unwrap();
    let s = choose(&s, P0, vec![bolt]);
    assert!(s.find_in_hand(P0, &LIGHTNING_BOLT).is_some());
    assert!(s.find_in_graveyard(P0, &DIZZY_SPELL).is_some());
}

/// Dizzy Spell: "Target creature gets -3/-0 until end of turn."
#[test]
fn dizzy_spell_shrinks_power() {
    let s = Scenario::new()
        .hand(P0, &[DIZZY_SPELL])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DIZZY_SPELL,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(giant), Some(0));
    assert_eq!(s.toughness(giant), Some(3));
}

/// P0 casts Lava Spike at P1 and passes; P1 holds Remand and two Islands'
/// worth of blue mana.
fn spike_then_remand(sc: Scenario) -> GameState {
    let s = sc
        .mana(P0, ManaType::Red, 1)
        .hand(P0, &[LAVA_SPIKE])
        .hand(P1, &[REMAND])
        .library(P1, &[FOREST])
        .mana(P1, ManaType::Blue, 2)
        .build();
    let s = cast(
        &s,
        P0,
        &LAVA_SPIKE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let spike = s.stack[0].source_object();
    let s = apply(&s, GameAction::pass(P0), &ApplyFlags::NONE).unwrap();
    let s = cast(
        &s,
        P1,
        &REMAND,
        vec![Target::Object(spike)],
        Payment::from_pool(),
    );
    resolve_top(&s)
}

/// Remand: "Counter target spell. If that spell is countered this way, put
/// it into its owner's hand instead of into that player's graveyard. Draw a
/// card."
#[test]
fn remand_returns_the_spell_to_its_owners_hand_and_draws() {
    let s = spike_then_remand(Scenario::new());
    assert!(s.stack.is_empty());
    assert!(s.find_in_hand(P0, &LAVA_SPIKE).is_some());
    assert!(s.find_in_graveyard(P0, &LAVA_SPIKE).is_none());
    assert_eq!(s.player(P1).life, 20);
    assert!(s.find_in_hand(P1, &FOREST).is_some(), "drew a card");
}

/// Remand ruling: "Remand can target a spell that can't be countered. That
/// spell won't be countered or returned to its owner's hand, but you'll
/// draw a card."
#[test]
fn remand_still_draws_when_the_spell_cant_be_countered() {
    let shield = CardDefinition::enchantment(OracleId::new("test-shield"), "Test Shield", "{0}")
        .with_ability(Ability::Static(StaticAbility::cant_be_countered(
            ObjectFilter::spell(),
        )));
    let s = spike_then_remand(Scenario::new().permanent(P0, shield));
    assert_eq!(s.stack.len(), 1, "Lava Spike is still on the stack");
    assert!(s.find_in_hand(P1, &FOREST).is_some(), "drew a card");
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 17);
}

/// Wizened Snitches: "Players play with the top card of their libraries
/// revealed": its controller's and the opponent's.
#[test]
fn wizened_snitches_reveals_every_players_top_card() {
    let s = Scenario::new()
        .battlefield(P0, &[WIZENED_SNITCHES])
        .library(P0, &[FOREST, ISLAND])
        .library(P1, &[SWAMP, MOUNTAIN])
        .build();
    assert!(s.top_card_revealed(P0));
    assert!(s.top_card_revealed(P1));
    let without = Scenario::new().library(P1, &[SWAMP]).build();
    assert!(!without.top_card_revealed(P1));
}

// ----- Radiance, transmute, Auras and enchantments -----

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on the battlefield"))
}

/// Wojek Siren: "Radiance - Target creature and each other creature that
/// shares a color with it get +1/+1 until end of turn." The set is judged
/// on resolution; Serra Angel (white) shares white with the red-white
/// Boros Reckoner, not with the green Bears.
#[test]
fn wojek_siren_pumps_every_creature_sharing_a_color() {
    let s = Scenario::new()
        .battlefield(P0, &[SERRA_ANGEL, BOROS_RECKONER, GRIZZLY_BEARS])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[WOJEK_SIREN])
        .mana(P0, ManaType::White, 1)
        .build();
    let serra = bf(&s, P0, &SERRA_ANGEL);
    let s = resolve_top(&cast(
        &s,
        P0,
        &WOJEK_SIREN,
        vec![Target::Object(serra)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(serra), Some(5));
    assert_eq!(s.power(bf(&s, P0, &BOROS_RECKONER)), Some(4));
    assert_eq!(
        s.power(bf(&s, P1, &SAVANNAH_LIONS)),
        Some(3),
        "even the opponent's"
    );
    assert_eq!(s.power(bf(&s, P0, &GRIZZLY_BEARS)), Some(2));
}

/// Wojek Siren ruling (Radiance): a colorless creature shares a color with
/// nothing, so only it is affected.
#[test]
fn wojek_siren_on_a_colorless_creature_pumps_only_it() {
    let s = Scenario::new()
        .battlefield(P0, &[ORNITHOPTER])
        .battlefield(P1, &[ORNITHOPTER])
        .hand(P0, &[WOJEK_SIREN])
        .mana(P0, ManaType::White, 1)
        .build();
    let mine = bf(&s, P0, &ORNITHOPTER);
    let s = resolve_top(&cast(
        &s,
        P0,
        &WOJEK_SIREN,
        vec![Target::Object(mine)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(mine), Some(1));
    assert_eq!(s.power(bf(&s, P1, &ORNITHOPTER)), Some(0));
}

/// Wojek Apothecary: "Radiance - {T}: Prevent the next 1 damage that would
/// be dealt to target creature and each other creature that shares a color
/// with it this turn." One shield each: Serra Angel and Savannah Lions
/// (both white) each prevent 1 of 2, the green Bears take it all.
#[test]
fn wojek_apothecary_shields_each_creature_sharing_a_color() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[WOJEK_APOTHECARY, SERRA_ANGEL, COURIER_HAWK, GRIZZLY_BEARS],
        )
        .hand(P1, &[SHOCK, SHOCK, SHOCK])
        .mana(P1, ManaType::Red, 3)
        .build();
    let apothecary = bf(&s, P0, &WOJEK_APOTHECARY);
    let serra = bf(&s, P0, &SERRA_ANGEL);
    let hawk = bf(&s, P0, &COURIER_HAWK);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, apothecary, "Prevent the next 1");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            apothecary,
            i,
            vec![Target::Object(serra)],
            Payment::default(),
        )
        .unwrap(),
    );
    let mut s = act(&s, GameAction::pass(P0));
    for target in [serra, hawk, bears] {
        s = resolve_top(&cast(
            &s,
            P1,
            &SHOCK,
            vec![Target::Object(target)],
            Payment::from_pool(),
        ));
        s = act(&s, GameAction::pass(P0));
    }
    assert_eq!(s.object(serra).unwrap().damage, 1);
    assert_eq!(s.object(hawk).unwrap().damage, 1);
    assert!(
        s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some(),
        "no shield: 2 damage"
    );
}

/// Cerulean Sphinx: "Flying. {U}: This creature's owner shuffles it into
/// their library."
#[test]
fn cerulean_sphinx_shuffles_itself_into_its_owners_library() {
    let s = Scenario::new()
        .battlefield(P0, &[CERULEAN_SPHINX])
        .library(P0, &[PLAINS])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let sphinx = bf(&s, P0, &CERULEAN_SPHINX);
    assert!(s.has_keyword(sphinx, Keyword::Flying));
    let i = ability_index(&s, sphinx, "shuffles it");
    let s = resolve_top(&activate(&s, P0, sphinx, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P0, &CERULEAN_SPHINX).is_none());
    assert!(find_in_library(&s, P0, &CERULEAN_SPHINX).is_some());
    assert_eq!(s.player(P0).library.len(), 2);
}

/// Cerulean Sphinx: "owner" shuffles it, even when the opponent controls it.
#[test]
fn cerulean_sphinx_stolen_goes_to_its_owners_library() {
    let s = Scenario::new()
        .battlefield(P0, &[CERULEAN_SPHINX])
        .hand(P0, &[HARMLESS_OFFERING])
        .mana(P0, ManaType::Red, 3)
        .mana(P1, ManaType::Blue, 1)
        .build();
    let sphinx = bf(&s, P0, &CERULEAN_SPHINX);
    let s = give_away(&s, P0, sphinx);
    let sphinx = bf(&s, P1, &CERULEAN_SPHINX);
    let s = act(&s, GameAction::pass(P0));
    let i = ability_index(&s, sphinx, "shuffles it");
    let s = resolve_top(&activate(&s, P1, sphinx, i, vec![], Payment::from_pool()).unwrap());
    assert!(find_in_library(&s, P0, &CERULEAN_SPHINX).is_some());
    assert!(find_in_library(&s, P1, &CERULEAN_SPHINX).is_none());
}

/// Compulsive Research: "Target player draws three cards. Then that player
/// discards two cards unless they discard a land card." Discarding a land.
#[test]
fn compulsive_research_discarding_a_land_costs_one_card() {
    let s = Scenario::new()
        .hand(P0, &[COMPULSIVE_RESEARCH])
        .library(P0, &[PLAINS, GRIZZLY_BEARS, SHOCK, SHOCK])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &COMPULSIVE_RESEARCH,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), 3);
    let plains = s.find_in_hand(P0, &PLAINS).unwrap();
    let s = choose(&s, P0, vec![plains]);
    assert_eq!(s.player(P0).hand.len(), 2);
    assert!(s.find_in_graveyard(P0, &PLAINS).is_some());
}

/// Compulsive Research: declining the land means discarding two cards.
#[test]
fn compulsive_research_otherwise_discards_two() {
    let s = Scenario::new()
        .hand(P0, &[COMPULSIVE_RESEARCH])
        .library(P0, &[PLAINS, GRIZZLY_BEARS, SHOCK, SHOCK])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &COMPULSIVE_RESEARCH,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    let s = choose(&s, P0, vec![]);
    let hand = s.player(P0).hand.clone();
    let s = choose(&s, P0, hand[..2].to_vec());
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Compulsive Research: the opponent can be the target, and they draw.
#[test]
fn compulsive_research_can_target_the_opponent() {
    let s = Scenario::new()
        .hand(P0, &[COMPULSIVE_RESEARCH])
        .library(P1, &[GRIZZLY_BEARS, SHOCK, SHOCK, SHOCK])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &COMPULSIVE_RESEARCH,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).hand.len(), 3);
    assert!(matches!(s.pending, Some(Decision::EffectChoice { .. })));
}

/// Copy Enchantment: "You may have this enchantment enter as a copy of any
/// enchantment on the battlefield." Copying Crusade (white creatures get
/// +1/+1): two of them make Serra Angel 6/6. It can also copy nothing.
#[test]
fn copy_enchantment_enters_as_a_copy() {
    let s = Scenario::new()
        .battlefield(P0, &[SERRA_ANGEL])
        .battlefield(P1, &[CRUSADE])
        .hand(P0, &[COPY_ENCHANTMENT])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let serra = bf(&s, P0, &SERRA_ANGEL);
    assert_eq!(s.power(serra), Some(5));
    let s = resolve_top(&cast(
        &s,
        P0,
        &COPY_ENCHANTMENT,
        vec![],
        Payment::from_pool(),
    ));
    let Some(Decision::EnterAsCopy { candidates, .. }) = &s.pending else {
        panic!("expected the copy choice, got {:?}", s.pending);
    };
    assert_eq!(candidates.len(), 1);
    let crusade = candidates[0];
    let s = choose(&s, P0, vec![crusade]);
    assert_eq!(s.power(serra), Some(6));
    let copy = s
        .battlefield
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().controller == P0 && *id != serra)
        .unwrap();
    assert_eq!(s.characteristics(copy).unwrap().name, "Crusade");
}

/// Copy Enchantment: "You may" copy nothing: it stays Copy Enchantment.
#[test]
fn copy_enchantment_may_copy_nothing() {
    let s = Scenario::new()
        .battlefield(P1, &[CRUSADE])
        .hand(P0, &[COPY_ENCHANTMENT])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &COPY_ENCHANTMENT,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose(&s, P0, vec![]);
    assert!(s.find_on_battlefield(P0, &COPY_ENCHANTMENT).is_some());
}

/// Drake Familiar: "Flying. When this creature enters, sacrifice it unless
/// you return an enchantment to its owner's hand." Any enchantment, an
/// opponent's included.
#[test]
fn drake_familiar_returns_any_enchantment() {
    let s = Scenario::new()
        .battlefield(P1, &[CRUSADE])
        .hand(P0, &[DRAKE_FAMILIAR])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &DRAKE_FAMILIAR,
        vec![],
        Payment::from_pool(),
    )));
    let crusade = bf(&s, P1, &CRUSADE);
    let s = choose(&s, P0, vec![crusade]);
    assert!(
        s.find_in_hand(P1, &CRUSADE).is_some(),
        "to its owner's hand"
    );
    let drake = bf(&s, P0, &DRAKE_FAMILIAR);
    assert!(s.has_keyword(drake, Keyword::Flying));
}

/// Drake Familiar: with no enchantment (or by choice) it's sacrificed.
#[test]
fn drake_familiar_is_sacrificed_without_an_enchantment() {
    let s = Scenario::new()
        .hand(P0, &[DRAKE_FAMILIAR])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &DRAKE_FAMILIAR,
        vec![],
        Payment::from_pool(),
    )));
    assert!(s.find_on_battlefield(P0, &DRAKE_FAMILIAR).is_none());
    assert!(s.find_in_graveyard(P0, &DRAKE_FAMILIAR).is_some());

    let s = Scenario::new()
        .battlefield(P1, &[CRUSADE])
        .hand(P0, &[DRAKE_FAMILIAR])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &DRAKE_FAMILIAR,
        vec![],
        Payment::from_pool(),
    )));
    let s = settle(&choose(&s, P0, vec![]));
    assert!(s.find_in_graveyard(P0, &DRAKE_FAMILIAR).is_some());
    assert!(s.find_on_battlefield(P1, &CRUSADE).is_some());
}

/// Dream Leash: "You can't choose an untapped permanent as this spell's
/// target as you cast it. You control enchanted permanent." Once it's on
/// the battlefield the permanent may untap (ruling).
#[test]
fn dream_leash_takes_a_tapped_permanent_only() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .battlefield_tapped(P1, &[HILL_GIANT])
        .hand(P0, &[DREAM_LEASH])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    assert!(
        try_cast(
            &s,
            P0,
            &DREAM_LEASH,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = resolve_top(&cast(
        &s,
        P0,
        &DREAM_LEASH,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).expect("now P0's");
    assert!(s.object(giant).unwrap().tapped);
    assert_eq!(
        s.object(giant).unwrap().controller,
        P0,
        "untapped, still controlled"
    );
}

/// Drift of Phantasms: "Defender. Flying. Transmute {1}{U}{U}": a card
/// with mana value 3 (Gate Hound).
#[test]
fn drift_of_phantasms_transmutes_for_a_three_drop() {
    let s = Scenario::new()
        .hand(P0, &[DRIFT_OF_PHANTASMS])
        .library(P0, &[GRIZZLY_BEARS, GATE_HOUND])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let card = s.find_in_hand(P0, &DRIFT_OF_PHANTASMS).unwrap();
    let i = ability_index(&s, card, "Transmute");
    let s = resolve_top(&activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap());
    let hound = find_in_library(&s, P0, &GATE_HOUND).unwrap();
    let s = choose(&s, P0, vec![hound]);
    assert!(s.find_in_hand(P0, &GATE_HOUND).is_some());
    assert!(s.find_in_graveyard(P0, &DRIFT_OF_PHANTASMS).is_some());

    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[DRIFT_OF_PHANTASMS])
        .build();
    let drift = bf(&s, P0, &DRIFT_OF_PHANTASMS);
    assert!(s.has_keyword(drift, Keyword::Flying));
    assert!(try_declare_attack(&s, P0, &[drift], P1).is_err());
}

/// Muddle the Mixture: "Counter target instant or sorcery spell." and
/// Transmute for a two-drop (Grizzly Bears).
#[test]
fn muddle_the_mixture_counters_an_instant_not_a_creature() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT, GRIZZLY_BEARS])
        .hand(P1, &[MUDDLE_THE_MIXTURE])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 2)
        .mana(P1, ManaType::Blue, 2)
        .build();
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let bears_spell = s.stack[0].source_object();
    assert!(
        {
            let s = act(&s, GameAction::pass(P0));
            try_cast(
                &s,
                P1,
                &MUDDLE_THE_MIXTURE,
                vec![Target::Object(bears_spell)],
                Payment::from_pool(),
            )
            .is_err()
        },
        "a creature spell isn't a legal target"
    );
    let s = resolve_top(&s);
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let bolt = s.stack[0].source_object();
    let s = act(&s, GameAction::pass(P0));
    let s = cast(
        &s,
        P1,
        &MUDDLE_THE_MIXTURE,
        vec![Target::Object(bolt)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 20, "the Bolt was countered");

    let s = Scenario::new()
        .hand(P0, &[MUDDLE_THE_MIXTURE])
        .library(P0, &[SHOCK, GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let card = s.find_in_hand(P0, &MUDDLE_THE_MIXTURE).unwrap();
    let i = ability_index(&s, card, "Transmute");
    let s = resolve_top(&activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap());
    let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
    let s = choose(&s, P0, vec![bears]);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
}

/// Ethereal Usher: "{U}, {T}: Target creature can't be blocked this turn.
/// Transmute {1}{U}{U}": a mana value 6 card (Conclave Equenaut).
#[test]
fn ethereal_usher_makes_a_creature_unblockable_and_transmutes() {
    let s = Scenario::new()
        .battlefield(P0, &[ETHEREAL_USHER, GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 1)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let usher = bf(&s, P0, &ETHEREAL_USHER);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, usher, "can't be blocked");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            usher,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[bears], P1);
    let s = to_declare_blockers(&s);
    let blocker = bf(&s, P1, &GRIZZLY_BEARS);
    assert!(try_declare_blocks(&s, P1, &[(blocker, bears)]).is_err());

    let s = Scenario::new()
        .hand(P0, &[ETHEREAL_USHER])
        .library(P0, &[SERRA_ANGEL, CONCLAVE_EQUENAUT])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let card = s.find_in_hand(P0, &ETHEREAL_USHER).unwrap();
    let i = ability_index(&s, card, "Transmute");
    let s = resolve_top(&activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap());
    let found = find_in_library(&s, P0, &CONCLAVE_EQUENAUT).unwrap();
    let s = choose(&s, P0, vec![found]);
    assert!(s.find_in_hand(P0, &CONCLAVE_EQUENAUT).is_some());
}

/// Grozoth: "Defender. When this creature enters, you may search your
/// library for any number of cards that have mana value 9 ... {4}: This
/// creature loses defender until end of turn. Transmute {1}{U}{U}."
#[test]
fn grozoth_searches_for_mana_value_nine_and_loses_defender() {
    let s = Scenario::new()
        .hand(P0, &[GROZOTH])
        .library(P0, &[GROZOTH, GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 9)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &GROZOTH,
        vec![],
        Payment::from_pool(),
    )));
    let s = option(&s, P0, 1);
    let other = find_in_library(&s, P0, &GROZOTH).unwrap();
    let s = settle(&choose(&s, P0, vec![other]));
    assert!(s.find_in_hand(P0, &GROZOTH).is_some());
    assert!(find_in_library(&s, P0, &GRIZZLY_BEARS).is_some());

    let s = Scenario::new()
        .battlefield(P0, &[GROZOTH])
        .mana(P0, ManaType::Blue, 4)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let grozoth = bf(&s, P0, &GROZOTH);
    let blocked = to_declare_attackers(&s);
    assert!(try_declare_attack(&blocked, P0, &[grozoth], P1).is_err());
    let i = ability_index(&s, grozoth, "loses defender");
    let s = resolve_top(&activate(&s, P0, grozoth, i, vec![], Payment::from_pool()).unwrap());
    let s = to_declare_attackers(&s);
    assert!(try_declare_attack(&s, P0, &[grozoth], P1).is_ok());
}

/// Tidewater Minion: "Defender. {4}: This creature loses defender until end
/// of turn. {T}: Untap target permanent."
#[test]
fn tidewater_minion_untaps_a_permanent_and_loses_defender() {
    let s = Scenario::new()
        .battlefield(P0, &[TIDEWATER_MINION])
        .battlefield_tapped(P0, &[PLAINS])
        .build();
    let minion = bf(&s, P0, &TIDEWATER_MINION);
    let plains = bf(&s, P0, &PLAINS);
    let i = ability_index(&s, minion, "Untap target");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            minion,
            i,
            vec![Target::Object(plains)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(!s.object(plains).unwrap().tapped);
    assert!(s.object(minion).unwrap().tapped);

    let s = Scenario::new()
        .battlefield(P0, &[TIDEWATER_MINION])
        .mana(P0, ManaType::Blue, 4)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let minion = bf(&s, P0, &TIDEWATER_MINION);
    let blocked = to_declare_attackers(&s);
    assert!(try_declare_attack(&blocked, P0, &[minion], P1).is_err());
    let i = ability_index(&s, minion, "loses defender");
    let s = resolve_top(&activate(&s, P0, minion, i, vec![], Payment::from_pool()).unwrap());
    let s = to_declare_attackers(&s);
    assert!(try_declare_attack(&s, P0, &[minion], P1).is_ok());
}

/// Flight of Fancy: "Enchant creature. When this Aura enters, draw two
/// cards. Enchanted creature has flying."
#[test]
fn flight_of_fancy_draws_two_and_grants_flying() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[FLIGHT_OF_FANCY])
        .library(P0, &[PLAINS, PLAINS, PLAINS])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &FLIGHT_OF_FANCY,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    )));
    assert!(s.has_keyword(bears, Keyword::Flying));
    assert_eq!(s.player(P0).hand.len(), 2);
}

/// Followed Footsteps: "At the beginning of your upkeep, create a token
/// that's a copy of enchanted creature."
#[test]
fn followed_footsteps_copies_the_enchanted_creature_each_upkeep() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT])
        .battlefield(P0, &[FOLLOWED_FOOTSTEPS])
        .attached(P0, &FOLLOWED_FOOTSTEPS, P1, &HILL_GIANT)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    let s = settle(&s);
    let giants: Vec<ObjectId> = s
        .battlefield
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().card.oracle_id == Some(HILL_GIANT.clone()))
        .collect();
    assert_eq!(giants.len(), 2);
    let token = giants
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.is_token)
        .expect("a token copy");
    assert_eq!(
        s.object(token).unwrap().controller,
        P0,
        "the Aura's controller gets it"
    );
}

/// Mark of Eviction: "At the beginning of your upkeep, return enchanted
/// creature and all Auras attached to that creature to their owners'
/// hands."
#[test]
fn mark_of_eviction_returns_the_creature_and_its_auras() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .attached(P0, &MARK_OF_EVICTION, P1, &GRIZZLY_BEARS)
        .attached(P1, &PACIFISM, P1, &GRIZZLY_BEARS)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    let s = settle(&s);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
    assert!(
        s.find_in_hand(P0, &MARK_OF_EVICTION).is_some(),
        "to its owner's hand"
    );
    assert!(s.find_in_hand(P1, &PACIFISM).is_some());
}

/// Halcyon Glaze: "Whenever you cast a creature spell, this enchantment
/// becomes a 4/4 Illusion creature with flying in addition to its other
/// types until end of turn." A noncreature spell doesn't.
#[test]
fn halcyon_glaze_becomes_a_creature_when_you_cast_a_creature_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[HALCYON_GLAZE])
        .hand(P0, &[GRIZZLY_BEARS, SHOCK])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let glaze = bf(&s, P0, &HALCYON_GLAZE);
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert!(!s.characteristics(glaze).unwrap().is_creature());
    let s = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    let s = {
        let mut s = s;
        while !s.stack.is_empty() && s.pending.is_none() {
            s = resolve_top(&s);
        }
        s
    };
    let c = s.characteristics(glaze).unwrap();
    assert!(c.is_creature() && c.has_subtype("Illusion"));
    assert_eq!((s.power(glaze), s.toughness(glaze)), (Some(4), Some(4)));
    assert!(s.has_keyword(glaze, Keyword::Flying));
}

/// Hunted Phantasm: "This creature can't be blocked. When this creature
/// enters, target opponent creates five 1/1 red Goblin creature tokens."
#[test]
fn hunted_phantasm_gives_the_opponent_five_goblins() {
    let s = Scenario::new()
        .hand(P0, &[HUNTED_PHANTASM])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &HUNTED_PHANTASM,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = settle(&s);
    let goblins = s
        .battlefield
        .iter()
        .filter(|id| {
            let o = s.object(**id).unwrap();
            o.card.is_token && o.controller == P1
        })
        .count();
    assert_eq!(goblins, 5);
    let phantasm = bf(&s, P0, &HUNTED_PHANTASM);
    assert_eq!(
        (s.power(phantasm), s.toughness(phantasm)),
        (Some(4), Some(6))
    );
}

/// Hunted Phantasm: can't be blocked.
#[test]
fn hunted_phantasm_cannot_be_blocked() {
    let s = Scenario::new()
        .battlefield(P0, &[HUNTED_PHANTASM])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let phantasm = bf(&s, P0, &HUNTED_PHANTASM);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[phantasm], P1);
    let s = to_declare_blockers(&s);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    assert!(try_declare_blocks(&s, P1, &[(bears, phantasm)]).is_err());
}

/// Induce Paranoia: "Counter target spell. If {B} was spent to cast this
/// spell, that spell's controller mills X cards, where X is the spell's
/// mana value." Without black mana, nothing is milled.
#[test]
fn induce_paranoia_mills_only_with_black_mana() {
    let run = |black: bool| {
        let sc = Scenario::new()
            .hand(P0, &[SERRA_ANGEL])
            .hand(P1, &[INDUCE_PARANOIA])
            .library(P0, &[PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS])
            .mana(P0, ManaType::White, 5);
        let sc = if black {
            sc.mana(P1, ManaType::Blue, 2).mana(P1, ManaType::Black, 2)
        } else {
            sc.mana(P1, ManaType::Blue, 4)
        };
        let s = sc.build();
        let s = cast(&s, P0, &SERRA_ANGEL, vec![], Payment::from_pool());
        let angel = s.stack[0].source_object();
        let s = act(&s, GameAction::pass(P0));
        let s = cast(
            &s,
            P1,
            &INDUCE_PARANOIA,
            vec![Target::Object(angel)],
            Payment::from_pool(),
        );
        resolve_top(&s)
    };
    let s = run(true);
    assert!(s.find_in_graveyard(P0, &SERRA_ANGEL).is_some(), "countered");
    assert_eq!(
        s.player(P0).library.len(),
        1,
        "5 milled (the spell's mana value)"
    );
    let s = run(false);
    assert!(s.find_in_graveyard(P0, &SERRA_ANGEL).is_some());
    assert_eq!(
        s.player(P0).library.len(),
        6,
        "no black mana, nothing milled"
    );
}

/// Lore Broker: "{T}: Each player draws a card, then discards a card."
#[test]
fn lore_broker_loots_for_each_player() {
    let s = Scenario::new()
        .battlefield(P0, &[LORE_BROKER])
        .hand(P0, &[SHOCK])
        .hand(P1, &[PLAINS])
        .library(P0, &[GRIZZLY_BEARS])
        .library(P1, &[HILL_GIANT])
        .build();
    let broker = bf(&s, P0, &LORE_BROKER);
    let i = ability_index(&s, broker, "Each player draws");
    let s = resolve_top(&activate(&s, P0, broker, i, vec![], Payment::default()).unwrap());
    let hand = s.player(P0).hand.clone();
    assert_eq!(hand.len(), 2);
    let s = choose(&s, P0, vec![hand[0]]);
    assert_eq!(s.player(P0).hand.len(), 1);
    let s = if s.pending.is_some() {
        let hand = s.player(P1).hand.clone();
        choose(&s, P1, vec![hand[0]])
    } else {
        s
    };
    assert_eq!(s.player(P1).hand.len(), 1);
    assert_eq!(s.player(P0).library.len(), 0);
    assert_eq!(s.player(P1).library.len(), 0);
}

/// Mnemonic Nexus: "Each player shuffles their graveyard into their
/// library." The spell itself isn't in the graveyard yet (ruling).
#[test]
fn mnemonic_nexus_shuffles_both_graveyards_but_not_itself() {
    let s = Scenario::new()
        .hand(P0, &[MNEMONIC_NEXUS])
        .graveyard(P0, &[SHOCK, PLAINS])
        .graveyard(P1, &[GRIZZLY_BEARS])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = resolve_top(&cast(&s, P0, &MNEMONIC_NEXUS, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).library.len(), 3);
    assert_eq!(s.player(P1).library.len(), 1);
    assert_eq!(s.player(P1).graveyard.len(), 0);
    assert_eq!(
        s.player(P0).graveyard.len(),
        1,
        "only Mnemonic Nexus itself"
    );
    assert!(s.find_in_graveyard(P0, &MNEMONIC_NEXUS).is_some());
}

/// Quickchange: "Target creature becomes the color or colors of your choice
/// until end of turn. Draw a card."
#[test]
fn quickchange_recolors_and_draws() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[QUICKCHANGE])
        .library(P0, &[PLAINS])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &QUICKCHANGE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let Some(Decision::EffectChoice { .. }) = &s.pending else {
        panic!("expected the colors choice, got {:?}", s.pending);
    };
    // A bitmask over Color::ALL: 8 is red.
    let s = option(&s, P0, 8);
    let colors = s.characteristics(bears).unwrap().colors.clone();
    assert_eq!(colors, vec![Color::Red]);
    assert!(s.find_in_hand(P0, &PLAINS).is_some());
}

/// Quickchange: "any combination of more than one color" (ruling).
#[test]
fn quickchange_can_choose_two_colors() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[QUICKCHANGE])
        .library(P0, &[PLAINS])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &QUICKCHANGE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let s = option(&s, P0, 1 | 8);
    let colors = s.characteristics(bears).unwrap().colors.clone();
    assert_eq!(colors, vec![Color::White, Color::Red]);
}

/// Spawnbroker: "When this creature enters, you may exchange control of
/// target creature you control and target creature with power less than or
/// equal to that creature's power an opponent controls."
#[test]
fn spawnbroker_exchanges_control_of_two_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SERRA_ANGEL, SAVANNAH_LIONS])
        .hand(P0, &[SPAWNBROKER])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let serra = bf(&s, P1, &SERRA_ANGEL);
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let s = resolve_top(&cast(&s, P0, &SPAWNBROKER, vec![], Payment::from_pool()));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(bears), Target::Object(serra)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "the Angel's power exceeds the Bears'"
    );
    let s = choose_targets(&s, P0, vec![Target::Object(bears), Target::Object(lions)]);
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert!(s.find_on_battlefield(P0, &SAVANNAH_LIONS).is_some());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

/// Spawnbroker: declining the "may" exchanges nothing.
#[test]
fn spawnbroker_may_decline_the_exchange() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[SPAWNBROKER])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let s = resolve_top(&cast(&s, P0, &SPAWNBROKER, vec![], Payment::from_pool()));
    let s = choose_targets(&s, P0, vec![Target::Object(bears), Target::Object(lions)]);
    let s = resolve_top(&s);
    let s = option(&s, P0, 0);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P1, &SAVANNAH_LIONS).is_some());
}

/// Stasis Cell: "Enchanted creature doesn't untap during its controller's
/// untap step. {3}{U}: Attach this Aura to target creature."
#[test]
fn stasis_cell_keeps_a_creature_tapped_and_can_move() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[GRIZZLY_BEARS])
        .battlefield(P0, &[HILL_GIANT])
        .attached(P0, &STASIS_CELL, P0, &GRIZZLY_BEARS)
        .mana(P0, ManaType::Blue, 4)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let cell = bf(&s, P0, &STASIS_CELL);
    let giant = bf(&s, P0, &HILL_GIANT);
    let i = ability_index(&s, cell, "Attach this Aura");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            cell,
            i,
            vec![Target::Object(giant)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.object(cell).unwrap().attached_to, Some(giant));
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = advance_until(&s, |s| s.turn.number == 3 && s.turn.step == Step::Upkeep);
    assert!(
        !s.object(bears).unwrap().tapped,
        "untaps once the Aura left"
    );

    let s = Scenario::new()
        .battlefield_tapped(P0, &[GRIZZLY_BEARS])
        .attached(P0, &STASIS_CELL, P0, &GRIZZLY_BEARS)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = advance_until(&s, |s| s.turn.number == 3 && s.turn.step == Step::Upkeep);
    assert!(s.object(bears).unwrap().tapped, "doesn't untap");
}

/// Surveilling Sprite: "Flying. When this creature dies, you may draw a card."
#[test]
fn surveilling_sprite_may_draw_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[SURVEILLING_SPRITE])
        .hand(P1, &[SHOCK])
        .library(P0, &[PLAINS])
        .mana(P1, ManaType::Red, 1)
        .build();
    let sprite = bf(&s, P0, &SURVEILLING_SPRITE);
    assert!(s.has_keyword(sprite, Keyword::Flying));
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Object(sprite)],
        Payment::from_pool(),
    )));
    let s = option(&s, P0, 1);
    assert!(s.find_in_hand(P0, &PLAINS).is_some());
}

/// Tattered Drake: "Flying. {B}: Regenerate this creature."
#[test]
fn tattered_drake_regenerates_for_black() {
    let s = Scenario::new()
        .battlefield(P0, &[TATTERED_DRAKE])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Black, 1)
        .mana(P1, ManaType::Red, 1)
        .build();
    let drake = bf(&s, P0, &TATTERED_DRAKE);
    let i = ability_index(&s, drake, "Regenerate");
    let s = resolve_top(&activate(&s, P0, drake, i, vec![], Payment::from_pool()).unwrap());
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_top(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(drake)],
        Payment::from_pool(),
    ));
    let s = settle(&s);
    let drake = bf(&s, P0, &TATTERED_DRAKE);
    assert!(s.object(drake).unwrap().tapped);
    assert!(s.has_keyword(drake, Keyword::Flying));
}

/// Terraformer: "{1}: Choose a basic land type. Each land you control
/// becomes that type until end of turn." Lands you control only.
#[test]
fn terraformer_changes_your_lands_only() {
    let s = Scenario::new()
        .battlefield(P0, &[TERRAFORMER, PLAINS, MOUNTAIN])
        .battlefield(P1, &[PLAINS])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let terraformer = bf(&s, P0, &TERRAFORMER);
    let i = ability_index(&s, terraformer, "Choose a basic land type");
    let s = resolve_top(&activate(&s, P0, terraformer, i, vec![], Payment::from_pool()).unwrap());
    let s = name(&s, P0, "Island");
    for land in [PLAINS, MOUNTAIN] {
        let c = s.characteristics(bf(&s, P0, &land)).unwrap();
        assert!(c.has_subtype("Island"), "{land} is an Island");
        assert!(!c.has_subtype("Plains") && !c.has_subtype("Mountain"));
    }
    let theirs = s.characteristics(bf(&s, P1, &PLAINS)).unwrap();
    assert!(theirs.has_subtype("Plains") && !theirs.has_subtype("Island"));
}

/// Tunnel Vision: "Choose a card name. Target player reveals cards from the
/// top of their library until a card with that name is revealed. If it is,
/// that player puts the rest of the revealed cards into their graveyard and
/// puts the card with the chosen name on top of their library."
#[test]
fn tunnel_vision_mills_down_to_the_named_card() {
    let s = Scenario::new()
        .hand(P0, &[TUNNEL_VISION])
        .library(P1, &[PLAINS, SHOCK, GRIZZLY_BEARS, HILL_GIANT])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TUNNEL_VISION,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = name(&s, P0, "Grizzly Bears");
    let s = settle(&s);
    assert_eq!(s.player(P1).graveyard.len(), 2, "the two cards above it");
    assert_eq!(s.player(P1).library.len(), 2);
    let top = s.player(P1).library[0];
    assert_eq!(
        s.object(top).unwrap().card.oracle_id,
        Some(GRIZZLY_BEARS.clone())
    );
}

/// Tunnel Vision ruling: "If the named card isn't in the library, no cards
/// are put into the graveyard and the library is shuffled."
#[test]
fn tunnel_vision_without_the_card_only_shuffles() {
    let s = Scenario::new()
        .hand(P0, &[TUNNEL_VISION])
        .library(P1, &[PLAINS, SHOCK, HILL_GIANT])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TUNNEL_VISION,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = name(&s, P0, "Grizzly Bears");
    let s = settle(&s);
    assert_eq!(s.player(P1).graveyard.len(), 0);
    assert_eq!(s.player(P1).library.len(), 3);
}

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

// ----- Eye of the Storm -----

/// The copies `player` is offered by Eye of the Storm's trigger.
fn eye_copies(s: &GameState, player: PlayerId) -> Vec<ObjectId> {
    match &s.pending {
        Some(Decision::EffectChoice {
            player: p,
            choice: EffectChoice::CastOneOfCopies { copies, .. },
            ..
        }) if *p == player => copies.clone(),
        other => panic!("expected {player:?} to cast copies, got {other:?}"),
    }
}

/// An opponent casts Lightning Bolt: it's exiled (it won't resolve), and
/// that player, not Eye of the Storm's controller, copies it and may cast
/// the copy without paying its mana cost; the copy doesn't trigger Eye of
/// the Storm (ruling: a copy isn't a card).
#[test]
fn eye_of_the_storm_exiles_the_card_and_its_caster_casts_a_copy() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[EYE_OF_THE_STORM])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .build();
    let bolt = s.find_in_hand(P1, &LIGHTNING_BOLT).unwrap();
    let s = cast_from(&s, P1, bolt, vec![Target::Player(P0)], Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    assert!(s.stack.is_empty(), "the Bolt was exiled");
    let copies = eye_copies(&s, P1);
    assert_eq!(copies.len(), 1);
    let s = cast_from(&s, P1, copies[0], vec![Target::Player(P0)], free()).unwrap();
    assert_eq!(s.stack.len(), 1, "casting the copy doesn't trigger it");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 17);
    assert_eq!(s.exile.len(), 1, "the card stays exiled");
}

/// Ruling: the player copies every card exiled with Eye of the Storm, not
/// just the ones they own, and chooses which copies to cast, one at a
/// time; the copies not cast cease to exist.
#[test]
fn eye_of_the_storm_copies_every_card_exiled_with_it() {
    let s = Scenario::new()
        .battlefield(P0, &[EYE_OF_THE_STORM])
        .hand(P0, &[LAVA_SPIKE])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .mana(P1, ManaType::Red, 1)
        .build();
    // P0 casts Lava Spike: exiled, and P0 declines the copy.
    let spike = s.find_in_hand(P0, &LAVA_SPIKE).unwrap();
    let s = cast_from(
        &s,
        P0,
        spike,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&s);
    assert_eq!(eye_copies(&s, P0).len(), 1);
    let s = option(&s, P0, 0);
    assert!(s.pending.is_none());
    assert_eq!(s.player(P1).life, 20);
    // P1 casts Lightning Bolt in response to nothing, on P0's turn.
    let s = act(&s, GameAction::pass(P0));
    let bolt = s.find_in_hand(P1, &LIGHTNING_BOLT).unwrap();
    let s = cast_from(&s, P1, bolt, vec![Target::Player(P0)], Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    let copies = eye_copies(&s, P1);
    assert_eq!(copies.len(), 2, "the Spike P0 owns too");
    let spike_copy = copies
        .iter()
        .copied()
        .find(|c| s.object(*c).is_some_and(|o| o.card.name == "Lava Spike"))
        .unwrap();
    let s = cast_from(&s, P1, spike_copy, vec![Target::Player(P0)], free()).unwrap();
    let copies = eye_copies(&s, P1);
    assert_eq!(copies.len(), 1, "the Bolt's copy is offered next");
    let s = cast_from(&s, P1, copies[0], vec![Target::Player(P0)], free()).unwrap();
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.player(P0).life, 14, "Bolt and Spike from P1");
    assert_eq!(s.exile.len(), 2);
}

/// Vedalken Dismisser: "When this creature enters, put target creature on top of
/// its owner's library." Ruling: with no other creature, it must target itself.
#[test]
fn vedalken_dismisser_puts_a_creature_on_top_of_its_owners_library() {
    let s = Scenario::new()
        .hand(P0, &[VEDALKEN_DISMISSER])
        .battlefield(P1, &[HILL_GIANT])
        .library(P1, &[ISLAND, FOREST])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let c = resolve_top(&cast(
        &s,
        P0,
        &VEDALKEN_DISMISSER,
        vec![],
        Payment::from_pool(),
    ));
    let c = settle(&choose_targets(&c, P0, vec![Target::Object(giant)]));
    assert!(c.find_on_battlefield(P1, &HILL_GIANT).is_none());
    let top = c.player(P1).library[0];
    assert_eq!(
        c.object(top).unwrap().card.oracle_id,
        Some(HILL_GIANT.clone())
    );
    // Alone: it targets itself.
    let s = Scenario::new()
        .hand(P0, &[VEDALKEN_DISMISSER])
        .library(P0, &[ISLAND, FOREST])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let c = resolve_top(&cast(
        &s,
        P0,
        &VEDALKEN_DISMISSER,
        vec![],
        Payment::from_pool(),
    ));
    let me = c.find_on_battlefield(P0, &VEDALKEN_DISMISSER).unwrap();
    let c = if c.pending.is_some() {
        choose_targets(&c, P0, vec![Target::Object(me)])
    } else {
        c
    };
    let c = settle(&c);
    assert!(c.find_on_battlefield(P0, &VEDALKEN_DISMISSER).is_none());
    assert_eq!(c.player(P0).library.len(), 3);
}

/// Zephyr Spirit: "When this creature blocks, return it to its owner's hand."
#[test]
fn zephyr_spirit_returns_to_hand_when_it_blocks() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[ZEPHYR_SPIRIT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let spirit = s.find_on_battlefield(P0, &ZEPHYR_SPIRIT).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert_eq!((s.power(spirit), s.toughness(spirit)), (Some(0), Some(6)));
    let a = attack(&to_declare_attackers(&s), P1, &[bears], P0);
    let b = block(&to_declare_blockers(&a), P0, spirit, bears);
    let c = settle(&b);
    assert!(c.find_on_battlefield(P0, &ZEPHYR_SPIRIT).is_none());
    assert!(c.find_in_hand(P0, &ZEPHYR_SPIRIT).is_some());
    // The attacker stays blocked: no damage to the player.
    let c = advance_until(&c, |s| s.turn.step == Step::End);
    assert_eq!(c.player(P0).life, 20);
}
