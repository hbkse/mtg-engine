use crate::helpers::*;
use crate::ids::KAMI_OF_INDUSTRY;
use mtg_engine_core::ability::{Ability, Keyword::Haste, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Kami of Industry: When this creature enters, return target artifact card with mana value 3 or less from your graveyard to the battlefield. It gains haste. Sacrifice it at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(KAMI_OF_INDUSTRY, "Kami of Industry", "{4}{R}", &["Spirit"], 3, 6)
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(
                    ObjectFilter::card_in_graveyard()
                        .with_type(CardType::Artifact)
                        .you_control()
                        .max_mana_value(3),
                )],
                Effect::seq(vec![
                    Effect::PutOntoBattlefield {
                        what: Objects::Target(0),
                        owner_controls: false,
                        tapped: false,
                        counters: vec![],
                        under: None,
                        attached_to: None,
                    }.named("entered"),
                    gains_keyword_indefinitely(Objects::named("entered"), Haste),
                    at_next_end_step(Effect::sacrifice(Objects::named("entered"))),
                ]),
            )
            .with_text("When this creature enters, return target artifact card with mana value 3 or less from your graveyard to the battlefield. It gains haste. Sacrifice it at the beginning of the next end step."),
        )
}
