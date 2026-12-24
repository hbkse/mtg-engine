use crate::helpers::*;
use crate::ids::DECLARATION_OF_NAUGHT;
use mtg_engine_core::ability::{Ability, EnterChoiceKind};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Declaration of Naught: As this enchantment enters, choose a card name.
// {U}: Counter target spell with the chosen name.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(DECLARATION_OF_NAUGHT, "Declaration of Naught", "{U}{U}")
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::CardName))
        .with_ability(
            Ability::activated(
                vec![mana("{U}")],
                vec![TargetSpec::object(ObjectFilter::spell().chosen_name())],
                Effect::counter(0),
            )
            .with_text("{U}: Counter target spell with the chosen name."),
        )
}
