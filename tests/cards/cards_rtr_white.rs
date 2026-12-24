//! Behaviour tests for the white Return to Ravnica (RTR) cards: each test
//! casts, activates, triggers or attacks with the card and checks the result
//! against its oracle text.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

// ----- Helpers ---------------------------------------------------------------

/// Resolves the stack until it is empty or a decision is pending.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// Answers a pending trigger-target prompt (when the engine asks one) and
/// resolves the stack.
fn target_trigger(s: &GameState, targets: Vec<Target>) -> GameState {
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(s, P0, targets)
    } else {
        s.clone()
    };
    settle(&s)
}

fn named(s: &GameState, player: PlayerId, name: &str) -> usize {
    s.permanents_controlled_by(player)
        .into_iter()
        .filter(|id| s.object(*id).is_some_and(|o| o.card.name == name))
        .count()
}

fn pt(s: &GameState, id: ObjectId) -> (Option<i32>, Option<i32>) {
    (s.power(id), s.toughness(id))
}

/// Casts `card` (with `targets`) from `player`'s hand using the pool and
/// resolves the stack.
fn cast_settled(
    s: &GameState,
    player: PlayerId,
    card: &OracleId,
    targets: Vec<Target>,
) -> GameState {
    settle(&cast(s, player, card, targets, Payment::from_pool()))
}

// ----- Creatures ----------------------------------------------------------------

/// Angel of Serenity: flying; exile up to three other creatures (battlefield
/// or graveyards) when it enters, and return them to hand when it leaves.
#[test]
fn angel_of_serenity_exiles_and_returns_creatures() {
    let s = Scenario::new()
        .hand(P0, &[ANGEL_OF_SERENITY, UNLICENSED_DISINTEGRATION])
        .battlefield(P1, &[HILL_GIANT])
        .graveyard(P1, &[GRIZZLY_BEARS])
        .graveyard(P0, &[SERRA_ANGEL, SOL_RING])
        .mana(P0, ManaType::White, 3)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let bears = s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap();
    let serra = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let ring = s.find_in_graveyard(P0, &SOL_RING).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ANGEL_OF_SERENITY,
        vec![],
        Payment::from_pool(),
    ));
    let angel = s.find_on_battlefield(P0, &ANGEL_OF_SERENITY).unwrap();
    assert!(s.has_keyword(angel, Keyword::Flying));
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(ring)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "only creatures"
    );
    let s = target_trigger(
        &s,
        vec![
            Target::Object(giant),
            Target::Object(bears),
            Target::Object(serra),
        ],
    );
    // "You may": the exile is asked when the ability resolves.
    let declined = settle(&option(&s, P0, 0));
    assert!(declined.find_on_battlefield(P1, &HILL_GIANT).is_some());
    let s = settle(&option(&s, P0, 1));
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_none());
    assert!(s.find_in_graveyard(P0, &SERRA_ANGEL).is_none());
    // When the Angel leaves the battlefield, they return to their owners' hands.
    let s = Scenario::new()
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 2)
        .add_to(&s);
    let angel = s.find_on_battlefield(P0, &ANGEL_OF_SERENITY).unwrap();
    let s = cast_settled(
        &s,
        P0,
        &UNLICENSED_DISINTEGRATION,
        vec![Target::Object(angel)],
    );
    assert!(s.find_on_battlefield(P0, &ANGEL_OF_SERENITY).is_none());
    assert!(s.find_in_hand(P1, &HILL_GIANT).is_some());
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_hand(P0, &SERRA_ANGEL).is_some());
}

/// Armory Guard has vigilance as long as you control a Gate.
#[test]
fn armory_guard_has_vigilance_with_a_gate() {
    let without = Scenario::new().battlefield(P0, &[ARMORY_GUARD]).build();
    let guard = without.find_on_battlefield(P0, &ARMORY_GUARD).unwrap();
    assert!(!without.has_keyword(guard, Keyword::Vigilance));
    let with = Scenario::new()
        .battlefield(P0, &[ARMORY_GUARD, AZORIUS_GUILDGATE])
        .build();
    let guard = with.find_on_battlefield(P0, &ARMORY_GUARD).unwrap();
    assert!(with.has_keyword(guard, Keyword::Vigilance));
    assert_eq!(pt(&with, guard), (Some(2), Some(5)));
}

