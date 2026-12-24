use crate::helpers::*;
use crate::ids::VOLRATHS_LABORATORY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Volrath's Laboratory: As this artifact enters, choose a color and a creature type.
// {5}, {T}: Create a 2/2 creature token of the chosen color and type.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(VOLRATHS_LABORATORY, "Volrath's Laboratory", "{5}")
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::Color))
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::CreatureType))
        .with_ability(
            Ability::activated(
                vec![mana("{5}"), Cost::Tap],
                vec![],
                Effect::sized_tokens_of_chosen_color_and_type(Amount::Fixed(1), Amount::Fixed(2)),
            )
            .with_text("{5}, {T}: Create a 2/2 creature token of the chosen color and type."),
        )
}
