use crate::helpers::*;
use crate::ids::EMERIA_THE_SKY_RUIN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::*;

// Emeria, the Sky Ruin: This land enters tapped.
// At the beginning of your upkeep, if you control seven or more Plains, you may return target creature card from your graveyard to the battlefield.
// {T}: Add {W}.
pub fn card() -> CardDefinition {
    CardDefinition::land(EMERIA_THE_SKY_RUIN, "Emeria, the Sky Ruin")
        .with_ability(Ability::enters_tapped())
        .with_ability(
            Ability::triggered_if(
                Trigger::your_upkeep(),
                Condition::AmountAtLeast {
                    amount: count(ObjectFilter::permanent().subtype("Plains").you_control()),
                    n: 7,
                },
                vec![TargetSpec::object(creature_card_in_your_graveyard())],
                Effect::Optional {
                    effect: Box::new(Effect::PutOntoBattlefield {
                        what: Objects::Target(0),
                        owner_controls: false,
                        tapped: false,
                        counters: vec![],
                        under: None,
                        attached_to: None,
                    }),
                },
            )
            .with_text("At the beginning of your upkeep, if you control seven or more Plains, you may return target creature card from your graveyard to the battlefield."),
        )
        .with_ability(Ability::tap_for_mana(ManaType::White))
}
