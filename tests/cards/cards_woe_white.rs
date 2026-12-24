//! Behaviour tests for the white Wilds of Eldraine (WOE) cards, each
//! checked against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Cursed Courtier: "Lifelink. When this creature enters, create a Cursed
/// Role token attached to it."
#[test]
fn cursed_courtier_enters_with_a_cursed_role_on_itself() {
    let s = Scenario::new()
        .mana(P0, ManaType::White, 3)
        .hand(P0, &[CURSED_COURTIER])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CURSED_COURTIER,
        vec![],
        Payment::from_pool(),
    ));
    let courtier = s.find_on_battlefield(P0, &CURSED_COURTIER).unwrap();

    let s = resolve_top(&s);

    let card = s.characteristics(courtier).unwrap();
    assert_eq!((card.power, card.toughness), (Some(1), Some(1)));
    assert!(s.has_keyword(courtier, Keyword::Lifelink));
    let role = s.find_on_battlefield_named(P0, "Cursed").unwrap();
    assert_eq!(s.object(role).unwrap().attached_to, Some(courtier));
}

/// Spellbook Vendor: "At the beginning of combat on your turn, you may pay
/// {1}. When you do, create a Sorcerer Role token attached to target
/// creature you control." The Sorcerer gives +1/+1 and "Whenever this
/// creature attacks, scry 1."
#[test]
fn spellbook_vendor_pays_one_for_a_sorcerer_role_on_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[SPELLBOOK_VENDOR, GRIZZLY_BEARS, PLAINS])
        .library(P0, &[ISLAND, ISLAND])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let plains = s.find_on_battlefield(P0, &PLAINS).unwrap();
    let s = advance_until(&s, |s| {
        s.turn.step == Step::BeginningOfCombat && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    let s = pay(&s, P0, Some(Payment::tap(&[plains])));
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);

    let s = resolve_top(&s);

    let card = s.characteristics(bears).unwrap();
    assert_eq!((card.power, card.toughness), (Some(3), Some(3)));
    let role = s.find_on_battlefield_named(P0, "Sorcerer").unwrap();
    assert_eq!(s.object(role).unwrap().attached_to, Some(bears));
    // Its granted attack trigger: scry 1.
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bears], P1);
    let s = resolve_top(&s);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ));
}

/// Return Triumphant: "Return target creature card with mana value 3 or
/// less from your graveyard to the battlefield. Create a Young Hero Role
/// token attached to it." ("It" is the returned permanent, 400.7j.)
#[test]
fn return_triumphant_returns_a_creature_with_a_young_hero_role() {
    let s = Scenario::new()
        .mana(P0, ManaType::White, 2)
        .graveyard(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[RETURN_TRIUMPHANT])
        .build();
    let card = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();

    let s = resolve_top(&cast(
        &s,
        P0,
        &RETURN_TRIUMPHANT,
        vec![Target::Object(card)],
        Payment::from_pool(),
    ));

    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let role = s.find_on_battlefield_named(P0, "Young Hero").unwrap();
    assert_eq!(s.object(role).unwrap().attached_to, Some(bears));
}

/// Spellbook Vendor: declining to pay creates nothing.
#[test]
fn spellbook_vendor_declined_creates_no_role() {
    let s = Scenario::new()
        .battlefield(P0, &[SPELLBOOK_VENDOR, PLAINS])
        .build();
    let s = advance_until(&s, |s| {
        s.turn.step == Step::BeginningOfCombat && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    let s = pay(&s, P0, None);
    assert!(s.find_on_battlefield_named(P0, "Sorcerer").is_none());
    assert!(s.stack.is_empty());
}

/// A target choice for a trigger put on the stack: answered when the engine
/// asks for it.
fn targets_if_asked(s: &GameState, player: PlayerId, targets: Vec<Target>) -> GameState {
    if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(s, player, targets)
    } else {
        s.clone()
    }
}

fn permanents_named(s: &GameState, player: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == player && o.card.name == name)
        .map(|o| o.id)
        .collect()
}

/// Bargain (702.166): sacrificing `permanent` as an optional additional cost.
fn bargain_with(permanent: ObjectId) -> Payment {
    Payment {
        additional: vec![
            AdditionalCost::OptionalCost,
            AdditionalCost::Sacrifice(permanent),
        ],
        ..Payment::from_pool()
    }
}

/// Archon of the Wild Rose: "Other creatures you control that are enchanted
/// by Auras you control have base power and toughness 4/4 and have flying."
#[test]
fn archon_of_the_wild_rose_makes_enchanted_creatures_4_4_fliers() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[ARCHON_OF_THE_WILD_ROSE, GRIZZLY_BEARS, LLANOWAR_ELVES],
        )
        .battlefield(P1, &[GRIZZLY_BEARS])
        .attached(P0, &PACIFISM, P0, &GRIZZLY_BEARS)
        .attached(P1, &PACIFISM, P0, &LLANOWAR_ELVES)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(4), Some(4)));
    assert!(s.has_keyword(bears, Keyword::Flying));
    // An Aura an opponent controls doesn't count.
    assert_eq!((s.power(elves), s.toughness(elves)), (Some(1), Some(1)));
    assert!(!s.has_keyword(elves, Keyword::Flying));
    // Only creatures you control.
    assert_eq!(s.power(theirs), Some(2));
}