/// Arrest: the enchanted creature can't attack, and its activated abilities
/// can't be activated.
#[test]
fn arrest_stops_a_creature() {
    let s = Scenario::new()
        .hand(P0, &[ARREST])
        .battlefield(P0, &[SELESNYA_SENTRY])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let sentry = s.find_on_battlefield(P0, &SELESNYA_SENTRY).unwrap();
    let s = cast_settled(&s, P0, &ARREST, vec![Target::Object(sentry)]);
    let s = Scenario::new().mana(P0, ManaType::Green, 6).add_to(&s);
    let i = ability_index(&s, sentry, "Regenerate");
    assert!(activate(&s, P0, sentry, i, vec![], Payment::from_pool()).is_err());
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    assert!(
        apply(
            &s,
            GameAction::declare_attackers(
                P0,
                vec![AttackDeclaration {
                    attacker: sentry,
                    target: AttackTarget::Player(P1)
                }]
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

/// Avenging Arrow: destroy target creature that dealt damage this turn.
#[test]
fn avenging_arrow_needs_a_creature_that_dealt_damage() {
    let s = Scenario::new()
        .hand(P0, &[AVENGING_ARROW])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = hit_unblocked(&s, bears);
    let s = Scenario::new().mana(P0, ManaType::White, 3).add_to(&s);
    let arrow = s.find_in_hand(P0, &AVENGING_ARROW).unwrap();
    let try_on = |target| {
        apply(
            &s,
            GameAction::cast(P0, arrow)
                .targets(vec![Target::Object(target)])
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(try_on(giant).is_err(), "it dealt no damage");
    let s = settle(&try_on(bears).unwrap());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
}

/// Bazaar Krovod: another attacking creature gets +0/+2 and untaps.
#[test]
fn bazaar_krovod_pumps_and_untaps_another_attacker() {
    let s = Scenario::new()
        .battlefield(P0, &[BAZAAR_KROVOD, GRIZZLY_BEARS])
        .build();
    let krovod = s.find_on_battlefield(P0, &BAZAAR_KROVOD).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[krovod, bears], P1);
    assert!(s.object(bears).unwrap().tapped);
    let s = target_trigger(&s, vec![Target::Object(bears)]);
    assert_eq!(pt(&s, bears), (Some(2), Some(4)));
    assert!(!s.object(bears).unwrap().tapped);
    assert_eq!(pt(&s, krovod), (Some(2), Some(5)), "not itself");
}

/// Keening Apparition: sacrifice it to destroy target enchantment.
#[test]
fn keening_apparition_destroys_an_enchantment() {
    let s = Scenario::new()
        .battlefield(P0, &[KEENING_APPARITION])
        .battlefield(P1, &[OATH_OF_AJANI, GRIZZLY_BEARS])
        .build();
    let oath = s.find_on_battlefield(P1, &OATH_OF_AJANI).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let id = s.find_on_battlefield(P0, &KEENING_APPARITION).unwrap();
    let i = ability_index(&s, id, "Destroy target enchantment");
    assert!(
        activate(
            &s,
            P0,
            id,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = settle(
        &activate(
            &s,
            P0,
            id,
            i,
            vec![Target::Object(oath)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P1, &OATH_OF_AJANI).is_none());
    assert!(s.find_on_battlefield(P0, &KEENING_APPARITION).is_none());
}

/// Palisade Giant: all damage to you and your other permanents is dealt to
/// it instead.
#[test]
fn palisade_giant_takes_the_damage() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .battlefield(P0, &[PALISADE_GIANT, GRIZZLY_BEARS])
        .mana(P1, ManaType::Red, 2)
        .build();
    let giant = s.find_on_battlefield(P0, &PALISADE_GIANT).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = cast_settled(&s, P1, &LIGHTNING_BOLT, vec![Target::Player(P0)]);
    assert_eq!(s.player(P0).life, 20);
    assert_eq!(s.object(giant).unwrap().damage, 3);
    let s = cast_settled(&s, P1, &LIGHTNING_BOLT, vec![Target::Object(bears)]);
    assert!(
        s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some(),
        "the Bears are spared"
    );
    assert_eq!(s.object(giant).unwrap().damage, 6);
}

/// Phantom General: creature tokens you control get +1/+1.
#[test]
fn phantom_general_pumps_tokens() {
    let s = Scenario::new()
        .hand(P0, &[SELLER_OF_SONGBIRDS])
        .battlefield(P0, &[PHANTOM_GENERAL])
        .battlefield(P1, &[PHANTOM_GENERAL])
        .mana(P0, ManaType::White, 3)
        .build();
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &SELLER_OF_SONGBIRDS,
        vec![],
        Payment::from_pool(),
    )));
    let seller = s.find_on_battlefield(P0, &SELLER_OF_SONGBIRDS).unwrap();
    assert_eq!(pt(&s, seller), (Some(1), Some(2)), "not a token");
    let bird = s
        .permanents_controlled_by(P0)
        .into_iter()
        .find(|id| s.object(*id).unwrap().card.name == "Bird Token")
        .unwrap();
    assert_eq!(pt(&s, bird), (Some(2), Some(2)));
    assert!(s.has_keyword(bird, Keyword::Flying));
}

/// Precinct Captain: first strike; a Soldier token on combat damage to a
/// player.
#[test]
fn precinct_captain_makes_soldiers() {
    let s = Scenario::new().battlefield(P0, &[PRECINCT_CAPTAIN]).build();
    let captain = s.find_on_battlefield(P0, &PRECINCT_CAPTAIN).unwrap();
    assert!(s.has_keyword(captain, Keyword::FirstStrike));
    let s = settle(&hit_unblocked(&s, captain));
    assert_eq!(named(&s, P0, "Soldier Token"), 1);
    assert_eq!(s.player(P1).life, 18);
}

/// Security Blockade: a Knight token when it enters; the enchanted land
/// Security Blockade: a Knight token when it enters; the enchanted land
/// prevents the next 1 damage to you.
#[test]
fn security_blockade_makes_a_knight_and_a_shield() {
    let s = Scenario::new()
        .hand(P0, &[SECURITY_BLOCKADE, LIGHTNING_BOLT])
        .battlefield(P0, &[PLAINS])
        .mana(P0, ManaType::White, 3)
        .build();
    let plains = s.find_on_battlefield(P0, &PLAINS).unwrap();
    let s = cast_settled(&s, P0, &SECURITY_BLOCKADE, vec![Target::Object(plains)]);
    assert_eq!(named(&s, P0, "Knight Token"), 1);
    let i = ability_index(&s, plains, "Prevent the next 1 damage");
    let s = settle(&activate(&s, P0, plains, i, vec![], Payment::from_pool()).unwrap());
    let s = Scenario::new().mana(P0, ManaType::Red, 1).add_to(&s);
    let s = cast_settled(&s, P0, &LIGHTNING_BOLT, vec![Target::Player(P0)]);
    assert_eq!(s.player(P0).life, 18, "3 damage less 1");
}

/// Selesnya Sentry: {5}{G}: regenerate.
#[test]
fn selesnya_sentry_regenerates() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT])
        .battlefield(P0, &[SELESNYA_SENTRY])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 5)
        .mana(P0, ManaType::Red, 1)
        .build();
    let sentry = s.find_on_battlefield(P0, &SELESNYA_SENTRY).unwrap();
    let i = ability_index(&s, sentry, "Regenerate");
    let s = settle(&activate(&s, P0, sentry, i, vec![], Payment::from_pool()).unwrap());
    let s = cast_settled(&s, P0, &LIGHTNING_BOLT, vec![Target::Object(sentry)]);
    let sentry = s.find_on_battlefield(P0, &SELESNYA_SENTRY).unwrap();
    assert!(s.object(sentry).unwrap().tapped, "regenerated");
}

