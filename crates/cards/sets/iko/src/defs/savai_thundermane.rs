use crate::helpers::*;
use crate::ids::SAVAI_THUNDERMANE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Savai Thundermane: Whenever you cycle a card, you may pay {2}. When you do, this creature deals 2 damage to target creature and you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SAVAI_THUNDERMANE, "Savai Thundermane", "{R}{W}", &["Elemental", "Cat"], 3, 2)
    .with_ability(Ability::triggered(
        you_cycle(),
        vec![],
        Effect::PayOrElse {
            payer: PlayerRef::Controller,
            cost: ResolutionCost::Mana {
                mana: cost("{2}"),
                life: 0,
            },
            then: Some(Box::new(Effect::ReflexiveTrigger {
                targets: vec![TargetSpec::creature()],
                effect: Box::new(Effect::seq(vec![Effect::damage(2, 0), Effect::gain_life(2)])),
            })),
            otherwise: None,
        },
    )
    .with_text("Whenever you cycle a card, you may pay {2}. When you do, this creature deals 2 damage to target creature and you gain 2 life."))
}
