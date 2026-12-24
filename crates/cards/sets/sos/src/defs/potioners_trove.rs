use crate::helpers::*;
use crate::ids::POTIONERS_TROVE;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::mana::ManaType::*;

// Potioner's Trove: {T}: Add one mana of any color.
// {T}: You gain 2 life. Activate only if you've cast an instant or sorcery spell this turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(POTIONERS_TROVE, "Potioner's Trove", "{3}")
        .with_ability(Ability::tap_for_mana_of_choice(&[White, Blue, Black, Red, Green]))
        .with_ability(
            Ability::Activated(ActivatedAbility {
                condition: Some(Condition::happened_this_turn(EventFilter::cast(
                    Who::You,
                    instant_or_sorcery_spell(),
                ))),
                ..ActivatedAbility::new(vec![Cost::Tap], vec![], Effect::gain_life(2))
            })
            .with_text("{T}: You gain 2 life. Activate only if you've cast an instant or sorcery spell this turn."),
        )
}