/// Archon's Glory: "Target creature gets +2/+2 until end of turn. If this
/// spell was bargained, that creature also gains flying and lifelink until
/// end of turn."
#[test]
fn archons_glory_pumps_and_bargained_grants_flying_and_lifelink() {
    let s = Scenario::new()
        .mana(P0, ManaType::White, 1)
        .battlefield(P0, &[GRIZZLY_BEARS, FOUNTAINPORT_BELL])
        .hand(P0, &[ARCHONS_GLORY])
        .library(P0, &[ISLAND])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let bell = s.find_on_battlefield(P0, &FOUNTAINPORT_BELL).unwrap();
    let plain = resolve_top(&cast(
        &s,
        P0,
        &ARCHONS_GLORY,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(plain.power(bears), Some(4));
    assert!(!plain.has_keyword(bears, Keyword::Flying));
    assert!(!plain.has_keyword(bears, Keyword::Lifelink));

    let bargained = resolve_top(&cast(
        &s,
        P0,
        &ARCHONS_GLORY,
        vec![Target::Object(bears)],
        bargain_with(bell),
    ));
    assert_eq!(bargained.power(bears), Some(4));
    assert!(bargained.has_keyword(bears, Keyword::Flying));
    assert!(bargained.has_keyword(bears, Keyword::Lifelink));
    assert!(
        bargained
            .find_on_battlefield(P0, &FOUNTAINPORT_BELL)
            .is_none()
    );
}

/// Armory Mice: "Celebration — This creature gets +0/+2 as long as two or
/// more nonland permanents entered the battlefield under your control this
/// turn." A land entering doesn't count.
#[test]
fn armory_mice_gets_toughness_after_two_nonland_permanents_enter() {
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 4)
        .battlefield(P0, &[ARMORY_MICE])
        .hand(P0, &[GRIZZLY_BEARS, GRIZZLY_BEARS, FOREST])
        .build();
    let mice = s.find_on_battlefield(P0, &ARMORY_MICE).unwrap();
    assert_eq!(s.toughness(mice), Some(1));
    let s = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert_eq!(s.toughness(mice), Some(1), "one permanent isn't enough");
    let s = play_land(&s, P0, &FOREST);
    assert_eq!(s.toughness(mice), Some(1), "a land doesn't count");
    let s = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert_eq!(s.toughness(mice), Some(3));
    assert_eq!(s.power(mice), Some(3));
}

/// Besotted Knight // Betroth the Beast: "Create a Royal Role token attached
/// to target creature you control." The Knight is a 3/3 with no text and can
/// be cast later from exile.
#[test]
fn betroth_the_beast_gives_a_royal_role_then_the_knight_is_cast_from_exile() {
    let s = Scenario::new()
        .mana(P0, ManaType::White, 5)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[BESOTTED_KNIGHT_BETROTH_THE_BEAST])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let card = s
        .find_in_hand(P0, &BESOTTED_KNIGHT_BETROTH_THE_BEAST)
        .unwrap();
    // Only a creature you control.
    assert!(
        cast_adventure(
            &s,
            P0,
            card,
            vec![Target::Object(theirs)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(
        &cast_adventure(
            &s,
            P0,
            card,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let role = s.find_on_battlefield_named(P0, "Royal").unwrap();
    assert_eq!(s.object(role).unwrap().attached_to, Some(bears));
    assert_eq!(s.power(bears), Some(3));

    let knight = exiled(&s, &BESOTTED_KNIGHT_BETROTH_THE_BEAST);
    let s = resolve_top(&cast_from(&s, P0, knight, vec![], Payment::from_pool()).unwrap());
    let knight = s
        .find_on_battlefield(P0, &BESOTTED_KNIGHT_BETROTH_THE_BEAST)
        .unwrap();
    assert_eq!(s.power(knight), Some(3));
}

/// Break the Spell: "Destroy target enchantment. If a permanent you
/// controlled or a token was destroyed this way, draw a card."
#[test]
fn break_the_spell_draws_for_your_permanent_but_not_an_opponents() {
    let draws = |owner: PlayerId| {
        let s = Scenario::new()
            .mana(P0, ManaType::White, 1)
            .hand(P0, &[BREAK_THE_SPELL])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .attached(owner, &PACIFISM, P1, &GRIZZLY_BEARS)
            .library(P0, &[ISLAND])
            .build();
        let aura = s.find_on_battlefield(owner, &PACIFISM).unwrap();
        let hand = s.player(P0).hand.len();
        let s = resolve_top(&cast(
            &s,
            P0,
            &BREAK_THE_SPELL,
            vec![Target::Object(aura)],
            Payment::from_pool(),
        ));
        assert!(s.find_on_battlefield(owner, &PACIFISM).is_none());
        s.player(P0).hand.len() + 1 - hand
    };
    assert_eq!(draws(P0), 1, "your own permanent");
    assert_eq!(draws(P1), 0, "an opponent's nontoken permanent");
}

/// Break the Spell destroying a token (an opponent's Royal Role) draws too.
#[test]
fn break_the_spell_draws_when_a_token_is_destroyed() {
    let s = Scenario::new()
        .active_player(P1)
        .mana(P0, ManaType::White, 1)
        .mana(P1, ManaType::White, 1)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[BREAK_THE_SPELL])
        .hand(P1, &[BESOTTED_KNIGHT_BETROTH_THE_BEAST])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let card = s
        .find_in_hand(P1, &BESOTTED_KNIGHT_BETROTH_THE_BEAST)
        .unwrap();
    let s = resolve_top(
        &cast_adventure(
            &s,
            P1,
            card,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let role = s.find_on_battlefield_named(P1, "Royal").unwrap();
    let s = act(&s, GameAction::pass(P1));
    let hand = s.player(P0).hand.len();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BREAK_THE_SPELL,
        vec![Target::Object(role)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield_named(P1, "Royal").is_none());
    assert_eq!(s.player(P0).hand.len(), hand, "cast one card, drew one");
}

/// Charmed Clothier: "When this creature enters, create a Royal Role token
/// attached to another target creature you control."
#[test]
fn charmed_clothier_gives_another_creature_a_royal_role() {
    let s = Scenario::new()
        .mana(P0, ManaType::White, 5)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[CHARMED_CLOTHIER])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CHARMED_CLOTHIER,
        vec![],
        Payment::from_pool(),
    ));
    let clothier = s.find_on_battlefield(P0, &CHARMED_CLOTHIER).unwrap();
    // It can't target itself.
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(clothier)],
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = resolve_top(&targets_if_asked(&s, P0, vec![Target::Object(bears)]));
    let role = s.find_on_battlefield_named(P0, "Royal").unwrap();
    assert_eq!(s.object(role).unwrap().attached_to, Some(bears));
    assert_eq!(s.power(bears), Some(3));
}

/// Cheeky House-Mouse // Squeak By: "Target creature you control gets +1/+1
/// until end of turn. It can't be blocked by creatures with power 3 or
/// greater this turn."
#[test]
fn squeak_by_pumps_and_keeps_big_creatures_from_blocking() {
    let s = Scenario::new()
        .mana(P0, ManaType::White, 1)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS])
        .hand(P0, &[CHEEKY_HOUSE_MOUSE_SQUEAK_BY])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let small = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let card = s.find_in_hand(P0, &CHEEKY_HOUSE_MOUSE_SQUEAK_BY).unwrap();
    let s = resolve_top(
        &cast_adventure(
            &s,
            P0,
            card,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.power(bears), Some(3));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bears], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let try_block = |blocker| {
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker,
                    attacker: bears,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(try_block(giant).is_err(), "power 3 can't block it");
    assert!(try_block(small).is_ok(), "power 2 can");
}

/// Cooped Up: "Enchanted creature can't attack or block. {2}{W}: Exile
/// enchanted creature."
#[test]
fn cooped_up_stops_combat_and_can_exile_the_creature() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .mana(P0, ManaType::White, 3)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &COOPED_UP, P0, &GRIZZLY_BEARS)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let aura = s.find_on_battlefield(P0, &COOPED_UP).unwrap();
    assert!(
        apply(
            &s,
            GameAction::declare_attackers(
                P0,
                vec![AttackDeclaration {
                    attacker: bears,
                    target: AttackTarget::Player(P1),
                }]
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = Scenario::new()
        .mana(P0, ManaType::White, 3)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &COOPED_UP, P0, &GRIZZLY_BEARS)
        .build();
    let aura = s.find_on_battlefield(P0, &COOPED_UP).unwrap_or(aura);
    let index = ability_index(&s, aura, "Exile enchanted creature");
    let s = resolve_top(&activate(&s, P0, aura, index, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert_eq!(s.exile.len(), 1);
}

/// Discerning Financier: "At the beginning of your upkeep, if an opponent
/// controls more lands than you, create a Treasure token."
#[test]
fn discerning_financier_makes_a_treasure_only_when_behind_on_lands() {
    let upkeep = |p1_lands: usize| {
        let p1 = vec![PLAINS; p1_lands];
        let s = Scenario::new()
            .active_player(P1)
            .step(Step::End)
            .battlefield(P0, &[DISCERNING_FINANCIER, PLAINS])
            .battlefield(P1, &p1)
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build();
        let s = advance_until(&s, |s| {
            s.turn.active_player == P0 && s.turn.step == Step::Upkeep
        });
        let mut s = s;
        while !s.stack.is_empty() {
            s = resolve_top(&s);
        }
        s.find_on_battlefield(P0, &cards::token_ids::TREASURE)
            .is_some()
    };
    assert!(upkeep(2), "an opponent controls more lands");
    assert!(!upkeep(1), "equal lands");
}

/// Discerning Financier: "{2}{W}: Choose another player. That player gains
/// control of target Treasure you control. You draw a card."
#[test]
fn discerning_financier_gives_away_a_treasure_and_draws() {
    let s = Scenario::new()
        .mana(P0, ManaType::White, 3)
        .battlefield(P0, &[DISCERNING_FINANCIER])
        .permanent(P0, cards::token(&cards::token_ids::TREASURE).unwrap())
        .library(P0, &[ISLAND])
        .build();
    let financier = s.find_on_battlefield(P0, &DISCERNING_FINANCIER).unwrap();
    let treasure = s
        .find_on_battlefield(P0, &cards::token_ids::TREASURE)
        .unwrap();
    let index = ability_index(&s, financier, "Choose another player");
    let hand = s.player(P0).hand.len();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            financier,
            index,
            vec![Target::Object(treasure)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.object(treasure).unwrap().controller, P1);
    assert_eq!(s.player(P0).hand.len(), hand + 1);
}

/// Dutiful Griffin: "{2}{W}, Sacrifice two enchantments: Return this card
/// from your graveyard to your hand."
#[test]
fn dutiful_griffin_returns_from_the_graveyard_for_two_enchantments() {
    let s = Scenario::new()
        .mana(P0, ManaType::White, 3)
        .graveyard(P0, &[DUTIFUL_GRIFFIN])
        .library(P0, &[ISLAND, ISLAND])
        .battlefield(P0, &[GRIZZLY_BEARS, HOPEFUL_VIGIL, COOPED_UP])
        .build();
    let griffin = s.find_in_graveyard(P0, &DUTIFUL_GRIFFIN).unwrap();
    let vigil = s.find_on_battlefield(P0, &HOPEFUL_VIGIL).unwrap();
    let casket = s.find_on_battlefield(P0, &COOPED_UP).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let index = ability_index(&s, griffin, "Return this card");
    let pay = |sac: Vec<ObjectId>| Payment {
        additional: sac.into_iter().map(AdditionalCost::Sacrifice).collect(),
        ..Payment::from_pool()
    };
    assert!(activate(&s, P0, griffin, index, vec![], pay(vec![vigil])).is_err());
    assert!(activate(&s, P0, griffin, index, vec![], pay(vec![vigil, bears])).is_err());
    let s = activate(&s, P0, griffin, index, vec![], pay(vec![vigil, casket])).unwrap();
    // Hopeful Vigil's scry trigger is above the ability on the stack.
    let s = keep_all(&resolve_top(&s));
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &DUTIFUL_GRIFFIN).is_some());
    assert!(s.find_on_battlefield(P0, &HOPEFUL_VIGIL).is_none());
}

/// Eerie Interference: "Prevent all damage that would be dealt to you and
/// creatures you control this turn by creatures." Damage to you is
/// prevented.
#[test]
fn eerie_interference_prevents_creature_damage_to_you() {
    let life_after = |cast_it: bool| {
        let s = Scenario::new()
            .active_player(P1)
            .step(Step::DeclareAttackers)
            .mana(P0, ManaType::White, 3)
            .hand(P0, &[EERIE_INTERFERENCE])
            .battlefield(P1, &[HILL_GIANT])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build();
        let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
        let mut s = attack(&s, P1, &[giant], P0);
        s = act(&s, GameAction::pass(P1));
        if cast_it {
            s = resolve_top(&cast(
                &s,
                P0,
                &EERIE_INTERFERENCE,
                vec![],
                Payment::from_pool(),
            ));
        }
        let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
        s.player(P0).life
    };
    assert_eq!(life_after(false), 17);
    assert_eq!(life_after(true), 20);
}

/// Eerie Interference: damage dealt by creatures to your creatures is
/// prevented, damage to their creatures isn't.
#[test]
fn eerie_interference_prevents_creature_damage_to_your_creatures_only() {
    let s = Scenario::new()
        .mana(P0, ManaType::White, 3)
        .hand(P0, &[EERIE_INTERFERENCE])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &EERIE_INTERFERENCE,
        vec![],
        Payment::from_pool(),
    ));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bears], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P1, giant, bears);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(s.object(bears).unwrap().damage, 0, "prevented");
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    assert_eq!(s.object(giant).unwrap().damage, 2, "not prevented");
}