/// Seller of Songbirds: a 1/1 white Bird with flying.
#[test]
fn seller_of_songbirds_makes_a_bird() {
    let s = Scenario::new()
        .hand(P0, &[SELLER_OF_SONGBIRDS])
        .mana(P0, ManaType::White, 3)
        .build();
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &SELLER_OF_SONGBIRDS,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(named(&s, P0, "Bird Token"), 1);
}

/// Soul Tithe: the enchanted permanent's controller sacrifices it at their
/// upkeep unless they pay its mana value.
#[test]
fn soul_tithe_taxes_the_upkeep() {
    let setup = || {
        Scenario::new()
            .hand(P0, &[SOUL_TITHE])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .library(P0, &[ISLAND; 6])
            .library(P1, &[ISLAND; 6])
            .mana(P0, ManaType::White, 2)
            .build()
    };
    let s = setup();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = cast_settled(&s, P0, &SOUL_TITHE, vec![Target::Object(bears)]);
    let s = advance_until(&s, |s| {
        s.turn.number >= 2 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    let s = Scenario::new().mana(P1, ManaType::Green, 2).add_to(&s);
    let s = resolve_top(&s);
    let paid = pay(&s, P1, Some(Payment::from_pool()));
    assert!(paid.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
    let declined = pay(&s, P1, None);
    assert!(declined.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
}

/// Sunspire Griffin and Trained Caracal: flying and lifelink bodies.
#[test]
fn sunspire_griffin_and_trained_caracal() {
    let s = Scenario::new()
        .battlefield(P0, &[SUNSPIRE_GRIFFIN, TRAINED_CARACAL])
        .build();
    let griffin = s.find_on_battlefield(P0, &SUNSPIRE_GRIFFIN).unwrap();
    let caracal = s.find_on_battlefield(P0, &TRAINED_CARACAL).unwrap();
    assert!(s.has_keyword(griffin, Keyword::Flying));
    assert!(s.has_keyword(caracal, Keyword::Lifelink));
    let s = settle(&hit_unblocked(&s, caracal));
    assert_eq!(s.player(P0).life, 21);
}

/// Swift Justice: +1/+0, first strike and lifelink until end of turn.
#[test]
fn swift_justice_grants_abilities() {
    let s = Scenario::new()
        .hand(P0, &[SWIFT_JUSTICE])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .library(P0, &[ISLAND; 5])
        .library(P1, &[ISLAND; 5])
        .mana(P0, ManaType::White, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = cast_settled(&s, P0, &SWIFT_JUSTICE, vec![Target::Object(bears)]);
    assert_eq!(pt(&s, bears), (Some(3), Some(2)));
    assert!(s.has_keyword(bears, Keyword::FirstStrike));
    assert!(s.has_keyword(bears, Keyword::Lifelink));
    let later = advance_until(&s, |s| s.turn.number >= 2);
    let bears = later.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(!later.has_keyword(bears, Keyword::Lifelink));
}

// ----- Detain and populate -------------------------------------------------------

fn knight_token() -> CardDefinition {
    cards::token(&cards::token_ids::KNIGHT_2_2_WHITE_VIGILANCE).unwrap()
}

/// Whether `creature` is refused an attack declaration on P1's next turn
/// (both libraries must be set up).
fn cant_attack_next_turn(s: &GameState, creature: ObjectId) -> bool {
    let s = advance_until(s, |s| {
        s.turn.active_player == P1 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    apply(
        &s,
        GameAction::declare_attackers(
            P1,
            vec![AttackDeclaration {
                attacker: creature,
                target: AttackTarget::Player(P0),
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    )
    .is_err()
}

/// Azorius Arrester: detains the target creature an opponent controls: it
/// can't attack on their turn; their other creature still can.
#[test]
fn azorius_arrester_detains_a_creature() {
    let s = Scenario::new()
        .hand(P0, &[AZORIUS_ARRESTER])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .library(P0, &[PLAINS; 5])
        .library(P1, &[PLAINS; 5])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &AZORIUS_ARRESTER,
        vec![],
        Payment::from_pool(),
    ));
    let s = target_trigger(&s, vec![Target::Object(bears)]);
    assert!(cant_attack_next_turn(&s, bears));
    assert!(!cant_attack_next_turn(&s, giant));
}

/// Azorius Arrester: its controller's own creatures aren't legal targets.
#[test]
fn azorius_arrester_cant_target_your_own_creature() {
    let s = Scenario::new()
        .hand(P0, &[AZORIUS_ARRESTER])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &AZORIUS_ARRESTER,
        vec![],
        Payment::from_pool(),
    ));
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(mine)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

/// Azorius Justiciar: detains up to two target creatures your opponents control.
#[test]
fn azorius_justiciar_detains_two_creatures() {
    let s = Scenario::new()
        .hand(P0, &[AZORIUS_JUSTICIAR])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .library(P0, &[PLAINS; 5])
        .library(P1, &[PLAINS; 5])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &AZORIUS_JUSTICIAR,
        vec![],
        Payment::from_pool(),
    ));
    let s = target_trigger(&s, vec![Target::Object(bears), Target::Object(giant)]);
    assert!(cant_attack_next_turn(&s, bears));
    assert!(cant_attack_next_turn(&s, giant));
}

/// Martial Law: at the beginning of your upkeep, detain target creature an
/// opponent controls.
#[test]
fn martial_law_detains_each_upkeep() {
    let s = Scenario::new()
        .battlefield(P0, &[MARTIAL_LAW])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .library(P0, &[PLAINS; 5])
        .library(P1, &[PLAINS; 5])
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    // P0's next upkeep comes after P1's turn.
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0
            && s.turn.number > 2
            && matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let s = target_trigger(&s, vec![Target::Object(bears)]);
    assert!(cant_attack_next_turn(&s, bears));
}

/// Eyes in the Skies: creates a 1/1 flying Bird, then populates: with no
/// other token, the Bird is copied.
#[test]
fn eyes_in_the_skies_makes_two_birds_from_nothing() {
    let s = Scenario::new()
        .hand(P0, &[EYES_IN_THE_SKIES])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = cast_settled(&s, P0, &EYES_IN_THE_SKIES, vec![]);
    assert_eq!(named(&s, P0, "Bird Token"), 2);
}

/// Eyes in the Skies: populate may copy another token you control instead.
#[test]
fn eyes_in_the_skies_can_copy_another_token() {
    let s = Scenario::new()
        .hand(P0, &[EYES_IN_THE_SKIES])
        .permanent(P0, knight_token())
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = cast_settled(&s, P0, &EYES_IN_THE_SKIES, vec![]);
    let knight = s
        .permanents_controlled_by(P0)
        .into_iter()
        .find(|id| s.object(*id).unwrap().card.name == "Knight Token")
        .unwrap();
    let s = settle(&choose(&s, P0, vec![knight]));
    assert_eq!(named(&s, P0, "Knight Token"), 2);
    assert_eq!(named(&s, P0, "Bird Token"), 1);
}

/// Rootborn Defenses: populate (with no token, nothing), and your creatures
/// gain indestructible until end of turn, a copy included.
#[test]
fn rootborn_defenses_populates_and_protects() {
    let s = Scenario::new()
        .hand(P0, &[ROOTBORN_DEFENSES])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .permanent(P0, knight_token())
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = cast_settled(&s, P0, &ROOTBORN_DEFENSES, vec![]);
    assert!(s.has_keyword(bears, Keyword::Indestructible));
    assert!(!s.has_keyword(giant, Keyword::Indestructible));
    assert_eq!(named(&s, P0, "Knight Token"), 2);
    for id in s.permanents_controlled_by(P0) {
        assert!(s.has_keyword(id, Keyword::Indestructible), "the copy too");
    }
}

/// Rootborn Defenses with no creature token: populate does nothing.
#[test]
fn rootborn_defenses_without_a_token_populates_nothing() {
    let s = Scenario::new()
        .hand(P0, &[ROOTBORN_DEFENSES])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = cast_settled(&s, P0, &ROOTBORN_DEFENSES, vec![]);
    assert_eq!(s.permanents_controlled_by(P0).len(), 1);
}

/// Trostani's Judgment: exiles the target creature, then populates.
#[test]
fn trostanis_judgment_exiles_then_populates() {
    let s = Scenario::new()
        .hand(P0, &[TROSTANIS_JUDGMENT])
        .permanent(P0, knight_token())
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = cast_settled(&s, P0, &TROSTANIS_JUDGMENT, vec![Target::Object(giant)]);
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert_eq!(exiled_owned_by(&s, P1).len(), 1);
    assert_eq!(named(&s, P0, "Knight Token"), 2);
}

/// Trostani's Judgment can exile a token it would otherwise copy: the
/// populate then has nothing to copy.
#[test]
fn trostanis_judgment_exiling_the_only_token_populates_nothing() {
    let s = Scenario::new()
        .hand(P0, &[TROSTANIS_JUDGMENT])
        .permanent(P1, knight_token())
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let knight = s.find_on_battlefield_named(P1, "Knight Token").unwrap();
    let s = cast_settled(&s, P0, &TROSTANIS_JUDGMENT, vec![Target::Object(knight)]);
    assert_eq!(s.permanents_controlled_by(P0).len(), 0);
    assert_eq!(s.permanents_controlled_by(P1).len(), 0);
}

// ----- Populate (rule 701.36) -----

/// A 2/2 green Bear creature token.
fn bear_token() -> CardDefinition {
    CardDefinition::creature_token("Bear", &[Color::Green], &["Bear"], 2, 2)
}

/// The creature tokens `p` controls, by name.
fn tokens_named(s: &GameState, p: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == p && o.card.is_token && o.card.name == name)
        .count()
}

/// Answers a pending populate choice by picking the token named `name`.
fn populate_choice(s: &GameState, name: &str) -> GameState {
    if let Some(Decision::EffectChoice {
        player,
        choice: EffectChoice::ChooseObjects { candidates, .. },
        ..
    }) = &s.pending
    {
        let pick = candidates
            .iter()
            .copied()
            .find(|id| s.object(*id).is_some_and(|o| o.card.name == name))
            .expect("the token is a candidate");
        return choose(s, *player, vec![pick]);
    }
    s.clone()
}

#[test]
fn eyes_in_the_skies_makes_a_bird_then_populates() {
    // Alone, the new Bird is the token to copy.
    let s = Scenario::new()
        .hand(P0, &[EYES_IN_THE_SKIES])
        .mana(P0, ManaType::White, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &EYES_IN_THE_SKIES,
        vec![],
        Payment::from_pool(),
    ));
    let s = populate_choice(&s, "Bird Token");
    assert_eq!(tokens_named(&s, P0, "Bird Token"), 2);
    // With a Bear token too, either may be copied.
    let s = Scenario::new()
        .hand(P0, &[EYES_IN_THE_SKIES])
        .permanent(P0, bear_token())
        .mana(P0, ManaType::White, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &EYES_IN_THE_SKIES,
        vec![],
        Payment::from_pool(),
    ));
    let s = populate_choice(&s, "Bear Token");
    assert_eq!(tokens_named(&s, P0, "Bird Token"), 1);
    assert_eq!(tokens_named(&s, P0, "Bear Token"), 2);
}

#[test]
fn rootborn_defenses_populates_and_makes_your_creatures_indestructible() {
    let s = Scenario::new()
        .hand(P0, &[ROOTBORN_DEFENSES])
        .permanent(P0, bear_token())
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ROOTBORN_DEFENSES,
        vec![],
        Payment::from_pool(),
    ));
    let s = populate_choice(&s, "Bear Token");
    assert_eq!(tokens_named(&s, P0, "Bear Token"), 2);
    for id in s.creatures_controlled_by(P0) {
        assert!(s.has_keyword(id, Keyword::Indestructible), "{id:?}");
    }
    for id in s.creatures_controlled_by(P1) {
        assert!(!s.has_keyword(id, Keyword::Indestructible));
    }
}

