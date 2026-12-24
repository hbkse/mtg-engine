use crate::helpers::*;
use crate::ids::DOCENT_OF_PERFECTION_FINAL_ITERATION;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Docent of Perfection: Flying
// Whenever you cast an instant or sorcery spell, create a 1/1 blue Human Wizard creature token. Then if you control three or more Wizards, transform this creature.
// // Final Iteration: Flying
// Wizards you control get +2/+1 and have flying.
// Whenever you cast an instant or sorcery spell, create a 1/1 blue Human Wizard creature token.
pub fn card() -> CardDefinition {
    let wizards = || ObjectFilter::permanent().subtype("Wizard").you_control();
    let make_wizard = || Effect::create_tokens(token("emn", token_ids::HUMAN_WIZARD), 1);
    let final_iteration = CardDefinition::creature(
        DOCENT_OF_PERFECTION_FINAL_ITERATION,
        "Final Iteration",
        "",
        &["Eldrazi", "Insect"],
        6,
        5,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: wizards(),
        power: Amount::Fixed(2),
        toughness: Amount::Fixed(1),
    }))
    .with_ability(Ability::grant(wizards(), Keyword::Flying))
    .with_ability(
        Ability::triggered(you_cast_instant_or_sorcery(), vec![], make_wizard())
            .with_text("Whenever you cast an instant or sorcery spell, create a 1/1 blue Human Wizard creature token."),
    );
    CardDefinition::creature(
        DOCENT_OF_PERFECTION_FINAL_ITERATION,
        "Docent of Perfection",
        "{3}{U}{U}",
        &["Insect", "Horror"],
        5,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            you_cast_instant_or_sorcery(),
            vec![],
            Effect::seq(vec![
                make_wizard(),
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: count(wizards()),
                        n: 3,
                    },
                    Effect::Transform(Objects::This),
                ),
            ]),
        )
        .with_text("Whenever you cast an instant or sorcery spell, create a 1/1 blue Human Wizard creature token. Then if you control three or more Wizards, transform this creature."),
    )
    .with_back_face(final_iteration)
}
