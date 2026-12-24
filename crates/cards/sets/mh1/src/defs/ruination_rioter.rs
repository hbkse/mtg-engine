use crate::helpers::*;
use crate::ids::RUINATION_RIOTER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Ruination Rioter: When this creature dies, you may have it deal damage to any target equal to the number of land cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(RUINATION_RIOTER, "Ruination Rioter", "{R}{G}", &["Human", "Berserker"], 2, 2).with_ability(
    Ability::triggered(
        Trigger::this_dies(),
        vec![TargetSpec::any_target()],
        Effect::Optional {
            effect: Box::new(Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: count(ObjectFilter::card_in_graveyard().you_own().with_type(CardType::Land)),
            }),
        },
    )
    .with_text("When this creature dies, you may have it deal damage to any target equal to the number of land cards in your graveyard."),
)
}
