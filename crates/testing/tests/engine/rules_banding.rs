//! Banding and "bands with other" (rule 702.22): the bands announced as
//! attackers are declared (508.1e), blocks that take a whole band, and who
//! divides the combat damage of what fights a creature with banding.

use crate::common::*;
use mtg_engine::*;

fn body(name: &str, power: i32, toughness: i32) -> CardDefinition {
    CardDefinition::creature(
        OracleId::new(format!("test-{name}")),
        name,
        "{1}",
        &["Soldier"],
        power,
        toughness,
    )
}

fn bander(name: &str, power: i32, toughness: i32) -> CardDefinition {
    body(name, power, toughness).with_ability(Ability::banding())
}

/// "Bands with other legendary creatures", itself legendary.
fn legend_bander(name: &str) -> CardDefinition {
    legend(name).with_ability(bands_with_legends())
}

fn legend(name: &str) -> CardDefinition {
    body(name, 2, 2).with_supertype(Supertype::Legendary)
}

fn bands_with_legends() -> Ability {
    Ability::bands_with_other(ObjectFilter::creature().supertype(Supertype::Legendary))
}

fn instant(name: &str, targets: Vec<TargetSpec>, effect: Effect) -> CardDefinition {
    CardDefinition::instant(OracleId::new(format!("test-{name}")), name, "{0}")
        .spell(targets, effect)
}

fn named(s: &GameState, player: PlayerId, name: &str) -> ObjectId {
    s.find_on_battlefield_named(player, name)
        .unwrap_or_else(|| panic!("no {name}"))
}

/// Casts the instant `name` from `player`'s hand and resolves it.
fn play(s: &GameState, player: PlayerId, name: &str, at: &[ObjectId]) -> GameState {
    let card = s.find_in_hand_named(player, name).unwrap();
    let targets = at.iter().map(|id| Target::Object(*id)).collect();
    resolve_top(&cast_from(s, player, card, targets, Payment::from_pool()).unwrap())
}

/// Player 0's and player 1's permanents, at the declaration of attackers.
fn board(mine: Vec<CardDefinition>, theirs: Vec<CardDefinition>) -> Scenario {
    let mut s = Scenario::new().step(Step::DeclareAttackers);
    for card in mine {
        s = s.permanent(P0, card);
    }
    for card in theirs {
        s = s.permanent(P1, card);
    }
    s
}

/// The reason a declaration was refused, by its message's id.
fn refusal(result: Result<GameState, InvalidAction>) -> String {
    match result {
        Err(InvalidAction::IllegalAttacker { reason, .. }) => reason.key.to_string(),
        Err(other) => panic!("another refusal: {other:?}"),
        Ok(_) => panic!("not refused"),
    }
}

fn assign(
    s: &GameState,
    player: PlayerId,
    to: &[(Target, u32)],
) -> Result<GameState, InvalidAction> {
    let assignment = to
        .iter()
        .map(|(target, amount)| DamageAssignment {
            target: *target,
            amount: *amount,
        })
        .collect();
    apply(
        s,
        GameAction::AssignCombatDamage { player, assignment },
        &ApplyFlags::NONE,
    )
}

/// Advances to the next damage to assign; the creature and who assigns it.
fn next_assignment(s: &GameState) -> (GameState, Option<(ObjectId, PlayerId)>) {
    let s = advance_until(s, |s| {
        s.pending.is_some() || s.turn.step == Step::EndOfCombat
    });
    let who = match s.pending {
        Some(Decision::AssignCombatDamage {
            player, attacker, ..
        }) => Some((attacker, player)),
        None => None,
        ref other => panic!("{other:?}"),
    };
    (s, who)
}