/// Expel the Interlopers: "Choose a number between 0 and 10. Destroy all
/// creatures with power greater than or equal to the chosen number."
#[test]
fn expel_the_interlopers_destroys_creatures_at_or_above_the_number() {
    let s = Scenario::new()
        .mana(P0, ManaType::White, 5)
        .battlefield(P0, &[SERRA_ANGEL, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[EXPEL_THE_INTERLOPERS])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &EXPEL_THE_INTERLOPERS,
        vec![],
        Payment::from_pool(),
    ));
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Number {
                min: 0,
                max: Some(10),
                ..
            },
            ..
        })
    ));
    let s = option(&s, P0, 3);
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_none());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// Expel the Interlopers: choosing 0 destroys every creature.
#[test]
fn expel_the_interlopers_with_zero_destroys_everything() {
    let s = Scenario::new()
        .mana(P0, ManaType::White, 5)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[EXPEL_THE_INTERLOPERS])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &EXPEL_THE_INTERLOPERS,
        vec![],
        Payment::from_pool(),
    ));
    let s = option(&s, P0, 0);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
}

/// Frostbridge Guard: "{2}{W}, {T}: Tap target creature."
#[test]
fn frostbridge_guard_taps_a_creature() {
    let s = Scenario::new()
        .mana(P0, ManaType::White, 3)
        .battlefield(P0, &[FROSTBRIDGE_GUARD])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let guard = s.find_on_battlefield(P0, &FROSTBRIDGE_GUARD).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let index = ability_index(&s, guard, "Tap target creature");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            guard,
            index,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.object(bears).unwrap().tapped);
    assert!(s.object(guard).unwrap().tapped);
}

