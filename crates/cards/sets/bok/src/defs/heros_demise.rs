use crate::ids::HEROS_DEMISE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::Supertype;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Hero's Demise: Destroy target legendary creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(HEROS_DEMISE, "Hero's Demise", "{1}{B}").spell(
        vec![TargetSpec::object(
            ObjectFilter::creature().supertype(Supertype::Legendary),
        )],
        Effect::Destroy(Objects::Target(0)),
    )
}