/// Rule 702.22c: a band is one or more creatures with banding and up to one
/// without; each creature is in one band only, and more bands than one may
/// attack.
#[test]
fn rule_702_22c_which_creatures_make_a_band() {
    let s = board(
        vec![
            bander("A", 1, 1),
            bander("B", 1, 1),
            body("C", 1, 1),
            body("D", 1, 1),
        ],
        vec![],
    )
    .build();
    let [a, b, c, d] = ["A", "B", "C", "D"].map(|n| named(&s, P0, n));
    let all = [a, b, c, d];
    let banded = |bands: &[&[ObjectId]]| try_attack_banding(&s, P0, &all, bands, P1);
    for legal in [
        &[&[a, b][..]][..],
        &[&[a, c]],
        &[&[c, b, a]],
        &[&[a, c], &[b, d]],
        &[&[a, d], &[b]],
    ] {
        assert!(banded(legal).is_ok(), "{legal:?}");
    }
    let s1 = banded(&[&[a, c], &[b, d]]).unwrap();
    assert_eq!(s1.object(a).unwrap().banded_with, [c]);
    assert_eq!(s1.object(d).unwrap().banded_with, [b]);
    for illegal in [&[&[c, d][..]][..], &[&[a, c, d]], &[&[a, b, c, d]], &[&[c]]] {
        assert_eq!(
            refusal(banded(illegal)),
            "errors-band-illegal",
            "{illegal:?}"
        );
    }
    assert_eq!(refusal(banded(&[&[a, c], &[a, b]])), "errors-band-twice");
    assert_eq!(refusal(banded(&[&[a, a]])), "errors-band-twice");
    assert_eq!(
        refusal(try_attack_banding(&s, P0, &[a], &[&[a, c]], P1)),
        "errors-band-not-attacking"
    );
    // Without a band nothing changes.
    assert!(
        banded(&[])
            .unwrap()
            .object(a)
            .unwrap()
            .banded_with
            .is_empty()
    );
}

/// Rules 702.22b-c: "bands with other [quality]" makes a band of creatures
/// that all have the quality, any number of them; the one with the ability
/// must have it too, and isn't a creature with banding.
#[test]
fn rule_702_22c_bands_with_other() {
    let s = board(
        vec![
            legend_bander("L"),
            legend("M"),
            legend("N"),
            body("X", 1, 1),
            body("Y", 1, 1).with_ability(bands_with_legends()),
            bander("B", 1, 1),
        ],
        vec![],
    )
    .build();
    let [l, m, n, x, y, b] = ["L", "M", "N", "X", "Y", "B"].map(|c| named(&s, P0, c));
    let banded = |band: &[ObjectId]| try_attack_banding(&s, P0, &[l, m, n, x, y, b], &[band], P1);
    for legal in [&[l, m][..], &[m, n, l], &[l, b], &[y, b]] {
        assert!(banded(legal).is_ok(), "{legal:?}");
    }
    for illegal in [
        &[m, n][..],
        &[l, x],
        &[y, m],
        &[l, m, x],
        &[l, m, b],
        &[l, y, b],
    ] {
        assert_eq!(
            refusal(banded(illegal)),
            "errors-band-illegal",
            "{illegal:?}"
        );
    }
}

/// Rule 702.22d: a band attacks one player, planeswalker or battle.
#[test]
fn rule_702_22d_a_band_attacks_one_thing() {
    let walker =
        CardDefinition::planeswalker(OracleId::new("test-walker"), "Walker", "{2}", "Jace", 3);
    let s = board(vec![bander("A", 1, 1), body("C", 1, 1)], vec![walker]).build();
    let [a, c] = ["A", "C"].map(|n| named(&s, P0, n));
    let walker = AttackTarget::Planeswalker(named(&s, P1, "Walker"));
    let declare = |at: [AttackTarget; 2]| {
        let attackers = [a, c]
            .into_iter()
            .zip(at)
            .map(|(attacker, target)| AttackDeclaration { attacker, target })
            .collect();
        apply(
            &s,
            GameAction::declare_attackers(P0, attackers)
                .band(&[a, c])
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(declare([walker, walker]).is_ok());
    assert_eq!(
        refusal(declare([AttackTarget::Player(P1), walker])),
        "errors-band-target"
    );
}

/// Rule 702.22h: a creature that can block one member of a band blocks them
/// all, even one it couldn't block by itself (702.22g: they don't share
/// abilities).
#[test]
fn rule_702_22h_a_block_takes_the_whole_band() {
    let s = board(
        vec![
            bander("A", 1, 1),
            bander("Flier", 1, 1).with_keywords(&[Keyword::Flying]),
            body("Alone", 1, 1),
        ],
        vec![body("Wall", 0, 5)],
    )
    .build();
    let [a, flier, alone] = ["A", "Flier", "Alone"].map(|n| named(&s, P0, n));
    let wall = named(&s, P1, "Wall");
    let s = attack_banding(&s, P0, &[a, flier, alone], &[&[a, flier]], P1);
    let s = to_declare_blockers(&s);
    assert!(try_declare_blocks(&s, P1, &[(wall, flier)]).is_err());
    let s = try_declare_blocks(&s, P1, &[(wall, a)]).unwrap();
    assert_eq!(s.object(wall).unwrap().blocking, [a, flier]);
    assert!(s.object(flier).unwrap().blocked);
    assert!(!s.object(alone).unwrap().blocked);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::AssignCombatDamage { .. }))
            || s.turn.step == Step::EndOfCombat
    });
    assert_eq!(s.player(P1).life, 19);
}

