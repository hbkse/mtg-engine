use crate::helpers::*;
use crate::ids::DESERTS_HOLD;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Desert's Hold: Enchant creature
// When this Aura enters, if you control a Desert or there is a Desert card in your graveyard, you gain 3 life.
// Enchanted creature can't attack or block, and its activated abilities can't be activated.
pub fn card() -> CardDefinition {
    CardDefinition::aura(DESERTS_HOLD, "Desert's Hold", "{2}{W}", ObjectFilter::creature())
        .with_ability(
            Ability::triggered_if(
                Trigger::this_enters(),
                Condition::Any(vec![
        control_at_least(ObjectFilter::permanent().subtype("Desert"), 1),
        Condition::AmountAtLeast {
            amount: count(ObjectFilter::card_in_graveyard().you_own().subtype("Desert")),
            n: 1,
        },
    ]),
                vec![],
                Effect::gain_life(3),
            )
            .with_text("When this Aura enters, if you control a Desert or there is a Desert card in your graveyard, you gain 3 life."),
        )
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached(),
            restriction: Restriction::CantAttackOrBlock,
        }))
        .with_ability(Ability::Static(StaticAbility::cant_be_activated(
            ObjectFilter::attached(),
        )))
}