/// Gallant Pie-Wielder: "First strike. Celebration — This creature has
/// double strike as long as two or more nonland permanents entered the
/// battlefield under your control this turn."
#[test]
fn gallant_pie_wielder_gets_double_strike_when_celebrating() {
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 4)
        .battlefield(P0, &[GALLANT_PIE_WIELDER])
        .hand(P0, &[GRIZZLY_BEARS, GRIZZLY_BEARS])
        .build();
    let pie = s.find_on_battlefield(P0, &GALLANT_PIE_WIELDER).unwrap();
    assert!(s.has_keyword(pie, Keyword::FirstStrike));
    assert!(!s.has_keyword(pie, Keyword::DoubleStrike));
    let s = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert!(!s.has_keyword(pie, Keyword::DoubleStrike));
    let s = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert!(s.has_keyword(pie, Keyword::DoubleStrike));
}

/// Glass Casket: "When this artifact enters, exile target creature an
/// opponent controls with mana value 3 or less until this artifact leaves
/// the battlefield."
#[test]
fn glass_casket_exiles_a_cheap_creature_until_it_leaves() {
    let s = Scenario::new()
        .mana(P0, ManaType::White, 4)
        .battlefield(P1, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .hand(P0, &[GLASS_CASKET, DISENCHANT])
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(&s, P0, &GLASS_CASKET, vec![], Payment::from_pool()));
    // Mana value 5 isn't a legal target.
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(angel)],
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = resolve_top(&targets_if_asked(&s, P0, vec![Target::Object(bears)]));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(s.exile.len(), 1);
    // It returns when the Casket leaves the battlefield.
    let casket = s.find_on_battlefield(P0, &GLASS_CASKET).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DISENCHANT,
        vec![Target::Object(casket)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

/// Hopeful Vigil: "When this enchantment enters, create a 2/2 white Knight
/// creature token with vigilance. When this enchantment is put into a
/// graveyard from the battlefield, scry 2. {2}{W}: Sacrifice this
/// enchantment."
#[test]
fn hopeful_vigil_makes_a_knight_and_scries_when_sacrificed() {
    let s = Scenario::new()
        .mana(P0, ManaType::White, 5)
        .hand(P0, &[HOPEFUL_VIGIL])
        .library(P0, &[ISLAND, ISLAND, ISLAND])
        .build();
    let s = resolve_top(&cast(&s, P0, &HOPEFUL_VIGIL, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    let knight = s.find_on_battlefield_named(P0, "Knight Token").unwrap();
    assert_eq!(s.power(knight), Some(2));
    assert!(s.has_keyword(knight, Keyword::Vigilance));
    let vigil = s.find_on_battlefield(P0, &HOPEFUL_VIGIL).unwrap();
    let index = ability_index(&s, vigil, "Sacrifice this enchantment");
    let s = resolve_top(&activate(&s, P0, vigil, index, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P0, &HOPEFUL_VIGIL).is_none());
    let s = resolve_top(&s);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ));
}

/// Kellan's Lightblades: "deals 3 damage to target attacking or blocking
/// creature. If this spell was bargained, destroy that creature instead."
#[test]
fn kellans_lightblades_damages_or_destroys_an_attacker_or_blocker() {
    let setup = || {
        Scenario::new()
            .active_player(P1)
            .step(Step::DeclareAttackers)
            .mana(P0, ManaType::White, 2)
            .battlefield(P0, &[FOUNTAINPORT_BELL])
            .battlefield(P1, &[SERRA_ANGEL, GRIZZLY_BEARS])
            .hand(P0, &[KELLANS_LIGHTBLADES])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build()
    };
    let s = setup();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let bell = s.find_on_battlefield(P0, &FOUNTAINPORT_BELL).unwrap();
    let s = attack(&s, P1, &[angel], P0);
    let s = act(&s, GameAction::pass(P1));
    // Not attacking or blocking: not a legal target.
    assert!(
        try_cast(
            &s,
            P0,
            &KELLANS_LIGHTBLADES,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let hit = resolve_top(&cast(
        &s,
        P0,
        &KELLANS_LIGHTBLADES,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert_eq!(hit.object(angel).unwrap().damage, 3);
    let destroyed = resolve_top(&cast(
        &s,
        P0,
        &KELLANS_LIGHTBLADES,
        vec![Target::Object(angel)],
        bargain_with(bell),
    ));
    assert!(destroyed.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
}

/// Knight of Doves: "Whenever an enchantment you control is put into a
/// graveyard from the battlefield, create a 1/1 white Bird creature token
/// with flying." Only your enchantments.
#[test]
fn knight_of_doves_makes_a_bird_when_your_enchantment_goes_to_the_graveyard() {
    let s = Scenario::new()
        .mana(P0, ManaType::White, 6)
        .battlefield(P0, &[KNIGHT_OF_DOVES, GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .attached(P0, &PACIFISM, P0, &GRIZZLY_BEARS)
        .attached(P1, &PACIFISM, P1, &GRIZZLY_BEARS)
        .hand(P0, &[DISENCHANT, DISENCHANT])
        .build();
    let mine = s.find_on_battlefield(P0, &PACIFISM).unwrap();
    let theirs = s.find_on_battlefield(P1, &PACIFISM).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DISENCHANT,
        vec![Target::Object(theirs)],
        Payment::from_pool(),
    ));
    assert!(s.stack.is_empty(), "an opponent's enchantment: no trigger");
    let s = resolve_top(&cast(
        &s,
        P0,
        &DISENCHANT,
        vec![Target::Object(mine)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let bird = s.find_on_battlefield_named(P0, "Bird Token").unwrap();
    assert!(s.has_keyword(bird, Keyword::Flying));
}

/// Moment of Valor: "Choose one — Untap target creature. It gets +1/+0 and
/// gains indestructible until end of turn. / Destroy target creature with
/// power 4 or greater."
#[test]
fn moment_of_valor_untaps_and_protects_or_destroys_a_big_creature() {
    let s = Scenario::new()
        .mana(P0, ManaType::White, 3)
        .battlefield_tapped(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SERRA_ANGEL, GRIZZLY_BEARS])
        .hand(P0, &[MOMENT_OF_VALOR])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let first = resolve_top(&cast_mode(
        &s,
        P0,
        &MOMENT_OF_VALOR,
        vec![Target::Object(bears)],
        Payment::from_pool(),
        Some(0),
    ));
    assert!(!first.object(bears).unwrap().tapped);
    assert_eq!(first.power(bears), Some(3));
    assert!(first.has_keyword(bears, Keyword::Indestructible));

    // Power 4 or greater only.
    assert!(
        try_cast_mode(&s, theirs).is_err(),
        "a 2/2 isn't a legal target"
    );
    let second = resolve_top(&cast_mode(
        &s,
        P0,
        &MOMENT_OF_VALOR,
        vec![Target::Object(angel)],
        Payment::from_pool(),
        Some(1),
    ));
    assert!(second.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
}

fn try_cast_mode(s: &GameState, target: ObjectId) -> Result<GameState, InvalidAction> {
    apply(
        s,
        GameAction::cast(P0, s.find_in_hand(P0, &MOMENT_OF_VALOR).unwrap())
            .targets(vec![Target::Object(target)])
            .payment(Payment::from_pool())
            .mode(Some(1))
            .build(),
        &ApplyFlags::NONE,
    )
}

/// Moonshaker Cavalry: "When this creature enters, creatures you control
/// gain flying and get +X/+X until end of turn, where X is the number of
/// creatures you control."
#[test]
fn moonshaker_cavalry_pumps_the_team_by_the_creature_count() {
    let s = Scenario::new()
        .mana(P0, ManaType::White, 8)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[MOONSHAKER_CAVALRY])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MOONSHAKER_CAVALRY,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let cavalry = s.find_on_battlefield(P0, &MOONSHAKER_CAVALRY).unwrap();
    assert_eq!(s.power(bears), Some(4));
    assert!(s.has_keyword(bears, Keyword::Flying));
    assert_eq!(s.power(cavalry), Some(8));
    assert_eq!(s.power(theirs), Some(2));
    assert!(!s.has_keyword(theirs, Keyword::Flying));
}

/// Plunge into Winter: "Tap up to one target creature. Scry 1, then draw a
/// card."
#[test]
fn plunge_into_winter_taps_scries_and_draws() {
    let s = Scenario::new()
        .mana(P0, ManaType::White, 2)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[PLUNGE_INTO_WINTER])
        .library(P0, &[ISLAND, PLAINS])
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let hand = s.player(P0).hand.len();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PLUNGE_INTO_WINTER,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.object(bears).unwrap().tapped);
    let s = keep_all(&s);
    assert_eq!(s.player(P0).hand.len(), hand);
    assert!(s.find_in_hand(P0, &ISLAND).is_some());

    // With no target it still scries and draws.
    let s = Scenario::new()
        .mana(P0, ManaType::White, 2)
        .hand(P0, &[PLUNGE_INTO_WINTER])
        .library(P0, &[ISLAND, PLAINS])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PLUNGE_INTO_WINTER,
        vec![],
        Payment::from_pool(),
    ));
    let s = keep_all(&s);
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
}

/// The Princess Takes Flight: "I — Exile up to one target creature. II —
/// Target creature you control gets +2/+2 and gains flying until end of
/// turn. III — Return the exiled card to the battlefield under its owner's
/// control."
#[test]
fn the_princess_takes_flight_exiles_pumps_and_returns_the_creature() {
    let s = Scenario::new()
        .mana(P0, ManaType::White, 3)
        .battlefield(P0, &[LLANOWAR_ELVES])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[THE_PRINCESS_TAKES_FLIGHT])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &THE_PRINCESS_TAKES_FLIGHT,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&targets_if_asked(&s, P0, vec![Target::Object(bears)]));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());

    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain
    });
    let s = resolve_top(&targets_if_asked(&s, P0, vec![Target::Object(elves)]));
    assert_eq!((s.power(elves), s.toughness(elves)), (Some(3), Some(3)));
    assert!(s.has_keyword(elves, Keyword::Flying));

    let s = advance_until(&s, |s| {
        s.turn.number == 5 && s.turn.step == Step::PrecombatMain
    });
    let s = resolve_top(&s);
    assert!(
        s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some(),
        "back under its owner's control"
    );
    assert!(
        s.find_on_battlefield(P0, &THE_PRINCESS_TAKES_FLIGHT)
            .is_none()
    );
}