/// Rules 509.3a-d: blocks and "becomes blocked" that come from a band
/// trigger as any other: once for the blocker, once for each creature
/// blocked.
#[test]
fn rule_702_22h_blocks_of_a_band_trigger() {
    let me = ObjectFilter::attached_self;
    let gain = |trigger: Trigger, n: i32| {
        Ability::triggered(
            trigger,
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Fixed(n),
            },
        )
    };
    let becomes = |each_creature| Trigger::BecomesBlocked {
        what: me(),
        each_creature,
        by: None,
    };
    let blocks = |each_creature| Trigger::Blocks {
        what: me(),
        each_creature,
        blocked: None,
    };
    let s = board(
        vec![
            bander("A", 1, 1),
            body("C", 1, 1)
                .with_ability(gain(becomes(false), 100))
                .with_ability(gain(becomes(true), 1)),
        ],
        vec![
            body("One", 0, 5)
                .with_ability(gain(blocks(false), 100))
                .with_ability(gain(blocks(true), 1)),
            body("Two", 0, 5),
        ],
    )
    .build();
    let [a, c] = ["A", "C"].map(|n| named(&s, P0, n));
    let [one, two] = ["One", "Two"].map(|n| named(&s, P1, n));
    let s = attack_banding(&s, P0, &[a, c], &[&[a, c]], P1);
    let s = try_declare_blocks(&to_declare_blockers(&s), P1, &[(one, a), (two, a)]).unwrap();
    let s = resolve_stack(&s);
    assert_eq!(s.player(P0).life, 122, "blocked once, by two creatures");
    assert_eq!(s.player(P1).life, 122, "blocks once, two creatures");
}

/// Rule 702.22e: the band lasts though its creatures lose banding; 702.22f:
/// one removed from combat leaves it, and the rest stay banded.
#[test]
fn rules_702_22ef_how_long_a_band_lasts() {
    let lose = instant(
        "Dull",
        vec![],
        Effect::until_end_of_turn(
            Objects::Matching(ObjectFilter::creature()),
            ContinuousEffectKind::Characteristics(CharacteristicChanges {
                lose_all_abilities: true,
                ..CharacteristicChanges::default()
            }),
        ),
    );
    let remove = instant(
        "Pull",
        vec![TargetSpec::creature()],
        Effect::RemoveFromCombat(Objects::Target(0)),
    );
    let s = board(
        vec![bander("A", 1, 1), bander("B", 1, 1), body("C", 1, 1)],
        vec![body("Wall", 0, 5)],
    )
    .card_in_hand(P0, lose)
    .card_in_hand(P0, remove)
    .build();
    let [a, b, c] = ["A", "B", "C"].map(|n| named(&s, P0, n));
    let wall = named(&s, P1, "Wall");
    let s = attack_banding(&s, P0, &[a, b, c], &[&[a, b, c]], P1);
    let blocks = |s: &GameState, attacker| {
        let s = try_declare_blocks(&to_declare_blockers(s), P1, &[(wall, attacker)]).unwrap();
        let mut blocking = s.object(wall).unwrap().blocking.clone();
        blocking.sort();
        blocking
    };
    let dull = play(&s, P0, "Dull", &[]);
    assert!(!dull.has_keyword(a, Keyword::Banding));
    assert_eq!(blocks(&dull, c), [a, b, c]);
    let pulled = play(&s, P0, "Pull", &[b]);
    assert_eq!(blocks(&pulled, c), [a, c]);
    // Both who stay are still one band, though A alone banded them.
    let pulled = play(&dull, P0, "Pull", &[a]);
    assert_eq!(blocks(&pulled, c), [b, c]);
}

