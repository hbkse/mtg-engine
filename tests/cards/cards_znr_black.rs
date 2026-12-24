//! Behaviour tests for the black Zendikar Rising (ZNR) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn member(name: &str, subtypes: &[&str]) -> CardDefinition {
    CardDefinition::creature(OracleId::new(name), name, "{1}", subtypes, 1, 1)
}

/// Malakir Blood-Priest: "When this creature enters, each opponent loses X
/// life and you gain X life, where X is the number of creatures in your
/// party." It's a Cleric itself; a changeling fills another slot.
#[test]
fn malakir_blood_priest_drains_the_party_size() {
    let shifter = member("Test Shifter", &["Shapeshifter"]).with_keywords(&[Keyword::Changeling]);
    let s = Scenario::new()
        .hand(P0, &[MALAKIR_BLOOD_PRIEST])
        .permanent(P0, shifter)
        .permanent(P0, member("Test Cleric", &["Cleric"]))
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MALAKIR_BLOOD_PRIEST,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).life, 22);
}

/// Agadeem's Awakening: "Return from your graveyard to the battlefield any
/// number of target creature cards that each have a different mana value
/// X or less."
#[test]
fn agadeems_awakening_returns_creatures_of_different_mana_values() {
    let s = Scenario::new()
        .hand(P0, &[AGADEEMS_AWAKENING_AGADEEM_THE_UNDERCRYPT])
        .graveyard(P0, &[GRIZZLY_BEARS, BEAR_CUB, LLANOWAR_ELVES, HILL_GIANT])
        .mana(P0, ManaType::Black, 5)
        .build();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let elves = s.find_in_graveyard(P0, &LLANOWAR_ELVES).unwrap();
    let giant = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    let card = s
        .find_in_hand(P0, &AGADEEMS_AWAKENING_AGADEEM_THE_UNDERCRYPT)
        .unwrap();
    let cast_at = |targets: &[ObjectId]| {
        apply(
            &s,
            GameAction::cast(P0, card)
                .x(2)
                .targets(targets.iter().map(|t| Target::Object(*t)).collect())
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(cast_at(&[bears, cub]).is_err(), "both mana value 2");
    assert!(cast_at(&[giant]).is_err(), "mana value 4 is more than X");
    let s = resolve_top(&cast_at(&[bears, elves]).unwrap());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P0, &LLANOWAR_ELVES).is_some());
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
}

/// Agadeem, the Undercrypt (rule 712.9): played by its land face, as it
/// enters its controller may pay 3 life, or it enters tapped.
#[test]
fn agadeem_the_undercrypt_pays_life_or_enters_tapped() {
    let s = Scenario::new()
        .hand(P0, &[AGADEEMS_AWAKENING_AGADEEM_THE_UNDERCRYPT])
        .build();
    let id = s
        .find_in_hand(P0, &AGADEEMS_AWAKENING_AGADEEM_THE_UNDERCRYPT)
        .unwrap();
    let s = act(&s, GameAction::play_land(P0, id).back_face(true).build());
    let s = option(&s, P0, 1);
    let land = s
        .find_on_battlefield(P0, &AGADEEMS_AWAKENING_AGADEEM_THE_UNDERCRYPT)
        .unwrap();
    assert_eq!(face_name(&s, land), "Agadeem, the Undercrypt");
    assert!(!s.object(land).unwrap().tapped);
    assert_eq!(s.player(P0).life, 17);
}

// ---------------------------------------------------------------------------
// helpers

/// Resolves the stack until it is empty or a decision is pending.
fn zb_settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn zb_cast(s: &GameState, card: &OracleId, targets: Vec<Target>) -> GameState {
    zb_settle(&cast(s, P0, card, targets, Payment::from_pool()))
}

fn zb_kicked() -> Payment {
    Payment {
        additional: vec![AdditionalCost::Kicker { times: 1 }],
        ..Payment::from_pool()
    }
}

fn zb_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id)
        .unwrap()
        .counters
        .get(&CounterKind::PlusOnePlusOne)
        .copied()
        .unwrap_or(0)
}

fn zb_count(s: &GameState, player: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == player && o.card.name == name)
        .count()
}

/// P1 discards two cards of their hand when asked.
fn zb_discard_two(s: &GameState) -> GameState {
    if s.pending.is_none() {
        return s.clone();
    }
    let ids: Vec<ObjectId> = s.player(P1).hand.iter().copied().take(2).collect();
    zb_settle(&choose(s, P1, ids))
}

fn zb_declare_step() -> Scenario {
    Scenario::new().step(Step::DeclareAttackers)
}

// ---------------------------------------------------------------------------
// Blood Beckoning

/// "Kicker {3}. Return target creature card from your graveyard to your hand.
/// If this spell was kicked, instead return two target creature cards."
#[test]
fn blood_beckoning_returns_one_card_or_two_when_kicked() {
    let build = || {
        Scenario::new()
            .hand(P0, &[BLOOD_BECKONING])
            .graveyard(P0, &[GRIZZLY_BEARS, SAVANNAH_LIONS, LIGHTNING_BOLT])
            .mana(P0, ManaType::Black, 4)
            .build()
    };
    let s = build();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_in_graveyard(P0, &SAVANNAH_LIONS).unwrap();
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &BLOOD_BECKONING,
            vec![Target::Object(bolt)],
            Payment::from_pool()
        )
        .is_err()
    );
    let one = zb_cast(&s, &BLOOD_BECKONING, vec![Target::Object(bears)]);
    assert!(one.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(one.find_in_graveyard(P0, &SAVANNAH_LIONS).is_some());
    let two = zb_settle(&cast(
        &s,
        P0,
        &BLOOD_BECKONING,
        vec![Target::Object(bears), Target::Object(lions)],
        zb_kicked(),
    ));
    assert!(two.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(two.find_in_hand(P0, &SAVANNAH_LIONS).is_some());
}

// ---------------------------------------------------------------------------
// Blood Price

#[test]
fn blood_price_takes_two_of_the_top_four_for_two_life() {
    let s = Scenario::new()
        .hand(P0, &[BLOOD_PRICE])
        .library(P0, &[GRIZZLY_BEARS, ISLAND, FOREST, LIGHTNING_BOLT, SWAMP])
        .mana(P0, ManaType::Black, 4)
        .build();
    let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
    let bolt = find_in_library(&s, P0, &LIGHTNING_BOLT).unwrap();
    let swamp = find_in_library(&s, P0, &SWAMP).unwrap();
    let s = resolve_top(&cast(&s, P0, &BLOOD_PRICE, vec![], Payment::from_pool()));
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![swamp, bears]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "the fifth card isn't among the top four"
    );
    let mut s = choose(&s, P0, vec![bears, bolt]);
    if let Some(Decision::EffectChoice {
        choice: EffectChoice::OrderCards { cards, .. },
        ..
    }) = s.pending.clone()
    {
        s = choose(&s, P0, cards);
    }
    let s = zb_settle(&s);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_hand(P0, &LIGHTNING_BOLT).is_some());
    assert_eq!(s.player(P0).life, 18);
    assert_eq!(s.player(P0).library.len(), 3);
}

