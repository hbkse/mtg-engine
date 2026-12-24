use crate::helpers::*;
use crate::ids::BROWN_OUPHE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{
    ControllerFilter, FilterZone, ObjectFilter, TargetFilter, TargetSpec,
};

// Brown Ouphe: {1}{G}, {T}: Counter target activated ability from an artifact source. (Mana abilities can't be targeted.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(BROWN_OUPHE, "Brown Ouphe", "{G}", &["Ouphe"], 1, 1).with_ability(
        Ability::activated(
            vec![mana("{1}{G}"), Cost::Tap],
            vec![TargetSpec::with_filter(
                TargetFilter::stack_ability(ControllerFilter::Any)
                    .activated_only()
                    .from_source(
                        ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Artifact),
                    ),
            )],
            Effect::counter(0),
        )
        .with_text("{1}{G}, {T}: Counter target activated ability from an artifact source."),
    )
}
