use crate::helpers::*;
use crate::ids::WAXING_MOON;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Waxing Moon: Transform up to one target Werewolf you control. Creatures you control gain trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(WAXING_MOON, "Waxing Moon", "{1}{G}").spell(
        vec![
            TargetSpec::object(ObjectFilter::permanent().subtype("Werewolf").you_control())
                .optional(),
        ],
        Effect::seq(vec![
            Effect::Transform(Objects::Target(0)),
            Effect::gain_keyword(Objects::Matching(creatures_you_control()), Keyword::Trample),
        ]),
    )
}
