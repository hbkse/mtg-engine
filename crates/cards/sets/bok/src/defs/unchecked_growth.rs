use crate::ids::UNCHECKED_GROWTH;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Unchecked Growth: Target creature gets +4/+4 until end of turn. If it's a Spirit, it gains trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(UNCHECKED_GROWTH, "Unchecked Growth", "{2}{G}")
        .with_subtypes(&["Arcane"])
        .spell(
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::pump(0, 4, 4),
                Effect::when(
                    Condition::Matches {
                        what: Objects::Target(0),
                        filter: ObjectFilter::permanent().subtype("Spirit"),
                    },
                    Effect::gain_keyword(Objects::Target(0), Keyword::Trample),
                ),
            ]),
        )
}
