use crate::helpers::*;
use crate::ids::PIT_OF_OFFERINGS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, ManaProduce, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Pit of Offerings: This land enters tapped.
// When this land enters, exile up to three target cards from graveyards.
// {T}: Add {C}.
// {T}: Add one mana of any of the exiled cards' colors.
pub fn card() -> CardDefinition {
    CardDefinition::land(PIT_OF_OFFERINGS, "Pit of Offerings")
        .with_subtypes(&["Cave"])
        .with_ability(Ability::enters_tapped())
        .with_ability(
            Ability::triggered(
                mtg_engine_core::ability::Trigger::this_enters(),
                vec![TargetSpec::object(ObjectFilter::card_in_graveyard()).up_to(Amount::Fixed(3))],
                // Rules 607.1 / 607.2a: exiled "with" this land, for its
                // mana ability's "the exiled cards".
                Effect::ExileWithSource(Objects::EachTarget),
            )
            .with_text("When this land enters, exile up to three target cards from graveyards."),
        )
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        // Rules 105.1 / 106.5: one mana of a color among them; none if
        // they're colorless or there are none.
        .with_ability(mana_ability(
            vec![Cost::Tap],
            Effect::produce(ManaProduce::any_combination_of_colors_of(
                Amount::Fixed(1),
                ObjectFilter::card_in_exile().exiled_with_source(),
            )),
        ))
}