// ---------------------------------------------------------------------------
// Bloodchief's Thirst

#[test]
fn bloodchiefs_thirst_is_limited_to_mana_value_two_unless_kicked() {
    let build = || {
        Scenario::new()
            .hand(P0, &[BLOODCHIEFS_THIRST])
            .battlefield(P1, &[GRIZZLY_BEARS, SERRA_ANGEL])
            .mana(P0, ManaType::Black, 4)
            .build()
    };
    let s = build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &BLOODCHIEFS_THIRST,
            vec![Target::Object(angel)],
            Payment::from_pool()
        )
        .is_err()
    );
    let plain = zb_cast(&s, &BLOODCHIEFS_THIRST, vec![Target::Object(bears)]);
    assert!(plain.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    let kicked = zb_settle(&cast(
        &s,
        P0,
        &BLOODCHIEFS_THIRST,
        vec![Target::Object(angel)],
        zb_kicked(),
    ));
    assert!(kicked.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
}

// ---------------------------------------------------------------------------
// Demon's Disciple

#[test]
fn demons_disciple_makes_each_player_sacrifice() {
    let s = Scenario::new()
        .hand(P0, &[DEMONS_DISCIPLE])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::Black, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DEMONS_DISCIPLE,
        vec![],
        Payment::from_pool(),
    ));
    let s = zb_settle(&resolve_top(&s));
    let s = if s.pending.is_some() {
        zb_settle(&choose(&s, P0, vec![bears]))
    } else {
        s
    };
    assert!(s.find_on_battlefield(P1, &SAVANNAH_LIONS).is_none());
    assert_eq!(
        zb_count(&s, P0, "Grizzly Bears") + zb_count(&s, P0, "Demon's Disciple"),
        1
    );
}

// ---------------------------------------------------------------------------
// Drana, the Last Bloodchief

/// "Whenever Drana attacks, defending player chooses a nonlegendary creature
/// card in your graveyard. You return that card to the battlefield with an
/// additional +1/+1 counter on it. The creature is a Vampire in addition."
#[test]
fn drana_returns_the_card_the_defender_chooses() {
    let s = zb_declare_step()
        .battlefield(P0, &[DRANA_THE_LAST_BLOODCHIEF])
        .graveyard(
            P0,
            &[GRIZZLY_BEARS, SAVANNAH_LIONS, SYR_FAREN_THE_HENGEHAMMER],
        )
        .build();
    let drana = s
        .find_on_battlefield(P0, &DRANA_THE_LAST_BLOODCHIEF)
        .unwrap();
    let faren = s.find_in_graveyard(P0, &SYR_FAREN_THE_HENGEHAMMER).unwrap();
    let lions = s.find_in_graveyard(P0, &SAVANNAH_LIONS).unwrap();
    let s = attack(&s, P0, &[drana], P1);
    let s = resolve_top(&s);
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P1,
                objects: vec![faren]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "a legendary card can't be chosen"
    );
    let s = zb_settle(&choose(&s, P1, vec![lions]));
    let back = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    assert_eq!(zb_counters(&s, back), 1);
    assert_eq!(s.power(back), Some(3));
    let c = s.characteristics(back).unwrap();
    assert!(c.has_subtype("Vampire") && c.has_subtype("Cat"));
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

// ---------------------------------------------------------------------------
// Dreadwurm, Expedition Skulker, Ghastly Gloomhunter

#[test]
fn dreadwurm_gains_indestructible_on_landfall() {
    let s = Scenario::new()
        .battlefield(P0, &[DREADWURM])
        .hand(P0, &[FOREST])
        .build();
    let wurm = s.find_on_battlefield(P0, &DREADWURM).unwrap();
    assert!(!s.has_keyword(wurm, Keyword::Indestructible));
    let id = s.find_in_hand(P0, &FOREST).unwrap();
    let s = zb_settle(&act(&s, GameAction::play_land(P0, id).build()));
    assert!(s.has_keyword(wurm, Keyword::Indestructible));
}

#[test]
fn expedition_skulker_has_deathtouch_with_another_rogue() {
    let alone = Scenario::new()
        .battlefield(P0, &[EXPEDITION_SKULKER])
        .build();
    let skulker = alone.find_on_battlefield(P0, &EXPEDITION_SKULKER).unwrap();
    assert!(!alone.has_keyword(skulker, Keyword::Deathtouch));
    let paired = Scenario::new()
        .battlefield(P0, &[EXPEDITION_SKULKER, NIMANA_SKYDANCER])
        .build();
    let skulker = paired.find_on_battlefield(P0, &EXPEDITION_SKULKER).unwrap();
    assert!(paired.has_keyword(skulker, Keyword::Deathtouch));
}

#[test]
fn ghastly_gloomhunter_enters_with_counters_only_when_kicked() {
    let build = || {
        Scenario::new()
            .hand(P0, &[GHASTLY_GLOOMHUNTER])
            .mana(P0, ManaType::Black, 6)
            .build()
    };
    let s = zb_cast(&build(), &GHASTLY_GLOOMHUNTER, vec![]);
    let hunter = s.find_on_battlefield(P0, &GHASTLY_GLOOMHUNTER).unwrap();
    assert_eq!(zb_counters(&s, hunter), 0);
    assert!(s.has_keyword(hunter, Keyword::Flying) && s.has_keyword(hunter, Keyword::Lifelink));
    let s = zb_settle(&cast(
        &build(),
        P0,
        &GHASTLY_GLOOMHUNTER,
        vec![],
        zb_kicked(),
    ));
    let hunter = s.find_on_battlefield(P0, &GHASTLY_GLOOMHUNTER).unwrap();
    assert_eq!(zb_counters(&s, hunter), 2);
    assert_eq!(s.power(hunter), Some(3));
}

// ---------------------------------------------------------------------------
// Guul Draz Mucklord, Hagra Constrictor

#[test]
fn guul_draz_mucklord_gives_a_counter_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[GUUL_DRAZ_MUCKLORD, GRIZZLY_BEARS])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let mucklord = s.find_on_battlefield(P0, &GUUL_DRAZ_MUCKLORD).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(mucklord)],
        Payment::from_pool(),
    ));
    let s = zb_settle(&s);
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        zb_settle(&choose_targets(&s, P0, vec![Target::Object(bears)]))
    } else {
        s
    };
    assert_eq!(zb_counters(&s, bears), 1);
}

