use crate::helpers::*;
use crate::ids::IDOLIZED;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Idolized: Enchant creature
// Enchanted creature has "Whenever this creature attacks alone, it gets +X/+X until end of turn, where X is the number of nonland permanents you control."
pub fn card() -> CardDefinition {
    CardDefinition::aura(IDOLIZED, "Idolized", "{1}{W}", ObjectFilter::creature()).with_ability(
        Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(
                Ability::triggered(
                    Trigger::attacks_alone(ObjectFilter::attached_self()),
                    vec![],
                    Effect::Pump {
                        what: Objects::This,
                        power: count(nonland_permanent().you_control()),
                        toughness: count(nonland_permanent().you_control()),
                    },
                )
                .with_text("Whenever this creature attacks alone, it gets +X/+X until end of turn, where X is the number of nonland permanents you control."),
            ),
        }),
    )
}
