use crate::helpers::*;
use crate::ids::RENEWED_SOLIDARITY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Renewed Solidarity: As this enchantment enters, choose a creature type.
// Creatures you control of the chosen type get +1/+0.
// At the beginning of your end step, for each token you control of the chosen type that entered this turn, create a token that's a copy of it.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(RENEWED_SOLIDARITY, "Renewed Solidarity", "{2}{W}")
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::CreatureType))
        .with_ability(Ability::anthem(
            ObjectFilter::creature().you_control().chosen_type(),
            1,
            0,
        ))
        .with_ability(
            Ability::triggered(
                Trigger::your_end_step(),
                vec![],
                // Rule 707.2: each token is copied as it is.
                token_copy(
                    Objects::Matching(
                        ObjectFilter::permanent()
                            .token(true)
                            .you_control()
                            .chosen_type()
                            .entered_zone_this_turn(),
                    ),
                    CopyExceptions::default(),
                ),
            )
            .with_text("At the beginning of your end step, for each token you control of the chosen type that entered this turn, create a token that's a copy of it."),
        )
}
