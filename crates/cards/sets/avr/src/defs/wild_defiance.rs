use crate::helpers::*;
use crate::ids::WILD_DEFIANCE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::target::*;

// Wild Defiance: Whenever a creature you control becomes the target of an instant or sorcery spell, that creature gets +3/+3 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(WILD_DEFIANCE, "Wild Defiance", "{2}{G}").with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::Targeted)
                    .object(ObjectFilter::creature().you_control())
                    .source(instant_or_sorcery_spell()),
            ),
            vec![],
            Effect::Pump {
                what: Objects::TriggeringOther,
                power: Amount::Fixed(3),
                toughness: Amount::Fixed(3),
            },
        )
        .with_text("Whenever a creature you control becomes the target of an instant or sorcery spell, that creature gets +3/+3 until end of turn."),
    )
}
