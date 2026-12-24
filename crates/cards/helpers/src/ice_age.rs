//! Builders shared by the cards of Ice Age, Homelands and Alliances: the
//! delayed draws ("slowtrips"), "unless you pay", snow lands, and the
//! cycles (Scarabs, Talismans, depletion lands, the Homelands lands, spells
//! with a pitched card).

use mtg_engine_core::ability::{
    Ability, Activator, Cost, Restriction, StaticAbility, Trigger, Who,
};
use mtg_engine_core::card::{CardDefinition, CardType, OracleId, Supertype};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, CharacteristicChanges, Condition, Effect, ManaProduce,
    Objects, PlayerRef, Quantity, ResolutionCost, RestDestination,
};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate, Window};
use mtg_engine_core::mana::{Color, ManaCost, ManaType};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

use crate::{cost, mana, mana_ability, named, one_exists, permanent_card};

/// "Draw a card at the beginning of the next turn's upkeep" (rule 603.7a: a
/// delayed triggered ability).
pub fn draw_next_upkeep() -> Effect {
    Effect::delayed(DelayedAt::NextUpkeep, Effect::draw(1))
}

/// "[Effect]. Draw a card at the beginning of the next turn's upkeep."
pub fn then_draw_next_upkeep(effect: Effect) -> Effect {
    Effect::seq(vec![effect, draw_next_upkeep()])
}

/// "[Effect] unless [payer] pays [mana]" (rule 118.12).
pub fn unless_pays(payer: PlayerRef, mana: &str, effect: Effect) -> Effect {
    Effect::PayOrElse {
        payer,
        cost: ResolutionCost::Mana {
            mana: cost(mana),
            life: 0,
        },
        then: None,
        otherwise: Some(Box::new(effect)),
    }
}

/// "You may pay [mana]. If you do, [effect]" (rule 118.12).
pub fn may_pay(mana: &str, effect: Effect) -> Effect {
    Effect::PayOrElse {
        payer: PlayerRef::Controller,
        cost: ResolutionCost::Mana {
            mana: cost(mana),
            life: 0,
        },
        then: Some(Box::new(effect)),
        otherwise: None,
    }
}

/// "At the beginning of your upkeep, sacrifice this [permanent] unless you
/// pay [mana]."
pub fn upkeep_or_sacrifice(mana: &str) -> Ability {
    Ability::triggered(
        Trigger::your_upkeep(),
        vec![],
        unless_pays(
            PlayerRef::Controller,
            mana,
            Effect::sacrifice(Objects::This),
        ),
    )
}

/// "A snow land".
pub fn snow_land() -> ObjectFilter {
    ObjectFilter::permanent()
        .with_type(CardType::Land)
        .supertype(Supertype::Snow)
}

/// "A snow Swamp" (or another land type).
pub fn snow(land_type: &str) -> ObjectFilter {
    ObjectFilter::permanent()
        .subtype(land_type)
        .supertype(Supertype::Snow)
}

/// "[Permanents] don't untap during their controllers' untap steps" (rule
/// 502.3).
pub fn doesnt_untap(filter: ObjectFilter) -> Ability {
    Ability::Static(StaticAbility::Restriction {
        filter,
        restriction: Restriction::DoesntUntap,
    })
}

/// "[Permanents] become snow" or "are no longer snow" (rule 205.4b).
pub fn set_snow(snow: bool) -> CharacteristicChanges {
    if snow {
        CharacteristicChanges {
            add_supertypes: vec![Supertype::Snow],
            ..Default::default()
        }
    } else {
        CharacteristicChanges {
            lose_supertypes: vec![Supertype::Snow],
            ..Default::default()
        }
    }
}

/// "When [that creature] leaves the battlefield this turn, [effect]" (rule
/// 603.7a).
pub fn when_it_leaves_this_turn(it: Objects, effect: Effect) -> Effect {
    Effect::delayed(
        DelayedAt::LeavesBattlefield {
            target: it,
            to_graveyard: true,
            to_exile: true,
            elsewhere: true,
        },
        effect,
    )
    .this_turn()
}

/// "Activate no more than N times each turn" (rule 602.5b), as the ability's
/// condition.
pub fn activated_fewer_times_than(n: Amount) -> Condition {
    Condition::AmountAtLeast {
        amount: Amount::Minus(
            Box::new(n),
            Box::new(Amount::CountEvents {
                event: EventFilter::new(EventKind::AbilityActivated)
                    .with(EventPredicate::ThisAbility),
                window: Window::ThisTurn,
            }),
        ),
        n: 1,
    }
}