/// The Princess Takes Flight: chapter I targets "up to one" creature, so it
/// can be chosen with none.
#[test]
fn the_princess_takes_flight_chapter_one_may_exile_nothing() {
    let s = Scenario::new()
        .mana(P0, ManaType::White, 3)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[THE_PRINCESS_TAKES_FLIGHT])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &THE_PRINCESS_TAKES_FLIGHT,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&targets_if_asked(&s, P0, vec![]));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

/// Protective Parents: "When this creature dies, create a Young Hero Role
/// token attached to up to one target creature you control."
#[test]
fn protective_parents_gives_a_young_hero_role_when_it_dies() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 1)
        .battlefield(P0, &[PROTECTIVE_PARENTS, GRIZZLY_BEARS])
        .hand(P0, &[LIGHTNING_BOLT])
        .build();
    let parents = s.find_on_battlefield(P0, &PROTECTIVE_PARENTS).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(parents)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&targets_if_asked(&s, P0, vec![Target::Object(bears)]));
    let role = s.find_on_battlefield_named(P0, "Young Hero").unwrap();
    assert_eq!(s.object(role).unwrap().attached_to, Some(bears));
}

/// Protective Parents with no other creature to target creates no Role.
#[test]
fn protective_parents_alone_creates_no_role() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 1)
        .battlefield(P0, &[PROTECTIVE_PARENTS])
        .hand(P0, &[LIGHTNING_BOLT])
        .build();
    let parents = s.find_on_battlefield(P0, &PROTECTIVE_PARENTS).unwrap();
    let mut s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(parents)],
        Payment::from_pool(),
    ));
    while !s.stack.is_empty() {
        s = resolve_top(&targets_if_asked(&s, P0, vec![]));
    }
    assert!(s.find_on_battlefield_named(P0, "Young Hero").is_none());
}

