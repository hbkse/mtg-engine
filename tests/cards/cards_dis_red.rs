//! Behaviour tests for the red Dissension (DIS) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// War's Toll: "Whenever an opponent taps a land for mana, tap all lands
/// that player controls." Its controller's own lands are untouched.
#[test]
fn wars_toll_taps_all_lands_of_an_opponent_who_taps_one_for_mana() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[WARS_TOLL, MOUNTAIN])
        .battlefield(P1, &[FOREST, FOREST, MOUNTAIN])
        .build();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let s = act(&s, GameAction::activate(P1, forest, 0).build());
    let s = resolve_top(&s);
    assert!(
        s.permanents()
            .filter(|o| o.controller == P1)
            .all(|o| o.tapped)
    );
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    assert!(!s.object(mountain).unwrap().tapped);
}

/// War's Toll: "If a creature an opponent controls attacks, all creatures
/// that opponent controls attack if able" (rule 508.1d): attacking with one
/// but not another able creature is refused; attacking with none is fine.
#[test]
fn wars_toll_all_of_an_opponents_creatures_attack_if_one_does() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[WARS_TOLL])
        .battlefield(P1, &[GRIZZLY_BEARS, GIANT_SPIDER])
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let spider = s.find_on_battlefield(P1, &GIANT_SPIDER).unwrap();
    let s = to_declare_attackers(&s);
    assert!(try_declare_attack(&s, P1, &[bears], P0).is_err());
    assert!(try_declare_attack(&s, P1, &[bears, spider], P0).is_ok());
    assert!(try_declare_attack(&s, P1, &[], P0).is_ok());
}

/// Kill-Suit Cultist: "{B}, Sacrifice this creature: The next time damage
/// would be dealt to target creature this turn, destroy that creature
/// instead." Ruling: damage replaced this way isn't dealt.
#[test]
fn kill_suit_cultist_destroys_instead_of_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[KILL_SUIT_CULTIST])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let cultist = s.find_on_battlefield(P0, &KILL_SUIT_CULTIST).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            cultist,
            1,
            vec![Target::Object(giant)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P0, &KILL_SUIT_CULTIST).is_some());
    assert!(s.object(giant).is_some(), "nothing happens until damage");
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert!(s.object(giant).is_none());
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
}

/// Kill-Suit Cultist: "This creature attacks each combat if able."
#[test]
fn kill_suit_cultist_attacks_each_combat() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[KILL_SUIT_CULTIST])
        .build();
    let cultist = s.find_on_battlefield(P0, &KILL_SUIT_CULTIST).unwrap();
    let s = to_declare_attackers(&s);
    assert!(try_declare_attack(&s, P0, &[], P1).is_err());
    assert!(try_declare_attack(&s, P0, &[cultist], P1).is_ok());
}

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on the battlefield"))
}

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    for _ in 0..40 {
        if s.stack.is_empty() || s.pending.is_some() {
            break;
        }
        s = resolve_top(&s);
    }
    s
}

/// Cackling Flames: "3 damage to any target. Hellbent — 5 damage instead if
/// you have no cards in hand."
#[test]
fn cackling_flames_deals_five_when_hellbent() {
    let s = Scenario::new()
        .hand(P0, &[CACKLING_FLAMES])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CACKLING_FLAMES,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 15);
    let s = Scenario::new()
        .hand(P0, &[CACKLING_FLAMES, PLAINS])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CACKLING_FLAMES,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 17);
}

