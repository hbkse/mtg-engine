use crate::helpers::*;
use crate::ids::PALE_WAYFARER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Pale Wayfarer: {2}{W}{W}, {Q}: Target creature gains protection from the color of its controller's choice until end of turn. ({Q} is the untap symbol.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PALE_WAYFARER,
        "Pale Wayfarer",
        "{5}{W}{W}",
        &["Spirit", "Giant"],
        4,
        4,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{W}{W}"), Cost::Untap],
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                // Rule 608.2d: the target's controller chooses the color.
                Effect::ChosenBy {
                    chooser: PlayerRef::ControllerOfTarget(0),
                    effect: Box::new(Effect::ChooseColor),
                },
                Effect::gain_ability(
                    Objects::Target(0),
                    Ability::ProtectionFrom(ObjectFilter::in_zone(FilterZone::Any).chosen_color()),
                ),
            ]),
        )
        .with_text("{2}{W}{W}, {Q}: Target creature gains protection from the color of its controller's choice until end of turn."),
    )
}
