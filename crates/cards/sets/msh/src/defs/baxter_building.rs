use crate::helpers::*;
use crate::ids::BAXTER_BUILDING;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, ManaProduce};
use mtg_engine_core::mana::ManaType::*;
use mtg_engine_core::target::ObjectFilter;

// Baxter Building: {T}: Add {C}.
// {4}, {T}: Add four mana in any combination of colors.
// {4}, {T}: Draw a card. Activate only if you control a creature with toughness 4 or greater.
pub fn card() -> CardDefinition {
    CardDefinition::land(BAXTER_BUILDING, "Baxter Building")
        .with_ability(Ability::tap_for_mana(Colorless))
        .with_ability(mana_ability(
            vec![mana("{4}"), Cost::Tap],
            Effect::produce(ManaProduce::any_combination(Amount::Fixed(4))),
        ))
        .with_ability(
            Ability::Activated(ActivatedAbility {
                // Rule 602.5b: a restriction on when it can be activated.
                condition: Some(control_at_least(
                    ObjectFilter::creature().you_control().min_toughness(4),
                    1,
                )),
                ..ActivatedAbility::new(vec![mana("{4}"), Cost::Tap], vec![], Effect::draw(1))
            })
            .with_text("{4}, {T}: Draw a card. Activate only if you control a creature with toughness 4 or greater."),
        )
}