/// Demonfire: "X damage to any target. If a creature dealt damage this way
/// would die this turn, exile it instead. Hellbent — If you have no cards in
/// hand, this spell can't be countered and the damage can't be prevented."
#[test]
fn demonfire_exiles_a_dying_creature() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[DEMONFIRE, PLAINS])
        .mana(P0, ManaType::Red, 3)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let card = s.find_in_hand(P0, &DEMONFIRE).unwrap();
    let s = resolve_top(
        &apply(
            &s,
            GameAction::cast(P0, card)
                .x(2)
                .targets(vec![Target::Object(bears)])
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(s.exile.len(), 1);
}

/// Demonfire hellbent: it can't be countered, and the damage can't be
/// prevented.
#[test]
fn demonfire_hellbent_cannot_be_countered() {
    let s = Scenario::new()
        .hand(P0, &[DEMONFIRE])
        .hand(P1, &[CANCEL])
        .mana(P0, ManaType::Red, 3)
        .mana(P1, ManaType::Blue, 3)
        .build();
    let card = s.find_in_hand(P0, &DEMONFIRE).unwrap();
    let s = apply(
        &s,
        GameAction::cast(P0, card)
            .x(2)
            .targets(vec![Target::Player(P1)])
            .payment(Payment::from_pool())
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    let spell = s.stack[0].source_object();
    let s = act(&s, GameAction::pass(P0));
    let s = cast(
        &s,
        P1,
        &CANCEL,
        vec![Target::Object(spell)],
        Payment::from_pool(),
    );
    let s = settle(&s);
    assert_eq!(s.player(P1).life, 18, "not countered");
}

/// Flame-Kin War Scout: "When another creature enters, sacrifice this
/// creature. If you do, this creature deals 4 damage to that creature."
#[test]
fn flame_kin_war_scout_sacrifices_to_hit_the_entering_creature() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[FLAME_KIN_WAR_SCOUT])
        .hand(P1, &[HILL_GIANT])
        .mana(P1, ManaType::Red, 4)
        .build();
    let s = resolve_top(&cast(&s, P1, &HILL_GIANT, vec![], Payment::from_pool()));
    let s = settle(&s);
    assert!(s.find_in_graveyard(P0, &FLAME_KIN_WAR_SCOUT).is_some());
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some(), "4 damage");
}

/// Flaring Flame-Kin: "As long as this creature is enchanted, it gets +2/+2,
/// has trample, and has '{R}: This creature gets +1/+0 until end of turn.'"
#[test]
fn flaring_flame_kin_grows_only_while_enchanted() {
    let s = Scenario::new()
        .battlefield(P0, &[FLARING_FLAME_KIN])
        .build();
    let f = bf(&s, P0, &FLARING_FLAME_KIN);
    assert_eq!(s.power(f), Some(2));
    assert!(!s.has_keyword(f, Keyword::Trample));
    let s = Scenario::new()
        .battlefield(P0, &[FLARING_FLAME_KIN])
        .attached(P1, &PACIFISM, P0, &FLARING_FLAME_KIN)
        .mana(P0, ManaType::Red, 1)
        .build();
    let f = bf(&s, P0, &FLARING_FLAME_KIN);
    assert_eq!((s.power(f), s.toughness(f)), (Some(4), Some(4)));
    assert!(s.has_keyword(f, Keyword::Trample));
    let i = ability_index(&s, f, "+1/+0");
    let s = resolve_top(&activate(&s, P0, f, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(f), Some(5));
}

/// Gnat Alley Creeper: "This creature can't be blocked by creatures with
/// flying." Reach doesn't count (ruling).
#[test]
fn gnat_alley_creeper_cannot_be_blocked_by_fliers() {
    let s = Scenario::new()
        .battlefield(P0, &[GNAT_ALLEY_CREEPER])
        .battlefield(P1, &[SERRA_ANGEL, GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let creeper = bf(&s, P0, &GNAT_ALLEY_CREEPER);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[creeper], P1);
    let s = to_declare_blockers(&s);
    assert!(try_declare_blocks(&s, P1, &[(angel, creeper)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(bears, creeper)]).is_ok());
}

/// Ignorant Bliss: "Exile all cards from your hand face down. At the
/// beginning of the next end step, return those cards to your hand, then draw
/// a card."
#[test]
fn ignorant_bliss_returns_the_hand_and_draws_at_end_step() {
    let s = Scenario::new()
        .hand(P0, &[IGNORANT_BLISS, SHOCK, PLAINS])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &IGNORANT_BLISS, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).hand.len(), 0);
    assert_eq!(s.exile.len(), 2);
    let s = advance_until(&s, |s| s.player(P0).hand.len() == 3);
    assert!(s.find_in_hand(P0, &SHOCK).is_some());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Kindle the Carnage: "Discard a card at random. If you do, Kindle the
/// Carnage deals damage equal to that card's mana value to each creature. You
/// may repeat this process any number of times."
#[test]
fn kindle_the_carnage_discards_and_damages_each_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[SERRA_ANGEL])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[KINDLE_THE_CARNAGE, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &KINDLE_THE_CARNAGE,
        vec![],
        Payment::from_pool(),
    ));
    let s = if s.pending.is_some() {
        option(&s, P0, 0)
    } else {
        s
    };
    assert!(
        s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some(),
        "discarded"
    );
    assert!(
        s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some(),
        "2 damage kills the 2/2"
    );
    assert_eq!(s.object(bf(&s, P0, &SERRA_ANGEL)).unwrap().damage, 2);
}

