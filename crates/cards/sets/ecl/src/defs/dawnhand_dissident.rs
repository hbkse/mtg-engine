use crate::helpers::*;
use crate::ids::DAWNHAND_DISSIDENT;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Dawnhand Dissident: {T}, Blight 1: Surveil 1.
// {T}, Blight 2: Exile target card from a graveyard.
// During your turn, you may cast creature spells from among cards you own exiled with this creature by removing three counters from among creatures you control in addition to paying their other costs.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DAWNHAND_DISSIDENT,
        "Dawnhand Dissident",
        "{B}",
        &["Elf", "Warlock"],
        1,
        2,
    )
    .with_ability(
        Ability::activated(vec![Cost::Tap, Cost::blight(1)], vec![], Effect::surveil(1))
            .with_text("{T}, Blight 1: Surveil 1."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap, Cost::blight(2)],
            vec![TargetSpec::object(ObjectFilter::card_in_graveyard())],
            // Rule 607.2a: exiled "with" it, for the casting permission.
            Effect::ExileWithSource(Objects::Target(0)),
        )
        .with_text("{T}, Blight 2: Exile target card from a graveyard."),
    )
    // Rules 601.2b, 601.2f-h: removing the counters is an additional cost.
    .with_ability(Ability::Static(StaticAbility::MayPlay {
        exiled_instead_of_graveyard: false,
        filter: ObjectFilter::card_in_exile()
            .you_own()
            .with_type(CardType::Creature)
            .exiled_with_source(),
        cast_only: true,
        free: false,
        once_per_type: false,
        condition: Some(Condition::YourTurn),
        additional_costs: vec![Cost::remove_counters_from(creatures_you_control(), None, 3)],
        life_for_mana_value: false,
    }))
}
