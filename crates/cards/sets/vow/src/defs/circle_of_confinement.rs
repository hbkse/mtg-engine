use crate::helpers::*;
use crate::ids::CIRCLE_OF_CONFINEMENT;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, SharedQuality, TargetSpec};

// Circle of Confinement: When this enchantment enters, exile target creature an opponent controls with mana value 3 or less until this enchantment leaves the battlefield.
// Whenever an opponent casts a Vampire spell with the same name as a card exiled with this enchantment, you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(CIRCLE_OF_CONFINEMENT, "Circle of Confinement", "{1}{W}")
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(opponents_creature().max_mana_value(3))],
                Effect::Exile {
                    what: Objects::Target(0),
                    until_source_leaves: true,
                },
            )
            .with_text("When this enchantment enters, exile target creature an opponent controls with mana value 3 or less until this enchantment leaves the battlefield."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::casts(
                    Who::Opponent,
                    ObjectFilter::spell().subtype("Vampire").shares(
                        SharedQuality::Name,
                        ObjectFilter::card_in_exile().exiled_with_source(),
                    ),
                ),
                vec![],
                Effect::gain_life(2),
            )
            .with_text("Whenever an opponent casts a Vampire spell with the same name as a card exiled with this enchantment, you gain 2 life."),
        )
}
