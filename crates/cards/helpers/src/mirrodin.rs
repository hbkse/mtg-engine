//! Builders shared by the Mirrodin block's cards.

use super::*;
use mtg_engine_core::ability::{DamageRecipient, Keyword};
use mtg_engine_core::effect::LibraryPosition;
use mtg_engine_core::target::{ControllerFilter, TargetFilter};

/// A colorless artifact creature token whose name is its creature type (rule
/// 111.4). For the tokens Scryfall has no card of.
pub fn artifact_creature_token(kind: &str, power: i32, toughness: i32) -> CardDefinition {
    CardDefinition::creature_token(kind, &[], &[kind], power, toughness)
        .also_type(CardType::Artifact)
}

/// An artifact on the battlefield.
pub fn artifact() -> ObjectFilter {
    ObjectFilter::permanent().with_type(CardType::Artifact)
}

/// A land on the battlefield.
pub fn land() -> ObjectFilter {
    ObjectFilter::permanent().with_type(CardType::Land)
}

/// An Equipment on the battlefield.
pub fn equipment() -> ObjectFilter {
    ObjectFilter::permanent().subtype("Equipment")
}

/// The Shards' "{3}, {T} or `mana`, {T}" (rule 602.2b: which is chosen as it's
/// activated).
pub fn shard_cost(symbol: &str) -> Vec<Cost> {
    vec![Cost::OneOf(vec![mana("{3}"), mana(symbol)]), Cost::Tap]
}

/// "As long as this creature is equipped, `ability`".
pub fn while_equipped(ability: StaticAbility) -> Ability {
    self_static(
        Condition::Matches {
            what: Objects::This,
            filter: ObjectFilter::permanent().equipped(true),
        },
        ability,
    )
}

/// "This artifact becomes a P/T `subtype` artifact creature with `keywords`",
/// the change itself (rule 205.1b: it stays an artifact).
pub fn becomes_construct(
    subtype: &str,
    power: i32,
    toughness: i32,
    keywords: &[Keyword],
) -> CharacteristicChanges {
    CharacteristicChanges {
        add_types: vec![CardType::Artifact, CardType::Creature],
        set_subtypes: Some(vec![subtype.to_string()]),
        set_base_pt: Some((power, toughness)),
        add_abilities: keywords.iter().map(|k| Ability::Keyword(*k)).collect(),
        ..Default::default()
    }
}

/// "`what` becomes an artifact in addition to its other types".
pub fn becomes_artifact(what: Objects, until_end_of_turn: bool) -> Effect {
    Effect::Continuous {
        what,
        kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
            add_types: vec![CardType::Artifact],
            ..Default::default()
        }),
        until_end_of_turn,
    }
}

/// "Target [permanent] and all others with the same name as it" (rule 201.2).
pub fn target_and_its_namesakes() -> Objects {
    Objects::Matching(ObjectFilter::permanent().same_name_as_target(0))
}

/// "Whenever equipped creature deals combat damage to a player".
pub fn equipped_hits_player() -> Trigger {
    Trigger::deals_damage(
        ObjectFilter::attached(),
        Some(true),
        DamageRecipient::Player(Who::Any),
    )
}

/// The Pulses' "Then if [an opponent has more], return this to its owner's hand".
pub fn pulse(more: Amount, than: Amount) -> Effect {
    Effect::when(
        Condition::AmountAtLeast {
            amount: Amount::Minus(Box::new(more), Box::new(than)),
            n: 1,
        },
        Effect::ReturnToHand(Objects::This),
    )
}

/// "Scry 2" and the like after `effect`.
pub fn then_scry(effect: Effect, n: i32) -> Effect {
    Effect::seq(vec![effect, Effect::scry(n)])
}

/// Protection from artifacts.
pub fn protection_from_artifacts() -> Ability {
    Ability::ProtectionFrom(ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Artifact))
}

/// "[Target] and all other [filter]s with the same name" (rule 201.2; the
/// target itself even when it has no name).
pub fn target_and_namesakes(filter: ObjectFilter) -> Objects {
    Objects::Matching(target_or_namesake(filter))
}