/// Rule 702.22i: an effect that makes one creature of a band blocked makes
/// the whole band blocked, and "becomes blocked" abilities trigger.
#[test]
fn rule_702_22i_an_effect_blocks_the_whole_band() {
    let curtain = instant(
        "Curtain",
        vec![TargetSpec::creature()],
        Effect::BecomeBlocked(Objects::Target(0)),
    );
    let s = board(
        vec![
            bander("A", 1, 1),
            body("C", 1, 1).with_ability(Ability::bushido(1)),
        ],
        vec![],
    )
    .card_in_hand(P0, curtain)
    .build();
    let [a, c] = ["A", "C"].map(|n| named(&s, P0, n));
    let s = attack_banding(&s, P0, &[a, c], &[&[a, c]], P1);
    let s = resolve_stack(&play(&s, P0, "Curtain", &[a]));
    assert!(s.object(c).unwrap().blocked);
    assert_eq!(s.power(c), Some(2));
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P1).life, 20);
}

/// Rules 702.22h / 509.4: a creature put onto the battlefield blocking a
/// member, or made to block it, blocks the whole band.
#[test]
fn rule_702_22h_a_block_an_effect_makes_takes_the_whole_band() {
    let lead = |name| {
        instant(
            name,
            vec![TargetSpec::creature(), TargetSpec::creature()],
            match name {
                "Lead" => Effect::BlockCreature {
                    blocker: Objects::Target(0),
                    attacker: Objects::Target(1),
                },
                _ => Effect::PutIntoCombatBlocking {
                    what: Objects::Target(0),
                    attacker: Objects::Target(1),
                },
            },
        )
    };
    for name in ["Lead", "Put"] {
        let s = board(
            vec![
                bander("A", 1, 1),
                body("C", 1, 1).with_ability(Ability::bushido(1)),
            ],
            vec![body("Wall", 0, 5)],
        )
        .card_in_hand(P0, lead(name))
        .build();
        let [a, c] = ["A", "C"].map(|n| named(&s, P0, n));
        let wall = named(&s, P1, "Wall");
        let s = attack_banding(&s, P0, &[a, c], &[&[a, c]], P1);
        let s = try_declare_blocks(&to_declare_blockers(&s), P1, &[]).unwrap();
        let s = resolve_stack(&play(&s, P0, name, &[wall, a]));
        assert_eq!(s.object(wall).unwrap().blocking, [a, c], "{name}");
        assert_eq!(s.power(c), Some(2), "{name}");
    }
}

/// Rules 702.22j-k: the defending player divides the damage of an attacker
/// a creature with banding blocks, and the active player that of a creature
/// blocking one, as they choose.
#[test]
fn rules_702_22jk_who_assigns_the_damage() {
    let s = board(
        vec![body("Big", 6, 6)],
        vec![bander("A", 1, 1), body("C", 1, 1)],
    )
    .build();
    let big = named(&s, P0, "Big");
    let [a, c] = ["A", "C"].map(|n| named(&s, P1, n));
    let s = to_declare_blockers(&attack(&s, P0, &[big], P1));
    let s = try_declare_blocks(&s, P1, &[(a, big), (c, big)]).unwrap();
    let (s, who) = next_assignment(&s);
    assert_eq!(who, Some((big, P1)));
    assert_prompt_readable("the defending player assigns", &s);
    assert!(assign(&s, P0, &[(Target::Object(c), 6)]).is_err());
    let s = assign(&s, P1, &[(Target::Object(c), 6)]).unwrap();
    assert!(s.find_on_battlefield_named(P1, "A").is_some());
    assert!(s.find_on_battlefield_named(P1, "C").is_none());

    // The other way: a blocker of the band.
    let s = board(
        vec![bander("A", 1, 1), body("C", 1, 1)],
        vec![body("Big", 6, 6)],
    )
    .build();
    let [a, c] = ["A", "C"].map(|n| named(&s, P0, n));
    let big = named(&s, P1, "Big");
    let s = to_declare_blockers(&attack_banding(&s, P0, &[a, c], &[&[a, c]], P1));
    let s = try_declare_blocks(&s, P1, &[(big, c)]).unwrap();
    let (s, who) = next_assignment(&s);
    assert_eq!(who, Some((big, P0)));
    assert_prompt_readable("the active player assigns", &s);
    let s = assign(&s, P0, &[(Target::Object(a), 6)]).unwrap();
    assert!(s.find_on_battlefield_named(P0, "C").is_some());
}