/// Ogre Gatecrasher: "When this creature enters, destroy target creature with
/// defender."
#[test]
fn ogre_gatecrasher_destroys_a_defender() {
    let s = Scenario::new()
        .battlefield(P1, &[BENEVOLENT_ANCESTOR, GRIZZLY_BEARS])
        .hand(P0, &[OGRE_GATECRASHER])
        .mana(P0, ManaType::Red, 4)
        .build();
    let ancestor = bf(&s, P1, &BENEVOLENT_ANCESTOR);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &OGRE_GATECRASHER,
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
    let s = choose_targets(&s, P0, vec![Target::Object(ancestor)]);
    let s = settle(&s);
    assert!(s.find_in_graveyard(P1, &BENEVOLENT_ANCESTOR).is_some());
}

/// Psychotic Fury: "Target multicolored creature gains double strike until end
/// of turn. Draw a card."
#[test]
fn psychotic_fury_targets_a_multicolored_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[BOROS_RECKONER, GRIZZLY_BEARS])
        .hand(P0, &[PSYCHOTIC_FURY])
        .library(P0, &[PLAINS])
        .mana(P0, ManaType::Red, 2)
        .build();
    let reckoner = bf(&s, P0, &BOROS_RECKONER);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert!(
        try_cast(
            &s,
            P0,
            &PSYCHOTIC_FURY,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &PSYCHOTIC_FURY,
        vec![Target::Object(reckoner)],
        Payment::from_pool(),
    ));
    assert!(s.has_keyword(reckoner, Keyword::DoubleStrike));
    assert!(s.find_in_hand(P0, &PLAINS).is_some());
}

/// Rakdos Pit Dragon: "{R}{R}: flying until end of turn. {R}: +1/+0. Hellbent
/// — double strike as long as you have no cards in hand."
#[test]
fn rakdos_pit_dragon_flies_pumps_and_double_strikes_when_hellbent() {
    let s = Scenario::new()
        .battlefield(P0, &[RAKDOS_PIT_DRAGON])
        .mana(P0, ManaType::Red, 3)
        .build();
    let d = bf(&s, P0, &RAKDOS_PIT_DRAGON);
    assert!(s.has_keyword(d, Keyword::DoubleStrike));
    let fly = ability_index(&s, d, "gains flying");
    let pump = ability_index(&s, d, "+1/+0");
    let s = resolve_top(&activate(&s, P0, d, fly, vec![], Payment::from_pool()).unwrap());
    let s = resolve_top(&activate(&s, P0, d, pump, vec![], Payment::from_pool()).unwrap());
    assert!(s.has_keyword(d, Keyword::Flying));
    assert_eq!(s.power(d), Some(4));
    let s = Scenario::new()
        .battlefield(P0, &[RAKDOS_PIT_DRAGON])
        .hand(P0, &[PLAINS])
        .build();
    assert!(!s.has_keyword(bf(&s, P0, &RAKDOS_PIT_DRAGON), Keyword::DoubleStrike));
}