/// Regal Bunnicorn: "Regal Bunnicorn's power and toughness are each equal
/// to the number of nonland permanents you control."
#[test]
fn regal_bunnicorn_counts_your_nonland_permanents() {
    let s = Scenario::new()
        .battlefield(P0, &[REGAL_BUNNICORN, GRIZZLY_BEARS, PLAINS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let bunnicorn = s.find_on_battlefield(P0, &REGAL_BUNNICORN).unwrap();
    assert_eq!(
        (s.power(bunnicorn), s.toughness(bunnicorn)),
        (Some(2), Some(2))
    );
}

/// Rimefur Reindeer: "Whenever an enchantment you control enters, tap
/// target creature an opponent controls."
#[test]
fn rimefur_reindeer_taps_a_creature_when_an_enchantment_enters() {
    let s = Scenario::new()
        .mana(P0, ManaType::White, 2)
        .battlefield(P0, &[RIMEFUR_REINDEER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[A_TALE_FOR_THE_AGES])
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &A_TALE_FOR_THE_AGES,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&targets_if_asked(&s, P0, vec![Target::Object(bears)]));
    assert!(s.object(bears).unwrap().tapped);
}

/// Rimefur Reindeer doesn't trigger for an enchantment an opponent controls.
#[test]
fn rimefur_reindeer_ignores_an_opponents_enchantment() {
    let s = Scenario::new()
        .active_player(P1)
        .mana(P1, ManaType::White, 2)
        .battlefield(P0, &[RIMEFUR_REINDEER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P1, &[A_TALE_FOR_THE_AGES])
        .build();
    let s = resolve_top(&cast(
        &s,
        P1,
        &A_TALE_FOR_THE_AGES,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.stack.is_empty());
}

/// Savior of the Sleeping: "Whenever an enchantment you control is put into
/// a graveyard from the battlefield, put a +1/+1 counter on this creature."
#[test]
fn savior_of_the_sleeping_grows_when_your_enchantment_goes_to_the_graveyard() {
    let s = Scenario::new()
        .mana(P0, ManaType::White, 2)
        .battlefield(P0, &[SAVIOR_OF_THE_SLEEPING, GRIZZLY_BEARS])
        .attached(P0, &PACIFISM, P0, &GRIZZLY_BEARS)
        .hand(P0, &[DISENCHANT])
        .build();
    let savior = s.find_on_battlefield(P0, &SAVIOR_OF_THE_SLEEPING).unwrap();
    let aura = s.find_on_battlefield(P0, &PACIFISM).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DISENCHANT,
        vec![Target::Object(aura)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(s.power(savior), Some(3));
}

/// Slumbering Keepguard: "Whenever an enchantment you control enters, scry 1.
/// {2}{W}: This creature gets +1/+1 until end of turn for each enchantment
/// you control."
#[test]
fn slumbering_keepguard_scries_and_pumps_per_enchantment() {
    let s = Scenario::new()
        .mana(P0, ManaType::White, 5)
        .battlefield(P0, &[SLUMBERING_KEEPGUARD, GRIZZLY_BEARS])
        .attached(P0, &PACIFISM, P1, &GRIZZLY_BEARS)
        .hand(P0, &[A_TALE_FOR_THE_AGES])
        .library(P0, &[ISLAND, ISLAND])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let keepguard = s.find_on_battlefield(P0, &SLUMBERING_KEEPGUARD).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &A_TALE_FOR_THE_AGES,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ));
    let s = keep_all(&s);
    let index = ability_index(&s, keepguard, "for each enchantment");
    let s = resolve_top(&activate(&s, P0, keepguard, index, vec![], Payment::from_pool()).unwrap());
    // Two enchantments: the Pacifism and A Tale for the Ages.
    assert_eq!(s.power(keepguard), Some(3));
    assert_eq!(s.toughness(keepguard), Some(3));
}

/// Solitary Sanctuary: "When this enchantment enters, tap target creature an
/// opponent controls and put a stun counter on it. Whenever you tap an
/// untapped creature an opponent controls, put a +1/+1 counter on target
/// creature you control."
#[test]
fn solitary_sanctuary_stuns_and_grows_a_creature_when_you_tap() {
    let s = Scenario::new()
        .mana(P0, ManaType::White, 3)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[SOLITARY_SANCTUARY])
        .build();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SOLITARY_SANCTUARY,
        vec![],
        Payment::from_pool(),
    ));
    let s = targets_if_asked(&s, P0, vec![Target::Object(giant)]);
    // Its own tap triggers the second ability, put on the stack on top.
    let s = resolve_top(&s);
    let s = targets_if_asked(&s, P0, vec![Target::Object(mine)]);
    let s = resolve_top(&s);
    assert!(s.stack.is_empty());
    let giant_state = s.object(giant).unwrap();
    assert!(giant_state.tapped);
    assert_eq!(giant_state.counter(&CounterKind::Named("stun".into())), 1);
    assert_eq!(s.power(mine), Some(3), "a +1/+1 counter");
}

/// Stockpiling Celebrant: "When this creature enters, you may return
/// another target nonland permanent you control to its owner's hand. If you
/// do, scry 2."
#[test]
fn stockpiling_celebrant_may_bounce_a_permanent_and_scry() {
    let setup = || {
        Scenario::new()
            .mana(P0, ManaType::White, 3)
            .battlefield(P0, &[GRIZZLY_BEARS, PLAINS])
            .hand(P0, &[STOCKPILING_CELEBRANT])
            .library(P0, &[ISLAND, ISLAND, ISLAND])
            .build()
    };
    let s = setup();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let plains = s.find_on_battlefield(P0, &PLAINS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &STOCKPILING_CELEBRANT,
        vec![],
        Payment::from_pool(),
    ));
    // A land isn't a legal target.
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(plains)],
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = resolve_top(&targets_if_asked(&s, P0, vec![Target::Object(bears)]));
    let s = option(&s, P0, 1);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ));

    // Declined: nothing returns and there is no scry.
    let s = setup();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &STOCKPILING_CELEBRANT,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&targets_if_asked(&s, P0, vec![Target::Object(bears)]));
    let s = option(&s, P0, 0);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.pending.is_none());
}

/// A Tale for the Ages: "Enchanted creatures you control get +2/+2."
#[test]
fn a_tale_for_the_ages_pumps_only_your_enchanted_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[A_TALE_FOR_THE_AGES, GRIZZLY_BEARS, LLANOWAR_ELVES])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .attached(P0, &PACIFISM, P0, &GRIZZLY_BEARS)
        .attached(P0, &PACIFISM, P1, &GRIZZLY_BEARS)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert_eq!(s.power(bears), Some(4));
    assert_eq!(s.power(elves), Some(1));
    assert_eq!(s.power(theirs), Some(2));
}

/// Three Blind Mice: "I — Create a 1/1 white Mouse creature token."
#[test]
fn three_blind_mice_chapter_one_creates_a_mouse() {
    let s = Scenario::new()
        .mana(P0, ManaType::White, 3)
        .hand(P0, &[THREE_BLIND_MICE])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &THREE_BLIND_MICE,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let mouse = s.find_on_battlefield_named(P0, "Mouse Token").unwrap();
    assert_eq!((s.power(mouse), s.toughness(mouse)), (Some(1), Some(1)));
}

/// Three Blind Mice: "II, III — Create a token that's a copy of target token
/// you control." Only a token you control is a legal target.
#[test]
fn three_blind_mice_chapters_two_and_three_copy_a_token() {
    let s = Scenario::new()
        .step(Step::Draw)
        .permanent(P0, mouse_token())
        .permanent(P1, mouse_token())
        .battlefield(P0, &[GRIZZLY_BEARS, THREE_BLIND_MICE])
        .unknown_library(P0, 5)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = permanents_named(&s, P1, "Mouse Token")[0];
    let mine = permanents_named(&s, P0, "Mouse Token")[0];
    let s = advance_until(&s, |s| s.turn.step == Step::PrecombatMain);
    // Not a token, and not a token you control.
    for bad in [bears, theirs] {
        assert!(
            apply(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![Target::Object(bad)],
                },
                &ApplyFlags::NONE
            )
            .is_err()
        );
    }
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(mine)]));
    assert_eq!(permanents_named(&s, P0, "Mouse Token").len(), 2);
}