/// Whether `who` (one of P1's creatures) is refused as an attacker on P1's
/// next turn.
fn cant_attack(s: &GameState, who: ObjectId) -> bool {
    let s = advance_until(s, |s| {
        s.turn.active_player == P1 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    apply(
        &s,
        GameAction::declare_attackers(
            P1,
            vec![AttackDeclaration {
                attacker: who,
                target: AttackTarget::Player(P0),
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    )
    .is_err()
}

#[test]
fn azorius_arrester_detains_a_creature_an_opponent_controls() {
    let s = Scenario::new()
        .hand(P0, &[AZORIUS_ARRESTER])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS, LLANOWAR_ELVES])
        .mana(P0, ManaType::White, 2)
        .library(P0, &[FOREST; 8])
        .library(P1, &[FOREST; 8])
        .build();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let elves = s.find_on_battlefield(P1, &LLANOWAR_ELVES).unwrap();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &AZORIUS_ARRESTER,
        vec![],
        Payment::from_pool(),
    ));
    // Your own creatures aren't targets.
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(mine)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = target_trigger(&s, vec![Target::Object(theirs)]);
    assert!(cant_attack(&s, theirs));
    assert!(!cant_attack(&s, elves), "only the target is detained");
}

#[test]
fn azorius_justiciar_detains_up_to_two_creatures() {
    let s = Scenario::new()
        .hand(P0, &[AZORIUS_JUSTICIAR])
        .battlefield(P1, &[GRIZZLY_BEARS, LLANOWAR_ELVES, SERRA_ANGEL])
        .mana(P0, ManaType::White, 4)
        .library(P0, &[FOREST; 8])
        .library(P1, &[FOREST; 8])
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let elves = s.find_on_battlefield(P1, &LLANOWAR_ELVES).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &AZORIUS_JUSTICIAR,
        vec![],
        Payment::from_pool(),
    ));
    let s = target_trigger(&s, vec![Target::Object(bears), Target::Object(elves)]);
    assert!(cant_attack(&s, bears));
    assert!(cant_attack(&s, elves));
    assert!(!cant_attack(&s, angel));
}

