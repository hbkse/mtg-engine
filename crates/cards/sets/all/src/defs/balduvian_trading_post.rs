use crate::helpers::*;
use crate::ids::BALDUVIAN_TRADING_POST;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::*;

// Balduvian Trading Post: If this land would enter, sacrifice an untapped Mountain instead. If you do, put this land onto the battlefield. If you don't, put it into its owner's graveyard.
// {T}: Add {C}{R}.
// {1}, {T}: This land deals 1 damage to target attacking creature.
pub fn card() -> CardDefinition {
    CardDefinition::land(BALDUVIAN_TRADING_POST, "Balduvian Trading Post")
        .with_ability(Ability::enters_only_if_you_sacrifice(
            ObjectFilter::permanent().subtype("Mountain").tapped(false),
            1,
        ))
        .with_ability(mana_ability(
            vec![Cost::Tap],
            Effect::produce(ManaProduce::Fixed(vec![ManaType::Colorless, ManaType::Red])),
        ))
        .with_ability(
            Ability::activated(
                vec![mana("{1}"), Cost::Tap],
                vec![TargetSpec::object(ObjectFilter::creature().attacking())],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: Amount::Fixed(1),
                },
            )
            .with_text("{1}, {T}: This land deals 1 damage to target attacking creature."),
        )
}