/// Three Blind Mice: "IV — Creatures you control get +1/+1 and gain
/// vigilance until end of turn."
#[test]
fn three_blind_mice_chapter_four_pumps_the_team() {
    let s = Scenario::new()
        .step(Step::Draw)
        .battlefield(P0, &[GRIZZLY_BEARS, THREE_BLIND_MICE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .counters(P0, &THREE_BLIND_MICE, CounterKind::lore(), 2)
        .unknown_library(P0, 5)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = advance_until(&s, |s| s.turn.step == Step::PrecombatMain);
    let s = resolve_top(&s);
    assert_eq!(s.power(bears), Some(3));
    assert!(s.has_keyword(bears, Keyword::Vigilance));
    assert_eq!(s.power(theirs), Some(2));
}

fn mouse_token() -> CardDefinition {
    cards::token(&cards::token_ids::MOUSE).unwrap()
}

/// Tuinvale Guide: "Flying. Celebration — This creature gets +1/+0 and has
/// lifelink as long as two or more nonland permanents entered the
/// battlefield under your control this turn."
#[test]
fn tuinvale_guide_celebrates_with_power_and_lifelink() {
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 4)
        .battlefield(P0, &[TUINVALE_GUIDE])
        .hand(P0, &[GRIZZLY_BEARS, GRIZZLY_BEARS])
        .build();
    let guide = s.find_on_battlefield(P0, &TUINVALE_GUIDE).unwrap();
    assert_eq!(s.power(guide), Some(2));
    assert!(!s.has_keyword(guide, Keyword::Lifelink));
    let s = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    let s = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert_eq!(s.power(guide), Some(3));
    assert!(s.has_keyword(guide, Keyword::Lifelink));
    assert!(s.has_keyword(guide, Keyword::Flying));
}

/// Unassuming Sage: "When this creature enters, you may pay {2}. If you do,
/// create a Sorcerer Role token attached to it."
#[test]
fn unassuming_sage_pays_two_for_a_sorcerer_role() {
    let setup = || {
        Scenario::new()
            .mana(P0, ManaType::White, 4)
            .hand(P0, &[UNASSUMING_SAGE])
            .build()
    };
    let s = resolve_top(&cast(
        &setup(),
        P0,
        &UNASSUMING_SAGE,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let s = pay(&s, P0, Some(Payment::from_pool()));
    let sage = s.find_on_battlefield(P0, &UNASSUMING_SAGE).unwrap();
    let role = s.find_on_battlefield_named(P0, "Sorcerer").unwrap();
    assert_eq!(s.object(role).unwrap().attached_to, Some(sage));
    assert_eq!(s.power(sage), Some(3));

    let s = resolve_top(&cast(
        &setup(),
        P0,
        &UNASSUMING_SAGE,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let s = pay(&s, P0, None);
    assert!(s.find_on_battlefield_named(P0, "Sorcerer").is_none());
}

/// Virtue of Loyalty: "At the beginning of your end step, put a +1/+1
/// counter on each creature you control. Untap those creatures."
#[test]
fn virtue_of_loyalty_adds_counters_and_untaps_at_your_end_step() {
    let s = Scenario::new()
        .step(Step::PostcombatMain)
        .battlefield(P0, &[VIRTUE_OF_LOYALTY_ARDENVALE_FEALTY])
        .battlefield_tapped(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert_eq!(s.power(bears), Some(3));
    assert!(!s.object(bears).unwrap().tapped);
    assert_eq!(s.power(theirs), Some(2));
}

/// Ardenvale Fealty: "Create a 2/2 white Knight creature token with
/// vigilance." Then the enchantment can be cast from exile.
#[test]
fn ardenvale_fealty_creates_a_knight_then_the_virtue_is_cast_from_exile() {
    let s = Scenario::new()
        .mana(P0, ManaType::White, 7)
        .hand(P0, &[VIRTUE_OF_LOYALTY_ARDENVALE_FEALTY])
        .build();
    let card = s
        .find_in_hand(P0, &VIRTUE_OF_LOYALTY_ARDENVALE_FEALTY)
        .unwrap();
    let s = resolve_top(&cast_adventure(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    let knight = s.find_on_battlefield_named(P0, "Knight Token").unwrap();
    assert!(s.has_keyword(knight, Keyword::Vigilance));
    let virtue = exiled(&s, &VIRTUE_OF_LOYALTY_ARDENVALE_FEALTY);
    let s = resolve_top(&cast_from(&s, P0, virtue, vec![], Payment::from_pool()).unwrap());
    assert!(
        s.find_on_battlefield(P0, &VIRTUE_OF_LOYALTY_ARDENVALE_FEALTY)
            .is_some()
    );
}

/// Werefox Bodyguard: "Flash. When this creature enters, exile up to one
/// other target non-Fox creature until this creature leaves the
/// battlefield. {1}{W}, Sacrifice this creature: You gain 2 life."
#[test]
fn werefox_bodyguard_exiles_a_non_fox_until_it_leaves() {
    let s = Scenario::new()
        .mana(P0, ManaType::White, 5)
        .battlefield(P0, &[WEREFOX_BODYGUARD])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[WEREFOX_BODYGUARD])
        .build();
    let fox = s.find_on_battlefield(P0, &WEREFOX_BODYGUARD).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &WEREFOX_BODYGUARD,
        vec![],
        Payment::from_pool(),
    ));
    // The other Fox isn't a legal target.
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(fox)],
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = resolve_top(&targets_if_asked(&s, P0, vec![Target::Object(bears)]));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    // The new Bodyguard sacrifices itself: the creature comes back.
    let new_fox = s
        .find_all_on_battlefield(P0, &WEREFOX_BODYGUARD)
        .into_iter()
        .find(|id| *id != fox)
        .unwrap();
    let index = ability_index(&s, new_fox, "gain 2 life");
    let s = resolve_top(&activate(&s, P0, new_fox, index, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).life, 22);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

/// Heartflame Duelist: "Instant and sorcery spells you control have
/// lifelink."
#[test]
fn heartflame_duelist_gives_your_spells_lifelink() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 1)
        .battlefield(P0, &[HEARTFLAME_DUELIST_HEARTFLAME_SLASH])
        .hand(P0, &[LIGHTNING_BOLT])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 23);
    assert_eq!(s.player(P1).life, 17);
}

/// Heartflame Slash: "deals 3 damage to any target", then the Duelist can be
/// cast from exile.
#[test]
fn heartflame_slash_deals_three_damage_then_the_duelist_is_cast_from_exile() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 3)
        .mana(P0, ManaType::White, 3)
        .hand(P0, &[HEARTFLAME_DUELIST_HEARTFLAME_SLASH])
        .build();
    let card = s
        .find_in_hand(P0, &HEARTFLAME_DUELIST_HEARTFLAME_SLASH)
        .unwrap();
    let s = resolve_top(
        &cast_adventure(&s, P0, card, vec![Target::Player(P1)], Payment::from_pool()).unwrap(),
    );
    assert_eq!(s.player(P1).life, 17);
    let duelist = exiled(&s, &HEARTFLAME_DUELIST_HEARTFLAME_SLASH);
    let s = resolve_top(&cast_from(&s, P0, duelist, vec![], Payment::from_pool()).unwrap());
    let duelist = s
        .find_on_battlefield(P0, &HEARTFLAME_DUELIST_HEARTFLAME_SLASH)
        .unwrap();
    assert_eq!(s.power(duelist), Some(3));
}

