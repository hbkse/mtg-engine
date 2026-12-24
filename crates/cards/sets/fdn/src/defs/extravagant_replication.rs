use crate::ids::EXTRAVAGANT_REPLICATION;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Extravagant Replication: At the beginning of your upkeep, create a token that's a copy of another target nonland permanent you control.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(
        EXTRAVAGANT_REPLICATION,
        "Extravagant Replication",
        "{4}{U}{U}",
    )
    .with_ability(Ability::triggered(
        Trigger::your_upkeep(),
        vec![TargetSpec::object(
            ObjectFilter::permanent()
                .not_type(Land)
                .you_control()
                .other(),
        )],
        Effect::CreateTokenCopies {
            attached_to: None,
            tapped: false,
            of: Objects::Target(0),
            count: Amount::Fixed(1),
            extra: vec![],
            extra_subtypes: vec![],
            player: None,
            except: Default::default(),
},
    ).with_text("At the beginning of your upkeep, create a token that's a copy of another target nonland permanent you control."))
}