/// Sandstorm Eidolon: "{R}, Sacrifice this creature: Target creature can't
/// block this turn. Whenever you cast a multicolored spell, you may return this
/// card from your graveyard to your hand."
#[test]
fn sandstorm_eidolon_stops_a_block_and_returns() {
    let s = Scenario::new()
        .battlefield(P0, &[SANDSTORM_EIDOLON, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Red, 1)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let e = bf(&s, P0, &SANDSTORM_EIDOLON);
    let giant = bf(&s, P1, &HILL_GIANT);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, e, "can't block");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            e,
            i,
            vec![Target::Object(giant)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[bears], P1);
    let s = to_declare_blockers(&s);
    assert!(try_declare_blocks(&s, P1, &[(giant, bears)]).is_err());

    let s = Scenario::new()
        .graveyard(P0, &[SANDSTORM_EIDOLON])
        .hand(P0, &[BOROS_CHARM])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::White, 2)
        .build();
    let s = cast_mode(
        &s,
        P0,
        &BOROS_CHARM,
        vec![Target::Player(P1)],
        Payment::from_pool(),
        Some(0),
    );
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert!(s.find_in_hand(P0, &SANDSTORM_EIDOLON).is_some());
}

/// Resolves the stack: each trigger's target prompt is answered with
/// `targets`, a number choice with `number`, a pay-or-not prompt with yes.
fn resolve(s: &GameState, targets: &[Target], number: usize) -> GameState {
    let mut s = s.clone();
    for _ in 0..40 {
        s = match s.pending.clone() {
            Some(Decision::TriggerTargets { player, .. }) => {
                choose_targets(&s, player, targets.to_vec())
            }
            Some(Decision::EffectChoice {
                player,
                choice: EffectChoice::Number { .. },
                ..
            }) => option(&s, player, number),
            Some(Decision::EffectChoice {
                player,
                choice: EffectChoice::PayCost { .. },
                ..
            }) => {
                let lands: Vec<ObjectId> = s
                    .permanents()
                    .filter(|o| o.controller == player && o.card.is_land() && !o.tapped)
                    .map(|o| o.id)
                    .collect();
                pay(&s, player, Some(Payment::tap(&lands)))
            }
            Some(Decision::EffectChoice {
                player,
                choice: EffectChoice::Optional { .. },
                ..
            }) => option(&s, player, 1),
            Some(other) => panic!("unexpected {other:?}"),
            None if !s.stack.is_empty() => resolve_top(&s),
            None => break,
        };
    }
    s
}

/// Seal of Fire: "Sacrifice this enchantment: It deals 2 damage to any
/// target."
#[test]
fn seal_of_fire_sacrifices_itself_for_two_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[SEAL_OF_FIRE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let seal = bf(&s, P0, &SEAL_OF_FIRE);
    let s2 = resolve_top(&act(
        &s,
        GameAction::activate(P0, seal, 0)
            .targets(vec![Target::Player(P1)])
            .build(),
    ));
    assert_eq!(s2.player(P1).life, 18);
    assert!(s2.find_in_graveyard(P0, &SEAL_OF_FIRE).is_some());
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s3 = resolve_top(&act(
        &s,
        GameAction::activate(P0, seal, 0)
            .targets(vec![Target::Object(bears)])
            .build(),
    ));
    assert!(s3.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
}

/// Squealing Devil: "When this creature enters, you may pay {X}. If you do,
/// target creature gets +X/+0 until end of turn." and "When this creature
/// enters, sacrifice it unless {B} was spent to cast it."
#[test]
fn squealing_devil_pumps_for_x_and_needs_black() {
    let s = Scenario::new()
        .hand(P0, &[SQUEALING_DEVIL])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Black, 1)
        .battlefield(P0, &[FOREST, FOREST, FOREST])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SQUEALING_DEVIL,
        vec![],
        Payment::from_pool(),
    ));
    let devil = bf(&s, P0, &SQUEALING_DEVIL);
    let s = resolve(&s, &[Target::Object(devil)], 3);
    assert_eq!(
        s.power(devil),
        Some(5),
        "paid {{3}} for +3/+0; {{B}} was spent"
    );

    // Without {B} spent it is sacrificed (and a paid X is its own choice).
    let s = Scenario::new()
        .hand(P0, &[SQUEALING_DEVIL])
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SQUEALING_DEVIL,
        vec![],
        Payment::from_pool(),
    ));
    let devil = bf(&s, P0, &SQUEALING_DEVIL);
    let s = resolve(&s, &[Target::Object(devil)], 0);
    assert!(s.find_on_battlefield(P0, &SQUEALING_DEVIL).is_none());
    assert!(s.find_in_graveyard(P0, &SQUEALING_DEVIL).is_some());
}

