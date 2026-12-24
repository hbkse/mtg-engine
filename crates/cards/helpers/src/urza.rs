//! Builders the Urza's Saga, Urza's Legacy and Urza's Destiny cards share.

use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::{
    Aggregate, Amount, CharacteristicChanges, Condition, Effect, Objects, PlayerRef,
};
use mtg_engine_core::event::{EventFilter, EventKind, Window};
use mtg_engine_core::mana::{Color, ManaRestriction};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ControllerFilter, FilterZone, ObjectFilter, Predicate, TargetSpec};

use crate::{count, mana, named, put_counters};

/// "If this permanent is a [type]".
pub fn this_is(card_type: CardType) -> Condition {
    Condition::Matches {
        what: Objects::This,
        filter: ObjectFilter::permanent().with_type(card_type),
    }
}

/// "This permanent becomes a [power]/[toughness] [subtype] creature with
/// [abilities]": it's a creature and nothing else (rule 205.1a), with no
/// duration (611.2a).
pub fn becomes_creature(
    power: i32,
    toughness: i32,
    subtypes: &[&str],
    abilities: Vec<Ability>,
) -> Effect {
    Effect::Continuous {
        what: Objects::This,
        kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
            set_types: Some(vec![CardType::Creature]),
            set_subtypes: Some(subtypes.iter().map(|s| s.to_string()).collect()),
            set_base_pt: Some((power, toughness)),
            add_abilities: abilities,
            ..Default::default()
        }),
        until_end_of_turn: false,
    }
}

/// "This permanent becomes an enchantment": it's no longer a creature, nor
/// of any creature type (rule 205.1a).
pub fn becomes_enchantment() -> Effect {
    Effect::Continuous {
        what: Objects::This,
        kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
            set_types: Some(vec![CardType::Enchantment]),
            lose_all_creature_types: true,
            ..Default::default()
        }),
        until_end_of_turn: false,
    }
}

/// A Hidden, Lurking, Opal or Veiled enchantment's "When [trigger], if this
/// permanent is an enchantment, it becomes [a creature]" (rule 603.4).
pub fn wakes(trigger: Trigger, becomes: Effect, text: &str) -> Ability {
    Ability::triggered_if(trigger, this_is(CardType::Enchantment), vec![], becomes).with_text(text)
}

/// "At the beginning of your upkeep, you may put a [counter] counter on this
/// permanent."
pub fn may_add_counter_each_upkeep(counter: &str, text: &str) -> Ability {
    Ability::triggered(
        Trigger::your_upkeep(),
        vec![],
        Effect::Optional {
            effect: Box::new(put_counters(Objects::This, named(counter), 1)),
        },
    )
    .with_text(text)
}

/// "When this Aura is put into a graveyard from the battlefield, return it to
/// its owner's hand."
pub fn aura_returns_to_hand() -> Ability {
    Ability::triggered(
        Trigger::put_into_graveyard_from(ObjectFilter::attached_self(), FilterZone::Battlefield),
        vec![],
        Effect::ReturnToHand(Objects::This),
    )
    .with_text(
        "When this Aura is put into a graveyard from the battlefield, return it to its owner's \
         hand.",
    )
}

/// A Rune of Protection's "{W}: The next time a [quality] source of your
/// choice would deal damage to you this turn, prevent that damage."
pub fn rune_of_protection(source: ObjectFilter, text: &str) -> Ability {
    Ability::activated(
        vec![mana("{W}")],
        vec![],
        Effect::prevent_next_from_chosen_source(source, None),
    )
    .with_text(text)
}

/// "Reveal any number of [color] cards in your hand." `cards_revealed` is
/// their number.
pub fn reveal_any_number(cards: ObjectFilter) -> Effect {
    Effect::seq(vec![
        Effect::choose_any_number(PlayerRef::Controller, cards.you_control()).named("chosen"),
        Effect::Reveal(Objects::named("chosen")).named("revealed"),
    ])
}

/// "[Color] cards in your hand", for `reveal_any_number`.
pub fn cards_of(color: Color) -> ObjectFilter {
    ObjectFilter::card_in_hand().color(color)
}

/// "The number of cards revealed this way".
pub fn cards_revealed() -> Amount {
    Amount::Aggregate {
        over: Objects::named("revealed"),
        what: Aggregate::Count,
    }
}

/// "Up to three target cards from a single graveyard".
pub fn up_to_three_from_one_graveyard() -> Vec<TargetSpec> {
    let card = || TargetSpec::object(ObjectFilter::card_in_graveyard()).optional();
    vec![card(), card().same_zone_as(0), card().same_zone_as(0)]
}

/// "If that player controls more lands than each other player", that player
/// being the active one.
pub fn active_player_controls_the_most_lands() -> Condition {
    let theirs = || {
        ObjectFilter::permanent()
            .with_type(CardType::Land)
            .controlled_by(ControllerFilter::ActivePlayer)
    };
    let others = ObjectFilter::permanent()
        .with_type(CardType::Land)
        .except(theirs());
    Condition::AmountAtLeast {
        amount: Amount::Minus(Box::new(count(theirs())), Box::new(count(others))),
        n: 1,
    }
}

/// "Whenever this creature blocks or becomes blocked": once, however many
/// creatures it blocks or is blocked by (rules 509.3a, 509.3c).
pub fn blocks_or_becomes_blocked() -> Trigger {
    Trigger::AnyOf(vec![
        Trigger::Blocks {
            what: ObjectFilter::attached_self(),
            each_creature: false,
            blocked: None,
        },
        Trigger::BecomesBlocked {
            what: ObjectFilter::attached_self(),
            each_creature: false,
            by: None,
        },
    ])
}

/// "Whenever this creature becomes blocked by a creature": once for each
/// creature blocking it (rule 509.3d).
pub fn becomes_blocked_by_a_creature() -> Trigger {
    Trigger::BecomesBlocked {
        what: ObjectFilter::attached_self(),
        each_creature: true,
        by: Some(ObjectFilter::creature()),
    }
}

/// "When [who] plays a [land]" (rule 305.1): played, not put onto the
/// battlefield.
pub fn plays_land(who: Who, land: ObjectFilter) -> Trigger {
    Trigger::On(EventFilter::new(EventKind::LandPlayed).by(who).object(land))
}

/// "This mana can't be spent to cast spells" (rule 106.6): it pays for
/// anything else.
pub fn not_for_spells() -> ManaRestriction {
    ManaRestriction {
        spells: None,
        not_generic: false,
        ..ManaRestriction::not_for_generic_costs()
    }
}

/// "When this creature dies, you may exile it. If you do, [effect]": nothing
/// if it's no longer in the graveyard.
pub fn may_exile_as_it_dies(then: Effect, text: &str) -> Ability {
    Ability::triggered(
        Trigger::this_dies(),
        vec![],
        Effect::Optional {
            effect: Box::new(Effect::seq(vec![
                Effect::exile(Objects::This),
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: Amount::CountEvents {
                            event: EventFilter::new(EventKind::ZoneChange).to(FilterZone::Exile),
                            window: Window::ThisResolution,
                        },
                        n: 1,
                    },
                    then,
                ),
            ])),
        },
    )
    .with_text(text)
}

/// "[This] is enchanted": an Aura is attached to it (rule 303.4b).
pub fn this_is_enchanted() -> Condition {
    Condition::Matches {
        what: Objects::This,
        filter: ObjectFilter::permanent().with(Predicate::HasAttached(Box::new(
            ObjectFilter::permanent().subtype("Aura"),
        ))),
    }
}