#[test]
fn hagra_constrictor_gives_menace_to_creatures_with_counters() {
    let s = Scenario::new()
        .hand(P0, &[HAGRA_CONSTRICTOR])
        .battlefield(P0, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
        .mana(P0, ManaType::Black, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = zb_cast(&s, &HAGRA_CONSTRICTOR, vec![]);
    let hagra = s.find_on_battlefield(P0, &HAGRA_CONSTRICTOR).unwrap();
    assert_eq!(zb_counters(&s, hagra), 2);
    assert_eq!(s.power(hagra), Some(2));
    assert!(s.has_keyword(hagra, Keyword::Menace));
    assert!(s.has_keyword(bears, Keyword::Menace));
    assert!(!s.has_keyword(lions, Keyword::Menace));
}

// ---------------------------------------------------------------------------
// Inscription of Ruin

fn zb_ruin_position() -> GameState {
    Scenario::new()
        .hand(P0, &[INSCRIPTION_OF_RUIN])
        .graveyard(P0, &[SAVANNAH_LIONS, SERRA_ANGEL])
        .battlefield(P1, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .hand(P1, &[ISLAND, FOREST, MOUNTAIN])
        .mana(P0, ManaType::Black, 7)
        .build()
}

#[test]
fn inscription_of_ruin_unkicked_chooses_one_mode() {
    let s = zb_ruin_position();
    let lions = s.find_in_graveyard(P0, &SAVANNAH_LIONS).unwrap();
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    assert!(
        try_cast_modes(
            &s,
            vec![1],
            vec![Target::Object(angel)],
            Payment::from_pool()
        )
        .is_err(),
        "mana value 5 is too big for the reanimation mode"
    );
    let s = zb_settle(&cast_mode(
        &s,
        P0,
        &INSCRIPTION_OF_RUIN,
        vec![Target::Object(lions)],
        Payment::from_pool(),
        Some(1),
    ));
    assert!(s.find_on_battlefield(P0, &SAVANNAH_LIONS).is_some());
    assert!(
        try_cast_modes(
            &zb_ruin_position(),
            vec![0, 2],
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err(),
        "several modes need the kicker"
    );
}

fn try_cast_modes(
    s: &GameState,
    modes: Vec<usize>,
    targets: Vec<Target>,
    payment: Payment,
) -> Result<GameState, InvalidAction> {
    apply(
        s,
        GameAction::cast(P0, s.find_in_hand(P0, &INSCRIPTION_OF_RUIN).unwrap())
            .targets(targets)
            .payment(payment)
            .modes(modes)
            .build(),
        &ApplyFlags::NONE,
    )
}

#[test]
fn inscription_of_ruin_kicked_can_discard_and_destroy() {
    let s = zb_ruin_position();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = zb_settle(
        &try_cast_modes(
            &s,
            vec![0, 2],
            vec![Target::Player(P1), Target::Object(bears)],
            zb_kicked(),
        )
        .unwrap(),
    );
    let s = zb_discard_two(&s);
    assert_eq!(s.player(P1).hand.len(), 1);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
}

// ---------------------------------------------------------------------------
// Lithoform Blight

/// "Enchanted land loses all land types and abilities and has '{T}: Add {C}'
/// and '{T}, Pay 1 life: Add one mana of any color.'"
#[test]
fn lithoform_blight_replaces_a_lands_abilities() {
    let s = Scenario::new()
        .hand(P0, &[LITHOFORM_BLIGHT])
        .battlefield(P0, &[FOREST])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Black, 2)
        .build();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let s = zb_cast(&s, &LITHOFORM_BLIGHT, vec![Target::Object(forest)]);
    assert_eq!(s.player(P0).hand.len(), 1, "drew a card");
    assert!(!s.characteristics(forest).unwrap().has_subtype("Forest"));
    let abilities: Vec<usize> = s
        .abilities_of(forest)
        .iter()
        .enumerate()
        .filter(|(_, a)| matches!(a, Ability::Activated(x) if x.mana_ability))
        .map(|(i, _)| i)
        .collect();
    assert_eq!(abilities.len(), 2);
    let green_forest = activate_for_mana(
        &s,
        P0,
        forest,
        abilities[0],
        Payment::default(),
        ManaType::Green,
    );
    let colorless = activate_for_mana(
        &s,
        P0,
        forest,
        abilities[0],
        Payment::default(),
        ManaType::Colorless,
    );
    assert!(green_forest.is_ok() || colorless.is_ok());
    let any_color = activate_for_mana(
        &s,
        P0,
        forest,
        abilities[1],
        Payment::default(),
        ManaType::Red,
    )
    .unwrap();
    assert_eq!(any_color.player(P0).life, 19);
    assert_eq!(any_color.player(P0).mana_pool.get(ManaType::Red), 1);
}

// ---------------------------------------------------------------------------
// Mind Carver, Mind Drain

#[test]
fn mind_carver_pumps_more_with_eight_cards_in_their_graveyard() {
    let build = |graveyard: usize| {
        Scenario::new()
            .hand(P0, &[MIND_CARVER])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .graveyard(P1, &vec![ISLAND; graveyard])
            .mana(P0, ManaType::Black, 1)
            .build()
    };
    let attach = |s: GameState| {
        let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
        let s = resolve_top(&cast(&s, P0, &MIND_CARVER, vec![], Payment::from_pool()));
        let s = zb_settle(&choose_targets(&s, P0, vec![Target::Object(bears)]));
        (s.power(bears), s.toughness(bears))
    };
    assert_eq!(attach(build(7)), (Some(3), Some(2)));
    assert_eq!(attach(build(8)), (Some(5), Some(3)));
}

#[test]
fn mind_drain_discards_mills_and_drains() {
    let s = Scenario::new()
        .hand(P0, &[MIND_DRAIN])
        .hand(P1, &[ISLAND, FOREST, MOUNTAIN])
        .unknown_library(P1, 4)
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = zb_cast(&s, &MIND_DRAIN, vec![Target::Player(P1)]);
    let s = zb_discard_two(&s);
    assert_eq!(s.player(P1).hand.len(), 1);
    assert_eq!(s.player(P1).graveyard.len(), 3, "two discards and a mill");
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P0).life, 21);
}

// ---------------------------------------------------------------------------
// Nighthawk Scavenger, Nimana Skitter-Sneak, Nimana Skydancer

/// "Power is equal to 1 plus the number of card types among cards in your
/// opponents' graveyards."
#[test]
fn nighthawk_scavenger_counts_card_types_in_opponents_graveyards() {
    let s = Scenario::new()
        .battlefield(P0, &[NIGHTHAWK_SCAVENGER])
        .graveyard(P1, &[ISLAND, LIGHTNING_BOLT, GRIZZLY_BEARS, SAVANNAH_LIONS])
        .graveyard(P0, &[HERALDIC_BANNER])
        .build();
    let hawk = s.find_on_battlefield(P0, &NIGHTHAWK_SCAVENGER).unwrap();
    // Land, instant, creature: 3 types, plus 1.
    assert_eq!((s.power(hawk), s.toughness(hawk)), (Some(4), Some(3)));
    assert!(s.has_keyword(hawk, Keyword::Flying));
    assert!(s.has_keyword(hawk, Keyword::Deathtouch));
    assert!(s.has_keyword(hawk, Keyword::Lifelink));
}

#[test]
fn nimana_skitter_sneak_grows_with_eight_cards_in_their_graveyard() {
    let build = |n: usize| {
        Scenario::new()
            .battlefield(P0, &[NIMANA_SKITTER_SNEAK])
            .graveyard(P1, &vec![ISLAND; n])
            .build()
    };
    let s = build(7);
    let sneak = s.find_on_battlefield(P0, &NIMANA_SKITTER_SNEAK).unwrap();
    assert_eq!(s.power(sneak), Some(3));
    assert!(!s.has_keyword(sneak, Keyword::Menace));
    let s = build(8);
    let sneak = s.find_on_battlefield(P0, &NIMANA_SKITTER_SNEAK).unwrap();
    assert_eq!(s.power(sneak), Some(4));
    assert!(s.has_keyword(sneak, Keyword::Menace));
}

#[test]
fn nimana_skydancer_mills_two() {
    let s = Scenario::new()
        .hand(P0, &[NIMANA_SKYDANCER])
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &NIMANA_SKYDANCER,
        vec![],
        Payment::from_pool(),
    ));
    let s = zb_settle(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!(s.player(P1).graveyard.len(), 2);
    let dancer = s.find_on_battlefield(P0, &NIMANA_SKYDANCER).unwrap();
    assert!(s.has_keyword(dancer, Keyword::Flash) && s.has_keyword(dancer, Keyword::Flying));
}