/// Rule 702.22j is judged as damage is assigned: a creature that has lost
/// banding, or left, changes nothing any more; and 702.22k says nothing
/// about a band, so a blocker of two that have lost it assigns its own.
#[test]
fn rule_702_22k_is_judged_as_damage_is_assigned() {
    let dull = instant(
        "Dull",
        vec![],
        Effect::until_end_of_turn(
            Objects::Matching(ObjectFilter::creature()),
            ContinuousEffectKind::Characteristics(CharacteristicChanges {
                lose_all_abilities: true,
                ..CharacteristicChanges::default()
            }),
        ),
    );
    let s = board(
        vec![bander("A", 1, 1), body("C", 1, 1)],
        vec![body("Big", 6, 6)],
    )
    .card_in_hand(P0, dull)
    .build();
    let [a, c] = ["A", "C"].map(|n| named(&s, P0, n));
    let big = named(&s, P1, "Big");
    let s = to_declare_blockers(&attack_banding(&s, P0, &[a, c], &[&[a, c]], P1));
    let s = try_declare_blocks(&s, P1, &[(big, c)]).unwrap();
    let (_, who) = next_assignment(&play(&s, P0, "Dull", &[]));
    assert_eq!(who, Some((big, P1)));
}

/// Rule 702.22j: "bands with other [quality]" counts only with another
/// creature of the quality blocking the same attacker.
#[test]
fn rule_702_22j_bands_with_other() {
    let s = board(
        vec![body("Big", 6, 6)],
        vec![legend_bander("L"), legend("M"), body("X", 1, 1)],
    )
    .build();
    let big = named(&s, P0, "Big");
    let [l, m, x] = ["L", "M", "X"].map(|n| named(&s, P1, n));
    let s = to_declare_blockers(&attack(&s, P0, &[big], P1));
    let chooser = |blockers: &[ObjectId]| {
        let pairs: Vec<_> = blockers.iter().map(|b| (*b, big)).collect();
        next_assignment(&try_declare_blocks(&s, P1, &pairs).unwrap()).1
    };
    assert_eq!(chooser(&[l, x]), Some((big, P0)));
    assert_eq!(chooser(&[m, x]), Some((big, P0)));
    assert_eq!(chooser(&[l, m]), Some((big, P1)));
    assert_eq!(chooser(&[l, m, x]), Some((big, P1)));
}

/// Rhox's ruling: "If blocked by a creature with banding, the defending
/// player decides whether or not the damage is assigned 'as though it
/// weren't blocked'." Trample's rule (702.19b) still holds.
#[test]
fn the_defending_player_decides_how_rhox_and_a_trampler_assign() {
    let rhino = body("Rhino", 5, 5).with_ability(Ability::Static(
        StaticAbility::as_though_unblocked(ObjectFilter::attached_self()),
    ));
    let s = board(
        vec![
            rhino,
            body("Trampler", 5, 5).with_keywords(&[Keyword::Trample]),
        ],
        vec![bander("A", 1, 1), body("C", 1, 1)],
    )
    .build();
    let [rhino, trampler] = ["Rhino", "Trampler"].map(|n| named(&s, P0, n));
    let [a, c] = ["A", "C"].map(|n| named(&s, P1, n));
    let fight = |attacker| {
        let s = to_declare_blockers(&attack(&s, P0, &[attacker], P1));
        next_assignment(&try_declare_blocks(&s, P1, &[(a, attacker), (c, attacker)]).unwrap())
    };
    let (s1, who) = fight(rhino);
    assert_eq!(who, Some((rhino, P1)), "no question for its controller");
    let blocked = assign(&s1, P1, &[(Target::Object(c), 5)]).unwrap();
    assert_eq!(blocked.player(P1).life, 20);
    let through = assign(&s1, P1, &[(Target::Player(P1), 5)]).unwrap();
    assert_eq!(through.player(P1).life, 15);

    let (s2, who) = fight(trampler);
    assert_eq!(who, Some((trampler, P1)));
    assert!(assign(&s2, P1, &[(Target::Object(c), 1), (Target::Player(P1), 4)]).is_err());
    let s2 = assign(&s2, P1, &[(Target::Object(c), 5)]).unwrap();
    assert_eq!(s2.player(P1).life, 20);
    assert!(s2.find_on_battlefield_named(P1, "A").is_some());
}