/// The same, one by one: "damage to [target] and each other [filter] with
/// the same name".
pub fn target_or_namesake(filter: ObjectFilter) -> ObjectFilter {
    ObjectFilter::permanent().any_of(vec![
        ObjectFilter::permanent().with(Predicate::IsTarget(0)),
        filter.same_name_as_target(0),
    ])
}

/// "Target activated ability from an artifact source".
pub fn artifact_ability() -> TargetSpec {
    TargetSpec::with_filter(
        TargetFilter::stack_ability(ControllerFilter::Any)
            .activated_only()
            .from_source(ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Artifact)),
    )
}

/// "If this artifact is untapped".
pub fn this_is_untapped() -> Condition {
    Condition::Matches {
        what: Objects::This,
        filter: ObjectFilter::permanent().tapped(false),
    }
}

/// "You may exile a [filter] card from your hand", linked to this permanent
/// (rule 607.2a).
pub fn imprint_from_hand(filter: ObjectFilter) -> Effect {
    Effect::ChooseCards {
        chooser: PlayerRef::Controller,
        from: CardSource::HandOf(PlayerRef::Controller),
        filter,
        min: 0,
        max: 1,
        destination: CardDestination::ExileWithSource,
        rest: RestDestination::Stay,
        together: vec![],
    }
}

/// "Whenever this creature attacks or blocks, remove a +1/+1 counter from it
/// at end of combat."
pub fn winds_down() -> Ability {
    Ability::triggered(
        Trigger::AnyOf(vec![
            Trigger::this_attacks(),
            Trigger::Blocks {
                what: ObjectFilter::attached_self(),
                each_creature: false,
                blocked: None,
            },
        ]),
        vec![],
        Effect::delayed(
            DelayedAt::EndOfCombat,
            Effect::RemoveCounters {
                from: Objects::This,
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Fixed(1),
            },
        ),
    )
}

/// "Remove a charge counter from this artifact".
pub fn remove_charge_counter() -> Effect {
    Effect::RemoveCounters {
        from: Objects::This,
        counter: named("charge"),
        count: Amount::Fixed(1),
    }
}

/// "Remove all [kind] counters from [permanents]".
pub fn remove_all_from_each(filter: ObjectFilter, kind: &str) -> Effect {
    Effect::ForEachObject {
        what: Objects::Matching(filter.with_counter(named(kind))),
        effect: Box::new(Effect::RemoveCounters {
            from: Objects::Affected,
            counter: named(kind),
            count: Amount::Quantity {
                of: Objects::Affected,
                what: Quantity::Counters(named(kind)),
            },
        }),
    }
}

/// "This artifact becomes a P/T [subtype] artifact creature with [keywords]
/// until end of turn."
pub fn animates(subtype: &str, power: i32, toughness: i32, keywords: &[Keyword]) -> Effect {
    Effect::until_end_of_turn(
        Objects::This,
        ContinuousEffectKind::Characteristics(becomes_construct(
            subtype, power, toughness, keywords,
        )),
    )
}

/// "{T}, Unattach [this Equipment]" of an ability the Equipment grants.
pub fn tap_and_unattach() -> Vec<Cost> {
    vec![
        Cost::Tap,
        Cost::Unattach(ObjectFilter::permanent().granting_source()),
    ]
}

/// The Bringers' "You may pay {W}{U}{B}{R}{G} rather than pay this spell's
/// mana cost" (rule 118.9).
pub fn bringer_cost() -> Ability {
    Ability::alternative_cost(cost("{W}{U}{B}{R}{G}"))
}

/// The Beacons' "Shuffle this into its owner's library".
pub fn shuffle_this_in() -> Effect {
    Effect::PutIntoLibrary {
        what: Objects::This,
        position: LibraryPosition::Shuffled,
    }
}

/// "`ability` Activate only during your upkeep" (rule 602.1b).
pub fn only_during_your_upkeep(ability: Ability) -> Ability {
    let Ability::Activated(ability) = ability else {
        panic!("only an activated ability says when to activate it");
    };
    Ability::Activated(ActivatedAbility {
        condition: Some(Condition::All(vec![
            Condition::YourTurn,
            Condition::DuringStep(Step::Upkeep),
        ])),
        ..ability
    })
}