// ---------------------------------------------------------------------------
// Oblivion's Hunger

#[test]
fn oblivions_hunger_draws_only_if_the_creature_has_a_counter() {
    let build = |counters: u32| {
        let mut sc = Scenario::new()
            .hand(P0, &[OBLIVIONS_HUNGER])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .unknown_library(P0, 3)
            .mana(P0, ManaType::Black, 2);
        if counters > 0 {
            sc = sc.counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, counters);
        }
        sc.build()
    };
    let s = build(0);
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = zb_cast(&s, &OBLIVIONS_HUNGER, vec![Target::Object(bears)]);
    assert!(s.has_keyword(bears, Keyword::Indestructible));
    assert!(s.player(P0).hand.is_empty());
    let s = build(1);
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = zb_cast(&s, &OBLIVIONS_HUNGER, vec![Target::Object(bears)]);
    assert_eq!(s.player(P0).hand.len(), 1);
}

// ---------------------------------------------------------------------------
// Scion of the Swarm

#[test]
fn scion_of_the_swarm_grows_whenever_you_gain_life() {
    let s = Scenario::new()
        .battlefield(P0, &[SCION_OF_THE_SWARM, KOR_CELEBRANT])
        .hand(P0, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::White, 1)
        .build();
    let scion = s.find_on_battlefield(P0, &SCION_OF_THE_SWARM).unwrap();
    let s = zb_cast(&s, &GRIZZLY_BEARS, vec![]);
    assert_eq!(zb_counters(&s, scion), 1);
    let s = zb_cast(&s, &SAVANNAH_LIONS, vec![]);
    assert_eq!(zb_counters(&s, scion), 2, "every time, not just the first");
}

// ---------------------------------------------------------------------------
// Scourge of the Skyclaves

/// "Power and toughness are each equal to 20 minus the highest life total
/// among players." Kicked: "each player loses half their life, rounded up."
#[test]
fn scourge_of_the_skyclaves_unkicked_is_small() {
    let s = Scenario::new()
        .hand(P0, &[SCOURGE_OF_THE_SKYCLAVES])
        .life(P0, 15)
        .life(P1, 13)
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = zb_cast(&s, &SCOURGE_OF_THE_SKYCLAVES, vec![]);
    let scourge = s
        .find_on_battlefield(P0, &SCOURGE_OF_THE_SKYCLAVES)
        .unwrap();
    assert_eq!((s.power(scourge), s.toughness(scourge)), (Some(5), Some(5)));
    assert_eq!(s.player(P0).life, 15);
}

#[test]
fn scourge_of_the_skyclaves_kicked_halves_everyones_life() {
    let s = Scenario::new()
        .hand(P0, &[SCOURGE_OF_THE_SKYCLAVES])
        .life(P0, 15)
        .life(P1, 20)
        .mana(P0, ManaType::Black, 7)
        .build();
    let s = zb_settle(&cast(
        &s,
        P0,
        &SCOURGE_OF_THE_SKYCLAVES,
        vec![],
        zb_kicked(),
    ));
    assert_eq!(s.player(P0).life, 7, "8 lost, rounded up");
    assert_eq!(s.player(P1).life, 10);
    let scourge = s
        .find_on_battlefield(P0, &SCOURGE_OF_THE_SKYCLAVES)
        .unwrap();
    assert_eq!(s.power(scourge), Some(10));
}

// ---------------------------------------------------------------------------
// Shadow Stinger

#[test]
fn shadow_stinger_mills_the_player_it_damages() {
    let s = zb_declare_step()
        .battlefield(P0, &[SHADOW_STINGER])
        .unknown_library(P1, 6)
        .build();
    let stinger = s.find_on_battlefield(P0, &SHADOW_STINGER).unwrap();
    let s = attack(&s, P0, &[stinger], P1);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    });
    let s = zb_settle(&s);
    assert_eq!(s.player(P1).graveyard.len(), 3);
    assert_eq!(s.player(P1).life, 19);
}

#[test]
fn shadow_stinger_taps_another_rogue_for_deathtouch() {
    let s = Scenario::new()
        .battlefield(P0, &[SHADOW_STINGER, NIMANA_SKYDANCER, GRIZZLY_BEARS])
        .build();
    let stinger = s.find_on_battlefield(P0, &SHADOW_STINGER).unwrap();
    let rogue = s.find_on_battlefield(P0, &NIMANA_SKYDANCER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let index = ability_index(&s, stinger, "gains deathtouch");
    let tap = |id| Payment {
        additional: vec![AdditionalCost::Tap(vec![id])],
        ..Payment::default()
    };
    assert!(activate(&s, P0, stinger, index, vec![], tap(bears)).is_err());
    let s = zb_settle(&activate(&s, P0, stinger, index, vec![], tap(rogue)).unwrap());
    assert!(s.has_keyword(stinger, Keyword::Deathtouch));
    assert!(s.object(rogue).unwrap().tapped);
}

// ---------------------------------------------------------------------------
// Shadows' Verdict

#[test]
fn shadows_verdict_exiles_small_creatures_and_graveyard_cards() {
    let s = Scenario::new()
        .hand(P0, &[SHADOWS_VERDICT])
        .battlefield(P0, &[GRIZZLY_BEARS, SERRA_ANGEL, HERALDIC_BANNER])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .graveyard(P0, &[SAVANNAH_LIONS, HILL_GIANT, ISLAND])
        .graveyard(P1, &[GRIZZLY_BEARS, LIGHTNING_BOLT])
        .mana(P0, ManaType::Black, 5)
        .build();
    let s = zb_cast(&s, &SHADOWS_VERDICT, vec![]);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P1, &SAVANNAH_LIONS).is_none());
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
    assert!(s.find_on_battlefield(P0, &HERALDIC_BANNER).is_some());
    assert!(s.find_in_graveyard(P0, &SAVANNAH_LIONS).is_none());
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_none());
    assert!(
        s.find_in_graveyard(P0, &HILL_GIANT).is_some(),
        "mana value 4"
    );
    assert!(s.find_in_graveyard(P0, &ISLAND).is_some());
    assert!(s.find_in_graveyard(P1, &LIGHTNING_BOLT).is_some());
}

// ---------------------------------------------------------------------------
// Skyclave Shade