/// Rule 702.22b: losing banding loses "bands with other" too, and losing
/// "bands with other" (Shelkin Brownie's ruling) keeps banding.
#[test]
fn rule_702_22b_losing_banding() {
    let changes = |changes| {
        Effect::until_end_of_turn(
            Objects::Target(0),
            ContinuousEffectKind::Characteristics(changes),
        )
    };
    let no_banding = instant(
        "All",
        vec![TargetSpec::creature()],
        changes(CharacteristicChanges {
            lose_keywords: vec![Keyword::Banding],
            ..CharacteristicChanges::default()
        }),
    );
    let no_other = instant(
        "Other",
        vec![TargetSpec::creature()],
        changes(CharacteristicChanges {
            lose_keyword_abilities: vec![KeywordAbility::BandsWithOther],
            ..CharacteristicChanges::default()
        }),
    );
    let both = legend_bander("L").with_ability(Ability::banding());
    let s = board(vec![both], vec![])
        .card_in_hand(P0, no_banding)
        .card_in_hand(P0, no_other)
        .step(Step::PrecombatMain)
        .build();
    let l = named(&s, P0, "L");
    let has = |s: &GameState| {
        let abilities = s.characteristics(l).unwrap().abilities;
        (
            s.has_keyword(l, Keyword::Banding),
            abilities
                .iter()
                .any(|a| matches!(a, Ability::BandsWithOther(_))),
        )
    };
    assert_eq!(has(&s), (true, true));
    assert_eq!(has(&play(&s, P0, "All", &[l])), (false, false));
    assert_eq!(has(&play(&s, P0, "Other", &[l])), (true, false));
}

/// Rules 702.22c / 608.2h: "attacking creatures banded with this creature",
/// itself not among them, asked as it is or as it last was in combat.
#[test]
fn creatures_banded_with_this() {
    let engine = bander("Engine", 1, 1).with_ability(Ability::activated(
        vec![],
        vec![],
        Effect::pump(
            Objects::Matching(ObjectFilter::creature().banded_with(ObjectFilter::attached_self())),
            1,
            1,
        ),
    ));
    let doom = instant(
        "Doom",
        vec![TargetSpec::creature()],
        Effect::Destroy(Objects::Target(0)),
    );
    let s = board(
        vec![engine, bander("B", 1, 1), body("C", 1, 1), body("D", 1, 1)],
        vec![],
    )
    .card_in_hand(P0, doom)
    .build();
    let [engine, b, c, d] = ["Engine", "B", "C", "D"].map(|n| named(&s, P0, n));
    let s = attack_banding(&s, P0, &[engine, b, c, d], &[&[engine, b, c]], P1);
    let s = activate(&s, P0, engine, 1, vec![], Payment::default()).unwrap();
    let powers = |s: &GameState| [b, c, d].map(|id| s.power(id).unwrap());
    let now = resolve_top(&s);
    assert_eq!(now.power(engine), Some(1));
    assert_eq!(powers(&now), [2, 2, 1]);
    let died = resolve_top(&play(&s, P0, "Doom", &[engine]));
    assert_eq!(powers(&died), [2, 2, 1]);
}

/// Sorrow's Path with a band: the creature that blocked a band could block
/// it as one block (rules 509.1a, 702.22h).
#[test]
fn exchanging_blocks_with_a_band() {
    let path = instant(
        "Path",
        vec![TargetSpec::creature(), TargetSpec::creature()],
        Effect::ExchangeBlocks(Objects::EachTarget),
    );
    let s = board(
        vec![
            bander("A", 1, 1),
            body("Flier", 1, 1).with_keywords(&[Keyword::Flying]),
            body("Alone", 1, 1),
        ],
        vec![body("Left", 0, 5), body("Right", 0, 5)],
    )
    .card_in_hand(P0, path)
    .build();
    let [a, flier, alone] = ["A", "Flier", "Alone"].map(|n| named(&s, P0, n));
    let [left, right] = ["Left", "Right"].map(|n| named(&s, P1, n));
    let s = attack_banding(&s, P0, &[a, flier, alone], &[&[a, flier]], P1);
    let s = try_declare_blocks(&to_declare_blockers(&s), P1, &[(left, a), (right, alone)]).unwrap();
    let blockers = play(&s, P0, "Path", &[left, right]);
    assert_eq!(blockers.object(left).unwrap().blocking, [alone]);
    assert_eq!(blockers.object(right).unwrap().blocking, [a, flier]);
}