/// `ability`, an activated one, with "activate only if / during [...]".
pub fn only_if(ability: Ability, condition: Condition) -> Ability {
    let Ability::Activated(mut a) = ability else {
        panic!("only an activated ability has a condition to activate")
    };
    a.condition = Some(condition);
    Ability::Activated(a)
}

/// "You may [pay N life and] exile a [color] card from your hand rather than
/// pay this spell's mana cost" (rule 118.9).
pub fn pitch(color: Color, life: u32) -> Ability {
    let mut additional = vec![Cost::exile_cards(
        ObjectFilter::card_in_hand().you_own().color(color),
        1,
    )];
    if life > 0 {
        additional.insert(0, Cost::PayLife(life));
    }
    Ability::AlternativeCost {
        cost: ManaCost::default(),
        condition: None,
        additional,
        spend_only_mana_from: None,
    }
}

/// "If it's not your turn, you may exile a [color] card from your hand
/// rather than pay this spell's mana cost" (rule 118.9).
pub fn pitch_on_others_turns(color: Color) -> Ability {
    let mut ability = pitch(color, 0);
    if let Ability::AlternativeCost { condition, .. } = &mut ability {
        *condition = Some(Condition::Not(Box::new(Condition::YourTurn)));
    }
    ability
}

fn color_word(color: Color) -> &'static str {
    match color {
        Color::White => "white",
        Color::Blue => "blue",
        Color::Black => "black",
        Color::Red => "red",
        Color::Green => "green",
    }
}

/// A Scarab: "Enchant creature. Enchanted creature can't be blocked by
/// [color] creatures. Enchanted creature gets +2/+2 as long as an opponent
/// controls a [color] permanent."
pub fn scarab(id: OracleId, name: &str, color: Color) -> CardDefinition {
    CardDefinition::aura(id, name, "{W}", ObjectFilter::creature())
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached(),
            restriction: Restriction::CantBeBlockedBy(ObjectFilter::creature().color(color)),
        }))
        .with_ability(Ability::as_long_as(
            one_exists(ObjectFilter::permanent().color(color).opponent_controls()),
            StaticAbility::ModifyPowerToughness {
                filter: ObjectFilter::attached(),
                power: Amount::Fixed(2),
                toughness: Amount::Fixed(2),
            },
        ))
}

/// A Talisman: "Whenever a player casts a [color] spell, you may pay {3}. If
/// you do, untap target permanent."
pub fn talisman(id: OracleId, name: &str, color: Color) -> CardDefinition {
    CardDefinition::artifact(id, name, "{2}").with_ability(
        Ability::triggered(
            Trigger::casts(Who::Any, ObjectFilter::spell().color(color)),
            vec![TargetSpec::permanent()],
            may_pay("{3}", Effect::Untap(Objects::Target(0))),
        )
        .with_text(&format!(
            "Whenever a player casts a {} spell, you may pay {{3}}. If you do, untap target permanent.",
            color_word(color)
        )),
    )
}

/// A depletion dual land: "This land doesn't untap during your untap step if
/// it has a depletion counter on it. At the beginning of your upkeep, remove
/// a depletion counter from this land. {T}: Add [a] or [b]. Put a depletion
/// counter on this land."
pub fn depletion_dual(id: OracleId, name: &str, colors: [ManaType; 2]) -> CardDefinition {
    CardDefinition::land(id, name)
        .with_ability(doesnt_untap(
            ObjectFilter::attached_self().with_counter(named("depletion")),
        ))
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::RemoveCounters {
                    from: Objects::This,
                    counter: named("depletion"),
                    count: Amount::Fixed(1),
                },
            )
            .with_text(
                "At the beginning of your upkeep, remove a depletion counter from this land.",
            ),
        )
        .with_ability(mana_ability(
            vec![Cost::Tap],
            Effect::seq(vec![
                Effect::produce(ManaProduce::Choice {
                    options: colors.to_vec(),
                    count: 1,
                }),
                Effect::PutCounters {
                    on: Objects::This,
                    counter: named("depletion"),
                    count: Amount::Fixed(1),
                },
            ]),
        ))
}

