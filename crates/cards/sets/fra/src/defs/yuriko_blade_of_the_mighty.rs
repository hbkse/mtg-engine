use crate::ids::YURIKO_BLADE_OF_THE_MIGHTY;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Yuriko, Blade of the Mighty: During combat, players can't cast spells or activate abilities that aren't mana abilities. Whenever a creature you control attacks a player alone, it gains double strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        YURIKO_BLADE_OF_THE_MIGHTY,
        "Yuriko, Blade of the Mighty",
        "{3}{W}",
        &["Human", "Samurai"],
        2,
        3,
    )
    .legendary()
    .with_ability(Ability::as_long_as(
        during_combat(),
        StaticAbility::CantCast {
            spells: ObjectFilter::spell(),
            casters: Who::Any,
        },
    ))
    .with_ability(Ability::as_long_as(
        during_combat(),
        StaticAbility::cant_be_activated(ObjectFilter::in_zone(FilterZone::Any))
            .except_mana_abilities(),
    ))
    .with_ability(
        // Rule 506.6.
        Ability::triggered(
            Trigger::AttacksPlayerAlone(ObjectFilter::creature().you_control()),
            vec![],
            Effect::gain_keyword(Objects::Triggering, DoubleStrike),
        )
        .with_text("Whenever a creature you control attacks a player alone, it gains double strike until end of turn."),
    )
}

/// "During combat".
fn during_combat() -> Condition {
    Condition::DuringCombat {
        before_blockers: false,
    }
}