#[test]
fn skyclave_shade_cant_block_and_enters_bigger_when_kicked() {
    let build = || {
        Scenario::new()
            .hand(P0, &[SKYCLAVE_SHADE])
            .mana(P0, ManaType::Black, 5)
            .build()
    };
    let s = zb_cast(&build(), &SKYCLAVE_SHADE, vec![]);
    let shade = s.find_on_battlefield(P0, &SKYCLAVE_SHADE).unwrap();
    assert_eq!(s.power(shade), Some(3));
    let s = zb_settle(&cast(&build(), P0, &SKYCLAVE_SHADE, vec![], zb_kicked()));
    let shade = s.find_on_battlefield(P0, &SKYCLAVE_SHADE).unwrap();
    assert_eq!(zb_counters(&s, shade), 2);
    assert_eq!(s.power(shade), Some(5));
}

/// Landfall from the graveyard, on your turn: you may cast it this turn.
#[test]
fn skyclave_shade_can_be_cast_from_the_graveyard_after_landfall() {
    let s = Scenario::new()
        .graveyard(P0, &[SKYCLAVE_SHADE])
        .hand(P0, &[FOREST])
        .mana(P0, ManaType::Black, 2)
        .build();
    let id = s.find_in_hand(P0, &FOREST).unwrap();
    let s = zb_settle(&act(&s, GameAction::play_land(P0, id).build()));
    let shade = s.find_in_graveyard(P0, &SKYCLAVE_SHADE).unwrap();
    let s = zb_settle(&cast_from(&s, P0, shade, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P0, &SKYCLAVE_SHADE).is_some());
}

#[test]
fn skyclave_shade_cannot_be_cast_from_the_graveyard_without_landfall() {
    let s = Scenario::new()
        .graveyard(P0, &[SKYCLAVE_SHADE])
        .mana(P0, ManaType::Black, 2)
        .build();
    let shade = s.find_in_graveyard(P0, &SKYCLAVE_SHADE).unwrap();
    assert!(cast_from(&s, P0, shade, vec![], Payment::from_pool()).is_err());
}

// ---------------------------------------------------------------------------
// Skyclave Shadowcat

#[test]
fn skyclave_shadowcat_sacrifices_another_creature_for_a_counter_and_draws() {
    let s = Scenario::new()
        .battlefield(P0, &[SKYCLAVE_SHADOWCAT, GRIZZLY_BEARS])
        .unknown_library(P0, 4)
        .mana(P0, ManaType::Black, 4)
        .build();
    let cat = s.find_on_battlefield(P0, &SKYCLAVE_SHADOWCAT).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let index = ability_index(&s, cat, "Sacrifice another creature");
    let pay = |id| Payment {
        additional: vec![AdditionalCost::Sacrifice(id)],
        ..Payment::from_pool()
    };
    assert!(activate(&s, P0, cat, index, vec![], pay(cat)).is_err());
    let s = zb_settle(&activate(&s, P0, cat, index, vec![], pay(bears)).unwrap());
    assert_eq!(zb_counters(&s, cat), 1);
    assert_eq!(s.player(P0).hand.len(), 0, "the Bears had no counter");
}

#[test]
fn skyclave_shadowcat_draws_when_a_creature_with_a_counter_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[SKYCLAVE_SHADOWCAT, GRIZZLY_BEARS])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
        .hand(P0, &[LIGHTNING_BOLT])
        .unknown_library(P0, 4)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = zb_cast(&s, &LIGHTNING_BOLT, vec![Target::Object(bears)]);
    assert_eq!(s.player(P0).hand.len(), 1);
}

// ---------------------------------------------------------------------------
// Soul Shatter

#[test]
fn soul_shatter_sacrifices_the_opponents_most_expensive_creature() {
    let s = Scenario::new()
        .hand(P0, &[SOUL_SHATTER])
        .battlefield(P1, &[GRIZZLY_BEARS, SERRA_ANGEL, HERALDIC_BANNER])
        .battlefield(P0, &[HILL_GIANT])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = zb_cast(&s, &SOUL_SHATTER, vec![]);
    assert!(s.pending.is_none(), "{:?}", s.pending);
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some());
}

// ---------------------------------------------------------------------------
// Subtle Strike

#[test]
fn subtle_strike_does_either_or_both() {
    let build = || {
        Scenario::new()
            .hand(P0, &[SUBTLE_STRIKE])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[SAVANNAH_LIONS])
            .mana(P0, ManaType::Black, 2)
            .build()
    };
    let s = build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let card = s.find_in_hand(P0, &SUBTLE_STRIKE).unwrap();
    let both = zb_settle(
        &apply(
            &s,
            GameAction::cast(P0, card)
                .targets(vec![Target::Object(lions), Target::Object(bears)])
                .payment(Payment::from_pool())
                .modes(vec![0, 1])
                .build(),
            &ApplyFlags::NONE,
        )
        .unwrap(),
    );
    assert!(both.find_on_battlefield(P1, &SAVANNAH_LIONS).is_none());
    assert_eq!(zb_counters(&both, bears), 1);
    let only_counter = zb_settle(
        &apply(
            &s,
            GameAction::cast(P0, card)
                .targets(vec![Target::Object(bears)])
                .payment(Payment::from_pool())
                .modes(vec![1])
                .build(),
            &ApplyFlags::NONE,
        )
        .unwrap(),
    );
    assert_eq!(zb_counters(&only_counter, bears), 1);
    assert!(
        only_counter
            .find_on_battlefield(P1, &SAVANNAH_LIONS)
            .is_some()
    );
    assert!(
        apply(
            &s,
            GameAction::cast(P0, card)
                .payment(Payment::from_pool())
                .modes(vec![])
                .build(),
            &ApplyFlags::NONE
        )
        .is_err(),
        "at least one mode"
    );
}

// ---------------------------------------------------------------------------
// Taborax, Hope's Demise

#[test]
fn taborax_grows_when_a_nontoken_creature_of_yours_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[TABORAX_HOPES_DEMISE, GRIZZLY_BEARS])
        .permanent(P0, cards::token(&cards::token_ids::CAT_1_1_WHITE).unwrap())
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 3)
        .build();
    let taborax = s.find_on_battlefield(P0, &TABORAX_HOPES_DEMISE).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let cat = s
        .permanents()
        .find(|o| o.card.name == "Cat Token")
        .map(|o| o.id)
        .unwrap();
    assert!(s.has_keyword(taborax, Keyword::Flying));
    let s = zb_cast(&s, &LIGHTNING_BOLT, vec![Target::Object(lions)]);
    assert_eq!(zb_counters(&s, taborax), 0, "an opponent's creature");
    let s = zb_cast(&s, &LIGHTNING_BOLT, vec![Target::Object(cat)]);
    assert_eq!(zb_counters(&s, taborax), 0, "a token");
    let s = zb_cast(&s, &LIGHTNING_BOLT, vec![Target::Object(bears)]);
    assert_eq!(zb_counters(&s, taborax), 1);
    assert!(s.pending.is_none(), "{:?}", s.pending);
}

