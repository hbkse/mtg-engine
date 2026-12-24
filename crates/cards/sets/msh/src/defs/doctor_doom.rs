use crate::helpers::*;
use crate::ids::DOCTOR_DOOM;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Doctor Doom: When Doctor Doom enters, create two 3/3 colorless Robot Villain artifact creature tokens named Doombot.
// As long as you control an artifact creature or a Plan, Doctor Doom has indestructible.
// At the beginning of your end step, you draw a card and lose 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DOCTOR_DOOM,
        "Doctor Doom",
        "{4}{B}{B}",
        &["Human", "Scientist", "Villain"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::when_enters(Effect::create_tokens(token("msh", token_ids::DOOMBOT), 2))
            .with_text("When Doctor Doom enters, create two 3/3 colorless Robot Villain artifact creature tokens named Doombot."),
    )
    .with_ability(Ability::as_long_as(
        control_at_least(
            ObjectFilter::permanent().any_of(vec![
                // Both types: `with_type` would widen the creature's list.
                ObjectFilter::creature().with(Predicate::Type(vec![CardType::Artifact])),
                ObjectFilter::permanent().subtype("Plan"),
            ]),
            1,
        ),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Indestructible)),
        },
    ))
    .with_ability(
        Ability::triggered(
            Trigger::your_end_step(),
            vec![],
            Effect::seq(vec![Effect::draw(1), lose(1, PlayerRef::Controller)]),
        )
        .with_text("At the beginning of your end step, you draw a card and lose 1 life."),
    )
}
