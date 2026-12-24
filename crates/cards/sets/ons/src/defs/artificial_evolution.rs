use crate::ids::ARTIFICIAL_EVOLUTION;
use mtg_engine_core::card::CardDefinition;

// Artificial Evolution: Change the text of target spell or permanent by replacing all instances of one creature type with another. The new creature type can't be Wall. (This effect lasts indefinitely.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(ARTIFICIAL_EVOLUTION, "Artificial Evolution", "{U}").spell(
        vec![mtg_engine_core::target::TargetSpec::object(
            mtg_engine_core::target::ObjectFilter::in_zone(
                mtg_engine_core::target::FilterZone::Any,
            )
            .any_of(vec![
                mtg_engine_core::target::ObjectFilter::permanent(),
                mtg_engine_core::target::ObjectFilter::spell(),
            ]),
        )],
        // Rules 612.1 / 612.2a.
        mtg_engine_core::effect::Effect::ChangeCreatureTypeText {
            what: mtg_engine_core::effect::Objects::Target(0),
            not_to: vec!["Wall".into()],
            to: None,
        },
    )
}
