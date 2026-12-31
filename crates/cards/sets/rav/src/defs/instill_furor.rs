use crate::ids::INSTILL_FUROR;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Instill Furor: Enchant creature
// Enchanted creature has "At the beginning of your end step, sacrifice this creature unless it attacked this turn."
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        INSTILL_FUROR,
        "Instill Furor",
        "{1}{R}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(
            // "Your" is the creature's controller.
            // "Unless" is asked as it resolves; it triggers either way.
            Ability::triggered(
                Trigger::your_end_step(),
                vec![],
                Effect::when(
                    Condition::Not(Box::new(Condition::Matches {
                        what: Objects::This,
                        filter: ObjectFilter::creature().attacked_this_turn(),
                    })),
                    Effect::Sacrifice {
                        what: Objects::This,
                        player: None,
                    },
                ),
            )
            .with_text("At the beginning of your end step, sacrifice this creature unless it attacked this turn."),
        ),
    }))
}
