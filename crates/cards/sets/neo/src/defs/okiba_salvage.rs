use crate::helpers::*;
use crate::ids::OKIBA_SALVAGE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Okiba Salvage: Return target creature or Vehicle card from your graveyard to the battlefield. Then put two +1/+1 counters on that permanent if you control an artifact and an enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(OKIBA_SALVAGE, "Okiba Salvage", "{4}{B}").spell(
        vec![TargetSpec::object(
            creature_or_vehicle_card(FilterZone::Graveyard).you_control(),
        )],
        Effect::seq(vec![
            Effect::PutOntoBattlefield {
                what: Objects::Target(0),
                owner_controls: false,
                under: None,
                attached_to: None,
                tapped: false,
                counters: vec![],
            }
            .named("entered"),
            // "Then": judged after the card has returned.
            Effect::when(
                Condition::All(vec![
                    control_at_least(ObjectFilter::permanent().with_type(CardType::Artifact), 1),
                    control_at_least(
                        ObjectFilter::permanent().with_type(CardType::Enchantment),
                        1,
                    ),
                ]),
                plus_one(Objects::named("entered"), 2),
            ),
        ]),
    )
}
