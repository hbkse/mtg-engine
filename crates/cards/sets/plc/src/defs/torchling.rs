use crate::helpers::*;
use crate::ids::TORCHLING;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Torchling: {R}: Untap this creature.
// {R}: Target creature blocks this creature this turn if able.
// {R}: Change the target of target spell that targets only this creature.
// {1}: This creature gets +1/-1 until end of turn.
// {1}: This creature gets -1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TORCHLING, "Torchling", "{3}{R}{R}", &["Shapeshifter"], 3, 3)
        .with_ability(
            Ability::activated(vec![mana("{R}")], vec![], Effect::Untap(Objects::This))
                .with_text("{R}: Untap this creature."),
        )
        .with_ability(
            // Rule 509.1c.
            Ability::activated(
                vec![mana("{R}")],
                vec![TargetSpec::creature()],
                Effect::must_block(Objects::Target(0), Objects::This),
            )
            .with_text("{R}: Target creature blocks this creature this turn if able."),
        )
        .with_ability(
            // Rule 115.7: a spell that targets only this creature.
            Ability::activated(
                vec![mana("{R}")],
                vec![TargetSpec::object(
                    ObjectFilter::spell().targets_only(ObjectFilter::attached_self()),
                )],
                Effect::change_target(0),
            )
            .with_text("{R}: Change the target of target spell that targets only this creature."),
        )
        .with_ability(
            Ability::activated(vec![mana("{1}")], vec![], Effect::pump_self(1, -1))
                .with_text("{1}: This creature gets +1/-1 until end of turn."),
        )
        .with_ability(
            Ability::activated(vec![mana("{1}")], vec![], Effect::pump_self(-1, 1))
                .with_text("{1}: This creature gets -1/+1 until end of turn."),
        )
}