#[test]
fn martial_law_detains_at_the_beginning_of_your_upkeep() {
    let s = Scenario::new()
        .battlefield(P0, &[MARTIAL_LAW])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .library(P0, &[FOREST; 8])
        .library(P1, &[FOREST; 8])
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    // Your upkeep: the trigger asks for its target.
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let s = target_trigger(&s, vec![Target::Object(bears)]);
    assert!(cant_attack(&s, bears));
}

// ----- Sphere of Safety -----

fn sphere_attack(
    s: &GameState,
    attackers: &[ObjectId],
    payment: Payment,
) -> Result<GameState, InvalidAction> {
    apply(
        s,
        GameAction::declare_attackers(
            P0,
            attackers
                .iter()
                .map(|a| AttackDeclaration {
                    attacker: *a,
                    target: AttackTarget::Player(P1),
                })
                .collect(),
        )
        .payment(payment)
        .build(),
        &ApplyFlags::NONE,
    )
}

// {X} for each attacker, X the number of enchantments its controller
// controls: two enchantments, {2} per attacker.
#[test]
fn sphere_of_safety_taxes_each_attacker_by_the_enchantments_you_control() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB, BEAR_CUB, FOREST, FOREST, FOREST, FOREST])
        .battlefield(P1, &[SPHERE_OF_SAFETY, GLORIOUS_ANTHEM])
        .build();
    let bears = s.find_all_on_battlefield(P0, &BEAR_CUB);
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    assert!(sphere_attack(&s, &bears[..1], Payment::tap(&forests[..1])).is_err());
    assert!(sphere_attack(&s, &bears[..1], Payment::tap(&forests[..2])).is_ok());
    assert!(sphere_attack(&s, &bears, Payment::tap(&forests[..3])).is_err());
    let s = sphere_attack(&s, &bears, Payment::tap(&forests)).unwrap();
    assert!(s.object(bears[1]).unwrap().is_attacking());
}

// Only the enchantments the Sphere's controller controls count: with the
// Sphere alone, {1} per attacker.
#[test]
fn sphere_of_safety_counts_only_your_enchantments() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB, FOREST, GLORIOUS_ANTHEM])
        .battlefield(P1, &[SPHERE_OF_SAFETY])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    assert!(sphere_attack(&s, &[bear], Payment::default()).is_err());
    assert!(sphere_attack(&s, &[bear], Payment::tap(&[forest])).is_ok());
}

// Ruling: a creature that attacks each combat if able needn't attack while
// the cost applies.
#[test]
fn sphere_of_safety_lets_a_creature_that_must_attack_stay_home() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[JUGGERNAUT])
        .battlefield(P1, &[SPHERE_OF_SAFETY])
        .build();
    assert!(sphere_attack(&s, &[], Payment::default()).is_ok());
}
