use crate::ids::DEMIGOD_OF_REVENGE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Demigod of Revenge: When you cast this spell, return all cards named Demigod of Revenge from your graveyard to the battlefield.
// Flying, haste
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEMIGOD_OF_REVENGE,
        "Demigod of Revenge",
        "{B/R}{B/R}{B/R}{B/R}{B/R}",
        &["Spirit", "Avatar"],
        5,
        4,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Haste])
    .with_ability(
        Ability::triggered(
            Trigger::you_cast_this_spell(),
            vec![],
            Effect::put_onto_battlefield(Objects::Matching(
                ObjectFilter::card_in_graveyard()
                    .you_control()
                    .named("Demigod of Revenge"),
            )),
        )
        .with_text("When you cast this spell, return all cards named Demigod of Revenge from your graveyard to the battlefield."),
    )
}
