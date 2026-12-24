use crate::helpers::*;
use crate::ids::EXTERMINATOR_MAGMARCH;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, FilterZone, ObjectFilter, Predicate};

// Exterminator Magmarch: Whenever you cast an instant or sorcery spell that targets only a single nonland permanent an opponent controls, if another opponent controls one or more nonland permanents that spell could target, choose one of those permanents. Copy that spell. The copy targets the chosen permanent.
// {1}{B}: Regenerate this creature.
pub fn card() -> CardDefinition {
    let opponents_nonland = || nonland_permanent().controlled_by(ControllerFilter::Opponent);
    // Rules 115.1 / 707.10e: a permanent the spell could target whose
    // controller isn't the one of the permanent it targets. With one
    // opponent there is none, so the ability never triggers (603.4).
    let could_target = || {
        opponents_nonland()
            .could_be_targeted_by(
                ObjectFilter::in_zone(FilterZone::Stack).with(Predicate::Is(Objects::Triggering)),
            )
            .with(Predicate::Not(Box::new(Predicate::ControllerControls(
                Box::new(
                    ObjectFilter::permanent().with(Predicate::TargetedBy(Objects::Triggering)),
                ),
            ))))
    };
    CardDefinition::creature(
        EXTERMINATOR_MAGMARCH,
        "Exterminator Magmarch",
        "{2}{B}{R}",
        &["Phyrexian", "Construct"],
        5,
        3,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::triggered_if(
            // Rule 115.9c: it targets only that permanent.
            Trigger::casts(
                Who::You,
                instant_or_sorcery_spell().targets_only(opponents_nonland()),
            ),
            Condition::AmountAtLeast {
                amount: count(could_target()),
                n: 1,
            },
            vec![],
            Effect::seq(vec![
                Effect::choose_objects(PlayerRef::Controller, could_target(), 1).named("chosen"),
                Effect::copy_spell_targeting(Objects::Triggering, Objects::named("chosen")),
            ]),
        )
        .with_text("Whenever you cast an instant or sorcery spell that targets only a single nonland permanent an opponent controls, if another opponent controls one or more nonland permanents that spell could target, choose one of those permanents. Copy that spell. The copy targets the chosen permanent."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{B}")],
            vec![],
            Effect::regenerate(Objects::This),
        )
        .with_text("{1}{B}: Regenerate this creature."),
    )
}
