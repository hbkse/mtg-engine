use crate::helpers::*;
use crate::ids::TYPE_03_BORG_VESSEL;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Type-03 Borg Vessel: Artifact spells you cast cost {1} less to cast.
// Station (Tap another creature you control: Put charge counters equal to its power on this Spacecraft. Station only as a sorcery. It's an artifact creature at 7+.)
// 7+ | Flying
// Whenever you cast a spell, create a 1/1 colorless Borg artifact creature token.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(TYPE_03_BORG_VESSEL, "Type-03 Borg Vessel", "{3}{W}")
        .with_subtypes(&["Spacecraft"])
        .with_pt(5, 5)
        .with_ability(Ability::Static(StaticAbility::CostReduction {
            spells: ObjectFilter::spell().with_type(CardType::Artifact),
            amount: 1,
            per: None,
        }))
        .with_ability(Ability::station())
        .station_symbol(
            7,
            vec![
                Ability::Keyword(Keyword::Flying),
                Ability::triggered(
                    Trigger::you_cast(ObjectFilter::spell()),
                    vec![],
                    Effect::create_tokens(token("trc", token_ids::BORG), 1),
                )
                .with_text("Whenever you cast a spell, create a 1/1 colorless Borg artifact creature token."),
            ],
            true,
        )
}
