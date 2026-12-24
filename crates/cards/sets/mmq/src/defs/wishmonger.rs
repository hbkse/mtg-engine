use crate::helpers::*;
use crate::ids::WISHMONGER;
use mtg_engine_core::ability::{Ability, Activator};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Wishmonger: {2}: Target creature gains protection from the color of its controller's choice until end of turn. Any player may activate this ability.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WISHMONGER, "Wishmonger", "{3}{W}", &["Unicorn", "Monger"], 3, 3).with_ability(
        Ability::activated(
            vec![mana("{2}")],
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
        .activated_by(Activator::AnyPlayer)
        .with_text("{2}: Target creature gains protection from the color of its controller's choice until end of turn. Any player may activate this ability."),
    )
}
