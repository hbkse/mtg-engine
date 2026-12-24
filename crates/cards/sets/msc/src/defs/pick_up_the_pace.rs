use crate::helpers::*;
use crate::ids::PICK_UP_THE_PACE;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Pick Up the Pace: Whenever a creature you control that entered this turn attacks, exile the top card of your library.
// You may play cards exiled with this enchantment as long as you attacked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(PICK_UP_THE_PACE, "Pick Up the Pace", "{1}{R}")
        .with_ability(
            Ability::triggered(
                Trigger::attacks(creatures_you_control().entered_zone_this_turn()),
                vec![],
                // Rule 607.2a: exiled with this enchantment.
                Effect::ExileWithSource(Objects::TopOfLibrary {
                    of: PlayerRef::Controller,
                    count: Box::new(Amount::Fixed(1)),
                }),
            )
            .with_text("Whenever a creature you control that entered this turn attacks, exile the top card of your library."),
        )
        .with_ability(Ability::Static(StaticAbility::MayPlay {
            filter: ObjectFilter::card_in_exile().exiled_with_source(),
            cast_only: false,
            free: false,
            once_per_type: false,
            condition: Some(Condition::you_attacked_this_turn()),
            additional_costs: vec![],
            life_for_mana_value: false,
            exiled_instead_of_graveyard: false,
        }))
}
