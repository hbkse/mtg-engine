use crate::ids::SHUTTLE_ACE;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::target::ObjectFilter;

// Shuttle Ace: During your turn, this creature has flying.
// Whenever this creature becomes tapped, you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHUTTLE_ACE,
        "Shuttle Ace",
        "{4}{W}",
        &["Kelpien", "Pilot"],
        4,
        4,
    )
    .with_ability(Ability::as_long_as(
        Condition::YourTurn,
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Flying)),
        },
    ))
    .with_ability(
        Ability::triggered(
            Trigger::becomes_tapped(ObjectFilter::attached_self()),
            vec![],
            Effect::gain_life(2),
        )
        .with_text("Whenever this creature becomes tapped, you gain 2 life."),
    )
}