/// A Homelands land: "{T}: Add {C}. {1}, {T}: Add [color]. {2}, {T}: Add [a]
/// or [b]."
pub fn homelands_land(
    id: OracleId,
    name: &str,
    color: ManaType,
    others: [ManaType; 2],
) -> CardDefinition {
    CardDefinition::land(id, name)
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(mana_ability(
            vec![mana("{1}"), Cost::Tap],
            Effect::produce(ManaProduce::Fixed(vec![color])),
        ))
        .with_ability(mana_ability(
            vec![mana("{2}"), Cost::Tap],
            Effect::produce(ManaProduce::Choice {
                options: others.to_vec(),
                count: 1,
            }),
        ))
}

/// "Tap enchanted [permanent]: [effect]. Activate only if enchanted
/// [permanent] is untapped" (rules 118.3, 602.2b).
pub fn tap_enchanted(targets: Vec<TargetSpec>, effect: Effect) -> Ability {
    Ability::activated(
        vec![Cost::tap_matching(
            ObjectFilter::attached().tapped(false),
            1,
        )],
        targets,
        effect,
    )
}

/// "Any player may activate this ability" (rule 602.1b).
pub fn by_any_player(ability: Ability) -> Ability {
    ability.activated_by(Activator::AnyPlayer)
}

/// "Prevent all combat damage that would be dealt this turn" (rules 615.1a,
/// 611.2c): creatures that arrive later are covered too.
pub fn prevent_all_combat_damage() -> Effect {
    Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::Prevent {
        combat: Some(true),
        to: None,
        to_player: None,
        from: None,
        amount: Default::default(),
        then: None,
    })])
}

/// "[Creatures] can't attack unless their controller sacrifices a land of
/// their choice for each [such] creature they control that's attacking"
/// (rule 508.1h: a cost that isn't mana).
pub fn attacking_costs_a_land(attackers: ObjectFilter) -> StaticAbility {
    StaticAbility::cost_to_attack(attackers, Who::Any, ManaCost::default())
        .or_planeswalkers()
        .with_other_costs(vec![Cost::SacrificeMatching(
            ObjectFilter::permanent().with_type(CardType::Land),
        )])
}

/// "You may put a [subtype] permanent card from your hand onto the
/// battlefield."
pub fn put_from_hand(subtype: &str) -> Effect {
    Effect::ChooseCards {
        chooser: PlayerRef::Controller,
        from: CardSource::HandOf(PlayerRef::Controller),
        filter: permanent_card(FilterZone::Hand).subtype(subtype),
        min: 0,
        max: 1,
        destination: CardDestination::Battlefield,
        rest: RestDestination::Stay,
        together: vec![],
    }
}

/// "[Player] may draw up to N cards" (rule 608.2d: how many is their
/// choice as this resolves).
pub fn may_draw_up_to(player: PlayerRef, n: i32) -> Effect {
    Effect::ForEachPlayer {
        players: player,
        effect: Box::new(Effect::ChosenBy {
            chooser: PlayerRef::ThatPlayer,
            effect: Box::new(Effect::ChoiceOf(
                (0..=n)
                    .map(|n| Effect::DrawCards {
                        player: PlayerRef::ThatPlayer,
                        count: Amount::Fixed(n),
                    })
                    .collect(),
            )),
        }),
    }
}

/// "Target opponent may draw a card", for the player target at `target`.
pub fn target_may_draw(target: usize) -> Effect {
    Effect::ChosenBy {
        chooser: PlayerRef::Target(target),
        effect: Box::new(Effect::Optional {
            effect: Box::new(Effect::DrawCards {
                player: PlayerRef::Target(target),
                count: Amount::Fixed(1),
            }),
        }),
    }
}

/// "If this card is in your graveyard with a creature card directly above
/// it" (rule 404.2: a graveyard is in order): a creature card above it with
/// just one card fewer above it than this one has.
pub fn creature_card_directly_above() -> Condition {
    let above = |of: Objects, cards: ObjectFilter| Amount::Quantity {
        of,
        what: Quantity::CardsAboveIt(cards),
    };
    let card = ObjectFilter::card_in_graveyard;
    let difference = Amount::Minus(
        Box::new(above(Objects::Affected, card())),
        Box::new(above(Objects::This, card())),
    );
    Condition::All(vec![
        Condition::this_card_in_your_graveyard(),
        Condition::AmountAtLeast {
            amount: above(
                Objects::This,
                card()
                    .with_type(CardType::Creature)
                    .amount_for_it_at_least(difference, -1),
            ),
            n: 1,
        },
    ])
}