/// General Jarkeld with a band: each creature blocking one of the two
/// attackers alone blocks the other, and with it its band (rule 702.22h).
/// Who blocks an attacker now is asked of the blockers, not of the blocks
/// that were declared.
#[test]
fn exchanging_the_blockers_of_a_band() {
    let switch = instant(
        "Switch",
        vec![TargetSpec::creature(), TargetSpec::creature()],
        Effect::ExchangeBlocks(Objects::EachTarget),
    );
    let mark = instant(
        "Mark",
        vec![TargetSpec::creature()],
        Effect::pump(
            Objects::Matching(
                ObjectFilter::creature()
                    .being_blocked_by(ObjectFilter::creature().with(Predicate::IsTarget(0))),
            ),
            5,
            0,
        ),
    );
    let s = board(
        vec![bander("A", 1, 1), body("C", 1, 1), body("Alone", 1, 1)],
        vec![body("Left", 0, 5), body("Right", 0, 5)],
    )
    .card_in_hand(P0, switch)
    .card_in_hand(P0, mark)
    .build();
    let [a, c, alone] = ["A", "C", "Alone"].map(|n| named(&s, P0, n));
    let [left, right] = ["Left", "Right"].map(|n| named(&s, P1, n));
    let s = attack_banding(&s, P0, &[a, c, alone], &[&[a, c]], P1);
    let s = try_declare_blocks(&to_declare_blockers(&s), P1, &[(left, a), (right, alone)]).unwrap();
    let s = play(&s, P0, "Switch", &[a, alone]);
    let blocking = |id: ObjectId| {
        let mut b = s.object(id).unwrap().blocking.clone();
        b.sort();
        b
    };
    assert_eq!(blocking(left), [c, alone]);
    assert_eq!(blocking(right), [a, c]);
    let s = play(&s, P0, "Mark", &[right]);
    assert_eq!([a, c, alone].map(|x| s.power(x).unwrap()), [6, 6, 1]);
}

/// Banding on the declaration doesn't change what an older client sends or
/// what an older save holds: both are left out when there's no band.
#[test]
fn bands_are_left_out_of_json_without_any() {
    let action = GameAction::declare_attackers(P0, vec![]).build();
    let json = serde_json::to_string(&action).unwrap();
    assert!(!json.contains("bands"), "{json}");
    assert_eq!(serde_json::from_str::<GameAction>(&json).unwrap(), action);
    let s = board(vec![body("A", 1, 1)], vec![]).build();
    assert!(!serde_json::to_string(&s).unwrap().contains("banded_with"));
}

/// The game log names the band, and what a block of it also blocks.
#[test]
fn the_log_names_the_band() {
    let s = board(
        vec![bander("A", 1, 1), body("C", 1, 1)],
        vec![body("Wall", 0, 5)],
    )
    .build();
    let [a, c] = ["A", "C"].map(|n| named(&s, P0, n));
    let wall = named(&s, P1, "Wall");
    let s = attack_banding(&s, P0, &[a, c], &[&[a, c]], P1);
    let words = |s: &GameState| s.log.iter().map(|m| m.to_string()).collect::<Vec<_>>();
    assert!(
        words(&s).contains(&"A and C attack as a band".to_string()),
        "{:?}",
        words(&s)
    );
    let s = try_declare_blocks(&to_declare_blockers(&s), P1, &[(wall, a)]).unwrap();
    assert!(
        words(&s).contains(&"Wall also blocks C, in the same band".to_string()),
        "{:?}",
        words(&s)
    );
}

/// The client's view (`queries::band_options`): which of the chosen
/// attackers can join a band being put together, one band at a time.
#[test]
fn band_options_offer_the_bands_there_are() {
    let s = board(
        vec![
            bander("A", 1, 1),
            bander("B", 1, 1),
            body("C", 1, 1),
            body("D", 1, 1),
            legend_bander("L"),
            legend("M"),
            legend("N"),
        ],
        vec![],
    )
    .build();
    let [a, b, c, d, l, m, n] = ["A", "B", "C", "D", "L", "M", "N"].map(|name| named(&s, P0, name));
    let options = |attackers: &[ObjectId], bands: &[&[ObjectId]], chosen: &[ObjectId]| {
        let attackers = attackers
            .iter()
            .map(|a| AttackDeclaration {
                attacker: *a,
                target: AttackTarget::Player(P1),
            })
            .collect();
        let action = bands
            .iter()
            .fold(
                GameAction::declare_attackers(P0, attackers),
                |action, band| action.band(band),
            )
            .build();
        let options = queries::band_options(&s, &action, chosen).unwrap();
        (options.may_add, options.complete)
    };
    assert_eq!(options(&[a, c, d], &[], &[]), (vec![a, c, d], false));
    assert_eq!(options(&[a, c, d], &[], &[c]), (vec![a], false));
    assert_eq!(options(&[a, c, d], &[], &[c, a]), (vec![], true));
    assert_eq!(options(&[a, b, c, d], &[], &[a]), (vec![b, c, d], false));
    assert_eq!(options(&[a, b, c, d], &[], &[c, a]), (vec![b], true));
    assert_eq!(options(&[a, b, c, d], &[&[a, c]], &[]), (vec![b, d], false));
    assert_eq!(options(&[a, b, c, d], &[&[a, b, c]], &[]), (vec![], false));
    assert_eq!(options(&[a], &[], &[]), (vec![], false));
    assert_eq!(options(&[c, d, m], &[], &[]), (vec![], false));
    // Bands with other: any number of the quality, and no one else.
    assert_eq!(options(&[l, m, n, c], &[], &[]), (vec![l, m, n], false));
    assert_eq!(options(&[l, m, n, c], &[], &[m]), (vec![l, n], false));
    assert_eq!(options(&[l, m, n, c], &[], &[m, n]), (vec![l], false));
    assert_eq!(options(&[l, m, n, c], &[], &[m, n, l]), (vec![], true));
    assert!(queries::band_options(&s, &GameAction::pass(P0), &[]).is_none());
}