#[test]
fn taborax_may_draw_when_a_cleric_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[TABORAX_HOPES_DEMISE, LUMINARCH_ASPIRANT])
        .hand(P0, &[LIGHTNING_BOLT])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Red, 1)
        .build();
    let aspirant = s.find_on_battlefield(P0, &LUMINARCH_ASPIRANT).unwrap();
    let s = zb_cast(&s, &LIGHTNING_BOLT, vec![Target::Object(aspirant)]);
    let s = option(&s, P0, 1);
    let s = zb_settle(&s);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P0).life, 19);
}

#[test]
fn taborax_has_lifelink_with_five_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[TABORAX_HOPES_DEMISE])
        .counters(P0, &TABORAX_HOPES_DEMISE, CounterKind::PlusOnePlusOne, 5)
        .build();
    let taborax = s.find_on_battlefield(P0, &TABORAX_HOPES_DEMISE).unwrap();
    assert!(s.has_keyword(taborax, Keyword::Lifelink));
    let s = Scenario::new()
        .battlefield(P0, &[TABORAX_HOPES_DEMISE])
        .counters(P0, &TABORAX_HOPES_DEMISE, CounterKind::PlusOnePlusOne, 4)
        .build();
    let taborax = s.find_on_battlefield(P0, &TABORAX_HOPES_DEMISE).unwrap();
    assert!(!s.has_keyword(taborax, Keyword::Lifelink));
}

// ---------------------------------------------------------------------------
// The party cards

/// A creature of each party type: Cleric, Rogue, Warrior, Wizard.
const ZB_FULL_PARTY: [OracleId; 4] = [
    LUMINARCH_ASPIRANT,
    NIMANA_SKYDANCER,
    CLIFFHAVEN_SELL_SWORD,
    FARSIGHT_ADEPT,
];

/// "Target opponent reveals a number of cards from their hand equal to the
/// number of creatures in your party. You choose one of those cards. That
/// player discards that card."
#[test]
fn acquisitions_expert_reveals_as_many_cards_as_your_party() {
    let s = Scenario::new()
        .hand(P0, &[ACQUISITIONS_EXPERT])
        .battlefield(P0, &[LUMINARCH_ASPIRANT])
        .hand(P1, &[ISLAND, FOREST, MOUNTAIN])
        .mana(P0, ManaType::Black, 2)
        .build();
    let island = s.find_in_hand(P1, &ISLAND).unwrap();
    let forest = s.find_in_hand(P1, &FOREST).unwrap();
    let mountain = s.find_in_hand(P1, &MOUNTAIN).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ACQUISITIONS_EXPERT,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    // Party: the Expert (Rogue) and the Aspirant (Cleric): two cards.
    let s = choose(&s, P1, vec![island, forest]);
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![mountain]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "only a revealed card can be chosen"
    );
    let s = zb_settle(&choose(&s, P0, vec![forest]));
    assert!(s.find_in_graveyard(P1, &FOREST).is_some());
    assert_eq!(s.player(P1).hand.len(), 2);
}

/// "This spell costs {1} less to cast for each creature in your party.
/// Search your library for a card, put it into your hand, then shuffle. If
/// you have a full party, you may cast a spell with mana value 4 or less from
/// your hand without paying its mana cost."
#[test]
fn coveted_prize_with_a_full_party_costs_one_and_casts_for_free() {
    let s = Scenario::new()
        .hand(P0, &[COVETED_PRIZE])
        .battlefield(P0, &ZB_FULL_PARTY)
        .library(P0, &[GRIZZLY_BEARS, LIGHTNING_BOLT])
        .mana(P0, ManaType::Black, 1)
        .build();
    let bolt = find_in_library(&s, P0, &LIGHTNING_BOLT).unwrap();
    let s = resolve_top(&cast(&s, P0, &COVETED_PRIZE, vec![], Payment::from_pool()));
    let s = if s.pending.is_some() {
        choose(&s, P0, vec![bolt])
    } else {
        s
    };
    let bolt = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    let s = zb_settle(&cast_from(&s, P0, bolt, vec![Target::Player(P1)], free()).unwrap());
    assert_eq!(s.player(P1).life, 17);
}

#[test]
fn coveted_prize_without_a_full_party_only_tutors() {
    let s = Scenario::new()
        .hand(P0, &[COVETED_PRIZE])
        .battlefield(P0, &ZB_FULL_PARTY[..3])
        .library(P0, &[GRIZZLY_BEARS, LIGHTNING_BOLT])
        .mana(P0, ManaType::Black, 2)
        .build();
    let one_short = Scenario::new()
        .hand(P0, &[COVETED_PRIZE])
        .battlefield(P0, &ZB_FULL_PARTY[..3])
        .mana(P0, ManaType::Black, 1)
        .build();
    assert!(
        try_cast(&one_short, P0, &COVETED_PRIZE, vec![], Payment::from_pool()).is_err(),
        "a party of three leaves it at two mana"
    );
    let bolt = find_in_library(&s, P0, &LIGHTNING_BOLT).unwrap();
    let s = resolve_top(&cast(&s, P0, &COVETED_PRIZE, vec![], Payment::from_pool()));
    let s = if s.pending.is_some() {
        zb_settle(&choose(&s, P0, vec![bolt]))
    } else {
        s
    };
    assert!(s.pending.is_none(), "{:?}", s.pending);
    assert!(s.find_in_hand(P0, &LIGHTNING_BOLT).is_some());
    assert_eq!(s.player(P1).life, 20);
}

