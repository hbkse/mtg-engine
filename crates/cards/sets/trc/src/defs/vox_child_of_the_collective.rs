use crate::ids::VOX_CHILD_OF_THE_COLLECTIVE;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, Predicate};
use mtg_engine_core::turn::Step;

// Võx, Child of the Collective: When Võx enters and at the beginning of your first main phase, the next artifact creature spell and the next Spacecraft spell you cast this turn have undaunted. (They cost {1} less to cast for each opponent.)
pub fn card() -> CardDefinition {
    // Rule 611.2f: from when the spell is put on the stack.
    let undaunted = |spells| Effect::NextSpellThisTurn {
        spells,
        ability: Box::new(Ability::undaunted()),
    };
    CardDefinition::creature(
        VOX_CHILD_OF_THE_COLLECTIVE,
        "Võx, Child of the Collective",
        "{4}{U}",
        &["Borg"],
        3,
        3,
    )
    .legendary()
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::this_enters(),
                Trigger::step_begins(Step::PrecombatMain, Who::You),
            ]),
            vec![],
            Effect::seq(vec![
                undaunted(
                    ObjectFilter::spell()
                        .with_type(CardType::Creature)
                        .with(Predicate::Type(vec![CardType::Artifact])),
                ),
                undaunted(ObjectFilter::spell().subtype("Spacecraft")),
            ]),
        )
        .with_text("When Võx enters and at the beginning of your first main phase, the next artifact creature spell and the next Spacecraft spell you cast this turn have undaunted."),
    )
}