/// Stalking Vengeance: "Whenever another creature you control dies, it deals
/// damage equal to its power to target player or planeswalker." Not its own
/// death, not an opponent's creature.
#[test]
fn stalking_vengeance_hits_for_the_dead_creatures_power() {
    let s = Scenario::new()
        .battlefield(P0, &[STALKING_VENGEANCE, HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let giant = bf(&s, P0, &HILL_GIANT);
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    );
    let s = resolve(&s, &[Target::Player(P1)], 0);
    assert!(s.find_in_graveyard(P0, &HILL_GIANT).is_some());
    assert_eq!(s.player(P1).life, 17, "the 3/3 Giant deals 3");
    // An opponent's creature dying does nothing.
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    let s = resolve(&s, &[Target::Player(P1)], 0);
    assert_eq!(s.player(P1).life, 17);
}

/// Stormscale Anarch: "{2}{R}, Discard a card at random: This creature deals
/// 2 damage to any target. If the discarded card was multicolored, this
/// creature deals 4 damage instead."
#[test]
fn stormscale_anarch_deals_four_for_a_multicolored_discard() {
    for (card, life) in [(GRIZZLY_BEARS, 18), (AZORIUS_FIRST_WING, 16)] {
        let s = Scenario::new()
            .battlefield(P0, &[STORMSCALE_ANARCH])
            .hand(P0, &[card])
            .mana(P0, ManaType::Red, 3)
            .build();
        let anarch = bf(&s, P0, &STORMSCALE_ANARCH);
        let s = resolve_top(
            &activate(
                &s,
                P0,
                anarch,
                0,
                vec![Target::Player(P1)],
                Payment::from_pool(),
            )
            .unwrap(),
        );
        assert_eq!(s.player(P1).life, life);
        assert!(s.player(P0).hand.is_empty());
    }
}

/// Taste for Mayhem: "Enchanted creature gets +2/+0. Hellbent — an additional
/// +2/+0 as long as you have no cards in hand."
#[test]
fn taste_for_mayhem_gets_bigger_when_hellbent() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[TASTE_FOR_MAYHEM])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &TASTE_FOR_MAYHEM,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(bears), Some(6), "no cards in hand: +4/+0");
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[TASTE_FOR_MAYHEM, PLAINS])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &TASTE_FOR_MAYHEM,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(bears), Some(4), "a card in hand: only +2/+0");
}

/// Utvara Scalper: "Flying. This creature attacks each combat if able."
#[test]
fn utvara_scalper_must_attack() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[UTVARA_SCALPER])
        .build();
    let scalper = bf(&s, P0, &UTVARA_SCALPER);
    let s = to_declare_attackers(&s);
    assert!(try_declare_attack(&s, P0, &[], P1).is_err());
    assert!(try_declare_attack(&s, P0, &[scalper], P1).is_ok());
}

/// Weight of Spires: "deals damage to target creature equal to the number of
/// nonbasic lands that creature's controller controls."
#[test]
fn weight_of_spires_counts_the_targets_controllers_nonbasic_lands() {
    let s = Scenario::new()
        .battlefield(P0, &[TROPICAL_ISLAND])
        .battlefield(
            P1,
            &[GRIZZLY_BEARS, TROPICAL_ISLAND, TROPICAL_ISLAND, FOREST],
        )
        .hand(P0, &[WEIGHT_OF_SPIRES])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &WEIGHT_OF_SPIRES,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(
        s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some(),
        "two nonbasic lands: 2 damage; my own nonbasic land doesn't count"
    );
}

/// Whiptail Moloch: "When this creature enters, it deals 3 damage to target
/// creature you control." It may target itself; an opponent's creature is not
/// a legal target.
#[test]
fn whiptail_moloch_damages_your_own_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[WHIPTAIL_MOLOCH])
        .mana(P0, ManaType::Red, 5)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = resolve_top(&cast(
        &s,
        P0,
        &WHIPTAIL_MOLOCH,
        vec![],
        Payment::from_pool(),
    ));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(giant)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = resolve(&s, &[Target::Object(bears)], 0);
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P0, &WHIPTAIL_MOLOCH).is_some());
}