/// Pollen-Shield Hare: "Creature tokens you control get +1/+1."
#[test]
fn pollen_shield_hare_pumps_only_your_creature_tokens() {
    let s = Scenario::new()
        .battlefield(P0, &[POLLEN_SHIELD_HARE_HARE_RAISING, GRIZZLY_BEARS])
        .permanent(
            P0,
            cards::token(&cards::token_ids::KNIGHT_2_2_WHITE_VIGILANCE).unwrap(),
        )
        .permanent(
            P1,
            cards::token(&cards::token_ids::KNIGHT_2_2_WHITE_VIGILANCE).unwrap(),
        )
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let mine = permanents_named(&s, P0, "Knight Token")[0];
    let theirs = permanents_named(&s, P1, "Knight Token")[0];
    assert_eq!(s.power(mine), Some(3));
    assert_eq!(s.power(theirs), Some(2));
    assert_eq!(s.power(bears), Some(2));
}

/// Hare Raising: "Target creature you control gains vigilance and gets
/// +X/+X until end of turn, where X is the number of creatures you control."
#[test]
fn hare_raising_pumps_by_the_number_of_creatures_you_control() {
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 1)
        .battlefield(P0, &[GRIZZLY_BEARS, LLANOWAR_ELVES])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[POLLEN_SHIELD_HARE_HARE_RAISING])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let card = s
        .find_in_hand(P0, &POLLEN_SHIELD_HARE_HARE_RAISING)
        .unwrap();
    let s = resolve_top(
        &cast_adventure(
            &s,
            P0,
            card,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.power(bears), Some(4));
    assert!(s.has_keyword(bears, Keyword::Vigilance));
}

/// Shrouded Shepherd: "When this creature enters, target creature you
/// control gets +2/+2 until end of turn."
#[test]
fn shrouded_shepherd_pumps_a_creature_when_it_enters() {
    let s = Scenario::new()
        .mana(P0, ManaType::White, 2)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[SHROUDED_SHEPHERD_CLEAVE_SHADOWS])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHROUDED_SHEPHERD_CLEAVE_SHADOWS,
        vec![],
        Payment::from_pool(),
    ));
    // Only a creature you control.
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(theirs)],
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = resolve_top(&targets_if_asked(&s, P0, vec![Target::Object(bears)]));
    assert_eq!(s.power(bears), Some(4));
}

/// Cleave Shadows: "Creatures your opponents control get -1/-1 until end of
/// turn."
#[test]
fn cleave_shadows_shrinks_only_opponents_creatures() {
    let s = Scenario::new()
        .mana(P0, ManaType::Black, 2)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS, LLANOWAR_ELVES])
        .hand(P0, &[SHROUDED_SHEPHERD_CLEAVE_SHADOWS])
        .build();
    let card = s
        .find_in_hand(P0, &SHROUDED_SHEPHERD_CLEAVE_SHADOWS)
        .unwrap();
    let s = resolve_top(&cast_adventure(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert_eq!(s.power(theirs), Some(1));
    assert!(s.find_on_battlefield(P1, &LLANOWAR_ELVES).is_none());
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(s.power(mine), Some(2));
}

/// Woodland Acolyte: "When this creature enters, draw a card."
#[test]
fn woodland_acolyte_draws_a_card_when_it_enters() {
    let s = Scenario::new()
        .mana(P0, ManaType::White, 3)
        .hand(P0, &[WOODLAND_ACOLYTE_MEND_THE_WILDS])
        .library(P0, &[ISLAND])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &WOODLAND_ACOLYTE_MEND_THE_WILDS,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
}

/// Mend the Wilds: "Put target permanent card from your graveyard on top of
/// your library."
#[test]
fn mend_the_wilds_puts_a_permanent_card_on_top_of_the_library() {
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 1)
        .graveyard(P0, &[GRIZZLY_BEARS, LIGHTNING_BOLT])
        .hand(P0, &[WOODLAND_ACOLYTE_MEND_THE_WILDS])
        .library(P0, &[ISLAND])
        .build();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let card = s
        .find_in_hand(P0, &WOODLAND_ACOLYTE_MEND_THE_WILDS)
        .unwrap();
    // An instant card isn't a permanent card.
    assert!(
        cast_adventure(
            &s,
            P0,
            card,
            vec![Target::Object(bolt)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(
        &cast_adventure(
            &s,
            P0,
            card,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_none());
    let top = s.player(P0).library[0];
    assert_eq!(s.object(top).unwrap().card.name, "Grizzly Bears");
}

/// Food Coma: "When this enchantment enters, exile target creature an
/// opponent controls until this enchantment leaves the battlefield. Create
/// a Food token."
#[test]
fn food_coma_exiles_a_creature_and_makes_a_food() {
    let s = Scenario::new()
        .mana(P0, ManaType::White, 6)
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[FOOD_COMA, DISENCHANT])
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(&s, P0, &FOOD_COMA, vec![], Payment::from_pool()));
    let s = resolve_top(&targets_if_asked(&s, P0, vec![Target::Object(angel)]));
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert!(s.find_on_battlefield_named(P0, "Food Token").is_some());
    let coma = s.find_on_battlefield(P0, &FOOD_COMA).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DISENCHANT,
        vec![Target::Object(coma)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
}

/// Lady of Laughter: "Celebration — At the beginning of your end step, if
/// two or more nonland permanents entered the battlefield under your control
/// this turn, draw a card."
#[test]
fn lady_of_laughter_draws_only_when_celebrating() {
    let end_step = |bears: usize| {
        let hand = vec![GRIZZLY_BEARS; bears];
        let mut s = Scenario::new()
            .mana(P0, ManaType::Green, 4)
            .battlefield(P0, &[LADY_OF_LAUGHTER])
            .hand(P0, &hand)
            .library(P0, &[ISLAND, ISLAND])
            .build();
        for _ in 0..bears {
            s = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
        }
        let hand = s.player(P0).hand.len();
        let s = advance_until(&s, |s| s.turn.step == Step::End);
        let s = if s.stack.is_empty() {
            s
        } else {
            resolve_top(&s)
        };
        s.player(P0).hand.len() as i32 - hand as i32
    };
    assert_eq!(end_step(2), 1);
    assert_eq!(end_step(1), 0);
}

/// Pests of Honor: "Celebration — At the beginning of combat on your turn,
/// if two or more nonland permanents entered the battlefield under your
/// control this turn, put a +1/+1 counter on this creature."
#[test]
fn pests_of_honor_grows_only_when_celebrating() {
    let power_at_combat = |bears: usize| {
        let hand = vec![GRIZZLY_BEARS; bears];
        let mut s = Scenario::new()
            .mana(P0, ManaType::Green, 4)
            .battlefield(P0, &[PESTS_OF_HONOR])
            .hand(P0, &hand)
            .build();
        for _ in 0..bears {
            s = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
        }
        let s = advance_until(&s, |s| s.turn.step == Step::BeginningOfCombat);
        let s = if s.stack.is_empty() {
            s
        } else {
            resolve_top(&s)
        };
        let pests = s.find_on_battlefield(P0, &PESTS_OF_HONOR).unwrap();
        s.power(pests).unwrap()
    };
    assert_eq!(power_at_combat(2), 3);
    assert_eq!(power_at_combat(1), 2);
}
