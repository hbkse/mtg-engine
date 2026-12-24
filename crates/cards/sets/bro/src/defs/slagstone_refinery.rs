use crate::helpers::*;
use crate::ids::SLAGSTONE_REFINERY;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Slagstone Refinery: Whenever this artifact or another nontoken artifact you control is put into a graveyard from the battlefield or is put into exile from the battlefield, create a tapped Powerstone token. (It's an artifact with "{T}: Add {C}. This mana can't be spent to cast a nonartifact spell.")
pub fn card() -> CardDefinition {
    // Judged as it last existed on the battlefield (rule 603.10a).
    let artifact = || {
        ObjectFilter::permanent().any_of(vec![
            ObjectFilter::attached_self(),
            ObjectFilter::permanent()
                .with_type(CardType::Artifact)
                .token(false)
                .you_control()
                .other(),
        ])
    };
    CardDefinition::artifact(SLAGSTONE_REFINERY, "Slagstone Refinery", "{4}").with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::On(EventFilter::leaves_battlefield(artifact()).to(FilterZone::Graveyard)),
                Trigger::On(EventFilter::leaves_battlefield(artifact()).to(FilterZone::Exile)),
            ]),
            vec![],
            create_powerstones(1),
        )
        .with_text("Whenever this artifact or another nontoken artifact you control is put into a graveyard from the battlefield or is put into exile from the battlefield, create a tapped Powerstone token."),
    )
}