#[test]
fn deadly_alliance_is_cheaper_by_your_party() {
    let s = Scenario::new()
        .hand(P0, &[DEADLY_ALLIANCE])
        .battlefield(P0, &ZB_FULL_PARTY)
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Black, 1)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = zb_cast(&s, &DEADLY_ALLIANCE, vec![Target::Object(angel)]);
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    let poor = Scenario::new()
        .hand(P0, &[DEADLY_ALLIANCE])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Black, 1)
        .build();
    let angel = poor.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    assert!(
        try_cast(
            &poor,
            P0,
            &DEADLY_ALLIANCE,
            vec![Target::Object(angel)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// "Target creature an opponent controls gets -X/-X until end of turn, where
/// X is the number of creatures in your party."
#[test]
fn dranas_silencer_shrinks_by_the_party_size() {
    let s = Scenario::new()
        .hand(P0, &[DRANAS_SILENCER])
        .battlefield(P0, &[LUMINARCH_ASPIRANT, GRIZZLY_BEARS])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Black, 6)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DRANAS_SILENCER,
        vec![],
        Payment::from_pool(),
    ));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(bears)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    // The Silencer is a Rogue, the Aspirant a Cleric: a party of two.
    let s = zb_settle(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    assert_eq!((s.power(angel), s.toughness(angel)), (Some(2), Some(2)));
}

/// "Return target creature card and up to one target Cleric, Rogue, Warrior,
/// or Wizard creature card from your graveyard to the battlefield."
#[test]
fn thwart_the_grave_returns_a_creature_and_a_party_member() {
    let s = Scenario::new()
        .hand(P0, &[THWART_THE_GRAVE])
        .graveyard(P0, &[SAVANNAH_LIONS, LUMINARCH_ASPIRANT, GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 6)
        .build();
    let lions = s.find_in_graveyard(P0, &SAVANNAH_LIONS).unwrap();
    let aspirant = s.find_in_graveyard(P0, &LUMINARCH_ASPIRANT).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &THWART_THE_GRAVE,
            vec![Target::Object(lions), Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err(),
        "the second target must be a party type"
    );
    let s = zb_cast(
        &s,
        &THWART_THE_GRAVE,
        vec![Target::Object(lions), Target::Object(aspirant)],
    );
    assert!(s.find_on_battlefield(P0, &SAVANNAH_LIONS).is_some());
    assert!(s.find_on_battlefield(P0, &LUMINARCH_ASPIRANT).is_some());
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

#[test]
fn thwart_the_grave_may_return_just_one() {
    let s = Scenario::new()
        .hand(P0, &[THWART_THE_GRAVE])
        .graveyard(P0, &[SAVANNAH_LIONS, LUMINARCH_ASPIRANT])
        .mana(P0, ManaType::Black, 6)
        .build();
    let lions = s.find_in_graveyard(P0, &SAVANNAH_LIONS).unwrap();
    let s = zb_cast(&s, &THWART_THE_GRAVE, vec![Target::Object(lions)]);
    assert!(s.find_on_battlefield(P0, &SAVANNAH_LIONS).is_some());
    assert!(s.find_in_graveyard(P0, &LUMINARCH_ASPIRANT).is_some());
}

// ---------------------------------------------------------------------------
// Modal double-faced cards, black fronts (rule 712.9)

/// Plays `card`'s land face from hand and checks it: the front face can't be
/// played as a land, the face enters tapped, and it taps for `mana`.
fn land_face(card: &OracleId, name: &str, mana: ManaType) {
    let s = Scenario::new().hand(P0, std::slice::from_ref(card)).build();
    let id = s.find_in_hand(P0, card).unwrap();
    assert!(apply(&s, GameAction::play_land(P0, id).build(), &ApplyFlags::NONE).is_err());
    let s = act(&s, GameAction::play_land(P0, id).back_face(true).build());
    let land = s.find_on_battlefield(P0, card).unwrap();
    assert_eq!(face_name(&s, land), name);
    assert!(s.object(land).unwrap().tapped);
    assert_eq!(s.lands_played_this_turn(P0), 1);
    let mut s = s;
    s.object_mut(land).unwrap().tapped = false;
    // The mana ability is the face's last ability.
    let last = s.abilities_of(land).len() - 1;
    let s = activate(&s, P0, land, last, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(mana), 1, "{name}");
}

#[test]
fn black_modal_lands_enter_tapped_and_tap_for_black() {
    land_face(
        &BLACKBLOOM_ROGUE_BLACKBLOOM_BOG,
        "Blackbloom Bog",
        ManaType::Black,
    );
    land_face(
        &HAGRA_MAULING_HAGRA_BROODPIT,
        "Hagra Broodpit",
        ManaType::Black,
    );
    land_face(
        &MALAKIR_REBIRTH_MALAKIR_MIRE,
        "Malakir Mire",
        ManaType::Black,
    );
    land_face(
        &PELAKKA_PREDATION_PELAKKA_CAVERNS,
        "Pelakka Caverns",
        ManaType::Black,
    );
    land_face(
        &ZOF_CONSUMPTION_ZOF_BLOODBOG,
        "Zof Bloodbog",
        ManaType::Black,
    );
}

#[test]
fn blackbloom_rogue_gets_three_power_against_a_full_graveyard() {
    for (theirs, ours, power) in [(8, 0, 5), (7, 0, 2), (0, 8, 2)] {
        let mut sc = Scenario::new().battlefield(P0, &[BLACKBLOOM_ROGUE_BLACKBLOOM_BOG]);
        for _ in 0..theirs {
            sc = sc.graveyard(P1, &[FOREST]);
        }
        for _ in 0..ours {
            sc = sc.graveyard(P0, &[FOREST]);
        }
        let s = sc.build();
        let rogue = s
            .find_on_battlefield(P0, &BLACKBLOOM_ROGUE_BLACKBLOOM_BOG)
            .unwrap();
        assert!(s.has_keyword(rogue, Keyword::Menace));
        assert_eq!((s.power(rogue), s.toughness(rogue)), (Some(power), Some(3)));
    }
}

#[test]
fn hagra_mauling_destroys_a_creature_and_costs_one_less_without_enemy_basics() {
    let build = |opponent_land: bool| {
        let mut sc = Scenario::new()
            .hand(P0, &[HAGRA_MAULING_HAGRA_BROODPIT])
            .battlefield(P1, &[HILL_GIANT])
            .mana(P0, ManaType::Black, 3);
        if opponent_land {
            sc = sc.battlefield(P1, &[MOUNTAIN]);
        }
        sc.build()
    };
    // An opponent's basic land: full price, {2}{B}{B}.
    let s = build(true);
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &HAGRA_MAULING_HAGRA_BROODPIT,
            vec![Target::Object(giant)],
            Payment::from_pool()
        )
        .is_err()
    );
    // None: {1}{B}{B}.
    let s = build(false);
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = cast(
        &s,
        P0,
        &HAGRA_MAULING_HAGRA_BROODPIT,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    );
    assert!(s.player(P0).mana_pool.is_empty());
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
}

#[test]
fn malakir_rebirth_costs_two_life_and_returns_the_creature_tapped_when_it_dies() {
    let s = Scenario::new()
        .hand(P0, &[MALAKIR_REBIRTH_MALAKIR_MIRE, LIGHTNING_BOLT])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MALAKIR_REBIRTH_MALAKIR_MIRE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 18);
    let mut s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    let back = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(s.object(back).unwrap().tapped);
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_none());
}

