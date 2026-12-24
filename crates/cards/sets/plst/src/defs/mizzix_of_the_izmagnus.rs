use crate::helpers::*;
use crate::ids::MIZZIX_OF_THE_IZMAGNUS;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::Predicate;

// Mizzix of the Izmagnus: Whenever you cast an instant or sorcery spell with mana value greater than the number of experience counters you have, you get an experience counter.
// Instant and sorcery spells you cast cost {1} less to cast for each experience counter you have.
pub fn card() -> CardDefinition {
    let experience = || Amount::experience(PlayerRef::Controller);
    CardDefinition::creature(MIZZIX_OF_THE_IZMAGNUS, "Mizzix of the Izmagnus", "{2}{U}{R}", &["Goblin", "Wizard"], 2, 2)
        .legendary()
        .with_ability(
            Ability::triggered(
                // "Greater than" the number: not "that number or less".
                Trigger::you_cast(instant_or_sorcery_spell().with(Predicate::Not(Box::new(
                    Predicate::ManaValueAmount {
                        min: None,
                        max: Some(Box::new(experience())),
                    },
                )))),
                vec![],
                Effect::experience(PlayerRef::Controller, 1),
            )
            .with_text("Whenever you cast an instant or sorcery spell with mana value greater than the number of experience counters you have, you get an experience counter."),
        )
        .with_ability(Ability::Static(StaticAbility::CostReductionBy {
            spells: instant_or_sorcery_spell(),
            amount: experience(),
        }))
}