/// Rule 702.22d for `band_options`: only attackers of the same thing.
#[test]
fn band_options_are_of_attackers_of_one_thing() {
    let walker =
        CardDefinition::planeswalker(OracleId::new("test-walker"), "Walker", "{2}", "Jace", 3);
    let s = board(
        vec![bander("A", 1, 1), body("C", 1, 1), body("D", 1, 1)],
        vec![walker],
    )
    .build();
    let [a, c, d] = ["A", "C", "D"].map(|n| named(&s, P0, n));
    let at = |attacker, target| AttackDeclaration { attacker, target };
    let action = GameAction::declare_attackers(
        P0,
        vec![
            at(a, AttackTarget::Player(P1)),
            at(c, AttackTarget::Planeswalker(named(&s, P1, "Walker"))),
            at(d, AttackTarget::Player(P1)),
        ],
    )
    .build();
    assert_eq!(
        queries::band_options(&s, &action, &[]).unwrap().may_add,
        [a, d]
    );
    assert_eq!(
        queries::band_options(&s, &action, &[a]).unwrap().may_add,
        [d]
    );
}

/// With several bands attacking, each has a number, in the order of their
/// creatures on the battlefield.
#[test]
fn several_bands_are_numbered() {
    let s = board(
        ["A", "B", "C", "D"].map(|n| bander(n, 1, 1)).to_vec(),
        vec![],
    )
    .build();
    let [a, b, c, d] = ["A", "B", "C", "D"].map(|n| named(&s, P0, n));
    let s = attack_banding(&s, P0, &[a, b, c, d], &[&[b, d], &[a, c]], P1);
    let view = queries::board_view(&s);
    let labels = [a, b, c, d].map(|id| view[&id.0].band_label.clone().unwrap());
    assert_eq!(labels, ["band 1", "band 2", "band 1", "band 2"]);
}

/// The words a client shows: the band on each of its creatures, the
/// ability's name, and why a player assigns the other's damage.
#[test]
fn the_words_for_bands() {
    let s = board(
        vec![bander("A", 1, 1), bander("B", 1, 1), legend_bander("L")],
        vec![body("Big", 6, 6)],
    )
    .build();
    let [a, b, l] = ["A", "B", "L"].map(|n| named(&s, P0, n));
    let big = named(&s, P1, "Big");
    let s = attack_banding(&s, P0, &[a, b, l], &[&[a, b, l]], P1);
    let view = queries::board_view(&s);
    assert_eq!(view[&a.0].banded_with, [b, l]);
    assert_eq!(view[&a.0].band_label.as_deref(), Some("band"));
    assert_eq!(
        view[&a.0].band_detail.as_deref(),
        Some("in a band with B and L")
    );
    assert_eq!(view[&big.0].band_label, None);
    assert_eq!(view[&big.0].band_detail, None);
    assert_eq!(view[&a.0].keyword_names, ["banding"]);
    assert_eq!(
        view[&l.0].keyword_names,
        ["bands with other legendary creatures"]
    );
    let s = try_declare_blocks(&to_declare_blockers(&s), P1, &[(big, a)]).unwrap();
    let (s, _) = next_assignment(&s);
    assert_eq!(
        queries::pending_description(&s).unwrap().detail.as_deref(),
        Some(
            "Divide it among the creatures it's in combat with. You assign it because of banding."
        )
    );
}
