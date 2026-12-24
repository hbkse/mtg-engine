use crate::helpers::*;
use crate::ids::UTHROS_RESEARCH_CRAFT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Uthros Research Craft: Station (Tap another creature you control: Put charge counters equal to its power on this Spacecraft. Station only as a sorcery. It's an artifact creature at 12+.)
// 3+ | Whenever you cast an artifact spell, draw a card. Put a charge counter on this Spacecraft.
// 12+ | Flying
// This Spacecraft gets +1/+0 for each artifact you control.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(UTHROS_RESEARCH_CRAFT, "Uthros Research Craft", "{2}{U}")
        .with_subtypes(&["Spacecraft"])
        .with_pt(0, 8)
        .with_ability(Ability::station())
        .station_symbol(
            3,
            vec![Ability::triggered(
                Trigger::you_cast(ObjectFilter::spell().with_type(CardType::Artifact)),
                vec![],
                Effect::seq(vec![
                    Effect::draw(1),
                    put_counters(Objects::This, named("charge"), 1),
                ]),
            )
            .with_text("Whenever you cast an artifact spell, draw a card. Put a charge counter on this Spacecraft.")],
            false,
        )
        .station_symbol(
            12,
            vec![
                Ability::Keyword(Keyword::Flying),
                Ability::Static(StaticAbility::ModifyPowerToughness {
                    filter: ObjectFilter::attached_self(),
                    power: artifacts_you_control(),
                    toughness: Amount::Fixed(0),
                }),
            ],
            true,
        )
}
