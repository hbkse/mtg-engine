use crate::helpers::*;
use crate::ids::HAVI_THE_ALL_FATHER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Havi, the All-Father: Havi has indestructible as long as there are four or more historic cards in your graveyard. (Artifacts, legendaries, and Sagas are historic.)
// Sage Project — Whenever Havi or another legendary creature you control dies, return target legendary creature card with lesser mana value from your graveyard to the battlefield tapped.
pub fn card() -> CardDefinition {
    CardDefinition::creature(HAVI_THE_ALL_FATHER, "Havi, the All-Father", "{3}{R}{G}{W}", &["God", "Warrior"], 6, 6)
        .legendary()
        .with_ability(self_static(
            Condition::AmountAtLeast {
                amount: count(ObjectFilter::card_in_graveyard().historic().you_own()),
                n: 4,
            },
            StaticAbility::GrantAbility {
                filter: ObjectFilter::attached_self(),
                ability: Box::new(Ability::Keyword(Keyword::Indestructible)),
            },
        ))
        .with_ability(
            Ability::triggered(
                Trigger::dies(ObjectFilter::permanent().any_of(vec![
                    ObjectFilter::attached_self(),
                    creatures_you_control().supertype(Supertype::Legendary),
                ])),
                vec![TargetSpec::object(
                    creature_card_in_your_graveyard()
                        .supertype(Supertype::Legendary)
                        // The creature's as it last existed (608.2h).
                        .max_mana_value_amount(Amount::Minus(
                            Box::new(Amount::Quantity {
                                of: Objects::Triggering,
                                what: Quantity::ManaValue,
                            }),
                            Box::new(Amount::Fixed(1)),
                        )),
                )],
                Effect::PutOntoBattlefield {
                    what: Objects::Target(0),
                    owner_controls: false,
                    tapped: true,
                    counters: vec![],
                    under: None,
                    attached_to: None,
                },
            )
            .with_text("Sage Project — Whenever Havi or another legendary creature you control dies, return target legendary creature card with lesser mana value from your graveyard to the battlefield tapped."),
        )
}