#[test]
fn malakir_rebirth_only_lasts_until_end_of_turn() {
    let s = Scenario::new()
        .hand(P0, &[MALAKIR_REBIRTH_MALAKIR_MIRE])
        .hand(P1, &[LIGHTNING_BOLT])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Black, 1)
        .mana(P1, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MALAKIR_REBIRTH_MALAKIR_MIRE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let s = advance_until(&s, |s| s.turn.number == 2);
    let mut s = s;
    s.player_mut(P1).mana_pool.add(ManaType::Red, 1);
    let mut s = resolve_top(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

#[test]
fn pelakka_predation_discards_a_card_with_mana_value_three_or_more() {
    let build = |hand: &[OracleId]| {
        Scenario::new()
            .hand(P0, &[PELAKKA_PREDATION_PELAKKA_CAVERNS])
            .hand(P1, hand)
            .mana(P0, ManaType::Black, 3)
            .build()
    };
    let s = build(&[GRIZZLY_BEARS, HILL_GIANT]);
    let bears = s.find_in_hand(P1, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_in_hand(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PELAKKA_PREDATION_PELAKKA_CAVERNS,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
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
    let s = choose(&s, P0, vec![giant]);
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some());

    // Nothing with mana value 3 or more: nothing is discarded.
    let s = build(&[GRIZZLY_BEARS]);
    let s = resolve_top(&cast(
        &s,
        P0,
        &PELAKKA_PREDATION_PELAKKA_CAVERNS,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.pending.is_none());
}

#[test]
fn pelakka_predation_targets_an_opponent_only() {
    let s = Scenario::new()
        .hand(P0, &[PELAKKA_PREDATION_PELAKKA_CAVERNS])
        .mana(P0, ManaType::Black, 3)
        .build();
    assert!(
        try_cast(
            &s,
            P0,
            &PELAKKA_PREDATION_PELAKKA_CAVERNS,
            vec![Target::Player(P0)],
            Payment::from_pool()
        )
        .is_err()
    );
}

#[test]
fn zof_consumption_drains_four() {
    let s = Scenario::new()
        .hand(P0, &[ZOF_CONSUMPTION_ZOF_BLOODBOG])
        .mana(P0, ManaType::Black, 6)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ZOF_CONSUMPTION_ZOF_BLOODBOG,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 24);
    assert_eq!(s.player(P1).life, 16);
}

// ----- Exact wording and rulings ---------------------------------------------------------

/// Thwart the Grave: one card may fill both "target" words (115.3), and it
/// returns once.
#[test]
fn thwart_the_grave_with_the_same_card_for_both_targets_returns_it_once() {
    let s = Scenario::new()
        .hand(P0, &[THWART_THE_GRAVE])
        .graveyard(P0, &[LUMINARCH_ASPIRANT])
        .mana(P0, ManaType::Black, 6)
        .build();
    let aspirant = s.find_in_graveyard(P0, &LUMINARCH_ASPIRANT).unwrap();
    let s = zb_cast(
        &s,
        &THWART_THE_GRAVE,
        vec![Target::Object(aspirant), Target::Object(aspirant)],
    );
    let on_battlefield = s
        .permanents()
        .filter(|o| o.card.name == "Luminarch Aspirant")
        .count();
    assert_eq!(on_battlefield, 1);
    assert!(s.find_in_graveyard(P0, &LUMINARCH_ASPIRANT).is_none());
}

/// Coveted Prize: the free cast takes only a mana value of 4 or less, and
/// only once, during the resolution.
#[test]
fn coveted_prize_free_cast_limits() {
    let s = Scenario::new()
        .hand(P0, &[COVETED_PRIZE, LIGHTNING_BOLT, LIGHTNING_BOLT])
        .battlefield(P0, &ZB_FULL_PARTY)
        .library(P0, &[THWART_THE_GRAVE, LIGHTNING_BOLT])
        .mana(P0, ManaType::Black, 1)
        .build();
    let thwart = find_in_library(&s, P0, &THWART_THE_GRAVE).unwrap();
    let s = resolve_top(&cast(&s, P0, &COVETED_PRIZE, vec![], Payment::from_pool()));
    let s = choose(&s, P0, vec![thwart]);
    let thwart = s.find_in_hand(P0, &THWART_THE_GRAVE).unwrap();
    // Rule 608.2g: the player chooses which card to cast first; Thwart the
    // Grave (mana value 6) can't be cast this way, so it isn't offered
    // (rule 601.3).
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![thwart],
            },
            &ApplyFlags::NONE,
        )
        .is_err(),
        "mana value 6 is too much"
    );
    assert!(cast_from(&s, P0, thwart, vec![], free()).is_err());
    let bolts = s.player(P0).hand.clone();
    let bolt = bolts
        .into_iter()
        .find(|id| s.object(*id).unwrap().card.name == "Lightning Bolt")
        .unwrap();
    let s = choose(&s, P0, vec![bolt]);
    let after = zb_settle(&cast_from(&s, P0, bolt, vec![Target::Player(P1)], free()).unwrap());
    assert_eq!(after.player(P1).life, 17);
    let other = after.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    assert!(
        cast_from(&after, P0, other, vec![Target::Player(P1)], free()).is_err(),
        "only one free cast"
    );
}

/// Skyclave Shade: the permission to cast it lasts this turn only.
#[test]
fn skyclave_shade_permission_ends_with_the_turn() {
    let s = Scenario::new()
        .graveyard(P0, &[SKYCLAVE_SHADE])
        .hand(P0, &[FOREST])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let id = s.find_in_hand(P0, &FOREST).unwrap();
    let s = zb_settle(&act(&s, GameAction::play_land(P0, id).build()));
    let mut later = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain
    });
    later.player_mut(P0).mana_pool.add(ManaType::Black, 2);
    let shade = later.find_in_graveyard(P0, &SKYCLAVE_SHADE).unwrap();
    assert!(cast_from(&later, P0, shade, vec![], Payment::from_pool()).is_err());
}

/// Acquisitions Expert: an opponent with fewer cards than the party size
/// reveals what they have.
#[test]
fn acquisitions_expert_with_a_short_hand_reveals_it_all() {
    let s = Scenario::new()
        .hand(P0, &[ACQUISITIONS_EXPERT])
        .battlefield(P0, &[LUMINARCH_ASPIRANT])
        .hand(P1, &[ISLAND])
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ACQUISITIONS_EXPERT,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert!(s.pending.is_none(), "nothing to choose: one card");
    let s = zb_settle(&s);
    assert!(s.find_in_graveyard(P1, &ISLAND).is_some());
}

/// Shadow Stinger: "another untapped Rogue you control" is any permanent, and
/// tapped ones are refused.
#[test]
fn shadow_stinger_can_tap_a_noncreature_rogue_but_not_a_tapped_one() {
    let kin = CardDefinition::artifact(OracleId::new("test-kin"), "Rogue Relic", "{0}")
        .also_type(CardType::Kindred)
        .with_subtypes(&["Rogue"]);
    let s = Scenario::new()
        .battlefield(P0, &[SHADOW_STINGER])
        .permanent(P0, kin.clone())
        .permanent_tapped(P0, kin)
        .build();
    let stinger = s.find_on_battlefield(P0, &SHADOW_STINGER).unwrap();
    let relics: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.name == "Rogue Relic")
        .map(|o| o.id)
        .collect();
    let tapped = relics
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().tapped)
        .unwrap();
    let untapped = relics
        .iter()
        .copied()
        .find(|id| !s.object(*id).unwrap().tapped)
        .unwrap();
    let index = ability_index(&s, stinger, "gains deathtouch");
    let tap = |id| Payment {
        additional: vec![AdditionalCost::Tap(vec![id])],
        ..Payment::default()
    };
    assert!(activate(&s, P0, stinger, index, vec![], tap(tapped)).is_err());
    let s = zb_settle(&activate(&s, P0, stinger, index, vec![], tap(untapped)).unwrap());
    assert!(s.has_keyword(stinger, Keyword::Deathtouch));
}

#[test]
fn drana_brings_in_a_vampire() {
    // Rule 611.2e: "the creature is a Vampire" applies as it enters, so
    // Forerunner of the Legion sees a Vampire enter.
    let s = zb_declare_step()
        .battlefield(P0, &[DRANA_THE_LAST_BLOODCHIEF, FORERUNNER_OF_THE_LEGION])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .build();
    let drana = s
        .find_on_battlefield(P0, &DRANA_THE_LAST_BLOODCHIEF)
        .unwrap();
    let s = resolve_top(&attack(&s, P0, &[drana], P1));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
}
