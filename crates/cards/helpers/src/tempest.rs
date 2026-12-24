//! Builders the Tempest and Urza block cards share.

use mtg_engine_core::ability::{
    Ability, ActivatedAbility, Cost, Evasion, Restriction, StaticAbility, Trigger, Who,
};
use mtg_engine_core::effect::{
    Amount, Condition, DamageShield, DamageTo, Effect, ManaProduce, Objects, PlayerRef, Quantity,
};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetFilter, TargetSpec};
use mtg_engine_core::turn::Step;

use crate::{cost, creatures_you_control, mana, mana_ability, plus_counter};

/// A Licid's first ability: "`activate`, {T}: This creature loses this
/// ability and becomes an Aura enchantment with enchant creature. Attach it
/// to target creature. You may pay `end` to end this effect."
pub fn licid(activate: &str, end: &str) -> Ability {
    Ability::activated(
        vec![mana(activate), Cost::Tap],
        vec![TargetSpec::creature()],
        Effect::become_aura_until_paid(cost(end)),
    )
    .with_text(&format!(
        "{activate}, {{T}}: This creature loses this ability and becomes an Aura enchantment with \
         enchant creature. Attach it to target creature. You may pay {end} to end this effect."
    ))
}

/// "{T}: Add {A} or {B}. This land doesn't untap during your next untap
/// step." The second sentence is part of the mana ability (rule 605.3b).
pub fn slow_untap_land_mana(colors: [ManaType; 2]) -> Ability {
    mana_ability(
        vec![Cost::Tap],
        Effect::seq(vec![
            Effect::produce(ManaProduce::Choice {
                options: colors.to_vec(),
                count: 1,
            }),
            Effect::doesnt_untap_during_next_untap_step(Objects::This, Some(PlayerRef::Controller)),
        ]),
    )
}

/// "This creature can block creatures with shadow as though it had shadow."
/// (rules 509.1b, 702.28b)
pub fn blocks_as_though_it_had_shadow() -> Ability {
    Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::BlockAsThoughAttackersLacked(Evasion::Shadow),
    })
}

/// "Remove a +1/+1 counter from this creature", a Spike's cost.
pub fn remove_plus_one_counter() -> Cost {
    Cost::RemoveCounters {
        counter: CounterKind::PlusOnePlusOne,
        count: 1,
    }
}

/// A Spike's "{2}, Remove a +1/+1 counter from this creature: Put a +1/+1
/// counter on target creature."
pub fn spike_counter_move() -> Ability {
    Ability::activated(
        vec![mana("{2}"), remove_plus_one_counter()],
        vec![TargetSpec::creature()],
        plus_counter(0),
    )
    .with_text(
        "{2}, Remove a +1/+1 counter from this creature: Put a +1/+1 counter on target creature.",
    )
}

/// An en-Kor's "{0}: The next 1 damage that would be dealt to this creature
/// this turn is dealt to target creature you control instead." (rule 614.9)
pub fn en_kor_redirection() -> Ability {
    Ability::activated(
        vec![mana("{0}")],
        vec![TargetSpec::object(creatures_you_control())],
        DamageShield::to(DamageTo::Each(ObjectFilter::attached_self()))
            .next(Amount::Fixed(1))
            .redirect_to(DamageTo::Target(0))
            .effect(),
    )
    .with_text(
        "{0}: The next 1 damage that would be dealt to this creature this turn is dealt to target creature you control instead.",
    )
}

/// "All Slivers have [ability]": every Sliver permanent, whoever controls
/// it.
pub fn slivers_have(ability: Ability) -> Ability {
    Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::permanent().subtype("Sliver"),
        ability: Box::new(ability),
    })
}

/// "All Sliver creatures have [ability]".
pub fn sliver_creatures_have(ability: Ability) -> Ability {
    Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::creature().subtype("Sliver"),
        ability: Box::new(ability),
    })
}

/// An ability whose costs remove all `counter` counters from its source:
/// "removed this way" is `Amount::X`. "All" is fixed as it's activated,
/// before the costs are paid (rules 107.3c, 602.2b).
pub fn all_counters_ability(
    costs: Vec<Cost>,
    counter: CounterKind,
    targets: Vec<TargetSpec>,
    effect: Effect,
) -> Ability {
    Ability::Activated(ActivatedAbility {
        x_is: Some(Amount::Quantity {
            of: Objects::This,
            what: Quantity::Counters(counter),
        }),
        ..ActivatedAbility::new(costs, targets, effect)
    })
}

/// An Exodus Oath: "At the beginning of each player's upkeep, that player
/// chooses target player who [has `more`, more than the `less` they have] and
/// is their opponent. The first player [does `effect`]." `more` is counted
/// with "that player" the target, `less` with the active player's; the
/// "first player" is `PlayerRef::Triggering`, who chooses the target and
/// makes the effect's choices (rule 603.3d). The comparison is part of the
/// target's requirement, so it's checked again on resolution (608.2b); no
/// player has more than themselves, so it alone makes the target an opponent.
pub fn oath(text: &str, more: Amount, less: Amount, effect: Effect) -> Ability {
    Ability::triggered(
        Trigger::step_begins(Step::Upkeep, Who::Any),
        vec![TargetSpec::with_filter(TargetFilter::PlayerWhere {
            who: ControllerFilter::Any,
            condition: Box::new(Condition::AmountAtLeast {
                amount: Amount::Minus(Box::new(more), Box::new(less)),
                n: 1,
            }),
            only_as_chosen: false,
        })],
        Effect::ChosenBy {
            chooser: PlayerRef::Triggering,
            effect: Box::new(effect),
        },
    )
    .targets_chosen_by(PlayerRef::ActivePlayer)
    .with_text(text)
}
