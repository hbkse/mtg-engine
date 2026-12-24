use crate::helpers::*;
use crate::ids::AINOK_GUIDE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Ainok Guide: When this creature enters, choose one —
// • Put a +1/+1 counter on this creature.
// • Search your library for a basic land card, reveal it, then shuffle and put that card on top.
pub fn card() -> CardDefinition {
    CardDefinition::creature(AINOK_GUIDE, "Ainok Guide", "{1}{G}", &["Dog", "Scout"], 1, 1)
    .with_ability(
        Ability::triggered_modal(
            Trigger::this_enters(),
            None,
            vec![
                (vec![], plus_one_counter(Objects::This)),
                (
                    vec![],
                    Effect::search_library(
                        ObjectFilter::card_in_library().with_type(CardType::Land).supertype(Supertype::Basic),
                        1,
                        CardDestination::TopOfLibrary,
                    ),
                ),
            ],
            false,
        )
        .with_text("When this creature enters, choose one —\n• Put a +1/+1 counter on this creature.\n• Search your library for a basic land card, reveal it, then shuffle and put that card on top."),
    )
}
